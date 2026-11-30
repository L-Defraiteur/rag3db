//! The witness of the lot `theme-ruche` (29 November 2026, S1 of the hive's groundwork): the mock-up's look as a
//! declared theme, `templates/themes/ruche.json`, the IDE's default — its tokens set as variables, its three fonts —
//! while the light mode and the other themes stay choosable.

use serde_json::json;

/// **The IDE opens in the hive's theme**: nothing chosen, the page takes `ruche` — the mock-up's ground, its text font,
/// its border token —; the light mode is still a click away and is kept; another file theme carries its own tokens,
/// derived from its principal colour.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_ide_opens_in_the_hives_theme_and_the_others_stay_choosable() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_ide_opens_in_the_hives_theme_and_the_others_stay_choosable") else {
        return;
    };
    let (address, thread) = super::tests::hote_garde("j");
    let root = format!("http://{address}");
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{root}/ide/entrer?jeton=j"), "document.querySelector('#root #vue') && document.querySelector('#entete #theme')");
    n.attendre("document.documentElement.dataset.theme === 'ruche' && document.documentElement.classList.contains('theme-ide')", "the hive's theme, by default");
    let look = n.evaluer(
        "[getComputedStyle(document.body).backgroundColor, getComputedStyle(document.body).fontFamily.includes('IBM Plex Sans'), getComputedStyle(document.documentElement).getPropertyValue('--theme-bordure').trim(), getComputedStyle(document.documentElement).getPropertyValue('--radius').trim()]",
    );
    assert_eq!(look, json!(["rgb(17, 15, 27)", true, "#34314d", "14px"]), "the mock-up's ground, text font, border and radius");

    n.evaluer("document.querySelector('#theme').click()");
    n.attendre("!document.documentElement.classList.contains('dark')", "the light mode, a click away");
    assert_eq!(n.evaluer("localStorage.getItem('ide-theme')"), json!("light"), "the choice is kept");
    n.aller(&format!("{root}/ide/"), "document.querySelector('#root #vue')");
    assert_eq!(n.evaluer("[document.documentElement.classList.contains('dark'), document.documentElement.classList.contains('theme-ide')]"), json!([false, false]), "the light mode holds at reload, without the hive's tokens");

    n.evaluer("(() => { const s = document.querySelector('#theme-fichier'); s.value = 'foret'; s.dispatchEvent(new Event('change', { bubbles: true })); return true; })()");
    n.attendre("document.documentElement.dataset.theme === 'foret'", "another file theme, chosen");
    // Since 30 November 2026, every theme derives its IDE tokens from « ruche » by the same deviations: forêt carries
    // its own, from its principal colour, not « ruche »'s.
    let derived = crate::theme_derivation::derive_tokens(serde_json::from_slice::<serde_json::Value>(crate::builtin_templates::get("themes/foret.json").unwrap()).unwrap()["principale"].as_str().unwrap()).unwrap();
    n.attendre("document.documentElement.classList.contains('theme-ide')", "forêt's derived tokens set");
    assert_eq!(n.evaluer("getComputedStyle(document.documentElement).getPropertyValue('--theme-ide-fond').trim()"), derived["fond"], "forêt's own ground, derived");
    assert!(n.erreurs.is_empty(), "errors in the console: {:#?}", n.erreurs);
    drop(n);
    let (status, _) = super::tests::demander("POST", &format!("{root}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
