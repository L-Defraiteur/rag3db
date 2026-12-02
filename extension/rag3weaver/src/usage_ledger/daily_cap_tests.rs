//! **A daily cap beside the monthly one** (Lucie, 2 December 2026: « 10 $ par jour », added to the monthly cap, never
//! in its place). `prices.json` may say `daily_cap`: an agent's call that would take the day's spending over it is
//! refused, saying the day and the cap; the next day starts again; a human's own call still passes; the monthly cap
//! keeps its own check.

use super::*;

fn ledger(prices: &str) -> (tempfile::TempDir, Ledger) {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("prices.json");
    std::fs::write(&path, prices).unwrap();
    let l = Ledger::new(d.path().join("usage"), path);
    (d, l)
}

#[test]
fn an_agents_call_over_the_daily_cap_is_refused_and_the_next_day_starts_again() {
    let (_d, l) = ledger(r#"{"currency":"USD","monthly_cap":100,"daily_cap":1,"prices":{"paid":[{"from":"2026-01-01","input":0,"output":1}]}}"#);
    let k = Tokens { output: 900_000, ..Default::default() };
    let first = l.reserve_on("2026-12-02".into(), "paid", "vertex", false, k, &Caller::default(), false).expect("the day's first call");
    l.settle(&first, Some(k)).unwrap();
    let e = l.reserve_on("2026-12-02".into(), "paid", "vertex", false, k, &Caller::default(), false).err().expect("over the daily cap");
    assert!(e.contains("2026-12-02") && e.contains("daily cap"), "the day and the daily cap said: {e}");
    let human = Caller { human: true, session: "s".into(), ..Default::default() };
    let r = l.reserve_on("2026-12-02".into(), "paid", "vertex", false, k, &human, false).expect("a human's own call passes");
    l.settle(&r, Some(k)).unwrap();
    let next = l.reserve_on("2026-12-03".into(), "paid", "vertex", false, k, &Caller::default(), false).expect("the next day starts again");
    l.settle(&next, Some(k)).unwrap();

    // The monthly cap keeps its own check.
    let (_d2, m) = ledger(r#"{"currency":"USD","monthly_cap":1,"daily_cap":10,"prices":{"paid":[{"from":"2026-01-01","input":0,"output":1}]}}"#);
    let r = m.reserve_on("2026-12-02".into(), "paid", "vertex", false, k, &Caller::default(), false).unwrap();
    m.settle(&r, Some(k)).unwrap();
    let e = m.reserve_on("2026-12-03".into(), "paid", "vertex", false, k, &Caller::default(), false).err().expect("over the monthly cap");
    assert!(e.contains("2026-12") && !e.contains("daily cap"), "the monthly cap said: {e}");
}
