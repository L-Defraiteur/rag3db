//! The witnesses of the scripts' reading functions, each by a real `RhaiNode` in a declared graph.

use serde_json::{json, Value};

use super::text_functions_tests::script_on;

/// **A number read with the separators given**: the decimal one and the thousands one; a text that does not read with
/// them gives nothing — no number is invented.
#[test]
fn a_script_reads_a_number_with_the_separators_given_and_invents_none() {
    let out = script_on(
        json!({}),
        "[parse_number(`12 500,50`, `,`, ` `), parse_number(`12.500`, `,`, `.`), parse_number(`12,500.5`, `.`, `,`), parse_number(`-3`, `,`, ``), parse_number(`9 990`, `,`, ` `), parse_number(`12.50.0`, `,`, `.`), parse_number(`env. 15000`, `,`, ` `), parse_number(`12500`, `,`, ` `)]",
    )
    .expect("the script runs");
    assert_eq!(out, json!([12500.5, 12500, 12500.5, -3, 9990, null, null, 12500]), "groups of three after the first; affixes are not read here");
}

/// **A date read with its precision**: a year, a month, a day, the calendar checked; day first between slashes.
#[test]
fn a_script_reads_a_date_with_its_precision_and_checks_the_calendar() {
    let out = script_on(
        json!({}),
        "[parse_date(`2024`), parse_date(`03/2024`), parse_date(`12/03/2024`), parse_date(`2024-03-12`), parse_date(`29/02/2023`), parse_date(`bientôt`)]",
    )
    .expect("the script runs");
    assert_eq!(out[0], json!({ "iso": "2024", "precision": "year", "year": 2024, "month": null, "day": null, "min": "2024-01-01", "max": "2024-12-31" }));
    assert_eq!(out[1], json!({ "iso": "2024-03", "precision": "month", "year": 2024, "month": 3, "day": null, "min": "2024-03-01", "max": "2024-03-31" }));
    assert_eq!(out[2], json!({ "iso": "2024-03-12", "precision": "day", "year": 2024, "month": 3, "day": 12, "min": "2024-03-12", "max": "2024-03-12" }), "day first");
    assert_eq!(out[3]["iso"], json!("2024-03-12"));
    assert_eq!((out[4].clone(), out[5].clone()), (Value::Null, Value::Null), "no 29 February in 2023; no date in a word");
}

/// **A date carries its first and last day** (the catalogue's brick 8b, 30 November 2026): `min` and `max`, in ISO, so
/// that a date of any precision is a range, filtered by `overlaps` like a price. A year runs from 1 January to 31
/// December, a month to its last day (29 February in a leap year), a day is its own range.
#[test]
fn a_date_carries_its_first_and_last_day() {
    let out = script_on(json!({}), "[parse_date(`2024`), parse_date(`02/2024`), parse_date(`2023-02`), parse_date(`12/03/2024`)]").expect("the script runs");
    let bounds = |v: &Value| (v["min"].clone(), v["max"].clone());
    assert_eq!(bounds(&out[0]), (json!("2024-01-01"), json!("2024-12-31")), "a year: {}", out[0]);
    assert_eq!(bounds(&out[1]), (json!("2024-02-01"), json!("2024-02-29")), "a month of a leap year: {}", out[1]);
    assert_eq!(bounds(&out[2]), (json!("2023-02-01"), json!("2023-02-28")), "a month: {}", out[2]);
    assert_eq!(bounds(&out[3]), (json!("2024-03-12"), json!("2024-03-12")), "a day: {}", out[3]);
}

/// **A date with an hour or a zone is brought to its day** (30 November 2026): an export writes `2024-03-12T10:00` or
/// `2024-03-12 23:30:00+02:00`; the day as written is kept, with the day's precision. The hour is not a precision the
/// catalogue filters on, and a date read as nothing would be lost.
#[test]
fn a_date_with_an_hour_or_a_zone_is_brought_to_its_day() {
    let out = script_on(json!({}), "[parse_date(`2024-03-12T10:00`), parse_date(`2024-03-12 23:30:00+02:00`), parse_date(`2024-03-12T10:00:00Z`), parse_date(`2024-03-12Tbientôt`)]").expect("the script runs");
    for v in out.as_array().expect("a list").iter().take(3) {
        assert_eq!((v["iso"].clone(), v["precision"].clone(), v["min"].clone(), v["max"].clone()), (json!("2024-03-12"), json!("day"), json!("2024-03-12"), json!("2024-03-12")), "{v}");
    }
    assert_eq!(out[3], Value::Null, "what follows the day must be an hour");
}

/// **A link checked by its form**, without the network: its scheme, host and path, and whether it names an image.
#[test]
fn a_script_checks_a_link_by_its_form() {
    let out = script_on(
        json!({}),
        "[check_link(`https://exemple.test/photos/clio.JPG?v=2`), check_link(`exemple.test/photo.png`), check_link(`ftp://exemple.test/a.txt`)]",
    )
    .expect("the script runs");
    assert_eq!(out[0], json!({ "valid": true, "scheme": "https", "host": "exemple.test", "path": "/photos/clio.JPG", "image": true }));
    assert_eq!(out[1]["valid"], json!(false), "no scheme, not a link: {}", out[1]);
    assert_eq!((out[2]["valid"].clone(), out[2]["scheme"].clone(), out[2]["image"].clone()), (json!(false), json!("ftp"), json!(false)), "a link of the web only");
}
