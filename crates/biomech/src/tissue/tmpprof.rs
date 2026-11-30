//! TEMPORARY profiling of the system's evaluation (lane GPU2; not committed).

use std::collections::BTreeMap;
use std::sync::Mutex;
use std::time::Instant;

static TABLE: Mutex<BTreeMap<String, (u64, u64)>> = Mutex::new(BTreeMap::new());

pub fn add(key: &str, started: Instant) {
    let nanos = started.elapsed().as_nanos() as u64;
    let mut table = TABLE.lock().unwrap_or_else(|p| p.into_inner());
    let entry = table.entry(key.to_owned()).or_insert((0, 0));
    entry.0 += nanos;
    entry.1 += 1;
}

pub fn report() -> String {
    let table = TABLE.lock().unwrap_or_else(|p| p.into_inner());
    let mut out = String::new();
    for (key, (nanos, count)) in table.iter() {
        out.push_str(&format!(
            "PROF {key}: {count} in {:.3} s ({:.3} ms each)\n",
            *nanos as f64 * 1e-9,
            *nanos as f64 * 1e-6 / (*count).max(1) as f64
        ));
    }
    out
}

pub struct Lap {
    prefix: &'static str,
    at: Instant,
}

impl Lap {
    pub fn new(prefix: &'static str) -> Self {
        Self { prefix, at: Instant::now() }
    }
    pub fn mark(&mut self, name: &str) {
        add(&format!("{}{}", self.prefix, name), self.at);
        self.at = Instant::now();
    }
}
