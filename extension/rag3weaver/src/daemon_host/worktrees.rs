//! **L'atelier : l'hôte attache les worktrees** (page
//! 07-novembre-2026-everything-declarative/03, lot 0 ; Lucie, 8 novembre 2026 :
//! « l'atelier oui absolument »). `attach_worktree` inscrit un worktree déjà sur le
//! disque depuis le gabarit de code livré (comme `code-tree add`), l'ouvre, lance son
//! premier index en fond et le publie sur le flux (`repos`, `RepoAttached`) ;
//! `list_worktrees` dit les worktrees inscrits. Aucune commande git n'est lancée, rien
//! n'est cloné. Les phrases parlent de dépôt, de worktree, de branche et d'index.
//!
//! **La fin du premier index se dit** (Lucie, 8 novembre 2026 à 16 h 08 : « il devrait
//! avoir notif quand indexation finie ? ») : un suiveur lit le journal de l'index jusqu'à
//! sa dernière ligne et publie `RepoIndexed` sur `repos` — fini (avec le reste dû des
//! vecteurs, s'il y en a), en échec ou arrêté —, avec les fichiers et les symboles de
//! l'index ; la page en tire une ligne dans le chat de l'atelier et le badge de la barre.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::DaemonHost;
use crate::dataflow::worktree_nodes::{WorktreeAnswer, WorktreeHost};

/// L'hôte des worktrees que l'hôte pose sur chaque backend qu'il ouvre.
pub struct HoteDesWorktrees {
    pub hote: Weak<DaemonHost>,
    /// Le backend de la conversation qui appelle : ses accords sont les siens.
    pub backend: String,
}

/// A public remote identity, never the transport URL, its credentials or query/fragment.
fn public_remote(raw: &str) -> Option<String> {
    if raw.chars().any(char::is_control) { return None }
    let raw = raw.trim();
    if raw.contains('\\') { return None }
    if let Ok(url) = url::Url::parse(raw) {
        if matches!(url.scheme(), "http" | "https" | "ssh" | "git") {
            let host = url.host_str()?;
            let path = url.path().trim_matches('/').trim_end_matches(".git");
            return (!path.is_empty()).then(|| format!("{host}/{path}"));
        }
        // A DNS SCP authority can be parsed as an opaque URL scheme. Only its
        // explicit Git shape may fall through; scheme:// never gets a second meaning.
    }
    if raw.contains("://") { return None }
    let (authority, path) = raw.split_once(':')?;
    if authority.contains('/') { return None }
    let (user, host) = match authority.rsplit_once('@') {
        Some((user, host)) => {
            if user.is_empty() || !user.bytes().all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c)) { return None }
            (Some(user), host)
        }
        None => (None, authority),
    };
    // Without an explicit user, a bare alias is indistinguishable from an
    // unsupported URI scheme. Require a DNS-shaped dotted host, not a local drive.
    if host.len() > 253 || (user.is_none() && !host.contains('.')) { return None }
    if !host.split('.').all(|label| {
        !label.is_empty() && label.len() <= 63
            && label.as_bytes()[0].is_ascii_alphanumeric()
            && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
            && label.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
    }) { return None }
    let path = path.split(['?', '#']).next()?.trim_matches('/').trim_end_matches(".git");
    // Do not reinterpret a malformed credential-bearing URL as a repository path.
    if path.is_empty() || path.contains(['@', ':']) { return None }
    Some(format!("{}/{path}", host.to_ascii_lowercase()))
}

/// Canonical identity projection for a verified source root/backend, independent of host index state.
/// Reads local metadata only; Git commands are successive observations, not an atomic Git snapshot.
/// The caller owns source/authority validation and capture-to-execution correlation.
pub(super) fn target_identity(manifest: &Path, root: &Path, id: &str) -> Result<Value, String> {
    let m: Value = serde_json::from_slice(&std::fs::read(manifest).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    let git_facts = if git(root, &["rev-parse", "--is-inside-work-tree"]).is_ok() {
        json!({
            "remote": git(root, &["config", "--get", "remote.origin.url"]).ok().and_then(|s| public_remote(&s)),
            "branch": git(root, &["symbolic-ref", "--quiet", "--short", "HEAD"]).ok().map(|s| s.trim().to_owned()),
            "commit": git(root, &["rev-parse", "--verify", "HEAD"]).ok().map(|s| s.trim().to_owned())
        })
    } else { Value::Null };
    Ok(json!({"label":m["name"],"root":root,"context":{"target":{"kind":"backend","id":id}},"git":git_facts}))
}

/// The current full receipt retains its mutable index state and the same canonical identity fields.
fn target_receipt(hote: &DaemonHost, manifest: &Path, root: &Path, id: &str) -> Result<Value, String> {
    let mut receipt = target_identity(manifest, root, id)?;
    receipt["index"] = json!(etat_de_l_index(&hote.state(), manifest));
    Ok(receipt)
}

impl HoteDesWorktrees {
    fn hote(&self) -> Result<Arc<DaemonHost>, String> {
        self.hote.upgrade().ok_or_else(|| "l'hôte de rag3weaver s'arrête : réessayez quand il sera revenu".to_string())
    }
}

/// Le gabarit de code livré, copié sous un dossier `templates/` à soi : `code-tree
/// add` prend son gabarit sous un tel dossier. Rendu avec le dossier à effacer.
fn gabarit_livre(sous: &Path) -> Result<(PathBuf, PathBuf), String> {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dossier = sous.join(format!(".atelier-gabarit-{}-{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)));
    let templates = dossier.join("templates");
    std::fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    crate::code_tree::copy(&crate::builtin_templates::root()?, &templates, false)?;
    Ok((templates.join("backends/code/backend.json"), dossier))
}

/// Les bornes d'un premier index suivi : `plafond`, au-delà duquel la fin se dit en
/// échec (le journal n'a pas fini) plutôt que de suivre sans fin ; `naissance`, le temps
/// laissé au journal pour paraître (une passe morte avant d'écrire, des journaux
/// nettoyés : l'échec se dit tout de suite après, pas au plafond).
#[derive(Clone, Copy)]
pub(super) struct Bornes {
    pub plafond: Duration,
    pub naissance: Duration,
}

/// Les bornes du service.
pub(super) const BORNES_DU_SUIVI: Bornes = Bornes { plafond: Duration::from_secs(6 * 3600), naissance: Duration::from_secs(60) };

/// Ce qu'on garde de la fin du journal pour y lire sa dernière ligne.
const QUEUE_DU_JOURNAL: usize = 4096;

/// **La lecture d'un journal d'index par sa fin** (relecture d'everything declarative : un
/// premier index fait des Mo de journal en heures, le relire entier quatre fois par
/// seconde en ferait des Go) : seul ce qui s'est ajouté depuis la lecture précédente se
/// lit, et les derniers octets se gardent pour la dernière ligne.
#[derive(Default)]
struct LectureDuJournal {
    offset: u64,
    queue: Vec<u8>,
    /// La ligne commencée, pas encore finie par son retour.
    entamee: Vec<u8>,
    /// Les lignes complètes lues à la dernière lecture.
    neuves: Vec<String>,
}

impl LectureDuJournal {
    /// Lit l'ajout : `None` si le journal n'existe pas ; sinon, si l'ajout (cousu à la
    /// queue d'avant) dit « plein texte prêt », et la fin du journal si sa dernière ligne
    /// la dit (le contrat de `index_nodes` : `DONE_LINE`, éventuellement « — <reste dû> »,
    /// ou une ligne d'échec ou d'arrêt) : `(fini, la ligne)`.
    fn lire(&mut self, journal: &Path) -> Option<(bool, Option<(bool, String)>)> {
        use crate::dataflow::index_nodes::{DONE_LINE, FAILED_PREFIX, STOPPED_PREFIX};
        use std::io::{Read, Seek, SeekFrom};
        let mut f = std::fs::File::open(journal).ok()?;
        let longueur = f.metadata().map(|m| m.len()).unwrap_or(0);
        if longueur < self.offset {
            // Réécrit depuis : tout relire.
            self.offset = 0;
            self.queue.clear();
        }
        let mut ajout = Vec::new();
        if f.seek(SeekFrom::Start(self.offset)).is_ok() {
            let _ = f.read_to_end(&mut ajout);
        }
        self.offset += ajout.len() as u64;
        // Les lignes complètes de l'ajout (la dernière, sans retour, attend la suite).
        let mut lignes = std::mem::take(&mut self.entamee);
        lignes.extend_from_slice(&ajout);
        let fin_complete = lignes.iter().rposition(|b| *b == b'\n').map(|i| i + 1).unwrap_or(0);
        self.entamee = lignes[fin_complete..].to_vec();
        self.neuves = String::from_utf8_lossy(&lignes[..fin_complete]).lines().map(str::to_string).collect();
        let mut cousu = std::mem::take(&mut self.queue);
        cousu.extend_from_slice(&ajout);
        let texte_pret = !ajout.is_empty() && String::from_utf8_lossy(&cousu).contains("plein texte prêt");
        let debut = cousu.len().saturating_sub(QUEUE_DU_JOURNAL);
        self.queue = cousu[debut..].to_vec();
        let queue = String::from_utf8_lossy(&self.queue);
        let fin = queue.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string()).and_then(|derniere| {
            if derniere.starts_with(DONE_LINE) {
                Some((true, derniere))
            } else if derniere.starts_with(FAILED_PREFIX) || derniere.starts_with(STOPPED_PREFIX) {
                Some((false, derniere))
            } else {
                None
            }
        });
        Some((texte_pret, fin))
    }
}

/// **L'avancement d'un index, lu dans une ligne de son journal** (Lucie, 8 novembre 2026 à
/// 16 h 30 : une barre qui avance, son pourcentage ; « par SSE, pas par polling ») : la
/// phase, et ce qui est fait sur le total. Les lignes de `index_nodes` et de
/// `catalog::progress` : « plein texte : N fichiers sur M (…) », « … · vecteurs N sur C
/// (P %, modèle) … », « … · vecteurs prêts (C morceaux, modèle) ».
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Avancement {
    pub phase: &'static str,
    pub fait: u64,
    pub total: u64,
}

pub(super) fn avancement_de_la_ligne(ligne: &str) -> Option<Avancement> {
    let nombre = |s: &str| s.trim().split(|c: char| !c.is_ascii_digit()).next().and_then(|n| n.parse::<u64>().ok());
    if let Some(i) = ligne.find("vecteurs prêts (") {
        let c = nombre(&ligne[i + "vecteurs prêts (".len()..])?;
        return Some(Avancement { phase: "vecteurs", fait: c, total: c });
    }
    // Le dernier « vecteurs » de la ligne (relecture d'everything declarative : une ligne
    // qui en porterait deux, « sans vecteurs … · vecteurs N sur C », se lit par le second).
    if let Some(i) = ligne.rfind("vecteurs ") {
        let reste = &ligne[i + "vecteurs ".len()..];
        if let Some((fait, apres)) = reste.split_once(" sur ") {
            if let (Some(fait), Some(total)) = (nombre(fait), nombre(apres)) {
                return Some(Avancement { phase: "vecteurs", fait, total });
            }
        }
    }
    if let Some(reste) = ligne.strip_prefix("plein texte : ") {
        if let Some((fait, apres)) = reste.split_once(" fichiers sur ") {
            if let (Some(fait), Some(total)) = (nombre(fait), nombre(apres)) {
                return Some(Avancement { phase: "plein texte", fait, total });
            }
        }
    }
    None
}

/// La cadence des avancements publiés : au plus un par seconde et par dépôt, plus un à
/// chaque changement de phase.
const CADENCE_DE_L_AVANCEMENT: Duration = Duration::from_secs(1);

/// Les fichiers et les symboles de l'index d'un backend (`fts_counts` de
/// `Backend::index_states`), relus une fois si une écriture tient le catalogue ;
/// `None` plutôt que des zéros.
fn comptes_de_l_index(_hote: &DaemonHost, hosted: &Arc<super::Hosted>) -> (Option<u64>, Option<u64>) {
    for essai in 0..2 {
        // **Sans jamais rouvrir le dépôt** : un dépôt fermé depuis la fin de l'index (une
        // fermeture, un hôte qui lâche) ne se rouvre pas pour un compte — la réouverture
        // tenait le slot pendant que la reprise le croyait ouvert (passe de la pile de
        // l'atelier, 8 novembre 2026). Fermé : pas de comptes.
        let etat = match hosted.backend.try_read() {
            Ok(g) => g.as_ref().and_then(|b| b.index_states().ok()).unwrap_or(Value::Null),
            Err(_) => Value::Null,
        };
        if etat["busy"] == true && essai == 0 {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        }
        let compte = |entite: &str| etat["fts_counts"][entite]["rows"].as_u64();
        return (compte("File"), compte("Symbol"));
    }
    (None, None)
}

/// **Suivre le premier index d'un dépôt** jusqu'à la dernière ligne de son journal, puis
/// publier `RepoIndexed` sur `repos`. Un fil nommé, borné à la vie de l'hôte (le `Weak` :
/// l'hôte parti, il sort sans rien dire) et par `bornes` (un journal qui ne paraît pas, un
/// journal qui ne finit pas : un échec dit tel). `quoi` porte le worktree, le dépôt et la
/// branche, repris dans l'événement.
pub(super) fn suivre_le_premier_index(hote: Weak<DaemonHost>, hosted: Arc<super::Hosted>, journal: PathBuf, quoi: Value, bornes: Bornes) {
    let progress = Arc::new(std::sync::Mutex::new(None));
    *hosted.index_progress.lock().unwrap_or_else(|p| p.into_inner()) = Arc::downgrade(&progress);
    let nom = format!("index-suivi:{}", hosted.id);
    let pour_l_hote = hote.clone();
    let fil = std::thread::Builder::new().name(nom).spawn(move || {
        let debut = Instant::now();
        // Le plein texte prêt, quand le journal le dit (« plein texte prêt · vecteurs … ») :
        // la recherche par mots répond dès ce moment.
        let mut texte_ms: Option<u64> = None;
        let mut lecture = LectureDuJournal::default();
        // Le dernier avancement publié, l'instant et ce qui était fait : le débit se mesure
        // entre deux publications.
        let mut publie: Option<(Avancement, Instant)> = None;
        let mut dernier: Option<Avancement> = None;
        let cle = hosted.manifest.display().to_string();
        let (ok, ligne) = loop {
            match lecture.lire(&journal) {
                None if debut.elapsed() > bornes.naissance => {
                    break (false, format!("le journal de l'index n'existe pas : {}", journal.display()));
                }
                None => {}
                Some((texte_pret, fin)) => {
                    if texte_pret && texte_ms.is_none() {
                        texte_ms = Some(debut.elapsed().as_millis() as u64);
                    }
                    for l in &lecture.neuves {
                        if let Some(a) = avancement_de_la_ligne(l) {
                            dernier = Some(a);
                        }
                    }
                    if let Some(a) = dernier.clone() {
                        let change_de_phase = publie.as_ref().is_none_or(|(p, _)| p.phase != a.phase);
                        let a_bouge = publie.as_ref().is_none_or(|(p, _)| p != &a);
                        let a_temps = publie.as_ref().is_none_or(|(_, t)| t.elapsed() >= CADENCE_DE_L_AVANCEMENT);
                        if a_bouge && (change_de_phase || a_temps) {
                            if let Some(h) = hote.upgrade() {
                                let debit = publie.as_ref().filter(|(p, _)| p.phase == a.phase && a.fait >= p.fait).map(|(p, t)| {
                                    let s = t.elapsed().as_secs_f64().max(0.001);
                                    (((a.fait - p.fait) as f64 / s) * 10.0).round() / 10.0
                                });
                                let mut e = json!({
                                    "kind": "IndexProgress",
                                    "phase": a.phase,
                                    "fait": a.fait,
                                    "total": a.total,
                                    "pourcent": if a.total > 0 { (a.fait * 100 / a.total).min(100) } else { 0 },
                                    "debit": debit,
                                    "unite": if a.phase == "vecteurs" { "morceaux" } else { "fichiers" },
                                    "at_ms": crate::events::maintenant_ms(),
                                });
                                if let (Some(o), Some(q)) = (e.as_object_mut(), quoi.as_object()) {
                                    for (k, v) in q {
                                        o.insert(k.clone(), v.clone());
                                    }
                                }
                                *progress.lock().unwrap_or_else(|p| p.into_inner()) = Some((a.clone(), Instant::now()));
                                h.ide_flux().publier("repos", &cle, e);
                            }
                            publie = Some((a, Instant::now()));
                        }
                    }
                    if let Some(fin) = fin {
                        break fin;
                    }
                }
            }
            if debut.elapsed() > bornes.plafond {
                break (false, format!("le journal de l'index n'a pas fini en {} min ({})", bornes.plafond.as_secs() / 60, journal.display()));
            }
            if hote.strong_count() == 0 {
                return;
            }
            std::thread::sleep(Duration::from_millis(250));
        };
        let Some(h) = hote.upgrade() else { return };
        drop(progress);
        let (fichiers, symboles) = if ok { comptes_de_l_index(&h, &hosted) } else { (None, None) };
        let reste = ligne.split_once(" — ").map(|(_, r)| r.to_string()).filter(|_| ok);
        let mut e = json!({
            "kind": "RepoIndexed",
            "ok": ok,
            "fichiers": fichiers,
            "symboles": symboles,
            "ms": debut.elapsed().as_millis() as u64,
            "texte_ms": texte_ms,
            "reste": reste,
            "erreur": (!ok).then_some(ligne),
            "journal": journal,
        });
        if let (Some(o), Some(q)) = (e.as_object_mut(), quoi.as_object()) {
            for (k, v) in q {
                o.insert(k.clone(), v.clone());
            }
        }
        h.ide_flux().publier("repos", &hosted.manifest.display().to_string(), e);
        h.publier_l_etat_de_l_hote();
    });
    // Le fil se joint quand l'hôte se défait ; un hôte déjà parti ne garde rien.
    if let (Ok(fil), Some(h)) = (fil, pour_l_hote.upgrade()) {
        let mut suivis = h.suivis.lock().unwrap_or_else(|p| p.into_inner());
        suivis.retain(|f| !f.is_finished());
        suivis.push(fil);
    }
}

/// Le chemin du journal dans le reçu d'`index`, où qu'il soit : la ligne
/// `journal : <chemin>` du texte (le format de l'outil), ou un champ `journal`.
fn journal_du_recu(v: &Value) -> Option<PathBuf> {
    match v {
        Value::String(s) => s.lines().find_map(|l| l.trim().strip_prefix("journal : ")).map(|p| PathBuf::from(p.trim())),
        Value::Object(o) => o.get("journal").and_then(Value::as_str).map(PathBuf::from).or_else(|| o.values().find_map(journal_du_recu)),
        Value::Array(a) => a.iter().find_map(journal_du_recu),
        _ => None,
    }
}

/// Read the same sample the follower published on SSE, scoped to this backend and run.
fn current_sample(h: &super::Hosted) -> Option<String> {
    let run = h.index_progress.lock().unwrap_or_else(|p| p.into_inner()).upgrade()?;
    let (a, at) = run.lock().unwrap_or_else(|p| p.into_inner()).clone()?;
    if a.total == 0 { return None; }
    Some(format!("dernière mesure de la phase {} : {}/{} ({} %), il y a {} s",
        a.phase, a.fait, a.total, (u128::from(a.fait) * 100 / u128::from(a.total)).min(100), at.elapsed().as_secs()))
}

/// L'état de l'index d'un manifeste hébergé, dit en mots, d'après `/etat`.
fn etat_de_l_index(etat: &Value, manifeste: &Path) -> String {
    let b = etat["backends"].as_array().and_then(|bs| bs.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(manifeste)));
    match b {
        None => "pas ouvert".into(),
        Some(b) if b["open"] != true => "pas ouvert".into(),
        Some(b) => match &b["index"] {
            Value::Object(index) if index.values().any(est_une_entite) => phrase_de_l_index(index),
            Value::Object(index) if index.get("busy") == Some(&Value::Bool(true)) => "indexation en cours : une écriture tient l'index, ses comptes se diront au paquet suivant".into(),
            Value::Object(index) if index.get("indexings").and_then(Value::as_u64).is_some_and(|n| n > 0) => "indexation en cours, rien de cherchable encore".into(),
            Value::Null | Value::Object(_) => "ouvert, pas encore indexé".into(),
            Value::String(s) => s.clone(),
            autre => autre.to_string(),
        },
    }
}

/// Une clé de `index` qui est une entité : elle porte `text` et `vectors`. Les autres
/// (`fts_counts`, `reads`, `watches`, `embedding`, …) disent l'état, pas une entité.
fn est_une_entite(v: &Value) -> bool {
    v["text"].is_string() && v["vectors"].is_string()
}

/// **L'index en mots, sans faux « en cours »** (c7, 8 novembre 2026, vu sur le poste de
/// Lucie : « plein texte : 4/7, vecteurs : 3/7 » sur un index prêt, lu « indexation en
/// cours »). On compte les entités seules, et pour les vecteurs les entités qui en
/// déclarent seulement. « prêt » quand tout l'est ; « en cours, N % » seulement quand un
/// pourcentage le dit.
fn phrase_de_l_index(index: &serde_json::Map<String, Value>) -> String {
    let entites: Vec<&Value> = index.values().filter(|v| est_une_entite(v)).collect();
    // « en cours » seulement quand une indexation vit (c7, 8 novembre 2026 : une note
    // d'avant un arrêt n'est pas un travail qui avance).
    let vit = index.get("indexings").and_then(Value::as_u64).is_some_and(|n| n > 0);
    let signal = |cle: &str, pourcent: &str, nom: &str, prets_mot: &str, declares: &str| -> String {
        let vus: Vec<&&Value> = entites.iter().filter(|e| e[cle] != "not_declared").collect();
        let n = vus.len();
        if n == 0 {
            return format!("sans {nom} déclarés");
        }
        let prets = vus.iter().filter(|e| e[cle] == "ready").count();
        let echecs = vus.iter().filter(|e| e[cle] == "failed").count();
        let compte = format!("{prets}/{n}{declares}");
        if prets == n {
            return format!("{nom} {prets_mot} ({compte})");
        }
        // Un pourcentage d'une entité en cours seulement : « jamais » à 0 % n'avance pas.
        let en_cours = vus
            .iter()
            .filter(|e| e[cle] == "running")
            .filter_map(|e| e[pourcent].as_u64())
            .filter(|p| *p > 0 && *p < 100)
            .min();
        let mut dit = format!("{nom} {compte}");
        if let Some(p) = en_cours {
            dit.push_str(&if vit { format!(", en cours, {p} %") } else { format!(", {p} % faits, rien ne tourne") });
        }
        if echecs > 0 {
            dit.push_str(&format!(", {echecs} en échec"));
        }
        dit
    };
    let dit = format!(
        "{}, {}",
        signal("text", "text_percent", "plein texte", "prêt", ""),
        signal("vectors", "vectors_percent", "vecteurs", "prêts", " déclarés")
    );
    // Une indexation qui tourne se dit, même quand aucun pourcentage ne l'a encore écrit.
    match index.get("indexings").and_then(Value::as_u64).filter(|n| *n > 0) {
        Some(_) if !dit.contains("en cours") => format!("{dit} ; indexation en cours"),
        _ => dit,
    }
}

/// Une commande git dans `dossier`, sa sortie ; l'erreur dit la commande et ce que
/// git a écrit.
fn git(dossier: &Path, args: &[&str]) -> Result<String, String> {
    let sortie = std::process::Command::new("git")
        .arg("-C")
        .arg(dossier)
        .args(args)
        .output()
        .map_err(|e| format!("git {} : {e}", args.join(" ")))?;
    if !sortie.status.success() {
        return Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&sortie.stderr).trim()));
    }
    Ok(String::from_utf8_lossy(&sortie.stdout).trim().to_string())
}

/// Le nom d'un dossier frère pour une branche : `/` devient `-`, le reste qui n'est
/// pas sûr dans un nom de dossier devient `_`.
fn dossier_de_branche(branche: &str) -> String {
    branche.chars().map(|c| match c {
        '/' => '-',
        c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.') => c,
        _ => '_',
    }).collect()
}

/// **Le témoin du premier index d'un worktree attaché** : à côté de son manifeste, le
/// chemin du journal de l'index lancé par l'attache. Ôté quand le journal finit par
/// [`DONE_LINE`](crate::dataflow::index_nodes::DONE_LINE) ; tant qu'il reste, un hôte
/// qui ouvre le worktree fermé relance l'index (c7, 8 novembre 2026, 16 h 09 : un
/// worktree attaché à 16 h 04, l'hôte reposé à 16 h 08, l'index n'avait plus repris).
pub(crate) fn marque_du_premier_index(manifeste: &Path) -> PathBuf {
    // Hors de l'arbre des déclarations : une tâche y verrait une déclaration inconnue.
    crate::builtin_templates::state_dir_of(manifeste).join("premier-index")
}

/// Le premier index d'un worktree reste-t-il à finir ? Ôte le témoin d'un index fini.
fn premier_index_a_finir(manifeste: &Path) -> bool {
    let marque = marque_du_premier_index(manifeste);
    let Ok(journal) = std::fs::read_to_string(&marque) else { return false };
    let fini = std::fs::read_to_string(journal.trim())
        .ok()
        .and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.starts_with(crate::dataflow::index_nodes::DONE_LINE)))
        .unwrap_or(false);
    if fini {
        let _ = std::fs::remove_file(&marque);
    }
    !fini
}

/// **Lance l'index d'un backend ouvert** et pose le témoin de son journal ; rend le
/// journal. Un index qui tourne déjà n'en lance pas un second.
/// Le suiveur d'archi s'y pose (`suivre_le_premier_index`) : la fin, l'avancement et la
/// reprise se disent sur le flux, quel que soit le chemin qui a lancé l'index (l'attache,
/// la reprise, le rattrapage à l'ouverture).
fn lancer_sur(b: &crate::backend::Backend, manifeste: &Path, suivi: Option<(Weak<DaemonHost>, Arc<super::Hosted>)>) -> Result<Option<PathBuf>, String> {
    if crate::dataflow::index_nodes::indexings_running(&b.catalog) > 0 {
        return Ok(None);
    }
    let v = b.call("index", json!({ "confirm": true }))?;
    let journal = journal_du_recu(&v);
    if let Some(j) = &journal {
        let marque = marque_du_premier_index(manifeste);
        if let Some(d) = marque.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(marque, j.display().to_string());
        if let Some((hote, hosted)) = suivi {
            let racine = super::espace_du_manifeste(manifeste);
            let (depot, branche) = racine.as_deref().map(|r| (super::repo_of(r), super::branch_of(r))).unwrap_or((None, None));
            let quoi = json!({ "worktree": racine, "depot": depot, "branche": branche });
            suivre_le_premier_index(hote, hosted, j.clone(), quoi, BORNES_DU_SUIVI);
        }
    }
    Ok(journal)
}

/// **À l'ouverture d'un backend par l'hôte** : son index repart en fond quand son
/// premier index a été coupé (le témoin `.premier-index`), ou quand le manifeste déclare
/// `embeddings.catch_up_on_open` et que des morceaux sont encore sans vecteur — la
/// réouverture reconstruit l'index HNSW mais ne solde aucune dette (c7, 8 novembre 2026 :
/// wt-react5 resté à 15 % de vecteurs 18 minutes après sa réouverture). Une base qui ne
/// déclare ni l'un ni l'autre n'est jamais indexée par là.
pub(super) fn a_l_ouverture(hote: &DaemonHost, hosted: &super::Hosted, b: &crate::backend::Backend) {
    if !b.prepared().manifest.tools.contains_key("index") {
        return;
    }
    let coupe = premier_index_a_finir(&hosted.manifest);
    let dette = if coupe || !b.prepared().manifest.embeddings.as_ref().is_some_and(|e| e.catch_up_on_open) {
        0
    } else {
        b.catalog.lock().unwrap_or_else(|p| p.into_inner()).index_progress().map(|p| p.dense_missing() + p.sparse_missing()).unwrap_or(0)
    };
    // **Une analyse d'avant** (22 novembre 2026, ticket `2026-11-22-une-montee-des-regles-n-est-vue-qu-a-un-index-entier`,
    // la piste de c7) : des lignes `File` faites sous une autre version de l'analyse (`code::version_de_l_analyse` : le
    // commit de codeparsers, `REGLES_DE_L_ANALYSE`, le gabarit). Seule la passe entière les compare ; la montre ne
    // reprend que les fichiers changés sur le disque. Sans repasse, la base servirait l'analyse d'avant sans le dire :
    // l'index repart de lui-même, quelle que soit la déclaration du manifeste.
    let perimes = if coupe { 0 } else { files_of_another_analysis(b) };
    if !coupe && dette == 0 && perimes == 0 {
        return;
    }
    let pourquoi = if coupe {
        "son premier index avait été coupé".to_string()
    } else if perimes > 0 {
        format!("{perimes} fichier(s) analysés sous une autre version de l'analyse — la repasse de l'analyse")
    } else {
        format!("{dette} morceaux encore sans vecteur")
    };
    let suivi = hote.soi.get().cloned().zip(hote.hosted_existing(&hosted.manifest));
    match lancer_sur(b, &hosted.manifest, suivi) {
        Ok(j) => {
            hosted.rattrapage.store(j.is_some(), std::sync::atomic::Ordering::SeqCst);
            eprintln!(
            "[hôte] {} : {pourquoi} — l'index repart en fond{}",
            hosted.manifest.display(),
            j.map(|j| format!(" (journal : {})", j.display())).unwrap_or_default()
            )
        }
        Err(e) => eprintln!("[hôte] {} : {pourquoi}, mais l'index n'a pas pu repartir : {e}", hosted.manifest.display()),
    }
}

/// Les lignes `File` d'un backend de code dont l'analyse n'est pas la courante (0 pour un backend sans `File`, ou sans
/// version d'analyse déclarée).
fn files_of_another_analysis(b: &crate::backend::Backend) -> u64 {
    let cat = b.catalog.lock().unwrap_or_else(|p| p.into_inner());
    let courante = cat.version_de_l_analyse.clone();
    if courante.is_empty() || cat.entity_config("File").is_none() {
        return 0;
    }
    let visible = cat.condition_visible("f").map(|c| format!(" AND {c}")).unwrap_or_default();
    cat.execute_raw_with_params(
        &format!("MATCH (f:File) WHERE f.analyse <> $v{visible} RETURN count(f)"),
        &[crate::connection::QueryParam::new("v", crate::connection::CypherValue::String(courante))],
    )
    .ok()
    .and_then(|r| r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()))
    .map_or(0, |n| n.max(0) as u64)
}

/// **La carte de l'avancement d'un dépôt dont l'index tourne**, que la page rend sous le
/// tour et nourrit des `IndexProgress` du flux (Lucie, 8 novembre 2026, 16 h 30 : « par
/// SSE, pas par polling »). Lu sans ouvrir le dépôt : un dépôt fermé n'avance pas.
fn carte_si_avance(hote: &super::DaemonHost, manifeste: &Path) -> Option<Value> {
    let h = hote.hosted_existing(manifeste)?;
    let avance = h.backend.try_read().ok().is_some_and(|g| g.as_ref().is_some_and(|b| crate::dataflow::index_nodes::indexings_running(&b.catalog) > 0));
    if !avance {
        return None;
    }
    // « dépôt · branche », le titre de la carte (archi : sinon elle montre l'id).
    let racine = super::espace_du_manifeste(manifeste);
    let titre = racine.as_deref().and_then(|r| {
        let depot = super::repo_of(r)?;
        Some(match super::branch_of(r) {
            Some(b) => format!("{depot} · {b}"),
            None => depot,
        })
    });
    Some(json!({ "kind": "index_progress", "sujets": ["repos"], "repo": h.id, "manifest": h.manifest, "titre": titre }))
}

/// Le backend de `h` est-il ouvert dans l'hôte (ou en train de l'être) ?
fn ouvert(h: &super::Hosted) -> bool {
    h.backend.try_read().map(|g| g.is_some()).unwrap_or(true)
}

/// **Lance l'index d'un worktree** et pose le témoin de son journal ; dit en mots ce
/// qui est parti.
/// The file that says a tree is attached without an index, beside its `templates/`: `{since_ms, watches}`, the
/// template's watches kept aside for the index made on demand.
fn no_index_note_path(manifeste: &Path) -> Option<PathBuf> {
    manifeste.ancestors().find(|a| a.file_name().is_some_and(|n| n == "templates")).and_then(Path::parent).map(|d| d.join("no-index.json"))
}

/// Whether a tree is attached without an index.
/// **The repository's index for one of its worktrees** (23 Nov 2026): when `worktree` is a linked worktree of a repository
/// attached with an index, that repository's base is copied as the worktree's (`manifeste`'s database), before its
/// backend opens. `false` for anything else, or when the copy fails (said on the host's error output).
fn copy_the_repositorys_index(hote: &DaemonHost, racines: &crate::code_tree::Roots, worktree: &Path, manifeste: &Path) -> bool {
    let Ok(commun) = git(worktree, &["rev-parse", "--path-format=absolute", "--git-common-dir"]) else { return false };
    let Some(principal) = Path::new(commun.trim()).parent().and_then(|p| p.canonicalize().ok()) else { return false };
    if worktree.canonicalize().is_ok_and(|w| w == principal) {
        return false;
    }
    let Ok(Some(du_depot)) = racines.manifest_for_tree(&principal) else { return false };
    if !du_depot.is_file() || attached_without_index(&du_depot) {
        return false;
    }
    let du_depot = du_depot.canonicalize().unwrap_or(du_depot);
    let cible = match crate::backend::PreparedBackend::load(manifeste) {
        Ok(p) => p.path(&p.manifest.database),
        Err(_) => return false,
    };
    let copie = hote.hosted(&du_depot).and_then(|h| hote.with_backend(&h, |b| b.copy_database_to(&cible))).and_then(|r| r);
    match copie {
        Ok(_) => true,
        Err(e) => {
            eprintln!("[démon] {} : l'index de {} ne se copie pas pour ce worktree ({e}) : il est attaché sans index", worktree.display(), principal.display());
            false
        }
    }
}

pub(super) fn attached_without_index(manifeste: &Path) -> bool {
    no_index_note_path(manifeste).is_some_and(|f| f.is_file())
}

/// Takes the template's watches out of a tree's manifest and keeps them aside: nothing indexes the folder.
fn set_watches_aside(manifeste: &Path) -> Result<(), String> {
    let fichier = no_index_note_path(manifeste).ok_or_else(|| format!("{} n'est pas sous un dossier templates/", manifeste.display()))?;
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(manifeste).map_err(|e| format!("{} : {e}", manifeste.display()))?)
        .map_err(|e| format!("{} : {e}", manifeste.display()))?;
    let montres = m.as_object_mut().and_then(|o| o.remove("watches")).unwrap_or(Value::Null);
    std::fs::write(manifeste, serde_json::to_string_pretty(&m).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{} : {e}", manifeste.display()))?;
    let note = json!({ "since_ms": crate::catalog::retard::now_ms(), "watches": montres });
    std::fs::write(&fichier, serde_json::to_string_pretty(&note).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{} : {e}", fichier.display()))
}

/// The note of a tree attached without an index (`no-index.json`), `None` for a tree with its index.
pub(super) fn no_index_note(manifeste: &Path) -> Option<Value> {
    let f = no_index_note_path(manifeste)?;
    serde_json::from_str(&std::fs::read_to_string(f).ok()?).ok()
}

/// Keeps « non merci » for the index of a tree attached without one (`refused_ms` in its note).
pub(super) fn note_decline(manifeste: &Path) -> Result<(), String> {
    let fichier = no_index_note_path(manifeste).filter(|f| f.is_file()).ok_or("ce dossier a déjà son index : il n'y a rien à refuser")?;
    let mut note = no_index_note(manifeste).unwrap_or_else(|| json!({}));
    note["refused_ms"] = json!(crate::catalog::retard::now_ms());
    std::fs::write(&fichier, serde_json::to_string_pretty(&note).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{} : {e}", fichier.display()))
}

/// Puts a tree's watches back in its manifest from `no-index.json`, and removes the note (the index made on demand).
/// `false` for a tree that was not attached without an index.
pub(super) fn restore_watches(manifeste: &Path) -> Result<bool, String> {
    let Some(fichier) = no_index_note_path(manifeste).filter(|f| f.is_file()) else { return Ok(false) };
    let note: Value = serde_json::from_str(&std::fs::read_to_string(&fichier).map_err(|e| format!("{} : {e}", fichier.display()))?)
        .map_err(|e| format!("{} : {e}", fichier.display()))?;
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(manifeste).map_err(|e| format!("{} : {e}", manifeste.display()))?)
        .map_err(|e| format!("{} : {e}", manifeste.display()))?;
    if !note["watches"].is_null() {
        m["watches"] = note["watches"].clone();
    }
    std::fs::write(manifeste, serde_json::to_string_pretty(&m).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{} : {e}", manifeste.display()))?;
    std::fs::remove_file(&fichier).map_err(|e| format!("{} : {e}", fichier.display()))?;
    Ok(true)
}

pub(super) fn lancer_l_index(hote: &super::DaemonHost, h: &super::Hosted, manifeste: &Path) -> String {
    // Un index déjà reparti à l'ouverture (`a_l_ouverture`) se dit de même.
    let suivi = hote.soi.get().cloned().zip(hote.hosted_existing(manifeste));
    match hote.with_backend(h, |b| lancer_sur(b, manifeste, suivi)) {
        Ok(Ok(_)) => {
            // **Un outil l'attend : il tient la porte**, qu'il l'ait lancé ou trouvé en cours
            // (relancé à l'ouverture par `a_l_ouverture`, dans ce même appel). Sinon la
            // réouverture d'un service d'embarquement revenu, ou une fermeture, l'arrêterait
            // sous l'outil qui l'a demandé (archi, 8 novembre 2026 : « index … en échec :
            // indexation arrêtée entre deux passes de vecteurs », 1 fois sur 3).
            h.rattrapage.store(false, std::sync::atomic::Ordering::SeqCst);
            "son index est lancé en fond ; sa fin se dira sur le flux de l'IDE".to_string()
        }
        Ok(Err(e)) | Err(e) => format!("son index n'a pas pu partir : {e}"),
    }
}

/// **Rouvre un worktree fermé dont le premier index n'a pas fini** : l'ouverture le
/// relance (`a_l_ouverture`). Rend ce qui est parti, ou `None` s'il n'y avait rien à
/// reprendre.
fn reprendre_si_fini_pas(hote: &super::DaemonHost, manifeste: &Path) -> Option<String> {
    if !premier_index_a_finir(manifeste) {
        return None;
    }
    let h = hote.hosted(manifeste).ok()?;
    if ouvert(&h) {
        return None;
    }
    Some(lancer_l_index(hote, &h, manifeste))
}

impl super::DaemonHost {
    /// **Au démarrage de l'hôte, les premiers index des worktrees attachés reprennent**
    /// (c7, 8 novembre 2026, 16 h 09). Seuls les worktrees dont le témoin dit un index pas
    /// fini sont ouverts : un dépôt inscrit sans témoin (la base principale de Lucie)
    /// n'est jamais ouvert ni indexé par là.
    pub fn reprendre_les_premiers_index(self: &Arc<Self>) -> Vec<String> {
        let Ok(racines) = self.racines_de_code() else { return Vec::new() };
        racines
            .registered_manifests()
            .into_iter()
            .filter_map(|m| {
                let m = m.canonicalize().unwrap_or(m);
                reprendre_si_fini_pas(self, &m).map(|dit| format!("{} : {dit}", m.display()))
            })
            .collect()
    }
}

impl HoteDesWorktrees {
    /// **Attach a folder, with its index or without** (archi's page « un agent qui part neutre », 21 November 2026):
    /// `indexer` false attaches a folder that the standard file tools serve and nothing indexes — no first index, no
    /// watch (the template's `watches` are kept aside in `no-index.json`, beside the tree's templates, for the index
    /// made on demand). The agent's `attach_worktree` attaches with its index, as before.
    pub fn attach_with(&self, path: &Path, indexer: bool) -> Result<WorktreeAnswer, String> {
        let worktree = path
            .canonicalize()
            .map_err(|e| format!("le worktree {} n'existe pas ({e}) : donnez le chemin d'un dossier sur ce poste", path.display()))?;
        if !worktree.is_dir() {
            return Err(format!("{} n'est pas un dossier : un worktree est un dossier", worktree.display()));
        }
        let hote = self.hote()?;
        let racines = hote.racines_de_code()?;
        let (manifeste, deja, indexer) = racines.with_tree_registration(|| {
            if let Some(m) = racines.manifest_for_tree(&worktree)? { return Ok((m, true, indexer)); }
            let (nom, label) = racines.available_tree_slot(&worktree)?;
            std::fs::create_dir_all(&racines.data).map_err(|e| format!("{} : {e}", racines.data.display()))?;
            let (source, a_effacer) = gabarit_livre(&racines.data)?;
            let inscrit = crate::code_tree::add_files_with_label(&racines, &worktree, &source.display().to_string(), Some(&nom), false, Some(&label));
            let _ = std::fs::remove_dir_all(&a_effacer);
            let manifeste = inscrit?.manifest;
            // Reuse an index only for a linked worktree of this exact registered repository.
            let indexer = indexer || copy_the_repositorys_index(&hote, &racines, &worktree, &manifeste);
            if !indexer { set_watches_aside(&manifeste)?; }
            Ok((manifeste, false, indexer))
        })?;
        // Comparé à `/etat` par son chemin canonique, comme l'hôte le tient.
        let manifeste = manifeste.canonicalize().unwrap_or(manifeste);
        let h = hote.hosted(&manifeste)?;
        let etait_ferme = !ouvert(&h);
        hote.with_backend(&h, |_| ())?;
        let depot = super::repo_of(&worktree);
        let branche = super::branch_of(&worktree);
        // Le premier index part en fond. Un worktree déjà attaché mais fermé (un hôte
        // redémarré depuis) se rouvre et relance le sien, qui reprend ce qui manque ; un
        // worktree ouvert garde le sien (c7, 8 novembre 2026, 16 h 09).
        let index = if !indexer || attached_without_index(&manifeste) || (deja && !etait_ferme) { None } else { Some(lancer_l_index(&hote, &h, &manifeste)) };
        hote.ide_flux().publier(
            "repos",
            &manifeste.display().to_string(),
            json!({ "kind": "RepoAttached", "worktree": worktree, "depot": depot, "branche": branche, "deja": deja }),
        );
        hote.publier_l_etat_de_l_hote();
        let ou = match (&depot, &branche) {
            (Some(d), Some(b)) => format!("dépôt {d}, branche {b}"),
            (Some(d), None) => format!("dépôt {d}, tête détachée"),
            (None, _) => "hors d'un dépôt git".to_string(),
        };
        let ui: Vec<Value> = carte_si_avance(&hote, &manifeste).into_iter().collect();
        let text = match index {
            None if attached_without_index(&manifeste) => format!(
                "Dossier attaché sans index : {} ({ou}) ; les outils de fichiers le servent (lire, chercher, éditer, lancer), et son index se crée à la demande.",
                worktree.display()
            ),
            Some(i) if deja => format!("Le worktree {} est déjà attaché ({ou}) ; il était fermé, il est rouvert, et {i}. list_worktrees dit où il en est.", worktree.display()),
            Some(i) => format!("Worktree attaché : {} ({ou}) ; {i}. list_worktrees dit où il en est.", worktree.display()),
            None => format!(
                "Le worktree {} est déjà attaché ({ou}) : il est ouvert ; son index : {}.",
                worktree.display(),
                etat_de_l_index(&hote.state(), &manifeste)
            ),
        };
        let identity = target_receipt(&hote, &manifeste, &worktree, &h.id)?;
        let text = format!("{text}\nReçu : {identity}");
        Ok(WorktreeAnswer { text, ui })
    }
}

impl WorktreeHost for HoteDesWorktrees {
    fn attach(&self, path: &Path) -> Result<WorktreeAnswer, String> {
        self.attach_with(path, true)
    }

    fn open_branch(&self, path: &Path, branch: &str, from: Option<&str>) -> Result<WorktreeAnswer, String> {
        let lieu = path
            .canonicalize()
            .map_err(|e| format!("{} n'existe pas ({e}) : donnez un worktree ou un dépôt de ce poste", path.display()))?;
        let depot = PathBuf::from(git(&lieu, &["rev-parse", "--show-toplevel"]).map_err(|_| format!("{} n'est dans aucun dépôt git : open_branch ouvre une branche d'un dépôt", lieu.display()))?);
        // Le dépôt principal (pas un worktree lié) : ses worktrees frères vivent à côté de lui.
        let commun = git(&depot, &["rev-parse", "--path-format=absolute", "--git-common-dir"])?;
        let principal = Path::new(&commun).parent().map(Path::to_path_buf).unwrap_or_else(|| depot.clone());
        git(&principal, &["check-ref-format", "--branch", branch]).map_err(|_| format!("« {branch} » n'est pas un nom de branche valide"))?;
        let nom = principal.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "depot".into());
        let parent = principal.parent().ok_or_else(|| format!("{} n'a pas de dossier parent", principal.display()))?;
        let frere = parent.join(format!("{nom}-{}", dossier_de_branche(branch)));
        // La branche déjà ouverte dans un worktree : on l'attache, sans git.
        let ouverts = git(&principal, &["worktree", "list", "--porcelain"])?;
        let mut deja: Option<PathBuf> = None;
        let mut courant: Option<PathBuf> = None;
        for l in ouverts.lines() {
            if let Some(p) = l.strip_prefix("worktree ") {
                courant = Some(PathBuf::from(p));
            } else if l.strip_prefix("branch ").is_some_and(|b| b == format!("refs/heads/{branch}")) {
                deja = courant.clone();
            }
        }
        let (worktree, commande) = match deja {
            Some(w) => (w, None),
            None => {
                if frere.exists() {
                    return Err(format!("{} existe déjà et ne tient pas la branche {branch} : choisissez une autre branche, ou attachez ce dossier", frere.display()));
                }
                let existe = git(&principal, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).is_ok();
                let frere_txt = frere.display().to_string();
                let depart = from.unwrap_or("HEAD");
                let args: Vec<&str> = if existe { vec!["worktree", "add", &frere_txt, branch] } else { vec!["worktree", "add", "-b", branch, &frere_txt, depart] };
                git(&principal, &args)?;
                (frere.clone(), Some(format!("git -C {} {}", principal.display(), args.join(" "))))
            }
        };
        let WorktreeAnswer { text: attache, ui } = self.attach(&worktree)?;
        // **Né de l'atelier** : un worktree que cette commande a créé se marque, une fois inscrit (décision de
        // c7, 9 novembre 2026) ; l'atelier l'écrira au nom de l'utilisatrice. Une branche
        // déjà ouverte ailleurs ne l'est pas : c'est l'arbre de quelqu'un.
        if commande.is_some() {
            let racines = self.hote()?.racines_de_code()?;
            let marque = racines.mark_for_tree(&worktree)?.ok_or("worktree créé mais non inscrit")?;
            if let Some(d) = marque.parent() {
                std::fs::create_dir_all(d).map_err(|e| format!("{} : {e}", d.display()))?;
            }
            std::fs::write(&marque, "open_branch\n").map_err(|e| format!("{} : {e}", marque.display()))?;
        }
        let text = match commande {
            Some(c) => format!("Branche {branch} ouverte dans le worktree {} (commande : `{c}`). {attache}", worktree.display()),
            None => format!("La branche {branch} est déjà ouverte dans le worktree {} : aucune commande git. {attache}", worktree.display()),
        };
        Ok(WorktreeAnswer { text, ui })
    }

    fn progress(&self, repo: Option<&str>) -> Result<WorktreeAnswer, String> {
        let hote = self.hote()?;
        let mut lignes = Vec::new();
        let mut ui = Vec::new();
        let etat = hote.state();
        for m in hote.racines_de_code()?.registered_manifests() {
            let m = m.canonicalize().unwrap_or(m);
            let racine = super::espace_du_manifeste(&m);
            let (depot, branche) = racine.as_deref().map(|r| (super::repo_of(r), super::branch_of(r))).unwrap_or((None, None));
            let carte = carte_si_avance(&hote, &m);
            let sample = hote.hosted_existing(&m).and_then(|h| current_sample(&h));
            let vise = match repo {
                // Un dépôt nommé : son nom, sa branche, « dépôt · branche » ou un bout du chemin.
                Some(r) => {
                    let r = r.trim();
                    depot.as_deref() == Some(r)
                        || branche.as_deref() == Some(r)
                        || depot.as_deref().zip(branche.as_deref()).is_some_and(|(d, b)| format!("{d} · {b}") == r)
                        || racine.as_deref().is_some_and(|p| p.to_string_lossy().contains(r))
                }
                None => carte.is_some() || sample.is_some(),
            };
            if !vise {
                continue;
            }
            let cible = hote.hosted(&m)?;
            lignes.push(format!(
                "- {} — dépôt {}, branche {} ; index : {} ; identité : {} ; contexte : {}",
                racine.as_deref().map(|r| r.display().to_string()).unwrap_or_else(|| "?".into()),
                depot.as_deref().unwrap_or("hors git"),
                branche.as_deref().unwrap_or("détachée"),
                sample.unwrap_or_else(|| etat_de_l_index(&etat, &m)),
                target_receipt(&hote, &m, racine.as_deref().ok_or("racine inscrite absente")?, &cible.id)?,
                json!({"target":{"kind":"backend","id":cible.id}})
            ));
            ui.extend(carte);
        }
        let text = match (repo, lignes.is_empty()) {
            (Some(r), true) => return Err(format!("aucun worktree attaché ne répond à « {r} » : list_worktrees les dit")),
            (None, true) => "Aucun index n'avance en ce moment.".to_string(),
            (_, false) if ui.is_empty() => lignes.join("\n"),
            (_, false) => format!("{}\nLa carte sous ce message suit l'avancement en direct.", lignes.join("\n")),
        };
        Ok(WorktreeAnswer { text, ui })
    }

    fn read(&self, racine: Option<&Path>, path: &str, offset: usize, length: usize) -> Result<WorktreeAnswer, String> {
        self.hote()?.atelier_lire(racine, path, offset, length, Some(&self.backend)).map(WorktreeAnswer::from)
    }

    fn read_scope(&self, racine: Option<&Path>, name: &str, path: &str) -> Result<WorktreeAnswer, String> {
        self.hote()?.atelier_lire_scope(racine, name, path, Some(&self.backend)).map(WorktreeAnswer::from)
    }

    fn ask(&self, racine: Option<&Path>, path: &str, mode: &str, reason: &str) -> Result<WorktreeAnswer, String> {
        self.hote()?.atelier_demander(racine, path, mode, reason, Some(&self.backend))
    }

    fn glob(&self, racine: Option<&Path>, ask: &Value) -> Result<WorktreeAnswer, String> {
        super::atelier_fichiers::glob_sous(racine, ask).map(WorktreeAnswer::from)
    }

    fn edit(&self, racine: Option<&Path>, path: &str, edition: crate::dataflow::fichier_nodes::Edition) -> Result<WorktreeAnswer, String> {
        self.hote()?.atelier_ecrire(racine, path, edition, Some(&self.backend)).map(WorktreeAnswer::from)
    }

    fn list(&self) -> Result<WorktreeAnswer, String> {
        let hote = self.hote()?;
        let manifestes = hote.racines_de_code()?.registered_manifests();
        if manifestes.is_empty() {
            return Ok(WorktreeAnswer::from("Aucun worktree attaché : attach_worktree en attache un.".to_string()));
        }
        // Un worktree fermé dont le premier index n'a pas fini se rouvre et le relance :
        // « pas ouvert » ne se dit plus d'un index qui devrait tourner.
        let manifestes: Vec<PathBuf> = manifestes.into_iter().map(|m| m.canonicalize().unwrap_or(m)).collect();
        for m in &manifestes {
            let _ = reprendre_si_fini_pas(&hote, m);
        }
        let etat = hote.state();
        let mut lignes = vec![format!("{} worktree(s) attaché(s) :", manifestes.len())];
        let ui: Vec<Value> = manifestes.iter().filter_map(|m| carte_si_avance(&hote, m)).collect();
        for m in manifestes {
            let racine = super::espace_du_manifeste(&m);
            let (depot, branche) = racine.as_deref().map(|r| (super::repo_of(r), super::branch_of(r))).unwrap_or((None, None));
            let cible = hote.hosted(&m)?;
            lignes.push(format!(
                "- {} — dépôt {}, branche {} ; index : {} ; identité : {} ; contexte : {}",
                racine.as_deref().map(|r| r.display().to_string()).unwrap_or_else(|| "?".into()),
                depot.as_deref().unwrap_or("hors git"),
                branche.as_deref().unwrap_or("détachée"),
                current_sample(&cible).unwrap_or_else(|| etat_de_l_index(&etat, &m)),
                target_receipt(&hote, &m, racine.as_deref().ok_or("racine inscrite absente")?, &cible.id)?,
                json!({"target":{"kind":"backend","id":cible.id}})
            ));
        }
        Ok(WorktreeAnswer { text: lignes.join("\n"), ui })
    }
}

#[cfg(all(test, feature = "rag3db-native"))]
#[path = "worktrees_analysis_version_tests.rs"]
mod analysis_version_tests;

#[cfg(all(test, feature = "rag3db-native", feature = "code"))]
#[path = "worktrees_batch_independence_tests.rs"]
mod batch_independence_tests;

#[cfg(all(test, feature = "rag3db-native"))]
mod tests {
    use super::super::chat::ChatModel;
    use super::super::chat_qui_code::hote;
    use crate::llm::{CallbackLlm, Llm, MockLlm, Turn};
    use serde_json::{json, Value};
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    fn git(dir: &Path, args: &[&str]) {
        assert!(std::process::Command::new("git").args(args).current_dir(dir).status().unwrap().success(), "git {args:?}");
    }

    /// Un écrivain qui garde ce que le flux lui envoie.
    struct Capte(Arc<Mutex<Vec<u8>>>);
    impl std::io::Write for Capte {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    /// **L'atelier ouvre un worktree existant par un mot** (page 03 du 7 novembre 2026,
    /// lot 0 ; Lucie, 8 novembre : « l'atelier oui absolument »). Dans le chat de l'atelier,
    /// le modèle appelle `attach_worktree` avec le chemin d'un petit dépôt git : le
    /// manifeste du worktree est posé, il paraît dans `/etat`, `RepoAttached` passe sur le
    /// flux, son index part en fond, `list_worktrees` le dit ; un second appel dit « déjà
    /// attaché ». Aucune commande git n'est lancée par l'atelier.
    #[test]
    fn the_workshop_attaches_an_existing_worktree_from_the_chat() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        // L'atelier : le gabarit livré, copié comme un manifeste de l'utilisatrice.
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };

        let vus = Arc::new(Mutex::new(Vec::<String>::new()));
        let chemin = depot.display().to_string();
        let model: ChatModel = {
            let vus = vus.clone();
            Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
                let (vus, chemin) = (vus.clone(), chemin.clone());
                Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                    let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                    let resultats: Vec<String> = turns[depuis..].iter().filter(|t| t.role == "tool").map(|t| t.content.clone()).collect();
                    match resultats.last() {
                        None => MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink),
                        Some(r) => {
                            vus.lock().unwrap().push(r.clone());
                            MockLlm::new("C'est fait.").generate(turns, opts, sink)
                        }
                    }
                })))
            })
        };
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines.clone()).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&atelier).unwrap();
        host.with_backend(&h, |_| ()).expect("l'atelier s'ouvre");

        host.chat_turn(&h.id, &format!("Ouvre le worktree {}", depot.display())).expect("le tour");
        let vu = vus.lock().unwrap().first().cloned().unwrap_or_default();
        assert!(vu.contains("Worktree attaché") && vu.contains("dépôt rag3db-essai, branche essai") && vu.contains("son index est lancé en fond"), "{vu}");
        assert!(!vu.contains("backend"), "le vocabulaire de l'utilisatrice : {vu}");
        // 1. Le manifeste posé.
        let manifeste = racines.manifest("code-rag3db-essai");
        assert!(manifeste.is_file(), "{}", manifeste.display());
        // 2. Le dépôt dans /etat.
        let etat = host.state();
        let canon = manifeste.canonicalize().unwrap();
        assert!(etat["backends"].as_array().unwrap().iter().any(|b| b["manifest"].as_str().map(Path::new) == Some(canon.as_path()) && b["open"] == true), "{etat:#}");
        // 3. RepoAttached sur le flux.
        let capte = String::from_utf8_lossy(&flux.lock().unwrap()).into_owned();
        assert!(capte.contains("RepoAttached") && capte.contains("rag3db-essai"), "{capte}");
        // 4. L'index lancé, que list_worktrees dit ; le second appel dit « déjà attaché ».
        let liste = host.with_backend(&h, |b| b.call("list_worktrees", json!({}))).unwrap().unwrap();
        let liste = liste["result"].as_str().unwrap_or_default().to_string();
        assert!(liste.contains("1 worktree(s) attaché(s)") && liste.contains(&depot.canonicalize().unwrap().display().to_string()) && liste.contains("branche essai"), "{liste}");
        let encore = host.with_backend(&h, |b| b.call("attach_worktree", json!({ "path": depot }))).unwrap().unwrap();
        let encore = encore["result"].as_str().unwrap_or_default().to_string();
        assert!(encore.contains("déjà attaché") && encore.contains("il est ouvert"), "{encore}");
        let _: Value = etat;
    }

    /// **Un worktree attaché paraît sous « Dépôts » sans recharger la page** (c7, 8
    /// novembre 2026, la suite de la barre). Dans le chat de l'atelier, l'utilisatrice
    /// demande d'ouvrir un worktree ; le modèle appelle `attach_worktree` ; la barre, en
    /// vue par dépôt, montre le dépôt et sa branche dès `RepoAttached`, la page jamais
    /// rechargée.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn un_worktree_attache_parait_sous_depots_sans_recharger_la_page() {
        use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
        const TEMOIN: &str = "un_worktree_attache_parait_sous_depots_sans_recharger_la_page";
        let Some(binaire) = navigateur_ou_saut(TEMOIN) else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        let chemin = depot.display().to_string();
        let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let chemin = chemin.clone();
            Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                if turns[depuis..].iter().any(|t| t.role == "tool") {
                    MockLlm::new("C'est fait.").generate(turns, opts, sink)
                } else {
                    MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink)
                }
            })))
        });
        let (runs, chats) = (d.path().join("runs"), d.path().join("chats"));
        let (adresse, fil) = crate::daemon_host::tests::hote_garde_avec("j", move |h| h.with_racines_de_code(racines).with_runs_root(runs).with_chats_root(chats).with_chat_model(model));
        let racine = format!("http://{adresse}");
        let ide = |methode: &str, route: &str, corps: Value| -> Value {
            let agent = crate::daemon::agent_de_temoin();
            let mut r = if methode == "GET" {
                agent.get(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").call().unwrap()
            } else {
                agent.post(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").header("content-type", "application/json").send(corps.to_string()).unwrap()
            };
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        };
        assert_eq!(ide("POST", "/ide/describe", json!({ "manifest": atelier }))["ok"], true);
        let etat = ide("GET", "/ide/etat", Value::Null);
        let canon = atelier.canonicalize().unwrap();
        let id = etat["backends"]
            .as_array()
            .and_then(|a| a.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(canon.as_path())))
            .and_then(|b| b["id"].as_str())
            .unwrap_or_else(|| panic!("l'atelier dans l'état : {etat:#}"))
            .to_string();

        let mut n = Navigateur::lancer(&binaire);
        n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false }));
        n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        n.aller(
            &format!("{racine}/ide/code/{id}/chat"),
            "document.querySelector('#send') && !document.querySelector('#send').disabled && document.getElementById('lien')?.textContent === 'flux : ouvert'",
        );
        n.evaluer("(() => { const s = document.querySelector('#vue-barre'); const set = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set; set.call(s, 'repo'); s.dispatchEvent(new Event('change', { bubbles: true })); })()");
        n.attendre("!!document.querySelector('#arbre-depots')", "la vue par dépôt");
        let sel = "#arbre-depots .depot[data-depot=\"rag3db-essai\"]";
        assert_eq!(n.evaluer(&format!("!!document.querySelector('{sel}')")), json!(false), "le dépôt paraît avant d'être attaché");
        // Une marque dans la page : un rechargement l'effacerait.
        n.evaluer("window.__pas_rechargee = 1");
        n.evaluer(&format!("document.querySelector('#message').value = 'Ouvre le worktree {}'; document.querySelector('#send').click()", depot.display()));
        n.attendre("document.querySelector('#status')?.textContent === 'fini'", "le tour de l'atelier");
        n.attendre(&format!("!!document.querySelector('{sel} .espace')"), "le dépôt attaché sous « Dépôts »");
        let espace = n.evaluer(&format!("document.querySelector('{sel} .espace').textContent"));
        assert!(espace.as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le dépôt et sa branche : {espace}");
        assert_eq!(n.evaluer("window.__pas_rechargee ?? null"), json!(1), "la page s'est rechargée");

        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **La fin de l'index se dit dans le chat de l'atelier et dans la barre** (Lucie, 8
    /// novembre 2026 à 16 h 08 : « il devrait avoir notif quand indexation finie ? ») : après
    /// « Ouvre le worktree … », une ligne de la page dit « index de <dépôt · branche> terminé :
    /// N fichiers, M symboles, en T s » (pas un tour : le modèle ne la voit pas), et le dépôt
    /// passe à « rag indexé » sous « Dépôts », la page jamais rechargée.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn la_fin_de_l_index_se_dit_dans_le_chat_de_l_atelier_et_la_barre() {
        use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
        const TEMOIN: &str = "la_fin_de_l_index_se_dit_dans_le_chat_de_l_atelier_et_la_barre";
        let Some(binaire) = navigateur_ou_saut(TEMOIN) else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        let chemin = depot.display().to_string();
        let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let chemin = chemin.clone();
            Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                if turns[depuis..].iter().any(|t| t.role == "tool") {
                    MockLlm::new("C'est fait.").generate(turns, opts, sink)
                } else {
                    MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink)
                }
            })))
        });
        let (runs, chats) = (d.path().join("runs"), d.path().join("chats"));
        let (adresse, fil) = crate::daemon_host::tests::hote_garde_avec("j", move |h| h.with_racines_de_code(racines).with_runs_root(runs).with_chats_root(chats).with_chat_model(model));
        let racine = format!("http://{adresse}");
        let ide = |methode: &str, route: &str, corps: Value| -> Value {
            let agent = crate::daemon::agent_de_temoin();
            let mut r = if methode == "GET" {
                agent.get(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").call().unwrap()
            } else {
                agent.post(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").header("content-type", "application/json").send(corps.to_string()).unwrap()
            };
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        };
        assert_eq!(ide("POST", "/ide/describe", json!({ "manifest": atelier }))["ok"], true);
        let etat = ide("GET", "/ide/etat", Value::Null);
        let canon = atelier.canonicalize().unwrap();
        let id = etat["backends"]
            .as_array()
            .and_then(|a| a.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(canon.as_path())))
            .and_then(|b| b["id"].as_str())
            .unwrap_or_else(|| panic!("l'atelier dans l'état : {etat:#}"))
            .to_string();

        let mut n = Navigateur::lancer(&binaire);
        n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false }));
        n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        n.aller(
            &format!("{racine}/ide/code/{id}/chat"),
            "document.querySelector('#send') && !document.querySelector('#send').disabled && document.getElementById('lien')?.textContent === 'flux : ouvert'",
        );
        n.evaluer("(() => { const s = document.querySelector('#vue-barre'); const set = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set; set.call(s, 'repo'); s.dispatchEvent(new Event('change', { bubbles: true })); })()");
        n.attendre("!!document.querySelector('#arbre-depots')", "la vue par dépôt");
        let sel = "#arbre-depots .depot[data-depot=\"rag3db-essai\"]";
        assert_eq!(n.evaluer(&format!("!!document.querySelector('{sel}')")), json!(false), "le dépôt paraît avant d'être attaché");
        // Une marque dans la page : un rechargement l'effacerait.
        n.evaluer("window.__pas_rechargee = 1");
        n.evaluer(&format!("document.querySelector('#message').value = 'Ouvre le worktree {}'; document.querySelector('#send').click()", depot.display()));
        n.attendre("document.querySelector('#status')?.textContent === 'fini'", "le tour de l'atelier");
        n.attendre(&format!("!!document.querySelector('{sel} .espace')"), "le dépôt attaché sous « Dépôts »");
        let espace = n.evaluer(&format!("document.querySelector('{sel} .espace').textContent"));
        assert!(espace.as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le dépôt et sa branche : {espace}");
        // La fin du premier index : une ligne de la page dans le chat de l'atelier, et le
        // rag du dépôt indexé dans la barre, sans recharger.
        n.attendre("!!document.querySelector('.fin-d-index')", "la ligne de fin d'index dans le chat de l'atelier");
        let ligne = n.evaluer("document.querySelector('.fin-d-index').textContent");
        let ligne = ligne.as_str().unwrap_or_default().to_string();
        assert!(ligne.starts_with("index de rag3db-essai · essai terminé") && ligne.contains("fichiers") && ligne.contains("symboles") && ligne.contains(" s"), "{ligne}");
        assert_eq!(n.evaluer("document.querySelectorAll('.message.assistant').length"), json!(1), "la ligne n'est pas un tour de l'agent");
        n.attendre(&format!("document.querySelector('{sel} .espace')?.textContent.includes('rag indexé')"), "le rag du dépôt indexé dans la barre");
        assert_eq!(n.evaluer("window.__pas_rechargee ?? null"), json!(1), "la page s'est rechargée");

        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **La carte de l'avancement glisse sous l'appel** (Lucie, 8 novembre 2026 à 16 h 30 : « que
    /// ça glisse une UI dans le chat ») : attach_worktree porte un `ui` `index_progress` que le
    /// modèle ne voit pas ; la page rend la carte sous l'appel, titrée « dépôt · branche »,
    /// branchée sur le flux, jusqu'à « terminé » ; rechargée, la carte reparaît par le tour relu.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement() {
        use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
        const TEMOIN: &str = "la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement";
        let Some(binaire) = navigateur_ou_saut(TEMOIN) else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        let chemin = depot.display().to_string();
        let model: ChatModel = Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let chemin = chemin.clone();
            Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                if turns[depuis..].iter().any(|t| t.role == "tool") {
                    MockLlm::new("C'est fait.").generate(turns, opts, sink)
                } else {
                    MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink)
                }
            })))
        });
        let (runs, chats) = (d.path().join("runs"), d.path().join("chats"));
        let (adresse, fil) = crate::daemon_host::tests::hote_garde_avec("j", move |h| h.with_racines_de_code(racines).with_runs_root(runs).with_chats_root(chats).with_chat_model(model));
        let racine = format!("http://{adresse}");
        let ide = |methode: &str, route: &str, corps: Value| -> Value {
            let agent = crate::daemon::agent_de_temoin();
            let mut r = if methode == "GET" {
                agent.get(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").call().unwrap()
            } else {
                agent.post(format!("{racine}{route}")).header("Cookie", "rag3weaver_ide=j").header("content-type", "application/json").send(corps.to_string()).unwrap()
            };
            serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap()
        };
        assert_eq!(ide("POST", "/ide/describe", json!({ "manifest": atelier }))["ok"], true);
        let etat = ide("GET", "/ide/etat", Value::Null);
        let canon = atelier.canonicalize().unwrap();
        let id = etat["backends"]
            .as_array()
            .and_then(|a| a.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(canon.as_path())))
            .and_then(|b| b["id"].as_str())
            .unwrap_or_else(|| panic!("l'atelier dans l'état : {etat:#}"))
            .to_string();

        let mut n = Navigateur::lancer(&binaire);
        n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1920, "height": 1080, "deviceScaleFactor": 1, "mobile": false }));
        n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        n.aller(
            &format!("{racine}/ide/code/{id}/chat"),
            "document.querySelector('#send') && !document.querySelector('#send').disabled && document.getElementById('lien')?.textContent === 'flux : ouvert'",
        );
        n.evaluer("(() => { const s = document.querySelector('#vue-barre'); const set = Object.getOwnPropertyDescriptor(HTMLSelectElement.prototype, 'value').set; set.call(s, 'repo'); s.dispatchEvent(new Event('change', { bubbles: true })); })()");
        n.attendre("!!document.querySelector('#arbre-depots')", "la vue par dépôt");
        let sel = "#arbre-depots .depot[data-depot=\"rag3db-essai\"]";
        assert_eq!(n.evaluer(&format!("!!document.querySelector('{sel}')")), json!(false), "le dépôt paraît avant d'être attaché");
        // Une marque dans la page : un rechargement l'effacerait.
        n.evaluer("window.__pas_rechargee = 1");
        n.evaluer(&format!("document.querySelector('#message').value = 'Ouvre le worktree {}'; document.querySelector('#send').click()", depot.display()));
        n.attendre("document.querySelector('#status')?.textContent === 'fini'", "le tour de l'atelier");
        n.attendre(&format!("!!document.querySelector('{sel} .espace')"), "le dépôt attaché sous « Dépôts »");
        let espace = n.evaluer(&format!("document.querySelector('{sel} .espace').textContent"));
        assert!(espace.as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le dépôt et sa branche : {espace}");
        // La fin du premier index : une ligne de la page dans le chat de l'atelier, et le
        // rag du dépôt indexé dans la barre, sans recharger.
        n.attendre("!!document.querySelector('.fin-d-index')", "la ligne de fin d'index dans le chat de l'atelier");
        let ligne = n.evaluer("document.querySelector('.fin-d-index').textContent");
        let ligne = ligne.as_str().unwrap_or_default().to_string();
        assert!(ligne.starts_with("index de rag3db-essai · essai terminé") && ligne.contains("fichiers") && ligne.contains("symboles") && ligne.contains(" s"), "{ligne}");
        assert_eq!(n.evaluer("document.querySelectorAll('.message.assistant').length"), json!(1), "la ligne n'est pas un tour de l'agent");
        n.attendre(&format!("document.querySelector('{sel} .espace')?.textContent.includes('rag indexé')"), "le rag du dépôt indexé dans la barre");
        // La carte sous l'appel d'attach_worktree : son titre, sa fin.
        let carte = "details.outil[data-outil=\"attach_worktree\"] + .ui-du-tour .carte-avancement";
        n.attendre(&format!("!!document.querySelector('{carte}')"), "la carte sous l'appel d'attach_worktree");
        assert!(n.evaluer(&format!("document.querySelector('{carte}').textContent")).as_str().unwrap_or_default().contains("rag3db-essai · essai"), "le titre de la carte");
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('terminé')"), "la carte dit la fin de l'index");

        assert_eq!(n.evaluer("window.__pas_rechargee ?? null"), json!(1), "la page s'est rechargée");
        // Rechargée : la carte reparaît, relue dans le tour (turn.ui), et dit l'index prêt.
        n.aller(&format!("{racine}/ide/code/{id}/chat"), "document.getElementById('lien')?.textContent === 'flux : ouvert'");
        n.attendre(&format!("document.querySelector('{carte}')?.dataset.etat === 'fini' && document.querySelector('{carte}').textContent.includes('index prêt')"), "la carte relue après le rechargement");

        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **L'atelier ouvre une branche dans un worktree frère** (page 03, le pas d'après
    /// attach_worktree ; c7 : « aucun git caché : la commande git est dite dans la
    /// réponse »). Une branche neuve naît dans `<dépôt>-<branche>` à côté du dépôt, le
    /// worktree est attaché, la réponse dit la commande lancée ; rouvrir la même branche
    /// ne lance aucune commande ; un nom invalide est refusé.
    #[test]
    fn the_workshop_opens_a_branch_in_a_sibling_worktree() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("rien"))) });
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines.clone()).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let h = host.hosted(&atelier).unwrap();
        host.with_backend(&h, |_| ()).expect("l'atelier s'ouvre");
        let appel = |args: Value| -> Result<String, String> {
            host.with_backend(&h, |b| b.call("open_branch", args)).unwrap().map(|r| r["result"].as_str().unwrap_or_default().to_string())
        };

        let dit = appel(json!({ "path": depot, "branch": "lot/neuve" })).expect("la branche s'ouvre");
        let frere = d.path().join("rag3db-essai-lot-neuve");
        assert!(frere.is_dir(), "le worktree frère : {dit}");
        let tete = std::process::Command::new("git").args(["rev-parse", "--abbrev-ref", "HEAD"]).current_dir(&frere).output().unwrap();
        assert_eq!(String::from_utf8_lossy(&tete.stdout).trim(), "lot/neuve");
        assert!(dit.contains("Branche lot/neuve ouverte dans le worktree") && dit.contains("worktree add -b lot/neuve") && dit.contains("(commande : `git -C "), "la commande est dite : {dit}");
        assert!(dit.contains("Worktree attaché") && racines.manifest("code-rag3db-essai-lot-neuve").is_file(), "le worktree est attaché : {dit}");
        assert!(!dit.contains("backend"), "le vocabulaire de l'utilisatrice : {dit}");

        let encore = appel(json!({ "path": depot, "branch": "lot/neuve" })).expect("rouvrir");
        assert!(encore.contains("déjà ouverte") && encore.contains("aucune commande git"), "{encore}");
        let refus = appel(json!({ "path": depot, "branch": "a..b" })).expect_err("un nom invalide");
        assert!(refus.contains("pas un nom de branche valide"), "{refus}");
    }

    /// Les `RepoIndexed` captés sur le flux (l'événement de chaque trame).
    fn indexes_captes(flux: &Arc<Mutex<Vec<u8>>>) -> Vec<Value> {
        let texte = String::from_utf8_lossy(&flux.lock().unwrap()).into_owned();
        texte
            .lines()
            .filter_map(|l| l.strip_prefix("data: ").or_else(|| l.strip_prefix("data:")))
            .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
            .map(|v| v.get("evenement").cloned().unwrap_or(v))
            .filter(|e| e["kind"] == "RepoIndexed")
            .collect()
    }

    /// Un petit dépôt git d'un fichier, sur sa branche `essai`.
    fn petit_depot(d: &Path) -> std::path::PathBuf {
        let depot = d.join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n\npub fn deux() -> u32 { 2 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        depot
    }

    /// **La fin du premier index se dit sur le flux** (Lucie, 8 novembre 2026 à 16 h 08 :
    /// « il devrait avoir notif quand indexation finie ? »). Un worktree attaché par
    /// l'atelier : quand la dernière ligne du journal de son index arrive, `RepoIndexed`
    /// passe sur `repos`, fini, avec le dépôt, la branche, les fichiers et les symboles de
    /// l'index et sa durée. Un second appel (« déjà attaché ») ne relance rien.
    #[test]
    fn the_end_of_the_first_index_of_an_attached_worktree_is_published() {
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarits = d.path().join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let racines = crate::code_tree::Roots { config: d.path().join("config"), data: d.path().join("data") };
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&atelier).unwrap();
        let dit = host.with_backend(&h, |b| b.call("attach_worktree", json!({ "path": depot }))).unwrap().unwrap();
        assert!(dit["result"].as_str().unwrap_or_default().contains("sa fin se dira sur le flux de l'IDE"), "{dit}");

        let debut = std::time::Instant::now();
        let fin = loop {
            if let Some(e) = indexes_captes(&flux).into_iter().next() {
                break e;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(60), "aucun RepoIndexed en 60 s : {}", String::from_utf8_lossy(&flux.lock().unwrap()));
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        assert_eq!(fin["ok"], true, "{fin}");
        assert_eq!(fin["depot"], "rag3db-essai", "{fin}");
        assert_eq!(fin["branche"], "essai", "{fin}");
        assert!(fin["fichiers"].as_u64().is_some_and(|n| n >= 1), "les fichiers de l'index : {fin}");
        assert!(fin["symboles"].as_u64().is_some_and(|n| n >= 2), "les symboles de l'index : {fin}");
        assert!(fin["ms"].is_u64() && fin["erreur"].is_null(), "{fin}");

        // Déjà attaché : pas de second index, pas de second RepoIndexed.
        host.with_backend(&h, |b| b.call("attach_worktree", json!({ "path": depot }))).unwrap().unwrap();
        std::thread::sleep(std::time::Duration::from_millis(800));
        assert_eq!(indexes_captes(&flux).len(), 1, "un worktree déjà attaché ne relance pas d'index");
    }

    /// **Le suiveur tient le contrat du journal d'index** : un échec et un arrêt se disent
    /// `ok: false` avec leur ligne ; un index fini avec un reste dû des vecteurs est fini
    /// (`ok: true`, `reste`) ; un journal qui ne finit pas se dit au plafond ; l'hôte parti,
    /// rien n'est publié.
    #[test]
    fn the_index_follower_keeps_the_contract_of_the_index_journal() {
        use crate::dataflow::index_nodes::{DONE_LINE, FAILED_PREFIX, STOPPED_PREFIX};
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        std::fs::create_dir_all(d.path().join("base")).unwrap();
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &d.path().join("base")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(depot.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
        let host = Arc::new(hote(d.path(), model));
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&manifeste).unwrap();
        let quoi = |n: &str| json!({ "worktree": format!("/w/{n}"), "depot": "rag3db-essai", "branche": n });
        let bornes = |plafond_ms: u64| super::Bornes { plafond: std::time::Duration::from_millis(plafond_ms), naissance: std::time::Duration::from_millis(400) };
        let suivre = |n: &str, lignes: &[String], plafond_ms: u64| {
            let journal = d.path().join(format!("{n}.log"));
            std::fs::write(&journal, lignes.join("\n") + "\n").unwrap();
            super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), journal, quoi(n), bornes(plafond_ms));
        };
        let long = 60_000;
        suivre("echec", &["plein texte : 1/1 fichiers".into(), format!("{FAILED_PREFIX} : la racine a disparu")], long);
        suivre("arret", &[format!("{STOPPED_PREFIX} : l'hôte s'arrête")], long);
        suivre("reste", &[format!("{DONE_LINE} — 12 morceau(x) sans vecteur, l'embarqueur n'a pas répondu")], long);
        suivre("plafond", &["plein texte : 0/1 fichiers".into()], 300);
        // Un journal qui ne paraît jamais : l'échec se dit après la naissance, pas au plafond.
        super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), d.path().join("absent.log"), quoi("absent"), bornes(long));
        // Un gros journal (plus que la queue gardée) : le plein texte prêt au milieu, la fin
        // tout au bout — lus par l'ajout, sans relire le début.
        let mut gros: Vec<String> = (0..2000).map(|i| format!("vecteurs {i} sur 2000 (granite-278m)")).collect();
        gros.insert(10, "plein texte prêt · relations 4/4".into());
        gros.push(DONE_LINE.into());
        suivre("gros", &gros, long);

        let debut = std::time::Instant::now();
        let vus = loop {
            let vus = indexes_captes(&flux);
            if vus.len() >= 6 {
                break vus;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(20), "six RepoIndexed attendus : {vus:#?}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        let de = |n: &str| vus.iter().find(|e| e["branche"] == n).cloned().unwrap_or_else(|| panic!("{n} : {vus:#?}"));
        let e = de("echec");
        assert_eq!((e["ok"].clone(), e["erreur"].as_str().map(|s| s.starts_with(FAILED_PREFIX))), (json!(false), Some(true)), "{e}");
        let e = de("arret");
        assert_eq!((e["ok"].clone(), e["erreur"].as_str().map(|s| s.starts_with(STOPPED_PREFIX))), (json!(false), Some(true)), "{e}");
        let e = de("reste");
        assert_eq!(e["ok"], true, "un reste dû des vecteurs n'est pas un échec : {e}");
        assert!(e["reste"].as_str().is_some_and(|r| r.contains("12 morceau(x)")) && e["erreur"].is_null(), "{e}");
        let e = de("plafond");
        assert!(e["ok"] == false && e["erreur"].as_str().is_some_and(|s| s.contains("n'a pas fini")), "{e}");
        let e = de("absent");
        assert!(e["ok"] == false && e["erreur"].as_str().is_some_and(|s| s.contains("n'existe pas")), "{e}");
        let e = de("gros");
        assert!(e["ok"] == true && e["texte_ms"].is_u64(), "le plein texte prêt lu au milieu d'un gros journal : {e}");

        // L'hôte parti, le suiveur sort sans rien publier.
        let journal = d.path().join("parti.log");
        std::fs::write(&journal, "plein texte : 0/1 fichiers\n").unwrap();
        let faible = Arc::downgrade(&host);
        super::suivre_le_premier_index(faible.clone(), h.clone(), journal.clone(), quoi("parti"), bornes(long));
        let flux2 = flux.clone();
        drop(host);
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(faible.upgrade().is_none(), "l'hôte est parti");
        std::fs::write(&journal, format!("{DONE_LINE}\n")).unwrap();
        std::thread::sleep(std::time::Duration::from_millis(600));
        assert!(!indexes_captes(&flux2).iter().any(|e| e["branche"] == "parti"), "un hôte parti ne publie rien");
    }

    /// **Le suiveur d'un premier index finit avec son hôte** (ticket « un fil index-suivi survit à la
    /// fin du processus de test », core 2513521 : un SIGSEGV à la sortie d'un binaire de tests, dans le
    /// fil `index-suivi`, après 89 tests verts). Le fil tenait un `Arc<Hosted>` (le backend et sa base)
    /// jusqu'à ses bornes, l'hôte parti ; détaché, personne ne le joignait. L'hôte rendu, le fil est
    /// joint et le backend lâché, avant même que `drop` ne rende la main.
    #[test]
    fn the_index_follower_ends_with_its_host() {
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        std::fs::create_dir_all(d.path().join("base")).unwrap();
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &d.path().join("base")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(depot.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
        let host = Arc::new(hote(d.path(), model));
        let h = host.hosted(&manifeste).unwrap();
        // Un journal qui avance sans jamais finir, et des bornes longues : seul l'hôte parti l'arrête.
        let journal = d.path().join("sans-fin.log");
        std::fs::write(&journal, "plein texte : 0/1 fichiers\n").unwrap();
        let bornes = super::Bornes { plafond: std::time::Duration::from_secs(60), naissance: std::time::Duration::from_secs(60) };
        super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), journal, json!({ "worktree": "/w/sans-fin", "depot": "rag3db-essai", "branche": "sans-fin" }), bornes);
        std::thread::sleep(std::time::Duration::from_millis(300));
        let backend = Arc::downgrade(&h);
        drop(h);
        let t0 = std::time::Instant::now();
        drop(host);
        let rendu = t0.elapsed();
        assert!(backend.upgrade().is_none(), "l'hôte rendu, le fil index-suivi tient encore le backend (et sa base)");
        assert!(rendu < std::time::Duration::from_secs(5), "rendre l'hôte a attendu le fil {rendu:?}");
    }

    /// **L'avancement se lit dans les lignes du journal**, aux formes que `index_nodes` et
    /// `catalog::progress` écrivent.
    #[test]
    fn the_progress_of_an_index_reads_from_its_journal_lines() {
        use super::{avancement_de_la_ligne, Avancement};
        assert_eq!(avancement_de_la_ligne("plein texte : 12 fichiers sur 40 (88 scopes) · 3 liens en file"), Some(Avancement { phase: "plein texte", fait: 12, total: 40 }));
        assert_eq!(
            avancement_de_la_ligne("plein texte prêt · vecteurs 8200 sur 20100 (40 %, granite-278m) · reste environ 3 min"),
            Some(Avancement { phase: "vecteurs", fait: 8200, total: 20100 })
        );
        assert_eq!(avancement_de_la_ligne("plein texte prêt · vecteurs prêts (20100 morceaux, granite-278m)"), Some(Avancement { phase: "vecteurs", fait: 20100, total: 20100 }));
        assert_eq!(avancement_de_la_ligne("sans vecteurs (repris) · vecteurs 3 sur 9 (33 %, granite-278m)"), Some(Avancement { phase: "vecteurs", fait: 3, total: 9 }));
        assert_eq!(avancement_de_la_ligne("indexation lancée : 40 fichiers, granite-278m"), None);
        assert_eq!(avancement_de_la_ligne("plein texte prêt : 40 fichiers, 88 scopes, 12 relations posées"), None);
    }

    /// **L'avancement d'un index passe sur le flux, sans polling** (Lucie, 8 novembre 2026 à
    /// 16 h 30 et 16 h 31) : le suiveur publie `IndexProgress` à mesure que le journal
    /// avance — un changement de phase tout de suite, sinon au plus un par seconde —, avec
    /// le pourcentage et le débit, puis `RepoIndexed` à la fin.
    #[test]
    fn the_progress_of_an_index_is_published_on_the_flux_as_its_journal_grows() {
        use crate::dataflow::index_nodes::DONE_LINE;
        use std::io::Write;
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        std::fs::create_dir_all(d.path().join("code-roots/config/code-essai/templates/backends/code")).unwrap();
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &d.path().join("code-roots/config/code-essai/templates/backends/code")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(depot.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
        let host = Arc::new(hote(d.path(), model));
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&manifeste).unwrap();
        let journal = d.path().join("index.log");
        std::fs::write(&journal, "indexation lancée : 4 fichiers, granite-278m\n").unwrap();
        let bornes = super::Bornes { plafond: std::time::Duration::from_secs(60), naissance: std::time::Duration::from_secs(5) };
        super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), journal.clone(), json!({ "worktree": "/w", "depot": "rag3db-essai", "branche": "essai" }), bornes);
        let ecrire = |l: &str| {
            let mut f = std::fs::OpenOptions::new().append(true).open(&journal).unwrap();
            writeln!(f, "{l}").unwrap();
        };
        let pause = |ms: u64| std::thread::sleep(std::time::Duration::from_millis(ms));
        // Le plein texte : dix lignes en 300 ms — la cadence n'en publie pas dix.
        for i in 1..=10 {
            ecrire(&format!("plein texte : {i} fichiers sur 10 (0 scopes)"));
            pause(30);
        }
        pause(1300);
        // Les vecteurs : un changement de phase, publié tout de suite, puis l'avance.
        ecrire("plein texte prêt · vecteurs 100 sur 1000 (10 %, granite-278m)");
        pause(1200);
        ecrire("plein texte prêt · vecteurs 600 sur 1000 (60 %, granite-278m) · reste environ 30 s");
        pause(1200);
        let tools = super::HoteDesWorktrees { hote: Arc::downgrade(&host), backend: h.id.clone() };
        let report = || super::WorktreeHost::progress(&tools, Some(depot.to_str().unwrap())).unwrap().text;
        let current = report();
        assert!(current.contains("600/1000") && current.contains("60 %") && current.contains("vecteurs"), "{current}");
        ecrire(DONE_LINE);
        let evenements = || -> Vec<Value> {
            let texte = String::from_utf8_lossy(&flux.lock().unwrap()).into_owned();
            texte.lines().filter_map(|l| l.strip_prefix("data: ").or_else(|| l.strip_prefix("data:"))).filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok()).map(|v| v.get("evenement").cloned().unwrap_or(v)).collect()
        };
        let debut = std::time::Instant::now();
        while !evenements().iter().any(|e| e["kind"] == "RepoIndexed") {
            assert!(debut.elapsed() < std::time::Duration::from_secs(10), "pas de RepoIndexed : {:#?}", evenements());
            pause(100);
        }
        assert!(!report().contains("600/1000"), "ancienne passe encore visible");
        let tout = evenements();
        let progres: Vec<&Value> = tout.iter().filter(|e| e["kind"] == "IndexProgress").collect();
        let texte: Vec<&&Value> = progres.iter().filter(|e| e["phase"] == "plein texte").collect();
        let vecteurs: Vec<&&Value> = progres.iter().filter(|e| e["phase"] == "vecteurs").collect();
        assert!(!texte.is_empty() && texte.len() <= 3, "la cadence borne le plein texte (dix lignes en 300 ms) : {texte:#?}");
        assert_eq!(texte.last().unwrap()["fait"], 10, "le dernier état du plein texte est publié : {texte:#?}");
        assert_eq!(vecteurs.len(), 2, "le changement de phase, puis l'avance : {vecteurs:#?}");
        assert_eq!((vecteurs[0]["fait"].clone(), vecteurs[0]["total"].clone(), vecteurs[0]["pourcent"].clone()), (json!(100), json!(1000), json!(10)));
        assert_eq!(vecteurs[1]["pourcent"], 60);
        assert!(vecteurs[1]["debit"].as_f64().is_some_and(|d| d > 100.0 && d < 1000.0), "500 morceaux en ~1,2 s : {}", vecteurs[1]);
        assert!(vecteurs[0]["debit"].is_null(), "pas de débit sur un changement de phase : {}", vecteurs[0]);
        assert_eq!((vecteurs[1]["depot"].clone(), vecteurs[1]["unite"].clone()), (json!("rag3db-essai"), json!("morceaux")));
        let i_fin = tout.iter().position(|e| e["kind"] == "RepoIndexed").unwrap();
        assert!(tout.iter().rposition(|e| e["kind"] == "IndexProgress").unwrap() < i_fin, "RepoIndexed vient après les avancements");
    }

    /// **L'avancement de l'index se lit dans la barre, par le flux** (Lucie, 8 novembre 2026
    /// à 16 h 30 et 16 h 31) : la ligne du dépôt dit la phase, le pourcentage et le débit à
    /// mesure que le journal avance, « figé depuis » quand rien ne bouge, et s'efface à la
    /// fin — la page jamais rechargée, aucune relecture de l'hôte.
    #[test]
    #[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe à part, --features navigateur (scripts/temoins_navigateur.sh)")]
    fn l_avancement_de_l_index_se_lit_dans_la_barre_par_le_flux() {
        use crate::daemon_host::navigateur::{navigateur_ou_saut, Navigateur};
        use crate::dataflow::index_nodes::DONE_LINE;
        use std::io::Write;
        const TEMOIN: &str = "l_avancement_de_l_index_se_lit_dans_la_barre_par_le_flux";
        let Some(binaire) = navigateur_ou_saut(TEMOIN) else {
            return;
        };
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        std::fs::create_dir_all(d.path().join("base")).unwrap();
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &d.path().join("base")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(depot.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("ok"))) });
        let host = Arc::new(crate::daemon_host::tests::hote_isole().with_chats_root(d.path().join("chats")).with_racine_des_taches(d.path().join("taches")).with_chat_model(model));
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let racine = format!("http://{}", ecoute.local_addr().unwrap());
        let serveur = tiny_http::Server::from_listener(ecoute, None).unwrap();
        let servi = host.clone();
        let fil = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(serveur, 2).serve(servi, Some("j".to_string())));
        let mut r = crate::daemon::agent_de_temoin()
            .post(format!("{racine}/ide/describe"))
            .header("Cookie", "rag3weaver_ide=j")
            .header("content-type", "application/json")
            .send(json!({ "manifest": manifeste }).to_string())
            .unwrap();
        let v: Value = serde_json::from_str(&r.body_mut().read_to_string().unwrap()).unwrap();
        assert_eq!(v["ok"], true, "{v}");
        let h = host.hosted(&manifeste.canonicalize().unwrap()).unwrap();

        let mut n = Navigateur::lancer(&binaire);
        n.aller(&format!("{racine}/ide/entrer?jeton=j"), "location.pathname.startsWith('/ide/')");
        n.aller(&format!("{racine}/ide/code/{}/chat", h.id), "!!document.querySelector('#barre') && document.getElementById('lien')?.textContent === 'flux : ouvert'");
        n.evaluer("window.__ideFigeMs = 1500");
        let journal = d.path().join("index.log");
        std::fs::write(&journal, "indexation lancée : 1 fichiers, granite-278m\n").unwrap();
        let bornes = super::Bornes { plafond: std::time::Duration::from_secs(60), naissance: std::time::Duration::from_secs(5) };
        super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), journal.clone(), json!({ "worktree": depot, "depot": "rag3db-essai", "branche": "essai" }), bornes);
        let ecrire = |l: &str| {
            let mut f = std::fs::OpenOptions::new().append(true).open(&journal).unwrap();
            writeln!(f, "{l}").unwrap();
        };
        ecrire("plein texte prêt · vecteurs 100 sur 1000 (10 %, granite-278m)");
        n.attendre("document.querySelector('.avancement')?.dataset.pourcent === '10'", "l'avancement à 10 % dans la barre");
        std::thread::sleep(std::time::Duration::from_millis(1100));
        ecrire("plein texte prêt · vecteurs 600 sur 1000 (60 %, granite-278m) · reste environ 30 s");
        n.attendre("document.querySelector('.avancement')?.dataset.pourcent === '60' && document.querySelector('.avancement').textContent.includes('morceaux/s')", "60 % et le débit");
        let texte = n.evaluer("document.querySelector('.avancement').textContent");
        assert!(texte.as_str().is_some_and(|t| t.contains("vecteurs 60 % (600/1000 morceaux)")), "{texte}");
        n.attendre("document.querySelector('.avancement')?.textContent.includes('figé depuis')", "« figé depuis » quand rien ne bouge");
        ecrire(DONE_LINE);
        n.attendre("!document.querySelector('.avancement')", "l'avancement s'efface à la fin de l'index");

        assert!(n.erreurs.is_empty(), "erreurs à la console : {:#?}", n.erreurs);
        drop(n);
        let (statut, _) = crate::daemon_host::tests::demander("POST", &format!("{racine}/arret"), Some("j"));
        assert_eq!(statut, 200);
        fil.join().unwrap();
    }

    /// **La phrase de l'index ne compte que les entités, et les vecteurs déclarés** (c7, 8
    /// novembre 2026, 16 h 12 : sur le poste de Lucie, un index prêt était dit « plein
    /// texte : 4/7, vecteurs : 3/7 », et le modèle en a fait « indexation en cours »). L'état
    /// exact de `/etat` : quatre entités prêtes, Symbol sans vecteurs déclarés, trois clés
    /// d'état qui ne sont pas des entités.
    #[test]
    fn the_index_phrase_counts_entities_and_declared_vectors_only() {
        let pret = |vecteurs: &str| json!({ "text": "ready", "vectors": vecteurs, "relations": "ready", "vectors_percent": if vecteurs == "ready" { 100 } else { 0 }, "updated_ms": 1 });
        let manifeste = Path::new("/x/backend.json");
        let etat = |index: Value| json!({ "backends": [{ "manifest": "/x/backend.json", "open": true, "index": index }] });
        let index = json!({
            "File": pret("ready"), "Library": pret("ready"), "Scope": pret("ready"), "Symbol": pret("not_declared"),
            "fts_counts": { "File": 10 }, "reads": { "n": 3 }, "watches": {},
        });
        assert_eq!(super::etat_de_l_index(&etat(index), manifeste), "plein texte prêt (4/4), vecteurs prêts (3/3 déclarés)");
        // En cours seulement quand un pourcentage le dit.
        let mut scope = pret("running");
        scope["vectors_percent"] = json!(42);
        let index = json!({ "File": pret("ready"), "Scope": scope.clone(), "Symbol": pret("not_declared"), "indexings": 1 });
        assert_eq!(super::etat_de_l_index(&etat(index), manifeste), "plein texte prêt (3/3), vecteurs 1/2 déclarés, en cours, 42 %");
        // La même note sans indexation vivante (wt-react5, 16 h 30) : pas « en cours ».
        let index = json!({ "File": pret("ready"), "Scope": scope, "Symbol": pret("not_declared") });
        assert_eq!(super::etat_de_l_index(&etat(index), manifeste), "plein texte prêt (3/3), vecteurs 1/2 déclarés, 42 % faits, rien ne tourne");
        // Une écriture qui tient le verrou : ni zéro ni « pas indexé ».
        let dit = super::etat_de_l_index(&etat(json!({ "busy": true, "watches": {} })), manifeste);
        assert!(dit.starts_with("indexation en cours"), "{dit}");
        // Le premier index d'un worktree : les entités encore jamais écrites, une
        // indexation qui tourne (c7, 16 h 30 : « plein texte 0/4, vecteurs 0/4 »).
        let jamais = json!({ "text": "never", "vectors": "never", "vectors_percent": 0, "updated_ms": 1 });
        let index = json!({ "File": jamais, "Scope": jamais, "indexings": 1 });
        assert_eq!(super::etat_de_l_index(&etat(index), manifeste), "plein texte 0/2, vecteurs 0/2 déclarés ; indexation en cours");
        assert_eq!(super::etat_de_l_index(&etat(json!({ "indexings": 1, "watches": {} })), manifeste), "indexation en cours, rien de cherchable encore");
    }

    /// L'atelier posé comme le pose `rag3weaver-backend atelier` : le gabarit livré
    /// copié sous `<config>/atelier/templates`, la racine de ses commandes donnée.
    fn atelier_pose(d: &Path, racine: &Path) -> (PathBuf, crate::code_tree::Roots) {
        let racines = crate::code_tree::Roots { config: d.join("config"), data: d.join("data") };
        let gabarits = racines.config.join("atelier/templates");
        std::fs::create_dir_all(gabarits.parent().unwrap()).unwrap();
        crate::code_tree::copy(&std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarits, false).unwrap();
        let atelier = gabarits.join("backends/atelier/backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&atelier).unwrap()).unwrap();
        m["workspace"]["root"] = json!(racine.display().to_string());
        std::fs::write(&atelier, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        (atelier, racines)
    }

    /// **Un atelier posé à neuf ne liste aucun worktree** (c7, 8 novembre 2026 : chez
    /// Lucie, list_worktrees rendait `…/atelier/templates/backends/code/workspace — dépôt
    /// hors git`, le gabarit de code copié avec l'atelier pris pour un arbre inscrit).
    #[test]
    fn a_fresh_workshop_lists_no_worktree() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        assert!(racines.registered_manifests().is_empty(), "{:?}", racines.registered_manifests());
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("rien"))) });
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let h = host.hosted(&atelier).unwrap();
        let liste = host.with_backend(&h, |b| b.call("list_worktrees", json!({}))).unwrap().unwrap();
        assert_eq!(liste["result"].as_str(), Some("Aucun worktree attaché : attach_worktree en attache un."), "{liste}");
    }

    /// **Le chat de l'atelier lance une commande hors de toute tâche, par sa porte
    /// déclarée** (Lucie, 8 novembre 2026, 16 h 02 : « qu'il ait commande shell »). Le
    /// gabarit livré déclare `commands: "approval"` et `commands_outside_tasks` : `ls` (la
    /// liste sûre) passe et rend la sortie ; le message système dit l'ordre des outils et
    /// qu'on ne renvoie jamais au terminal. Un dépôt de code, sans la clé, garde ses
    /// commandes dans ses tâches (`chat::tests`).
    #[test]
    fn the_workshop_chat_runs_a_command_outside_a_task() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        std::fs::write(racine.join("temoin-de-la-porte.txt"), "là\n").unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        let (vus, systeme) = (Arc::new(Mutex::new(Vec::<String>::new())), Arc::new(Mutex::new(String::new())));
        let model: ChatModel = {
            let (vus, systeme) = (vus.clone(), systeme.clone());
            Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
                let (vus, systeme) = (vus.clone(), systeme.clone());
                Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                    if let Some(t) = turns.first().filter(|t| t.role == "system") {
                        *systeme.lock().unwrap() = t.content.clone();
                    }
                    let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                    match turns[depuis..].iter().filter(|t| t.role == "tool").last() {
                        None => MockLlm::new("").with_tool_calls(vec![("run_command".to_string(), json!({ "command": "ls" }).to_string())]).generate(turns, opts, sink),
                        Some(r) => {
                            vus.lock().unwrap().push(r.content.clone());
                            MockLlm::new("Voilà.").generate(turns, opts, sink)
                        }
                    }
                })))
            })
        };
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let h = host.hosted(&atelier).unwrap();
        host.chat_turn(&h.id, "Liste ce qu'il y a ici").expect("le tour");
        let vu = vus.lock().unwrap().first().cloned().unwrap_or_default();
        assert!(!vu.contains("le chat n'en lance pas"), "la porte de l'atelier est fermée hors tâche : {vu}");
        assert!(vu.contains("temoin-de-la-porte.txt"), "la sortie de ls : {vu}");
        let systeme = systeme.lock().unwrap().clone();
        assert!(systeme.contains("run_command") && systeme.contains("list_worktrees") && systeme.contains("faites-le dans votre terminal"), "la consigne de l'atelier : {systeme}");
    }

    /// **L'atelier posé par un binaire d'avant a les outils du binaire qui l'ouvre** (Lucie,
    /// 8 novembre 2026, 16 h 12 : « faut que ce soit dynamique »). Posé sans open_branch,
    /// resté tel quel : l'hôte qui l'ouvre le remet au gabarit livré avant de le lire, le
    /// backend déclare open_branch, et `TemplateRefreshed` passe sur le flux.
    #[test]
    fn a_workshop_posed_before_gets_the_tools_of_the_binary_that_opens_it() {
        let d = tempfile::tempdir().unwrap();
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        let mut m: Value = serde_json::from_slice(&std::fs::read(&atelier).unwrap()).unwrap();
        m["tools"].as_object_mut().unwrap().remove("open_branch");
        std::fs::write(&atelier, serde_json::to_string_pretty(&m).unwrap()).unwrap();
        crate::builtin_templates::record(&atelier, "backends/atelier/backend.json").unwrap();
        let livre = crate::builtin_templates::livre_of(&atelier);
        let mut l: Value = serde_json::from_str(&std::fs::read_to_string(&livre).unwrap()).unwrap();
        l["content"]["tools"].as_object_mut().unwrap().remove("open_branch");
        std::fs::write(&livre, l.to_string()).unwrap();

        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("rien"))) });
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&atelier).unwrap();
        let outils: Vec<String> = host.with_backend(&h, |b| b.prepared().manifest.tools.keys().cloned().collect()).unwrap();
        assert!(outils.iter().any(|o| o == "open_branch"), "{outils:?}");
        let m: Value = serde_json::from_slice(&std::fs::read(&atelier).unwrap()).unwrap();
        assert_eq!(m["workspace"]["root"], json!(racine.display().to_string()), "le réglage de la pose reste");
        let capte = String::from_utf8_lossy(&flux.lock().unwrap()).into_owned();
        assert!(capte.contains("TemplateRefreshed") && capte.contains("open_branch"), "{capte}");
    }


    /// **Un worktree attaché dont le premier index a été coupé le reprend** (c7, 8
    /// novembre 2026, 16 h 09 : attaché à 16 h 04, l'hôte reposé à 16 h 08, list_worktrees
    /// disait « pas ouvert » et rien ne reprenait). L'attache pose le témoin du journal ;
    /// l'index coupé (dernière ligne « indexation arrêtée »), le worktree fermé :
    /// list_worktrees le rouvre et relance l'index, qui finit ; au démarrage de l'hôte, la
    /// reprise fait de même ; attach_worktree sur le worktree fermé le rouvre et relance.
    #[test]
    fn a_worktree_whose_first_index_was_cut_resumes_it() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        std::fs::write(depot.join("src/lib.rs"), "pub fn un() -> u32 { 1 }\n").unwrap();
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new("rien"))) });
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines.clone()).with_runs_root(d.path().join("runs")));
        host.se_connaitre();
        let h = host.hosted(&atelier).unwrap();
        let outil = |nom: &str, args: Value| -> String {
            host.with_backend(&h, |b| b.call(nom, args)).unwrap().map(|r| r["result"].as_str().unwrap_or_default().to_string()).unwrap_or_else(|e| e)
        };
        outil("attach_worktree", json!({ "path": depot }));
        let manifeste = racines.manifest("code-rag3db-essai").canonicalize().unwrap();
        let marque = super::marque_du_premier_index(&manifeste);
        assert!(!marque.starts_with(manifeste.parent().unwrap().parent().unwrap().parent().unwrap()), "le témoin vit hors de l'arbre des déclarations : {}", marque.display());
        let journal_de = || std::fs::read_to_string(&marque).map(|j| j.trim().to_string()).unwrap_or_default();
        assert!(marque.is_file(), "l'attache pose le témoin du journal de son index");
        let fini = |journal: &str| std::fs::read_to_string(journal).ok().and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.starts_with(crate::dataflow::index_nodes::DONE_LINE))).unwrap_or(false);
        let attendre = |journal: &str| {
            let debut = std::time::Instant::now();
            while !fini(journal) {
                assert!(debut.elapsed() < std::time::Duration::from_secs(60), "l'index n'a pas fini en 60 s : {journal}");
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        };
        attendre(&journal_de());
        // L'index coupé, le worktree fermé : ce qu'un hôte reposé laisse.
        let coupe = d.path().join("coupe.out");
        let couper = || {
            std::fs::write(&coupe, format!("indexation lancée\n{} : l'hôte s'arrête\n", crate::dataflow::index_nodes::STOPPED_PREFIX)).unwrap();
            std::fs::write(&marque, coupe.display().to_string()).unwrap();
            let s = host.open_session("le témoin", None, Vec::new(), None);
            assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);
        };

        // 1. list_worktrees le rouvre et relance l'index.
        couper();
        let liste = outil("list_worktrees", json!({}));
        assert!(liste.contains("worktree(s) attaché(s)") && !liste.contains("pas ouvert"), "{liste}");
        // Le journal neuf : l'ouverture le pose en relançant l'index.
        let debut = std::time::Instant::now();
        let neuf = loop {
            let j = journal_de();
            if !j.is_empty() && j != coupe.display().to_string() {
                break j;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(60), "pas de journal neuf en 60 s : {j} ; list_worktrees : {liste}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        attendre(&neuf);

        // 2. Au démarrage de l'hôte, la reprise.
        couper();
        let repris = host.reprendre_les_premiers_index();
        assert_eq!(repris.len(), 1, "{repris:?}");
        attendre(&journal_de());

        // 3. attach_worktree sur le worktree fermé le rouvre et relance.
        couper();
        let dit = outil("attach_worktree", json!({ "path": depot }));
        assert!(dit.contains("il est rouvert") && dit.contains("son index est lancé en fond"), "{dit}");
        // L'index relancé à l'ouverture, l'outil l'attend : il n'est plus un rattrapage qui
        // cède à une fermeture.
        let hote_du_depot = host.hosted_existing(&manifeste).expect("le dépôt est hébergé");
        assert!(!hote_du_depot.rattrapage.load(std::sync::atomic::Ordering::SeqCst), "l'index qu'attend attach_worktree reste marqué rattrapage");
        attendre(&journal_de());
        // Un index fini : plus rien à reprendre, le témoin s'ôte.
        assert!(host.reprendre_les_premiers_index().is_empty());
        assert!(!marque.exists(), "le témoin d'un index fini s'ôte");
    }


    /// Un faux service d'embarquement qui sert granite-278m (768) : des vecteurs
    /// unitaires, pour que la dette se solde sans modèle.
    struct Granite;
    impl crate::embedder::Embedder for Granite {
        fn name(&self) -> &str {
            "granite-278m"
        }
        fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
            // Lent exprès : un rattrapage dure assez pour qu'une fermeture le croise.
            std::thread::sleep(std::time::Duration::from_millis(2 * texts.len() as u64));
            Ok(texts.iter().map(|_| { let mut v = vec![0.0_f32; 768]; v[0] = 1.0; v }).collect())
        }
        fn dim(&self) -> usize {
            768
        }
    }

    pub(super) fn service_granite() -> String {
        servir(Arc::new(Granite))
    }

    fn servir(modele: Arc<dyn crate::embedder::Embedder>) -> String {
        let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let adresse = ecoute.local_addr().unwrap().to_string();
        std::thread::spawn(move || {
            let _ = crate::daemon::EmbedDaemon::new(modele).servir_lie(ecoute);
        });
        let debut = std::time::Instant::now();
        while crate::daemon::DaemonEmbedder::joindre(&adresse).is_err() {
            assert!(debut.elapsed() < std::time::Duration::from_secs(10), "le service factice ne répond pas");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        adresse
    }

    /// **Des vecteurs dus se soldent à la réouverture quand le manifeste le déclare**
    /// (c7, 8 novembre 2026 : wt-react5, rouvert après la coupure de 16 h 08, restait à 15 %
    /// de vecteurs ; la forme (b), `embeddings.catch_up_on_open`). Un index sans service
    /// d'embarquement laisse tous ses vecteurs dus ; fermé, puis rouvert avec le service
    /// et sans le réglage : rien ne part. Rouvert avec le réglage : l'index repart et la
    /// dette dense tombe à zéro.
    #[test]
    fn owed_vectors_are_caught_up_on_open_when_the_manifest_declares_it() {
        let d = tempfile::tempdir().unwrap();
        let (manifeste, arbre) = crate::daemon_host::symboles_cites::tests::petit_depot(d.path());
        let manifeste = PathBuf::from(manifeste);
        // Assez de morceaux pour que, coupé après au plus une passe de 512 à l'étape 1, il
        // en reste plusieurs à l'étape 3 (la CI, plus lente, coupait après la première).
        for i in 0..1500 {
            std::fs::write(arbre.join(format!("src/f{i}.rs")), format!("pub fn fonction_{i}() -> u32 {{\n    {i}\n}}\n")).unwrap();
        }
        let ecrire = |f: &dyn Fn(&mut Value)| {
            let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
            f(&mut m);
            std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        };
        // 1. Un index coupé entre deux passes de vecteurs, comme par l'arrêt de l'hôte : le
        // plein texte, et des vecteurs dus (wt-react5, 8 novembre 2026). Le service lent est
        // déclaré au manifeste : l'environnement de la passe n'y change rien (archi), et
        // aucun morceau n'est refusé.
        let adresse = service_granite();
        ecrire(&|m| {
            m["embeddings"]["catch_up_on_open"] = json!(false);
            m["embeddings"]["address"] = json!(adresse);
        });
        let host = Arc::new(crate::daemon_host::tests::hote_isole());
        let h = host.hosted(&manifeste).unwrap();
        let attendre_l_index = || {
            let debut = std::time::Instant::now();
            while host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
                assert!(debut.elapsed() < std::time::Duration::from_secs(120), "l'index n'a pas fini en 120 s");
                std::thread::sleep(std::time::Duration::from_millis(200));
            }
        };
        let recu = host.with_backend(&h, |b| b.call("index", json!({ "confirm": true }))).unwrap().unwrap();
        let journal = recu["result"].as_str().unwrap_or_default().lines().find_map(|l| l.strip_prefix("journal : ")).unwrap().trim().to_string();
        let debut = std::time::Instant::now();
        while !std::fs::read_to_string(&journal).is_ok_and(|t| t.contains("plein texte prêt")) {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "le plein texte n'est pas prêt en 120 s : {journal}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        // L'arrêt de l'hôte : au paquet suivant, la dette laissée.
        let catalogue = host.with_backend(&h, |b| b.catalog.clone()).unwrap();
        crate::dataflow::index_nodes::stop_indexings_of(&catalogue);
        drop(catalogue);
        attendre_l_index();
        let dus = || host.with_backend(&h, |b| b.catalog.lock().unwrap().index_progress().unwrap().dense_missing()).unwrap();
        assert!(dus() > 0, "l'index coupé laisse des vecteurs dus");
        let fermer = || {
            let s = host.open_session("le témoin", None, Vec::new(), None);
            assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);
        };
        fermer();

        // 2. Rouvert, sans le réglage : rien ne part.
        assert_eq!(host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap(), 0, "sans le réglage, aucun index ne part à l'ouverture");
        let avant = dus();
        assert!(avant > 0);
        fermer();

        // 3. Rouvert avec le réglage : l'index repart de lui-même. Il ne tient pas la
        // porte : une fermeture l'arrête au paquet suivant, et la dette reste.
        ecrire(&|m| m["embeddings"]["catch_up_on_open"] = json!(true));
        host.with_backend(&h, |_| ()).unwrap();
        assert!(host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0, "avec le réglage, l'index repart à l'ouverture");
        // Son journal, par le témoin du premier index que l'ouverture a posé.
        let journal_du_rattrapage = std::fs::read_to_string(super::marque_du_premier_index(&manifeste)).expect("le rattrapage a posé son témoin");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let debut = std::time::Instant::now();
        fermer();
        assert!(debut.elapsed() < std::time::Duration::from_secs(30), "la fermeture a attendu {:?}", debut.elapsed());
        // La coupure se lit à la dernière ligne du journal, sans rouvrir le dépôt : une
        // réouverture verrait le témoin du premier index et relancerait l'index, qui
        // solderait la dette sous la mesure (la CI de master, 9 novembre 2026).
        let derniere = std::fs::read_to_string(journal_du_rattrapage.trim()).unwrap_or_default().lines().rev().find(|l| !l.trim().is_empty()).unwrap_or_default().to_string();
        assert!(derniere.starts_with(crate::dataflow::index_nodes::STOPPED_PREFIX), "la fermeture a coupé le rattrapage, et la dette reste : {derniere}");

        // 4. Rouvert avec le réglage, laissé faire : la dette se solde.
        ecrire(&|m| m["embeddings"]["catch_up_on_open"] = json!(true));
        let debut = std::time::Instant::now();
        host.with_backend(&h, |_| ()).unwrap();
        while dus() > 0 {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "la dette n'est pas soldée en 120 s : {} dus", dus());
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        attendre_l_index();
    }


    /// **A first call does not wait for a debt of vectors** (ticket « un appel d'outil attend derrière un index sans le
    /// dire », its last point, 19 November 2026): on 11 October, a backend reopened with 2 074 chunks to embed made its
    /// first `initialize` wait 26 s, the catch-up running before the answer. A cut index leaves a debt under a slow
    /// service; reopened with `catch_up_on_open`, the opening and the first call answer within 5 s, the state says the
    /// vectors still owed, and the catch-up goes on behind.
    #[test]
    fn a_first_call_does_not_wait_for_a_debt_of_vectors() {
        let d = tempfile::tempdir().unwrap();
        let (manifeste, arbre) = crate::daemon_host::symboles_cites::tests::petit_depot(d.path());
        let manifeste = PathBuf::from(manifeste);
        for i in 0..1500 {
            std::fs::write(arbre.join(format!("src/f{i}.rs")), format!("pub fn fonction_{i}() -> u32 {{\n    {i}\n}}\n")).unwrap();
        }
        let ecrire = |f: &dyn Fn(&mut Value)| {
            let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
            f(&mut m);
            std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        };
        let adresse = service_granite();
        ecrire(&|m| {
            m["embeddings"]["catch_up_on_open"] = json!(false);
            m["embeddings"]["address"] = json!(adresse);
        });
        let host = Arc::new(crate::daemon_host::tests::hote_isole());
        let h = host.hosted(&manifeste).unwrap();
        let recu = host.with_backend(&h, |b| b.call("index", json!({ "confirm": true }))).unwrap().unwrap();
        let journal = recu["result"].as_str().unwrap_or_default().lines().find_map(|l| l.strip_prefix("journal : ")).unwrap().trim().to_string();
        let debut = std::time::Instant::now();
        while !std::fs::read_to_string(&journal).is_ok_and(|t| t.contains("plein texte prêt")) {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "le plein texte n'est pas prêt en 120 s : {journal}");
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let catalogue = host.with_backend(&h, |b| b.catalog.clone()).unwrap();
        crate::dataflow::index_nodes::stop_indexings_of(&catalogue);
        drop(catalogue);
        let debut = std::time::Instant::now();
        while host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "l'index n'a pas fini en 120 s");
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let dus = host.with_backend(&h, |b| b.catalog.lock().unwrap().index_progress().unwrap().dense_missing()).unwrap();
        assert!(dus > 0, "the cut index leaves no debt");
        let s = host.open_session("le témoin", None, Vec::new(), None);
        assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);

        // The condition of 11 October: files changed and removed while the backend was closed, so that the watch's
        // starting reconciliation reindexes them through the reaction, while the catch-up runs.
        assert!(
            host.with_backend(&h, |b| b.prepared().manifest.watches.contains_key("code")).unwrap_or(false),
            "the decor has no watch: it would not reproduce the reconciliation of 11 October"
        );
        let s = host.open_session("le témoin", None, Vec::new(), None);
        assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);
        for i in 0..20 {
            std::fs::write(arbre.join(format!("src/f{i}.rs")), format!("pub fn fonction_{i}() -> u32 {{\n    {}\n}}\n", i + 1000)).unwrap();
        }
        for i in 20..25 {
            std::fs::remove_file(arbre.join(format!("src/f{i}.rs"))).unwrap();
        }
        // Reopened with the catch-up declared: the opening and the first call, timed.
        ecrire(&|m| m["embeddings"]["catch_up_on_open"] = json!(true));
        let debut = std::time::Instant::now();
        let etat = host.with_backend(&h, |b| b.index_states()).unwrap().expect("the state");
        let premier = debut.elapsed();
        assert!(premier < std::time::Duration::from_secs(5), "the opening and the first call waited {premier:?} for a debt of {dus} chunks");
        let texte = etat.to_string();
        assert!(etat["Scope"]["vectors"] != json!("ready") || etat["File"]["vectors"] != json!("ready"), "the state does not say the vectors still owed: {texte}");
        assert!(
            host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0,
            "the catch-up does not go on behind the first answer"
        );
        let s = host.open_session("le témoin", None, Vec::new(), None);
        assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);
    }

    /// A fake granite-278m service that refuses every text (ticket of 8 November 2026, « des morceaux refusés par le
    /// service ne sont jamais repris »).
    struct RefusingGranite;
    impl crate::embedder::Embedder for RefusingGranite {
        fn name(&self) -> &str {
            "granite-278m"
        }
        fn embed(&self, _texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
            Err(crate::embedder::EmbedError::ProviderError("the witness's service refuses everything".into()))
        }
        fn dim(&self) -> usize {
            768
        }
    }

    /// **Chunks refused by the service are caught up on open** (ticket of 8 November 2026, the form it was seen in;
    /// fixed by b3f31b544f, whose witness `refused_chunks_are_retaken_by_the_next_index_after_a_reopen` takes them
    /// again by an explicit index):
    /// a first index under a refusing service; reopened with a healthy service and `embeddings.catch_up_on_open`,
    /// the index that starts on open embeds them, and the owed vectors fall to zero.
    #[test]
    fn chunks_refused_by_the_service_are_caught_up_on_open() {
        let d = tempfile::tempdir().unwrap();
        let (manifeste, arbre) = crate::daemon_host::symboles_cites::tests::petit_depot(d.path());
        let manifeste = PathBuf::from(manifeste);
        for i in 0..300 {
            std::fs::write(arbre.join(format!("src/f{i}.rs")), format!("pub fn fonction_{i}() -> u32 {{\n    {i}\n}}\n")).unwrap();
        }
        let ecrire = |f: &dyn Fn(&mut Value)| {
            let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
            f(&mut m);
            std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        };
        let refusing = servir(Arc::new(RefusingGranite));
        ecrire(&|m| {
            m["embeddings"]["catch_up_on_open"] = json!(false);
            m["embeddings"]["address"] = json!(refusing);
        });
        let host = Arc::new(crate::daemon_host::tests::hote_isole());
        let h = host.hosted(&manifeste).unwrap();
        host.with_backend(&h, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(crate::estimate::Rate::from_sample(100_000, std::time::Duration::from_secs(1)).unwrap()).unwrap()).unwrap();
        let recu = host.with_backend(&h, |b| b.call("index", json!({ "confirm": true }))).unwrap().unwrap();
        let journal = recu["result"].as_str().unwrap_or_default().lines().find_map(|l| l.strip_prefix("journal : ")).unwrap().trim().to_string();
        let fini = |j: &str| std::fs::read_to_string(j).ok().and_then(|t| t.lines().rev().find(|l| !l.trim().is_empty()).map(|l| l.starts_with(crate::dataflow::index_nodes::DONE_LINE) || l.starts_with(crate::dataflow::index_nodes::FAILED_PREFIX))).unwrap_or(false);
        let attendre_l_index = |quoi: &str| {
            let debut = std::time::Instant::now();
            while host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
                assert!(debut.elapsed() < std::time::Duration::from_secs(300), "{quoi}: the index did not end in {} s", debut.elapsed().as_secs());
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        };
        let debut = std::time::Instant::now();
        while !fini(&journal) {
            assert!(debut.elapsed() < std::time::Duration::from_secs(300), "the first index did not end in {} s", debut.elapsed().as_secs());
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        attendre_l_index("the first index");
        let dus = || host.with_backend(&h, |b| b.catalog.lock().unwrap().index_progress().unwrap().dense_missing()).unwrap();
        let avant = dus();
        assert!(avant > 0, "a refusing service leaves owed vectors");
        let s = host.open_session("the witness", None, Vec::new(), None);
        assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);

        // Reopened with a healthy service and the catch-up declared.
        let sain = service_granite();
        ecrire(&|m| {
            m["embeddings"]["address"] = json!(sain);
            m["embeddings"]["catch_up_on_open"] = json!(true);
        });
        host.with_backend(&h, |_| ()).unwrap();
        let rattrapage = std::fs::read_to_string(super::marque_du_premier_index(&manifeste)).expect("the catch-up set its mark");
        let rattrapage = rattrapage.trim().to_string();
        let debut = std::time::Instant::now();
        while !fini(&rattrapage) {
            assert!(debut.elapsed() < std::time::Duration::from_secs(300), "the catch-up did not end in {} s", debut.elapsed().as_secs());
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        attendre_l_index("the catch-up");
        let journal = std::fs::read_to_string(&rattrapage).unwrap_or_default();
        assert_eq!(dus(), 0, "the catch-up claims the refused chunks again ({avant} owed before): {journal}");
    }

    /// **Une note « en cours » d'avant un arrêt ne se lit pas comme un index qui tourne**
    /// (c7, 8 novembre 2026 : code-essais-c7 rendait `text: running` noté le 25 octobre à
    /// 23 h 21, ses comptes complets, rien ne tournant ; list_worktrees disait « plein texte
    /// 0/7 »). Un index fini, puis la note du mois dernier posée sur chaque entité : l'état
    /// dit prêt d'après les comptes, et la phrase « plein texte prêt ».
    #[test]
    fn a_stale_running_note_without_a_live_index_reads_ready() {
        let d = tempfile::tempdir().unwrap();
        let (manifeste, _) = crate::daemon_host::symboles_cites::tests::petit_depot(d.path());
        let manifeste = PathBuf::from(manifeste);
        let host = Arc::new(crate::daemon_host::tests::hote_isole());
        let h = host.hosted(&manifeste).unwrap();
        host.with_backend(&h, |b| b.call("index", json!({ "confirm": true }))).unwrap().unwrap();
        let debut = std::time::Instant::now();
        while host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "l'index n'a pas fini en 120 s");
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
        let entites = [crate::code::FILE, crate::code::SCOPE, crate::code::LIBRARY, crate::code::SYMBOL];
        host.with_backend(&h, |b| {
            let cat = b.catalog.lock().unwrap();
            for e in entites {
                let mut note = cat.index_state_for(e).unwrap();
                note.text = crate::catalog::Level::Running;
                note.text_percent = None;
                note.updated_ms = 1_792_966_868_365;
                cat.note_index_state_for(e, note).unwrap();
            }
        })
        .unwrap();
        let etats = host.with_backend(&h, |b| b.index_states()).unwrap().unwrap();
        assert!(etats["fts_counts"].is_object(), "les comptes du dernier index : {etats:#}");
        for e in [crate::code::FILE, crate::code::SCOPE] {
            assert_eq!(etats[e]["text"], "ready", "{e} : {etats:#}");
        }
        let etat = json!({ "backends": [{ "manifest": manifeste, "open": true, "index": etats }] });
        let dit = super::etat_de_l_index(&etat, &manifeste);
        assert!(dit.starts_with("plein texte prêt"), "{dit} ; l'état : {etats:#}");
        assert!(!dit.contains("en cours"), "{dit}");
    }


    /// **La carte de l'avancement passe à la page, jamais au modèle** (Lucie, 8 novembre
    /// 2026, 16 h 30 et 16 h 31). Dans le chat de l'atelier, le modèle attache un worktree
    /// dont l'index part : le tour `tool` de la session porte `ui` (`index_progress`, l'id
    /// du dépôt), `ToolCallFinished` aussi sur le flux, et aucun tour que voit le modèle
    /// ne dit « index_progress ». `show_progress` rend la même carte à la demande.
    #[test]
    fn a_progress_card_reaches_the_page_and_never_the_model() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("rag3db-essai");
        std::fs::create_dir_all(depot.join("src")).unwrap();
        for i in 0..200 {
            std::fs::write(depot.join(format!("src/f{i}.rs")), format!("pub fn f{i}() -> u32 {{ {i} }}\n")).unwrap();
        }
        for args in [&["init", "-q", "-b", "essai"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "le dépôt"]] {
            git(&depot, args);
        }
        let racine = d.path().join("poste");
        std::fs::create_dir_all(&racine).unwrap();
        let (atelier, racines) = atelier_pose(d.path(), &racine);
        // Ticket activation/résidence, rouge d'union : 200 fichiers ne sont
        // pas une barrière. Garder un vrai index actif jusqu'aux deux reçus.
        struct Libere(Arc<(Mutex<bool>, std::sync::Condvar)>);
        impl Drop for Libere {
            fn drop(&mut self) {
                let (verrou, reveil) = &*self.0;
                *verrou.lock().unwrap_or_else(|p| p.into_inner()) = true;
                reveil.notify_all();
            }
        }
        struct GraniteControle {
            porte: Arc<(Mutex<bool>, std::sync::Condvar)>,
            entre: std::sync::mpsc::Sender<()>,
        }
        impl crate::embedder::Embedder for GraniteControle {
            fn name(&self) -> &str { "granite-278m" }
            fn dim(&self) -> usize { 768 }
            fn embed(&self, textes: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                let _ = self.entre.send(());
                let (verrou, reveil) = &*self.porte;
                let debut = std::time::Instant::now();
                let mut libre = verrou.lock().unwrap_or_else(|p| p.into_inner());
                while !*libre {
                    // 300 s of a shut gate: the witness frees it once its assertions are done, which a loaded machine
                    // (a whole lib at the pusher, with reindexings) slows; the bound only keeps it from hanging.
                    let reste = std::time::Duration::from_secs(300).saturating_sub(debut.elapsed());
                    if reste.is_zero() { return Err(crate::embedder::EmbedError::Timeout); }
                    libre = reveil.wait_timeout(libre, reste).unwrap_or_else(|p| p.into_inner()).0;
                }
                Ok(textes.iter().map(|_| { let mut v = vec![0.0; 768]; v[0] = 1.0; v }).collect())
            }
        }
        let porte = Arc::new((Mutex::new(false), std::sync::Condvar::new()));
        let (entre, entre_rx) = std::sync::mpsc::channel();
        let adresse = servir(Arc::new(GraniteControle { porte: porte.clone(), entre }));
        let source = racines.config.join("atelier/templates/backends/code/backend.json");
        let inscrit = crate::code_tree::add_files(&racines, &depot, &source.display().to_string(), Some("code-rag3db-essai")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&inscrit.manifest).unwrap()).unwrap();
        m["embeddings"]["address"] = json!(adresse);
        m["embeddings"]["catch_up_on_open"] = json!(false);
        std::fs::write(&inscrit.manifest, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let vus = Arc::new(Mutex::new(String::new()));
        let chemin = depot.display().to_string();
        let model: ChatModel = {
            let vus = vus.clone();
            Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
                let (vus, chemin) = (vus.clone(), chemin.clone());
                Ok(Arc::new(CallbackLlm::new("faux-atelier", 8192, move |turns: &[Turn], opts, sink| {
                    for t in turns {
                        vus.lock().unwrap().push_str(&t.content);
                    }
                    let depuis = turns.iter().rposition(|t| t.role == "user").unwrap_or(0);
                    match turns[depuis..].iter().filter(|t| t.role == "tool").count() {
                        0 => MockLlm::new("").with_tool_calls(vec![("attach_worktree".to_string(), json!({ "path": chemin }).to_string())]).generate(turns, opts, sink),
                        1 => MockLlm::new("").with_tool_calls(vec![("show_progress".to_string(), json!({ "repo": "rag3db-essai" }).to_string())]).generate(turns, opts, sink),
                        _ => MockLlm::new("C'est parti.").generate(turns, opts, sink),
                    }
                })))
            })
        };
        let host = Arc::new(hote(d.path(), model).with_racines_de_code(racines).with_runs_root(d.path().join("runs")));
        // La sonde de débit est synchrone, avant le lancement de l'index :
        // un débit de fixture noté évite de bloquer attach sur cette sonde.
        let lie = host.hosted(&inscrit.manifest).unwrap();
        host.with_backend(&lie, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(
            crate::estimate::Rate::from_sample(100_000, std::time::Duration::from_secs(1)).unwrap(),
        ).unwrap()).unwrap();
        let session = host.open_session("préparation fixture carte", None, Vec::new(), None);
        assert_eq!(host.close(Some(&session), &inscrit.manifest)["ok"], true);
        host.se_connaitre();
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), None, None);
        let h = host.hosted(&atelier).unwrap();
        // Déclaré après l'hôte : une panique libère avant son arrêt/join.
        let liberation = Libere(porte);
        host.chat_turn(&h.id, &format!("Ouvre le worktree {}", depot.display())).expect("le tour");
        // The event awaited: the real vector pass enters the controlled embedder. Before it come the attach and the whole
        // full text, which took more than 10 s under three reindexings at the pusher (ticket
        // arbre-principal/tickets/2026-11-22-la-carte-de-progression-tombe-sous-la-charge.md): 120 s only keeps it from hanging.
        entre_rx.recv_timeout(std::time::Duration::from_secs(120)).expect("la vraie passe de vecteurs a atteint la barrière");
        assert!(host.with_backend(&lie, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0);

        let etat = host.chat_state(&h.id).unwrap();
        let outils: Vec<&Value> = etat["turns"].as_array().unwrap().iter().filter(|t| t["role"] == "tool").collect();
        assert_eq!(outils.len(), 2, "{etat:#}");
        let manifeste = PathBuf::from(format!("{}/code-rag3db-essai/templates/backends/code/backend.json", d.path().join("config").display())).canonicalize().unwrap();
        let id_du_depot = host.hosted_existing(&manifeste).expect("le dépôt attaché est hébergé").id.clone();
        for t in &outils {
            let carte = &t["ui"][0];
            assert_eq!(carte["kind"], "index_progress", "{t:#}");
            assert_eq!(carte["repo"], id_du_depot, "{t:#}");
            assert_eq!(carte["titre"], "rag3db-essai · essai", "{t:#}");
        }
        assert!(!vus.lock().unwrap().contains("index_progress"), "le modèle a vu la carte");
        let capte = String::from_utf8_lossy(&flux.lock().unwrap()).into_owned();
        assert!(capte.lines().any(|l| l.contains("ToolCallFinished") && l.contains("index_progress")), "ToolCallFinished porte la carte sur le flux");
        drop(liberation);
        let debut = std::time::Instant::now();
        while host.with_backend(&lie, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
            assert!(debut.elapsed() < std::time::Duration::from_secs(120), "l'index doit finir après libération");
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        host.chat_turn(&h.id, "Montre l'état du dépôt dont l'index est terminé.").unwrap();
        let fini = host.chat_state(&h.id).unwrap();
        let dernier = fini["turns"].as_array().unwrap().iter().rev().find(|t| t["role"] == "tool" && t["tool_name"] == "show_progress").unwrap();
        assert!(dernier["ui"].as_array().is_none_or(|u| u.is_empty()), "pas de carte d'index ACTIF une fois terminé : {dernier}");
        assert!(dernier["content"].as_str().unwrap().contains("plein texte prêt"), "l'état terminé réel reste dit : {dernier}");
        assert!(!vus.lock().unwrap().contains("index_progress"), "la reprise ne transmet aucune carte au modèle");
    }

    /// **Un dépôt fermé pendant son index n'est pas rouvert pour ses comptes** (passe de la
    /// pile de l'atelier, 8 novembre 2026 : à DONE_LINE, le suiveur lisait les comptes par
    /// `with_backend`, qui rouvrait un dépôt fermé entre-temps ; la réouverture tenait le
    /// slot pendant que la reprise le croyait ouvert). Le dépôt fermé avant la fin du journal :
    /// `RepoIndexed` part fini, sans `fichiers` ni `symboles`, et le dépôt reste fermé.
    #[test]
    fn a_repo_closed_during_its_index_is_not_reopened_for_its_counts() {
        use crate::dataflow::index_nodes::DONE_LINE;
        use std::io::Write;
        let d = tempfile::tempdir().unwrap();
        let depot = petit_depot(d.path());
        let gabarit = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code");
        std::fs::create_dir_all(d.path().join("base")).unwrap();
        let manifeste = crate::gabarits::jouable::manifeste_jouable(&gabarit, &d.path().join("base")).unwrap();
        let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
        m["workspace"]["root"] = json!(depot.to_string_lossy());
        std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let manifeste = manifeste.canonicalize().unwrap();
        let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Ok(Arc::new(MockLlm::new(""))) });
        let host = Arc::new(hote(d.path(), model));
        let flux = Arc::new(Mutex::new(Vec::new()));
        host.ide_flux().abonner(Box::new(Capte(flux.clone())), Some(["repos".to_string()].into_iter().collect()), None);
        let h = host.hosted(&manifeste).unwrap();
        host.with_backend(&h, |_| ()).expect("le dépôt s'ouvre");
        let journal = d.path().join("index.log");
        std::fs::write(&journal, "plein texte : 0 fichiers sur 1 (0 scopes)\n").unwrap();
        let bornes = super::Bornes { plafond: std::time::Duration::from_secs(60), naissance: std::time::Duration::from_secs(5) };
        super::suivre_le_premier_index(Arc::downgrade(&host), h.clone(), journal.clone(), json!({ "worktree": depot, "depot": "rag3db-essai", "branche": "essai" }), bornes);

        // Fermé avant la fin du journal.
        let session = host.open_session("le témoin", None, vec![], None);
        let ferme = host.close(Some(&session), &manifeste);
        assert_eq!(ferme["ok"], true, "{ferme}");
        assert!(h.backend.try_read().is_ok_and(|g| g.is_none()), "le dépôt est fermé");
        writeln!(std::fs::OpenOptions::new().append(true).open(&journal).unwrap(), "{DONE_LINE}").unwrap();

        let debut = std::time::Instant::now();
        let fin = loop {
            if let Some(e) = indexes_captes(&flux).into_iter().next() {
                break e;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(10), "aucun RepoIndexed en 10 s");
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        assert_eq!(fin["ok"], true, "{fin}");
        assert!(fin["fichiers"].is_null() && fin["symboles"].is_null(), "un dépôt fermé ne donne pas de comptes (ni des zéros) : {fin}");
        std::thread::sleep(std::time::Duration::from_millis(300));
        assert!(h.backend.try_read().is_ok_and(|g| g.is_none()), "le suiveur a rouvert le dépôt pour ses comptes");
        let etat = host.state();
        let ouvert = etat["backends"].as_array().and_then(|bs| bs.iter().find(|b| b["manifest"].as_str().map(Path::new) == Some(manifeste.as_path()))).map(|b| b["open"].clone());
        assert_eq!(ouvert, Some(json!(false)), "le dépôt est encore fermé dans l'état de l'hôte : {etat:#}");
    }

    /// **Des morceaux refusés par le service se reprennent à l'index suivant, même rouvert**
    /// (ticket « des morceaux refusés par le service ne sont jamais repris », 8 novembre
    /// 2026 ; la cause, lue le 9 : les réclamations de la passe restaient au nom de son
    /// écrivain, que le catalogue rouvert, autre écrivain, sautait une minute). Un index dont
    /// le service refuse tout, la base fermée et rouverte, puis un index avec un service
    /// sain, dans la minute : la dette tombe à zéro.
    #[test]
    fn refused_chunks_are_retaken_by_the_next_index_after_a_reopen() {
        struct Refuse;
        impl crate::embedder::Embedder for Refuse {
            fn name(&self) -> &str {
                "granite-278m"
            }
            fn embed(&self, _texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                Err(crate::embedder::EmbedError::ProviderError("le service du témoin refuse tout".into()))
            }
            fn dim(&self) -> usize {
                768
            }
        }
        let d = tempfile::tempdir().unwrap();
        let (manifeste, _) = crate::daemon_host::symboles_cites::tests::petit_depot(d.path());
        let manifeste = PathBuf::from(manifeste);
        let ecrire = |f: &dyn Fn(&mut Value)| {
            let mut m: Value = serde_json::from_slice(&std::fs::read(&manifeste).unwrap()).unwrap();
            f(&mut m);
            std::fs::write(&manifeste, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        };
        let refuse = servir(Arc::new(Refuse));
        ecrire(&|m| {
            m["embeddings"]["catch_up_on_open"] = json!(false);
            m["embeddings"]["address"] = json!(refuse);
        });
        let host = Arc::new(crate::daemon_host::tests::hote_isole());
        let h = host.hosted(&manifeste).unwrap();
        let indexer = || {
            let recu = host.with_backend(&h, |b| b.call("index", json!({ "confirm": true }))).unwrap().unwrap();
            let journal = recu["result"].as_str().unwrap_or_default().lines().find_map(|l| l.strip_prefix("journal : ")).unwrap().trim().to_string();
            let debut = std::time::Instant::now();
            while host.with_backend(&h, |b| crate::dataflow::index_nodes::indexings_running(&b.catalog)).unwrap() > 0 {
                assert!(debut.elapsed() < std::time::Duration::from_secs(120), "l'index n'a pas fini en 120 s : {journal}");
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
            journal
        };
        // La sonde d'`index` refuserait de partir : un débit noté d'avance.
        host.with_backend(&h, |b| b.catalog.lock().unwrap().note_measured_embedding_rate(crate::estimate::Rate::from_sample(100_000, std::time::Duration::from_secs(1)).unwrap()).unwrap()).unwrap();
        indexer();
        let dus = || host.with_backend(&h, |b| b.catalog.lock().unwrap().index_progress().unwrap().dense_missing()).unwrap();
        assert!(dus() > 0, "le service a tout refusé : des vecteurs restent dus");
        let s = host.open_session("le témoin", None, Vec::new(), None);
        assert_eq!(host.close(Some(&s), &manifeste)["ok"], true);
        // Un service sain, la base rouverte (un autre écrivain), dans la minute.
        let sain = service_granite();
        ecrire(&|m| m["embeddings"]["address"] = json!(sain));
        let journal = indexer();
        assert_eq!(dus(), 0, "les morceaux refusés sont repris par l'index suivant : {}", std::fs::read_to_string(&journal).unwrap_or_default());
    }

}

#[cfg(test)]
mod identity_receipt_tests {
    use super::public_remote;

    #[test]
    fn remote_identity_strips_transport_credentials_and_secrets() {
        for (raw, expected) in [
            ("https://user:password@git.example/org/server.git?token=secret#fragment", Some("git.example/org/server")),
            ("ssh://git@git.example/org/server.git", Some("git.example/org/server")),
            ("git@git.example:org/server.git?token=secret", Some("git.example/org/server")),
            ("file:///private/project", None),
            ("/private/project", None),
            ("git.example:org/server.git?token=secret#fragment", Some("git.example/org/server")),
            ("git.example:/org/server.git", Some("git.example/org/server")),
            ("ftp://git.example/org/server.git", None),
            ("custom.protocol://git.example/org/server.git", None),
            ("file:org/server.git", None),
            ("custom:org/server.git", None),
            ("./git.example:org/server.git", None),
            ("/tmp/git.example:org/server.git", None),
            ("C:\\private\\server.git", None),
            ("C:/private/server.git", None),
            ("git.example://org/server.git", None),
            ("git@bad..example:org/server.git", None),
            ("git@-bad.example:org/server.git", None),
            ("git@git.example:", None),
            ("git@git.example:org/ser\nver.git", None),
        ] {
            let actual = public_remote(raw);
            for secret in ["user", "password", "token=", "secret", "fragment"] {
                assert!(!actual.as_deref().unwrap_or("").contains(secret), "synthetic secret in public identity");
            }
            assert_eq!(actual.as_deref(), expected, "public identity of a synthetic remote");
        }
    }

    #[test]
    fn scp_without_a_user_keeps_public_identity_in_string_and_repository_receipt() {
        use serde_json::json;
        use std::sync::Arc;
        // Keep sanitation and unsupported local-transport controls before the new failing assertion.
        for (raw, expected) in [
            ("https://fixture-user:fixture-password@git.example/org/server.git?token=fixture-token#fixture-fragment", Some("git.example/org/server")),
            ("git@git.example:org/server.git?token=fixture-token#fixture-fragment", Some("git.example/org/server")),
            ("file:///private/fixture", None),
            ("/private/fixture", None),
        ] {
            let actual = public_remote(raw);
            eprintln!("SANITIZED_CONTROL {}", json!({"expected":expected,"actual":actual}));
            for secret in ["fixture-user", "fixture-password", "fixture-token", "fixture-fragment"] {
                assert!(!actual.as_deref().unwrap_or("").contains(secret), "synthetic secret leaked");
            }
            assert_eq!(actual.as_deref(), expected, "sanitation control");
        }
        let d = tempfile::tempdir().unwrap();
        let repo = d.path().join("server");
        std::fs::create_dir(&repo).unwrap();
        let raw = "git.example:org/server.git";
        for args in [
            vec!["init", "-q", "-b", "fixture"],
            vec!["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-q", "--allow-empty", "-m", "fixture"],
            vec!["remote", "add", "origin", raw],
        ] {
            assert!(std::process::Command::new("git").args(args).current_dir(&repo)
                .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
                .status().unwrap().success());
        }
        let model: super::super::chat::ChatModel = Arc::new(|_| Ok(Arc::new(crate::llm::MockLlm::new("unused fixture"))));
        let host = super::super::chat_qui_code::hote(d.path(), model).with_runs_root(d.path().join("runs"));
        let manifest = d.path().join("receipt-fixture.json");
        std::fs::write(&manifest, json!({"name":"server"}).to_string()).unwrap();
        let direct = public_remote(raw);
        let receipt = super::target_receipt(&host, &manifest, &repo, "synthetic-unopened-target").unwrap();
        eprintln!("SCP_WITHOUT_USER_OBSERVED {}", json!({"direct":direct,"receipt":receipt}));
        assert_eq!(receipt["git"]["branch"], "fixture");
        assert_eq!(receipt["git"]["commit"].as_str().unwrap().len(), 40);
        assert_eq!(receipt["index"], "pas ouvert");
        assert!(host.state()["backends"].as_array().unwrap().is_empty(), "receipt must not open a backend");
        let rendered = receipt.to_string();
        for secret in ["fixture-user", "fixture-password", "fixture-token", "fixture-fragment"] {
            assert!(!rendered.contains(secret), "receipt leaks a synthetic credential");
        }
        assert_eq!(direct.as_deref(), Some("git.example/org/server"), "[scp-without-user: string] public identity must not disappear");
        assert_eq!(receipt["git"]["remote"], "git.example/org/server", "[scp-without-user: repository] exact receipt must retain public identity");
    }


    #[test]
    fn canonical_identity_projection_has_no_mutable_index_and_preserves_receipt_fields() {
        use serde_json::json;
        use std::sync::Arc;
        let d = tempfile::tempdir().unwrap();
        let repo = d.path().join("source");
        let documents = d.path().join("documents");
        std::fs::create_dir(&repo).unwrap();
        std::fs::create_dir(&documents).unwrap();
        for args in [
            vec!["init", "-q", "-b", "fixture"],
            vec!["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-q", "--allow-empty", "-m", "fixture"],
            vec!["remote", "add", "origin", "git.example:org/server.git?token=fixture-secret"],
        ] {
            assert!(std::process::Command::new("git").args(args).current_dir(&repo)
                .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
                .status().unwrap().success());
        }
        let model: super::super::chat::ChatModel = Arc::new(|_| Ok(Arc::new(crate::llm::MockLlm::new("unused fixture"))));
        let host = super::super::chat_qui_code::hote(d.path(), model).with_runs_root(d.path().join("runs"));
        let manifest = d.path().join("identity-only.json");
        std::fs::write(&manifest, json!({"name":"server (1)"}).to_string()).unwrap();
        // The same contract now calls the extracted producer directly, without a host argument.
        let projection = super::target_identity;
        let target = projection(&manifest, &repo, "exact-source-id").unwrap();
        eprintln!("CANONICAL_IDENTITY_OBSERVED {target}");
        let mut keys: Vec<_> = target.as_object().unwrap().keys().map(String::as_str).collect();
        keys.sort_unstable();
        assert_eq!(keys, ["context", "git", "label", "root"], "[identity-only-contract] mutable index must not enter index_origin.target");
        assert_eq!(target["label"], "server (1)");
        assert_eq!(target["root"], repo.to_str().unwrap());
        assert_eq!(target["context"], json!({"target":{"kind":"backend","id":"exact-source-id"}}));
        assert_eq!(target["git"]["branch"], "fixture");
        assert_eq!(target["git"]["remote"], "git.example/org/server");
        assert!(!target.to_string().contains("fixture-secret"));
        let mut receipt = super::target_receipt(&host, &manifest, &repo, "exact-source-id").unwrap();
        assert_eq!(receipt.as_object_mut().unwrap().remove("index"), Some(json!("pas ouvert")));
        assert_eq!(receipt, target, "full receipt must reuse the exact same canonical identity fields");
        assert!(std::process::Command::new("git").args(["checkout", "-q", "--detach"]).current_dir(&repo).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").status().unwrap().success());
        let detached = projection(&manifest, &repo, "exact-source-id").unwrap();
        assert!(detached["git"]["branch"].is_null());
        assert_eq!(detached["git"]["commit"], target["git"]["commit"]);
        assert_eq!(target["git"]["branch"], "fixture", "a later capture must not rewrite the prior value");
        assert!(std::process::Command::new("git").args(["remote", "remove", "origin"]).current_dir(&repo).env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null").status().unwrap().success());
        let local = projection(&manifest, &repo, "exact-source-id").unwrap();
        assert!(local["git"]["remote"].is_null());
        assert_eq!(local["git"]["commit"], target["git"]["commit"]);
        let non_git = projection(&manifest, &documents, "document-source-id").unwrap();
        assert!(non_git["git"].is_null());
        assert_eq!(non_git["root"], documents.to_str().unwrap());
        assert!(host.state()["backends"].as_array().unwrap().is_empty());
    }

}

#[cfg(all(test, feature = "code", feature = "rag3db-native"))]
#[path = "concurrent_registration_tests.rs"]
mod concurrent_registration_tests;
