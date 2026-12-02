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
    m["graph_runs"] = json!({"nodes": ["ValueNode", "RhaiNode", "RenderPdfNode"]});
    m["scripts"] = json!({"frigo": "scripts/frigo.rhai", "livre": "scripts/livre.rhai"});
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
    let matching = "%% tool: probe\n%% description: the recipes that work\n%% param: recettes list! -- The recipes\n%% param: frigo json! -- The fridge\n%% param: placard json! -- The cupboard\n%% param: synonymes json! -- The synonyms' table\n%% result: m.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$recettes)\"]\n    m[\"RhaiNode(script_id='frigo', inputs='frigo,placard,synonymes', frigo=$frigo, placard=$placard, synonymes=$synonymes)\"]\n    v -->|value:value| m\n";
    let ranked = play(
        &kitchen,
        matching,
        json!({
            "recettes": read(&fixture().join("recettes.json")),
            "frigo": read(&fixture().join("frigo.json")),
            "placard": read(&fixture().join("backend/tables/placard.json")),
            "synonymes": synonyms,
        }),
    );
    let seen: Vec<Value> = ranked
        .as_array()
        .unwrap_or_else(|| panic!("the ranking: {ranked}"))
        .iter()
        .map(|r| json!({"title": r["title"], "used": r["used"], "missing": r["missing"]}))
        .collect();
    // The same answers as the fridges' rules of the demos (demo-data/scripts/recipes_fridges.py, `rank`), written apart.
    assert_eq!(json!(seen), expected["ranking"], "the recipes in their order, each with what it uses and what it misses");
}

/// **The recipes that work become a little Halloween book** (the demo's end): the first three of the ranking, rendered by
/// `RenderPdfNode` with the shipped book template and a declared theme (pumpkin on night). Judged with no model: the
/// **content** by the text the layout set on each page (`pages_text`) — the book's title on its cover, then each recipe on
/// a page of its own, in the ranking's order, with what it lacks and its ingredients; the **file** by the text read back
/// from its bytes (`pdf::text_of`): the book's title and the three recipes' titles are there.
#[cfg(feature = "pdf")]
#[test]
fn the_recipes_that_work_become_a_halloween_book() {
    let dir = tempfile::tempdir().unwrap();
    let kitchen = the_kitchen(dir.path());
    let expected = read(&fixture().join("attendu.json"));
    let synonyms = read(&Path::new(env!("CARGO_MANIFEST_DIR")).join("demo-data/ingredient-synonyms.json"));
    let title = expected["book"]["title"].as_str().unwrap().to_string();
    let book = "%% tool: probe\n%% description: the Halloween book\n%% param: recettes list! -- The recipes\n%% param: frigo json! -- The fridge\n%% param: placard json! -- The cupboard\n%% param: synonymes json! -- The synonyms' table\n%% param: titre string! -- The book's title\n%% param: sous_titre string! -- Its subtitle\n%% param: theme json! -- Its colours\n%% result: p.pdf\ngraph LR\n    v[\"ValueNode(type='Any', value=$recettes)\"]\n    m[\"RhaiNode(script_id='frigo', inputs='frigo,placard,synonymes', frigo=$frigo, placard=$placard, synonymes=$synonymes)\"]\n    l[\"RhaiNode(script_id='livre', inputs='titre,sous_titre,theme,count', titre=$titre, sous_titre=$sous_titre, theme=$theme, count=3)\"]\n    p[\"RenderPdfNode(template='builtin:pdf/book.typ', output='livre-halloween.pdf', with_text=true)\"]\n    v -->|value:value| m\n    m -->|result:value| l\n    l -->|result:data| p\n";
    let rendered = play(
        &kitchen,
        book,
        json!({
            "recettes": read(&fixture().join("recettes.json")),
            "frigo": read(&fixture().join("frigo.json")),
            "placard": read(&fixture().join("backend/tables/placard.json")),
            "synonymes": synonyms,
            "titre": title,
            "sous_titre": "Trois recettes avec ce qu'il y a dans le frigo",
            "theme": {"paper": "#1b1b1b", "ink": "#f5f0e6", "heading": "#ff7518", "accent": "#ff7518"},
        }),
    );
    let first: Vec<&Value> = expected["ranking"].as_array().unwrap().iter().take(3).collect();
    let squeeze = |s: &str| s.split_whitespace().collect::<String>();

    // The content, as the layout set it: the cover, then each recipe on a later page than the one before.
    let pages: Vec<String> = rendered["pages_text"].as_array().unwrap_or_else(|| panic!("pages_text: {rendered}")).iter().map(|p| p.as_str().unwrap_or_default().to_string()).collect();
    assert!(pages[0].contains(&title), "the cover says the book's title: {:?}", pages[0]);
    let mut last = 0;
    for r in &first {
        let name = r["title"].as_str().unwrap();
        let at = pages.iter().enumerate().skip(1).position(|(_, p)| p.contains(name) && p.contains("Ingrédients")).map(|i| i + 1).unwrap_or_else(|| panic!("a chapter of {name}: {pages:?}"));
        assert!(at > last, "{name} after the recipe before it, in the ranking's order: {pages:?}");
        last = at;
        let page = &pages[at];
        let lacks = r["missing"].as_array().unwrap();
        if lacks.is_empty() {
            assert!(page.contains("Il ne manque rien"), "{name} lacks nothing: {page}");
        }
        for m in lacks {
            assert!(page.contains(m.as_str().unwrap()), "{name} says what it lacks, {m}: {page}");
        }
    }
    let leftover = expected["ranking"][3]["title"].as_str().unwrap();
    assert!(!pages.iter().any(|p| p.contains(leftover)), "only three recipes: {leftover} is not in the book");

    // The file: its bytes read back, the book's title and the three recipes' titles are there.
    let bytes = std::fs::read(dir.path().join("files/livre-halloween.pdf")).unwrap_or_else(|e| panic!("the book written under files/: {e} ({rendered})"));
    assert!(bytes.starts_with(b"%PDF"), "a PDF");
    let read_back = crate::pdf::text_of(&bytes).iter().map(|p| squeeze(p)).collect::<Vec<_>>().join("");
    for name in std::iter::once(title.as_str()).chain(first.iter().map(|r| r["title"].as_str().unwrap())) {
        assert!(read_back.contains(&squeeze(name)), "« {name} » read back from the PDF's bytes");
    }
}
