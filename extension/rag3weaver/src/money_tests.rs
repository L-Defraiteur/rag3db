//! Witnesses of exact money: a decimal read exactly, the declared exponents, one currency and one scale per sum, a
//! rate rounded by its named mode, a change of scale, a commission spread over a thousand lines to the cent.
use super::*;
use serde_json::json;

fn eur(text: &str) -> Money {
    Money::parse(text, "EUR", 2).unwrap_or_else(|e| panic!("{text}: {e}"))
}

#[test]
fn a_decimal_text_reads_exactly_and_a_decimal_too_many_is_refused() {
    assert_eq!(eur("12500"), Money { minor: 1_250_000, currency: "EUR".into(), scale: 2 });
    assert_eq!(eur("-9.9").minor, -990);
    assert_eq!(eur("0.1").checked_add(&eur("0.2")).unwrap(), eur("0.3"), "0.1 + 0.2 is 0.3, no float");
    assert_eq!(eur("12500").decimal_text(), "12500.00");
    assert_eq!(eur("-0.05").decimal_text(), "-0.05");
    let e = Money::parse("9.999", "EUR", 2).expect_err("three decimals at scale 2");
    assert!(e.contains("9.999") && e.contains('2'), "said with the text and the scale: {e}");
    for bad in ["", "1,5", "1.2.3", "12 500", "1e3", "abc", "-"] {
        assert!(Money::parse(bad, "EUR", 2).is_err(), "« {bad} » is not a decimal");
    }
    assert!(Money::parse("92233720368547758.08", "EUR", 2).is_err(), "beyond an i64");
}

#[test]
fn the_declared_exponents_give_the_scale_and_a_scale_beyond_nine_is_refused() {
    let c = Currencies::shipped().expect("the table is shipped");
    assert_eq!((c.exponent("EUR"), c.exponent("JPY"), c.exponent("BHD"), c.exponent("USD")), (Some(2), Some(0), Some(3), Some(2)));
    assert_eq!(c.exponent("XYZ"), None);
    assert!(Money::new(1, "USD", 9).is_ok(), "a model call's cost, at 10⁻⁹");
    assert!(Money::new(1, "USD", 10).unwrap_err().contains('9'), "the bound is said");
    assert!(Money::new(1, "eur", 2).is_err(), "a code is three capital letters");
}

#[test]
fn a_sum_holds_within_one_currency_and_one_scale_and_an_overflow_is_refused() {
    let e = eur("1").checked_add(&Money::parse("1", "USD", 2).unwrap()).expect_err("two currencies");
    assert!(e.contains("EUR") && e.contains("USD"), "{e}");
    let e = eur("1").checked_add(&Money::parse("1", "EUR", 6).unwrap()).expect_err("two scales");
    assert!(e.contains('2') && e.contains('6') && e.contains("rescale"), "the scales and the conversion said: {e}");
    assert_eq!(eur("10").checked_sub(&eur("12.5")).unwrap(), eur("-2.5"));
    assert!(Money::new(i64::MAX, "EUR", 2).unwrap().checked_add(&eur("0.01")).is_err(), "an overflow");
    assert_eq!(eur("19.99").times_quantity(3).unwrap(), eur("59.97"));
    assert!(Money::new(i64::MAX, "EUR", 2).unwrap().times_quantity(2).is_err());
}

#[test]
fn a_rate_is_exact_and_rounds_by_its_named_mode() {
    assert_eq!(Rate::parse("4%").unwrap(), Rate::parse("0.04").unwrap());
    for bad in ["", "1,2", "4 %", "x", "1e2"] {
        assert!(Rate::parse(bad).is_err(), "« {bad} » is not a rate");
    }
    assert_eq!(eur("19.99").times(&Rate::parse("1.2").unwrap(), Rounding::HalfEven).unwrap(), eur("23.99"), "23.988");
    let half = Rate::parse("0.5").unwrap();
    let modes = |m: &str| -> Vec<String> {
        let r: Rounding = m.parse().unwrap();
        ["0.05", "0.07", "-0.05"].iter().map(|a| eur(a).times(&half, r).map(|x| x.decimal_text()).unwrap_or_else(|e| format!("refused: {e}"))).collect()
    };
    assert_eq!(modes("half_even")[..2], ["0.02", "0.04"], "0.025 → 0.02, 0.035 → 0.04");
    assert_eq!(modes("half_even")[2], "-0.02");
    assert_eq!(modes("half_up"), ["0.03", "0.04", "-0.03"]);
    assert_eq!(modes("down"), ["0.02", "0.03", "-0.02"]);
    assert_eq!(modes("up"), ["0.03", "0.04", "-0.03"]);
    assert!(modes("exact").iter().all(|m| m.starts_with("refused")), "{:?}", modes("exact"));
    assert_eq!(eur("10").times(&half, "exact".parse().unwrap()).unwrap(), eur("5"));
    assert_eq!(Rounding::default(), Rounding::HalfEven);
    assert!("nearest".parse::<Rounding>().unwrap_err().contains("half_even"), "the modes are said");
}

#[test]
fn a_change_of_scale_is_named_and_rounds_as_said() {
    let cost = Money::parse("0.123456789", "USD", 9).unwrap();
    assert_eq!(cost.rescale(2, Rounding::HalfEven).unwrap(), Money::parse("0.12", "USD", 2).unwrap());
    assert_eq!(cost.rescale(2, Rounding::Up).unwrap().decimal_text(), "0.13");
    assert!(cost.rescale(2, Rounding::Exact).is_err());
    assert_eq!(eur("1.5").rescale(6, Rounding::Exact).unwrap(), Money::parse("1.5", "EUR", 6).unwrap(), "finer is exact");
    assert!(eur("1").rescale(10, Rounding::Exact).is_err());
}

#[test]
fn comparing_and_sorting_hold_within_one_currency() {
    assert_eq!(eur("2").compare(&eur("10")).unwrap(), Ordering::Less);
    assert!(eur("2").compare(&Money::parse("2", "USD", 2).unwrap()).is_err());
    let mut v = vec![eur("3"), eur("-1"), eur("2.5")];
    sort(&mut v).unwrap();
    assert_eq!(v, [eur("-1"), eur("2.5"), eur("3")]);
    let mut mixed = vec![eur("3"), Money::parse("1", "USD", 2).unwrap()];
    assert!(sort(&mut mixed).unwrap_err().contains("USD"));
}

#[test]
fn the_json_form_carries_minor_units_and_currency_and_the_field_keeps_the_scale() {
    assert_eq!(eur("12500").to_json(), json!({"minor": 1_250_000, "currency": "EUR"}));
    assert_eq!(Money::from_json(&json!({"minor": 999, "currency": "EUR"}), 2).unwrap(), eur("9.99"));
    for bad in [json!({"minor": 9.99, "currency": "EUR"}), json!({"minor": 1}), json!({"minor": 1, "currency": "EUR", "x": 1}), json!(9.99)] {
        assert!(Money::from_json(&bad, 2).is_err(), "{bad}");
    }
}

/// **A commission on a thousand lines, to the cent** (c7, 2 December 2026): 4 % of each line, rounded line by line,
/// drifts from 4 % of the whole; rounded once on the whole and spread by the largest remainder, the lines sum to it
/// exactly, each within a cent of its exact share.
#[test]
fn a_commission_on_a_thousand_lines_is_rounded_once_and_spread_to_the_cent() {
    let lines: Vec<Money> = (0..1000).map(|i| Money::new(1000 + (i * 7919) % 10_000, "EUR", 2).unwrap()).collect();
    let rate = Rate::parse("4%").unwrap();
    let whole = lines.iter().try_fold(eur("0"), |s, l| s.checked_add(l)).unwrap();
    let commission = whole.times(&rate, Rounding::HalfEven).unwrap();
    let parts = spread(&commission, &lines).unwrap();
    assert_eq!(parts.len(), 1000);
    assert_eq!(parts.iter().try_fold(eur("0"), |s, p| s.checked_add(p)).unwrap(), commission, "the parts sum to the commission");
    for (l, p) in lines.iter().zip(&parts) {
        let exact4 = l.minor as i128 * 4; // the exact share, in hundredths of a cent
        assert!((p.minor as i128 * 100 - exact4).abs() <= 100, "{} is within a cent of 4 % of {}", p.decimal_text(), l.decimal_text());
    }
    assert!(spread(&commission, &[eur("0"), eur("0")]).is_err(), "no weight to spread over");
    assert!(spread(&commission, &[Money::parse("1", "USD", 2).unwrap()]).is_err(), "another currency");
}
