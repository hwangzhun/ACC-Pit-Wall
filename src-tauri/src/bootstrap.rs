// First deployment uses a short-lived SSH session. Only the resulting public
// profile goes back to the webview. The pairing bundle never crosses the IPC.
use crate::agent_pair;
use base64::{
    engine::general_purpose::{STANDARD, STANDARD_NO_PAD},
    Engine,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use ssh2::Session;
use std::{
    io::{Read, Write},
    net::{TcpStream, ToSocketAddrs},
    path::{Path, PathBuf},
    time::Duration,
};
use tauri::{ipc::Channel, Manager};

const WINSW_SHA256: &str = "05b82d46ad331cc16bdc00de5c6332c1ef818df8ceefcd49c726553209b3a0da";
static WINSW_BYTES: &[u8] = include_bytes!("../resources/WinSW-x64.exe");

#[cfg(windows)]
static AGENT: &[u8] = include_bytes!(env!("PITWALL_AGENT_EXE"));
#[cfg(not(windows))]
static AGENT: &[u8] = &[];
const INSTALL: &[u8] = include_bytes!("../../agent/windows/Install.ps1");
const BOOTSTRAP: &[u8] = include_bytes!("../../agent/windows/Bootstrap.ps1");
mod upgrade;
pub use upgrade::*;
static DEPLOYING: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setup {
    host: String,
    ssh_port: u16,
    username: String,
    password: String,
    root: String,
    port: u16,
    fingerprint: String,
}
fn checksum(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn encode_powershell_command(script: &str) -> String {
    STANDARD.encode(
        script
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect::<Vec<_>>(),
    )
}

fn sftp_path_variants(path: &str) -> Vec<String> {
    let slash_path = path.replace('\\', "/");
    let slash_trimmed = slash_path.trim_start_matches('/');
    let mut variants = vec![slash_path.clone(), format!("/{}", slash_trimmed)];
    if let Some((drive, rest)) = slash_trimmed.split_once(":/") {
        variants.push(format!("/{}/{}", drive, rest));
    }
    variants.sort();
    variants.dedup();
    variants
}

fn upload_bytes(session: &Session, remote_path: &str, data: &[u8]) -> Result<(), String> {
    let sftp = session
        .sftp()
        .map_err(|e| format!("创建 SFTP 会话失败: {}", e))?;
    let mut remote_file = None;
    let mut last_error = None;
    for candidate in sftp_path_variants(remote_path) {
        match sftp.create(Path::new(&candidate)) {
            Ok(file) => {
                remote_file = Some(file);
                last_error = None;
                break;
            }
            Err(error) => last_error = Some(format!("{} (路径: {})", error, candidate)),
        }
    }
    let mut remote_file = remote_file.ok_or_else(|| {
        format!(
            "创建远程文件失败: {}",
            last_error.unwrap_or_else(|| "未知错误".to_string())
        )
    })?;
    remote_file
        .write_all(data)
        .map_err(|e| format!("写入远程文件失败: {}", e))?;
    remote_file
        .flush()
        .map_err(|e| format!("刷新远程文件失败: {}", e))?;
    Ok(())
}

fn root_path(raw: &str) -> Result<String, String> {
    let root = raw.trim().replace('/', "\\");
    let root = root.trim_end_matches('\\');
    let b = root.as_bytes();
    if b.len() < 4
        || b.len() > 220
        || !b[0].is_ascii_alphabetic()
        || &b[1..3] != b":\\"
        || root[3..].split('\\').any(|part| {
            part.is_empty()
                || part.ends_with([' ', '.'])
                || part.contains([':', '"', '%', '*', '?', '<', '>', '|', '[', ']'])
                || part.chars().any(char::is_control)
        })
    {
        return Err("SSH_ROOT".into());
    }
    Ok(root.to_owned())
}
fn handshake(host: &str, port: u16) -> Result<(Session, String), String> {
    if host.trim().is_empty() || port == 0 {
        return Err("SSH_ADDRESS".into());
    }
    let tcp = (host, port)
        .to_socket_addrs()
        .map_err(|_| "SSH_ADDRESS")?
        .take(8)
        .find_map(|addr| TcpStream::connect_timeout(&addr, Duration::from_secs(6)).ok())
        .ok_or("SSH_CONNECT")?;
    let _ = tcp.set_nodelay(true);
    let mut session = Session::new().map_err(|_| "SSH_SESSION")?;
    session.set_timeout(12000);
    session.set_tcp_stream(tcp);
    session.handshake().map_err(|_| "SSH_HANDSHAKE")?;
    let key = session.host_key().ok_or("SSH_IDENTITY")?.0;
    let fingerprint = format!("SHA256:{}", STANDARD_NO_PAD.encode(Sha256::digest(key)));
    Ok((session, fingerprint))
}
#[tauri::command]
pub async fn agent_ssh_identity(host: String, port: u16) -> Result<String, String> {
    tokio::task::spawn_blocking(move || handshake(&host, port).map(|(_, key)| key))
        .await
        .map_err(|_| "SSH_SESSION")?
}
fn run(session: &Session, script: &str) -> Result<String, String> {
    let command=format!("powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -EncodedCommand {}",encode_powershell_command(script));
    if command.len() > 8000 {
        return Err("SSH_LENGTH".into());
    }
    let mut ch = session.channel_session().map_err(|_| "SSH_SESSION")?;
    ch.handle_extended_data(ssh2::ExtendedData::Ignore)
        .map_err(|_| "SSH_SESSION")?;
    ch.exec(&command).map_err(|_| "SSH_COMMAND")?;
    let mut output = String::new();
    (&mut ch)
        .take(65536)
        .read_to_string(&mut output)
        .map_err(|_| "SSH_RESPONSE")?;
    ch.wait_close().map_err(|_| "SSH_RESPONSE")?;
    if ch.exit_status().unwrap_or(-1) != 0 {
        return Err(deployment_error(&output));
    }
    Ok(output)
}

// Allow only known stage names and numeric diagnostics through IPC. In
// particular, PowerShell errors may include a command or a pairing bundle.
fn deployment_error(output: &str) -> String {
    let field = |prefix: &str| output.lines().find_map(|s| s.trim().strip_prefix(prefix));
    let code = match field("PW_ERROR=") {
        Some(
            code @ ("NEED_ADMIN" | "SOURCE" | "ACC_RUNNING" | "CHECKSUM" | "EXISTING_PATH"
            | "EXISTING_SERVICE" | "EXISTING_VERSION" | "PAIR_FAILED" | "PORT_BUSY"
            | "BAD_ROOT" | "FIREWALL" | "SERVICE_START" | "ORPHAN_WRAPPER"
            | "WRAPPER_MISMATCH" | "DATA_INCOMPLETE" | "UPGRADE_IDENTITY" | "UPGRADE_TASK"),
        ) => code,
        _ => match field("PW_STEP=") {
            Some(
                step @ ("PREPARE" | "VERIFY" | "FOLDERS" | "DATA_ACL" | "AGENT_COPY" | "INIT"
                | "EXTRACT" | "ACC_REGISTER" | "AGENT_REGISTER" | "ACC_ACCOUNT"
                | "AGENT_ACCOUNT" | "ACC_ACL" | "AGENT_ACL" | "SERVICE_ACL" | "RECOVERY"
                | "EVENT_LOG" | "SERVICE_START" | "FIREWALL" | "PAIR_FAILED"),
            ) => step,
            _ => "INSTALL",
        },
    };
    let mut result = format!("SSH_{code}");
    if let Some(file @ ("Install.ps1" | "Bootstrap.ps1" | "SSH")) = field("PW_FILE=") {
        if let Some(line) = field("PW_LINE=").and_then(|v| v.parse::<u16>().ok()) {
            result.push_str(&format!(" {file}:{line}"));
        }
    }
    for (key, label) in [
        ("PW_EXIT=", "exit"),
        ("PW_HR=", "HRESULT"),
        ("PW_WIN=", "Win32"),
    ] {
        if let Some(n) = field(key).and_then(|s| s.parse::<i32>().ok()) {
            result.push_str(&format!(" {label}={n}"));
        }
    }
    result
}

const PREPARE: &str = r#"
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
try {
if (!([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)) {Write-Output 'PW_ERROR=NEED_ADMIN';exit 1}
if (!$env:SSH_CONNECTION) {Write-Output 'PW_ERROR=SOURCE';exit 1}
$existing=Get-Service ACCPitWallAgent -ErrorAction SilentlyContinue
if ($existing -and $existing.Status -eq 'Stopped') {$existing=$null}
if (!$existing -and (Get-Process accServer -ErrorAction SilentlyContinue)) {Write-Output 'PW_ERROR=ACC_RUNNING';exit 1}
$id=[Guid]::NewGuid().ToString('N')
$dir=Join-Path $env:ProgramFiles ('PitWall-Setup-'+$id)
New-Item -ItemType Directory -Path $dir -ErrorAction Stop | Out-Null
Write-Output ('PW_DIR='+$id+','+[Convert]::ToBase64String([Text.Encoding]::UTF8.GetBytes($dir))+','+[int][bool]$existing)
} catch {
 Write-Output 'PW_STEP=PREPARE'
 Write-Output 'PW_FILE=SSH'
 Write-Output ('PW_LINE='+$_.InvocationInfo.ScriptLineNumber)
 Write-Output ('PW_HR='+$_.Exception.HResult)
 exit 1
}
"#;
fn staging(value: &str) -> Result<(&str, String, bool), String> {
    let record = value
        .lines()
        .find_map(|v| v.trim().strip_prefix("PW_DIR="))
        .ok_or("SSH_RESPONSE")?;
    let parts: Vec<_> = record.split(',').collect();
    if parts.len() != 3
        || parts[0].len() != 32
        || !parts[0].bytes().all(|c| c.is_ascii_hexdigit())
        || !matches!(parts[2], "0" | "1")
    {
        return Err("SSH_RESPONSE".into());
    }
    let dir = String::from_utf8(STANDARD.decode(parts[1]).map_err(|_| "SSH_RESPONSE")?)
        .map_err(|_| "SSH_RESPONSE")?;
    let dir = root_path(&dir)?;
    if !dir.ends_with(&format!("\\PitWall-Setup-{}", parts[0])) {
        return Err("SSH_RESPONSE".into());
    }
    Ok((parts[0], dir, parts[2] == "1"))
}
fn install_script(id: &str, root: &str, port: u16, agent: &[u8]) -> String {
    format!(
        r#"
$ErrorActionPreference='Stop'
$ProgressPreference='SilentlyContinue'
$global:PitWallStep='VERIFY'
$dir=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}'
try {{
 $script=Join-Path $dir 'Bootstrap.ps1'
 if ((Get-FileHash -LiteralPath $script -Algorithm SHA256).Hash -ne '{bootstrap}') {{throw 'CHECKSUM'}}
 $root=[Text.Encoding]::UTF8.GetString([Convert]::FromBase64String('{encoded}'))
 & $script -Root $root -Port {port} -AgentHash '{exe}' -InstallerHash '{installer}' -PackageHash '{package}'
}} catch {{
 $code=$_.Exception.Message
 if ($code -like 'Port * already in use') {{$code='PORT_BUSY'}}
 if ($code -like 'Stop *') {{$code='ACC_RUNNING'}}
 if ($code -like 'Choose a dedicated*' -or $code -like '*different directory*') {{$code='BAD_ROOT'}}
 if ($code -like 'Check *') {{$code='SERVICE_START'}}
 if ($code -cmatch '^[A-Z_]+$') {{Write-Output ('PW_ERROR='+$code)}}
 Write-Output ('PW_STEP='+$global:PitWallStep)
 $file=[IO.Path]::GetFileName([string]$_.InvocationInfo.ScriptName)
 if (!$file) {{$file='SSH'}}
 Write-Output ('PW_FILE='+$file)
 Write-Output ('PW_LINE='+$_.InvocationInfo.ScriptLineNumber)
 Write-Output ('PW_HR='+$_.Exception.HResult)
 if ($null -ne $global:PitWallExit) {{Write-Output ('PW_EXIT='+$global:PitWallExit)}}
 $err=$_.Exception
 while ($err.InnerException) {{$err=$err.InnerException}}
 if ($err -is [ComponentModel.Win32Exception]) {{Write-Output ('PW_WIN='+$err.NativeErrorCode)}}
 exit 1
}}
"#,
        bootstrap = checksum(BOOTSTRAP),
        exe = checksum(agent),
        installer = checksum(INSTALL),
        package = pitwall_client::PACKAGE,
        encoded = STANDARD.encode(root)
    )
}
fn auth_error(error: ssh2::Error) -> &'static str {
    use libssh2_sys::{
        LIBSSH2_ERROR_AUTHENTICATION_FAILED, LIBSSH2_ERROR_PASSWORD_EXPIRED,
        LIBSSH2_ERROR_SOCKET_DISCONNECT, LIBSSH2_ERROR_SOCKET_RECV, LIBSSH2_ERROR_SOCKET_SEND,
        LIBSSH2_ERROR_SOCKET_TIMEOUT, LIBSSH2_ERROR_TIMEOUT,
    };
    use ssh2::ErrorCode::Session;
    // Only report bounded categories. Never forward the SSH banner or account data.
    match error.code() {
        Session(LIBSSH2_ERROR_AUTHENTICATION_FAILED) => "SSH_AUTH_REJECTED",
        Session(LIBSSH2_ERROR_PASSWORD_EXPIRED) => "SSH_AUTH_EXPIRED",
        Session(LIBSSH2_ERROR_SOCKET_TIMEOUT | LIBSSH2_ERROR_TIMEOUT) => "SSH_AUTH_TIMEOUT",
        Session(
            LIBSSH2_ERROR_SOCKET_DISCONNECT | LIBSSH2_ERROR_SOCKET_RECV | LIBSSH2_ERROR_SOCKET_SEND,
        ) => "SSH_AUTH_DISCONNECTED",
        _ => "SSH_AUTH",
    }
}

fn login(
    host: &str,
    ssh_port: u16,
    fingerprint: &str,
    username: &str,
    password: &str,
) -> Result<Session, String> {
    let (session, key) = handshake(host, ssh_port)?;
    if key != fingerprint {
        return Err("SSH_KEY_CHANGED".into());
    }
    // Only disclose the username to the verified host. Never retry a password.
    let methods = session.auth_methods(username).map_err(auth_error)?;
    if !methods.split(',').any(|method| method == "password") {
        return Err("SSH_PASSWORD_UNAVAILABLE".into());
    }
    session
        .userauth_password(username, password)
        .map_err(auth_error)?;
    Ok(session)
}

fn provision(
    setup: Setup,
    package: PathBuf,
    agent: &[u8],
    progress: impl Fn(&str),
) -> Result<String, String> {
    let root = root_path(&setup.root)?;
    if setup.port == 0
        || setup.port == setup.ssh_port
        || setup.username.trim().is_empty()
        || setup.password.is_empty()
    {
        return Err("SSH_INPUT".into());
    }
    if !agent.starts_with(b"MZ") {
        return Err("SSH_NO_BINARY".into());
    }
    if checksum(WINSW_BYTES) != WINSW_SHA256 {
        return Err("SSH_CHECKSUM".into());
    }
    let session = login(
        &setup.host,
        setup.ssh_port,
        &setup.fingerprint,
        &setup.username,
        &setup.password,
    )?;
    drop(setup.password);
    session.set_timeout(120000);
    progress("check");
    let response = run(&session, PREPARE)?;
    let (id, dir, existing) = staging(&response)?;
    let result = (|| {
        let send = |file: &str, data: &[u8]| {
            upload_bytes(&session, &format!("{dir}\\{file}"), data)
                .map_err(|_| format!("SSH_UPLOAD {file}"))
        };
        send("Bootstrap.ps1", BOOTSTRAP)?;
        if !existing {
            let bytes = std::fs::read(package).map_err(|_| "SSH_PACKAGE")?;
            if checksum(&bytes) != pitwall_client::PACKAGE {
                return Err("SSH_PACKAGE".into());
            }
            progress("agent");
            send("ACCPitWallAgent.exe", agent)?;
            send("WinSW-x64.exe", WINSW_BYTES)?;
            send("Install.ps1", INSTALL)?;
            progress("acc");
            send("acc-server.zip", &bytes)?;
        }
        progress(if existing { "reuse" } else { "install" });
        let output = run(&session, &install_script(id, &root, setup.port, agent))?;
        output
            .lines()
            .find_map(|s| s.trim().strip_prefix("PW_PAIR="))
            .filter(|s| s.contains('.'))
            .map(String::from)
            .ok_or_else(|| "SSH_PAIR_FAILED".into())
    })();
    let cleanup=format!("$p=Join-Path $env:ProgramFiles 'PitWall-Setup-{id}'; Remove-Item -LiteralPath $p -Recurse -Force -ErrorAction Stop");
    let _ = run(&session, &cleanup);
    let _ = session.disconnect(None, "Deployment finished", None);
    result
}

#[tauri::command]
pub async fn agent_bootstrap(
    app: tauri::AppHandle,
    setup: Setup,
    events: Channel<String>,
) -> Result<Value, String> {
    let _guard = DEPLOYING.try_lock().map_err(|_| "SSH_BUSY")?;
    let package = app
        .path()
        .resource_dir()
        .map_err(|_| "SSH_PACKAGE")?
        .join("acc-server.zip");
    let host = setup.host.clone();
    let port = setup.port;
    let channel = events.clone();
    let bundle = tokio::task::spawn_blocking(move || {
        provision(setup, package, AGENT, |stage| {
            let _ = channel.send(stage.to_owned());
        })
    })
    .await
    .map_err(|_| "SSH_SESSION")??;
    let _ = events.send("pair".to_owned());
    agent_pair(host, port, bundle)
        .await
        .map_err(|e| format!("BOOTSTRAP_PAIR {e}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn embedded_service_wrapper_matches_pinned_checksum() {
        assert_eq!(checksum(WINSW_BYTES), WINSW_SHA256);
    }

    #[test]
    fn deployment_diagnostics_are_bounded_and_redacted() {
        assert_eq!(deployment_error("PW_STEP=ACC_REGISTER\r\nPW_LINE=42\r\nPW_FILE=Install.ps1\r\nPW_EXIT=-1\r\nPW_PAIR=private"),
            "SSH_ACC_REGISTER Install.ps1:42 exit=-1");
        assert_eq!(
            deployment_error("PW_ERROR=CHECKSUM\nPW_STEP=VERIFY\nPW_HR=-1\nPW_WIN=5"),
            "SSH_CHECKSUM HRESULT=-1 Win32=5"
        );
        assert_eq!(deployment_error("PW_STEP=private\nPW_ERROR=OTHER\nPW_LINE=23\nPW_FILE=secret.ps1\nPW_EXIT=13secret\nPW_PAIR=secret"), "SSH_INSTALL");
        let long = format!("D:\\{}", "a".repeat(217));
        let command = install_script(&"a".repeat(32), &long, 65535, b"MZ");
        assert!(encode_powershell_command(&command).len() < 7900);
    }
    #[test]
    fn setup_only_accepts_dedicated_absolute_paths() {
        assert_eq!(
            root_path("D:/赛事/ACC Server/").unwrap(),
            r"D:\赛事\ACC Server"
        );
        for bad in [
            r"C:\",
            r"\\share\ACC",
            r"C:\x\..\Windows",
            r"C:\x.\server",
            r"D:\x:ADS",
            r"C:\x%var%",
            r"C:\x\[dir]",
            "C:\\di\nr",
        ] {
            assert!(root_path(bad).is_err(), "{bad:?}");
        }
    }
    #[test]
    fn arguments_are_data_and_staging_is_scoped() {
        let id = "a".repeat(32);
        let path = format!(r"C:\Program Files\PitWall-Setup-{id}");
        let msg = format!("PW_DIR={id},{},0", STANDARD.encode(&path));
        assert_eq!(staging(&msg).unwrap(), (id.as_str(), path, false));
        assert!(staging(&msg.replace(&id, "..")).is_err());
        let root = r"D:\赛事 ' Test $home";
        let script = install_script(&id, root, 9843, b"MZ");
        assert!(!script.contains(root));
        assert!(script.contains(&STANDARD.encode(root)));
        assert!(encode_powershell_command(&script).len() < 7900);
    }
    #[cfg(not(windows))]
    #[tokio::test(flavor = "multi_thread", worker_threads = 2)]
    #[ignore = "run with agent/tests/ssh_loopback.py"]
    async fn ssh_to_https() {
        let port = std::env::var("PW_SSH_PORT").unwrap().parse().unwrap();
        let api = std::env::var("PW_AGENT_PORT").unwrap().parse().unwrap();
        let host = "127.0.0.1".to_string();
        let key = agent_ssh_identity(host.clone(), port).await.unwrap();
        let setup = |fingerprint| Setup {
            host: host.clone(),
            ssh_port: port,
            username: "fixture".into(),
            password: std::env::var("PW_TEST_PASS").unwrap(),
            root: r"D:\赛事\ACC Server".into(),
            port: api,
            fingerprint,
        };
        let exe =
            std::fs::read("../agent/target/x86_64-pc-windows-gnu/release/ACCPitWallAgent.exe")
                .unwrap();
        let package = PathBuf::from("../acc-server.zip");
        assert_eq!(
            provision(setup("changed".into()), package.clone(), &exe, |_| {})
                .err()
                .unwrap(),
            "SSH_KEY_CHANGED"
        );
        for (user, expected) in [
            ("keys-only", "SSH_PASSWORD_UNAVAILABLE"),
            ("rejected", "SSH_AUTH_REJECTED"),
            ("non-admin", "SSH_NEED_ADMIN"),
        ] {
            let mut input = setup(key.clone());
            input.username = user.into();
            assert_eq!(
                provision(input, package.clone(), &exe, |_| {}).unwrap_err(),
                expected
            );
        }
        let mut owner = None;
        for existing in [false, true] {
            let stages = std::cell::RefCell::new(Vec::new());
            let bundle = provision(setup(key.clone()), package.clone(), &exe, |s| {
                stages.borrow_mut().push(s.to_owned())
            })
            .unwrap();
            let expected = if existing {
                vec!["check", "reuse"]
            } else {
                vec!["check", "agent", "acc", "install"]
            };
            assert_eq!(*stages.borrow(), expected);
            let profile = agent_pair(host.clone(), api, bundle).await.unwrap();
            assert!(profile["id"].is_string());
            assert!(profile.get("token").is_none() && profile.get("password").is_none());
            if !existing {
                let p = serde_json::from_value(profile).unwrap();
                owner = Some(crate::agent::paired_client(&p).await.unwrap());
            }
        }
        let client = owner.unwrap();
        let devices = client.get("devices").await.unwrap();
        for changed_role in [false, true] {
            // Keep real TLS and token verification. Simulate the Windows
            // service state, the old binary, and a changed role on restart.
            let mut before = client.get("status").await.unwrap();
            assert_eq!(before["role"], "owner");
            before["service"] = "stopped".into();
            before["agentVersion"] = "1.2.0".into();
            let session = login(
                &host,
                port,
                &key,
                "fixture",
                &std::env::var("PW_TEST_PASS").unwrap(),
            )
            .unwrap();
            let runtime = tokio::runtime::Handle::current();
            let cert = client.fingerprint();
            let result = tokio::task::block_in_place(|| {
                let mut first = Some(before);
                upgrade::transaction(
                    &session,
                    api,
                    &cert,
                    &exe,
                    "owner",
                    &mut || {
                        if let Some(s) = first.take() {
                            return Ok(s);
                        }
                        let mut s = runtime.block_on(client.get("status")).unwrap();
                        s["service"] = "stopped".into();
                        if changed_role {
                            s["role"] = "viewer".into();
                        }
                        Ok(s)
                    },
                    &|_| {},
                )
            });
            if changed_role {
                assert_eq!(result.unwrap_err(), "SSH_UPGRADE_RESTORED");
            } else {
                result.unwrap();
            }
            assert_eq!(devices, client.get("devices").await.unwrap());
        }
    }
}
