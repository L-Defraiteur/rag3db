//! Witnesses of `NormalizeTableNode` on a dirty shop export made in the test: the header found under a title by a
//! declared `header_row` per sheet, the `TOTAL` row left out, then the declared rules — what reads rewritten, what does
//! not kept as written and counted by column, a date that reads two ways counted `ambiguous` and never turned, the
//! EAN-8 kept at 8 digits, the duplicate marked and not removed, and every declared kind counted once per row.

use serde_json::{json, Value};

use super::*;
use crate::dataflow::document_nodes::tests::run;
use crate::documents::fixture;

const RULES: &str = r#"{"columns": {"EAN": {"read_as": "ean", "kinds": [{"key": "ean_number", "form": "number"}]}, "Prix TTC": {"read_as": "number", "kinds": [{"key": "price_text", "form": "space_then_currency"}, {"key": "currency_glued", "form": "digit_then_currency"}]}, "Dernier relevé": {"read_as": "date", "formats": ["YYYY-MM-DD", "DD/MM/YYYY", "DD/MM/YY", "D Mon YYYY", "MM/DD/YYYY"], "kinds": [{"key": "date_dmy", "format": "DD/MM/YYYY"}, {"key": "date_dmy_short", "format": "DD/MM/YY"}, {"key": "date_month_en", "format": "D Mon YYYY"}, {"key": "date_us", "format": "MM/DD/YYYY"}]}}, "empty": {"key": "empty", "columns": ["Désignation"]}, "duplicate": {"key": "duplicate"}}"#;

fn read_node(path: &std::path::Path) -> String {
    format!("    doc[\"ReadDocumentNode(path='{}', header_row={{\"Rayons\": 2, \"salissures\": 0}}, skip_rows_starting_with=[\"TOTAL\"])\"]\n", path.display())
}

fn normalized(result: &str) -> Value {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("magasin.xlsx");
    fixture::dirty_shop(&path);
    let graph = format!("{}    n[\"NormalizeTableNode(sheet='Rayons', rules={RULES})\"]\n    doc -->|document:document| n\n", read_node(&path));
    run(&graph, result, Some(d.path())).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
fn a_header_row_by_sheet_finds_the_header_under_a_title_and_a_footer_row_is_left_out() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("magasin.xlsx");
    fixture::dirty_shop(&path);
    let out = run(&read_node(&path), "doc.document", Some(d.path())).expect("the graph runs");
    let s = &out["sheets"][0];
    assert_eq!(s["header"], json!(["EAN", "Désignation", "Prix TTC", "Dernier relevé"]), "the header on row 3: {out}");
    assert_eq!(s["rows"].as_array().map(Vec::len), Some(8), "eight rows, TOTAL left out: {}", s["rows"]);
    assert_eq!(out["sheets"][1]["header"], json!(["clé", "lignes"]), "the other sheet's header on its row 1: {out}");
}

#[test]
fn the_declared_kinds_are_counted_once_per_row() {
    let report = normalized("n.report");
    assert_eq!(report["counts"], json!({"price_text": 3, "currency_glued": 2, "ean_number": 3, "date_dmy": 1, "date_dmy_short": 1, "date_month_en": 1, "date_us": 0, "ambiguous": 2, "empty": 1, "duplicate": 1}), "{report}");
    assert_eq!(report["rows"], json!(8), "{report}");
}

#[test]
fn what_reads_is_rewritten_and_what_does_not_is_kept_and_said_by_column() {
    let table = normalized("n.table");
    let rows = &table["sheets"][0]["rows"];
    assert_eq!(rows[0], json!({"EAN": "3017620422003", "Désignation": "Pâte à tartiner", "Prix TTC": 2.2, "Dernier relevé": "2026-11-05"}), "{table}");
    assert_eq!((rows[1]["EAN"].clone(), rows[1]["Prix TTC"].clone(), rows[1]["Dernier relevé"].clone()), (json!("80861263"), json!(2.62), json!("2026-11-15")), "the EAN-8 kept at 8 digits: {table}");
    assert_eq!((rows[2]["Dernier relevé"].clone(), rows[3]["Dernier relevé"].clone()), (json!("2026-11-15"), json!("2026-11-15")), "{table}");
    assert_eq!((rows[7]["Prix TTC"].clone(), rows[7]["Dernier relevé"].clone()), (json!("sur demande"), json!("bientôt")), "kept as written: {table}");
    crate::spreadsheet::parse(&table).expect("the intermediate format of a spreadsheet");
    let report = normalized("n.report");
    assert_eq!(report["unreadable"], json!([
        {"column": "Prix TTC", "read_as": "number", "count": 1, "examples": ["sur demande"]},
        {"column": "Dernier relevé", "read_as": "date", "count": 1, "examples": ["bientôt"]}
    ]), "{report}");
}

#[test]
fn a_date_that_reads_two_ways_is_ambiguous_and_never_turned() {
    let table = normalized("n.table");
    let rows = &table["sheets"][0]["rows"];
    assert_eq!((rows[4]["Dernier relevé"].clone(), rows[5]["Dernier relevé"].clone()), (json!("11/05/2026"), json!("05/11/2026")), "kept as written: {table}");
    let report = normalized("n.report");
    assert_eq!(report["ambiguous"], json!([{"column": "Dernier relevé", "count": 2, "examples": ["11/05/2026", "05/11/2026"]}]), "{report}");
}

#[test]
fn the_duplicate_is_marked_and_not_removed() {
    let table = normalized("n.table");
    let rows = table["sheets"][0]["rows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 8, "nothing removed");
    assert_eq!(rows[6]["duplicate_of"], json!(1), "row 7 repeats row 1: {table}");
    assert!(rows[0].get("duplicate_of").is_none(), "the first is not a duplicate");
}

#[test]
fn wrong_rules_are_refused_before_anything_runs() {
    for (rules, said) in [
        (r#"{"columns": {"Prix TTC": {"read_as": "money"}}}"#, "money"),
        (r#"{"columns": {"Dernier relevé": {"read_as": "date", "formats": ["JJ/MM/AAAA"]}}}"#, "JJ/MM/AAAA"),
        (r#"{"columns": {"Prix TTC": {"read_as": "number", "kinds": [{"key": "x", "form": "smells_like_money"}]}}}"#, "smells_like_money"),
    ] {
        let e = NormalizeTableNodeFactory.create("n", &json!({"rules": serde_json::from_str::<Value>(rules).unwrap()})).err().expect("refused at creation");
        assert!(e.contains(said), "{e}");
    }
}

#[test]
fn the_factory_declares_a_pure_node_for_a_dry_run() {
    assert_eq!(NormalizeTableNodeFactory.dry_run(&json!({})), DryRun::Play);
}

/// A sheet as ReadDocumentNode reads it (`{name, header, rows}`), for the witnesses of the declared patterns.
fn dealer() -> Value {
    json!({"name": "Stock", "header": ["Prix", "Km", "Année/MEC"], "rows": [
        {"Prix": 12000, "Km": 33600, "Année/MEC": "01/2021"},
        {"Prix": "11300€ TTC", "Km": "33 600 km", "Année/MEC": "MEC 2021"},
        {"Prix": "11 100 €", "Km": "45300 KM", "Année/MEC": "2021"},
        {"Prix": "13 000 HT", "Km": "45k km", "Année/MEC": "MEC 2019"},
        {"Prix": "10 000 HT", "Km": "12k km", "Année/MEC": "13/2021"}
    ]})
}

const DEALER_RULES: &str = r#"{"columns": {
  "Prix": {"read_as": "number", "strip": ["TTC", "HT"], "kinds": [
    {"key": "price_ht", "pattern": "(?i)\\bHT\\s*$", "factor": 1.2},
    {"key": "price_ttc_text", "pattern": "(?i)TTC\\s*$"},
    {"key": "price_text", "form": "space_then_currency"}]},
  "Km": {"read_as": "number", "strip": ["km", "k"], "kinds": [
    {"key": "km_k", "pattern": "(?i)^\\s*[\\d.,]+\\s*k\\s*km\\s*$", "factor": 1000},
    {"key": "km_text", "pattern": "(?i)km\\s*$"}]},
  "Année/MEC": {"read_as": "date", "prefixes": ["MEC "], "formats": ["MM/YYYY", "YYYY"], "kinds": [
    {"key": "year_mec", "pattern": "^MEC "}, {"key": "month_year", "format": "MM/YYYY"}]}
}}"#;

fn cleaned(rules: &str, sheet: &Value) -> (Value, Value) {
    let rules = Rules::from(&serde_json::from_str::<Value>(rules).unwrap()).unwrap_or_else(|e| panic!("{e}"));
    normalize(sheet, &rules, &crate::readers::Readers::shipped())
}

/// **A dealer's forms, declared and not coded** (2 December 2026, banc's second demo): a price HT made TTC by the
/// factor its rule declares, « 45k km » by its factor 1000, units and words stripped by the column's rule, a year
/// behind « MEC ».
#[test]
fn declared_patterns_read_a_price_ht_a_km_in_thousands_and_a_prefixed_year() {
    let (table, report) = cleaned(DEALER_RULES, &dealer());
    let col = |c: &str| table["sheets"][0]["rows"].as_array().unwrap().iter().map(|r| r[c].clone()).collect::<Vec<_>>();
    assert_eq!(col("Prix"), [json!(12000.0), json!(11300.0), json!(11100.0), json!(15600.0), json!(12000.0)], "HT × 1.2, as its rule says: {table}");
    assert_eq!(col("Km"), [json!(33600.0), json!(33600.0), json!(45300.0), json!(45000.0), json!(12000.0)], "{table}");
    assert_eq!(col("Année/MEC"), [json!("2021-01"), json!("2021"), json!("2021"), json!("2019"), json!("13/2021")], "« 13/2021 » does not read, kept: {table}");
    assert_eq!(report["counts"]["price_ht"], json!(2), "{report}");
    assert_eq!(report["counts"]["km_k"], json!(2), "{report}");
    assert_eq!(report["counts"]["year_mec"], json!(2), "{report}");
    assert_eq!(report["counts"]["month_year"], json!(1), "{report}");
}

/// **The report says, for each kind with a pattern, how many cells it converted**: a wrong rate or a wrong pattern shows
/// in the count.
#[test]
fn the_report_counts_the_cells_each_pattern_converted() {
    let (_, report) = cleaned(DEALER_RULES, &dealer());
    assert_eq!(report["converted"], json!({"km_k": 2, "km_text": 4, "price_ht": 2, "price_ttc_text": 1, "year_mec": 2}), "{report}");
}

/// Two factors that both take on a cell never multiply: the cell is ambiguous, kept as written.
#[test]
fn two_factors_on_one_cell_make_it_ambiguous_and_keep_it() {
    let rules = r#"{"columns": {"Prix": {"read_as": "number", "strip": ["HT"], "kinds": [
        {"key": "ht_a", "pattern": "HT$", "factor": 1.2}, {"key": "ht_b", "pattern": "\\d HT$", "factor": 1.055}]}}}"#;
    let sheet = json!({"name": "S", "header": ["Prix"], "rows": [{"Prix": "100 HT"}]});
    let (table, report) = cleaned(rules, &sheet);
    assert_eq!(table["sheets"][0]["rows"][0]["Prix"], json!("100 HT"), "kept as written: {table}");
    assert_eq!(report["ambiguous"], json!([{"column": "Prix", "count": 1, "examples": ["100 HT"]}]), "{report}");
}

/// A pattern that does not compile, a back-reference (the engine is linear: an agent writes these patterns), a factor on
/// a type that is not a number: refused when the node is made.
#[test]
fn wrong_patterns_and_factors_are_refused_when_the_node_is_made() {
    for (rules, said) in [
        (r#"{"columns": {"Prix": {"read_as": "number", "kinds": [{"key": "x", "pattern": "(HT"}]}}}"#, "(HT"),
        (r#"{"columns": {"Prix": {"read_as": "number", "kinds": [{"key": "x", "pattern": "(a)\\1"}]}}}"#, "(a)\\1"),
        (r#"{"columns": {"Année": {"read_as": "date", "formats": ["YYYY"], "kinds": [{"key": "x", "pattern": "^MEC", "factor": 2}]}}}"#, "factor"),
    ] {
        let e = NormalizeTableNodeFactory.create("n", &json!({"rules": serde_json::from_str::<Value>(rules).unwrap()})).err().expect("refused");
        assert!(e.contains(said), "{e}");
    }
}

/// A column of prices as written, one cell per row.
fn written_prices(cells: &[Value]) -> Value {
    json!({"name": "Prix", "header": ["Prix"], "rows": cells.iter().map(|c| json!({"Prix": c})).collect::<Vec<_>>()})
}

fn money_col(rules: &str, cells: &[Value]) -> (Vec<Value>, Value) {
    let (table, report) = cleaned(rules, &written_prices(cells));
    (table["sheets"][0]["rows"].as_array().unwrap().iter().map(|r| r["Prix"].clone()).collect(), report)
}

/// **A written price reads as exact money in its column's currency** (5 December 2026, the money reader): « 12 500 € »,
/// « 9,99 EUR », « € 7 », « 1.234,50 € » and a number read as {minor, currency}, never through a float; a price in
/// another currency or a text that is no price is kept as written and said; « 1,234 € » reads two ways (a thousand
/// two hundred and thirty-four, or one point two three four) and is ambiguous, never guessed.
#[test]
fn a_money_column_reads_written_prices_exactly_in_its_currency() {
    let rules = r#"{"columns": {"Prix": {"read_as": "money", "currency": "EUR"}}}"#;
    let cells = [json!("12 500 €"), json!("9,99 EUR"), json!("€ 7"), json!("1.234,50 €"), json!(12.5), json!("-3,10 eur"),
                 json!("sur demande"), json!("$1,234.00"), json!("1,234 €"), json!("12 500,505 €")];
    let (col, report) = money_col(rules, &cells);
    let eur = |minor: i64| json!({"minor": minor, "currency": "EUR"});
    assert_eq!(col[..6], [eur(1_250_000), eur(999), eur(700), eur(123_450), eur(1250), eur(-310)], "exact, in cents");
    assert_eq!(col[6..], [json!("sur demande"), json!("$1,234.00"), json!("1,234 €"), json!("12 500,505 €")], "kept as written");
    assert_eq!(report["unreadable"], json!([{"column": "Prix", "read_as": "money", "count": 3, "examples": ["sur demande", "$1,234.00", "12 500,505 €"]}]), "{report}");
    assert_eq!(report["ambiguous"], json!([{"column": "Prix", "count": 1, "examples": ["1,234 €"]}]), "{report}");
    assert_eq!(report["money"], json!({"Prix": {"currency": "EUR", "scale": 2}}), "the scale the values are in: {report}");
}

/// The column declares its decimal separator and a finer scale; `$` takes the column's currency when it is one of the
/// dollars, and a decimal too many at the scale is refused, not rounded.
#[test]
fn a_declared_decimal_and_scale_read_dollars_and_refuse_a_decimal_too_many() {
    let rules = r#"{"columns": {"Prix": {"read_as": "money", "currency": "USD", "decimal": ".", "scale": 6}}}"#;
    let (col, report) = money_col(rules, &[json!("$1,234.00"), json!("1,234"), json!("0.000123 USD"), json!("$5"), json!("0.0000001 $"), json!("CA$ 3")]);
    let usd = |minor: i64| json!({"minor": minor, "currency": "USD"});
    assert_eq!(col[..4], [usd(1_234_000_000), usd(1_234_000_000), usd(123), usd(5_000_000)], "at scale 6: {report}");
    assert_eq!(col[4..], [json!("0.0000001 $"), json!("CA$ 3")], "seven decimals at scale 6, and Canadian dollars: {report}");
    assert_eq!(report["ambiguous"], json!([]), "a declared decimal leaves nothing ambiguous: {report}");
    assert_eq!(report["money"], json!({"Prix": {"currency": "USD", "scale": 6}}));
}

#[test]
fn a_money_rule_without_its_currency_or_with_a_wrong_one_is_refused() {
    for (rule, said) in [(r#"{"read_as": "money"}"#, "currency"), (r#"{"read_as": "money", "currency": "EUX"}"#, "EUX"),
                         (r#"{"read_as": "money", "currency": "EUR", "scale": 10}"#, "9"),
                         (r#"{"read_as": "money", "currency": "EUR", "decimal": ";"}"#, "decimal"),
                         (r#"{"read_as": "number", "currency": "EUR"}"#, "money")] {
        let rules = format!(r#"{{"columns": {{"Prix": {rule}}}}}"#);
        let e = Rules::from(&serde_json::from_str::<Value>(&rules).unwrap()).err().unwrap_or_else(|| panic!("{rule} is refused"));
        assert!(e.contains(said), "{rule}: said with « {said} »: {e}");
    }
}
