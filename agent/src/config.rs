use super::*;
use std::io::{Read, Seek, SeekFrom};

pub fn safe(p: &Path) -> Result<()> {
    if let Ok(m) = p.symlink_metadata() {
        ensure!(!m.is_symlink(), "links not allowed");
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(m.file_attributes() & 0x400 == 0, "reparse point");
        }
    }
    Ok(())
}
pub fn decode(b: &[u8]) -> Result<Value> {
    if b.starts_with(&[255, 254]) || b.get(1) == Some(&0) {
        ensure!(b.len() % 2 == 0, "truncated UTF-16");
        let w = b
            .strip_prefix(&[255, 254])
            .unwrap_or(b)
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect::<Vec<_>>();
        Ok(serde_json::from_str(&String::from_utf16(&w)?)?)
    } else {
        Ok(serde_json::from_slice(
            b.strip_prefix(&[239, 187, 191]).unwrap_or(b),
        )?)
    }
}
fn validate(v: &Value) -> Result<()> {
    for (k, _) in FILES {
        ensure!(v[k].is_object(), "invalid {k}")
    }
    for k in ["udpPort", "tcpPort"] {
        ensure!(
            (1..=65535).contains(&v["configuration"][k].as_u64().unwrap_or_default()),
            "invalid {k}"
        )
    }
    let net = &v["configuration"];
    if let Some(value) = net.get("serverDiagnosticsUdpPort") {
        ensure!(
            value
                .as_u64()
                .is_some_and(|n| n == 0
                    || (n <= 65535 && value != &net["udpPort"] && value != &net["tcpPort"])),
            "invalid serverDiagnosticsUdpPort"
        );
    }
    ensure!(
        v["settings"]["serverName"].is_string()
            && v["event"]["track"].is_string()
            && v["event"]["sessions"].is_array()
            && v["entryList"]["entries"].is_array()
            && v["bop"]["entries"].is_array(),
        "missing required ACC fields"
    );
    let net = &v["configuration"];
    if let Some(value) = net.get("serverDiagnosticsUdpPort") {
        ensure!(
            value
                .as_u64()
                .is_some_and(|n| n == 0
                    || (n <= 65535 && value != &net["udpPort"] && value != &net["tcpPort"])),
            "invalid serverDiagnosticsUdpPort"
        );
    }
    ensure!(
        v["settings"]["centralEntryListPath"]
            .as_str()
            .unwrap_or("")
            .is_empty(),
        "external entry list paths unsupported"
    );
    Ok(())
}
pub fn read_cfg(root: &Path) -> Result<Value> {
    read_dir_cfg(&root.join("cfg"))
}
pub fn read_dir_cfg(dir: &Path) -> Result<Value> {
    safe(dir)?;
    let mut v = json!({});
    for (k, f) in FILES {
        let p = dir.join(f);
        safe(&p)?;
        if p.exists() {
            v[k] = decode(&fs::read(p)?)?
        }
    }
    ensure!(v["configuration"].is_object(), "no active configuration");
    Ok(v)
}
pub fn effective(root: &Path, v: &Value) -> Value {
    // Older profiles omit the optional diagnostics port. Only an explicit
    // zero disables a port already configured on the host.
    let mut payload = v.clone();
    if payload["configuration"].is_object()
        && payload["configuration"]
            .get("serverDiagnosticsUdpPort")
            .is_none()
    {
        if let Some(port) = read_cfg(root)
            .ok()
            .and_then(|cfg| cfg["configuration"]["serverDiagnosticsUdpPort"].as_u64())
        {
            payload["configuration"]["serverDiagnosticsUdpPort"] = json!(port);
        }
    }
    payload
}
pub fn stage(root: &Path, v: &Value) -> Result<()> {
    recover(root)?;
    validate(v)?;
    let next = root.join(".pitwall-pending");
    let tmp = root.join(".pitwall-staging");
    safe(&tmp)?;
    safe(&next)?;
    if tmp.exists() {
        fs::remove_dir_all(&tmp)?
    }
    fs::create_dir(&tmp)?;
    for (k, f) in FILES {
        let bytes: Vec<_> = std::iter::once(0xfeff)
            .chain(serde_json::to_string_pretty(&v[k])?.encode_utf16())
            .flat_map(u16::to_le_bytes)
            .collect();
        sync_write(&tmp.join(f), &bytes)?;
    }
    let saved = root.join(".pitwall-saved");
    if next.try_exists()? {
        fs::rename(&next, &saved)?
    }
    let result = fs::rename(tmp, next);
    recover(root)?;
    result?;
    Ok(())
}
fn copy_extra(src: &Path, to: &Path) -> Result<()> {
    for e in fs::read_dir(src)? {
        let p = e?.path();
        safe(&p)?;
        let dest = to.join(p.file_name().unwrap());
        if dest.exists() {
            continue;
        }
        if p.is_dir() {
            fs::create_dir(&dest)?;
            copy_extra(&p, &dest)?;
        } else {
            fs::copy(p, dest)?;
        }
    }
    Ok(())
}
fn sync_write(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    safe(path)?;
    let mut file = fs::File::create(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}
pub fn revision(root: &Path) -> Result<String> {
    let mut files = vec![];
    for name in ["cfg", ".pitwall-pending"] {
        let dir = root.join(name);
        safe(&dir)?;
        for (_, file) in FILES {
            let path = dir.join(file);
            safe(&path)?;
            files.push(if path.try_exists()? {
                hash(&fs::read(path)?)
            } else {
                String::new()
            })
        }
    }
    Ok(hash(files.join(":").as_bytes()))
}
pub fn swap(root: &Path, source: &str) -> Result<()> {
    ensure!(matches!(source, "pending" | "previous"), "invalid source");
    recover(root)?;
    let active = root.join("cfg");
    let next = root.join(format!(".pitwall-{source}"));
    let journal = root.join(".pitwall-switch");
    let tmp = root.join(".pitwall-intent");
    let undo = root.join(".pitwall-undo");
    let marker = root.join(".pitwall-untested");
    for p in [&active, &next, &undo, &marker, &tmp, &journal] {
        safe(p)?
    }
    ensure!(next.is_dir(), "no configuration available");
    if source == "pending" && active.exists() {
        copy_extra(&active, &next)?
    }
    let mode = if source == "previous" {
        "restore"
    } else if marker.exists() && root.join(".pitwall-previous").exists() {
        "replace"
    } else {
        "apply"
    };
    sync_write(&tmp, mode.as_bytes())?;
    fs::rename(tmp, &journal)?;
    let result = (|| -> Result<()> {
        if active.try_exists()? {
            fs::rename(&active, &undo)?;
        }
        fs::rename(next, &active)?;
        Ok(())
    })();
    recover(root)?;
    result
}
// A durable intent precedes both renames. The presence of the source distinguishes
// an uncommitted switch from one whose new directory is already active.
pub fn recover(root: &Path) -> Result<()> {
    let active = root.join("cfg");
    let undo = root.join(".pitwall-undo");
    let old = root.join(".pitwall-previous");
    let journal = root.join(".pitwall-switch");
    let marker = root.join(".pitwall-untested");
    let pending = root.join(".pitwall-pending");
    let saved = root.join(".pitwall-saved");
    for p in [&active, &undo, &old, &journal, &marker, &pending, &saved] {
        safe(p)?
    }
    if saved.try_exists()? {
        if pending.try_exists()? {
            fs::remove_dir_all(&saved)?
        } else {
            fs::rename(saved, &pending)?
        }
    }
    if journal.try_exists()? {
        let mode = fs::read_to_string(&journal)?;
        ensure!(
            matches!(mode.as_str(), "apply" | "replace" | "restore"),
            "invalid config journal"
        );
        let restoring = mode == "restore";
        // A completed restore can already have moved undo back to previous.
        let committed = active.try_exists()?
            && (if restoring {
                !old.try_exists()? || !undo.try_exists()? && !marker.try_exists()?
            } else {
                !pending.try_exists()?
            });
        if committed {
            if restoring {
                if marker.exists() {
                    fs::remove_file(&marker)?
                }
            } else {
                sync_write(&marker, b"pending verification")?
            }
            if undo.try_exists()? {
                if mode == "replace" {
                    fs::remove_dir_all(&undo)?
                } else {
                    if old.try_exists()? {
                        fs::remove_dir_all(&old)?
                    }
                    fs::rename(&undo, &old)?
                }
            }
        } else if !active.try_exists()? && undo.try_exists()? {
            fs::rename(&undo, &active)?
        }
        fs::remove_file(journal)?;
    }
    for p in [&undo, &old] {
        if !active.try_exists()? && p.try_exists()? {
            fs::rename(p, &active)?
        }
    }
    let exe = root.join("accServer.exe");
    let bak = root.join(".pitwall-accServer.bak");
    if !exe.exists() && bak.exists() {
        fs::rename(bak, exe)?
    }
    Ok(())
}
pub fn install(root: &Path, bytes: &[u8]) -> Result<()> {
    ensure!(hash(bytes) == PACKAGE, "unapproved package");
    let mut z = zip::ZipArchive::new(std::io::Cursor::new(bytes))?;
    let mut exe = Vec::new();
    z.by_name("accServer.exe")?.read_to_end(&mut exe)?;
    let p = root.join("accServer.exe");
    let tmp = root.join(".pitwall-accServer.new");
    let old = root.join(".pitwall-accServer.bak");
    for path in [&p, &tmp, &old] {
        safe(path)?
    }
    sync_write(&tmp, &exe)?;
    if p.exists() {
        if old.exists() {
            fs::remove_file(&old)?
        }
        fs::rename(&p, &old)?;
    }
    if let Err(e) = fs::rename(tmp, p) {
        recover(root)?;
        return Err(e.into());
    }
    Ok(())
}
pub fn results(root: &Path) -> Result<Vec<String>> {
    let dir = root.join("results");
    safe(&dir)?;
    let mut out = vec![];
    if dir.exists() {
        for item in fs::read_dir(dir)? {
            let item = item?;
            let name = item.file_name().to_string_lossy().into_owned();
            if name.ends_with(".json")
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                && safe(&item.path()).is_ok()
                && item.path().is_file()
            {
                out.push(name)
            }
        }
    }
    out.sort_unstable_by(|a, b| b.cmp(a));
    Ok(out)
}
pub fn logs(root: &Path) -> Result<String> {
    let mut out = String::new();
    for n in [
        "ACCServerService.out.log",
        "ACCServerService.err.log",
        "ACCServerService.wrapper.log",
    ] {
        let p = root.join(n);
        safe(&p)?;
        if let Ok(mut f) = fs::File::open(p) {
            let len = f.metadata()?.len();
            f.seek(SeekFrom::Start(len.saturating_sub(8192)))?;
            let mut b = vec![];
            f.take(8192).read_to_end(&mut b)?;
            for line in String::from_utf8_lossy(&b).lines() {
                if !["password", "/admin", "token"]
                    .iter()
                    .any(|k| line.to_lowercase().contains(k))
                {
                    out.push_str(line);
                    out.push('\n');
                }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn diagnostics_port_survives_old_profile() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let mut cfg = example();
        for port in [9231, 9232, 65536, -1] {
            cfg["configuration"]["serverDiagnosticsUdpPort"] = json!(port);
            assert!(stage(root, &cfg).is_err());
        }
        cfg["configuration"]["serverDiagnosticsUdpPort"] = json!(19732);
        stage(root, &cfg)?;
        swap(root, "pending")?;
        stage(root, &effective(root, &example()))?;
        assert_eq!(read_dir_cfg(&root.join(".pitwall-pending"))?, cfg);
        cfg["configuration"]["serverDiagnosticsUdpPort"] = json!(0);
        stage(root, &cfg)?;
        assert_eq!(read_dir_cfg(&root.join(".pitwall-pending"))?, cfg);
        Ok(())
    }
    fn example() -> Value {
        json!({"configuration":{"tcpPort":9232,"udpPort":9231},"settings":{"serverName":"香港 🇭🇰 / GT3","extra":5},"event":{"track":"monza","sessions":[]},"eventRules":{},"assistRules":{},"entryList":{"entries":[{"teamName":"车队","drivers":[{"lastName":"張"}]}]},"bop":{"entries":[]}})
    }
    #[test]
    fn swap_restore_and_unicode() -> Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        let mut v = example();
        stage(r, &v)?;
        swap(r, "pending")?;
        assert_eq!(read_cfg(r)?, v);
        assert_eq!(&fs::read(r.join("cfg/settings.json"))?[..2], &[255, 254]);
        fs::write(r.join("cfg/custom.txt"), "test")?;
        v["settings"]["serverName"] = json!("Next");
        stage(r, &v)?;
        assert_eq!(read_cfg(r)?, example());
        swap(r, "pending")?;
        assert_eq!(read_cfg(r)?, v);
        assert!(r.join("cfg/custom.txt").exists());
        swap(r, "previous")?;
        assert_eq!(read_cfg(r)?, example());
        Ok(())
    }
    #[test]
    fn invalid_and_interrupted() -> Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        let mut v = example();
        stage(r, &v)?;
        swap(r, "pending")?;
        v["configuration"]["tcpPort"] = json!(65536);
        assert!(stage(r, &v).is_err());
        fs::rename(r.join("cfg"), r.join(".pitwall-previous"))?;
        recover(r)?;
        assert_eq!(read_cfg(r)?, example());
        assert_eq!(decode(br#"{"key":1}"#)?, json!({"key":1}));
        assert!(decode(&[255, 254, 0]).is_err());
        Ok(())
    }
    #[test]
    fn recover_switch_phases() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let r = dir.path();
        stage(r, &example())?;
        swap(r, "pending")?;
        fs::remove_file(r.join(".pitwall-untested"))?;
        let mut updated = example();
        updated["settings"]["serverName"] = json!("new");
        stage(r, &updated)?;
        let before = revision(r)?;
        for commit in [false, true] {
            fs::write(r.join(".pitwall-switch"), "apply")?;
            fs::rename(r.join("cfg"), r.join(".pitwall-undo"))?;
            if commit {
                fs::rename(r.join(".pitwall-pending"), r.join("cfg"))?
            }
            recover(r)?;
            recover(r)?;
            assert_eq!(
                read_cfg(r)?,
                if commit { updated.clone() } else { example() }
            );
            assert_eq!(r.join(".pitwall-untested").exists(), commit);
        }
        assert_ne!(revision(r)?, before);
        swap(r, "previous")?;
        assert_eq!(read_cfg(r)?, example());
        Ok(())
    }
    #[test]
    fn package_allowlist() -> Result<()> {
        let d = tempfile::tempdir()?;
        let r = d.path();
        assert!(install(r, b"other").is_err());
        install(r, &fs::read("../acc-server.zip")?)?;
        assert!(r.join("accServer.exe").is_file());
        assert!(!r.join("VC_redist.x64.exe").exists());
        Ok(())
    }
    #[cfg(unix)]
    #[test]
    fn refuse_links() -> Result<()> {
        let d = tempfile::tempdir()?;
        std::os::unix::fs::symlink(d.path(), d.path().join("cfg"))?;
        assert!(read_cfg(d.path()).is_err());
        Ok(())
    }
}
