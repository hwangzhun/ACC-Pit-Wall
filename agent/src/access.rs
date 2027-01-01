use super::*;
use rusqlite::OptionalExtension;
pub struct Device {
    pub id: String,
    pub role: String,
}
impl Device {
    pub fn allow(&self, path: &str) -> bool {
        match path {
            "status" | "results" | "resolve" => true,
            p if p.starts_with("results/") || p.starts_with("jobs/") => true,
            "invites" | "devices" | "devices/change" | "audit" => self.role == "owner",
            "agent/update" | "packages" | "packages/offset" | "packages/chunk" => self.role == "owner",
            "config" | "logs" | "server/start" | "server/stop" | "server/restart"
            | "server/restore" | "server/discard" => matches!(&*self.role, "owner" | "admin"),
            _ => false,
        }
    }
    pub fn filter(&self, v: &mut Value) {
        v["role"] = json!(self.role);
        if !self.allow("logs") {
            for key in ["logs", "added", "cursor", "serviceError", "jobs"] {
                v.as_object_mut().unwrap().remove(key);
            }
        }
    }
}
impl App {
    pub fn migrate(&self) -> Result<()> {
        let mut db = self.db()?;
        let tx = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if tx.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))? == 0 {
            tx.execute_batch(
                "ALTER TABLE devices ADD COLUMN role TEXT NOT NULL DEFAULT 'viewer';
 ALTER TABLE jobs ADD COLUMN actor TEXT NOT NULL DEFAULT 'legacy';
 ALTER TABLE jobs ADD COLUMN started INTEGER;
 ALTER TABLE jobs ADD COLUMN ended INTEGER;
 ALTER TABLE jobs ADD COLUMN target TEXT;
 CREATE TABLE audit(actor TEXT,event TEXT,subject TEXT,at INTEGER DEFAULT(unixepoch()));
 PRAGMA user_version=2;",
            )?;
        }
        if tx.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))? == 2 {
            tx.execute_batch("ALTER TABLE jobs ADD COLUMN revision TEXT; PRAGMA user_version=3;")?;
        }
        if tx.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))? == 3 {
            tx.execute_batch("ALTER TABLE devices ADD COLUMN invite TEXT;
              ALTER TABLE devices ADD COLUMN name TEXT;
              CREATE TABLE invites(id TEXT PRIMARY KEY,name TEXT NOT NULL,role TEXT NOT NULL CHECK(role IN ('viewer','admin')),
                nonce TEXT NOT NULL,digest TEXT UNIQUE,expires INTEGER,quota INTEGER,uses INTEGER NOT NULL DEFAULT 0,
                paused INTEGER NOT NULL DEFAULT 0,created INTEGER DEFAULT(unixepoch()),last_used INTEGER);
              PRAGMA user_version=4;")?;
        }
        ensure!(
            tx.query_row("PRAGMA user_version", [], |r| r.get::<_, u32>(0))? == 4,
            "unsupported database version"
        );
        tx.commit()?;
        Ok(())
    }
    pub fn device(&self, h: &HeaderMap) -> Result<Device> {
        let token = h
            .get("authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "))
            .ok_or_else(|| anyhow::anyhow!("unauthorized"))?;
        self.db()?
            .query_row(
                "SELECT id,role FROM devices WHERE token=?1",
                [hash(token.as_bytes())],
                |r| {
                    Ok(Device {
                        id: r.get(0)?,
                        role: r.get(1)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| anyhow::anyhow!("unauthorized"))
    }
    pub fn devices(&self) -> Result<Value> {
        let db = self.db()?;
        let mut q = db.prepare("SELECT d.id,d.role,d.name,i.name,d.invite FROM devices d LEFT JOIN invites i ON i.id=d.invite ORDER BY d.rowid")?;
        let list = q
            .query_map([], |r| {
                Ok(json!({"id":r.get::<_,String>(0)?,"role":r.get::<_,String>(1)?,"name":r.get::<_,Option<String>>(2)?,"inviteName":r.get::<_,Option<String>>(3)?,"inviteId":r.get::<_,Option<String>>(4)?}))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!(list))
    }
    pub fn change(&self, actor: &str, id: &str, role: &str) -> Result<()> {
        ensure!(
            matches!(role, "owner" | "admin" | "viewer" | "revoke"),
            "invalid role"
        );
        let mut db = self.db()?;
        let t = db.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
        if actor != "local" {
            ensure!(
                actor != id
                    && t.query_row(
                        "SELECT EXISTS(SELECT 1 FROM devices WHERE id=?1 AND role='owner')",
                        [actor],
                        |r| r.get::<_, bool>(0)
                    )?,
                "forbidden"
            );
        }
        let changed = if role == "revoke" {
            t.execute("DELETE FROM devices WHERE id=?1", [id])?
        } else {
            t.execute("UPDATE devices SET role=?1 WHERE id=?2", [role, id])?
        };
        ensure!(changed == 1, "unknown device");
        t.execute(
            "INSERT INTO audit(actor,event,subject) VALUES(?1,?2,?3)",
            params![actor, role, id],
        )?;
        t.commit()?;
        Ok(())
    }
    fn audit(&self) -> Result<Value> {
        let db = self.db()?;
        let mut q =
            db.prepare("SELECT actor,event,subject,at FROM audit ORDER BY rowid DESC LIMIT 100")?;
        let rows=q.query_map([],|r|Ok(json!({"actor":r.get::<_,String>(0)?,"action":r.get::<_,String>(1)?,"subject":r.get::<_,String>(2)?,"at":r.get::<_,i64>(3)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!(rows))
    }
    pub fn jobs(&self, id: &str) -> Result<Value> {
        let db = self.db()?;
        let mut q=db.prepare("SELECT id,action,status,detail,actor,started,ended,revision FROM jobs WHERE ?1='' OR id=?1 ORDER BY rowid DESC LIMIT 12")?;
        let list=q.query_map([id],|r|Ok(json!({"id":r.get::<_,String>(0)?,"action":r.get::<_,String>(1)?,"status":r.get::<_,String>(2)?,"detail":r.get::<_,String>(3)?,"actor":r.get::<_,String>(4)?,"started":r.get::<_,Option<i64>>(5)?,"ended":r.get::<_,Option<i64>>(6)?,"revision":r.get::<_,Option<String>>(7)?})))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!(list))
    }
    pub fn reconcile(&self) -> Result<()> {
        let db = self.db()?;
        let mut q = db.prepare("SELECT id,action,target FROM jobs WHERE status='running'")?;
        let rows = q
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for (id, action, target) in rows {
            let r = &self.root;
            let current = service::state(r).unwrap_or_default();
            let confirmed = match action.as_str() {
                "stop" => current == "stopped",
                "start" => {
                    current == "running"
                        && service::ready(r)
                        && !r.join(".pitwall-untested").exists()
                }
                "discard" => !r.join(".pitwall-pending").try_exists()?,
                "config" => {
                    let dir = if r.join(".pitwall-pending").try_exists()? {
                        ".pitwall-pending"
                    } else {
                        "cfg"
                    };
                    target.is_some()
                        && config::read_dir_cfg(&r.join(dir))
                            .ok()
                            .map(|v| hash(v.to_string().as_bytes()))
                            == target
                }
                _ => false,
            };
            let (status, detail) = if confirmed {
                ("done", "Target state confirmed after recovery")
            } else {
                ("interrupted", "Check actual state before retry")
            };
            let revision = if confirmed && matches!(action.as_str(), "config" | "discard" | "start")
            {
                config::revision(r).ok()
            } else {
                None
            };
            db.execute(
                "UPDATE jobs SET status=?1,detail=?2,ended=unixepoch(),revision=?4 WHERE id=?3",
                params![status, detail, id, revision],
            )?;
        }
        Ok(())
    }
    pub fn dispatch(&self, m: Method, path: &str, h: &HeaderMap, body: &[u8]) -> Result<Value> {
        let actor = self.device(h)?;
        ensure!(actor.allow(path), "forbidden");
        if path == "invites" {
            return match m {
                Method::GET => self.invites(),
                Method::POST => self.manage_invite(&actor.id, &serde_json::from_slice(body)?),
                _ => anyhow::bail!("invalid method"),
            };
        }
        // A service restart can hold the filesystem lock for a minute. Device
        // changes instead revalidate ownership inside an immediate SQLite transaction.
        let device_change = m == Method::POST && path == "devices/change";
        let _write = if !device_change
            && (m != Method::GET || matches!(path, "config" | "packages/offset"))
        {
            Some(self.write.try_lock().map_err(|_| anyhow::anyhow!("busy"))?)
        } else {
            None
        };
        if m != Method::GET { ensure!(!update::pending(), "busy"); }
        if m == Method::GET {
            match path {
                "status" => {
                    let mut s = self.snapshot()?;
                    actor.filter(&mut s);
                    return Ok(s);
                }
                "audit" => return self.audit(),
                "devices" => return self.devices(),
                "config" => {
                    return Ok(
                        json!({"configs":config::read_cfg(&self.root)?,"revision":config::revision(&self.root)?}),
                    )
                }
                p if p.starts_with("jobs/") => {
                    let id = &p[5..];
                    uuid::Uuid::parse_str(id)?;
                    let v = self.jobs(id)?;
                    ensure!(
                        v[0].is_null() || v[0]["actor"] == actor.id || actor.role == "owner",
                        "forbidden"
                    );
                    return Ok(v);
                }
                _ => {}
            }
        }
        if path == "resolve" && m == Method::POST {
            let v: Value = serde_json::from_slice(body)?;
            let id = v["id"].as_str().unwrap_or_default();
            uuid::Uuid::parse_str(id)?;
            let db = self.db()?;
            // Reserve absent IDs so a delayed request cannot run after acknowledgement.
            db.execute("INSERT OR IGNORE INTO jobs(id,action,digest,status,detail,actor,started,ended) VALUES(?1,'cancelled','','failed','Cancelled before receipt',?2,unixepoch(),unixepoch())",params![id,actor.id])?;
            let row = self.jobs(id)?;
            ensure!(
                row[0]["actor"] == actor.id && row[0]["status"] != "running",
                "busy"
            );
            db.execute(
                "INSERT INTO audit(actor,event,subject) VALUES(?1,'acknowledge',?2)",
                params![actor.id, id],
            )?;
            return Ok(row);
        }
        if device_change {
            let v: Value = serde_json::from_slice(body)?;
            self.change(
                &actor.id,
                v["id"].as_str().unwrap_or_default(),
                v["role"].as_str().unwrap_or_default(),
            )?;
            return self.devices();
        }
        self.request(m, path, h, body, &actor.id)
    }
}

#[test]
fn owner_can_revoke_during_service_control() -> Result<()> {
    let tmp = tempfile::tempdir()?;
    let app = App {
        data: tmp.path().into(),
        root: tmp.path().into(),
        write: Mutex::new(()),
        index: Default::default(),
        feed: tokio::sync::watch::channel(Arc::new(Value::Null)).0,
    };
    app.init()?;
    let headers = |token: &str| {
        let mut h = HeaderMap::new();
        h.insert("authorization", format!("Bearer {token}").parse().unwrap());
        h
    };
    for role in ["owner", "viewer"] {
        app.db()?.execute(
            "INSERT INTO devices(id,token,role) VALUES (?1,?2,?1)",
            params![role, hash(role.as_bytes())],
        )?;
    }
    let _running = app.write.lock().unwrap();
    let change = json!({"id":"viewer","role":"revoke"}).to_string();
    let revoke = |who| {
        app.dispatch(
            Method::POST,
            "devices/change",
            &headers(who),
            change.as_bytes(),
        )
    };
    assert_eq!(revoke("viewer").unwrap_err().to_string(), "forbidden");
    assert_eq!(
        app.dispatch(Method::POST, "server/stop", &headers("owner"), b"{}")
            .unwrap_err()
            .to_string(),
        "busy"
    );
    assert_eq!(revoke("owner")?.as_array().unwrap().len(), 1);
    assert_eq!(
        app.device(&headers("viewer")).err().unwrap().to_string(),
        "unauthorized"
    );
    Ok(())
}
