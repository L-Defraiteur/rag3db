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
    assert_eq!(out[0], json!({ "iso": "2024", "precision": "year", "year": 2024, "month": null, "day": null }));
    assert_eq!(out[1], json!({ "iso": "2024-03", "precision": "month", "year": 2024, "month": 3, "day": null }));
    assert_eq!(out[2], json!({ "iso": "2024-03-12", "precision": "day", "year": 2024, "month": 3, "day": 12 }), "day first");
    assert_eq!(out[3]["iso"], json!("2024-03-12"));
    assert_eq!((out[4].clone(), out[5].clone()), (Value::Null, Value::Null), "no 29 February in 2023; no date in a word");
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
