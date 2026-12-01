//! Witnesses of the intermediate format of a spreadsheet: readable refusals by sheet, row and column; an `.xlsx` read
//! back with its labels, numbers, dates, ranges and links; a `.csv` as written; the shipped schema takes the example.

use serde_json::{json, Value};

use super::*;

fn example() -> Value {
    json!({"sheets": [{
        "name": "Véhicules",
        "columns": [
            {"key": "brand", "label": "Marque", "type": "text"},
            {"key": "price", "label": "Prix", "type": "number", "format": "0.00"},
            {"key": "registered", "label": "Mise en circulation", "type": "date", "format": "month"},
            {"key": "power", "label": "Puissance", "type": "range"},
            {"key": "fuel", "label": "Énergie", "type": "enum", "values": ["essence", "électrique"]},
            {"key": "page", "label": "Fiche", "type": "link"}
        ],
        "rows": [
            {"brand": "Renault", "price": 12500, "registered": "2019-04", "power": {"min": 90, "max": 110}, "fuel": "essence", "page": "https://exemple.test/clio"},
            {"brand": "Kia", "price": 9990.5, "registered": {"iso": "2021-11", "precision": "month", "min": 0, "max": 0}, "power": {"raw": "à partir de 120"}, "fuel": "électrique"}
        ]
    }]})
}

fn with_row(row: Value) -> Value {
    let mut v = example();
    let rows = v["sheets"][0]["rows"].as_array_mut().unwrap();
    while rows.len() < 11 {
        rows.push(json!({"brand": "Dacia"}));
    }
    rows.push(row);
    v
}

#[test]
fn an_undeclared_column_is_said_at_its_row_with_the_declared_ones() {
    let e = parse(&with_row(json!({"brand": "Fiat", "prix": 3}))).unwrap_err();
    assert!(e.contains("feuille « Véhicules », ligne 12") && e.contains("« prix » n'est pas déclarée") && e.contains("brand, price"), "{e}");
}

#[test]
fn a_wrong_value_is_said_at_its_row_and_column() {
    let e = parse(&with_row(json!({"price": "douze mille"}))).unwrap_err();
    assert!(e.contains("ligne 12, colonne « price »") && e.contains("un nombre attendu"), "{e}");
    let e = parse(&with_row(json!({"fuel": "diesel"}))).unwrap_err();
    assert!(e.contains("« diesel » n'est pas une des valeurs (essence, électrique)"), "{e}");
    let e = parse(&with_row(json!({"registered": "2019-04-02"}))).unwrap_err();
    assert!(e.contains("précision « month »"), "{e}");
    let e = parse(&with_row(json!({"page": "exemple.test"}))).unwrap_err();
    assert!(e.contains("https://"), "{e}");
}

#[test]
fn an_xlsx_is_read_back_with_its_labels_numbers_dates_ranges_and_links() {
    let sheets = parse(&example()).expect("the example is valid");
    let bytes = to_xlsx(&sheets).expect("written");
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("v.xlsx");
    std::fs::write(&path, &bytes).unwrap();
    let book = crate::documents::read_xlsx(&path).expect("read back");
    let s = &book.sheets[0];
    assert_eq!(s.name, "Véhicules");
    let text = |r: u32, c: u32| s.cell(r, c).map(|c| serde_json::to_value(&c.value).unwrap());
    assert_eq!(text(0, 0), Some(json!({"type": "text", "value": "Marque"})));
    assert_eq!(text(0, 4), Some(json!({"type": "text", "value": "Énergie"})));
    assert_eq!(text(1, 1), Some(json!({"type": "float", "value": 12500.0})), "a number stays a number");
    assert_eq!(s.cell(1, 1).and_then(|c| c.number_format.clone()).as_deref(), Some("0.00"), "with its format");
    assert_eq!(text(1, 2), Some(json!({"type": "text", "value": "2019-04"})), "a date by its ISO text, at its precision");
    assert_eq!(text(2, 2), Some(json!({"type": "text", "value": "2021-11"})), "a date of the base by its iso");
    assert_eq!(text(1, 3), Some(json!({"type": "text", "value": "90-110"})), "a range in one column");
    assert_eq!(text(2, 3), Some(json!({"type": "text", "value": "à partir de 120"})), "a range as it was written");
    assert_eq!(s.cell(1, 5).and_then(|c| c.link.clone()).as_deref(), Some("https://exemple.test/clio"), "a link as a hyperlink");
    assert!(s.cell(2, 5).is_none(), "an absent value is an empty cell");
}

#[test]
fn a_csv_holds_the_labels_then_each_cell_s_text() {
    let sheets = parse(&example()).unwrap();
    let csv = String::from_utf8(to_csv(&sheets[0]).unwrap()).unwrap();
    assert_eq!(
        csv,
        "Marque,Prix,Mise en circulation,Puissance,Énergie,Fiche\nRenault,12500,2019-04,90-110,essence,https://exemple.test/clio\nKia,9990.5,2021-11,à partir de 120,électrique,\n"
    );
}

#[test]
fn the_shipped_schema_takes_the_example_and_refuses_an_unknown_type() {
    let schema: Value = serde_json::from_slice(crate::builtin_templates::get("documents/spreadsheet.schema.json").expect("the schema is shipped")).unwrap();
    let v = jsonschema::validator_for(&schema).expect("a JSON Schema");
    assert!(v.is_valid(&example()), "{:?}", v.iter_errors(&example()).map(|e| e.to_string()).collect::<Vec<_>>());
    let mut bad = example();
    bad["sheets"][0]["columns"][0]["type"] = json!("money");
    assert!(!v.is_valid(&bad), "an unknown type");
    assert!(parse(&bad).unwrap_err().contains("type « money » inconnu"), "the parser agrees");
}
