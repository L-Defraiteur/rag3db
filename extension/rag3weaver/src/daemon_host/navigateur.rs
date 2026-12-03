//! **Le témoin de la page de l'IDE dans un vrai navigateur** (18 octobre 2026).
//!
//! Les autres témoins voient la page par ses appels, jamais rendue : c'est ce
//! qui a laissé toutes les vues cassées sans que personne le voie (`appeler()`
//! lisait la réponse un cran trop haut). Celui-ci ouvre les vues dans un
//! Chromium sans écran, sur un vrai hôte qui sert le gabarit `code`. Il exige
//! zéro erreur JavaScript à la console et un contenu attendu dans le DOM, puis
//! il édite et enregistre un fichier par la page.
//!
//! Le navigateur se pilote par le protocole DevTools sur un tube
//! (`--remote-debugging-pipe` : fd 3 en entrée, fd 4 en sortie, un message JSON
//! par fin `\0`) : ni websocket, ni dépendance.
//!
//! **Sans navigateur, le témoin se saute nommément** (une ligne `SAUTÉ` sur la
//! sortie d'erreur). Là où il doit jouer (la CI, luciepc),
//! `RAG3WEAVER_EXIGER_NAVIGATEUR=1` fait de cette absence un rouge : jamais
//! vert pour rien. `RAG3WEAVER_NAVIGATEUR` désigne un binaire précis.

use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError};
use std::time::{Duration, Instant};

/// The film of a page (`RAG3WEAVER_FILMER`), in a file of its own.
#[path = "browser_film.rs"]
pub(crate) mod film;

const CANDIDATS: &[&str] = &[
    "chromium",
    "chromium-browser",
    "google-chrome-stable",
    "google-chrome",
    "chrome",
    "headless_shell",
];

/// Le binaire du navigateur : `RAG3WEAVER_NAVIGATEUR`, sinon le premier des
/// candidats dans le PATH, sinon un Chromium de Playwright
/// (`~/.cache/ms-playwright/<version>/<dossier>/chrome`, le plus récent).
pub(crate) fn trouver_navigateur() -> Option<PathBuf> {
    let choix = choose_browser(
        std::env::var_os("RAG3WEAVER_NAVIGATEUR").filter(|p| !p.is_empty()),
        std::env::var_os("PATH").unwrap_or_default(),
        std::env::var_os("HOME").map(PathBuf::from),
    )?;
    // Said once per test binary: which browser the witnesses run under, and why. Written to the stderr handle, not by
    // `eprintln!`, which the test harness captures and shows only for a failed test.
    let mut dit = false;
    let ligne = CHOSEN.get_or_init(|| {
        dit = true;
        format!("{} ({})", choix.0.display(), choix.1)
    });
    if dit {
        use std::io::Write;
        let _ = writeln!(std::io::stderr(), "[navigateur] {ligne}");
    }
    Some(choix.0)
}

/// The browser chosen for this test binary and why (the line said once), which a fall repeats.
static CHOSEN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// The headless binaries, taken before the full Chromium.
const HEADLESS: &[&str] = &["chrome-headless-shell", "headless_shell"];

/// **Le choix du navigateur, sans l'environnement** : le binaire déclaré, le `PATH` et le `HOME` sont donnés, et la
/// raison du choix rendue avec lui. L'ordre : le binaire déclaré ; un binaire sans tête du PATH, puis le plus récent
/// de Playwright ; puis le Chromium complet du PATH (`CANDIDATS`), puis celui de Playwright.
pub(crate) fn choose_browser(
    declare: Option<std::ffi::OsString>,
    path: std::ffi::OsString,
    home: Option<PathBuf>,
) -> Option<(PathBuf, &'static str)> {
    if let Some(p) = declare {
        return Some((PathBuf::from(p), "déclaré par RAG3WEAVER_NAVIGATEUR"));
    }
    let du_path = |noms: &[&str]| -> Option<PathBuf> {
        noms.iter().flat_map(|nom| std::env::split_paths(&path).map(move |d| d.join(nom))).find(|p| p.is_file())
    };
    // The newest of Playwright's binaries of these names (`~/.cache/ms-playwright/<version>/<folder>/<name>`).
    let de_playwright = |noms: &[&str]| -> Option<PathBuf> {
        let playwright = home.as_ref()?.join(".cache/ms-playwright");
        let mut trouves: Vec<PathBuf> = std::fs::read_dir(playwright)
            .ok()?
            .flatten()
            .flat_map(|v| std::fs::read_dir(v.path()).into_iter().flatten().flatten())
            .flat_map(|d| noms.iter().map(move |n| d.path().join(n)).collect::<Vec<_>>())
            .filter(|p| p.is_file())
            .collect();
        trouves.sort();
        trouves.pop()
    };
    if let Some(p) = du_path(HEADLESS) {
        return Some((p, "sans tête, du PATH"));
    }
    if let Some(p) = de_playwright(HEADLESS) {
        return Some((p, "sans tête, le plus récent de Playwright"));
    }
    if let Some(p) = du_path(CANDIDATS) {
        return Some((p, "Chromium complet du PATH, faute de binaire sans tête"));
    }
    de_playwright(&["chrome"]).map(|p| (p, "Chromium complet de Playwright, faute de binaire sans tête"))
}

/// **Le navigateur sans tête passe devant le Chromium complet** (30 novembre 2026, l'étude des navigateurs des témoins :
/// un Chromium complet tient une dizaine de processus et environ 930 Mio par page, sept à la fois sous une suite) :
/// un `chrome-headless-shell`, celui du PATH ou le plus récent de Playwright, est pris avant `chromium`, et le choix
/// dit pourquoi. Le binaire déclaré l'emporte toujours ; sans binaire sans tête, le Chromium complet reste pris.
#[test]
fn a_headless_shell_comes_before_the_full_chromium() {
    let d = tempfile::tempdir().unwrap();
    let fichier = |chemin: &std::path::Path| {
        std::fs::create_dir_all(chemin.parent().unwrap()).unwrap();
        std::fs::write(chemin, "").unwrap();
    };
    let bin = d.path().join("bin");
    fichier(&bin.join("chromium"));
    let home = d.path().join("home");
    let pw = home.join(".cache/ms-playwright");
    fichier(&pw.join("chromium_headless_shell-1208/chrome-headless-shell-linux64/chrome-headless-shell"));
    fichier(&pw.join("chromium_headless_shell-1217/chrome-headless-shell-linux64/chrome-headless-shell"));
    let path = std::env::join_paths([&bin]).unwrap();
    let (choisi, raison) = choose_browser(None, path.clone(), Some(home.clone())).expect("un navigateur");
    assert!(choisi.ends_with("chromium_headless_shell-1217/chrome-headless-shell-linux64/chrome-headless-shell"), "le sans-tête le plus récent : {}", choisi.display());
    assert!(raison.contains("sans tête"), "la raison le dit : {raison}");
    // Le binaire déclaré l'emporte.
    let (declare, _) = choose_browser(Some("/ici/chrome".into()), path.clone(), Some(home.clone())).unwrap();
    assert_eq!(declare, PathBuf::from("/ici/chrome"));
    // Sans binaire sans tête, le Chromium complet du PATH reste pris.
    std::fs::remove_dir_all(&pw).unwrap();
    let (complet, _) = choose_browser(None, path, Some(home)).unwrap();
    assert_eq!(complet, bin.join("chromium"));
}

/// Le navigateur, ou `None` après la ligne `SAUTÉ` ; un rouge si
/// `RAG3WEAVER_EXIGER_NAVIGATEUR=1`. Un témoin navigateur se joue dans son
/// étape, sous la feature `navigateur` (`scripts/temoins_navigateur.sh`) ; joué
/// sans elle, il le dit (un rouge, pas un saut).
pub(crate) fn navigateur_ou_saut(temoin: &str) -> Option<PathBuf> {
    // Un témoin navigateur se joue dans son étape, pas dans la lib : sans la
    // feature, il est ignoré ; joué quand même (--ignored), il le dit.
    if !cfg!(feature = "navigateur") {
        panic!("{temoin} est un témoin navigateur : il se joue dans son étape (--features navigateur, scripts/temoins_navigateur.sh), pas dans la lib");
    }
    if let Some(p) = trouver_navigateur() {
        return Some(p);
    }
    let raison = format!(
        "aucun navigateur (RAG3WEAVER_NAVIGATEUR vide, aucun de {} dans le PATH, aucun Chromium de Playwright)",
        CANDIDATS.join(", ")
    );
    if std::env::var("RAG3WEAVER_EXIGER_NAVIGATEUR").as_deref() == Ok("1") {
        panic!("{temoin} : {raison}, et RAG3WEAVER_EXIGER_NAVIGATEUR=1 l'exige");
    }
    eprintln!("SAUTÉ {temoin} : {raison}");
    None
}

/// **The browser of a suite** (1 December 2026, N1; the study of 30 November: one full browser per witness, 106 for
/// 94 witnesses, up to seven at once): one process per test binary, launched at the first witness, shared by all of
/// them, each in a browser context of its own. A single reader routes each answer to the witness that asked (by
/// command id) and each event to the witness whose page sent it (by session id), so that a witness never gets a
/// neighbour's errors or requests.
pub(crate) struct SharedBrowser {
    child: std::sync::Mutex<Child>,
    writer: std::sync::Mutex<std::fs::File>,
    next_id: std::sync::atomic::AtomicU64,
    routes: std::sync::Arc<std::sync::Mutex<Routes>>,
    /// Set by the reader when the browser falls: what the witnesses still in it panic with.
    fall: std::sync::Arc<std::sync::Mutex<Option<String>>>,
    binary: PathBuf,
    pid: u32,
    _profile: tempfile::TempDir,
}

#[derive(Default)]
struct Routes {
    /// The command ids in flight, and the witness waiting for each.
    ids: std::collections::HashMap<u64, std::sync::mpsc::Sender<Value>>,
    /// The sessions of the open tabs, and the witness each belongs to.
    sessions: std::collections::HashMap<String, std::sync::mpsc::Sender<Value>>,
    /// The witnesses alive in this browser (their test's name, from their thread), by key.
    witnesses: std::collections::HashMap<u64, (String, std::sync::mpsc::Sender<Value>)>,
}

/// The suite's browser, launched at the first witness that asks; a fallen one is replaced at the next.
static SUITE_BROWSER: std::sync::Mutex<Option<std::sync::Arc<SharedBrowser>>> = std::sync::Mutex::new(None);

/// A witness's key in its browser.
static WITNESS_KEY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

/// Un Chromium sans écran, attaché à un onglet, qui garde ce que la page dit à
/// la console : la page d'un témoin, dans son contexte à lui du navigateur de la suite.
pub(crate) struct Navigateur {
    shared: std::sync::Arc<SharedBrowser>,
    /// A browser of its own (`launch_own`): killed with the witness.
    own_browser: bool,
    key: u64,
    envoi: std::sync::mpsc::Sender<Value>,
    recus: Receiver<Value>,
    session: String,
    /// The sessions of the open tabs, in their order of opening (`onglet` goes back to one).
    onglets: Vec<String>,
    /// The witness's browser context: its cookies, its storage, its cache, like a fresh profile.
    context: String,
    /// Les erreurs vues : exceptions, `console.error`/`warn`, journal en erreur.
    pub(crate) erreurs: Vec<String>,
    /// **The page's requests to the host and where each stopped** (`Network`, 30 November 2026): `(id, path, state)`,
    /// the state « envoyée », « réponse <status> », « finie » or « échec <error> ». A script counts as much as a fetch.
    reseau: Vec<(String, String, String)>,
    /// What happened to the witness's pages (detached, crashed), which a refused command says.
    detached: Vec<String>,
    /// **Past this bound in flight, a request of the page has the host's stacks read** ([`STACKS_BOUND`]; ticket
    /// `2026-12-02-la-relecture-d-une-tache-ne-repond-pas-sous-la-charge-d-un-train`).
    pub(crate) stacks_bound: Duration,
    /// The reads made so far, each with the requests that called for it: written to the pass's journal as they come.
    pub(crate) stacks_read: std::sync::Arc<std::sync::Mutex<Vec<String>>>,
    /// The requests whose stacks were read (the document's address and the request's rank): once each.
    stacks_reported: std::collections::HashSet<String>,
    /// **The film of the witness's pages**, while it is filmed ([`Navigateur::start_filming`]).
    film: Option<film::Film>,
    capture_size: Option<(u32, u32)>,
    /// **Who reads the stacks**: the host's, this process (the witnesses' host runs in it). A witness of the reading
    /// gives a child's, so that its own suite is never stopped (2 December 2026: under a suite's load, reading this
    /// process stopped it 20.5 s, and a neighbour's view waited 15 s).
    pub(crate) stacks_reader: Box<dyn Fn() -> String + Send>,
}

/// The bound past which a request of the page in flight has the host's stacks read: 30 s, where every other request of
/// the page of 1 December 2026 answered in under half a second.
pub(crate) const STACKS_BOUND: Duration = Duration::from_secs(30);

fn tube() -> (std::fs::File, std::fs::File) {
    use std::os::fd::FromRawFd;
    let mut fds = [0; 2];
    assert_eq!(unsafe { libc::pipe2(fds.as_mut_ptr(), libc::O_CLOEXEC) }, 0, "pipe2");
    unsafe { (std::fs::File::from_raw_fd(fds[0]), std::fs::File::from_raw_fd(fds[1])) }
}

/// Les arguments de Chrome pour un témoin.
pub(crate) const ARGUMENTS_DU_NAVIGATEUR: &[&str] = &[
    "--headless",
    "--remote-debugging-pipe",
    "--no-first-run",
    "--no-default-browser-check",
    "--disable-gpu",
    "--disable-extensions",
    "--disable-background-networking",
    "--disable-sync",
    // Les runners de la CI refusent le bac à sable sans espace de noms.
    "--no-sandbox",
    // Ni le trousseau du bureau (kdewallet, gnome-keyring), ni sa fenêtre : voir le témoin
    // `le_navigateur_des_temoins_ne_demande_pas_le_trousseau_du_bureau`.
    "--password-store=basic",
    "--use-mock-keychain",
];

/// **Un témoin navigateur ne demande pas le trousseau du bureau** (Lucie, 13 novembre 2026 : sous
/// KDE, chaque lancement ouvrait « Service de portefeuilles de KDE : création d'un nouveau
/// portefeuille kdewallet », toutes les cinq minutes au rythme des passes). Chromium cherche le
/// trousseau du système pour chiffrer ses cookies ; `--password-store=basic` et
/// `--use-mock-keychain` l'en dispensent. Le lanceur de la lib et celui de
/// `scripts/test_chat_app.py` les passent.
#[test]
fn le_navigateur_des_temoins_ne_demande_pas_le_trousseau_du_bureau() {
    for drapeau in ["--password-store=basic", "--use-mock-keychain"] {
        assert!(ARGUMENTS_DU_NAVIGATEUR.contains(&drapeau), "le lanceur de la lib passe {drapeau}");
        assert!(include_str!("../../scripts/test_chat_app.py").contains(drapeau), "scripts/test_chat_app.py passe {drapeau}");
    }
}

impl Navigateur {
    /// **The page of a witness**: a browser context of its own in the suite's browser (launched at the first witness,
    /// replaced if it fell), and a blank page in it. The suite of 1 December 2026, before and after: 112 browsers and
    /// 4.6 GiB at most, then 2 and 1.9 GiB, 100 witnesses green (docs/banc/01-12-2026/01-un-navigateur-par-suite.md).
    pub(crate) fn lancer(binaire: &std::path::Path) -> Navigateur {
        let shared = {
            let mut suite = SUITE_BROWSER.lock().unwrap_or_else(|p| p.into_inner());
            match suite.as_ref() {
                Some(p) if p.binary == binaire && p.fall().is_none() => p.clone(),
                _ => {
                    let p = std::sync::Arc::new(SharedBrowser::lancer(binaire));
                    *suite = Some(p.clone());
                    p
                }
            }
        };
        Navigateur::within(shared, false)
    }

    /// A browser of its own, never the suite's (a witness that kills its browser must not take its neighbours down).
    pub(crate) fn launch_own(binaire: &std::path::Path) -> Navigateur {
        Navigateur::within(std::sync::Arc::new(SharedBrowser::lancer(binaire)), true)
    }

    fn within(shared: std::sync::Arc<SharedBrowser>, own_browser: bool) -> Navigateur {
        let (envoi, recus) = channel();
        let key = WITNESS_KEY.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let nom = std::thread::current().name().unwrap_or("?").to_string();
        shared.routes.lock().unwrap_or_else(|p| p.into_inner()).witnesses.insert(key, (nom, envoi.clone()));
        let mut n = Navigateur {
            shared,
            own_browser,
            key,
            envoi,
            recus,
            session: String::new(),
            onglets: Vec::new(),
            context: String::new(),
            erreurs: Vec::new(),
            reseau: Vec::new(),
            detached: Vec::new(),
            stacks_bound: STACKS_BOUND,
            stacks_read: Default::default(),
            stacks_reported: Default::default(),
            film: None,
            capture_size: None,
            stacks_reader: Box::new(crate::host_stacks::host_stacks),
        };
        let context = n.commande("Target.createBrowserContext", json!({ "disposeOnDetach": false }));
        n.context = context["browserContextId"].as_str().expect("un contexte").to_string();
        let cree = n.commande("Target.createTarget", json!({ "url": "about:blank", "browserContextId": n.context }));
        n.attacher(cree["targetId"].clone());
        if let Some(f) = film::Film::from_env(std::thread::current().name().unwrap_or("page")) {
            n.start_filming(f);
        }
        n
    }

    /// The pid of the browser this witness runs in.
    pub(crate) fn pid(&self) -> u32 {
        self.shared.pid
    }

    /// The witness's browser context (`Target.createBrowserContext`).
    pub(crate) fn context(&self) -> &str {
        &self.context
    }

    /// Attache l'onglet `cible`, en fait l'onglet courant et le prépare : ses domaines, et
    /// le relevé des appels en vol.
    fn attacher(&mut self, cible: Value) {
        let attache = self.commande("Target.attachToTarget", json!({ "targetId": cible, "flatten": true }));
        self.session = attache["sessionId"].as_str().unwrap().to_string();
        self.onglets.push(self.session.clone());
        // Its events come to this witness only.
        self.shared.routes.lock().unwrap_or_else(|p| p.into_inner()).sessions.insert(self.session.clone(), self.envoi.clone());
        for domaine in ["Runtime.enable", "Log.enable", "Page.enable", "Network.enable"] {
            self.commande(domaine, json!({}));
        }
        // Les appels en vol, relevés dès la création de chaque document : une
        // attente dépassée dit lesquels n'ont jamais répondu.
        self.commande(
            "Page.addScriptToEvaluateOnNewDocument",
            json!({ "source": "(() => { const vol = new Map(); const depuis = new Map(); let n = 0; \
                window.__temoin_en_vol = vol; window.__temoin_en_vol_depuis = depuis; \
                const f = window.fetch; window.fetch = (...a) => { const k = ++n; \
                vol.set(k, `${a[0]} ${typeof a[1]?.body === 'string' ? a[1].body.slice(0, 300) : ''}`); depuis.set(k, performance.now()); \
                return f(...a).finally(() => { vol.delete(k); depuis.delete(k); }); }; })()" }),
        );
        self.apply_capture_viewport();
        if self.film.is_some() {
            self.begin_screencast();
        }
    }

    /// Native demo viewport and screencast bounds, scoped to this witness (including later tabs).
    #[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
    pub(crate) fn set_capture_viewport(&mut self, width: u32, height: u32) {
        self.capture_size = Some((width, height));
        self.apply_capture_viewport();
    }

    fn apply_capture_viewport(&mut self) {
        if let Some((width, height)) = self.capture_size {
            self.commande("Emulation.setDeviceMetricsOverride", json!({
                "width":width,"height":height,"deviceScaleFactor":1,"mobile":false,
                "screenWidth":width,"screenHeight":height
            }));
        }
    }

    fn begin_screencast(&mut self) {
        let (width, height) = self.capture_size.unwrap_or((1600,1000));
        self.commande("Page.startScreencast", json!({"format":"jpeg","quality":90,"maxWidth":width,"maxHeight":height}));
    }

    /// **Films the witness's pages** from now on: the current tab, and every tab opened after it; the film is
    /// assembled by [`Navigateur::end_the_film`], or when the witness ends, even red.
    pub(crate) fn start_filming(&mut self, f: film::Film) {
        self.apply_capture_viewport();
        // Flush compositor/queued resize frames before assigning the new film. The first JPEG
        // otherwise sometimes keeps the previous aspect ratio and determines the whole export.
        if self.capture_size.is_some() {
            self.commande("Page.captureScreenshot", json!({"format":"jpeg"}));
        }
        self.film = Some(f);
        self.begin_screencast();
    }

    /// Persist the current rendered page too, even if a fast result produced no further screencast event.
    #[cfg(all(feature = "code", feature = "rag3db-native", feature = "openai-llm", target_os = "linux"))]
    pub(crate) fn film_checkpoint(&mut self) -> Result<(), String> {
        if self.film.is_none() { return Err("no active film for checkpoint".into()); }
        let shot = self.commande("Page.captureScreenshot", json!({"format":"jpeg","quality":80}));
        let data = shot["data"].as_str().ok_or("capture checkpoint returned no image")?;
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs_f64();
        let f = self.film.as_mut().unwrap();
        let before = f.frame_count();
        f.frame(data, at);
        if f.frame_count() <= before { return Err("capture checkpoint was not persisted".into()); }
        Ok(())
    }

    /// Pump screencast events until a frame is persisted, then verify the encoder before model admission.
    pub(crate) fn prepare_model_capture(&mut self, encoder: &std::path::Path) -> Result<film::CaptureGate, String> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let f = self.film.as_ref().ok_or("capture unavailable: no active film")?;
            if f.has_frame() { break; }
            if Instant::now() >= deadline { return Err("capture unavailable: no first image in 5 s".into()); }
            self.evaluer("document.body && (document.body.style.outline = '1px solid transparent'); true");
            std::thread::sleep(Duration::from_millis(10));
        }
        self.film.as_mut().unwrap().prepare_models(encoder)
    }

    /// **The film ends and is assembled**: its webm's path, or what kept it from being made; none if nothing was filmed.
    pub(crate) fn end_the_film(&mut self) -> Option<Result<PathBuf, String>> {
        self.film.as_ref()?;
        let _ = self.commande_ou_navigation("Page.stopScreencast", json!({}));
        let f = self.film.take()?;
        Some(f.assemble(json!({ "witness": std::thread::current().name().unwrap_or("?") })))
    }

    /// A command whose answer no one waits for (the screencast's acknowledgement, sent while an answer is awaited).
    fn send_unawaited(&self, methode: &str, params: Value) {
        let id = self.shared.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let mut m = json!({ "id": id, "method": methode, "params": params });
        if !self.session.is_empty() {
            m["sessionId"] = json!(self.session);
        }
        let mut octets = serde_json::to_vec(&m).unwrap();
        octets.push(0);
        let _ = self.shared.writer.lock().unwrap_or_else(|p| p.into_inner()).write_all(&octets);
    }

    /// **Un onglet de plus**, vide, qui devient l'onglet courant ; les autres restent
    /// ouverts.
    #[cfg(feature = "code")]
    pub(crate) fn nouvel_onglet(&mut self) {
        self.session.clear();
        let cree = self.commande("Target.createTarget", json!({ "url": "about:blank", "browserContextId": self.context }));
        self.attacher(cree["targetId"].clone());
    }

    /// **Clicks an element as a person would** (`userGesture`): a link with `target="_blank"` clicked by a script
    /// alone is a blocked popup, and opens no tab (the IDE in several windows, slice 4).
    #[cfg(feature = "code")]
    pub(crate) fn cliquer(&mut self, selecteur: &str) {
        let r = self.commande(
            "Runtime.evaluate",
            json!({ "expression": format!("document.querySelector({}).click()", serde_json::to_string(selecteur).unwrap()), "userGesture": true, "awaitPromise": true }),
        );
        if let Some(e) = r.get("exceptionDetails") {
            panic!("cliquer {selecteur} : {e}");
        }
    }

    /// **Joins the tab that a link opened** (`target="_blank"`): the first page target whose address contains
    /// `contient`, waited for 20 s at most, becomes the current tab and joins the list (the IDE in several windows,
    /// slice 4: the buttons that detach a window).
    #[cfg(feature = "code")]
    pub(crate) fn rejoindre(&mut self, contient: &str) {
        self.session.clear();
        let fin = Instant::now() + Duration::from_secs(20);
        let cible = loop {
            let cibles = self.commande("Target.getTargets", json!({}));
            if let Some(c) = cibles["targetInfos"].as_array().and_then(|t| t.iter().find(|c| c["type"] == "page" && c["browserContextId"] == json!(self.context) && c["url"].as_str().is_some_and(|u| u.contains(contient)))) {
                break c["targetId"].clone();
            }
            assert!(Instant::now() < fin, "no tab whose address contains « {contient} » in 20 s : {cibles}");
            std::thread::sleep(Duration::from_millis(100));
        };
        self.attacher(cible);
    }

    /// **Back to the tab opened in `i`-th place** (0 is the first), which becomes the current tab;
    /// the others stay open (two windows of the IDE, 19 Nov. 2026).
    #[cfg(feature = "code")]
    pub(crate) fn onglet(&mut self, i: usize) {
        self.session = self.onglets[i].clone();
    }

    /// Une commande à l'onglet (au navigateur tant qu'aucune session), et sa
    /// réponse ; les événements reçus en route sont relevés.
    pub(crate) fn commande(&mut self, methode: &str, params: Value) -> Value {
        match self.commande_ou_navigation(methode, params.clone()) {
            Ok(v) => v,
            Err(e) => panic!("{methode} {} : {e}", params["expression"].as_str().map(|x| x.chars().take(200).collect::<String>()).unwrap_or_default()),
        }
    }

    /// The same command; a page that navigated or closed meanwhile (`Inspected target navigated or
    /// closed`, a destroyed context: the page left for another) is an `Err`, not a panic — a
    /// wait across a navigation reads it as « not yet » (ticket of ED, 19 Nov 2026: the click on a
    /// file link navigates the whole page, and under load the poll fell in between).
    fn commande_ou_navigation(&mut self, methode: &str, params: Value) -> Result<Value, String> {
        let id = self.shared.next_id.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let trace = std::env::var_os("RAG3WEAVER_DEPLOY_PROOF").is_some();
        if trace { eprintln!("[deploy-cdp] start {id} {methode}"); }
        let mut m = json!({ "id": id, "method": methode, "params": params });
        if !self.session.is_empty() {
            m["sessionId"] = json!(self.session);
        }
        let mut octets = serde_json::to_vec(&m).unwrap();
        octets.push(0);
        self.shared.routes.lock().unwrap_or_else(|p| p.into_inner()).ids.insert(id, self.envoi.clone());
        if let Err(e) = self.shared.writer.lock().unwrap_or_else(|p| p.into_inner()).write_all(&octets) {
            // A closed pipe is a fall: its reader names it in a moment.
            let fin = Instant::now() + Duration::from_secs(5);
            while self.shared.fall().is_none() && Instant::now() < fin {
                std::thread::sleep(Duration::from_millis(20));
            }
            panic!("{}", self.shared.fall().unwrap_or_else(|| format!("écrire au navigateur ({}) : {e}", self.shared.binary.display())));
        }
        let fin = Instant::now() + Duration::from_secs(30);
        loop {
            let v = self.recevoir(fin.saturating_duration_since(Instant::now()))
                .unwrap_or_else(|| panic!("{methode} : pas de réponse du navigateur en 30 s"));
            if v["id"] == id {
                if let Some(e) = v.get("error") {
                    let message = e["message"].as_str().unwrap_or_default();
                    if message.contains("navigated or closed") || message.contains("Execution context was destroyed") || message.contains("Cannot find context") {
                        return Err(e.to_string());
                    }
                    panic!("{methode} : {e} ; erreurs : {:?} ; pages : {:?}", self.erreurs, self.detached);
                }
                if trace { eprintln!("[deploy-cdp] done {id} {methode}"); }
                return Ok(v["result"].clone());
            }
        }
    }

    fn recevoir(&mut self, delai: Duration) -> Option<Value> {
        match self.recus.recv_timeout(delai) {
            // The reader tells a fall to every witness still in the browser.
            Ok(v) if v.get("__fall").is_some() => panic!("{}", v["__fall"].as_str().unwrap_or("le navigateur est tombé")),
            Ok(v) => {
                self.relever(&v);
                Some(v)
            }
            Err(RecvTimeoutError::Timeout) => None,
            // The witness holds its own sender: a closed channel cannot happen while it lives.
            Err(RecvTimeoutError::Disconnected) => unreachable!("the witness holds its own sender"),
        }
    }

    fn relever(&mut self, v: &Value) {
        let p = &v["params"];
        match v["method"].as_str() {
            Some("Runtime.exceptionThrown") => {
                let d = &p["exceptionDetails"];
                let texte = d["exception"]["description"].as_str().or(d["text"].as_str()).unwrap_or("?");
                self.erreurs.push(format!("exception : {texte} ({}:{})", d["url"].as_str().unwrap_or(""), d["lineNumber"]));
            }
            Some("Runtime.consoleAPICalled") if matches!(p["type"].as_str(), Some("error" | "warning" | "assert")) => {
                let args: Vec<String> = p["args"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|a| a["value"].as_str().map(str::to_string).or(a["description"].as_str().map(str::to_string)).unwrap_or_else(|| a.to_string()))
                    .collect();
                self.erreurs.push(format!("console.{} : {}", p["type"].as_str().unwrap(), args.join(" ")));
            }
            Some("Network.requestWillBeSent") => {
                let url = p["request"]["url"].as_str().unwrap_or_default();
                if let Some(i) = url.find("/ide/") {
                    // A new document starts a new list: what the page asks is what the diagnosis says.
                    if p["type"] == "Document" {
                        self.reseau.clear();
                    }
                    let path = url[i..].split('?').next().unwrap_or_default().to_string();
                    self.reseau.push((p["requestId"].as_str().unwrap_or_default().to_string(), path, "envoyée".into()));
                    if self.reseau.len() > 60 {
                        self.reseau.remove(0);
                    }
                }
            }
            Some("Network.responseReceived") | Some("Network.loadingFinished") | Some("Network.loadingFailed") => {
                let id = p["requestId"].as_str().unwrap_or_default();
                let state = match v["method"].as_str() {
                    Some("Network.responseReceived") => format!("réponse {}", p["response"]["status"]),
                    Some("Network.loadingFinished") => "finie".into(),
                    _ => format!("échec {}{}", p["errorText"].as_str().unwrap_or("?"), if p["canceled"] == true { " (annulée)" } else { "" }),
                };
                if let Some(r) = self.reseau.iter_mut().find(|r| r.0 == id) {
                    r.2 = state;
                }
            }
            Some("Page.screencastFrame") => {
                if let Some(f) = self.film.as_mut() {
                    f.frame(p["data"].as_str().unwrap_or_default(), p["metadata"]["timestamp"].as_f64().unwrap_or_default());
                }
                self.send_unawaited("Page.screencastFrameAck", json!({ "sessionId": p["sessionId"] }));
            }
            Some("Target.detachedFromTarget") => self.detached.push(format!("page détachée : {}", p["targetId"].as_str().unwrap_or("?"))),
            Some("Inspector.detached") => self.detached.push(format!("inspecteur détaché : {}", p["reason"].as_str().unwrap_or("?"))),
            Some("Inspector.targetCrashed") => self.detached.push("page plantée".into()),
            Some("Log.entryAdded") if p["entry"]["level"] == "error" => {
                let e = &p["entry"];
                self.erreurs.push(format!("journal : {} {}", e["text"].as_str().unwrap_or("?"), e["url"].as_str().unwrap_or("")));
            }
            _ => {}
        }
    }

    /// **Une touche au clavier**, par le protocole (keyDown puis keyUp) :
    /// `modificateurs` 2 = Ctrl. La page reçoit de vrais événements clavier.
    #[cfg(feature = "code")]
    pub(crate) fn touche(&mut self, cle: &str, code: &str, virtuelle: u32, modificateurs: u32) {
        for genre in ["keyDown", "keyUp"] {
            self.commande(
                "Input.dispatchKeyEvent",
                json!({ "type": genre, "key": cle, "code": code, "windowsVirtualKeyCode": virtuelle, "modifiers": modificateurs }),
            );
        }
    }

    /// Le résultat d'une expression JavaScript (les promesses attendues).
    pub(crate) fn evaluer(&mut self, expression: &str) -> Value {
        let r = self.commande(
            "Runtime.evaluate",
            json!({ "expression": expression, "returnByValue": true, "awaitPromise": true }),
        );
        if let Some(e) = r.get("exceptionDetails") {
            panic!("évaluer {expression} : {e}");
        }
        r["result"]["value"].clone()
    }

    /// **Clicks what navigates the whole page** (a file link): the click goes after the
    /// evaluation returns, so that the evaluation never loses its page, and the old document is
    /// marked, so that `attendre` reads the new one.
    #[cfg_attr(not(feature = "code"), allow(dead_code))]
    pub(crate) fn cliquer_pour_naviguer(&mut self, element: &str) {
        self.evaluer(&format!("window.__temoin_ancien = true; setTimeout(() => ({element}).click(), 0); true"));
    }

    /// Va à une URL, et attend un nouveau document où `condition` est vraie.
    pub(crate) fn aller(&mut self, url: &str, condition: &str) {
        // La marque de l'ancien document : la condition ne se juge que sur le neuf.
        if !self.session.is_empty() {
            let _ = self.commande("Runtime.evaluate", json!({ "expression": "window.__temoin_ancien = true" }));
        }
        self.commande("Page.navigate", json!({ "url": url }));
        self.attendre(&format!("!window.__temoin_ancien && document.readyState !== 'loading' && ({condition})"), url);
    }

    /// Attend que `condition` soit vraie, 20 s au plus.
    /// Attend que `condition` soit vraie : vingt secondes de **calme** — tant qu'un
    /// appel de la page à l'hôte est en vol (`window.__temoin_en_vol`), la page
    /// travaille, et le témoin attend l'appel, pas une durée (sous charge 8-14 à
    /// luciepc, `callees` de la vue d'un symbole dépassait 20 s : un rouge sur
    /// trois dans le lot, 2/2 vert seul — hotfixs, nuit du 25 octobre 2026). Deux
    /// minutes au plus en tout : au-delà, c'est une vraie panne.
    pub(crate) fn attendre(&mut self, condition: &str, quoi: &str) {
        const CALME: Duration = Duration::from_secs(20);
        const TOUT: Duration = Duration::from_secs(120);
        let depart = Instant::now();
        let mut calme_depuis = Instant::now();
        loop {
            // A page that navigates meanwhile is « not yet »: the condition is read again on the
            // next document.
            let r = self.commande_ou_navigation(
                "Runtime.evaluate",
                json!({ "expression": format!("(() => {{ try {{ return !!({condition}); }} catch (e) {{ return false; }} }})()"), "returnByValue": true }),
            );
            if r.as_ref().is_ok_and(|r| r["result"]["value"] == true) {
                return;
            }
            let en_vol = self
                .commande_ou_navigation("Runtime.evaluate", json!({ "expression": "(window.__temoin_en_vol ?? new Map()).size", "returnByValue": true }))
                .map(|r| r["result"]["value"].clone())
                .unwrap_or(Value::Null);
            if en_vol.as_u64().unwrap_or(0) > 0 {
                calme_depuis = Instant::now();
                // The time the reading took is not calm: the wait goes on from its end.
                if self.read_stacks_past_the_bound() {
                    calme_depuis = Instant::now();
                }
            }
            if calme_depuis.elapsed() > CALME || depart.elapsed() > TOUT {
                let vue = self.evaluer("document.getElementById('vue')?.innerText ?? document.body?.innerText ?? ''");
                let en_vol = self.evaluer("[...(window.__temoin_en_vol ?? new Map()).values()]");
                // **What the page loaded** (entry 5, the chat page that rendered nothing under load): the document
                // (its address, its state, the old one or the new one), and its last resources — a module that
                // never came, or a stream that never opened, shows here; neither is counted in flight nor raises an
                // error of the page.
                let etat = self.evaluer(
                    "JSON.stringify({adresse: location.href, document: document.readyState, ancien: !!window.__temoin_ancien, \
                     ressources: performance.getEntriesByType('resource').slice(-30).map(r => \
                       [r.name.replace(location.origin, ''), Math.round(r.startTime), Math.round(r.duration), r.responseStatus ?? null])})",
                );
                // **Each request of the page and where it stopped** (30 November 2026): a script sent and never
                // answered shows here, which « in flight » (fetch only) never said.
                let reseau: Vec<String> = self.reseau.iter().filter(|r| !(r.1.starts_with("/ide/flux") && r.2 == "envoyée")).map(|r| format!("{} {}", r.1, r.2)).collect();
                let piles = match self.stacks_read.lock().unwrap_or_else(|p| p.into_inner()).len() {
                    0 => String::new(),
                    k => format!(" ; piles de l'hôte relevées {k} fois, au journal (« [navigateur] … piles de l'hôte »)"),
                };
                panic!(
                    "{quoi} : « {condition} » jamais vraie en {} s ({} s de calme) ; la vue : {vue} ; en vol : {en_vol} ; erreurs : {:?} ; réseau : {:?} ; état : {etat}{piles}",
                    depart.elapsed().as_secs(),
                    calme_depuis.elapsed().as_secs(),
                    self.erreurs,
                    reseau
                );
            }
            // A continuous screencast need not become silent: recheck the condition
            // after each event instead of starving it while draining an endless stream.
            let _ = self.recevoir(Duration::from_millis(100));
        }
    }
}

impl Navigateur {
    /// **The host's stacks, for a request of the page in flight past [`Navigateur::stacks_bound`]** (2 December 2026,
    /// ticket `2026-12-02-la-relecture-d-une-tache-ne-repond-pas-sous-la-charge-d-un-train`). The witnesses' host runs
    /// in this process: its stacks are this process's, read by gdb, which stops it for the time of the read (said in
    /// the journal). Read once per request; written to the pass's journal on stderr, outside the test's capture (a wait
    /// that ends green still leaves them), and kept in `stacks_read`, which the wait's panic names.
    fn read_stacks_past_the_bound(&mut self) -> bool {
        let bound = self.stacks_bound.as_millis() as u64;
        let expression = format!(
            "JSON.stringify([...(window.__temoin_en_vol ?? new Map()).entries()].map(([k, v]) => \
             [location.href + '#' + k, v, Math.round(performance.now() - (window.__temoin_en_vol_depuis?.get(k) ?? performance.now()))]) \
             .filter(e => e[2] > {bound}))"
        );
        let Ok(r) = self.commande_ou_navigation("Runtime.evaluate", json!({ "expression": expression, "returnByValue": true })) else {
            return false;
        };
        let overdue: Vec<(String, String, u64)> = r["result"]["value"].as_str().and_then(|v| serde_json::from_str(v).ok()).unwrap_or_default();
        let new: Vec<(String, String, u64)> = overdue.into_iter().filter(|(k, _, _)| !self.stacks_reported.contains(k)).collect();
        if new.is_empty() {
            return false;
        }
        let requests = new.iter().map(|(_, v, ms)| format!("{} (en vol depuis {} s)", v.trim(), ms / 1000)).collect::<Vec<_>>().join(" ; ");
        let started = Instant::now();
        let stacks = (self.stacks_reader)();
        let text = format!(
            "[navigateur] {} : requête(s) en vol au-delà de {} s : {requests} — piles de l'hôte (lues en {} ms) :\n{stacks}\n",
            time_of_day(),
            self.stacks_bound.as_secs(),
            started.elapsed().as_millis()
        );
        let _ = std::io::stderr().write_all(text.as_bytes());
        self.stacks_reported.extend(new.into_iter().map(|(k, _, _)| k));
        self.stacks_read.lock().unwrap_or_else(|p| p.into_inner()).push(text);
        true
    }
}

impl Drop for Navigateur {
    fn drop(&mut self) {
        // The film first, red or green: its frames are on disk, assembling needs no command.
        if let Some(f) = self.film.take() {
            match f.assemble(json!({ "witness": std::thread::current().name().unwrap_or("?"), "panicking": std::thread::panicking() })) {
                Ok(path) => eprintln!("[film] {}", path.display()),
                Err(e) => eprintln!("[film] {e}"),
            }
        }
        // The witness's context goes (its pages with it); the suite's browser stays for the next witness. Not while a
        // test is already panicking, nor on a fallen browser: a command could only panic again.
        if self.shared.fall().is_none() && !std::thread::panicking() {
            self.session.clear();
            let context = self.context.clone();
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                self.commande_ou_navigation("Target.disposeBrowserContext", json!({ "browserContextId": context }))
            }));
        }
        let mut routes = self.shared.routes.lock().unwrap_or_else(|p| p.into_inner());
        for s in &self.onglets {
            routes.sessions.remove(s);
        }
        routes.witnesses.remove(&self.key);
        drop(routes);
        if self.own_browser {
            let mut child = self.shared.child.lock().unwrap_or_else(|p| p.into_inner());
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl SharedBrowser {
    /// The fall, when the browser fell: its time, its binary, the witnesses that were in it.
    fn fall(&self) -> Option<String> {
        self.fall.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// Launches a browser and its reader.
    fn lancer(binaire: &std::path::Path) -> SharedBrowser {
        let profil = tempfile::tempdir().unwrap();
        let (child, writer, sortie) = launcher(binaire, profil.path());
        let pid = child.id();
        let routes: std::sync::Arc<std::sync::Mutex<Routes>> = Default::default();
        let fall: std::sync::Arc<std::sync::Mutex<Option<String>>> = Default::default();
        let b = match CHOSEN.get() {
            Some(ligne) if ligne.starts_with(&binaire.display().to_string()) => ligne.clone(),
            _ => binaire.display().to_string(),
        };
        let (r, c, journal) = (routes.clone(), fall.clone(), profil.path().join("stderr.log"));
        // The reader: each answer to the witness that asked, each event to the witness whose page sent it. At the end
        // of the pipe, the fall is set, then told to every witness still in the browser.
        std::thread::spawn(move || {
            let mut lecteur = BufReader::new(sortie);
            loop {
                let mut tampon = Vec::new();
                match lecteur.read_until(0, &mut tampon) {
                    Ok(0) | Err(_) => break,
                    Ok(_) => {
                        tampon.pop();
                        let Ok(v) = serde_json::from_slice::<Value>(&tampon) else { continue };
                        let mut routes = r.lock().unwrap_or_else(|p| p.into_inner());
                        let vers = match (v["id"].as_u64(), v["sessionId"].as_str()) {
                            (Some(id), _) => routes.ids.remove(&id),
                            (None, Some(s)) => routes.sessions.get(s).cloned(),
                            // A browser-level event about a page's session (detached, crashed): to that page's witness.
                            (None, None) => v["params"]["sessionId"].as_str().and_then(|s| routes.sessions.get(s).cloned()),
                        };
                        drop(routes);
                        if let Some(vers) = vers {
                            let _ = vers.send(v);
                        }
                    }
                }
            }
            let routes = r.lock().unwrap_or_else(|p| p.into_inner());
            let en_vol: Vec<&str> = routes.witnesses.values().map(|(nom, _)| nom.as_str()).collect();
            let stderr = std::fs::read_to_string(&journal).unwrap_or_default();
            let fin: String = stderr.chars().rev().take(600).collect::<Vec<_>>().into_iter().rev().collect();
            let message = format!("le navigateur est tombé à {} : {b}, pid {pid} ; témoins en vol : {en_vol:?} ; stderr : {fin}", time_of_day());
            *c.lock().unwrap_or_else(|p| p.into_inner()) = Some(message.clone());
            for (_, envoi) in routes.witnesses.values() {
                let _ = envoi.send(json!({ "__fall": message }));
            }
        });
        SharedBrowser {
            child: std::sync::Mutex::new(child),
            writer: std::sync::Mutex::new(writer),
            next_id: std::sync::atomic::AtomicU64::new(1),
            routes,
            fall,
            binary: binaire.to_path_buf(),
            pid,
            _profile: profil,
        }
    }
}

/// The time of day, for a fall's line (UTC, `HH:MM:SS`).
fn time_of_day() -> String {
    let s = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    format!("{:02}:{:02}:{:02} UTC", (s / 3600) % 24, (s / 60) % 60, s % 60)
}

/// **The launcher of the browsers**: a thread of its own, alive as long as the test binary, spawns each browser, so that
/// `PR_SET_PDEATHSIG` (the parent *thread*'s death) kills the suite's browser with the test binary, never with the
/// witness whose thread asked first. Returns the child, the pipe to it (its fd 3) and the pipe from it (its fd 4).
fn launcher(binaire: &std::path::Path, profil: &std::path::Path) -> (Child, std::fs::File, std::fs::File) {
    type Demande = (PathBuf, PathBuf, std::sync::mpsc::Sender<std::io::Result<(Child, std::fs::File, std::fs::File)>>);
    static FIL: std::sync::OnceLock<std::sync::Mutex<std::sync::mpsc::Sender<Demande>>> = std::sync::OnceLock::new();
    let fil = FIL.get_or_init(|| {
        let (envoi, demandes) = channel::<Demande>();
        std::thread::Builder::new()
            .name("browser-launcher".into())
            .spawn(move || {
                for (binaire, profil, reponse) in demandes {
                    let _ = reponse.send(spawn_browser(&binaire, &profil));
                }
            })
            .expect("le fil du lanceur");
        std::sync::Mutex::new(envoi)
    });
    let (reponse, recue) = channel();
    fil.lock().unwrap_or_else(|p| p.into_inner()).send((binaire.to_path_buf(), profil.to_path_buf(), reponse)).expect("le lanceur vit");
    recue.recv().expect("le lanceur répond").unwrap_or_else(|e| panic!("lancer {} : {e}", binaire.display()))
}

fn spawn_browser(binaire: &std::path::Path, profil: &std::path::Path) -> std::io::Result<(Child, std::fs::File, std::fs::File)> {
    use std::os::fd::AsRawFd;
    // Vers le navigateur (son fd 3), et depuis lui (son fd 4).
    let (entree_lue, entree) = tube();
    let (sortie, sortie_ecrite) = tube();
    let (a, b) = (entree_lue.as_raw_fd(), sortie_ecrite.as_raw_fd());
    let mut commande = Command::new(binaire);
    commande
        .args(ARGUMENTS_DU_NAVIGATEUR)
        .arg(format!("--user-data-dir={}", profil.display()))
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(std::fs::File::create(profil.join("stderr.log"))?));
    // dup2 rend les fd 3 et 4 au fils sans CLOEXEC. Les tubes passent d'abord au-dessus de 10 : un tube qui serait
    // déjà le fd 3 (ou 4) resterait sinon en CLOEXEC (dup2 sur lui-même ne fait rien), ou serait écrasé par l'autre —
    // le binaire de test lancé seul l'a montré, le 19 octobre 2026. Le navigateur meurt avec ce fil (PDEATHSIG), qui
    // vit autant que le binaire de test.
    unsafe {
        commande.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) != 0 {
                return Err(std::io::Error::last_os_error());
            }
            let (a, b) = (libc::fcntl(a, libc::F_DUPFD, 10), libc::fcntl(b, libc::F_DUPFD, 10));
            if a < 0 || b < 0 || libc::dup2(a, 3) < 0 || libc::dup2(b, 4) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = commande.spawn()?;
    drop((entree_lue, sortie_ecrite));
    Ok((child, entree, sortie))
}

/// Diagnostic explicite du démarrage CDP, sans hôte ni modèle.
#[cfg(feature = "navigateur")]
#[test]
#[ignore]
fn le_demarrage_cdp_du_parcours_est_diagnostique() {
    let binaire = navigateur_ou_saut("le_demarrage_cdp_du_parcours_est_diagnostique").expect("navigateur requis");
    let mut n = Navigateur::lancer(&binaire);
    assert!(n.commande("Browser.getVersion", json!({}))["product"].as_str().is_some_and(|v| v.contains("Chrome")));
}

/// **Un composant à prévisualiser**, rangé dans le dossier du manifeste : un
/// faux React en CommonJS (le magasin n'a pas de vrai React hors réseau) dont
/// `react-dom/client` rend vraiment dans le DOM, et deux composants TSX, `Fiche`
/// qui importe `Bouton` et tient un `useState`.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
fn ranger_un_composant(dossier: &std::path::Path, paquets: &std::path::Path) {
    let paquet = |nom: &str, pj: Value, fichiers: &[(&str, &str)]| -> PathBuf {
        let d = paquets.join(nom);
        for (chemin, texte) in fichiers {
            let f = d.join(chemin);
            std::fs::create_dir_all(f.parent().unwrap()).unwrap();
            std::fs::write(f, texte).unwrap();
        }
        std::fs::write(d.join("package.json"), pj.to_string()).unwrap();
        d
    };
    let react = paquet(
        "react",
        json!({ "name": "react", "version": "19.2.0", "exports": { ".": "./index.js", "./jsx-dev-runtime": "./jsx.js", "./jsx-runtime": "./jsx.js" } }),
        &[
            ("index.js", "exports.useState = function (v) { return [v, function () {}]; }; exports.createElement = function (type, props) { return { type: type, props: props || {} }; };"),
            ("jsx.js", "require('react'); exports.jsxDEV = function (type, props) { return { type: type, props: props || {} }; }; exports.jsx = exports.jsxDEV; exports.jsxs = exports.jsxDEV; exports.Fragment = 'F';"),
        ],
    );
    let dom = paquet(
        "react-dom",
        json!({ "name": "react-dom", "version": "19.2.0", "exports": { ".": "./index.js", "./client": "./client.js" }, "dependencies": { "react": "19.2.0" } }),
        &[
            ("index.js", "module.exports = {};"),
            ("client.js", "require('react');
function noeud(e) {
  if (e === null || e === undefined || e === false) return document.createTextNode('');
  if (typeof e !== 'object') return document.createTextNode(String(e));
  if (Array.isArray(e)) { var f = document.createDocumentFragment(); e.forEach(function (x) { f.append(noeud(x)); }); return f; }
  if (typeof e.type === 'function') return noeud(e.type(e.props));
  var el = e.type === 'F' ? document.createDocumentFragment() : document.createElement(e.type);
  if (e.props.className) el.className = e.props.className;
  var enfants = e.props.children;
  (Array.isArray(enfants) ? enfants : [enfants]).forEach(function (x) { el.append(noeud(x)); });
  return el;
}
exports.createRoot = function (racine) { return { render: function (e) { racine.replaceChildren(noeud(e)); } }; };"),
        ],
    );
    crate::components::add_lib(dossier, &react).unwrap();
    crate::components::add_lib(dossier, &dom).unwrap();
    let composants = dossier.join("components");
    std::fs::create_dir_all(&composants).unwrap();
    for (nom, fichier, source) in [
        ("Bouton", "bouton.tsx", "export function Bouton({ libelle }: { libelle: string }) { return <button>{libelle}</button>; }\n"),
        (
            "Fiche",
            "fiche.tsx",
            "import { useState } from \"react\";\nimport { Bouton } from \"./bouton\";\nexport function Fiche({ titre }: { titre: string }) {\n  const [n] = useState(3);\n  return <div className=\"fiche\"><h2>{titre}</h2><span>{n}</span><Bouton libelle=\"ok\" /></div>;\n}\n",
        ),
    ] {
        std::fs::write(composants.join(fichier), source).unwrap();
        std::fs::write(
            composants.join(format!("{}{}", fichier.split('.').next().unwrap(), crate::components::SUFFIX)),
            json!({ "name": nom, "source": fichier, "libs": { "react": "19.2.0" } }).to_string(),
        )
        .unwrap();
    }
}

/// **Les vues de l'IDE, rendues** : l'accueil, l'arbre, un fichier, un symbole,
/// la recherche et le graphe, chacune avec zéro erreur à la console et son
/// contenu attendu ; puis la vue d'un fichier se modifie et s'enregistre, et le
/// disque porte le texte tapé.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn les_vues_de_l_ide_se_rendent_dans_un_vrai_navigateur() {
    let Some(binaire) = navigateur_ou_saut("les_vues_de_l_ide_se_rendent_dans_un_vrai_navigateur") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::write(arbre.join("main.rs"), "fn main() {\n    depart();\n}\n\nfn depart() {\n    arrivee();\n}\n").unwrap();
    std::fs::write(arbre.join("src/arrivee.rs"), "pub fn arrivee() {\n    let _ = 1;\n}\n").unwrap();
    // Un scope dans un autre, pour le plan du fichier (outline) : la méthode sous son impl.
    std::fs::write(arbre.join("src/compteur.rs"), "pub struct Compteur;\n\nimpl Compteur {\n    pub fn inc(&self) {}\n}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    ranger_un_composant(manifeste.parent().unwrap(), &d.path().join("paquets"));
    let manifeste = manifeste.to_string_lossy().to_string();

    let (adresse, fil) = super::tests::hote_garde("j");
    let appeler = |nom: &str, args: Value| -> Value {
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/call"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste, "name": nom, "arguments": args }).to_string())
            .unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    // Le premier appel ouvre le backend et lance l'index (en plein texte seul
    // sans service d'embarquement : les vecteurs restent en dette) ; on attend
    // les définitions de `depart` pour que le symbole et le graphe aient de
    // quoi se montrer.
    let index = appeler("index", json!({ "confirm": true }));
    assert_eq!(index["ok"], true, "{index}");
    // La sortie d'`usages` porte son propre `result` (et un `status` quand
    // il n'y a pas d'index) : un cran sous la réponse du graphe.
    let debut = Instant::now();
    loop {
        let u = appeler("usages", json!({ "name": "depart", "format": "json" }));
        if u["ok"] == true && u["result"]["result"]["result"]["definitions"].as_array().is_some_and(|d| !d.is_empty()) {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(60), "depart n'est pas indexé en 60 s : {u}");
        std::thread::sleep(Duration::from_millis(200));
    }
    let etat: Value = {
        let mut r = crate::daemon::agent_de_temoin()
            .get(format!("http://{adresse}/ide/etat"))
            .header("Cookie", "rag3weaver_ide=j")
            .call()
            .unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état : {etat}"))["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut n = Navigateur::lancer(&binaire);
    let racine = format!("http://{adresse}");
    // L'entrée par le jeton pose le cookie, et mène à l'accueil.
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), &format!("document.querySelector('#vue a[href=\"/ide/code/{id}/arbre/\"]')"));
    let vues: &[(&str, String, &str)] = &[
        ("l'accueil", format!("{racine}/ide/"), "document.querySelector('#vue h1')?.textContent === 'Projets'"),
        (
            "l'arbre",
            format!("{racine}/ide/code/{id}/arbre/"),
            "[...document.querySelectorAll('#vue li a')].map(a => a.textContent).join(',') === 'src/,main.rs'",
        ),
        (
            "un fichier",
            format!("{racine}/ide/code/{id}/fichier/main.rs"),
            "document.querySelector('#L5')?.innerText.includes('fn depart()') && document.querySelector('#vue a.id[href$=\"/symbole/arrivee\"]') && [...document.querySelectorAll('#vue aside a')].some(a => a.textContent === 'depart')",
        ),
        (
            "le plan d'un fichier",
            format!("{racine}/ide/code/{id}/fichier/src/compteur.rs"),
            // Le plan d'outline en json : `inc` sous son impl (une profondeur), vers sa ligne et
            // son symbole, et la provenance que l'outil dit.
            r##"(() => { const d = [...document.querySelectorAll('#plan .scope')].find(s => s.querySelector('a')?.textContent === 'inc'); return d && d.style.getPropertyValue('--profondeur').trim() === '1' && d.querySelector('a[href="#L4"]') && d.querySelector('a[href$="/symbole/inc"]') && document.querySelector('#plan-provenance')?.textContent.includes('pas par un compilateur'); })()"##,
        ),
        (
            "un symbole",
            format!("{racine}/ide/code/{id}/symbole/depart"),
            "[...document.querySelectorAll('#vue h2')].some(h => h.textContent === 'Définitions (1)') && document.querySelector('#vue a[href$=\"/fichier/main.rs#L5\"]')",
        ),
        (
            // La recherche dit ce qu'elle sait (pièce 3, docs/12-octobre-2026-recherche/06) :
            // le score et les scores par signal de chaque résultat, l'état de l'index en
            // tête, et la case « reclasser ». Le repli dense n'est pas exigé ici : il dépend
            // du service d'embarquement de l'environnement (vu le 25 octobre : la passe le
            // pose, et l'index avait ses vecteurs).
            "la recherche",
            format!("{racine}/ide/code/{id}/recherche?q=arrivee"),
            "[...document.querySelectorAll('#vue .resultat a')].some(a => a.textContent.startsWith('src/arrivee.rs')) && document.querySelector('#vue .resultat .score') && document.querySelector('#vue .resultat .signaux') && document.querySelector('#recherche-etat') && document.querySelector('#reclasser') && !document.querySelector('#reclasser').checked",
        ),
        (
            // Reclasser sans relecteur configuré : la page le dit en pied (les avertissements),
            // la case est cochée. Aucun relecteur n'est déclaré ici, quel que soit
            // l'environnement.
            "la recherche à reclasser",
            format!("{racine}/ide/code/{id}/recherche?q=arrivee&reclasser=1"),
            "document.querySelector('#reclasser')?.checked && document.querySelector('#vue .avertissements')?.textContent.includes('aucun reranker configuré')",
        ),
        (
            // La vue des bilans (page 08, vue 6) sur un backend qui ne déclare pas
            // `bilans` : elle le dit, sans alerte ni erreur.
            "les bilans",
            format!("{racine}/ide/code/{id}/bilans"),
            "document.querySelector('#root #vue #bilans-absents')",
        ),
        (
            "la liste des graphes",
            format!("{racine}/ide/code/{id}/dag/"),
            "[...document.querySelectorAll('#vue li a')].some(a => a.textContent === 'usages')",
        ),
        (
            "le DAG d'un outil",
            format!("{racine}/ide/code/{id}/dag/tool/usages"),
            "document.querySelectorAll('#vue svg g.etape').length >= 1 && document.querySelector('#dag-etat')",
        ),
        (
            "le graphe",
            format!("{racine}/ide/code/{id}/graphe/depart"),
            "document.querySelectorAll('#vue svg g.noeud').length >= 2 && document.querySelector('#vue svg g.noeud.centre')?.textContent.includes('depart')",
        ),
    ];
    // L'aperçu d'un composant (marche 3, lot 3) : le registre, les modules, le
    // rendu dans le DOM, avec ses props prises à l'URL.
    let vues = [
        vues,
        &[(
            "l'aperçu d'un composant",
            format!("{racine}/ide/apercu/{id}/Fiche?props=%7B%22titre%22%3A%22Bonjour%22%7D"),
            "document.querySelector('#racine .fiche h2')?.textContent === 'Bonjour' && document.querySelector('#racine .fiche span')?.textContent === '3' && document.querySelector('#racine .fiche button')?.textContent === 'ok' && !document.querySelector('pre.erreur')",
        )],
    ]
    .concat();
    for (quoi, url, attendu) in &vues {
        n.aller(url, attendu);
        let alertes = n.evaluer("[...document.querySelectorAll('.alerte')].map(e => e.textContent)");
        assert_eq!(alertes, json!([]), "{quoi} montre une alerte");
        assert!(n.erreurs.is_empty(), "{quoi} : erreurs à la console : {:#?}", n.erreurs);
    }

    // L'édition (B1, page 05 §4), dans CodeMirror : Modifier, tout sélectionner et
    // taper au clavier, Ctrl-S ; le disque porte le texte tapé.
    // L'édition est portée (page 08, vue 3b) : « Modifier » de la vue neuve ouvre
    // CodeMirror dans la même page.
    n.aller(&format!("{racine}/ide/code/{id}/fichier/main.rs"), "document.querySelector('#L1')");
    n.evaluer("[...document.querySelectorAll('button')].find(b => b.textContent === 'Modifier').click()");
    n.attendre("document.querySelector('.edition .cm-content')?.innerText.includes('fn depart()')", "l'éditeur CodeMirror");
    let avis = |texte: &str| format!("document.querySelector('.barre .note')?.textContent === {}", json!(texte));
    let neuf = "fn main() {\n    depart();\n}\n\nfn depart() {}\n";
    n.evaluer("document.querySelector('.edition .cm-content').focus()");
    n.touche("a", "KeyA", 65, 2);
    n.commande("Input.insertText", json!({ "text": neuf }));
    n.attendre(&avis("modifié, non enregistré"), "l'avis de modification");
    n.touche("s", "KeyS", 83, 2);
    n.attendre(&avis("enregistré"), "l'enregistrement par Ctrl-S");
    assert_eq!(std::fs::read_to_string(arbre.join("main.rs")).unwrap(), neuf);

    // Le tampon n'est jamais remplacé : on tape encore, le fichier change sur le
    // disque (un autre éditeur) ; la page le dit et garde le tampon. Ctrl-S montre
    // la différence sans rien écrire ; « garder ma version » écrit le tampon.
    n.touche("End", "End", 35, 2);
    n.commande("Input.insertText", json!({ "text": "// tampon\n" }));
    n.attendre(&avis("modifié, non enregistré"), "la seconde modification");
    let disque = "fn main() {}\n// disque\n";
    std::fs::write(arbre.join("main.rs"), disque).unwrap();
    n.attendre("document.querySelector('.barre .note')?.textContent.startsWith('changé sur le disque')", "l'avis du changement sur le disque");
    n.attendre("document.querySelector('.edition .cm-content')?.innerText.includes('// tampon')", "le tampon gardé");
    n.touche("s", "KeyS", 83, 2);
    n.attendre("document.querySelector('.diff .moins') && document.querySelector('.diff .plus')", "la différence disque → tampon");
    assert_eq!(std::fs::read_to_string(arbre.join("main.rs")).unwrap(), disque, "rien n'est écrit sur un fichier changé");
    n.evaluer("[...document.querySelectorAll('button')].find(b => b.textContent.startsWith('Garder ma version')).click()");
    n.attendre(&avis("enregistré"), "l'écriture en connaissance de cause");
    assert_eq!(std::fs::read_to_string(arbre.join("main.rs")).unwrap(), format!("{neuf}// tampon\n"));
    assert!(n.erreurs.is_empty(), "l'édition : erreurs à la console : {:#?}", n.erreurs);

    // Le DAG vivant (C2) : la page montre le graphe de `usages` ; un appel de
    // l'outil s'annonce par sa cible, et ses nœuds s'allument à leur NodeRun.
    n.aller(
        &format!("{racine}/ide/code/{id}/dag/tool/usages"),
        "document.querySelectorAll('#vue svg g.etape').length >= 1 && document.getElementById('lien')?.textContent === 'flux : ouvert'",
    );
    let u = appeler("usages", json!({ "name": "depart", "format": "json" }));
    assert_eq!(u["ok"], true, "{u}");
    n.attendre(
        "document.querySelector('#dag-etat')?.textContent.includes(': fini en') \
         && document.querySelectorAll('#vue g.etape.passe').length >= 1 \
         && document.querySelectorAll('#vue g.etape.echec').length === 0",
        "le DAG allumé par le run de l'outil",
    );
    assert!(n.erreurs.is_empty(), "le DAG vivant : erreurs à la console : {:#?}", n.erreurs);

    // Les réactions ((b)) : la vue liste `reindex_on_change` ; un fichier
    // réécrit sur le disque est vu par la montre, et le run de la réaction
    // s'inscrit dans les runs récents, finit, et dit ce qu'il a écrit.
    n.aller(
        &format!("{racine}/ide/code/{id}/reactions/"),
        "[...document.querySelectorAll('#vue li a')].some(a => a.textContent === 'reindex_on_change') && document.getElementById('lien')?.textContent === 'flux : ouvert'",
    );
    std::fs::write(arbre.join("src/arrivee.rs"), "pub fn arrivee() {\n    let _ = 2;\n}\n").unwrap();
    n.attendre(
        "document.querySelector('#montre-vue')?.textContent.includes('src/arrivee.rs') \
         && [...document.querySelectorAll('#runs-recents tr[data-reaction=\"reindex_on_change\"] td.fin')].some(t => t.textContent.startsWith('fini'))",
        "la montre et le run de la réaction, vus dans la vue des réactions",
    );
    // Ce que le run a écrit, sous son run : la ré-indexation du fichier publie
    // sur `catalog` des écritures qui portent le run de la réaction (la pièce
    // 1 de la mémoire), et la vue les range sous lui.
    n.attendre(
        "[...document.querySelectorAll('#runs-recents tr[data-reaction=\"reindex_on_change\"]')].some(tr => tr.querySelector('td.fin')?.textContent.startsWith('fini') && tr.querySelector('td.ecrit li[data-entity]'))",
        "ce que le run de la réaction a écrit, rangé sous lui",
    );
    let ecrit = n.evaluer("[...document.querySelectorAll('#runs-recents td.ecrit li')].map(li => li.textContent)");
    eprintln!("le run de reindex_on_change a écrit : {ecrit}");
    assert!(n.erreurs.is_empty(), "la vue des réactions : erreurs à la console : {:#?}", n.erreurs);

    // **Arrêter un run depuis la page** (C4). Un outil lent — `wait_output` sur
    // un journal où rien ne viendra, une minute d'attente — appelé comme le
    // ferait un agent ; son DAG vivant montre le run en cours et le bouton
    // Arrêter. Le clic l'arrête par le même chemin que tout run : le run finit
    // arrêté dans l'IDE, l'appel rend « Arrêté », aucun nœud n'est en échec.
    n.aller(
        &format!("{racine}/ide/code/{id}/dag/tool/wait_output"),
        "document.querySelectorAll('#vue svg g.etape').length >= 1 && document.getElementById('lien')?.textContent === 'flux : ouvert'",
    );
    let journal = crate::dataflow::run_nodes::dossier_journaux().join(format!("temoin-c4-{}.log", std::process::id()));
    let lent = {
        let (adresse, manifeste, journal) = (adresse.clone(), manifeste.clone(), journal.to_string_lossy().to_string());
        std::thread::spawn(move || -> Value {
            let mut r = crate::daemon::agent_de_temoin()
                .post(format!("http://{adresse}/ide/call"))
                .header("Cookie", "rag3weaver_ide=j")
                .header("content-type", "application/json")
                .send(json!({ "manifest": manifeste, "name": "wait_output", "arguments": { "journal": journal, "pattern": "jamais", "timeout_s": 60 } }).to_string())
                .unwrap();
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        })
    };
    n.attendre(
        "document.querySelector('#dag-etat')?.textContent.endsWith(': en cours') && !document.querySelector('#arreter-run').hidden",
        "le run lent en cours, et le bouton Arrêter",
    );
    let debut = Instant::now();
    n.evaluer("document.querySelector('#arreter-run').click()");
    n.attendre("document.querySelector('#dag-etat')?.textContent.includes(\"arrêté dans l'IDE\")", "le run arrêté dans l'IDE");
    let rendu = lent.join().unwrap();
    assert!(debut.elapsed() < Duration::from_secs(20), "l'arrêt a pris {:?}", debut.elapsed());
    assert_eq!(rendu["ok"], true, "{rendu}");
    assert!(rendu.to_string().contains("Arrêté"), "l'appel dit qu'il a été arrêté : {rendu}");
    assert_eq!(n.evaluer("document.querySelectorAll('#vue g.etape.echec').length"), json!(0), "un arrêt n'est pas un échec");
    assert!(n.evaluer("document.querySelector('#arreter-run').hidden") == json!(true), "le bouton reste après la fin");

    // Arrêter un run déjà fini : un refus nommé, et rien ne bouge.
    let etat = n.evaluer("document.querySelector('#dag-etat').textContent");
    let run = etat.as_str().unwrap().strip_prefix("run ").and_then(|r| r.split(' ').next()).unwrap().to_string();
    let refus: Value = {
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/runs/arreter"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "backend": id, "run": run }).to_string())
            .unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    assert_eq!(refus["ok"], false, "{refus}");
    assert!(refus["error"].as_str().unwrap().contains(&format!("aucun run « {run} » en vol")), "{refus}");
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(n.evaluer("document.querySelector('#dag-etat').textContent"), etat, "un refus a fait bouger la page");
    assert!(n.erreurs.is_empty(), "l'arrêt depuis la page : erreurs à la console : {:#?}", n.erreurs);

    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **La marge d'un fichier sans l'outil outline** (G, 25 octobre 2026) : le
/// manifeste de code de Lucie n'expose pas `outline`, et la marge « Dans ce
/// fichier » restait vide sans rien dire. Sur un manifeste qui retire `outline`,
/// la marge montre encore les scopes du fichier (ceux que `read_file` rend), et
/// dit pourquoi le plan d'outline manque.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn la_marge_d_un_fichier_se_rend_sans_l_outil_outline() {
    let Some(binaire) = navigateur_ou_saut("la_marge_d_un_fichier_se_rend_sans_l_outil_outline") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::write(arbre.join("src/compteur.rs"), "pub struct Compteur;\n\nimpl Compteur {\n    pub fn inc(&self) {}\n}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    // Le manifeste de Lucie : onze outils, pas outline.
    assert!(m["tools"].as_object_mut().unwrap().remove("outline").is_some(), "le gabarit expose outline");
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let manifeste = manifeste.to_string_lossy().to_string();

    let (adresse, fil) = super::tests::hote_garde("j");
    let appeler = |nom: &str, args: Value| -> Value {
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/call"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste, "name": nom, "arguments": args }).to_string())
            .unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let index = appeler("index", json!({ "confirm": true }));
    assert_eq!(index["ok"], true, "{index}");
    let debut = Instant::now();
    loop {
        let lu = appeler("read_file", json!({ "path": "src/compteur.rs", "format": "json" }));
        if lu["ok"] == true && lu["result"]["result"]["scopes"].as_array().is_some_and(|s| s.iter().any(|x| x["name"] == "inc")) {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(60), "inc n'est pas indexé en 60 s : {lu}");
        std::thread::sleep(Duration::from_millis(200));
    }
    let refus = appeler("outline", json!({ "path": "src/compteur.rs", "format": "json" }));
    assert_eq!(refus["ok"], false, "outline n'est pas exposé par ce manifeste : {refus}");
    let etat: Value = {
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état : {etat}"))["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut n = Navigateur::lancer(&binaire);
    let racine = format!("http://{adresse}");
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), &format!("document.querySelector('#vue a[href=\"/ide/code/{id}/arbre/\"]')"));
    // La marge : les scopes du fichier, vers leur ligne et leur symbole, et le
    // repli dit pourquoi le plan d'outline manque.
    n.aller(
        &format!("{racine}/ide/code/{id}/fichier/src/compteur.rs"),
        r##"(() => { const d = [...document.querySelectorAll('#plan .scope')].find(s => s.querySelector('a')?.textContent === 'inc'); return d && d.querySelector('a[href="#L4"]') && d.querySelector('a[href$="/symbole/inc"]') && document.querySelector('#plan-repli')?.textContent.includes('outline'); })()"##,
    );
    let alertes = n.evaluer("[...document.querySelectorAll('.alerte')].map(e => e.textContent)");
    assert_eq!(alertes, json!([]), "la marge sans outline montre une alerte");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);

    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **Chercher sans dossier** (Lucie, 7 novembre 2026 : « impossible de chercher sans
/// d'abord explorer explicitement un dossier ») : depuis l'accueil, backend ouvert et
/// aucun dossier exploré, une requête tapée rend des résultats de tout l'index ; depuis
/// l'arbre d'un dossier, la saisie porte ce dossier en filtre (`scope` de `search_code`),
/// les résultats s'y bornent, et un clic sur la pastille l'efface : la même question
/// revient sur tout l'index.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn la_recherche_se_tape_depuis_l_accueil_et_le_dossier_n_est_qu_un_filtre() {
    let Some(binaire) = navigateur_ou_saut("la_recherche_se_tape_depuis_l_accueil_et_le_dossier_n_est_qu_un_filtre") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::create_dir_all(arbre.join("outils")).unwrap();
    // Le même mot dans deux dossiers : le filtre se voit au nombre de fichiers rendus.
    std::fs::write(arbre.join("src/arrivee.rs"), "pub fn arrivee() {\n    let _ = 1;\n}\n").unwrap();
    std::fs::write(arbre.join("outils/relais.rs"), "pub fn relais() {\n    arrivee();\n}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let manifeste = manifeste.to_string_lossy().to_string();

    let (adresse, fil) = super::tests::hote_garde("j");
    let appeler = |nom: &str, args: Value| -> Value {
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/call"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste, "name": nom, "arguments": args }).to_string())
            .unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    // Le premier appel ouvre le backend et lance l'index ; on attend que la recherche
    // trouve le mot dans les deux fichiers.
    let index = appeler("index", json!({ "confirm": true }));
    assert_eq!(index["ok"], true, "{index}");
    let debut = Instant::now();
    loop {
        let r = appeler("search_code", json!({ "query": "arrivee", "options": { "limit": 30 } }));
        let texte = r.to_string();
        if r["ok"] == true && texte.contains("src/arrivee.rs") && texte.contains("outils/relais.rs") {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(60), "arrivee n'est pas trouvé dans les deux fichiers en 60 s : {r}");
        std::thread::sleep(Duration::from_millis(200));
    }
    let etat: Value = {
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état : {etat}"))["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut n = Navigateur::lancer(&binaire);
    let racine = format!("http://{adresse}");
    // Les fichiers des résultats rendus, et le dossier du filtre (vide sans filtre).
    let fichiers = "[...new Set([...document.querySelectorAll('#vue .resultat a.font-mono')].map(a => a.textContent.split(':')[0]))].sort().join(',')";
    let pastille = "document.querySelector('#chercher-dossier')?.dataset.dossier ?? ''";
    let taper = |n: &mut Navigateur, q: &str| {
        n.evaluer("document.querySelector('#chercher input[name=q]').focus()");
        n.commande("Input.insertText", json!({ "text": q }));
        n.evaluer("document.querySelector('#chercher').requestSubmit()");
    };

    // L'accueil : la saisie est là, sans dossier, avant tout arbre exploré.
    // The repository's search lives in its panel on the home (29 November 2026: the left zone lists the projects; a
    // click on a repository opens its panel, its search, links and worktrees).
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), &format!("document.querySelector('#vue .depot[data-backend=\"{id}\"] [data-repo]')"));
    n.cliquer(&format!("#vue .depot[data-backend=\"{id}\"] [data-repo]"));
    n.attendre("document.querySelector('#chercher input[name=q]') && !document.querySelector('#chercher-dossier')", "la saisie de l'accueil");
    taper(&mut n, "arrivee");
    n.attendre(&format!("location.pathname.endsWith('/recherche') && document.querySelector('#recherche-etat') && {fichiers} === 'outils/relais.rs,src/arrivee.rs'"), "les résultats de tout l'index depuis l'accueil");
    assert_eq!(n.evaluer(pastille), json!(""), "la recherche de l'accueil porte un dossier");
    assert_eq!(n.evaluer("new URLSearchParams(location.search).get('dossier')"), Value::Null);

    // L'arbre d'un dossier : la saisie le porte en filtre, et les résultats s'y bornent.
    n.aller(&format!("{racine}/ide/code/{id}/arbre/src/"), "document.querySelector('#chercher-dossier')");
    assert_eq!(n.evaluer(pastille), json!("src/"));
    taper(&mut n, "arrivee");
    n.attendre(&format!("location.pathname.endsWith('/recherche') && document.querySelector('#recherche-etat') && {fichiers} === 'src/arrivee.rs'"), "les résultats bornés à src/");
    assert_eq!(n.evaluer(pastille), json!("src/"), "la vue recherche ne montre pas le filtre");

    // Un clic sur la pastille : la même question, sur tout l'index.
    n.evaluer("window.__temoin_ancien = true; document.querySelector('#chercher-dossier button').click()");
    n.attendre(&format!("!window.__temoin_ancien && document.querySelector('#recherche-etat') && {fichiers} === 'outils/relais.rs,src/arrivee.rs'"), "les résultats de tout l'index après l'effacement du filtre");
    assert_eq!(n.evaluer(pastille), json!(""));
    assert_eq!(n.evaluer("new URLSearchParams(location.search).get('q')"), json!("arrivee"));

    let alertes = n.evaluer("[...document.querySelectorAll('.alerte')].map(e => e.textContent)");
    assert_eq!(alertes, json!([]), "la recherche montre une alerte");
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);

    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **L'entrée par un lien venu d'ailleurs** (Lucie, 25 octobre 2026) : l'URL de
/// `rag3weaver-backend ide` cliquée depuis une autre application. Une page d'une
/// autre origine porte le lien ; au premier clic, la redirection vers `/ide/`
/// porte le cookie et l'accueil se rend — pas de « bad token », pas de F5.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn l_entree_par_un_lien_venu_d_ailleurs_ouvre_la_page_au_premier_clic() {
    let Some(binaire) = navigateur_ou_saut("l_entree_par_un_lien_venu_d_ailleurs_ouvre_la_page_au_premier_clic") else {
        return;
    };
    let (adresse, fil) = super::tests::hote_garde("j");
    let racine = format!("http://{adresse}");
    let mut n = Navigateur::lancer(&binaire);
    // Une page d'une autre origine (opaque) qui porte le lien d'entrée : le clic
    // est une navigation venue d'ailleurs, comme depuis un terminal ou un chat.
    let ailleurs = format!("data:text/html,<a id=\"entree\" href=\"{racine}/ide/entrer?jeton=j\">entrer</a>");
    n.aller(&ailleurs, "document.querySelector('#entree')");
    n.evaluer("document.querySelector('#entree').click()");
    // L'accueil d'un hôte sans backend dit qu'il n'en sert aucun : la page s'est
    // rendue avec le cookie (un 403 bad token n'aurait ni #vue ni ce texte).
    n.attendre(
        "location.pathname === '/ide/' && (document.querySelector('#vue h1')?.textContent === 'Projets' || document.querySelector('#vue')?.textContent.includes('aucun dépôt'))",
        "l'accueil au premier clic",
    );
    assert!(n.erreurs.is_empty(), "l'entrée par un lien externe : erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **Le cadre de l'IDE en React** (page 08, vue 1) : l'accueil se rend depuis le
/// bundle embarqué, le flux s'ouvre, et le mode sombre suit le bouton de
/// l'en-tête — un témoin par mode : la classe `dark` sur `<html>` et la couleur
/// de fond qui change avec elle, le choix gardé au rechargement, sans erreur à
/// la console.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn le_cadre_de_l_ide_se_rend_dans_les_deux_modes() {
    let Some(binaire) = navigateur_ou_saut("le_cadre_de_l_ide_se_rend_dans_les_deux_modes") else {
        return;
    };
    let (adresse, fil) = super::tests::hote_garde("j");
    let racine = format!("http://{adresse}");
    let mut n = Navigateur::lancer(&binaire);
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), "document.querySelector('#root #vue') && document.querySelector('#entete #theme') && document.querySelector('#lien')?.dataset.flux === 'ouvert'");
    let fond = |n: &mut Navigateur| n.evaluer("getComputedStyle(document.body).backgroundColor");
    let sombre_avant = n.evaluer("document.documentElement.classList.contains('dark')").as_bool().unwrap();
    let fond_avant = fond(&mut n);
    n.evaluer("document.querySelector('#theme').click()");
    n.attendre(&format!("document.documentElement.classList.contains('dark') === {}", !sombre_avant), "le mode bascule au clic");
    let fond_apres = fond(&mut n);
    assert_ne!(fond_avant, fond_apres, "la couleur de fond suit le mode");
    assert_eq!(n.evaluer("localStorage.getItem('ide-theme')"), json!(if sombre_avant { "light" } else { "dark" }), "le choix est gardé");
    // Rechargée, la page garde le choix avant le premier rendu.
    n.aller(&format!("{racine}/ide/"), "document.querySelector('#root #vue')");
    assert_eq!(n.evaluer("document.documentElement.classList.contains('dark')"), json!(!sombre_avant), "le mode choisi tient au rechargement");
    assert!(n.erreurs.is_empty(), "le cadre : erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **L'IDE d'un vrai hôte, en lecture seule** (19 octobre 2026) : le même
/// parcours que [`les_vues_de_l_ide_se_rendent_dans_un_vrai_navigateur`],
/// contre un hôte en service et l'un de ses backends de code, sans rien
/// éditer. Le fichier et le symbole se choisissent seuls : un fichier indexé,
/// pas modifié depuis l'index, et l'un de ses scopes.
///
/// Ignoré par défaut ; se joue par
/// `RAG3WEAVER_TEMOIN_HOTE=127.0.0.1:7970 RAG3WEAVER_TEMOIN_MANIFESTE=<backend.json> cargo test --lib --features navigateur -- --ignored l_ide_d_un_vrai_hote`.
/// Le jeton est lu dans `RAG3WEAVER_TEMOIN_JETON_FICHIER` (par défaut
/// `~/.local/share/rag3weaver/daemon.token`), jamais écrit nulle part.
#[test]
#[ignore = "contre un hôte en service : RAG3WEAVER_TEMOIN_HOTE et RAG3WEAVER_TEMOIN_MANIFESTE"]
fn l_ide_d_un_vrai_hote_se_rend_en_lecture_seule() {
    let nom = "l_ide_d_un_vrai_hote_se_rend_en_lecture_seule";
    let (Ok(adresse), Ok(manifeste)) = (std::env::var("RAG3WEAVER_TEMOIN_HOTE"), std::env::var("RAG3WEAVER_TEMOIN_MANIFESTE")) else {
        eprintln!("SAUTÉ {nom} : RAG3WEAVER_TEMOIN_HOTE et RAG3WEAVER_TEMOIN_MANIFESTE manquent");
        return;
    };
    let Some(binaire) = navigateur_ou_saut(nom) else { return };
    let fichier_jeton = std::env::var_os("RAG3WEAVER_TEMOIN_JETON_FICHIER")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap()).join(".local/share/rag3weaver/daemon.token"));
    let jeton = std::fs::read_to_string(&fichier_jeton).unwrap_or_else(|e| panic!("{} : {e}", fichier_jeton.display())).trim().to_string();
    let cookie = format!("rag3weaver_ide={jeton}");
    let appeler = |outil: &str, args: Value| -> Value {
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/call"))
            .header("Cookie", &cookie)
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste, "name": outil, "arguments": args }).to_string())
            .unwrap();
        let v: Value = serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap();
        assert_eq!(v["ok"], true, "{outil} : {v}");
        // La sortie de l'outil, sous l'enveloppe d'une lecture du catalogue s'il y en a une.
        let s = v["result"]["result"].clone();
        if s.get("status").is_some() && s.get("result").is_some() && s.as_object().is_some_and(|o| o.len() == 2) {
            s["result"].clone()
        } else {
            s
        }
    };
    // Le fichier : un fichier de code indexé, pas modifié depuis l'index, de quelques dizaines de
    // lignes, sous src/ de préférence ; le premier dont un scope de code porte un nom d'identifiant.
    let liste = appeler("list_files", json!({ "path_prefix": "", "depth": "all", "limit": 20000, "format": "json" }));
    let entrees = liste["entries"].as_array().unwrap_or_else(|| panic!("list_files : {liste}"));
    const CODE: &[&str] = &[".rs", ".cpp", ".h", ".hpp", ".cc", ".py", ".ts", ".tsx", ".js", ".go", ".java"];
    let bon = |e: &&Value| {
        e["indexed"] != false
            && e["stale"] != true
            && e["lines"].as_u64().is_none_or(|n| (30..2000).contains(&n))
            && e["path"].as_str().is_some_and(|p| CODE.iter().any(|x| p.ends_with(x)))
    };
    let mut candidats: Vec<&Value> = entrees.iter().filter(bon).collect();
    candidats.sort_by_key(|e| !e["path"].as_str().is_some_and(|p| p.starts_with("src/")));
    let (fichier, symbole) = candidats
        .iter()
        .take(40)
        .find_map(|e| {
            let chemin = e["path"].as_str()?.to_string();
            let lu = appeler("read_file", json!({ "path": chemin, "limit": 2000, "format": "json" }));
            let nom = lu["scopes"].as_array()?.iter().find_map(|x| {
                let n = x["name"].as_str()?;
                (x["scope_type"] != "texte_brut" && n.len() >= 4 && n.chars().all(|c| c.is_alphanumeric() || c == '_')).then(|| n.to_string())
            })?;
            Some((chemin, nom))
        })
        .unwrap_or_else(|| panic!("aucun fichier de code indexé, à jour et nommé parmi {} ({} candidats)", entrees.len(), candidats.len()));
    eprintln!("{nom} : {fichier}, symbole {symbole}");
    let etat: Value = {
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", &cookie).call().unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état de l'hôte"))["id"]
        .as_str()
        .unwrap()
        .to_string();

    let mut n = Navigateur::lancer(&binaire);
    let racine = format!("http://{adresse}");
    n.aller(&format!("{racine}/ide/entrer?jeton={jeton}"), &format!("document.querySelector('#vue a[href=\"/ide/code/{id}/arbre/\"]')"));
    let fichier_url: String = fichier.split('/').map(|p| p.replace('%', "%25").replace('#', "%23").replace('?', "%3F").replace(' ', "%20")).collect::<Vec<_>>().join("/");
    let vues: Vec<(&str, String, String)> = vec![
        ("l'accueil", format!("{racine}/ide/"), "document.querySelector('#vue h1')?.textContent === 'Projets'".into()),
        ("l'arbre", format!("{racine}/ide/code/{id}/arbre/"), "document.querySelectorAll('#vue li a').length > 0".into()),
        (
            "un fichier",
            format!("{racine}/ide/code/{id}/fichier/{fichier_url}"),
            format!("document.querySelector('#L1') && [...document.querySelectorAll('#vue aside a')].some(a => a.textContent === {})", json!(symbole)),
        ),
        (
            "un symbole",
            format!("{racine}/ide/code/{id}/symbole/{symbole}"),
            "[...document.querySelectorAll('#vue h2')].some(h => /^Définitions \\([1-9]/.test(h.textContent))".into(),
        ),
        ("la recherche", format!("{racine}/ide/code/{id}/recherche?q={symbole}"), "document.querySelectorAll('#vue .resultat').length > 0".into()),
        ("le graphe", format!("{racine}/ide/code/{id}/graphe/{symbole}"), "document.querySelector('#vue svg g.noeud.centre')".into()),
    ];
    for (quoi, url, attendu) in &vues {
        n.aller(url, attendu);
        let alertes = n.evaluer("[...document.querySelectorAll('.alerte')].map(e => e.textContent)");
        assert_eq!(alertes, json!([]), "{quoi} montre une alerte");
        assert!(n.erreurs.is_empty(), "{quoi} : erreurs à la console : {:#?}", n.erreurs);
        eprintln!("{nom} : {quoi} rendu");
    }
}

/// **Le premier appel d'un outil ne coûte pas une minute** (mesure de l'étape navigateur,
/// 13 novembre 2026, `docs/everything-declarative/13-11-2026/02-mesure-de-l-etape-navigateur.md`,
/// cause 2) : dans le témoin des vues, le premier `search_code` et le premier `impact`/`callees`
/// d'un backend prenaient 59 s à chaque jeu, même seuls, les suivants 250 ms ; c'est aussi ce
/// que voit l'atelier à chaque réouverture. Par l'hôte, sans navigateur, sans service
/// d'embarquement : chaque appel, le premier compris, et l'état de l'hôte que la page demande
/// à chaque vue, rendent en moins de 5 s.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[test]
fn le_premier_appel_d_un_outil_ne_coute_pas_une_minute() {
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::write(arbre.join("main.rs"), "fn main() {\n    depart();\n}\n\nfn depart() {\n    arrivee();\n}\n").unwrap();
    std::fs::write(arbre.join("src/arrivee.rs"), "pub fn arrivee() {\n    let _ = 1;\n}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let host = super::DaemonHost::new().with_background(std::sync::Arc::new(crate::dataflow::background::Registry::new()));
    let session = host.ide_session();
    let appeler = |nom: &str, args: Value| -> (Value, Duration) {
        let debut = Instant::now();
        let (_, r) = host.handle("POST", "/call", Some(&session), json!({ "manifest": manifeste, "name": nom, "arguments": args }).to_string().as_bytes());
        (r, debut.elapsed())
    };
    let (index, _) = appeler("index", json!({ "confirm": true }));
    assert_eq!(index["ok"], true, "{index}");
    let debut = Instant::now();
    loop {
        let (u, _) = appeler("usages", json!({ "name": "depart", "format": "json" }));
        if u["ok"] == true && u["result"]["result"]["result"]["definitions"].as_array().is_some_and(|d| !d.is_empty()) {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(60), "depart n'est pas indexé en 60 s : {u}");
        std::thread::sleep(Duration::from_millis(200));
    }
    let recherche = json!({ "query": "arrivee", "options": { "limit": 30, "highlights": "sparse" } });
    let mut temps = Vec::new();
    // L'état de l'hôte, que la page de l'IDE demande à chaque vue (`/ide/etat`).
    for _ in 0..2 {
        let debut = Instant::now();
        let (statut, _) = host.handle("GET", "/etat", None, &[]);
        assert_eq!(statut, 200);
        temps.push(("/etat", debut.elapsed()));
    }
    for (nom, args) in [
        ("search_code", recherche.clone()),
        ("search_code", recherche),
        ("impact", json!({ "name": "depart", "depth": 3, "format": "json" })),
        ("callees", json!({ "name": "depart", "depth": 3, "format": "json" })),
    ] {
        let (r, duree) = appeler(nom, args);
        assert_eq!(r["ok"], true, "{nom} : {r}");
        temps.push((nom, duree));
    }
    eprintln!("[premier appel] {temps:?}");
    for (nom, duree) in &temps {
        assert!(*duree < Duration::from_secs(5), "{nom} a pris {duree:?} ; tous : {temps:?}");
    }
}

/// **Plus de six vues de suite se rendent chacune en moins de 5 s** (mesure de l'étape navigateur,
/// 13 novembre 2026, cause 2 : `docs/everything-declarative/13-11-2026/02-mesure-de-l-etape-navigateur.md`).
/// Chaque vue chargée ouvre son flux (`/ide/flux`) ; le navigateur plafonne à six connexions
/// HTTP/1.1 par hôte. Quand les flux des vues quittées restent tenus, la septième vue attend une
/// minute qu'une connexion se libère, et l'IDE de Lucie avec elle après quelques rechargements.
/// Douze vues de suite, alternées : aucune n'attend.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn plus_de_six_vues_de_suite_se_rendent_chacune_en_moins_de_cinq_secondes() {
    let Some(binaire) = navigateur_ou_saut("plus_de_six_vues_de_suite_se_rendent_chacune_en_moins_de_cinq_secondes") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::write(arbre.join("main.rs"), "fn main() {\n    depart();\n}\n\nfn depart() {}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let manifeste = manifeste.to_string_lossy().to_string();
    let (adresse, _fil) = super::tests::hote_garde("j");
    let etat: Value = {
        let r = crate::daemon::agent_de_temoin()
            .post(format!("http://{adresse}/ide/call"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste, "name": "index", "arguments": { "confirm": true } }).to_string())
            .unwrap();
        assert_eq!(r.status(), 200);
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état : {etat}"))["id"]
        .as_str()
        .unwrap()
        .to_string();
    let mut n = Navigateur::lancer(&binaire);
    let racine = format!("http://{adresse}");
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), &format!("document.querySelector('#vue a[href=\"/ide/code/{id}/arbre/\"]')"));
    let mut temps = Vec::new();
    for i in 0..12 {
        let (url, condition) = if i % 2 == 0 {
            (format!("{racine}/ide/code/{id}/arbre/"), "document.querySelectorAll('#vue li a').length > 0".to_string())
        } else {
            (format!("{racine}/ide/"), "document.querySelector('#vue h1')?.textContent === 'Projets'".to_string())
        };
        let debut = Instant::now();
        n.aller(&url, &condition);
        temps.push(debut.elapsed());
    }
    eprintln!("[douze vues] {:?}", temps.iter().map(|t| t.as_millis()).collect::<Vec<_>>());
    for (i, t) in temps.iter().enumerate() {
        assert!(*t < Duration::from_secs(5), "la vue n°{} a attendu {t:?} ; toutes (ms) : {:?}", i + 1, temps.iter().map(|t| t.as_millis()).collect::<Vec<_>>());
    }
    assert!(n.erreurs.is_empty(), "console : {:?}", n.erreurs);
}


/// **Six onglets de l'IDE ouverts, une septième vue se rend en moins de 5 s** (Lucie, 13 novembre
/// 2026 : « oui, absolument », plusieurs onglets de l'IDE ouverts en même temps). Chaque page
/// tenait son flux (`/ide/flux`), une des six connexions HTTP/1.1 que le navigateur ouvre au plus
/// vers un même hôte : six onglets ouverts, et toute requête d'un septième attendait sans fin.
/// Un seul flux par navigateur, partagé par les onglets (`SharedWorker`), laisse les autres
/// connexions aux requêtes. `docs/everything-declarative/13-11-2026/02-mesure-de-l-etape-navigateur.md`.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn six_onglets_ouverts_laissent_une_septieme_vue_se_rendre() {
    let Some(binaire) = navigateur_ou_saut("six_onglets_ouverts_laissent_une_septieme_vue_se_rendre") else {
        return;
    };
    let d = tempfile::tempdir().unwrap();
    let (base, arbre) = (d.path().join("base"), d.path().join("arbre"));
    std::fs::create_dir_all(&base).unwrap();
    std::fs::create_dir_all(arbre.join("src")).unwrap();
    std::fs::write(arbre.join("main.rs"), "fn main() {\n    depart();\n}\n\nfn depart() {}\n").unwrap();
    let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
    let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &base).unwrap();
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
    m["workspace"]["root"] = json!(arbre.to_string_lossy());
    std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    let manifeste = manifeste.to_string_lossy().to_string();
    let (adresse, _fil) = super::tests::hote_garde("j");
    let r = crate::daemon::agent_de_temoin()
        .post(format!("http://{adresse}/ide/call"))
        .header("Cookie", "rag3weaver_ide=j")
        .header("content-type", "application/json")
        .send(json!({ "manifest": manifeste, "name": "index", "arguments": { "confirm": true } }).to_string())
        .unwrap();
    assert_eq!(r.status(), 200);
    let etat: Value = {
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
        serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
    };
    let id = etat["backends"]
        .as_array()
        .and_then(|b| b.iter().find(|b| b["manifest"] == manifeste.as_str()))
        .unwrap_or_else(|| panic!("le backend n'est pas dans l'état : {etat}"))["id"]
        .as_str()
        .unwrap()
        .to_string();
    let racine = format!("http://{adresse}");
    let mut n = Navigateur::lancer(&binaire);
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), &format!("document.querySelector('#vue a[href=\"/ide/code/{id}/arbre/\"]')"));
    // Six onglets ouverts sur l'IDE, chacun son flux branché.
    let arbre_vu = "document.querySelectorAll('#vue li a').length > 0 && window.__ide?.flux?.readyState === 1";
    n.aller(&format!("{racine}/ide/code/{id}/arbre/"), arbre_vu);
    for _ in 1..6 {
        n.nouvel_onglet();
        n.aller(&format!("{racine}/ide/code/{id}/arbre/"), arbre_vu);
    }
    // Le septième.
    n.nouvel_onglet();
    let debut = Instant::now();
    n.aller(&format!("{racine}/ide/code/{id}/fichier/main.rs"), "document.querySelector('#L5')?.innerText.includes('fn depart()')");
    let duree = debut.elapsed();
    assert!(duree < Duration::from_secs(5), "la septième vue a attendu {duree:?}");

    // **Une seule connexion de flux** pour tout le navigateur, comptée par l'hôte.
    let fenetres = || -> u64 {
        let mut r = crate::daemon::agent_de_temoin().get(format!("http://{adresse}/ide/etat")).header("Cookie", "rag3weaver_ide=j").call().unwrap();
        let e: Value = serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap();
        e["fenetres_du_flux"].as_u64().unwrap_or_else(|| panic!("l'état ne compte pas les fenêtres du flux : {e}"))
    };
    let attendre_les_fenetres = |voulu: u64, quoi: &str| {
        let fin = Instant::now() + Duration::from_secs(40);
        loop {
            let f = fenetres();
            if f == voulu {
                return;
            }
            assert!(Instant::now() < fin, "{quoi} : {f} fenêtre(s) du flux à l'hôte, {voulu} attendue(s)");
            std::thread::sleep(Duration::from_millis(200));
        }
    };
    attendre_les_fenetres(1, "sept onglets partagent un flux");

    // **Le repli** : un onglet sans `SharedWorker` (navigation privée, navigateur qui ne l'a
    // pas) ouvre son propre flux, et le ferme en partant.
    n.nouvel_onglet();
    n.commande("Page.addScriptToEvaluateOnNewDocument", json!({ "source": "delete window.SharedWorker;" }));
    n.aller(&format!("{racine}/ide/code/{id}/arbre/"), arbre_vu);
    attendre_les_fenetres(2, "l'onglet sans SharedWorker a son propre flux");
    n.aller("about:blank", "true");
    attendre_les_fenetres(1, "l'onglet sans SharedWorker a rendu son flux en partant");

    // **Le dernier onglet parti ferme le flux** : l'hôte n'a plus de fenêtre.
    n.session.clear();
    let cibles = n.commande("Target.getTargets", json!({}));
    // Its own tabs only: the suite's browser holds the neighbours' pages too (N1).
    let context = json!(n.context);
    for c in cibles["targetInfos"].as_array().unwrap().iter().filter(|c| c["type"] == "page" && c["browserContextId"] == context) {
        n.commande("Target.closeTarget", json!({ "targetId": c["targetId"] }));
    }
    attendre_les_fenetres(0, "tous les onglets fermés");
    assert!(n.erreurs.is_empty(), "console : {:?}", n.erreurs);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A wait that fails says what the page loaded** (entry 5 of the handover of 16 November 2026, ticket
    /// `docs/recherche/tickets/2026-11-14-le-temoin-du-chat-d-une-tache-rougit-sous-charge.md`). Under load, a chat
    /// page sometimes rendered nothing, with nothing in flight and no error: the witness could not say whether the
    /// document was the new one, nor what its scripts and its stream did. A wait that never comes true now says the
    /// address, the document's state, whether it is the old document, and the resources the page loaded (start,
    /// duration, status).
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    #[should_panic(expected = "ressources")]
    fn a_wait_that_fails_says_what_the_page_loaded() {
        let Some(binaire) = navigateur_ou_saut("a_wait_that_fails_says_what_the_page_loaded") else {
            panic!("sans navigateur, rien à dire des ressources");
        };
        let mut n = Navigateur::lancer(&binaire);
        n.aller("data:text/html,<div id=vue>une page</div>", "true");
        n.attendre("false", "le témoin du diagnostic");
    }

    /// **A wait that fails says each request of the page and where it stopped** (30 November 2026, ticket
    /// `docs/tickets/2026-11-30-app-js-jamais-demande-au-premier-rendu.md`): four lots rendered red on a page that loaded
    /// only `app.css`, « nothing in flight » — but « in flight » counted only `fetch`, never a script. The driver now
    /// follows the page's requests to the host (`Network`): sent, answered, finished or failed. Here a host that never
    /// answers the page's script: the diagnosis says the script was sent and never answered.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    #[should_panic(expected = "/ide/app.js envoyée")]
    fn a_wait_that_fails_says_where_each_request_stopped() {
        let Some(binaire) = navigateur_ou_saut("a_wait_that_fails_says_where_each_request_stopped") else {
            panic!("sans navigateur : /ide/app.js envoyée, rien à dire");
        };
        use std::io::{Read, Write};
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap();
        // A host that serves the page, then holds the script's request without ever answering it.
        std::thread::spawn(move || {
            let mut tenues = Vec::new();
            for flux in ecoute.incoming().flatten() {
                let mut flux = flux;
                let mut tampon = [0u8; 4096];
                let n = flux.read(&mut tampon).unwrap_or(0);
                let requete = String::from_utf8_lossy(&tampon[..n]).to_string();
                if requete.starts_with("GET /ide/app.js") {
                    tenues.push(flux);
                    continue;
                }
                let corps = "<!doctype html><title>t</title><div id=vue></div><script src=\"/ide/app.js\"></script>";
                let _ = write!(flux, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}", corps.len());
            }
        });
        let mut n = Navigateur::lancer(&binaire);
        n.aller(&format!("http://{adresse}/ide/"), "document.readyState !== 'loading' || true");
        n.attendre("false", "le témoin du réseau");
    }

    /// A page served over HTTP, so that cookies and storage have an origin.
    fn a_page() -> std::net::SocketAddr {
        use std::io::{Read, Write};
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap();
        std::thread::spawn(move || {
            for flux in ecoute.incoming().flatten() {
                let mut flux = flux;
                let mut tampon = [0u8; 4096];
                let _ = flux.read(&mut tampon);
                let corps = "<!doctype html><title>t</title><div id=vue>une page</div>";
                let _ = write!(flux, "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corps}", corps.len());
            }
        });
        adresse
    }

    /// **Two witnesses of a suite share neither cookies, nor storage, nor errors** (1 December 2026, N1: one browser
    /// per suite, an isolated context per witness): what one page sets or throws stays in its witness.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn two_witnesses_of_a_suite_share_neither_cookies_nor_errors() {
        let Some(binaire) = navigateur_ou_saut("two_witnesses_of_a_suite_share_neither_cookies_nor_errors") else { return };
        let adresse = a_page();
        let mut a = Navigateur::lancer(&binaire);
        let mut b = Navigateur::lancer(&binaire);
        a.aller(&format!("http://{adresse}/"), "!!document.getElementById('vue')");
        a.evaluer("document.cookie = 'temoin=a; path=/'; localStorage.setItem('k', 'a'); setTimeout(() => { throw new Error('dans A') }, 0); true");
        a.attendre("document.cookie.includes('temoin=a')", "le cookie de A");
        b.aller(&format!("http://{adresse}/"), "!!document.getElementById('vue')");
        assert_eq!(b.evaluer("document.cookie"), json!(""), "B does not see A's cookie");
        assert_eq!(b.evaluer("localStorage.getItem('k')"), Value::Null, "B does not see A's storage");
        let fin = Instant::now() + Duration::from_secs(10);
        while !a.erreurs.iter().any(|e| e.contains("dans A")) && Instant::now() < fin {
            a.evaluer("1");
            std::thread::sleep(Duration::from_millis(100));
        }
        assert!(a.erreurs.iter().any(|e| e.contains("dans A")), "A's exception is A's: {:?}", a.erreurs);
        b.evaluer("1");
        assert!(!b.erreurs.iter().any(|e| e.contains("dans A")), "B never gets A's exception: {:?}", b.erreurs);
    }

    /// **A witness that ends leaves neither page nor context** in the suite's browser (N1).
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn a_dropped_witness_leaves_neither_page_nor_context() {
        let Some(binaire) = navigateur_ou_saut("a_dropped_witness_leaves_neither_page_nor_context") else { return };
        let a = Navigateur::lancer(&binaire);
        let context = a.context().to_string();
        drop(a);
        let mut c = Navigateur::lancer(&binaire);
        let cibles = c.commande("Target.getTargets", json!({}));
        let restes: Vec<&Value> = cibles["targetInfos"].as_array().into_iter().flatten().filter(|t| !context.is_empty() && t["browserContextId"] == json!(context)).collect();
        assert!(restes.is_empty(), "no page left in the dropped witness's context: {restes:?}");
        // A browser-level command: never sent to a page's session.
        let page = std::mem::take(&mut c.session);
        let contexts = c.commande("Target.getBrowserContexts", json!({}));
        c.session = page;
        assert!(!contexts["browserContextIds"].as_array().into_iter().flatten().any(|x| !context.is_empty() && x == &json!(context)), "the dropped context is disposed: {contexts}");
    }

    /// **The witnesses of a suite share one browser process** (N1, the study of 30 November 2026: 106 browsers launched
    /// for 94 witnesses, up to seven at once).
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn the_witnesses_of_a_suite_share_one_browser_process() {
        let Some(binaire) = navigateur_ou_saut("the_witnesses_of_a_suite_share_one_browser_process") else { return };
        let a = Navigateur::lancer(&binaire);
        let b = Navigateur::lancer(&binaire);
        assert_eq!(a.pid(), b.pid(), "one browser for the suite");
        assert!(!a.context().is_empty() && a.context() != b.context(), "each witness its own context: {} / {}", a.context(), b.context());
    }

    /// **A browser that falls says so, with its binary, and the next witness starts again** (N1): the error names the
    /// fall and the browser (headless or full), so that a red says which; a browser of its own here, never the
    /// suite's, whose fall would take the neighbours down.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn a_browser_that_falls_says_so_with_its_binary_and_the_next_witness_starts_again() {
        let Some(binaire) = navigateur_ou_saut("a_browser_that_falls_says_so_with_its_binary_and_the_next_witness_starts_again") else { return };
        let mut a = Navigateur::launch_own(&binaire);
        assert_eq!(a.evaluer("1 + 1"), json!(2));
        unsafe { libc::kill(a.pid() as i32, libc::SIGKILL) };
        let fall = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| a.evaluer("1"))).expect_err("a fallen browser answers nothing");
        let message = fall.downcast_ref::<String>().cloned().or_else(|| fall.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default();
        assert!(message.contains("tombé") && message.contains(&binaire.display().to_string()), "the fall is named with its binary: {message}");
        let mut d = Navigateur::launch_own(&binaire);
        assert_eq!(d.evaluer("2 + 2"), json!(4), "the next witness starts again");
    }

    /// **A witness that ends leaves its neighbours' pages attached** (N1, 1 December 2026: in the whole suite, four
    /// witnesses lost their page mid-way, « page détachée », while each was green alone): neighbours on the same site
    /// keep working, and navigating, while others start and end around them.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn a_witness_that_ends_leaves_its_neighbours_pages_attached() {
        let Some(binaire) = navigateur_ou_saut("a_witness_that_ends_leaves_its_neighbours_pages_attached") else { return };
        let adresse = a_page();
        let mut voisins: Vec<Navigateur> = (0..3).map(|_| Navigateur::lancer(&binaire)).collect();
        for v in voisins.iter_mut() {
            v.aller(&format!("http://{adresse}/"), "!!document.getElementById('vue')");
        }
        for tour in 0..8 {
            let mut passant = Navigateur::lancer(&binaire);
            passant.aller(&format!("http://{adresse}/?passant={tour}"), "!!document.getElementById('vue')");
            drop(passant);
            for (i, v) in voisins.iter_mut().enumerate() {
                v.aller(&format!("http://{adresse}/?voisin={i}&tour={tour}"), "!!document.getElementById('vue')");
                assert_eq!(v.evaluer("1 + 1"), json!(2), "neighbour {i} after the passer {tour}: {:?}", v.erreurs);
                assert!(v.detached.is_empty(), "neighbour {i} after the passer {tour}: {:?}", v.detached);
            }
        }
    }
}

/// **A request of the page in flight past its bound leaves the host's stacks in the pass's journal** (2 December 2026,
/// ticket `2026-12-02-la-relecture-d-une-tache-ne-repond-pas-sous-la-charge-d-un-train`: `GET /ide/taches` stayed 120 s
/// in flight under a train's load, and nothing said what the host was doing). The page asks `GET /ide/temoin/bloquee`,
/// a route of the host that hangs on purpose; past the bound (2 s here), the wait reads the stacks once, writes them to
/// the journal with the request, and keeps waiting. In service they are the host's, this process's; here a child's,
/// which a tracer may read without stopping the suite. The route is released once they are read; the page's request
/// answers and the wait ends. A ticker of this process says it was never stopped.
#[cfg(all(feature = "code", feature = "rag3db-native"))]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn a_request_in_flight_past_its_bound_leaves_the_host_stacks_in_the_journal() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};
    let Some(binaire) = navigateur_ou_saut("a_request_in_flight_past_its_bound_leaves_the_host_stacks_in_the_journal") else {
        return;
    };
    let (adresse, fil) = super::tests::hote_garde_avec("j", |h| h);
    let racine = format!("http://{adresse}");
    let mut n = Navigateur::lancer(&binaire);
    n.stacks_bound = Duration::from_secs(2);
    // The stacks of a child, a stand-in for a host suspended on purpose, which lets any tracer read it: never this
    // process, whose reading would stop the suite.
    let mut child = std::process::Command::new("python3")
        .args(["-c", "import ctypes, time\nctypes.CDLL(None).prctl(0x59616d61, ctypes.c_ulong(-1), 0, 0, 0)\nprint('pret', flush=True)\ntime.sleep(300)\n"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("a child for the stacks");
    {
        use std::io::BufRead;
        let mut line = String::new();
        let _ = std::io::BufReader::new(child.stdout.take().unwrap()).read_line(&mut line);
    }
    let pid = child.id();
    n.stacks_reader = Box::new(move || crate::host_stacks::stacks_of(pid));
    n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
    // The route is released once the stacks are read, or after 60 s without them (the red: the wait then ends green,
    // and the read is missing).
    let reads = n.stacks_read.clone();
    let releaser = std::thread::spawn(move || {
        let start = Instant::now();
        while reads.lock().unwrap_or_else(|p| p.into_inner()).is_empty() && start.elapsed() < Duration::from_secs(60) {
            std::thread::sleep(Duration::from_millis(50));
        }
        crate::ide::blocked_route::release();
    });
    // The ticker: the longest gap between two of its ticks while the witness waits.
    let (ticking, longest) = (Arc::new(AtomicBool::new(true)), Arc::new(Mutex::new(Duration::ZERO)));
    let ticker = {
        let (ticking, longest) = (ticking.clone(), longest.clone());
        std::thread::spawn(move || {
            let mut last = Instant::now();
            while ticking.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(20));
                let gap = last.elapsed();
                let mut l = longest.lock().unwrap_or_else(|p| p.into_inner());
                *l = (*l).max(gap);
                last = Instant::now();
            }
        })
    };
    // Not awaited: `null` is the expression's value, never the request's promise.
    n.evaluer(
        "window.__bloquee = 'en vol'; fetch('/ide/temoin/bloquee').then(r => r.json()).then(v => { window.__bloquee = v.ok ? 'répondue' : 'refusée'; }); null",
    );
    n.attendre("window.__bloquee === 'répondue'", "the route blocked on purpose, released once the stacks are read");
    releaser.join().unwrap();
    ticking.store(false, Ordering::SeqCst);
    ticker.join().unwrap();
    let reads = n.stacks_read.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let longest = *longest.lock().unwrap_or_else(|p| p.into_inner());
    eprintln!("[piles] lectures : {} ; la plus longue pause du processus : {} ms", reads.len(), longest.as_millis());
    assert!(reads.len() == 1, "one read of the stacks, past the bound, for the request in flight; read: {reads:#?}");
    assert!(reads[0].contains("/ide/temoin/bloquee"), "the read names the request in flight: {}", reads[0]);
    assert!(reads[0].contains("Thread ") && !reads[0].contains("piles non relevées"), "the stacks are read: {}", reads[0]);
    let _ = child.kill();
    let _ = child.wait();
    // Never the suite's own process (2 December 2026: under a suite's load, reading this process's stacks stopped it
    // 20.5 s, and a neighbour's view waited 15 s): a pause of a few scheduling ticks at most.
    assert!(longest < Duration::from_millis(300), "the read stopped this process {} ms: it froze the suite", longest.as_millis());
    assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
    drop(n);
    let (statut, _) = super::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
    assert_eq!(statut, 200);
    fil.join().unwrap();
}

/// **A filmed page gives its film, at its real pace** (2 December 2026, Lucie: every attempt at a demo is filmed). A page
/// that changes fifteen times in a second and a half is filmed by the browser (`Page.startScreencast`); the film, assembled
/// by ffmpeg, lasts that long, sits in the films' folder with its sheet (the frames, the head, the keeping), and a film
/// of the folder past its keeping goes when a new one is made — a file that is not a film of ours stays.
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
#[test]
fn a_filmed_page_gives_its_film_at_its_real_pace() {
    let Some(binaire) = navigateur_ou_saut("a_filmed_page_gives_its_film_at_its_real_pace") else { return };
    let out = tempfile::tempdir().unwrap();
    let old = out.path().join("2026-10-01-000000-ancien-tete.json");
    std::fs::write(&old, json!({ "rag3weaver_film": true }).to_string()).unwrap();
    std::fs::write(old.with_extension("webm"), b"old").unwrap();
    let foreign = out.path().join("notes.json");
    std::fs::write(&foreign, "{}").unwrap();
    for f in [&old, &foreign] {
        let back = std::time::SystemTime::now() - Duration::from_secs(40 * 86_400);
        std::fs::File::options().write(true).open(f).unwrap().set_modified(back).unwrap();
    }

    let mut n = Navigateur::lancer(&binaire);
    n.start_filming(film::Film::new(out.path(), "le témoin du film"));
    n.aller("data:text/html,<body><h1 id=t>0</h1></body>", "document.getElementById('t')");
    n.evaluer(
        "new Promise(r => { let i = 0; const t = setInterval(() => { document.getElementById('t').textContent = ++i; \
         document.body.style.background = i % 2 ? '#fa0' : '#08f'; if (i >= 15) { clearInterval(t); r(true); } }, 100); })",
    );
    let webm = n.end_the_film().expect("a film").unwrap_or_else(|e| panic!("the film is made: {e}"));
    assert!(webm.is_file() && webm.starts_with(out.path()) && webm.to_string_lossy().contains("le_t"), "{}", webm.display());
    let probe = std::process::Command::new("ffprobe")
        .args(["-v", "error", "-show_entries", "format=duration", "-of", "csv=p=0"])
        .arg(&webm)
        .output()
        .expect("ffprobe, beside ffmpeg");
    let lasts: f64 = String::from_utf8_lossy(&probe.stdout).trim().parse().unwrap_or_else(|_| panic!("a duration: {probe:?}"));
    assert!((1.4..6.0).contains(&lasts), "the film lasts the page's second and a half, and its last frame: {lasts} s");
    let sheet: Value = serde_json::from_slice(&std::fs::read(webm.with_extension("json")).unwrap()).unwrap();
    assert!(sheet["frames"].as_u64().is_some_and(|f| f >= 5), "the frames of a changing page: {sheet}");
    assert_eq!((sheet["rag3weaver_film"].clone(), sheet["keeping_days"].clone()), (json!(true), json!(film::KEEPING_DAYS)), "{sheet}");
    assert!(sheet["head"].as_str().is_some_and(|h| !h.is_empty()), "the head: {sheet}");
    assert!(!old.exists() && !old.with_extension("webm").exists(), "the film past its keeping is gone");
    assert!(foreign.exists(), "a file that is not one of our films stays");
}

#[path = "capture_ready_tests.rs"]
mod capture_ready_tests;
