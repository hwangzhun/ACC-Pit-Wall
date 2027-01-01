use super::*;
use std::io::{Read, Seek, SeekFrom};
use tokio::sync::watch;
#[derive(Default)]
pub(super) struct Cursor {
    offset: u64,
    anchor: Vec<u8>,
    partial: Vec<u8>,
    delivered_tail: bool,
}
impl Cursor {
    // Some server writes stop just before CRLF. Only self-terminating timing
    // records can be consumed early. Keep arbitrary text and split numbers pending.
    pub(super) fn read_timing(&mut self, p: &Path) -> Result<String> {
        let mut batch = self.read(p)?;
        if !self.delivered_tail && self.partial.len() <= 512 {
            if let Ok(line) = std::str::from_utf8(&self.partial) {
                let line = line.trim_end();
                if line.ends_with(')')
                    && (line.contains(" : new split on sector ")
                        || line.contains(" : lap closed (")
                        || (line.contains("New laptime: ") && line.contains("(raw ")))
                    && !["password", "/admin", "token"]
                        .iter()
                        .any(|k| line.to_ascii_lowercase().contains(k))
                {
                    batch.push_str(line);
                    batch.push('\n');
                    self.delivered_tail = true;
                }
            }
        }
        Ok(batch)
    }
    pub(super) fn read(&mut self, p: &Path) -> Result<String> {
        config::safe(p)?;
        if !p.try_exists()? {
            return Ok(String::new());
        }
        let mut f = fs::File::open(p)?;
        let len = f.metadata()?.len();
        let mut text = String::new();
        if self.offset > 0 {
            let mut check = vec![0; self.anchor.len()];
            f.seek(SeekFrom::Start(self.offset - self.anchor.len() as u64))?;
            if len < self.offset || f.read_exact(&mut check).is_err() || check != self.anchor {
                *self = Self::default();
                text.push_str("[log rotated]\n")
            }
        }
        if self.offset == 0 && len > 65536 {
            self.offset = len - 65536;
            text.push_str("[earlier log omitted]\n");
        }
        if self.offset == len {
            return Ok(text);
        }
        f.seek(SeekFrom::Start(self.offset))?;
        let n = (&mut f).take(65536).read_to_end(&mut self.partial)?;
        self.offset += n as u64;
        let start = self.offset.saturating_sub(64);
        f.seek(SeekFrom::Start(start))?;
        self.anchor.resize((self.offset - start) as usize, 0);
        f.read_exact(&mut self.anchor)?;
        if let Some(i) = self.partial.iter().rposition(|c| *c == b'\n') {
            let b = self.partial.drain(..=i).collect::<Vec<_>>();
            for line in String::from_utf8_lossy(&b).lines() {
                if std::mem::take(&mut self.delivered_tail) {
                    continue;
                }
                if !["password", "/admin", "token"]
                    .iter()
                    .any(|k| line.to_ascii_lowercase().contains(k))
                {
                    text.push_str(line);
                    text.push('\n')
                }
            }
        }
        if self.partial.len() > 65536 {
            self.partial.clear();
            self.delivered_tail = false;
            text.push_str("[long line omitted]\n")
        }
        Ok(text)
    }
}
#[derive(Default)]
struct History {
    cursors: [Cursor; 3],
    seq: u64,
    tail: String,
}
impl History {
    fn collect(&mut self, root: &Path) -> String {
        let mut added = String::new();
        for (c, name) in self.cursors.iter_mut().zip(["out", "err", "wrapper"]) {
            if let Ok(text) = c.read(&root.join(format!("ACCServerService.{name}.log"))) {
                added.push_str(&text)
            }
        }
        if !added.is_empty() {
            self.seq += 1;
            self.tail.push_str(&added);
            if self.tail.len() > 131072 {
                let mut cut = self.tail.len() - 131072;
                while !self.tail.is_char_boundary(cut) {
                    cut += 1
                }
                self.tail.drain(..cut);
            }
        }
        added
    }
}
#[derive(Default)]
struct Health {
    was_running: bool,
    unexpected: bool,
    last_stop: String,
}
impl Health {
    fn update(&mut self, v: &mut Value) {
        let last = &v["jobs"][0];
        let expected = last["action"] == "stop"
            && matches!(last["status"].as_str(), Some("running" | "done"))
            && last["id"] != self.last_stop;
        let restarting = last["action"] == "restart" && last["status"] == "running";
        match v["service"].as_str() {
            Some("running") => {
                self.was_running = true;
                self.unexpected = false;
                if last["action"] == "stop" && last["status"] == "done" {
                    self.last_stop = last["id"].as_str().unwrap_or_default().into()
                }
            }
            Some("stopped") if self.was_running && !restarting => {
                self.unexpected = !expected;
                self.was_running = false;
                if expected {
                    self.last_stop = last["id"].as_str().unwrap_or_default().into()
                }
            }
            _ => {}
        }
        v["unexpectedStop"] = json!(self.unexpected);
    }
}
pub fn start(app: Shared) {
    timing::start(app.clone());
    tokio::spawn(async move {
        let mut history = History::default();
        let mut health = Health::default();
        let mut interval = tokio::time::interval(Duration::from_secs(5));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let a = app.clone();
            let Ok((h, result)) = tokio::task::spawn_blocking(move || {
                let added = history.collect(&a.root);
                let result = a.snapshot().map(|mut v| {
                    v["serverTime"] = json!(timing::timestamp(std::time::SystemTime::now()));
                    v["cursor"] = json!(history.seq);
                    v["logs"] = json!(history.tail);
                    v["added"] = json!(added);
                    v
                });
                (history, result)
            })
            .await
            else {
                break;
            };
            history = h;
            if let Ok(mut v) = result {
                health.update(&mut v);
                app.feed.send_modify(|prev| {
                    if let Some(timing) = prev.get("liveTiming") {
                        v["liveTiming"] = timing.clone();
                    }
                    *prev = Arc::new(v);
                });
            }
        }
    });
}
fn delta(previous: &Value, s: &Value, viewer: bool) -> Value {
    let mut out = json!({"version":VERSION});
    for (k, v) in s.as_object().unwrap() {
        if matches!(k.as_str(), "added" | "logs") || previous[k] == *v {
            continue;
        }
        out[k] = v.clone()
    }
    if !viewer && previous["cursor"] != s["cursor"] {
        if previous["cursor"].as_u64().and_then(|i| i.checked_add(1)) == s["cursor"].as_u64() {
            out["append"] = s["added"].clone()
        } else {
            out["logs"] = s["logs"].clone()
        }
    }
    out
}
pub async fn events(State(app): State<Shared>, h: HeaderMap, ws: WebSocketUpgrade) -> Response {
    if app.device(&h).is_err() {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    ws.on_upgrade(move |mut sock| async move {
        let mut rx: watch::Receiver<_> = app.feed.subscribe();
        rx.mark_changed();
        let mut previous = Value::Null;
        loop {
            let outgoing = tokio::select! {
                changed = rx.changed() => {
                    if changed.is_err() { break }
                    let snap = rx.borrow_and_update().clone();
                    if snap.is_null() { continue }
                    let device = match app.device(&h) {
                        Ok(device) => device,
                        Err(e) => {
                            if e.to_string() == "unauthorized" {
                                use axum::extract::ws::{close_code, CloseFrame};
                                let close = Message::Close(Some(CloseFrame {
                                    code: close_code::POLICY,
                                    reason: "unauthorized".into(),
                                }));
                                let _ = tokio::time::timeout(Duration::from_secs(4), sock.send(close)).await;
                            }
                            break;
                        }
                    };
                    let mut current = (*snap).clone();
                    device.filter(&mut current);
                    let reset = previous["role"] != current["role"];
                    let mut update = delta(if reset { &Value::Null } else { &previous }, &current, !device.allow("logs"));
                    if reset { update["reset"] = json!(true) }
                    previous = current;
                    Message::Text(update.to_string().into())
                }
                msg = sock.recv() => match msg {
                    Some(Ok(Message::Ping(p))) => Message::Pong(p),
                    Some(Ok(Message::Pong(_))) => continue,
                    _ => break,
                }
            };
            if !matches!(tokio::time::timeout(Duration::from_secs(4),sock.send(outgoing)).await,Ok(Ok(()))) { break }
        }
    })
}
#[test]
fn alert_and_delta() {
    let mut health = Health::default();
    let mut v = json!({"service":"running","jobs":[{"action":"restart","status":"done"}],"logs":"history","cursor":1});
    health.update(&mut v);
    let prior = v.clone();
    v["service"] = json!("stopped");
    health.update(&mut v);
    assert_eq!(v["unexpectedStop"], true);
    assert!(delta(&prior, &v, false).get("logs").is_none());
    v["added"] = json!("next");
    v["cursor"] = json!(2);
    assert_eq!(delta(&prior, &v, false)["append"], "next");
    assert!(delta(&prior, &v, true).get("append").is_none());
}
#[test]
fn rotate_and_append() -> Result<()> {
    let d = tempfile::tempdir()?;
    let p = d.path().join("log");
    let mut cursor = Cursor::default();
    fs::write(&p, "line\npart")?;
    assert_eq!(cursor.read(&p)?, "line\n");
    fs::write(&p, "line\npartial\n")?;
    assert_eq!(cursor.read(&p)?, "partial\n");
    assert_eq!(cursor.read(&p)?, "");
    fs::write(&p, "new\n")?;
    assert_eq!(cursor.read(&p)?, "[log rotated]\nnew\n");
    Ok(())
}
