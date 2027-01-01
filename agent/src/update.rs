// WinSW runs the immutable launcher as the existing virtual service account.
// Only this fixed worker is replaceable. The launcher re-verifies every boot.
use super::*;
use ring::signature::{UnparsedPublicKey, ED25519};
use semver::Version;
use std::{
    io::Write,
    process::{Child, Command},
    sync::atomic::{AtomicBool, Ordering},
};

const BASE: &str = env!("CARGO_PKG_VERSION");
const EXIT_UPDATE: i32 = 42;
const LIMIT: usize = 32 * 1024 * 1024;
static WORKER: AtomicBool = AtomicBool::new(false);
static PENDING: AtomicBool = AtomicBool::new(false);
static UPLOAD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
pub fn enabled() -> bool {
    WORKER.load(Ordering::SeqCst)
}
pub fn pending() -> bool {
    PENDING.load(Ordering::SeqCst)
}

fn release<'a>(bytes: &'a [u8], key: &[u8], current: &str) -> Result<(String, &'a [u8])> {
    ensure!((66..=LIMIT).contains(&bytes.len()), "UPDATE_SIGNATURE");
    let (sig, body) = bytes.split_at(64);
    UnparsedPublicKey::new(&ED25519, key)
        .verify(body, sig)
        .map_err(|_| anyhow::anyhow!("UPDATE_SIGNATURE"))?;
    let pos = body
        .iter()
        .take(128)
        .position(|&c| c == b'\n')
        .ok_or_else(|| anyhow::anyhow!("UPDATE_SIGNATURE"))?;
    let version = std::str::from_utf8(&body[..pos])?
        .strip_prefix("PitWall-Agent-win64-v1 ")
        .ok_or_else(|| anyhow::anyhow!("UPDATE_SIGNATURE"))?;
    let image = &body[pos + 1..];
    ensure!(image.starts_with(b"MZ"), "UPDATE_SIGNATURE");
    ensure!(
        Version::parse(version)?
            .cmp_precedence(&Version::parse(current)?)
            .is_gt(),
        "UPDATE_VERSION"
    );
    Ok((version.to_string(), image))
}
fn verify<'a>(bytes: &'a [u8], current: &str) -> Result<(String, &'a [u8])> {
    let der = B64.decode(include_str!("../update-public.pem").lines().nth(1).unwrap())?;
    ensure!(der.len() == 44, "UPDATE_SIGNATURE");
    release(bytes, &der[12..], current)
}
fn idle(root: &Path) -> Result<()> {
    ensure!(service::state(root)? == "stopped", "UPDATE_RUNNING");
    #[cfg(windows)]
    {
        let mut sys = sysinfo::System::new();
        sys.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
        ensure!(
            !sys.processes()
                .values()
                .any(|p| p.name().eq_ignore_ascii_case("accServer.exe")),
            "UPDATE_RUNNING"
        );
    }
    Ok(())
}
fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    config::safe(path)?;
    let temp = path.with_extension("tmp");
    config::safe(&temp)?;
    if temp.try_exists()? {
        fs::remove_file(&temp)?;
    }
    let mut f = fs::File::create_new(&temp)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    drop(f);
    fs::rename(temp, path)?;
    Ok(())
}

pub async fn upload(State(app): State<Shared>, h: HeaderMap, body: axum::body::Body) -> Response {
    if h.get("x-pitwall-version")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<u32>().ok())
        != Some(VERSION)
    {
        return StatusCode::UPGRADE_REQUIRED.into_response();
    }
    if !enabled()
        || !app
            .device(&h)
            .is_ok_and(|actor| actor.allow("agent/update"))
    {
        return StatusCode::FORBIDDEN.into_response();
    }
    let Ok(_guard) = UPLOAD.try_lock() else {
        return StatusCode::LOCKED.into_response();
    };
    let Ok(Ok(bytes)) =
        tokio::time::timeout(Duration::from_secs(70), axum::body::to_bytes(body, LIMIT)).await
    else {
        return StatusCode::PAYLOAD_TOO_LARGE.into_response();
    };
    let result = tokio::task::spawn_blocking(move || -> Result<String> {
        let (target, _) = verify(&bytes, BASE)?;
        let _lock = app.write.try_lock().map_err(|_| anyhow::anyhow!("busy"))?;
        ensure!(!pending(), "busy");
        idle(&app.root)?;
        let mut db = app.db()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        let actor = app.device(&h)?;
        ensure!(actor.allow("agent/update"), "forbidden");
        ensure!(
            !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM jobs WHERE status='running')",
                [],
                |r| r.get::<_, bool>(0)
            )?,
            "busy"
        );
        save(&app.data.join("runtime/next.pwu"), &bytes)?;
        tx.execute(
            "INSERT INTO audit(actor,event,subject) VALUES(?1,'agent.update',?2)",
            params![actor.id, target],
        )?;
        tx.commit()?;
        PENDING.store(true, Ordering::SeqCst);
        Ok(target)
    })
    .await;
    match result {
        Ok(Ok(target)) => Json(json!({"target":target})).into_response(),
        Ok(Err(e)) => match e.to_string().as_str() {
            "busy" => StatusCode::LOCKED.into_response(),
            "forbidden" | "unauthorized" => StatusCode::FORBIDDEN.into_response(),
            code @ ("UPDATE_RUNNING" | "UPDATE_VERSION" | "UPDATE_SIGNATURE") => {
                (StatusCode::BAD_REQUEST, code.to_owned()).into_response()
            }
            _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
        },
        _ => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}

pub async fn ready(data: &Path) -> Result<()> {
    let dir = data.join("runtime");
    WORKER.store(true, Ordering::SeqCst);
    if dir.join("trial").try_exists()? {
        save(&dir.join("ready"), BASE.as_bytes())?;
        for _ in 0..300 {
            if !dir.join("trial").try_exists()? {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        anyhow::bail!("update commit timeout")
    }
    Ok(())
}
pub async fn restart() {
    while !pending() {
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
    // Let the authenticated HTTP acknowledgement flush before dropping WSS.
    tokio::time::sleep(Duration::from_millis(800)).await;
    std::process::exit(EXIT_UPDATE);
}

const FILES_TO_SAVE: &[&str] = &[
    "agent.db",
    "agent.db-wal",
    "agent.db-shm",
    "agent.db-journal",
    "invites.key",
    "cert.der",
    "key.der",
];
fn copy_state(src: &Path, dest: &Path) -> Result<()> {
    ensure!(src.join("agent.db").is_file(), "missing database");
    for name in FILES_TO_SAVE {
        let from = src.join(name);
        let to = dest.join(name);
        config::safe(&from)?;
        config::safe(&to)?;
        if from.try_exists()? {
            fs::copy(from, to)?;
        } else if to.try_exists()? {
            fs::remove_file(to)?;
        }
    }
    Ok(())
}
fn recover(data: &Path, dir: &Path) -> Result<()> {
    let marker = dir.join("trial");
    if marker.try_exists()? {
        let active = dir.join("active.pwu");
        if !active.try_exists()? || hash(&fs::read(active)?) != fs::read_to_string(&marker)? {
            copy_state(&dir.join("backup"), data)?;
        }
        fs::remove_file(marker)?;
    }
    Ok(())
}

fn launch(dir: &Path, args: &[String], image: &[u8]) -> Result<Child> {
    let exe = dir.join("ACCPitWallAgent.exe");
    save(&exe, image)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&exe, fs::Permissions::from_mode(0o700))?;
    }
    Ok(Command::new(exe).arg("worker").args(args).spawn()?)
}
fn trial(data: &Path, dir: &Path, args: &[String], current: &str) -> Result<(Child, String)> {
    let next = dir.join("next.pwu");
    let bytes = fs::read(&next)?;
    let (target, image) = verify(&bytes, current)?;
    idle(Path::new(&args[1]))?;
    let backup = dir.join("backup");
    config::safe(&backup)?;
    fs::create_dir_all(&backup)?;
    copy_state(data, &backup)?;
    let ready = dir.join("ready");
    if ready.try_exists()? {
        fs::remove_file(&ready)?;
    }
    save(&dir.join("trial"), hash(&bytes).as_bytes())?;
    let mut child = launch(dir, args, image)?;
    let commit = (|| -> Result<()> {
        for _ in 0..200 {
            ensure!(child.try_wait()?.is_none(), "new worker exited");
            if ready.try_exists()? {
                ensure!(
                    fs::read_to_string(&ready)? == target,
                    "unexpected worker version"
                );
                save(&dir.join("active.pwu"), &bytes)?;
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
        anyhow::bail!("new worker timeout")
    })();
    if let Err(e) = commit {
        let _ = child.kill();
        child.wait()?;
        return Err(e);
    }
    fs::remove_file(dir.join("trial"))?;
    let _ = fs::remove_file(next);
    Ok((child, target))
}
pub fn supervise(args: &[String]) -> Result<()> {
    ensure!(args.len() == 3, "missing service arguments");
    let data = Path::new(&args[0]);
    let dir = data.join("runtime");
    config::safe(&dir)?;
    fs::create_dir_all(&dir)?;
    let lock = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(dir.join("launcher.lock"))?;
    lock.try_lock()
        .map_err(|_| anyhow::anyhow!("launcher already running"))?;
    let start = || -> Result<(Child, String)> {
        recover(data, &dir)?;
        let active = dir.join("active.pwu");
        if active.try_exists()? {
            let bytes = fs::read(active)?;
            let (version, image) = verify(&bytes, BASE)?;
            Ok((launch(&dir, args, image)?, version))
        } else {
            Ok((
                launch(&dir, args, &fs::read(std::env::current_exe()?)?)?,
                BASE.to_string(),
            ))
        }
    };
    let (mut child, mut current) = start()?;
    loop {
        let status = child.wait()?;
        if status.code() != Some(EXIT_UPDATE) {
            ensure!(status.success(), "worker exited: {status}");
            return Ok(());
        }
        (child, current) = trial(data, &dir, args, &current).or_else(|e| {
            eprintln!("Agent update failed: {e}");
            start()
        })?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ring::signature::{Ed25519KeyPair, KeyPair};
    #[test]
    fn only_signed_strictly_newer_windows_packages() {
        let pair = Ed25519KeyPair::from_seed_unchecked(&[7; 32]).unwrap();
        let key = pair.public_key().as_ref();
        let body = b"PitWall-Agent-win64-v1 1.2.10\nMZfixture";
        let mut bytes = [pair.sign(body).as_ref(), body].concat();
        assert_eq!(release(&bytes, key, "1.2.9").unwrap().0, "1.2.10");
        for version in ["1.2.10", "1.2.10+other", "2.0.0"] {
            assert!(release(&bytes, key, version).is_err());
        }
        assert!(verify(&bytes, "1.2.9").is_err());
        *bytes.last_mut().unwrap() ^= 1;
        assert!(release(&bytes, key, "1.2.9").is_err());
        assert!(release(&bytes[..30], key, "1.2.9").is_err());
    }
    #[test]
    fn owner_only() {
        for role in ["admin", "viewer", "owner"] {
            let device = access::Device {
                id: "test".into(),
                role: role.into(),
            };
            assert_eq!(device.allow("agent/update"), role == "owner");
        }
    }
    #[test]
    fn interrupted_trial_restores_only_uncommitted_state() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let data = tmp.path();
        let dir = data.join("runtime");
        fs::create_dir_all(dir.join("backup"))?;
        fs::write(data.join("agent.db"), "before")?;
        copy_state(data, &dir.join("backup"))?;
        for committed in [false, true] {
            save(&dir.join("trial"), hash(b"release").as_bytes())?;
            fs::write(data.join("agent.db"), "after")?;
            if committed {
                save(&dir.join("active.pwu"), b"release")?;
            }
            recover(data, &dir)?;
            assert_eq!(
                fs::read_to_string(data.join("agent.db"))?,
                if committed { "after" } else { "before" }
            );
            assert!(!dir.join("trial").exists());
        }
        Ok(())
    }
}
