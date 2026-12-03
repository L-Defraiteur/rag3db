//! **L'IDE servi par l'hôte** (page 05 de la session everything declarative,
//! §2, lot A2) : le socle sur lequel la page se bâtit.
//!
//! La page n'est qu'une vue : elle appelle les outils que l'hôte sert déjà, et
//! se tient à jour par le flux de l'hôte. Rien ici ne garde un état qui ferait
//! foi ; le tampon du flux ne sert qu'à rejouer à une fenêtre ce qu'elle a
//! manqué pendant une coupure.
//!
//! | route | |
//! |---|---|
//! | `GET /ide/entrer?jeton=…` | le jeton local posé en cookie (`HttpOnly`, `SameSite=Lax`), puis la page |
//! | `GET /ide`, `GET /ide/` | la page nouvelle (React, page 08) : le bundle commité `templates/ide/app`, embarqué |
//! | `GET /ide/app.js`, `GET /ide/app.css` | le bundle, servi d'ici (jamais d'un CDN) |
//! | `GET /ide/…`, `GET /ide/ancienne/…` | l'ancienne page (une seule, qui lit son URL) : les vues pas encore portées |
//! | `GET /ide/page.js` | le code de la page, en fichier (lisible par les outils de code, comme le reste) |
//! | `GET /ide/graphe?backend=<id>&tool=…` | le graphe d'un outil (ou `reaction=`, `component=`), en JSON |
//! | `GET /ide/reactions?backend=<id>` | les réactions du backend, ses runs, l'état de ses montres |
//! | `GET /ide/propositions?backend=<id>[&id=<n>]` | les propositions, ou le détail d'une (diffs, graphes avant/après) |
//! | `POST /ide/propositions[/appliquer\|/rejeter]` | proposer `{backend, files, reason}`, appliquer `{backend, id}`, rejeter `{backend, id, why}` |
//! | `GET /ide/taches?backend=<id>[&nom=<n>]` | les tâches de l'agent, ou la relecture d'une (fichiers, graphes, témoins) |
//! | `POST /ide/taches[/fusionner\|/rejeter]` | ouvrir `{backend, nom}`, fusionner `{backend, nom, message}`, rejeter `{backend, nom, why}` |
//! | `GET /ide/bilans?backend=<id>` | les bilans du backend : ses fiches (via juge), leurs apports dans l'ordre et leurs notes |
//! | `GET /ide/teammate?backend=<id>&task=<nom>` | l'équipier d'une tâche : sa boîte, ses plans vivants et clos, s'il tourne |
//! | `POST /ide/teammate/mailbox` | écrire à l'équipier `{backend, task, kind, item?, text, from?, to?, reply_to?, approved?, expects?}` (`expects` : `report` ou `approval`, sur une `request`) : une `request` ouvre la tâche et le lance, un `stop` arrête le pas |
//! | `GET /ide/teammate/pending?for=<clé>` | ce qui attend la clé dans toutes les boîtes, en lecture pure : `{for, items: [{id, task, parent, kind, item?, text, at}]}` |
//! | `POST /ide/teammate/seen` | `{for, ids}` : un compte rendu, une fin, une livraison sortent de `pending` pour la clé |
//! | `GET /ide/teammate/models?backend=<id>&task=<nom>` | les modèles de langage que déclare le manifeste d'une tâche : `{models: [{name, model, provider, protocol, default, current}], current, default}` |
//! | `POST /ide/teammate/model` | `{backend, task, name}` : la tâche emploie ce modèle déclaré, gardé avec elle ; un nom inconnu est refusé en nommant la liste |
//! | `POST /ide/teammate/name` | `{backend, task, agent_name}` : l'agent de la tâche ouverte porte ce nom, gardé au registre et lu au tour suivant, sans rouvrir la tâche ; `""` rend celui du backend ; `{agent_name}` rendu ; un nom vide d'espaces ou de plusieurs lignes est refusé en nommant `agent_name` |
//! | `GET /ide/teammate/list?supervisor=<clé>` | les équipiers de ce superviseur : `{supervisor, teammates: [{task, parent, state, last_kind, at}]}` |
//! | `GET /ide/recherches?backend=<id>&qui=&limite=&avant=` | mes recherches : les appels journalisés des outils de recherche (IDE et agents), du plus récent, avec leurs clics |
//! | `POST /ide/recherches/clic` | un clic `{backend, run, uuid, rang}` sur un résultat d'une recherche : rangé dans son run, ou refusé en disant pourquoi |
//! | `POST /ide/runs/epingler` | épingler un run `{backend, run, raison}` : son journal ne tombe jamais (ni poids ni âge) |
//! | `POST /ide/bilans` | juger un run `{backend, run}` : le juge relit son journal et range sa fiche dans la mémoire déclarée (`bilans`) |
//! | `POST /ide/runs/arreter` | arrêter un run en vol `{backend, run}`, au nom de l'IDE (C4) |
//! | `GET /ide/chat?backend=<id>` | le chat de l'atelier : allumé ou non, le run en cours, le fil, les orphelines (page 11) |
//! | `POST /ide/chat` | un tour `{backend, message}` : publié sur `agent` et `tokens`, inscrit dans les runs en vol |
//! | `GET /ide/etat` | l'état de l'hôte (`/etat`) |
//! | `POST /ide/call` | `{manifest, name, arguments}`, comme `/call`, dans la session de l'IDE |
//! | `POST /ide/describe` | `{manifest}`, comme `/describe` |
//! | `GET /ide/flux?sujets=…&depuis=…` | le flux SSE : le bus des backends ouverts, chaque événement numéroté |
//!
//! **Le jeton** : une fenêtre ouverte par l'URL d'entrée reçoit le cookie, et
//! toutes les fenêtres du navigateur l'ont ensuite — rien n'est gardé par
//! onglet, et le jeton ne traîne pas dans l'URL des vues. Un appelant qui
//! porte `Authorization: Bearer` passe aussi. Le cookie est `SameSite=Lax`, pas
//! `Strict` : l'URL d'entrée se clique depuis une autre application (un
//! terminal, un chat), et un navigateur ne renvoie pas un cookie `Strict` sur la
//! redirection d'une navigation venue d'ailleurs — `/ide/` répondait 403 au
//! premier clic, et F5 arrangeait tout (Lucie, 25 octobre 2026). `Lax` suit une
//! navigation GET de premier niveau et refuse autant un POST étranger.
//!
//! **Le flux** : chaque backend ouvert par l'hôte voit ses sujets relayés
//! ([`SUJETS`]). Un événement porte un `id:` croissant ; une fenêtre qui se
//! reconnecte avec `Last-Event-ID` (ou `?depuis=`) reçoit ce qu'elle a
//! manqué tant que le tampon le garde, et une `lacune` dite sinon.

use std::collections::{HashSet, VecDeque};
use std::io::Write;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, Weak};

use serde_json::{json, Value};

use crate::daemon_host::DaemonHost;

/// The hive's relay to nect4r: the « my usage » page reads its customer's usage through the host, never with a key.
pub mod nect4r_relay;
pub(crate) mod nect4r_links;
use crate::events::EventBus;

/// Le préfixe des routes de l'IDE.
pub const PREFIX: &str = "/ide";
/// Le cookie qui porte le jeton local.
pub const COOKIE: &str = "rag3weaver_ide";
/// Les sujets du bus que le flux relaie.
pub const SUJETS: [&str; 8] = ["files", "dataflow", "agent", "tokens", "catalog", "components", "reactions", "declarations"];
/// Combien d'événements le flux garde pour rejouer.
const TAMPON: usize = 2048;
/// **What a window may owe before it counts as gone** (ticket
/// `docs/recherche/tickets/2026-11-14-le-temoin-du-chat-d-une-tache-rougit-sous-charge.md`): the frames queued for its
/// writer, a whole replay of the buffer included. Beyond, the window stopped reading: it is dropped, and comes back
/// with its `Last-Event-ID`, replayed from the buffer.
const EN_ATTENTE_PAR_FENETRE: usize = TAMPON + 256;
/// Le pas du battement qui fait tomber une fenêtre fermée.
const BATTEMENT: std::time::Duration = std::time::Duration::from_secs(15);

const PAGE: &str = include_str!("ide/page.html");
/// Le code de la page, en fichier (`GET /ide/page.js`) : lisible par un serveur
/// de langage et par l'index de code, comme le reste du code.
const PAGE_JS: &str = include_str!("ide/page.js");
/// **Les thèmes livrés** (`templates/themes/<nom>.json`, communs à l'IDE et au terminal :
/// `tty/src/theme.rs` embarque les mêmes fichiers), par leur nom, dans l'ordre des noms.
/// Ils viennent des gabarits embarqués : un fichier posé dans le dossier est servi sans
/// rien changer ici.
fn noms_des_themes() -> Vec<&'static str> {
    crate::builtin_templates::names_under("themes/")
        .filter_map(|n| n.strip_prefix("themes/")?.strip_suffix(".json"))
        .filter(|n| !n.is_empty() && !n.contains('/'))
        .collect()
}

/// Le fichier du thème livré `nom`, s'il en est un.
fn theme_livre(nom: &str) -> Option<&'static [u8]> {
    noms_des_themes().contains(&nom).then(|| crate::builtin_templates::get(&format!("themes/{nom}.json"))).flatten()
}

/// Un chemin de l'IDE ?
pub fn est_a_lui(path: &str) -> bool {
    path == PREFIX || path.starts_with("/ide/")
}

// ─── Le flux ────────────────────────────────────────────────────────────────

/// Un événement relayé, numéroté.
struct Entree {
    id: u64,
    sujet: String,
    trame: String,
}

/// Une fenêtre abonnée : ses sujets (tous si `None`), le dernier id envoyé, et si c'est une
/// fenêtre du navigateur (`GET /ide/flux`) ou un lecteur de l'hôte lui-même (la livraison
/// Codex, les témoins).
struct Abonne {
    sujets: Option<HashSet<String>>,
    dernier: u64,
    /// The frames for this window's own writer thread: never a write under the subscribers' lock, which a window
    /// that stopped reading would hold for ever (ticket of the 14th).
    envoi: std::sync::mpsc::SyncSender<Arc<str>>,
    /// False once its writer failed: the window is gone.
    vivant: Arc<AtomicBool>,
    navigateur: bool,
    /// **Silenced by a witness** ([`Flux::taire_les_abonnes`]): nothing more is written to it, its connection stays open
    /// — a stream that went mute without closing, as a page met it on 2 December 2026.
    muet: Arc<AtomicBool>,
}

impl Abonne {
    fn veut(&self, sujet: &str) -> bool {
        self.sujets.as_ref().is_none_or(|s| s.contains(sujet))
    }

    /// Écrit une entrée qu'il n'a pas encore reçue ; faux si la fenêtre est partie.
    fn envoyer(&mut self, e: &Entree) -> bool {
        if e.id <= self.dernier || !self.veut(&e.sujet) {
            return true;
        }
        self.dernier = e.id;
        self.pousser(e.trame.as_str())
    }

    /// Queue a frame for the window's writer, never waiting: a full queue (the window stopped reading) or a writer
    /// gone (the window left) drops the window.
    fn pousser(&self, trame: &str) -> bool {
        if self.muet.load(Ordering::SeqCst) {
            return self.vivant.load(Ordering::SeqCst);
        }
        self.vivant.load(Ordering::SeqCst) && self.envoi.try_send(Arc::from(trame)).is_ok()
    }
}

/// **An epoch new at each start**: the clock in nanoseconds and the system's randomness, in hex.
fn draw_epoch() -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or_default();
    let mut octets = [0u8; 8];
    let _ = getrandom::fill(&mut octets);
    format!("{nanos:x}-{}", octets.iter().map(|o| format!("{o:02x}")).collect::<String>())
}

/// **Le flux de l'IDE** : le bus des backends, numéroté, rejouable.
pub struct Flux {
    prochain: AtomicU64,
    /// **The heartbeat's period** in ms (15 s; a witness shortens it): each beat is a `data:` line of the subject `vie`
    /// with this period, so that a client sees it (an SSE comment never reaches a page's code) and knows how long a
    /// silence may last.
    periode_ms: AtomicU64,
    tampon: Mutex<VecDeque<Arc<Entree>>>,
    abonnes: Mutex<Vec<Abonne>>,
    /// Told of each event published, by subject and backend (the host's state keeps what no event changed).
    ecouteur: std::sync::OnceLock<Box<dyn Fn(&str, &str) + Send + Sync>>,
    /// **The host's epoch** (24 Nov 2026): drawn once, new at each start, so that a client resuming by `Last-Event-ID`
    /// sees that the numbers belong to another series.
    epoch: String,
}

impl Flux {
    /// Un flux vide, et son battement (un fil qui s'arrête avec lui).
    pub fn new() -> Arc<Self> {
        let flux = Arc::new(Self { prochain: AtomicU64::new(1), periode_ms: AtomicU64::new(BATTEMENT.as_millis() as u64), tampon: Mutex::new(VecDeque::new()), abonnes: Mutex::new(Vec::new()), ecouteur: std::sync::OnceLock::new(), epoch: draw_epoch() });
        let faible: Weak<Self> = Arc::downgrade(&flux);
        let _ = std::thread::Builder::new().name("ide-battement".into()).spawn(move || loop {
            // By slices of 100 ms against the current period: a period shortened meanwhile is taken at once.
            let debut = std::time::Instant::now();
            loop {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let Some(f) = faible.upgrade() else { return };
                if debut.elapsed().as_millis() as u64 >= f.periode_ms.load(Ordering::SeqCst) {
                    break;
                }
            }
            let Some(flux) = faible.upgrade() else { break };
            flux.battre();
        });
        flux
    }

    /// **The host's epoch**, drawn when its stream is made.
    pub fn epoch(&self) -> &str {
        &self.epoch
    }

    /// **Publie un état** (l'IDE par le flux, 9 novembre 2026) : `{kind: "Etat", de, cle,
    /// etat}` sous le sujet `etat`. Celui qui change un état le pousse ; la page le garde
    /// (`onEtat` dans `lib/host.ts`) au lieu de le relire à l'hôte après un événement.
    pub fn publier_etat(&self, de: &str, cle: &str, etat: Value) {
        self.publier("etat", cle, serde_json::json!({ "kind": "Etat", "de": de, "cle": cle, "etat": etat }));
    }

    /// **Who is told of each event published** (23 November 2026): set once; the host's state forgets what an event
    /// says changed.
    pub fn ecouter(&self, f: impl Fn(&str, &str) + Send + Sync + 'static) {
        let _ = self.ecouteur.set(Box::new(f));
    }

    /// Publie `evenement` (déjà en JSON) sous `sujet`, pour le backend `backend`.
    pub fn publier(&self, sujet: &str, backend: &str, evenement: Value) {
        if let Some(f) = self.ecouteur.get() {
            f(sujet, backend);
        }
        // **L'id se tire sous le verrou des abonnés**, avec l'empilement et
        // l'envoi (ticket du premier jeton perdu, 7 novembre 2026) : tiré
        // dehors, deux relais pouvaient envoyer N+1 avant N, et `envoyer`, qui
        // saute ce qui n'est pas plus neuf que le dernier envoyé, perdait N en
        // silence. L'ordre des verrous reste celui d'`abonner` : abonnés, puis
        // tampon.
        let mut abonnes = self.abonnes.lock().unwrap_or_else(|p| p.into_inner());
        let id = self.prochain.fetch_add(1, Ordering::SeqCst);
        // Un message ordinaire, le genre dans les données : une page n'a pas à
        // écouter chaque genre par son nom pour ne rien perdre.
        // L'enveloppe commune des événements relayés : l'id du flux, le sujet,
        // le backend, l'instant du relais (epoch ms UTC) ; l'événement garde
        // sa forme (`kind`, `run` quand il en a un, ses champs à plat).
        let at_ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
        let data = json!({ "id": id, "sujet": sujet, "backend": backend, "at_ms": at_ms, "evenement": evenement });
        let entree = Arc::new(Entree { id, sujet: sujet.to_string(), trame: format!("id: {id}\ndata: {data}\n\n") });
        {
            let mut t = self.tampon.lock().unwrap_or_else(|p| p.into_inner());
            t.push_back(entree.clone());
            while t.len() > TAMPON {
                t.pop_front();
            }
        }
        abonnes.retain_mut(|a| a.envoyer(&entree));
    }

    /// **Abonne une fenêtre** : l'en-tête SSE, puis ce qu'elle a manqué depuis
    /// `depuis` (une `lacune` dite si le tampon ne le garde plus), puis la suite.
    pub fn abonner(&self, ecrivain: Box<dyn Write + Send>, sujets: Option<HashSet<String>>, depuis: Option<u64>) {
        self.abonner_avec(ecrivain, sujets, depuis, false);
    }

    /// [`Self::abonner`] pour une fenêtre du navigateur (`GET /ide/flux`) : celles que
    /// [`Self::fenetres`] compte.
    pub fn abonner_une_fenetre(&self, ecrivain: Box<dyn Write + Send>, sujets: Option<HashSet<String>>, depuis: Option<u64>) {
        self.abonner_avec(ecrivain, sujets, depuis, true);
    }

    fn abonner_avec(&self, mut ecrivain: Box<dyn Write + Send>, sujets: Option<HashSet<String>>, depuis: Option<u64>, navigateur: bool) {
        // Sous le verrou des abonnés : une publication qui tombe pendant le
        // rejeu attend, puis passe ; l'abonné saute ce qu'il a déjà eu.
        // **Its own writer** (ticket of the 14th): the header, then each frame queued for it, written outside the
        // subscribers' lock. It ends when the window leaves (a write fails) or is dropped (its queue closes).
        let (envoi, recu) = std::sync::mpsc::sync_channel::<Arc<str>>(EN_ATTENTE_PAR_FENETRE);
        let vivant = Arc::new(AtomicBool::new(true));
        let du_fil = vivant.clone();
        // The host's frame goes to the stream's clients over HTTP (`/ide/flux`), not to the host's own subscribers.
        // It carries the heartbeat's period (2 December 2026): the page learns it at once, not at the next beat.
        let host_frame = if navigateur { self.trame_battement() } else { String::new() };
        let lance = std::thread::Builder::new().name("ide-fenetre".into()).spawn(move || {
            let entete = b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\n\
                Connection: keep-alive\r\n\r\n: ide\n\n";
            // The host's frame first, without an `id:`: the series of the events is not shifted.
            if ecrivain.write_all(entete).and_then(|_| ecrivain.write_all(host_frame.as_bytes())).and_then(|_| ecrivain.flush()).is_err() {
                du_fil.store(false, Ordering::SeqCst);
                return;
            }
            for trame in recu {
                if ecrivain.write_all(trame.as_bytes()).and_then(|_| ecrivain.flush()).is_err() {
                    du_fil.store(false, Ordering::SeqCst);
                    return;
                }
            }
        });
        if lance.is_err() {
            return;
        }
        let mut abonnes = self.abonnes.lock().unwrap_or_else(|p| p.into_inner());
        let mut abonne = Abonne { sujets, dernier: 0, envoi, vivant, navigateur, muet: Arc::new(AtomicBool::new(false)) };
        if let Some(depuis) = depuis {
            abonne.dernier = depuis;
            let tampon: Vec<Arc<Entree>> = self.tampon.lock().unwrap_or_else(|p| p.into_inner()).iter().cloned().collect();
            let premier = tampon.first().map(|e| e.id).unwrap_or_else(|| self.prochain.load(Ordering::SeqCst));
            if depuis + 1 < premier {
                let trame = format!(
                    "event: lacune\ndata: {}\n\n",
                    json!({ "depuis": depuis, "premier": premier, "raison": "le tampon du flux ne garde plus ces événements : relire l'état" })
                );
                if !abonne.pousser(&trame) {
                    return;
                }
            }
            for e in tampon.iter().filter(|e| e.id > depuis) {
                if !abonne.envoyer(e) {
                    return;
                }
            }
        } else {
            // Une fenêtre neuve commence à maintenant.
            abonne.dernier = self.prochain.load(Ordering::SeqCst).saturating_sub(1);
        }
        abonnes.push(abonne);
    }

    /// Un commentaire SSE à chaque fenêtre : celles qui sont parties tombent.
    fn battre(&self) {
        // A `data:` line without an id (a client's resumption point stays its last event's), on the subject `vie`: a
        // client that does not know it lets it go.
        // A browser's stream gets the host's frame again, which a page reads (an SSE comment never reaches its code)
        // and every client already sets apart; the others keep the comment they always had.
        let trame = self.trame_battement();
        self.abonnes
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .retain_mut(|a| a.pousser(if a.navigateur { &trame } else { ": battement\n\n" }));
    }

    /// **The host's frame** (`event: host`, no `id:`): its epoch, its pid and the heartbeat's period in ms. It opens a
    /// browser's stream and comes again at each beat.
    fn trame_battement(&self) -> String {
        format!("event: host\ndata: {}\n\n", serde_json::json!({ "epoch": self.epoch, "pid": std::process::id(), "periode_ms": self.periode_ms.load(Ordering::SeqCst) }))
    }

    /// **The heartbeat's period** (a witness shortens it; the next beat after the current wait takes it).
    pub fn regler_battement(&self, periode: std::time::Duration) {
        self.periode_ms.store(periode.as_millis().max(1) as u64, Ordering::SeqCst);
    }

    /// **The witnesses only: the open streams go mute without closing** — no event, no beat, the connection held. A
    /// stream opened after it is heard as usual.
    pub fn taire_les_abonnes(&self) {
        for a in self.abonnes.lock().unwrap_or_else(|p| p.into_inner()).iter() {
            a.muet.store(true, Ordering::SeqCst);
        }
    }

    /// Combien de fenêtres du navigateur écoutent (une par navigateur quand ses onglets
    /// partagent le flux, une par page sinon) ; les lecteurs de l'hôte n'y comptent pas.
    pub fn fenetres(&self) -> usize {
        // Only the living ones: a window whose writer failed (it left) no longer listens, even before the next
        // frame drops it from the list.
        self.abonnes.lock().unwrap_or_else(|p| p.into_inner()).iter().filter(|a| a.navigateur && a.vivant.load(Ordering::SeqCst)).count()
    }

    /// **Relaie le bus d'un backend** qui vient de s'ouvrir : un fil par
    /// sujet, qui finit quand le bus se ferme (le backend fermé ou rouvert,
    /// dont le nouveau bus est relayé à son tour).
    ///
    /// **Un fil à lui, pas une tâche du runtime des graphes** (25 octobre
    /// 2026) : ce runtime a deux fils pour tout le processus, et les nœuds qui
    /// bloquent les y tiennent. Le témoin du chat dans la page rougissait sous
    /// la lib entière : le tour publiait, le relais attendait derrière les
    /// graphes des autres témoins, la page ne voyait rien en 20 s. En service,
    /// un graphe long gelait de même la vue vivante de l'IDE.
    pub fn relayer(self: &Arc<Self>, backend: &str, bus: &EventBus) {
        for sujet in SUJETS {
            // `agent` and `tokens` share one thread, which keeps a run's words between its start and its end.
            if sujet == "agent" || sujet == "tokens" {
                continue;
            }
            let mut rx = bus.subscribe(sujet);
            let (flux, backend, du_fil) = (Arc::downgrade(self), backend.to_string(), sujet.to_string());
            let lance = std::thread::Builder::new().name(format!("ide-relais-{sujet}")).spawn(move || loop {
                let evenement = match rx.recv_blocking() {
                    Ok(e) => e.to_json(),
                    Err(async_broadcast::RecvError::Overflowed(n)) => json!({ "kind": "EventsMissed", "count": n }),
                    Err(async_broadcast::RecvError::Closed) => break,
                };
                let Some(flux) = flux.upgrade() else { break };
                flux.publier(&du_fil, &backend, evenement);
            });
            if let Err(e) = lance {
                eprintln!("[ide] le relais de « {sujet} » ne part pas : {e}");
            }
        }
        self.relayer_les_runs(backend, bus);
    }

    /// **`agent` and `tokens` by one thread, in a run's order** (an end-to-end witness on 23 November 2026: by two
    /// threads, 132 to 162 of 300 words of a step passed after the `RunFinished` of their run; the ticket of
    /// 7 November had seen a `Token` pass its `RunStarted`). The words are emitted before their run's end: the
    /// relay empties `tokens` before it publishes a `RunFinished`. A run's start is emitted before its first word:
    /// on the first word of a run it has not seen start, the relay publishes the `agent` events waiting, up to that
    /// run's `RunStarted`; an end met on the way waits behind the words. Both channels are awaited at once, `tokens`
    /// first (`select!` biased), on a current-thread runtime of its own (not the graphs' runtime, see above).
    fn relayer_les_runs(self: &Arc<Self>, backend: &str, bus: &EventBus) {
        let (mut agent, mut tokens) = (bus.subscribe("agent"), bus.subscribe("tokens"));
        let (flux, backend) = (Arc::downgrade(self), backend.to_string());
        let lance = std::thread::Builder::new().name("ide-relais-runs".into()).spawn(move || {
            let rt = match tokio::runtime::Builder::new_current_thread().build() {
                Ok(rt) => rt,
                Err(e) => {
                    eprintln!("[ide] le relais des runs ne part pas : {e}");
                    return;
                }
            };
            rt.block_on(async move {
                let publier = |sujet: &str, e: Value| -> bool {
                    match flux.upgrade() {
                        Some(f) => {
                            f.publier(sujet, &backend, e);
                            true
                        }
                        None => false,
                    }
                };
                let manque = |n: u64| json!({ "kind": "EventsMissed", "count": n });
                let mut commences: HashSet<String> = HashSet::new();
                let mut retenues: VecDeque<Value> = VecDeque::new();
                let (mut agent_ouvert, mut tokens_ouvert) = (true, true);
                loop {
                    // An end held back waits behind the words already emitted.
                    if !retenues.is_empty() {
                        while let Ok(t) = tokens.try_recv() {
                            if !publier("tokens", t.to_json()) {
                                return;
                            }
                        }
                        while let Some(v) = retenues.pop_front() {
                            if !publier("agent", v) {
                                return;
                            }
                        }
                    }
                    if !agent_ouvert && !tokens_ouvert {
                        break;
                    }
                    tokio::select! {
                        biased;
                        r = tokens.recv(), if tokens_ouvert => match r {
                            Ok(e) => {
                                let v = e.to_json();
                                let run = v["run"].as_str().unwrap_or_default().to_string();
                                if !run.is_empty() && !commences.contains(&run) {
                                    // Its start was emitted before it: publish the agent events waiting, up to it.
                                    while let Ok(a) = agent.try_recv() {
                                        let av = a.to_json();
                                        match av["kind"].as_str() {
                                            Some("RunFinished") => retenues.push_back(av),
                                            Some("RunStarted") => {
                                                let lui = av["run"] == run.as_str();
                                                if let Some(r) = av["run"].as_str() {
                                                    commences.insert(r.to_string());
                                                }
                                                if !publier("agent", av) {
                                                    return;
                                                }
                                                if lui {
                                                    break;
                                                }
                                            }
                                            _ => {
                                                if !publier("agent", av) {
                                                    return;
                                                }
                                            }
                                        }
                                    }
                                    commences.insert(run);
                                }
                                if !publier("tokens", v) {
                                    return;
                                }
                            }
                            Err(async_broadcast::RecvError::Overflowed(n)) => {
                                if !publier("tokens", manque(n)) {
                                    return;
                                }
                            }
                            Err(async_broadcast::RecvError::Closed) => tokens_ouvert = false,
                        },
                        r = agent.recv(), if agent_ouvert => match r {
                            Ok(a) => {
                                let v = a.to_json();
                                match v["kind"].as_str() {
                                    Some("RunStarted") => {
                                        if let Some(r) = v["run"].as_str() {
                                            commences.insert(r.to_string());
                                        }
                                        if !publier("agent", v) {
                                            return;
                                        }
                                    }
                                    // Its words were emitted before it: they pass first.
                                    Some("RunFinished") => {
                                        if let Some(r) = v["run"].as_str() {
                                            commences.remove(r);
                                        }
                                        retenues.push_back(v);
                                    }
                                    _ => {
                                        if !publier("agent", v) {
                                            return;
                                        }
                                    }
                                }
                            }
                            Err(async_broadcast::RecvError::Overflowed(n)) => {
                                if !publier("agent", manque(n)) {
                                    return;
                                }
                            }
                            Err(async_broadcast::RecvError::Closed) => agent_ouvert = false,
                        },
                    }
                }
            });
        });
        if let Err(e) = lance {
            eprintln!("[ide] le relais des runs ne part pas : {e}");
        }
    }
}

// ─── L'aperçu d'un composant (marche 3, lot 3) ──────────────────────────────

const APERCU: &str = include_str!("ide/apercu.html");

/// `/ide/apercu/<backend>/<Composant>` : la page ; `…/modules.js` : ses
/// modules, enveloppés, puis l'entrée et le démarrage pour le registre.
/// `relecture` : la page relit ses modules (rechargement à chaud, `?v=`), et non son
/// premier chargement.
fn apercu(host: &DaemonHost, path: &str, proposition: Option<u64>, relecture: bool) -> (u16, &'static str, String) {
    let reste = path.trim_start_matches("/ide/apercu/");
    let morceaux: Vec<&str> = reste.split('/').collect();
    match morceaux.as_slice() {
        // La page monte la montre des composants : ce qu'on regarde se suit.
        // Une montre qui ne se monte pas n'empêche pas l'aperçu ; la page le
        // dit à sa console et se passe du rechargement à chaud.
        [id, nom] if !nom.is_empty() => {
            let montre = host.with_backend_id(id, |b| b.watch_components()).and_then(|r| r);
            let page = match montre {
                Ok(()) => APERCU.to_string(),
                Err(e) => APERCU.replace(
                    "<script src=\"/ide/registre.js\"></script>",
                    &format!("<script>console.info({});</script>\n<script src=\"/ide/registre.js\"></script>", serde_json::to_string(&format!("sans rechargement à chaud : {e}")).unwrap().replace("</", "<\\/")),
                ),
            };
            (200, "text/html; charset=utf-8", page)
        }
        // Les déclarations relues sur le disque : une déclaration éditée
        // depuis l'ouverture du backend se voit au graphe suivant.
        [id, nom, "modules.js"] => {
            let nom = decoder(nom);
            // Sur une proposition (`?proposition=<n>`) : le composant tel qu'elle
            // le propose, lu sur son recouvrement, sans l'appliquer.
            let rendu = host.with_backend_id(id, |b| {
                let prepared = b.prepared();
                let graphe = match proposition {
                    None => prepared.components_on_disk()?.module_graph(&prepared.directory, &nom, crate::components::Mode::Development)?,
                    Some(pid) => {
                        let r = b.recouvrement_de_proposition(pid)?;
                        prepared.components_on_disk_avec(&r)?.module_graph_avec(&prepared.directory, &nom, crate::components::Mode::Development, &r)?
                    }
                };
                // Un graphe de clic blanc se relit (l'instant d'une écriture en place,
                // la page attend la suite) ; au premier chargement, il n'y a rien à
                // rendre : le dire (relecture d'everything declarative).
                let clic_blanc = prepared.components_on_disk()?.components.get(&nom).and_then(|c| c.clic.clone()).filter(|_| graphe.modules.get(&format!("comp:{nom}")).is_some_and(|m| m.empty_source));
                if let (Some(clic), false) = (clic_blanc, relecture) {
                    return Err(format!("comp:{nom} : graphe de clic vide (components/{clic}) : rien à rendre tant qu'il n'est pas écrit"));
                }
                Ok::<_, String>(modules_js(&graphe))
            });
            match rendu.and_then(|r| r) {
                Ok(js) => (200, "text/javascript; charset=utf-8", js),
                Err(e) => (422, "text/plain; charset=utf-8", e),
            }
        }
        _ => (404, "text/plain; charset=utf-8", format!("aperçu : {path} n'est ni /ide/apercu/<backend>/<Composant> ni …/modules.js")),
    }
}

// ─── L'éditeur de la page (B1, partie 2) ─────────────────────────────────────

/// Les libs que la page de l'IDE prend pour son éditeur, au démarrage du graphe.
pub const EDITEUR: &[&str] = &["@codemirror/view", "@codemirror/state", "@codemirror/commands", "@codemirror/search", "@codemirror/language"];

/// **Les modules de l'éditeur** (CodeMirror), par le magasin de libs embarqué
/// dans le binaire (`templates/ide/`, rangé par `scripts/ide_libs.sh`, extrait par
/// `crate::builtin_templates`) et le graphe de modules de l'aperçu. Rendus une
/// fois par processus : le magasin embarqué ne change pas. Une lib que le
/// graphe ne résout pas est une erreur ici, pas un avertissement dans la page.
pub fn editeur_modules() -> &'static Result<String, String> {
    static M: std::sync::OnceLock<Result<String, String>> = std::sync::OnceLock::new();
    M.get_or_init(|| {
        let dir = crate::builtin_templates::root()?.join("ide");
        let libs = crate::components::Components::load(&dir).map_err(|e| format!("les libs de l'éditeur : {}", e.join(" ; ")))?;
        let g = libs.module_graph_of(&dir, EDITEUR, crate::components::Mode::Production)?;
        if !g.unresolved.is_empty() {
            return Err(format!("les libs de l'éditeur ne se résolvent pas : {}", g.unresolved.join(" ; ")));
        }
        Ok(modules_js(&g))
    })
}

/// **Les réactions d'un backend**, et ce que ses montres en disent : chaque
/// réaction déclarée (son nom de manifeste, sa description, ses sujets, sa
/// politique), le nombre de runs et les erreurs du réacteur, et l'état de
/// l'index (`index_states` : les montres, le retard des fichiers).
pub fn reactions_du_backend(b: &crate::backend::Backend) -> Value {
    let prepared = b.prepared();
    let reactions: Vec<Value> = prepared
        .reaction_graphs()
        .iter()
        .map(|(nom, t)| {
            let description = prepared
                .manifest
                .reactions
                .get(nom)
                .and_then(|a| a.description.clone())
                .unwrap_or_else(|| t.description().to_string());
            json!({ "name": nom, "description": description, "on": t.on(), "policy": format!("{:?}", t.policy()) })
        })
        .collect();
    json!({
        "reactions": reactions,
        "runs": b.reaction_runs(),
        "errors": b.reaction_errors(),
        "index": b.index_states().unwrap_or_else(|e| json!({ "error": e })),
    })
}

/// Le script des modules d'un graphe, puis son entrée, son démarrage et ce qui
/// ne s'est pas résolu (dit à la console, refusé par le registre s'il s'exécute).
pub fn modules_js(g: &crate::components::modules::Graph) -> String {
    let mut js = g.script();
    js.push_str(&format!(
        "__rag3weaver.entree = {};
__rag3weaver.demarrage = {};
__rag3weaver.frontieres = {};
__rag3weaver.vides = {};
",
        serde_json::to_string(&g.entry).unwrap(),
        serde_json::to_string(&g.boot).unwrap(),
        serde_json::to_string(&g.modules.values().filter(|m| m.exports_only_components).map(|m| m.id.as_str()).collect::<Vec<_>>()).unwrap(),
        serde_json::to_string(&g.modules.values().filter(|m| m.empty_source).map(|m| m.id.as_str()).collect::<Vec<_>>()).unwrap()
    ));
    for u in &g.unresolved {
        js.push_str(&format!("console.warn({});
", serde_json::to_string(u).unwrap()));
    }
    js
}

// ─── Les routes ─────────────────────────────────────────────────────────────

/// Les paramètres d'une URL, décodés.
fn parametres(url: &str) -> Vec<(String, String)> {
    let Some((_, q)) = url.split_once('?') else { return Vec::new() };
    q.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (decoder(k), decoder(v))
        })
        .collect()
}

fn decoder(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => out.push(b' '),
            b'%' if i + 2 < b.len() => {
                match u8::from_str_radix(std::str::from_utf8(&b[i + 1..i + 3]).unwrap_or("zz"), 16) {
                    Ok(v) => {
                        out.push(v);
                        i += 2;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn entete<'a>(request: &'a tiny_http::Request, nom: &'static str) -> Option<&'a str> {
    request.headers().iter().find(|h| h.field.equiv(nom)).map(|h| h.value.as_str())
}

/// Le jeton porté par le cookie de l'IDE, s'il y en a un.
/// The user cookie (the title of a human), set by the entry with a one-use code.
const COOKIE_USER: &str = "rag3weaver_user";
/// **The user's title lasts in her browser** (c7, 22 Nov 2026: entering as a human is one gesture): a year.
const TITRE_DURE_S: u64 = 365 * 24 * 3600;

/// A cookie of the request by its name.
fn cookie(request: &tiny_http::Request, nom: &str) -> Option<String> {
    entete(request, "Cookie")?.split(';').filter_map(|c| c.trim().split_once('=')).find(|(k, _)| *k == nom).map(|(_, v)| v.to_string())
}

fn jeton_du_cookie(request: &tiny_http::Request) -> Option<String> {
    entete(request, "Cookie")?
        .split(';')
        .filter_map(|c| c.trim().split_once('='))
        .find(|(k, _)| *k == COOKIE)
        .map(|(_, v)| v.to_string())
}

/// **L'outil que la vue recherche appelle** (`Search.tsx`) : une ligne de « mes
/// recherches » faite par lui est `relancable` depuis la vue, que la vue ne
/// nomme pas d'outil.
pub const SEARCH_VIEW_TOOL: &str = "search_code";

/// **Les vues portées sur la page nouvelle** (page 08) : `/ide/code/<id>/<vue>…`
/// pour ces vues est servi par le bundle ; les autres, par l'ancienne page.
const VUES_PORTEES: &[&str] = &["chat", "fichier", "recherche", "recherches", "taches", "bilans", "arbre", "symbole", "graphe", "dag", "reactions", "propositions", "workflow"];

fn vue_portee(path: &str) -> bool {
    let Some(reste) = path.strip_prefix("/ide/code/") else { return false };
    let mut parts = reste.split('/').filter(|s| !s.is_empty());
    let _id = parts.next();
    parts.next().is_some_and(|vue| VUES_PORTEES.contains(&vue))
}

/// Un fichier du bundle de l'IDE, embarqué (`templates/ide/app/<nom>`) ; absent,
/// un bâti sans `scripts/ide_bundle.sh` : la réponse le dit.
fn bundle(nom: &str) -> Vec<u8> {
    crate::builtin_templates::get(&format!("ide/app/{nom}"))
        .map(<[u8]>::to_vec)
        .unwrap_or_else(|| format!("/* le bundle de l'IDE n'est pas embarqué : scripts/ide_bundle.sh ({nom}) */").into_bytes())
}

fn reponse_octets(statut: u16, type_: &str, corps: Vec<u8>) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    tiny_http::Response::from_data(corps)
        .with_status_code(statut)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], type_.as_bytes()).expect("en-tête littéral"))
        .with_header(tiny_http::Header::from_bytes(&b"Cache-Control"[..], &b"no-cache"[..]).expect("en-tête littéral"))
}

fn reponse(statut: u16, type_: &str, corps: String) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    tiny_http::Response::from_string(corps)
        .with_status_code(statut)
        .with_header(tiny_http::Header::from_bytes(&b"Content-Type"[..], type_.as_bytes()).expect("en-tête littéral"))
}

fn json_(statut: u16, v: &Value) -> tiny_http::Response<std::io::Cursor<Vec<u8>>> {
    reponse(statut, "application/json", v.to_string())
}

/// **Sert une requête de l'IDE.** `attendu` est `Bearer <jeton>` quand l'hôte
/// en exige un ; le cookie de l'IDE, ou l'en-tête, le portent.
pub fn servir(host: &Arc<DaemonHost>, mut request: tiny_http::Request, attendu: Option<&str>) {
    let method = request.method().as_str().to_string();
    let url = request.url().to_string();
    let path = url.split('?').next().unwrap_or("").to_string();
    let params = parametres(&url);
    let param = |k: &str| params.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let juste = |jeton: &str| attendu.is_none_or(|a| crate::daemon_host::same_token(&format!("Bearer {jeton}"), a));

    // **The entry by a one-use code** (21 Nov 2026): the code that `rag3weaver-backend ide` asked with
    // the user's token becomes the user cookie (the title of a human), and the URL loses it.
    if method == "GET" && path == "/ide/entrer" && param("code").is_some() {
        let r = match param("code").and_then(|c| host.redeem_entry_code(&c)) {
            Some(u) => {
                let cookie = format!("{COOKIE_USER}={u}; HttpOnly; SameSite=Strict; Path={PREFIX}; Max-Age={TITRE_DURE_S}");
                tiny_http::Response::from_string(String::new())
                    .with_status_code(303)
                    .with_header(tiny_http::Header::from_bytes(&b"Location"[..], &b"/ide/"[..]).expect("en-tête littéral"))
                    .with_header(tiny_http::Header::from_bytes(&b"Set-Cookie"[..], cookie.as_bytes()).expect("cookie ASCII"))
            }
            None => json_(403, &json!({ "ok": false, crate::daemon_host::BAD_TOKEN: true, "error": "entry code unknown, used or expired: ask a new URL of `rag3weaver-backend ide`" })),
        };
        let _ = request.respond(r);
        return;
    }
    // L'entrée : le jeton de l'URL devient le cookie, et l'URL le perd.
    if method == "GET" && path == "/ide/entrer" {
        let jeton = param("jeton").unwrap_or_default();
        let r = if juste(&jeton) {
            let cookie = format!("{COOKIE}={jeton}; HttpOnly; SameSite=Lax; Path={PREFIX}");
            let r = tiny_http::Response::from_string(String::new())
                .with_status_code(303)
                .with_header(tiny_http::Header::from_bytes(&b"Location"[..], &b"/ide/"[..]).expect("en-tête littéral"))
                .with_header(tiny_http::Header::from_bytes(&b"Set-Cookie"[..], cookie.as_bytes()).expect("cookie ASCII"));
            // An entry with the user's own token is hers: her title too (in service it differs from the host's token).
            if host.is_user_token(Some(&jeton)) {
                let humain = format!("{COOKIE_USER}={jeton}; HttpOnly; SameSite=Strict; Path={PREFIX}; Max-Age={TITRE_DURE_S}");
                r.with_header(tiny_http::Header::from_bytes(&b"Set-Cookie"[..], humain.as_bytes()).expect("cookie ASCII"))
            } else {
                r
            }
        } else {
            json_(403, &json!({ "ok": false, crate::daemon_host::BAD_TOKEN: true, "error": "jeton absent ou faux : l'URL d'entrée est donnée par `rag3weaver-backend ide`" }))
        };
        let _ = request.respond(r);
        return;
    }

    let porte = attendu.is_none()
        || entete(&request, "Authorization").is_some_and(|h| attendu.is_some_and(|a| crate::daemon_host::same_token(h, a)))
        || jeton_du_cookie(&request).is_some_and(|j| juste(&j))
        || host.is_user_token(cookie(&request, COOKIE_USER).as_deref());
    if !porte {
        let _ = request.respond(json_(
            403,
            &json!({ "ok": false, crate::daemon_host::BAD_TOKEN: true, "error": "pas de jeton : entrer par l'URL que donne `rag3weaver-backend ide`" }),
        ));
        return;
    }

    // **Who calls** (c7, 22 Nov 2026): the user's title (her cookie, or the terminal's header after a keystroke) makes a
    // human; the host's token alone, which an agent may hold, does not. The routes that grant ask for a human.
    let humain = host.is_user_token(cookie(&request, COOKIE_USER).as_deref()) || host.is_user_token(entete(&request, "X-Rag3weaver-User"));
    let refus_humain = || json!({ "ok": false, "error": "réservé à une réponse humaine : ouvre l'IDE depuis ta session (ton lanceur), ou réponds dans le terminal" });
    if !humain && matches!(path.as_str(), "/ide/propositions/appliquer" | "/ide/taches/fusionner") && method == "POST" {
        let _ = request.respond(json_(403, &refus_humain()));
        return;
    }
    match (method.as_str(), path.as_str()) {
        // **A route that hangs on purpose**, for the witness of the stacks read past a request's bound: it answers
        // when the witness releases it. Under `cfg(test)` only.
        #[cfg(test)]
        ("GET", "/ide/temoin/bloquee") => {
            blocked_route::a_route_blocked_on_purpose();
            let _ = request.respond(json_(200, &json!({ "ok": true })));
        }
        ("GET", "/ide/flux") => {
            let sujets = param("sujets").map(|s| s.split(',').filter(|x| !x.is_empty()).map(str::to_string).collect::<HashSet<_>>());
            let depuis = entete(&request, "Last-Event-ID").map(str::to_string).or_else(|| param("depuis")).and_then(|v| v.trim().parse::<u64>().ok());
            let ecrivain = request.into_writer();
            host.ide_flux().abonner_une_fenetre(ecrivain, sujets, depuis);
        }
        // **La page nouvelle** (page 08 du 25 octobre 2026) : le bundle React commité
        // sous templates/ide/app, embarqué avec les gabarits et servi d'ici — jamais
        // d'un CDN. L'accueil est porté ; une vue qui ne l'est pas encore est servie
        // par l'ancienne page, et `/ide/ancienne/…` la donne toujours.
        ("GET", "/ide/app.js") => {
            let _ = request.respond(reponse_octets(200, "text/javascript; charset=utf-8", bundle("app.js")));
        }
        // **Le flux partagé** (13 novembre 2026) : le `SharedWorker` qui tient un seul flux
        // pour tous les onglets d'un navigateur (`ui/ide/lib/flux-worker.ts`).
        ("GET", "/ide/flux-worker.js") => {
            let _ = request.respond(reponse_octets(200, "text/javascript; charset=utf-8", bundle("flux-worker.js")));
        }
        ("GET", "/ide/app.css") => {
            let _ = request.respond(reponse_octets(200, "text/css; charset=utf-8", bundle("app.css")));
        }
        // **Les thèmes communs** (Lucie, 7 et 8 novembre 2026 ; forêt et les suivants le
        // 13) : la liste des thèmes livrés, puis chaque fichier que le terminal embarque,
        // servi tel quel ; la page en tire ses couleurs et son animation. Un nom inconnu, 404.
        ("GET", "/ide/themes.json") => {
            let _ = request.respond(reponse(200, "application/json; charset=utf-8", json!(noms_des_themes()).to_string()));
        }
        ("GET", p) if p.starts_with("/ide/theme/") => {
            let nom = p.strip_prefix("/ide/theme/").and_then(|r| r.strip_suffix(".json")).unwrap_or_default();
            let _ = request.respond(match theme_livre(nom) {
                // A theme that gives only its principal colour gets its IDE tokens here, derived from « ruche » (30 Nov.
                // 2026): the IDE and the terminal, which read the themes from the host, read the same result.
                Some(octets) => match serde_json::from_slice::<Value>(octets) {
                    Ok(t) => reponse_octets(200, "application/json; charset=utf-8", crate::theme_derivation::derive_theme(t).to_string().into_bytes()),
                    Err(_) => reponse_octets(200, "application/json; charset=utf-8", octets.to_vec()),
                },
                None => reponse(404, "text/plain; charset=utf-8", format!("thème inconnu : {p} (les thèmes : /ide/themes.json)")),
            });
        }
