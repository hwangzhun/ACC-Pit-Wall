use super::*;
use pitwall_client::Client;
use semver::Version;

#[cfg(windows)]
static SIGNATURE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/agent.sig"));
#[cfg(not(windows))]
static SIGNATURE: &[u8] = &[];

fn target() -> Result<Version, String> {
    include_str!("../../agent/Cargo.toml")
        .lines()
        .filter_map(|s| s.split_once('='))
        .find(|(name, _)| name.trim() == "version")
        .and_then(|(_, v)| Version::parse(v.trim().trim_matches('"')).ok())
        .ok_or_else(|| "UPDATE_VERSION".into())
}

const MIGRATION: &[u8] = include_bytes!("../../agent/windows/Upgrade.ps1");

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Migration {
    from: String,
    ssh_port: u16,
    username: String,
    auth: SshAuth,
    fingerprint: String,
}

fn check(status: &Value, from: &str, ssh: bool) -> Result<(), String> {
    if status["role"] != "owner" {
        return Err("HTTP_403".into());
    }
    if status["service"] != "stopped" {
        return Err("UPDATE_RUNNING".into());
    }
    if !status["jobs"]
        .as_array()
        .is_some_and(|jobs| jobs.iter().all(|j| j["status"] != "running"))
    {
        return Err("HTTP_423".into());
    }
    let current =
        Version::parse(from.strip_prefix('v').unwrap_or(from)).map_err(|_| "UPDATE_VERSION")?;
    if status["agentVersion"] != from || !current.cmp_precedence(&target()?).is_lt() {
        return Err("UPDATE_VERSION".into());
    }
    // Never retry an Agent update over SSH. Only pre-1.2.2 services without
    // self-update may enter the explicit migration path.
    let legacy = current.cmp_precedence(&Version::new(1, 2, 2)).is_lt()
        && (status["selfUpdate"].is_null() || status["selfUpdate"] == false);
    if (ssh && !legacy) || (!ssh && status["selfUpdate"] != true) {
        return Err("UPDATE_MODE".into());
    }
    Ok(())
}

fn migrate(
    host: &str,
    port: u16,
    auth: Migration,
    agent: &[u8],
    cert: &str,
    recheck: impl FnOnce(&str) -> Result<(), String>,
    progress: impl Fn(&str),
) -> Result<(), String> {
    if auth.ssh_port == 0 || auth.ssh_port == port || auth.username.trim().is_empty() {
        return Err("SSH_INPUT".into());
    }
    let session = login(
        host,
        auth.ssh_port,
        &auth.fingerprint,
        auth.username.trim(),
        auth.auth,
    )?;
    with_staging(session, |session, id, dir, existing| {
        if !existing {
            return Err("SSH_EXISTING_SERVICE".into());
        }
        progress("upload");
        for (name, bytes) in [("ACCPitWallAgent.exe", agent), ("Upgrade.ps1", MIGRATION)] {
            upload_bytes(session, &format!("{dir}\\{name}"), bytes).map_err(|_| "SSH_UPLOAD")?;
        }
        recheck(&auth.from)?;
        progress("install");
        // id is validated by staging(). Only locally calculated SHA-256
        // digests enter the installer command. No user inputs or secrets.
        let script = format!(
            r#"
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
try {{
 $file=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}\Upgrade.ps1'
 if ((Get-FileHash -LiteralPath $file).Hash -ne '{script_hash}') {{throw 'CHECKSUM'}}
 & $file -AgentHash '{agent_hash}' -CertHash '{cert}'
}} catch {{
 $code=$_.Exception.Message
 if ($code -cnotmatch '^[A-Z_]+$') {{$code='UPGRADE_FAILED'}}
 Write-Output ('PW_ERROR='+$code)
 exit 1
}}"#,
            script_hash = checksum(MIGRATION),
            agent_hash = checksum(agent)
        );
        let result = run(session, &script)?;
        if !result.lines().any(|line| line.trim() == "PW_UPGRADED=1") {
            return Err("UPGRADE_STATUS".into());
        }
        Ok(())
    })
}

pub(crate) async fn execute(
    client: Client,
    input: Value,
    events: Channel<Value>,
    ssh: Option<(String, u16)>,
) -> Result<Value, String> {
    let _guard = DEPLOYING.try_lock().map_err(|_| "HTTP_423")?;
    if SIGNATURE.len() != 64 || !AGENT.starts_with(b"MZ") {
        return Err("UPDATE_SIGNATURE".into());
    }
    let latest = target()?;
    let status = client.get("status").await.map_err(|e| e.to_string())?;
    check(
        &status,
        input["from"].as_str().ok_or("UPDATE_VERSION")?,
        ssh.is_some(),
    )?;
    let client = std::sync::Arc::new(client);
    if let Some((host, port)) = ssh {
        let auth: Migration = serde_json::from_value(input).map_err(|_| "SSH_INPUT")?;
        let paired = client.clone();
        let steps = events.clone();
        let runtime = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            migrate(
                &host,
                port,
                auth,
                AGENT,
                &paired.fingerprint(),
                |from| {
                    let current = runtime
                        .block_on(paired.get("status"))
                        .map_err(|e| e.to_string())?;
                    check(&current, from, true)
                },
                |stage| {
                    let _ = steps.send(Value::from(stage));
                },
            )
        })
        .await
        .map_err(|_| "SSH_SESSION")??;
    } else {
        let _ = events.send(Value::from("upload"));
        let mut release = SIGNATURE.to_vec();
        release.extend_from_slice(format!("PitWall-Agent-win64-v1 {latest}\n").as_bytes());
        release.extend_from_slice(AGENT);
        let result = client.update_agent(release).await;
        match result {
            Ok(v) if v["target"] == latest.to_string() => {}
            // The worker may already have restarted when the response arrives.
            Err(e) if e.to_string().starts_with("NETWORK") => {}
            Err(e) => return Err(e.to_string()),
            _ => return Err("UPGRADE_STATUS".into()),
        }
    }
    let _ = events.send(Value::from("verify"));
    let check = async {
        loop {
            tokio::time::sleep(Duration::from_secs(1)).await;
            if let Ok(v) = client.get("status").await {
                if v["role"] == "owner"
                    && v["agentVersion"] == latest.to_string()
                    && v["selfUpdate"] == true
                {
                    return v["agentVersion"].clone();
                }
            }
        }
    };
    tokio::time::timeout(Duration::from_secs(45), check)
        .await
        .map_err(|_| "UPGRADE_STATUS".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn migration_auth_is_explicit_and_exclusive() {
        let mut input =
            json!({"from":"1.2.1","sshPort":22,"username":"fixture","fingerprint":"host"});
        assert!(serde_json::from_value::<Migration>(input.clone()).is_err());
        input["auth"] = json!({"key":"selected","password":"unexpected"});
        assert!(serde_json::from_value::<Migration>(input.clone()).is_err());
        input["auth"] = json!({"key":"selected"});
        assert!(matches!(
            serde_json::from_value::<Migration>(input).unwrap().auth,
            SshAuth::Key(_)
        ));
    }

    #[test]
    fn migration_is_exclusive_to_old_owners_and_idle_services() {
        let mut status =
            json!({"agentVersion":"1.2.1","role":"owner","jobs":[],"service":"stopped"});
        assert!(check(&status, "1.2.1", true).is_ok());
        assert!(check(&status, "1.2.1", false).is_err());
        assert!(check(&status, "1.2.0", true).is_err());
        for (key, value) in [
            ("role", json!("admin")),
            ("role", json!("viewer")),
            ("service", json!("running")),
            ("jobs", json!([{"status":"running"}])),
            ("jobs", Value::Null),
            ("selfUpdate", json!(true)),
        ] {
            let mut changed = status.clone();
            changed[key] = value;
            assert!(check(&changed, "1.2.1", true).is_err());
        }
        status["selfUpdate"] = json!(true);
        assert!(check(&status, "1.2.1", false).is_ok());
        status["selfUpdate"] = json!(false);
        for version in ["1.2.2", "1.2.2+build", "1.2.3", "unknown"] {
            status["agentVersion"] = json!(version);
            assert!(check(&status, version, true).is_err());
        }
    }

    #[cfg(not(windows))]
    #[tokio::test]
    #[ignore = "run with agent/tests/ssh_loopback.py"]
    async fn migration_ssh_to_https() {
        let host = "127.0.0.1";
        let ssh_port = std::env::var("PW_SSH_PORT").unwrap().parse().unwrap();
        let port = std::env::var("PW_AGENT_PORT").unwrap().parse().unwrap();
        let fingerprint = agent_ssh_identity(host.into(), ssh_port).await.unwrap();
        let exe = std::fs::read(std::env::var("PW_WINDOWS_AGENT").unwrap()).unwrap();
        let cert = std::env::var("PW_CERT_HASH").unwrap();
        let keys = agent_ssh_keys().await.unwrap();
        let selected = std::env::var("PW_KEY_FP").unwrap();
        assert_eq!(keys.len(), 2);
        assert_eq!(keys[1], selected);
        let run = |pin: String, allow: bool, auth: SshAuth| {
            let auth = Migration {
                from: "1.2.1".into(),
                username: "fixture".into(),
                ssh_port,
                fingerprint: pin,
                auth,
            };
            migrate(
                host,
                port,
                auth,
                &exe,
                &cert,
                |from| {
                    assert_eq!(from, "1.2.1");
                    if allow {
                        Ok(())
                    } else {
                        Err("UPDATE_RUNNING".into())
                    }
                },
                |_| {},
            )
        };
        let key = || SshAuth::Key(selected.clone());
        assert_eq!(
            run("changed".into(), true, key()),
            Err("SSH_KEY_CHANGED".into())
        );
        assert_eq!(
            run(fingerprint.clone(), true, SshAuth::Key("removed".into())),
            Err("SSH_KEY_UNAVAILABLE".into())
        );
        assert_eq!(
            run(fingerprint.clone(), true, SshAuth::Key(keys[0].clone())),
            Err("SSH_KEY_REJECTED".into())
        );
        assert_eq!(
            run(fingerprint.clone(), false, key()),
            Err("UPDATE_RUNNING".into())
        );
        run(fingerprint.clone(), true, key()).unwrap();
        run(
            fingerprint,
            true,
            SshAuth::Password(std::env::var("PW_TEST_PASS").unwrap()),
        )
        .unwrap();
    }
}
