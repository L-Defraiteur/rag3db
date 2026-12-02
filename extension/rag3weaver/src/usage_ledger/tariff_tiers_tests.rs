//! The witnesses of the long-context tiers of a tariff (2 December 2026): a call whose prompt passes a tier's threshold
//! is billed at the tier, every token of it; a tariff without tiers reads and costs exactly as before.
use super::*;

/// One dollar a million input tokens, two the output, a tenth the cache read, 1.25 the cache write; above 200 000
/// tokens of prompt, two, three, two tenths and 2.5; above 1 000 000, four and six, no cache price.
fn tiered() -> Tariff {
    serde_json::from_str(
        r#"{"from": "2026-01-01", "input": 1, "cache_write": 1.25, "cache_read": 0.1, "output": 2,
            "tiers": [{"above_tokens": 200000, "input": 2, "cache_write": 2.5, "cache_read": 0.2, "output": 3},
                      {"above_tokens": 1000000, "input": 4, "output": 6}]}"#,
    )
    .unwrap()
}

#[test]
fn a_call_whose_prompt_passes_a_tier_is_billed_at_the_tier_every_token_of_it() {
    let t = tiered();
    // 150 000 input + 60 000 read from the cache: a prompt of 210 000, above 200 000.
    let past = Tokens { input: 150_000, cache_write: 0, cache_read: 60_000, output: 1_000 };
    assert_eq!(past.cost(&t, false), (150_000.0 * 2.0 + 60_000.0 * 0.2 + 1_000.0 * 3.0) / 1e6);
    // A prompt of exactly 200 000 is not above it: the base prices.
    let at = Tokens { input: 140_000, cache_write: 0, cache_read: 60_000, output: 1_000 };
    assert_eq!(at.cost(&t, false), (140_000.0 * 1.0 + 60_000.0 * 0.1 + 1_000.0 * 2.0) / 1e6);
    // The cache written counts in the prompt too.
    let written = Tokens { input: 100_000, cache_write: 100_001, cache_read: 0, output: 0 };
    assert_eq!(written.cost(&t, false), (100_000.0 * 2.0 + 100_001.0 * 2.5) / 1e6);
    // The batch multiplier applies to the tier.
    let mut batch = t.clone();
    batch.batch = Some(0.5);
    assert_eq!(past.cost(&batch, true), past.cost(&t, false) * 0.5);
}

#[test]
fn the_highest_tier_passed_wins_and_its_cache_is_its_input_price_when_absent() {
    let t = tiered();
    let huge = Tokens { input: 900_000, cache_write: 1_000, cache_read: 200_000, output: 10 };
    assert_eq!(huge.cost(&t, false), (900_000.0 * 4.0 + 1_000.0 * 4.0 + 200_000.0 * 4.0 + 10.0 * 6.0) / 1e6);
    // The rates a call pays, for a caller that counts in another unit (nect4r counts in micro-units).
    let r = t.rates(1_100_000);
    assert_eq!((r.input, r.cache_write, r.cache_read, r.output), (4.0, 4.0, 4.0, 6.0));
    let r = t.rates(200_001);
    assert_eq!((r.input, r.cache_write, r.cache_read, r.output), (2.0, 2.5, 0.2, 3.0));
    let r = t.rates(200_000);
    assert_eq!((r.input, r.cache_write, r.cache_read, r.output), (1.0, 1.25, 0.1, 2.0));
}

#[test]
fn a_tariff_without_tiers_reads_and_costs_exactly_as_before() {
    // The shipped template has no tiers: each tariff writes back without the field, and costs, bit for bit, what the
    // formula before the tiers gave.
    let shipped = Prices::default_file();
    let before = |k: &Tokens, t: &Tariff, batch: bool| {
        let c = k.input as f64 * t.input
            + k.cache_write as f64 * t.cache_write.unwrap_or(t.input)
            + k.cache_read as f64 * t.cache_read.unwrap_or(t.input)
            + k.output as f64 * t.output;
        c / 1e6 * if batch { t.batch.unwrap_or(1.0) } else { 1.0 }
    };
    let calls = [
        Tokens { input: 1, cache_write: 0, cache_read: 0, output: 1 },
        Tokens { input: 123_457, cache_write: 4_321, cache_read: 98_765, output: 3_333 },
        Tokens { input: 2_000_000, cache_write: 0, cache_read: 500_000, output: 64_000 },
    ];
    let mut seen = 0;
    for (slug, tariffs) in &shipped.prices {
        for t in tariffs {
            assert!(t.tiers.is_empty(), "{slug}: the template has no tiers");
            let written = serde_json::to_value(t).unwrap();
            assert!(written.get("tiers").is_none(), "{slug}: a tariff without tiers writes no `tiers`");
            for k in &calls {
                for batch in [false, true] {
                    assert_eq!(k.cost(t, batch).to_bits(), before(k, t, batch).to_bits(), "{slug} from {}", t.from);
                }
            }
            seen += 1;
        }
    }
    assert!(seen >= 8, "{seen} tariffs");
}

#[test]
fn a_tier_that_is_not_a_price_is_refused_naming_the_slug() {
    let file = |tiers: &str| {
        format!(
            r#"{{"currency": "USD", "monthly_cap": 200, "prices": {{"m": [{{"from": "2026-01-01", "input": 1, "output": 2,
                "tiers": {tiers}}}]}}}}"#
        )
    };
    let refused = |tiers: &str| {
        let d = tempfile::tempdir().unwrap();
        let path = d.path().join("prices.json");
        std::fs::write(&path, file(tiers)).unwrap();
        Prices::load(&path).unwrap_err()
    };
    let e = refused(r#"[{"above_tokens": 200000, "input": -2, "output": 3}]"#);
    assert!(e.contains("m: a tier above 200000 tokens has a price that is negative or not a number"), "{e}");
    let e = refused(r#"[{"above_tokens": 0, "input": 2, "output": 3}]"#);
    assert!(e.contains("m: a tier above 0 tokens"), "{e}");
    let e = refused(r#"[{"above_tokens": 500000, "input": 2, "output": 3}, {"above_tokens": 200000, "input": 3, "output": 4}]"#);
    assert!(e.contains("m: the tiers' thresholds go up"), "{e}");
    // A tier without its input or output price is not read as zero.
    let e = refused(r#"[{"above_tokens": 200000, "input": 2}]"#);
    assert!(e.contains("output"), "{e}");
}
