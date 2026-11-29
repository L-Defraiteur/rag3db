//! **No ghost spending** (the ticket of 29 Nov 2026, point 5: 0.215 $ of reservations never settled after a host was
//! stopped in flight, and 0.203 $ of calls refused in 400 counted at their bound). A call the provider refuses before
//! any token settles at zero; a reservation still open whose process is gone (its pid, and the start of that process,
//! so that a pid taken again by another process does not keep it alive) counts nothing. A module of its own.

use super::*;
use crate::llm::{CallbackLlm, Finish, GenOptions, LlmError, TokenSink, Turn, Usage};
use std::sync::Arc;

fn ledger_in(d: &std::path::Path) -> Arc<Ledger> {
    std::fs::write(d.join("prices.json"), r#"{"currency":"USD","monthly_cap":100,"prices":{"paid":[{"from":"2026-01-01","input":1,"output":1}]}}"#).unwrap();
    Arc::new(Ledger::new(d.join("usage"), d.join("prices.json")))
}

fn month() -> String {
    utc_day(now_secs())[..7].to_string()
}

fn spent(l: &Ledger) -> f64 {
    l.spent(&Prices::in_force(&l.prices_path).unwrap(), &month()).total
}

#[test]
fn a_call_refused_before_any_token_settles_at_zero() {
    let d = tempfile::tempdir().unwrap();
    let l = ledger_in(d.path());
    let inner = Arc::new(CallbackLlm::new("paid", 8192, |_t: &[Turn], _o: &GenOptions, _s: &mut dyn TokenSink| -> Result<(Finish, Usage), LlmError> {
        Err(LlmError::Model("HTTP 400: Invalid argument".into()))
    }));
    let m = MeteredLlm::new(inner, l.clone(), "paid", "vertex", false);
    struct Quiet;
    impl TokenSink for Quiet {
        fn on_token(&mut self, _: &str) -> crate::llm::Flow {
            crate::llm::Flow::Continue
        }
    }
    let opts = GenOptions { max_tokens: 1_000_000, ..Default::default() };
    assert!(m.generate(&[Turn::user("bonjour")], &opts, &mut Quiet).is_err());
    assert_eq!(spent(&l), 0.0, "a refusal before any token costs nothing");
}

/// The start of a process (`/proc/<pid>/stat`, field 22), as the ledger compares it.
fn start_of(pid: u32) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    stat.rsplit_once(')')?.1.split_whitespace().nth(19)?.parse().ok()
}

/// Rewrites the month's reserve lines with `pid` and `started`.
fn as_if_reserved_by(l: &Ledger, pid: u32, started: Option<u64>) {
    let path = l.month_path(&month());
    let text: String = std::fs::read_to_string(&path)
        .unwrap()
        .lines()
        .map(|line| {
            let mut v: serde_json::Value = serde_json::from_str(line).unwrap();
            if v["kind"] == "reserve" {
                v["pid"] = serde_json::json!(pid);
                v["started"] = serde_json::json!(started);
            }
            v.to_string() + "\n"
        })
        .collect();
    std::fs::write(&path, text).unwrap();
}

#[cfg(target_os = "linux")]
#[test]
fn an_open_reservation_of_a_process_gone_counts_nothing() {
    let d = tempfile::tempdir().unwrap();
    let l = ledger_in(d.path());
    // One open reservation, 1 000 000 input tokens: 1 $ at its bound.
    l.reserve("paid", "vertex", false, Tokens { input: 1_000_000, ..Default::default() }, &Caller::default(), false).unwrap();
    let me = std::process::id();
    as_if_reserved_by(&l, me, start_of(me));
    assert_eq!(spent(&l), 1.0, "a call still in flight, of a living process, counts at its bound");
    let mut gone = std::process::Command::new("true").spawn().unwrap();
    let gone_pid = gone.id();
    gone.wait().unwrap();
    as_if_reserved_by(&l, gone_pid, Some(1));
    assert_eq!(spent(&l), 0.0, "the process that reserved is gone: the reservation counts nothing");
    as_if_reserved_by(&l, me, start_of(me).map(|s| s + 1));
    assert_eq!(spent(&l), 0.0, "a pid taken again by another process does not keep the reservation alive");
}
