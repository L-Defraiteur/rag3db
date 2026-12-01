//! The witnesses of the lot `theme-derivation` (30 November 2026, Lucie: the other themes derive from « ruche » by the
//! same deviations): a theme that gives only its principal colour gets every token of the IDE; « ruche » gives itself
//! back to the pixel; the host's rule is the script's, one truth in two languages.
use super::*;
use serde_json::{json, Value};

fn theme(name: &str) -> Value {
    serde_json::from_slice(crate::builtin_templates::get(&format!("themes/{name}.json")).unwrap()).unwrap()
}

/// **« ruche » gives itself back**: its block removed, derived from its principal colour, it is the same to the pixel.
#[test]
fn ruche_gives_itself_back_to_the_pixel() {
    let mut ruche = theme("ruche");
    let mut expected = ruche["ide"].clone();
    expected.as_object_mut().unwrap().remove("_");
    // Its tokens derived from its principal colour by the table, before what a theme declares itself wins (ruche's
    // `couleurs` are its terminal's, not its IDE's).
    let got = serde_json::Value::Object(derive_tokens(ruche["principale"].as_str().unwrap()).unwrap());
    assert_eq!(got, expected);
}

/// **A theme with only its principal colour gets every token**, each colour a #rrggbb; the non-colour tokens (radius,
/// fonts) come as « ruche » has them; and the host's values are the script's (`scripts/themes_derivation.py`).
#[test]
fn a_theme_with_only_its_principal_colour_gets_every_token() {
    let foret = derive_theme(theme("foret"));
    let ruche = theme("ruche");
    for (k, v) in ruche["ide"].as_object().unwrap().iter().filter(|(k, _)| *k != "_") {
        let got = &foret["ide"][k];
        match v.as_str() {
            Some(c) if c.starts_with('#') => assert!(got.as_str().is_some_and(|g| g.len() == 7 && g.starts_with('#')), "{k}: {got}"),
            _ => assert_eq!(got, v, "{k} copied"),
        }
    }
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let out = std::process::Command::new("python3")
        .args(["-c", "import sys, json; sys.path.insert(0, 'scripts'); import themes_derivation as d; t = json.load(open('templates/theme-derivation.json')); print(json.dumps(d.deriver(json.load(open('templates/themes/foret.json'))['principale'], t)))"])
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
    let script: Value = serde_json::from_slice(&out.stdout).unwrap();
    let host = serde_json::Value::Object(derive_tokens(theme("foret")["principale"].as_str().unwrap()).unwrap());
    assert_eq!(host, script, "the host's derivation is the script's");
}

/// **A theme that declares its own block keeps it**: the derivation fills only what is missing.
#[test]
fn a_theme_that_declares_its_block_keeps_it() {
    let mut t = theme("foret");
    t["ide"] = json!({ "fond": "#000000" });
    assert_eq!(derive_theme(t)["ide"], json!({ "fond": "#000000" }));
}

/// **A theme's own ground and text win over the derived ones** (1 December 2026, the browser witnesses of forêt): the
/// derivation fills what a theme does not say; forêt declares its ground and its text (`couleurs`), and keeps them.
#[test]
fn a_themes_own_ground_and_text_win_over_the_derived_ones() {
    let foret = theme("foret");
    let derived = derive_theme(foret.clone());
    assert_eq!(derived["ide"]["fond"], foret["couleurs"]["fond"], "forêt's own ground");
    assert_eq!(derived["ide"]["texte"], foret["couleurs"]["texte"], "forêt's own text");
}
