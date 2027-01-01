use super::*;
#[cfg(windows)]
fn open(root: &Path, control: bool) -> Result<windows_service::service::Service> {
    use windows_service::{
        service::ServiceAccess as A,
        service_manager::{ServiceManager, ServiceManagerAccess},
    };
    let mgr = ServiceManager::local_computer(None::<&str>, ServiceManagerAccess::CONNECT)?;
    let mut rights = A::QUERY_STATUS | A::QUERY_CONFIG;
    if control {
        rights |= A::START | A::STOP
    }
    let svc = mgr.open_service("ACCPitWallServer", rights)?;
    let cfg = svc.query_config()?;
    let path = cfg.executable_path.to_string_lossy();
    ensure!(
        Path::new(path.trim_matches('"')).canonicalize()?
            == root.join("ACCServerService.exe").canonicalize()?,
        "service path mismatch"
    );
    Ok(svc)
}
#[cfg(windows)]
pub fn state(root: &Path) -> Result<String> {
    use windows_service::service::ServiceState::*;
    Ok(match open(root, false)?.query_status()?.current_state {
        Running => "running",
        Stopped => "stopped",
        _ => "transition",
    }
    .into())
}
#[cfg(windows)]
pub fn set(root: &Path, start: bool) -> Result<()> {
    let svc = open(root, true)?;
    let target = if start { "running" } else { "stopped" };
    if state(root)? == target && (!start || ready(root)) {
        return Ok(());
    }
    if start {
        ensure!(root.join("accServer.exe").is_file(), "install ACC first");
        svc.start::<&str>(&[])?
    } else {
        svc.stop()?;
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(500));
        if state(root)? == target {
            if start {
                if !ready(root) {
                    continue;
                }
                std::thread::sleep(Duration::from_secs(2));
                ensure!(state(root)? == target && ready(root), "early server exit")
            }
            return Ok(());
        }
    }
    anyhow::bail!("service timeout")
}
#[cfg(not(windows))]
pub fn state(_: &Path) -> Result<String> {
    Ok("unsupported".into())
}
#[cfg(not(windows))]
pub fn set(_: &Path, _: bool) -> Result<()> {
    anyhow::bail!("Windows service required")
}

pub fn run(root: &Path, action: &str, payload: &Value, data: &Path) -> Result<()> {
    manage(root, action, payload, data, state, set)
}
fn manage(
    root: &Path,
    action: &str,
    payload: &Value,
    data: &Path,
    state: impl Fn(&Path) -> Result<String>,
    set: impl Fn(&Path, bool) -> Result<()>,
) -> Result<()> {
    let current = state(root)?;
    let untested = root.join(".pitwall-untested");
    config::safe(&untested)?;
    ensure!(
        matches!(&*current, "running" | "stopped"),
        "service unavailable or transitioning"
    );
    match action {
        "config" => {
            config::stage(root, payload)?;
            if current == "stopped" {
                config::swap(root, "pending")?;
            }
            return Ok(());
        }
        "stop" => return set(root, false),
        "restore" => {
            ensure!(current == "stopped", "stop ACC first");
            ensure!(
                !root.join(".pitwall-pending").exists(),
                "discard pending first"
            );
            config::swap(root, "previous")?;
            if untested.exists() {
                fs::remove_file(untested)?
            }
            return Ok(());
        }
        "discard" => {
            let p = root.join(".pitwall-pending");
            config::safe(&p)?;
            fs::remove_dir_all(p)?;
            return Ok(());
        }
        "packages" => {
            ensure!(current == "stopped", "stop ACC first");
            return config::install(root, &fs::read(data.join("upload"))?);
        }
        "restart" => {
            ensure!(current == "running", "server no longer running");
            set(root, false)?
        }
        "start" => ensure!(current == "stopped", "already running"),
        _ => anyhow::bail!("unsupported operation"),
    }
    let pending = root.join(".pitwall-pending").exists();
    if pending {
        config::swap(root, "pending")?;
    }
    if let Err(e) = set(root, true) {
        if untested.exists() && state(root)? == "running" {
            set(root, false)?;
        }
        if untested.exists() && state(root)? == "stopped" && root.join(".pitwall-previous").exists()
        {
            config::swap(root, "previous")?;
            anyhow::bail!("{e}, previous configuration restored")
        }
        return Err(e);
    }
    if untested.exists() {
        fs::remove_file(untested)?
    }
    Ok(())
}

#[cfg(windows)]
pub fn metrics() -> Value {
    use sysinfo::System;
    static SYSTEM: std::sync::LazyLock<Mutex<System>> =
        std::sync::LazyLock::new(|| Mutex::new(System::new()));
    let mut system = SYSTEM.lock().unwrap();
    system.refresh_cpu_usage();
    system.refresh_memory();
    json!({"cpu":system.global_cpu_usage().round(),"usedMB":system.used_memory()/1048576,"totalMB":system.total_memory()/1048576,"uptime":System::uptime()})
}
#[cfg(not(windows))]
pub fn metrics() -> Value {
    Value::Null
}

#[test]
fn simulated_service_recovery() -> Result<()> {
    use std::cell::Cell;
    let tmp = tempfile::tempdir()?;
    let root = tmp.path();
    let running = Cell::new(false);
    let fail = Cell::new(false);
    let call = |action: &str, v: &Value| {
        manage(
            root,
            action,
            v,
            root,
            |_| Ok(if running.get() { "running" } else { "stopped" }.to_owned()),
            |_, start| {
                ensure!(!(fail.get() && start), "simulated start failure");
                running.set(start);
                Ok(())
            },
        )
    };
    let mut cfg = json!({"configuration":{"tcpPort":9232,"udpPort":9231},"settings":{"serverName":"one"},"event":{"track":"monza","sessions":[]},"eventRules":{},"assistRules":{},"entryList":{"entries":[]},"bop":{"entries":[]}});
    call("config", &cfg)?;
    call("start", &Value::Null)?;
    cfg["settings"]["serverName"] = json!("two");
    call("config", &cfg)?;
    assert_eq!(config::read_cfg(root)?["settings"]["serverName"], "one");
    assert!(running.get());
    call("restart", &Value::Null)?;
    assert_eq!(config::read_cfg(root)?, cfg);
    fail.set(true);
    cfg["settings"]["serverName"] = json!("broken");
    call("config", &cfg)?;
    assert!(call("restart", &Value::Null).is_err());
    assert!(!running.get());
    assert_eq!(config::read_cfg(root)?["settings"]["serverName"], "two");
    call("config", &cfg)?;
    cfg["settings"]["serverName"] = json!("also broken");
    call("config", &cfg)?;
    assert!(call("start", &Value::Null).is_err());
    assert_eq!(config::read_cfg(root)?["settings"]["serverName"], "two");
    Ok(())
}

// The service account may only see the Toolhelp snapshot of another account's
// process. Never accept a conflicting executable path. Readiness additionally
// requires both configured sockets to belong to this exact child PID.
#[cfg(any(windows, test))]
fn matches_child(
    parent_matches: bool,
    name: &std::ffi::OsStr,
    exe: Option<&Path>,
    expected: &Path,
) -> bool {
    parent_matches
        && name.eq_ignore_ascii_case("accServer.exe")
        && exe.is_none_or(|p| p.canonicalize().is_ok_and(|actual| actual == expected))
}

#[test]
fn acc_child_with_limited_process_access() -> Result<()> {
    let d = tempfile::tempdir()?;
    let expected = d.path().join("accServer.exe");
    fs::write(&expected, b"test")?;
    let path = expected.canonicalize()?;
    let name = std::ffi::OsStr::new("ACCSERVER.EXE");
    assert!(matches_child(true, name, None, &path));
    assert!(matches_child(true, name, Some(&expected), &path));
    assert!(!matches_child(true, name, Some(d.path()), &path));
    assert!(!matches_child(false, name, None, &path));
    assert!(!matches_child(true, "other.exe".as_ref(), None, &path));
    Ok(())
}

#[cfg(windows)]
pub fn process(root: &Path) -> Result<Value> {
    use std::os::windows::process::CommandExt;
    use sysinfo::{Pid, ProcessesToUpdate, System};
    let status = open(root, false)?.query_status()?;
    let wrapper = status
        .process_id
        .ok_or_else(|| anyhow::anyhow!("no service PID"))?;
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::All, true);
    let expected = root.join("accServer.exe").canonicalize()?;
    let wrapper = Pid::from_u32(wrapper);
    let host_exe = std::env::current_exe()?.canonicalize()?;
    let host = sys
        .processes()
        .values()
        .find(|p| {
            p.parent() == Some(wrapper)
                && p.name().eq_ignore_ascii_case("ACCPitWallAgent.exe")
                && p.exe()
                    .is_none_or(|path| path.canonicalize().is_ok_and(|path| path == host_exe))
        })
        .map(|p| p.pid());
    let process = sys.processes().values().find(|p| {
        matches_child(
            p.parent() == Some(wrapper) || host.is_some_and(|pid| p.parent() == Some(pid)),
            p.name(),
            p.exe(),
            &expected,
        )
    });
    let Some(p) = process else {
        return Ok(json!({"process":false,"ready":false}));
    };
    let pid = p.pid().to_string();
    let cfg = config::read_cfg(root)?;
    let tcp = cfg["configuration"]["tcpPort"].as_u64().unwrap_or_default();
    let udp = cfg["configuration"]["udpPort"].as_u64().unwrap_or_default();
    let tool = PathBuf::from(
        std::env::var_os("SystemRoot").ok_or_else(|| anyhow::anyhow!("missing SystemRoot"))?,
    )
    .join("System32/netstat.exe");
    // Drain the pipe concurrently so a large socket table cannot stall the child.
    let mut command = std::process::Command::new(tool)
        .args(["-ano"])
        .creation_flags(0x08000000)
        .stdout(std::process::Stdio::piped())
        .spawn()?;
    let mut pipe = command.stdout.take().unwrap();
    let reader = std::thread::spawn(move || {
        let mut output = Vec::new();
        std::io::Read::read_to_end(&mut pipe, &mut output)?;
        Ok::<_, std::io::Error>(output)
    });
    let deadline = std::time::Instant::now() + Duration::from_secs(3);
    let status = loop {
        if let Some(status) = command.try_wait()? {
            break status;
        }
        if std::time::Instant::now() >= deadline {
            let _ = command.kill();
            let _ = command.wait();
            anyhow::bail!("local socket inspection timeout")
        }
        std::thread::sleep(Duration::from_millis(25));
    };
    ensure!(status.success(), "local socket inspection failed");
    let output = reader
        .join()
        .map_err(|_| anyhow::anyhow!("socket reader stopped"))??;
    let table = String::from_utf8_lossy(&output);
    let ready = ports_bound(&table, &pid, tcp, udp);
    Ok(
        json!({"process":true,"consoleHost":p.parent()==host,"pid":pid,"startedAt":p.start_time().saturating_mul(1000),"ready":ready,"pathVerified":p.exe().is_some(),"lobby":"unknown"}),
    )
}
#[cfg(any(windows, test))]
fn ports_bound(table: &str, pid: &str, tcp: u64, udp: u64) -> bool {
    let bound = |kind: &str, port: u64| {
        table.lines().any(|line| {
            let f: Vec<_> = line.split_whitespace().collect();
            f.len() >= 4
                && f[0] == kind
                && f[1].ends_with(&format!(":{port}"))
                && f.last() == Some(&pid)
                && (kind == "UDP" || f[2].ends_with(":0"))
        })
    };
    tcp > 0 && udp > 0 && bound("TCP", tcp) && bound("UDP", udp)
}
#[test]
fn matching_ports_must_belong_to_acc() {
    let table = " TCP 0.0.0.0:9232 0.0.0.0:0 LISTENING 873
 UDP [::]:9231 *:* 873
 UDP 0.0.0.0:9230 *:* 38";
    assert!(ports_bound(table, "873", 9232, 9231));
    assert!(!ports_bound(table, "873", 9232, 9230));
    assert!(!ports_bound(table, "38", 9232, 9230));
    assert!(!ports_bound(table, "873", 932, 9231));
}
#[cfg(not(windows))]
pub fn process(_: &Path) -> Result<Value> {
    Ok(Value::Null)
}
pub fn ready(root: &Path) -> bool {
    process(root).is_ok_and(|v| v["ready"] == true)
}
