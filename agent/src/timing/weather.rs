// Dedicated server build 256. Only expose validated weather fields. Never
// retain or forward the diagnostic packet or its connection table.
use super::*;
use std::net::{Ipv4Addr, UdpSocket};

fn parse(packet: &[u8], now: u64) -> Option<Value> {
    if !(107..=2048).contains(&packet.len()) || packet[0] != 0xbe {
        return None;
    }
    let float = |i: usize| {
        let n = f32::from_le_bytes(packet.get(i..i + 4)?.try_into().ok()?);
        n.is_finite().then_some(n)
    };
    if float(1)? < 0.0 {
        return None;
    }
    let mut i = 7;
    for _ in 0..7 {
        match packet[i] {
            0 => i += 1,
            1 => {
                float(i + 1)?;
                i += 5;
            }
            _ => return None,
        }
    }
    i += 23 + 28;
    let air = float(i)?;
    let road = float(i + 4)?;
    float(i + 8)?;
    float(i + 12)?;
    let cloud = float(i + 16)?;
    let rain = float(i + 20)?;
    if !(-60.0..=80.0).contains(&air)
        || !(-60.0..=120.0).contains(&road)
        || !(0.0..=1.0).contains(&cloud)
        || !(0.0..=1.0).contains(&rain)
        || !(0.0..=86400.0).contains(&float(i + 36)?)
    {
        return None;
    }
    i += 40;
    let count = *packet.get(i)?;
    i += 1;
    for _ in 0..count {
        i += 9 + u16::from_le_bytes(packet.get(i + 5..i + 7)?.try_into().ok()?) as usize;
    }
    if packet.len() != i + 1 + 4 * (*packet.get(i)? as usize) {
        return None;
    }
    Some(json!({"at":now,"ambient":air,"road":road,"cloud":cloud,"rain":rain,"wetness":null}))
}

#[derive(Default)]
pub(super) struct Receiver {
    socket: Option<UdpSocket>,
    port: u16,
    pub state: &'static str,
    pub sample: Value,
}
impl Receiver {
    pub fn poll(&mut self, running: bool, configured: &Value, now: u64) -> bool {
        let previous = self.state;
        let port = configured
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .unwrap_or(0);
        if !running || self.port != port {
            *self = Self {
                port,
                ..Self::default()
            };
        }
        if !running || port == 0 {
            self.state = if running { "disabled" } else { "stopped" };
            return previous != self.state;
        }
        if self.socket.is_none() {
            let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, port)).and_then(|s| {
                s.set_nonblocking(true)?;
                Ok(s)
            });
            match socket {
                Ok(s) => {
                    self.socket = Some(s);
                    self.state = "waiting";
                }
                Err(_) => {
                    self.state = "bind";
                    return previous != self.state;
                }
            }
        }
        let mut buf = [0; 2049];
        let mut received = false;
        let mut invalid = false;
        for _ in 0..32 {
            match self.socket.as_ref().unwrap().recv_from(&mut buf) {
                Ok((n, addr)) if addr.ip() == Ipv4Addr::LOCALHOST => {
                    if let Some(sample) = parse(&buf[..n], now) {
                        self.sample = sample;
                        received = true;
                        self.state = "live";
                    } else {
                        invalid = true;
                    }
                }
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => break,
                Err(_) => {
                    self.socket = None;
                    self.sample = Value::Null;
                    self.state = "error";
                    break;
                }
            }
        }
        if self.sample["at"]
            .as_u64()
            .is_some_and(|at| now.saturating_sub(at) >= 5000)
        {
            self.sample = Value::Null;
            self.state = "stale";
        }
        if invalid && self.sample.is_null() {
            self.state = "format";
        }
        received || previous != self.state
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn captures() -> Vec<Vec<u8>> {
        include_str!("../../research/direct-256/empty-256.tsv")
            .lines()
            .skip(1)
            .map(|row| {
                let hex = row.split('\t').next_back().unwrap();
                (0..hex.len())
                    .step_by(2)
                    .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).unwrap())
                    .collect()
            })
            .collect()
    }
    #[test]
    fn captures_and_variable_layout() {
        let packets = captures();
        assert_eq!(packets.len(), 47);
        for p in &packets {
            assert!(parse(p, 1).is_some());
        }
        let p = &packets[0];
        let expected = parse(p, 1).unwrap();
        assert!((expected["ambient"].as_f64().unwrap() - 15.93).abs() < 0.01);
        for flags in 0..128 {
            let mut q = p[..7].to_vec();
            for bit in 0..7 {
                if flags & (1 << bit) != 0 {
                    q.extend([1, 0, 0, 0, 0]);
                } else {
                    q.push(0);
                }
            }
            q.extend(&p[14..105]);
            q.extend([
                1, 0, 0, 0, 0, 0, 4, 0, b't', b'e', b's', b't', 0, 0, 1, 1, 2, 3, 4,
            ]);
            assert_eq!(parse(&q, 1), Some(expected.clone()));
            for len in 0..q.len() {
                assert!(parse(&q[..len], 1).is_none());
            }
        }
        let mut bad = p.clone();
        bad[65..69].copy_from_slice(&f32::NAN.to_le_bytes());
        assert!(parse(&bad, 1).is_none());
    }
    #[test]
    fn loopback_and_expiry() -> Result<()> {
        let mut rx = Receiver::default();
        let bind = || UdpSocket::bind((Ipv4Addr::LOCALHOST, 0));
        let other = bind()?;
        let target = other.local_addr()?;
        let port = json!(target.port());
        rx.poll(true, &port, 10);
        assert_eq!(rx.state, "bind");
        drop(other);
        rx.poll(true, &port, 1000);
        assert_eq!(rx.state, "waiting");
        bind()?.send_to(&captures()[0], target)?;
        assert!(rx.poll(true, &port, 1500));
        assert_eq!(rx.state, "live");
        assert_eq!(rx.sample["at"], 1500);
        assert!(rx.poll(true, &port, 6500));
        assert!(rx.sample.is_null());
        assert_eq!(rx.state, "stale");
        rx.poll(false, &port, 7500);
        assert!(UdpSocket::bind(target).is_ok());
        Ok(())
    }
}
