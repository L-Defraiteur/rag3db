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

/// The shell's own words follow the host's language; task and agent content stays outside L1.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn the_ide_shell_is_english_then_french_without_changing_its_routes() {
    with_language_browser(|n, base| {
        n.attendre("!!document.querySelector('[data-tab=ruche]') && !!document.querySelector('#not-human')", "the shell and its identity warning");
        assert_eq!(n.evaluer("document.querySelector('[data-tab=ruche]').textContent.trim()"), json!("Hive"));
        n.attendre("document.querySelector('#lien')?.dataset.flux === 'ouvert'", "the real stream opened");
        assert_eq!(n.evaluer("document.querySelector('#lien').textContent"), json!("Stream: open"));
        assert_eq!(n.evaluer("document.querySelector('[data-tab=memoire]').textContent.trim()"), json!("Memory"));
        assert_eq!(n.evaluer("document.querySelector('[data-tab=parametres]').textContent.trim()"), json!("Settings"));
        assert_eq!(n.evaluer("document.querySelector('[data-tab=memoire]').getAttribute('href')"), json!("/ide/memoire"));
        assert!(n.evaluer("document.querySelector('#not-human').textContent").as_str().unwrap().contains("not open in your name"));
        assert_eq!(n.evaluer("document.querySelector('#theme-fichier').getAttribute('aria-label')"), json!("Theme"));
        n.evaluer("window.__shell_same_page = 1");
        n.cliquer("[data-lang=fr]");
        n.attendre("document.querySelector('[data-tab=ruche]').textContent.trim() === 'Ruche'", "the shell in French after the click");
        assert_eq!(n.evaluer("document.querySelector('[data-tab=memoire]').textContent.trim()"), json!("Mémoire"));
        assert!(n.evaluer("document.querySelector('#not-human').textContent").as_str().unwrap().contains("pas ouverte en ton nom"));
        assert_eq!(n.evaluer("window.__shell_same_page"), json!(1));
        assert_eq!(n.evaluer("document.querySelector('#lien').textContent"), json!("flux : ouvert"));
        assert_eq!(n.evaluer("document.querySelector('#lien').dataset.flux"), json!("ouvert"));
        n.attendre("fetch('/ide/preferences').then(r => r.json()).then(v => v.result?.lang === 'fr')", "the real host kept French before the cache is cleared");
        n.evaluer("localStorage.clear()");
        n.aller(&format!("{base}/ide/"), "document.documentElement.lang === 'fr' && document.querySelector('[data-tab=ruche]')?.textContent.trim() === 'Ruche'");
    });
}

/// Names must be visible alongside flags, not only hidden accessible names.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn the_language_selector_shows_each_languages_name_beside_its_flag() {
    with_language_browser(|n, _| {
        n.attendre("!!document.querySelector('[data-language-flags]')", "the language selector");
        for (lang, name) in [("en", "English"), ("fr", "Français")] {
            assert!(n.evaluer(&format!("document.querySelector('[data-lang={lang}]').innerText")).as_str().unwrap().contains(name), "visible name beside {lang}'s flag");
        }
    });
}

/// A browser's old cache is not the next person's host preference.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : --features navigateur")]
fn a_browser_language_cache_does_not_override_a_person_without_a_host_choice() {
    with_language_browser(|n, base| {
        n.evaluer("localStorage.setItem('rag3weaver.lang', 'fr')");
        n.aller(&format!("{base}/ide/"), "!!document.querySelector('[data-language-flags]') && performance.getEntriesByType('resource').some(r => new URL(r.name).pathname === '/ide/preferences')");
        assert_eq!(n.evaluer("fetch('/ide/preferences').then(r => r.json()).then(v => v.result.lang)"), serde_json::Value::Null);
        assert_eq!(n.evaluer("document.documentElement.lang"), json!("en"), "English until this person chooses at the host, regardless of an old browser cache");
    });
}

fn with_language_browser(check: impl FnOnce(&mut crate::daemon_host::navigateur::Navigateur, &str)) {
    use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("the IDE shell's language") else { return; };
    let dir = tempfile::tempdir().unwrap();
    let host = std::sync::Arc::new(crate::daemon_host::DaemonHost::new()
        .with_user_token("the-persons-test-token".into())
        .with_racines_de_code(crate::code_tree::Roots { config: dir.path().join("config"), data: dir.path().join("data") }));
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let served = host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(served, Some("j".to_string())));
    let mut n = Navigateur::lancer(&binary);
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        n.aller(&format!("{base}/ide/entrer?jeton=j"), "!!document.querySelector('[data-language-flags]')");
        // Observe persistence on the real host, without substituting a preference response.
        check(&mut n, &base);
    }));
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
    if let Err(panic) = result { std::panic::resume_unwind(panic); }
}
