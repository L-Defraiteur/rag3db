//! The witnesses of `ProfileColumnsNode`: a real graph reads the catalogue made in the test and profiles it; the
//! counts of a column with repeated values.

use serde_json::{json, Value};

use super::tests::run;
use crate::documents::fixture;

fn column<'a>(profile: &'a Value, name: &str) -> &'a Value {
    profile["columns"].as_array().and_then(|c| c.iter().find(|c| c["name"] == name)).unwrap_or_else(|| panic!("no column {name}: {profile}"))
}

/// **A graph reads a spreadsheet and profiles its columns** over all their rows.
#[test]
fn a_graph_reads_a_spreadsheet_and_profiles_its_columns_over_all_their_rows() {
    let d = tempfile::tempdir().unwrap();
    let path = d.path().join("catalogue.xlsx");
    fixture::catalogue(&path);
    let graph = format!(
        "    doc[\"ReadDocumentNode(path='{}')\"]\n    prof[\"ProfileColumnsNode(sheet='Véhicules')\"]\n    doc -->|document:document| prof\n",
        path.display()
    );
    let p = run(&graph, "prof.profile", Some(d.path())).expect("the graph runs");
    assert_eq!((p["sheet"].clone(), p["rows"].clone()), (json!("Véhicules"), json!(3)));
    let names: Vec<&Value> = p["columns"].as_array().unwrap().iter().map(|c| &c["name"]).collect();
    assert_eq!(names, [&json!("Modèle"), &json!("Prix"), &json!("Photo"), &json!("Quantité")], "in the header's order");
    let model = column(&p, "Modèle");
    assert_eq!((model["filled"].clone(), model["distinct"].clone(), model["unique_share"].clone()), (json!(3), json!(3), json!(1.0)));
    assert_eq!(model["examples"], json!(["Clio", "Zoé", "Gamme électrique"]));
    let price = column(&p, "Prix");
    assert_eq!((price["filled"].clone(), price["empty"].clone()), (json!(2), json!(1)));
    assert_eq!(price["kinds"], json!({ "text": 2 }));
    assert_eq!(price["numbers"]["text"], json!(2), "two texts read as a number: {price}");
    assert_eq!(price["numbers"]["shapes"], json!([{ "shape": "99 999,99", "count": 1 }, { "shape": "9 999", "count": 1 }]));
    let photo = column(&p, "Photo");
    assert_eq!((photo["filled"].clone(), photo["links"].clone()), (json!(1), json!(1)), "the photo's link is counted");
    let quantity = column(&p, "Quantité");
    assert_eq!((quantity["kinds"].clone(), quantity["numbers"]["native"].clone()), (json!({ "number": 2 }), json!(2)));
}

/// **Repeated values are counted**, the most frequent first; the share of unique values is distinct over filled;
/// the symbols around a number written as text are told apart from its shape.
#[test]
fn repeated_values_are_counted_most_frequent_first_and_a_numbers_symbols_are_told_apart() {
    let table = json!({
        "header": ["Énergie", "Prix"],
        "rows": [
            { "Énergie": "Essence", "Prix": "12 500 €" },
            { "Énergie": "Diesel", "Prix": "9.990 € TTC" },
            { "Énergie": "Essence", "Prix": "env. 15000" },
            { "Prix": "sur demande" }
        ],
        "links": [{}, {}, {}, {}]
    });
    let p = super::profile::profile_table(&table, "t", 5, 20);
    let energy = column(&p, "Énergie");
    assert_eq!(energy["values"], json!([{ "value": "Essence", "count": 2 }, { "value": "Diesel", "count": 1 }]));
    assert_eq!((energy["distinct"].clone(), energy["filled"].clone(), energy["empty"].clone()), (json!(2), json!(3), json!(1)));
    assert!((energy["unique_share"].as_f64().unwrap() - 2.0 / 3.0).abs() < 1e-9);
    let price = column(&p, "Prix");
    assert_eq!(price["numbers"]["text"], json!(3), "« sur demande » does not read as a number: {price}");
    assert_eq!(price["numbers"]["affixes"], json!([{ "affix": "€", "count": 1 }, { "affix": "€ TTC", "count": 1 }, { "affix": "env.", "count": 1 }]));
    assert_eq!(price["numbers"]["shapes"], json!([{ "shape": "99 999", "count": 1 }, { "shape": "9.999", "count": 1 }, { "shape": "99999", "count": 1 }]));
}

/// **A heterogeneous column is said mixed, never forced** (Lucie, 1 December 2026: a column impossible to normalize
/// stays text, whole). Each column says the shares of its kinds over all its rows — numbers, texts, empty — and its
/// type: the kind that covers at least the declared share of its filled values (90 % by `dataflow/profile_rules.json`),
/// else `mixed`. A price column of numbers, « sur demande » and blanks is mixed; a column of numbers is a number.
#[test]
fn a_heterogeneous_column_is_said_mixed_never_forced() {
    let mut rows = Vec::new();
    for i in 0..6 {
        rows.push(json!({"Prix": 9900 + i, "Portes": 5}));
    }
    for t in ["sur demande", "nous consulter", "à débattre"] {
        rows.push(json!({"Prix": t, "Portes": 3}));
    }
    rows.push(json!({"Prix": "", "Portes": 5}));
    let profile = super::profile::profile_table(&json!({"header": ["Prix", "Portes"], "rows": rows, "links": []}), "Annonces", 3, 5);
    let price = column(&profile, "Prix");
    assert_eq!(price["type"], json!("mixed"), "{price}");
    assert_eq!(price["shares"], json!({"number": 0.6, "text": 0.3, "empty": 0.1}), "{price}");
    let doors = column(&profile, "Portes");
    assert_eq!((doors["type"].clone(), doors["shares"]["number"].clone()), (json!("number"), json!(1.0)), "{doors}");
}
