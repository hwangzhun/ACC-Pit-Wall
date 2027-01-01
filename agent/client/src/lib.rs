use anyhow::{ensure, Context, Result};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{net::SocketAddr, sync::Arc, time::Duration};
use tokio::time::timeout;
use tokio_tungstenite::tungstenite::{Error as WsError, Message};
use tokio_tungstenite::{tungstenite::client::IntoClientRequest, Connector};
include!("../../protocol.rs");
const HOST: &str = "agent.pitwall.invalid";
pub struct Client {
    addresses: Vec<SocketAddr>,
    cert: Vec<u8>,
    http: reqwest::Client,
    token: String,
}
impl Client {
    pub async fn new(host: &str, port: u16, certificate: &str, token: String) -> Result<Self> {
        let addresses: Vec<_> = timeout(
            Duration::from_secs(5),
            tokio::net::lookup_host((host, port)),
        )
        .await??
        .collect();
        ensure!(!addresses.is_empty(), "invalid address");
        let cert = B64.decode(certificate)?;
        let http = reqwest::Client::builder()
            .no_proxy()
            .use_rustls_tls()
            .tls_built_in_root_certs(false)
            .add_root_certificate(reqwest::Certificate::from_der(&cert)?)
            .redirect(reqwest::redirect::Policy::none())
            .resolve_to_addrs(HOST, &addresses)
            .connect_timeout(Duration::from_secs(5))
            .timeout(Duration::from_secs(80))
            .build()?;
        Ok(Self {
            addresses,
            cert,
            http,
            token,
        })
    }
    pub fn fingerprint(&self) -> String {
        format!("{:x}", Sha256::digest(&self.cert))
    }
    fn url(&self, path: &str) -> String {
        format!("https://{HOST}:{}{API}/{path}", self.addresses[0].port())
    }
    async fn response(req: reqwest::RequestBuilder) -> Result<Value> {
        let r = req
            .header("x-pitwall-version", VERSION)
            .send()
            .await
            .map_err(|e| {
                let detail = format!("{e:?}");
                if detail.to_lowercase().contains("certificate") {
                    anyhow::anyhow!("CERTIFICATE")
                } else {
                    anyhow::anyhow!("NETWORK: {e}")
                }
            })?;
        ensure!(
            r.status().is_success(),
            "HTTP_{} {}",
            r.status().as_u16(),
            r.text().await?
        );
        Ok(r.json().await?)
    }
    pub async fn pair(&self, code: &str) -> Result<Value> {
        self.pair_named(code, "").await
    }
    pub async fn pair_named(&self, code: &str, name: &str) -> Result<Value> {
        let v = Self::response(self.http.get(self.url("health"))).await?;
        ensure!(v["version"] == VERSION, "API version mismatch");
        Self::response(
            self.http
                .post(self.url("pair"))
                .json(&json!({"code":code,"name":name})),
        )
        .await
    }
    pub async fn get(&self, path: &str) -> Result<Value> {
        Self::response(self.http.get(self.url(path)).bearer_auth(&self.token)).await
    }
    pub async fn submit(&self, path: &str, id: &str, v: &Value) -> Result<Value> {
        let url = self.url(path);
        let req = if path == "config" {
            self.http.put(url)
        } else {
            self.http.post(url)
        };
        Self::response(
            req.bearer_auth(&self.token)
                .header("x-request-id", id)
                .json(v),
        )
        .await
    }
    pub async fn update_agent(&self, release: Vec<u8>) -> Result<Value> {
        Self::response(
            self.http.post(self.url("agent/update"))
                .bearer_auth(&self.token)
                .body(release),
        ).await
    }
    pub async fn upload(&self, bytes: &[u8], progress: impl Fn(usize)) -> Result<()> {
        ensure!(
            format!("{:x}", Sha256::digest(bytes)) == PACKAGE,
            "unapproved package"
        );
        let remote = self.get("packages/offset").await?;
        let mut offset = remote["size"].as_u64().context("bad offset")? as usize;
        if offset > bytes.len()
            || remote["digest"] != format!("{:x}", Sha256::digest(&bytes[..offset]))
        {
            offset = 0
        }
        while offset < bytes.len() {
            let end = (offset + CHUNK).min(bytes.len());
            let r = Self::response(
                self.http
                    .put(self.url("packages/chunk"))
                    .bearer_auth(&self.token)
                    .header("x-offset", offset)
                    .body(bytes[offset..end].to_vec()),
            )
            .await?;
            ensure!(r == end, "upload offset conflict");
            offset = end;
            progress(offset * 100 / bytes.len())
        }
        Ok(())
    }
    pub async fn watch(&self, send: impl Fn(Value) -> Result<()>) -> Result<()> {
        let mut roots = rustls::RootCertStore::empty();
        roots.add(self.cert.clone().into())?;
        let tls = rustls::ClientConfig::builder_with_provider(Arc::new(
            rustls::crypto::ring::default_provider(),
        ))
        .with_safe_default_protocol_versions()?
        .with_root_certificates(roots)
        .with_no_client_auth();
        let mut req = self
            .url("events")
            .replacen("https", "wss", 1)
            .into_client_request()?;
        req.headers_mut()
            .insert("authorization", format!("Bearer {}", self.token).parse()?);
        let mut connected = None;
        let mut last = String::from("NETWORK");
        for addr in &self.addresses {
            let tls = tls.clone();
            let req = req.clone();
            let attempt = timeout(Duration::from_secs(6), async {
                let tcp = tokio::net::TcpStream::connect(addr).await?;
                tokio_tungstenite::client_async_tls_with_config(
                    req,
                    tcp,
                    None,
                    Some(Connector::Rustls(Arc::new(tls))),
                )
                .await
            })
            .await;
            match attempt {
                Ok(Ok((socket, _))) => {
                    connected = Some(socket);
                    break;
                }
                Ok(Err(WsError::Http(r))) => anyhow::bail!("HTTP_{}", r.status().as_u16()),
                Ok(Err(e)) => {
                    if e.to_string().to_lowercase().contains("certificate") {
                        last = "CERTIFICATE".into()
                    }
                }
                Err(_) => {}
            }
        }
        let mut ws = connected.ok_or_else(|| anyhow::anyhow!(last))?;
        let mut ping = None;
        let mut rtt = None;
        let mut snapshot = json!({});
        let mut deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        while let Some(msg) = tokio::time::timeout_at(deadline, ws.next()).await? {
            match msg? {
                Message::Pong(_) => {
                    if let Some(start) = ping.take() {
                        rtt = Some(std::time::Instant::elapsed(&start).as_millis() as u64)
                    }
                }
                Message::Text(text) => {
                    let mut patch: Value = serde_json::from_str(&text)?;
                    ensure!(patch["version"] == VERSION, "API version mismatch");
                    deadline = tokio::time::Instant::now() + Duration::from_secs(15);
                    if patch["reset"] == true {
                        snapshot = json!({"jobs":[],"logs":"","results":[]})
                    }
                    if let Some(extra) = patch.as_object_mut().unwrap().remove("append") {
                        let log = format!(
                            "{}{}",
                            snapshot["logs"].as_str().unwrap_or_default(),
                            extra.as_str().unwrap_or_default()
                        );
                        let mut cut = log.len().saturating_sub(131072);
                        while !log.is_char_boundary(cut) {
                            cut += 1
                        }
                        snapshot["logs"] = json!(&log[cut..]);
                    }
                    snapshot
                        .as_object_mut()
                        .unwrap()
                        .extend(patch.as_object().unwrap().clone());
                    snapshot["rtt"] = json!(rtt);
                    send(snapshot.clone())?;
                    ping = Some(std::time::Instant::now());
                    timeout(
                        Duration::from_secs(3),
                        ws.send(Message::Ping(Default::default())),
                    )
                    .await??;
                }
                Message::Close(Some(frame))
                    if frame.code == tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode::Policy
                        && frame.reason == "unauthorized" =>
                {
                    anyhow::bail!("HTTP_401 unauthorized")
                }
                Message::Close(_) => break,
                _ => {}
            }
        }
        anyhow::bail!("Agent disconnected")
    }
}
