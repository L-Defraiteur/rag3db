//! **A second data demo, end to end: a car dealer's stock** (2 December 2026). The dirty stock export of a dealer
//! becomes a catalogue linked to the ADEME base, that answers « diesel à moins de 15 000 € » and foils its traps. Prices
//! as text, with « € TTC », or **before tax** (« 7 500 HT », 9 000 € with the tax); mileages in text or in thousands
//! (« 45k km »); years as « 01/2022 » or « MEC 2021 »; energies and brands in variants; cases changed; the year copied
//! into a version; a duplicated line (`tests/fixtures/demo-concession`, its sheet `salissures` the truth of what was
//! put in). Every step a declared graph played by `run_graph`, with no model: the export read; cleaned by declared rules
//! (`NormalizeTableNode`: a price before tax brought to the price with tax by its declared factor), judged against the
//! sheet; the ADEME versions and the listings ingested, linked by a key made the same way on both sides by one declared
//! script and one table of brands; and the request answered through that link — for the export writes « Hybride » for
//! a diesel hybrid as for a petrol one, and only the related model says which.
#![cfg(all(feature = "rag3db-native", feature = "code"))]

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::demo_shop_tests::{copy_dir, play, records};
use super::*;

const SHEET: &str = "Stock VO";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession")
}

fn read(name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(fixture().join(name)).unwrap_or_else(|e| panic!("{name}: {e}"))).unwrap()
}

/// The dealer's backend: the shipped notebook with the fixture's declarations laid over it.
fn the_dealer(dir: &Path) -> Backend {
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook"), dir);
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/search_structured.mmd");
    std::fs::copy(&shared, dir.join("search_structured.mmd")).unwrap();
    copy_dir(&fixture().join("backend"), dir);
    let path = dir.join("backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    m["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
    m["graph_runs"] = json!({"nodes": ["ValueNode", "ReadDocumentNode", "NormalizeTableNode", "RhaiNode", "IngestEntitiesNode", "SelectRecordsNode", "FetchRelatedNode", "RelatedResultsNode", "IntersectResultsNode"]});
    m["scripts"] = json!({"annonces": "scripts/annonces.rhai", "cle": "scripts/cle.rhai", "salissures": "scripts/salissures.rhai"});
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap()
}

fn reading(path: &Path) -> String {
    format!("    doc[\"ReadDocumentNode(path='{}', header_row=$headers, skip_rows_starting_with=$skip)\"]\n", path.display())
}

const READING_PARAMS: &str = "%% param: headers json! -- The header row of each sheet\n%% param: skip list! -- The first cells of the footer lines\n";

fn reading_args(mut args: Value) -> Value {
    args["headers"] = json!({SHEET: 2, "salissures": 0});
    args["skip"] = json!(["TOTAL"]);
    args
}

#[test]
fn a_dirty_dealer_export_answers_a_customer_through_the_ademe_models() {
    let dir = tempfile::tempdir().unwrap();
    let backend = the_dealer(dir.path());
    let xlsx = dir.path().join("files/concession-stock-vo-sale.xlsx");
    std::fs::create_dir_all(xlsx.parent().unwrap()).unwrap();
    std::fs::copy(fixture().join("concession-stock-vo-sale.xlsx"), &xlsx).unwrap();
    let rules = read("backend/regles-normalisation.json");
    let brands = read("backend/tables/marques.json");
    let expected = read("attendu.json");

    // 1. Read and cleaned by the declared rules; the report judged against the sheet `salissures` of the same file, for
    // every kind the cleaning declares.
    let cleaning = format!(
        "%% tool: probe\n%% description: the export cleaned\n{READING_PARAMS}%% param: rules json! -- The rules\n%% result: n.report\ngraph LR\n{}    n[\"NormalizeTableNode(sheet='{SHEET}', rules=$rules)\"]\n    doc -->|document:document| n\n",
        reading(&xlsx)
    );
    let report = play(&backend, &cleaning, reading_args(json!({"rules": rules})));
    let sheet = format!(
        "%% tool: probe\n%% description: the truth read\n{READING_PARAMS}%% result: t.result\ngraph LR\n{}    t[\"RhaiNode(script_id='salissures')\"]\n    doc -->|document:value| t\n",
        reading(&xlsx)
    );
    let truth_read = play(&backend, &sheet, reading_args(json!({})));
    let truth: std::collections::BTreeMap<String, u64> = truth_read
        .as_object()
        .unwrap_or_else(|| panic!("the sheet salissures as a map: {truth_read}"))
        .iter()
        .map(|(k, v)| (k.clone(), v.as_f64().filter(|f| f.fract() == 0.0).unwrap_or_else(|| panic!("{k}: a whole count, not {v}")) as u64))
        .collect();
    assert_eq!(report["rows"], json!(expected["data_lines"]), "the data lines, the title, the empty lines and TOTAL left out: {report}");
    for key in ["price_ht", "price_ttc_text", "price_text", "km_k", "km_text", "year_mec", "month_year", "duplicate"] {
        assert_eq!(report["counts"][key].as_u64(), truth.get(key).copied(), "{key}: the cleaning's count is the sheet's: {report}");
    }
    assert_eq!(report["counts"]["ambiguous"], json!(0), "no cell read two ways: {report}");
    // The cells a factor converted: the two prices before tax (×1.2), the two mileages in thousands (×1000).
    assert_eq!(
        (report["converted"]["price_ht"].clone(), report["converted"]["km_k"].clone()),
        (json!(truth["price_ht"]), json!(truth["km_k"])),
        "every cell of a kind with a factor converted: {report}"
    );

    // 2. The ADEME versions, then the listings, ingested; their key made by one declared script and one table of brands.
    let models = "%% tool: probe\n%% description: the models ingested\n%% param: rows list! -- The models\n%% param: marques json! -- The brands\n%% result: i.report\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    k[\"RhaiNode(script_id='cle', inputs='marques,champ', marques=$marques, champ='cle')\"]\n    i[\"IngestEntitiesNode(entity='Modele')\"]\n    v -->|value:value| k\n    k -->|result:records| i\n";
    let r = play(&backend, models, json!({"rows": read("modeles.json"), "marques": brands}));
    assert_eq!(r["processed"], json!(expected["models"]), "the ADEME versions: {r}");
    let listings = format!(
        "%% tool: probe\n%% description: the listings ingested\n{READING_PARAMS}%% param: rules json! -- The rules\n%% param: marques json! -- The brands\n%% result: i.report\ngraph LR\n{}    n[\"NormalizeTableNode(sheet='{SHEET}', rules=$rules)\"]\n    a[\"RhaiNode(script_id='annonces')\"]\n    k[\"RhaiNode(script_id='cle', inputs='marques,champ', marques=$marques, champ='cle_modele')\"]\n    i[\"IngestEntitiesNode(entity='Annonce')\"]\n    doc -->|document:document| n\n    n -->|table:value| a\n    a -->|result:value| k\n    k -->|result:records| i\n",
        reading(&xlsx)
    );
    let r = play(&backend, &listings, reading_args(json!({"rules": rules, "marques": brands})));
    assert_eq!(r["processed"], json!(expected["listings"]), "the listings, the duplicate left out: {r}");
    let link = &r["links"]["annonce_de"];
    assert_eq!(
        (link["created"].clone(), link["unmatched"].clone()),
        (json!(expected["listings"]), json!(0)),
        "every listing linked to its version, its brand and case and copied year made right: {r}"
    );

    // The listings as the catalogue keeps them: a price with tax, a mileage and the brand in its ADEME form.
    let all = play(
        &backend,
        "%% tool: probe\n%% description: the listings\n%% result: select.results\ngraph LR\n    select[\"SelectRecordsNode(entity='Annonce', filter={}, limit=0)\"]\n",
        json!({}),
    );
    let (count, rows) = records(&backend, &all);
    assert_eq!(count as u64, expected["listings"].as_u64().unwrap(), "{all}");
    for row in &rows {
        assert!(row["prix_ttc"].is_number() && row["km"].is_number(), "the price and the mileage numbers: {row}");
        assert!(!["BMW", "Bmw", "VW"].contains(&row["marque"].as_str().unwrap_or_default()), "the brand in its ADEME form: {row}");
    }

    // 3. The request, through the link: the models whose energy is diesel (GAZOLE, a diesel hybrid is not), their
    // listings by annonce_de, kept where they are also among the listings under 15 000 € with tax.
    let request = "%% tool: probe\n%% description: the request\n%% param: models json! -- The models' filter\n%% param: listings json! -- The listings' filter\n%% result: i.results\ngraph LR\n    m[\"SelectRecordsNode(entity='Modele', filter=$models, limit=0)\"]\n    f[\"FetchRelatedNode(relation='annonce_de', direction='Incoming', limit=0, source_entity='Modele')\"]\n    l[\"RelatedResultsNode(signal='annonce_de')\"]\n    a[\"SelectRecordsNode(entity='Annonce', filter=$listings, limit=0)\"]\n    i[\"IntersectResultsNode\"]\n    m -->|results:results| f\n    m -->|results:parents| l\n    f -->|children:children| l\n    l -->|results:results| i\n    a -->|results:allowed| i\n";
    let found = play(
        &backend,
        request,
        json!({
            "models": {"field": {"key": "energie", "value": [{"op": "eq", "value": "GAZOLE"}]}},
            "listings": {"field": {"key": "prix_ttc", "value": [{"op": "lt", "value": 15000}]}}
        }),
    );
    let (count, hits) = records(&backend, &found);
    assert_eq!(count, hits.len(), "the request's answers all given: {found}");
    let mut refs: Vec<String> = hits.iter().map(|r| r["ref"].as_str().unwrap_or_default().to_string()).collect();
    refs.sort();
    let mut answers: Vec<String> = expected["answers"].as_array().unwrap().iter().map(|a| a["ref"].as_str().unwrap().to_string()).collect();
    answers.sort();
    assert_eq!(refs, answers, "the six true answers, and only them: {found}");
    for (trap, kind) in expected["traps"].as_object().unwrap() {
        assert!(!refs.contains(trap), "the {kind} {trap} foiled: {found}");
    }
}
