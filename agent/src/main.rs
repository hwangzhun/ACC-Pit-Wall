use anyhow::{ensure, Result};
use axum::{
    extract::{
        ws::{Message, WebSocketUpgrade},
        DefaultBodyLimit, OriginalUri, State,
    },
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use rusqlite::{params, Connection};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
mod access;
mod config;
#[cfg(windows)]
mod console_host;
mod monitor;
mod service;
mod timing;
include!("../protocol.rs");
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn secret() -> String {
    format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    )
}
struct App {
    feed: tokio::sync::watch::Sender<Arc<Value>>,
    data: PathBuf,
    root: PathBuf,
    write: Mutex<()>,
    index: Mutex<std::collections::BTreeMap<String, (u64, std::time::SystemTime)>>,
}
type Shared = Arc<App>;
impl App {
    fn db(&self) -> Result<Connection> {
        Ok(Connection::open(self.data.join("agent.db"))?)
    }
    fn init(&self) -> Result<()> {
        fs::create_dir_all(&self.data)?;
        self.db()?.execute_batch("CREATE TABLE IF NOT EXISTS pair(code TEXT PRIMARY KEY,expires INTEGER);
 CREATE TABLE IF NOT EXISTS devices(id TEXT PRIMARY KEY, token TEXT UNIQUE);
 CREATE TABLE IF NOT EXISTS jobs(id TEXT PRIMARY KEY, action TEXT, digest TEXT, status TEXT, detail TEXT);
 ")?;
        self.migrate()
    }
    fn pairing(&self) -> Result<String> {
        let code = secret();
        let mut db = self.db()?;
        let tx = db.transaction()?;
        tx.execute("DELETE FROM pair", [])?;
        tx.execute(
            "INSERT INTO pair VALUES(?1,unixepoch()+300)",
            [hash(code.as_bytes())],
        )?;
        tx.commit()?;
        Ok(format!(
            "{}.{}",
            B64.encode(fs::read(self.data.join("cert.der"))?),
            code
        ))
    }
    fn pair(&self, v: &Value) -> Result<Value> {
        let mut db = self.db()?;
        let tx = db.transaction()?;
        let code = v["code"].as_str().unwrap_or_default();
        ensure!(
            tx.execute(
                "DELETE FROM pair WHERE code=?1 AND expires>unixepoch()",
                [hash(code.as_bytes())]
            )? == 1,
            "invalid or expired pairing"
        );
        let id = uuid::Uuid::new_v4().to_string();
        let token = secret();
        tx.execute(
            "INSERT INTO devices SELECT ?1,?2,CASE WHEN EXISTS(SELECT 1 FROM devices) THEN 'viewer' ELSE 'owner' END",
            params![id, hash(token.as_bytes())],
        )?;
        tx.execute(
            "INSERT INTO audit(actor,event,subject) VALUES(?1,'pair',?1)",
            [&id],
        )?;
        tx.commit()?;
        Ok(json!({"id":id,"token":token,"version":VERSION}))
    }
    fn index_results(&self) -> Result<Vec<String>> {
        let mut map = self.index.lock().unwrap();
        let names = config::results(&self.root)?;
        map.retain(|n, _| names.binary_search_by(|x| n.cmp(x)).is_ok());
        for n in names {
            let p = self.root.join("results").join(&n);
            let m = fs::metadata(&p)?;
            let stamp = (m.len(), m.modified()?);
            if map.get(&n) == Some(&stamp) {
                continue;
            }
            map.remove(&n);
            if stamp.0 <= 64 * 1024 * 1024
                && stamp.1.elapsed().unwrap_or_default().as_secs() >= 2
                && config::decode(&fs::read(p)?).is_ok()
            {
                map.insert(n, stamp);
            }
        }
        Ok(map.keys().rev().cloned().collect())
    }
    fn snapshot(&self) -> Result<Value> {
        let r = &self.root;
        let service = service::state(r);
        let revision = config::revision(r).ok();
        let health = if service.as_deref().ok() == Some("running") {
            service::process(r).unwrap_or_else(|e| json!({"error":e.to_string()}))
        } else {
            Value::Null
        };
        Ok(json!({
            "version":VERSION,
            "service":service.as_deref().unwrap_or("unknown"),
            "serviceError":service.err().map(|e|e.to_string()),
            "metrics":service::metrics(),"health":health,"agentVersion":env!("CARGO_PKG_VERSION"),
            "installed":r.join("accServer.exe").is_file(),
            "pending":r.join(".pitwall-pending").exists(),
            "backup":r.join(".pitwall-previous").exists(),
            "revision":revision,
            "jobs":self.jobs("")?,
            "results":self.index_results().unwrap_or_default(),
            "configured":r.join("cfg/configuration.json").is_file()
        }))
    }
    fn request(
        &self,
        m: Method,
        path: &str,
        h: &HeaderMap,
        body: &[u8],
        actor: &str,
    ) -> Result<Value> {
        if m == Method::GET {
            return match path {
                "results" => Ok(json!(self.index_results()?)),
                "logs" => Ok(json!(config::logs(&self.root)?)),
                "packages/offset" => {
                    let p = self.data.join("upload");
                    let b = if p.exists() { fs::read(p)? } else { Vec::new() };
                    Ok(json!({"size":b.len(),"digest":hash(&b)}))
                }

                p if p.starts_with("results/") || p.starts_with("timing/") => {
                    let (kind, n) = p.split_once('/').unwrap();
                    ensure!(
                        self.index_results()?.iter().any(|v| v == n),
                        "unknown result"
                    );
                    let b = fs::read(self.root.join("results").join(n))?;
                    let data = config::decode(&b)?;
                    if kind == "timing" {
                        return timing::standings(&data);
                    }
                    Ok(json!(B64.encode(b)))
                }
                _ => anyhow::bail!("unknown resource"),
            };
        }
        if path == "packages/chunk" && m == Method::PUT {
            use std::io::{Seek, SeekFrom, Write};
            let offset = h
                .get("x-offset")
                .ok_or_else(|| anyhow::anyhow!("missing offset"))?
                .to_str()?
                .parse::<u64>()?;
            ensure!(
                body.len() <= CHUNK && offset <= 64 * 1024 * 1024,
                "invalid chunk"
            );
            let mut f = fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(self.data.join("upload"))?;
            if offset == 0 {
                f.set_len(0)?
            }
            ensure!(f.seek(SeekFrom::End(0))? == offset, "offset conflict");
            f.write_all(body)?;
            f.sync_data()?;
            return Ok(json!(f.metadata()?.len()));
        }
        let action = path.strip_prefix("server/").unwrap_or(path);
        ensure!(
            (m == Method::PUT && path == "config")
                || (m == Method::POST
                    && matches!(
                        path,
                        "packages"
                            | "server/start"
                            | "server/stop"
                            | "server/restart"
                            | "server/restore"
                            | "server/discard"
                    )),
            "unsupported operation"
        );
        let id = h
            .get("x-request-id")
            .ok_or_else(|| anyhow::anyhow!("missing id"))?
            .to_str()?;
        uuid::Uuid::parse_str(id)?;
        let db = self.db()?;
        let digest = hash(body);
        let envelope: Value = serde_json::from_slice(body)?;
        let effective;
        let payload = if action == "config" {
            effective = config::effective(&self.root, &envelope["config"]);
            &effective
        } else {
            &envelope["config"]
        };
        let target = if action == "config" {
            Some(hash(payload.to_string().as_bytes()))
        } else {
            None
        };
        if db.execute(
            "INSERT OR IGNORE INTO jobs(id,action,digest,status,detail,actor,started,target) VALUES(?1,?2,?3,'running','',?4,unixepoch(),?5)",
            params![id,action,digest,actor,target],
        )? == 0
        {
            ensure!(
                db.query_row(
                    "SELECT actor=?4 AND action=?2 AND digest=?3 FROM jobs WHERE id=?1",
                    params![id,action,digest,actor],
                    |r| r.get::<_, bool>(0)
                )?,
                "request ID conflict"
            );
            return self.jobs(id);
        }
        let result = (|| -> Result<()> {
            if matches!(
                action,
                "config" | "restore" | "discard" | "start" | "restart"
            ) {
                ensure!(
                    envelope["revision"] == config::revision(&self.root)?,
                    "REVISION_CONFLICT"
                );
            }
            service::run(&self.root, action, payload, &self.data)
        })();
        let (status, detail) = match result {
            Ok(()) => ("done", String::new()),
            Err(e) => ("failed", e.to_string()),
        };
        let revision = if status == "done"
            && matches!(
                action,
                "config" | "restore" | "discard" | "start" | "restart"
            ) {
            config::revision(&self.root).ok()
        } else {
            None
        };
        db.execute(
            "UPDATE jobs SET status=?2,detail=?3,ended=unixepoch(),revision=?4 WHERE id=?1",
            params![id, status, detail, revision],
        )?;
        self.jobs(id)
    }
}
async fn route(
    State(app): State<Shared>,
    OriginalUri(uri): OriginalUri,
    m: Method,
    h: HeaderMap,
    b: axum::body::Bytes,
) -> Response {
    if m != Method::GET
        && h.get("x-pitwall-version")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<u32>().ok())
            != Some(VERSION)
    {
        return (StatusCode::UPGRADE_REQUIRED, "API version mismatch").into_response();
    }
    let path = uri.path().trim_start_matches("/api/v1/").to_owned();
    let res = tokio::task::spawn_blocking(move || {
        if path == "pair" && m == Method::POST {
            return app.pair(&serde_json::from_slice(&b)?);
        }
        app.dispatch(m, &path, &h, &b)
    })
    .await;
    match res {
        Ok(Ok(v)) => Json(v).into_response(),
        Ok(Err(e)) => {
            let msg = e.to_string();
            (
                match msg.as_str() {
                    "unauthorized" => StatusCode::UNAUTHORIZED,
                    "forbidden" => StatusCode::FORBIDDEN,
                    "busy" => StatusCode::LOCKED,
                    "offset conflict" | "request ID conflict" => StatusCode::CONFLICT,
                    "unknown result" | "unknown device" => StatusCode::NOT_FOUND,
                    _ if e.is::<std::io::Error>() || e.is::<rusqlite::Error>() => {
                        StatusCode::INTERNAL_SERVER_ERROR
                    }
                    _ => StatusCode::BAD_REQUEST,
                },
                msg,
            )
                .into_response()
        }
        Err(_) => StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    }
}
fn router(app: Shared) -> Router {
    Router::new()
        .nest(
            API,
            Router::new()
                .route(
                    "/health",
                    get(|| async { Json(json!({"version":VERSION})) }),
                )
                .route("/events", get(monitor::events))
                .route("/pair", post(route))
                .fallback(route),
        )
        .layer(DefaultBodyLimit::max(8 * 1024 * 1024))
        .with_state(app)
}
#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    #[cfg(windows)]
    if args.len() == 2 && args[1] == "console-host" {
        return console_host::run();
    }
    ensure!(
        args.len() >= 3,
        "init|pair|list|revoke|role|reset-devices|serve DATA [ACC_ROOT LISTEN_ADDRESS | DEVICE_ID [ROLE]]"
    );
    let app = Arc::new(App {
        data: args[2].clone().into(),
        root: args.get(3).cloned().unwrap_or_default().into(),
        write: Mutex::new(()),
        index: Default::default(),
        feed: tokio::sync::watch::channel(Arc::new(Value::Null)).0,
    });
    app.init()?;
    let cert = app.data.join("cert.der");
    let key = app.data.join("key.der");
    match args[1].as_str() {
        "init" => {
            ensure!(!cert.exists() && !key.exists(), "already initialized");
            let c = rcgen::generate_simple_self_signed(vec!["agent.pitwall.invalid".into()])?;
            fs::write(key, c.signing_key.serialize_der())?;
            fs::write(cert, c.cert.der())?;
        }
        "pair" => println!("{}", app.pairing()?),
        "reset-devices" => {
            let mut db = app.db()?;
            let tx = db.transaction()?;
            tx.execute_batch("DELETE FROM devices; DELETE FROM pair; INSERT INTO audit(actor,event,subject) VALUES('local','reset','all');")?;
            tx.commit()?;
        }
        "list" => println!("{}", app.devices()?),
        "revoke" if args.len() == 4 => app.change("local", &args[3], "revoke")?,
        "role" if args.len() == 5 => app.change("local", &args[3], &args[4])?,
        "serve" => {
            ensure!(
                args.len() == 5 && app.root.is_dir(),
                "missing server directory/address"
            );
            // Windows file locks require more than append-only access.
            let guard = fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .read(true)
                .write(true)
                .open(app.data.join("serve.lock"))?;
            guard.try_lock().map_err(|err| match err {
                std::fs::TryLockError::WouldBlock => anyhow::anyhow!("Agent already running"),
                std::fs::TryLockError::Error(e) => anyhow::anyhow!("Cannot lock Agent data: {e}"),
            })?;
            config::safe(&app.root)?;
            config::recover(&app.root)?;
            app.reconcile()?;
            monitor::start(app.clone());
            let tls = axum_server::tls_rustls::RustlsConfig::from_der(
                vec![fs::read(cert)?],
                fs::read(key)?,
            )
            .await?;
            axum_server::bind_rustls(args[4].parse::<std::net::SocketAddr>()?, tls)
                .serve(router(app).into_make_service())
                .await?;
        }
        _ => anyhow::bail!("unknown command"),
    }
    Ok(())
}
