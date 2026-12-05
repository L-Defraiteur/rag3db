//! « Indexer ce dépôt », côté outils : `EstimateNode` — dire ce que ça va
//! coûter avant d'indexer — et `IndexNode` — indexer en fond, et rendre un
//! reçu.
//!
//! # Le reçu est un journal
//!
//! `index` ne porte pas l'indexation dans un tour de parole : il la lance et
//! rend le chemin d'un journal, au même contrat que ceux de `run_bg`
//! (`run_nodes::dossier_journaux`). L'avancement s'y écrit en lignes ; `wait`
//! les attrape par son motif, et avec `timeout_s=0` les lit sans attendre. La
//! dernière ligne est [`DONE_LINE`], ou commence par [`FAILED_PREFIX`] ou [`STOPPED_PREFIX`].
//!
//! # Ce que l'avancement dit, et ce qu'il ne promet pas
//!
//! Deux temps : le plein texte d'abord (`sync_source` en exigeant
//! `RECHERCHE_TEXTE`), les vecteurs ensuite, par passes. Mesuré le 3 octobre
//! 2026, le premier temps **croît plus vite que la taille** du dépôt —
//! l'insertion des relations par le moteur — : 17 s pour 122 fichiers, 30 min
//! pour 6 735. Le journal dit donc où l'on en est en fichiers, pas un temps
//! restant qu'il ne saurait pas tenir. Pour les vecteurs, le reste se dit en
//! temps : le débit est mesuré.
//!
//! Pendant le premier temps, le catalogue est tenu par la synchronisation ;
//! pendant le second, il est rendu entre deux passes, et une recherche par
//! mots passe.
//!
//! Le nœud ne fait que réunir ce que le service lui donne — la source de
//! fichiers, le catalogue — et appeler [`crate::estimate`]. Il **ne lit aucun
//! fichier pour compter** : des noms et des tailles. Il n'en lit quelques-uns
//! que pour sonder le débit de l'embarqueur, la première fois, quand le
//! catalogue n'en a pas encore noté.

use super::record_nodes::EmbedWatch;
use std::sync::{Arc, Mutex};

use super::node::{Node, NodeContext};
use super::node_registry::{Choices, ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType, PortValue};
use crate::catalog::Catalog;
use crate::code_tools::{source_service, FileSource, ToolFormat, WorkingTree};
use crate::estimate::{code_policy, estimate_here, source_files, working_tree_files, Estimate, Kept, Rate};
use crate::generated::{GeneratedPolicy, GENERATED_POLICY_SERVICE};

/// Combien de morceaux la sonde embarque, et leur taille en caractères.
const PROBE_SAMPLES: usize = 64;
const PROBE_CHARS: usize = 1_200;

/// `estimate` : ce que la source contient, le modèle du premier index et
/// pourquoi, la durée prévue des vecteurs, et si `index` demandera une
/// confirmation. **Output** `result` (PortType::Map). Services :
/// `file_source` (requis), `catalog` (pour le débit ; sans lui, pas de durée).
pub struct EstimateNode {
    node_name: String,
    probe: bool,
    format: ToolFormat,
}

impl EstimateNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), probe: true, format: ToolFormat::Markdown }
    }
    /// Sonder le débit quand le catalogue n'en a pas noté (défaut : oui).
    pub fn with_probe(mut self, probe: bool) -> Self {
        self.probe = probe;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

/// La politique des fichiers générés que le backend a rangée en service
/// (`workspace.generated` du manifeste) ; sans elle, les défauts.
fn generated_policy(ctx: &NodeContext) -> GeneratedPolicy {
    ctx.service::<GeneratedPolicy>(GENERATED_POLICY_SERVICE).cloned().unwrap_or_default()
}

/// Les noms et les tailles de la source. Un dossier se liste sans rien lire,
/// exclusions comprises ; une autre source se lit — elle ne sait pas dire une
/// taille autrement.
fn files_of(source: &dyn FileSource) -> Result<(Vec<(String, u64)>, Vec<(String, &'static str)>), String> {
    match crate::workspace_path::worktree_root(&source.cursor()) {
        Some(root) => working_tree_files(&WorkingTree::new(root)),
        None => Ok((source_files(source)?, Vec::new())),
    }
}

/// Des morceaux pris dans les premiers fichiers retenus : la matière de la sonde.
fn probe_samples(source: &dyn FileSource, files: &[(String, u64)], policy: &dyn Fn(&str, u64) -> Kept) -> Vec<String> {
    let mut samples = Vec::new();
    for (path, bytes) in files {
        if samples.len() >= PROBE_SAMPLES {
            break;
        }
        if !matches!(policy(path, *bytes), Kept::Yes(_)) {
            continue;
        }
        let Ok(Some(content)) = source.read(path) else { continue };
        let chars: Vec<char> = content.chars().collect();
        samples.extend(chars.chunks(PROBE_CHARS).take(PROBE_SAMPLES - samples.len()).map(|c| c.iter().collect::<String>()));
    }
    samples
}

impl Node for EstimateNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "EstimateNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "probe": self.probe })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&EstimateNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("EstimateNode: 'file_source' service not found")?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned();
        let estimate =
            estimate_of(source.as_ref(), catalog.as_ref(), self.probe, &generated_policy(ctx), declared_model(ctx).as_deref()).map_err(|e| format!("EstimateNode: {e}"))?;
        ctx.metric("files", estimate.survey.files as f64);
        ctx.metric("bytes", estimate.survey.bytes as f64);
        ctx.metric("skipped", estimate.survey.skipped_files() as f64);
        if let Some(s) = estimate.vectors_seconds {
            ctx.metric("vectors_seconds", s as f64);
        }
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(estimate.text()),
            ToolFormat::Json => serde_json::to_value(&estimate).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

/// Le modèle d'embarquement déclaré au manifeste, que le backend pose en
/// service.
fn declared_model(ctx: &NodeContext) -> Option<String> {
    ctx.service::<String>(crate::embedding_choice::DECLARED_MODEL_SERVICE).cloned()
}

/// L'estimation d'une source, pour les deux nœuds. Le débit est celui que le
/// catalogue a noté, sinon une sonde — notée à son tour, pour que
/// l'estimation suivante ne la refasse pas. Sans catalogue : pas de durée.
fn estimate_of(
    source: &dyn FileSource,
    catalog: Option<&Arc<Mutex<Catalog>>>,
    probe: bool,
    generated: &GeneratedPolicy,
    declared: Option<&str>,
) -> Result<Estimate, String> {
    let (files, excluded) = files_of(source)?;
    // Les générés sortent de la politique avec leur raison et leur poids :
    // ni comptés, ni sondés, ni indexés ensuite.
    let generated = crate::estimate::generated_among(source, &files, generated, code_policy);
    let policy = |path: &str, bytes: u64| match generated.get(path) {
        Some(reason) => Kept::No(reason),
        None => code_policy(path, bytes),
    };
    let (rate, remote) = match catalog {
        None => (None, false),
        Some(catalog) => {
            let guard = catalog.lock().unwrap();
            let rate = match guard.known_embedding_rate().map_err(|e| e.to_string())? {
                Some(rate) => Some(rate),
                None if probe => guard.probe_embedding_rate(&probe_samples(source, &files, &policy)).map_err(|e| format!("sonde : {e}"))?,
                None => None,
            };
            (rate, guard.embedder_is_remote())
        }
    };
    // **A base already indexed: only what changes counts** (ticket of 15 November 2026): the files whose
    // indexed fingerprint differs from the disk, and the vectors already owed. Unchanged files cost nothing.
    let reindexing = match catalog {
        Some(catalog) => reindexing_of(source, &files, catalog)?,
        None => None,
    };
    let estimate = match reindexing {
        Some((changed, r)) => crate::estimate::estimate_reindexing_here(&changed, &excluded, policy, rate, remote, declared, r),
        None => estimate_here(&files, &excluded, policy, rate, remote, declared),
    };
    // Le tampon de la base ouverte, quand elle le dit : celui-là, manifeste
    // compris, est le vrai.
    let pool = catalog.and_then(|c| c.lock().ok().and_then(|g| g.conn().buffer_pool()));
    Ok(match pool {
        Some(choice) => {
            let (bytes, source) = crate::estimate::buffer_pool_of(choice);
            estimate.with_buffer(bytes, source)
        }
        None => estimate,
    })
}

/// **What a reindexing will do**, read from the base: `None` for a source not indexed yet (a first index), or
/// after a bulk pass cut short (every file goes through again). Otherwise the changed files, by the same
/// fingerprint as the sync (content and version of the analysis), and the debt at the base's average chunk.
fn reindexing_of(
    source: &dyn FileSource,
    files: &[(String, u64)],
    catalog: &Arc<Mutex<Catalog>>,
) -> Result<Option<(Vec<(String, u64)>, crate::estimate::Reindexing)>, String> {
    let Some((first, _)) = files.first() else { return Ok(None) };
    let (source_id, _) = crate::code_tools::indexed_name(source, first);
    let guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
    if guard.generations.is_none() || crate::code_sync::bulk_pass_interrupted(&guard, &source_id)? {
        return Ok(None);
    }
    let fingerprints = crate::code_sync::indexed_fingerprints(&guard, &source_id)?;
    if fingerprints.is_empty() {
        return Ok(None);
    }
    let version = guard.version_de_l_analyse.clone();
    let progress = guard.index_progress().map_err(|e| e.to_string())?;
    drop(guard);
    let mut changed = Vec::new();
    for (path, bytes) in files {
        let indexed = crate::code_tools::indexed_name(source, path).1;
        let same = match (fingerprints.get(&indexed), source.read(path)?) {
            (Some((hash, analysis)), Some(content)) => *hash == crate::hash::content_hash(&content) && *analysis == version,
            _ => false,
        };
        if !same {
            changed.push((path.clone(), *bytes));
        }
    }
    let total: u64 = files.iter().map(|(_, b)| *b).sum();
    let debt_chunks = progress.dense_missing();
    let debt_bytes = debt_chunks as u64 * total / progress.chunks().max(1) as u64;
    let r = crate::estimate::Reindexing { changed_files: changed.len(), unchanged_files: files.len() - changed.len(), debt_chunks, debt_bytes };
    Ok(Some((changed, r)))
}

pub struct EstimateNodeFactory;

impl NodeFactory for EstimateNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let mut node = EstimateNode::new(name);
        if let Some(p) = config.get("probe").and_then(|v| v.as_bool()) {
            node = node.with_probe(p);
        }
        if let Some(f) = config.get("format").and_then(|v| v.as_str()) {
            node = node.with_format(ToolFormat::parse(f).map_err(|e| format!("EstimateNode: {e}"))?);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "EstimateNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "EstimateNode".into(),
            description: "Estimates what indexing the file source will cost: files kept and skipped (with reasons), first-index model and why, predicted vector time, and whether indexing will ask for confirmation. Writes nothing.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam {
                    name: "probe".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(true)),
                    description: "Sonder le débit de l'embarqueur (une à deux secondes) quand aucun n'est noté ; sans sonde ni débit noté, la durée est dite inconnue".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "format".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("markdown")),
                    description: "markdown (compact, pour le modèle) | json (structuré)".into(),
                    choices: Some(Choices::fixed(["markdown", "json"])),
                    json_schema: None,
                },
            ],
        }
    }
}

// ─── IndexNode ───────────────────────────────────────────────────────────────

/// La dernière ligne d'un journal d'indexation qui a abouti. C'est le motif
/// que `wait` attend ; il ne change pas.
pub const DONE_LINE: &str = "indexation terminée";

/// **Ce que vit cette indexation, dit dans la réponse** (11 octobre 2026,
/// ticket « l'indexation est un enfant du serveur MCP et meurt avec lui »).
/// Elle est un fil de ce processus. Un serveur qui se ferme proprement
/// l'arrête au prochain paquet validé, et la relancer reprend là (marche 0
/// de la forme C). Un serveur tué laisse la session ouverte, et la relance
/// est refusée sans `takeover` (ticket « reprise après arrêt exige
/// takeover »). Le dire, plutôt que laisser croire que le travail continue
/// sans nous.
pub const VIE_DE_L_INDEXATION: &str = "Elle tourne dans ce serveur : s'il se ferme (session ou tube fermés), elle s'arrête \
     au prochain paquet validé, et relancer index reprend là. Un serveur tué (plantage, SIGKILL) la laisse en plan, \
     et relancer index est alors refusé (la session de synchronisation laissée ouverte doit être reprise ; défaut \
     connu, ticket « reprise après arrêt exige takeover »).";
/// Le début de la dernière ligne d'un journal d'indexation qui a échoué.
pub const FAILED_PREFIX: &str = "indexation échouée";
/// Le début de la dernière ligne d'un journal d'indexation arrêtée
/// proprement entre deux paquets : relancer `index` reprend là.
pub const STOPPED_PREFIX: &str = "indexation arrêtée";

/// Les indexations de fond s'inscrivent au registre des fils du catalogue
/// ([`crate::catalog_threads`]) : un backend qui se ferme arrête les siennes au
/// prochain paquet et les attend avant de fermer sa base, avec ses autres fils
/// (le rebâti du plein texte), sans toucher à ceux des autres catalogues du
/// processus (des tests en parallèle, plusieurs backends sous `serve`, le démon).
fn est_un_index(k: &crate::catalog_threads::ThreadKind) -> bool {
    matches!(k, crate::catalog_threads::ThreadKind::Index(_))
}

/// Combien d'indexations de ce catalogue tournent encore : l'hôte du démon
/// refuse de fermer un backend qui en a une, en le nommant. Un rebâti du plein
/// texte n'est pas une indexation.
pub fn indexings_running(catalog: &Arc<Mutex<Catalog>>) -> usize {
    crate::catalog_threads::running(catalog, est_un_index)
}

/// **The repass of the analysis in progress, said** (c7, 22 November 2026): while the latest index of this catalogue
/// rewrites files analysed under another version, the line the index's state and a search's answer carry; `None`
/// otherwise. Read outside the catalogue's lock, which the pass holds.
pub fn analysis_repass_line(catalog: &Arc<Mutex<Catalog>>) -> Option<String> {
    let watch = embed_watch_of(catalog)?;
    let (passes, total) = (*watch.analysis_repass.lock().unwrap_or_else(|e| e.into_inner()))?;
    Some(format!("Index : repasse de l'analyse en cours : {passes}/{total} fichiers — la réponse porte sur l'analyse d'avant."))
}

/// **Le suivi de la dernière indexation de ce catalogue** : le lot qu'elle
/// embarque en ce moment, les morceaux restés sans réponse, les échecs. Lu
/// sans le verrou du catalogue, que la passe tient : c'est ce que l'état de
/// l'index dit pendant une passe.
pub fn embed_watch_of(catalog: &Arc<Mutex<Catalog>>) -> Option<Arc<EmbedWatch>> {
    match crate::catalog_threads::latest(catalog, est_un_index)? {
        crate::catalog_threads::ThreadKind::Index(w) => Some(w),
        _ => None,
    }
}

/// **Arrêter les fils de fond de ce catalogue** — ses indexations au prochain
/// paquet validé (ou à la prochaine passe de vecteurs), son rebâti du plein
/// texte au prochain lot —, et attendre leur fil. Rend combien tournaient
/// encore. À appeler hors du runtime asynchrone et sans tenir le verrou du
/// catalogue : l'attente bloque le fil appelant, et le fil d'indexation tient ce
/// verrou pendant son plein texte.
pub fn stop_indexings_of(catalog: &Arc<Mutex<Catalog>>) -> usize {
    let n = crate::catalog_threads::running(catalog, |_| true);
    if n > 0 {
        // Le client qui attend la sortie du serveur saura pourquoi.
        eprintln!("[index] arrêt de {n} fil(s) de fond au prochain paquet, attente…");
    }
    crate::catalog_threads::stop_and_join(catalog)
}

/// Un journal neuf, là où `wait` accepte d'attendre.
pub fn new_index_journal() -> std::io::Result<std::path::PathBuf> {
    let dir = super::run_nodes::dossier_journaux().join("index");
    std::fs::create_dir_all(&dir)?;
    // A process-wide counter as well : two indexes started in the same millisecond
    // by the same process would otherwise share one journal (16 November 2026).
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = dir.join(format!("{}-{}-{n}.out", crate::dataflow::checkpoint::timestamp_ms(), std::process::id()));
    std::fs::write(&path, "")?;
    Ok(path)
}

/// **D'où sont venus les vecteurs de la passe**, au journal : ce que
/// l'embarqueur a dit d'abord (un repli, un retour), puis les morceaux par
/// provenance. L'état du repli est noté au suivi, pour l'état d'index.
fn dire_la_provenance(catalog: &Catalog, journal: &std::path::Path, watch: &EmbedWatch) {
    let (comptes, dits) = catalog.embedder_provenance();
    for dit in dits {
        log(journal, &dit);
    }
    if !comptes.is_empty() {
        let parts: Vec<String> = comptes.iter().map(|(p, n)| format!("{p} : {n} morceau(x)")).collect();
        log(journal, &format!("provenance des vecteurs : {}", parts.join(" ; ")));
    }
    *watch.provenance_state.lock().unwrap_or_else(|p| p.into_inner()) = catalog.embedder_provenance_state();
    // **What was cut, said here** (c7, 16 November 2026) : the catalog's warning
    // goes to its event bus, which this journal does not read. Only what is new
    // since the last pass is written.
    if let Some((name, chars, tokens)) = catalog.embedder_cuts() {
        let fresh = |reported: &std::sync::atomic::AtomicUsize, total: usize| {
            let before = reported.swap(total, std::sync::atomic::Ordering::SeqCst);
            total.saturating_sub(before)
        };
        if let Some((total, cap)) = chars {
            let n = fresh(&watch.char_cuts_reported, total);
            if n > 0 {
                log(journal, &format!(
                    "{n} texte(s) coupé(s) à {cap} caractères avant l'envoi au service « {name} » : ce qui dépassait \
                     n'est pas cherchable par le vecteur ; la ligne reste entière en base"
                ));
            }
        }
        if let Some((total, limit)) = tokens {
            let n = fresh(&watch.token_cuts_reported, total);
            if n > 0 {
                log(journal, &format!(
                    "{n} texte(s) tronqué(s) à {limit} jetons par « {name} » : ce qui dépassait n'est pas cherchable \
                     par le vecteur ; la ligne reste entière en base"
                ));
            }
        }
        // **Which chunks** (19 November 2026) : named, ten at most, the new ones only.
        let named: Vec<String> = {
            let all = watch.truncated.lock().unwrap_or_else(|p| p.into_inner());
            let from = watch.truncated_reported.swap(all.len(), std::sync::atomic::Ordering::SeqCst).min(all.len());
            all[from..].iter().map(|(_, n)| n.clone()).collect()
        };
        if !named.is_empty() {
            let window = tokens.map(|(_, w)| format!(" à {w} jetons")).unwrap_or_default();
            let more = if named.len() > 10 { format!(", et {} autres", named.len() - 10) } else { String::new() };
            log(journal, &format!(
                "{} morceau(x) coupé(s){window} par le modèle : {}{more}",
                named.len(),
                named.iter().take(10).cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }
}

fn log(journal: &std::path::Path, line: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(journal) {
        let _ = writeln!(f, "{line}");
    }
}

/// **Indexer en fond.** Rend la main tout de suite ; le journal dit la suite.
/// `kept_bytes` : les octets retenus par l'estimation, pour dire le reste des
/// vecteurs en temps.
pub fn spawn_index(
    catalog: Arc<Mutex<Catalog>>,
    source: Arc<dyn FileSource>,
    journal: std::path::PathBuf,
    kept_bytes: u64,
    generated: GeneratedPolicy,
) -> std::thread::JoinHandle<()> {
    spawn_index_with_stop(catalog, source, journal, kept_bytes, generated, Arc::new(EmbedWatch::default()))
}

/// [`spawn_index`], avec le suivi de l'appelant (son drapeau d'arrêt dedans).
fn spawn_index_with_stop(
    catalog: Arc<Mutex<Catalog>>,
    source: Arc<dyn FileSource>,
    journal: std::path::PathBuf,
    kept_bytes: u64,
    generated: GeneratedPolicy,
    watch: Arc<EmbedWatch>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        // **The layer this index writes is marked** for the whole index, whatever its exit (the guard): a view of
        // another layer stays up to date meanwhile (`views::view_state`). Today the index writes the backend's
        // layer; a worktree layer's index (2a′-3) marks its own.
        let ecrit = catalog.lock().ok().map(|cat| {
            let cell = cat.scope().clone();
            cat.file_lag().writing_guard(crate::catalog::retard::LagKey::backend(&cell))
        });
        let fin = indexer_et_dire(&catalog, source, &journal, kept_bytes, generated, &watch);
        // **Les réclamations de cet index, rendues** quelle que soit la sortie (finie,
        // en échec, arrêtée entre deux passes) : sinon l'écrivain suivant les saute
        // une minute, et son rattrapage se dit fini sur une dette (9 novembre 2026).
        // Its error is said on the end line, after the end's own cause, which it does not replace.
        let liberation = match catalog.lock() {
            Ok(mut g) => g.rendre_mes_reclamations().err(),
            Err(_) => Some("catalogue empoisonné".to_string()),
        };
        // Un index retient des Go que glibc garde une fois libérés : rendus ici
        // (ticket « l'hôte ne rend pas la mémoire d'un gros index », 19 octobre
        // 2026), avant la ligne de fin. Le rendu se dit sur la sortie d'erreur de
        // l'hôte, pas dans ce journal : le journal d'index ne dit que l'index, et
        // sa dernière ligne reste celle de la fin (le contrat de ce module).
        crate::allocateur::rendre_au_systeme("fin d'index");
        // The mark falls before the end line: who reads « terminée » reads the layer as no longer written.
        drop(ecrit);
        let fin = match liberation {
            Some(e) => format!("{fin} — libération des réclamations en échec : {e}"),
            None => fin,
        };
        log(&journal, &fin);
    })
}

fn indexer_et_dire(
    catalog: &Arc<Mutex<Catalog>>,
    source: Arc<dyn FileSource>,
    journal: &std::path::Path,
    kept_bytes: u64,
    generated: GeneratedPolicy,
    watch: &Arc<EmbedWatch>,
) -> String {
    let (catalog, journal) = (catalog.clone(), journal.to_path_buf());
    // La ligne de fin est rendue, pas écrite : l'appelant l'écrit en dernier.
    let fin = index_and_publish(&catalog, source, &journal, kept_bytes, generated, watch);
    // Its generation published (or the index stopped): the answers no longer read an analysis of before.
    *watch.analysis_repass.lock().unwrap_or_else(|e| e.into_inner()) = None;
    fin
}

fn index_and_publish(
    catalog: &Arc<Mutex<Catalog>>,
    source: Arc<dyn FileSource>,
    journal: &std::path::Path,
    kept_bytes: u64,
    generated: GeneratedPolicy,
    watch: &Arc<EmbedWatch>,
) -> String {
    match run_index(catalog, source.as_ref(), journal, kept_bytes, generated, watch) {
        Ok(reste) => {
            // L'arbre et le commit indexés, que chaque lecture dira.
            let arbre = crate::workspace_path::worktree_root(&source.cursor()).map(|root| {
                // `git` d'abord, hors du verrou ; le verrou pour l'écriture seule.
                let v = crate::catalog::indexed_tree_of(root);
                if let Ok(cat) = catalog.lock() {
                    let cell = cat.scope().clone();
                    if let Err(e) = cat.note_indexed_tree(&cell, &v) {
                        log(&journal, &format!("(l'arbre indexé n'a pas pu être noté : {e})"));
                    }
                }
                v
            });
            // **The backend's layer publishes its generation** (2a′-3, lot 2; ticket of 16 November 2026): the
            // pending rank becomes published at the indexed commit, so that a view without rank reads what a call
            // without view reads. An index stopped or failed publishes nothing.
            if let Ok(mut cat) = catalog.lock() {
                if cat.rang_en_attente().is_some() {
                    let commit = arbre.as_ref().and_then(|v| v.get("commit")).and_then(|c| c.as_str()).unwrap_or("").to_string();
                    let sales = arbre.as_ref().and_then(|v| v.get("dirty_paths")).and_then(|n| n.as_u64()).unwrap_or(0) as usize;
                    if let Err(e) = cat.publier_la_generation(&commit, sales) {
                        log(&journal, &format!("(la génération n'a pas pu être publiée : {e})"));
                    }
                }
            }
            // « terminée » reste en tête de la ligne (ce que `wait` attend), et
            // dit ce qui reste dû quand l'embarquement n'a pas tout pris.
            format!("{DONE_LINE}{}", reste.map(|r| format!(" — {r}")).unwrap_or_default())
        }
        Err(e) if e.starts_with(crate::code_sync::SYNC_SUSPENDED) => format!("{STOPPED_PREFIX} : {e}"),
        Err(e) if e.starts_with(STOPPED_PREFIX) => e,
        Err(e) => format!("{FAILED_PREFIX} : {e}"),
    }
}

/// **Indexer en fond, arrêtable** : comme [`spawn_index`], et l'indexation
/// est inscrite parmi celles que [`stop_indexings_of`] arrête et attend.
pub fn spawn_stoppable_index(
    catalog: Arc<Mutex<Catalog>>,
    source: Arc<dyn FileSource>,
    journal: std::path::PathBuf,
    kept_bytes: u64,
    generated: GeneratedPolicy,
) {
    let watch = Arc::new(EmbedWatch::default());
    let stop = watch.stop.clone();
    let handle = spawn_index_with_stop(catalog.clone(), source, journal, kept_bytes, generated, watch.clone());
    crate::catalog_threads::register(&catalog, stop, crate::catalog_threads::ThreadKind::Index(watch), handle);
}

fn run_index(
    catalog: &Arc<Mutex<Catalog>>,
    source: &dyn FileSource,
    journal: &std::path::Path,
    kept_bytes: u64,
    generated: GeneratedPolicy,
    watch: &Arc<EmbedWatch>,
) -> Result<Option<String>, String> {
    use crate::code_sync::{sync_source, SourceSyncOptions, SourceSyncProgress, SyncPhase};
    let stop = &watch.stop;
    use crate::disponibilite::Disponibilites;

    // L'état que la recherche lit à chaque appel, **par entité** : celui de
    // `Scope` ne doit rien au journal d'une conversation rangé dans la même
    // base. Une réindexation ne fait pas régresser un niveau déjà prêt.
    const ENTITIES: [&str; 4] = [crate::code::FILE, crate::code::SCOPE, crate::code::LIBRARY, crate::code::SYMBOL];

    // Premier temps : les lignes et le plein texte, les vecteurs en dette.
    let options = SourceSyncOptions { exige: Disponibilites::RECHERCHE_TEXTE, generated, stop: Some(stop.clone()), ..Default::default() };
    let debut_des_noeuds = std::time::Instant::now();
    let report = {
        let mut guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
        guard.note_indexing_started(&ENTITIES).map_err(|e| e.to_string())?;
        sync_source(&mut guard, source, &options, &mut |p: SourceSyncProgress| match p.phase {
            // Les paquets : les mots. En masse, les liens s'accumulent en
            // file ; un fichier édité après son passage sera repris à la fin.
            SyncPhase::Nodes => {
                let mut line = format!("plein texte : {} fichiers sur {} ({} scopes)", p.files_done, p.files_total, p.scopes_written);
                if p.relations_pending > 0 {
                    line.push_str(&format!(" · {} liens en file", p.relations_pending));
                }
                if p.files_to_resume > 0 {
                    line.push_str(&format!(" — {} édités après leur passage, repris à la fin", p.files_to_resume));
                }
                // **Le rattrapage de la version de l'analyse, dit** (page 06, § 13) : une base d'avant, ou une
                // montée des règles, repasse tous ses fichiers ; un index de trois quarts d'heure ne doit pas
                // ressembler à une panne.
                if p.repasses_pour_l_analyse > 0 {
                    *watch.analysis_repass.lock().unwrap_or_else(|e| e.into_inner()) = Some((p.files_done, p.files_total));
                    let reste = p.files_total.saturating_sub(p.files_done);
                    let estimation = if p.files_done > 0 {
                        let par_fichier = debut_des_noeuds.elapsed().as_secs_f64() / p.files_done as f64;
                        format!(", ~{} min au rythme observé", ((par_fichier * reste as f64) / 60.0).ceil() as u64)
                    } else {
                        String::new()
                    };
                    line.push_str(&format!(
                        " — première synchronisation par l'écrivain (version de l'analyse changée) : {} fichiers à repasser{estimation}",
                        p.repasses_pour_l_analyse
                    ));
                }
                log(journal, &line);
            }
            // Les fichiers et les scopes sont là ; le graphe arrive d'un coup. Le plein texte du code vient après les
            // relations (ses dérivées, décision C du 18 novembre 2026) : il n'est pas « prêt » ici.
            SyncPhase::Relations => log(journal, &format!("fichiers et scopes posés · relations : {} liens à poser", p.relations_pending)),
            // Les relations sont posées : les outils de référence répondent ; le plein texte du code (ses
            // dérivées) se rend ensuite (décision C, 18 novembre 2026).
            SyncPhase::Derivations => log(journal, "relations posées · plein texte du code : rendu en cours"),
            // Ce qui a été édité pendant l'indexation, repris avant de finir.
            SyncPhase::Resume => log(
                journal,
                &format!("reprise : {} fichier(s) sur {} édités pendant l'indexation", p.files_resumed, p.files_resumed + p.files_to_resume),
            ),
            SyncPhase::Done => {}
        })?
    };
    // **Jamais « plein texte prêt » sur un index absent** (19 octobre 2026) :
    // un index plein texte qui n'a pas pu s'ouvrir ou se créer fait échouer
    // l'indexation, en le nommant ; un index creux ou vectoriel en échec se dit
    // au journal, et l'état de l'index le porte.
    let echecs = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?.index_failures();
    let texte: Vec<&String> = echecs.iter().filter(|((g, _), _)| g == crate::catalog::PLEIN_TEXTE_INDEX).map(|(_, r)| r).collect();
    if !texte.is_empty() {
        return Err(format!("plein texte non posé — {}", texte.iter().map(|r| r.as_str()).collect::<Vec<_>>().join(" ; ")));
    }
    for ((genre, _), raison) in echecs.iter().filter(|((g, _), _)| g != crate::catalog::PLEIN_TEXTE_INDEX) {
        log(journal, &format!("index {genre} en échec : {raison}"));
    }
    for w in &report.warnings {
        log(journal, &format!("avertissement : {w}"));
    }
    log(
        journal,
        &format!("plein texte prêt : {} fichiers, {} scopes, {} relations posées", report.files_ingested, report.scopes_written, report.relations),
    );

    for (reason, n) in &report.files_set_aside {
        // The first ones named: the state keeps up to a hundred per rule.
        let noms = report.files_set_aside_paths.get(reason).map(|v| v.iter().take(5).cloned().collect::<Vec<_>>().join(", ")).unwrap_or_default();
        let suite = if *n > 5 { ", …" } else { "" };
        log(journal, &format!("{n} fichiers écartés : {reason} ({noms}{suite})"));
    }
    if let Ok(cat) = catalog.lock() {
        if let Err(e) = cat.noter_les_fichiers_ecartes(&report.files_set_aside, &report.files_set_aside_paths) {
            log(journal, &format!("avertissement : fichiers écartés non notés ({e})"));
        }
    }
    if report.non_candidates_set_aside > 0 {
        log(
            journal,
            &format!("{} versions de conteneurs repliés écartées de la recherche (plein texte et morceaux)", report.non_candidates_set_aside),
        );
    }

    // **La garde des comptes, dite** : chaque entité au plein texte, ses
    // documents contre ses lignes, zéro écart attendu. Un écart est une
    // écriture perdue en silence, d'où qu'elle vienne (25 octobre 2026 :
    // lucivy-core perdait des documents sous lectures concurrentes, les
    // commits rendant Ok). Dit au journal, gardé pour l'état.
    {
        let cat = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
        let comptes = cat.comptes_du_plein_texte();
        let ecarts: Vec<String> = comptes
            .iter()
            .filter(|(_, d, l)| d != l)
            .map(|(e, d, l)| format!("{e} : {d} documents pour {l} lignes"))
            .collect();
        if ecarts.is_empty() {
            log(journal, &format!("plein texte vérifié : autant de documents que de lignes ({} entité(s))", comptes.len()));
        } else {
            log(journal, &format!("plein texte : écart entre documents et lignes — {}", ecarts.join(" ; ")));
        }
        if let Err(e) = cat.noter_les_comptes_du_plein_texte(&comptes) {
            log(journal, &format!("avertissement : comptes du plein texte non notés ({e})"));
        }
    }

    // **Les morceaux enregistrés sans texte, réécrits** avant les vecteurs :
    // leurs entités sont redécoupées depuis leur contenu, et les morceaux
    // neufs entrent dans la dette d'embarquement de la passe qui suit.
    {
        let mut guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
        let vides: usize = guard.chunks_sans_texte().iter().map(|(_, n)| n).sum();
        // **Remise en marche le 12 octobre 2026**, la lib portant le correctif
        // du balayage des chaînes (f6179ade0) : un vide lu est désormais un
        // vrai vide, et réécrire depuis l'entité ne relit plus de fausse
        // chaîne. Suspendue de 3 h à 4 h ce jour-là, tant que
        // `StringColumn::scanFiltered` rendait vide, ou la chaîne d'une autre
        // ligne, une fin de fenêtre à cheval sur deux segments.
        // `RAG3WEAVER_REECRIRE_LES_VIDES=0` la suspend encore, sur une lib
        // d'avant.
        let permise = std::env::var("RAG3WEAVER_REECRIRE_LES_VIDES").map_or(true, |v| v != "0");
        if vides > 0 && !permise {
            log(journal, &format!(
                "{vides} morceau(x) lu(s) sans texte : réécriture suspendue par RAG3WEAVER_REECRIRE_LES_VIDES=0 (ticket « des morceaux de code sont écrits sans texte »)"
            ));
        }
        if vides > 0 && permise {
            let (marquees, redecoupees) = guard.reecrire_les_morceaux_sans_texte().map_err(|e| e.to_string())?;
            let reste: usize = guard.chunks_sans_texte().iter().map(|(_, n)| n).sum();
            log(journal, &format!(
                "{vides} morceau(x) sans texte : {marquees} entité(s) redécoupée(s) ({redecoupees} passées) — il en reste {reste}"
            ));
        }
    }

    // Second temps : la dette de vecteurs, par passes ; le catalogue est
    // rendu entre deux, une recherche par mots passe.
    let (rate, start) = {
        let guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
        let start = guard.index_progress().map_err(|e| e.to_string())?;
        (guard.known_embedding_rate().map_err(|e| e.to_string())?, start)
    };
    let chars_per_chunk = (kept_bytes as usize / start.chunks().max(1)).max(1);
    catalog
        .lock()
        .map_err(|_| "catalogue empoisonné".to_string())?
        .refresh_index_states(&ENTITIES, rate, chars_per_chunk, false)
        .map_err(|e| e.to_string())?;
    // Une ligne par changement : un journal qui se répète noie ce qu'il dit.
    let mut last_line = String::new();
    let mut say = |line: String| {
        if line != last_line {
            log(journal, &line);
            last_line = line;
        }
    };
    say(start.line(rate, chars_per_chunk));
    let t = std::time::Instant::now();
    let mut embedded = 0usize;
    let mut last_percent = start.dense_percent();
    loop {
        // Entre deux passes : un serveur qui se ferme n'attend pas la dette
        // entière ; ce qui reste se reprend à la prochaine indexation.
        if stop.load(std::sync::atomic::Ordering::SeqCst) {
            return Err(format!(
                "{STOPPED_PREFIX} entre deux passes de vecteurs : le plein texte est prêt, relancer index embarque le reste"
            ));
        }
        let muets_avant = watch.silent.lock().unwrap_or_else(|p| p.into_inner()).len();
        let (n, progress, dus_avant) = {
            let mut guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
            let dus_avant = guard.index_progress().map(|p| dette(&p)).map_err(|e| format!("la dette avant la passe ne se lit pas : {e}"))?;
            let n = guard.embarquer_le_retard_suivi(Disponibilites::TOUT, 512, None, Some(watch)).map_err(|e| e.to_string())?;
            dire_la_provenance(&guard, journal, watch);
            // Chaque passe rafraîchit les états : « en cours » reste cru tant
            // que quelqu'un travaille.
            let progress = guard.refresh_index_states(&ENTITIES, rate, chars_per_chunk, n > 0).map_err(|e| e.to_string())?;
            (n, progress, dus_avant)
        };
        if n == 0 {
            say(progress.line(rate, chars_per_chunk));
            break;
        }
        // **Une passe qui réclame sans rien écrire s'arrête, nommée** : elle
        // reprendrait les mêmes morceaux à la passe suivante, sans fin (le gel
        // de code-lourd, 11 octobre 2026 : 512 morceaux réclamés, aucun écrit,
        // aucun appel au service, le catalogue repris à chaque tour). Un
        // morceau muet n'en est pas un : il est exclu de la passe suivante.
        let muets = watch.silent.lock().unwrap_or_else(|p| p.into_inner()).len();
        if dette(&progress) >= dus_avant && muets == muets_avant {
            let vides = watch.empty.load(std::sync::atomic::Ordering::Relaxed);
            say(progress.line(rate, chars_per_chunk));
            return Err(format!(
                "passe de vecteurs sans progrès : {n} morceaux réclamés, aucun écrit ({vides} reçus sans texte) — \
                 la dette reste de {} morceaux ; l'indexation s'arrête au lieu de reprendre les mêmes sans fin",
                dette(&progress)
            ));
        }
        embedded += n;
        if progress.dense_percent() != last_percent {
            last_percent = progress.dense_percent();
            say(progress.line(rate, chars_per_chunk));
        }
    }
    // **Un arrêt pendant une passe** : ses appels coupés rendent zéro, et la boucle sort comme sur une
    // dette soldée. L'arrêt se dit quand même, à la dernière ligne, au lieu d'un « non embarqués » qui
    // ferait croire à une passe allée au bout (le rattrapage à l'ouverture, 15 novembre 2026 : une
    // synchronisation devenue rapide laissait la fermeture tomber dans l'embarquement).
    if stop.load(std::sync::atomic::Ordering::SeqCst) {
        return Err(format!(
            "{STOPPED_PREFIX} pendant une passe de vecteurs : le plein texte est prêt, relancer index embarque le reste"
        ));
    }
    // Ce que cette indexation a mesuré en vrai, écritures comprises : la
    // prochaine estimation prévoira mieux que la sonde.
    if let Some(measured) = Rate::from_sample(embedded * chars_per_chunk, t.elapsed()) {
        if embedded >= 512 {
            let guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
            // The vectors are written : a rate that cannot be noted (a remote
            // embedder without an address) is said, and the index still ends
            // (18 November 2026).
            if let Err(e) = guard.note_measured_embedding_rate(measured) {
                log(journal, &format!(
                    "débit d'embarquement mesuré non noté ({:.0} caractères/s) : {e}",
                    measured.chars_per_second
                ));
            }
        }
    }
    // **Ce qui reste dû, dit** : les morceaux restés sans réponse (nommés), et
    // les tables qu'une passe n'a pas pu embarquer — avant ce lot, un échec
    // était avalé et le journal disait « terminée » sur une dette laissée.
    let muets = watch.silent.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let echecs = watch.errors.lock().unwrap_or_else(|p| p.into_inner()).clone();
    if !muets.is_empty() {
        let noms: Vec<&str> = muets.iter().take(10).map(|(_, nom)| nom.as_str()).collect();
        let plus = if muets.len() > 10 { format!(", et {} autres", muets.len() - 10) } else { String::new() };
        log(journal, &format!("embarquement sans réponse : {} morceau(x) laissé(s) dû(s) — {}{plus} ; repris à la prochaine indexation", muets.len(), noms.join(", ")));
    }
    if !echecs.is_empty() {
        log(journal, &format!("{} passe(s) d'embarquement en échec — {}", echecs.len(), echecs.iter().take(3).cloned().collect::<Vec<_>>().join(" ; ")));
    }
    // **Les morceaux enregistrés sans texte**, dits : la dette ne les compte
    // pas (rien à embarquer), mais ils ne sont pas cherchables non plus.
    let vides: Vec<(String, usize)> = catalog.lock().map(|g| g.chunks_sans_texte()).unwrap_or_default();
    let total_vides: usize = vides.iter().map(|(_, n)| n).sum();
    if let Ok(g) = catalog.lock() {
        let _ = g.note_chunks_sans_texte(total_vides);
    }
    // **Les arêtes ambiguës**, recomptées sur la base et notées : un doute se dit.
    let ambigues = catalog.lock().map(|g| g.compter_les_aretes_ambigues()).unwrap_or(0);
    if let Ok(g) = catalog.lock() {
        let _ = g.note_aretes_ambigues(ambigues);
    }
    if ambigues > 0 {
        log(journal, &format!("{ambigues} arête(s) ambiguë(s) : posées vers chacun des homonymes que rien ne départageait, marquées « ambigu »"));
    }
    if total_vides > 0 {
        let detail: Vec<String> = vides.iter().map(|(t, n)| format!("{t} {n}")).collect();
        log(journal, &format!(
            "{total_vides} morceau(x) enregistré(s) sans texte ({}) : ni cherchables par leur texte ni embarqués — défaut d'écriture, ticket « des morceaux de code sont écrits sans texte »",
            detail.join(", ")
        ));
    }
    if muets.is_empty() && echecs.is_empty() {
        // **Une dette qui reste sans muet ni échec** : des morceaux réclamés par un autre
        // écrivain (une passe d'avant, d'un catalogue fermé ou d'un autre processus),
        // repris quand leur réclamation périme ; la fin le dit au lieu de « terminée » sec.
        // **An unreadable debt is unknown, never zero** (ticket of 11 November 2026).
        let dus = match catalog.lock() {
            Ok(g) => g.end_of_index_progress().map(|p| p.dense_missing()).map_err(|e| e.to_string()),
            Err(_) => Err("catalogue empoisonné".to_string()),
        };
        let dus = match dus {
            Ok(d) => d,
            Err(e) => return Ok(Some(format!("dette inconnue : la dette restante ne se lit pas ({e}) ; relancer index la reprend"))),
        };
        if dus > 0 {
            return Ok(Some(format!("reste dû : {dus} morceau(x) sans vecteur — sans service d'embarquement, ou réclamés par un autre écrivain ; repris à l'index suivant")));
        }
        return Ok((total_vides > 0).then(|| format!("{total_vides} morceau(x) sans texte, ni cherchables ni embarqués")));
    }
    let dus = {
        let guard = catalog.lock().map_err(|_| "catalogue empoisonné".to_string())?;
        guard.end_of_index_progress().map(|p| p.dense_missing())
    };
    match dus {
        Ok(dus) => Ok(Some(format!("{dus} morceau(x) non embarqué(s), à reprendre (relancer index)"))),
        Err(e) => Ok(Some(format!("dette inconnue : la dette restante ne se lit pas ({e}) ; relancer index la reprend"))),
    }
}

/// La dette d'embarquement d'un relevé : les vecteurs denses et creux dus.
fn dette(p: &crate::catalog::IndexProgress) -> usize {
    p.dense_missing() + p.tables.iter().filter_map(|t| t.sparse_missing).sum::<usize>()
}

/// Le refus d'`index` quand l'estimation dépasse le seuil et que l'appelant
/// n'a pas confirmé : il dit ce que ça coûte et quoi faire.
pub fn confirmation_refusal(estimate: &Estimate, confirm: bool) -> Option<String> {
    (estimate.needs_confirmation && !confirm).then(|| {
        format!(
            "confirmation requise avant d'indexer — rien n'a été écrit.\n{}\nPour lancer quand même : index avec confirm=true.",
            estimate.text()
        )
    })
}

/// `index` : estime, refuse sans confirmation au-delà du seuil, sinon lance
/// l'indexation en fond et rend son journal. **Output** `result`
/// (PortType::Map). Services : `file_source` et `catalog` (requis).
pub struct IndexNode {
    node_name: String,
    confirm: bool,
    format: ToolFormat,
}

impl IndexNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), confirm: false, format: ToolFormat::Markdown }
    }
    pub fn with_confirm(mut self, confirm: bool) -> Self {
        self.confirm = confirm;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

impl Node for IndexNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "IndexNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "confirm": self.confirm })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&IndexNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("IndexNode: 'file_source' service not found")?;
        // **One index per git repository** (Lucie, 5 December 2026): a folder that holds several is refused before
        // anything is written, with what it holds and how to index each (`crate::repos_under`). A root the walk cannot
        // read is left to the estimate, which names it.
        if let Some(root) = crate::workspace_path::worktree_root(&source.cursor()) {
            let table = crate::repos_under::RepoTable::shipped();
            let profile = table.profile("index")?;
            if let Ok(found) = crate::repos_under::repos_under(std::path::Path::new(root), profile) {
                if let Some(refusal) = crate::repos_under::mixed_index_refusal(&found, profile) {
                    return Err(format!("index : {refusal}"));
                }
            }
        }
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned().ok_or("IndexNode: 'catalog' service not found")?;
        let generated = generated_policy(ctx);
        let estimate = estimate_of(source.as_ref(), Some(&catalog), true, &generated, declared_model(ctx).as_deref()).map_err(|e| format!("IndexNode: {e}"))?;
        // Le tampon d'abord : une confirmation n'y change rien, seul un
        // tampon plus grand le lève.
        if let Some(refusal) = estimate.buffer_refusal() {
            return Err(format!("index : {refusal}"));
        }
        if let Some(refusal) = confirmation_refusal(&estimate, self.confirm) {
            return Err(format!("index : {refusal}"));
        }
        let journal = new_index_journal().map_err(|e| format!("IndexNode: journal : {e}"))?;
        log(&journal, &format!("indexation lancée : {} fichiers, {}", estimate.survey.files, estimate.model));
        // Détaché : c'est le journal qui porte la suite, pas ce tour de parole.
        spawn_stoppable_index(catalog, source, journal.clone(), estimate.survey.bytes, generated);
        ctx.metric("files", estimate.survey.files as f64);
        let path = journal.to_string_lossy().to_string();
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(format!(
                "indexation lancée en fond.\njournal : {path}\n{}\nSuivre : wait(journal, pattern='{DONE_LINE}|{FAILED_PREFIX}|{STOPPED_PREFIX}') — avec timeout_s=0 pour lire l'état sans attendre.\n{VIE_DE_L_INDEXATION}",
                estimate.text()
            )),
            ToolFormat::Json => serde_json::json!({ "journal": path, "done": DONE_LINE, "failed": FAILED_PREFIX, "stopped": STOPPED_PREFIX, "estimate": estimate, "vie": VIE_DE_L_INDEXATION }),
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

pub struct IndexNodeFactory;

impl NodeFactory for IndexNodeFactory {
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let mut node = IndexNode::new(name);
        if let Some(c) = config.get("confirm").and_then(|v| v.as_bool()) {
            node = node.with_confirm(c);
        }
        if let Some(f) = config.get("format").and_then(|v| v.as_str()) {
            node = node.with_format(ToolFormat::parse(f).map_err(|e| format!("IndexNode: {e}"))?);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "IndexNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "IndexNode".into(),
            description: "Indexes the file source in the background: full text first, vectors afterwards. Refuses without confirm=true when the estimate exceeds the declared threshold. Returns the path of a journal that `wait` can follow.".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam {
                    name: "confirm".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(false)),
                    description: "Lancer même si l'estimation dépasse le seuil de confirmation".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "format".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("markdown")),
                    description: "markdown (compact, pour le modèle) | json (structuré)".into(),
                    choices: Some(Choices::fixed(["markdown", "json"])),
                    json_schema: None,
                },
            ],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_tools::{Snapshot, FILE_SOURCE_SERVICE};
    use crate::dataflow::services::ServiceRegistry;

    fn result(ctx: &mut NodeContext) -> serde_json::Value {
        ctx.drain_outputs().remove("result").and_then(super::super::port::take_or_clone::<serde_json::Value>).expect("un résultat")
    }

    fn context(source: Arc<dyn FileSource>) -> NodeContext {
        let mut services = ServiceRegistry::new();
        services.register(FILE_SOURCE_SERVICE, source);
        NodeContext::with_services(Arc::new(services))
    }

    /// Sans catalogue : les comptes et le modèle, et une durée dite inconnue
    /// plutôt qu'inventée.
    #[test]
    fn l_outil_compte_la_source_et_dit_ce_qu_il_ne_sait_pas() {
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new(
            "depot",
            [("src/lib.rs".to_string(), "pub fn a() {}\n".repeat(40)), ("data/big.csv".to_string(), "1,2,3\n".repeat(100))],
        ));
        let mut ctx = context(source);
        EstimateNode::new("estimate").with_format(ToolFormat::Json).execute(&mut ctx).expect("estimate");
        let v = result(&mut ctx);
        assert_eq!(v["survey"]["files"], 1, "{v}");
        assert_eq!(v["vectors_seconds"], serde_json::Value::Null, "{v}");
        assert_eq!(v["needs_confirmation"], false, "{v}");
        assert!(v["survey"]["skipped"].as_object().is_some_and(|s| !s.is_empty()), "le csv est écarté avec sa raison : {v}");
        assert!(!v["model"].as_str().unwrap_or_default().is_empty(), "{v}");
    }

    /// Un dossier se liste sans rien lire, et ce que la source écarte
    /// d'elle-même — un secret probable — est compté avec sa raison.
    #[test]
    fn un_dossier_s_estime_avec_ce_que_la_source_ecarte() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src")).unwrap();
        std::fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.path().join(".env"), "TOKEN=abc\n").unwrap();
        let source: Arc<dyn FileSource> = Arc::new(WorkingTree::new(dir.path()));
        let mut ctx = context(source);
        EstimateNode::new("estimate").execute(&mut ctx).expect("estimate");
        let text = result(&mut ctx).as_str().unwrap_or_default().to_string();
        assert!(text.starts_with("1 fichiers retenus"), "{text}");
        assert!(text.contains("1 écartés"), "le .env est écarté par la source, et ça se dit : {text}");
        assert!(text.contains("durée inconnue"), "{text}");
    }

    /// Un fichier généré est écarté avec sa raison et son poids, dans un
    /// dossier comme dans une source en mémoire ; la politique du manifeste,
    /// rangée en service, lève la règle.
    #[test]
    fn les_fichiers_generes_sont_ecartes_avec_leur_raison_et_la_regle_se_leve() {
        let dir = tempfile::tempdir().expect("tempdir");
        std::fs::create_dir_all(dir.path().join("src/generated")).unwrap();
        std::fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(dir.path().join("src/parser.rs"), "// Generated from Cypher.g4 by ANTLR 4.13.1\nfn p() {}\n").unwrap();
        std::fs::write(dir.path().join("src/generated/model.rs"), "pub fn model() {}\n").unwrap();
        let tree: Arc<dyn FileSource> = Arc::new(WorkingTree::new(dir.path()));
        let snapshot: Arc<dyn FileSource> = Arc::new(Snapshot::new(
            "depot",
            [
                ("src/main.rs".to_string(), "fn main() {}\n".to_string()),
                ("src/parser.rs".to_string(), "// Generated from Cypher.g4 by ANTLR 4.13.1\nfn p() {}\n".to_string()),
                ("src/generated/model.rs".to_string(), "pub fn model() {}\n".to_string()),
            ],
        ));
        for source in [tree, snapshot] {
            let mut ctx = context(source.clone());
            EstimateNode::new("estimate").execute(&mut ctx).expect("estimate");
            let text = result(&mut ctx).as_str().unwrap_or_default().to_string();
            assert!(text.starts_with("1 fichiers retenus"), "{text}");
            assert!(text.contains(crate::generated::REASON_MARKER), "{text}");
            assert!(text.contains(crate::generated::REASON_DIR), "{text}");

            let mut services = ServiceRegistry::new();
            services.register(FILE_SOURCE_SERVICE, source);
            services.register(GENERATED_POLICY_SERVICE, GeneratedPolicy::off());
            let mut ctx = NodeContext::with_services(Arc::new(services));
            EstimateNode::new("estimate").execute(&mut ctx).expect("estimate");
            let text = result(&mut ctx).as_str().unwrap_or_default().to_string();
            assert!(text.starts_with("3 fichiers retenus"), "règle levée : {text}");
            assert!(!text.contains("généré"), "{text}");
        }
    }

    #[test]
    fn le_format_inconnu_est_refuse_a_la_fabrique() {
        assert!(EstimateNodeFactory.create("e", &serde_json::json!({"format": "yaml"})).is_err());
        assert!(EstimateNodeFactory.create("e", &serde_json::json!({"probe": false})).is_ok());
    }

    /// **Le refus dit ce que ça coûte et quoi faire**, et ne refuse que ce
    /// qui dépasse le seuil sans confirmation.
    #[test]
    fn index_refuse_sans_confirmation_au_dela_du_seuil() {
        use crate::embedding_choice::Choice;
        use crate::estimate::{survey, CONFIRM_ABOVE};
        let s = survey([("a.rs", 35_000_000u64)], code_policy);
        let choice = Choice { model: "granite-278m".into(), reason: "le défaut".into() };
        let slow = Estimate::new(s.clone(), choice.clone(), Some(Rate { chars_per_second: 20_000.0 }), CONFIRM_ABOVE);
        let refusal = confirmation_refusal(&slow, false).expect("au-delà du seuil, sans confirmation");
        assert!(refusal.contains("rien n'a été écrit") && refusal.contains("environ 29 min") && refusal.contains("confirm=true"), "{refusal}");
        assert_eq!(confirmation_refusal(&slow, true), None, "confirmé : on lance");
        let fast = Estimate::new(s.clone(), choice.clone(), Some(Rate { chars_per_second: 500_000.0 }), CONFIRM_ABOVE);
        assert_eq!(confirmation_refusal(&fast, false), None, "sous le seuil : rien à confirmer");
        let unknown = Estimate::new(s, choice, None, CONFIRM_ABOVE);
        assert_eq!(confirmation_refusal(&unknown, false), None, "on ne bloque pas sur une durée inconnue");
    }

    /// **La réponse d'`index` dit ce que vit l'indexation** : un fil de ce
    /// serveur, arrêté au prochain paquet quand il se ferme et repris par la
    /// relance ; refusée seulement après un serveur tué (ticket « l'indexation
    /// est un enfant du serveur MCP et meurt avec lui »).
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn la_reponse_d_index_dit_que_l_indexation_meurt_avec_le_serveur() {
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", [("a.rs".to_string(), "pub fn a() {}\n".to_string())]));
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("vie".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let mut services = ServiceRegistry::new();
        services.register(FILE_SOURCE_SERVICE, source);
        services.register("catalog", Arc::new(Mutex::new(catalog)));
        let mut ctx = NodeContext::with_services(Arc::new(services));
        IndexNode::new("index").execute(&mut ctx).expect("lancée");
        let texte = ctx
            .drain_outputs()
            .remove("result")
            .and_then(crate::dataflow::port::take_or_clone::<serde_json::Value>)
            .and_then(|v| v.as_str().map(String::from))
            .unwrap_or_default();
        assert!(texte.contains("au prochain paquet validé"), "{texte}");
        assert!(texte.contains("relancer index reprend là"), "ce qui est vrai après un arrêt propre : {texte}");
        assert!(texte.contains("relancer index est alors refusé"), "ce qui est vrai après un serveur tué : {texte}");
        assert!(!texte.contains("--demon"), "le démon ne la porterait pas : {texte}");
    }

    /// **Jamais « plein texte prêt » sur un index absent** (19 octobre 2026) :
    /// un index plein texte qui ne peut pas se créer (ici, son dossier tombe
    /// sous un fichier) fait échouer l'indexation en le nommant, et l'état de
    /// l'index le dit « échoué », avec sa raison. Avant, seul stderr le disait,
    /// et le journal annonçait « plein texte prêt » puis « indexation terminée ».
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn un_plein_texte_impossible_fait_echouer_l_index_en_le_nommant() {
        let d = tempfile::tempdir().unwrap();
        let fichier = d.path().join("pas-un-dossier");
        std::fs::write(&fichier, "x").unwrap();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", [("a.rs".to_string(), "pub fn a() {}\n".to_string())]));
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("echec".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.set_fts_storage(crate::fts_handle::FtsStorage::Files { base_path: fichier.join("fts").to_string_lossy().into_owned() });
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("le fil d'indexation");
        let lignes: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        let fin = lignes.last().cloned().unwrap_or_default();
        assert!(fin.starts_with(FAILED_PREFIX) && fin.contains("plein texte"), "la fin nomme l'échec : {lignes:?}");
        assert!(!lignes.iter().any(|l| l.starts_with("plein texte prêt :")), "jamais « prêt » sur un index absent : {lignes:?}");
        let etat = catalog.lock().unwrap().index_state_for(crate::code::SCOPE).unwrap();
        assert_eq!(etat.text, crate::catalog::Level::Failed, "{etat:?}");
        let raisons = catalog.lock().unwrap().index_failures_for(Some(crate::code::SCOPE));
        assert!(raisons.iter().any(|(g, r)| g == crate::catalog::PLEIN_TEXTE_INDEX && r.contains("plein texte")), "{raisons:?}");
    }

    /// **A release or debt-read error is said at the end of an index** (ticket of 11 November 2026, « les erreurs
    /// de libération des réclamations et de lecture de dette sont masquées »): the release of the claims swallowed
    /// its error and returned zero, and an unreadable debt was said « 0 ». Six files without an embedder leave a
    /// debt. With the release fault, the end line keeps its cause (`terminée — reste dû …`) and adds the release
    /// error with its table; with the debt-read fault, it says the debt is unknown, never a number.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn release_and_debt_read_errors_are_said_at_the_end_of_an_index() {
        let index = |arm: &dyn Fn(&mut Catalog)| -> Vec<String> {
            let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
            let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
            let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
            let config = crate::CatalogConfig { name: Some("faults".into()), embedding_dim: 4, ..Default::default() };
            let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
            catalog.initialize().unwrap();
            crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
            arm(&mut catalog);
            let catalog = Arc::new(Mutex::new(catalog));
            let journal = new_index_journal().expect("journal");
            spawn_index(catalog, source, journal.clone(), 0, Default::default()).join().expect("the index thread");
            let lines: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
            let _ = std::fs::remove_file(&journal);
            lines
        };
        let released = index(&|c| c.inject_release_fault());
        let end = released.last().cloned().unwrap_or_default();
        assert!(end.starts_with(&format!("{DONE_LINE} — reste dû : 12 morceau(x)")), "the cause of the end is kept: {released:?}");
        assert!(end.contains("libération des réclamations") && end.contains("ScopeContent_Chunk") && end.contains("échec simulé"), "the release error and its table are said: {released:?}");
        let unreadable = index(&|c| c.inject_debt_read_fault());
        let end = unreadable.last().cloned().unwrap_or_default();
        assert!(end.contains("dette inconnue") && end.contains("échec simulé"), "an unreadable debt is said unknown: {unreadable:?}");
        assert!(!end.contains("reste dû : 0") && !end.contains(" 0 morceau"), "never a debt of zero: {unreadable:?}");
    }

    /// **A finished index publishes its generation** (2a′-3, lot 2; ticket of 16 November 2026, « une vue sans rang
    /// lit l'état de la bascule tant que rien ne publie »): on a base with generations, the backend's layer publishes
    /// its pending rank when the journal says « terminée ». A view without rank then reads what a call without view
    /// reads: no row of the layer is born after the published rank.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn a_finished_index_publishes_its_generation() {
        let fichiers: Vec<(String, String)> = (0..3).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("publie".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let avant = catalog.rang_publie().expect("une base à générations");
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("le fil d'indexation");
        let lignes: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        assert!(lignes.last().is_some_and(|l| l.starts_with(DONE_LINE)), "the index did not finish: {lignes:?}");
        let cat = catalog.lock().unwrap();
        let publie = cat.rang_publie().expect("une base à générations");
        assert_eq!(publie, avant + 1, "a finished index did not publish its rank");
        assert_eq!(cat.rang_en_attente(), Some(publie + 1), "no pending rank opened above the published one");
        let apres = cat
            .execute_raw_with_params(
                &format!("MATCH (s:{}) WHERE s._depuis > $r RETURN count(*)", crate::code::SCOPE),
                &[crate::connection::QueryParam::new("r", crate::connection::CypherValue::Int(publie))],
            )
            .unwrap();
        assert_eq!(apres.rows[0][0].as_i64(), Some(0), "rows are born after the published rank: a view without rank misses them");
    }

    /// **A batch refused by an ALTER validated after its BEGIN is started again** (ticket of 15 November 2026,
    /// « recommencer une écriture refusée par un ALTER validé », way (i)): a column is added to `File` on another
    /// connection between the BEGIN of the first batch and its first write. The engine refuses the batch
    /// (« Schema changed, retry: »); the index goes to the end all the same, with the counts of a pass without
    /// the ALTER, and its journal says it started the batch again.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn a_batch_refused_by_an_alter_validated_after_its_begin_is_started_again() {
        let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::CatalogConfig { name: Some("alter".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        catalog.inject_alter_after_begin(0, "ALTER TABLE File ADD witness_column STRING");
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("the index thread");
        let lines: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        let end = lines.last().cloned().unwrap_or_default();
        assert!(end.starts_with(DONE_LINE), "the index goes to the end: {lines:?}");
        assert!(lines.iter().any(|l| l.contains("schéma changé")), "the journal says the batch was started again: {lines:?}");
        let cat = catalog.lock().unwrap();
        assert!(cat.must_reopen().is_none(), "the catalog is not left poisoned: {:?}", cat.must_reopen());
        let count = |label: &str| cat.conn().execute(&format!("MATCH (n:{label}) RETURN count(n)")).unwrap().rows[0][0].as_i64().unwrap();
        assert_eq!((count("File"), count("Scope")), (6, 6), "no row lost, none doubled");
    }

    /// **The estimate of a reindexing starts from what changes** (ticket of 15 November 2026, « l'estimation
    /// d'une réindexation compte toute la source »): on a base already indexed, without debt, a reindexing of
    /// an unchanged source embeds nothing. It used to count the whole source as a first index, and at a slow
    /// rate it asked for a confirmation the work did not need.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn the_estimate_of_an_unchanged_reindexing_announces_no_vector() {
        let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n// {}\n", "x".repeat(120)))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::CatalogConfig { name: Some("estimate".into()), embedding_dim: 8, allow_mock_embedder: true, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source.clone(), journal.clone(), 0, Default::default()).join().expect("the index thread");
        let _ = std::fs::remove_file(&journal);
        assert_eq!(catalog.lock().unwrap().index_progress().unwrap().dense_missing(), 0, "indexed, without debt");
        // One character a second: the whole source would take far longer than the confirmation threshold.
        catalog.lock().unwrap().note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 1.0 }).unwrap();
        let e = estimate_of(source.as_ref(), Some(&catalog), false, &Default::default(), None).expect("the estimate");
        assert_eq!(e.vectors_seconds, Some(0), "nothing changed, nothing to embed: {e:?}");
        assert!(!e.needs_confirmation, "no confirmation for a reindexing that costs nothing: {e:?}");
    }

    /// **La garde des comptes du plein texte, dite à la fin d'un index**
    /// (25 octobre 2026) : le journal dit « vérifié » quand chaque entité a
    /// autant de documents que de lignes, l'état garde les comptes ; et un
    /// écart (ici, un document de plus dans l'index que de lignes dans la
    /// base) se compte, au lieu de passer en silence.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn la_fin_d_un_index_dit_les_comptes_du_plein_texte() {
        let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("comptes".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("le fil d'indexation");
        let lignes: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        let dus = catalog.lock().unwrap().index_progress().unwrap().dense_missing();
        assert_eq!(dus, 12, "six fichiers et six scopes sans embarqueur");
        assert_eq!(
            lignes.last().map(String::as_str),
            Some(format!("{DONE_LINE} — reste dû : {dus} morceau(x) sans vecteur — sans service d'embarquement, ou réclamés par un autre écrivain ; repris à l'index suivant").as_str()),
            "{lignes:?}"
        );
        assert!(
            lignes.iter().any(|l| l.starts_with("plein texte vérifié : autant de documents que de lignes")),
            "la fin d'un index dit les comptes : {lignes:?}"
        );
        let cat = catalog.lock().unwrap();
        let notes = cat.comptes_notes_du_plein_texte().expect("les comptes notés pour l'état");
        let scope = &notes[crate::code::SCOPE];
        assert!(scope["documents"].as_u64().unwrap() > 0 && scope["documents"] == scope["rows"], "{notes}");

        // Un document que la base n'a pas : l'écart se compte.
        let table = cat.resolve_search_target(crate::code::SCOPE).unwrap().parent_table;
        let handle = cat.fts_handles().get(&table).expect("le plein texte de Scope").clone();
        handle.add_document_json(u64::MAX - 7, &serde_json::json!({})).expect("un document fantôme");
        handle.commit().expect("commit");
        let comptes = cat.comptes_du_plein_texte();
        let (_, docs, lignes) = comptes.iter().find(|(e, _, _)| e == crate::code::SCOPE).expect("Scope compté").clone();
        assert_eq!(docs, lignes + 1, "un document de trop se compte : {comptes:?}");
    }

    /// **Probe, ignored: the host's nightly maintenance while code is re-indexed** (19 November 2026, lost words
    /// of the code base; `docs/lucivy/tickets/2026-11-19-l-index-de-code-a-perdu-des-mots-a-la-compaction.md`).
    /// One thread re-indexes a source whose files change every round (`spawn_index`, as the host's watcher does);
    /// another runs `fts_maintenance_nocturne` with the compaction, in a loop, on the same catalog — the host's
    /// path, `daemon_host` included in spirit. At the end, `check_dictionary` on every full-text handle: no word
    /// may be lost. `RAG3WEAVER_PROBE_ROUNDS` sets the rounds (default 40, about 10 min on luciepc; 120 rounds,
    /// 30 min). **Proved on 20 November 2026**: 534 ids lost under lucivy 4.3.10 (495 maintenances), 0 under
    /// 4.3.12 (431). No capacity guard: the lucivy it judges is the one `Cargo.lock` pins, always the crate's.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    #[ignore]
    fn the_nightly_compaction_during_reindexing_loses_no_word() {
        let rounds: u64 = std::env::var("RAG3WEAVER_PROBE_ROUNDS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
        let started = std::time::Instant::now();
        let files = 240u64;
        let source_at = |round: u64| -> Arc<dyn FileSource> {
            let fichiers: Vec<(String, String)> = (0..files)
                .map(|f| {
                    // A third of the files change each round; their words are new or come back.
                    let v = if f % 3 == round % 3 { round } else { round - round % 3 };
                    (
                        format!("src/m{}/f{f}.rs", f % 12),
                        format!(
                            "/// File {f}, version {v}: word{}x{} and note{}.\npub fn f{f}_v{v}(arg{}: u32) -> u32 {{\n    let local{}y{} = arg{} + {};\n    helper_{}(local{}y{})\n}}\n\npub fn helper_{}(x: u32) -> u32 {{ x * {} }}\n",
                            f % 37, v % 9, (f * 7 + v) % 131, v % 5, f % 29, v % 4, v % 5, v, (f + v) % 61, f % 29, v % 4, (f + v) % 61, f + 1
                        ),
                    )
                })
                .collect();
            Arc::new(Snapshot::new("depot", fichiers))
        };
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::CatalogConfig { name: Some("probe-lost-words".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let maintenance = {
            let (catalog, stop) = (catalog.clone(), stop.clone());
            std::thread::spawn(move || {
                let mut notes = Vec::new();
                while !stop.load(std::sync::atomic::Ordering::Relaxed) {
                    if let Some(note) = catalog.lock().unwrap().fts_maintenance_nocturne(jiff::Zoned::now().datetime(), 1.0, true) {
                        notes.push(note["summary"].as_str().unwrap_or("").to_string());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                notes
            })
        };
        for round in 0..rounds {
            let journal = new_index_journal().expect("journal");
            spawn_index(catalog.clone(), source_at(round), journal.clone(), 0, Default::default()).join().expect("the index thread");
            let _ = std::fs::remove_file(&journal);
        }
        stop.store(true, std::sync::atomic::Ordering::Relaxed);
        let notes = maintenance.join().unwrap();
        let cat = catalog.lock().unwrap();
        let mut lost = Vec::new();
        for (table, handle) in cat.fts_handles() {
            let check = handle.check_dictionary().expect("check_dictionary");
            for f in &check.fields {
                if f.unknown > 0 {
                    lost.push(format!("{table} {}: {} of {} referenced ids lost", f.field, f.unknown, f.referenced));
                }
            }
        }
        eprintln!("{rounds} rounds, {} maintenance(s) in {:.0} s; last: {:?}", notes.len(), started.elapsed().as_secs_f64(), notes.last());
        assert!(notes.len() >= 3, "the maintenance ran several times during the re-indexing: {}", notes.len());
        assert!(lost.is_empty(), "words lost:\n{}", lost.join("\n"));
    }

    /// **The noted full-text counts carry their date, and the nightly maintenance refreshes them** (ticket
    /// `docs/recherche/tickets/2026-11-15-l-etat-d-index-ne-voit-pas-les-orphelins-du-plein-texte.md`): the
    /// state read `fts_counts` from the end of the last full index only, and said « as many documents as rows »
    /// with figures weeks old while orphans existed. Here, the end of an index notes `measured_at_ms`; a ghost
    /// is then put in the full text, and a nightly maintenance that refuses to purge (ratio 0) refreshes the
    /// noted counts with its own reading: one more document than rows, one orphan, a newer date. No full index
    /// runs in between.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn the_nightly_maintenance_refreshes_the_noted_counts_with_their_orphans_and_date() {
        let fichiers: Vec<(String, String)> = (0..4).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::CatalogConfig { name: Some("counts-date".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        let before_index = crate::catalog::retard::now_ms();
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("the index thread");
        let _ = std::fs::remove_file(&journal);
        let mut cat = catalog.lock().unwrap();
        let noted = cat.comptes_notes_du_plein_texte().expect("the noted counts");
        let at_index_end = noted[crate::code::SCOPE]["measured_at_ms"].as_u64().unwrap_or(0);
        assert!(at_index_end >= before_index, "the end of an index dates its counts: {noted}");

        let table = cat.resolve_search_target(crate::code::SCOPE).unwrap().parent_table;
        let handle = cat.fts_handles().get(&table).expect("the full text of Scope").clone();
        handle.add_document_json(u64::MAX - 7, &serde_json::json!({})).expect("a ghost document");
        handle.commit().expect("commit");
        std::thread::sleep(std::time::Duration::from_millis(5));
        let night = jiff::Zoned::now().datetime();
        cat.fts_maintenance_nocturne(night, 0.0, false).expect("a nightly maintenance");
        let noted = cat.comptes_notes_du_plein_texte().expect("the noted counts");
        let scope = &noted[crate::code::SCOPE];
        assert_eq!(scope["documents"].as_u64(), scope["rows"].as_u64().map(|r| r + 1), "the ghost is counted: {noted}");
        assert_eq!(scope["orphans"], 1, "the maintenance reading names one orphan: {noted}");
        assert!(scope["measured_at_ms"].as_u64().unwrap_or(0) > at_index_end, "the counts carry the date of the maintenance: {noted}");
    }

    /// **Un Scope effacé après un redémarrage emporte son document plein texte**
    /// (ticket recherche du 14 novembre 2026, les orphelins de la base du dépôt :
    /// 8 809 documents vivants sans Scope). Le document d'un Scope est rangé sous
    /// l'offset de sa ligne, et `DeleteRecordNode` ne trouvait cet offset que
    /// dans le cache uuid → offset de la session, qui naît vide à l'ouverture.
    /// Ici : six fichiers indexés, le cache vidé comme par un redémarrage, puis
    /// la même source sans l'un d'eux ; ses Scope partent par la fin
    /// d'instantané, et leurs documents doivent partir avec eux.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn un_scope_efface_apres_un_redemarrage_emporte_son_document() {
        un_scope_efface_emporte_son_document(true);
    }

    /// **Le même effacement, sans redémarrage** : le cache connaît l'offset.
    /// Rouge lui aussi avant le correctif, ce qui a montré que le cache n'était
    /// pas la seule cause : la suppression lucivy n'était jamais validée, aucun
    /// nœud du drain ne commitait une table qui ne fait que perdre des lignes.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn un_scope_efface_sans_redemarrage_emporte_son_document() {
        un_scope_efface_emporte_son_document(false);
    }

    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    fn un_scope_efface_emporte_son_document(redemarrage: bool) {
        let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("orphelins".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        catalog.initialize().unwrap();
        // La forme des bases de Lucie (d'avant les versions de scope) : `Scope` porte son document.
        crate::code::register_code_schema_sans_versions(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let indexer = |fichiers: Vec<(String, String)>| {
            let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
            let journal = new_index_journal().expect("journal");
            spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("le fil d'indexation");
            let _ = std::fs::remove_file(&journal);
        };
        let comptes = || {
            let cat = catalog.lock().unwrap();
            cat.comptes_du_plein_texte().into_iter().find(|(e, _, _)| e == crate::code::SCOPE).expect("Scope compté")
        };
        indexer(fichiers.clone());
        let (_, docs, lignes) = comptes();
        assert_eq!(docs, lignes, "après le premier index, un document par Scope");
        // Le redémarrage de l'hôte : le cache de la session est vide.
        if redemarrage {
            catalog.lock().unwrap().node_id_cache().write().unwrap().clear();
        }
        indexer(fichiers[..5].to_vec());
        let (_, docs_apres, lignes_apres) = comptes();
        assert!(lignes_apres < lignes, "les Scope du fichier retiré sont partis du graphe ({lignes} → {lignes_apres})");
        assert_eq!(docs_apres, lignes_apres, "un document par Scope après le retrait : {docs_apres} documents pour {lignes_apres} Scope");
    }

    #[test]
    fn index_exige_un_catalogue_et_son_journal_est_attendable() {
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", [("a.rs".to_string(), "fn a() {}\n".to_string())]));
        let mut ctx = context(source);
        let e = IndexNode::new("index").execute(&mut ctx).expect_err("pas de catalogue");
        assert!(e.contains("catalog"), "{e}");
        // Le journal naît là où `wait` accepte d'attendre.
        let journal = new_index_journal().expect("journal");
        assert!(journal.starts_with(crate::dataflow::run_nodes::dossier_journaux()), "{}", journal.display());
        let _ = std::fs::remove_file(&journal);
        assert!(IndexNodeFactory.create("i", &serde_json::json!({"confirm": true})).is_ok());
    }

    /// **La provenance des vecteurs, au journal d'index** (lot du repli quand
    /// la carte est pleine, 15 novembre 2026) : après chaque passe, d'où sont
    /// venus les vecteurs ; et ce que l'embarqueur a dit (un repli), une fois.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn le_journal_d_index_dit_la_provenance_des_vecteurs_et_le_repli() {
        const REPLI: &str = "replié vers 127.0.0.1:9 à 10 h 00, cause : card-t7 à 1000 Mio libres, 11500 requis + 2048 de marge";
        #[derive(Default)]
        struct Provenant { dit: std::sync::atomic::AtomicBool, comptes: Mutex<Vec<(String, usize)>>, dits: Mutex<Vec<String>> }
        impl crate::embedder::Embedder for Provenant {
            fn embed(&self, textes: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                if !self.dit.swap(true, std::sync::atomic::Ordering::SeqCst) {
                    self.dits.lock().unwrap().push(REPLI.into());
                }
                self.comptes.lock().unwrap().push(("service 127.0.0.1:9".into(), textes.len()));
                Ok(vec![vec![0.5; 4]; textes.len()])
            }
            fn dim(&self) -> usize { 4 }
            fn name(&self) -> &str { "provenant" }
            fn distant(&self) -> bool { true }
            fn provenance_counts(&self) -> Vec<(String, usize)> {
                let mut total = std::collections::BTreeMap::<String, usize>::new();
                for (p, n) in std::mem::take(&mut *self.comptes.lock().unwrap()) {
                    *total.entry(p).or_default() += n;
                }
                total.into_iter().collect()
            }
            fn provenance_events(&self) -> Vec<String> {
                std::mem::take(&mut *self.dits.lock().unwrap())
            }
        }
        let fichiers: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", fichiers));
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("extension vecteur");
        let config = crate::CatalogConfig { name: Some("provenance".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(Provenant::default()), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("le fil d'indexation");
        let lignes: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        assert_eq!(lignes.iter().filter(|l| l.as_str() == REPLI).count(), 1, "le repli se dit une fois : {lignes:?}");
        const PREFIXE: &str = "provenance des vecteurs : service 127.0.0.1:9 : ";
        let embarques: usize = lignes.iter().filter_map(|l| l.strip_prefix(PREFIXE))
            .map(|r| r.strip_suffix(" morceau(x)").and_then(|n| n.parse::<usize>().ok()).unwrap_or_else(|| panic!("ligne de provenance mal formée : {r}")))
            .sum();
        assert_eq!(embarques, 12, "chaque morceau embarqué a sa provenance au journal : {lignes:?}");
        assert!(lignes.last().is_some_and(|l| l.starts_with(DONE_LINE)), "la dernière ligne reste le contrat : {lignes:?}");
    }

    /// **The index journal says the texts cut to the service's cap and the
    /// tokens truncated by the model** (c7, 16 November 2026 : the cut was
    /// counted but went only to the catalog's event bus, which the journal does
    /// not read ; the README promised a line that was never written).
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn the_index_journal_says_texts_cut_to_the_cap_and_tokens_truncated() {
        #[derive(Default)]
        struct Cutting { calls: std::sync::atomic::AtomicUsize }
        impl crate::embedder::Embedder for Cutting {
            fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                self.calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                Ok(vec![vec![0.5; 4]; texts.len()])
            }
            fn dim(&self) -> usize { 4 }
            fn name(&self) -> &str { "cutting" }
            fn distant(&self) -> bool { true }
            // After the first call : 3 texts cut to 12 000 characters, 2 truncated at 512 tokens.
            fn char_truncations(&self) -> Option<(usize, usize)> {
                (self.calls.load(std::sync::atomic::Ordering::SeqCst) > 0).then_some((3, 12_000))
            }
            fn troncatures(&self) -> Option<(usize, usize)> {
                (self.calls.load(std::sync::atomic::Ordering::SeqCst) > 0).then_some((2, 512))
            }
        }
        let files: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", files));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("vector extension");
        let config = crate::CatalogConfig { name: Some("cuts".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(Cutting::default()), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("the index thread");
        let lines: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        let cut: Vec<&String> = lines.iter().filter(|l| l.starts_with("3 texte(s) coupé(s) à 12000 caractères avant l'envoi au service « cutting »")).collect();
        assert_eq!(cut.len(), 1, "the cut is said once : {lines:?}");
        let truncated: Vec<&String> = lines.iter().filter(|l| l.starts_with("2 texte(s) tronqué(s) à 512 jetons par « cutting »")).collect();
        assert_eq!(truncated.len(), 1, "the token truncation is said once : {lines:?}");
        assert!(lines.last().is_some_and(|l| l.starts_with(DONE_LINE)), "the last line stays the contract : {lines:?}");
    }

    /// **An index whose measured rate cannot be noted still ends, and says so**
    /// (18 November 2026) : a remote embedder without an address (provider
    /// `compatible`) failed the index after 512 chunks or more, on « embedding
    /// rate provenance is unknown », the vectors already written.
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn an_index_whose_rate_cannot_be_noted_still_ends_and_says_so() {
        struct Anonymous;
        impl crate::embedder::Embedder for Anonymous {
            fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                Ok(vec![vec![0.5; 4]; texts.len()])
            }
            fn dim(&self) -> usize { 4 }
            fn name(&self) -> &str { "anonymous" }
            fn distant(&self) -> bool { true }
        }
        let files: Vec<(String, String)> = (0..320).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", files));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("vector extension");
        let config = crate::CatalogConfig { name: Some("anonymous".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(Anonymous), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("the index thread");
        let lines: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        assert!(catalog.lock().unwrap().index_progress().unwrap().dense_missing() == 0, "every chunk embedded : {lines:?}");
        assert_eq!(lines.iter().filter(|l| l.starts_with("débit d'embarquement mesuré non noté")).count(), 1, "the unnoted rate is said once : {lines:?}");
        assert!(lines.last().is_some_and(|l| l.starts_with(DONE_LINE)), "the index ends : {lines:?}");
    }

    /// **The index journal names the chunks the model truncated** (19 November
    /// 2026 : 67 chunks of real traffic cut at 512 tokens by granite in 40 minutes,
    /// and nobody could say which).
    #[cfg(all(feature = "rag3db-native", feature = "code"))]
    #[test]
    fn the_index_journal_names_the_chunks_the_model_truncated() {
        #[derive(Default)]
        struct Naming { count: std::sync::atomic::AtomicUsize }
        impl crate::embedder::Embedder for Naming {
            fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
                let n = texts.iter().filter(|t| t.contains("f3()")).count();
                self.count.fetch_add(n, std::sync::atomic::Ordering::SeqCst);
                Ok(vec![vec![0.5; 4]; texts.len()])
            }
            fn dim(&self) -> usize { 4 }
            fn name(&self) -> &str { "naming" }
            fn distant(&self) -> bool { true }
            fn troncatures(&self) -> Option<(usize, usize)> { Some((self.count.load(std::sync::atomic::Ordering::SeqCst), 512)) }
            fn was_truncated(&self, text: &str) -> bool { text.contains("f3()") }
        }
        let files: Vec<(String, String)> = (0..6).map(|i| (format!("src/f{i}.rs"), format!("pub fn f{i}() -> u32 {{ {i} }}\n"))).collect();
        let source: Arc<dyn FileSource> = Arc::new(Snapshot::new("depot", files));
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let ext = crate::backend::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}"));
        crate::connection::DbConnection::execute(&conn, &format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("vector extension");
        let config = crate::CatalogConfig { name: Some("naming".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(Naming::default()), config);
        catalog.initialize().unwrap();
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let catalog = Arc::new(Mutex::new(catalog));
        let journal = new_index_journal().expect("journal");
        spawn_index(catalog.clone(), source, journal.clone(), 0, Default::default()).join().expect("the index thread");
        let lines: Vec<String> = std::fs::read_to_string(&journal).unwrap().lines().map(String::from).collect();
        let _ = std::fs::remove_file(&journal);
        let named: Vec<&String> = lines.iter().filter(|l| l.contains("coupé(s) à 512 jetons par le modèle : ")).collect();
        assert_eq!(named.len(), 1, "the truncated chunks are named once : {lines:?}");
        assert!(named[0].contains("f3"), "the chunk of f3 is named : {}", named[0]);
        assert!(!named[0].contains("f4"), "and only it : {}", named[0]);
        assert!(lines.last().is_some_and(|l| l.starts_with(DONE_LINE)), "the last line stays the contract : {lines:?}");
    }

    /// **Two index journals created in the same millisecond are two files**
    /// (16 November 2026 : two witnesses run in parallel wrote into one journal,
    /// named by the millisecond and the pid only ; a host starting two indexes in
    /// the same millisecond would do the same).
    #[test]
    fn two_index_journals_created_together_are_distinct() {
        let journals: Vec<std::path::PathBuf> = (0..64).map(|_| new_index_journal().expect("journal")).collect();
        let distinct: std::collections::BTreeSet<&std::path::PathBuf> = journals.iter().collect();
        for j in &journals {
            let _ = std::fs::remove_file(j);
        }
        assert_eq!(distinct.len(), journals.len(), "every journal has its own file");
    }
}
