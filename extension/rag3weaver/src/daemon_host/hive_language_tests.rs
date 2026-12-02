//! The witness of the IDE's languages (2 December 2026, Lucie: the whole IDE in English by default, French by a flag):
//! the header's flags switch the page's language without reloading it, and the choice holds after a reload.

use serde_json::json;

use crate::daemon_host::atelier_fichiers::tests::atelier;

/// **The flags switch the language, without reloading, and it holds**: the IDE opens in English (the browser's
/// language); a click on 🇫🇷 sets `<html lang="fr">` and marks the flag pressed, in the same page (a mark set before
/// the click is still there); after a reload, French holds.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_flags_switch_the_ides_language_without_reloading_and_it_holds() {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the_flags_switch_the_ides_language_without_reloading_and_it_holds") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier(dir.path());
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));

    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("!!document.querySelector('[data-language-flags] [data-lang=\"fr\"]')", "the language flags in the header");
    assert_eq!(n.evaluer("document.documentElement.lang"), json!("en"), "English by default");
    assert_eq!(n.evaluer("document.querySelector('[data-lang=\"en\"]').getAttribute('aria-pressed')"), json!("true"));

    n.evaluer("window.__same_page = 1");
    n.cliquer("[data-language-flags] [data-lang=\"fr\"]");
    n.attendre("document.documentElement.lang === 'fr'", "the page in French");
    assert_eq!(n.evaluer("document.querySelector('[data-lang=\"fr\"]').getAttribute('aria-pressed')"), json!("true"));
    assert_eq!(n.evaluer("window.__same_page ?? null"), json!(1), "switched without reloading the page");

    n.aller(&format!("{base}/ide/"), "!!document.querySelector('[data-language-flags]')");
    n.attendre("document.documentElement.lang === 'fr'", "French holds after a reload");
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}
