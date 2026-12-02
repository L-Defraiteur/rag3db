//! **A third data demo, end to end: « voilà ce que j'ai chez moi » → the recipes that work** (2 December 2026). A
//! fridge's list, written as a person writes it, is matched against recipes by the declared synonyms' table of the
//! demos (`demo-data/ingredient-synonyms.json`) and the fridges' rules: the missing ingredients counted, the cupboard
//! never missing, the recipes ranked by what they miss. Every step a declared graph played by `run_graph`, with no
//! model; the recipes are invented (`tests/fixtures/demo-recettes`), those of Wikilivres being under CC BY-SA. The
//! traps: « pommes » in the fridge covers no « pommes de terre » (the longest expression is read first); « crème
//! épaisse » covers « crème fraîche » and « lardons fumés » covers « lardons » (one entry of the table); the potiron is
//! no citrouille.
#![cfg(all(feature = "rag3db-native", feature = "code"))]

use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use super::demo_shop_tests::{copy_dir, play};
use super::*;

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-recettes")
}

fn read(path: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))).unwrap()
}

/// The recipes' backend: the shipped notebook with the fixture's declarations laid over it.
fn the_kitchen(dir: &Path) -> Backend {
    copy_dir(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook"), dir);
    let shared = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/search_structured.mmd");
    std::fs::copy(&shared, dir.join("search_structured.mmd")).unwrap();
    copy_dir(&fixture().join("backend"), dir);
    let path = dir.join("backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
    m["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
    m["graph_runs"] = json!({"nodes": ["ValueNode", "RhaiNode"]});
    m["scripts"] = json!({"frigo": "scripts/frigo.rhai"});
    std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap()
}

#[test]
fn a_fridges_list_finds_the_recipes_that_work_ranked_by_what_they_miss() {
    let dir = tempfile::tempdir().unwrap();
    let kitchen = the_kitchen(dir.path());
    let expected = read(&fixture().join("attendu.json"));
    let synonyms = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("demo-data/ingredient-synonyms.json"));

    // The match, by a declared script and its tables: the recipes ranked, each with what it misses and what it uses.
    let matching = "%% tool: probe\n%% description: the recipes that work\n%% param: recettes list! -- The recipes\n%% param: frigo json! -- The fridge\n%% param: placard json! -- The cupboard\n%% param: vocabulaire json! -- The vocabulary\n%% param: synonymes json! -- The synonyms' table\n%% result: m.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$recettes)\"]\n    m[\"RhaiNode(script_id='frigo', inputs='frigo,placard,vocabulaire,synonymes', frigo=$frigo, placard=$placard, vocabulaire=$vocabulaire, synonymes=$synonymes)\"]\n    v -->|value:value| m\n";
    let ranked = play(
        &kitchen,
        matching,
        json!({
            "recettes": read(&fixture().join("recettes.json")),
            "frigo": read(&fixture().join("frigo.json")),
            "placard": read(&fixture().join("backend/tables/placard.json")),
            "vocabulaire": read(&fixture().join("backend/tables/vocabulaire.json")),
            "synonymes": synonyms,
        }),
    );
    let seen: Vec<Value> = ranked
        .as_array()
        .unwrap_or_else(|| panic!("the ranking: {ranked}"))
        .iter()
        .map(|r| json!({"title": r["title"], "missing": r["missing"], "used": r["used"]}))
        .collect();
    assert_eq!(json!(seen), expected["ranking"], "the recipes in their order, each with what it misses and what it uses");
}
