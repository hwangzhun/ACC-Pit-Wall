use super::*;
use crate::agent::{paired_client, Profile};
use std::time::Instant;

const WORKER: &[u8] = include_bytes!("../../../agent/windows/Upgrade.ps1");
const PREVIOUS: &[&str] = &["1.2.0", "1.2.1", "1.2.2"];
const TARGET: &str = "1.3.0";

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpgradeLogin {
    ssh_port: u16,
    username: String,
    password: String,
    fingerprint: String,
}

fn eligible(status: &Value, expected: &[&str]) -> Result<String, String> {
    let role = status["role"].as_str().unwrap_or_default();
    if !matches!(role, "owner" | "admin") {
        return Err("SSH_UPGRADE_ROLE".into());
    }
    if status["version"] != pitwall_client::VERSION
        || !expected.contains(&status["agentVersion"].as_str().unwrap_or_default())
    {
        return Err("SSH_UPGRADE_VERSION".into());
    }
    if status["service"] != "stopped" {
        return Err("SSH_ACC_RUNNING".into());
    }
    if status["jobs"]
        .as_array()
        .is_none_or(|jobs| jobs.iter().any(|j| j["status"] == "running"))
    {
        return Err("SSH_BUSY".into());
    }
    Ok(role.into())
}

fn launch(id: &str, port: u16, digest: &str, cert: &str) -> String {
    format!(
        r#"
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$dir=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}'
try {{
 $script=Join-Path $dir 'Upgrade.ps1'
 if ((Get-FileHash -LiteralPath $script -Algorithm SHA256).Hash -ne '{script_hash}') {{throw 'CHECKSUM'}}
 & $script -Port {port} -AgentHash '{digest}' -CertificateHash '{cert}'
}} catch {{
 $code=$_.Exception.Message
 if ($code -notin @('CHECKSUM','ACC_RUNNING','EXISTING_SERVICE','EXISTING_PATH','EXISTING_VERSION','WRAPPER_MISMATCH','UPGRADE_IDENTITY')) {{$code='UPGRADE_TASK'}}
 Write-Output "PW_ERROR=$code"
 exit 1
}}
"#,
        script_hash = checksum(WORKER)
    )
}

fn probe(id: &str, decision: &str) -> String {
    // id is checked in staging(), decision is never supplied by the webview.
    format!(
        r#"
$ErrorActionPreference='Stop'
$dir=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}'
$decision='{decision}'
if ($decision -and [IO.File]::Exists("$dir\ready") -and ![IO.File]::Exists("$dir\rollback")) {{
 [IO.File]::WriteAllText("$dir\$decision",'1')
}}
foreach ($state in 'done','restored','manual','blocked','rollback','ready','armed') {{
 if ([IO.File]::Exists("$dir\$state")) {{ Write-Output "PW_STATE=$state"; break }}
}}
"#
    )
}

// The worker owns the backup until a terminal result. Never clean it on an
// ambiguous transport error, including an SSH failure while starting the task.
pub(super) fn transaction(
    session: &Session,
    port: u16,
    cert: &str,
    agent: &[u8],
    role: &str,
    status: &mut impl FnMut() -> Result<Value, String>,
    progress: &impl Fn(&str),
) -> Result<(), String> {
    let staging_record = run(session, PREPARE)?;
    let (id, dir, existing) = staging(&staging_record)?;
    let cleanup = || {
        let _ = run(
            session,
            &format!(
                r#"$p=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}'; Remove-Item -LiteralPath $p -Recurse -Force -ErrorAction Stop"#
            ),
        );
    };
    let mut prepare = || -> Result<(), String> {
        if !existing {
            return Err("SSH_EXISTING_SERVICE".into());
        }
        progress("upload");
        for (name, bytes) in [("Upgrade.ps1", WORKER), ("ACCPitWallAgent.exe", agent)] {
            upload_bytes(session, &format!(r"{dir}\{name}"), bytes).map_err(|_| "SSH_UPLOAD")?;
        }
        progress("check");
        if eligible(&status()?, PREVIOUS)? != role {
            return Err("SSH_UPGRADE_ROLE".into());
        }
        Ok(())
    };
    if let Err(e) = prepare() {
        cleanup();
        return Err(e);
    }
    progress("backup");
    let start = run(session, &launch(id, port, &checksum(agent), cert));
    match start {
        Ok(out) if out.lines().any(|v| v.trim() == "PW_WORKER=started") => (),
        Err(e)
            if matches!(
                e.as_str(),
                "SSH_ACC_RUNNING"
                    | "SSH_EXISTING_SERVICE"
                    | "SSH_EXISTING_PATH"
                    | "SSH_EXISTING_VERSION"
                    | "SSH_CHECKSUM"
                    | "SSH_WRAPPER_MISMATCH"
                    | "SSH_UPGRADE_IDENTITY"
            ) =>
        {
            cleanup();
            return Err(e);
        }
        Err(e) if e == "SSH_UPGRADE_TASK" => return Err(e),
        _ => return Err("SSH_UPGRADE_UNKNOWN".into()),
    }
    session.set_timeout(15000);
    let deadline = Instant::now() + Duration::from_secs(240);
    let mut decision = "";
    let mut previous = String::new();
    while Instant::now() < deadline {
        let output = run(session, &probe(id, decision)).map_err(|_| "SSH_UPGRADE_UNKNOWN")?;
        let state = output
            .lines()
            .find_map(|v| v.trim().strip_prefix("PW_STATE="))
            .unwrap_or("");
        if previous != state {
            match state {
                "armed" => progress("replace"),
                "ready" => progress("verify"),
                "rollback" => progress("rollback"),
                _ => (),
            }
            previous = state.to_owned();
        }
        match state {
            "done" if decision == "commit" => {
                cleanup();
                return Ok(());
            }
            "restored" => {
                cleanup();
                return Err("SSH_UPGRADE_RESTORED".into());
            }
            "manual" => return Err("SSH_UPGRADE_MANUAL".into()),
            "blocked" => {
                cleanup();
                return Err("SSH_UPGRADE_BLOCKED".into());
            }
            "ready" if decision.is_empty() => {
                // A listening socket is insufficient. Reuse the original token and TLS pin.
                if let Ok(s) = status() {
                    decision = if eligible(&s, &[TARGET]).as_deref() == Ok(role) {
                        "commit"
                    } else {
                        "abort"
                    };
                }
            }
            _ => (),
        }
        std::thread::sleep(Duration::from_millis(700));
    }
    Err("SSH_UPGRADE_UNKNOWN".into())
}

#[tauri::command]
pub async fn agent_upgrade(
    profile: Profile,
    login_info: UpgradeLogin,
    events: Channel<String>,
) -> Result<(), String> {
    let _guard = DEPLOYING.try_lock().map_err(|_| "SSH_BUSY")?;
    if login_info.ssh_port == 0
        || login_info.ssh_port == profile.port
        || login_info.username.trim().is_empty()
        || login_info.password.is_empty()
    {
        return Err("SSH_INPUT".into());
    }
    if !AGENT.starts_with(b"MZ") {
        return Err("SSH_NO_BINARY".into());
    }
    let client = paired_client(&profile).await?;
    let runtime = tokio::runtime::Handle::current();
    tokio::task::spawn_blocking(move || {
        let progress = |stage: &str| {
            let _ = events.send(stage.to_owned());
        };
        let mut status = || {
            runtime.block_on(async {
                tokio::time::timeout(Duration::from_secs(6), client.get("status"))
                    .await
                    .map_err(|_| "SSH_UPGRADE_STATUS".to_string())?
                    .map_err(|_| "SSH_UPGRADE_STATUS".to_string())
            })
        };
        progress("check");
        let role = eligible(&status()?, PREVIOUS)?;
        progress("login");
        let session = login(
            &profile.host,
            login_info.ssh_port,
            &login_info.fingerprint,
            login_info.username.trim(),
            &login_info.password,
        )?;
        drop(login_info);
        session.set_timeout(120000);
        let result = transaction(
            &session,
            profile.port,
            &client.fingerprint(),
            AGENT,
            &role,
            &mut status,
            &progress,
        );
        let _ = session.disconnect(None, "Upgrade finished", None);
        result
    })
    .await
    .map_err(|_| "SSH_UPGRADE_UNKNOWN")?
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn requires_current_management_rights_idle_server_and_matching_version() {
        let mut s = json!({"service":"stopped","version":2,"agentVersion":PREVIOUS[0],"jobs":[],"role":"owner"});
        assert_eq!(eligible(&s, PREVIOUS).unwrap(), "owner");
        assert!(eligible(&s, &[TARGET]).is_err());
        for (k, v) in [
            ("service", json!("running")),
            ("service", json!("unknown")),
            ("role", json!("viewer")),
            ("version", json!(1)),
            ("jobs", json!([{"status":"running"}])),
        ] {
            let mut other = s.clone();
            other[k] = v;
            assert!(eligible(&other, PREVIOUS).is_err());
        }
        s["agentVersion"] = json!("1.2.1");
        s["role"] = json!("admin");
        assert_eq!(eligible(&s, PREVIOUS).unwrap(), "admin");
        let id = "a".repeat(32);
        let sha = "b".repeat(64);
        assert!(encode_powershell_command(&launch(&id, 9843, &sha, &sha)).len() < 7800);
        assert!(encode_powershell_command(&probe(&id, "commit")).len() < 7800);
        assert!(
            include_str!("../../../agent/Cargo.toml").contains(&format!("version=\"{TARGET}\""))
        );
    }
}
