//! **Lancer une commande, et attendre qu'un journal dise quelque chose.**
//!
//! Le verbe qui manquait à l'agent de code. Le modèle l'avait mis en première
//! place, deux fois : *« je code à l'aveugle »*, *« un agent qui ne peut pas
//! tester ses modifications est un agent qui produit du code cassé »*.
//!
//! Tout ce qui décide vit ailleurs, et c'est voulu :
//!
//! - [`crate::commande`] tient la porte, les modes et le verdict ;
//! - `codeparsers::shell` réduit la ligne en argv, ou refuse en le nommant ;
//! - ici, on branche les deux et on rend le résultat.
//!
//! # Un refus est un résultat, pas une erreur
//!
//! Les trois décisions — autorisé, demandé, refusé — rendent un **résultat
//! d'outil** que l'agent lit. Une erreur de nœud arrêterait le graphe et
//! priverait l'agent de ce qu'il a besoin de savoir : *ce qui* a bloqué et
//! *pourquoi*. Un agent qui reçoit « refusé, parce que `rm` est irréversible »
//! change de plan ; un agent qui reçoit une erreur relance.

use std::sync::Arc;

use crate::commande::{executer, lancer_en_fond, Atelier, Contexte, Decision, EnFond, Fin, Garde};

use super::node::{Node, NodeContext};
use super::port::{PortDef, PortType, PortValue};

/// Le service qui porte la porte : `Arc<Garde>`.
pub const GARDE_SERVICE: &str = "garde";
/// Le bac à sable du workspace, si le manifeste en déclare un : posé sur
/// chaque exécution. Voir [`crate::commande::BacASable`].
pub const BAC_A_SABLE_SERVICE: &str = "bac_a_sable";

/// Plafond dur, quoi que demande l'appelant. Un agent qui met une heure
/// bloque un fil pendant une heure.
const DELAI_MAX_S: u64 = 1_800;

/// `run` : exécute une ligne de commande, si la porte le permet.
pub struct RunCommandNode {
    node_name: String,
    ligne: String,
    delai_s: u64,
    /// Le délai a-t-il été donné ? En fond, sans délai donné, la commande vit
    /// le temps du run.
    delai_donne: bool,
    max_sortie: usize,
    /// En fond : rendre tout de suite la poignée et les journaux.
    fond: bool,
}

impl RunCommandNode {
    pub fn new(name: &str, ligne: impl Into<String>) -> Self {
        Self { node_name: name.to_string(), ligne: ligne.into(), delai_s: 60, delai_donne: false, max_sortie: 20_000, fond: false }
    }
    pub fn with_delai(mut self, s: u64) -> Self {
        self.delai_s = s.clamp(1, DELAI_MAX_S);
        self.delai_donne = true;
        self
    }
    /// **En fond** : la commande part, la poignée et les chemins des journaux
    /// sont rendus tout de suite ; `tail` lit ce qu'elle écrit.
    pub fn en_fond(mut self, oui: bool) -> Self {
        self.fond = oui;
        self
    }
    pub fn with_max_sortie(mut self, n: usize) -> Self {
        self.max_sortie = n.max(200);
        self
    }
}

/// Où vivent les journaux d'un run. **Pas tout `/tmp`** : seulement les siens.
///
/// Donner au modèle l'accès à `/tmp` entier lui donnerait les fichiers
/// temporaires de tous les autres processus de la machine. Un dossier par
/// exécution, et il ne lit que ce qu'il a produit.
///
/// **Sous le cache de la plateforme, pas dans `/tmp`** (10 octobre 2026) :
/// `/tmp` est souvent de la mémoire vive, et un journal de compilation y
/// pèse. `RAG3WEAVER_JOURNAUX_DIR` le place ailleurs. Au premier usage, les
/// dossiers de run de plus de [`JOURS_GARDES`] jours sont effacés.
pub fn dossier_journaux() -> std::path::PathBuf {
    static DOSSIER: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    DOSSIER
        .get_or_init(|| {
            // The lib's witnesses keep theirs in their process's temporary folder, never in the user's cache
            // (22 Nov 2026: 54 968 index journals there); run_e2e.sh gives each e2e suite its own.
            let des_temoins = cfg!(test).then(|| std::env::temp_dir().join(format!("rag3weaver-commandes-witnesses-{}", std::process::id())));
            let d = std::env::var_os("RAG3WEAVER_JOURNAUX_DIR")
                .map(std::path::PathBuf::from)
                .or(des_temoins)
                .or_else(|| crate::commande::dossier_de_cache().map(|c| c.join("rag3weaver").join("commandes")))
                .unwrap_or_else(|| std::env::temp_dir().join("rag3weaver-commandes"));
            menager(&d, jours_gardes());
            d
        })
        .clone()
}

/// Le dossier des journaux de ce run. Un run sans identifiant (un nœud
/// exécuté hors de la boucle, en test) prend un dossier par processus : les
/// poignées `cmd-N` repartent de 1 dans chaque processus, et deux processus
/// ne doivent pas écrire dans le même journal.
fn dossier_du_run(ctx: &NodeContext) -> std::path::PathBuf {
    let run = ctx.run_id();
    if run.is_empty() {
        dossier_journaux().join(format!("processus-{}", std::process::id()))
    } else {
        dossier_journaux().join(run)
    }
}

/// Les journaux d'un run sont gardés 7 jours (défaut confirmé le 10 octobre
/// 2026), `RAG3WEAVER_JOURNAUX_JOURS` pour un autre nombre.
pub const JOURS_GARDES: u64 = 7;

fn jours_gardes() -> u64 {
    std::env::var("RAG3WEAVER_JOURNAUX_JOURS").ok().and_then(|v| v.trim().parse().ok()).unwrap_or(JOURS_GARDES)
}

/// Effacer les dossiers de run plus vieux que `jours`.
fn menager(dossier: &std::path::Path, jours: u64) {
    let limite = std::time::Duration::from_secs(jours * 86_400);
    let Ok(entrees) = std::fs::read_dir(dossier) else { return };
    for e in entrees.flatten() {
        let vieux = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.elapsed().ok()).is_some_and(|age| age > limite);
        if vieux && e.path().is_dir() {
            let _ = std::fs::remove_dir_all(e.path());
        }
    }
}

/// **Les commandes en fond de ce processus**, par poignée : ce que `tail`
/// lit, et où il en était.
struct Suivie {
    en_fond: EnFond,
    ligne: String,
    /// Les octets déjà rendus par `tail since_last`, par flux.
    regard_out: std::sync::Mutex<u64>,
    regard_err: std::sync::Mutex<u64>,
}

/// Une commande en fond suivie, par sa poignée, dans le registre des runs
/// vivants du processus (`dataflow::background`, page
/// 12-octobre-2026-recherche/03 §2.4 : un seul `--qui` pour les commandes et
/// les graphes).
fn suivie(poignee: &str) -> Option<Arc<Suivie>> {
    crate::dataflow::background::registry().payload::<Suivie>(poignee)
}

/// La poignée d'une commande en fond : celle de l'appel d'outil quand la
/// boucle la donne (`ctx.tool_handle()`, « #outil-N »), un compteur du
/// processus sinon. Le registre est du processus et la boucle numérote par
/// run : une poignée déjà prise par un autre run reçoit un suffixe.
fn poignee(ctx: &NodeContext) -> String {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
    let suivant = || N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let Some(appel) = ctx.tool_handle().map(|h| h.trim_start_matches('#').to_string()).filter(|h| !h.is_empty()) else {
        return format!("cmd-{}", suivant());
    };
    if crate::dataflow::background::registry().contains(&appel) {
        format!("{appel}-{}", suivant())
    } else {
        appel
    }
}

/// Ce qu'on dit de la fin d'une commande.
pub fn dire_la_fin(poignee: &str, f: &Fin) -> String {
    dire_la_fin_de(poignee, f, false)
}

/// `fin_du_run` : la mort vient de la portée du run qui se vide.
fn dire_la_fin_de(poignee: &str, f: &Fin, fin_du_run: bool) -> String {
    let comment = match (f.code, f.signal, f.tuee) {
        (_, _, true) if fin_du_run => "tuée à la fin du run".to_string(),
        (_, _, true) => "tuée".to_string(),
        (Some(c), _, _) => format!("code {c}"),
        (None, Some(s), _) => format!("tuée par le signal {s}"),
        (None, None, _) => "fin inconnue".to_string(),
    };
    let secs = f.duree.as_secs();
    let mut t = if f.delai_atteint {
        let apres = if secs < 120 { format!("{secs} s") } else { format!("{} min", secs / 60) };
        format!("**`#{poignee}` arrêtée après {apres} (délai atteint)** · {} octets en sortie, {} en erreur.\n", f.octets_stdout, f.octets_stderr)
    } else {
        format!("**`#{poignee}` a fini** : {comment} · {:.1?} · {} octets en sortie, {} en erreur.\n", f.duree, f.octets_stdout, f.octets_stderr)
    };
    if !f.fin_stdout.trim().is_empty() {
        t.push_str(&format!("\nFin de la sortie :\n```\n{}\n```\n", f.fin_stdout.trim_end()));
    }
    if !f.fin_stderr.trim().is_empty() {
        t.push_str(&format!("\nFin des erreurs :\n```\n{}\n```\n", f.fin_stderr.trim_end()));
    }
    t
}

/// Vérifie qu'un chemin de journal reste **réellement** sous
/// [`dossier_journaux`], et pas seulement dans son texte.
///
/// `starts_with` compare composant par composant sans rien résoudre : il
/// laisse passer `<dossier>/../../etc/passwd` (le texte commence bien par le
/// dossier) et un lien symbolique posé sous le dossier qui pointe dehors. Deux
/// gardes, dans l'ordre : le texte (aucun `..`, le préfixe exigé), puis le
/// disque (le maillon existant le plus profond, canonisé, doit rester sous le
/// dossier canonisé — la canonisation résout toute la chaîne de liens d'un
/// coup). Un chemin dont rien n'existe encore ne détourne rien : il passe, et
/// l'attente dira « pas encore ».
fn journal_borne(journal: &str) -> Result<std::path::PathBuf, String> {
    let chemin = std::path::PathBuf::from(journal);
    let refus = || {
        format!(
            "`{journal}` n'est pas un journal de commande — on ne lit que ce qu'on a produit"
        )
    };
    if chemin.components().any(|c| matches!(c, std::path::Component::ParentDir)) {
        return Err(refus());
    }
    let base = dossier_journaux();
    if !chemin.starts_with(&base) {
        return Err(refus());
    }
    let base_canon = base.canonicalize().unwrap_or_else(|_| base.clone());
    let mut maillon = chemin.as_path();
    while maillon != base {
        if maillon.exists() {
            let canon = maillon.canonicalize().map_err(|e| format!("journal : {e}"))?;
            if !canon.starts_with(&base_canon) {
                return Err(refus());
            }
            break;
        }
        match maillon.parent() {
            Some(parent) => maillon = parent,
            None => break,
        }
    }
    Ok(chemin)
}

impl Node for RunCommandNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "RunCommandNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "command": self.ligne,
            "timeout_s": self.delai_s,
            "background": self.fond,
        })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::run_nodes::RunCommandNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // **Sans porte, on n'exécute rien.** Le défaut fermé n'est pas une
        // précaution : un montage qui oublie le service ne doit pas se
        // transformer en exécution libre.
        let garde = ctx
            .service::<Arc<Garde>>(GARDE_SERVICE)
            .cloned()
            .ok_or("run: le service 'garde' est absent — aucune commande ne s'exécute sans porte")?;

        let racine = racine_du_travail(ctx)
            .ok_or("run: pas de racine de travail (la source de fichiers est virtuelle)")?;

        // **A path outside the sandbox's roots becomes an open_root request** (RootGrants, lot B, 21 November 2026):
        // before the guard, which would only hold it for a human, each word of the command that resolves (from its
        // directory) to an existing path outside the roots the sandbox mounts stops it; the host turns the refusal into a
        // request to the gate, with the command to replay once the root is granted.
        // **A protected path is a hard refusal** (the v1 defaults, 21 November 2026): the host's data, its state, its
        // configuration, the credential stores; never an open_root request, which the judge would see.
        // Since Lucie's word of 20 h 05: without `strict`, it asks a human for this command only (a card the agent words,
        // never the judge, never a durable grant); under `strict`, the hard refusal.
        if let Some(protege) = protected_path_in(&self.ligne, &racine, &crate::backend::call_protected_folders()) {
            if crate::backend::call_protected_strict() {
                return Err(format!(
                    "chemin protégé : {} est sous un dossier que rien n'ouvre (les données ou l'état de l'hôte, un profil de navigateur, un magasin d'identifiants) ; aucun accord ne l'ouvre",
                    protege.display()
                ));
            }
            return Err(format!(
                "{OPEN_ROOT_MARKER}{}",
                serde_json::json!({ "class": "open_root", "protected": true, "mode": "read", "refused": protege, "replay": self.ligne })
            ));
        }
        if let Some(bac) = ctx.service::<Arc<crate::commande::BacASable>>(BAC_A_SABLE_SERVICE).cloned().filter(|_| crate::backend::call_judge_all()) {
            if let Some((dehors, mode)) = open_root_needed(&self.ligne, &racine, &bac, false, &crate::backend::granted_roots()) {
                return Err(format!(
                    "{OPEN_ROOT_MARKER}{}",
                    serde_json::json!({ "class": "open_root", "mode": mode, "refused": dehors, "replay": self.ligne })
                ));
            }
        }

        let contexte = Contexte { accorde_par_l_utilisateur: false, domaine: Some(racine.clone()) };
        let verdict = match garde.juger_ligne(&self.ligne, &contexte) {
            Ok(v) => v,
            Err(refus) => {
                return rendre(ctx, format!("**Commande refusée.** {refus}"));
            }
        };

        if verdict.decision != Decision::Autorise {
            let tete = if verdict.decision == Decision::Refuse { "**Commande refusée.**".to_string() } else { EN_ATTENTE.to_string() };
            let détail: Vec<String> = verdict
                .parties
                .iter()
                .map(|(c, v)| format!("- `{}` → {:?} : {}", c.lisible(), v.decision, v.motif))
                .collect();
            return rendre(
                ctx,
                format!(
                    "{tete} {}\n\n{}\n\n_Mode `{:?}`. Une commande refusée ne se \
                     relance pas telle quelle : changez-la, ou demandez à l'utilisateur._",
                    verdict.motif,
                    détail.join("\n"),
                    garde.mode()
                ),
            );
        }

        // **A write under a root granted read becomes an open_root request in mode write** (RootGrants, lot B): the
        // guard has let the command through; a writing command whose path lies under a root granted "read" asks for
        // "write" before running.
        if let Some(bac) = ctx.service::<Arc<crate::commande::BacASable>>(BAC_A_SABLE_SERVICE).cloned() {
            let ecrit = verdict.parties.iter().any(|(c, _)| crate::commande::observer(c).ecrit);
            if let Some((dehors, mode)) = open_root_needed(&self.ligne, &racine, &bac, ecrit, &crate::backend::granted_roots()) {
                return Err(format!(
                    "{OPEN_ROOT_MARKER}{}",
                    serde_json::json!({ "class": "open_root", "mode": mode, "refused": dehors, "replay": self.ligne })
                ));
            }
        }

        if self.fond {
            return self.lancer_en_fond(ctx, &garde, &contexte, &verdict.parties, &racine);
        }

        // Autorisée : chaque partie a son laissez-passer, on les exécute dans
        // l'ordre. `&&` s'arrête au premier échec, comme un shell le ferait.
        let mut atelier = Atelier::dans(&racine)
            .avec_delai(std::time::Duration::from_secs(self.delai_s))
            .avec_max_sortie(self.max_sortie)
            .avec_journaux(dossier_du_run(ctx))
            // Heavy commands under the machine's `poste lourd`, when the host declares it.
            .avec_le_poste_de_l_hote(|k| std::env::var(k).ok());
        // Le bac à sable du manifeste, s'il y en a un : le noyau borne ce
        // que la commande voit — la garde refuse tôt et parle, le bac tient.
        if let Some(bac) = ctx.service::<Arc<crate::commande::BacASable>>(BAC_A_SABLE_SERVICE) {
            atelier = atelier.avec_bac_a_sable(bac.as_ref().clone());
        }

        // **A stop of the run stops the command in the foreground** (23 Nov 2026), its group with it.
        let jeton = ctx.cancellation();
        atelier.annulation = Some(crate::commande::Annulation(std::sync::Arc::new(move || jeton.is_cancelled())));
        let mut rapport = String::new();
        let autorisees = garde.autoriser_ligne(&self.ligne, &contexte)
            .map_err(|e| format!("run: {e}"))?;
        for (laissez, (c, _)) in autorisees.into_iter().zip(&verdict.parties) {
            let s = executer(laissez, &atelier).map_err(|e| format!("run: {e}"))?;

            rapport.push_str(&format!(
                "### `{}`\n\ncode {} · {:.1?}{}\n\n",
                c.lisible(),
                s.code.map(|c| c.to_string()).unwrap_or_else(|| "tué".into()),
                s.duree,
                if s.annulee { " · **arrêtée : le tour a été arrêté**".to_string() } else if s.expiree { format!(" · **délai de {} s dépassé**", self.delai_s) } else { String::new() }
            ));
            if !s.stdout.trim().is_empty() {
                rapport.push_str(&format!("```\n{}\n```\n\n", s.stdout.trim_end()));
            }
            if !s.stderr.trim().is_empty() {
                rapport.push_str(&format!("stderr :\n```\n{}\n```\n\n", s.stderr.trim_end()));
            }
            if let Some(j) = &s.journal_stdout {
                rapport.push_str(&format!(
                    "_Sortie entière : `{}` ({} octets). Lisible avec `read`, `grep`, ou une \
                     commande de lecture._\n\n",
                    j.display(),
                    s.octets_stdout
                ));
            }
            ctx.metric("exit_code", s.code.unwrap_or(-1) as f64);
            if !s.a_reussi() {
                rapport.push_str("_Arrêt : cette commande a échoué._\n");
                break;
            }
        }
        rendre(ctx, rapport)
    }
}

impl RunCommandNode {
    /// **En fond** : une seule commande (un enchaînement se lance par un
    /// script), partie dans son propre groupe ; la poignée et les journaux
    /// rendus tout de suite. Sa fin est rangée, et postée dans la boîte de
    /// l'agent quand la boucle donne son bus (`"agent_bus"`, `"agent_inbox"`).
    /// Sa mort est confiée à la portée du run (`"run_scope"`) : le run ne
    /// l'attend pas, il la tue en finissant.
    fn lancer_en_fond(
        &self,
        ctx: &mut NodeContext,
        garde: &Garde,
        contexte: &Contexte,
        parties: &[(crate::commande::Commande, crate::commande::Verdict)],
        racine: &std::path::Path,
    ) -> Result<(), String> {
        if parties.len() != 1 {
            return rendre(
                ctx,
                format!(
                    "**Commande refusée en fond.** En fond, une seule commande à la fois ({} ici) : \
                     lancez-les une par une, ou un script qui les enchaîne.",
                    parties.len()
                ),
            );
        }
        let (c, _) = &parties[0];
        let laissez = garde.autoriser_ligne(&self.ligne, contexte)
            .map_err(|e| format!("run: {e}"))?.into_iter().next()
            .ok_or("run: aucune commande autorisée")?;
        let poignee = poignee(ctx);
        let mut atelier = Atelier::dans(racine)
            .avec_max_sortie(self.max_sortie)
            .avec_journaux(dossier_du_run(ctx))
            .avec_nom_journaux(poignee.clone())
            .avec_le_poste_de_l_hote(|k| std::env::var(k).ok());
        if let Some(bac) = ctx.service::<Arc<crate::commande::BacASable>>(BAC_A_SABLE_SERVICE) {
            atelier = atelier.avec_bac_a_sable(bac.as_ref().clone());
        }
        let delai = self.delai_donne.then(|| std::time::Duration::from_secs(self.delai_s));
        // La fin, postée dans la boîte du run. Sans boîte (un graphe lancé
        // hors de la boucle), elle reste rangée et `tail` la dit.
        let par_la_portee = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let bus = ctx.service::<crate::events::EventBus>("agent_bus").cloned();
        let boite = ctx.service::<String>("agent_inbox").cloned();
        let pour_l_adresse = bus.clone().zip(boite.clone());
        let a_la_fin: Box<dyn FnOnce(&Fin) + Send> = match (bus, boite) {
            (Some(bus), Some(boite)) => {
                let (nom, portee) = (poignee.clone(), par_la_portee.clone());
                Box::new(move |f: &Fin| {
                    let fin_du_run = portee.load(std::sync::atomic::Ordering::SeqCst);
                    bus.send_message(&boite, &format!("#{nom}"), &boite, &dire_la_fin_de(&nom, f, fin_du_run));
                })
            }
            _ => Box::new(|_| {}),
        };
        // The command's end also ends the watch of the address it serves (29 Nov 2026).
        let finie = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let a_la_fin: Box<dyn FnOnce(&Fin) + Send> = {
            let finie = finie.clone();
            Box::new(move |f: &Fin| {
                a_la_fin(f);
                finie.store(true, std::sync::atomic::Ordering::SeqCst);
            })
        };
        let en_fond = lancer_en_fond(laissez, &atelier, delai, a_la_fin).map_err(|e| format!("run: {e}"))?;
        // **The address it serves, given at once** (24 Nov 2026): its journals watched, each address told to the task.
        if let Some((bus, boite)) = pour_l_adresse {
            let journaux: Vec<std::path::PathBuf> = [&en_fond.journal_stdout, &en_fond.journal_stderr].into_iter().flatten().cloned().collect();
            crate::dataflow::served_address::watch(journaux, finie, Box::new(move |adresse: String| {
                bus.send_message(&boite, crate::dataflow::served_address::SERVED_ADDRESS_FROM, &boite, &adresse);
            }));
        }
        let chemin = |p: &Option<std::path::PathBuf>| p.as_ref().map(|p| p.display().to_string()).unwrap_or_default();
        let texte = format!(
            "**En fond** : `#{poignee}` · `{}` (pid {}).\n\n- sortie : `{}`\n- erreurs : `{}`\n\n\
             _Lisez ce qu'elle écrit avec `tail` (la poignée, `lines` ou `since_last`) ; `wait` attend \
             une ligne précise. `tail` dit aussi si elle a fini, et avec quel code._\n",
            c.lisible(),
            en_fond.pid,
            chemin(&en_fond.journal_stdout),
            chemin(&en_fond.journal_stderr),
        );
        let suivie = Arc::new(Suivie { en_fond, ligne: c.lisible(), regard_out: Default::default(), regard_err: Default::default() });
        {
            use crate::dataflow::background::{registry, Entry, Kind};
            let (vit, tue) = (suivie.clone(), suivie.clone());
            let parent = Some(ctx.run_id().to_string()).filter(|r| !r.is_empty());
            registry().insert(
                &poignee,
                Entry::new(
                    Kind::Command,
                    format!("#{poignee}"),
                    parent,
                    ctx.service::<String>("agent_inbox").cloned(),
                    "run".to_string(),
                    suivie.ligne.chars().take(120).collect(),
                    Box::new(move || vit.en_fond.fin().is_none()),
                    Box::new(move || tue.en_fond.tuer(GRACE_EN_FIN_DE_RUN)),
                    Some(suivie.clone()),
                ),
            );
        }
        // La mort, confiée à la portée du run. **Après** le registre, et en
        // tenant la commande elle-même : une portée déjà vidée (le run a fini
        // pendant que la commande démarrait) joue la fermeture ici, tout de
        // suite, et elle doit trouver de quoi tuer.
        if let Some(portee) = ctx.service::<Arc<crate::agent::RunScope>>("run_scope").cloned() {
            portee.defer(Box::new(move || {
                par_la_portee.store(true, std::sync::atomic::Ordering::SeqCst);
                suivie.en_fond.tuer(GRACE_EN_FIN_DE_RUN);
            }));
        }
        rendre(ctx, texte)
    }
}

/// Le délai entre SIGTERM et SIGKILL quand le run finit.
const GRACE_EN_FIN_DE_RUN: std::time::Duration = std::time::Duration::from_secs(5);

/// **Tuer une commande en fond** et tout son groupe (la fin du run).
pub fn tuer_en_fond(poignee: &str, grace: std::time::Duration) -> bool {
    match suivie(poignee) {
        Some(s) => {
            s.en_fond.tuer(grace);
            true
        }
        None => false,
    }
}

/// **A background command, as a menu reads it** (`show_menu`, 5 December 2026): its line, whether it ended, its
/// journals.
pub struct BackgroundCommand {
    pub line: String,
    pub ended: bool,
    pub stdout: Option<std::path::PathBuf>,
    pub stderr: Option<std::path::PathBuf>,
}

/// The background command of `reference` (`#run_command-3`, with or without its `#`), while this process knows it.
pub fn background_command(reference: &str) -> Option<BackgroundCommand> {
    suivie(reference.trim().trim_start_matches('#')).map(|s| BackgroundCommand {
        line: s.ligne.clone(),
        ended: s.en_fond.fin().is_some(),
        stdout: s.en_fond.journal_stdout.clone(),
        stderr: s.en_fond.journal_stderr.clone(),
    })
}

/// La fin d'une commande en fond, si elle est finie.
pub fn fin_en_fond(poignee: &str) -> Option<Fin> {
    suivie(poignee).and_then(|s| s.en_fond.fin())
}

/// **Le début du résultat d'une commande mise en attente** : l'équipier le
/// reconnaît et pose la question dans sa boîte (`approval`). Une seule
/// définition, lue des deux côtés.
pub const EN_ATTENTE: &str = "**Commande en attente.**";

/// The marker of a command stopped before running because it touches a path outside its sandbox's roots; a JSON
/// object follows it (`{class: "open_root", refused, replay}`), which the host turns into a request to the gate.
pub const OPEN_ROOT_MARKER: &str = "open_root: ";

/// **Whether a command needs a root it has not, and in which mode** (RootGrants, lot B, 21 November 2026): the first
/// word of `ligne` that resolves (absolute, `~/`, or from `racine`) to a path the sandbox does not let it touch. A
/// writing command (`ecrit`) under a root granted "read" asks for "write"; an existing path outside every root of the
/// sandbox asks for "read". A path under a root the sandbox writes, or a system path, asks nothing (the sandbox decides).
pub fn open_root_needed(
    ligne: &str,
    racine: &std::path::Path,
    bac: &crate::commande::BacASable,
    ecrit: bool,
    accordees: &[(std::path::PathBuf, String)],
) -> Option<(std::path::PathBuf, String)> {
    let canon = |r: &std::path::PathBuf| r.canonicalize().unwrap_or_else(|_| r.clone());
    let ecritures: Vec<std::path::PathBuf> = bac.ecritures.iter().map(canon).collect();
    let lectures: Vec<std::path::PathBuf> = bac.lectures.iter().map(canon).collect();
    let en_lecture: Vec<std::path::PathBuf> = accordees.iter().filter(|(_, m)| m != "write").map(|(r, _)| canon(r)).collect();
    let maison = std::env::var_os("HOME").map(std::path::PathBuf::from);
    for mot in ligne.split_whitespace() {
        let mot = mot.trim_matches(|c| c == '\'' || c == '"');
        let mot = mot.rsplit_once('=').map(|(_, v)| v).unwrap_or(mot);
        if mot.is_empty() || mot.starts_with('-') {
            continue;
        }
        let candidat = if let Some(reste) = mot.strip_prefix("~/") {
            match &maison {
                Some(h) => h.join(reste),
                None => continue,
            }
        } else if mot.starts_with('/') {
            std::path::PathBuf::from(mot)
        } else {
            racine.join(mot)
        };
        let Some(reel) = resolve_path(&candidat) else { continue };
        if ecritures.iter().any(|r| reel.starts_with(r)) {
            continue;
        }
        if ecrit && en_lecture.iter().any(|r| reel.starts_with(r)) {
            return Some((reel, "write".into()));
        }
        if reel.exists() && !lectures.iter().any(|r| reel.starts_with(r)) {
            return Some((reel, "read".into()));
        }
    }
    None
}

/// The first word of `ligne` that resolves (absolute, `~/`, or from `racine`) to a path under one of `protected`.
fn protected_path_in(ligne: &str, racine: &std::path::Path, protected: &[std::path::PathBuf]) -> Option<std::path::PathBuf> {
    if protected.is_empty() {
        return None;
    }
    let canon = |r: &std::path::PathBuf| r.canonicalize().unwrap_or_else(|_| r.clone());
    let proteges: Vec<std::path::PathBuf> = protected.iter().map(canon).collect();
    // The command's own tree is its domain: a task's tree lives under the host's data folder (protected), and is
    // never a protected path for the task's commands (recherche's audit, 22 Nov 2026). Leaving it stays checked.
    let domaine = canon(&racine.to_path_buf());
    let maison = std::env::var_os("HOME").map(std::path::PathBuf::from);
    for mot in ligne.split_whitespace() {
        let mot = mot.trim_matches(|c| c == '\'' || c == '"');
        let mot = mot.rsplit_once('=').map(|(_, v)| v).unwrap_or(mot);
        if mot.is_empty() || mot.starts_with('-') {
            continue;
        }
        let candidat = if let Some(reste) = mot.strip_prefix("~/") {
            match &maison {
                Some(h) => h.join(reste),
                None => continue,
            }
        } else if mot.starts_with('/') {
            std::path::PathBuf::from(mot)
        } else {
            racine.join(mot)
        };
        let Some(reel) = resolve_path(&candidat) else { continue };
        if reel.starts_with(&domaine) {
            continue;
        }
        if proteges.iter().any(|p| reel.starts_with(p)) {
            return Some(reel);
        }
    }
    None
}

/// A path made canonical, existing or not: its deepest existing ancestor resolved, the rest appended; `None` when the
/// rest climbs (`..`).
fn resolve_path(chemin: &std::path::Path) -> Option<std::path::PathBuf> {
    let mut existant = chemin.to_path_buf();
    let mut reste = Vec::new();
    while !existant.exists() {
        reste.push(existant.file_name()?.to_os_string());
        existant = existant.parent()?.to_path_buf();
    }
    let mut out = existant.canonicalize().ok()?;
    for c in reste.iter().rev() {
        if c == ".." || c == "." {
            return None;
        }
        out.push(c);
    }
    Some(out)
}

fn rendre(ctx: &mut NodeContext, texte: String) -> Result<(), String> {
    ctx.set_output("result", PortValue::new(serde_json::Value::String(texte)));
    Ok(())
}

/// La racine de la source de fichiers — le seul répertoire où l'on exécute.
fn racine_du_travail(ctx: &mut NodeContext) -> Option<std::path::PathBuf> {
    let source = ctx.service::<Arc<dyn crate::code_tools::FileSource>>(
        crate::code_tools::FILE_SOURCE_SERVICE,
    )?;
    crate::workspace_path::worktree_root(&source.cursor()).map(std::path::PathBuf::from)
}

// ─── Attendre qu'un journal dise quelque chose ───────────────────────────────

/// `wait` : attend qu'un motif apparaisse dans un journal, ou que le délai
/// passe.
///
/// **Ça appartient à la famille `run`, pas à `grep`.** `grep` cherche dans des
/// sources : le fichier est là, entier, et la réponse est immédiate. Un journal
/// est un **flux** : il grandit pendant qu'on le lit, et « pas encore » n'est
/// pas « non ». Confondre les deux ferait qu'un agent conclurait à l'absence en
/// regardant trop tôt.
pub struct WaitOutputNode {
    node_name: String,
    journal: String,
    motif: String,
    delai_s: u64,
}

impl WaitOutputNode {
    pub fn new(name: &str, journal: impl Into<String>, motif: impl Into<String>) -> Self {
        Self { node_name: name.to_string(), journal: journal.into(), motif: motif.into(), delai_s: 60 }
    }
    /// `0` reads the journal once, without waiting (as the tool says).
    pub fn with_delai(mut self, s: u64) -> Self {
        self.delai_s = s.min(DELAI_MAX_S);
        self
    }
}

impl Node for WaitOutputNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "WaitOutputNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "journal": self.journal,
            "pattern": self.motif,
            "timeout_s": self.delai_s,
        })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::run_nodes::WaitOutputNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // **Seulement ses propres journaux.** Le reste de `/tmp` appartient aux
        // autres processus de la machine — `..` et liens symboliques compris.
        let chemin = journal_borne(&self.journal)?;
        let motif = regex::Regex::new(&self.motif)
            .map_err(|e| format!("wait: motif invalide : {e}"))?;

        let debut = std::time::Instant::now();
        let delai = std::time::Duration::from_secs(self.delai_s);
        loop {
            if let Ok(contenu) = std::fs::read_to_string(&chemin) {
                if let Some(ligne) = contenu.lines().find(|l| motif.is_match(l)) {
                    ctx.metric("attente_ms", debut.elapsed().as_millis() as f64);
                    return rendre(
                        ctx,
                        format!(
                            "**Trouvé** après {:.1?} :\n\n```\n{ligne}\n```\n",
                            debut.elapsed()
                        ),
                    );
                }
            }
            if debut.elapsed() >= delai {
                // **« Pas encore » n'est pas « non ».** Le dire est ce qui
                // distingue une attente d'une recherche.
                return rendre(
                    ctx,
                    format!(
                        "**Pas encore.** `{}` n'a rien qui corresponde à `{}` après {} s. \
                         La commande tourne peut-être toujours : réessayez, ou lisez le journal.\n",
                        chemin.display(),
                        self.motif,
                        self.delai_s
                    ),
                );
            }
            // Dort par le jeton : l'annulation du run réveille l'attente (page
            // 12-octobre-2026-recherche/05), sous les deux exécuteurs.
            if ctx.cancellation().wait_timeout(std::time::Duration::from_millis(200)) {
                return rendre(
                    ctx,
                    format!("**Arrêté.** Le run a été annulé pendant l'attente de `{}` dans `{}`.\n", self.motif, chemin.display()),
                );
            }
        }
    }
}

// ─── Lire la fin d'un journal ────────────────────────────────────────────────

/// `tail` : la fin du journal d'une commande, ou ce qui s'y est ajouté depuis
/// le dernier regard — et si la commande a fini, avec quel code.
///
/// À côté de `wait` : `wait` attend une ligne précise, `tail` regarde où en
/// est la commande sans rien attendre.
pub struct TailNode {
    node_name: String,
    /// La poignée (`#cmd-3`) ou un chemin de journal.
    cible: String,
    lignes: usize,
    depuis_le_dernier_regard: bool,
    erreurs: bool,
}

impl TailNode {
    pub fn new(name: &str, cible: impl Into<String>) -> Self {
        Self { node_name: name.to_string(), cible: cible.into(), lignes: 50, depuis_le_dernier_regard: false, erreurs: false }
    }
    pub fn lignes(mut self, n: usize) -> Self {
        self.lignes = n.clamp(1, 10_000);
        self
    }
    pub fn depuis_le_dernier_regard(mut self, oui: bool) -> Self {
        self.depuis_le_dernier_regard = oui;
        self
    }
    /// Lire le flux d'erreurs plutôt que la sortie.
    pub fn erreurs(mut self, oui: bool) -> Self {
        self.erreurs = oui;
        self
    }
}

impl Node for TailNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "TailNode"
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::run_nodes::TailNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let poignee = self.cible.trim().trim_start_matches('#').to_string();
        let suivie = suivie(&poignee);
        let (chemin, etat) = match &suivie {
            Some(s) => {
                let p = if self.erreurs { &s.en_fond.journal_stderr } else { &s.en_fond.journal_stdout };
                let p = p.clone().ok_or("tail: cette commande n'a pas de journal")?;
                let etat = match s.en_fond.fin() {
                    None => format!("`#{poignee}` (`{}`) **tourne encore**.", s.ligne),
                    Some(f) => dire_la_fin(&poignee, &f).lines().next().unwrap_or_default().to_string(),
                };
                (p, etat)
            }
            // Un chemin : seulement nos journaux, comme `wait`.
            None => (journal_borne(&self.cible)?, String::new()),
        };
        let contenu = std::fs::read(&chemin).unwrap_or_default();
        let mut note = String::new();
        let morceau: Vec<u8> = if self.depuis_le_dernier_regard {
            let regard = suivie.as_ref().map(|s| if self.erreurs { &s.regard_err } else { &s.regard_out });
            let mut vu = regard.map(|r| *r.lock().unwrap_or_else(|p| p.into_inner())).unwrap_or(0);
            if vu > contenu.len() as u64 {
                // Le journal a tourné (anneau) : on reprend à son début, qui
                // dit ce qui est perdu.
                note = "_Le journal a tourné depuis le dernier regard : reprise à son début._\n\n".into();
                vu = 0;
            }
            if let Some(r) = regard {
                *r.lock().unwrap_or_else(|p| p.into_inner()) = contenu.len() as u64;
            } else {
                note = "_`since_last` demande une poignée : voici la fin._\n\n".into();
            }
            if regard.is_some() { contenu[vu as usize..].to_vec() } else { contenu.clone() }
        } else {
            contenu.clone()
        };
        let texte_brut = String::from_utf8_lossy(&morceau);
        let lignes: Vec<&str> = texte_brut.lines().collect();
        let n = if self.depuis_le_dernier_regard && suivie.is_some() { lignes.len().min(10_000) } else { self.lignes };
        let rendues = &lignes[lignes.len().saturating_sub(n)..];
        let mut t = String::new();
        if !etat.is_empty() {
            t.push_str(&format!("{etat}\n\n"));
        }
        t.push_str(&note);
        if rendues.is_empty() {
            t.push_str(if self.depuis_le_dernier_regard { "_Rien de neuf._\n" } else { "_Journal vide._\n" });
        } else {
            let tete = if lignes.len() > rendues.len() {
                format!("_{} dernières lignes sur {}, `{}`._\n", rendues.len(), lignes.len(), chemin.display())
            } else {
                format!("_`{}`._\n", chemin.display())
            };
            t.push_str(&tete);
            t.push_str(&format!("```\n{}\n```\n", rendues.join("\n")));
        }
        rendre(ctx, t)
    }
}

// ─── Fabriques ───────────────────────────────────────────────────────────────

use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};

/// Fabrique de [`RunCommandNode`].
pub struct RunCommandNodeFactory;

impl NodeFactory for RunCommandNodeFactory {
    // It runs a command.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Effect("command")
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let ligne = config
            .get("command")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or("RunCommandNode: 'command' est obligatoire")?;
        let mut node = RunCommandNode::new(name, ligne);
        if let Some(t) = config.get("timeout_s").and_then(|v| v.as_u64()) {
            node = node.with_delai(t);
        }
        if let Some(m) = config.get("max_output").and_then(|v| v.as_u64()) {
            node = node.with_max_sortie(m as usize);
        }
        if let Some(b) = config.get("background").and_then(|v| v.as_bool()) {
            node = node.en_fond(b);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "RunCommandNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "RunCommandNode".into(),
            description: "Exécute une ligne de commande dans la racine du projet, si la porte le permet.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam {
                    name: "command".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "La ligne à exécuter (ex. 'cargo test --lib'). Enchaînements && ; || et tuyaux acceptés ; substitutions, redirections et jokers refusés.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "timeout_s".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(60)),
                    description: "Secondes avant de tuer (plafond 1800). Au-delà, préférez la variante de fond.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "max_output".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(20_000)),
                    description: "Caractères rendus par flux. Le reste n'est pas perdu : il est dans le journal, dont le chemin est donné.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "background".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(false)),
                    description: "En fond : rend tout de suite la poignée et les journaux ; `tail` lit la suite. Sans plafond de durée, sauf timeout_s donné.".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

/// Fabrique de [`TailNode`].
pub struct TailNodeFactory;

impl NodeFactory for TailNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let cible = config
            .get("handle")
            .or_else(|| config.get("journal"))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or("TailNode: 'handle' (ou 'journal') est obligatoire")?;
        let mut node = TailNode::new(name, cible);
        if let Some(n) = config.get("lines").and_then(|v| v.as_u64()) {
            node = node.lignes(n as usize);
        }
        if let Some(b) = config.get("since_last").and_then(|v| v.as_bool()) {
            node = node.depuis_le_dernier_regard(b);
        }
        if config.get("stream").and_then(|v| v.as_str()) == Some("err") {
            node = node.erreurs(true);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "TailNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "TailNode".into(),
            description: "La fin du journal d'une commande, ou ce qui s'y est ajouté depuis le dernier regard, et son état.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam {
                    name: "handle".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "La poignée rendue par run en fond (ex. '#cmd-3'), ou un chemin de journal.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "lines".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(50)),
                    description: "Combien de dernières lignes rendre.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "since_last".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(false)),
                    description: "Seulement ce qui s'est ajouté depuis le dernier tail de cette poignée.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "stream".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("out")),
                    description: "'out' (la sortie) ou 'err' (les erreurs).".into(),
                    choices: Some(super::node_registry::Choices::fixed(["out", "err"])),
                    json_schema: None,
                },
            ],
        }
    }
}

/// Fabrique de [`WaitOutputNode`].
pub struct WaitOutputNodeFactory;

impl NodeFactory for WaitOutputNodeFactory {
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let journal = config
            .get("journal")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or("WaitOutputNode: 'journal' est obligatoire")?;
        let motif = config
            .get("pattern")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or("WaitOutputNode: 'pattern' est obligatoire")?;
        let mut node = WaitOutputNode::new(name, journal, motif);
        if let Some(t) = config.get("timeout_s").and_then(|v| v.as_u64()) {
            node = node.with_delai(t);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "WaitOutputNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "WaitOutputNode".into(),
            description: "Attend qu'un motif apparaisse dans le journal d'une commande, ou que le délai passe.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam {
                    name: "journal".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Le chemin de journal rendu par une commande précédente.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "pattern".into(),
                    param_type: ConfigParamType::String,
                    required: true,
                    default: None,
                    description: "Expression régulière cherchée ligne par ligne.".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "timeout_s".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(60)),
                    description: "Secondes d'attente avant de rendre « pas encore » (plafond 1800).".into(),
                    choices: None,
                    json_schema: None,
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_tools::{FileSource, WorkingTree, FILE_SOURCE_SERVICE};
    use crate::commande::Mode;
    use crate::dataflow::services::ServiceRegistry;
    use std::io::Write as _;
    use std::sync::Arc;

    // **Rien de dangereux ne s'exécute ici.** Les seules commandes réellement
    // lancées sont `pwd`, `ls` et `tail` — en lecture seule. Les commandes
    // destructrices n'apparaissent que dans les cas de refus, qui s'arrêtent
    // à la porte : `executer` ne prend qu'une `Autorisee`, et un refus n'en
    // produit pas.

    fn contexte(mode: Mode, racine: &std::path::Path) -> NodeContext {
        let mut services = ServiceRegistry::new();
        services.register(GARDE_SERVICE, Arc::new(Garde::new(mode)));
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(racine));
        services.register(FILE_SOURCE_SERVICE, source);
        NodeContext::with_services(Arc::new(services))
    }

    /// Le contexte que la boucle pose pour un appel d'outil : la poignée, le
    /// bus et la boîte du run, la portée du run.
    fn contexte_de_boucle(
        racine: &std::path::Path,
        bus: &crate::events::EventBus,
        boite: &str,
        portee: &Arc<crate::agent::RunScope>,
        appel: &str,
    ) -> NodeContext {
        let mut services = ServiceRegistry::new();
        services.register(GARDE_SERVICE, Arc::new(Garde::new(Mode::Auto)));
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(racine));
        services.register(FILE_SOURCE_SERVICE, source);
        services.register("tool_handle", appel.to_string());
        services.register("agent_bus", bus.clone());
        services.register("agent_inbox", boite.to_string());
        services.register("run_scope", portee.clone());
        NodeContext::with_services(Arc::new(services))
    }

    /// Les messages de la boîte, attendus jusqu'à en avoir `n` (5 s au plus).
    fn messages(rx: &mut async_broadcast::Receiver<crate::events::Event>, n: usize) -> Vec<(String, String)> {
        let mut dits = Vec::new();
        let debut = std::time::Instant::now();
        while dits.len() < n && debut.elapsed() < std::time::Duration::from_secs(5) {
            match rx.try_recv() {
                Ok(crate::events::Event::Message { from, content, .. }) => dits.push((from, content)),
                Ok(_) => {}
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(20)),
            }
        }
        dits
    }

    fn texte(ctx: &mut NodeContext) -> String {
        ctx.drain_outputs()
            .remove("result")
            .and_then(super::super::port::take_or_clone::<serde_json::Value>)
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default()
    }

    /// **Une commande en lecture seule passe et rend son résultat.** C'est la
    /// boucle que le modèle réclamait : lancer, lire, décider.
    #[test]
    fn une_commande_de_lecture_s_execute_et_rapporte() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        RunCommandNode::new("run", "pwd").execute(&mut ctx).expect("exécution");
        let t = texte(&mut ctx);
        assert!(t.contains("code 0"), "{t}");
        assert!(t.contains("`pwd`"), "{t}");
        // Le journal est nommé, pour qu'on puisse y revenir sans relancer.
        assert!(t.contains("Sortie entière"), "{t}");
    }

    #[test]
    fn une_ligne_exterieure_accordee_reprend_sans_accorder_sa_variante() {
        let domaine = tempfile::tempdir().unwrap();
        let dehors = tempfile::tempdir().unwrap();
        let cible = dehors.path().join("accord.txt");
        std::fs::write(&cible, "sortie-explicite").unwrap();
        let ligne = format!("cat {}", cible.display());
        let garde = Arc::new(Garde::new(Mode::Approbation));
        let mut services = ServiceRegistry::new();
        services.register(GARDE_SERVICE, garde.clone());
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(domaine.path()));
        services.register(FILE_SOURCE_SERVICE, source);
        let mut ctx = NodeContext::with_services(Arc::new(services));
        RunCommandNode::new("run", &ligne).execute(&mut ctx).unwrap();
        assert!(texte(&mut ctx).contains(EN_ATTENTE));
        garde.accorder_ligne(&ligne, &Contexte {
            accorde_par_l_utilisateur: true, domaine: Some(domaine.path().to_owned()),
        }).unwrap();
        RunCommandNode::new("run", &ligne).execute(&mut ctx).unwrap();
        let sortie = texte(&mut ctx);
        assert!(sortie.contains("code 0") && sortie.contains("sortie-explicite"), "{sortie}");
        RunCommandNode::new("run", format!("{ligne} {}", cible.display())).execute(&mut ctx).unwrap();
        let sortie = texte(&mut ctx);
        assert!(sortie.contains(EN_ATTENTE) && !sortie.contains("code 0"), "{sortie}");
    }

    #[test]
    #[cfg(target_os = "linux")]
    fn un_accord_de_ligne_ne_donne_pas_de_droit_noyau_hors_domaine() {
        use crate::backend_code::{build_bac_a_sable, JetonsDuBac, SandboxConfig};
        let domaine = tempfile::tempdir().unwrap();
        let dehors = tempfile::tempdir().unwrap();
        let script = dehors.path().join("lecture.py");
        let frere = dehors.path().join("frere.txt");
        // The script leaves a mark in its working directory (the domain, writable) when it runs at all: the proof that
        // a command stopped before running never ran, stronger than its absent output.
        let contenu = "import pathlib, sys\npathlib.Path('lance.txt').write_text('x')\nif len(sys.argv) > 1:\n    print(pathlib.Path(sys.argv[1]).read_text())\nelse:\n    print('SCRIPT_EXTERIEUR_LU')\n";
        std::fs::write(&script, contenu).unwrap();
        std::fs::write(&frere, "CONTENU_FRERE_NON_ACCORDE").unwrap();
        assert_eq!(std::fs::read_to_string(&script).unwrap(), contenu, "l'hôte peut lire le même inode");
        assert_eq!(std::fs::read_to_string(&frere).unwrap(), "CONTENU_FRERE_NON_ACCORDE");
        let ligne = format!("python3 {}", script.display());
        let contexte_accord = Contexte { accorde_par_l_utilisateur: true, domaine: Some(domaine.path().to_owned()) };
        for lecture_declaree in [false, true] {
            let config = SandboxConfig {
                extra_read: if lecture_declaree { vec![script.to_string_lossy().into_owned()] } else { vec![] },
                ..Default::default()
            };
            let jetons = JetonsDuBac { task_dir: domaine.path().join("tache"), repo_target: domaine.path().join("target") };
            let bac = build_bac_a_sable(&config, domaine.path(), &jetons).unwrap();
            bac.ruleset().expect("preuve Linux exige Landlock actif, aucun saut silencieux");
            assert!(!bac.lectures.contains(&dehors.path().to_owned()), "le parent n'est jamais ouvert");
            let garde = Arc::new(Garde::new(Mode::Approbation));
            garde.accorder_ligne(&ligne, &contexte_accord).unwrap();
            let mut services = ServiceRegistry::new();
            services.register(GARDE_SERVICE, garde.clone());
            services.register(BAC_A_SABLE_SERVICE, Arc::new(bac));
            let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(domaine.path()));
            services.register(FILE_SOURCE_SERVICE, source);
            let mut ctx = NodeContext::with_services(Arc::new(services));
            // Since RootGrants (lot B, 21 November 2026), a path outside the sandbox's roots stops the command before it
            // runs, as an open_root request (OPEN_ROOT_MARKER): the line granted by a human still gives no kernel
            // right, and the file is still not read; the refusal only comes earlier than the kernel's.
            let arrete = |r: Result<(), String>| r.err().is_some_and(|e| e.starts_with(OPEN_ROOT_MARKER));
            if !lecture_declaree {
                let r = RunCommandNode::new("run", &ligne).execute(&mut ctx);
                assert!(arrete(r.clone()), "a path outside the roots is not stopped as open_root: {r:?}");
                let sortie = texte(&mut ctx);
                assert!(!sortie.contains("SCRIPT_EXTERIEUR_LU") && !sortie.contains("code 0"), "the line granted by a human ran outside the domain: {sortie}");
                assert!(!domaine.path().join("lance.txt").exists(), "the line granted by a human ran: the script left its mark");
                // **The second barrier, the kernel's**: a path the command computes itself passes the check before
                // running (the command line names only a script in the domain); the command runs (its mark), Landlock
                // refuses the read, and the content stays out of the output.
                let calcule = domaine.path().join("calcule.py");
                std::fs::write(&calcule, format!("import pathlib\npathlib.Path('lance.txt').write_text('x')\nprint(pathlib.Path({:?}).read_text())\n", frere.display().to_string())).unwrap();
                let ligne_calculee = "python3 calcule.py".to_string();
                garde.accorder_ligne(&ligne_calculee, &contexte_accord).unwrap();
                RunCommandNode::new("run", &ligne_calculee).execute(&mut ctx).unwrap();
                let sortie = texte(&mut ctx);
                assert!(domaine.path().join("lance.txt").exists(), "the command computing its path did not run: {sortie}");
                assert!(sortie.contains("Permission denied") && !sortie.contains("CONTENU_FRERE_NON_ACCORDE"), "the kernel does not refuse a path the command computes: {sortie}");
                std::fs::remove_file(domaine.path().join("lance.txt")).unwrap();
            } else {
                RunCommandNode::new("run", &ligne).execute(&mut ctx).unwrap();
                let sortie = texte(&mut ctx);
                assert!(sortie.contains("code 0") && sortie.contains("SCRIPT_EXTERIEUR_LU"), "seule différence : extra_read du fichier : {sortie}");
                assert!(domaine.path().join("lance.txt").exists(), "the script read through extra_read left no mark: the mark proves nothing");
                std::fs::remove_file(domaine.path().join("lance.txt")).unwrap();
                let variante = format!("{ligne} {}", frere.display());
                assert!(arrete(RunCommandNode::new("run", &variante).execute(&mut ctx)), "pas d'accord implicite de variante");
                garde.accorder_ligne(&variante, &contexte_accord).unwrap();
                let r = RunCommandNode::new("run", &variante).execute(&mut ctx);
                assert!(arrete(r.clone()), "extra_read ne donne pas le parent : {r:?}");
                assert!(!texte(&mut ctx).contains("CONTENU_FRERE_NON_ACCORDE"), "extra_read ne donne pas le parent");
                assert!(!domaine.path().join("lance.txt").exists(), "the variant ran: the script left its mark");
            }
        }
    }

    /// **Un refus est un résultat, pas une erreur.** Le graphe ne s'arrête pas,
    /// et l'agent apprend *ce qui* a bloqué — sans quoi il relancerait.
    #[test]
    fn une_commande_destructrice_est_refusee_sans_rien_executer() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        RunCommandNode::new("run", "pwd && rm -rf /")
            .execute(&mut ctx)
            .expect("un refus n'est pas une erreur de nœud");
        let t = texte(&mut ctx);
        assert!(t.contains("refusée") || t.contains("attente"), "{t}");
        assert!(t.contains("rm"), "le refus doit nommer le coupable : {t}");
        assert!(!t.contains("code 0"), "rien ne doit s'être exécuté : {t}");
    }

    /// Ce qu'on n'a pas su réduire est refusé avec sa raison.
    #[test]
    fn une_ligne_non_reductible_est_refusee_avec_sa_raison() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        RunCommandNode::new("run", "cat $(cat cible)").execute(&mut ctx).unwrap();
        let t = texte(&mut ctx);
        assert!(t.contains("substitution"), "{t}");
    }

    /// **Sans porte, rien.** Un montage qui oublie le service ne doit pas se
    /// transformer en exécution libre : c'est une erreur franche.
    #[test]
    fn sans_garde_aucune_execution() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut services = ServiceRegistry::new();
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(dossier.path()));
        services.register(FILE_SOURCE_SERVICE, source);
        let mut ctx = NodeContext::with_services(Arc::new(services));
        let e = RunCommandNode::new("run", "pwd").execute(&mut ctx).expect_err("pas de porte");
        assert!(e.contains("garde"), "{e}");
    }

    /// **On n'attend que sur ses propres journaux.** Le reste du dossier
    /// temporaire appartient aux autres programmes de la machine.
    #[test]
    fn on_n_attend_pas_sur_un_fichier_qui_n_est_pas_a_nous() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let etranger = dossier.path().join("pas-a-nous.log");
        std::fs::write(&etranger, "peu importe").unwrap();
        let e = WaitOutputNode::new("wait", etranger.to_string_lossy(), "x")
            .execute(&mut ctx)
            .expect_err("hors de nos journaux");
        assert!(e.contains("journal de commande"), "{e}");
    }

    /// **Un `..` dans le chemin est un mensonge sur la destination.** Le texte
    /// commence sous nos journaux, la cible est ailleurs : on refuse avant de
    /// lire quoi que ce soit.
    #[test]
    fn on_n_attend_pas_a_travers_des_points_points() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        // Un fichier à nous, hors du dossier des journaux, atteint en le
        // traversant : même contrôlé, il doit rester hors de portée.
        let secret = dossier.path().join("secret.out");
        std::fs::write(&secret, "fini\n").unwrap();
        let traverse = dossier_journaux().join("essai-traverse").join("..").join("..").join(
            secret.strip_prefix(std::env::temp_dir()).expect("sous temp_dir"),
        );
        let e = WaitOutputNode::new("wait", traverse.to_string_lossy(), "fini")
            .with_delai(1)
            .execute(&mut ctx)
            .expect_err("une traversée n'est pas un journal");
        assert!(e.contains("journal de commande"), "{e}");
    }

    /// **Un lien symbolique sous le dossier peut pointer dehors.** Le texte du
    /// chemin reste sous nos journaux, le disque dit autre chose : c'est le
    /// disque qui compte.
    #[cfg(unix)]
    #[test]
    fn on_n_attend_pas_a_travers_un_lien_qui_sort() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let secret = dossier.path().join("secret.out");
        std::fs::write(&secret, "fini\n").unwrap();
        let repaire = dossier_journaux().join("essai-lien");
        std::fs::create_dir_all(&repaire).unwrap();
        let lien = repaire.join("sortie");
        let _ = std::fs::remove_file(&lien);
        std::os::unix::fs::symlink(dossier.path(), &lien).unwrap();
        let e = WaitOutputNode::new("wait", lien.join("secret.out").to_string_lossy(), "fini")
            .with_delai(1)
            .execute(&mut ctx)
            .expect_err("un lien qui sort n'est pas un journal");
        assert!(e.contains("journal de commande"), "{e}");
        let _ = std::fs::remove_dir_all(&repaire);
    }

    /// **`timeout_s=0` reads without waiting** (5 Dec 2026: the tool's description says so, and the node clamped it to
    /// 1 s): the journal is read once, and « pas encore » comes at once.
    #[test]
    fn une_attente_a_zero_lit_sans_attendre() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let journal = dossier_journaux().join("essai").join("zero.out");
        std::fs::create_dir_all(journal.parent().unwrap()).unwrap();
        std::fs::write(&journal, "une ligne sans rapport\n").unwrap();
        let debut = std::time::Instant::now();
        WaitOutputNode::new("wait", journal.to_string_lossy(), "introuvable")
            .with_delai(0)
            .execute(&mut ctx)
            .expect("une lecture sans attente n'est pas une erreur");
        let duree = debut.elapsed();
        let t = texte(&mut ctx);
        assert!(t.contains("Pas encore") && duree < std::time::Duration::from_millis(500), "lu sans attendre ({duree:?}) : {t}");
        let _ = std::fs::remove_file(&journal);
    }

    /// **« Pas encore » n'est pas « non ».** C'est ce qui distingue une attente
    /// d'une recherche : la commande tourne peut-être toujours.
    #[test]
    fn une_attente_qui_expire_dit_pas_encore() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let journal = dossier_journaux().join("essai").join("rien.out");
        std::fs::create_dir_all(journal.parent().unwrap()).unwrap();
        std::fs::write(&journal, "une ligne sans rapport\n").unwrap();
        WaitOutputNode::new("wait", journal.to_string_lossy(), "introuvable")
            .with_delai(1)
            .execute(&mut ctx)
            .expect("une attente qui expire n'est pas une erreur");
        let t = texte(&mut ctx);
        assert!(t.contains("Pas encore"), "{t}");
        let _ = std::fs::remove_file(&journal);
    }

    // ── En fond, et `tail` (10 octobre 2026) ────────────────────────────

    /// Les lignes du journal rendues par `tail` : celles du bloc de code,
    /// sans la tête qui cite la commande et son chemin.
    fn lignes_du_bloc(t: &str) -> Vec<&str> {
        let Some(debut) = t.find("```\n") else { return Vec::new() };
        let corps = &t[debut + 4..];
        corps[..corps.find("\n```").unwrap_or(corps.len())].lines().collect()
    }

    fn poignee_de(t: &str) -> String {
        let i = t.find("**En fond** : `#").expect("une poignée") + "**En fond** : `".len();
        t[i..].split('`').next().unwrap().to_string()
    }

    /// **`run` en fond rend tout de suite la poignée et des journaux qui
    /// existent ; `tail` lit les dernières lignes, puis seulement le neuf.**
    /// La commande est `tail -f` sur un fichier qu'on fait grandir : elle ne
    /// finit jamais d'elle-même, et la garde la laisse passer.
    #[test]
    fn en_fond_la_main_tout_de_suite_puis_tail_lit_le_neuf() {
        // Le nom du dossier porte les lignes cherchées : le rendu cite la
        // commande, donc le chemin, et une recherche de sous-chaîne y
        // trouvait `l4` dans `/tmp/.tmpYl4dqn` (le rouge du 19 octobre).
        // On juge les lignes du bloc rendu, jamais le texte entier.
        let dossier = tempfile::Builder::new().prefix("l1l2l4l5-").tempdir().expect("tempdir");
        let suivi = dossier.path().join("suivi.log");
        std::fs::write(&suivi, "l1\nl2\nl3\nl4\n").unwrap();
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let t0 = std::time::Instant::now();
        RunCommandNode::new("run", format!("tail -f -n +1 {}", suivi.display()))
            .en_fond(true)
            .execute(&mut ctx)
            .expect("lancée");
        assert!(t0.elapsed() < std::time::Duration::from_secs(1), "la main tout de suite : {:?}", t0.elapsed());
        let t = texte(&mut ctx);
        assert!(t.contains("**En fond**"), "{t}");
        let p = poignee_de(&t);
        // Attendre que la commande ait recopié les quatre lignes.
        let lire = |ctx: &mut NodeContext, node: TailNode| {
            let mut node = node;
            node.execute(ctx).expect("tail");
            texte(ctx)
        };
        let debut = std::time::Instant::now();
        loop {
            let t = lire(&mut ctx, TailNode::new("tail", &p).lignes(3));
            if lignes_du_bloc(&t).contains(&"l4") {
                assert_eq!(lignes_du_bloc(&t), ["l2", "l3", "l4"], "les trois dernières : {t}");
                assert!(t.contains("tourne encore"), "{t}");
                break;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "rien recopié : {t}");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let t = lire(&mut ctx, TailNode::new("tail", &p).depuis_le_dernier_regard(true));
        assert_eq!(lignes_du_bloc(&t), ["l1", "l2", "l3", "l4"], "le premier regard rend tout : {t}");
        let t = lire(&mut ctx, TailNode::new("tail", &p).depuis_le_dernier_regard(true));
        assert!(t.contains("Rien de neuf"), "{t}");
        std::fs::OpenOptions::new().append(true).open(&suivi).unwrap().write_all(b"l5\n").unwrap();
        let debut = std::time::Instant::now();
        loop {
            let t = lire(&mut ctx, TailNode::new("tail", &p).depuis_le_dernier_regard(true));
            if lignes_du_bloc(&t).contains(&"l5") {
                assert_eq!(lignes_du_bloc(&t), ["l5"], "seulement le neuf : {t}");
                break;
            }
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "l5 n'arrive pas : {t}");
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(tuer_en_fond(&p, std::time::Duration::from_secs(2)), "la poignée est connue");
        let t = lire(&mut ctx, TailNode::new("tail", &p).lignes(1));
        assert!(t.contains("a fini") && t.contains("tuée"), "{t}");
    }

    /// **La fin arrive dans la boîte**, sous la poignée de l'appel, avec son
    /// code : 0, puis 2, puis tuée.
    #[test]
    fn la_fin_arrive_dans_la_boite_avec_son_code() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let suivi = dossier.path().join("suivi.log");
        std::fs::write(&suivi, "l1\n").unwrap();
        let bus = crate::events::EventBus::new(64);
        let boite = "run-boite";
        let mut rx = bus.subscribe(&crate::events::inbox_topic(boite));
        let portee = Arc::new(crate::agent::RunScope::default());
        let lancer = |appel: &str, ligne: String| {
            let mut ctx = contexte_de_boucle(dossier.path(), &bus, boite, &portee, appel);
            RunCommandNode::new("run", ligne).en_fond(true).execute(&mut ctx).expect("lancée");
            poignee_de(&texte(&mut ctx))
        };
        let ok = lancer("#essai-boite-1", "ls".into());
        assert_eq!(ok, "#essai-boite-1", "la poignée est celle de l'appel");
        let dits = messages(&mut rx, 1);
        assert!(dits.len() == 1 && dits[0].0 == "#essai-boite-1" && dits[0].1.contains("code 0"), "{dits:?}");
        lancer("#essai-boite-2", "ls n-existe-pas-du-tout".into());
        let dits = messages(&mut rx, 1);
        assert!(dits.len() == 1 && dits[0].1.contains("code 2"), "{dits:?}");
        let long = lancer("#essai-boite-3", format!("tail -f {}", suivi.display()));
        assert!(tuer_en_fond(&long, std::time::Duration::from_secs(2)));
        let dits = messages(&mut rx, 1);
        assert!(dits.len() == 1 && dits[0].1.contains("tuée") && !dits[0].1.contains("fin du run"), "{dits:?}");
    }

    /// **Le run fini tue la commande** : la portée vidée l'arrête, son
    /// processus n'existe plus, et la boîte reçoit « tuée à la fin du run ».
    #[test]
    fn la_portee_videe_tue_la_commande_et_le_dit() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let suivi = dossier.path().join("suivi.log");
        std::fs::write(&suivi, "l1\n").unwrap();
        let bus = crate::events::EventBus::new(64);
        let boite = "run-portee";
        let mut rx = bus.subscribe(&crate::events::inbox_topic(boite));
        let portee = Arc::new(crate::agent::RunScope::default());
        let mut ctx = contexte_de_boucle(dossier.path(), &bus, boite, &portee, "#essai-portee-1");
        RunCommandNode::new("run", format!("tail -f {}", suivi.display())).en_fond(true).execute(&mut ctx).unwrap();
        let t = texte(&mut ctx);
        let pid: u32 = t.split("(pid ").nth(1).and_then(|r| r.split(')').next()).and_then(|p| p.parse().ok()).expect("le pid");
        assert!(messages(&mut rx, 1).is_empty(), "elle tourne : rien dans la boîte");
        let t0 = std::time::Instant::now();
        portee.vider();
        println!("▸ portée vidée en {:?}", t0.elapsed());
        let dits = messages(&mut rx, 1);
        assert!(dits.len() == 1 && dits[0].1.contains("tuée à la fin du run"), "{dits:?}");
        let vivant = std::process::Command::new("kill").args(["-0", &pid.to_string()]).status().unwrap().success();
        assert!(!vivant, "le processus {pid} est mort");
        portee.vider();
        assert!(messages(&mut rx, 1).is_empty(), "une seconde vidange ne redit rien");
    }

    /// **Un run qui finit pendant que la commande démarre** : la portée est
    /// déjà vidée quand la commande y enregistre sa mort ; la fermeture joue
    /// aussitôt (portée scellée, session recherche), le processus ne survit
    /// pas au run, et la boîte reçoit quand même « tuée à la fin du run ».
    #[test]
    fn une_commande_lancee_apres_la_fin_du_run_est_tuee_aussitot() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let suivi = dossier.path().join("suivi.log");
        std::fs::write(&suivi, "l1\n").unwrap();
        let bus = crate::events::EventBus::new(64);
        let boite = "run-tard";
        let mut rx = bus.subscribe(&crate::events::inbox_topic(boite));
        let portee = Arc::new(crate::agent::RunScope::default());
        portee.vider();
        let mut ctx = contexte_de_boucle(dossier.path(), &bus, boite, &portee, "#essai-tard-1");
        RunCommandNode::new("run", format!("tail -f {}", suivi.display())).en_fond(true).execute(&mut ctx).unwrap();
        let t = texte(&mut ctx);
        let pid: u32 = t.split("(pid ").nth(1).and_then(|r| r.split(')').next()).and_then(|p| p.parse().ok()).expect("le pid");
        let dits = messages(&mut rx, 1);
        assert!(dits.len() == 1 && dits[0].1.contains("tuée à la fin du run"), "{dits:?}");
        let vivant = std::process::Command::new("kill").args(["-0", &pid.to_string()]).status().unwrap().success();
        assert!(!vivant, "le processus {pid} n'a pas survécu au run");
    }

    /// **Deux commandes du même programme dans le même run** : deux poignées,
    /// deux journaux, deux fins livrées. Une poignée déjà prise reçoit un
    /// suffixe.
    #[test]
    fn deux_commandes_du_meme_programme_ont_deux_journaux_et_deux_fins() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let bus = crate::events::EventBus::new(64);
        let boite = "run-deux";
        let mut rx = bus.subscribe(&crate::events::inbox_topic(boite));
        let portee = Arc::new(crate::agent::RunScope::default());
        let mut journaux = Vec::new();
        let mut poignees = Vec::new();
        for appel in ["#essai-deux-1", "#essai-deux-2", "#essai-deux-1"] {
            let mut ctx = contexte_de_boucle(dossier.path(), &bus, boite, &portee, appel);
            RunCommandNode::new("run", "ls").en_fond(true).execute(&mut ctx).unwrap();
            let t = texte(&mut ctx);
            poignees.push(poignee_de(&t).trim_start_matches('#').to_string());
            let sortie = t.split("- sortie : `").nth(1).and_then(|r| r.split('`').next()).unwrap_or_default().to_string();
            journaux.push(sortie);
        }
        assert_eq!(&poignees[..2], ["essai-deux-1", "essai-deux-2"]);
        assert!(poignees[2].starts_with("essai-deux-1-"), "la poignée reprise reçoit un suffixe : {poignees:?}");
        let distincts: std::collections::HashSet<&String> = journaux.iter().collect();
        assert_eq!(distincts.len(), 3, "trois journaux : {journaux:?}");
        let dits = messages(&mut rx, 3);
        let de: std::collections::HashSet<String> = dits.iter().map(|(f, _)| f.trim_start_matches('#').to_string()).collect();
        assert_eq!(de, poignees.iter().cloned().collect(), "les trois fins livrées : {dits:?}");
    }

    /// **`tail` dit la fin et son code.**
    #[test]
    fn tail_dit_la_fin_et_son_code() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        RunCommandNode::new("run", "ls n-existe-pas-du-tout").en_fond(true).execute(&mut ctx).unwrap();
        let p = poignee_de(&texte(&mut ctx));
        let debut = std::time::Instant::now();
        while fin_en_fond(&p).is_none() {
            assert!(debut.elapsed() < std::time::Duration::from_secs(5), "pas de fin");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        TailNode::new("tail", &p).erreurs(true).execute(&mut ctx).unwrap();
        let t = texte(&mut ctx);
        assert!(t.contains("a fini") && t.contains("code 2"), "{t}");
        assert!(t.contains("n-existe-pas-du-tout"), "le message d'erreur de ls : {t}");
    }

    /// En fond, un enchaînement est refusé avec sa raison : une seule commande.
    #[test]
    fn en_fond_un_enchainement_est_refuse_avec_sa_raison() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        RunCommandNode::new("run", "pwd && pwd").en_fond(true).execute(&mut ctx).unwrap();
        let t = texte(&mut ctx);
        assert!(t.contains("refusée en fond") && t.contains("une seule commande"), "{t}");
    }

    /// **`tail` ne lit que nos journaux.**
    #[test]
    fn tail_ne_lit_pas_un_fichier_qui_n_est_pas_a_nous() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let etranger = dossier.path().join("pas-a-nous.log");
        std::fs::write(&etranger, "secret").unwrap();
        let e = TailNode::new("tail", etranger.to_string_lossy()).execute(&mut ctx).expect_err("hors de nos journaux");
        assert!(e.contains("journal de commande"), "{e}");
    }

    #[test]
    fn une_attente_trouve_ce_qui_est_deja_la() {
        let dossier = tempfile::tempdir().expect("tempdir");
        let mut ctx = contexte(Mode::Auto, dossier.path());
        let journal = dossier_journaux().join("essai2").join("plein.out");
        std::fs::create_dir_all(journal.parent().unwrap()).unwrap();
        std::fs::write(&journal, "démarrage\nListening on 7878\n").unwrap();
        WaitOutputNode::new("wait", journal.to_string_lossy(), "Listening on \\d+")
            .with_delai(5)
            .execute(&mut ctx)
            .expect("trouvé");
        let t = texte(&mut ctx);
        assert!(t.contains("Trouvé"), "{t}");
        assert!(t.contains("7878"), "{t}");
        let _ = std::fs::remove_file(&journal);
    }
}

/// Witnesses: a task's own tree is never a protected path for its commands (22 Nov 2026).
#[cfg(test)]
#[path = "run_nodes_task_root_tests.rs"]
mod task_root_tests;
