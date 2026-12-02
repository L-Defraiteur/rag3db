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

/// **A heterogeneous column stays as written** (Lucie, 1 December 2026: « une colonne hétéroclite, qu'on ne peut pas
/// normaliser, doit le rester explicitement, en texte intégral »): `mixed` keeps every value as text exactly as written,
/// never converted; the .xlsx says it by a note on its header, and the .csv writes it as it is.
#[test]
fn a_mixed_column_keeps_its_values_as_written_and_says_so() {
    let v = json!({"sheets": [{"name": "Prix", "columns": [{"key": "price", "label": "Prix", "type": "mixed"}],
        "rows": [{"price": "12 500 €"}, {"price": "sur demande"}, {"price": 9900}, {"price": 12.50}, {}]}]});
    let sheets = parse(&v).expect("a mixed column takes any value");
    assert_eq!(sheets[0].rows.iter().map(|r| r[0].clone()).collect::<Vec<_>>(),
        [Cell::Text("12 500 €".into()), Cell::Text("sur demande".into()), Cell::Text("9900".into()), Cell::Text("12.5".into()), Cell::Empty],
        "every value as text, never a number");
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("p.xlsx");
    std::fs::write(&path, to_xlsx(&sheets).unwrap()).unwrap();
    let book = crate::documents::read_xlsx(&path).unwrap();
    let at = |r: u32| serde_json::to_value(&book.sheets[0].cell(r, 0).unwrap().value).unwrap();
    assert_eq!((at(1), at(2), at(3)), (json!({"type": "text", "value": "12 500 €"}), json!({"type": "text", "value": "sur demande"}), json!({"type": "text", "value": "9900"})));
    let comments = zip_part(&path, "xl/comments1.xml");
    assert!(comments.contains("hétéroclite"), "a note on its header says it: {comments}");
    assert_eq!(String::from_utf8(to_csv(&sheets[0]).unwrap()).unwrap(), "Prix\n12 500 €\nsur demande\n9900\n12.5\n\"\"\n", "an empty cell alone on its line is quoted");
    let schema: Value = serde_json::from_slice(crate::builtin_templates::get("documents/spreadsheet.schema.json").unwrap()).unwrap();
    assert!(jsonschema::validator_for(&schema).unwrap().is_valid(&v), "the schema knows `mixed`");
}

/// A part of a zip file, as text (empty when absent).
fn zip_part(path: &std::path::Path, name: &str) -> String {
    use std::io::Read;
    let mut z = zip::ZipArchive::new(std::fs::File::open(path).unwrap()).unwrap();
    let mut s = String::new();
    if let Ok(mut f) = z.by_name(name) {
        f.read_to_string(&mut s).unwrap();
    }
    s
}

/// **An .ods is written by hand in ODF and read back with its kinds** (2 December 2026, the study of the office
/// formats): the labels, a number as a number, a boolean as a boolean, a text with the characters XML escapes, a link,
/// and a mixed column's note on its header.
#[test]
fn an_ods_is_read_back_with_its_labels_numbers_booleans_and_texts() {
    let mut v = example();
    v["sheets"][0]["columns"].as_array_mut().unwrap().push(json!({"key": "new", "label": "Neuf <&>", "type": "boolean"}));
    v["sheets"][0]["rows"][0]["new"] = json!(true);
    v["sheets"][0]["rows"][1]["brand"] = json!("Kia & « Ceed »");
    v["sheets"].as_array_mut().unwrap().push(json!({"name": "Prix", "columns": [{"key": "p", "label": "Prix", "type": "mixed"}], "rows": [{"p": "12 500 €"}, {"p": 9900}]}));
    let sheets = parse(&v).expect("valid");
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("v.ods");
    std::fs::write(&path, to_ods(&sheets).expect("written")).unwrap();
    assert_eq!(zip_part(&path, "mimetype"), "application/vnd.oasis.opendocument.spreadsheet", "the ODF mimetype, first and stored");
    let book = crate::documents::read_workbook(&path).expect("read back");
    assert_eq!(book.sheets.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["Véhicules", "Prix"]);
    let s = &book.sheets[0];
    let at = |r: u32, c: u32| s.cell(r, c).map(|c| serde_json::to_value(&c.value).unwrap());
    assert_eq!(at(0, 6), Some(json!({"type": "text", "value": "Neuf <&>"})), "a label with the characters XML escapes");
    assert_eq!(at(1, 1), Some(json!({"type": "float", "value": 12500.0})), "a number stays a number");
    assert_eq!(at(1, 6), Some(json!({"type": "bool", "value": true})), "a boolean stays a boolean");
    assert_eq!(at(2, 0), Some(json!({"type": "text", "value": "Kia & « Ceed »"})));
    assert_eq!(at(1, 5), Some(json!({"type": "text", "value": "https://exemple.test/clio"})), "a link's text");
    assert!(zip_part(&path, "content.xml").contains(r#"xlink:href="https://exemple.test/clio""#), "the link itself");
    assert!(zip_part(&path, "content.xml").contains(MIXED_NOTE), "the mixed column's note");
    let p = &book.sheets[1];
    assert_eq!(serde_json::to_value(&p.cell(2, 0).unwrap().value).unwrap(), json!({"type": "text", "value": "9900"}), "mixed: as written, never a number");
}
