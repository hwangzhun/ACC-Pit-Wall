use base64::{engine::general_purpose::STANDARD, Engine};
use pitwall_client::Client;
use serde_json::{json, Value};
use std::sync::{LazyLock, Mutex};
use tauri::{ipc::Channel, Manager};
use tauri_plugin_dialog::DialogExt;

type EndStream = tokio::sync::oneshot::Sender<()>;
static STREAM: LazyLock<Mutex<Option<EndStream>>> = LazyLock::new(Default::default);
#[derive(serde::Deserialize)]
pub struct Profile {
    host: String,
    port: u16,
    certificate: String,
    id: String,
}

#[cfg(windows)]
fn credential(id: &str, action: &str, value: &str) -> Result<String, String> {
    let entry = keyring::Entry::new("ACCPitWall.Agent", id).map_err(|e| e.to_string())?;
    match action {
        "save" => entry.set_password(value).map(|_| String::new()),
        "forget" => match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(String::new()),
            Err(e) => Err(e),
        },
        _ => entry.get_password(),
    }
    .map_err(|e| e.to_string())
}
// Development hosts never write fallback tokens to disk.
#[cfg(not(windows))]
fn credential(id: &str, action: &str, value: &str) -> Result<String, String> {
    static CACHE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, String>>> =
        std::sync::LazyLock::new(Default::default);
    let mut m = CACHE.lock().unwrap();
    match action {
        "save" => {
            m.insert(id.into(), value.into());
            Ok(String::new())
        }
        "forget" => {
            m.remove(id);
            Ok(String::new())
        }
        _ => m
            .get(id)
            .cloned()
            .ok_or("Re-pair after restarting on non-Windows development hosts".into()),
    }
}
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
#[tauri::command]
pub async fn agent_pair(
    host: String,
    port: u16,
    bundle: String,
    device_name: Option<String>,
) -> Result<Value, String> {
    let (cert, code) = bundle
        .trim()
        .split_once('.')
        .ok_or("Invalid pairing bundle")?;
    let c = Client::new(&host, port, cert, String::new())
        .await
        .map_err(err)?;
    let v = c
        .pair_named(code, device_name.as_deref().unwrap_or_default())
        .await
        .map_err(err)?;
    let id = v["id"].as_str().ok_or("Missing device ID")?;
    let token = v["token"].as_str().ok_or("Missing token")?;
    credential(
        id,
        "save",
        &json!({"token":token,"certificate":cert}).to_string(),
    )?;
    Ok(
        json!({"id":id,"certificate":cert,"fingerprint":c.fingerprint(),"host":host,"port":port,"connectionType":"agent"}),
    )
}
#[tauri::command]
pub fn agent_disconnect() {
    STREAM.lock().unwrap().take();
}
#[tauri::command]
pub async fn agent_request(
    app: tauri::AppHandle,
    profile: Profile,
    op: String,
    input: Value,
    events: Channel<Value>,
) -> Result<Value, String> {
    if op == "forget" {
        credential(&profile.id, "forget", "")?;
        return Ok(Value::Null);
    }
    if op == "watch" {
        let (tx, rx) = tokio::sync::oneshot::channel();
        STREAM.lock().unwrap().replace(tx);
        return tokio::select! {
            _=rx=>Err("DISCONNECTED".into()),
            result=perform(app,profile,op,input,events)=>result,
        };
    }
    perform(app, profile, op, input, events).await
}
async fn perform(
    app: tauri::AppHandle,
    profile: Profile,
    op: String,
    input: Value,
    events: Channel<Value>,
) -> Result<Value, String> {
    let saved: Value =
        serde_json::from_str(&credential(&profile.id, "load", "").map_err(|_| "CREDENTIAL")?)
            .map_err(err)?;
    if saved["certificate"] != profile.certificate {
        return Err("CERTIFICATE".into());
    }
    let client = Client::new(
        &profile.host,
        profile.port,
        &profile.certificate,
        saved["token"].as_str().ok_or("Missing token")?.into(),
    )
    .await
    .map_err(err)?;
    match op.as_str() {
        "upgrade" | "migrate" => {
            let ssh = (op == "migrate").then_some((profile.host, profile.port));
            crate::bootstrap::upgrade::execute(client, input, events, ssh).await
        }
        "watch" => client
            .watch(|v| {
                events
                    .send(v)
                    .map_err(|_| std::io::Error::from(std::io::ErrorKind::BrokenPipe))?;
                Ok(())
            })
            .await
            .map(|_| Value::Null)
            .map_err(err),
        "job" => {
            let id = input.as_str().ok_or("Invalid ID")?;
            if id.len() != 36 || !id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-') {
                return Err("Invalid ID".into());
            }
            client.get(&format!("jobs/{id}")).await.map_err(err)
        }
        "resolve" => client
            .submit("resolve", "resolve", &input)
            .await
            .map_err(err),
        "invite" => client
            .submit("invites", "invite", &input)
            .await
            .map_err(err),
        "invites" | "devices" | "audit" => client.get(&op).await.map_err(err),
        "change" => client
            .submit("devices/change", "device", &input)
            .await
            .map_err(err),
        "pull" => client.get("config").await.map_err(err),
        "result" => {
            let n = input.as_str().ok_or("missing name")?;
            if !n.ends_with(".json")
                || !n
                    .bytes()
                    .all(|x| x.is_ascii_alphanumeric() || b"._-".contains(&x))
            {
                return Err("Invalid result".into());
            }
            let Some(folder) = app.dialog().file().blocking_pick_folder() else {
                return Ok(Value::Null);
            };
            let path = folder.into_path().map_err(err)?.join(n);
            let v = client.get(&format!("results/{n}")).await.map_err(err)?;
            let b = STANDARD
                .decode(v.as_str().ok_or("Invalid result")?)
                .map_err(err)?;
            use std::io::Write;
            std::fs::File::create_new(&path)
                .map_err(err)?
                .write_all(&b)
                .map_err(err)?;
            Ok(json!(path))
        }
        "packages" | "config" | "start" | "stop" | "restart" | "restore" | "discard" => {
            let path = match op.as_str() {
                "packages" => {
                    let file = app
                        .path()
                        .resource_dir()
                        .map_err(err)?
                        .join("acc-server.zip");
                    let bytes = tokio::fs::read(if file.exists() {
                        file
                    } else {
                        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                            .join("../acc-server.zip")
                    })
                    .await
                    .map_err(err)?;
                    client
                        .upload(&bytes, |p| {
                            let _ = events.send(json!(p));
                        })
                        .await
                        .map_err(err)?;
                    op
                }
                "config" => op,
                _ => format!("server/{op}"),
            };
            let id = input["id"].as_str().ok_or("missing task id")?;
            client
                .submit(
                    &path,
                    id,
                    &json!({"config":input["payload"],"revision":input["revision"]}),
                )
                .await
                .map_err(err)
        }
        _ => Err("unknown agent operation".into()),
    }
}
