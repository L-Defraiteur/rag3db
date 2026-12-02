//! **Le client mince** : un serveur MCP qui ne possède rien (marche 3 de la
//! forme C, `docs/11-octobre-2026-arbre-principal/01-le-demon-possede-le-catalogue.md`).
//!
//! Le processus que Claude Code lance garde le protocole MCP entier
//! ([`crate::mcp`]) ; tout ce qui touche une base passe par l'hôte du démon
//! ([`crate::daemon_host`]) : décrire, appeler, rouvrir. C'est un autre
//! `impl Hote` — `traiter`, `servir` et leurs tests ne bougent pas.
//!
//! Le fil : une session d'abord (`POST /session`, le modèle de connexion de
//! PostgreSQL), puis `/open`, `/describe`, `/call`, chacun portant l'en-tête
//! [`crate::daemon_host::SESSION_HEADER`].
//!
//! **Deux refus, jamais muets** :
//!
//! - **une session que l'hôte ne connaît plus** (il a redémarré, ou elle a été
//!   fermée) : l'appel n'a pas été joué — l'hôte refuse avant —, donc le
//!   client en rouvre une **une fois**, le dit sur stderr, et rejoue. Si l'hôte
//!   refuse encore, l'appel rend son refus, nommé ;
//! - **une réouverture de la base** (`transient`) : l'appel a croisé une base
//!   à rouvrir ; il n'a pas abouti et **n'est pas rejoué** — c'est à l'agent
//!   de juger, comme le chat le fait depuis toujours. Le texte le dit.
//!
//! Ce que ce module ne fait pas encore, et qui vient à la marche 4 (cycle de vie,
//! arbre principal) : trouver l'hôte par `daemon.json`, le lancer par
//! `Serveur::assurer`, et l'outil « état du démon » quand il manque. Ici
//! l'adresse est donnée (`--daemon`), et un hôte injoignable est un refus au
//! démarrage.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde_json::{json, Value};

use crate::daemon_host::SESSION_HEADER;
use crate::mcp::Hote;

/// Un échec d'un message à l'hôte : son texte, et s'il est transitoire (une
/// base rouverte pendant l'appel).
#[derive(Debug, Clone, PartialEq)]
pub struct OpError {
    pub error: String,
    pub transient: bool,
}

/// Où joindre l'hôte : son adresse et le jeton local de `daemon.json`.
#[derive(Debug, Clone, PartialEq)]
pub struct Endpoint {
    pub address: String,
    pub token: Option<String>,
}

impl Endpoint {
    /// Une adresse forcée (`--daemon`) : le jeton vient de `daemon.json` s'il
    /// décrit cette adresse-là, sinon aucun (un hôte lancé à la main par un
    /// témoin, sans jeton).
    pub fn forced(address: &str) -> Self {
        let token = crate::daemon_lifecycle::read().filter(|f| f.address == address).map(|f| f.token);
        Self { address: address.to_string(), token }
    }
}

impl From<crate::daemon_lifecycle::DaemonFile> for Endpoint {
    fn from(f: crate::daemon_lifecycle::DaemonFile) -> Self {
        Self { address: f.address, token: Some(f.token) }
    }
}

/// **D'où vient un hôte désigné** (marche 5, première part) : un `daemon.json`
/// qui n'est pas celui de ce poste — copié depuis l'autre poste, ou rendu par
/// une commande (`ssh luciepc cat …/daemon.json`). Le jeton n'est jamais un
/// argument : il vient de cette source, et se relit quand l'hôte le refuse.
#[derive(Debug, Clone, PartialEq)]
pub enum DaemonSource {
    File(PathBuf),
    Command(String),
}

impl DaemonSource {
    /// Lire l'adresse et le jeton.
    pub fn read(&self) -> Result<crate::daemon_lifecycle::DaemonFile, String> {
        let octets = match self {
            DaemonSource::File(p) => std::fs::read(p).map_err(|e| format!("{self} : {e}"))?,
            DaemonSource::Command(c) => {
                let sortie = std::process::Command::new("sh")
                    .args(["-c", c])
                    .stdin(std::process::Stdio::null())
                    .output()
                    .map_err(|e| format!("{self} : {e}"))?;
                if !sortie.status.success() {
                    return Err(format!(
                        "{self} : {} — {}",
                        sortie.status,
                        String::from_utf8_lossy(&sortie.stderr).trim()
                    ));
                }
                sortie.stdout
            }
        };
        serde_json::from_slice(&octets).map_err(|e| format!("{self} : pas un daemon.json ({e})"))
    }
}

impl std::fmt::Display for DaemonSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DaemonSource::File(p) => write!(f, "le daemon.json désigné {}", p.display()),
            DaemonSource::Command(c) => write!(f, "la commande du daemon.json désigné `{c}`"),
        }
    }
}

/// Un hôte désigné : sa source, et l'adresse qui remplace la sienne (un
/// tunnel), s'il y en a une.
#[derive(Debug, Clone, PartialEq)]
pub struct Designated {
    pub source: DaemonSource,
    pub address: Option<String>,
}

impl Designated {
    pub fn endpoint(&self) -> Result<Endpoint, String> {
        let fiche = self.source.read()?;
        Ok(Endpoint { address: self.address.clone().unwrap_or(fiche.address), token: Some(fiche.token) })
    }
}

/// **Le client d'un backend hébergé** par un démon.
pub struct DaemonClient {
    agent: ureq::Agent,
    /// L'adresse de base et le jeton : ils changent quand l'hôte est relancé.
    endpoint: Mutex<(String, Option<String>)>,
    /// L'exécutable qui relance l'hôte quand il ne répond plus (marche 4) ;
    /// `None` pour une adresse forcée : on ne relance pas l'hôte d'un autre.
    relaunch: Option<PathBuf>,
    /// Un hôte désigné : sa source se relit quand il refuse le jeton.
    designated: Option<Designated>,
    manifest: PathBuf,
    client: String,
    keys: Vec<String>,
    session: Mutex<String>,
    /// The host this client knows (its address and `started_at`), read in its daemon.json: another one there means a
    /// restarted host, which does not know this session ([`Self::follow_restart`]).
    known_host: Mutex<Option<(String, u64)>>,
    name: String,
    version: u32,
    /// Le délai de l'agent gardé ([`crate::daemon::Delais::reponse`]), que disent ses refus.
    delai: std::time::Duration,
}

impl DaemonClient {
    /// **Se brancher** : une session, puis `open` du manifeste. Un hôte
    /// injoignable, ou un manifeste qu'il refuse, est une erreur ici — au
    /// démarrage, pas au premier appel.
    pub fn connect(address: &str, manifest: &Path, client: &str, keys: Vec<String>) -> Result<Self, String> {
        Self::attach(Endpoint::forced(address), None, manifest, client, keys)
    }

    /// Se brancher sur `endpoint` ; `relaunch` donné, un hôte qui ne répond
    /// plus est relancé par [`crate::daemon_lifecycle::ensure`] à l'appel
    /// suivant, la session rouverte et l'appel rejoué une fois.
    pub fn attach(
        endpoint: Endpoint,
        relaunch: Option<PathBuf>,
        manifest: &Path,
        client: &str,
        keys: Vec<String>,
    ) -> Result<Self, String> {
        let manifest = std::fs::canonicalize(manifest)
            .map_err(|e| format!("manifeste {} : {e}", manifest.display()))?;
        Self::attach_as_sent(endpoint, relaunch, manifest, client, keys)
    }

    /// Se brancher en envoyant le chemin du manifeste **tel quel** : l'hôte
    /// l'ouvre chez lui.
    fn attach_as_sent(
        endpoint: Endpoint,
        relaunch: Option<PathBuf>,
        manifest: PathBuf,
        client: &str,
        keys: Vec<String>,
    ) -> Result<Self, String> {
        Self::attach_as_sent_avec(endpoint, relaunch, manifest, client, keys, crate::daemon::Delais::lus().reponse)
    }

    /// [`Self::attach_as_sent`], l'agent gardé borné à `delai` pour tous ses appels.
    fn attach_as_sent_avec(
        endpoint: Endpoint,
        relaunch: Option<PathBuf>,
        manifest: PathBuf,
        client: &str,
        keys: Vec<String>,
        delai: std::time::Duration,
    ) -> Result<Self, String> {
        let agent = crate::daemon::agent_borne(delai);
        let base = crate::daemon::base_url(&endpoint.address);
        let session = open_session(&agent, &base, endpoint.token.as_deref(), client, &keys, delai)?;
        let mut me = Self {
            agent,
            endpoint: Mutex::new((base, endpoint.token)),
            relaunch,
            designated: None,
            manifest,
            client: client.to_string(),
            keys,
            session: Mutex::new(session),
            known_host: Mutex::new(None),
            name: String::new(),
            version: 0,
            delai,
        };
        let ouvert = me
            .op("/open", json!({ "manifest": me.manifest }))
            .map_err(|e| format!("l'hôte {} n'ouvre pas ce backend : {}", me.base(), e.error))?;
        me.name = ouvert["describe"]["name"].as_str().unwrap_or("").to_string();
        me.version = ouvert["describe"]["version"].as_u64().unwrap_or(0) as u32;
        Ok(me)
    }

    /// **Se brancher sur un hôte désigné** : l'adresse et le jeton de sa
    /// source ; un jeton refusé relit la source une fois.
    pub fn attach_designated(designated: Designated, manifest: &Path, client: &str, keys: Vec<String>) -> Result<Self, String> {
        // **Le manifeste est celui de l'hôte** : sur un autre poste, il n'existe
        // peut-être pas ici. Un chemin absolu part tel quel, l'hôte l'ouvre chez
        // lui ; un chemin relatif ne dirait rien là-bas.
        if !manifest.is_absolute() {
            return Err(format!(
                "manifeste {} : un hôte désigné l'ouvre à son chemin à lui — donnez un chemin absolu",
                manifest.display()
            ));
        }
        let endpoint = designated.endpoint()?;
        let mut me = Self::attach_as_sent(endpoint, None, manifest.to_path_buf(), client, keys)
            .map_err(|e| format!("{e} — jeton et adresse lus dans {}", designated.source))?;
        me.designated = Some(designated);
        Ok(me)
    }

    /// **Follow a restarted host** (scenario 1 of the night of 20 November 2026): after a restart, the host knew a
    /// client's session only at its next tool call, and the IDE listed no agent. `Ok(true)` when the host changed and a
    /// new session was opened; `Ok(false)` when it is the same host.
    ///
    /// The daemon.json is read where it is local (the designated file, this machine's, or the one of a forced address
    /// when it describes it), never by a command (an ssh per tick): nothing goes to the host while it stays the same,
    /// so a host left alone still stops when idle.
    pub fn follow_restart(&self) -> Result<bool, String> {
        let fiche = match &self.designated {
            Some(Designated { source: DaemonSource::File(p), .. }) => DaemonSource::File(p.clone()).read().ok(),
            Some(_) => None,
            None => crate::daemon_lifecycle::read().filter(|f| self.relaunch.is_some() || crate::daemon::base_url(&f.address) == self.base()),
        };
        let Some(fiche) = fiche else { return Ok(false) };
        let adresse = self.designated.as_ref().and_then(|d| d.address.clone()).unwrap_or_else(|| fiche.address.clone());
        let hote = (adresse.clone(), fiche.started_at);
        let mut connu = self.known_host.lock().unwrap_or_else(|p| p.into_inner());
        match connu.as_ref() {
            None => {
                *connu = Some(hote);
                return Ok(false);
            }
            Some(h) if *h == hote => return Ok(false),
            Some(_) => {}
        }
        let base = crate::daemon::base_url(&adresse);
        let session = open_session(&self.agent, &base, Some(&fiche.token), &self.client, &self.keys, self.delai)?;
        eprintln!("[mcp] l'hôte a redémarré ({adresse}, démarré à {}) : une session neuve y est ouverte, sans attendre un appel", fiche.started_at);
        *self.endpoint.lock().unwrap_or_else(|p| p.into_inner()) = (base, Some(fiche.token));
        *self.session.lock().unwrap_or_else(|p| p.into_inner()) = session;
        *connu = Some(hote);
        Ok(true)
    }

    /// L'hôte désigné a refusé le jeton : relire la source, une session neuve,
    /// le backend rouvert.
    fn relire_le_jeton(&self, d: &Designated) -> Result<(), OpError> {
        let refus = |e: String| OpError { error: format!("jeton local refusé par l'hôte {}, relu dans {} : {e}", self.base(), d.source), transient: false };
        let endpoint = d.endpoint().map_err(refus)?;
        let base = crate::daemon::base_url(&endpoint.address);
        let session = open_session(&self.agent, &base, endpoint.token.as_deref(), &self.client, &self.keys, self.delai).map_err(refus)?;
        eprintln!("[mcp] l'hôte désigné a refusé le jeton : relu dans {}, une session neuve", d.source);
        *self.endpoint.lock().unwrap_or_else(|p| p.into_inner()) = (base, endpoint.token);
        *self.session.lock().unwrap_or_else(|p| p.into_inner()) = session;
        Ok(())
    }

    fn base(&self) -> String {
        self.endpoint.lock().unwrap_or_else(|p| p.into_inner()).0.clone()
    }

    fn token(&self) -> Option<String> {
        self.endpoint.lock().unwrap_or_else(|p| p.into_inner()).1.clone()
    }

    /// Les réactions que l'hôte a montées pour ce backend, telles que `open`
    /// les rend — pour la ligne d'annonce.
    pub fn reactions(&self) -> Vec<String> {
        self.op("/open", json!({ "manifest": self.manifest }))
            .ok()
            .and_then(|v| v["reactions"].as_array().cloned())
            .map(|a| a.iter().filter_map(|r| r.as_str().map(str::to_string)).collect())
            .unwrap_or_default()
    }

    /// **Fermer la session** en partant (`DELETE /session`), au mieux : un hôte
    /// déjà parti n'empêche pas le client de sortir.
    pub fn close(&self) {
        let session = self.session();
        let mut requete = self.agent.delete(format!("{}/session", self.base())).header(SESSION_HEADER, &session);
        if let Some(t) = self.token() {
            requete = requete.header("Authorization", &format!("Bearer {t}"));
        }
        let _ = requete.call();
    }

    /// L'identifiant de la session en cours.
    pub fn session(&self) -> String {
        self.session.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    /// `GET /etat` de l'hôte, jeton compris.
    pub fn daemon_state(&self) -> Result<Value, String> {
        let mut requete = self.agent.get(format!("{}/etat", self.base()));
        if let Some(t) = self.token() {
            requete = requete.header("Authorization", &format!("Bearer {t}"));
        }
        let mut r = requete.call().map_err(|e| format!("l'hôte {} ne répond pas : {e}", self.base()))?;
        let texte = r.body_mut().read_to_string().map_err(|e| e.to_string())?;
        serde_json::from_str(&texte).map_err(|e| format!("état illisible ({e}) : {texte}"))
    }

    /// **Un message `op`** à l'hôte. Une session inconnue est rouverte une
    /// fois et le message rejoué — il n'avait pas été joué. Un hôte qui ne
    /// répond plus est relancé (si ce client sait le faire), la session
    /// rouverte, le backend rouvert, et le message rejoué une fois : la
    /// connexion refusée prouve qu'il n'avait pas été reçu.
    /// **The state of the index of this session's view, now** (`POST /index_state`): what a read would say, without
    /// waiting (`ready`, the estimates). The index watch of the thin client polls it.
    pub fn index_state(&self, view: Option<&Value>) -> Result<Value, String> {
        self.index_state_of(view, false)
    }

    /// [`Self::index_state`], the vectors owed too when `vectors`.
    pub fn index_state_of(&self, view: Option<&Value>, vectors: bool) -> Result<Value, String> {
        self.op("/index_state", json!({ "manifest": self.manifest, "view": view, "vectors": vectors })).map_err(|e| e.error)
    }

    pub fn op(&self, route: &str, body: Value) -> Result<Value, OpError> {
        let premier = match self.envoyer(route, &body) {
            Err(Injoignable(e)) => match &self.relaunch {
                None => return Err(OpError { error: e, transient: false }),
                Some(exe) => {
                    self.relancer(exe, &e)?;
                    if route != "/open" {
                        self.envoyer("/open", &json!({ "manifest": self.manifest })).map_err(OpError::from)?;
                    }
                    self.envoyer(route, &body).map_err(OpError::from)?
                }
            },
            autre => autre.map_err(OpError::from)?,
        };
        // Un jeton refusé (l'hôte désigné a redémarré) : la source relue, et le
        // message rejoué une fois — refusé avant d'être joué.
        let premier = match &self.designated {
            Some(d) if premier[crate::daemon_host::BAD_TOKEN] == json!(true) => {
                self.relire_le_jeton(d)?;
                if route != "/open" {
                    self.envoyer("/open", &json!({ "manifest": self.manifest })).map_err(OpError::from)?;
                }
                let encore = self.envoyer(route, &body).map_err(OpError::from)?;
                if encore[crate::daemon_host::BAD_TOKEN] == json!(true) {
                    return Err(OpError {
                        error: format!("jeton local refusé par l'hôte {} même relu dans {}", self.base(), d.source),
                        transient: false,
                    });
                }
                encore
            }
            // **Un hôte relancé derrière la même adresse** (la socket de l'unité
            // systemd, 18 octobre 2026) : la connexion passe, mais le jeton est
            // neuf. Le client qui découvre son hôte relit daemon.json (par
            // `relancer`, qui ne lance rien sous l'unité) et rejoue une fois.
            None if premier[crate::daemon_host::BAD_TOKEN] == json!(true) => match &self.relaunch {
                Some(exe) => {
                    self.relancer(exe, "jeton refusé : l'hôte a redémarré derrière la même adresse")?;
                    if route != "/open" {
                        self.envoyer("/open", &json!({ "manifest": self.manifest })).map_err(OpError::from)?;
                    }
                    let encore = self.envoyer(route, &body).map_err(OpError::from)?;
                    if encore[crate::daemon_host::BAD_TOKEN] == json!(true) {
                        return Err(OpError {
                            error: format!("jeton local refusé par l'hôte {} même après relecture de daemon.json", self.base()),
                            transient: false,
                        });
                    }
                    encore
                }
                None => premier,
            },
            _ => premier,
        };
        let reponse = if premier["unknownSession"] == json!(true) {
            let nouvelle = open_session(&self.agent, &self.base(), self.token().as_deref(), &self.client, &self.keys, self.delai)
                .map_err(|e| OpError { error: e, transient: false })?;
            eprintln!(
                "[mcp] l'hôte ne connaissait plus la session ({}) : une autre est ouverte, et le \
                 message rejoué — il n'avait pas été joué",
                premier["error"].as_str().unwrap_or("?")
            );
            *self.session.lock().unwrap_or_else(|p| p.into_inner()) = nouvelle;
            self.envoyer(route, &body).map_err(OpError::from)?
        } else {
            premier
        };
        if reponse["ok"] == json!(true) {
            Ok(reponse["result"].clone())
        } else {
            Err(OpError {
                error: reponse["error"].as_str().unwrap_or("réponse sans erreur nommée").to_string(),
                transient: reponse["transient"] == json!(true),
            })
        }
    }

    /// L'hôte ne répond plus : l'assurer de nouveau (un seul relancement même
    /// si plusieurs clients le voient ensemble), puis une session neuve.
    fn relancer(&self, exe: &Path, cause: &str) -> Result<(), OpError> {
        eprintln!("[mcp] l'hôte ne répond plus ({cause}) : il est assuré de nouveau");
        let fiche = crate::daemon_lifecycle::ensure(exe)
            .map_err(|m| OpError { error: format!("l'hôte {} : {}", m.state(), m.reason()), transient: false })?;
        let endpoint = Endpoint::from(fiche);
        let base = crate::daemon::base_url(&endpoint.address);
        let session = open_session(&self.agent, &base, endpoint.token.as_deref(), &self.client, &self.keys, self.delai)
            .map_err(|e| OpError { error: e, transient: false })?;
        *self.endpoint.lock().unwrap_or_else(|p| p.into_inner()) = (base, endpoint.token);
        *self.session.lock().unwrap_or_else(|p| p.into_inner()) = session;
        Ok(())
    }

    fn envoyer(&self, route: &str, body: &Value) -> Result<Value, Envoi> {
        let session = self.session();
        let base = self.base();
        let mut requete = self
            .agent
            .post(format!("{base}{route}"))
            .header("content-type", "application/json")
            .header(SESSION_HEADER, &session);
        if let Some(t) = self.token() {
            requete = requete.header("Authorization", &format!("Bearer {t}"));
        }
        let mut reponse = requete.send(body.to_string()).map_err(|e| classer(&base, e))?;
        let texte = reponse
            .body_mut()
            .read_to_string()
            .map_err(|e| Autre(format!("réponse de l'hôte illisible : {e}")))?;
        serde_json::from_str(&texte).map_err(|e| Autre(format!("réponse de l'hôte illisible ({e}) : {texte}")))
    }
}

/// Pourquoi un envoi n'a pas de réponse :
/// - **l'hôte n'a pas été joint** (connexion refusée, hôte introuvable) : le
///   message n'a pas été reçu, on peut relancer l'hôte et le rejouer ;
/// - **la connexion a été coupée pendant l'appel** (remise à zéro, fin
///   prématurée, délai de lecture) : le message a pu être joué — on ne le
///   rejoue pas, on le dit, transitoire (l'hôte redémarrait, 11 octobre 2026) ;
/// - sa réponse ne se lit pas.
enum Envoi {
    Injoignable(String),
    Coupure(String),
    Autre(String),
}
use Envoi::{Autre, Coupure, Injoignable};

fn classer(base: &str, e: ureq::Error) -> Envoi {
    let jamais_recu = match &e {
        ureq::Error::ConnectionFailed | ureq::Error::HostNotFound => true,
        ureq::Error::Io(io) => matches!(
            io.kind(),
            std::io::ErrorKind::ConnectionRefused | std::io::ErrorKind::AddrNotAvailable | std::io::ErrorKind::NotFound
        ),
        _ => false,
    };
    if jamais_recu {
        Injoignable(format!("l'hôte {base} ne répond pas : {e}"))
    } else {
        Coupure(format!(
            "la connexion à l'hôte {base} a été coupée pendant l'appel ({e}) : il a pu être joué ou non, \
             il n'est pas rejoué — l'hôte redémarrait peut-être ; vérifiez avant de le refaire"
        ))
    }
}

impl From<Envoi> for OpError {
    fn from(e: Envoi) -> Self {
        match e {
            Injoignable(error) | Autre(error) => OpError { error, transient: false },
            // Son texte dit déjà ce qui s'est passé ; « transitoire » ici voudrait
            // dire « la base s'est rouverte », ce qui serait faux.
            Coupure(error) => OpError { error, transient: false },
        }
    }
}

/// **The Claude Code session that runs this thin client** (page 02 of 20 November 2026): its ancestor `claude`, then
/// that process's entry in Claude Code's registry (`~/.claude/sessions/<pid>.json`: `sessionId`, `name`), else the
/// card the hook wrote (`mail::fiche_du_pid`). `None` outside a Claude Code session.
fn claude_de_l_appelant() -> Option<Value> {
    let maison = std::path::PathBuf::from(std::env::var_os("HOME")?);
    claude_de(std::process::id(), &maison)
}

/// [`claude_de_l_appelant`] from the process `depuis`, under the home `maison`.
pub(crate) fn claude_de(depuis: u32, maison: &Path) -> Option<Value> {
    let (pid, _) = crate::mail::ancetre_claude(depuis)?;
    claude_du_registre(&maison.join(".claude/sessions"), pid).or_else(|| crate::mail::fiche_du_pid(pid).map(|f| json!({ "session_id": f.session_id, "pid": pid })))
}

/// A Claude Code process's entry in the registry `dir`: `{session_id, name, pid}`, or `None` without a `sessionId`.
pub(crate) fn claude_du_registre(dir: &Path, pid: u32) -> Option<Value> {
    let v: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(format!("{pid}.json"))).ok()?).ok()?;
    let session = v["sessionId"].as_str().filter(|s| !s.is_empty())?;
    Some(json!({ "session_id": session, "name": v["name"], "pid": pid }))
}

/// **The host's tools of the views**, served by the thin client beside the backend's (page 02 of 20 November 2026).
pub fn outils_des_vues() -> Vec<Value> {
    vec![
        json!({
            "name": "views",
            "description": "Les vues que cette session peut lire sur ce backend (le backend, les couches de branche et de worktree suivies), et l'active avec sa source (session, ou défaut). Chaque réponse de lecture dit aussi la vue lue (view).",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "list_instances",
            "description": "The instances of templates this backend's tools are attached to (instances/<id>.json): for each, its id, its tool, its template and its version (vN, date, imprint), its values and its owner. Read from the files at each call.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        }),
        json!({
            "name": "open_view",
            "description": "Crée, sur le poste de l'hôte, un worktree pour le lot `lot` sous le dossier de cette session (~/git_workspaces/<dossier>/<jj-mm-aaaa>-<lot>), sur une branche neuve <dossier>/<lot> depuis origin/master, sous-module compris, et le note pour la session. Rend son nom, son chemin, sa branche et son target. Refuse l'arbre de Lucie, sairen, le dossier d'une autre session, un chemin hors du dossier de la session ou déjà pris. `session_dir` : le dossier, quand la table des dossiers ne le dit pas.",
            "inputSchema": { "type": "object", "properties": { "lot": { "type": "string", "minLength": 1 }, "session_dir": { "type": "string", "minLength": 1 } }, "required": ["lot"], "additionalProperties": false }
        }),
        json!({
            "name": "close_view",
            "description": "Ferme une vue que l'hôte a ouverte pour cette session (`name`, tel que open_view l'a rendu) : retire son worktree et son target, oublie la vue, et la session relit le backend. Refuse, en le disant, une vue ouverte ailleurs (l'arbre de Lucie compris), un arbre sale (sous-module compris), des commits qu'aucune branche distante ne porte, un processus qui y travaille. Sa couche finit ; ses générations restent, sauf `purge: true`, qui les retire.",
            "inputSchema": { "type": "object", "properties": { "name": { "type": "string", "minLength": 1 }, "keep": { "type": "boolean", "description": "garder les générations de la vue dans la base (par défaut, une vue fermée ne laisse rien derrière elle)" }, "purge": { "type": "boolean", "description": "ancien nom : false garde les générations, comme keep" } }, "required": ["name"], "additionalProperties": false }
        }),
        json!({
            "name": "use_view",
            "description": "Rend la vue `name` active pour cette session, et pour tout client de la même session Claude Code ; l'hôte la garde. Un outil de lecture appelé sans `view` la lit. `name` : backend, le nom d'une couche (refs/heads/…, worktree:<chemin>), ou le chemin absolu d'un worktree suivi. Un nom inconnu refuse en listant les vues connues.",
            "inputSchema": { "type": "object", "properties": { "name": { "type": "string", "minLength": 1 } }, "required": ["name"], "additionalProperties": false }
        }),
        // **A backend created from a shipped template** (lot 10d2b, 30 November 2026), served at once by the host.
        json!({
            "name": "create_backend",
            "description": "Crée un backend depuis un gabarit livré (notebook, memory, code…) sous un nom neuf, servi aussitôt par l'hôte. Un nom pris est refusé, jamais écrasé. Rend son manifeste et l'id sous lequel l'hôte le sert.",
            "inputSchema": { "type": "object", "properties": { "template": { "type": "string", "minLength": 1 }, "name": { "type": "string", "minLength": 1 } }, "required": ["template", "name"], "additionalProperties": false }
        }),
        // **A graph's question answered** (Qc, 2 December 2026): the call resumes.
        json!({
            "name": "answer_question",
            "description": "Répond à la question d'un graphe : `handle` est celle que son appel a rendue avec le statut question, `answer` l'un de ses choix. L'appel reprend et rend son résultat, ou sa question suivante. Une réponse hors des choix est refusée avec leur liste.",
            "inputSchema": { "type": "object", "properties": { "handle": { "type": "string", "minLength": 1 }, "answer": {} }, "required": ["handle", "answer"], "additionalProperties": false }
        }),
    ]
}

/// **One call of a session, without a backend** (`rag3weaver-backend ouvrir`, 21 November 2026): a session opened, the
/// route posted under it, the session closed. For the routes of the host that need a caller but no manifest
/// (`/dossiers/ouvrir`).
pub fn session_call(endpoint: &Endpoint, client: &str, route: &str, body: Value) -> Result<Value, String> {
    let delai = crate::daemon::Delais::lus().reponse;
    let agent = crate::daemon::agent_borne(delai);
    let base = crate::daemon::base_url(&endpoint.address);
    let token = endpoint.token.as_deref();
    let session = open_session(&agent, &base, token, client, &[], delai)?;
    let mut requete = agent.post(format!("{base}{route}")).header("content-type", "application/json").header(SESSION_HEADER, &session);
    if let Some(t) = token {
        requete = requete.header("Authorization", &format!("Bearer {t}"));
    }
    let rendu = requete.send(body.to_string()).map_err(|e| format!("{base}{route} : {e}")).and_then(|mut r| {
        let texte = r.body_mut().read_to_string().map_err(|e| format!("réponse de l'hôte illisible : {e}"))?;
        serde_json::from_str::<Value>(&texte).map_err(|e| format!("réponse de l'hôte illisible ({e}) : {texte}"))
    });
    let mut fin = agent.delete(format!("{base}/session")).header(SESSION_HEADER, &session);
    if let Some(t) = token {
        fin = fin.header("Authorization", &format!("Bearer {t}"));
    }
    let _ = fin.call();
    rendu
}

fn open_session(
    agent: &ureq::Agent,
    base: &str,
    token: Option<&str>,
    client: &str,
    keys: &[String],
    delai: std::time::Duration,
) -> Result<String, String> {
    // Le pid, pour que l'hôte ferme la session si ce client meurt sans la
    // fermer (tué, ou abandonné par la sonde de `claude mcp get`).
    let mut corps = json!({ "client": client, "keys": keys, "pid": std::process::id() });
    // The Claude Code session that calls: its view, kept by the host, is found again (page 02 of 20 November 2026).
    if let Some(claude) = claude_de_l_appelant() {
        corps["claude"] = claude;
    }
    let corps = corps.to_string();
    let mut requete = agent.post(format!("{base}/session")).header("content-type", "application/json");
    if let Some(t) = token {
        requete = requete.header("Authorization", &format!("Bearer {t}"));
    }
    let mut reponse = requete
        .send(corps)
        .map_err(|e| match e {
            ureq::Error::Timeout(_) => format!("pas de session auprès de l'hôte {base} : {}", crate::daemon::ne_repond_pas(&format!("{base}/session"), delai)),
            e => format!("pas de session auprès de l'hôte {base} : {base} ne répond pas : {e}"),
        })?;
    let statut = reponse.status().as_u16();
    let texte = reponse.body_mut().read_to_string().map_err(|e| e.to_string())?;
    if statut != 200 {
        return Err(format!("pas de session auprès de l'hôte {base} : refus {statut} — {texte}"));
    }
    let v: Value = serde_json::from_str(&texte).map_err(|e| format!("session illisible ({e}) : {texte}"))?;
    v["session"]
        .as_str()
        .map(str::to_string)
        .ok_or_else(|| format!("l'hôte {base} n'a pas rendu de session : {texte}"))
}

impl Hote for DaemonClient {
    fn nom(&self) -> String {
        self.name.clone()
    }

    fn version(&self) -> u32 {
        self.version
    }

    /// La liste vient de `describe`, comme pour un backend possédé. Un hôte
    /// qui ne répond plus rend une liste vide **et le dit** sur stderr.
    fn outils(&self) -> Vec<Value> {
        match self.op("/describe", json!({ "manifest": self.manifest })) {
            Ok(d) => d["tools"].as_array().cloned().unwrap_or_default(),
            Err(e) => {
                eprintln!("[mcp] l'hôte ne décrit pas ce backend : {}", e.error);
                Vec::new()
            }
        }
    }

    fn appeler(&self, nom: &str, arguments: Value) -> Result<Value, String> {
        self.op("/call", json!({ "manifest": self.manifest, "name": nom, "arguments": arguments }))
            .map_err(|e| {
                if e.transient {
                    format!(
                        "{} — erreur transitoire : l'hôte a rouvert la base de ce backend pendant \
                         l'appel ; il n'a pas abouti et n'est pas rejoué, refaites-le s'il le faut",
                        e.error
                    )
                } else {
                    e.error
                }
            })
    }
}

/// Le nom de l'outil d'état du démon, exposé par le client lui-même.
pub const DAEMON_STATUS: &str = "daemon_status";

/// The name of the spending report tool, exposed by the client itself: it reads the ledger's files, with or
/// without a host.
pub const USAGE_REPORT: &str = "usage_report";

/// Comment le client joint l'hôte.
pub enum Attach {
    /// `--daemon <adresse>` : cette adresse, jamais relancée.
    Forced(String),
    /// `daemon.json`, et l'hôte lancé par cet exécutable s'il manque.
    Discover(PathBuf),
    /// Un hôte désigné par un autre daemon.json (marche 5) ; jamais lancé d'ici.
    Designated(Designated),
}

enum Side {
    Attached(DaemonClient),
    Missing(crate::daemon_lifecycle::Missing),
}

/// **Le côté MCP du client mince** (marche 4, page C §4 et décision 6) : il
/// démarre toujours. Attaché, il expose les outils du backend et
/// `daemon_status` ; l'hôte manquant, il n'expose que `daemon_status`, le dit à
/// `initialize`, et chaque appel retente de s'attacher.
pub struct McpClient {
    inner: std::sync::Arc<McpInner>,
}

/// L'état du client, partagé avec le fil qui le rebranche.
pub struct McpInner {
    attach: Attach,
    manifest: PathBuf,
    client: String,
    keys: Vec<String>,
    side: Mutex<Side>,
    /// Ce qui fait sortir `notifications/tools/list_changed` (posé par le
    /// binaire : un message glissé dans l'entrée de la boucle MCP).
    notifier: Mutex<Option<Box<dyn Fn() + Send + Sync>>>,
    /// The watches of views that answered « not ready », and their settings (the manifest's `search.ready_watch`).
    watches: ReadyWatches,
    watch_settings: ReadyWatchSettings,
    /// What sends a notice to the MCP client (set by the binary: an internal notice slipped into the loop's input).
    notice: std::sync::Arc<Mutex<Option<Box<dyn Fn(String) + Send + Sync>>>>,
}

impl std::ops::Deref for McpClient {
    type Target = McpInner;
    fn deref(&self) -> &McpInner {
        &self.inner
    }
}

/// **The watch of a view that answered « not ready »** (Lucie, 15 and 18 November 2026; c7, 19 November): its
/// settings, declared in the manifest under `search.ready_watch` (`first_poll_max_s`, `every_s`, `max_s`,
/// `eta_factor`). The first poll comes at the estimate the answer carried (bounded by `first_poll_max`), then every
/// `every`; the watch gives up at `max` or at `eta_factor` times the estimate, whichever comes first.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadyWatchSettings {
    pub first_poll_max: std::time::Duration,
    pub every: std::time::Duration,
    pub max: std::time::Duration,
    pub eta_factor: u32,
}

impl Default for ReadyWatchSettings {
    fn default() -> Self {
        ReadyWatchSettings {
            first_poll_max: std::time::Duration::from_secs(60),
            every: std::time::Duration::from_secs(5),
            max: std::time::Duration::from_secs(30 * 60),
            eta_factor: 3,
        }
    }
}

impl ReadyWatchSettings {
    /// The settings a manifest declares, the defaults for what it does not.
    pub fn from_manifest(manifest: &Path) -> Self {
        let d = Self::default();
        let v: Value = std::fs::read(manifest).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or(Value::Null);
        let w = &v["search"]["ready_watch"];
        let s = |k: &str, defaut: std::time::Duration| w[k].as_u64().map_or(defaut, std::time::Duration::from_secs);
        ReadyWatchSettings {
            first_poll_max: s("first_poll_max_s", d.first_poll_max),
            every: s("every_s", d.every),
            max: s("max_s", d.max),
            eta_factor: w["eta_factor"].as_u64().map_or(d.eta_factor, |n| n.clamp(1, 100) as u32),
        }
    }
}

/// **The watches in flight**, one per key (manifest and layer): a second « not ready » on a watched layer opens no
/// other. A watch polls the host until the layer is ready, then sends one notice and ends.
#[derive(Default, Clone)]
pub struct ReadyWatches {
    active: std::sync::Arc<Mutex<std::collections::HashSet<String>>>,
}

impl ReadyWatches {
    /// Watch `key` unless it is watched already (`false` then). `ready` polls the host: `Some(true)` ready,
    /// `Some(false)` not yet, `None` unknown (the host is gone: the watch goes on until its bound). `notify` receives
    /// the one text to send.
    pub fn watch(
        &self,
        key: &str,
        eta_s: Option<u64>,
        settings: ReadyWatchSettings,
        text: String,
        ready: impl Fn() -> Option<bool> + Send + 'static,
        notify: impl Fn(String) + Send + 'static,
    ) -> bool {
        if !self.active.lock().unwrap_or_else(|p| p.into_inner()).insert(key.to_string()) {
            return false;
        }
        let (active, key) = (self.active.clone(), key.to_string());
        std::thread::spawn(move || {
            let eta = eta_s.map(std::time::Duration::from_secs);
            let first = eta.unwrap_or(settings.every).min(settings.first_poll_max);
            let bound = settings.max.min(eta.unwrap_or(settings.max).max(settings.every) * settings.eta_factor);
            let start = std::time::Instant::now();
            std::thread::sleep(first);
            loop {
                if ready() == Some(true) {
                    notify(text);
                    break;
                }
                if start.elapsed() + settings.every > bound {
                    break;
                }
                std::thread::sleep(settings.every);
            }
            active.lock().unwrap_or_else(|p| p.into_inner()).remove(&key);
        });
        true
    }
}

/// **What the watch of an answer « not ready » says** (the thin client's, and the host's for the IDE's chat): its
/// estimate, whether it waits for the vectors too, its key (the manifest and the view: one watch for both), and the
/// one text sent when the layer is ready. `None`: the answer is ready, nothing to watch.
pub(crate) struct WhatAWatchSays {
    pub eta: Option<u64>,
    pub vectors: bool,
    pub key: String,
    pub text: String,
}

pub(crate) fn what_a_watch_says(manifest: &Path, index: &Value, view: Option<&Value>) -> Option<WhatAWatchSays> {
    if index["ready"] != json!(false) {
        return None;
    }
    let vectors = index.get("vectors_eta_s").is_some();
    let eta = ["eta_s", "text_eta_s", "vectors_eta_s"].iter().filter_map(|k| index[*k].as_u64()).max();
    let label = view
        .and_then(|v| v["worktree"].as_str().or_else(|| v["layer"].as_str()).map(str::to_string))
        .unwrap_or_else(|| "du backend".to_string());
    let key = format!("{}|{}", manifest.display(), view.map_or_else(|| "backend".to_string(), |v| v.to_string()));
    let text = format!("l'index de la vue {label} est prêt : {}", if vectors { "texte et vecteurs" } else { "texte" });
    Some(WhatAWatchSays { eta, vectors, key, text })
}

/// Combien de temps `start` attend l'hôte avant de laisser la session démarrer
/// sans lui : Claude Code abandonne un serveur muet au bout de 30 s.
const START_WAIT: std::time::Duration = std::time::Duration::from_secs(4);
/// Le pas de la reprise quand l'hôte manque.
pub const RETRY_EVERY: std::time::Duration = std::time::Duration::from_secs(10);
/// How often an attached MCP client reads its daemon.json to follow a restarted host ([`DaemonClient::follow_restart`]).
const FOLLOW_EVERY: std::time::Duration = std::time::Duration::from_secs(5);

impl McpInner {
    fn annoncer(&self) {
        if let Some(n) = &*self.notifier.lock().unwrap_or_else(|p| p.into_inner()) {
            n();
        }
    }

    /// Se rebrancher toutes les [`RETRY_EVERY`] tant que l'hôte manque ; une
    /// fois branché, annoncer la liste d'outils changée.
    fn reprendre(self: std::sync::Arc<Self>) {
        loop {
            match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
                Side::Missing(_) => {}
                _ => return,
            }
            // Un client périmé ne le sera pas moins dans 10 s : il le reste, et le dit.
            if matches!(&*self.side.lock().unwrap_or_else(|p| p.into_inner()), Side::Missing(crate::daemon_lifecycle::Missing::Outdated(_))) {
                return;
            }
            std::thread::sleep(RETRY_EVERY);
            let side = McpClient::try_attach(&self.attach, &self.manifest, &self.client, &self.keys);
            let branche = matches!(side, Side::Attached(_));
            let mut courant = self.side.lock().unwrap_or_else(|p| p.into_inner());
            if matches!(&*courant, Side::Attached(_)) {
                return; // un appel l'a rebranché entre-temps
            }
            *courant = side;
            drop(courant);
            if branche {
                eprintln!("[mcp] l'hôte répond de nouveau : les outils du backend sont annoncés (tools/list_changed)");
                self.annoncer();
                return;
            }
        }
    }
}

impl McpClient {
    /// **Démarrer sans jamais bloquer `initialize`** : le branchement se fait
    /// dans un fil ; `start` l'attend au plus [`START_WAIT`]. Au-delà, ou si
    /// l'hôte manque, la session démarre avec `daemon_status` seul, et le fil
    /// se rebranche toutes les [`RETRY_EVERY`] — puis annonce les outils.
    pub fn start(attach: Attach, manifest: &Path, client: &str, keys: Vec<String>) -> Self {
        use crate::daemon_lifecycle::Missing;
        let inner = std::sync::Arc::new(McpInner {
            attach,
            manifest: manifest.to_path_buf(),
            client: client.to_string(),
            keys,
            side: Mutex::new(Side::Missing(Missing::Absent("connexion à l'hôte en cours".into()))),
            notifier: Mutex::new(None),
            watches: ReadyWatches::default(),
            watch_settings: ReadyWatchSettings::from_manifest(manifest),
            notice: Default::default(),
        });
        let (fait, attendu) = std::sync::mpsc::channel::<()>();
        let fil = inner.clone();
        std::thread::spawn(move || {
            let side = McpClient::try_attach(&fil.attach, &fil.manifest, &fil.client, &fil.keys);
            let branche = matches!(side, Side::Attached(_));
            if let Side::Missing(m) = &side {
                eprintln!(
                    "[mcp] hôte {} : {} — seul l'outil {DAEMON_STATUS} est exposé ; nouvel essai toutes les {} s",
                    m.state(),
                    m.reason(),
                    RETRY_EVERY.as_secs()
                );
            }
            *fil.side.lock().unwrap_or_else(|p| p.into_inner()) = side;
            let en_retard = fait.send(()).is_err();
            if branche {
                if en_retard {
                    fil.annoncer();
                }
            } else {
                fil.reprendre();
            }
        });
        // **A restarted host knows this client again on its own** (scenario 1 of the night of 20 November 2026): every
        // FOLLOW_EVERY, the attached client reads its daemon.json and opens a session on a new host.
        let suivi = std::sync::Arc::downgrade(&inner);
        std::thread::spawn(move || loop {
            std::thread::sleep(FOLLOW_EVERY);
            let Some(i) = suivi.upgrade() else { return };
            let side = i.side.lock().unwrap_or_else(|p| p.into_inner());
            if let Side::Attached(c) = &*side {
                if let Err(e) = c.follow_restart() {
                    eprintln!("[mcp] l'hôte a redémarré, mais la session n'y est pas rouverte : {e} ; nouvel essai dans {} s", FOLLOW_EVERY.as_secs());
                }
            }
        });
        if attendu.recv_timeout(START_WAIT).is_err() {
            eprintln!(
                "[mcp] l'hôte ne répond pas encore après {} s : la session démarre, les outils viendront",
                START_WAIT.as_secs()
            );
        }
        Self { inner }
    }

    /// Ce qui annonce la liste d'outils changée (le binaire y glisse un
    /// message dans l'entrée de la boucle MCP).
    pub fn set_notifier(&self, n: Box<dyn Fn() + Send + Sync>) {
        *self.notifier.lock().unwrap_or_else(|p| p.into_inner()) = Some(n);
    }

    /// What sends a notice to the MCP client (the binary slips an [`crate::mcp::INTERNAL_NOTICE`] into the loop).
    pub fn set_notice(&self, n: Box<dyn Fn(String) + Send + Sync>) {
        *self.notice.lock().unwrap_or_else(|p| p.into_inner()) = Some(n);
    }

    /// **An answer « not ready » opens a watch of its view** (one per manifest and view): polled on the host until
    /// ready, then one notice that names the view and what is ready (« texte » or « texte et vecteurs »).
    fn watch_if_not_ready(&self, answer: &Value, view: Option<Value>) {
        let Some(WhatAWatchSays { eta, vectors, key, text }) = what_a_watch_says(&self.manifest, &answer["index"], view.as_ref()) else {
            return;
        };
        let (inner, notice) = (self.inner.clone(), self.notice.clone());
        self.watches.watch(
            &key,
            eta,
            self.watch_settings,
            text,
            move || match &*inner.side.lock().unwrap_or_else(|p| p.into_inner()) {
                Side::Attached(c) => c.index_state_of(view.as_ref(), vectors).ok().map(|s| s["ready"] == json!(true)),
                Side::Missing(_) => None,
            },
            move |t| {
                if let Some(n) = &*notice.lock().unwrap_or_else(|p| p.into_inner()) {
                    n(t);
                }
            },
        );
    }

    fn try_attach(attach: &Attach, manifest: &Path, client: &str, keys: &[String]) -> Side {
        // La base du manifeste, si un écrivain autonome vivant la tient.
        fn base_tenue(manifest: &Path) -> Option<String> {
            let prepared = crate::backend::PreparedBackend::load(manifest).ok()?;
            let base = prepared.path(&prepared.manifest.database);
            crate::marque_d_ecrivain::ecrivain_autonome_vivant(&base).map(|m| crate::marque_d_ecrivain::refus(&base, &m))
        }
        use crate::daemon_lifecycle::Missing;
        // **Une base tenue par un écrivain autonome** ne fait pas naître
        // d'hôte : il attendrait le verrou du moteur, échouerait, et le client
        // recommencerait toutes les 10 s. Le refus nomme la base et l'écrivain ;
        // la reprise réessaie, et s'attache quand il a fini.
        if let Attach::Discover(_) = attach {
            if let Some(refus) = base_tenue(manifest) {
                return Side::Missing(Missing::Refused(refus));
            }
        }
        let essai = match attach {
            Attach::Forced(adresse) => DaemonClient::connect(adresse, manifest, client, keys.to_vec()).map_err(Missing::Unreachable),
            Attach::Designated(d) => DaemonClient::attach_designated(d.clone(), manifest, client, keys.to_vec())
                .map_err(Missing::Unreachable),
            Attach::Discover(exe) => crate::daemon_lifecycle::ensure(exe).and_then(|fiche| {
                DaemonClient::attach(Endpoint::from(fiche), Some(exe.clone()), manifest, client, keys.to_vec())
                    .map_err(Missing::Unreachable)
            }),
        };
        match essai {
            Ok(c) => Side::Attached(c),
            Err(m) => Side::Missing(m),
        }
    }

    /// La session à l'hôte, s'il y en a une — pour la ligne d'annonce.
    pub fn session(&self) -> Option<String> {
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Attached(c) => Some(c.session()),
            Side::Missing(_) => None,
        }
    }

    pub fn reactions(&self) -> Vec<String> {
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Attached(c) => c.reactions(),
            Side::Missing(_) => Vec::new(),
        }
    }

    pub fn close(&self) {
        if let Side::Attached(c) = &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            c.close();
        }
    }

    fn status_tool() -> Value {
        json!({
            "name": DAEMON_STATUS,
            "description": "L'état de l'hôte du démon qui tient les bases : en marche (adresse, bâti, sessions, \
                            backends ouverts et, pour chacun, l'état de ses index : retard sur le disque, \
                            reconstruction, montres, lot d'embarquement en cours, morceaux sans texte), les runs en fond \
                            (commandes et graphes lancés : poignée, outil, appelant, âge), ou absent / \
                            injoignable — avec la raison, le journal à lire et quoi faire. À appeler quand un autre \
                            outil échoue ou manque, ou pour savoir où en est un index.",
            "inputSchema": { "type": "object", "properties": {}, "additionalProperties": false }
        })
    }

    fn usage_tool() -> Value {
        json!({
            "name": USAGE_REPORT,
            "description": "What the paid language models cost this month (or the month given): the total against the \
                            monthly cap, the projection on the days elapsed, the open reservations, the slugs without a \
                            price, and the calls by slug (tokens, cost), by day and by caller (an agent, a human). Read \
                            from the spending ledger and prices.json, never estimated.",
            "inputSchema": {
                "type": "object",
                "properties": { "month": { "type": "string", "description": "The month, YYYY-MM (UTC); the current one when absent." } },
                "additionalProperties": false
            }
        })
    }

    fn usage(arguments: &Value) -> Value {
        let today = crate::usage_ledger::utc_day(
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0),
        );
        let month = arguments["month"].as_str().filter(|m| m.len() == 7).unwrap_or(&today[..7]).to_string();
        crate::usage_ledger::user_ledger().report(&month, &today)
    }

    fn status(&self) -> Value {
        let side = self.side.lock().unwrap_or_else(|p| p.into_inner());
        match &*side {
            Side::Attached(c) => match c.daemon_state() {
                Ok(etat) => json!({
                    "state": "running",
                    "address": c.base(),
                    "pid": etat["pid"],
                    "build": etat["build"],
                    "this_session": c.session(),
                    "sessions": etat["sessions"],
                    "backends": etat["backends"],
                    "closed_dead_sessions": etat["closed_dead_sessions"],
                    "background": etat["background"],
                    "spending": crate::usage_ledger::user_ledger().summary_line(),
                }),
                Err(e) => json!({ "state": "injoignable", "reason": e, "log": crate::daemon_lifecycle::log_path() }),
            },
            Side::Missing(m) => json!({
                "state": m.state(),
                "reason": m.reason(),
                "log": crate::daemon_lifecycle::log_path(),
                "daemon_file": crate::daemon_lifecycle::file_path(),
                "what_to_do": match m {
                    crate::daemon_lifecycle::Missing::Outdated(_) => {
                        "relancer la session (le client MCP) : il prendra le binaire installé, que l'unité \
                         systemd lance ; un client d'avant la mise à jour ne s'attache pas à l'hôte neuf"
                    }
                    crate::daemon_lifecycle::Missing::Refused(_) => {
                        "attendre la fin de l'écrivain autonome nommé (ou l'arrêter proprement, `kill -TERM`) : \
                         le prochain appel d'outil s'attache alors à l'hôte, sans rien relancer à la main"
                    }
                    _ => {
                        "lire le journal ; l'hôte se lance seul au prochain appel d'outil, ou à la main par \
                         `rag3weaver-backend daemon` (avec LD_LIBRARY_PATH, RAG3DB_ROOT et le service \
                         d'embarquement)"
                    }
                },
            }),
        }
    }
}

impl Hote for McpClient {
    fn nom(&self) -> String {
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Attached(c) => c.nom(),
            Side::Missing(_) => self
                .manifest
                .parent()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "rag3weaver".to_string()),
        }
    }

    fn version(&self) -> u32 {
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Attached(c) => c.version(),
            Side::Missing(_) => 0,
        }
    }

    fn outils(&self) -> Vec<Value> {
        let mut outils = vec![Self::status_tool(), Self::usage_tool()];
        if let Side::Attached(c) = &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            outils.extend(c.outils());
            outils.extend(outils_des_vues());
        }
        outils
    }

    fn appeler(&self, nom: &str, arguments: Value) -> Result<Value, String> {
        if nom == DAEMON_STATUS {
            return Ok(json!({ "result": self.status() }));
        }
        if nom == USAGE_REPORT {
            return Ok(json!({ "result": Self::usage(&arguments) }));
        }
        let mut side = self.side.lock().unwrap_or_else(|p| p.into_inner());
        if let Side::Missing(_) = &*side {
            *side = Self::try_attach(&self.attach, &self.manifest, &self.client, &self.keys);
            if matches!(&*side, Side::Attached(_)) {
                drop(side);
                self.annoncer();
                side = self.side.lock().unwrap_or_else(|p| p.into_inner());
            }
        }
        match &*side {
            // The host's tools of the views: on this backend, for this session.
            Side::Attached(c) if nom == "answer_question" => c
                .op("/questions/answer", json!({ "handle": arguments["handle"], "answer": arguments["answer"] }))
                .map(|r| json!({ "result": r }))
                .map_err(|e| e.error),
            Side::Attached(c) if nom == "create_backend" => c
                .op("/backends/create", json!({ "template": arguments["template"], "name": arguments["name"] }))
                .map(|r| json!({ "result": r }))
                .map_err(|e| e.error),
            Side::Attached(c) if nom == "views" || nom == "use_view" || nom == "open_view" || nom == "close_view" || nom == "list_instances" => {
                let (route, corps) = match nom {
                    "views" => ("/views", json!({ "manifest": c.manifest })),
                    "list_instances" => ("/instances", json!({ "manifest": c.manifest })),
                    "close_view" => ("/views/close", json!({ "manifest": c.manifest, "name": arguments["name"], "keep": arguments["keep"], "purge": arguments["purge"] })),
                    "open_view" => ("/views/open", json!({ "manifest": c.manifest, "lot": arguments["lot"], "session_dir": arguments["session_dir"] })),
                    _ => ("/views/use", json!({ "manifest": c.manifest, "name": arguments["name"] })),
                };
                c.op(route, corps).map(|r| json!({ "result": r })).map_err(|e| e.error)
            }
            Side::Attached(c) => {
                let view = arguments.get("view").cloned();
                let r = c.appeler(nom, arguments);
                if let Ok(answer) = &r {
                    self.watch_if_not_ready(answer, view);
                }
                r
            }
            Side::Missing(m) => Err(format!(
                "l'hôte du démon est {} : {} — appelez {DAEMON_STATUS} pour le détail",
                m.state(),
                m.reason()
            )),
        }
    }

    fn liste_changeante(&self) -> bool {
        true
    }

    /// Sans hôte, tout nom passe : [`McpClient::appeler`] retente l'hôte, et
    /// rend sinon une erreur d'outil qui dit pourquoi (page C, §4).
    fn accepte(&self, nom: &str) -> bool {
        if nom == DAEMON_STATUS || nom == USAGE_REPORT || nom == "views" || nom == "use_view" || nom == "open_view" || nom == "close_view" || nom == "list_instances" || nom == "create_backend" || nom == "answer_question" {
            return true;
        }
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Missing(_) => true,
            // Un hôte qui ne décrit plus ce backend (jeton refusé, hôte parti) :
            // le nom passe à l'appel, qui rend l'erreur nommée plutôt qu'un
            // « outil inconnu » de protocole.
            Side::Attached(c) => match c.op("/describe", json!({ "manifest": c.manifest })) {
                Ok(d) => d["tools"].as_array().is_some_and(|t| t.iter().any(|t| t["name"] == nom)),
                Err(_) => true,
            },
        }
    }

    fn instructions(&self) -> Option<String> {
        match &*self.side.lock().unwrap_or_else(|p| p.into_inner()) {
            Side::Attached(_) => None,
            Side::Missing(m) => Some(format!(
                "L'hôte du démon qui tient les bases est {} ({}). Seul l'outil {DAEMON_STATUS} est exposé : il dit \
                 pourquoi et quoi faire. Un appel d'outil retente de joindre l'hôte.",
                m.state(),
                m.reason()
            )),
        }
    }
}

/// The guard of `claude_name` (recherche, 21 Nov 2026), in a file of its own.
#[cfg(all(test, target_os = "linux"))]
#[path = "daemon_client_claude_tests.rs"]
mod claude_tests;

#[cfg(test)]
mod tests {
    use super::*;

    /// **Aucun client de production n'attend un hôte muet sans fin** (ticket
    /// `2026-11-09-cinq-clients-de-production-attendent-sans-delai.md`, délais tranchés par c7 le
    /// 14 novembre 2026). Un faux hôte accepte chaque connexion et ne répond jamais ; chacun des
    /// cinq chemins rend la main dans son délai (baissé ici à 1 s) et, quand il rend une erreur,
    /// nomme la route qui ne répond pas.
    #[test]
    fn no_production_client_waits_forever_for_a_silent_host() {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let mut gardees = Vec::new();
            for c in ecoute.incoming().flatten() {
                gardees.push(c); // acceptée, jamais lue ni répondue
            }
        });
        let delai = std::time::Duration::from_secs(1);
        let figes = std::sync::Arc::new(Mutex::new(Vec::<String>::new()));
        // Un chemin qui ne rend pas la main en délai + 5 s est figé : le témoin le note et passe au
        // suivant, pour dire les cinq d'un coup.
        let borne = |nom: &'static str, f: Box<dyn FnOnce() -> Option<String> + Send>| -> Option<String> {
            let (tx, rx) = std::sync::mpsc::channel();
            std::thread::spawn(move || {
                let _ = tx.send(f());
            });
            match rx.recv_timeout(delai + std::time::Duration::from_secs(5)) {
                Ok(r) => r,
                Err(_) => {
                    figes.lock().unwrap().push(format!("{nom} attend sans fin un hôte muet"));
                    None
                }
            }
        };
        let a = adresse.clone();
        if let Some(e) = borne("host_state (/etat)", Box::new(move || crate::code_tree::host_state_avec(&a, delai).map(|v| format!("un état rendu : {v}")))) {
            figes.lock().unwrap().push(e);
        }
        let fiche = crate::daemon_lifecycle::DaemonFile {
            address: adresse.clone(),
            pid: std::process::id(),
            token: "j".into(),
            build: "témoin".into(),
            started_at: 0,
            reponse_s: None,
            sonde_s: Some(1),
        };
        if let Some(e) = borne("answers (/sante)", Box::new(move || crate::daemon_lifecycle::answers(&fiche).then(|| "un hôte muet dit répondre".to_string()))) {
            figes.lock().unwrap().push(e);
        }
        let a = adresse.clone();
        borne("la sonde de réveil de l'unité (/sante)", Box::new(move || {
            crate::daemon_lifecycle::reveiller_l_unite(&a, delai);
            None
        }));
        let a = adresse.clone();
        let refus = borne("le client MCP de l'hôte (/session)", Box::new(move || {
            Some(DaemonClient::attach_as_sent_avec(Endpoint::forced(&a), None, PathBuf::from("/nulle/part/backend.json"), "témoin", Vec::new(), delai).err().unwrap_or_else(|| "une session ouverte".into()))
        }));
        if let Some(r) = refus.filter(|r| !r.contains("/session : ne répond pas après 1 s")) {
            figes.lock().unwrap().push(format!("le client MCP ne nomme pas la route et le délai : {r}"));
        }
        let a = adresse.clone();
        let refus = borne("le client du démon de base (/sante)", Box::new(move || {
            Some(crate::daemon::db::DaemonConnection::depuis_avec(&a, None, delai).err().map(|e| e.to_string()).unwrap_or_else(|| "attaché".into()))
        }));
        if let Some(r) = refus.filter(|r| !r.contains("/sante : ne répond pas après 1 s")) {
            figes.lock().unwrap().push(format!("le client du démon de base ne nomme pas la route et le délai : {r}"));
        }
        let figes = figes.lock().unwrap().clone();
        assert!(figes.is_empty(), "devant un hôte muet :\n{}", figes.join("\n"));
    }


    /// Un hôte de fantaisie, sur un vrai port : il rend, dans l'ordre, les
    /// réponses qu'on lui donne, et garde les requêtes reçues.
    fn faux_hote(reponses: Vec<(u16, Value)>) -> (String, std::sync::Arc<Mutex<Vec<(String, Option<String>, String)>>>) {
        let serveur = tiny_http::Server::http("127.0.0.1:0").expect("un port");
        let adresse = serveur.server_addr().to_ip().expect("une adresse ip").to_string();
        let recues = std::sync::Arc::new(Mutex::new(Vec::new()));
        let journal = recues.clone();
        std::thread::spawn(move || {
            for (statut, corps) in reponses {
                let Ok(mut requete) = serveur.recv() else { return };
                let session = requete
                    .headers()
                    .iter()
                    .find(|h| h.field.equiv(SESSION_HEADER))
                    .map(|h| h.value.as_str().to_string());
                let mut texte = String::new();
                let _ = std::io::Read::read_to_string(requete.as_reader(), &mut texte);
                journal.lock().unwrap().push((requete.url().to_string(), session, texte));
                let _ = requete.respond(tiny_http::Response::from_string(corps.to_string()).with_status_code(statut));
            }
        });
        (adresse, recues)
    }

    fn manifeste_quelconque() -> tempfile::NamedTempFile {
        tempfile::NamedTempFile::new().expect("un fichier")
    }

    fn ouvert() -> (u16, Value) {
        (200, json!({"ok": true, "result": {"describe": {"name": "toy", "version": 3, "tools": []}, "reactions": []}}))
    }

    /// **Une session perdue est rouverte une fois, et le message rejoué** :
    /// l'hôte refuse avant de jouer, donc rejouer est sûr.
    #[test]
    fn une_session_perdue_est_rouverte_et_l_appel_rejoue() {
        let (adresse, recues) = faux_hote(vec![
            (200, json!({"session": "s-1"})),
            ouvert(),
            (401, json!({"ok": false, "error": "session inconnue « s-1 »", "unknownSession": true})),
            (200, json!({"session": "s-2"})),
            (200, json!({"ok": true, "result": {"result": 42}})),
        ]);
        let m = manifeste_quelconque();
        let client = DaemonClient::connect(&adresse, m.path(), "le témoin", vec![]).expect("branché");
        assert_eq!(client.nom(), "toy");
        assert_eq!(client.version(), 3);
        let r = client.appeler("ping", json!({})).expect("rejoué sur la nouvelle session");
        assert_eq!(r["result"], 42);
        assert_eq!(client.session(), "s-2");
        let recues = recues.lock().unwrap();
        assert_eq!(recues[4].0, "/call");
        assert_eq!(recues[4].1.as_deref(), Some("s-2"), "le rejeu porte la nouvelle session");
    }

    /// **L'hôte refuse encore après une session neuve** : le refus est rendu,
    /// nommé — jamais une liste vide ni un succès supposé.
    #[test]
    fn un_refus_de_session_qui_persiste_est_rendu_nomme() {
        let (adresse, _) = faux_hote(vec![
            (200, json!({"session": "s-1"})),
            ouvert(),
            (401, json!({"ok": false, "error": "session inconnue « s-1 »", "unknownSession": true})),
            (200, json!({"session": "s-2"})),
            (401, json!({"ok": false, "error": "session inconnue « s-2 » : fermée, ou d'un autre démon", "unknownSession": true})),
        ]);
        let m = manifeste_quelconque();
        let client = DaemonClient::connect(&adresse, m.path(), "le témoin", vec![]).expect("branché");
        let e = client.appeler("ping", json!({})).expect_err("refusé deux fois");
        assert!(e.contains("session inconnue « s-2 »"), "le refus de l'hôte, nommé : {e}");
    }

    /// **Une réouverture est transitoire, et pas rejouée** : une seule
    /// requête `/call` part, et le texte dit à l'agent ce qu'il en est.
    #[test]
    fn une_reouverture_rend_une_erreur_transitoire_non_rejouee() {
        let (adresse, recues) = faux_hote(vec![
            (200, json!({"session": "s-1"})),
            ouvert(),
            (422, json!({"ok": false, "error": "la base de ce backend a été rouverte (point de reprise échoué) : cet appel n'a pas abouti et n'est pas rejoué ; recommencez", "transient": true})),
        ]);
        let m = manifeste_quelconque();
        let client = DaemonClient::connect(&adresse, m.path(), "le témoin", vec![]).expect("branché");
        let e = client.appeler("put", json!({})).expect_err("transitoire");
        assert!(e.contains("rouverte") && e.contains("n'est pas rejoué"), "{e}");
        assert_eq!(
            recues.lock().unwrap().iter().filter(|(u, _, _)| u == "/call").count(),
            1,
            "un appel qui a croisé une réouverture ne se rejoue pas tout seul"
        );
    }

    /// **A restarted host knows the client again without waiting for a tool call** (scenario 1 of the night of 20
    /// November 2026, ticket `docs/recherche/tickets/2026-11-21-l-ide-ne-montre-pas-les-agents-du-poste.md`: after the
    /// pose of 01 h 55, `/ide/etat` listed two sessions for about ten live agents). The daemon.json now describes
    /// another host: the client opens a session on it, on its own, with its name; the same host again changes nothing.
    #[test]
    fn a_restarted_host_knows_the_client_again_without_a_tool_call() {
        let d = tempfile::tempdir().unwrap();
        let fiche = d.path().join("daemon.json");
        let ecrire = |adresse: &str, debut: u64| {
            let f = crate::daemon_lifecycle::DaemonFile {
                address: adresse.to_string(),
                pid: 4242,
                token: format!("jeton-{debut}"),
                build: "le témoin".into(),
                started_at: debut,
                reponse_s: None,
                sonde_s: None,
            };
            std::fs::write(&fiche, serde_json::to_vec(&f).unwrap()).unwrap();
        };
        let (avant, _) = faux_hote(vec![(200, json!({"session": "s-1"})), ouvert()]);
        ecrire(&avant, 1);
        let m = std::fs::canonicalize(manifeste_quelconque().path()).unwrap();
        let designe = Designated { source: DaemonSource::File(fiche.clone()), address: None };
        let client = DaemonClient::attach_designated(designe, &m, "le témoin", vec![]).expect("branché");
        assert_eq!(client.session(), "s-1");
        assert_eq!(client.follow_restart(), Ok(false), "the same host: nothing to do");

        let (apres, recues) = faux_hote(vec![(200, json!({"session": "s-2"}))]);
        ecrire(&apres, 2);
        assert_eq!(client.follow_restart(), Ok(true), "the host changed: a new session");
        assert_eq!(client.session(), "s-2");
        let recues = recues.lock().unwrap();
        assert_eq!(recues.first().map(|r| r.0.as_str()), Some("/session"), "the new host got a session: {recues:?}");
        assert!(recues[0].2.contains("le témoin"), "the session carries the client's name: {:?}", recues[0].2);
        drop(recues);
        assert_eq!(client.follow_restart(), Ok(false), "known now: nothing more");
    }

    /// Un hôte injoignable est un refus **au démarrage**, qui nomme l'adresse.
    #[test]
    fn un_hote_injoignable_se_refuse_au_demarrage() {
        let m = manifeste_quelconque();
        let e = DaemonClient::connect("127.0.0.1:9", m.path(), "le témoin", vec![]).err().expect("refusé");
        assert!(e.contains("127.0.0.1:9"), "{e}");
    }

    /// **The Claude Code session is read in its registry** (page 02 of 20 November 2026): `sessionId` and `name` of the
    /// ancestor's entry; an entry without `sessionId`, or no entry, gives nothing.
    #[test]
    fn the_claude_session_is_read_in_its_registry() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("42.json"), r#"{"sessionId":"abc-1","name":"arbre principal","cwd":"/x"}"#).unwrap();
        std::fs::write(d.path().join("43.json"), r#"{"name":"sans id"}"#).unwrap();
        assert_eq!(claude_du_registre(d.path(), 42), Some(json!({"session_id": "abc-1", "name": "arbre principal", "pid": 42})));
        assert_eq!(claude_du_registre(d.path(), 43), None);
        assert_eq!(claude_du_registre(d.path(), 44), None);
        let noms: Vec<Value> = outils_des_vues().iter().map(|t| t["name"].clone()).collect();
        // O1 and O3 (page 03 of 20 November 2026) add open_view and close_view; the index of the instances (29 November
        // 2026) adds list_instances.
        // 10d2b (30 November 2026) adds create_backend; Qc (2 December 2026) answer_question.
        assert_eq!(noms, vec![json!("views"), json!("list_instances"), json!("open_view"), json!("close_view"), json!("use_view"), json!("create_backend"), json!("answer_question")]);
    }

    /// Un hôte en TCP brut qui répond à `/session` et `/open`, puis **coupe la
    /// connexion** au premier `/call`, sans répondre. Rend l'adresse et le
    /// nombre de `/call` reçus.
    fn hote_qui_coupe() -> (String, std::sync::Arc<std::sync::atomic::AtomicUsize>) {
        use std::io::{BufRead, Read, Write};
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        let appels = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let compte = appels.clone();
        std::thread::spawn(move || {
            for flux in ecoute.incoming() {
                let Ok(mut flux) = flux else { return };
                let mut lecteur = std::io::BufReader::new(flux.try_clone().unwrap());
                let mut premiere = String::new();
                if lecteur.read_line(&mut premiere).is_err() {
                    continue;
                }
                let mut longueur = 0usize;
                loop {
                    let mut l = String::new();
                    if lecteur.read_line(&mut l).is_err() || l == "\r\n" || l.is_empty() {
                        break;
                    }
                    if let Some(v) = l.to_ascii_lowercase().strip_prefix("content-length:") {
                        longueur = v.trim().parse().unwrap_or(0);
                    }
                }
                let mut corps = vec![0u8; longueur];
                let _ = lecteur.read_exact(&mut corps);
                let reponse = if premiere.contains("/session") {
                    json!({"session": "s-1"})
                } else if premiere.contains("/open") || premiere.contains("/describe") {
                    json!({"ok": true, "result": {"describe": {"name": "toy", "version": 1, "tools": []}, "reactions": []}})
                } else {
                    compte.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    drop(flux); // la coupure en plein appel
                    continue;
                };
                let texte = reponse.to_string();
                let _ = write!(
                    flux,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{texte}",
                    texte.len()
                );
            }
        });
        (adresse, appels)
    }

    /// **Une coupure en plein appel n'est pas rejouée** (l'hôte qui redémarre
    /// sous un client vivant, 11 octobre 2026) : l'appel a pu être joué ; le
    /// client le dit, et ne le renvoie pas — même quand il sait relancer l'hôte.
    #[test]
    fn une_coupure_en_plein_appel_se_dit_et_ne_se_rejoue_pas() {
        let (adresse, appels) = hote_qui_coupe();
        let m = manifeste_quelconque();
        let c = DaemonClient::attach(
            Endpoint { address: adresse, token: None },
            Some(PathBuf::from("/inexistant/rag3weaver-backend")),
            m.path(),
            "le témoin",
            vec![],
        )
        .expect("branché");
        let e = c.appeler("un_outil", json!({})).expect_err("la coupure est une erreur");
        assert!(e.contains("coupée pendant l'appel") && e.contains("pas rejoué"), "{e}");
        assert_eq!(appels.load(std::sync::atomic::Ordering::SeqCst), 1, "l'appel n'a été envoyé qu'une fois");
    }

    /// **The index state is asked of the host** (`POST /index_state`, the manifest and the view), and its answer
    /// returned as is.
    #[test]
    fn the_index_state_is_asked_of_the_host() {
        let (adresse, recues) = faux_hote(vec![
            (200, json!({"session": "s-1"})),
            ouvert(),
            (200, json!({"ok": true, "result": {"ready": false, "text_eta_s": 4}})),
        ]);
        let m = manifeste_quelconque();
        let client = DaemonClient::connect(&adresse, m.path(), "le témoin", vec![]).expect("branché");
        let etat = client.index_state(Some(&json!({"layer": "w"}))).expect("the state");
        assert_eq!(etat, json!({"ready": false, "text_eta_s": 4}));
        let recues = recues.lock().unwrap();
        let (route, session, corps) = recues.last().expect("a request").clone();
        assert_eq!(route, "/index_state");
        assert_eq!(session.as_deref(), Some("s-1"));
        let corps: Value = serde_json::from_str(&corps).unwrap();
        assert_eq!(corps["view"], json!({"layer": "w"}));
        assert!(corps["manifest"].is_string());
    }

    fn reglages_courts() -> ReadyWatchSettings {
        ReadyWatchSettings {
            first_poll_max: std::time::Duration::from_millis(20),
            every: std::time::Duration::from_millis(20),
            max: std::time::Duration::from_millis(400),
            eta_factor: 3,
        }
    }

    /// **One watch per layer, one notice when it is ready** (c7, 19 November 2026): the layer answers « not ready »
    /// twice then ready; a second watch of the same key opens nothing; exactly one notice is sent, then the key is
    /// free again.
    #[test]
    fn a_layer_not_ready_is_watched_once_and_notified_once_when_ready() {
        let watches = ReadyWatches::default();
        let sondages = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let (envoi, recu) = std::sync::mpsc::channel::<String>();
        let s = sondages.clone();
        let ouverte = watches.watch("m|w", Some(1), reglages_courts(), "l'index de la vue w est prêt".into(), move || {
            Some(s.fetch_add(1, std::sync::atomic::Ordering::SeqCst) >= 2)
        }, move |t| {
            let _ = envoi.send(t);
        });
        assert!(ouverte, "the first « not ready » opens a watch");
        let seconde = watches.watch("m|w", Some(0), reglages_courts(), String::new(), || Some(true), |_| panic!("a second watch of the same layer"));
        assert!(!seconde, "a second « not ready » on the same layer opens no other watch");
        let texte = recu.recv_timeout(std::time::Duration::from_secs(5)).expect("one notice when ready");
        assert_eq!(texte, "l'index de la vue w est prêt");
        assert!(recu.recv_timeout(std::time::Duration::from_millis(200)).is_err(), "one notice, not two");
        assert!(sondages.load(std::sync::atomic::Ordering::SeqCst) >= 3, "the watch polled until ready");
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(watches.watch("m|w", Some(0), reglages_courts(), String::new(), || Some(true), |_| {}), "the key is free once notified");
    }

    /// **A watch gives up at its bound, silently**: never ready, it stops at `eta_factor` times the estimate (here
    /// before `max`), sends nothing, and frees its key.
    #[test]
    fn a_watch_gives_up_at_its_bound_and_says_nothing() {
        let watches = ReadyWatches::default();
        let (envoi, recu) = std::sync::mpsc::channel::<String>();
        let reglages = ReadyWatchSettings { max: std::time::Duration::from_secs(60), ..reglages_courts() };
        let debut = std::time::Instant::now();
        assert!(watches.watch("m|w", Some(0), reglages, String::new(), || Some(false), move |t| {
            let _ = envoi.send(t);
        }));
        // An estimate of 0 s: the bound is the first poll's floor times the factor, well under a second.
        let mut libre = false;
        while debut.elapsed() < std::time::Duration::from_secs(5) {
            if watches.watch("m|w", Some(0), reglages, String::new(), || Some(true), |_| {}) {
                libre = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        assert!(libre, "the watch never gave up");
        assert!(recu.try_recv().is_err(), "a watch that gives up says nothing");
    }

    /// **The settings are declared in the manifest** (`search.ready_watch`), the defaults for the rest.
    #[test]
    fn the_watch_settings_are_read_from_the_manifest() {
        let dir = tempfile::tempdir().unwrap();
        let m = dir.path().join("backend.json");
        std::fs::write(&m, json!({"search": {"ready_watch": {"every_s": 7, "eta_factor": 2}}}).to_string()).unwrap();
        let r = ReadyWatchSettings::from_manifest(&m);
        assert_eq!(r.every, std::time::Duration::from_secs(7));
        assert_eq!(r.eta_factor, 2);
        assert_eq!(r.max, ReadyWatchSettings::default().max);
    }

    /// **A manifest that declares the watch's settings still opens** (found by tty, 20 November 2026, on the IDE's
    /// watch): `search` refused unknown fields, so a backend whose manifest said `search.ready_watch` did not open
    /// (« unknown field `ready_watch`, expected `index_wait_s` »).
    #[test]
    fn a_manifest_that_declares_the_watch_settings_still_opens() {
        let s: Result<crate::backend::SearchSettings, _> =
            serde_json::from_value(json!({"index_wait_s": 6, "ready_watch": {"first_poll_max_s": 1, "every_s": 7, "max_s": 60, "eta_factor": 2}}));
        assert!(s.is_ok(), "{s:?}");
        let faute: Result<crate::backend::SearchSettings, _> = serde_json::from_value(json!({"ready_watch": {"every": 7}}));
        assert!(faute.is_err(), "a misspelt setting is still refused : {faute:?}");
    }
}
