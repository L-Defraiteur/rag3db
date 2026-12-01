//! Witnesses of the typed filters of `document_find` (1 December 2026): on a catalogue whose columns mix what reads and
//! what does not, a typed filter keeps what reads and says what it skipped, by column; `not_readable_as` gives exactly
//! the skipped rows; `empty` the blank ones; and number, date, boolean and enum read by the declared table.

use serde_json::{json, Value};

use super::*;

const N: usize = 40;

fn price(i: usize) -> Option<usize> {
    (i % 10 != 0 && i % 10 != 5).then_some(5000 + 500 * i)
}

fn year(i: usize) -> Option<usize> {
    (i % 13 != 0).then_some(2010 + i % 12)
}

/// A catalogue of 40 rows written as an .xlsx: `Prix` (mixed: « 12 500 € », « 9500 », « sur demande », « nous
/// consulter »), `Année` (mixed: years, « inconnue »), `Neuf` (oui, non, vrai, ?), `Énergie` (three fuels and one
/// unknown), `Livraison` (dates in three formats and « bientôt »), `Note` (absent, blank or « ok »).
fn catalogue(dir: &std::path::Path) -> String {
    let fr = |n: usize| {
        let s = n.to_string();
        let mut out = String::new();
        for (k, c) in s.chars().enumerate() {
            if k > 0 && (s.len() - k) % 3 == 0 {
                out.push(' ');
            }
            out.push(c);
        }
        out
    };
    let rows: Vec<Value> = (0..N)
        .map(|i| {
            let prix = match price(i) {
                None if i % 10 == 0 => "sur demande".to_string(),
                None => "nous consulter".to_string(),
                Some(p) if i % 2 == 0 => format!("{} €", fr(p)),
                Some(p) => p.to_string(),
            };
            let annee = year(i).map_or("inconnue".to_string(), |y| y.to_string());
            let neuf = ["oui", "non", "vrai", "?"][i % 4];
            let energie = ["essence", "diesel", "électrique", "hydrogène"][i % 4];
            let livraison = ["2024-03-12", "12/03/2024", "2024-03", "bientôt", "2024-04-02"][i % 5];
            let mut r = json!({"prix": prix, "annee": annee, "neuf": neuf, "energie": energie, "livraison": livraison});
            match i % 7 {
                0 => {}
                1 => r["note"] = json!("   "),
                _ => r["note"] = json!("ok"),
            }
            r
        })
        .collect();
    let col = |k: &str, l: &str, t: &str| json!({"key": k, "label": l, "type": t});
    let table = json!({"sheets": [{"name": "Catalogue", "columns": [col("prix", "Prix", "mixed"), col("annee", "Année", "mixed"), col("neuf", "Neuf", "mixed"), col("energie", "Énergie", "text"), col("livraison", "Livraison", "mixed"), col("note", "Note", "text")], "rows": rows}]});
    let path = dir.join("catalogue.xlsx");
    std::fs::write(&path, crate::spreadsheet::to_xlsx(&crate::spreadsheet::parse(&table).unwrap()).unwrap()).unwrap();
    path.display().to_string()
}

fn find_with(filters: Value) -> (Value, tempfile::TempDir) {
    let d = tempfile::tempdir().unwrap();
    let path = catalogue(d.path());
    let out = find(&RootPolicy::under([d.path().to_path_buf()]), &json!({"path": path, "filters": filters})).unwrap_or_else(|e| panic!("{e}"));
    (out, d)
}

fn rows(out: &Value) -> Vec<u64> {
    out["rows"].as_array().unwrap().iter().map(|r| r["row"].as_u64().unwrap()).collect()
}

#[test]
fn a_number_filter_on_a_mixed_column_keeps_what_reads_and_says_what_it_skipped() {
    let (out, _d) = find_with(json!([{"column": "Prix", "max": 15000}]));
    let want = (0..N).filter(|&i| price(i).is_some_and(|p| p <= 15000)).count();
    assert_eq!(out["matches"], json!(want), "« 12 500 € » and « 9500 » both read: {out}");
    assert_eq!(out["skipped"], json!([{"column": "Prix", "read_as": "number", "count": 8, "examples": ["sur demande", "nous consulter"]}]), "{out}");
    assert!(out["note"].as_str().is_some_and(|n| n.contains("Prix : 8 sautée(s)") && n.contains("« sur demande »")), "{out}");
}

#[test]
fn two_filters_on_two_mixed_columns_say_their_skips_apart() {
    let (out, _d) = find_with(json!([{"column": "Prix", "max": 15000}, {"column": "Année", "min": 2018}]));
    let want = (0..N).filter(|&i| price(i).is_some_and(|p| p <= 15000) && year(i).is_some_and(|y| y >= 2018)).count();
    assert_eq!(out["matches"], json!(want), "{out}");
    let years_skipped = (0..N).filter(|&i| year(i).is_none()).count();
    assert_eq!(out["skipped"], json!([
        {"column": "Prix", "read_as": "number", "count": 8, "examples": ["sur demande", "nous consulter"]},
        {"column": "Année", "read_as": "number", "count": years_skipped, "examples": ["inconnue"]}
    ]), "each column counts its own, even a row the other filter left out: {out}");
}

#[test]
fn not_readable_as_gives_exactly_the_skipped_rows_as_written() {
    let (out, _d) = find_with(json!([{"column": "Prix", "not_readable_as": "number"}]));
    let want: Vec<u64> = (0..N).filter(|&i| price(i).is_none()).map(|i| i as u64 + 1).collect();
    assert_eq!(rows(&out), want, "{out}");
    assert_eq!(out["rows"][0]["values"]["Prix"], json!("sur demande"), "as written: {out}");
}

#[test]
fn empty_and_not_empty_split_the_rows() {
    let (blank, _d) = find_with(json!([{"column": "Note", "empty": true}]));
    let want: Vec<u64> = (0..N).filter(|i| i % 7 <= 1).map(|i| i as u64 + 1).collect();
    assert_eq!(rows(&blank), want, "absent or only spaces: {blank}");
    let (full, _d) = find_with(json!([{"column": "Note", "empty": false}]));
    assert_eq!(full["matches"], json!(N - want.len()), "{full}");
    let (both, _d) = find_with(json!([{"column": "Prix", "not_readable_as": "number"}, {"column": "Année", "min": 2018}]));
    let want = (0..N).filter(|&i| price(i).is_none() && year(i).is_some_and(|y| y >= 2018)).count();
    assert_eq!(both["matches"], json!(want), "combined with another filter: {both}");
}

#[test]
fn a_date_reads_in_its_formats_and_compares_at_its_precision() {
    let (out, _d) = find_with(json!([{"column": "Livraison", "read_as": "date", "min": "2024-03", "max": "2024-03"}]));
    let want = (0..N).filter(|i| i % 5 <= 2).count();
    assert_eq!(out["matches"], json!(want), "2024-03-12, 12/03/2024 and 2024-03 are in March 2024: {out}");
    assert_eq!(out["skipped"][0]["examples"], json!(["bientôt"]), "{out}");
}

#[test]
fn a_boolean_reads_its_words_and_an_enum_its_values() {
    let (out, _d) = find_with(json!([{"column": "Neuf", "read_as": "boolean", "equals": true}]));
    assert_eq!((out["matches"].clone(), out["skipped"][0]["count"].clone(), out["skipped"][0]["examples"].clone()), (json!(20), json!(10), json!(["?"])), "oui and vrai: {out}");
    let values = json!(["essence", "diesel", "électrique"]);
    let (out, _d) = find_with(json!([{"column": "Énergie", "read_as": "enum", "values": values, "equals": "Diesel"}]));
    assert_eq!((out["matches"].clone(), out["skipped"][0]["count"].clone()), (json!(10), json!(10)), "{out}");
    let (out, _d) = find_with(json!([{"column": "Énergie", "not_readable_as": "enum", "values": values}]));
    assert_eq!(out["rows"][0]["values"]["Énergie"], json!("hydrogène"), "{out}");
    assert_eq!(out["matches"], json!(10), "{out}");
}

#[test]
fn a_filter_says_what_does_not_read_in_its_own_bounds() {
    let d = tempfile::tempdir().unwrap();
    let path = catalogue(d.path());
    let e = find(&RootPolicy::under([d.path().to_path_buf()]), &json!({"path": path, "filters": [{"column": "Livraison", "read_as": "date", "min": "demain"}]})).unwrap_err();
    assert!(e.contains("does not read as date"), "{e}");
    let e = find(&RootPolicy::under([d.path().to_path_buf()]), &json!({"path": path, "filters": [{"column": "Prix", "read_as": "money"}]})).unwrap_err();
    assert!(e.contains("not a type that reads"), "{e}");
}
