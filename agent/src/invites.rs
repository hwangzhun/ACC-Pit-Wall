use super::*;
use ring::hmac;
use rusqlite::{OptionalExtension, TransactionBehavior::Immediate};

const ACTIVE: &str = "digest IS NOT NULL AND paused=0 AND (expires IS NULL OR expires>unixepoch()) AND (quota IS NULL OR uses<quota)";

fn name(v: &Value) -> Result<&str> {
    let s = v["name"].as_str().unwrap_or_default().trim();
    ensure!(
        s.chars().count() <= 64 && !s.chars().any(char::is_control),
        "invalid name"
    );
    Ok(s)
}

fn limit(v: &Value, max: i64) -> Result<Option<i64>> {
    let n = v.as_i64().unwrap_or(-1);
    ensure!((0..=max).contains(&n), "invalid limit");
    Ok((n > 0).then_some(n))
}

impl App {
    // The database alone cannot reconstruct an invitation. Only the explicit
    // owner copy operation reads the separate key in the protected data folder.
    fn invite_code(&self, nonce: &str, create: bool) -> Result<String> {
        let path = self.data.join("invites.key");
        if create && !path.try_exists()? {
            use std::io::Write;
            let mut options = fs::OpenOptions::new();
            #[cfg(unix)]
            std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
            let mut f = options.write(true).create_new(true).open(&path)?;
            f.write_all(secret().as_bytes())?;
            f.sync_all()?;
        }
        let key = fs::read(path)?;
        ensure!(key.len() == 64, "invalid invite key");
        let tag = hmac::sign(&hmac::Key::new(hmac::HMAC_SHA256, &key), nonce.as_bytes());
        Ok(B64.encode(tag.as_ref()))
    }

    pub(super) fn invites(&self) -> Result<Value> {
        let db = self.db()?;
        let mut q = db.prepare(&format!(
            "SELECT id,name,role,expires,quota,uses,paused,digest IS NULL,created,last_used,
            ({ACTIVE}), (SELECT count(*) FROM devices WHERE invite=invites.id AND role!='owner')
            FROM invites ORDER BY rowid DESC"
        ))?;
        let rows=q.query_map([],|r| Ok(json!({
            "id":r.get::<_,String>(0)?, "name":r.get::<_,String>(1)?, "role":r.get::<_,String>(2)?,
            "expires":r.get::<_,Option<i64>>(3)?, "quota":r.get::<_,Option<i64>>(4)?, "uses":r.get::<_,i64>(5)?,
            "paused":r.get::<_,bool>(6)?, "revoked":r.get::<_,bool>(7)?, "created":r.get::<_,i64>(8)?,
            "lastUsed":r.get::<_,Option<i64>>(9)?, "active":r.get::<_,bool>(10)?, "devices":r.get::<_,i64>(11)?
        })))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(json!(rows))
    }

    pub(super) fn manage_invite(&self, actor: &str, v: &Value) -> Result<Value> {
        let mut db = self.db()?;
        let tx = db.transaction_with_behavior(Immediate)?;
        ensure!(
            tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM devices WHERE id=?1 AND role='owner')",
                [actor],
                |r| r.get::<_, bool>(0)
            )?,
            "forbidden"
        );
        let action = v["action"].as_str().unwrap_or_default();
        let id = if action == "create" {
            uuid::Uuid::new_v4().to_string()
        } else {
            v["id"].as_str().unwrap_or_default().to_owned()
        };
        let mut result = json!({"id":id});
        let changed = match action {
            "create" => {
                let role = v["role"].as_str().unwrap_or_default();
                let label = name(v)?;
                ensure!(
                    !label.is_empty() && matches!(role, "viewer" | "admin"),
                    "invalid invitation"
                );
                let ttl = limit(&v["ttl"], 31536000)?;
                let quota = limit(&v["quota"], 1000000)?;
                let nonce = secret();
                let code = self.invite_code(&nonce, true)?;
                tx.execute("INSERT INTO invites(id,name,role,nonce,digest,expires,quota) VALUES(?1,?2,?3,?4,?5,unixepoch()+?6,?7)",
                   params![id,label,role,nonce,hash(code.as_bytes()),ttl,quota])?
            }
            "copy" => {
                let (nonce, digest): (String, String) = tx
                    .query_row(
                        &format!("SELECT nonce,digest FROM invites WHERE id=?1 AND {ACTIVE}"),
                        [&id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .optional()?
                    .ok_or_else(|| anyhow::anyhow!("inactive invite"))?;
                let code = self.invite_code(&nonce, false)?;
                ensure!(hash(code.as_bytes()) == digest, "invite key changed");
                result["code"] = json!(code);
                1
            }
            "rotate" => {
                let nonce = secret();
                let code = self.invite_code(&nonce, true)?;
                tx.execute(
                    "UPDATE invites SET nonce=?2,digest=?3 WHERE id=?1 AND digest IS NOT NULL",
                    params![id, nonce, hash(code.as_bytes())],
                )?
            }
            "pause" | "resume" => tx.execute(
                "UPDATE invites SET paused=?2 WHERE id=?1 AND digest IS NOT NULL AND paused!=?2",
                params![id, action == "pause"],
            )?,
            "revoke" | "revokeDevices" => {
                if action == "revokeDevices" {
                    tx.execute("INSERT INTO audit(actor,event,subject) SELECT ?1,'revoke',id FROM devices WHERE invite=?2 AND role!='owner'",params![actor,id])?;
                    tx.execute(
                        "DELETE FROM devices WHERE invite=?1 AND role!='owner'",
                        [&id],
                    )?;
                }
                tx.execute("UPDATE invites SET digest=NULL WHERE id=?1", [&id])?
            }
            _ => anyhow::bail!("invalid invite action"),
        };
        ensure!(changed == 1, "inactive invite");
        tx.execute(
            "INSERT INTO audit(actor,event,subject) VALUES(?1,?2,?3)",
            params![actor, format!("invite.{action}"), id],
        )?;
        tx.commit()?;
        Ok(result)
    }

    pub(super) fn pair(&self, v: &Value) -> Result<Value> {
        let code = v["code"].as_str().unwrap_or_default();
        ensure!(
            !code.is_empty() && code.len() <= 128,
            "invalid or expired pairing"
        );
        let digest = hash(code.as_bytes());
        let label = name(v)?;
        let mut db = self.db()?;
        let tx = db.transaction_with_behavior(Immediate)?;
        let (role, invite): (String, Option<String>) = if tx.execute(
            "DELETE FROM pair WHERE code=?1 AND expires>unixepoch()",
            [&digest],
        )? == 1
        {
            (
                tx.query_row(
                    "SELECT CASE WHEN EXISTS(SELECT 1 FROM devices) THEN 'viewer' ELSE 'owner' END",
                    [],
                    |r| r.get(0),
                )?,
                None,
            )
        } else {
            tx.query_row(&format!("UPDATE invites SET uses=uses+1,last_used=unixepoch() WHERE digest=?1 AND {ACTIVE} RETURNING role,id"),[digest],|r|Ok((r.get(0)?,r.get(1)?))).optional()?.ok_or_else(||anyhow::anyhow!("invalid or expired pairing"))?
        };
        let id = uuid::Uuid::new_v4().to_string();
        let token = secret();
        tx.execute(
            "INSERT INTO devices(id,token,role,invite,name) VALUES(?1,?2,?3,?4,?5)",
            params![id, hash(token.as_bytes()), role, invite, label],
        )?;
        tx.execute(
            "INSERT INTO audit(actor,event,subject) VALUES(?1,'pair',COALESCE(?2,?1))",
            params![id, invite],
        )?;
        tx.commit()?;
        Ok(json!({"id":id,"token":token,"version":VERSION}))
    }
}
