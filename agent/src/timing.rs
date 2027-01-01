// Read only dedicated server output. Merge delayed native and service output by matching each mirrored event once.
use super::*;
use serde::Serialize;
use std::{
    collections::{BTreeMap, VecDeque},
    time::SystemTime,
};
mod results;
mod weather;

#[cfg(windows)]
pub(super) fn is_event(line: &str) -> bool {
    [
        "Server starting with version ",
        "Track ",
        "Session changed: ",
        "Detected sessionPhase ",
        "No drivers around, resetting session",
        "Weekend reset, clearing entry list with ",
        "Session completed: ",
        "Creating new car connection: carId ",
        "Recognized reconnect: carId ",
        "car ",
        "Executing driver swap for carId ",
        "CarID ",
        "New laptime: ",
    ]
    .iter()
    .any(|prefix| line.starts_with(prefix))
}

pub use results::standings;

fn text(v: &Value) -> String {
    v.as_str()
        .unwrap_or_default()
        .chars()
        .filter(|c| !c.is_control())
        .take(96)
        .collect()
}
fn items(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}
pub(super) fn timestamp(t: SystemTime) -> u64 {
    t.duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}
fn kind(s: &str) -> Option<&'static str> {
    match s.trim().to_lowercase().as_str() {
        "p" | "practice" | "free practice" => Some("P"),
        "q" | "qualifying" => Some("Q"),
        "r" | "race" => Some("R"),
        _ => None,
    }
}
fn track(s: &str) -> Option<&str> {
    (!s.is_empty() && s.len() < 64 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_'))
        .then_some(s)
}
fn number(s: &str) -> Option<u32> {
    s.parse::<u32>().ok().filter(|n| *n < i32::MAX as u32)
}
// Configured rosters are hints only. They never identify the current driver.
type Roster = BTreeMap<u32, Option<(String, Vec<String>)>>;
fn config_summary(root: &Path, roster: &mut Roster) -> Value {
    let cfg = config::read_cfg(root).unwrap_or_default();
    roster.clear();
    for entry in items(&cfg["entryList"]["entries"]).take(512) {
        let Some(n) = entry["raceNumber"]
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .filter(|&n| n > 0)
        else {
            continue;
        };
        let names = items(&entry["drivers"])
            .take(32)
            .map(results::driver)
            .filter(|n| !n.is_empty())
            .collect();
        roster
            .entry(n)
            .and_modify(|v| *v = None)
            .or_insert(Some((text(&entry["teamName"]), names)));
    }
    let e = &cfg["event"];
    let s = &cfg["settings"];
    let sessions = items(&e["sessions"])
        .take(64)
        .map(|v| {
            json!({"kind":v["sessionType"].as_str().and_then(kind),
        "minutes":v["sessionDurationMinutes"].as_u64(),"multiplier":v["timeMultiplier"].as_u64()})
        })
        .collect::<Vec<_>>();
    let dir = root.join("results");
    json!({"track":e["track"].as_str().and_then(track),"name":text(&s["serverName"]),
        "maxCars":s["maxCarSlots"].as_u64(),"dump":s["dumpLeaderboards"].as_u64(),
        "diagnosticsPort":cfg["configuration"]["serverDiagnosticsUdpPort"].as_u64(),
        "directory":config::safe(&dir).is_ok() && dir.is_dir(),
        "sessions":sessions,"ambient":e["ambientTemp"].as_f64(),"cloud":e["cloudLevel"].as_f64(),
        "rain":e["rain"].as_f64(),"randomness":e["weatherRandomness"].as_u64()})
}
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
struct Car {
    id: u32,
    number: Option<u32>,
    model: Option<u32>,
    online: Option<bool>,
    laps: u32,
    last: Option<u32>,
    best: Option<u32>,
    unflagged_best: Option<u32>,
    #[serde(skip)]
    finish_marker: Option<(u32, bool)>,
    splits: [Option<u32>; 3],
    best_splits: [Option<u32>; 3],
    last_split: Option<u32>,
    history: VecDeque<Value>,
    #[serde(rename = "currentSplits")]
    pending: [Option<u32>; 3],
    #[serde(skip)]
    last_key: Option<(u64, u32)>,
}
#[derive(Default)]
struct Race {
    epoch: u64,
    track: String,
    kind: Option<&'static str>,
    phase: &'static str,
    start_tick: Option<u64>,
    end_tick: Option<u64>,
    ended: Option<u64>,
    updated: Option<u64>,
    result: Option<String>,
    cars: BTreeMap<u32, Car>,
    events: VecDeque<Value>,
    partial: bool,
    lap_log: Option<&'static str>,
    split_log: Option<&'static str>,
    join_log: Option<&'static str>,
}
impl Race {
    fn reset(&mut self, keep_entries: bool, now: u64) {
        let mut next = Self {
            epoch: self.epoch.saturating_add(1).max(now),
            track: self.track.clone(),
            ..Self::default()
        };
        if keep_entries {
            for (&id, c) in &self.cars {
                if c.online == Some(true) {
                    next.cars.insert(
                        id,
                        Car {
                            id,
                            number: c.number,
                            model: c.model,
                            online: c.online,
                            ..Car::default()
                        },
                    );
                }
            }
        }
        *self = next;
    }
    fn event(&mut self, now: u64, code: &str, car: Option<u32>, time: Option<u32>) {
        self.events
            .push_front(json!({"at":now,"code":code,"id":car,"time":time}));
        self.events.truncate(100);
    }
    fn car(&mut self, id: u32) -> Option<&mut Car> {
        if self.cars.len() >= 512 && !self.cars.contains_key(&id) {
            return None;
        }
        Some(self.cars.entry(id).or_insert_with(|| Car {
            id,
            ..Car::default()
        }))
    }
    fn set_phase(&mut self, phase: &'static str, now: u64) {
        if phase == self.phase {
            return;
        }
        if matches!(phase, "waiting" | "pre" | "formation" | "active")
            && (self.ended.is_some() || self.phase == "overtime" || self.phase == "active")
        {
            let previous = self.kind;
            self.reset(true, now);
            self.kind = previous;
        }
        self.phase = phase;
        if phase == "over" {
            self.ended = Some(now)
        }
        self.event(now, phase, None, None);
    }

    #[cfg(test)]
    fn line(&mut self, raw: &str, now: u64) -> Option<()> {
        self.read_line(raw, now, "native", false)
    }

    fn read_line(
        &mut self,
        raw: &str,
        now: u64,
        source: &'static str,
        secondary: bool,
    ) -> Option<()> {
        let (tick, line) = log_message(raw);
        // Server build 256 logs the crossing clock in New Split. Only the
        // indexed CarID record carries the actual duration of a sector.
        if line.starts_with("New Split:") {
            return None;
        }
        let timing = line.starts_with("CarID ") || line.starts_with("New laptime: ");
        if timing && self.phase == "over" {
            return None;
        }
        if secondary {
            if !timing {
                return None;
            }
            let id = line
                .strip_prefix("CarID ")
                .or_else(|| line.split_once(" for carId ").map(|(_, rest)| rest))?;
            if self
                .cars
                .get(&number(id.split_whitespace().next()?)?)?
                .online
                != Some(true)
            {
                return None;
            }
        }
        if line.starts_with("Server starting with version ")
            || line == "[log rotated]"
            || line == "[earlier log omitted]"
        {
            self.reset(false, now);
            self.track.clear();
            self.partial = line.starts_with('[');
            return Some(());
        }
        if let Some(t) = line
            .strip_prefix("Track ")
            .and_then(|s| s.strip_suffix(" was set and updated"))
            .and_then(track)
        {
            if !self.track.is_empty() && self.track != t {
                self.reset(false, now)
            }
            self.track = t.into();
            return Some(());
        }
        if let Some(s) = line.strip_prefix("Session changed: ") {
            let target = s.split_once(" -> ")?.1;
            let new =
                kind(target).or_else(|| target.rsplit_once(' ').and_then(|(s, _)| kind(s)))?;
            self.reset(true, now);
            self.kind = Some(new);
            self.event(now, "changed", None, None);
        } else if let Some(s) = line.strip_prefix("Detected sessionPhase ") {
            let target = s.split_once(" -> ")?.1;
            let (phase, label) = target.split_once(" (").unwrap_or((target, ""));
            let detected = kind(label.trim_end_matches(')'));
            let key = match phase.trim_matches(['<', '>']) {
                "waiting for drivers" => "waiting",
                "pre session" => "pre",
                "formation" | "doubleFile" => "formation",
                "session" => "active",
                "session overtime" => "overtime",
                "session completed" => "over",
                _ => return None,
            };
            self.set_phase(key, now);
            if key == "active" && self.start_tick.is_none() {
                self.start_tick = tick;
            }
            if key == "over" && self.end_tick.is_none() {
                self.end_tick = tick;
            }
            self.kind = detected.or(self.kind);
        } else if line == "No drivers around, resetting session"
            || line.starts_with("Weekend reset, clearing entry list with ")
        {
            self.reset(false, now);
            self.set_phase("waiting", now);
        } else if line.starts_with("Session completed: ") {
            if let Some((pair, _)) = line
                .strip_prefix("Session completed: ")
                .and_then(|s| s.split_once(" with "))
            {
                if let Some((left, right)) = pair.split_once('/') {
                    self.kind = kind(left).or_else(|| kind(right)).or(self.kind);
                }
            }
            self.set_phase("over", now);
            self.end_tick = self.end_tick.or(tick);
        } else if let Some(s) = line
            .strip_prefix("Creating new car connection: carId ")
            .or_else(|| line.strip_prefix("Recognized reconnect: carId "))
        {
            let (id, rest) = s.split_once(", carModel ")?;
            let (model, num) = rest.split_once(", raceNumber #")?;
            let (id, model, num) = (number(id)?, number(model)?, number(num)?);
            let car = self.car(id)?;
            if car.number.is_some() && car.number != Some(num) {
                *car = Car {
                    id,
                    ..Car::default()
                }
            }
            let joined = car.online != Some(true);
            car.number = Some(num);
            car.model = Some(model);
            car.online = Some(true);
            if joined {
                self.join_log = Some(source);
                self.event(now, "join", Some(id), None)
            }
        } else if let Some(s) = line
            .strip_prefix("car ")
            .and_then(|s| s.strip_suffix(" has no driving connection anymore, will remove it"))
        {
            let id = number(s)?;
            let car = self.cars.get_mut(&id)?;
            car.online = Some(false);
            car.finish_marker = None;
            car.pending = [None; 3];
            car.last_split = None;
            self.event(now, "leave", Some(id), None)
        } else if let Some(s) = line.strip_prefix("Executing driver swap for carId ") {
            let id = number(s.split_whitespace().next()?)?;
            if let Some(car) = self.cars.get_mut(&id) {
                car.finish_marker = None;
                car.pending = [None; 3];
                car.last_split = None;
            }
            self.event(now, "swap", Some(id), None)
        } else if let Some((id, time)) = line
            .strip_prefix("CarID ")
            .and_then(|s| s.split_once(" : lap closed ("))
        {
            let time = number(time.strip_suffix(')')?).filter(|&t| t > 0)?;
            self.finish_lap(number(id)?, time, tick, None, true, false, now, source)?;
        } else if let Some(s) = line.strip_prefix("CarID ") {
            let (id, rest) = s.split_once(" : new split on sector ")?;
            let (idx, time) = rest.strip_suffix(')')?.split_once(" (")?;
            // Preserve only unambiguous, complete 0..2 sector sequences.
            let idx = number(idx)? as usize;
            let time = number(time).filter(|&v| v > 0)?;
            if idx > 2 {
                return None;
            }
            let car = self.car(number(id)?)?;
            if idx == 0 {
                car.pending = [None; 3]
            }
            car.finish_marker = None;
            car.pending[idx] = Some(time);
            car.last_split = Some(time);
            self.split_log = Some(source);
        } else if let Some(s) = line.strip_prefix("New laptime: ") {
            let (time, rest) = s.split_once(" for carId ")?;
            let (id, flags) = rest.split_once(" with lapstates: ")?;
            let (id, time) = (number(id)?, number(time).filter(|v| *v > 0)?);
            let (flags, raw) = flags.strip_suffix(')')?.split_once("(raw ")?;
            let raw = raw.parse::<i32>().ok()?;
            let flags = flags.trim();
            // Do not assume that a numeric flag of zero is a valid lap.
            let valid = match flags.to_ascii_lowercase().as_str() {
                "valid" | "validforbest" => Some(true),
                "invalid" | "cut" | "hascut" | "isoutlap" | "isinlap" => Some(false),
                _ => None,
            };
            self.finish_lap(
                id,
                time,
                tick,
                valid,
                false,
                raw == 0 && flags.is_empty(),
                now,
                source,
            )?;
        } else {
            return None;
        }
        self.updated = Some(now);
        Some(())
    }

    // Build 256 writes both "lap closed" and "New laptime" for one finish.
    // The latter supplies flags. A sector or another same-kind finish starts
    // a new observation, even when two consecutive lap times are identical.
    #[allow(clippy::too_many_arguments)]
    fn finish_lap(
        &mut self,
        id: u32,
        time: u32,
        tick: Option<u64>,
        valid: Option<bool>,
        closed: bool,
        unflagged: bool,
        now: u64,
        source: &'static str,
    ) -> Option<()> {
        let fastest = self.cars.values().filter_map(|c| c.best).min();
        let car = self.car(id)?;
        let paired = car.finish_marker == Some((time, !closed));
        let key = tick.map(|v| (v, time));
        if paired {
            car.finish_marker = None;
            if closed {
                return Some(());
            }
            car.history.back_mut()?["valid"] = json!(valid);
        } else {
            if key.is_some() && car.last_key == key {
                return None;
            }
            car.finish_marker = Some((time, closed));
            car.last_split = None;
            let mut splits = std::mem::take(&mut car.pending);
            if splits.iter().any(Option::is_none)
                || splits
                    .iter()
                    .flatten()
                    .map(|&t| t as u64)
                    .sum::<u64>()
                    .abs_diff(time as u64)
                    > 5
            {
                splits = [None; 3];
            }
            car.splits = splits;
            car.laps = car.laps.saturating_add(1);
            car.last = Some(time);
            car.history
                .push_back(json!({"time":time,"valid":valid,"number":car.laps,"splits":splits}));
            if car.history.len() > 20 {
                car.history.pop_front();
            }
        }
        car.last_key = key;
        if unflagged {
            car.unflagged_best = Some(car.unflagged_best.unwrap_or(time).min(time));
        }
        let mut event = if valid == Some(false) {
            "invalid"
        } else {
            "lap"
        };
        if valid == Some(true) {
            for (best, split) in car.best_splits.iter_mut().zip(car.splits) {
                if let Some(t) = split {
                    *best = Some(best.unwrap_or(t).min(t))
                }
            }
            if car.best.is_none_or(|v| time < v) {
                car.best = Some(time);
                event = if fastest.is_none_or(|v| time < v) {
                    "fastest"
                } else {
                    "personal"
                };
            }
        }
        self.lap_log = Some(source);
        if paired {
            if let Some(e) = self
                .events
                .iter_mut()
                .find(|e| e["id"] == id && e["time"] == time)
            {
                e["code"] = json!(event);
            }
        } else {
            self.event(now, event, Some(id), Some(time));
        }
        Some(())
    }
}
fn log_message(raw: &str) -> (Option<u64>, &str) {
    let raw = raw.trim().trim_start_matches('\u{feff}');
    if let Some((ts, msg)) = raw.split_once(": ") {
        if let Ok(t) = ts.parse() {
            return (Some(t), msg.trim_start());
        }
    }
    (None, raw)
}

// Native output includes a tick prefix, WinSW output doesn't. Keep a bounded
// receipt per accepted event, including across delayed session changes. A
// repeated time on the same source is a new lap, not a duplicate.
#[derive(Default)]
struct Mirrors(VecDeque<(u64, u8, u64)>);
impl Mirrors {
    fn ingest(&mut self, race: &mut Race, raw: &str, now: u64, index: usize) -> bool {
        use std::hash::{DefaultHasher, Hash, Hasher};
        let line = log_message(raw).1;
        if line.is_empty() || line.starts_with("New Split:") {
            return false;
        }
        let mut hash = DefaultHasher::new();
        line.hash(&mut hash);
        let id = hash.finish();
        let bit = 1 << index;
        if let Some((_, seen, epoch)) = self
            .0
            .iter_mut()
            .find(|(k, seen, _)| *k == id && *seen & bit == 0)
        {
            *seen |= bit;
            // stdout can precede the timestamped native copy by minutes.
            if *epoch == race.epoch && index == 0 {
                let phase = line
                    .strip_prefix("Detected sessionPhase ")
                    .and_then(|s| s.split_once(" -> "))
                    .and_then(|(_, to)| to.split(" (").next());
                if race.start_tick.is_none() && matches!(phase, Some("<session>" | "session")) {
                    race.start_tick = log_message(raw).0;
                    return race.start_tick.is_some();
                }
                if race.end_tick.is_none()
                    && race.ended.is_some()
                    && (matches!(phase, Some("<session completed>" | "session completed"))
                        || line.starts_with("Session completed: "))
                {
                    race.end_tick = log_message(raw).0;
                    return race.end_tick.is_some();
                }
            }
            return false;
        }
        let source = ["native", "stdout", "stderr", "console"][index];
        if race.read_line(raw, now, source, index == 2).is_none() {
            return false;
        }
        if self.0.len() >= 2048 {
            self.0.pop_front();
        }
        self.0.push_back((id, bit, race.epoch));
        true
    }
}
#[derive(Default)]
struct Monitor {
    race: Race,
    cursors: [monitor::Cursor; 3],
    mirrors: Mirrors,
    console: monitor::Cursor,
    last_beat: Option<u64>,
    direct: bool,
    weather: weather::Receiver,
    pid: String,
    process_start: Option<u64>,
    native_delay: Option<u64>,
    config: Value,
    rev: Value,
    available: bool,
    checked: Vec<String>,
    roster: Roster,
    source_was_stale: bool,
    running: bool,
}
impl Monitor {
    fn tick_time(&self, tick: Option<u64>, now: u64) -> Option<u64> {
        self.process_start
            .zip(tick)
            .and_then(|(base, tick)| base.checked_add(tick))
            .filter(|&at| at <= now)
    }
    fn match_result(&mut self, root: &Path, names: &Value, now: u64) {
        let calibrated_end = self.tick_time(self.race.end_tick, now);
        let r = &mut self.race;
        let (Some(end), Some(kind)) = (r.ended, r.kind) else {
            return;
        };
        let end = calibrated_end.unwrap_or(end);
        if r.result.is_some() || r.track.is_empty() {
            return;
        }
        for file in items(names)
            .filter_map(Value::as_str)
            .filter(|s| s.ends_with(&format!("_{kind}.json")))
            .take(4)
        {
            if self.checked.iter().any(|f| f == file) {
                continue;
            }
            let dir = root.join("results");
            let path = dir.join(file);
            if config::safe(&dir).is_err() || config::safe(&path).is_err() {
                continue;
            }
            let Ok(meta) = path.metadata() else { continue };
            let Ok(modified) = meta.modified() else {
                continue;
            };
            let at = timestamp(modified);
            if at + 5000 < end || at > end + 120000 || meta.len() > 64 * 1024 * 1024 {
                continue;
            }
            let Ok(data) = fs::read(path)
                .map_err(anyhow::Error::from)
                .and_then(|b| config::decode(&b))
            else {
                continue;
            };
            self.checked.push(file.into());
            if data["trackName"] != r.track || data["sessionType"] != kind {
                continue;
            }
            let lines = &data["sessionResult"]["leaderBoardLines"];
            if !lines.is_array()
                || (!r.cars.is_empty()
                    && !items(lines).any(|l| {
                        l["car"]["carId"]
                            .as_u64()
                            .is_some_and(|id| r.cars.contains_key(&(id as u32)))
                    }))
            {
                continue;
            }
            r.result = Some(file.into());
            break;
        }
    }
    fn read_console(&mut self, root: &Path, status: &Value, pid: &str, now: u64) -> bool {
        let mut changed = false;
        // Start at the private journal only when the service tree identifies
        // this exact ACC child. Late log copies must never rewind a session.
        if status["health"]["consoleHost"] == true && !pid.is_empty() {
            if let Ok(batch) = self.console.read(&root.join(".pitwall-console.log")) {
                for row in batch.lines() {
                    if row.starts_with('[') {
                        self.race.partial = true;
                        continue;
                    }
                    let Some((owner, rest)) = row.split_once(' ') else {
                        continue;
                    };
                    let Some((start, raw)) = rest.split_once(' ') else {
                        continue;
                    };
                    let Ok(start) = start.parse::<u64>() else {
                        continue;
                    };
                    let (Some(tick), msg) = log_message(raw) else {
                        continue;
                    };
                    let time = start.saturating_add(tick);
                    if owner != pid
                        || time > now + 1000
                        || self.process_start.is_some_and(|s| s.abs_diff(start) > 5000)
                    {
                        continue;
                    }
                    self.process_start.get_or_insert(start);
                    self.last_beat = Some(time);
                    if msg == "fallback" {
                        self.last_beat = None;
                        break;
                    }
                    if msg != "heartbeat" {
                        changed |= self.mirrors.ingest(&mut self.race, raw, time, 3);
                    }
                }
            }
        }
        let direct = self.last_beat.is_some_and(|t| now.saturating_sub(t) < 5000);
        changed |= self.direct != direct;
        self.direct = direct;
        changed
    }
    fn poll(&mut self, root: &Path, status: &Value, now: u64) -> bool {
        let running = status["service"] == "running";
        let pid = status["health"]["pid"].as_str().unwrap_or_default();
        let restart = running
            && (!self.running || (!pid.is_empty() && !self.pid.is_empty() && self.pid != pid));
        let mut changed = running != self.running
            || self.config.is_null()
            || self.rev != status["revision"]
            || restart;
        if changed {
            self.config = config_summary(root, &mut self.roster);
            self.rev = status["revision"].clone();
        }
        if !changed {
            let dir = root.join("results");
            let ready = config::safe(&dir).is_ok() && dir.is_dir();
            if self.config["directory"] != ready {
                self.config["directory"] = json!(ready);
                changed = true
            }
        }
        if restart {
            self.console = Default::default();
            self.last_beat = None;
            self.direct = false;
            self.weather = Default::default();
            self.native_delay = None;
            self.process_start = None;
            self.cursors = Default::default();
            self.mirrors = Mirrors::default();
            self.race = Race {
                epoch: now,
                ..Race::default()
            };
            self.checked.clear();
        }
        if let Some(start) = status["health"]["startedAt"]
            .as_u64()
            .filter(|&t| t > 0 && t <= now)
        {
            changed |= self.process_start != Some(start);
            self.process_start = Some(start);
        }
        if restart || !pid.is_empty() {
            self.pid = pid.to_owned()
        }
        self.running = running;
        changed |= self
            .weather
            .poll(running, &self.config["diagnosticsPort"], now);
        if !running {
            self.direct = false;
        }
        if running {
            let dir = root.join("log");
            let native = dir.join("server.log");
            let stdout = root.join("ACCServerService.out.log");
            let stderr = root.join("ACCServerService.err.log");
            let old = self.available;
            self.available = false;
            let generation = self.race.epoch;
            let mut historic = false;
            let mut native_start = None;
            let mut latest_native_tick = None;
            changed |= self.read_console(root, status, pid, now);
            let direct = self.direct;
            for (index, path) in [native, stdout, stderr].iter().enumerate() {
                if index == 0 && config::safe(&dir).is_err() {
                    continue;
                }
                if !path.is_file() {
                    continue;
                }
                let Ok(batch) = self.cursors[index].read_timing(path) else {
                    continue;
                };
                let secondary = self.available;
                if index != 2 {
                    self.available = true;
                }
                if direct || batch.is_empty() {
                    continue;
                }
                let rotated = batch.starts_with("[log rotated]");
                let mut rows: Vec<_> = batch.lines().collect();
                if restart || rotated {
                    // Skip old WinSW tails unless both logs identify this run.
                    let start = rows.iter().rposition(|l| {
                        log_message(l)
                            .1
                            .starts_with("Server starting with version ")
                    });
                    if index == 0 {
                        native_start = start.map(|n| log_message(rows[n]).1.to_owned());
                    } else if index == 2
                        || (secondary
                            && (start.is_none()
                                || start.map(|n| log_message(rows[n]).1)
                                    != native_start.as_deref()))
                    {
                        continue;
                    }
                    if let Some(n) = start {
                        rows.drain(..n);
                    }
                    historic = true;
                }
                if rotated && index == 0 {
                    self.mirrors = Mirrors::default();
                    self.race.read_line("[log rotated]", now, "native", false);
                    changed = true;
                }
                for line in rows {
                    if line == "[log rotated]" || line == "[earlier log omitted]" {
                        self.race.partial = true;
                        continue;
                    }
                    if index == 0 && !restart && !rotated {
                        if let Some(tick) = log_message(line).0 {
                            latest_native_tick = Some(tick);
                        }
                    }
                    changed |= self.mirrors.ingest(&mut self.race, line, now, index);
                }
            }
            if let (Some(start), Some(tick)) = (self.process_start, latest_native_tick) {
                let delay = now.checked_sub(start.saturating_add(tick));
                changed |= delay != self.native_delay;
                self.native_delay = delay;
            }
            if direct {
                self.available = true;
                self.native_delay = None;
            }
            changed |= old != self.available;
            if generation != self.race.epoch {
                self.checked.clear();
            }
            if historic {
                self.race.ended = None;
                self.race.updated = None;
                self.race.events.clear();
                self.race.partial = true;
                changed = true;
            }
        }
        if self.race.result.is_none() && self.race.ended.is_some() {
            self.match_result(root, &status["results"], now);
            changed |= self.race.result.is_some();
        }
        let stale = self.stale(now);
        changed |= self.source_was_stale != stale;
        self.source_was_stale = stale;
        changed
    }
    fn stale(&self, now: u64) -> bool {
        // A lap can take several minutes. Silence is not a lost Agent connection.
        self.race
            .updated
            .is_some_and(|last| now.saturating_sub(last) > 300_000)
            && !matches!(self.race.phase, "over" | "waiting")
    }
    fn snapshot(&self, now: u64) -> Value {
        let r = &self.race;
        // Log ticks are milliseconds since server launch. A delayed batch
        // must not start the countdown at its arrival time.
        let started = self.tick_time(r.start_tick, now);
        let ended = r.ended.and_then(|_| self.tick_time(r.end_tick, now));
        let count = r.cars.values().filter(|c| c.online == Some(true)).count();
        let mut numbers = BTreeMap::new();
        for n in r.cars.values().filter_map(|c| c.number) {
            *numbers.entry(n).or_insert(0) += 1;
        }
        let cars = r
            .cars
            .values()
            .map(|c| {
                let mut v = json!(c);
                if let Some((team, drivers)) = c
                    .number
                    .filter(|n| numbers.get(n) == Some(&1))
                    .and_then(|n| self.roster.get(&n))
                    .and_then(Option::as_ref)
                {
                    v["team"] = json!(team);
                    v["drivers"] = json!(drivers);
                    v["roster"] = json!(true);
                }
                v
            })
            .collect::<Vec<_>>();
        json!({"epoch":r.epoch,"config":self.config,"session":{"track":r.track,"kind":r.kind,"phase":r.phase,
            "started":started,"estimated":true,"ended":ended,"online":(count>0).then_some(count)},
            "capabilities":{"log":self.available && self.running,"weather":!self.weather.sample.is_null(),"position":false,"laps":r.cars.values().any(|c|c.last.is_some())},
            "cars":cars,"events":r.events,"weather":self.weather.sample,"result":r.result,
            "source":{"console":self.direct,"weatherState":self.weather.state,"at":r.updated,"sent":now,"partial":r.partial,
            "nativeDelayMs":self.native_delay,"joinLog":r.join_log,"lapLog":r.lap_log,"splitLog":r.split_log,
            "state":if !self.running || !self.available {"unavailable"}else if self.stale(now){"stale"}else if r.updated.is_some(){"live"}else{"waiting"}}})
    }
}

pub fn start(app: Shared) {
    tokio::spawn(async move {
        let mut monitor = Monitor::default();
        let mut interval = tokio::time::interval(Duration::from_millis(500));
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
        loop {
            interval.tick().await;
            let status = app.feed.borrow().clone();
            if status.is_null() {
                continue;
            }
            let a = app.clone();
            let Ok((m, value)) = tokio::task::spawn_blocking(move || {
                let now = timestamp(SystemTime::now());
                let changed = monitor.poll(&a.root, &status, now);
                (monitor, changed.then_some(now))
            })
            .await
            else {
                break;
            };
            monitor = m;
            if let Some(now) = value {
                let snapshot = monitor.snapshot(now);
                app.feed
                    .send_modify(|feed| Arc::make_mut(feed)["liveTiming"] = snapshot);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn direct_timing_before_disk_flush_and_failover() -> Result<()> {
        use std::io::Write;
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        fs::create_dir(root.join("log"))?;
        let native = root.join("log/server.log");
        fs::write(&native, "")?;
        let journal = root.join(".pitwall-console.log");
        let mut status = json!({"service":"running","health":{"pid":"42","startedAt":1000000,"consoleHost":true}});
        let mut m = Monitor::default();
        let mut file = fs::File::create(&journal)?;
        writeln!(file, "43 1000000 5: CarID 99 : lap closed (55555)")?;
        writeln!(file, "42 900000 100010: CarID 88 : lap closed (55555)")?;
        let events = [
            "176: Session changed: Qualifying -> Qualifying 0",
            "22420: Creating new car connection: carId 1001, carModel 30, raceNumber #7",
            "25421: Detected sessionPhase <session> -> <session> (Qualifying)",
            "234752: CarID 1001 : new split on sector 0 (38280)",
            "277082: CarID 1001 : new split on sector 1 (42320)",
            "317167: CarID 1001 : new split on sector 2 (40092)",
            "317236: CarID 1001 : lap closed (120692)",
            "317236: New laptime: 120692 for carId 1001 with lapstates:  (raw 0)",
        ];
        for line in events {
            writeln!(file, "42 1000000 {line}")?;
            let now = 1000000 + log_message(line).0.unwrap() + 200;
            m.poll(root, &status, now);
            let snap = m.snapshot(now);
            assert_eq!(snap["source"]["console"], true);
            if line.contains("sector 0") {
                assert_eq!(snap["cars"][0]["currentSplits"][0], 38280);
                assert_eq!(snap["cars"][0]["laps"], 0);
            }
        }
        assert_eq!(m.race.cars.len(), 1);
        let snap = m.snapshot(1317600);
        assert_eq!(snap["session"]["started"], 1025421);
        assert_eq!(snap["cars"][0]["last"], 120692);
        assert_eq!(snap["cars"][0]["splits"], json!([38280, 42320, 40092]));
        assert_eq!(snap["source"]["lapLog"], "console");
        writeln!(file, "42 1000000 587236: heartbeat")?;
        fs::write(&native, events.join("\n") + "\n")?;
        m.poll(root, &status, 1587300);
        assert_eq!(m.race.cars[&1001].laps, 1);
        assert!(m.direct);
        assert!(m.poll(root, &status, 1593000));
        assert!(!m.direct);
        writeln!(
            fs::OpenOptions::new().append(true).open(&native)?,
            "593001: CarID 1001 : lap closed (117987)"
        )?;
        m.poll(root, &status, 1593200);
        assert_eq!(m.race.cars[&1001].laps, 2);
        assert_eq!(m.race.lap_log, Some("native"));
        status["health"]["pid"] = json!("53");
        status["health"]["startedAt"] = json!(1700000);
        fs::write(&native, "")?;
        m.poll(root, &status, 1701000);
        assert!(m.race.cars.is_empty() && !m.direct);
        Ok(())
    }
    #[test]
    fn qualifying_mirrors_progress_without_waiting_for_native_file() -> Result<()> {
        use std::io::Write;
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir(root.join("log"))?;
        let native = root.join("log/server.log");
        let out = root.join("ACCServerService.out.log");
        let status = json!({"service":"running","revision":"a"});
        let mut m = Monitor::default();
        for p in [&native, &out] {
            fs::write(p, "")?;
        }
        m.poll(root, &status, 0);
        let append = |path: &Path, s: &str| {
            fs::OpenOptions::new()
                .append(true)
                .open(path)?
                .write_all(s.as_bytes())
        };
        let join = "Creating new car connection: carId 1001, carModel 30, raceNumber #7\n";
        append(&out, join)?;
        m.poll(root, &status, 22420);
        assert_eq!(
            m.snapshot(22420)["session"]["online"],
            1,
            "stdout join should not wait for native"
        );
        append(&native,&format!("22420: {join}234752: New Split: 234715 for carId 1001 with lapstates:  (raw 0)\n234752: CarID 1001 : new split on sector 0 (38280)\n"))?;
        m.poll(root, &status, 234752);
        let a = m.snapshot(234752);
        assert_eq!(a["cars"][0]["lastSplit"], 38280);
        assert_eq!(a["cars"][0]["currentSplits"], json!([38280, null, null]));
        append(&out,"New Split: 234715 for carId 1001 with lapstates:  (raw 0)\nCarID 1001 : new split on sector 0 (38280)\nNew Split: 277035 for carId 1001 with lapstates:  (raw 0)\nCarID 1001 : new split on sector 1 (42320)")?;
        m.poll(root, &status, 277100);
        let b = m.snapshot(277100);
        assert_eq!(b["cars"][0]["lastSplit"], 42320);
        assert_eq!(b["cars"][0]["currentSplits"], json!([38280, 42320, null]));
        assert_eq!(b["cars"][0]["laps"], 0);
        assert_eq!(b["events"].as_array().unwrap().len(), 1);
        assert_eq!(b["source"]["splitLog"], "stdout");
        let finish = concat!(
            "New Split: 317127 for carId 1001 with lapstates:  (raw 0)\n",
            "CarID 1001 : new split on sector 2 (40092)\n",
            "CarID 1001 : lap closed (120692)\n",
            "New laptime: 120692 for carId 1001 with lapstates:  (raw 0)\n"
        );
        append(&out, "\r\n")?;
        assert!(!m.poll(root, &status, 277600));
        append(&out, finish)?;
        m.poll(root, &status, 317236);
        append(
            &native,
            &format!("277100: CarID 1001 : new split on sector 1 (42320)\n{finish}"),
        )?;
        m.poll(root, &status, 317736);
        let c = m.snapshot(317736);
        assert_eq!(c["cars"][0]["laps"], 1);
        assert_eq!(c["cars"][0]["splits"], json!([38280, 42320, 40092]));
        assert_eq!(c["cars"][0]["currentSplits"], json!([null, null, null]));
        assert_eq!(c["cars"][0]["last"], 120692);
        assert_eq!(c["cars"][0]["unflaggedBest"], 120692);
        assert!(c["cars"][0]["best"].is_null());
        assert_eq!(c["cars"][0]["history"].as_array().unwrap().len(), 1);
        assert_eq!(c["events"].as_array().unwrap().len(), 2);
        Ok(())
    }
    #[test]
    fn delayed_phase_uses_server_tick_not_receipt_time() -> Result<()> {
        let d = tempfile::tempdir()?;
        let root = d.path();
        fs::create_dir(root.join("log"))?;
        let out = root.join("ACCServerService.out.log");
        let file = root.join("log/server.log");
        let mut m = Monitor::default();
        let status = json!({"service":"running","health":{"pid":"42","startedAt":1_000_000}});
        m.poll(root, &status, 1_000_000);
        let phase = "Detected sessionPhase <session> -> <session> (Qualifying)\n";
        fs::write(out, phase)?;
        m.poll(root, &status, 1_225_421);
        assert!(m.snapshot(1_225_421)["session"]["started"].is_null());
        fs::write(file, format!("25421: {phase}"))?;
        assert!(m.poll(root, &status, 1_265_421));
        let s = m.snapshot(1_265_421);
        assert_eq!(s["session"]["started"], 1_025_421);
        assert_eq!(s["source"]["nativeDelayMs"], 240000);
        assert_eq!(s["events"].as_array().unwrap().len(), 1);
        let end = "Session completed: spa/Qualifying with 1 cars and 1 connections";
        assert!(m.mirrors.ingest(&mut m.race, end, 2_000_000, 1));
        assert!(m.snapshot(2_000_000)["session"]["ended"].is_null());
        assert!(m
            .mirrors
            .ingest(&mut m.race, &format!("925421: {end}"), 2_165_421, 0));
        assert_eq!(m.snapshot(2_165_421)["session"]["ended"], 1_925_421);
        Ok(())
    }

    #[test]
    fn reverse_and_flagged_finishes_are_not_reference_bests() {
        let mut race = Race::default();
        for line in [
            "New laptime: 119111 for carId 4 with lapstates: HasCut (raw 1)",
            "CarID 4 : lap closed (119111)",
            "CarID 4 : lap closed (121100)",
            "New laptime: 121100 for carId 4 with lapstates: valid (raw 0)",
        ] {
            race.line(line, 100).unwrap();
        }
        let c = &race.cars[&4];
        assert_eq!(c.laps, 2);
        assert_eq!(c.best, Some(121100));
        assert_eq!(c.unflagged_best, None);
        assert_eq!(c.history[0]["valid"], false);
        assert_eq!(c.history[1]["valid"], true);
        assert_eq!(race.events[0]["code"], "fastest");
        assert_eq!(race.events[1]["code"], "invalid");
        assert_eq!(race.events.len(), 2);
    }

    #[test]
    fn paired_logs_keep_repeated_laps_and_ignore_late_phase_changes() {
        let mut mirrors = Mirrors::default();
        let mut r = Race::default();
        let phase = "Session changed: Practice -> Qualifying 0";
        let join = "Creating new car connection: carId 1001, carModel 30, raceNumber #7";
        let lap = "New laptime: 110600 for carId 1001 with lapstates:  (raw 0)";
        for line in [phase, join, lap, lap] {
            assert!(mirrors.ingest(&mut r, line, 1, 1));
        }
        for (i, line) in [phase, join, lap, lap].iter().enumerate() {
            assert!(!mirrors.ingest(&mut r, &format!("{i}: {line}"), 2, 0));
        }
        assert_eq!(r.cars[&1001].laps, 2);
        assert_eq!(r.kind, Some("Q"));
        assert!(mirrors.ingest(&mut r, "Session changed: Qualifying -> Race 1", 3, 0));
        assert_eq!(r.cars[&1001].laps, 0);
        assert_eq!(r.kind, Some("R"));
    }

    #[test]
    fn empty_server_captures() {
        for (excerpt, expected) in [
            (
                include_str!("../tests/fixtures/empty-server.txt"),
                "mount_panorama",
            ),
            (include_str!("../tests/fixtures/empty-fixed.txt"), "spa"),
        ] {
            let mut race = Race::default();
            for line in excerpt.lines() {
                race.line(line, 10);
            }
            assert_eq!(race.track, expected);
            assert!(race.updated.is_none() && race.cars.is_empty() && race.start_tick.is_none());
        }
    }
    #[test]
    fn split_and_lap_refresh_before_validity_is_known() -> Result<()> {
        let dir = tempfile::tempdir()?;
        let root = dir.path();
        fs::create_dir(root.join("log"))?;
        let native = root.join("log/server.log");
        let service = root.join("ACCServerService.out.log");
        let status = json!({"service":"running","revision":"a"});
        let mut m = Monitor::default();
        let join = "1: Creating new car connection: carId 4, carModel 30, raceNumber #7\n";
        fs::write(&native, join)?;
        fs::write(&service, join)?;
        m.poll(root, &status, 1);
        use std::io::Write;
        let append = |path: &Path, s: &str| {
            fs::OpenOptions::new()
                .append(true)
                .open(path)?
                .write_all(s.as_bytes())
        };
        append(
            &service,
            "2: New Split: 32000 for carId 4 with lapstates:  (raw 0)\n",
        )?;
        m.poll(root, &status, 2);
        assert!(m.snapshot(2)["cars"][0]["lastSplit"].is_null());
        append(&service, "2: CarID 4 : new split on sector 0 (32000)\n")?;
        assert!(
            m.poll(root, &status, 2),
            "service split did not reach snapshot"
        );
        let s = m.snapshot(2);
        assert_eq!(s["cars"][0]["lastSplit"], 32000);
        assert_eq!(s["cars"][0]["laps"], 0);
        let lap = "3: New laptime: 94500 for carId 4 with lapstates:  (raw 0)\n";
        append(&service, lap)?;
        assert!(m.poll(root, &status, 3));
        append(&native, lap)?;
        m.poll(root, &status, 4);
        let s = m.snapshot(4);
        assert_eq!(s["cars"][0]["laps"], 1);
        assert_eq!(s["cars"][0]["last"], 94500);
        assert!(s["cars"][0]["best"].is_null());
        assert_eq!(s["events"][0]["code"], "lap");
        assert_eq!(s["source"]["lapLog"], "stdout");
        append(&native, "4: Session changed: Practice -> Qualifying 1\n")?;
        assert!(m.poll(root, &status, 5));
        let err = root.join("ACCServerService.err.log");
        fs::write(&err, "CHAT test: New laptime: 88888 for carId 4 with lapstates: valid (raw 0)\nNew laptime: 90000 for carId 9 with lapstates: valid (raw 0)\n")?;
        assert!(!m.poll(root, &status, 6));
        assert_eq!(m.race.cars.len(), 1);
        append(
            &err,
            "5: New laptime: 91000 for carId 4 with lapstates: HasCut (raw 1)\n",
        )?;
        assert!(m.poll(root, &status, 7));
        let s = m.snapshot(7);
        assert_eq!(s["source"]["lapLog"], "stderr");
        assert_eq!(s["events"][0]["code"], "invalid");
        assert_eq!(s["cars"][0]["laps"], 1);
        assert!(s["cars"][0]["best"].is_null());
        Ok(())
    }
    #[test]
    fn server_log_and_final_sync() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        for dir in ["log", "cfg", "results"] {
            fs::create_dir(root.join(dir))?;
        }
        let p = root.join("log/server.log");
        fs::write(
            &p,
            "0: Server starting with version 256\r\n0: Track spa was set and updated\r\n",
        )?;
        fs::write(root.join("cfg/configuration.json"), "{}")?;
        fs::write(
            root.join("cfg/settings.json"),
            r#"{"adminPassword":"hidden","dumpLeaderboards":1}"#,
        )?;
        fs::write(
            root.join("cfg/event.json"),
            r#"{"rain":0.6,"ambientTemp":24,"sessions":[]}"#,
        )?;
        let mut m = Monitor::default();
        let mut status = json!({"service":"running","health":{"pid":"1234"},"revision":"a"});
        let now = timestamp(SystemTime::now());
        assert!(m.poll(root, &status, now));
        let out = m.snapshot(now);
        assert_eq!(out["session"]["track"], "spa");
        assert_eq!(out["config"]["rain"], 0.6);
        assert!(out["weather"].is_null() && !out.to_string().contains("hidden"));
        assert!(!m.poll(root, &status, now));
        use std::io::Write;
        let append = |line: &str| {
            fs::OpenOptions::new()
                .append(true)
                .open(&p)?
                .write_all(line.as_bytes())
        };
        append("1: Session changed: Qualifying -> Race 1\n2: Detected sessionPhase <formation> -> <session> (Race)\n3: Creating new car connection: carId 42, carModel 30, raceNumber #46\n4: CHAT Foo: New laptime: 123 for carId 42 with lapstates: valid (raw 0)\n5: New laptime: 90000 for carId 42 with lapstates: unknown (raw ")?;
        m.poll(root, &status, now);
        assert_eq!(m.race.cars[&42].laps, 0);
        append("0)\n5: New laptime: 90000 for carId 42 with lapstates: unknown (raw 0)\n6: Session completed: spa/Race with 1 cars and 1 connections\n")?;
        assert!(m.poll(root, &status, now));
        assert_eq!(m.race.cars[&42].laps, 1);
        assert_eq!(m.race.cars[&42].best, None);
        let name = "261231_110000_R.json";
        let mut data = json!({"trackName":"monza","sessionType":"R","sessionResult":{"leaderBoardLines":[{"car":{"carId":42}}]}});
        fs::write(root.join("results").join(name), data.to_string())?;
        status["results"] = json!([name]);
        m.poll(root, &status, now);
        assert_eq!(m.race.result, None);
        let other = "261231_110100_R.json";
        data["trackName"] = json!("spa");
        fs::write(root.join("results").join(other), data.to_string())?;
        status["results"] = json!([other, name]);
        assert!(m.poll(root, &status, now));
        assert_eq!(m.race.result.as_deref(), Some(other));
        fs::write(&p, "0: Track monza was set and updated\n")?;
        m.poll(root, &status, now + 1);
        assert!(m.race.cars.is_empty() && m.race.result.is_none());
        Ok(())
    }
    #[test]
    fn staleness_and_roster_ambiguity() {
        let mut m = Monitor {
            running: true,
            available: true,
            ..Default::default()
        };
        m.roster
            .insert(46, Some(("Test".into(), vec!["Driver".into()])));
        m.race.line(
            "Creating new car connection: carId 1, carModel 30, raceNumber #46",
            1,
        );
        assert_eq!(m.snapshot(2)["cars"][0]["drivers"][0], "Driver");
        m.race.line(
            "Creating new car connection: carId 2, carModel 30, raceNumber #46",
            3,
        );
        assert!(m.snapshot(4)["cars"][0]["drivers"].is_null());
        assert_eq!(m.snapshot(300_004)["source"]["state"], "stale");
    }
    #[test]
    fn race_replay() {
        let mut r = Race::default();
        for i in 0..80 {
            r.line(
                &format!("Creating new car connection: carId {i}, carModel 30, raceNumber #7"),
                1,
            );
            for n in 0..120 {
                r.line(
                    &format!("{n}: New laptime: 95000 for carId {i} with lapstates: valid (raw 0)"),
                    n,
                );
            }
        }
        for (idx, t) in [30000, 31000, 31000].iter().enumerate() {
            r.line(&format!("CarID 0 : new split on sector {idx} ({t})"), 1);
        }
        r.line(
            "New laptime: 92000 for carId 0 with lapstates: Valid (raw 0)",
            2,
        );
        r.line(
            "New laptime: 88000 for carId 0 with lapstates: Invalid (raw 1)",
            3,
        );
        r.line("Executing driver swap for carId 0 (Alice|0 => Bob|1)", 4);
        assert_eq!(r.cars.len(), 80);
        let c = &r.cars[&0];
        assert_eq!(c.laps, 122);
        assert_eq!(c.best, Some(92000));
        assert_eq!(c.best_splits, [Some(30000), Some(31000), Some(31000)]);
        assert_eq!(c.history.len(), 20);
        assert_eq!(r.events.len(), 100);
        r.line("Session changed: Practice -> Qualifying 1", 5);
        assert_eq!(r.cars[&0].laps, 0);
        assert_eq!(r.kind, Some("Q"));
    }
    #[test]
    fn official_order_and_privacy() -> Result<()> {
        let data = json!({"sessionType":"R","trackName":"spa","sessionResult":{"isWetSession":1,"leaderBoardLines":[
            {"car":{"carId":8,"drivers":[{"firstName":"Alex","playerId":"secret"}]},"currentDriverIndex":0,"timing":{"bestLap":2147483647}},
            {"car":{"carId":1},"timing":{"bestLap":82000}}]},
            "laps":[{"carId":8,"laptime":85000,"isValidForBest":false}],"penalties":[{"carId":1,"penalty":"DriveThrough"}]});
        let v = standings(&data)?;
        assert!(!v.to_string().contains("secret"));
        assert_eq!(v["cars"][0]["name"], "Alex");
        assert!(v["cars"][0]["best"].is_null());
        assert_eq!(v["cars"][0]["history"][0]["valid"], false);
        assert_eq!(v["cars"][1]["pos"], 2);
        assert_eq!(v["wet"], true);
        assert_eq!(v["penalties"][0]["type"], "DriveThrough");
        Ok(())
    }
}
