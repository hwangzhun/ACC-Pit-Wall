use pitwall_client::Client;
use serde_json::json;
use std::{
    path::Path,
    process::{Child, Command},
    time::Duration,
};
struct Server(Child);
impl Drop for Server {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}
fn cmd(p: &Path, op: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_ACCPitWallAgent"));
    c.arg(op).arg(p);
    c
}
fn pair(p: &Path) -> String {
    let r = cmd(p, "pair").output().unwrap();
    assert!(r.status.success());
    String::from_utf8(r.stdout).unwrap().trim().into()
}
#[tokio::test]
async fn live() -> anyhow::Result<()> {
    let data = tempfile::tempdir()?;
    let root = tempfile::tempdir()?;
    let d = data.path();
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    assert!(cmd(d, "init").status()?.success());
    let start = || {
        Server(
            cmd(d, "serve")
                .arg(root.path())
                .arg(format!("127.0.0.1:{port}"))
                .spawn()
                .unwrap(),
        )
    };
    let server = start();
    let bundle = pair(d);
    let (cert, code) = bundle.split_once('.').unwrap();
    let new = |token: String| Client::new("127.0.0.1", port, cert, token);
    let anon = new(String::new()).await?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(anon.get("status").await.is_err());
    let other = tempfile::tempdir()?;
    assert!(cmd(other.path(), "init").status()?.success());
    let wrong = Client::new(
        "127.0.0.1",
        port,
        pair(other.path()).split_once('.').unwrap().0,
        String::new(),
    )
    .await?;
    assert!(wrong.get("health").await.is_err());
    let v = anon.pair(code).await?;
    assert!(anon.pair(code).await.is_err());
    let c = new(v["token"].as_str().unwrap().into()).await?;
    let snap = c.get("status").await?;
    assert_eq!(snap["version"], 2);
    assert_eq!(snap["role"], "owner");
    let mut clients = vec![];
    for _ in 0..2 {
        let bundle = pair(d);
        let (_, code) = bundle.split_once('.').unwrap();
        let auth = anon.pair(code).await?;
        let client = new(auth["token"].as_str().unwrap().to_string()).await?;
        assert_eq!(client.get("status").await?["role"], "viewer");
        assert!(client
            .get("config")
            .await
            .unwrap_err()
            .to_string()
            .contains("403"));
        clients.push((auth["id"].clone(), client));
    }
    c.submit(
        "devices/change",
        "change",
        &json!({"id":clients[0].0,"role":"admin"}),
    )
    .await?;
    assert_eq!(clients[0].1.get("status").await?["role"], "admin");
    assert!(clients[0].1.get("devices").await.is_err());
    assert!(clients[0].1.get("packages/offset").await.is_err());
    assert_eq!(c.get("devices").await?.as_array().unwrap().len(), 3);
    assert_eq!(c.get("audit").await?[0]["action"], "admin");
    std::fs::write(root.path().join("ACCServerService.out.log"), "first\n")?;
    let watch_two = |client: Client, role: &'static str| {
        tokio::spawn(async move {
            let count = std::sync::atomic::AtomicUsize::new(0);
            let _ = client
                .watch(|s| {
                    assert_eq!(s["role"], role);
                    if role == "viewer" {
                        assert_eq!(s["logs"], "");
                        assert_eq!(s["jobs"], json!([]))
                    }
                    count.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if count.load(std::sync::atomic::Ordering::Relaxed) >= 2 {
                        assert!(s["rtt"].is_number());
                        if role != "viewer" {
                            assert!(s["logs"].as_str().unwrap().contains("first"))
                        }
                        anyhow::bail!("finished")
                    }
                    Ok(())
                })
                .await;
            count.load(std::sync::atomic::Ordering::Relaxed)
        })
    };
    let (removed, observer) = clients.pop().unwrap();
    let a = watch_two(observer, "viewer");
    let b = watch_two(clients.pop().unwrap().1, "admin");
    let owner = new(v["token"].as_str().unwrap().into()).await?;
    let z = watch_two(owner, "owner");
    tokio::time::timeout(Duration::from_secs(12), async {
        assert_eq!(a.await.unwrap(), 2);
        assert_eq!(b.await.unwrap(), 2);
        assert_eq!(z.await.unwrap(), 2)
    })
    .await?;
    let bundle = pair(d);
    let auth = anon.pair(bundle.split_once('.').unwrap().1).await?;
    c.submit(
        "devices/change",
        "change",
        &json!({"id":auth["id"],"role":"admin"}),
    )
    .await?;
    let listener = new(auth["token"].as_str().unwrap().into()).await?;
    let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel();
    let stream = tokio::spawn(async move {
        listener
            .watch(|snapshot| {
                tx.send((snapshot["role"].clone(), snapshot["logs"].clone()))?;
                Ok(())
            })
            .await
    });
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(5), rx.recv()).await?,
        Some((json!("admin"), json!("first\n")))
    );
    c.submit(
        "devices/change",
        "change",
        &json!({"id":auth["id"],"role":"viewer"}),
    )
    .await?;
    assert_eq!(
        tokio::time::timeout(Duration::from_secs(8), rx.recv()).await?,
        Some((json!("viewer"), json!("")))
    );
    c.submit(
        "devices/change",
        "change",
        &json!({"id":auth["id"],"role":"revoke"}),
    )
    .await?;
    let denied = tokio::time::timeout(Duration::from_secs(8), stream)
        .await??
        .unwrap_err();
    assert_eq!(denied.to_string(), "HTTP_401 unauthorized");
    assert_eq!(rx.recv().await, None);
    c.submit(
        "devices/change",
        "change",
        &json!({"id":removed,"role":"revoke"}),
    )
    .await?;
    let received = tokio::time::timeout(
        Duration::from_secs(3),
        c.watch(|s| {
            assert_eq!(s["version"], 2);
            Err(anyhow::anyhow!("received"))
        }),
    )
    .await?
    .unwrap_err();
    assert_eq!(received.to_string(), "received");
    let cancelled = uuid::Uuid::new_v4().to_string();
    let intent = json!({"id":cancelled});
    let resolved = c.submit("resolve", "resolve", &intent).await?;
    assert_eq!(resolved[0]["action"], "cancelled");
    assert_eq!(resolved, c.submit("resolve", "resolve", &intent).await?);
    assert!(c
        .submit(
            "server/restart",
            &cancelled,
            &json!({"revision":snap["revision"]})
        )
        .await
        .unwrap_err()
        .to_string()
        .contains("HTTP_409"));
    assert_eq!(c.get(&format!("jobs/{cancelled}")).await?, resolved);
    let id = uuid::Uuid::new_v4().to_string();
    let result = c.submit("config", &id, &json!({})).await?;
    assert_eq!(result[0]["status"], "failed");
    assert_eq!(result[0]["detail"], "REVISION_CONFLICT");
    assert_eq!(result[0]["actor"], v["id"]);
    assert!(result[0]["ended"].is_number());
    assert_eq!(result, c.submit("config", &id, &json!({})).await?);
    assert!(c.submit("server/start", &id, &json!({})).await.is_err());
    assert!(c.upload(b"invalid", |_| {}).await.is_err());
    let package = std::fs::read("../acc-server.zip")?;
    std::fs::write(d.join("upload"), &package[..1024 * 1024])?;
    let progress = std::cell::RefCell::new(vec![]);
    c.upload(&package, |n| progress.borrow_mut().push(n))
        .await?;
    assert_eq!(std::fs::read(d.join("upload"))?, package);
    assert!(*progress.borrow().first().unwrap() > 7);
    std::fs::write(d.join("upload"), b"damaged")?;
    c.upload(&package, |_| {}).await?;
    assert_eq!(std::fs::read(d.join("upload"))?, package);
    let results = root.path().join("results");
    std::fs::create_dir(&results)?;
    std::fs::write(results.join("260101_120000_R.json"), b"{}")?;
    std::fs::write(results.join("partial.json"), b"{")?;
    tokio::time::sleep(Duration::from_millis(2100)).await;
    assert_eq!(c.get("results").await?, json!(["260101_120000_R.json"]));
    assert_eq!(c.get("results/260101_120000_R.json").await?, json!("e30="));
    assert!(c.get("results/notfound.json").await.is_err());
    drop(server);
    assert!(c.get("status").await.is_err());
    let _again = start();
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(c.get(&format!("jobs/{id}")).await?, result);
    assert!(cmd(d, "revoke")
        .arg(v["id"].as_str().unwrap())
        .status()?
        .success());
    assert!(c.get("status").await.is_err());
    Ok(())
}

#[test]
fn legacy_database_and_reconciliation() -> anyhow::Result<()> {
    let data = tempfile::tempdir()?;
    let root = tempfile::tempdir()?;
    let d = data.path();
    let db = rusqlite::Connection::open(d.join("agent.db"))?;
    db.execute_batch("CREATE TABLE devices(id TEXT PRIMARY KEY,token TEXT UNIQUE);
        CREATE TABLE jobs(id TEXT PRIMARY KEY,action TEXT,digest TEXT,status TEXT,detail TEXT);
        INSERT INTO devices VALUES('legacy-device','fixture');
        INSERT INTO jobs VALUES('one','restart','','running',''),('two','discard','','running','');")?;
    assert!(cmd(d, "init").status()?.success());
    assert_eq!(
        db.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))?,
        4
    );
    let role = || db.query_row("SELECT role FROM devices", [], |r| r.get::<_, String>(0));
    assert_eq!(role()?, "viewer");
    assert!(cmd(d, "role")
        .args(["legacy-device", "owner"])
        .status()?
        .success());
    assert_eq!(role()?, "owner");
    let _server = Server(
        cmd(d, "serve")
            .arg(root.path())
            .arg("127.0.0.1:0")
            .spawn()?,
    );
    for _ in 0..100 {
        if !db.query_row(
            "SELECT EXISTS(SELECT 1 FROM jobs WHERE status='running')",
            [],
            |r| r.get::<_, bool>(0),
        )? {
            break;
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    let status = |id| {
        db.query_row(
            "SELECT status FROM jobs WHERE id=?1 AND ended IS NOT NULL",
            [id],
            |r| r.get::<_, String>(0),
        )
    };
    assert_eq!(status("one")?, "interrupted");
    assert_eq!(status("two")?, "done");
    assert!(cmd(d, "reset-devices").status()?.success());
    assert_eq!(
        db.query_row("SELECT count(*) FROM devices", [], |r| r.get::<_, usize>(0))?,
        0
    );
    assert_eq!(
        db.query_row("SELECT count(*) FROM jobs", [], |r| r.get::<_, usize>(0))?,
        2
    );
    Ok(())
}

#[tokio::test]
async fn reusable_invitations() -> anyhow::Result<()> {
    let data = tempfile::tempdir()?;
    let root = tempfile::tempdir()?;
    let d = data.path();
    let port = std::net::TcpListener::bind("127.0.0.1:0")?
        .local_addr()?
        .port();
    assert!(cmd(d, "init").status()?.success());
    let start = || {
        Server(
            cmd(d, "serve")
                .arg(root.path())
                .arg(format!("127.0.0.1:{port}"))
                .spawn()
                .unwrap(),
        )
    };
    let server = start();
    let bundle = pair(d);
    let (cert, code) = bundle.split_once('.').unwrap();
    let new = |token: String| Client::new("127.0.0.1", port, cert, token);
    let anon = new(String::new()).await?;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let owner = new(anon.pair(code).await?["token"].as_str().unwrap().into()).await?;
    let create = |role: &str, quota: i32| json!({"action":"create","name":"team","role":role,"ttl":0,"quota":quota});
    assert!(owner
        .submit("invites", "i", &create("owner", 0))
        .await
        .is_err());
    let id = owner.submit("invites", "i", &create("viewer", 0)).await?["id"].clone();
    let op = |action: &str| json!({"id":id,"action":action});
    let copy = op("copy");
    let key = owner.submit("invites", "i", &copy).await?["code"]
        .as_str()
        .unwrap()
        .to_owned();
    let a = anon.pair_named(&key, "Laptop").await?;
    let viewer = new(a["token"].as_str().unwrap().into()).await?;
    assert_eq!(viewer.get("status").await?["role"], "viewer");
    assert!(viewer.get("invites").await.is_err());
    assert!(viewer.submit("invites", "i", &copy).await.is_err());
    assert_eq!(owner.get("devices").await?[1]["name"], "Laptop");
    owner.submit("invites", "i", &op("pause")).await?;
    assert!(anon.pair(&key).await.is_err());
    viewer.get("status").await?;
    owner.submit("invites", "i", &op("resume")).await?;
    drop(server);
    let _server = start();
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(owner.submit("invites", "i", &copy).await?["code"], key);
    let b = anon.pair(&key).await?;
    assert_ne!(a["token"], b["token"]);
    assert_eq!(owner.get("invites").await?[0]["uses"], 2);
    for path in ["invites", "devices", "audit"] {
        assert!(!owner.get(path).await?.to_string().contains(&key));
    }
    owner.submit("invites", "i", &op("rotate")).await?;
    assert!(anon.pair(&key).await.is_err());
    let rotated = owner.submit("invites", "i", &copy).await?;
    anon.pair(rotated["code"].as_str().unwrap()).await?;
    owner.submit("invites", "i", &op("revoke")).await?;
    assert!(anon.pair(rotated["code"].as_str().unwrap()).await.is_err());
    viewer.get("status").await?;
    owner.submit("invites", "i", &op("revokeDevices")).await?;
    assert!(viewer.get("status").await.is_err());
    let limited = owner.submit("invites", "i", &create("admin", 1)).await?;
    let shared = owner
        .submit("invites", "i", &json!({"action":"copy","id":limited["id"]}))
        .await?;
    let code = shared["code"].as_str().unwrap();
    let (x, y) = tokio::join!(anon.pair(code), anon.pair(code));
    assert_ne!(x.is_ok(), y.is_ok());
    let admin = new(x.or(y)?["token"].as_str().unwrap().into()).await?;
    assert_eq!(admin.get("status").await?["role"], "admin");
    assert!(admin
        .submit("invites", "i", &create("viewer", 0))
        .await
        .is_err());
    let timed = owner
        .submit(
            "invites",
            "i",
            &json!({"action":"create","name":"short","ttl":60,"quota":0,"role":"viewer"}),
        )
        .await?;
    let short = owner
        .submit("invites", "i", &json!({"action":"copy","id":timed["id"]}))
        .await?;
    let db = rusqlite::Connection::open(d.join("agent.db"))?;
    db.execute(
        "UPDATE invites SET expires=unixepoch() WHERE id=?1",
        [timed["id"].as_str().unwrap()],
    )?;
    assert!(anon.pair(short["code"].as_str().unwrap()).await.is_err());
    let fresh = owner.submit("invites", "i", &create("viewer", 0)).await?;
    let active = owner
        .submit("invites", "i", &json!({"action":"copy","id":fresh["id"]}))
        .await?;
    let active = active["code"].as_str().unwrap();
    anon.pair(active).await?;
    assert!(cmd(d, "reset-devices").status()?.success());
    assert!(anon.pair(active).await.is_err());
    assert!(owner.get("invites").await.is_err());
    Ok(())
}
