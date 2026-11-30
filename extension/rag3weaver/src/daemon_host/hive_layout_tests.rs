//! The witnesses of the lot S0 « composants et layout » (29 November 2026): the hive's home on the mock-up's grid —
//! full width, the left zone fixed, the board flexible, the right zone fixed — at the widths Lucie's screens have; the
//! projects of the left zone, declared in a table, filtering the board; the shared components on their reference
//! page; the logo served by the host.

use serde_json::{json, Value};

use crate::daemon_host::atelier_fichiers::tests::{atelier, attendre_l_index as wait_for_the_index, petit_depot as small_repository};
use crate::daemon_host::navigateur::Navigateur;

/// Where a witness keeps its screenshots: `RAG3WEAVER_CAPTURES`, else the temporary folder.
fn capture(n: &mut Navigateur, name: &str) {
    use base64::Engine;
    let r = n.commande("Page.captureScreenshot", json!({ "format": "png" }));
    let png = base64::engine::general_purpose::STANDARD.decode(r["data"].as_str().unwrap_or_default()).expect("the PNG in base64");
    let dir = std::env::var_os("RAG3WEAVER_CAPTURES").map(std::path::PathBuf::from).unwrap_or_else(std::env::temp_dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    std::fs::write(&path, png).unwrap();
    eprintln!("[captures] {}", path.display());
}

fn width(n: &mut Navigateur, w: u32) {
    n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": w, "height": 1100, "deviceScaleFactor": 1, "mobile": false }));
}

/// A host on the workshop with a small repository holding `tickets` open tickets, served over HTTP: (its root, its
/// thread, the repository, the workshop kept alive).
fn hive(dir: &std::path::Path, tickets: usize) -> (String, std::thread::JoinHandle<()>, std::path::PathBuf, crate::daemon_host::atelier_fichiers::tests::Atelier) {
    let workshop = atelier(dir);
    let repository = small_repository(&dir.join("B"));
    std::fs::create_dir_all(repository.join("docs/tickets")).unwrap();
    for i in 0..tickets {
        std::fs::write(
            repository.join(format!("docs/tickets/2026-11-29-ticket-{i:02}.md")),
            format!("# Le ticket numéro {i}, au titre assez long pour tenir sur deux lignes d'une carte\n\n- **État** : ouvert\n- **Gravité** : basse\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : oui\n- **Famille** : produit\n"),
        )
        .unwrap();
    }
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));
    (base, thread, repository, workshop)
}

fn stop(base: &str, thread: std::thread::JoinHandle<()>) {
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// **The home on the mock-up's grid** (Lucie, 29 November 2026, on a 2560 px screen: « layout tout buggé »): at 1280,
/// 1920 and 2560 px, the page takes the whole width; no element of the left zone crosses the board; the four columns
/// are whole at 1920 and 2560; the board takes at least half the width at 2560. A screenshot at each width.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_home_holds_the_mock_ups_grid_at_every_width() {
    use crate::daemon_host::navigateur::navigateur_ou_saut;
    let Some(binary) = navigateur_ou_saut("the_home_holds_the_mock_ups_grid_at_every_width") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let (base, thread, _repository, _workshop) = hive(dir.path(), 30);
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    for w in [1280u32, 1920, 2560] {
        width(&mut n, w);
        n.aller(&format!("{base}/ide/"), "document.querySelectorAll('#board [data-column] [data-card]').length > 0");
        let m: Value = n.evaluer(
            "(() => {
                const r = (e) => e.getBoundingClientRect();
                const board = r(document.querySelector('[data-zone=\"centre\"]'));
                const frame = r(document.querySelector('[data-board-frame]'));
                const crossing = [...document.querySelectorAll('[data-zone=\"left\"] *')].map(r)
                    .filter(e => e.width > 0 && e.height > 0 && e.right > board.left + 0.5 && e.left < board.right - 0.5 && e.bottom > board.top && e.top < board.bottom).length;
                const whole = [...document.querySelectorAll('#board [data-column]')].map(r).filter(c => c.left >= frame.left - 1 && c.right <= frame.right + 1).length;
                return { inner: innerWidth, page: document.querySelector('#vue').getBoundingClientRect().width, board: board.width, crossing, whole, scroll: document.documentElement.scrollWidth };
            })()",
        );
        // No corner mark spills over its card, where a scrolling column would cut it (Lucie, 30 Nov.: the specimen's
        // dot, set over the corner, went under the column's edge): each mark lies inside its card's rectangle.
        let spilling = n.evaluer(
            "[...document.querySelectorAll('#board [data-pastille]')].filter(p => { const r = p.getBoundingClientRect(); const k = p.closest('[data-component=\"Card\"], [data-component=\"Specimen\"]')?.getBoundingClientRect(); return !k || r.left < k.left - 0.5 || r.right > k.right + 0.5 || r.top < k.top - 0.5 || r.bottom > k.bottom + 0.5; }).length",
        );
        assert_eq!(spilling, json!(0), "{w} px: a corner mark spills over its card");
        // In both densities: no card is lower than its content (30 Nov.: crushed cards in a full column, their lines cut),
        // and a column fuller than its place scrolls instead.
        for density in ["compact", "normal"] {
            n.cliquer(&format!("#board [data-density-choice=\"{density}\"]"));
            n.attendre(&format!("document.querySelector('#board').dataset.density === '{density}'"), "the density");
            let crushed = n.evaluer("[...document.querySelectorAll('#board [data-component=\"Card\"]')].filter(k => k.scrollHeight > k.clientHeight + 1).length");
            assert_eq!(crushed, json!(0), "{w} px, {density}: a card lower than its content");
            let full = n.evaluer("(() => { const c = document.querySelector('#board [data-column=\"todo\"] [data-column-cards]'); return c.scrollHeight > c.clientHeight + 1 ? getComputedStyle(c).overflowY : 'pas pleine'; })()");
            assert!(full == json!("auto") || full == json!("pas pleine"), "{w} px, {density}: a full column scrolls: {full}");
        }
        // A card with no field of the normal density does not move between the two views (Lucie, 30 Nov.): same height,
        // same place of its corner mark and of its title, to the pixel.
        let place = |n: &mut Navigateur| {
            n.evaluer(
                "(() => { const k = document.querySelector('#board [data-column=\"doing\"] [data-card-specimen]'); const r = (e) => { const b = e.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.top), Math.round(b.width), Math.round(b.height)]; }; return { card: r(k), mark: r(k.querySelector('[data-pastille]')), title: r(k.querySelector('.font-semibold')) }; })()",
            )
        };
        n.cliquer("#board [data-density-choice=\"compact\"]");
        n.attendre("document.querySelector('#board').dataset.density === 'compact'", "the compact density");
        let compact = place(&mut n);
        n.cliquer("#board [data-density-choice=\"normal\"]");
        n.attendre("document.querySelector('#board').dataset.density === 'normal'", "the normal density");
        assert_eq!(place(&mut n), compact, "{w} px: a card with nothing more to show moves between the densities");
        n.cliquer("#board [data-density-choice=\"compact\"]");
        capture(&mut n, &format!("accueil-{w}.png"));
        let inner = m["inner"].as_f64().unwrap();
        assert!(m["page"].as_f64().unwrap() >= inner - 40.0, "{w} px: the page takes the whole width: {m}");
        assert_eq!(m["crossing"], json!(0), "{w} px: no element of the left zone crosses the board: {m}");
        assert!(m["scroll"].as_f64().unwrap() <= inner + 1.0, "{w} px: the page does not scroll sideways: {m}");
        if w >= 1920 {
            assert_eq!(m["whole"], json!(4), "{w} px: the four columns are whole: {m}");
        }
        if w == 2560 {
            assert!(m["board"].as_f64().unwrap() >= inner / 2.0, "2560 px: the board takes at least half the width: {m}");
        }
    }
    drop(n);
    stop(&base, thread);
}

/// **The left zone is the mock-up's**: the shell's logo (served by the host) beside « rag3weaver »; « Vue globale »,
/// then « Projets » — a repository in no project of the table is a project of its own, its repository under it with its
/// index state —; clicking the repository filters the board, « Vue globale » shows everything again; « + Nouveau
/// projet, ou ajouter un dépôt » opens « Ouvrir un dossier »; the repository's search lives in its panel.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_left_zone_lists_the_projects_and_filters_the_board() {
    use crate::daemon_host::navigateur::navigateur_ou_saut;
    let Some(binary) = navigateur_ou_saut("the_left_zone_lists_the_projects_and_filters_the_board") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let (base, thread, repository, _workshop) = hive(dir.path(), 3);
    let name = repository.file_name().unwrap().to_string_lossy().to_string();
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    n.attendre("document.querySelectorAll('#board [data-card]').length > 0 && !!document.querySelector('[data-zone=\"left\"] [data-project]')", "the projects and the board");
    n.attendre("(() => { const i = document.querySelector('[data-app-shell] img[data-logo]'); return !!i && i.complete && i.naturalWidth > 0; })()", "the logo, loaded");
    let shell = n.evaluer("document.querySelector('[data-app-shell]').innerText");
    assert!(shell.as_str().unwrap_or_default().contains("rag3weaver"), "{shell}");
    let left = n.evaluer("document.querySelector('[data-zone=\"left\"]').innerText");
    let left = left.as_str().unwrap_or_default().to_string();
    assert!(left.contains("Vue globale") && left.to_lowercase().contains("projets") && left.contains(&name), "{left}");
    // Only the code repositories are projects: neither the host's workshop (its plumbing) nor the memory.
    assert_eq!(n.evaluer("document.querySelectorAll('[data-zone=\"left\"] [data-project]').length"), json!(1), "{left}");
    let repo = n.evaluer(&format!("document.querySelector('[data-zone=\"left\"] [data-project=\"{name}\"] [data-repo]')?.innerText ?? ''"));
    assert!(repo.as_str().unwrap_or_default().contains("index"), "the repository under its project, with its index state: {repo}");

    n.cliquer(&format!("[data-zone=\"left\"] [data-project=\"{name}\"] [data-repo]"));
    n.attendre(&format!("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('{name}')"), "the board, filtered on the repository");
    n.attendre("!!document.querySelector('[data-repo-panel] #chercher, [data-repo-panel] input[type=search], [data-repo-panel] form')", "the repository's panel, with its search");
    n.cliquer("[data-zone=\"left\"] [data-scope-all]");
    n.attendre("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Vue globale')", "everything again");

    // A project is first a board (Lucie, 29 November 2026): « Nouveau projet » opens an empty board's dialog; a folder is
    // opened from a project's « + ajouter un dépôt », « Parcourir un dossier ».
    n.cliquer("[data-zone=\"left\"] [data-new-project]");
    n.attendre("!!document.querySelector('[data-new-project-dialog]')", "« Nouveau projet », its dialog");
    n.evaluer("document.querySelector('[data-new-project-dialog] [role=dialog]').parentElement.querySelector('button[aria-label=Fermer]').click()");
    n.cliquer(&format!("[data-zone=\"left\"] [data-add-repo=\"{name}\"]"));
    n.cliquer("[data-add-repo-dialog] [data-browse]");
    n.attendre("!!document.querySelector('#ouvrir input[name=chemin]')", "« Ouvrir un dossier », from « + ajouter un dépôt »");
    drop(n);
    stop(&base, thread);
}

/// **The shared components, on their reference page**: `/ide/composants` shows each one, in its variants, at 1280 and
/// 2560 px, without sideways scrolling.
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
fn the_components_page_shows_every_shared_component() {
    use crate::daemon_host::navigateur::navigateur_ou_saut;
    let Some(binary) = navigateur_ou_saut("the_components_page_shows_every_shared_component") else {
        return;
    };
    let (address, thread) = super::tests::hote_garde("j");
    let base = format!("http://{address}");
    let mut n = Navigateur::lancer(&binary);
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    for w in [1280u32, 2560] {
        width(&mut n, w);
        n.aller(&format!("{base}/ide/composants"), "document.querySelectorAll('[data-component]').length > 0");
        let shown = n.evaluer("[...new Set([...document.querySelectorAll('[data-component]')].map(e => e.dataset.component))].sort().join(',')");
        for c in ["AppShell", "Badge", "Board", "BoardColumn", "Card", "EmptyState", "FilterChips", "PageGrid", "Panel", "SectionHeader", "Soon", "Specimen", "StepStrip", "ThreadMessage"] {
            assert!(shown.as_str().unwrap_or_default().split(',').any(|s| s == c), "{w} px: « {c} » on the page: {shown}");
        }
        let badges = n.evaluer("[...document.querySelectorAll('[data-component=\"Badge\"][data-state]')].map(e => e.dataset.state).sort().join(',')");
        for s in ["attend", "en-cours", "pret", "propose"] {
            assert!(badges.as_str().unwrap_or_default().contains(s), "{w} px: the badge « {s} »: {badges}");
        }
        assert!(n.evaluer("document.documentElement.scrollWidth <= innerWidth + 1").as_bool().unwrap(), "{w} px: no sideways scroll");
        capture(&mut n, &format!("composants-{w}.png"));
    }
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// **The logo and the favicon are the host's**: `/ide/logo.webp` and `/ide/favicon.png` are served from the embedded
/// bundle, a few kilobytes each; the page names its icon.
#[test]
fn the_logo_and_the_favicon_are_served_by_the_host() {
    let (address, thread) = super::tests::hote_garde("j");
    let base = format!("http://{address}");
    let get = |path: &str| -> (u16, Vec<u8>) {
        let mut r = crate::daemon::agent_de_temoin().get(format!("{base}{path}")).header("Cookie", "rag3weaver_ide=j").config().http_status_as_error(false).build().call().unwrap();
        (r.status().as_u16(), r.body_mut().read_to_vec().unwrap())
    };
    let (status, webp) = get("/ide/logo.webp");
    assert!(status == 200 && webp.starts_with(b"RIFF") && &webp[8..12] == b"WEBP" && webp.len() < 16_000, "the logo: {status}, {} bytes", webp.len());
    let (status, png) = get("/ide/favicon.png");
    assert!(status == 200 && png.starts_with(b"\x89PNG") && png.len() < 16_000, "the favicon: {status}, {} bytes", png.len());
    let index = String::from_utf8_lossy(crate::builtin_templates::get("ide/app/index.html").unwrap()).to_string();
    assert!(index.contains(r#"rel="icon""#) && index.contains("/ide/favicon.png"), "{index}");
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// **No colour written in a shared component**: they take the theme's tokens only.
#[test]
fn the_shared_components_write_no_colour() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("ui/ide/src/components/hive");
    let entries: Vec<_> = std::fs::read_dir(&dir).unwrap_or_else(|e| panic!("{}: {e}", dir.display())).flatten().collect();
    assert!(!entries.is_empty(), "the shared components live in {}", dir.display());
    let colour = regex::Regex::new(r"#[0-9a-fA-F]{3,8}\b|rgba?\(|oklch\(").unwrap();
    for e in entries {
        let text = std::fs::read_to_string(e.path()).unwrap();
        for (i, line) in text.lines().enumerate() {
            assert!(!colour.is_match(line), "{}:{}: a colour written in a shared component: {line}", e.path().display(), i + 1);
        }
    }
}
