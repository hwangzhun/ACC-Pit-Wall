pub const API: &str = "/api/v1";
pub const VERSION: u32 = 2;
pub const FILES: [(&str, &str); 7] = [
    ("configuration", "configuration.json"),
    ("settings", "settings.json"),
    ("event", "event.json"),
    ("eventRules", "eventRules.json"),
    ("assistRules", "assistRules.json"),
    ("entryList", "entrylist.json"),
    ("bop", "bop.json"),
];
pub const PACKAGE: &str = "cc9aa471df4ca3ebc4fd23a0dc1d43446a0ea4ab46adbe06bfc23e70de743f44";
pub const CHUNK: usize = 1024 * 1024;
