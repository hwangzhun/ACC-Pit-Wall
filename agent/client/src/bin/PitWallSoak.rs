// Separate disposable pairing. Never log the bundle, token or snapshot contents.
use anyhow::{ensure, Context, Result};
use pitwall_client::Client;
use std::{
    io::{self, BufRead},
    time::{Duration, Instant},
};
use tokio::time::timeout;
#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().collect();
    ensure!(
        args.len() == 4,
        "PitWallSoak HOST PORT SECONDS < pairing-bundle"
    );
    let port = args[2].parse()?;
    let seconds: u64 = args[3].parse()?;
    ensure!(seconds >= 10, "use at least 10 seconds");
    let mut bundle = String::new();
    io::stdin().lock().read_line(&mut bundle)?;
    let (cert, code) = bundle.trim().split_once('.').context("invalid bundle")?;
    let pair = Client::new(&args[1], port, cert, String::new())
        .await?
        .pair(code)
        .await?;
    eprintln!("Revoke this temporary device after testing: {}", pair["id"]);
    let token = pair["token"].as_str().context("missing token")?;
    let start = Instant::now();
    let duration = Duration::from_secs(seconds);
    let mut disconnects = 0;
    let count = std::cell::Cell::new(0u64);
    println!("elapsed_seconds,samples,reconnects,rtt_ms,service");
    while start.elapsed() < duration {
        let remaining = duration.saturating_sub(start.elapsed());
        let session = async {
            let client = Client::new(&args[1], port, cert, token.into()).await?;
            client.get("status").await?;
            client
                .watch(|v| {
                    count.set(count.get() + 1);
                    println!(
                        "{},{},{},{},{}",
                        start.elapsed().as_secs(),
                        count.get(),
                        disconnects,
                        v["rtt"],
                        v["service"]
                    );
                    Ok(())
                })
                .await
        };
        if let Ok(result) = timeout(remaining, session).await {
            if let Err(e) = result {
                eprintln!("{}s: {e}", start.elapsed().as_secs());
                let msg = e.to_string();
                if ["401", "403", "CERTIFICATE", "version mismatch"]
                    .iter()
                    .any(|t| msg.contains(t))
                {
                    return Err(e);
                }
            }
            disconnects += 1;
            tokio::time::sleep(Duration::from_secs(2)).await;
        }
    }
    ensure!(
        count.get() >= seconds / 5 && disconnects == 0,
        "gaps or reconnects detected, review CSV"
    );
    Ok(())
}
