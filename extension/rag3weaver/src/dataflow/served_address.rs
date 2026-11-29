//! **The address a background command serves** (Lucie, 24 November 2026: the agent started Vite and went on without
//! giving its link). The output journals of a background command are read while it starts, by the patterns of the
//! delivered table `teammate/served_addresses.json` (the user's own file adds its patterns); each address found is
//! given once to `found`. Bounded in time and in bytes, from the table.

use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Who tells the task's inbox of an address served (`Event::Message.from`).
pub const SERVED_ADDRESS_FROM: &str = "#served-address";

struct Table {
    patterns: Vec<regex::Regex>,
    seconds: u64,
    bytes: u64,
}

fn table() -> Table {
    let read = |t: &str| serde_json::from_str::<serde_json::Value>(t).ok();
    let shipped = crate::builtin_templates::get("teammate/served_addresses.json").and_then(|b| std::str::from_utf8(b).ok()).and_then(read).unwrap_or_default();
    let user = crate::code_tree::Roots::of_user()
        .ok()
        .and_then(|r| std::fs::read_to_string(r.config.join("templates/teammate/served_addresses.json")).ok())
        .and_then(|t| read(&t))
        .unwrap_or_default();
    let mut patterns = Vec::new();
    for v in [&shipped, &user] {
        for p in v["patterns"].as_array().into_iter().flatten().filter_map(|p| p.as_str()) {
            match regex::Regex::new(p) {
                Ok(r) => patterns.push(r),
                Err(e) => eprintln!("[adresse servie] motif illisible « {p} » : {e}"),
            }
        }
    }
    let n = |k: &str, d: u64| user[k].as_u64().or_else(|| shipped[k].as_u64()).unwrap_or(d);
    Table { patterns, seconds: n("watch_seconds", 120), bytes: n("watch_bytes", 256 * 1024) }
}

/// The address a line serves, by the first pattern that matches; trailing punctuation dropped.
pub fn address_in(patterns: &[regex::Regex], line: &str) -> Option<String> {
    patterns.iter().find_map(|p| p.captures(line).and_then(|c| c.get(1)).map(|m| m.as_str().trim_end_matches(['.', ',', ')', ';', '"', '\'']).to_string()))
}

/// **Watches the journals of a background command** on a thread of its own, within the table's bounds and until the
/// command has ended (`ended`, read once more after it); each address found is given once to `found`.
pub fn watch(journals: Vec<PathBuf>, ended: std::sync::Arc<std::sync::atomic::AtomicBool>, found: Box<dyn Fn(String) + Send>) {
    let t = table();
    if t.patterns.is_empty() || journals.is_empty() {
        return;
    }
    let _ = std::thread::Builder::new().name("adresse-servie".into()).spawn(move || {
        let end = Instant::now() + Duration::from_secs(t.seconds);
        let mut read = vec![0u64; journals.len()];
        let mut seen = std::collections::HashSet::new();
        while Instant::now() < end && read.iter().sum::<u64>() < t.bytes {
            // The command's end: its journals are read once more, then the thread ends.
            let last = ended.load(std::sync::atomic::Ordering::SeqCst);
            for (i, j) in journals.iter().enumerate() {
                let Ok(text) = std::fs::read(j) else { continue };
                let upto = (text.len() as u64).min(read[i] + t.bytes);
                if upto <= read[i] {
                    continue;
                }
                let new = String::from_utf8_lossy(&text[read[i] as usize..upto as usize]).into_owned();
                // Whole lines only: a line still being written is read at the next turn.
                let whole = new.rfind('\n').map(|k| k + 1).unwrap_or(0);
                for line in new[..whole].lines() {
                    if let Some(a) = address_in(&t.patterns, line) {
                        if seen.insert(a.clone()) {
                            found(a);
                        }
                    }
                }
                read[i] += whole as u64;
            }
            if last {
                return;
            }
            std::thread::sleep(Duration::from_millis(200));
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The delivered patterns find the addresses of Vite, Next, a plain « listening on », and not a sentence without one.
    #[test]
    fn the_delivered_patterns_find_the_servers_addresses() {
        let t = table();
        let a = |l: &str| address_in(&t.patterns, l);
        assert_eq!(a("  ➜  Local:   http://localhost:5173/").as_deref(), Some("http://localhost:5173/"));
        assert_eq!(a("   - Local:        http://localhost:3000").as_deref(), Some("http://localhost:3000"));
        assert_eq!(a("Server listening on http://127.0.0.1:8080.").as_deref(), Some("http://127.0.0.1:8080"));
        assert_eq!(a("compiled 12 modules"), None);
    }
}
