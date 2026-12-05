//! A backend is a manifest, payload schemas and explicitly exposed graph tools.
//! No domain vocabulary lives in this module. One host owns the catalogue.
use crate::dataflow::{
    build_definition, builtin_graph_tools, port_value_to_checkpoint,
    reactor::{Reactor, ReactorHandle},
    DataflowRuntime, GraphDefinition, GraphTool, NodeRegistry, NodeTypePolicy, ServiceRegistry,
};
use crate::{
    catalog::Catalog,
    config::{CatalogConfig, EntityConfig, RelationDef},
    connection::DbConnection,
    embedder::Embedder,
    json_schema::JsonSchemaMapping,
    search_backend::MoteurTexte,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

/// Le nom de l'extension vectorielle du bâti : le défaut de
/// `vector_extension`, et ce que les gabarits livrés déclarent.
pub const DEFAULT_VECTOR_EXTENSION: &str = "vector";

/// **The start of the refusal for a tool without a declared graph** (`graph_json`): shared with the route `/ide/graphe`,
/// which answers it as a fact of the tool (`sans_graphe`) and not as a missing resource (ED's review of the IDE in
/// several windows, slice 4: matching the text in two places would let a rewording fall back to a 404 unseen).
pub const GRAPH_PAS_D_OUTIL: &str = "graph : pas d'outil";

fn default_vector_extension() -> PathBuf {
    PathBuf::from(DEFAULT_VECTOR_EXTENSION)
}

/// **The key `file_access` of a manifest**: a list of roots, or `"*"` for every file.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(untagged)]
pub enum FileAccess {
    Roots(Vec<PathBuf>),
    /// `"*"`; any other text is refused at the load.
    Everything(String),
}

/// **La clé `teammate` d'un manifeste** : la politique de l'équipier d'une tâche
/// (page 07-novembre-2026-everything-declarative/01, § 1). Absente : les défauts.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct TeammatePolicy {
    /// Les pas qui n'aboutissent pas d'affilée (le tour entier en erreur) avant
    /// que l'équipier s'arrête en `ended "erreur : …"`. Sous ce nombre, l'échec
    /// s'écrit dans la boîte et le pas suivant repart de la frontière.
    #[serde(default = "TeammatePolicy::trois")]
    pub max_failed_steps: u32,
    /// Au-delà de ces secondes, un appel d'outil qui attend encore (un index qui
    /// tient l'écriture) le dit dans la boîte, et continue d'attendre : rien
    /// n'est abandonné, rien ne part en double.
    #[serde(default = "TeammatePolicy::vingt")]
    pub tool_wait_notice_s: u64,
    /// Après un arrêt de l'hôte, l'équipier dont la demande n'a pas de fin
    /// reprend à sa frontière au redémarrage (le défaut) ; `false` le laisse en
    /// attente, sa boîte dit pourquoi.
    #[serde(default = "TeammatePolicy::oui")]
    pub resume_after_restart: bool,
    /// **The pair mode** (page 05 of 19 Nov 2026, rag3weaver-archi): the task's agent is seen by
    /// the Claude Code sessions as one of them, through an entry the host holds in their registry
    /// while the teammate runs. Off by default; one paired task per host.
    #[serde(default)]
    pub pair: bool,
    /// **A reply cut at max_tokens is relaunched within the step** (page 19-11-2026/06 of
    /// rag3weaver-archi: lucivy 03's steps were cut at 3 930 reasoning tokens of 4 096, each ending
    /// the step): at most this many times per step. Default: 2.
    #[serde(default = "TeammatePolicy::cut_relaunches_per_step_default")]
    pub cut_relaunches_per_step: usize,
    /// The text of that relaunch, after the cut's note (`cut_reply`).
    #[serde(default = "TeammatePolicy::cut_relaunch_text_default")]
    pub cut_relaunch_text: String,
    /// **The verification gate** (the night replays of 21 Nov 2026: a fix said « implemented and
    /// verified » on a tree that did not compile): commands played in the task's tree, through the
    /// gate and the sandbox, before the teammate may end. A red one gives one more step with its
    /// output; still red after `verify_relaunches`, the task ends as a failure. Empty: no gate.
    #[serde(default)]
    pub verify: Vec<String>,
    /// How many more steps a red verification gives. Default: 2.
    #[serde(default = "TeammatePolicy::verify_relaunches_default")]
    pub verify_relaunches: usize,
    /// **fetch** (the teammate's base, 20 November 2026): what the teammate may read on the web.
    #[serde(default)]
    pub fetch: FetchPolicy,
    /// **web_search** (the teammate's base, 20 November 2026): the teammate's search by Gemini's grounding.
    #[serde(default)]
    pub web_search: WebSearchPolicy,
    /// **The browser family** (`teammate.browser`, tty, 21 November 2026): absent, the teammate has no browser tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub browser: Option<BrowserPolicy>,
    /// **The teammate's background commands** (`teammate.background`, Lucie, 22 November 2026): how many may run at
    /// once, their default time and the time they may not pass.
    #[serde(default)]
    pub background: BackgroundPolicy,
    /// **A step's output limit** (Lucie, 23 Nov 2026: the chat's 4 096, thinking included on Vertex, gave empty
    /// replies; « il faut au moins 40 000 »): 16 384 by default, 40 000 in the code template; capped by the model's
    /// declared maximum.
    #[serde(default = "TeammatePolicy::max_output_tokens_default")]
    pub max_output_tokens: usize,
    /// **What a step_done without a word is told** (Lucie's trial of 23 Nov 2026): in a turn opened by a human, a
    /// step_done is refused while the step wrote no text, with this message; twice refused, the step ends on a human
    /// line. Declared in the template, said to the model as it is.
    #[serde(default = "TeammatePolicy::text_first_default")]
    pub text_first: String,
    /// **The head of the teammate's prompt** (the isolated calls of 23 Nov 2026: without it, tool calls only; with
    /// it, a text first 3 times in 3): the user reads only the text of the replies, so it comes first.
    #[serde(default = "TeammatePolicy::reply_first_default")]
    pub reply_first: String,
    /// **Where an agent works** (Lucie, 23 Nov 2026: « oui absolument »): `in_place`, in the user's folder itself, by
    /// default; `copy`, in a worktree of its own. Another task already open on the same repository makes a copy anyway.
    #[serde(default)]
    pub workspace: WorkspaceMode,
    /// **Un fournisseur qui ne répond pas n'est pas un pas raté** (8 novembre
    /// 2026, essai 3 : des 429 RESOURCE_EXHAUSTED arrêtaient l'équipier par
    /// `max_failed_steps`). Un quota dépassé (429) ou un service en panne (5xx,
    /// la connexion) fait attendre ces secondes avant le même pas, doublées à
    /// chaque refus d'affilée jusqu'à dix fois plus : au moins une fenêtre de
    /// quota par minute. Défaut : 60.
    #[serde(default = "TeammatePolicy::soixante")]
    pub quota_wait_s: u64,
    /// Les refus du fournisseur d'affilée avant que l'équipier s'arrête en le
    /// disant (une attente qui ne finit jamais n'est pas un travail). Un quota
    /// épuisé (par jour, de dépense) arrête tout de suite. Défaut : 10.
    #[serde(default = "TeammatePolicy::dix")]
    pub max_unavailable_steps: u32,
    /// **L'attente du superviseur est bornée** (c7, 15 novembre 2026) : une demande restée
    /// sans ligne de l'équipier après sa relance attend le superviseur au plus ces secondes ;
    /// au-delà, la tâche finit « sans réponse de l'équipier », un échec nommé. Un équipier
    /// muet ne suspend pas son superviseur pour toujours. Défaut : 1800.
    #[serde(default = "TeammatePolicy::mille_huit_cents")]
    pub reply_wait_s: u64,
    /// **A path the user wrote is read without a card** (Lucie, 23 Nov 2026, ~21 h): a path outside the task's roots,
    /// written in a human's request of the turn, is granted to the task's agent for reading for these minutes. 0 turns
    /// it off. Default: 10.
    #[serde(default = "TeammatePolicy::mentioned_path_grant_min_default")]
    pub mentioned_path_grant_min: u64,
    /// **What bounds a step is its context** (S1, 18 Nov 2026): once the last model call of a
    /// step carried more tokens than this (prompt and completion, as the provider counts them),
    /// work tools are refused and the teammate is told to declare step_done. The steps of the
    /// D6 campaign peaked at 14 to 21 k. Default: 64 000.
    #[serde(default = "TeammatePolicy::step_context_tokens_default")]
    pub step_context_tokens: usize,
    /// **The share of the model's window a step may fill** (24 Nov 2026: a step of a million-token model stopped at
    /// 64 000 in the middle of its search): the step's bound is the larger of `step_context_tokens` and this share of
    /// the window the model's calls say. Default: 0.25.
    #[serde(default = "TeammatePolicy::step_context_share_default")]
    pub step_context_share: f64,
    /// A safety bound on the work tool calls of a step, against a loop that never ends.
    /// Default: 60 (the former fixed budget was 12).
    #[serde(default = "TeammatePolicy::max_tool_calls_per_step_default")]
    pub max_tool_calls_per_step: usize,
    /// **The net of the task's files** (30 Nov 2026): after each tool, what changed in the task's space is checked
    /// (`dataflow/change_checks.json`), and a change no edit announced goes to the gate. Off by default until its cost
    /// is measured on real tasks.
    #[serde(default)]
    pub watch_changes: bool,
    /// A safety bound on the model calls of a step, passed as the step's `max_iterations`
    /// (the host's chat turn defaults to 12 otherwise). At most 100. Default: 40.
    #[serde(default = "TeammatePolicy::max_model_calls_per_step_default")]
    pub max_model_calls_per_step: usize,
    /// **The next step sees what the previous one did** (S2, 18 Nov 2026): the `Previous step`
    /// block of the next frontier (files read with their range, files written, the last command
    /// and the end of its output, the last text) is bounded by these characters. Default: 8 000.
    #[serde(default = "TeammatePolicy::carry_over_chars_default")]
    pub carry_over_chars: usize,
    /// **The `Previous step` block by a declared scripted node** (21 November 2026): the type name of a node of the
    /// backend's `nodes/` folder (the shipped `PreviousStep`, or one's own), read again at each step; its `.ts`
    /// edited serves at the next step. A script that fails never breaks the step: the Rust block serves, and the box
    /// says why. Absent: the Rust block.
    #[serde(default)]
    pub carry_over_node: Option<String>,
    /// The configuration of that node (`{"style": "compact"}` for the shipped one). Absent: its defaults.
    #[serde(default)]
    pub carry_over_node_config: serde_json::Value,
    /// **The agent this task continues** (21 November 2026): its stable key, `agent:<key>` (a bare key is
    /// prefixed). Declared, a new task is that agent again, with its memory (the reviewer who takes up its work on
    /// the next lot); absent, the host strikes a key when the task opens (`agent:<task>-<6 hex>`).
    #[serde(default)]
    pub agent: Option<String>,
}

impl TeammatePolicy {
    fn trois() -> u32 {
        3
    }
    fn vingt() -> u64 {
        20
    }
    fn oui() -> bool {
        true
    }
    fn soixante() -> u64 {
        60
    }
    fn dix() -> u32 {
        10
    }
    fn mille_huit_cents() -> u64 {
        1800
    }
    fn step_context_share_default() -> f64 {
        0.25
    }
    fn step_context_tokens_default() -> usize {
        64_000
    }
    fn max_tool_calls_per_step_default() -> usize {
        60
    }
    fn max_model_calls_per_step_default() -> usize {
        40
    }
    fn carry_over_chars_default() -> usize {
        8_000
    }
}

impl TeammatePolicy {
    fn cut_relaunches_per_step_default() -> usize {
        2
    }
    fn verify_relaunches_default() -> usize {
        2
    }
    fn max_output_tokens_default() -> usize {
        16_384
    }
    fn cut_relaunch_text_default() -> String {
        "Your reply was cut at the output limit before a complete tool call, and thinking counts in that limit. Think \
         less; if you were writing a large file, write it in parts: a first part with write, then the rest with \
         insert_lines, or several smaller files. Then call one tool now, or step_done."
            .into()
    }
}

impl TeammatePolicy {
    fn reply_first_default() -> String {
        include_str!("../templates/teammate/prompts/reply_first.md").trim().into()
    }

    fn mentioned_path_grant_min_default() -> u64 {
        10
    }
    fn text_first_default() -> String {
        include_str!("../templates/teammate/prompts/text_first.md").trim().into()
    }
}

impl Default for TeammatePolicy {
    fn default() -> Self {
        TeammatePolicy {
            max_failed_steps: Self::trois(),
            tool_wait_notice_s: Self::vingt(),
            resume_after_restart: Self::oui(),
            quota_wait_s: Self::soixante(),
            max_unavailable_steps: Self::dix(),
            reply_wait_s: Self::mille_huit_cents(),
            mentioned_path_grant_min: Self::mentioned_path_grant_min_default(),
            step_context_tokens: Self::step_context_tokens_default(),
            step_context_share: Self::step_context_share_default(),
            max_tool_calls_per_step: Self::max_tool_calls_per_step_default(),
            watch_changes: false,
            max_model_calls_per_step: Self::max_model_calls_per_step_default(),
            carry_over_chars: Self::carry_over_chars_default(),
            carry_over_node: None,
            carry_over_node_config: serde_json::Value::Null,
            agent: None,
            pair: false,
            cut_relaunches_per_step: Self::cut_relaunches_per_step_default(),
            cut_relaunch_text: Self::cut_relaunch_text_default(),
            verify: Vec::new(),
            verify_relaunches: Self::verify_relaunches_default(),
            fetch: FetchPolicy::default(),
            web_search: WebSearchPolicy::default(),
            browser: None,
            background: BackgroundPolicy::default(),
            max_output_tokens: Self::max_output_tokens_default(),
            text_first: Self::text_first_default(),
            reply_first: Self::reply_first_default(),
            workspace: WorkspaceMode::default(),
        }
    }
}

/// See [`TeammatePolicy::workspace`].
#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceMode {
    #[default]
    InPlace,
    Copy,
}

/// **What the teammate may read on the web** (`teammate.fetch`, 20 November 2026): the schemes allowed, the hosts
/// refused (a name refuses its subdomains too), whether a local address (this host, the local network) is allowed —
/// refused by default —, the bound of a page's text, and the time a request may take.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct FetchPolicy {
    pub schemes: Vec<String>,
    pub deny_hosts: Vec<String>,
    pub allow_local: bool,
    pub max_bytes: usize,
    pub timeout_s: u64,
}

/// **The teammate's search** (`teammate.web_search`, 20 November 2026): the sources given at most, the model the
/// search runs on (a Gemini on Vertex; absent, the host's `VERTEX_MODEL` or the regime's default), an endpoint that
/// replaces Vertex's address (a proxy or a test; absent, Vertex for the host's `GOOGLE_CLOUD_PROJECT` and
/// `GOOGLE_CLOUD_LOCATION`), and the time a search may take.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct WebSearchPolicy {
    pub max_sources: usize,
    pub model: Option<String>,
    pub endpoint: Option<String>,
    pub timeout_s: u64,
}

/// **What the teammate may do in the browser** (`teammate.browser`, tty, 21 November 2026): the domains its pages may
/// be on (a name allows its subdomains; empty, nothing is allowed), the bound of a page read, and the time a command
/// to the extension may take.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct BrowserPolicy {
    pub domains: Vec<String>,
    pub max_chars: usize,
    pub timeout_s: u64,
}

/// **The bounds of the teammate's background commands** (Lucie, 22 November 2026): at most `max` at once in a task;
/// a command given no `timeout_s` is stopped after `default_timeout_s` (10 minutes); none may ask more than
/// `max_timeout_s`, and « never » (`timeout_s: 0`) is only for a declared server.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields, default)]
pub struct BackgroundPolicy {
    pub max: usize,
    pub default_timeout_s: u64,
    pub max_timeout_s: u64,
}

impl Default for BackgroundPolicy {
    fn default() -> Self {
        BackgroundPolicy { max: 4, default_timeout_s: 600, max_timeout_s: 1800 }
    }
}

impl Default for BrowserPolicy {
    fn default() -> Self {
        BrowserPolicy { domains: Vec::new(), max_chars: 20_000, timeout_s: 20 }
    }
}

impl Default for WebSearchPolicy {
    fn default() -> Self {
        WebSearchPolicy { max_sources: 8, model: None, endpoint: None, timeout_s: 60 }
    }
}

impl Default for FetchPolicy {
    fn default() -> Self {
        FetchPolicy { schemes: vec!["https".into(), "http".into()], deny_hosts: Vec::new(), allow_local: false, max_bytes: 100_000, timeout_s: 20 }
    }
}

/// **The secrets of a backend** (`secrets`, 21 November 2026): the patterns a masked entity's text fields are masked
/// with — `{name, kind: prefix | bearer | pem, …}`, the form of `crate::script::secrets::patterns_from`.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SecretsDeclared {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patterns: Option<Value>,
}

impl BackendManifest {
    /// The patterns the backend masks with: its `secrets.patterns`, else the shipped list.
    pub fn secret_patterns(&self) -> Result<Vec<crate::script::secrets::Pattern>, String> {
        match self.secrets.as_ref().and_then(|s| s.patterns.as_ref()) {
            Some(p) => crate::script::secrets::patterns_from(p).map_err(|e| format!("secrets.patterns: {e}")),
            None => Ok(crate::script::secrets::shipped_patterns().to_vec()),
        }
    }
}

/// The service under which the backend's secret patterns reach the write nodes (`writes.mask_secrets`).
pub const SECRETS_SERVICE: &str = "backend_secrets";

/// **The session archived as it goes** (page 07 of 18 Nov 2026, rag3weaver-archi): the `memory`
/// key of a backend manifest. The host writes each turn to the memory of `bilans.memoire`
/// (`put_turn`) and, past `slice_tokens` since the last archived turn, has the archivist file the
/// slice in the background (`archive_slice`).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SessionArchive {
    /// The tokens of a slice (ceil(characters / 4) of the session's turns). Default: 50 000.
    #[serde(default = "SessionArchive::slice_tokens_default")]
    pub slice_tokens: usize,
    /// The turns are written to the memory and its index. Off: no slice closes. Default: on.
    #[serde(default = "SessionArchive::on")]
    pub index_turns: bool,
    /// The share of the model's window past which a chat turn compacts first. Default: 0.8.
    #[serde(default = "SessionArchive::compact_at_default")]
    pub compact_at: f64,
    /// The last turns kept raw after a compaction. Default: 2.
    #[serde(default = "SessionArchive::keep_turns_default")]
    pub keep_turns: usize,
}

impl SessionArchive {
    fn slice_tokens_default() -> usize {
        50_000
    }
    fn on() -> bool {
        true
    }
    fn compact_at_default() -> f64 {
        0.8
    }
    fn keep_turns_default() -> usize {
        2
    }
}

impl Default for SessionArchive {
    fn default() -> Self {
        SessionArchive { slice_tokens: Self::slice_tokens_default(), index_turns: Self::on(), compact_at: Self::compact_at_default(), keep_turns: Self::keep_turns_default() }
    }
}

/// **Tools of another backend, offered to this one's agent** (23 Nov 2026: the agent of a code backend reaches the
/// long-term memory it declares, its views to come): the other backend's manifest, relative to this one, and the names of
/// its tools offered here. The list is the manifest's, chosen by its user; nothing in the code names a tool.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ToolImport {
    pub backend: PathBuf,
    pub tools: Vec<String>,
}

/// La clé `bilans` d'un manifeste : la mémoire où le juge range ses fiches.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BilansDeclares {
    pub memoire: PathBuf,
    /// **Le plafond du juge** : au plus ce nombre de runs jugés par heure glissante
    /// pour ce backend (chaque jugement coûte au moins un appel au modèle du juge) ;
    /// au-delà, le run n'est pas jugé et le saut est dit. Défaut : 20, comme le
    /// juge du hook de Claude Code (`recall_judge_max_per_hour`).
    #[serde(default = "BilansDeclares::vingt")]
    pub max_per_hour: u32,
}

impl BilansDeclares {
    fn vingt() -> u32 {
        20
    }
}


/// `fts` du manifeste : ce que l'hôte fait du plein texte de ce backend.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FtsPolicy {
    /// La maintenance nocturne ; absente, celle par défaut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub maintenance: Option<FtsMaintenancePolicy>,
    /// **The bounds of lucivy's lookup cache** (lucivy 4.6.2, 5 December 2026), fixed when a full-text index is
    /// created; an existing index keeps its own. Absent: lucivy's defaults (born at 64 KiB, grown up to 64 MiB). A host
    /// with many bases (nect4r, the hosted index) bounds it here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lookup_cache: Option<FtsLookupCache>,
}

/// `fts.lookup_cache` of the manifest: lucivy's `lookup_cache_min_slots` and `lookup_cache_max_slots`, either or both.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FtsLookupCache {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_slots: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_slots: Option<u32>,
}

/// **La maintenance nocturne du plein texte** (15 novembre 2026, c7) : chaque nuit à `at` (heure
/// locale), sur chaque table plein texte du backend ouvert, le relevé à blanc puis la purge des
/// orphelins si leur part des vivants ne dépasse pas `max_purge_ratio`, puis la compaction (segments
/// et dictionnaire) si `compact`. Au-delà du ratio, rien n'est purgé et l'état le dit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FtsMaintenancePolicy {
    #[serde(default = "FtsMaintenancePolicy::oui")]
    pub enabled: bool,
    /// `HH:MM`, heure locale.
    #[serde(default = "FtsMaintenancePolicy::trois_heures_trente")]
    pub at: String,
    #[serde(default = "FtsMaintenancePolicy::cinq_centiemes")]
    pub max_purge_ratio: f64,
    #[serde(default = "FtsMaintenancePolicy::oui")]
    pub compact: bool,
}

impl FtsMaintenancePolicy {
    fn oui() -> bool { true }
    fn trois_heures_trente() -> String { "03:30".into() }
    fn cinq_centiemes() -> f64 { 0.05 }
    /// L'heure `at`, lue.
    pub fn heure(&self) -> Result<jiff::civil::Time, String> {
        format!("{}:00", self.at).parse().map_err(|e| format!("fts.maintenance.at « {} » : {e} (HH:MM attendu)", self.at))
    }
}

impl Default for FtsMaintenancePolicy {
    fn default() -> Self {
        Self { enabled: true, at: Self::trois_heures_trente(), max_purge_ratio: Self::cinq_centiemes(), compact: true }
    }
}

impl BackendManifest {
    /// La maintenance nocturne de ce backend : celle du manifeste, ou celle par défaut.
    /// The bounds of lucivy's lookup cache for the full-text indexes this backend creates (`fts.lookup_cache`).
    pub fn fts_lookup_cache(&self) -> FtsLookupCache {
        self.fts.as_ref().and_then(|f| f.lookup_cache).unwrap_or_default()
    }

    pub fn fts_maintenance(&self) -> FtsMaintenancePolicy {
        self.fts.as_ref().and_then(|f| f.maintenance.clone()).unwrap_or_default()
    }
}

/// See [`BackendManifest::index_offer`].
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct IndexOffer {
    /// Files or folders at a folder's root that make it a code or docs project.
    pub markers: Vec<String>,
}

/// **The highlighting at display time** ([`BackendManifest::highlights`], 1 December 2026, ticket
/// 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Highlights {
    /// The time the sparse service has to return its positions (`options.highlights = "sparse"`), in milliseconds;
    /// beyond it the chunk falls back on the query words and the response says so. 1000 by default: the page never
    /// waits on its highlighting. A sparse service reached from afar (another machine, a tunnel) declares a longer one.
    #[serde(default = "Highlights::default_sparse_timeout_ms")]
    pub sparse_timeout_ms: u64,
}

impl Highlights {
    fn default_sparse_timeout_ms() -> u64 {
        crate::dataflow::highlight_nodes::DELAI_DU_CREUX.as_millis() as u64
    }
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Default for Highlights {
    fn default() -> Self {
        Self { sparse_timeout_ms: Self::default_sparse_timeout_ms() }
    }
}

/// **The opening of the backend, said** ([`BackendManifest::opening`], 2 December 2026, ticket
/// 2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes: a reopening of 15 s said nothing).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Opening {
    /// Beyond this many milliseconds, the host's journal says the opening was slow, with its longest step. 10 000 by
    /// default.
    #[serde(default = "Opening::default_warn_after_ms")]
    pub warn_after_ms: u64,
}

impl Opening {
    fn default_warn_after_ms() -> u64 {
        10_000
    }
    fn is_default(&self) -> bool {
        *self == Self::default()
    }
}

impl Default for Opening {
    fn default() -> Self {
        Self { warn_after_ms: Self::default_warn_after_ms() }
    }
}

/// What a free graph may use ([`BackendManifest::graph_runs`]).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphRuns {
    /// The node types a free graph may name; any other is refused by `forbidden_node_type`.
    pub nodes: Vec<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BackendManifest {
    pub version: u32,
    /// Storage admission only; never performs an implicit migration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub storage: Option<crate::storage_inspection::StorageRequirement>,
    /// **La nature du backend**, déclarée par le gabarit qu'il instancie (c7,
    /// 7 novembre 2026) : `code` (un dépôt : worktree, branche), `memory` (la
    /// mémoire), `project` (un projet rag3weaver déclaratif). C'est ainsi que
    /// la page le range (« Dépôts », « Mémoire », « Projets ») ; absent, l'hôte
    /// replie sur ce qu'il voit (un espace de travail, un dépôt git) et le dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<BackendKind>,
    /// Script sources and hook resources are chosen by the host, never tool callers.
    #[serde(default)]
    pub scripts: BTreeMap<String, PathBuf>,
    pub name: String,
    pub database: PathBuf,
    /// La déclaration d'avant de l'embarquement dense. Gardée : c'est un
    /// alias de `models.embed` — l'une ou l'autre, pas les deux.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embeddings: Option<EmbeddingService>,
    /// **Les modèles, par capacité** — en local, en service à nous, ou chez
    /// un tiers : la même déclaration pour toutes
    /// (`crate::model_source::ModelSource`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub models: crate::model_source::Modeles,
    /// **Which model plays each role, for this folder** (28 Nov 2026): a role and its ordered model names, in the place
    /// of the shipped and the user's roles of that name (`templates/models/roles.json`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub roles: BTreeMap<String, Vec<String>>,
    /// **Les activations nommées** (décision de c7, 14 novembre 2026 : « une
    /// abstraction, pas trois configs qui divergent ») : un fournisseur déclaré
    /// une fois, que chaque déclaration de `models` cite par son nom
    /// (`"activation": "<nom>"`). Les déclarations qui citent le même nom
    /// partagent son processus, sa coordination et son éviction. Résolues au
    /// chargement ([`resoudre_les_activations`]) ; un nom cité absent est un refus.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub activations: BTreeMap<String, crate::model_source::activation::Activation>,
    /// **L'extension vectorielle** : un **nom** (`vector`, le défaut) veut
    /// dire « celle du bâti », trouvée par [`PreparedBackend::vector_extension_path`] ;
    /// un **chemin** (un séparateur, ou le nom de fichier entier) est un
    /// forçage, relatif au manifeste.
    #[serde(default = "default_vector_extension")]
    pub vector_extension: PathBuf,
    pub entities: BTreeMap<String, BackendEntity>,
    /// **The entities declared in their own file** (brick 7a, 1 December 2026): `entities/<name>.json` beside the
    /// manifest, by name, the file's path relative to the backend; the others come from the manifest. Filled at load.
    #[serde(skip)]
    pub entity_files: BTreeMap<String, String>,
    /// **The relations declared in their own file** (brick 7d): `relations/<name>.json`, by name.
    #[serde(skip)]
    pub relation_files: BTreeMap<String, String>,
    #[serde(default)]
    pub relations: HashMap<String, BackendRelation>,
    /// **The highlighting at display time**: the sparse service's budget ([`Highlights`]).
    #[serde(default, skip_serializing_if = "Highlights::is_default")]
    pub highlights: Highlights,
    /// **The opening, said**: the threshold beyond which a slow opening is said ([`Opening`]).
    #[serde(default, skip_serializing_if = "Opening::is_default")]
    pub opening: Opening,
    /// Only these attachments become tools. Bindings cannot be overridden by callers.
    pub tools: BTreeMap<String, ToolAttachment>,
    /// **L'agent du backend** : son nom, que la boucle de l'équipier dit (« Algareth »). Absent : « équipier ».
    /// Une tâche le surcharge (`Surcharges::nom_de_l_agent`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<AgentDuBackend>,
    /// **Les graphes réactifs, à côté des outils et jamais parmi eux.** Un
    /// outil est appelé par l'agent, une réaction par un événement du bus ;
    /// le moteur fait déjà respecter la distinction, et c'est lui qui me l'a
    /// apprise — déclarer une fiche réactive dans `tools` faisait refuser le
    /// manifeste **entier**. Sa liste blanche est la sienne
    /// ([`crate::backend_code::reaction_nodes`]) et n'ouvre aucune capacité
    /// de fichier ni de commande. Proposition du 5 octobre 2026
    /// (`docs/5-octobre-2026-00h00/01`), tranchée par l'orchestration.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub reactions: BTreeMap<String, ReactionAttachment>,
    /// **Où l'hôte tient les cases d'écran de portée `hôte`** (les graphes de clic des
    /// composants) : `{"entity": "<Entité>"}`, une entité de ce manifeste. Sans lui, une case de
    /// portée `hôte` est refusée à la déclaration (`dataflow::clic`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui_state: Option<UiState>,
    /// **Les lignes que le gabarit sème** : `{"RefType": [{…}, …]}`. Posées à
    /// l'ouverture **si elles manquent** — l'identité de la ligne (sa clé
    /// `hashsafe`, dans la cellule du catalogue) décide —, par le même chemin
    /// qu'une écriture d'outil (`EntityRecordNode`) : politique d'écriture,
    /// dates du serveur, validation par le schéma de l'entité. Une ligne déjà
    /// là n'est jamais réécrite : ce qu'un utilisateur en a fait (un genre
    /// retiré, une description reprise) l'emporte sur le gabarit. Une ligne
    /// qui ne valide pas refuse l'ouverture en se nommant. Un gabarit qui ne
    /// pouvait pas semer ses propres genres laissait un pas manuel à l'agent
    /// (18 octobre 2026, les genres `path` et `symbol` de la mémoire).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub seed: BTreeMap<String, Vec<Value>>,
    /// **La racine des fichiers** des entités qui déclarent `files`, relative
    /// au manifeste ([`crate::fichiers_entite`]). Requise dès qu'une entité en
    /// déclare.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files_root: Option<PathBuf>,
    /// **Le format des fichiers** sous `files_root` : la version écrite dans
    /// chaque en-tête, ses migrations, les listes que le manifeste du dossier
    /// nomme ([`crate::fichiers_entite::FilesFormat`]).
    #[serde(default)]
    pub files_format: crate::fichiers_entite::FilesFormat,
    /// **Les routes** : `"GET /products/{key}": {"tool": …, "view": …}`. Une
    /// adresse mène à un outil déclaré (le contrôleur), son résultat à une vue
    /// du dossier `views/` ([`crate::routes`]).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub routes: BTreeMap<String, crate::routes::RouteDecl>,
    /// Opt in to discovery and ad-hoc read-only Mermaid search tools.
    #[serde(default)]
    pub search_graphs: bool,
    /// **Free graphs** (the catalogue's brick 10, 30 November 2026): the node types an agent's own `.mmd` may use.
    /// Gives the tool `validate_graph`, served by MCP and seen by a teammate like the backend's own tools.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph_runs: Option<GraphRuns>,
    /// **The file boundary** (1 December 2026, the ticket « aucun backend ne déclare sa frontière de fichiers »): the
    /// roots under which this backend's graphs read and write files (`ReadDocumentNode`, `RenderPdfNode`, `ReadFileNode`
    /// outside the source), absolute or relative to the manifest's folder, or `"*"` for every file. Absent: the
    /// backend's `files/` folder, created on demand, and the working tree of a code backend, so that nothing has to be
    /// declared to start. `[]` closes everything. A secret is refused whatever the boundary.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_access: Option<FileAccess>,
    /// **Ce que le chat de ce backend doit savoir de plus** : ajouté au message système
    /// du chat (l'atelier : l'ordre de ses outils, jamais « faites-le dans votre
    /// terminal »).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chat_instructions: Option<String>,
    /// **When the index of an opened folder is offered** (archi's page « un agent qui part neutre », 21 November 2026):
    /// the markers of a code or docs project, files or folders at the folder's root (`Cargo.toml`, `package.json`,
    /// `mkdocs.yml`…). The host says `index_offer` by them when a folder is opened; the agent offers the index only when
    /// it is true. Absent: never offered.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_offer: Option<IndexOffer>,
    /// **L'outil `graph`** : le graphe d'un outil, d'une réaction ou d'un
    /// composant, en JSON (le même que la route `/ide/graphe`). Opt-in, comme
    /// `search_graphs` : il change la liste d'outils que voit l'agent.
    #[serde(default)]
    pub graph_tool: bool,
    /// **Qui applique une proposition de déclarations** (page 08) :
    /// `approbation` (le défaut) — l'agent propose, une personne applique dans
    /// l'IDE ; `auto` — l'agent déclare directement et applique.
    #[serde(default)]
    pub declarations: crate::propositions::ModeDeclarations,
    /// **Les bilans de session** (page 04 du 25 octobre 2026) : où le juge range
    /// ses fiches (le manifeste d'une mémoire, relatif à celui-ci). Absent : les
    /// runs de ce backend ne sont pas jugés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bilans: Option<BilansDeclares>,
    /// **Tools imported from other backends** ([`ToolImport`]), offered to this backend's agent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub imports: Vec<ToolImport>,
    /// **La politique de l'équipier** d'une tâche ouverte sur ce backend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub teammate: Option<TeammatePolicy>,
    /// **The session archived as it goes** (18 Nov 2026): the slices of the conversation that
    /// the archivist of `bilans.memoire` files in the background. Absent: the defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub memory: Option<SessionArchive>,
    /// **The secrets' patterns** (lot 5 of the auto mode, 21 November 2026): what `writes.mask_secrets` masks.
    /// Absent: the shipped list (`templates/secrets/patterns.json`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secrets: Option<SecretsDeclared>,
    /// **The machines its infra nodes may reach** (5 December 2026): `{"hosts": ["luciepc"]}`, handed to its graphs as
    /// [`crate::infra::INFRA_HOSTS_SERVICE`]. Absent: an infra node reaches nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub infra: Option<crate::infra::InfraDeclared>,
    /// Creation-time Lucivy option; existing indexes retain their persisted setting. **Absent: no
    /// positions** (19 November 2026, the light profile); an entity may keep them (`ftsPositions`).
    #[serde(default)]
    pub fts_positions: Option<bool>,
    /// **Le plein texte entretenu par l'hôte** (15 novembre 2026) : `fts.maintenance`, la maintenance
    /// nocturne (`fts_maintenance`). Absent : active, à 03:30, ratio 0,05, compaction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fts: Option<FtsPolicy>,
    /// **The backend's time zone** (IANA, 2 December 2026): the zone of its schedules that do not declare one. Absent,
    /// the host's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    /// **The declared schedules** (2 December 2026): graphs the backend plays on a timetable — `name`, `graph`, one of
    /// `at` (`"HH:MM"`, with `days_of_week` and `days_of_month` optional) and `every` (`"30m"`), `timezone`, `params`,
    /// `catch_up` (`once` or `skip`), `enabled`. The whole contract (zones, catch-up, changes of the clock, a closed
    /// backend opened by the host for a schedule due) is in [`crate::schedules`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub schedules: Vec<crate::schedules::Schedule>,
    /// **How many executions of its schedules play at once** (3 December 2026): the bound of the backend's pool; the
    /// executions due beyond it wait in its queue. 4 by default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schedule_concurrency: Option<usize>,
    /// La surface de code (3 octobre 2026) : quelle source de fichiers, sous
    /// quelle racine, avec quelle porte de commandes. Absente : aucun outil
    /// de code ne peut lire ni écrire — le défaut sûr.
    #[serde(default)]
    pub workspace: Option<crate::backend_code::WorkspaceConfig>,
    /// **Les suivies** (`crate::suivies`) : ce que le dépôt de ce backend indexe en couches, une racine et
    /// des sources à sélecteur git (`branch:`, `refs:`, `worktree:`, `commit:`, `tasks`). Absentes : le
    /// worktree que le backend indexe et les tâches de l'atelier, la racine calculée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracked: Option<serde_json::Value>,
    /// **The settings of the read tools** (`search`, point 7 of Lucie's vision,
    /// 16 November 2026): `index_wait_s`, how long a read waits for a lagging
    /// index before it answers « index not ready ».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search: Option<SearchSettings>,
    /// **Les montres de fichiers** : chacune balaie la source du workspace et
    /// publie un `FileChanged` par fichier créé, modifié ou supprimé, sur le
    /// sujet `files` — de quoi réagir à une édition faite hors de nos outils.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub watches: BTreeMap<String, crate::watch::WatchConfig>,
    /// **Le tampon du moteur**, en octets. Absent : la règle du produit
    /// (`rag3db_connection::buffer_pool_choice`), que la variable
    /// `RAG3DB_BUFFER_POOL_SIZE` surpasse toujours.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buffer_pool: Option<u64>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EmbeddingService {
    /// Vide ou absente : l'adresse vient de `RAG3WEAVER_EMBED_SERVICE`
    /// (`DaemonEmbedder::from_service`), choisie par le modèle demandé.
    #[serde(default)]
    pub address: String,
    pub model: String,
    pub dimensions: usize,
    #[serde(default)]
    pub provider: EmbeddingProvider,
    #[serde(default)]
    pub api_key_env: Option<String>,
    /// Le délai d'un appel, en secondes (voir `ModelSource::timeout_secs`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    /// **Le rattrapage à l'ouverture** (c7, 8 novembre 2026, la forme (b)) : un backend
    /// ouvert par l'hôte avec des morceaux encore sans vecteur relance son index, qui
    /// solde la dette en fond, arrêtable comme tout index. Déclaré par le gabarit livré
    /// du code, donc hérité par les worktrees attachés ; faux par défaut, et une base
    /// qui ne le déclare pas ne bouge jamais d'elle-même.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub catch_up_on_open: bool,
}
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EmbeddingProvider {
    #[default]
    Daemon,
    Compatible,
}
impl EmbeddingService {
    /// La même chose, dans la déclaration commune.
    pub fn source(&self) -> crate::model_source::ModelSource {
        use crate::model_source::{Addresses, Fallback, ModelSource, Provider};
        ModelSource {
            activation: None,
            provider: match self.provider {
                EmbeddingProvider::Daemon => Provider::Service,
                EmbeddingProvider::Compatible => Provider::Compatible,
            },
            model: self.model.clone(),
            address: Addresses::parse(&self.address),
            protocol: None,
            api_key_env: self.api_key_env.clone(),
            fallback: Fallback::Refuse,
            dimensions: Some(self.dimensions),
            context_tokens: None,
            query_max_chars: None,
            params: Default::default(),
            timeout_secs: self.timeout_secs,
            reasoning: None,
            name: None,
            max_output_tokens: None,
            restart_budget_tokens: None,
            log: None,
            default: false,
            vision: false,
            request_extras: None,
            reasoning_param: None,
        }
    }
}

impl BackendManifest {
    /// The positions policy of the full text for the entities that declare none: `fts_positions`, and
    /// **without it, no positions** (19 November 2026, the light profile). The only reading of the field.
    pub fn fts_positions(&self) -> bool {
        self.fts_positions.unwrap_or(false)
    }

    /// **L'embarquement dense de ce backend** : `models.embed`, ou la section
    /// `embeddings` d'avant. Les deux à la fois, ou aucune, c'est une erreur
    /// dite au chargement.
    pub fn embed_source(&self) -> Result<crate::model_source::ModelSource, String> {
        use crate::model_source::Capability;
        match (self.models.get(&Capability::Embed), &self.embeddings) {
            (Some(_), Some(_)) => Err("`models.embed` et `embeddings` déclarent tous deux l'embarquement : gardez-en un".into()),
            (Some(source), None) => match source.dimensions {
                Some(_) => Ok(source.clone()),
                None => Err("`models.embed` doit déclarer `dimensions`".into()),
            },
            (None, Some(legacy)) => Ok(legacy.source()),
            (None, None) => Err("ce backend ne déclare pas d'embarquement : `models.embed` (ou `embeddings`) est requis".into()),
        }
    }
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BackendEntity {
    pub schema: PathBuf,
    pub config: EntityConfig,
    #[serde(default)]
    pub writes: WritePolicy,
    /// Ce que cette entité **est**, pour un agent qui choisit ses outils —
    /// reprise dans la description générée de chaque outil qui la vise et en
    /// tête du schéma de ses filtres. La leçon du deck builder : tous les
    /// `search_*` disaient le même texte, l'agent choisissait au hasard du
    /// nom. Dire **quand** prendre l'outil, pas ce qu'il fait techniquement.
    #[serde(default)]
    pub description: Option<String>,
    /// **Le miroir en fichiers** de ses lignes ([`crate::fichiers_entite`]) :
    /// un fichier Markdown par ligne sous `files_root`, écrit avant la ligne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub files: Option<crate::fichiers_entite::FilesDecl>,
}
#[derive(Debug, Default, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WritePolicy {
    /// Optional server-generated epoch-millisecond fields, declared as integers in the schema.
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub revision: Option<String>,
    /// Immutable rows can be inserted or replayed identically, never overwritten.
    #[serde(default)]
    pub immutable: bool,
    /// **No secret enters these rows** (lot 5 of the auto mode, 21 November 2026): every text field given to a put is
    /// masked with the backend's patterns (`secrets.patterns`) before the file mirror and the row are written.
    #[serde(default)]
    pub mask_secrets: bool,
    /// **The author, set by the host** (M7, 21 November 2026): the field filled with the key of the agent the call
    /// is made for (`Backend::call_as`). Given by the tool's caller, it is refused; with no agent, it stays absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// **The field that carries the version of the template** (20 November 2026): set by the server on each put,
    /// like the dates, from the hash of the template in service.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<String>,
    /// **Rows that expire** (19 November 2026, the TTL of the indexed turns): the only entities a
    /// tool may delete from, by the `expire` action of `EntityRecordNode`, which removes the rows
    /// whose `created_at` is older than a bound. Off by default: the declaration is the guard.
    #[serde(default)]
    pub expires: bool,
    /// The default bound of `expire`, in days, when the call gives none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ttl_days: Option<u64>,
    #[serde(default)]
    pub transition_dates: Vec<TransitionDate>,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransitionDate {
    pub field: String,
    pub to: Value,
    pub timestamp_field: String,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ToolAttachment {
    /// The template's `.mmd`; set from the instance's template when the tool names an `instance`.
    #[serde(default)]
    pub graph: PathBuf,
    /// **An instance of a template** (28 November 2026): `instances/<id>.json` beside the manifest — its template and its
    /// values — read at load ([`resolve_instances`]). Without it, the tool is an ephemeral instance at the template's
    /// defaults.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instance: Option<String>,
    /// The defaults this attachment gives the template's `%% param` (an instance's values): a call's arguments still win
    /// for their run.
    #[serde(default, skip_serializing_if = "serde_json::Map::is_empty")]
    pub defaults: serde_json::Map<String, Value>,
    /// Surcharge la ligne `%% description:` du gabarit — un produit change
    /// une phrase sans dupliquer un `.mmd`. Absente : le gabarit garde son
    /// texte.
    #[serde(default)]
    pub description: Option<String>,
    /// Ce que cet outil a le droit de faire (fichiers, commandes) — tout
    /// `false` par défaut : la base déclarative seule, comme avant. C'est la
    /// politique qui fait deux produits d'un même moteur.
    #[serde(default)]
    pub policy: crate::backend_code::ToolPolicy,
    /// **La réponse dit sa fraîcheur** : sur quel commit et quelle branche l'index a été bâti,
    /// et combien de fichiers changés attendent leur réindexation — une ligne en tête
    /// (markdown) et un champ `freshness` (toujours). Pour les outils de lecture d'un index.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub freshness: bool,
    #[serde(default)]
    pub harness: ToolHarness,
    #[serde(default)]
    pub bindings: serde_json::Map<String, Value>,
    /// Derive caller payloads from the entity schema, excluding server-owned fields.
    #[serde(default)]
    pub input_payloads: BTreeMap<String, InputPayload>,
    /// Terminal metadata ports to include alongside the declared result.
    #[serde(default)]
    pub metadata: Vec<OutputPort>,
    /// **Le crochet après outil** : un petit graphe qui ajoute une section
    /// au rendu de cet outil — et qui a le droit de se taire. Proposition du
    /// 3 octobre 2026 (docs/3-octobre-2026-23h05/01), validée.
    #[serde(default)]
    pub after: Option<AfterToolHook>,
    /// **Le rôle de l'outil**, champ libre (`archiviste`, …) : relayé dans
    /// `RunStarted.target.role` et dans `describe()` — la page de l'IDE range
    /// les runs par rôle, jamais par leur nom.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// La nature d'un backend ([`BackendManifest::kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    Code,
    Memory,
    Project,
}

impl BackendKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Code => "code",
            Self::Memory => "memory",
            Self::Project => "project",
        }
    }
}

/// **Une relation du manifeste** : sa définition au catalogue, à plat, et la
/// politique d'écriture que le backend lui ajoute — comme `writes` pour une
/// entité.
///
/// `from_states` / `to_states` : le bout doit être dans l'un de ces états de son
/// cycle de vie pour qu'un lien **s'y pose** (on n'ancre pas une mémoire
/// `superseded`). Vérifiés au chargement (le bout a un cycle de vie, les états y
/// existent) et à l'écriture par **les nœuds du backend qui posent des liens**.
///
/// **Le prix, dit ici parce que c'est ici qu'on déclare** : un appel nu à
/// `Catalog::link` ne les voit pas. C'est un verbe brut, comme du SQL ; la
/// garde tient pour les outils du backend, pas pour qui écrit au catalogue
/// directement (relecture de rag3db-97, 11 octobre 2026).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackendRelation {
    #[serde(flatten)]
    pub def: RelationDef,
    /// **How many links each end holds** (brick 7d, 1 December 2026): `one-to-one`, `one-to-many`, `many-to-one`,
    /// `many-to-many`; absent, not said.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cardinality: Option<Cardinality>,
    /// **The key an ingestion links by** (brick 7d): a field of the `from` entity whose value names a record of the
    /// `to` entity by one of its fields (`vehicle.model` → `model.name`).
    #[serde(default, rename = "match", skip_serializing_if = "Option::is_none")]
    pub matching: Option<RelationMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_states: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_states: Option<Vec<String>>,
    /// Le sens de la relation, en une ligne : ce que le manifeste du dossier
    /// des fichiers en dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// How many links each end of a relation holds ([`BackendRelation::cardinality`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Cardinality {
    OneToOne,
    OneToMany,
    ManyToOne,
    ManyToMany,
}

/// The key an ingestion links by ([`BackendRelation::matching`]): a field of the `from` entity, a field of the `to`.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RelationMatch {
    pub from: String,
    pub to: String,
}

/// La clé du service qui porte les politiques d'écriture des relations
/// (`HashMap<String, BackendRelation>`), pour les nœuds qui posent des liens.
pub const RELATION_POLICIES_SERVICE: &str = "backend_relation_policies";

/// Combien de fois un appel de lecture recommence sous un instantané neuf quand le
/// sien s'est rompu, avant de refuser en le disant.
pub const RENOUVELLEMENTS_MAX: u32 = 2;

impl std::ops::Deref for BackendRelation {
    type Target = RelationDef;
    fn deref(&self) -> &RelationDef {
        &self.def
    }
}

/// **Une réaction** : un graphe monté au chargement du backend et déclenché
/// par un sujet du bus, non par l'agent.
///
/// Même forme d'attachement qu'un outil — un graphe et ses liaisons — parce
/// qu'un gabarit qui sait déclarer un outil doit savoir déclarer une réaction
/// sans apprendre une seconde grammaire. Ce qu'elle porte en plus, elle le
/// porte **déjà dans sa fiche** : les sujets (`%% on:`) et la politique de
/// déclenchement (`%% policy: each | batch <ms> | debounce <ms>`). Rien à
/// ajouter à la grammaire des fiches.
///
/// Et ce qu'elle n'a pas, volontairement : **pas de `policy` de capacités**.
/// Une réaction part sans personne devant l'écran ; elle écrit en base par
/// les verbes du catalogue — donc sous la garde de cycle de vie — et ne
/// touche ni fichier ni commande.
/// Ce que le backend offre à l'écran de ses composants : l'écran de chaque
/// outil et le lieu des cases de portée `hôte`.
fn ecran_du_backend(manifest: &BackendManifest, manifest_path: &Path, lecteur: &dyn crate::lecteur::Lecteur) -> crate::components::EcranDuBackend {
    crate::components::EcranDuBackend {
        outils: manifest.tools.iter().map(|(nom, t)| (nom.clone(), t.policy.ecran)).collect(),
        etat_hote: manifest.ui_state.as_ref().map(|u| u.entity.clone()),
        // Le chemin canonique, celui que l'hôte connaît (`/ide/etat`) et que `/ide/call` reçoit.
        manifeste: lecteur.identite(manifest_path).unwrap_or_else(|_| manifest_path.to_path_buf()).display().to_string(),
    }
}

/// Le lieu des cases d'écran de portée `hôte` (`BackendManifest::ui_state`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct UiState {
    /// L'entité du manifeste qui garde ces cases.
    pub entity: String,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ReactionAttachment {
    pub graph: PathBuf,
    /// **Les liaisons déterminent la réaction entièrement.** Vérifié au
    /// chargement : la fiche doit s'instancier avec ces seules liaisons, car
    /// personne n'est là pour fournir un argument manquant à l'exécution.
    #[serde(default)]
    pub bindings: serde_json::Map<String, Value>,
    /// Surcharge la ligne `%% description:` de la fiche, comme pour un outil.
    /// Elle ne paraît dans aucun jeu d'outils — une réaction n'est pas
    /// appelable — mais elle se lit au journal et au reçu d'ouverture.
    #[serde(default)]
    pub description: Option<String>,
    /// **Le rôle de la réaction**, comme celui d'un outil (`archiviste`, …) :
    /// ses runs le disent dans `RunStarted.target.role` — l'archive et la
    /// compaction tournent souvent par une réaction, et la barre du chat les
    /// range par rôle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<String>,
}

/// Les nœuds qu'une réaction peut traverser, et le refus qui dit quoi faire.
///
/// Trois formes de refus, parce qu'un refus utile nomme le remède et pas
/// seulement la règle (la leçon du constructeur de decks) : un nœud d'outil
/// à capacité (« déclare-le dans `tools`, avec sa politique »), un nœud
/// inconnu, et le cas tout court. La liste, elle, vit auprès de ses sœurs
/// dans `backend_code` : une liste de sécurité rangée loin des autres est une
/// liste que personne ne relira.
fn valider_noeuds_de_reaction(
    reaction: &str,
    node_types: impl IntoIterator<Item = String>,
) -> Result<(), String> {
    let permis = crate::backend_code::reaction_nodes();
    for node_type in node_types {
        if permis.contains(&node_type.as_str()) {
            continue;
        }
        return Err(match crate::backend_code::capacite_pour(&node_type) {
            Some(capacite) => format!(
                "la réaction « {reaction} » contient {node_type}, qui demande la capacité \
                 {capacite} : une réaction n'en a aucune — déclarez cette fiche dans \
                 \"tools\" avec \"policy\": {{\"{capacite}\": true}}, ou retirez le nœud"
            ),
            None => format!(
                "la réaction « {reaction} » contient {node_type}, qui n'est pas un nœud de \
                 graphe réactif"
            ),
        });
    }
    Ok(())
}

/// **Les relations qu'un graphe nomme**, pour un accès donné (lu ou écrit),
/// d'après la marque que chaque nœud pose sur ses paramètres
/// (`Choices::Relations { access }`) — jamais d'après un nom de type de nœud.
///
/// Une valeur de paramètre est un littéral, ou `$p` résolu par les liaisons du
/// manifeste puis par le défaut de la fiche. Rend `(noms, toute)` : `toute` est
/// vrai quand un paramètre reste ouvert (l'appelant choisira la relation à
/// l'appel) — un tel outil peut écrire n'importe quelle relation déclarée. Un
/// littéral vide ne nomme rien (« pas d'expansion » de la recherche de code).
fn relations_nommees(
    graphe: &crate::dataflow::GraphTool,
    bindings: &serde_json::Map<String, Value>,
    nodes: &NodeRegistry,
    garder: impl Fn(crate::dataflow::node_registry::RelationAccess) -> bool,
) -> (BTreeSet<String>, bool) {
    use crate::dataflow::node_registry::Choices;
    let mut noms = BTreeSet::new();
    let mut toute = false;
    for noeud in &graphe.template().nodes {
        let Some(schema) = nodes.schema(&noeud.node_type) else { continue };
        for cp in &schema.config_params {
            let Some(Choices::Relations { access }) = &cp.choices else { continue };
            if !garder(*access) {
                continue;
            }
            let brute = noeud
                .config
                .get(cp.name.as_ref())
                .cloned()
                .or_else(|| cp.default.clone());
            let Some(brute) = brute.as_ref().and_then(Value::as_str).map(str::to_string) else {
                continue;
            };
            let valeur = match brute.strip_prefix('$') {
                None => Some(brute),
                Some(p) => bindings
                    .get(p)
                    .and_then(Value::as_str)
                    .map(str::to_string)
                    .or_else(|| {
                        graphe
                            .params()
                            .iter()
                            .find(|q| q.name == p)
                            .and_then(|q| q.default.as_ref())
                            .and_then(Value::as_str)
                            .map(str::to_string)
                    }),
            };
            match valeur {
                Some(v) if v.is_empty() => {}
                Some(v) => {
                    noms.insert(v);
                }
                None => toute = true,
            }
        }
    }
    (noms, toute)
}

/// **Tout ce qu'une réaction doit satisfaire pour être montée**, en une
/// fonction pure : la fiche est déjà lue et liée, il ne reste que les règles.
///
/// Elle est séparée du chargement exprès. Les quatre refus sont la vraie
/// valeur de cette section du manifeste, et un refus qu'on ne peut éprouver
/// qu'en fabriquant un manifeste sur le disque est un refus qu'on n'éprouve
/// pas — c'est ainsi qu'on finit par les découvrir à la première panne.
fn valider_une_reaction(
    nom: &str,
    graphe: &crate::dataflow::GraphTool,
    bindings: &serde_json::Map<String, Value>,
    est_aussi_un_outil: bool,
    scripted: &BTreeSet<String>,
) -> Result<(), String> {
    // 1. Un nom partagé entre les deux sections n'est pas une coquette
    //    ambiguïté : le curseur du réacteur **est** ce nom
    //    (`bus.cursor(sujet, nom)`), donc deux choses homonymes
    //    partageraient un curseur en silence.
    if est_aussi_un_outil {
        return Err(format!(
            "« {nom} » est déclaré à la fois dans \"tools\" et dans \"reactions\" : le \
             curseur du réacteur EST ce nom, donc les deux partageraient un curseur sans \
             le dire — renommez l'une des deux"
        ));
    }
    // 0. **Une réaction n'écoute pas les runs des réactions** (`reactions`) :
    //    elle se relancerait sur ses propres runs.
    crate::dataflow::reactor::refuser_le_sujet_des_reactions(nom, graphe.on())?;
    // 1 bis. **La clé du manifeste EST le curseur, donc elle doit être le nom
    //    de la fiche.** `Reactor::watch` ouvre `bus.cursor(sujet,
    //    tool.name())` — le nom de la FICHE, pas la clé — et la fiche nomme
    //    elle-même ce curseur dans son `EventSourceNode(cursor='…')`. Déclarée
    //    sous une autre clé, la réaction se lirait sous un nom et se vérifierait
    //    sous un autre : le refus homonyme ci-dessus porterait sur une clé que
    //    le bus ignore, et deux clés sur la même fiche partageraient un curseur
    //    en silence (le défaut que le point 1 prétend fermer).
    if graphe.name() != nom {
        return Err(format!(
            "la réaction « {nom} » porte la fiche « {} » : pour une réaction, la clé du \
             manifeste EST le curseur du réacteur, donc elle doit être le nom de la fiche — \
             renommez la clé en « {} », ou donnez-lui sa propre fiche",
            graphe.name(),
            graphe.name()
        ));
    }
    // 2. La liste blanche réactive.
    valider_noeuds_de_reaction(
        nom,
        graphe
            .template()
            .nodes
            .iter()
            .map(|n| n.node_type.clone())
            .filter(|t| !scripted.contains(t)),
    )?;
    // 3. Sans `%% on:`, le réacteur refuse déjà, mot pour mot — mais il
    //    refuserait au montage, loin du manifeste fautif. Ici le refus nomme
    //    la réaction et l'autre porte de sortie.
    if graphe.on().is_empty() {
        return Err(format!(
            "la réaction « {nom} » : rien à surveiller — sa fiche n'a pas de ligne \
             « %% on: <sujet> ». Ajoutez-la, ou déclarez ce graphe dans \"tools\" si c'est \
             l'agent qui doit l'appeler"
        ));
    }
    // 3 bis. **Les deux curseurs doivent porter le même nom.** Le réacteur
    //    ouvre le curseur du graphe (`bus.cursor(sujet, nom)`) au `watch`,
    //    AVANT ce qu'on veut observer ; le graphe le relit par le nom écrit
    //    dans son `EventSourceNode(cursor='…')`. Deux noms différents, et le
    //    curseur relu n'existe pas encore : il s'ouvre à la première
    //    exécution, donc il **manque tout ce qui a été émis avant** — une
    //    réaction qui dort silencieusement sur son premier lot. Vu le
    //    11 octobre 2026 sur une fiche de témoin (`cursor='r'` pour une
    //    réaction nommée `watch`), signalé par « everything declarative ».
    for noeud in &graphe.template().nodes {
        if noeud.node_type != "EventSourceNode" {
            continue;
        }
        let Some(curseur) = noeud.config.get("cursor").and_then(Value::as_str) else { continue };
        if curseur != nom {
            return Err(format!(
                "la réaction « {nom} » : son {} nomme le curseur « {curseur} », mais le \
                 réacteur ouvre « {nom} » (le curseur EST le nom de la réaction, et il est \
                 ouvert avant ce qu'on observe). Écrivez cursor='{nom}' — sinon la réaction \
                 manque tout ce qui a été émis avant sa première exécution",
                noeud.name
            ));
        }
    }
    for cle in bindings.keys() {
        if !graphe.params().iter().any(|p| p.name == *cle) {
            return Err(format!(
                "la réaction « {nom} » : liaison inconnue {cle} — sa fiche ne déclare pas ce \
                 paramètre"
            ));
        }
    }
    // 4. **Déterminée entièrement par ses liaisons**, ou refusée. Une
    //    réaction part sans personne pour compléter un argument : un
    //    paramètre obligatoire non lié n'est pas un défaut d'exécution à
    //    venir, c'est un manifeste faux maintenant.
    graphe.instantiate(&Value::Object(bindings.clone())).map_err(|e| {
        format!(
            "la réaction « {nom} » n'est pas déterminée par ses liaisons ({e}) : personne ne \
             fournira l'argument manquant à l'exécution — liez-le dans \"bindings\", ou \
             donnez-lui un défaut dans sa fiche"
        )
    })?;
    Ok(())
}

/// Une section au rendu d'un outil, depuis un petit graphe. Il ne peut ni
/// écrire, ni bloquer l'outil (toute erreur se journalise et se tait), ni
/// lancer quoi que ce soit ([`crate::backend_code::hook_nodes`]). Le silence
/// — section vide — est la conduite par défaut, et il s'observe : le journal
/// du backend (stderr) compte déclenché / tu / en erreur.
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AfterToolHook {
    pub graph: PathBuf,
    /// Le titre de la section. Défaut : « À voir aussi ».
    #[serde(default = "titre_a_voir_aussi")]
    pub title: String,
    /// Le budget de lignes de la section ; au-delà, tronquée et avouée.
    #[serde(default = "douze_lignes")]
    pub max_lines: usize,
    /// Passé au gabarit s'il déclare `$threshold` — un seuil de similarité,
    /// calibré au banc comme les poids.
    #[serde(default)]
    pub threshold: Option<f64>,
    /// La base sans l'écriture, seule, sauf déclaration (`read_files` pour
    /// un crochet qui balaye). `run_commands` est ignoré : jamais dans un
    /// crochet.
    #[serde(default)]
    pub policy: crate::backend_code::ToolPolicy,
    /// **Se taire tant que les vecteurs de cette entité ne sont pas prêts.**
    /// Le client « motif ailleurs » cherche par similarité : pendant une
    /// indexation, il n'a rien d'honnête à dire — try_lock puis
    /// `index_state_for(entité)`, et tout ce qui n'est pas `Ready` (verrou
    /// occupé compris) est un silence, compté « tu ».
    #[serde(default)]
    pub silent_unless_vectors_ready: Option<String>,
    /// **Ce que l'outil a résolu, exposé au crochet** : le port de l'outil
    /// (ex. `{"node": "render", "port": "results"}`) dont les `uuid` des
    /// résultats sont passés au gabarit sous `$result_uuids` — s'il les
    /// déclare. Jamais de re-calcul : un crochet qui relancerait la
    /// recherche pour retrouver les identités en divergerait (règle de la
    /// session mémoire). Les pseudo-uuids du balayage (`scan:…`) sont
    /// écartés : ils ne désignent rien en base.
    #[serde(default)]
    pub results_port: Option<OutputPort>,
}

fn titre_a_voir_aussi() -> String {
    "À voir aussi".into()
}

fn douze_lignes() -> usize {
    12
}
#[derive(Debug, Default, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ToolHarness {
    pub input_schema: Option<PathBuf>,
    #[serde(default)]
    pub before: Vec<HookGraph>,
    #[serde(default)]
    pub after: Vec<HookGraph>,
    /// Post-acceptance transformations. Failure is delivery failure, not rollback.
    #[serde(default)]
    pub on_accept: Vec<HookGraph>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct HookGraph {
    pub graph: PathBuf,
    #[serde(default)]
    pub data: BTreeMap<String, PathBuf>,
}
/// **La vérification du repli par branche** (5 octobre 2026) : un nœud de
/// signal dont le port `status` ne va à aucune fusion est une déclaration
/// acceptée qui ne fait pas ce qu'on croit — le repli reste DIT (les
/// warnings), mais un échec de TOUTES les branches rendra un résultat vide
/// au lieu d'une erreur. Ça se dit au chargement du gabarit, pas à la
/// première panne. Avertissement, jamais une erreur : un graphe à signal
/// seul, sans fusion, n'a rien à câbler.
fn statuts_non_cables(outil: &str, def: &crate::dataflow::GraphDefinition) -> Vec<String> {
    const SIGNAUX: [&str; 3] = ["VectorSearchNode", "BM25SearchNode", "SparseSearchNode"];
    let une_fusion = def.nodes.iter().any(|m| m.node_type == "FuseResultsNode");
    if !une_fusion {
        return vec![];
    }
    def.nodes
        .iter()
        .filter(|n| SIGNAUX.contains(&n.node_type.as_str()))
        .filter(|n| {
            !def.edges.iter().any(|e| {
                e.from_node == n.name
                    && e.from_port == "status"
                    && def
                        .nodes
                        .iter()
                        .any(|m| m.name == e.to_node && m.node_type == "FuseResultsNode")
            })
        })
        .map(|n| {
            format!(
                "{outil} : le port status de {} ne va à aucune fusion — un échec \
                 de toutes les branches rendra un résultat vide (status non câblé)",
                n.name
            )
        })
        .collect()
}

/// **Un refus dit la règle et la taille, jamais la donnée.** Le message de
/// `jsonschema` recopie la valeur fautive entière : 2 Mo de JSON pour 20 000
/// `records`, avant « has more than 512 items ». Au-delà de 200 caractères, la
/// valeur cède la place à sa forme : « un tableau de 20000 éléments ».
/// **La pile de la vue d'un appel**, lue sur la connexion de son instantané :
/// `layer` comme un id de couche d'abord ; inconnu sous cet id, comme un nom,
/// par l'index `couche_nom:<dépôt>:<nom>` des suivies, lu dans le même
/// instantané. L'id du dépôt se calcule alors seulement, depuis la racine du
/// workspace et les `tracked` du manifeste de cet appel (un manifeste rechargé
/// est donc pris en compte). Un nom sans couche vivante garde le refus du
/// chargeur, qui nomme la vue.
fn load_call_view_stack(
    prepared: &PreparedBackend,
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    requested: &crate::views::ViewRequest,
    settings: &crate::views::ViewSettings,
) -> Result<crate::views::ReadStack, String> {
    // **A finished layer is refused, saying its end** (2a′-3, lot 6b), before any read: by its id it still has
    // its generations, and would be read as if alive.
    if let Some(root) = prepared.workspace_root() {
        if let Some(repo) = crate::suivies::repo_id(&root, prepared.manifest.tracked.as_ref())? {
            let read_meta = |key: &str| -> Result<Option<String>, String> {
                let q = dialect.load_meta_by_prefix("prefix");
                let rows = conn
                    .execute_with_params(&q, &[crate::connection::QueryParam::new("prefix", crate::connection::CypherValue::String(key.to_string()))])
                    .map_err(|e| format!("`view` : lecture de _catalog_meta : {e}"))?;
                Ok(rows.rows.iter().find(|r| r.first().and_then(|k| k.as_str()) == Some(key)).and_then(|r| r.get(1)).and_then(|v| v.as_str()).map(str::to_string))
            };
            if let Some((_, quand)) = crate::suivies::finished_layer(&read_meta, &repo, &requested.layer)? {
                return Err(format!("vue « {} » : couche finie le {quand} (sa ref ou son worktree a disparu)", requested.layer));
            }
        }
    }
    let refusal = match crate::views::load_stack_on(conn, dialect, requested, settings) {
        Ok(pile) => return Ok(pile),
        // Seule une couche inconnue se relit par son nom ; un rang absent d'une couche connue reste un refus.
        Err(e @ crate::views::StackError::UnknownLayer { .. }) => e.to_string(),
        Err(e) => return Err(e.to_string()),
    };
    let Some(root) = prepared.workspace_root() else { return Err(refusal) };
    let Some(repo) = crate::suivies::repo_id(&root, prepared.manifest.tracked.as_ref())? else { return Err(refusal) };
    let read_meta = |key: &str| -> Result<Option<String>, String> {
        let q = dialect.load_meta_by_prefix("prefix");
        let rows = conn
            .execute_with_params(&q, &[crate::connection::QueryParam::new("prefix", crate::connection::CypherValue::String(key.to_string()))])
            .map_err(|e| format!("`view` : lecture de _catalog_meta : {e}"))?;
        Ok(rows.rows.iter().find(|r| r.first().and_then(|k| k.as_str()) == Some(key)).and_then(|r| r.get(1)).and_then(|v| v.as_str()).map(str::to_string))
    };
    match crate::suivies::layer_id_by_name(&read_meta, &repo, &requested.layer)? {
        Some(id) => crate::views::load_stack_on(conn, dialect, &crate::views::ViewRequest { layer: id, rank: requested.rank }, settings).map_err(|e| e.to_string()),
        None => Err(refusal),
    }
}

/// **Des lignes de `layer` posées ou retirées après `rank`**, dans l'une des
/// tables à générations : ce que le rang en attente porte et qu'une vue au rang
/// `rank` ne lit pas. Une requête par table, arrêtée à la première ligne.
fn rows_after_rank(
    conn: &dyn crate::connection::DbConnection,
    dialect: &dyn crate::dialect::SchemaDialect,
    tables: &std::collections::BTreeSet<String>,
    layer: &str,
    rank: i64,
) -> Result<bool, String> {
    use crate::connection::{CypherValue, QueryParam};
    let params = [QueryParam::new("layer", CypherValue::String(layer.to_string())), QueryParam::new("rank", CypherValue::Int(rank))];
    for table in tables {
        let (couche, depuis, jusqu_a) = (dialect.quote(crate::generations::COUCHE), dialect.quote(crate::generations::DEPUIS), dialect.quote(crate::generations::JUSQU_A));
        let q = format!(
            "MATCH (n:{}) WHERE n.{couche} = $layer AND (n.{depuis} > $rank OR (n.{jusqu_a} IS NOT NULL AND n.{jusqu_a} > $rank)) RETURN n._uuid LIMIT 1",
            dialect.quote(table)
        );
        let rows = conn.execute_with_params(&q, &params).map_err(|e| format!("`view` : rang en attente de {table} : {e}"))?;
        if !rows.rows.is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// **The settings of the read tools** (`search` in the manifest).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchSettings {
    /// How long a read waits for a lagging index, in seconds (6 by default).
    #[serde(default = "default_index_wait_s")]
    pub index_wait_s: u64,
    /// **The watch of a view that answered « not ready »** (`ready_watch`): read by
    /// `daemon_client::ReadyWatchSettings::from_manifest`, declared here so that a manifest saying it still opens.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ready_watch: Option<ReadyWatchDeclared>,
}

/// The watch's settings as a manifest declares them, in seconds; each one absent takes its default.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReadyWatchDeclared {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub first_poll_max_s: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every_s: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_s: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eta_factor: Option<u32>,
}

fn default_index_wait_s() -> u64 {
    6
}

/// The line a read puts at the top of its answer when the index is not ready.
fn not_ready_line(state: &Value) -> String {
    let others: Vec<String> = state["other_views"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|o| format!("la vue {} s'indexe : {} fichier(s)", o["layer"].as_str().unwrap_or("?"), o["pending_files"].as_u64().unwrap_or(0)))
                .collect()
        })
        .unwrap_or_default();
    let others = if others.is_empty() { String::new() } else { format!(" ; {}", others.join(" ; ")) };
    let vectors = match state["vectors_unavailable"].as_str() {
        Some(cause) => format!(" ; vecteurs indisponibles ({cause}) : la réponse porte sur les mots"),
        None => String::new(),
    };
    if state["ready"] == json!(true) {
        return format!("index : ta vue est à jour{vectors}{others}.");
    }
    if let Some(v) = state["vectors_eta_s"].as_u64().map(Some).or_else(|| state.get("vectors_eta_s").map(|_| None)) {
        let s = |n: Option<u64>| n.map_or_else(|| "durée inconnue".to_string(), |n| format!("environ {n} s"));
        let files = state["pending_files"].as_u64().unwrap_or(0);
        return format!(
            "index pas prêt : texte {}, vecteurs {} — la réponse porte sur ce qui est déjà indexé ({files} fichier(s) en attente){others}.",
            s(state["text_eta_s"].as_u64()),
            s(v)
        );
    }
    let files = state["pending_files"].as_u64().unwrap_or(0);
    if state["indexing"] == json!(true) {
        return format!("index pas prêt : un index écrit ta vue, durée inconnue — la réponse porte sur ce qui est déjà indexé ({files} fichier(s) en attente){others}.");
    }
    let when = match state["eta_s"].as_u64() {
        Some(n) => format!("environ {n} s"),
        None => "durée inconnue".to_string(),
    };
    format!("index pas prêt, {when} : la réponse porte sur ce qui est déjà indexé ({files} fichier(s) en attente){vectors}{others}.")
}

/// **`view` d'un appel d'outil** : `{"layer": <id de couche>, "rank"?: <génération>}`, ou
/// `{"worktree": <chemin absolu>, "rank"?}`, le sucre de la couche de travail `worktree:<chemin réel>`.
/// Le rang omis vaut la dernière génération publiée de la couche. Toute autre
/// clé, une couche absente ou vide, un rang qui n'est pas un entier : un refus
/// qui les nomme.
pub(crate) fn parse_view(v: &Value) -> Result<crate::views::ViewRequest, String> {
    let o = v.as_object().ok_or_else(|| format!("`view` doit être un objet {{\"layer\" ou \"worktree\", \"rank\"?}}, pas {v}"))?;
    if let Some(k) = o.keys().find(|k| !matches!(k.as_str(), "layer" | "worktree" | "rank")) {
        return Err(format!("`view` : clé inconnue « {k} » (attendues : layer ou worktree, rank)"));
    }
    let layer = match (o.get("layer"), o.get("worktree")) {
        (Some(_), Some(_)) => return Err("`view` : `worktree` et `layer` ensemble — une vue se nomme par l'un ou l'autre".into()),
        (Some(Value::String(c)), None) if !c.is_empty() => c.clone(),
        (Some(x), None) => return Err(format!("`view.layer` doit être l'id ou le nom d'une couche, pas {x}")),
        // **The sugar of a view's name** (2a′-3, lot 7): a worktree by its path is the work layer
        // `worktree:<real path>`, the name the tracked layers give it; the path is canonicalized first.
        (None, Some(Value::String(p))) if !p.is_empty() => {
            let path = std::path::Path::new(p);
            if !path.is_absolute() {
                return Err(format!("`view.worktree` : « {p} » n'est pas un chemin absolu"));
            }
            let real = std::fs::canonicalize(path).map_err(|_| format!("`view.worktree` : chemin introuvable « {p} »"))?;
            format!("worktree:{}", real.display())
        }
        (None, Some(x)) => return Err(format!("`view.worktree` doit être le chemin d'un worktree, pas {x}")),
        (None, None) => return Err("`view` : `layer` ou `worktree` manque (la couche à lire)".into()),
    };
    let rank = match o.get("rank") {
        None | Some(Value::Null) => None,
        Some(r) => Some(r.as_i64().ok_or_else(|| format!("`view.rank` doit être un entier, pas {r}"))?),
    };
    Ok(crate::views::ViewRequest { layer, rank })
}

fn schema_refusal(e: &jsonschema::ValidationError<'_>) -> String {
    let message = e.to_string();
    let instance = e.instance().to_string();
    if instance.len() <= 200 {
        return message;
    }
    let forme = match e.instance().as_ref() {
        Value::Array(a) => format!("un tableau de {} éléments", a.len()),
        Value::Object(o) => format!("un objet de {} champs", o.len()),
        Value::String(t) => format!("une chaîne de {} caractères", t.chars().count()),
        autre => format!("une valeur de {} octets", autre.to_string().len()),
    };
    message.replacen(&instance, &forme, 1)
}

struct PreparedHook {
    tool: GraphTool,
    data: Value,
}
struct PreparedHarness {
    before: Vec<PreparedHook>,
    after: Vec<PreparedHook>,
    on_accept: Vec<PreparedHook>,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct InputPayload {
    pub entity: String,
    pub view: PayloadView,
}
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PayloadView {
    Identity,
    Editable,
}
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct OutputPort {
    pub node: String,
    pub port: String,
}

/// **Ce que l'hôte impose à un backend par-dessus son manifeste** (une tâche,
/// page 09) : sa base (la copie de la tâche) et son mode de déclarations
/// (`auto` : la tâche est l'espace de l'agent), et son workspace (la racine
/// dans le worktree de la tâche, écrivable ou non). Le manifeste n'est pas réécrit
/// — c'est une déclaration suivie, et une fusion l'emporterait ; chaque
/// rechargement réapplique les surcharges ([`PreparedBackend::recharger`]).
/// **L'agent d'un backend** (`agent` du manifeste).
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct AgentDuBackend {
    /// Le nom de l'agent, une ligne, non vide.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lire_le_nom_de_l_agent")]
    pub name: Option<String>,
    /// **La persona de l'agent** (Lucie, 15 novembre : « un personnage assez bref à incarner, comme un
    /// ton de réponse ») : un texte court, plusieurs lignes permises, [`PERSONA_MAX`] caractères au plus.
    /// Vide ou absente : rien.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "lire_la_persona_de_l_agent")]
    pub persona: Option<String>,
}

/// Le plafond d'une persona, en caractères.
pub const PERSONA_MAX: usize = 600;

/// **Une persona valide** : au plus [`PERSONA_MAX`] caractères ; vide ou blanche, aucune (`None`). Le refus
/// nomme le champ et le plafond.
pub fn valider_la_persona_de_l_agent(persona: &str) -> Result<Option<String>, String> {
    let p = persona.trim();
    if p.is_empty() {
        return Ok(None);
    }
    let n = p.chars().count();
    if n > PERSONA_MAX {
        return Err(format!("agent.persona fait {n} caractères : {PERSONA_MAX} au plus, un personnage bref"));
    }
    Ok(Some(p.to_string()))
}

fn lire_la_persona_de_l_agent<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    use serde::de::Error;
    Ok(Option::<String>::deserialize(d)?.map(|p| valider_la_persona_de_l_agent(&p).map_err(D::Error::custom)).transpose()?.flatten())
}

/// **Un nom d'agent valide** : une ligne, non vide ; rendu sans ses blancs de bord. Le refus nomme le
/// champ (`agent.name` au manifeste, `agent_name` à la création d'une tâche).
pub fn valider_le_nom_de_l_agent(nom: &str) -> Result<String, String> {
    if nom.trim().is_empty() {
        return Err("agent.name est vide : donnez un nom à l'agent, ou retirez le champ (« équipier » par défaut)".into());
    }
    if nom.contains('\n') || nom.contains('\r') {
        return Err(format!("agent.name tient sur une ligne : « {} »", nom.replace('\n', "⏎")));
    }
    Ok(nom.trim().to_string())
}

/// Le nom d'un agent se refuse à la lecture du manifeste s'il est vide ou tient sur plusieurs lignes.
fn lire_le_nom_de_l_agent<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    use serde::de::Error;
    Option::<String>::deserialize(d)?.map(|n| valider_le_nom_de_l_agent(&n).map_err(D::Error::custom)).transpose()
}

/// Le nom de l'agent quand rien ne le déclare.
pub const NOM_DE_L_AGENT_PAR_DEFAUT: &str = "équipier";

impl BackendManifest {
    /// **La persona de l'agent** : celle de la tâche, sinon `agent.persona` ; aucune si ni l'une ni l'autre.
    pub fn persona_de_l_agent(&self, surcharges: &Surcharges) -> Option<String> {
        surcharges.persona_de_l_agent.clone().filter(|p| !p.trim().is_empty()).or_else(|| self.agent.as_ref().and_then(|a| a.persona.clone()))
    }
}

/// **Le nom de l'agent d'un backend** : la surcharge de la tâche, sinon `agent.name` du manifeste, sinon
/// « équipier ».
pub fn nom_de_l_agent(manifest: &BackendManifest, surcharges: &Surcharges) -> String {
    surcharges
        .nom_de_l_agent
        .clone()
        .or_else(|| manifest.agent.as_ref().and_then(|a| a.name.clone()))
        .unwrap_or_else(|| NOM_DE_L_AGENT_PAR_DEFAUT.to_string())
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Surcharges {
    pub database: Option<PathBuf>,
    /// La racine des fichiers des entités (`files_root`), à la place de celle
    /// du manifeste : la vérification à blanc (lot M3c) relit une copie des
    /// dossiers, pour qu'aucune réaction ne réécrive les vrais.
    pub files_root: Option<PathBuf>,
    /// Ouvrir sans monter les réactions, le miroir ni les montres : la base
    /// temporaire de la vérification à blanc (lot M3c) ne doit rien déclencher
    /// (une réaction qui appelle un modèle, un miroir qui réécrit).
    pub sans_reactions: bool,
    pub declarations: Option<crate::propositions::ModeDeclarations>,
    /// La racine du workspace (absolue) et si la tâche y écrit : jamais la
    /// racine de l'arbre principal quand celle-ci est dans un dépôt git.
    pub workspace: Option<(PathBuf, bool)>,
    /// Les déclarations sont une copie qu'aucun dépôt ne suit (une tâche dont
    /// seul le code est dans un dépôt) : `declare` refuse, rien ne serait
    /// versionné ni fusionné.
    pub declarations_hors_depot: bool,
    /// Le dossier de la tâche (`{task_dir}` du bac à sable), s'il en est une.
    pub dossier_de_tache: Option<PathBuf>,
    /// La racine du code dans l'arbre principal : son nom nomme le target
    /// partagé du dépôt (`{repo_target}`), le même pour toutes ses tâches.
    pub racine_principale: Option<PathBuf>,
    /// Le nom de l'agent pour cette tâche, à la place de `agent.name` du manifeste.
    pub nom_de_l_agent: Option<String>,
    /// La persona de l'agent pour cette tâche, à la place de `agent.persona` du manifeste.
    pub persona_de_l_agent: Option<String>,
}

/// **Un champ inconnu dit quel binaire le lit** (8 novembre 2026 : un hôte rendu
/// à un binaire d'avant refusait l'arbre d'essais de c7, « unknown field `env` »,
/// écrit par le gabarit d'un binaire plus récent). Le refus garde le champ et la
/// ligne de serde, et ajoute le commit de ce binaire : un champ inconnu vient
/// d'ordinaire d'un manifeste écrit pour un binaire plus récent.
fn champ_inconnu_dit(e: String) -> String {
    if e.contains("unknown field") {
        format!(
            "{e} — ce binaire (commit {}) ne connaît pas ce champ : le manifeste a sans doute été écrit pour un binaire plus récent ; posez celui-là, ou retirez le champ",
            option_env!("RAG3WEAVER_GIT_HASH").unwrap_or("?")
        )
    } else {
        e
    }
}

/// **Les jetons du bac à sable d'un backend** : `{task_dir}`, le dossier de la
/// tâche (hors tâche : `<cache>/rag3weaver/sans-tache/<nom du backend>`) ;
/// `{repo_target}`, le target partagé du dépôt, nommé par la racine principale
/// du code (hors tâche, la racine du workspace).
#[cfg(feature = "code")]
fn jetons_du_bac(prepared: &PreparedBackend, racine: &Path) -> crate::backend_code::JetonsDuBac {
    let s = &prepared.surcharges;
    let task_dir = s.dossier_de_tache.clone().unwrap_or_else(|| {
        let cache = std::env::var_os("XDG_CACHE_HOME")
            .map(PathBuf::from)
            .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".cache")))
            .unwrap_or_else(std::env::temp_dir);
        cache.join("rag3weaver").join("sans-tache").join(&prepared.manifest.name)
    });
    let principale = s.racine_principale.clone().unwrap_or_else(|| racine.to_path_buf());
    let nom = principale.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| prepared.manifest.name.clone());
    crate::backend_code::JetonsDuBac { task_dir, repo_target: crate::commande::cible_du_depot(&nom) }
}

/// Une base copiée sous la porte des écrivains
/// ([`Backend::copier_la_base_sous_la_porte`]).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct CopieDeBase {
    /// Le fichier principal de la copie (ce que la tâche ouvre).
    pub base: PathBuf,
    /// Les fichiers copiés.
    pub fichiers: Vec<PathBuf>,
    /// Le reflink a pris pour tous ; sinon une copie pleine, de `octets`.
    pub reflink: bool,
    pub octets: u64,
    /// Combien de temps les écrivains ont attendu à la porte.
    pub tenue_ms: u64,
}

pub struct PreparedBackend {
    /// Le manifeste lu, pour le relire : un rechargement repart de lui.
    manifest_path: PathBuf,
    /// Ce que l'hôte impose par-dessus le manifeste ([`Surcharges`]).
    surcharges: Surcharges,
    /// **Le nom de l'agent de la tâche, vivant** (tty-18, `POST /ide/teammate/name`) : posé par
    /// [`Self::avec_surcharges`] depuis `Surcharges::nom_de_l_agent`, changé en place par
    /// [`Self::renommer_l_agent`] sans rouvrir ni recharger ; un rechargement le garde.
    nom_de_la_tache: std::sync::RwLock<Option<String>>,
    /// Les copies locales de gabarits livrés qui en diffèrent
    /// ([`crate::builtin_templates::drift`]).
    template_drift: Vec<crate::builtin_templates::Drift>,
    /// Les types des nœuds scriptés du dossier `nodes/` (lot 2) : purs — ni
    /// fichiers, ni réseau, ni commande —, ils entrent dans toutes les
    /// politiques où entre un calcul.
    scripted_types: BTreeSet<String>,
    /// Les composants d'interface (`components/`) et leurs bibliothèques
    /// (`libs.json`), vérifiés au chargement comme les nœuds scriptés.
    components: Arc<crate::components::Components>,
    /// Les routes vérifiées et les vues du dossier `views/`.
    routes: crate::routes::Routes,
    pub manifest: BackendManifest,
    /// L'embarquement dense, résolu au chargement (`BackendManifest::embed_source`).
    embed: crate::model_source::ModelSource,
    pub directory: PathBuf,
    entities: HashMap<String, EntityConfig>,
    /// Les définitions nues des relations, sans leur politique d'écriture :
    /// ce que voient la recherche, le catalogue et la comparaison
    /// d'ouverture — une garde d'états se recharge, une relation non.
    relation_defs: HashMap<String, RelationDef>,
    mappings: HashMap<String, JsonSchemaMapping>,
    /// **The presentation of each type** (lot B2): `x-presentation` of an entity's schema, when it declares one.
    presentations: HashMap<String, Value>,
    validators: HashMap<String, Arc<jsonschema::Validator>>,
    /// Les miroirs en fichiers, par entité qui déclare `files`.
    miroirs: HashMap<String, Arc<crate::fichiers_entite::Miroir>>,
    tools: BTreeMap<String, GraphTool>,
    /// **Les outils qui lisent le creux** (`HighlightNode`, sous-graphes compris) :
    /// `models.sparse` leur est servi comme au signal creux de la recherche, et
    /// les compte pour la règle de la déclaration morte (7 novembre 2026).
    lecteurs_du_creux: Vec<String>,
    /// **Ses outils de recherche** (`SEARCH_NODES`, sous-graphes compris) : ceux
    /// dont les appels font la vue « mes recherches ».
    search_tools: Vec<String>,
    /// Le registre des nœuds, en `Arc` : le chemin des outils le prête le
    /// temps d'un appel, le réacteur des réactions le garde le temps de son
    /// service.
    nodes: Arc<NodeRegistry>,
    tool_schemas: BTreeMap<String, Value>,
    tool_validators: HashMap<String, jsonschema::Validator>,
    harnesses: HashMap<String, PreparedHarness>,
    /// Les graphes des crochets après outil, chargés et validés au même
    /// moment que les outils qu'ils suivent.
    after_hooks: BTreeMap<String, GraphTool>,
    /// Les graphes réactifs, lus et liés au chargement. **Personne ne les
    /// monte encore** : `Reactor::watch` attend l'exécution asynchrone. Ils
    /// sont ici pour que le montage les prenne tels quels — et exposés par
    /// [`PreparedBackend::reaction_graphs`], parce qu'une déclaration que
    /// rien ne peut consulter est le défaut qu'on écrit en boucle.
    reactions: BTreeMap<String, GraphTool>,
    scripts: BTreeMap<String, String>,
    /// **The version of the template** (20 November 2026): a hash of what this load put in service — the manifest,
    /// its scripts, its graphs and schemas, and the content the binary embeds (`builtin:` and `@builtin:`). Every tool
    /// call says it, and the rows whose entity declares `writes.template` carry it.
    template_hash: String,
    /// Les entités **décrites** que chaque outil vise (payloads, bindings,
    /// nœuds de sélection/recherche) : ce que `describe()` reprend.
    tool_entities: BTreeMap<String, BTreeSet<String>>,
}
/// Lire un fichier du manifeste en nommant le chemin dans l'erreur : un
/// « The system cannot find the path specified. (os error 3) » sans chemin
/// ne dit pas lequel des graphes ou des schémas manque (vu au premier
/// `--describe` sous Windows, 10 octobre 2026).
/// Sous Windows, `canonicalize` rend un chemin verbatim (`\\?\D:\…`), que le
/// noyau prend à la lettre : les `..` des graphes relatifs au gabarit
/// (`../../tools/edit.mmd`) n'y sont plus résolus, et le fichier « manque »
/// (treizième essai du paquet npm, 10 octobre 2026). On rend au dossier du
/// manifeste sa forme ordinaire (`D:\…`) ; ailleurs, rien ne change.
fn sans_prefixe_verbatim(chemin: PathBuf) -> PathBuf {
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        let mut composants = chemin.components();
        if let Some(Component::Prefix(prefixe)) = composants.next() {
            if let Prefix::VerbatimDisk(lettre) = prefixe.kind() {
                let mut ordinaire = PathBuf::from(format!("{}:\\", lettre as char));
                for c in composants {
                    match c {
                        Component::RootDir => {}
                        autre => ordinaire.push(autre.as_os_str()),
                    }
                }
                return ordinaire;
            }
        }
    }
    chemin
}
fn lire_octets(lecteur: &dyn crate::lecteur::Lecteur, chemin: &Path) -> Result<Vec<u8>, String> {
    lecteur.lire(chemin).map_err(|e| format!("{} : {e}", chemin.display()))
}
/// **Le socle d'un agent de code** : les outils que toute tâche reçoit, dans l'ordre, déclarés une
/// fois par le gabarit atelier (lot d'ED du 15 novembre 2026).
pub const SOCLE: [&str; 9] = ["read_file", "list_files", "grep_files", "glob", "replace_text", "replace_lines", "insert_lines", "write", "run_command"];

/// **The instances a manifest declares**, read from its files (29 November 2026, the host's index of the instances):
/// one record per tool attached to an instance, shaped as an entity — `{entity: "Instance", id, tool, manifest,
/// template, values, owner, version}` — so that a base can take the index over one day. The JSON is the truth: nothing
/// is opened, nothing is kept beside it.
pub fn instances_of_manifest(manifest: &Path) -> Result<Vec<Value>, String> {
    let text = std::fs::read(manifest).map_err(|e| format!("{} : {e}", manifest.display()))?;
    let m: Value = serde_json::from_slice(&text).map_err(|e| format!("{} : {e}", manifest.display()))?;
    let dir = manifest.parent().unwrap_or(Path::new("."));
    let mut out = Vec::new();
    for (tool, attachment) in m["tools"].as_object().into_iter().flatten() {
        let Some(id) = attachment["instance"].as_str() else { continue };
        let file = dir.join("instances").join(format!("{id}.json"));
        let instance: Value = std::fs::read(&file)
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
            .map_err(|e| format!("{} : {e}", file.display()))?;
        let graph = instance["template"]["graph"].as_str().unwrap_or_default();
        let version = if graph.is_empty() || graph.starts_with(crate::builtin_templates::PREFIX) {
            json!({ "n": null, "date": null, "imprint": null })
        } else {
            template_version(&dir.join(graph))
        };
        out.push(json!({
            "entity": "Instance",
            "id": id,
            "tool": tool,
            "manifest": manifest,
            "template": instance["template"],
            "values": instance["values"],
            "owner": instance["owner"],
            "version": version,
        }));
    }
    Ok(out)
}

/// **The version of a template** (29 November 2026, Lucie's answer 2): `{n, date, imprint}` — `n` the commits that
/// changed the `.mmd` in the git history of its folder, `date` the last one's, `imprint` the git blob of the file as it
/// is (`git hash-object`). Computed by the host, never kept by hand; out of git, `n` and `date` are null.
fn template_version(file: &Path) -> Value {
    let dir = file.parent().unwrap_or(Path::new("."));
    let git = |args: &[&str]| -> Option<String> {
        let out = std::process::Command::new("git").args(args).current_dir(dir).output().ok()?;
        out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
    };
    let name = file.file_name().and_then(|n| n.to_str()).unwrap_or_default();
    let imprint = git(&["hash-object", "--", name]);
    let history: Vec<String> = git(&["log", "--follow", "--format=%cI", "--", name])
        .map(|text| text.lines().filter(|l| !l.is_empty()).map(str::to_string).collect())
        .unwrap_or_default();
    json!({
        "n": (!history.is_empty()).then_some(history.len()),
        "date": history.first(),
        "imprint": imprint,
    })
}

/// **The instances of a manifest** (28 November 2026, the framing of the instance): each tool that names an
/// `instance` reads `instances/<id>.json` beside the manifest — `{id, template: {graph, version?}, values}` — and takes
/// its template's `graph` and its values as `defaults`. Refused by name: `graph` and `instance` together, a file that is
/// not there or not readable, an `id` that is not its file's, a value of a sub-graph (`decide.candidates`, the next
/// lot).
fn resolve_instances(manifest: &mut serde_json::Value, dir: &Path, lecteur: &dyn crate::lecteur::Lecteur) -> Result<(), String> {
    let Some(tools) = manifest.get_mut("tools").and_then(serde_json::Value::as_object_mut) else {
        return Ok(());
    };
    for (name, attachment) in tools.iter_mut() {
        let Some(id) = attachment.get("instance").and_then(serde_json::Value::as_str).map(str::to_string) else {
            continue;
        };
        if attachment.get("graph").is_some() {
            return Err(format!("{name}: a tool names its template by `graph` or an instance by `instance`, not both"));
        }
        let file = Path::new("instances").join(format!("{id}.json"));
        let text = lire_octets(lecteur, &dir.join(&file)).map_err(|e| format!("{name}: {} : {e}", file.display()))?;
        let instance: serde_json::Value = serde_json::from_slice(&text).map_err(|e| format!("{name}: {} : {e}", file.display()))?;
        if instance["id"].as_str() != Some(id.as_str()) {
            return Err(format!("{name}: {} says its id is « {} », not « {id} »", file.display(), instance["id"].as_str().unwrap_or("")));
        }
        let graph = instance["template"]["graph"].as_str().ok_or_else(|| format!("{name}: {} has no template.graph", file.display()))?;
        let mut defaults = serde_json::Map::new();
        for (key, value) in instance["values"].as_object().cloned().unwrap_or_default() {
            if key.contains('.') {
                return Err(format!("{name}: {} : the value « {key} » of a sub-graph comes with the next lot of the instance", file.display()));
            }
            defaults.insert(key, value);
        }
        attachment["graph"] = serde_json::Value::String(graph.to_string());
        attachment["defaults"] = serde_json::Value::Object(defaults);
    }
    Ok(())
}

/// **Greffe le socle dans le manifeste d'une tâche** (sa valeur JSON, avant la lecture typée) :
/// chaque outil de [`SOCLE`] que le manifeste ne déclare pas y prend l'attachement du gabarit
/// atelier, son graphe désigné par `builtin:` (le gabarit extrait du binaire). Sous le même nom,
/// l'outil du backend gagne. Une écriture ne se greffe que si `ecrit` ; `run_command`, que si la
/// porte des commandes est ouverte. Un manifeste sans `workspace` ne reçoit rien.
pub fn greffer_le_socle(v: &mut serde_json::Value, ecrit: bool) -> Result<(), String> {
    let Some(workspace) = v.get("workspace").filter(|w| w.is_object()).cloned() else { return Ok(()) };
    let porte = workspace.get("commands").and_then(|c| c.as_str()).is_some_and(|c| c != "off");
    let atelier: serde_json::Value = crate::builtin_templates::get("backends/atelier/backend.json")
        .ok_or("le gabarit atelier livré manque : pas de socle")
        .and_then(|o| serde_json::from_slice(o).map_err(|_| "le gabarit atelier livré ne se lit pas"))?;
    if !v.get("tools").is_some_and(|t| t.is_object()) {
        v["tools"] = serde_json::json!({});
    }
    for nom in SOCLE {
        if v["tools"].get(nom).is_some() {
            continue;
        }
        let Some(mut a) = atelier["tools"].get(nom).cloned() else { continue };
        let ecrit_les_fichiers = a["policy"]["write_files"] == serde_json::json!(true);
        let lance = a["policy"]["run_commands"] == serde_json::json!(true);
        if (ecrit_les_fichiers && !ecrit) || (lance && !porte) {
            continue;
        }
        let graphe = a["graph"].as_str().unwrap_or_default().trim_start_matches("../").to_string();
        a["graph"] = serde_json::Value::String(format!("{}{graphe}", crate::builtin_templates::PREFIX));
        v["tools"][nom] = a;
    }
    Ok(())
}

fn lire_texte(lecteur: &dyn crate::lecteur::Lecteur, chemin: &Path) -> Result<String, String> {
    lecteur.lire_texte(chemin).map_err(|e| format!("{} : {e}", chemin.display()))
}

impl PreparedBackend {
    /// **Cet appel ne fait que lire** (c7, 15 novembre 2026 : la file des écritures sous une
    /// fermeture qui tient) : son graphe, instancié avec ses liaisons, est `snapshot_safe` (L6), son
    /// crochet après aussi, il n'écrit ni ne lance rien de sa politique et n'a pas de harnais. Le
    /// défaut est prudent : un outil inconnu, un graphe qui ne s'instancie pas ou un nœud non
    /// marqué est une écriture (rangée, jamais perdue ni appliquée à tort comme lecture).
    pub fn reads_only(&self, operation: &str, arguments: &Value) -> bool {
        let Some(tool) = self.reading_graph(operation) else { return false };
        let mut resolved = arguments.as_object().cloned().unwrap_or_default();
        resolved.extend(self.manifest.tools[operation].bindings.clone());
        let Ok(definition) = tool.instantiate(&Value::Object(resolved)) else { return false };
        self.nodes.snapshot_safe(&definition)
    }

    /// Common policy/harness/hook guard for a read, with actual or not-yet-known arguments.
    fn reading_graph(&self, operation: &str) -> Option<&GraphTool> {
        let (Some(tool), Some(attachment)) = (self.tools.get(operation), self.manifest.tools.get(operation)) else { return None };
        let policy = attachment.policy;
        if policy.write_files || policy.run_commands || policy.call_models || policy.attach_worktrees || policy.declare_tables { return None; }
        if !attachment.harness.before.is_empty() || !attachment.harness.after.is_empty() || !attachment.harness.on_accept.is_empty() { return None; }
        if self.after_hooks.get(operation).is_some_and(|hook| !self.nodes.snapshot_safe(hook.template())) { return None; }
        Some(tool)
    }

    /// A model may choose any arguments: only an unconditionally safe template proves a dry read.
    fn reads_only_template(&self, operation: &str) -> bool {
        self.reading_graph(operation).is_some_and(|tool| self.nodes.snapshot_safe(tool.template()))
    }

    /// Compile transport-independent search verbs without opening or querying a DB.
    pub fn compile_search_program(
        &self,
        program: &crate::dataflow::search_chain::SearchProgram,
    ) -> Result<crate::dataflow::search_chain::SearchPlan, String> {
        program.compile(
            &crate::dataflow::search_chain::SearchSchema {
                entities: &self.entities,
                relations: &self.relation_defs,
            },
            &self.nodes,
        )
    }

    /// **Les graphes réactifs déclarés, lus et validés**, par leur nom.
    ///
    /// Le montage les prendra ici — un par `Reactor::watch`, avec les
    /// liaisons de leur attachement (`manifest.reactions[nom].bindings`), que
    /// `run_tool` ne sait pas encore porter. Vide tant qu'aucun gabarit ne
    /// déclare de section `"reactions"`, ce qui est le cas aujourd'hui.
    /// Whether the tool's graph has a node of `node_type`.
    pub fn tool_uses_node(&self, tool: &str, node_type: &str) -> bool {
        self.tools.get(tool).is_some_and(|t| t.template().nodes.iter().any(|n| n.node_type == node_type))
    }

    pub fn reaction_graphs(&self) -> &BTreeMap<String, GraphTool> {
        &self.reactions
    }

    /// Les copies locales de gabarits livrés que ce manifeste désigne et qui en
    /// diffèrent.
    pub fn template_drift(&self) -> &[crate::builtin_templates::Drift] {
        &self.template_drift
    }

    /// Pure preparation: read and validate descriptors before opening a database.
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::load_avec(path, &crate::lecteur::Disque)
    }

    /// **Le chargement d'une tâche, avec le socle d'un agent de code** (page 09 du 15 novembre
    /// 2026) : les outils du socle que le manifeste ne déclare pas y sont greffés avant tout, les
    /// écritures seulement si la tâche a le droit d'écrire (`ecrit`). Voir [`greffer_le_socle`].
    pub fn load_pour_une_tache(path: &Path, ecrit: bool) -> Result<Self, String> {
        Self::load_avec_socle(path, &crate::lecteur::Disque, Some(ecrit))
    }

    /// **Le chargement par un lecteur** : le disque ([`crate::lecteur::Disque`]), ou
    /// le disque sous une proposition en mémoire ([`crate::lecteur::Recouvrement`]).
    /// Toute déclaration se lit par lui : c'est ce qui rend vrai « valider sans
    /// écrire » (`Backend::valider_sur`).
    pub fn load_avec(path: &Path, lecteur: &dyn crate::lecteur::Lecteur) -> Result<Self, String> {
        Self::load_avec_socle(path, lecteur, None)
    }

    fn load_avec_socle(path: &Path, lecteur: &dyn crate::lecteur::Lecteur, socle: Option<bool>) -> Result<Self, String> {
        let mut brut = lire_octets(lecteur, path)?;
        if let Some(ecrit) = socle {
            let mut v: serde_json::Value = serde_json::from_slice(&brut).map_err(|e| e.to_string())?;
            greffer_le_socle(&mut v, ecrit)?;
            brut = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
        }
        // **The entities in their own file** (brick 7a, 1 December 2026): `entities/<name>.json` beside the manifest
        // declares the entity `<name>` in the manifest's form, merged here, a proposal's files included.
        // The relations the same way, in `relations/<name>.json` (brick 7d).
        let mut entity_files = BTreeMap::new();
        let mut relation_files = BTreeMap::new();
        for (folder, key, what, files) in [("entities", "entities", "entity", &mut entity_files), ("relations", "relations", "relation", &mut relation_files)] {
            let dossier = path.parent().unwrap_or(Path::new(".")).join(folder);
            if !lecteur.est_dossier(&dossier) {
                continue;
            }
            let mut v: serde_json::Value = serde_json::from_slice(&brut).map_err(|e| e.to_string())?;
            let mut fichiers = lecteur.lister(&dossier).map_err(|e| format!("{}: {e}", dossier.display()))?;
            fichiers.sort();
            for f in fichiers.into_iter().filter(|f| f.extension().is_some_and(|e| e == "json")) {
                let name = f.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let relative = format!("{folder}/{name}.json");
                let text = lecteur.lire_texte(&f).map_err(|e| format!("{relative}: {e}"))?;
                let declared: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{relative}: {e}"))?;
                if v[key].get(&name).is_some() {
                    return Err(format!("the {what} « {name} » is declared twice, in the manifest and in {relative}: keep one"));
                }
                if !v[key].is_object() {
                    v[key] = serde_json::json!({});
                }
                v[key][&name] = declared;
                files.insert(name, relative);
            }
            brut = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
        }
        // **Les gabarits livrés désignés par leur nom** (`builtin:tools/list.mmd`,
        // `crate::builtin_templates`) : résolus vers le gabarit extrait du binaire
        // avant toute lecture. Sans `builtin:`, la lecture directe garde la ligne
        // et la colonne de ses erreurs.
        // Un manifeste qui déclare ou cite une activation passe par la valeur JSON :
        // les noms cités s'y résolvent avant la lecture typée.
        // **The instances** (28 November 2026): a tool that names an `instance` takes its template and its values from
        // `instances/<id>.json`, read here, before the names a template cites are resolved.
        if brut.windows(b"\"instance\"".len()).any(|w| w == b"\"instance\"") {
            let mut v: serde_json::Value = serde_json::from_slice(&brut).map_err(|e| e.to_string())?;
            resolve_instances(&mut v, path.parent().unwrap_or(Path::new(".")), lecteur)?;
            brut = serde_json::to_vec(&v).map_err(|e| e.to_string())?;
        }
        let builtin = brut.windows(crate::builtin_templates::PREFIX.len()).any(|w| w == crate::builtin_templates::PREFIX.as_bytes());
        let active = brut.windows(b"\"activation".len()).any(|w| w == b"\"activation");
        let manifest: BackendManifest = if builtin || active {
            let mut v: serde_json::Value = serde_json::from_slice(&brut).map_err(|e| e.to_string())?;
            if builtin {
                crate::builtin_templates::resolve_avec(&mut v, &mut |nom| lecteur.chemin_builtin(nom))?;
            }
            resoudre_les_activations(&mut v)?;
            serde_json::from_value(v).map_err(|e| champ_inconnu_dit(e.to_string()))?
        } else {
            serde_json::from_slice(&brut).map_err(|e| champ_inconnu_dit(e.to_string()))?
        };
        if manifest.version != 1 {
            return Err("unsupported backend manifest version".into());
        }
        let mut manifest = manifest;
        manifest.entity_files = entity_files;
        manifest.relation_files = relation_files;
        // A matching key names fields its two entities declare (brick 7d).
        for (name, relation) in &manifest.relations {
            if let Some(m) = &relation.matching {
                for (end, entity, field) in [("from", &relation.def.from, &m.from), ("to", &relation.def.to, &m.to)] {
                    if let Some(e) = manifest.entities.get(entity) {
                        if !e.config.fields.contains_key(field) {
                            return Err(format!("relation « {name} »: its match {end} « {field} » is not a field of {entity}"));
                        }
                    }
                }
            }
        }
        // A pattern that does not parse is refused at load, by its name, not at the first write.
        manifest.secret_patterns()?;
        let embed = manifest.embed_source()?;
        for (capability, source) in manifest.models.iter() {
            source.check_log(&format!("models.{}", format!("{capability:?}").to_lowercase()))?;
        }
        for source in manifest.models.modeles_de_langage() {
            source.check_log("models.llm")?;
        }
        // **Le repli par activation est le même fournisseur, au placement près** (décision
        // de c7) : un écart hors placement se refuse au chargement, nommé.
        for (capacite, source) in manifest.models.iter() {
            if let (Some(principale), crate::model_source::Fallback::Activation(repli)) = (&source.activation, &source.fallback) {
                if let Some(ecart) = crate::model_source::activation::difference_outside_placement(principale, repli.as_ref()) {
                    return Err(format!(
                        "models.{}.fallback : le repli « {} » diffère de « {} » hors placement : {ecart}",
                        capacite.name(), repli.nom_pour(source), principale.nom_pour(source)
                    ));
                }
            }
        }
        // Un creux qui déclare sa dimension déclare son dual : elle est celle du
        // dense, sinon le dual rendrait des vecteurs d'une autre taille que ceux
        // du catalogue (garde de c7, 14 novembre 2026). Dit au chargement, pas à
        // la première recherche.
        if let Some(creux) = manifest.models.get(&crate::model_source::Capability::Sparse) {
            if let (Some(d), Some(e)) = (creux.dimensions, embed.dimensions) {
                if d != e {
                    return Err(format!(
                        "models.sparse.dimensions ({d}) diffère de la dimension du dense ({e}) : le dual du creux rendrait des vecteurs d'une autre taille que ceux du catalogue"
                    ));
                }
            }
        }
        // **Le plafond d'une requête embarquée** ne dépasse pas ce que le modèle
        // accepte, au pire ratio (18 novembre 2026, point D de la page des bornes) :
        // un jeton par caractère (accents, emojis, CJK, hexadécimal), plus les deux
        // jetons spéciaux. Le 15 novembre, la borne supposait trois caractères par
        // jeton : vraie pour la prose et le code, fausse d'un facteur 3 au pire.
        if let Some(q) = embed.query_max_chars {
            if q == 0 {
                return Err("models.embed.query_max_chars doit être positif".into());
            }
            if let Some(haut) = embed.context_tokens.map(|c| c.saturating_sub(2)) {
                if q > haut {
                    return Err(format!(
                        "models.embed.query_max_chars ({q}) dépasse context_tokens − 2 ({haut}) : au pire, un caractère vaut un jeton (accents, emojis, CJK), et le modèle couperait la requête"
                    ));
                }
            }
        }
        if manifest.database.as_os_str().is_empty()
            || manifest.database.to_string_lossy() == ":memoire:"
        {
            return Err("backend requires a persistent database path".into());
        }
        let directory = sans_prefixe_verbatim(
            lecteur.identite(path)
                .map_err(|e| format!("{} : {e}", path.display()))?
                .parent()
                .unwrap()
                .to_path_buf(),
        );
        if let Some(w) = &manifest.workspace {
            if let Some(nom) = &w.index {
                if !crate::backend_code::KNOWN_INDEX_SCHEMAS.contains(&nom.as_str()) {
                    return Err(format!(
                        "workspace.index : schéma « {nom} » inconnu — les schémas connus : {}",
                        crate::backend_code::KNOWN_INDEX_SCHEMAS.join(", ")
                    ));
                }
            }
            // **Les signaux montés sur le schéma nommé se valident ici, dans
            // les deux sens** : un signal qui demande un modèle refuse sans
            // lui, et un modèle que rien ne lit refuse aussi.
            if !w.imports.is_empty() {
                if w.index.as_deref() != Some("code") {
                    return Err("workspace.imports sans workspace.index = \"code\" : les renommages se lisent \
                         à l'ingestion du code — une déclaration que rien ne lit"
                        .to_string());
                }
                // Une langue que les règles d'import ne connaissent pas se refuse en la nommant.
                #[cfg(feature = "code")]
                {
                    let connues = codeparsers::import_resolution::regles::Regles::partagees(None).langues();
                    if let Some(l) = w.imports.keys().find(|l| !connues.contains(l)) {
                        return Err(format!(
                            "workspace.imports : langue « {l} » inconnue — les langues qui ont des règles d'import : {}",
                            connues.join(", ")
                        ));
                    }
                }
            }
            if !w.locks_via.is_empty() && w.index.as_deref() != Some("code") {
                return Err("workspace.locks_via sans workspace.index = \"code\" : les fonctions de \
                     verrou se lisent à l'ingestion du code — une déclaration que rien ne lit"
                    .to_string());
            }
            if let Some(q) = &w.queries_via {
                if w.index.as_deref() != Some("code") {
                    return Err("workspace.queries_via sans workspace.index = \"code\" : les tests par \
                         requêtes se relient à l'ingestion du code — une déclaration que rien ne lit"
                        .to_string());
                }
                // Une expression fautive se refuse au chargement, en la
                // nommant, pas à la première ingestion.
                #[cfg(feature = "code")]
                crate::queries_via::CompiledQueriesVia::compile(q)?;
                #[cfg(not(feature = "code"))]
                let _ = q;
            }
            if !w.index_signals.is_empty() && w.index.is_none() {
                return Err(
                    "workspace.index_signals sans workspace.index : les signaux se montent \
                     sur les entités d'un schéma nommé — déclarez l'index, ou retirez la clé"
                        .into(),
                );
            }
            let mut index_veut_creux = false;
            for (entite, signaux) in &w.index_signals {
                for signal in signaux {
                    match signal.as_str() {
                        "bm25" | "vector" => {}
                        "sparse" => index_veut_creux = true,
                        autre => {
                            return Err(format!(
                                "workspace.index_signals.{entite} : signal « {autre} » \
                                 inconnu (bm25, vector, sparse)"
                            ));
                        }
                    }
                }
            }
            // **`auto` sans bac à sable refuse** : la sentinelle peut accorder
            // librement, il faut que le noyau tienne — c'est la condition qui
            // rend ce mode honnête. Et le mode landlock se prouve au
            // chargement : un noyau qui ne sait pas le dit ici, pas au
            // milieu d'un tour d'agent.
            #[cfg(feature = "code")]
            {
                use crate::backend_code::{CommandGate, SandboxMode};
                if w.commands == CommandGate::Auto && w.sandbox.mode == SandboxMode::Off {
                    return Err(
                        "workspace.commands: \"auto\" exige un bac à sable — retirez \
                         \"sandbox\": {\"mode\": \"off\"}, ou passez en \"approval\""
                            .into(),
                    );
                }
                #[cfg(target_os = "linux")]
                if w.sandbox.mode == SandboxMode::Landlock {
                    lecteur.verifier_environnement("workspace.sandbox.landlock", &mut || {
                        crate::commande::BacASable::autour("/").ruleset().map(|_| ()).map_err(|e| format!(
                            "le bac à sable Landlock ne se monte pas sur ce noyau ({e}) — déclarez \
                             \"sandbox\": {{\"mode\": \"off\"}} en le sachant"
                        ))
                    })?;
                }
                #[cfg(not(target_os = "linux"))]
                if w.sandbox.mode == SandboxMode::Landlock && w.commands != CommandGate::Off {
                    return Err(
                        "le bac à sable Landlock demande Linux — \"sandbox\": \
                         {\"mode\": \"off\"} en le sachant"
                            .into(),
                    );
                }
            }
            if index_veut_creux
                && !manifest.models.contains_key(&crate::model_source::Capability::Sparse)
            {
                return Err(
                    "workspace.index_signals déclare le signal sparse : `models.sparse` est \
                     requis (par exemple {\"provider\": \"service\", \"model\": \"bge-m3\"})"
                        .into(),
                );
            }
            if cfg!(not(feature = "code")) {
                return Err(
                    "la clé `workspace` demande un binaire bâti avec la feature `code` — \
                     rebâtir avec elle, ou retirer la clé du manifeste"
                        .into(),
                );
            }
            let root = if w.root.is_absolute() {
                w.root.clone()
            } else {
                directory.join(&w.root)
            };
            if !lecteur.est_dossier(&root) {
                return Err(format!(
                    "workspace : la racine {} n'existe pas — donnez un dossier existant, relatif au manifeste ou absolu",
                    root.display()
                ));
            }
        }
        let (mut nodes, _) = builtin_graph_tools().map_err(|e| e.to_string())?;
        // The stand-in of a dry run (brick 10b): the backend's own, never a builtin a model sees as a tool.
        nodes.register(Box::new(crate::dataflow::would_node::WouldNodeFactory));
        // An agent's declarations (bricks 7c/7e): the backend's own nodes, they write its folder.
        nodes.register(Box::new(crate::dataflow::declare_nodes::DeclareNodeFactory(crate::dataflow::declare_nodes::Kind::Entity)));
        nodes.register(Box::new(crate::dataflow::declare_nodes::DeclareNodeFactory(crate::dataflow::declare_nodes::Kind::Relation)));
        nodes.register(Box::new(crate::backend_nodes::EntityRecordFactory));
        nodes.register(Box::new(crate::backend_nodes::EntityBatchFactory));
        nodes.register(Box::new(crate::backend_nodes::SnapshotFinishFactory));
        nodes.register(Box::new(crate::backend_nodes::SnapshotUndoFactory));
        nodes.register(Box::new(crate::backend_nodes::SnapshotSessionFactory));
        nodes.register(Box::new(crate::backend_nodes::RelationBatchFactory));
        nodes.register(Box::new(crate::dataflow::plan_node::PlanNodeFactory));
        // A slow read for the tests only (`lecture_lente`): the stop of a call through the host's path.
        #[cfg(test)]
        nodes.register(Box::new(lecture_lente::SlowReadNodeFactory));
        // Les sous-graphes cités (GraphNode, ForEachNode) : leur registre est
        // celui-ci, posé une fois bâti, plus bas.
        let registre_des_sous_graphes = crate::dataflow::foreach_node::RegistreDesSousGraphes::default();
        nodes.register(Box::new(crate::dataflow::foreach_node::CitedGraphNodeFactory { registre: registre_des_sous_graphes.clone() }));
        nodes.register(Box::new(crate::dataflow::foreach_node::ForEachNodeFactory { registre: registre_des_sous_graphes.clone() }));
        nodes.register(Box::new(crate::dataflow::repeat_node::RepeatNodeFactory { registre: registre_des_sous_graphes.clone() }));
        // ── Les nœuds scriptés du dossier `nodes/` ──────────────────────────
        //
        // Découverts, pas listés : un dossier de déclarations se copie tel
        // quel. Revérifiés à chaque chargement, donc à chaque rechargement.
        let mut scripted_types = BTreeSet::new();
        let declared = crate::dataflow::scripted_node::discover_avec(
            &directory.join("nodes"),
            &crate::script::ScriptLimits::default(),
            lecteur,
        )
        .map_err(|errors| format!("nodes/ : {}", errors.join(" ; ")))?;
        for factory in declared {
            let name = crate::dataflow::NodeFactory::node_type(&factory).to_string();
            if nodes.has(&name) {
                return Err(format!(
                    "nodes/ : le nœud déclaré « {name} » porte le nom d'un nœud fourni — \
                     renommez-le"
                ));
            }
            scripted_types.insert(name);
            nodes.register(Box::new(factory));
        }
        // ── Les composants d'interface et leurs bibliothèques ──────────────
        let components = Arc::new(
            crate::components::Components::load_in_avec(&directory, &ecran_du_backend(&manifest, path, lecteur), lecteur)
                .map_err(|errors| format!("components/ : {}", errors.join(" ; ")))?,
        );
        let mut schemas = HashMap::new();
        let mut presentations: HashMap<String, Value> = HashMap::new();
        let mut mappings = HashMap::new();
        let mut entities = HashMap::new();
        let mut validators = HashMap::new();
        let mut miroirs = HashMap::new();
        for (name, entity) in &manifest.entities {
            crate::schema::validate_identifier(name, "entity").map_err(|e| e.to_string())?;
            let schema: Value = serde_json::from_slice(
                &lire_octets(lecteur, &directory.join(&entity.schema))?,
            )
            .map_err(|e| e.to_string())?;
            validators.insert(
                name.clone(),
                Arc::new(jsonschema::validator_for(&schema).map_err(|e| e.to_string())?),
            );
            if let Some(decl) = &entity.files {
                let racine = manifest.files_root.as_ref().ok_or_else(|| {
                    format!("{name}.files : déclarez `files_root` (la racine des fichiers, relative au manifeste)")
                })?;
                miroirs.insert(
                    name.clone(),
                    Arc::new(crate::fichiers_entite::Miroir::nouveau_avec(name, directory.join(racine), decl.clone(), &schema, &directory, lecteur)?),
                );
            }
            let mapping = JsonSchemaMapping::from_schema(&schema)?;
            let mut config = entity.config.clone();
            for (field, declared) in &config.fields {
                let mapped = mapping
                    .fields
                    .get(field)
                    .ok_or_else(|| format!("{name}.{field}: missing from payload schema"))?;
                if mapped.field_type != declared.field_type {
                    return Err(format!("{name}.{field}: conflicting field type"));
                }
            }
            for (field, definition) in &mapping.fields {
                config
                    .fields
                    .entry(field.clone())
                    .or_insert_with(|| definition.clone());
            }
            for transition in &entity.writes.transition_dates {
                if !config.fields.contains_key(&transition.field) {
                    return Err(format!("unknown transition field {}", transition.field));
                }
            }
            let generated: Vec<&String> = [
                &entity.writes.created_at,
                &entity.writes.updated_at,
                &entity.writes.revision,
            ]
            .into_iter()
            .flatten()
            .chain(
                entity
                    .writes
                    .transition_dates
                    .iter()
                    .map(|t| &t.timestamp_field),
            )
            .collect();
            if generated
                .iter()
                .collect::<std::collections::HashSet<_>>()
                .len()
                != generated.len()
            {
                return Err("duplicate generated field".into());
            }
            for field in generated {
                let f = config
                    .fields
                    .get(field)
                    .ok_or_else(|| format!("generated field {field} missing"))?;
                if !matches!(
                    f.field_type,
                    crate::config::FieldType::Int64 | crate::config::FieldType::Integer
                ) {
                    return Err(format!("generated field {field} must be an integer"));
                }
            }
            // L'erreur dit de quelle entité elle vient : sans le nom, « Field 'x' »
            // ne se retrouvait pas dans un manifeste de plusieurs entités.
            config.validate().map_err(|e| format!("{name}: {e}"))?;
            // **Une entité sans champ de contenu se refuse ici, au chargement**,
            // et non plus à l'ouverture (`register_entity`), où le refus ne
            // disait ni le manifeste ni quoi écrire. Tout ce que le chargement
            // peut vérifier se refuse au chargement (10-11 octobre 2026).
            if !config.signals.is_empty() && !config.has_simple_pipeline() && !config.has_kb_participation() {
                return Err(format!(
                    "{name}: aucun champ de contenu — marquez au moins un champ `isContent: true` \
                     (ou `contentFor` / `titleFor` vers une base de connaissances) ; sans contenu, \
                     l'entité n'est ni cherchable ni découpée"
                ));
            }
            if config.derived.is_none() && config.hashsafe.as_ref().is_none_or(|v| v.is_empty()) {
                return Err(format!("{name}: stable hashsafe identity required"));
            }
            if let Some(p) = schema.get("x-presentation") {
                crate::dataflow::llm_nodes::check_presentation(p).map_err(|e| format!("{name}: x-presentation: {e}"))?;
                presentations.insert(name.clone(), p.clone());
            }
            schemas.insert(name.clone(), schema);
            mappings.insert(name.clone(), mapping);
            entities.insert(name.clone(), config);
        }
        // Tous les miroirs connus : chacun apprend quelles entités n'ont pas de
        // fichier à elles (leurs lignes voyagent dans les blocs qui les citent).
        let sans_fichier: BTreeSet<String> =
            manifest.entities.keys().filter(|e| !miroirs.contains_key(*e)).cloned().collect();
        // Relatifs à la racine (commune à tous les miroirs d'un manifeste).
        let dossier = |m: &crate::fichiers_entite::Miroir| -> PathBuf { PathBuf::from(&m.decl.dir) };
        let mut migrations = Vec::new();
        for mig in &manifest.files_format.migrations {
            let script = lire_texte(lecteur, &directory.join(&mig.script))
                .map_err(|e| format!("files_format.migrations ({} → {}) : {e}", mig.from, mig.to))?;
            migrations.push((mig.from, mig.to, script));
        }
        let format = Arc::new(crate::fichiers_entite::FormatDuDossier {
            version: manifest.files_format.version,
            gabarit: manifest.name.clone(),
            gabarit_version: manifest.version,
            migrations,
        });
        for (nom, m) in &miroirs {
            let _ = m.sans_fichier.set(sans_fichier.clone());
            let _ = m.format.set(format.clone());
            let le_mien = dossier(m);
            let voisins: Vec<PathBuf> = miroirs
                .iter()
                .filter(|(autre, _)| *autre != nom)
                .map(|(_, a)| dossier(a))
                .filter(|d| d != &le_mien && (le_mien.as_os_str().is_empty() || d.starts_with(&le_mien)))
                .collect();
            let _ = m.dossiers_voisins.set(voisins);
        }
        let provided_schema = backend_schema::provided_schema(manifest.workspace.as_ref());
        let schema = backend_schema::SchemaFacts::compose(&entities, &manifest.relations, &provided_schema)?;
        if let Some(ui) = &manifest.ui_state {
            if !entities.contains_key(&ui.entity) {
                return Err(format!(
                    "ui_state : l'entité « {} » n'est pas déclarée dans \"entities\" ; c'est elle qui garde les cases d'écran de portée hôte",
                    ui.entity
                ));
            }
        }
        for (name, relation) in &manifest.relations {
            crate::schema::validate_identifier(name, "relation").map_err(|e| e.to_string())?;
            // **A relation is not named like an entity or another relation, case ignored**
            // (ticket 2026-10-18): the engine does not tell their tables apart by case, and the
            // clash broke at the first link, far from the manifest.
            if let Some(entity) = schema.entities.keys().find(|e| e.eq_ignore_ascii_case(name)) {
                return Err(format!(
                    "relation « {name} » : le moteur ne distingue pas son nom de l'entité « {entity} » (la casse près) — renommez la relation"
                ));
            }
            if let Some(other) = manifest.relations.keys().find(|r| *r != name && r.eq_ignore_ascii_case(name)) {
                let (a, b) = if other < name { (other, name) } else { (name, other) };
                return Err(format!(
                    "relations « {a} » et « {b} » : le moteur ne distingue pas leurs noms (la casse près) — renommez l'une des deux"
                ));
            }
            if !schema.entities.contains_key(relation.from.as_str()) || !schema.entities.contains_key(relation.to.as_str()) {
                return Err(format!("{name}: unknown relation endpoint"));
            }
            // Les états permis d'un bout : il faut un cycle de vie, et des
            // états qui y existent — sinon la garde ne pourrait jamais passer,
            // ou jamais refuser.
            for (cle, entite, permis) in [
                ("from_states", &relation.from, &relation.from_states),
                ("to_states", &relation.to, &relation.to_states),
            ] {
                let Some(permis) = permis else { continue };
                let Some(cycle) = schema.entities[entite.as_str()].lifecycle.as_ref() else {
                    return Err(format!(
                        "relation « {name} » : {cle} sur « {entite} », qui n'a pas de cycle de vie — \
                         retirez {cle}, ou déclarez un lifecycle sur l'entité"
                    ));
                };
                let connus = cycle.states();
                if permis.is_empty() {
                    return Err(format!("relation « {name} » : {cle} est vide — aucun lien ne pourrait se poser"));
                }
                for etat in permis {
                    if !connus.contains(&etat.as_str()) {
                        return Err(format!(
                            "relation « {name} » : {cle} nomme « {etat} », qui n'est pas un état de \
                             « {entite} » (états : {})",
                            connus.join(", ")
                        ));
                    }
                }
            }
        }
        let scripts = manifest
            .scripts
            .iter()
            .map(|(name, path)| {
                let text =
                    lire_texte(lecteur, &directory.join(path))?;
                if text.len() > 65536 {
                    return Err(format!("script {name} too large"));
                }
                Ok((name.clone(), text))
            })
            .collect::<Result<BTreeMap<_, _>, String>>()?;
        let prepare_hooks = |hooks: &[HookGraph]| -> Result<Vec<PreparedHook>, String> {
            hooks
                .iter()
                .map(|hook| {
                    let source = lire_texte(lecteur, &directory.join(&hook.graph))?;
                    let tool = GraphTool::from_mermaid(&source)
                        .and_then(|t| t.bind(&nodes))
                        .map_err(|e| e.to_string())?;
                    if tool.params().len() != 1 || tool.params()[0].name != "context" {
                        return Err("hook graph must declare exactly one context parameter".into());
                    }
                    let data = hook
                        .data
                        .iter()
                        .map(|(key, path)| {
                            let bytes =
                                lire_octets(lecteur, &directory.join(path))?;
                            Ok((
                                key.clone(),
                                serde_json::from_slice::<Value>(&bytes)
                                    .map_err(|e| e.to_string())?,
                            ))
                        })
                        .collect::<Result<serde_json::Map<_, _>, String>>()?;
                    Ok(PreparedHook {
                        tool,
                        data: Value::Object(data),
                    })
                })
                .collect()
        };
        let mut harnesses = HashMap::new();
        // Le schéma contre lequel un Plan déclaré se vérifie : les champs de
        // chaque entité (`_uuid` compris), les deux bouts de chaque relation.
        let schema_des_plans = rag3weaver_ir::PlanSchema {
            tables: entities
                .iter()
                .map(|(nom, e): (&String, &EntityConfig)| {
                    (nom.clone(), e.fields.keys().cloned().chain(["_uuid".to_string()]).collect())
                })
                .collect(),
            relations: manifest.relations.iter().map(|(nom, r)| (nom.clone(), (r.def.from.clone(), r.def.to.clone()))).collect(),
        };
        // Et le schéma nommé du workspace (`workspace.index`), que le manifeste ne déclare pas :
        // ses entités s'enregistrent à l'ouverture, mais un Plan se vérifie dès le chargement.
        #[cfg(feature = "code")]
        let schema_des_plans = {
            let mut s = schema_des_plans;
            if manifest.workspace.as_ref().and_then(|w| w.index.as_deref()) == Some("code") {
                let (tables, relations) = crate::code::plan_schema();
                s.tables.extend(tables);
                s.relations.extend(relations);
            }
            s
        };
        // The file boundary: a list of roots, or "*", said at the load (1 December 2026).
        match &manifest.file_access {
            Some(FileAccess::Everything(s)) if s != "*" => {
                return Err(format!("file_access: a list of roots, or \"*\" for every file, not \"{s}\""));
            }
            Some(FileAccess::Everything(_)) => eprintln!("[backend] {} : file_access \"*\" — ce backend lit tous les fichiers", manifest.name),
            _ => {}
        }
        let mut after_hooks = BTreeMap::new();
        let mut tools = BTreeMap::new();
        let mut types_des_sous_graphes: BTreeMap<String, Vec<(String, Value)>> = BTreeMap::new();
        let mut tool_schemas = BTreeMap::new();
        let mut tool_validators = HashMap::new();
        for (name, attachment) in &manifest.tools {
            crate::schema::validate_identifier(name, "tool").map_err(|e| e.to_string())?;
            if manifest.search_graphs && SEARCH_TOOLS.contains(&name.as_str()) {
                return Err(format!("reserved search tool {name}"));
            }
            if manifest.graph_tool && name == GRAPH_TOOL {
                return Err(format!("reserved tool {name} (graph_tool)"));
            }
            #[cfg(all(feature = "documents", feature = "code"))]
            if manifest.graph_runs.is_some() && [crate::document_views::DESCRIBE, crate::document_views::RANGE, crate::document_views::FIND].contains(&name.as_str()) {
                return Err(format!("reserved tool {name} (graph_runs: the views of a document)"));
            }
            if manifest.graph_runs.is_some() && (name == VALIDATE_GRAPH || name == RUN_GRAPH || name == READ_RESULT) {
                return Err(format!("reserved tool {name} (graph_runs)"));
            }
            if attachment.graph.as_os_str().is_empty() {
                return Err(format!("{name}: a tool names its template by `graph`, or an instance by `instance`"));
            }
            let source = lire_texte(lecteur, &directory.join(&attachment.graph))?;
            let mut tool = GraphTool::from_mermaid(&source)
                .and_then(|t| t.bind(&nodes))
                .map_err(|e| e.to_string())?;
            // An instance's values are the template's defaults; each checked against its setting's schema.
            for (key, value) in &attachment.defaults {
                tool.set_default(key, value.clone()).map_err(|e| format!("{name}: {e}"))?;
            }
            // **Les Plans déclarés** (`PlanNode(plan=@plans/…)`) : lus et vérifiés
            // ici, contre leur forme et contre le schéma du manifeste ; un Plan
            // faux refuse le gabarit.
            // A Plan cited by the tool's graph is read next to that graph's template (23 November 2026): a shipped
            // graph's `@plans/…` reads the shipped Plan, a local graph's the local one.
            let graphe_de_l_outil = attachment.graph.to_string_lossy().to_string();
            crate::dataflow::plan_node::resoudre_les_plans(&mut tool, |chemin| lecteur.lire_reference(&directory, &crate::dataflow::foreach_node::cited_path(&graphe_de_l_outil, chemin)), &schema_des_plans)
                .map_err(|e| format!("{name}: {e}"))?;
            // Les sous-graphes cités : lus, liés et vérifiés comme les Plans ;
            // leurs types de nœuds passent sous la politique de l'outil.
            let types = crate::dataflow::foreach_node::resolve_cited_graphs_from(&mut tool, &attachment.graph.to_string_lossy(), &|chemin| lecteur.lire_reference(&directory, chemin), &nodes)
                .map_err(|e| format!("{name}: {e}"))?;
            types_des_sous_graphes.insert(name.clone(), types);
            #[cfg(feature = "code")]
            crate::dataflow::invocation_nodes::validate_declared_operations(tool.template())?;
            crate::dataflow::render_nodes::verifier_le_cablage(name, tool.template())?;
            for key in attachment.bindings.keys() {
                if !tool.params().iter().any(|p| p.name == key.as_str()) {
                    return Err(format!("{name}: unknown binding {key}"));
                }
            }
            for avertissement in statuts_non_cables(name, tool.template()) {
                eprintln!("[backend] {avertissement}");
            }
            if let Some(hook) = &attachment.after {
                // Le graphe du crochet se charge et se valide ICI : un
                // crochet mal déclaré est une erreur de manifeste, pas un
                // silence — le silence couvre l'exécution, jamais le montage.
                let source = lire_texte(lecteur, &directory.join(&hook.graph))
                    .map_err(|e| format!("{name}: crochet after : {e}"))?;
                let hook_tool = GraphTool::from_mermaid(&source)
                    .and_then(|t| t.bind(&nodes))
                    .map_err(|e| format!("{name}: crochet after : {e}"))?;
                let permis = crate::backend_code::hook_nodes(&hook.policy);
                for node in &hook_tool.template().nodes {
                    if !permis.contains(&node.node_type.as_str())
                        && !scripted_types.contains(&node.node_type)
                    {
                        return Err(format!(
                            "{name}: crochet after : le nœud {} n'entre pas dans un \
                             crochet — un crochet n'écrit pas, ne bloque pas, ne lance \
                             rien ; pour lire des fichiers, ajoutez \"policy\": \
                             {{\"read_files\": true}} au crochet",
                            node.node_type
                        ));
                    }
                }
                if hook.max_lines == 0 {
                    return Err(format!("{name}: crochet after : max_lines doit être au moins 1"));
                }
                let veut_uuids = hook_tool.params().iter().any(|p| p.name == "result_uuids");
                if veut_uuids && hook.results_port.is_none() {
                    return Err(format!(
                        "{name}: crochet after : le gabarit déclare result_uuids — dites d'où \
                         ils viennent : \"results_port\": {{\"node\": \"render\", \
                         \"port\": \"results\"}}"
                    ));
                }
                if !veut_uuids && hook.results_port.is_some() {
                    return Err(format!(
                        "{name}: crochet after : results_port déclaré mais le gabarit ne \
                         demande pas result_uuids — retirez l'un ou ajoutez l'autre"
                    ));
                }
                after_hooks.insert(name.clone(), hook_tool);
            }
            let mut input = tool.tool_def().parameters;
            for (parameter, payload) in &attachment.input_payloads {
                if attachment.bindings.contains_key(parameter)
                    || input["properties"].get(parameter).is_none()
                {
                    return Err(format!(
                        "{name}: payload parameter {parameter} absent or bound"
                    ));
                }
                let schema = schemas
                    .get(&payload.entity)
                    .ok_or_else(|| format!("unknown payload entity {}", payload.entity))?;
                let entity = &manifest.entities[&payload.entity];
                let declared = input["properties"][parameter]["description"].as_str().filter(|d| !d.trim().is_empty()).map(str::to_string);
                let mut payload_input = payload_schema(schema, entity, &payload.view)?;
                if !payload_input["description"].as_str().is_some_and(|d| !d.trim().is_empty()) {
                    // The parameter's own description, else the entity's: a payload says what it carries.
                    let said = declared.unwrap_or_else(|| match entity.description.as_deref() {
                        Some(d) => format!("the {} record ({:?} view): {d}", payload.entity, payload.view),
                        None => format!("the {} record ({:?} view)", payload.entity, payload.view),
                    });
                    payload_input["description"] = Value::String(said);
                }
                input["properties"][parameter] = payload_input;
            }
            if let Some(props) = input.get_mut("properties").and_then(Value::as_object_mut) {
                for key in attachment.bindings.keys() {
                    props.remove(key);
                }
            }
            if let Some(required) = input.get_mut("required").and_then(Value::as_array_mut) {
                required.retain(|v| {
                    v.as_str()
                        .is_none_or(|k| !attachment.bindings.contains_key(k))
                });
            }
            // **Les filtres et options de recherche, typés depuis l'entité.** Le
            // graphe dit quel paramètre alimente un filtre ou des options, et
            // sur quelle entité (littérale ou liée) : le schéma, la grammaire,
            // les champs, leur vocabulaire et un exemple en découlent, pour
            // n'importe quel backend. Le validateur plus bas les applique.
            for node in &tool.template().nodes {
                let (cle_param, cle_entite, options) = match node.node_type.as_str() {
                    "SelectRecordsNode" => ("filter", "entity", false),
                    "SearchSourceNode" => ("options", "target_name", true),
                    _ => continue,
                };
                let Some(param) = node.config.get(cle_param).and_then(Value::as_str).and_then(|v| v.strip_prefix('$')) else {
                    continue;
                };
                if input["properties"].get(param).is_none() {
                    continue;
                }
                let entite = match node.config.get(cle_entite).and_then(Value::as_str) {
                    Some(v) => match v.strip_prefix('$') {
                        Some(lie) => attachment.bindings.get(lie).and_then(Value::as_str).map(str::to_string),
                        None => Some(v.to_string()),
                    },
                    None => None,
                };
                let Some(entite) = entite else {
                    continue;
                };
                let Some(mapping) = mappings.get(&entite) else {
                    continue;
                };
                let mut description = crate::json_schema::filter_description(&mapping.filter_fields);
                if let Some(d) = manifest.entities.get(&entite).and_then(|b| b.description.as_deref()) {
                    description = format!("{d} — {description}");
                }
                input["properties"][param] = if options {
                    crate::json_schema::search_options_schema(&description)
                } else {
                    let mut filtre = crate::json_schema::filter_condition_schema();
                    filtre["description"] = Value::String(description);
                    filtre["default"] = json!({});
                    filtre
                };
            }
            if let Some(path) = &attachment.harness.input_schema {
                input = serde_json::from_slice(
                    &lire_octets(lecteur, &directory.join(path))?,
                )
                .map_err(|e| e.to_string())?;
                let declared = tool.tool_def().parameters;
                let props = input["properties"]
                    .as_object()
                    .ok_or("harness schema requires root properties")?;
                if props.keys().any(|k| {
                    declared["properties"].get(k).is_none() || attachment.bindings.contains_key(k)
                }) {
                    return Err("harness schema cannot expose unknown or bound parameters".into());
                }
            }
            harnesses.insert(
                name.clone(),
                PreparedHarness {
                    before: prepare_hooks(&attachment.harness.before)?,
                    after: prepare_hooks(&attachment.harness.after)?,
                    on_accept: prepare_hooks(&attachment.harness.on_accept)?,
                },
            );
            input["additionalProperties"] = json!(false);
            tool_validators.insert(
                name.clone(),
                jsonschema::validator_for(&input).map_err(|e| e.to_string())?,
            );
            // **`view`, annoncé** (2b-C) : commun à tous les outils qui lisent, jamais
            // un paramètre de leur graphe ; retiré des arguments avant le validateur
            // ci-dessus. Un outil qui écrit ou lance une commande ne l'annonce pas,
            // et le refuse en se nommant s'il le reçoit.
            if !attachment.policy.write_files && !attachment.policy.run_commands {
                if let Some(props) = input["properties"].as_object_mut() {
                    props.insert("view".into(), json!({
                        "type": "object",
                        "description": "La vue lue : {layer: id ou nom de couche, rank?: génération}, ou {worktree: chemin absolu d'un worktree suivi, rank?} (sa couche de travail). Absente : la vue courante. Une vue inconnue se refuse avant toute lecture ; la réponse dit la vue lue (view.layer, view.rank, view.depth).",
                        "properties": {
                            "layer": {"type": "string", "minLength": 1, "description": "the layer to read, by its id or its name"},
                            "worktree": {"type": "string", "minLength": 1, "description": "the absolute path of a tracked worktree: its work layer is read"},
                            "rank": {"type": "integer", "description": "the generation of the layer to read; absent: its latest"}
                        },
                        "oneOf": [{"required": ["layer"]}, {"required": ["worktree"]}],
                        "additionalProperties": false
                    }));
                }
            }
            tool_schemas.insert(name.clone(), input);
            tools.insert(name.clone(), tool);
        }
        // Les outils qui portent l'un de ces nœuds, sous-graphes compris.
        let outils_portant = |types: &[&str]| -> Vec<String> {
            tools
                .iter()
                .filter(|(name, tool)| {
                    tool.template()
                        .nodes
                        .iter()
                        .map(|n| n.node_type.as_str())
                        .chain(types_des_sous_graphes.get(*name).into_iter().flatten().map(|(t, _)| t.as_str()))
                        .any(|t| types.contains(&t))
                })
                .map(|(name, _)| name.clone())
                .collect()
        };
        // Les outils qui lisent le creux, et ceux qui cherchent.
        let lecteurs_du_creux = outils_portant(crate::backend_code::SPARSE_READER_NODES);
        let search_tools = outils_portant(crate::backend_code::SEARCH_NODES);
        // La politique de chaque outil se vérifie au chargement : un graphe
        // qui déborde sa politique, ou une politique sans le workspace
        // qu'elle exige, se refuse en disant quoi faire.
        for (name, attachment) in &manifest.tools {
            if let Some(tool) = tools.get(name) {
                crate::backend_code::validate_tool_policy(
                    name,
                    tool.template()
                        .nodes
                        .iter()
                        .map(|n| (n.node_type.clone(), n.config.clone()))
                        .chain(types_des_sous_graphes.get(name).into_iter().flatten().cloned())
                        .filter(|(t, _)| !scripted_types.contains(t)),
                    &attachment.policy,
                    manifest.workspace.as_ref(),
                )?;
            }
        }
        // ── Les routes et les vues ──────────────────────────────────────
        let routes = crate::routes::Routes::load_avec(&manifest.routes, &directory, &|name| {
            tools.contains_key(name)
        }, lecteur)?;
        // ── The declared schedules: refused at load, with their reason ──
        crate::schedules::validate(
            &manifest.schedules,
            manifest.timezone.as_deref(),
            |name| tools.contains_key(name) || manifest.tools.contains_key(name),
            |entity| manifest.entities.contains_key(entity),
        )?;
        if manifest.schedule_concurrency == Some(0) {
            return Err("schedule_concurrency : au moins 1 (le nombre d'exécutions de rendez-vous qui jouent à la fois)".into());
        }
        // ── Les graphes réactifs ─────────────────────────────────────────
        //
        // Lus, construits et liés ici, au même étage que les outils : un
        // manifeste invalide se refuse au **chargement**, jamais à la
        // première panne. Ce que le montage fera de ces graphes n'est pas
        // écrit ici — `Reactor::watch` n'a encore aucun appelant dans tout
        // `src/`, et il attend l'exécution asynchrone.
        //
        // **Deux faits du réacteur que le montage devra prendre en compte**,
        // relevés en lisant `dataflow/reactor.rs` et écrits ici parce qu'un
        // manifeste validé doit exécuter le graphe qu'il déclare :
        //
        // 1. `run_tool` instancie avec `json!({})` — les liaisons déclarées
        //    ici ne l'atteignent pas encore. C'est pourquoi on vérifie plus
        //    bas que la fiche s'instancie **avec ses liaisons** : sans ce
        //    passage, une réaction liée partirait avec d'autres valeurs que
        //    celles du manifeste, ou pas du tout ;
        // 2. il exécute sous `NodeTypePolicy::All`. La liste blanche
        //    ci-dessous est donc **le seul** garde-fou, et il est au
        //    chargement. À dire au montage plutôt qu'à découvrir.
        let mut reactions = BTreeMap::new();
        for (name, attachment) in &manifest.reactions {
            crate::schema::validate_identifier(name, "reaction").map_err(|e| e.to_string())?;
            let source = lecteur.lire_texte(&directory.join(&attachment.graph))
                .map_err(|e| format!("la réaction « {name} » : {e}"))?;
            let graphe = GraphTool::from_mermaid(&source)
                .and_then(|t| t.bind(&nodes))
                .map_err(|e| format!("la réaction « {name} » : {e}"))?;
            valider_une_reaction(
                name,
                &graphe,
                &attachment.bindings,
                manifest.tools.contains_key(name),
                &scripted_types,
            )?;
            reactions.insert(name.clone(), graphe);
        }
        // 8. **Une réaction qui remonte une relation qu'aucun outil n'écrit**
        //    tournerait à chaque événement sans jamais rien trouver — c'est
        //    ainsi que `review_anchored` a vécu dans le gabarit `memory` jusqu'au
        //    11 octobre, sans un mot. Lu sur le manifeste seul : les relations
        //    que les réactions lisent contre celles que les outils écrivent,
        //    d'après la marque des paramètres des nœuds. Un outil dont la
        //    relation reste ouverte (l'appelant la nomme) les écrit toutes.
        let mut ecrites: BTreeSet<String> = BTreeSet::new();
        let mut toutes_ecrites = false;
        for (nom, outil) in &tools {
            let (noms, toute) = relations_nommees(outil, &manifest.tools[nom].bindings, &nodes, |a| a.write);
            ecrites.extend(noms);
            toutes_ecrites |= toute;
        }
        if !toutes_ecrites {
            for (nom, graphe) in &reactions {
                let (lues, _) =
                    relations_nommees(graphe, &manifest.reactions[nom].bindings, &nodes, |a| a.read);
                if let Some(r) = lues.iter().find(|r| !ecrites.contains(*r)) {
                    return Err(format!(
                        "la réaction « {nom} » remonte la relation « {r} », qu'aucun outil du \
                         manifeste n'écrit : elle tournerait sans jamais rien trouver — déclarez un \
                         outil qui la pose (`templates/tools/link.mmd`, `relation` liée à « {r} »)"
                    ));
                }
            }
        }
        // Les entités décrites que chaque outil vise : par ses payloads, par
        // un binding qui nomme une entité, ou par ses nœuds de sélection et
        // de recherche (entité littérale ou liée). `describe()` les reprend.
        let mut tool_entities: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (name, attachment) in &manifest.tools {
            let mut vues: BTreeSet<String> = attachment
                .input_payloads
                .values()
                .map(|p| p.entity.clone())
                .collect();
            for v in attachment.bindings.values() {
                if let Some(e) = v.as_str() {
                    if manifest.entities.contains_key(e) {
                        vues.insert(e.to_string());
                    }
                }
            }
            if let Some(tool) = tools.get(name) {
                for node in &tool.template().nodes {
                    let cle = match node.node_type.as_str() {
                        "SelectRecordsNode" => "entity",
                        "SearchSourceNode" => "target_name",
                        _ => continue,
                    };
                    let entite = match node.config.get(cle).and_then(Value::as_str) {
                        Some(v) => match v.strip_prefix('$') {
                            Some(lie) => attachment.bindings.get(lie).and_then(Value::as_str).map(str::to_string),
                            None => Some(v.to_string()),
                        },
                        None => None,
                    };
                    if let Some(e) = entite {
                        if manifest.entities.contains_key(&e) {
                            vues.insert(e);
                        }
                    }
                }
            }
            vues.retain(|e| manifest.entities[e].description.is_some());
            if !vues.is_empty() {
                tool_entities.insert(name.clone(), vues);
            }
        }
        // Les copies locales qui diffèrent du gabarit livré du même nom : dites à
        // l'ouverture (l'état de l'hôte, la page), pas découvertes à une erreur
        // d'argument plus loin.
        let template_drift = serde_json::from_slice::<serde_json::Value>(&brut)
            .map(|v| crate::builtin_templates::drift_avec(&directory, &v, lecteur))
            .unwrap_or_default();
        schema.registration_order()?;
        let relation_defs = schema.relations.clone();
        drop(schema);
        drop(provided_schema);
        // **Every script a graph names is declared** (20 November 2026): a `script_id` was only resolved at the call,
        // so a template whose graph named an undeclared script loaded, and failed in service. A cited graph is kept in
        // its node's configuration as {cite, mermaid, sous}: its text is read again for its nodes, and `sous` walked.
        fn undeclared_scripts(v: &Value, scripts: &BTreeMap<String, String>, out: &mut BTreeSet<String>) {
            match v {
                Value::Object(o) => {
                    if o.get("node_type").and_then(Value::as_str) == Some("RhaiNode") {
                        if let Some(id) = o.get("config").and_then(|c| c.get("script_id")).and_then(Value::as_str) {
                            if !id.contains('$') && !scripts.contains_key(id) {
                                out.insert(id.to_string());
                            }
                        }
                    }
                    // A cited graph is kept as {cite, mermaid, sous}: its own nodes are in its text.
                    if let (Some(_), Some(text)) = (o.get("cite"), o.get("mermaid").and_then(Value::as_str)) {
                        if let Ok(cited) = crate::dataflow::graph_tool::GraphTool::from_mermaid(text) {
                            undeclared_scripts(&serde_json::to_value(cited.template()).unwrap_or_default(), scripts, out);
                        }
                    }
                    for x in o.values() {
                        undeclared_scripts(x, scripts, out);
                    }
                }
                Value::Array(a) => a.iter().for_each(|x| undeclared_scripts(x, scripts, out)),
                _ => {}
            }
        }
        for (name, t) in tools.iter().chain(reactions.iter()) {
            let mut out = BTreeSet::new();
            undeclared_scripts(&serde_json::to_value(t.template()).unwrap_or_default(), &scripts, &mut out);
            if !out.is_empty() {
                return Err(format!(
                    "{name} : le graphe nomme un script que le manifeste ne déclare pas : {} — déclarez-le sous `scripts`",
                    out.into_iter().collect::<Vec<_>>().join(", ")
                ));
            }
        }
        let template_hash = {
            let mut h = blake3::Hasher::new();
            h.update(&brut);
            for (k, v) in &scripts {
                h.update(k.as_bytes());
                h.update(v.as_bytes());
            }
            for (k, t) in tools.iter().chain(reactions.iter()) {
                h.update(k.as_bytes());
                h.update(t.to_mermaid().as_bytes());
            }
            let mut names: Vec<&String> = schemas.keys().collect();
            names.sort();
            for n in names {
                h.update(n.as_bytes());
                h.update(schemas[n].to_string().as_bytes());
            }
            h.update(crate::builtin_templates::fingerprint().as_bytes());
            h.finalize().to_hex().to_string()
        };
        Ok(Self {
            template_hash,
            lecteurs_du_creux,
            search_tools,
            template_drift,
            manifest_path: lecteur.identite(path).map_err(|e| e.to_string())?,
            surcharges: Surcharges::default(),
            nom_de_la_tache: std::sync::RwLock::new(None),
            scripted_types,
            components,
            routes,
            relation_defs,
            manifest,
            embed,
            directory,
            entities,
            mappings,
            presentations,
            validators,
            miroirs,
            tools,
            after_hooks,
            reactions,
            nodes: {
                let nodes = Arc::new(nodes);
                registre_des_sous_graphes.poser(&nodes);
                nodes
            },
            tool_schemas,
            tool_validators,
            harnesses,
            scripts,
            tool_entities,
        })
    }
    /// Ce backend a-t-il besoin d'un service d'embarquement ? Oui dès
    /// qu'une entité déclare un signal vecteur ou sparse, ou qu'un
    /// workspace nomme le schéma de code (dont les scopes s'embarquent).
    /// Un backend en mots seuls démarre sans service — et son banc tourne
    /// sans carte.
    pub fn needs_embeddings(&self) -> bool {
        if self
            .manifest
            .workspace
            .as_ref()
            .and_then(|w| w.index.as_deref())
            .is_some()
        {
            return true;
        }
        self.entities
            .values()
            .any(|config| config.signals.vector() || config.signals.sparse())
    }

    /// Les composants d'interface et leurs bibliothèques, vérifiés.
    pub fn components(&self) -> Arc<crate::components::Components> {
        self.components.clone()
    }

    /// **Les composants tels qu'ils sont sur le disque**, relus et vérifiés
    /// contre le même écran qu'à l'ouverture : l'aperçu de l'IDE montre le
    /// disque, une déclaration éditée depuis l'ouverture comprise.
    pub fn components_on_disk(&self) -> Result<crate::components::Components, String> {
        self.components_on_disk_avec(&crate::lecteur::Disque)
    }

    /// [`Self::components_on_disk`], par un lecteur (une proposition).
    pub fn components_on_disk_avec(&self, lecteur: &dyn crate::lecteur::Lecteur) -> Result<crate::components::Components, String> {
        crate::components::Components::load_in_avec(&self.directory, &ecran_du_backend(&self.manifest, &self.manifest_path, lecteur), lecteur)
            .map_err(|errors| format!("components/ : {}", errors.join(" ; ")))
    }

    pub fn path(&self, path: &Path) -> PathBuf {
        self.directory.join(path)
    }

    /// **The settings of an instance, saved** (29 November 2026, « Enregistrer les réglages » in the workflow editor):
    /// each value is checked against the tool's settings — a setting it has, of its JSON type, within its bounds — then
    /// merged into the `values` of `instances/<id>.json`, the file's other fields kept: its path, its new text, and what
    /// it says. All or nothing: one refused value, and nothing to write. A tool attached to a file has no instance to
    /// write into. The writing is [`Backend::save_instance_values`]'s, by the backend's checked writer.
    pub fn instance_values_text(&self, tool: &str, values: &serde_json::Map<String, Value>) -> Result<(String, String, Value), String> {
        let attachment = self.manifest.tools.get(tool).ok_or_else(|| format!("{GRAPH_PAS_D_OUTIL} « {tool} » dans ce backend"))?;
        let Some(id) = &attachment.instance else {
            return Err(format!(
                "« {tool} » est attaché à un fichier ({}) et non à une instance : ses réglages n'ont pas où s'écrire",
                attachment.graph.display()
            ));
        };
        let settings = &self.tool_schemas[tool]["properties"];
        for (key, value) in values {
            let Some(setting) = settings.get(key) else {
                let known: Vec<&str> = settings.as_object().into_iter().flatten().map(|(k, _)| k.as_str()).collect();
                return Err(format!("« {key} » n'est pas un réglage de « {tool} » ; ses réglages : {}", known.join(", ")));
            };
            let kind = setting["type"].as_str().unwrap_or("");
            let fits = match kind {
                "integer" => value.is_i64() || value.is_u64(),
                "number" => value.is_number(),
                "string" => value.is_string(),
                "boolean" => value.is_boolean(),
                "object" => value.is_object(),
                "array" => value.is_array(),
                _ => true,
            };
            if !fits {
                return Err(format!("« {key} » attend une valeur {kind}, pas {value}"));
            }
            let below = setting["minimum"].as_f64().zip(value.as_f64()).is_some_and(|(min, v)| v < min);
            let above = setting["maximum"].as_f64().zip(value.as_f64()).is_some_and(|(max, v)| v > max);
            if below || above {
                return Err(format!("« {key} » vaut {value}, hors de ses bornes [{}..{}]", setting["minimum"], setting["maximum"]));
            }
        }
        let relative = format!("instances/{id}.json");
        let file = self.path(Path::new(&relative));
        let mut instance: Value = std::fs::read(&file)
            .map_err(|e| e.to_string())
            .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
            .map_err(|e| format!("{} : {e}", file.display()))?;
        if !instance["values"].is_object() {
            instance["values"] = json!({});
        }
        for (key, value) in values {
            instance["values"][key] = value.clone();
        }
        let text = serde_json::to_string_pretty(&instance).map_err(|e| e.to_string())?;
        Ok((relative, text, json!({ "instance": id, "values": instance["values"] })))
    }

    /// Le chemin canonique du manifeste chargé.
    pub fn manifest_path(&self) -> &Path {
        &self.manifest_path
    }

    /// **Impose des surcharges** : la base et le mode de déclarations
    /// remplacent ceux du manifeste, et les rechargements les gardent.
    pub fn avec_surcharges(mut self, surcharges: Surcharges) -> Self {
        if let Some(base) = &surcharges.database {
            self.manifest.database = base.clone();
        }
        if let Some(mode) = surcharges.declarations {
            self.manifest.declarations = mode;
        }
        if let Some(racine) = &surcharges.files_root {
            self.miroirs = self
                .miroirs
                .iter()
                .map(|(e, m)| {
                    let mut m = (**m).clone();
                    m.racine = racine.clone();
                    (e.clone(), Arc::new(m))
                })
                .collect();
        }
        if let (Some((racine, ecrit)), Some(w)) = (&surcharges.workspace, self.manifest.workspace.as_mut()) {
            w.root = racine.clone();
            w.read_only = !ecrit;
            w.dans_une_tache = true;
        }
        self.nom_de_la_tache = std::sync::RwLock::new(surcharges.nom_de_l_agent.clone());
        self.surcharges = surcharges;
        self
    }

    /// Les surcharges imposées à ce backend.
    pub fn surcharges(&self) -> &Surcharges {
        &self.surcharges
    }

    /// **Le nom de l'agent de ce backend** : la surcharge de la tâche, sinon `agent.name`, sinon
    /// « équipier ». La boucle de l'équipier le lit.
    pub fn nom_de_l_agent(&self) -> String {
        nom_de_l_agent(&self.manifest, &self.surcharges_vivantes())
    }

    /// Les surcharges, le nom de l'agent pris tel qu'il vit maintenant (renommé depuis l'ouverture).
    fn surcharges_vivantes(&self) -> Surcharges {
        let mut s = self.surcharges.clone();
        s.nom_de_l_agent = self.nom_de_la_tache.read().unwrap_or_else(|p| p.into_inner()).clone();
        s
    }

    /// **Renomme l'agent en place** (tty-18) : `None` rend celui du manifeste, sinon « équipier ». Le tour
    /// de chat suivant le lit ([`Self::nom_de_l_agent`]) ; rien ne se rouvre. Le nom est validé par
    /// l'appelant ([`valider_le_nom_de_l_agent`]).
    pub fn renommer_l_agent(&self, nom: Option<String>) {
        *self.nom_de_la_tache.write().unwrap_or_else(|p| p.into_inner()) = nom;
    }

    /// **La persona de l'agent de ce backend** : celle de la tâche, sinon `agent.persona`. L'invite la dit
    /// après les règles du socle, pour qu'elle colore le ton sans défaire une règle.
    pub fn persona_de_l_agent(&self) -> Option<String> {
        self.manifest.persona_de_l_agent(&self.surcharges)
    }

    /// La racine absolue du workspace, si ce backend en déclare un.
    pub fn workspace_root(&self) -> Option<PathBuf> {
        self.manifest.workspace.as_ref().map(|w| {
            if w.root.is_absolute() {
                w.root.clone()
            } else {
                self.directory.join(&w.root)
            }
        })
    }

    /// **Recharger le même manifeste par un lecteur**, avec les mêmes
    /// surcharges : ce que font le rechargement (le disque) et la validation
    /// d'une proposition (un recouvrement).
    pub fn recharger(&self, lecteur: &dyn crate::lecteur::Lecteur) -> Result<PreparedBackend, String> {
        Ok(Self::load_avec(&self.manifest_path, lecteur)?.avec_surcharges(self.surcharges_vivantes()))
    }

    /// **Le fichier de l'extension vectorielle à charger.** Un chemin déclaré
    /// est un forçage, relatif au manifeste. Un nom (`vector`) est celle du
    /// bâti, cherchée là où le moteur se trouve (voir
    /// [`resolve_vector_extension`]). Un gabarit livré ne la cherche jamais
    /// relativement à lui-même (ticket du 11 octobre 2026 : copié ailleurs, il
    /// ne s'ouvrait plus).
    pub fn vector_extension_path(&self) -> Result<PathBuf, String> {
        resolve_vector_extension(
            &self.manifest.vector_extension,
            &self.directory,
            crate::build_check::loaded_lib().as_deref(),
            std::env::var_os("RAG3DB_ROOT"),
            std::env::var_os("RAG3DB_LIBRARY_DIR"),
            std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)),
        )
    }
    pub fn describe(&self) -> Value {
        let mut tools:Vec<Value>=self.tools.iter().map(|(name,t)|{
            // La surcharge du manifeste, sinon la ligne du gabarit ; puis la
            // description de chaque entité visée — c'est elle qui distingue
            // deux outils de même forme, et l'agent choisit sur elle.
            let attachment = &self.manifest.tools[name];
            let mut description = attachment
                .description
                .clone()
                .unwrap_or_else(|| t.tool_def().description);
            if let Some(vues) = self.tool_entities.get(name) {
                for e in vues {
                    if let Some(d) = self.manifest.entities[e].description.as_deref() {
                        description.push_str(&format!(" Cible « {e} » : {d}"));
                    }
                }
            }
            // `policy` : ce que l'outil a le droit de faire (lire, écrire,
            // exécuter, son effet d'écran) — un client choisit dessus, jamais
            // sur une liste de noms (le terminal, docs/07-novembre-2026-tty).
            let mut outil = json!({"name":name,"description":description,"inputSchema":self.tool_schemas[name],"policy":attachment.policy});
            if let Some(role) = &attachment.role {
                outil["role"] = json!(role);
            }
            outil
        }).collect();
        if self.manifest.search_graphs {
            tools.extend(search_tool_definitions());
        }
        if self.manifest.graph_tool {
            tools.push(graph_tool_definition());
        }
        if self.manifest.graph_runs.is_some() {
            tools.push(validate_graph_definition());
            tools.push(run_graph_definition());
            tools.push(read_result_definition());
            // The bounded views of a document (1 December 2026): a document is navigable, never read whole.
            #[cfg(all(feature = "documents", feature = "code"))]
            tools.extend(crate::document_views::definitions());
        }
        #[cfg(feature = "code")]
        let file_access = match self.file_access_policy().allowed_roots() {
            None => json!({"everything": true, "note": "ce backend lit tous les fichiers (file_access: \"*\")"}),
            Some(roots) => json!({"roots": roots}),
        };
        #[cfg(not(feature = "code"))]
        let file_access = Value::Null;
        // Where each entity comes from (brick 7a): the manifest, or its own file, which an agent may evolve.
        let entity_sources: BTreeMap<&String, String> = self
            .manifest
            .entities
            .keys()
            .map(|n| (n, self.manifest.entity_files.get(n).cloned().unwrap_or_else(|| "manifest".into())))
            .collect();
        let relation_sources: BTreeMap<&String, String> = self
            .manifest
            .relations
            .keys()
            .map(|n| (n, self.manifest.relation_files.get(n).cloned().unwrap_or_else(|| "manifest".into())))
            .collect();
        json!({"file_access": file_access,"name":self.manifest.name,"version":self.manifest.version,"database":self.path(&self.manifest.database),"fts":"lucivy","embeddings":self.embed,"payloads":self.mappings,"tools":tools,"entity_sources":entity_sources,"relation_sources":relation_sources,"capabilities":["journal","journal_read","index_state","verify_files"]})
    }
    /// **The file boundary of this backend's graphs** (1 December 2026): the roots of `file_access`, relative to the
    /// manifest's folder, or every file for `"*"`; absent, `files/` (created on demand) and the working tree of a code
    /// backend. A relative path is read under the first root; a refusal names the roots and the key to declare. Nothing
    /// is created here: `files/` is created by the node that writes in it.
    #[cfg(feature = "code")]
    pub(crate) fn file_access_policy(&self) -> crate::code_tools::RootPolicy {
        use crate::code_tools::RootPolicy;
        let at = |p: &Path| if p.is_absolute() { p.to_path_buf() } else { self.directory.join(p) };
        let manifest = self.manifest_path.display();
        let roots: Vec<PathBuf> = match &self.manifest.file_access {
            Some(FileAccess::Everything(_)) => return RootPolicy::anywhere(),
            Some(FileAccess::Roots(r)) => r.iter().map(|p| at(p)).collect(),
            None => {
                // Not created here: a graph that only reads must leave the folder as it was; a node that writes
                // creates it (`RootPolicy::create_root_if_missing`).
                let mut roots = vec![self.directory.join("files")];
                if let Some(w) = &self.manifest.workspace {
                    roots.push(at(&w.root));
                }
                roots
            }
        };
        let hint = match (&self.manifest.file_access, roots.is_empty()) {
            (_, true) => format!(" — file_access de {manifest} est vide : aucun fichier n'est lisible ; déclarez des racines dans la clé `file_access`"),
            (None, false) => format!(" — sans la clé `file_access`, ce backend lit sous son dossier files/ (et l'arbre de travail d'un backend de code) ; déclarez d'autres racines dans la clé `file_access` de {manifest}"),
            (Some(_), false) => format!(" — déclarez d'autres racines dans la clé `file_access` de {manifest}"),
        };
        let base = roots.first().cloned();
        let mut policy = RootPolicy::under(roots).with_hint(hint);
        if let Some(b) = base {
            policy = policy.with_base(b);
        }
        policy
    }

    /// La déclaration de l'embarquement dense de ce backend.
    pub fn embed_source(&self) -> &crate::model_source::ModelSource {
        &self.embed
    }
    fn embed_dimensions(&self) -> usize {
        self.embed.dimensions.unwrap_or(0)
    }
    /// L'embarqueur que la déclaration désigne, et d'où il calcule.
    pub fn connect_embedder(&self) -> Result<(Box<dyn Embedder>, crate::model_source::Origin), String> {
        crate::model_source::connect_embedder(&self.embed)
    }
    /// **L'embarqueur de toutes les portes** (lignes JSON, `mcp`, `serve`,
    /// l'hôte du démon) : celui de la déclaration s'il répond ; sinon
    /// `None` **et la raison**, que [`Self::open_with_reason`] met dans le
    /// reçu avec l'embarqueur absent (plein texte seul, vecteurs en dette).
    /// La raison dit quoi faire, et ce n'est pas la même chose selon le
    /// cas : rien de déclaré (le donner), un service déclaré mais pas joint
    /// (le démarrer), un modèle local indisponible. Un backend en mots seuls
    /// n'en demande pas : `(None, None)`. Une identité de modèle différente
    /// reste un refus, dans `open`. Une seule méthode : le 11 octobre 2026,
    /// trois portes sur quatre refusaient encore un backend vectoriel sans
    /// service (le témoin « MCP de zéro » de l'archive alpha.3).
    pub fn embedder_or_absent(&self) -> (Option<Box<dyn Embedder>>, Option<String>) {
        if !self.needs_embeddings() {
            return (None, None);
        }
        match self.connect_embedder() {
            Ok((embedder, _)) => (Some(embedder), None),
            Err(erreur) => (None, Some(self.raison_sans_service(&erreur))),
        }
    }
    /// **Un service déclaré, mais pas joint** : le seul manque qui peut se
    /// résoudre seul (le service démarre après le backend). Un modèle local
    /// indisponible ou rien de déclaré ne se retentent pas.
    pub(crate) fn service_a_retenter(&self) -> bool {
        use crate::model_source::{Capability, Provider};
        self.needs_embeddings()
            && self.embed.provider != Provider::Local
            && !self.embed.addresses(Capability::Embed, &|k| std::env::var(k).ok()).is_empty()
    }
    /// La raison du manque, et quoi faire, d'après la déclaration.
    pub(crate) fn raison_sans_service(&self, erreur: &str) -> String {
        use crate::model_source::{Capability, Provider};
        let adresses = self.embed.addresses(Capability::Embed, &|k| std::env::var(k).ok());
        match self.embed.provider {
            Provider::Local => format!("modèle local {} indisponible : {erreur}", self.embed.model),
            _ if adresses.is_empty() => format!(
                "aucun service déclaré — donnez models.embed.address (ou embeddings.address), ou \
                 RAG3WEAVER_SERVICE_EMBED (alias RAG3WEAVER_EMBED_SERVICE)"
            ),
            // A service posed by hand that names its log : its stop cause, said
            // (18 November 2026, entry 7).
            _ => match self.embed.stop_cause() {
                Some(cause) => format!(
                    "service d'embarquement arrêté : {cause} ({}) — il est repris dès qu'il répond, \
                     et l'index suivant rattrape la dette : {erreur}",
                    adresses.join(", ")
                ),
                None => format!(
                    "service déclaré mais pas joint ({}) — démarrez-le ; il est repris dès qu'il \
                     répond, et l'index suivant rattrape la dette : {erreur}",
                    adresses.join(", ")
                ),
            },
        }
    }
    /// Ce que le backend dit quand il déclare du vecteur et démarre sans
    /// service d'embarquement — la même phrase sur stderr et dans le reçu.
    /// La phrase de fond est celle du catalogue
    /// (`AVERTISSEMENT_EMBARQUEUR_ABSENT`) ; s'y ajoute la raison, ou à
    /// défaut quoi faire.
    pub const AVERTISSEMENT_SANS_SERVICE: &str = "pas de service d'embarquement : index en \
        plein texte seul, vecteurs en dette (ce backend déclare des signaux vecteur ou sparse, \
        ou un workspace indexé)";
    const QUOI_FAIRE_SANS_SERVICE: &str = "pour les calculer, donnez models.embed.address (ou \
        embeddings.address), ou RAG3WEAVER_SERVICE_EMBED (alias RAG3WEAVER_EMBED_SERVICE)";

    /// Validate the whole declarative opening plan before touching storage.
    /// Recheck even a prepared manifest: callers can edit its public configs.
    fn opening_schema(&self) -> Result<(backend_schema::ProvidedSchema, backend_schema::SchemaFacts, Vec<backend_schema::SchemaStep>), String> {
        let provided = backend_schema::provided_schema(self.manifest.workspace.as_ref());
        let facts = backend_schema::SchemaFacts::compose(&self.entities, &self.manifest.relations, &provided)?;
        let order = facts.registration_order()?;
        Ok((provided, facts, order))
    }

    /// Inspect existing native storage before creating a writer or an embedder.
    /// An absent path has no metadata and is not created by this method.
    #[cfg(feature = "rag3db-native")]
    pub fn inspect_storage(&self) -> Result<Option<crate::storage_inspection::StorageInspection>, String> {
        self.opening_schema()?;
        let path = self.path(&self.manifest.database);
        match std::fs::metadata(&path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error.to_string()),
            Ok(_) => {
                let conn = crate::Rag3dbConnection::read_only(&path).map_err(|e| e.to_string())?;
                crate::storage_inspection::inspect_snapshot_on(&conn).map(Some)
            }
        }
    }

    #[cfg(feature = "rag3db-native")]
    pub fn admit_storage(&self) -> Result<(), String> {
        match self.inspect_storage()? {
            Some(inspection) => inspection.admit(self.manifest.storage.as_ref()),
            None if self.manifest.storage.is_some() => Err("versioned storage creation is not available".into()),
            None => Ok(()),
        }
    }

    /// Build an inspectable proposal from actual persisted metadata and provider
    /// facts. No established data generation or executable target is invented.
    #[cfg(feature = "rag3db-native")]
    pub fn migration_plan(
        &self,
        runner: &crate::dataflow::migrations::MigrationRunner,
        variables: BTreeMap<String, String>,
    ) -> Result<crate::storage_inspection::PreliminaryMigrationPlan, String> {
        let source = self.inspect_storage()?;
        if let Some(inspection) = &source { inspection.validate_internal_schema()?; }
        let provided = backend_schema::provided_schema(self.manifest.workspace.as_ref());
        let mut facts = backend_schema::SchemaFacts::compose(&self.entities, &self.manifest.relations, &provided)?;
        if let Some(workspace) = &self.manifest.workspace {
            for (name, signals) in &workspace.index_signals {
                let config = facts.entities.get_mut(name)
                    .ok_or_else(|| format!("workspace.index_signals: unknown entity {name}"))?;
                config.signals = serde_json::from_value(serde_json::json!(signals))
                    .map_err(|e| format!("workspace.index_signals.{name}: {e}"))?;
                config.validate().map_err(|e| format!("{name}: {e}"))?;
            }
        }
        let steps = match source.as_ref() {
            Some(inspection) => runner.resolve_inspected_steps(&variables, &inspection.history),
            None => runner.resolve_steps(&variables),
        }.map_err(|e| e.to_string())?;
        let generation = source.as_ref().and_then(|inspection| inspection.descriptor.as_ref())
            .map(|descriptor| descriptor.generation.clone())
            .unwrap_or(crate::dataflow::migrations::plan::StorageGeneration::Unversioned);
        let refusal = match generation {
            crate::dataflow::migrations::plan::StorageGeneration::Unversioned => "source generation not established",
            _ => "transfer and atomic publication are not available",
        }.to_owned();
        Ok(crate::storage_inspection::PreliminaryMigrationPlan {
            source, target: self.manifest.storage.clone(),
            target_entities: facts.entities.into_iter().collect(),
            target_relations: facts.relations.into_iter().collect(), variables, steps, generation, refusal,
        })
    }

    /// Common native opening boundary: metadata-only refusal first, then the
    /// engine's exclusive writer, then revalidation while that writer is held.
    /// The caller may construct models only after this returns successfully.
    #[cfg(feature = "rag3db-native")]
    pub fn connect_admitted_storage(&self) -> Result<crate::Rag3dbConnection, String> {
        self.admit_storage()?;
        let path = self.path(&self.manifest.database);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let conn = crate::Rag3dbConnection::with_manifest_buffer_pool(&path, self.manifest.buffer_pool)
            .map_err(|e| e.to_string())?;
        // A writer may have changed the storage after the read-only inspection.
        // No catalog or model is constructed before this second qualification.
        crate::storage_inspection::inspect_snapshot_on(&conn)?.admit(self.manifest.storage.as_ref())?;
        Ok(conn)
    }

    /// Product opening with admission before constructing any model.
    #[cfg(feature = "rag3db-native")]
    pub fn open_on_disk(self) -> Result<Backend, String> {
        self.open_on_disk_with_embedder(Self::embedder_or_absent)
    }

    #[cfg(feature = "rag3db-native")]
    pub(crate) fn open_on_disk_with_embedder<F>(self, embedder_factory: F) -> Result<Backend, String>
    where F: FnOnce(&Self) -> (Option<Box<dyn Embedder>>, Option<String>) {
        let conn = self.connect_admitted_storage()?;
        crate::opening_clock::mark("base (moteur, reprise du journal)");
        let (embedder, reason) = embedder_factory(&self);
        crate::opening_clock::mark("embarqueur");
        self.open_with_reason(Box::new(conn), embedder, reason)
    }

    pub fn open(
        self,
        conn: Box<dyn DbConnection>,
        embedder: Option<Box<dyn Embedder>>,
    ) -> Result<Backend, String> {
        self.open_with_reason(conn, embedder, None)
    }

    /// [`Self::open`], avec la raison du manque d'embarqueur quand la porte
    /// la connaît ([`Self::embedder_or_absent`]) : elle va dans le reçu.
    pub fn open_with_reason(
        self,
        conn: Box<dyn DbConnection>,
        embedder: Option<Box<dyn Embedder>>,
        raison: Option<String>,
    ) -> Result<Backend, String> {
        let (provided_schema, schema, schema_order) = self.opening_schema()?;
        crate::opening_clock::mark("schéma");
        // A supplied connection is already open, but it must not bypass the
        // journal/format gate before Catalog initialization or model setup.
        crate::storage_inspection::inspect_snapshot_on(conn.as_ref())?
            .admit(self.manifest.storage.as_ref())?;
        // Raw connection API cannot establish pre-open admission retroactively.
        // It must nevertheless never activate an unvalidated versioned target.
        if self.manifest.storage.is_some() {
            return Err("versioned storage publication validation is not available".into());
        }
        // Un backend en mots seuls démarre sans service d'embarquement. Un
        // backend qui déclare du vecteur démarre aussi (décision du
        // 10 octobre 2026, pour le paquet npm) : il le dit en le nommant —
        // sur stderr, et dans son reçu (`describe`, `index_state`), parce
        // que stderr n'est lu par personne quand il tourne en service. Le
        // plein texte indexe, les vecteurs restent en dette, rattrapée quand
        // un service apparaît : l'embarqueur absent ne pose aucun vecteur.
        // Toutes les portes passent par `embedder_or_absent` (11 octobre
        // 2026 : l'hôte du démon, `mcp` autonome et `serve` refusaient encore).
        let sans_service = embedder.is_none();
        let avertissement_sans_service = if sans_service && self.needs_embeddings() {
            let texte = format!(
                "{} — {}",
                Self::AVERTISSEMENT_SANS_SERVICE,
                raison.as_deref().unwrap_or(Self::QUOI_FAIRE_SANS_SERVICE)
            );
            eprintln!("[backend] {texte}");
            Some(texte)
        } else {
            None
        };
        let embarqueur_a_retenter = (sans_service && self.service_a_retenter()).then(|| {
            Mutex::new(RetenteEmbarqueur {
                dernier_essai: std::time::Instant::now(),
                intervalle: INTERVALLE_DE_RETENTE_EMBARQUEUR,
                revenu: false,
                raison: raison.clone().unwrap_or_else(|| Self::QUOI_FAIRE_SANS_SERVICE.to_string()),
            })
        });
        let embedder = match embedder {
            Some(e) => {
                if e.is_mock()
                    || e.name() != self.embed.model
                    || e.dim() != self.embed_dimensions()
                {
                    return Err("embedding model identity differs from manifest".into());
                }
                e
            }
            // Sans service : l'embarqueur **absent** (arbre principal,
            // 10 octobre 2026), jamais un factice — il porte le nom et la
            // dimension du modèle attendu, n'écrit aucun vecteur, laisse la
            // dette se poser contre le vrai modèle, et la recherche dense se
            // replie en le disant.
            None => Box::new(crate::AbsentEmbedder::new(
                self.embed.model.clone(),
                self.embed_dimensions(),
            )),
        };
        let mut cat = Catalog::new(
            conn,
            embedder,
            CatalogConfig {
                name: Some(self.manifest.name.clone()),
                embedding_dim: self.embed_dimensions(),
                query_max_chars: self.embed.query_max_chars,
                checkpoint_dir: Some(
                    self.path(&self.manifest.database)
                        .with_extension("checkpoints"),
                ),
                ..Default::default()
            },
        );
        cat.set_moteur_texte(MoteurTexte::Lucivy);
        cat.set_fts_positions(self.manifest.fts_positions());
        cat.set_fts_lookup_cache(self.manifest.fts_lookup_cache());
        // **Le creux, enfin branché.** Le backend comptait le signal `sparse`
        // pour exiger un service, puis ne donnait jamais d'embarqueur creux
        // au catalogue (trouvé le 3 octobre 2026) : le signal restait muet.
        // Déclaré sans `models.sparse`, c'est maintenant un refus qui dit
        // quoi écrire ; et le dual n'est pris que si c'est le même modèle des
        // deux côtés — sinon dense et creux viendraient de deux espaces.
        // Le relecteur et l'OCR : les nœuds existaient (`RerankNode`,
        // `OcrNode`), le backend ne leur donnait aucun service. Déclarés, ils
        // sont joints ici ; non déclarés, rien ne change.
        if let Some(source) = self.manifest.models.get(&crate::model_source::Capability::Rerank) {
            cat.set_reranker(crate::model_source::connect_reranker(source)?.0);
        }
        if let Some(source) = self.manifest.models.get(&crate::model_source::Capability::Ocr) {
            cat.set_ocr(crate::model_source::connect_ocr(source)?.0);
        }
        // Le modèle de langage déclaré (`models.llm`) : joint à l'ouverture,
        // il devient le service `llm` des graphes du backend (`Decide
        // via='llm'`, `LlmNode`). Avant, seuls le chat et le juge le lisaient,
        // chacun pour soi : un graphe d'outil qui en avait besoin disait « ni
        // decider ni llm servi » alors que le manifeste le déclarait (M4).
        #[cfg(feature = "openai-llm")]
        if let Some(source) = self.manifest.models.get(&crate::model_source::Capability::Llm) {
            cat.set_llm(crate::model_source::connect_llm(source)?.0);
        }
        // **Sans le fournisseur compilé, le backend s'ouvre quand même** (décision de c7, 15 novembre 2026) :
        // comme un backend sans service d'embarquement s'ouvre en plein texte seul. L'avertissement le dit,
        // et c'est le tour de chat qui refuse ; un refus à l'ouverture ne vaut que pour un manifeste mal écrit.
        #[cfg(not(feature = "openai-llm"))]
        let avertissement_du_modele = self
            .manifest
            .models
            .get(&crate::model_source::Capability::Llm)
            .map(|source| crate::model_source::modele_de_langage_sans_sa_feature(crate::model_source::Modeles::nom(source)));
        #[cfg(feature = "openai-llm")]
        let avertissement_du_modele: Option<String> = None;
        let veut_le_creux = self.entities.values().any(|config| config.signals.sparse())
            || self
                .manifest
                .workspace
                .as_ref()
                .is_some_and(|w| w.index_signals.values().flatten().any(|s| s == "sparse"));
        // Le sens inverse : un modèle creux que rien ne lit est une
        // déclaration morte — la famille « écrire ce que rien ne lira ». Un
        // outil qui contient un lecteur du creux (le surlignage à l'affichage)
        // le lit aussi (7 novembre 2026).
        if self.manifest.models.contains_key(&crate::model_source::Capability::Sparse)
            && !veut_le_creux
            && self.lecteurs_du_creux.is_empty()
        {
            return Err(
                "models.sparse est déclaré mais rien ne le lit — montez un signal sparse \
                 sur une entité (signals) ou sur le schéma nommé (workspace.index_signals), \
                 ou un outil qui le lit (HighlightNode)"
                    .into(),
            );
        }
        let mut avertissement_du_creux: Option<String> = None;
        match (self.manifest.models.get(&crate::model_source::Capability::Sparse), veut_le_creux) {
            (None, true) if !sans_service => {
                return Err("ce backend déclare un signal sparse : `models.sparse` est requis \
                            (par exemple {\"provider\": \"service\", \"model\": \"bge-m3\"})"
                    .into());
            }
            (Some(source), _) => match crate::model_source::connect_sparse(source) {
                Ok((clients, _)) => {
                    cat.set_sparse_embedder(clients.sparse);
                    cat.set_highlight_sparse_timeout(std::time::Duration::from_millis(self.manifest.highlights.sparse_timeout_ms));
                    // Le dual, quand le creux et le dense sont un même modèle : une
                    // requête dense passe alors par une seule passe avant dont la
                    // tête creuse ne coûte presque rien ; l'ingestion ne s'en sert
                    // que sous le signal creux de l'entité (`EmbedNode`).
                    if let Some(dual) = clients.dual.filter(|_| source.model == self.embed.model) {
                        cat.set_dual_embedder(dual);
                    }
                }
                // Le signal creux de la recherche l'exige : l'ouverture échoue.
                Err(e) if veut_le_creux => return Err(e),
                // Seuls des outils le lisent : ils se replient (le surlignage
                // sur les mots de la requête), et l'ouverture le dit.
                Err(e) => {
                    let texte = format!(
                        "le creux déclaré (models.sparse) n'est pas joint : {} se replie ({e})",
                        self.lecteurs_du_creux.join(", ")
                    );
                    eprintln!("[backend] {texte}");
                    avertissement_du_creux = Some(texte);
                }
            },
            (None, _) => {}
        }
        // Le chemin cité pour Cypher (barres obliques inverses et apostrophes
        // échappées) : un `D:\a\…` nu cassait la requête sous Windows.
        let ext = self.vector_extension_path()?;
        // **Une extension notée qui ne s'est pas chargée se dit dans le reçu** (ticket
        // `2026-10-10-ouverture-sans-une-extension-dont-une-table-depend`, 15 novembre 2026). À l'ouverture,
        // le moteur charge les extensions notées dans `<base>.extensions` ; un échec (un chemin absent,
        // l'extension de la lib d'avant à chaque bascule de lib) ne refuse pas la base, il se lit dans
        // `extension_error` de SHOW_INDEXES, pour chaque index dont l'extension n'est pas chargée. Il se
        // lit donc **avant** notre LOAD EXTENSION, qui le ferait taire : l'index qui en dépendait a pu
        // être détaché, et `ensure_vector_index` le rebâtit plus bas — le reçu en dit la cause.
        let avertissement_d_extension = cat
            .execute_raw("CALL SHOW_INDEXES() RETURN extension_error")
            .ok()
            .and_then(|r| {
                let echecs: BTreeSet<String> = r
                    .rows
                    .iter()
                    .filter_map(|l| l.first().and_then(|v| v.as_str()).map(str::trim).filter(|t| !t.is_empty()).map(String::from))
                    .collect();
                (!echecs.is_empty()).then(|| {
                    format!(
                        "une extension notée à côté de la base n'a pas pu être chargée à l'ouverture — {} ; ce backend \
                         charge la sienne ({}), et un index qui en dépendait est rebâti à l'ouverture",
                        echecs.into_iter().collect::<Vec<_>>().join(" ; "),
                        ext.display()
                    )
                })
            });
        if let Some(texte) = &avertissement_d_extension {
            eprintln!("[backend] {texte}");
        }
        cat.execute_raw(&format!(
            "LOAD EXTENSION {}",
            crate::connection::cypher_path_literal(&ext)
        ))
        .map_err(|e| e.to_string())?;
        cat.initialize().map_err(|e| e.to_string())?;
        crate::opening_clock::mark("catalogue (creux, extensions, initialisation)");
        // Les racines d'abord, puis le schéma nommé du workspace inchangé.
        for step in &schema_order {
            if let backend_schema::SchemaStep::Entity(name) = step {
                if provided_schema.0.contains_key(name) { continue; }
                let config = &self.entities[name];
                if config.derived.is_none() {
                    cat.register_entity(name, config.clone()).map_err(|e| e.to_string())?;
                }
            }
        }
        // Le schéma **nommé** du workspace, par le moteur : la vérité d'un
        // schéma ne se duplique pas en JSON (elle dériverait) — elle se
        // nomme, et le moteur l'enregistre.
        #[cfg(feature = "code")]
        if let Some("code") = self
            .manifest
            .workspace
            .as_ref()
            .and_then(|w| w.index.as_deref())
        {
            let seuil = self.manifest.workspace.as_ref().and_then(|w| w.container_min_chars).unwrap_or(crate::code::CONTAINER_MIN_CHARS);
            let seuil_variable = self.manifest.workspace.as_ref().and_then(|w| w.variable_min_chars).unwrap_or(crate::code::VARIABLE_MIN_CHARS);
            // **The chunks fit the base's smallest embedder** (ticket of embarquement, 20 November 2026): the one this
            // backend declares, and those the base already holds vectors for. Its tokenizer is a capability **of the
            // chunking only** (c7, 21 November 2026: a build without `token-count` refused to open the base, even to
            // read and converse): the base opens and serves; a chunking without its counter refuses where chunks are
            // written (`Catalog` ingestion, `ChunkRecordNode`), naming the feature — never chunks cut by the bytes
            // alone, never a row written without its chunks.
            let mut embarqueurs: Vec<String> = cat.registered_embedding_models().unwrap_or_default().into_iter().map(|e| e.name).collect();
            embarqueurs.push(self.embed.model.clone());
            let decoupage = crate::code::scope_chunking_for(seuil, seuil_variable, embarqueurs.iter().map(String::as_str));
            crate::code::register_code_schema(&mut cat, decoupage).map_err(|e| e.to_string())?;
            // Les fonctions de verrou déclarées pour ce dépôt.
            if let Some(w) = &self.manifest.workspace {
                cat.declare_lock_calls(w.locks_via.clone());
                let requetes = w.queries_via.as_ref().map(crate::queries_via::CompiledQueriesVia::compile).transpose()?;
                cat.declare_queries(requetes);
            }
            // Les signaux déclarés par le manifeste montent sur les entités
            // du schéma — la déclaration du moteur reste neutre, chaque
            // produit choisit. Une entité inconnue refuse en listant.
            if let Some(w) = &self.manifest.workspace {
                for (entite, signaux) in &w.index_signals {
                    // Sur une base à versions de scope, les signaux de `Scope`
                    // vivent sur son contenu : c'est lui qui porte les index.
                    let entite = match cat.entity_configs().get(entite.as_str()).and_then(|c| c.search_index.clone()) {
                        Some(index) => index,
                        None => entite.clone(),
                    };
                    let entite = &entite;
                    let Some(config) = cat.entity_configs().get(entite.as_str()).cloned() else {
                        let connues: Vec<String> =
                            cat.entity_configs().keys().map(|k| k.to_string()).collect();
                        return Err(format!(
                            "workspace.index_signals : « {entite} » n'est pas une entité du \
                             schéma « {} » — les entités : {}",
                            w.index.as_deref().unwrap_or("?"),
                            connues.join(", ")
                        ));
                    };
                    let mut config = config;
                    config.signals = serde_json::from_value(serde_json::json!(signaux))
                        .map_err(|e| format!("workspace.index_signals.{entite}: {e}"))?;
                    cat.register_entity(entite, config).map_err(|e| e.to_string())?;
                }
            }
        }
        // Chaque dérivée attend sa racine et ses relations gather ; une
        // relation attend ses deux extrémités, y compris dérivées.
        for step in schema_order {
            match step {
                backend_schema::SchemaStep::Entity(name) if !provided_schema.0.contains_key(&name) && self.entities[&name].derived.is_some() =>
                    cat.register_entity(&name, self.entities[&name].clone()).map_err(|e|e.to_string())?,
                backend_schema::SchemaStep::Entity(_) => {},
                backend_schema::SchemaStep::Relation(name) => {
                    if !self.manifest.relations.contains_key(&name) { continue; }
                    let r = &schema.relations[&name];
                    cat.register_keyed_relation(&name, &r.from, &r.to, r.properties.clone().unwrap_or_default(), r.key.clone())
                        .map_err(|e|e.to_string())?;
                }
            }
        }
        drop(schema);
        drop(provided_schema);
        #[cfg(feature = "code")]
        let (file_source, garde) = match &self.manifest.workspace {
            Some(w) => (
                Some(crate::backend_code::build_source(w, &self.directory, &self.manifest.name)?),
                crate::backend_code::build_garde(w),
            ),
            None => (None, None),
        };
        // Un modèle de décision déclaré se joint à l'ouverture : un service
        // injoignable se dit ici, pas au premier outil qui s'en sert.
        let decider = match self.manifest.models.get(&crate::model_source::Capability::Decide) {
            Some(source) => Some(crate::decider::connect_decider(source)?.0),
            None => None,
        };
        let llm = cat.llm();
        crate::opening_clock::mark("tables, index et plein texte");
        let backend = Backend {
            decider,
            #[cfg(feature = "code")]
            worktree_host: Mutex::new(None),
            #[cfg(feature = "code")]
            invocation_host: Mutex::new(None),
            background: Mutex::new(None),
            llm,
            avertissement_sans_service,
            avertissement_du_creux,
            avertissement_du_modele,
            avertissement_d_extension,
            embarqueur_a_retenter,
            prepared: std::sync::RwLock::new(Arc::new(self)),
            version: std::sync::atomic::AtomicU64::new(0),
            // La vue de lecture, publiée une dernière fois le catalogue monté.
            read_view: {
                cat.publish_read_view();
                cat.read_view_cell()
            },
            catalog: Arc::new(Mutex::new(cat)),
            #[cfg(feature = "code")]
            file_source,
            #[cfg(feature = "code")]
            garde,
            reactions: Mutex::new(None),
            cell_reactions: Mutex::new(HashMap::new()),
            miroir_reacteur: Mutex::new(None),
            watches: Mutex::new(Vec::new()),
            #[cfg(feature = "code")]
            layer_sync: Mutex::new(None),
            nodes_seen: Mutex::new(None),
            schedules: Default::default(),
            auto_reloads: std::sync::atomic::AtomicUsize::new(0),
            components_watch: Mutex::new(None),
            propositions: Default::default(),
            reaction_stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            runs_in_flight: crate::dataflow::RunsInFlight::new(),
            ecarts_des_fichiers: Mutex::new(None),
            resultat_arret: None,
        };
        // **Une réaction déclarée est une réaction qui tourne.** Elle se monte
        // ici, pas sur un appel que l'hôte pourrait oublier : une section
        // `"reactions"` lue, validée, puis montée par personne serait
        // exactement la déclaration inerte qu'on écrit en boucle dans ce
        // dépôt. Sans réaction déclarée, aucun réacteur ne démarre.
        if !backend.prepared().surcharges.sans_reactions {
            backend.mount_reactions()?;
        }
        crate::opening_clock::mark("réactions");
        backend.seed()?;
        let regeneres = backend.regenerer_les_fichiers_composes()?;
        backend.comparer_les_fichiers_a_l_ouverture(regeneres);
        crate::opening_clock::mark("fichiers composés et comparaison");
        Ok(backend)
    }
}

/// Un répertoire sous le dossier temporaire du système, effacé à la sortie de
/// sa portée ; `tempfile` n'est qu'une dépendance de développement.
struct RepertoireJetable(PathBuf);

impl RepertoireJetable {
    fn nouveau(nom: &str) -> Result<Self, String> {
        let instant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let chemin = std::env::temp_dir().join(format!("rag3weaver-{nom}-{}-{instant}", std::process::id()));
        std::fs::create_dir_all(&chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
        Ok(Self(chemin))
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for RepertoireJetable {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Copie les `.md` d'un dossier (sous-dossiers compris) sous `vers` : la copie
/// que relit la vérification à blanc.
fn copier_les_md(de: &Path, vers: &Path) -> Result<(), String> {
    std::fs::create_dir_all(vers).map_err(|e| format!("{} : {e}", vers.display()))?;
    if !de.exists() {
        return Ok(());
    }
    for e in std::fs::read_dir(de).map_err(|e| format!("{} : {e}", de.display()))? {
        let e = e.map_err(|e| e.to_string())?;
        let (source, cible) = (e.path(), vers.join(e.file_name()));
        if e.file_type().map_err(|e| e.to_string())?.is_dir() {
            copier_les_md(&source, &cible)?;
        } else if source.extension().is_some_and(|x| x == "md")
            || e.file_name() == crate::fichiers_entite::MANIFESTE_DU_DOSSIER
        {
            std::fs::copy(&source, &cible).map_err(|e| format!("{} : {e}", source.display()))?;
        }
    }
    Ok(())
}

/// **Ce qu'un outil à harnais rend à lire**, pour tous les transports (MCP,
/// chat, API). Sa sortie utile vit dans la livraison (`on_accept`) — le texte
/// d'import d'un deck — et aucun client ne savait la montrer : le modèle
/// recevait le reçu en JSON, avec une chaîne échappée qu'il ne recopiait pas
/// (27 septembre 2026). Accepté : les textes livrés tels quels ; refusé : les
/// erreurs ; les avertissements en clair dessous. Une présentation déjà posée
/// par le graphe de l'outil n'est pas touchée.
impl PreparedBackend {
    /// Le graphe déclaré d'un outil — pour le dessiner (la page vivante).
    pub fn tool_graph(&self, name: &str) -> Option<&GraphTool> {
        self.tools.get(name)
    }

    /// Les outils de recherche du backend (`SEARCH_NODES`), par nom.
    pub fn search_tools(&self) -> &[String] {
        &self.search_tools
    }

    /// Une politique de nœuds, plus les nœuds scriptés déclarés.
    fn with_scripted<S: Into<String>>(&self, base: impl IntoIterator<Item = S>) -> NodeTypePolicy {
        NodeTypePolicy::only(
            base.into_iter()
                .map(Into::into)
                .chain(self.scripted_types.iter().cloned()),
        )
    }
}

/// Ce qui, d'une version des déclarations à l'autre, a été fixé à
/// l'ouverture de la base — nommé par sa clé de manifeste. Les entités sont
/// comparées après fusion de leur schéma JSON (un champ ajouté au schéma est
/// un changement d'entité), sans leur description.
/// **Résoudre les activations citées par leur nom** : chaque
/// `models.<capacité>.activation` qui est une chaîne reçoit le bloc de
/// `activations.<nom>`, avec son `nom`. Un bloc écrit dans la déclaration reste
/// tel quel ; son nom est son `model`. Une activation nommée dit le `modele`
/// que son processus charge.
pub(crate) fn resoudre_les_activations(v: &mut Value) -> Result<(), String> {
    let table = v.get("activations").and_then(Value::as_object).cloned().unwrap_or_default();
    for (nom, bloc) in &table {
        if !bloc.is_object() {
            return Err(format!("activations.{nom} : un bloc d'activation attendu"));
        }
        if bloc.get("modele").and_then(Value::as_str).is_none_or(|m| m.trim().is_empty()) {
            return Err(format!("activations.{nom} : l'activation nommée doit dire le `modele` que son processus charge"));
        }
    }
    let Some(modeles) = v.get_mut("models").and_then(Value::as_object_mut) else { return Ok(()) };
    let connues = || -> String {
        let noms: Vec<&str> = table.keys().map(String::as_str).collect();
        if noms.is_empty() { "aucune".to_string() } else { noms.join(", ") }
    };
    for (capacite, declaration) in modeles.iter_mut() {
        // **Le repli par activation** (décision de c7, 15 novembre 2026) : le nom cité
        // devient son bloc, nommé ; un nom inconnu se refuse, avec les noms déclarés.
        if let Some(cite) = declaration.pointer("/fallback/activation").and_then(Value::as_str).map(str::to_string) {
            let Some(bloc) = table.get(&cite) else {
                return Err(format!(
                    "models.{capacite}.fallback.activation cite « {cite} », absente de `activations` (déclarées : {})",
                    connues()
                ));
            };
            let mut bloc = bloc.clone();
            bloc["nom"] = Value::String(cite);
            declaration["fallback"]["activation"] = bloc;
        }
        let Some(cite) = declaration.get("activation").and_then(Value::as_str).map(str::to_string) else { continue };
        let Some(bloc) = table.get(&cite) else {
            return Err(format!(
                "models.{capacite}.activation cite « {cite} », absente de `activations` (déclarées : {})",
                connues()
            ));
        };
        let mut bloc = bloc.clone();
        bloc["nom"] = Value::String(cite);
        declaration["activation"] = bloc;
    }
    Ok(())
}

pub(crate) fn opening_changes(old: &PreparedBackend, new: &PreparedBackend) -> Vec<String> {
    fn value<T: Serialize>(v: &T) -> Value {
        serde_json::to_value(v).unwrap_or(Value::Null)
    }
    // **The entities and relations declared in their own file are the agent's** (bricks 7c/7e, 1 December 2026): their
    // migration is the declaring node's — the evolution without loss, then the catalog's additive registration — so a
    // reload takes them; those of the manifest stay fixed at the opening.
    let declared: std::collections::BTreeSet<&String> = old
        .manifest
        .entity_files
        .keys()
        .chain(new.manifest.entity_files.keys())
        .chain(old.manifest.relation_files.keys())
        .chain(new.manifest.relation_files.keys())
        .collect();
    let without_declared = |mut v: Value| {
        if let Some(map) = v.as_object_mut() {
            map.retain(|k, _| !declared.contains(k));
        }
        v
    };
    fn entities(p: &PreparedBackend) -> Value {
        let mut all = value(&p.entities);
        if let Some(map) = all.as_object_mut() {
            for entity in map.values_mut() {
                if let Some(entity) = entity.as_object_mut() {
                    entity.remove("description");
                }
            }
        }
        all
    }
    let (a, b) = (&old.manifest, &new.manifest);
    let mut changed = Vec::new();
    for (key, before, after) in [
        ("database", value(&a.database), value(&b.database)),
        ("embeddings", value(&a.embeddings), value(&b.embeddings)),
        ("models", value(&a.models), value(&b.models)),
        ("activations", value(&a.activations), value(&b.activations)),
        ("vector_extension", value(&a.vector_extension), value(&b.vector_extension)),
        ("workspace", value(&a.workspace), value(&b.workspace)),
        ("fts_positions", value(&a.fts_positions), value(&b.fts_positions)),
        ("fts", value(&a.fts), value(&b.fts)),
        ("buffer_pool", value(&a.buffer_pool), value(&b.buffer_pool)),
        ("relations", without_declared(value(&old.relation_defs)), without_declared(value(&new.relation_defs))),
        ("entities", without_declared(entities(old)), without_declared(entities(new))),
    ] {
        if before != after {
            changed.push(format!("« {key} »"));
        }
    }
    changed
}

/// The service that gives graphs the hash of the template in service (20 November 2026).
pub const TEMPLATE_SERVICE: &str = "backend_template";

/// Une version vérifiée, pas encore en service ([`Backend::check_reload`]).
pub struct PendingReload {
    next: PreparedBackend,
    removed_reactions: Vec<String>,
}

impl PendingReload {
    /// Les réactions de la version en service qui n'existent plus dans la
    /// nouvelle : l'hôte oublie leur curseur sur le bus, **en le disant**
    /// (les événements en attente sont perdus), sinon il accumule sans
    /// lecteur.
    pub fn removed_reactions(&self) -> &[String] {
        &self.removed_reactions
    }
}

/// A proposal of the template that checks (5.2): its version, and the version in service with its reload number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Proposal {
    pub template_hash: String,
    pub in_service: String,
    pub version: u64,
}

/// Ce qu'un rechargement accepté a mis en service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Reloaded {
    pub version: u64,
    /// Les réactions retirées par ce rechargement (voir
    /// [`PendingReload::removed_reactions`]).
    pub removed_reactions: Vec<String>,
}

/// Ce qu'un rechargement a fait des réactions en service
/// ([`Backend::reload_reactions`]).
///
/// Tout est RENDU, rien n'est seulement journalisé : l'arrêt d'un réacteur
/// emporte ses erreurs avec lui, et un curseur oublié perd ses événements en
/// attente. Les taire ici en ferait deux pertes silencieuses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReactionsReloaded {
    pub reloaded: Reloaded,
    /// Les erreurs des réactions arrêtées — personne d'autre ne les relira,
    /// leur réacteur est parti.
    pub errors_before: Vec<String>,
    /// Les curseurs oubliés, en clair (`<sujet>@<réaction>`) : **leurs
    /// événements en attente sont perdus**, c'est le prix de retirer une
    /// réaction d'un manifeste. Sans cet oubli, le bus garderait un curseur
    /// que plus rien ne vide.
    pub dropped_cursors: Vec<String>,
    /// Les réactions remontées.
    pub mounted: Vec<String>,
}

fn harness_presentation(response: &mut Value) {
    let Some(validation) = response.get("validation").cloned() else { return };
    if response.get("presentation").is_some_and(|p| p.is_string()) {
        return;
    }
    let issues = |key: &str, label: &str| -> Vec<String> {
        validation[key].as_array().into_iter().flatten()
            .map(|i| format!("- {label} {} : {}", i["code"].as_str().unwrap_or("?"), i["message"].as_str().unwrap_or("")))
            .collect()
    };
    let mut parts: Vec<String> = Vec::new();
    if validation["accepted"] == false {
        parts.push("Refusé par la validation : corriger chaque erreur et soumettre à nouveau.".into());
        parts.extend(issues("errors", "erreur"));
    } else if response["delivery"]["ok"] == false {
        parts.push(format!("Accepté, mais la livraison a échoué : {}", response["delivery"]["error"]));
    } else {
        let delivered: Vec<&str> = response["delivery"]["results"].as_array().into_iter().flatten()
            .filter_map(Value::as_str).collect();
        if delivered.is_empty() {
            return;
        }
        parts.push(delivered.join("\n\n"));
    }
    parts.extend(issues("warnings", "avertissement"));
    response["presentation"] = Value::String(parts.join("\n"));
}

// An explicit capability list: no SQL, script, write node or nested graph factory.
const SEARCH_NODES: &[&str] = &[
    "KBQuerySourceNode",
    "SelectRecordsNode",
    "SearchSourceNode",
    "BM25SearchNode",
    "VectorSearchNode",
    "SparseSearchNode",
    // The rows named by the whole query, read by the name: a read under the query's filter, nothing written.
    "ExactNameNode",
    "RelatedResultsNode",
    "IntersectResultsNode",
    "LabelResultsNode",
    "FuseResultsNode",
    "RerankNode",
    "HighlightNode",
    "PaginateNode",
    "ResolveParentNode",
    "RenderResultsNode",
    "FetchRelatedNode",
    "ComposeNode",
    "GroupFrameNode",
];
const SEARCH_TOOLS: &[&str] = &["describe_backend", "validate_search", "run_search"];

/// L'outil fourni par l'hôte quand le manifeste dit `graph_tool`.
const GRAPH_TOOL: &str = "graph";

/// The tool given when the manifest declares `graph_runs`.
const VALIDATE_GRAPH: &str = "validate_graph";
/// The tool that plays a free graph, dry (brick 10b).
const RUN_GRAPH: &str = "run_graph";
/// The tool that reads a large result a bounded slice at a time ([`crate::bounded_results`]).
const READ_RESULT: &str = "read_result";

fn read_result_definition() -> Value {
    json!({"name":READ_RESULT,
        "description":"Read a large result a bounded slice at a time: a value of run_graph or validate_graph beyond the declared size comes back as {bounded, kind, summary, head, handle}; give its handle, an offset and a limit (elements of a list, sheets of a document, fields of an object, characters of a text). Says how many remain.",
        "inputSchema":{"type":"object","additionalProperties":false,"required":["handle"],"properties":{
            "handle":{"type":"string","description":"The handle of a bounded value."},
            "offset":{"type":"integer","minimum":0,"description":"Where to start (default 0)."},
            "limit":{"type":"integer","minimum":1,"description":"How many at most (read_default_items of dataflow/agent_results.json, 20 as shipped; capped by the table)."}
        }}})
}

fn run_graph_definition() -> Value {
    json!({"name":RUN_GRAPH,
        "description":"Play your own Mermaid graph, validated first like validate_graph. With dry_run: false it is played for real, under this backend's allowed node types, its model calls counted. With dry_run: true, every node that only reads or computes is played, and each node with an effect outside (a write, a command, a network call, a question) stands in: it says what it would have done — for an ingestion its entity, how many records, the first ones and the refusals it would have met — and nothing is written. Validated first, like validate_graph.",
        "inputSchema":{"type":"object","additionalProperties":false,"required":["dry_run"],"properties":{
            "mermaid":{"type":"string","minLength":1,"maxLength":65536,"description":"GraphTool Mermaid, with its %% tool, %% param and %% result headers. Or give `graph`."},
            "graph":{"type":"string","minLength":1,"description":"A graph this backend declares (a tool, a reaction), played once by its name: its trigger is neither wired nor activated."},
            "arguments":{"type":"object","description":"Values for the graph's parameters."},
            "dry_run":{"type":"boolean","description":"true: play it dry, nothing written; false: play it for real, under the node types this backend allows."},
            "models":{"type":"boolean","description":"Dry run only: false stands in for the nodes that call a model too, for a free trial (default true)."}
        }}})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RunGraphRequest {
    /// The agent's own graph, as text; or `graph`, a declared graph's name.
    #[serde(default)]
    mermaid: Option<String>,
    /// **A declared graph played once by its name** (30 November 2026): a tool's or a reaction's, its trigger untouched.
    #[serde(default)]
    graph: Option<String>,
    #[serde(default = "empty_object")]
    arguments: Value,
    dry_run: bool,
    #[serde(default = "yes")]
    models: bool,
}
fn yes() -> bool {
    true
}

fn validate_graph_definition() -> Value {
    json!({"name":VALIDATE_GRAPH,
        "description":"Validate your own Mermaid graph without playing it: read, bound, given its arguments, built under this backend's allowed node types (ports, types, entities, relations). Answers valid with its result port, or refused by a stable error kind, the detail and the line of the node at fault.",
        "inputSchema":{"type":"object","additionalProperties":false,"required":["mermaid"],"properties":{
            "mermaid":{"type":"string","minLength":1,"maxLength":65536,"description":"GraphTool Mermaid, with its %% tool, %% param and %% result headers."},
            "arguments":{"type":"object","description":"Values for the graph's parameters."}
        }}})
}

fn graph_tool_definition() -> Value {
    json!({"name":GRAPH_TOOL,
        "description":"The graph of one of this backend's tools, reactions or UI components, as JSON: nodes (name, node_type, config as written, declaring line, node schema with ports) and edges (from_node, from_port, to_node, to_port). Give exactly one of tool, reaction, component.",
        "inputSchema":{"type":"object","additionalProperties":false,"properties":{
            "tool":{"type":"string","description":"A tool of this backend."},
            "reaction":{"type":"string","description":"A reaction of this backend."},
            "component":{"type":"string","description":"A UI component of this backend (its click graph)."}
        }}})
}

/// Ce dont on demande le graphe (et ce qu'exécute un run) : la forme vit
/// avec les événements.
pub use crate::events::GraphTarget;

/// Le schéma d'un type de nœud, ses ports et ses paramètres, en JSON.
fn node_schema_json(s: &crate::dataflow::NodeSchema) -> Value {
    let port = |p: &crate::dataflow::PortDef| json!({"name":p.name,"type":format!("{:?}",p.port_type),"required":p.required});
    json!({"type":s.node_type,"description":s.description,
        "inputs":s.inputs.iter().map(port).collect::<Vec<_>>(),
        "outputs":s.outputs.iter().map(port).collect::<Vec<_>>(),
        "parameters":s.config_params.iter().map(|p| json!({"name":p.name,"type":format!("{:?}",p.param_type),"required":p.required,"default":p.default,"description":p.description,"schema":p.json_schema,"choices":p.choices.as_ref().map(|c| c.spec())})).collect::<Vec<_>>()})
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchGraphRequest {
    mermaid: String,
    #[serde(default = "empty_object")]
    arguments: Value,
    #[serde(default)]
    metadata: Vec<OutputPort>,
}
fn empty_object() -> Value {
    json!({})
}
fn search_tool_definitions() -> Vec<Value> {
    let input = json!({"type":"object","additionalProperties":false,"required":["mermaid"],"properties":{
        "mermaid":{"type":"string","minLength":1,"maxLength":65536,"description":"GraphTool Mermaid, including %% tool, %% param and %% result headers. Discover nodes and examples first."},
        "arguments":{"type":"object","description":"Values for graph parameters; no text interpolation required."},
        "metadata":{"type":"array","maxItems":16,"items":{"type":"object","additionalProperties":false,"required":["node","port"],"properties":{"node":{"type":"string"},"port":{"type":"string"}}}}
    }});
    vec![
        json!({"name":"describe_backend","description":"Discover entity payloads, identities, relations, read-only nodes, filter grammar and attached Mermaid examples.","inputSchema":{"type":"object","properties":{},"additionalProperties":false}}),
        json!({"name":"validate_search","description":"Validate a read-only Mermaid search without executing queries. Same validation as run_search; does not estimate cost or prove data availability.","inputSchema":input}),
        json!({"name":"run_search","description":"Execute a composed read-only Mermaid search on the persistent backend. Returns structured result and requested terminal metadata; does not truncate intermediate branches.","inputSchema":input}),
    ]
}
impl PreparedBackend {
    /// **Le graphe d'un outil, d'une réaction ou d'un composant**, en JSON :
    /// la forme de `GraphDefinition` (`nodes` : `name`, `node_type`, `config`
    /// telle qu'écrite ; `edges` : `from_node`, `from_port`, `to_node`,
    /// `to_port`), plus la ligne de déclaration de chaque nœud dans son `.mmd`
    /// et, pour un nœud de flux, le schéma de son type (ses ports). Le nom d'un
    /// nœud est celui que portent les `NodeRun` du sujet `dataflow` : c'est ce
    /// qui allume un nœud dans un dessin vivant. Un composant donne son graphe
    /// de clic, relu sur le disque ; sans graphe de clic, un graphe vide.
    pub fn graph_json(&self, target: &GraphTarget) -> Result<Value, String> {
        self.graph_json_avec(target, &crate::lecteur::Disque)
    }

    /// [`Self::graph_json`], par un lecteur : le graphe d'une proposition se
    /// lit sur son recouvrement (le diff de graphe de l'IDE).
    pub fn graph_json_avec(&self, target: &GraphTarget, lecteur: &dyn crate::lecteur::Lecteur) -> Result<Value, String> {
        let dessin = |kind: &str, name: &str, source: &Path, def: &crate::dataflow::checkpoint::GraphDefinition, schemas: bool| {
            let texte = lecteur.lire_texte(&self.path(source)).unwrap_or_default();
            let lignes = crate::dataflow::clic::lignes_des_noeuds(&texte);
            let nodes: Vec<Value> = def
                .nodes
                .iter()
                .map(|n| {
                    let mut v = json!({"name":n.name,"node_type":n.node_type,"config":n.config,"line":lignes.get(&n.name)});
                    if schemas {
                        // Its schema under its configuration: a node whose ports follow its configuration (a script's `inputs`, a
                        // route's `routes`) declares the ports its edges use (the workflow editor, 28 November 2026).
                        // A node whose ports follow its wiring (a listening node's sources) declares those its wiring gives.
                        v["schema"] = crate::dataflow::wiring::wired_schema(def, &n.name, &self.nodes).map(|s| node_schema_json(&s)).unwrap_or(Value::Null);
                    }
                    v
                })
                .collect();
            json!({"kind":kind,"name":name,"source":source,"nodes":nodes,"edges":def.edges})
        };
        match target {
            GraphTarget::Tool(name) => {
                let t = self.tools.get(name).ok_or_else(|| format!("{GRAPH_PAS_D_OUTIL} « {name} » dans ce backend"))?;
                let mut v = dessin("tool", name, &self.manifest.tools[name].graph, t.template(), true);
                v["inputSchema"] = self.tool_schemas[name].clone();
                v["result"] = json!({"node":t.result().0,"port":t.result().1});
                // An instance's template, with its version (29 November 2026).
                if let Some(id) = &self.manifest.tools[name].instance {
                    v["instance"] = json!({ "id": id, "version": template_version(&self.path(&self.manifest.tools[name].graph)) });
                }
                Ok(v)
            }
            GraphTarget::Reaction(name) => {
                let t = self.reactions.get(name).ok_or_else(|| format!("graph : pas de réaction « {name} » dans ce backend"))?;
                let mut v = dessin("reaction", name, &self.manifest.reactions[name].graph, t.template(), true);
                v["result"] = json!({"node":t.result().0,"port":t.result().1});
                Ok(v)
            }
            GraphTarget::Component(name) => {
                let composants = self.components_on_disk_avec(lecteur)?;
                let decl = composants
                    .components
                    .get(name)
                    .ok_or_else(|| format!("graph : pas de composant « {name} » dans ce backend"))?;
                let Some(clic) = &decl.clic else {
                    return Ok(json!({"kind":"component","name":name,"source":Value::Null,"nodes":[],"edges":[]}));
                };
                let source = Path::new("components").join(clic);
                let texte = lecteur.lire_texte(&self.path(&source)).map_err(|e| format!("{} : {e}", source.display()))?;
                let def = crate::dataflow::mermaid::parse_mermaid(&texte).map_err(|e| format!("{} : {e}", source.display()))?;
                // Les genres d'un graphe de clic ne sont pas des nœuds de flux :
                // pas de schéma de registre.
                Ok(dessin("component", name, &source, &def, false))
            }
        }
    }

    /// **The graph a graph node cites** (the workflow editor's second lot, 28 November 2026): `path` names graph nodes
    /// from the tool's or the reaction's graph down (`core/decide`: the node `decide` of the graph `core` cites). Served
    /// as a tool's graph — each node with its schema under its configuration and its line in the cited text, the edges,
    /// the cited graph's `%% param` as `inputSchema`, its result — plus `passed`, what the citing node gives it. The graph
    /// is the one the tool resolved at its loading (`{cite, mermaid, sous}`), never read again from the disk.
    pub fn graph_json_cited(&self, target: &GraphTarget, path: &[&str]) -> Result<Value, String> {
        let template = match target {
            GraphTarget::Tool(name) => self.tools.get(name).ok_or_else(|| format!("{GRAPH_PAS_D_OUTIL} « {name} » dans ce backend"))?.template().clone(),
            GraphTarget::Reaction(name) => self.reactions.get(name).ok_or_else(|| format!("graph : pas de réaction « {name} » dans ce backend"))?.template().clone(),
            GraphTarget::Component(_) => return Err("graph : un composant ne cite pas de graphe".into()),
        };
        let mut nodes = template.nodes;
        let mut found: Option<(String, crate::dataflow::graph_tool::GraphTool, Value)> = None;
        for step in path {
            let n = nodes.iter().find(|n| n.name == *step).ok_or_else(|| format!("graph : pas de nœud « {step} » dans ce graphe"))?;
            if !n.config.get("graph").is_some_and(Value::is_object) {
                return Err(format!("graph : le nœud « {step} » ({}) ne cite pas de graphe", n.node_type));
            }
            let (cite, tool) = crate::dataflow::foreach_node::materialiser(&n.config, &self.nodes, step)?;
            let passed = n.config.clone();
            nodes = tool.template().nodes.clone();
            found = Some((cite, tool, passed));
        }
        let (cite, tool, mut passed) = found.ok_or("graph : `node` nomme au moins un nœud-graphe")?;
        let text = passed["graph"]["mermaid"].as_str().unwrap_or_default().to_string();
        if let Value::Object(o) = &mut passed {
            o.remove("graph");
        }
        let lines = crate::dataflow::clic::lignes_des_noeuds(&text);
        let drawn: Vec<Value> = tool
            .template()
            .nodes
            .iter()
            .map(|n| {
                json!({"name": n.name, "node_type": n.node_type, "config": n.config, "line": lines.get(&n.name),
                       "schema": crate::dataflow::wiring::wired_schema(tool.template(), &n.name, &self.nodes).map(|s| node_schema_json(&s))})
            })
            .collect();
        Ok(json!({
            "kind": "subgraph", "name": cite, "source": cite.trim_start_matches('@'), "path": path,
            "nodes": drawn, "edges": tool.template().edges,
            "inputSchema": tool.tool_def().parameters,
            "result": {"node": tool.result().0, "port": tool.result().1},
            "passed": passed,
        }))
    }

    /// **The editor's draft, applied** (the workflow editor's third lot, 28 November 2026): `edits` applied to the text
    /// of the tool's or the reaction's `.mmd` line by line ([`crate::dataflow::mermaid_edit`]), then the text checked as
    /// a load checks it (`bind`, the edges' types included). Nothing is written: the text before and after, whether it
    /// loads (and why not), and the graph it draws — its nodes with their schemas, its edges.
    pub fn graph_edit(&self, target: &GraphTarget, edits: &[crate::dataflow::mermaid_edit::Edit]) -> Result<Value, String> {
        use crate::lecteur::Lecteur;
        let (kind, name, source) = match target {
            GraphTarget::Tool(n) => ("tool", n, &self.manifest.tools.get(n).ok_or_else(|| format!("{GRAPH_PAS_D_OUTIL} « {n} » dans ce backend"))?.graph),
            GraphTarget::Reaction(n) => ("reaction", n, &self.manifest.reactions.get(n).ok_or_else(|| format!("graph : pas de réaction « {n} » dans ce backend"))?.graph),
            GraphTarget::Component(_) => return Err("graph : un composant ne s'édite pas ici".into()),
        };
        let before = crate::lecteur::Disque.lire_texte(&self.path(source)).map_err(|e| format!("{} : {e}", source.display()))?;
        let after = crate::dataflow::mermaid_edit::apply(&before, edits)?;
        let parsed = crate::dataflow::graph_tool::GraphTool::from_mermaid(&after).map_err(|e| e.to_string());
        let bound = parsed.as_ref().map_err(Clone::clone).and_then(|t| t.bind(&self.nodes).map_err(|e| e.to_string()));
        let error = bound.as_ref().err().cloned();
        let drawn = bound.as_ref().ok().or(parsed.as_ref().ok());
        let lines = crate::dataflow::clic::lignes_des_noeuds(&after);
        let nodes: Vec<Value> = drawn
            .map(|t| {
                t.template()
                    .nodes
                    .iter()
                    .map(|n| {
                        json!({"name": n.name, "node_type": n.node_type, "config": n.config, "line": lines.get(&n.name),
                               "schema": crate::dataflow::wiring::wired_schema(t.template(), &n.name, &self.nodes).map(|s| node_schema_json(&s))})
                    })
                    .collect()
            })
            .unwrap_or_default();
        Ok(json!({
            "kind": kind, "name": name, "source": source,
            "before": before, "after": after,
            "valid": error.is_none(), "error": error,
            "nodes": nodes, "edges": drawn.map(|t| json!(t.template().edges)).unwrap_or(json!([])),
            "inputSchema": bound.as_ref().ok().map(|t| t.tool_def().parameters),
            "result": drawn.map(|t| json!({"node": t.result().0, "port": t.result().1})),
        }))
    }

    fn search_description(&self) -> Value {
        let nodes: Vec<Value> = SEARCH_NODES.iter().filter_map(|name| self.nodes.schema(name)).map(|s| node_schema_json(&s)).collect();
        let examples: Vec<Value> = self.tools.iter().filter(|(_, t)| t.template().nodes.iter().all(|n| SEARCH_NODES.contains(&n.node_type.as_str()))).map(|(name,t)| json!({"name":name,"mermaid":t.to_mermaid(),"bindings":self.manifest.tools[name].bindings,"metadata":self.manifest.tools[name].metadata})).collect();
        // The highlighting's budget in force (1 December 2026): an agent whose sparse highlighting fell back reads why.
        json!({"backend":self.describe(),"entities":self.entities,"relations":self.manifest.relations,"highlights":self.manifest.highlights,"nodes":nodes,"examples":examples,
            "filter_examples":{"all":{"must":[]},"scalar":{"path":{"path":["field"],"value":[{"op":"eq","value":true}]}},"array":{"path":{"path":["tags"],"value":[{"op":"has_any","value":["value"]}]}},"nested":{"nested":{"path":["abilities"],"condition":{"field":{"key":"text_en","value":[{"op":"contains","value":"graveyard"}]}}}}},
            "limits":{"mermaid_bytes":65536,"nodes":64,"edges":256,"metadata_ports":16},
            "notes":["Ad-hoc graphs are read-only; declared named tools may permit writes.","Validation checks graph structure and declared endpoints, not query cost or runtime service health.","No implicit top-k on intermediate selections; use PaginateNode explicitly for final presentation.","FuseResultsNode merges duplicates by entity and UUID by default; use its duplicates option to retain occurrences."]})
    }
    /// **The names a graph's nodes give** — entities, filters, relations — checked against this backend; a refusal
    /// names the node at fault.
    fn check_graph_names(&self, def: &GraphDefinition) -> Result<(), (String, String)> {
        for node in &def.nodes {
            for key in ["entity", "target_name", "source_entity"] {
                if let Some(name) = node
                    .config
                    .get(key)
                    .and_then(Value::as_str)
                    .filter(|n| !n.is_empty())
                {
                    if !self.entities.contains_key(name) {
                        return Err((node.name.clone(), format!("{}.{}: unknown entity {name}", node.name, key)));
                    }
                }
            }
            let entity = node
                .config
                .get("entity")
                .or_else(|| node.config.get("target_name"))
                .and_then(Value::as_str);
            let filter = node.config.get("filter").or_else(|| {
                node.config
                    .get("options")
                    .and_then(|o| o.get("filter_condition"))
            });
            if let (Some(entity), Some(filter)) = (entity, filter) {
                if !filter.is_null() {
                    let condition: crate::filter::FilterCondition =
                        serde_json::from_value(filter.clone()).map_err(|e| (node.name.clone(), e.to_string()))?;
                    crate::json_schema::validate_structured_filter(
                        &condition,
                        &self.entities[entity].fields,
                    )
                    .map_err(|e| (node.name.clone(), e))?;
                }
            }
            if let Some(name) = node.config.get("relation").and_then(Value::as_str) {
                let relation = self
                    .manifest
                    .relations
                    .get(name)
                    .ok_or_else(|| (node.name.clone(), format!("{}: unknown relation {name}", node.name)))?;
                if let Some(source) = node
                    .config
                    .get("source_entity")
                    .and_then(Value::as_str)
                    .filter(|s| !s.is_empty())
                {
                    let expected = if node.config["direction"].as_str() == Some("Incoming") {
                        &relation.to
                    } else {
                        &relation.from
                    };
                    if source != expected {
                        return Err((node.name.clone(), format!(
                            "{}: source_entity must be {expected} for this relation direction",
                            node.name
                        )));
                    }
                }
            }
        }
        Ok(())
    }

    /// The plan of a dry run: each node with an effect (and each model node under `models: false`) replaced by its
    /// stand-in, keeping its ports; the names of the nodes played.
    fn dry_plan(&self, def: &GraphDefinition, models: bool, run: &str) -> (GraphDefinition, Vec<String>, Vec<String>) {
        use crate::dataflow::node_registry::DryRun;
        let mut plan = def.clone();
        let mut played = Vec::new();
        // The model nodes played, whose calls the answer counts.
        let mut model_nodes = Vec::new();
        for node in &mut plan.nodes {
            let nature = if node.node_type == "AgentTurnNode" {
                let table = crate::dataflow::agent_turn_node::agents_table(None);
                let agent = node.config["agent"].as_str().unwrap_or("teammate");
                let capability = AGENT_ADAPTERS_OF_CALL.with(|c| c.borrow().as_ref().and_then(|a| a(agent)).map(|a| a.capabilities()))
                    .filter(|v| !v.is_null()).unwrap_or_else(|| table["agents"][agent].clone());
                let wired = def.edges.iter().any(|e| e.to_node == node.name && e.to_port == "tools");
                let actual_reads = crate::dataflow::agent_turn_node::bounded_tools(&node.config, &capability)
                    .ok().flatten().is_some_and(|names| names.iter().all(|n| self.reads_only_template(n)));
                if actual_reads {
                    crate::dataflow::agent_turn_node::turn_dry_run(&node.config, &capability, &table["reading_tools"], wired)
                } else { DryRun::Effect("write") }
            } else {
                self.nodes.dry_run(&node.node_type, &node.config).unwrap_or(DryRun::Undeclared)
            };
            if nature == DryRun::Model && models {
                model_nodes.push(node.name.clone());
            }
            let effect = match nature {
                DryRun::Play => None,
                DryRun::Model if models => None,
                DryRun::Model => Some("model"),
                DryRun::Effect(e) => Some(e),
                DryRun::Undeclared => Some("undeclared"),
            };
            match effect {
                None => played.push(node.name.clone()),
                Some(effect) => {
                    let schema = crate::dataflow::wiring::wired_schema(def, &node.name, &self.nodes)
                        .or_else(|| self.nodes.schema_for(&node.node_type, &node.config));
                    if let Some(schema) = schema {
                        node.config = crate::dataflow::would_node::stand_in_config(&node.node_type, &node.config, effect, run, &schema);
                        node.node_type = crate::dataflow::would_node::WOULD_NODE.to_string();
                    }
                }
            }
        }
        (plan, played, model_nodes)
    }

    /// **A free graph validated without being played** (brick 10a, 30 November 2026): read, bound, given its
    /// arguments, its names checked, built under the declared node types. Valid with its result port, or refused by
    /// a stable kind, the detail and the line of the node at fault.
    fn validate_graph(&self, runs: &GraphRuns, request: &SearchGraphRequest) -> Value {
        let lines = crate::dataflow::clic::lignes_des_noeuds(&request.mermaid);
        let refuse = |kind: &str, detail: String, node: Option<&str>| {
            let mut r = json!({"valid": false, "error": kind, "detail": detail});
            if let Some(line) = node.and_then(|n| lines.get(n)) {
                r["line"] = json!(line);
            }
            r
        };
        let node_of = |e: &crate::dataflow::GraphToolError| -> Option<String> {
            use crate::dataflow::GraphToolError as E;
            match e {
                E::UnknownNodeType { node, .. } | E::ForbiddenNodeType { node, .. } | E::NoResult { node, .. } => Some(node.clone()),
                E::Cycle { nodes } => nodes.first().cloned(),
                _ => None,
            }
        };
        let graph_error = |e: crate::dataflow::GraphToolError| refuse(e.kind(), e.to_string(), node_of(&e).as_deref());
        if request.mermaid.len() > 65536 {
            return refuse("too_large", "Mermaid exceeds 65536 bytes".into(), None);
        }
        let tool = match GraphTool::from_mermaid(&request.mermaid).and_then(|t| t.bind(&self.nodes)) {
            Ok(t) => t,
            Err(e) => return graph_error(e),
        };
        let mut schema = tool.tool_def().parameters;
        schema["additionalProperties"] = json!(false);
        let checked = jsonschema::validator_for(&schema).map_err(|e| e.to_string()).and_then(|v| v.validate(&request.arguments).map_err(|e| schema_refusal(&e)));
        if let Err(detail) = checked {
            return refuse("arguments", detail, None);
        }
        let def = match tool.instantiate(&request.arguments) {
            Ok(d) => d,
            Err(e) => return graph_error(e),
        };
        if def.nodes.len() > 64 || def.edges.len() > 256 {
            return refuse("too_large", "a free graph has at most 64 nodes and 256 edges".into(), None);
        }
        if let Err((node, detail)) = self.check_graph_names(&def) {
            return refuse("entity", detail, Some(&node));
        }
        // An unknown type before a forbidden one (a typo is not a policy), each saying the types allowed here.
        let allowed = runs.nodes.join(", ");
        for n in &def.nodes {
            if !self.nodes.has(&n.node_type) {
                return refuse("unknown_node_type", format!("{}: no node type {}; a free graph here may use {allowed}", n.name, n.node_type), Some(&n.name));
            }
            if !runs.nodes.contains(&n.node_type) {
                return refuse("forbidden_node_type", format!("{}: {} is not allowed in a free graph here; allowed: {allowed}", n.name, n.node_type), Some(&n.name));
            }
        }
        if let Err(e) = build_definition(&def, &self.nodes, &NodeTypePolicy::only(runs.nodes.iter().cloned())) {
            return graph_error(e);
        }
        let (node, port) = tool.result();
        let declared = def.nodes.iter().find(|n| n.name == node).and_then(|n| self.nodes.schema_for(&n.node_type, &n.config)).is_some_and(|s| s.outputs.iter().any(|p| p.name == port));
        if !declared {
            return refuse("no_result", format!("the result {node}.{port} is not an output of the graph"), Some(node));
        }
        json!({"valid": true, "graph_hash": def.hash(), "plan": def, "result": {"node": node, "port": port},
            "validation": "structure, node types, arguments, entities, relations and ports; nothing played"})
    }

    fn prepare_search(
        &self,
        request: &SearchGraphRequest,
    ) -> Result<(GraphTool, GraphDefinition), String> {
        if request.mermaid.len() > 65536 {
            return Err("Mermaid exceeds 65536 bytes".into());
        }
        let tool = GraphTool::from_mermaid(&request.mermaid)
            .and_then(|t| t.bind(&self.nodes))
            .map_err(|e| e.to_string())?;
        let mut schema = tool.tool_def().parameters;
        schema["additionalProperties"] = json!(false);
        jsonschema::validator_for(&schema)
            .map_err(|e| e.to_string())?
            .validate(&request.arguments)
            .map_err(|e| schema_refusal(&e))?;
        let def = tool
            .instantiate(&request.arguments)
            .map_err(|e| e.to_string())?;
        if def.nodes.len() > 64 || def.edges.len() > 256 {
            return Err("search graph exceeds 64 nodes or 256 edges".into());
        }
        self.check_graph_names(&def).map_err(|(_, detail)| detail)?;
        build_definition(
            &def,
            &self.nodes,
            &NodeTypePolicy::only(SEARCH_NODES.iter().copied()),
        )
        .map_err(|e| e.to_string())?;
        for (node, port) in std::iter::once(tool.result()).chain(
            request
                .metadata
                .iter()
                .map(|p| (p.node.as_str(), p.port.as_str())),
        ) {
            let n = def
                .nodes
                .iter()
                .find(|n| n.name == node)
                .ok_or_else(|| format!("unknown output node {node}"))?;
            let schema = self.nodes.schema_for(&n.node_type, &n.config).unwrap();
            if !schema.outputs.iter().any(|p| p.name == port) {
                return Err(format!("unknown output {node}.{port}"));
            }
            if def
                .edges
                .iter()
                .any(|e| e.from_node == node && e.from_port == port)
            {
                return Err(format!(
                    "output {node}.{port} is consumed; expose a terminal port"
                ));
            }
        }
        Ok((tool, def))
    }
}

/// **Le délai d'un appel** (ticket du 7 novembre 2026, « une recherche continue
/// sur l'hôte après l'abandon de son client ») : posé par l'hôte le temps d'un
/// `/call` qui porte `deadline_ms`, dans ce fil. Chaque graphe que l'appel
/// exécute arme une minuterie qui l'arrête à l'échéance par le registre des
/// runs en vol, au nom de `deadline` ; `fired` dit à l'hôte que l'échéance a
/// frappé.
#[derive(Clone)]
pub struct CallDeadline {
    pub at: std::time::Instant,
    pub ms: u64,
    pub fired: Arc<std::sync::atomic::AtomicBool>,
    /// **Ce que l'appel attendait à son échéance**, s'il le sait (« l'embarquement
    /// de la requête par <service> : N ms ») : la réponse « deadline » le dit.
    pub waiting: Arc<std::sync::Mutex<Option<String>>>,
}

/// L'échéance de l'appel en cours dans ce fil, s'il en porte une.
pub fn current_call_deadline() -> Option<CallDeadline> {
    DEADLINE_OF_CALL.with(|c| c.borrow().clone())
}

thread_local! {
    static DEADLINE_OF_CALL: std::cell::RefCell<Option<CallDeadline>> = const { std::cell::RefCell::new(None) };
}

/// Exécute `f` avec le délai `d` posé pour les graphes de ce fil, puis le
/// remet.
/// **The view of the session that calls** (V1 of the page `docs/arbre-principal/20-11-2026/01-…`): the host poses it
/// around a call; a reading tool called without `view` reads under it, and its answer says `view.source: "session"`.
pub fn with_session_view<T>(v: Option<Value>, f: impl FnOnce() -> T) -> T {
    struct Remettre(Option<Value>);
    impl Drop for Remettre {
        fn drop(&mut self) {
            SESSION_VIEW.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let avant = SESSION_VIEW.with(|c| c.replace(v));
    let _remettre = Remettre(avant);
    f()
}

thread_local! {
    /// See [`with_session_view`].
    static SESSION_VIEW: std::cell::RefCell<Option<Value>> = const { std::cell::RefCell::new(None) };
}

/// **The worktree a session writes in** (tty's scenario 1, 21 November 2026, its point 1; Lucie: the agent works in its
/// view): the host poses it around a call only for a view it opened for that session (`open_view`), on its branch.
/// A writing tool then writes that worktree, and only it; the main tree stays refused to the agent (`task_writes`).
pub fn with_writable_view<T>(racine: Option<PathBuf>, f: impl FnOnce() -> T) -> T {
    struct Remettre(Option<PathBuf>);
    impl Drop for Remettre {
        fn drop(&mut self) {
            WRITABLE_VIEW.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let avant = WRITABLE_VIEW.with(|c| c.replace(racine));
    let _remettre = Remettre(avant);
    f()
}

/// **The cargo target of the view a session writes in** (ticket « sous une vue, cargo écrit le target partagé du
/// dépôt », 21 November 2026): the host poses it with the writable view; the commands' sandbox under that view takes it
/// for `{repo_target}`, and a folder beside it for `{task_dir}`, instead of the repository's shared target.
pub fn with_writable_view_target<T>(cible: Option<PathBuf>, f: impl FnOnce() -> T) -> T {
    struct Remettre(Option<PathBuf>);
    impl Drop for Remettre {
        fn drop(&mut self) {
            WRITABLE_VIEW_TARGET.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let avant = WRITABLE_VIEW_TARGET.with(|c| c.replace(cible));
    let _remettre = Remettre(avant);
    f()
}

thread_local! {
    /// See [`with_writable_view_target`].
    static WRITABLE_VIEW_TARGET: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

thread_local! {
    /// See [`with_writable_view`].
    static WRITABLE_VIEW: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

/// **The roots granted to the agent that calls** (RootGrants, lot B, 21 November 2026): the host poses them around a
/// call, with their mode; the commands' sandbox mounts them beside the agent's worktree, read only or read and write.
pub fn with_granted_roots<T>(racines: Vec<(PathBuf, String)>, f: impl FnOnce() -> T) -> T {
    struct Remettre(Vec<(PathBuf, String)>);
    impl Drop for Remettre {
        fn drop(&mut self) {
            GRANTED_ROOTS.with(|c| *c.borrow_mut() = std::mem::take(&mut self.0));
        }
    }
    let avant = GRANTED_ROOTS.with(|c| c.replace(racines));
    let _remettre = Remettre(avant);
    f()
}

thread_local! {
    /// See [`with_granted_roots`].
    static GRANTED_ROOTS: std::cell::RefCell<Vec<(PathBuf, String)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// **The sandbox of a call, as the host sets it** (the v1 defaults, Lucie, 21 November 2026): the roots granted to the
/// calling agent with the default ones (the creation root, the tools' caches), the outbound network, the protected
/// folders (a hard refusal, never an open_root request), and whether a path outside the roots goes to the judge
/// (`judge_all`).
#[derive(Debug, Clone, Default)]
pub struct CallSandbox {
    pub roots: Vec<(PathBuf, String)>,
    pub network: Option<bool>,
    pub protected: Vec<PathBuf>,
    pub judge_all: bool,
    /// `protected: strict`: a protected path is a hard refusal; otherwise it asks a human for this command only.
    pub protected_strict: bool,
}

/// Runs `f` under the sandbox of a call (see [`CallSandbox`]).
pub fn with_call_sandbox<T>(sandbox: CallSandbox, f: impl FnOnce() -> T) -> T {
    struct Remettre(Option<bool>, Vec<PathBuf>, bool, bool);
    impl Drop for Remettre {
        fn drop(&mut self) {
            CALL_NETWORK.with(|c| c.set(self.0));
            CALL_PROTECTED.with(|c| *c.borrow_mut() = std::mem::take(&mut self.1));
            CALL_JUDGE_ALL.with(|c| c.set(self.2));
            CALL_PROTECTED_STRICT.with(|c| c.set(self.3));
        }
    }
    let avant = Remettre(
        CALL_NETWORK.with(|c| c.replace(sandbox.network)),
        CALL_PROTECTED.with(|c| c.replace(sandbox.protected)),
        CALL_JUDGE_ALL.with(|c| c.replace(sandbox.judge_all)),
        CALL_PROTECTED_STRICT.with(|c| c.replace(sandbox.protected_strict)),
    );
    let r = with_granted_roots(sandbox.roots, f);
    drop(avant);
    r
}

thread_local! {
    /// See [`with_call_sandbox`]: the outbound network the host sets (`None`: the manifest's).
    static CALL_NETWORK: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    /// See [`with_call_sandbox`]: the protected folders, a hard refusal.
    static CALL_PROTECTED: std::cell::RefCell<Vec<PathBuf>> = const { std::cell::RefCell::new(Vec::new()) };
    /// See [`with_call_sandbox`]: a path outside the roots goes to the judge (true by default).
    static CALL_JUDGE_ALL: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    /// See [`with_call_sandbox`]: `protected: strict`.
    static CALL_PROTECTED_STRICT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Whether a protected path is a hard refusal in this call (`protected: strict`, see [`with_call_sandbox`]).
pub fn call_protected_strict() -> bool {
    CALL_PROTECTED_STRICT.with(|c| c.get())
}

/// The protected folders of the call (see [`with_call_sandbox`]).
pub fn call_protected_folders() -> Vec<PathBuf> {
    CALL_PROTECTED.with(|c| c.borrow().clone())
}

/// Whether a path outside the roots goes to the judge in this call (see [`with_call_sandbox`]).
pub fn call_judge_all() -> bool {
    CALL_JUDGE_ALL.with(|c| c.get())
}

/// The roots granted to the agent that calls, with their mode (see [`with_granted_roots`]).
pub fn granted_roots() -> Vec<(PathBuf, String)> {
    GRANTED_ROOTS.with(|c| c.borrow().clone())
}

pub fn with_call_deadline<T>(d: Option<CallDeadline>, f: impl FnOnce() -> T) -> T {
    struct Remettre(Option<CallDeadline>);
    impl Drop for Remettre {
        fn drop(&mut self) {
            DEADLINE_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let avant = DEADLINE_OF_CALL.with(|c| c.replace(d));
    let _remettre = Remettre(avant);
    f()
}

thread_local! {
    /// La cellule de l'appel en cours dans ce fil (`Backend::call_in`).
    static CELL_OF_CALL: std::cell::RefCell<Option<crate::scope::Scope>> = const { std::cell::RefCell::new(None) };
    /// **The agent the call in this thread is made for** (`Backend::call_as`, M7, 21 November 2026): its key fills
    /// `writes.author`. Set by the host only; a tool's caller never reaches it.
    static AGENT_OF_CALL: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// **The task invocation of a call** (Lucie, 21 November 2026: background commands that tell the agent when they
/// end): the handle of the tool call, the bus and mailbox where its end goes, and the scope that bounds its life. Set
/// by the teammate for its background commands only ([`with_task_invocation`]); every other call is as before.
#[derive(Clone)]
pub struct TaskInvocation {
    pub handle: String,
    pub bus: crate::events::EventBus,
    pub inbox: String,
    pub scope: Arc<crate::agent::RunScope>,
}

thread_local! {
    static INVOCATION_OF_CALL: std::cell::RefCell<Option<TaskInvocation>> = const { std::cell::RefCell::new(None) };
    static QUESTION_BOX_OF_CALL: std::cell::RefCell<Option<crate::dataflow::ask_node::SharedQuestionBox>> = const { std::cell::RefCell::new(None) };
    static AGENT_ADAPTERS_OF_CALL: std::cell::RefCell<Option<crate::dataflow::agent_turn_node::AgentAdapters>> = const { std::cell::RefCell::new(None) };
    static PENDING_OF_CALL: std::cell::RefCell<Option<crate::dataflow::table_node::PendingDeclarations>> = const { std::cell::RefCell::new(None) };
}

/// **Runs `f` with the agents `adapters` lent to the graphs** (30 November 2026, `AgentTurnNode`).
pub fn with_agent_adapters<T>(adapters: Option<crate::dataflow::agent_turn_node::AgentAdapters>, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<crate::dataflow::agent_turn_node::AgentAdapters>);
    impl Drop for Restore {
        fn drop(&mut self) {
            AGENT_ADAPTERS_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let before = AGENT_ADAPTERS_OF_CALL.with(|c| c.replace(adapters));
    let _restore = Restore(before);
    f()
}

/// **Runs `f` with the question box `qbox`** (29 November 2026): the graphs the backend runs in this thread meanwhile
/// put their questions (`AskNode`) to it — the mailbox of the task a teammate's step calls them for.
pub fn with_question_box<T>(qbox: Option<crate::dataflow::ask_node::SharedQuestionBox>, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<crate::dataflow::ask_node::SharedQuestionBox>);
    impl Drop for Restore {
        fn drop(&mut self) {
            QUESTION_BOX_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let before = QUESTION_BOX_OF_CALL.with(|c| c.replace(qbox));
    let _restore = Restore(before);
    f()
}

/// **Runs `f` with the task invocation `inv`**: the backend calls made in this thread meanwhile give their graph the
/// tool handle, the task's bus and mailbox, and its scope (the services a background command reads).
pub fn with_task_invocation<T>(inv: Option<TaskInvocation>, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<TaskInvocation>);
    impl Drop for Restore {
        fn drop(&mut self) {
            INVOCATION_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let before = INVOCATION_OF_CALL.with(|c| c.replace(inv));
    let _restore = Restore(before);
    f()
}

/// The agent the call in this thread is made for (`as_agent`), if any: what a queued write keeps to be replayed under.
pub fn current_agent() -> Option<String> {
    AGENT_OF_CALL.with(|c| c.borrow().clone())
}

/// The service under which a call's agent key reaches the write nodes (`writes.author`).
pub const AGENT_SERVICE: &str = "backend_agent";

/// **Runs `f` for the agent `agent`** (M7): every backend call made in this thread meanwhile signs the rows it writes
/// with that key (`writes.author`); `None` is a call with no agent behind it, whose rows carry no author.
pub fn as_agent<T>(agent: Option<&str>, f: impl FnOnce() -> T) -> T {
    struct Restore(Option<String>);
    impl Drop for Restore {
        fn drop(&mut self) {
            AGENT_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
        }
    }
    let before = AGENT_OF_CALL.with(|c| c.replace(agent.map(str::to_string)));
    let _restore = Restore(before);
    f()
}

thread_local! {
    /// L'appel en cours est celui de l'humain (l'IDE), posé par
    /// [`Backend::call_humain`] le temps de l'appel, dans ce fil : la garde
    /// de `task_writes` se lit à l'entrée de l'appel, avant que le graphe ne
    /// parte sur d'autres fils.
    static APPEL_HUMAIN: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// L'appel en cours est un **appel discret** ([`Backend::call_discret`]) : son run
    /// se publie sur un bus à lui, que ni le journal des runs ni le flux de l'IDE ne
    /// suivent (une lecture faite pour un rendu, pas un geste à garder).
    static APPEL_DISCRET: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    /// **La vue demandée par l'appel en cours** (`view`, 2b-C), posée par
    /// `call_tool_on` le temps de l'appel, dans ce fil. `poser_l_instantane` la
    /// lit et charge sa pile dans l'instantané de l'appel : la vue et ses lignes
    /// viennent de la même lecture.
    static CALL_VIEW: std::cell::RefCell<Option<crate::views::ViewRequest>> = const { std::cell::RefCell::new(None) };
    /// La vue lue par l'appel en cours (couche, rang, profondeur), que la
    /// réponse rend.
    static VIEW_READ: std::cell::RefCell<Option<Value>> = const { std::cell::RefCell::new(None) };
}

/// Pose le drapeau de l'appel discret et le remet à sa valeur d'avant.
struct AppelDiscret(bool);

impl AppelDiscret {
    fn poser() -> Self {
        AppelDiscret(APPEL_DISCRET.with(|d| d.replace(true)))
    }
}

impl Drop for AppelDiscret {
    fn drop(&mut self) {
        APPEL_DISCRET.with(|d| d.set(self.0));
    }
}

/// Pose le drapeau de l'appel humain et le remet à sa valeur d'avant.
struct AppelHumain(bool);

impl AppelHumain {
    fn poser() -> Self {
        AppelHumain(APPEL_HUMAIN.with(|h| h.replace(true)))
    }
}

impl Drop for AppelHumain {
    fn drop(&mut self) {
        APPEL_HUMAIN.with(|h| h.set(self.0));
    }
}

pub struct Backend {
    /// **Les réactions en service** — le réacteur qui les exécute, ou rien si
    /// le manifeste n'en déclare aucune. Montées à l'ouverture, arrêtées par
    /// [`Backend::stop_reactions`] (un arrêt ATTENDU) avant que le catalogue
    /// ne soit lâché : une réaction qui finit d'écrire pendant qu'on ferme
    /// écrirait dans un catalogue en train de partir.
    ///
    /// **Premier champ, et c'est voulu** : les champs tombent dans l'ordre de
    /// leur déclaration, donc le `Drop` de la poignée — le filet, qui signale
    /// l'arrêt sans l'attendre — passe avant que l'`Arc` du catalogue ne soit
    /// lâché ici. Le contrat reste `stop_reactions`.
    reactions: Mutex<Option<ReactorHandle>>,
    /// **The declared schedules** in service: the executions alive, the last ones finished, the ticking thread
    /// ([`Backend::mount_schedules`]).
    schedules: crate::schedules::ScheduleState,
    /// Les montres de fichiers en service ; arrêtées **avant** les réactions
    /// qu'elles nourrissent.
    watches: Mutex<Vec<crate::watch::WatchHandle>>,
    /// The sync of the tracked layers (2a′-3, lot 5b-2), when `tracked.writes.every_ms` is declared.
    #[cfg(feature = "code")]
    layer_sync: Mutex<Option<crate::history_layers::LayerSyncHandle>>,
    /// **The `nodes/` folder as the last call saw it** (21 November 2026): each file's name, size and modification
    /// time, read without opening a file. A call that finds it changed reloads the backend first; `None` until the
    /// first call.
    nodes_seen: Mutex<Option<Vec<(String, u64, u128)>>>,
    /// How many times an edit of `nodes/` reloaded this backend by itself.
    auto_reloads: std::sync::atomic::AtomicUsize,
    /// La montre des composants, montée par l'aperçu de l'IDE
    /// ([`Backend::watch_components`]).
    components_watch: Mutex<Option<crate::components::a_chaud::ComponentsWatch>>,
    /// Les propositions de déclarations, gardées avec leur verdict
    /// ([`crate::propositions`]).
    pub(crate) propositions: crate::propositions::Propositions,
    /// **L'arrêt des réactions** : levé par `stop_reactions`, lu par une
    /// réaction longue entre deux unités de travail (`ReindexFileNode`, entre
    /// deux fichiers). Ce qui est fait reste ; le reste garde son retard et la
    /// réconciliation le reprend au prochain démarrage.
    reaction_stop: Arc<std::sync::atomic::AtomicBool>,
    /// **Les runs en vol** de ce backend (C4) : chaque run d'outil, de
    /// réaction ou de sous-graphe s'y inscrit le temps du run, et
    /// [`Backend::stop_run`] l'arrête.
    runs_in_flight: crate::dataflow::RunsInFlight,
    /// **Les réacteurs des autres cellules** (marche 1 bis, pas c) : un par
    /// cellule qu'une requête a nommée, monté à sa première requête, sur le bus
    /// et les services de cette cellule. Le bus préfixe ses sujets par la
    /// cellule : le réacteur de la cellule du catalogue n'entend pas les autres.
    cell_reactions: Mutex<HashMap<crate::scope::Scope, ReactorHandle>>,
    /// **La réaction de miroir** (lot M2c) : montée d'office dès qu'une entité
    /// déclare un fichier composé ; elle réécrit les fichiers touchés par chaque
    /// événement du catalogue.
    miroir_reacteur: Mutex<Option<ReactorHandle>>,
    /// **Les déclarations en service.** Un appel prend la version courante au
    /// départ et la garde jusqu'au bout : un rechargement qui la remplace
    /// pendant ce temps ne change rien à l'appel en cours.
    prepared: std::sync::RwLock<Arc<PreparedBackend>>,
    /// Le numéro de la version en service : 0 à l'ouverture, +1 par
    /// rechargement accepté.
    version: std::sync::atomic::AtomicU64,
    pub catalog: Arc<Mutex<Catalog>>,
    /// **La vue de lecture** du catalogue (`crate::read_view`) : les
    /// lectures d'outil et `build_services` la prennent sans le mutex.
    read_view: Arc<crate::read_view::ReadViewCell>,
    /// La source de fichiers du `workspace` déclaré — construite à
    /// l'ouverture (un instantané lit l'arbre une fois).
    #[cfg(feature = "code")]
    file_source: Option<Arc<dyn crate::code_tools::FileSource>>,
    /// La porte des commandes déclarée ; absente, `run` refuse tout.
    #[cfg(feature = "code")]
    garde: Option<Arc<crate::commande::Garde>>,
    /// Le modèle de décision déclaré (`models.decide`), donné aux nœuds sous
    /// la clé `crate::decider::DECIDER_SERVICE`.
    decider: Option<Arc<dyn crate::decider::Decider>>,
    /// **L'hôte des worktrees** (l'atelier) : posé par l'hôte qui ouvre ce backend,
    /// donné aux nœuds sous `WORKTREE_HOST_SERVICE`. Absent hors d'un hôte.
    #[cfg(feature = "code")]
    worktree_host: Mutex<Option<Arc<dyn crate::dataflow::worktree_nodes::WorktreeHost>>>,
    #[cfg(feature = "code")]
    invocation_host: Mutex<Option<Arc<dyn crate::dataflow::invocation_nodes::InvocationHost>>>,
    /// **The registry of the runs its graphs launch** (questions, background runs), the host's (2 December 2026): a
    /// host that stops cancels its own runs, never another host's. Without a host (the command line, node tests), the
    /// process's registry, as before.
    background: Mutex<Option<Arc<crate::dataflow::background::Registry>>>,
    /// Le modèle de langage déclaré (`models.llm`), joint à l'ouverture et donné
    /// aux nœuds sous `crate::dataflow::LLM_SERVICE`. Tenu ici comme le decider :
    /// le catalogue le porte aussi, mais les graphes d'outil montent leurs services
    /// sans son mutex (lot L2), et le pas 1 de M4 le posait sur le catalogue
    /// seulement — aucun graphe d'outil ne le voyait (7 novembre 2026).
    llm: Option<Arc<dyn crate::llm::Llm>>,
    /// Le backend déclare du vecteur et a démarré sans service : la phrase
    /// dite à l'ouverture, redite dans `describe` et `index_state`.
    avertissement_sans_service: Option<String>,
    /// Le creux déclaré pour des outils seuls, pas joint à l'ouverture : ils
    /// se replient, et la phrase le redit comme l'avertissement d'au-dessus.
    avertissement_du_creux: Option<String>,
    /// Le modèle de langage déclaré dont le fournisseur n'est pas compilé dans ce binaire : le backend
    /// s'ouvre, le tour de chat refuse, et la phrase le dit.
    avertissement_du_modele: Option<String>,
    /// Une extension notée à côté de la base que l'ouverture n'a pas pu charger, lue dans
    /// `extension_error` de SHOW_INDEXES avant notre LOAD EXTENSION.
    avertissement_d_extension: Option<String>,
    /// **Le service était déclaré mais pas joint à l'ouverture** : il se
    /// retente (au plus une fois par intervalle), et l'avertissement dit le
    /// dernier essai. Ticket du 11 octobre 2026, « un service injoignable à
    /// l'ouverture fige le backend en plein texte ».
    embarqueur_a_retenter: Option<Mutex<RetenteEmbarqueur>>,
    /// **Ce que la comparaison d'ouverture a trouvé entre les dossiers et la
    /// base** (lot M3c) : chaque fichier propre contre sa ligne, dans les deux
    /// sens, et les fichiers composés régénérés. `index_state` le dit.
    ecarts_des_fichiers: Mutex<Option<Value>>,
    /// Résultat de la tentative unique d'arrêt. Une erreur ne prouve pas la
    /// fermeture : elle reste rendue, sans fermer sous une réaction détachée.
    /// `shutdown` et `Drop` ont un accès exclusif (`&mut self`).
    resultat_arret: Option<Result<(), String>>,
}
/// Entre deux essais de rejoindre un service d'embarquement manquant.
pub const INTERVALLE_DE_RETENTE_EMBARQUEUR: std::time::Duration = std::time::Duration::from_secs(30);

/// Le dernier essai de rejoindre le service manquant à l'ouverture.
struct RetenteEmbarqueur {
    dernier_essai: std::time::Instant,
    intervalle: std::time::Duration,
    /// Le service a répondu, avec l'identité déclarée : acquis.
    revenu: bool,
    /// La raison du dernier échec, dite par l'avertissement.
    raison: String,
}

/// The files of a `nodes/` folder as names, sizes and modification times, sorted, no file opened.
fn nodes_signature(dir: &Path) -> Vec<(String, u64, u128)> {
    let mut signature: Vec<(String, u64, u128)> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter_map(|e| {
                    let m = e.metadata().ok().filter(|m| m.is_file())?;
                    let at = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
                    Some((e.file_name().to_string_lossy().into_owned(), m.len(), at))
                })
                .collect()
        })
        .unwrap_or_default();
    signature.sort();
    signature
}

impl Backend {
    /// The files the tools read (`read_file`, `grep_files`): the chat checks a cited path against it before it links it.
    // Read only by the host (the chat's cited paths): without the daemon, nothing calls it.
    #[cfg(all(feature = "code", feature = "daemon"))]
    pub(crate) fn file_source(&self) -> Option<Arc<dyn crate::code_tools::FileSource>> {
        self.file_source.clone()
    }

    /// Les avertissements d'ouverture, pour le reçu du backend ; vide quand
    /// tout ce qui est déclaré est servi.
    pub fn avertissements(&self) -> Vec<String> {
        let Some(retente) = &self.embarqueur_a_retenter else {
            return self
                .avertissement_sans_service
                .iter()
                .chain(&self.avertissement_du_creux)
                .chain(&self.avertissement_du_modele)
                .chain(&self.avertissement_d_extension)
                .cloned()
                .collect();
        };
        // L'état dit ce qui est vrai maintenant : chaque lecture des
        // avertissements retente (au plus une fois par intervalle).
        self.embarqueur_revenu();
        let r = retente.lock().unwrap_or_else(|p| p.into_inner());
        let mut dits = vec![if r.revenu {
            format!(
                "{} — le service répond de nouveau : le backend se rouvre au prochain appel pour le reprendre",
                PreparedBackend::AVERTISSEMENT_SANS_SERVICE
            )
        } else {
            format!("{} — {}", PreparedBackend::AVERTISSEMENT_SANS_SERVICE, r.raison)
        }];
        dits.extend(self.avertissement_du_creux.iter().cloned());
        dits.extend(self.avertissement_du_modele.iter().cloned());
        dits.extend(self.avertissement_d_extension.iter().cloned());
        dits
    }
    /// **Le service d'embarquement manquant à l'ouverture répond-il
    /// maintenant ?** Faux si rien n'est à retenter. Sinon, au plus une fois
    /// par intervalle, l'embarqueur de la déclaration est rejoint (et son
    /// identité vérifiée comme à l'ouverture) ; un succès reste acquis, un
    /// échec remplace la raison dite. Vrai : ce backend doit être rouvert
    /// pour le prendre — la réouverture rebâtit tout ce qui tient
    /// l'embarqueur (catalogue, vue de lecture, montres), ce qu'un échange à
    /// chaud ne ferait pas.
    pub fn embarqueur_revenu(&self) -> bool {
        let Some(retente) = &self.embarqueur_a_retenter else { return false };
        let mut r = retente.lock().unwrap_or_else(|p| p.into_inner());
        if r.revenu {
            return true;
        }
        if r.dernier_essai.elapsed() < r.intervalle {
            return false;
        }
        r.dernier_essai = std::time::Instant::now();
        let prepared = self.prepared();
        match prepared.connect_embedder() {
            Ok((e, _)) if !e.is_mock() && e.name() == prepared.embed.model && e.dim() == prepared.embed_dimensions() => {
                eprintln!("[backend] le service d'embarquement répond de nouveau ({}) : le backend se rouvre pour le reprendre", e.name());
                r.revenu = true;
            }
            Ok((e, _)) => {
                r.raison = format!("le service répond, mais avec un autre modèle ({} en dimension {}) que la déclaration", e.name(), e.dim());
            }
            Err(erreur) => r.raison = prepared.raison_sans_service(&erreur),
        }
        r.revenu
    }
    /// L'intervalle entre deux essais (défaut
    /// [`INTERVALLE_DE_RETENTE_EMBARQUEUR`]) ; les témoins le raccourcissent.
    /// L'hôte des worktrees, posé par l'hôte qui ouvre ce backend (l'atelier).
    /// The host's registry of runs, given to the graphs this backend plays ([`crate::dataflow::background::BACKGROUND_SERVICE`]).
    pub fn set_background(&self, registry: Arc<crate::dataflow::background::Registry>) {
        *self.background.lock().unwrap_or_else(|p| p.into_inner()) = Some(registry);
    }

    #[cfg(feature = "code")]
    pub fn poser_l_hote_des_invocations(&self, hote: Arc<dyn crate::dataflow::invocation_nodes::InvocationHost>) {
        *self.invocation_host.lock().unwrap_or_else(|p| p.into_inner()) = Some(hote);
    }

    #[cfg(feature = "code")]
    pub fn poser_l_hote_des_worktrees(&self, hote: Arc<dyn crate::dataflow::worktree_nodes::WorktreeHost>) {
        *self.worktree_host.lock().unwrap_or_else(|p| p.into_inner()) = Some(hote);
    }
    pub fn set_intervalle_de_retente_embarqueur(&self, intervalle: std::time::Duration) {
        if let Some(retente) = &self.embarqueur_a_retenter {
            retente.lock().unwrap_or_else(|p| p.into_inner()).intervalle = intervalle;
        }
    }
    /// `describe()` du manifeste, plus les avertissements d'ouverture sous
    /// `warnings` — c'est le reçu que lit qui lance le backend en service.
    pub fn describe(&self) -> Value {
        let mut description = self.prepared().describe();
        let avertissements = self.avertissements();
        if !avertissements.is_empty() {
            description["warnings"] = json!(avertissements);
        }
        description
    }
    /// La version des déclarations en service.
    /// La porte des commandes de ce backend, si son workspace en déclare une.
    #[cfg(feature = "code")]
    pub fn garde(&self) -> Option<&Arc<crate::commande::Garde>> {
        self.garde.as_ref()
    }

    /// **The views a call can read on this backend** (page 02 of 20 November 2026): `backend`, then each live layer by
    /// its name (`couche_nom:<repo>:<name>`, its card without `fin`), as `view: {layer}` resolves them.
    pub fn view_names(&self) -> Result<Vec<String>, String> {
        let mut noms = vec![crate::generations::COUCHE_DU_BACKEND.to_string()];
        let prepared = self.prepared();
        let Some(root) = prepared.workspace_root() else { return Ok(noms) };
        let Some(repo) = crate::suivies::repo_id(&root, prepared.manifest.tracked.as_ref())? else { return Ok(noms) };
        let cat = self.catalog.lock().map_err(|_| "vues : catalogue empoisonné".to_string())?;
        let prefixe = format!("couche_nom:{repo}:");
        for (cle, id) in cat.meta_par_prefixe(&prefixe).map_err(|e| e.to_string())? {
            let fiche: Option<Value> = cat.read_meta_key(&format!("fiche_couche:{repo}:{id}")).map_err(|e| e.to_string())?.and_then(|v| serde_json::from_str(&v).ok());
            let nom = cle[prefixe.len()..].to_string();
            if fiche.is_some_and(|f| f.get("fin").is_none()) && !noms.contains(&nom) {
                noms.push(nom);
            }
        }
        Ok(noms)
    }

    pub fn prepared(&self) -> Arc<PreparedBackend> {
        self.prepared
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Le numéro de la version des déclarations en service (0 à l'ouverture,
    /// +1 par rechargement) — à ne pas confondre avec `manifest.version`, le
    /// format du manifeste.
    pub fn declarations_version(&self) -> u64 {
        self.version.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// **Les réactions du manifeste, montées sur le bus du catalogue** — la
    /// première et seule porte par laquelle un backend exécute ses graphes
    /// réactifs. Jusqu'au 11 octobre 2026, `Reactor::watch` n'avait aucun
    /// appelant dans tout `src/` : la section `"reactions"` se lisait, se
    /// validait, et ne tournait jamais.
    ///
    /// Chaque réaction part avec **ses liaisons du manifeste**, telles quelles
    /// — le chargement a déjà refusé celle qui ne s'instancie pas avec elles
    /// seules, parce que personne ne complète un argument à l'exécution.
    ///
    /// **La politique de nœuds est écrite ICI, jamais dans le manifeste.**
    /// `ReactionAttachment` n'a pas de champ `policy`, et ce n'est pas un
    /// oubli : un gabarit qui nommerait sa propre politique s'accorderait une
    /// capacité de fichier ou de commande en l'écrivant. La liste blanche
    /// réactive était jusqu'ici le seul garde-fou et il était au chargement ;
    /// il est maintenant aux deux bouts, et le second refus nomme le nœud.
    ///
    /// Rend les noms montés. Sans réaction déclarée, aucun réacteur ne
    /// démarre et le résultat est vide.
    pub fn mount_reactions(&self) -> Result<Vec<String>, String> {
        let mut mounted = self.mount_reactors()?;
        mounted.extend(self.monter_le_miroir()?);
        // Les montres **après** les réactions : ce que leur réconciliation de
        // départ publie doit trouver la réaction à l'écoute.
        self.mount_watches()?;
        #[cfg(feature = "code")]
        self.mount_layer_sync()?;
        Ok(mounted)
    }

    /// **The sync of the tracked layers** (2a′-3, lot 5b-2): started when `tracked.writes.every_ms` is declared and
    /// the backend has a working-tree workspace; stopped with the watches.
    #[cfg(feature = "code")]
    fn mount_layer_sync(&self) -> Result<(), String> {
        let prepared = self.prepared();
        let tracked = prepared.manifest.tracked.clone();
        let settings = crate::views::write_settings(tracked.as_ref())?;
        let Some(every) = settings.every_ms else { return Ok(()) };
        let Some(workspace) = prepared.manifest.workspace.as_ref() else { return Ok(()) };
        if !matches!(workspace.source, crate::backend_code::WorkspaceSource::WorkingTree) {
            return Ok(());
        }
        let root = if workspace.root.is_absolute() { workspace.root.clone() } else { prepared.directory.join(&workspace.root) };
        let mut slot = self.layer_sync.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            *slot = Some(crate::history_layers::spawn_layer_sync(self.catalog.clone(), root, tracked, settings, std::time::Duration::from_millis(every)));
        }
        Ok(())
    }

    /// **Monte la réaction de miroir** si une entité déclare un fichier composé
    /// (lot M2c ; `docs/18-octobre-2026-memoire-longue/04-…` §5 bis) : une
    /// fermeture sur le sujet `catalog`, sans graphe ni nœud, qui réécrit les
    /// fichiers des lignes que chaque événement touche, quelques millisecondes
    /// après la base, quel que soit l'écrivain. Déjà montée : rien.
    fn monter_le_miroir(&self) -> Result<Vec<String>, String> {
        const NOM: &str = "miroir_des_fichiers";
        let prepared = self.prepared();
        let composes: Vec<Arc<crate::fichiers_entite::Miroir>> =
            prepared.miroirs.values().filter(|m| m.est_compose()).cloned().collect();
        if composes.is_empty() {
            return Ok(Vec::new());
        }
        let mut slot = self.miroir_reacteur.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_some() {
            return Ok(Vec::new());
        }
        let bus = self.catalog.lock().unwrap_or_else(|e| e.into_inner()).event_bus();
        let catalogue = self.catalog.clone();
        let reacteur = Reactor::new(bus, prepared.nodes.clone(), Arc::new(ServiceRegistry::new())).on(
            NOM,
            ["catalog"],
            crate::dataflow::reactor::ReactPolicy::Debounce(50),
            move |evenements: Vec<Value>| {
                let cat = catalogue.lock().unwrap_or_else(|e| e.into_inner());
                for m in &composes {
                    // Une annonce de liens tronquée ne nomme pas tout ce qu'elle
                    // touche : les fichiers de l'entité se régénèrent tous.
                    if evenements.iter().any(|e| m.lit_une_annonce_tronquee(&cat, e)) {
                        if let Err(e) = m.regenerer_tout(&cat) {
                            eprintln!("[miroir] {} : {e}", m.entite);
                        }
                        continue;
                    }
                    let mut touchees: Vec<String> = evenements.iter().flat_map(|e| m.touchees(&cat, e)).collect();
                    touchees.sort();
                    touchees.dedup();
                    for u in touchees {
                        if let Err(e) = m.regenerer(&cat, &u) {
                            eprintln!("[miroir] {} {u} : {e}", m.entite);
                        }
                    }
                }
            },
        );
        *slot = Some(reacteur.spawn());
        Ok(vec![NOM.to_string()])
    }

    fn mount_reactors(&self) -> Result<Vec<String>, String> {
        let prepared = self.prepared();
        if prepared.reactions.is_empty() {
            return Ok(Vec::new());
        }
        let mut slot = self.reactions.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_some() {
            return Err("les réactions sont déjà en service : arrêtez-les par \
                        Backend::stop_reactions, ou remontez-les sur de nouvelles \
                        déclarations par Backend::reload_reactions"
                .into());
        }
        let bus = self
            .catalog
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .event_bus();
        let (handle, mounted) = self.monter_un_reacteur(&prepared, bus)?;
        *slot = Some(handle);
        Ok(mounted)
    }

    /// **Le bus où publier**, pris de la vue (le même `Arc` que le catalogue) :
    /// publier ne prend pas le mutex du catalogue, et n'attend pas l'écrivain
    /// qui le tient (L4). Le mutex seulement sans vue.
    pub(crate) fn bus_de_publication(&self) -> crate::events::EventBus {
        match self.read_view.current() {
            Some(vue) => vue.event_bus.in_scope(&vue.scope),
            None => self.catalog.lock().unwrap_or_else(|e| e.into_inner()).event_bus(),
        }
    }

    /// **Monte la montre des composants** (`components/`, `libs.json`) sur le
    /// bus du catalogue, si elle ne l'est pas : ses changements partent en
    /// `ComponentsChanged` (sujet `components`). L'aperçu de l'IDE la demande ;
    /// elle vit avec le backend.
    pub fn watch_components(&self) -> Result<(), String> {
        let mut slot = self.components_watch.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_none() {
            let bus = self.catalog.lock().unwrap_or_else(|e| e.into_inner()).event_bus();
            *slot = Some(crate::components::a_chaud::spawn(&self.prepared().directory, bus)?);
        }
        Ok(())
    }

    /// **Monte les montres déclarées** (`watches`), sur le bus du catalogue.
    /// Déjà en service : rien. Une montre ne surveille qu'une copie de travail —
    /// une source chargée en mémoire ne change pas ; refusée en le disant.
    pub fn mount_watches(&self) -> Result<Vec<String>, String> {
        let prepared = self.prepared();
        if prepared.manifest.watches.is_empty() {
            return Ok(Vec::new());
        }
        #[cfg(not(feature = "code"))]
        {
            Err("watches : la montre de fichiers demande la feature `code`".to_string())
        }
        #[cfg(feature = "code")]
        {
            let mut slot = self.watches.lock().unwrap_or_else(|e| e.into_inner());
            if !slot.is_empty() {
                return Ok(Vec::new());
            }
            let workspace = prepared.manifest.workspace.as_ref().ok_or(
                "watches : il faut un workspace (la source surveillée)",
            )?;
            if !matches!(workspace.source, crate::backend_code::WorkspaceSource::WorkingTree) {
                return Err("watches : seule une copie de travail (`working_tree`) se surveille ; \
                            une source chargée en mémoire ne change pas"
                    .to_string());
            }
            let source = self.file_source.clone().ok_or("watches : pas de source de fichiers")?;
            let root = if workspace.root.is_absolute() {
                workspace.root.clone()
            } else {
                prepared.directory.join(&workspace.root)
            };
            // Le bus, le registre du retard et la cellule : la montre et sa
            // réaction travaillent dans la cellule du catalogue.
            // Et la référence de la réconciliation : l'empreinte que l'index
            // garde par fichier. Un index vide (jamais indexé) ne réconcilie
            // pas : la montre ne fait pas d'indexation entière à la place
            // d'`index`.
            let (bus, lag, cell, indexed) = {
                let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
                let indexed = crate::watch::indexed_files(&cat, source.as_ref()).ok().filter(|i| !i.is_empty());
                (cat.event_bus(), cat.file_lag(), cat.scope().clone(), indexed)
            };
            let mut mounted = Vec::new();
            for (name, config) in &prepared.manifest.watches {
                if config.source != "workspace" {
                    return Err(format!(
                        "watches.{name} : source « {} » inconnue ; connue : workspace",
                        config.source
                    ));
                }
                slot.push(crate::watch::spawn(
                    name,
                    config,
                    root.clone(),
                    source.clone(),
                    bus.clone(),
                    lag.clone(),
                    crate::catalog::retard::LagKey::backend(&cell),
                    indexed.clone(),
                    workspace.index_gate(),
                )?);
                mounted.push(name.clone());
            }
            Ok(mounted)
        }
    }

    /// Arrête les montres et attend leurs fils (réveillés : pas d'attente de
    /// la période).
    pub fn stop_watches(&self) {
        let handles: Vec<_> = self.watches.lock().unwrap_or_else(|e| e.into_inner()).drain(..).collect();
        for h in handles {
            h.stop();
        }
        #[cfg(feature = "code")]
        if let Some(sync) = self.layer_sync.lock().unwrap_or_else(|e| e.into_inner()).take() {
            sync.stop();
        }
    }

    /// **Les réactions d'une cellule**, montées à la première requête qui la
    /// nomme (`call_in`) : son bus, ses services. La cellule du catalogue a les
    /// siennes par [`mount_reactions`](Self::mount_reactions).
    fn reactions_de_la_cellule_on(&self, prepared: &PreparedBackend, cell: &crate::scope::Scope) -> Result<(), String> {
        if prepared.reactions.is_empty() || self.reactions.lock().unwrap_or_else(|e| e.into_inner()).is_none() {
            // Pas de réactions déclarées, ou pas en service (tests, arrêt) : rien à monter.
            return Ok(());
        }
        // **La cellule du catalogue se lit dans la vue, sans le mutex** : une
        // écriture qui le tient (la réaction de la montre) ne fait plus
        // attendre chaque appel d'une session de l'hôte, qui porte toujours
        // une cellule. Le cinquième rejeu de codeparsers a vu un usages
        // attendre 1 610 ms ici, toute la tenue de la montre.
        if self.read_view.current().is_some_and(|v| v.scope == *cell)
            || self.cell_reactions.lock().unwrap_or_else(|e| e.into_inner()).contains_key(cell)
        {
            return Ok(());
        }
        let bus = {
            let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
            if *cat.scope() == *cell {
                return Ok(());
            }
            cat.event_bus_in(cell)
        };
        let mut cellules = self.cell_reactions.lock().unwrap_or_else(|e| e.into_inner());
        if cellules.contains_key(cell) {
            return Ok(());
        }
        let (handle, _) = self.monter_un_reacteur(&prepared, bus)?;
        cellules.insert(cell.clone(), handle);
        Ok(())
    }

    /// Un réacteur sur ce bus, avec les services de l'appel en cours (sa
    /// cellule, si `call_in` l'a posée).
    fn monter_un_reacteur(&self, prepared: &PreparedBackend, bus: crate::events::EventBus) -> Result<(ReactorHandle, Vec<String>), String> {
        let mut services = self.build_services(prepared);
        // Le bus en LECTURE, sous la clé que demande `EventSourceNode` : le
        // catalogue n'en donne que `"event_bus"`, par lequel on **publie**.
        // Le même bus des deux côtés — c'est sur lui que `watch` ouvre les
        // curseurs, et de lui que le graphe les relit.
        services.register(
            crate::dataflow::trace_nodes::EVENTS_SERVICE,
            Arc::new(bus.clone()),
        );
        services.register(crate::dataflow::REACTION_STOP_SERVICE, self.reaction_stop.clone());
        services.register(crate::dataflow::RUNS_IN_FLIGHT_SERVICE, self.runs_in_flight.clone());
        // Les runs des réactions se publient sur `reactions`, qu'aucune
        // réaction ne peut écouter : pas de boucle par construction.
        services.register("event_bus", Arc::new(bus.clone()));
        services.register("run_topic", crate::events::topic::REACTIONS.to_string());
        let mut reactor = Reactor::new(bus, prepared.nodes.clone(), Arc::new(services));
        let policy = NodeTypePolicy::only(crate::backend_code::reaction_nodes());
        let mut mounted = Vec::new();
        for (name, graphe) in prepared.reaction_graphs() {
            let attachement = prepared.manifest.reactions.get(name);
            let bindings = attachement.map(|a| a.bindings.clone()).unwrap_or_default();
            reactor = reactor
                .watch_bound(graphe.clone(), Value::Object(bindings), policy.clone())
                .map_err(|e| format!("la réaction « {name} » ne se monte pas : {e}"))?
                .named(GraphTarget::Reaction(name.clone()))
                .with_role(attachement.and_then(|a| a.role.clone()));
            mounted.push(name.clone());
        }
        Ok((reactor.spawn(), mounted))
    }

    /// **Arrête les réactions et rend leurs erreurs** — un arrêt ATTENDU
    /// (`ReactorHandle::stop`), pas espéré par un `Drop` : une réaction qui
    /// finit d'écrire pendant qu'on ferme écrirait dans un catalogue en train
    /// de partir.
    ///
    /// À appeler avant de lâcher le backend. Rien en service : rend vide.
    pub fn stop_reactions(&self) -> Vec<String> {
        // Les montres d'abord : plus rien n'arrive aux réactions qu'on arrête.
        self.stop_watches();
        // Puis le drapeau : une réaction longue s'arrête **au prochain lot** — un lot est une
        // transaction (`ReindexFileNode`, quatre fichiers d'abord, puis ce qui tient en
        // `HOLD_MS`) ; l'arrêt attend celui qui est en cours, pas le reste.
        self.reaction_stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let errors = self.stop_reactors();
        // Remontables ensuite.
        self.reaction_stop.store(false, std::sync::atomic::Ordering::SeqCst);
        errors
    }

    fn stop_reactors(&self) -> Vec<String> {
        let mut errors = Vec::new();
        // **Borné** (18 octobre 2026) : une réaction figée au milieu d'un fichier ne
        // lit jamais le drapeau ; au-delà du délai, le réacteur est dit figé et lâché,
        // et `shutdown` ne ferme pas le catalogue qu'il tient peut-être.
        let delai = reaction_stop_wait();
        // Les réacteurs des autres cellules d'abord, puis celui du catalogue.
        let cellules: Vec<(crate::scope::Scope, ReactorHandle)> =
            self.cell_reactions.lock().unwrap_or_else(|e| e.into_inner()).drain().collect();
        for (cellule, handle) in cellules {
            errors.extend(handle.errors());
            if let Err(e) = handle.stop_within(delai) {
                errors.push(format!("{REACTION_FIGEE} (cellule {}/{}) : {e}", cellule.org, cellule.project));
            }
        }
        let mut slot = self.reactions.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(handle) = slot.take() {
            errors.extend(handle.errors());
            if let Err(e) = handle.stop_within(delai) {
                errors.push(format!("{REACTION_FIGEE} (catalogue) : {e}"));
            }
        }
        if let Some(handle) = self.miroir_reacteur.lock().unwrap_or_else(|e| e.into_inner()).take() {
            errors.extend(handle.errors());
            match handle.stop_within(delai) {
                // **La base est la vérité, les fichiers suivent, jusqu'à l'arrêt compris** (14 novembre
                // 2026, la première passe de l'archiviste : deux fiches du dernier document en base sans
                // fichier, quatre fichiers périmés). Le miroir attend 50 ms après une rafale ; l'arrêter
                // perd ce qu'il attendait. Les fichiers composés se régénèrent donc ici depuis la base,
                // comme à l'ouverture, avant que l'arrêt ne rende.
                Ok(_) => {
                    if let Err(e) = self.regenerer_les_fichiers_composes() {
                        errors.push(format!("miroir des fichiers : la régénération à l'arrêt a échoué : {e}"));
                    }
                }
                // Figé : il tient peut-être le catalogue, on n'y touche pas.
                Err(e) => errors.push(format!("{REACTION_FIGEE} (miroir des fichiers) : {e}")),
            }
        }
        errors
    }

    /// **Copier la base sous la porte des écrivains** (une tâche, page 09) :
    /// le mutex du catalogue tenu — les écrivains attendent, les lectures
    /// passent par la vue —, un `CHECKPOINT` (la base est alors celle d'un
    /// point de reprise propre, son WAL vide, et le plein texte est validé
    /// sur le disque après chaque lot, sous ce même mutex), puis chaque fichier
    /// de la base (`code_tree::database_files`, sans le verrou `.readers`)
    /// copié dans `vers` par reflink, sinon en copie pleine, et la porte
    /// rendue. Refusée pendant une indexation. Rend la base copiée, si le
    /// reflink a pris, la taille et la durée de la porte.
    /// **The base copied under another base's name** (23 Nov 2026: a worktree of an indexed repository starts from the
    /// repository's index): each of its files (`database_files`) to the same file of `cible`, by reflink when the disk
    /// knows it, after a CHECKPOINT and never during an indexing. Says whether every file went by reflink.
    pub fn copy_database_to(&self, cible: &Path) -> Result<bool, String> {
        #[cfg(feature = "code")]
        {
            let n = crate::dataflow::index_nodes::indexings_running(&self.catalog);
            if n > 0 {
                return Err(format!("{n} indexation(s) en cours : la base ne se copie pas pendant une indexation"));
            }
        }
        let prepared = self.prepared();
        let base = prepared.path(&prepared.manifest.database);
        if let Some(dossier) = cible.parent() {
            std::fs::create_dir_all(dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
        }
        let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        cat.conn().execute("CHECKPOINT").map_err(|e| format!("CHECKPOINT avant la copie : {e}"))?;
        let mut reflink = true;
        for (de, vers) in crate::code_tree::database_files(&base).into_iter().zip(crate::code_tree::database_files(cible)) {
            if de.exists() {
                reflink &= crate::code_tree::copy(&de, &vers, true)?;
            }
        }
        Ok(reflink)
    }

    pub fn copier_la_base_sous_la_porte(&self, vers: &Path) -> Result<CopieDeBase, String> {
        #[cfg(feature = "code")]
        {
            let n = crate::dataflow::index_nodes::indexings_running(&self.catalog);
            if n > 0 {
                return Err(format!("{n} indexation(s) en cours : la base ne se copie pas pendant une indexation"));
            }
        }
        let prepared = self.prepared();
        let base = prepared.path(&prepared.manifest.database);
        std::fs::create_dir_all(vers).map_err(|e| format!("{} : {e}", vers.display()))?;
        let porte = std::time::Instant::now();
        let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        cat.conn().execute("CHECKPOINT").map_err(|e| format!("CHECKPOINT avant la copie : {e}"))?;
        let mut reflink = true;
        let mut fichiers = Vec::new();
        // Après le CHECKPOINT, le WAL n'existe plus : seuls les fichiers présents se copient.
        for f in crate::code_tree::database_files(&base).into_iter().filter(|f| f.exists()) {
            let cible = vers.join(f.file_name().ok_or("un fichier de base sans nom")?);
            reflink &= crate::code_tree::copy(&f, &cible, true)?;
            fichiers.push(cible);
        }
        drop(cat);
        let tenue_ms = porte.elapsed().as_millis() as u64;
        fn taille(p: &Path) -> u64 {
            match std::fs::metadata(p) {
                Ok(m) if m.is_dir() => std::fs::read_dir(p).map(|e| e.flatten().map(|e| taille(&e.path())).sum()).unwrap_or(0),
                Ok(m) => m.len(),
                Err(_) => 0,
            }
        }
        Ok(CopieDeBase {
            base: vers.join(base.file_name().ok_or("une base sans nom")?),
            octets: fichiers.iter().map(|f| taille(f)).sum(),
            reflink,
            tenue_ms,
            fichiers,
        })
    }

    /// **Ce qui retient ce backend de s'arrêter pour inactivité**, s'il y a
    /// quelque chose (18 octobre 2026) : une indexation en cours, des fichiers que
    /// la montre n'a pas encore réindexés, ou le catalogue tenu (un appel, une
    /// réaction, une ingestion). Ne bloque jamais : un catalogue tenu se dit tel.
    pub fn travail_en_cours(&self) -> Option<String> {
        #[cfg(feature = "code")]
        {
            let n = crate::dataflow::index_nodes::indexings_running(&self.catalog);
            if n > 0 {
                return Some(format!("{n} indexation(s) en cours"));
            }
        }
        let Ok(cat) = self.catalog.try_lock() else {
            return Some("le catalogue est tenu (un appel, une réaction ou une ingestion)".into());
        };
        let fichiers = cat.file_lag().pending_files();
        (fichiers > 0).then(|| format!("{fichiers} fichier(s) que la montre doit encore réindexer"))
    }

    /// Les erreurs des réactions en service, dans l'ordre — ce qu'un hôte
    /// affiche, et ce qu'un témoin lit. Une réaction qui échoue n'a aucun
    /// appelant à qui rendre son erreur : si personne ne demande ici, elle
    /// n'est nulle part.
    pub fn reaction_errors(&self) -> Vec<String> {
        self.reactions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(ReactorHandle::errors)
            .unwrap_or_default()
    }

    /// Le nombre d'exécutions de réaction depuis le montage.
    pub fn reaction_runs(&self) -> usize {
        self.reactions
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .map(ReactorHandle::runs)
            .unwrap_or(0)
    }

    /// Attend que les réactions aient exécuté `n` fois, au plus `timeout` —
    /// pour un témoin, ou un hôte qui veut synchroniser.
    pub fn wait_reaction_runs(&self, n: usize, timeout: std::time::Duration) -> bool {
        let start = std::time::Instant::now();
        while self.reaction_runs() < n {
            if start.elapsed() > timeout {
                return false;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        true
    }

    /// **Recharge les déclarations ET remonte les réactions**, dans le seul
    /// ordre qui tienne :
    ///
    /// 1. [`Backend::check_reload`] — un refus ici n'arrête rien, les
    ///    réactions en service continuent ;
    /// 2. l'arrêt ATTENDU des réactions — après la vérification, parce qu'un
    ///    refus ne doit pas coûter une interruption ;
    /// 3. [`Backend::apply_reload`] — d'un seul geste, et il ne peut plus
    ///    échouer ;
    /// 4. l'oubli des curseurs des réactions retirées, **en le disant** : ce
    ///    qui attendait dessus est perdu, et le bus n'accumule plus pour
    ///    personne ;
    /// 5. le remontage depuis la nouvelle version.
    ///
    /// Ce qui rend l'étape 2 sûre, c'est le refus de l'étape 1 : le schéma,
    /// la base et l'espace de travail ne se rechargent pas, donc une réaction
    /// de l'ancienne version qui finit d'écrire écrit dans un catalogue que
    /// la nouvelle ne change pas.
    pub fn reload_reactions(&self) -> Result<ReactionsReloaded, String> {
        self.apply_reload_with_reactions(self.check_reload()?)
    }

    /// **Les étapes 2 à 5 seules**, sur un [`PendingReload`] déjà vérifié —
    /// pour un hôte qui veut garder l'étape 1 à lui (un refus avec retour
    /// arrière doit pouvoir dire « rien n'a été arrêté », ce qu'il ne peut
    /// plus dire si la vérification et l'arrêt sont dans le même appel).
    /// Demandé par « everything declarative » pour `Backend::declare`.
    pub fn apply_reload_with_reactions(
        &self,
        pending: PendingReload,
    ) -> Result<ReactionsReloaded, String> {
        let before = self.prepared();
        self.register_declared(&pending.next)?;
        let removed: Vec<String> = pending.removed_reactions().to_vec();
        let errors_before = self.stop_reactions();
        let reloaded = self.apply_reload(pending);
        let mut dropped_cursors = Vec::new();
        if !removed.is_empty() {
            let bus = self
                .catalog
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .event_bus();
            for name in &removed {
                let Some(graphe) = before.reaction_graphs().get(name) else { continue };
                for topic in graphe.on() {
                    // Le curseur du GRAPHE seulement. La sonnette du réacteur
                    // (`<nom>@reactor`) est un abonnement, pas un curseur
                    // enregistré sur le bus : elle part avec son récepteur.
                    bus.drop_cursor(topic, name);
                    dropped_cursors.push(format!("{topic}@{name}"));
                }
            }
        }
        let mounted = self.mount_reactions()?;
        Ok(ReactionsReloaded {
            reloaded,
            errors_before,
            dropped_cursors,
            mounted,
        })
    }

    /// **Relit les déclarations et les met en service d'un coup** :
    /// [`Backend::check_reload`] puis [`Backend::apply_reload`].
    ///
    /// Le manifeste et tout ce qu'il nomme (graphes, scripts, schémas,
    /// crochets, réactions) sont relus et revérifiés comme au chargement ; si
    /// la nouvelle version est valide et ne change rien de ce qui a été fixé
    /// à l'ouverture, elle remplace l'ancienne d'un seul geste. Sinon
    /// l'ancienne reste en service et l'erreur dit quoi corriger. Un appel en
    /// cours finit sur la version qu'il a prise à son départ.
    pub fn reload(&self) -> Result<Reloaded, String> {
        // The `nodes/` folder as this reload reads it: an edit made after it, before the next call, is seen by that call.
        let seen = nodes_signature(&self.prepared().directory.join("nodes"));
        let pending = self.check_reload()?;
        self.register_declared(&pending.next)?;
        let reloaded = self.apply_reload(pending);
        *self.nodes_seen.lock().unwrap_or_else(|p| p.into_inner()) = Some(seen);
        Ok(reloaded)
    }

    /// **Le premier temps : vérifier, sans rien toucher.** Un refus ici
    /// n'arrête rien — l'ancienne version et ses réactions continuent.
    ///
    /// Ce qui a été fixé à l'ouverture (la base, les modèles, l'extension
    /// vectorielle, l'espace de travail, les entités et relations inscrites
    /// en base) ne se recharge pas : un changement de schéma est une
    /// migration, pas un rechargement. **C'est ce refus qui rend sûr l'arrêt
    /// des réactions** entre les deux temps : une réaction de l'ancienne
    /// version qui finit d'écrire pendant ce temps écrit dans un catalogue
    /// que la nouvelle version ne change pas. L'assouplir demanderait de
    /// revoir cet ordre.
    pub fn check_reload(&self) -> Result<PendingReload, String> {
        let refused = |why: String| {
            format!("rechargement refusé, l'ancienne version reste en service : {why}")
        };
        let current = self.prepared();
        let next = current.recharger(&crate::lecteur::Disque).map_err(refused)?;
        // The agent's files evolve without loss, whoever changed them (1 December 2026): the declaring node or a hand.
        self.check_declared_files(&current, &next).map_err(refused)?;
        let changed = opening_changes(&current, &next);
        if !changed.is_empty() {
            return Err(refused(format!(
                "{} change — fixé à l'ouverture de la base : c'est une migration, pas un \
                 rechargement",
                changed.join(", ")
            )));
        }
        let removed_reactions = current
            .reactions
            .keys()
            .filter(|name| !next.reactions.contains_key(*name))
            .cloned()
            .collect();
        Ok(PendingReload {
            next,
            removed_reactions,
        })
    }

    /// **A proposal of the template, checked on a copy** (5.2, 20 November 2026, the page of the agent that edits its
    /// memory workflow): loads the manifest of a copy, checks it as a reload would — what was fixed at the opening
    /// (base, models, entities, relations…) must not change — and says its version next to the one in service.
    /// Nothing is put in service: the copy's relative paths (its base, its files) point at the copy, so a proposal is
    /// applied by copying it into the template in service, then [`Backend::check_reload`] and
    /// [`Backend::apply_reload`].
    pub fn check_proposal(&self, manifest: &Path) -> Result<Proposal, String> {
        let refused = |why: String| format!("proposition refusée, la version en service ne change pas : {why}");
        let current = self.prepared();
        let next = PreparedBackend::load(manifest).map_err(refused)?;
        let changed = opening_changes(&current, &next);
        if !changed.is_empty() {
            return Err(refused(format!(
                "{} change — fixé à l'ouverture de la base : c'est une migration, pas une proposition",
                changed.join(", ")
            )));
        }
        Ok(Proposal {
            template_hash: next.template_hash.clone(),
            in_service: current.template_hash.clone(),
            version: self.version.load(std::sync::atomic::Ordering::SeqCst),
        })
    }

    /// **Le second temps : mettre en service**, d'un seul geste ; ne peut plus
    /// échouer. L'hôte qui monte des réactions les arrête avant (arrêt
    /// attendu) et les remonte après, depuis [`Backend::prepared`].
    /// **Each entity or relation file changed is checked by the evolution rule** (1 December 2026): compared with what is
    /// in service, with its records' or links' count — counted, never assumed; one removed whose data remains is refused.
    fn check_declared_files(&self, old: &PreparedBackend, new: &PreparedBackend) -> Result<(), String> {
        let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        let count = |name: &str| cat.count(name).map(|n| n as u64).map_err(|e| format!("the records of « {name} » cannot be counted: {e}"));
        let links = |name: &str| cat.count_links(name).map(|n| n as u64).map_err(|e| format!("the links of « {name} » cannot be counted: {e}"));
        for name in old.manifest.entity_files.keys().chain(new.manifest.entity_files.keys()) {
            match (old.manifest.entities.get(name), new.manifest.entities.get(name)) {
                (Some(o), Some(n)) if serde_json::to_value(&o.config).ok() != serde_json::to_value(&n.config).ok() => {
                    crate::entity_evolution::check_evolution(name, &o.config, &n.config, count(name)?)?;
                }
                (Some(_), None) if count(name)? > 0 => return Err(format!("the entity « {name} » is removed while it has records")),
                _ => {}
            }
        }
        for name in old.manifest.relation_files.keys().chain(new.manifest.relation_files.keys()) {
            match (old.manifest.relations.get(name), new.manifest.relations.get(name)) {
                (Some(o), Some(n)) if serde_json::to_value(o).ok() != serde_json::to_value(n).ok() => {
                    crate::entity_evolution::check_relation_evolution(name, o, n, links(name)?)?;
                }
                (Some(_), None) if links(name)? > 0 => return Err(format!("the relation « {name} » is removed while it has links")),
                _ => {}
            }
        }
        Ok(())
    }

    /// The entities and relations of the agent's files registered in the catalog, additively, before the new version
    /// goes into service: a field added by hand is known at once. An entity is registered as the backend loaded it, its
    /// schema's fields with its config's (2 December 2026: its config alone took away a field only the schema gives).
    fn register_declared(&self, next: &PreparedBackend) -> Result<(), String> {
        let mut cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        for name in next.manifest.entity_files.keys() {
            if let Some(config) = next.entities.get(name) {
                cat.register_entity(name, config.clone()).map_err(|e| format!("rechargement refusé : l'entité « {name} » ne s'enregistre pas : {e}"))?;
            }
        }
        for name in next.manifest.relation_files.keys() {
            if let Some(r) = next.manifest.relations.get(name) {
                cat.register_relation_with(name, &r.def.from, &r.def.to, r.def.properties.clone().unwrap_or_default())
                    .map_err(|e| format!("rechargement refusé : la relation « {name} » ne s'enregistre pas : {e}"))?;
            }
        }
        Ok(())
    }

    pub fn apply_reload(&self, pending: PendingReload) -> Reloaded {
        let mut slot = self.prepared.write().unwrap_or_else(|e| e.into_inner());
        *slot = Arc::new(pending.next);
        let version = self
            .version
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst)
            + 1;
        drop(slot);
        Reloaded {
            version,
            removed_reactions: pending.removed_reactions,
        }
    }

    /// **Une adresse mène à un contrôleur, son résultat à une vue.** La
    /// requête devient les arguments de l'outil déclaré par la route (corps,
    /// requête, chemin), l'outil s'exécute comme pour l'agent — mêmes
    /// validateurs, même politique, une seule version des déclarations — et
    /// son résultat va à la vue. La page et le résultat sortent du même appel.
    pub fn route(&self, request: &crate::routes::RouteRequest) -> crate::routes::RouteResponse {
        use crate::routes::{arguments, RouteResponse};
        let prepared = self.prepared();
        let (tool, view, path) = match prepared.routes.find(&request.method, &request.path) {
            Ok((tool, view, path)) => (tool.to_string(), view.map(str::to_string), path),
            Err(refused) => return refused,
        };
        let args = match arguments(request, path, prepared.tool_schemas.get(&tool)) {
            Ok(args) => args,
            Err(refused) => return refused,
        };
        let mut response = match self.call_tool_on(&prepared, &tool, Value::Object(args.clone())) {
            Ok(response) => response,
            Err(error) => return RouteResponse::text(422, error),
        };
        harness_presentation(&mut response);
        let result = response["result"].clone();
        let (content_type, body) = match &view {
            Some(view) => {
                let context = json!({"result": result, "arguments": args, "response": response});
                match prepared.routes.render(view, &context) {
                    Ok(page) => ("text/html; charset=utf-8", page),
                    Err(error) => return RouteResponse::text(500, error),
                }
            }
            None => (
                "application/json",
                serde_json::to_string_pretty(&result).unwrap_or_default(),
            ),
        };
        RouteResponse {
            status: 200,
            content_type,
            body,
            result: Some(result),
        }
    }

    /// Library API shared by applications and future transports. No MCP dispatch.
    pub fn run_search_program(
        &self,
        program: &crate::dataflow::search_chain::SearchProgram,
    ) -> Result<Value, String> {
        let prepared = self.prepared();
        let plan = prepared.compile_search_program(program)?;
        let metadata = plan
            .metadata_nodes
            .iter()
            .map(|n| OutputPort {
                node: n.clone(),
                port: "meta".into(),
            })
            .collect::<Vec<_>>();
        let mut response = self.execute_plan(
            &prepared,
            (&plan.result_node, "results"),
            &plan.graph,
            &metadata,
            &NodeTypePolicy::only(SEARCH_NODES.iter().copied()),
            None,
        )?;
        response["graph_hash"] = json!(plan.graph.hash());
        response["candidate_bounded"] = json!(plan.candidate_bounded);
        response["diagnostics"] = json!(plan.diagnostics);
        Ok(response)
    }

    /// **Un appel dans une cellule** (marche 1 bis de la forme C) : la cellule
    /// de la session qui appelle, portée par les services de l'appel (`scope`)
    /// jusqu'aux nœuds, au lieu de la cellule du catalogue. `call` reste
    /// l'appel dans la cellule par défaut du catalogue.
    pub fn call_in(&self, cell: &crate::scope::Scope, name: &str, args: Value) -> Result<Value, String> {
        self.call_in_on(&self.prepared(), cell, name, args)
    }

    // Même version pour cellule, garde, harnais, graphe et présentation.
    // Un rechargement peut publier la suivante sans changer cet appel en vol.
    fn call_in_on(&self, prepared: &PreparedBackend, cell: &crate::scope::Scope, name: &str, args: Value) -> Result<Value, String> {
        // La cellule vit le temps de cet appel, dans ce fil : les services se
        // construisent ici, avant que le graphe ne parte sur d'autres fils.
        struct Remettre(Option<crate::scope::Scope>);
        impl Drop for Remettre {
            fn drop(&mut self) {
                CELL_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
            }
        }
        let avant = CELL_OF_CALL.with(|c| c.replace(Some(cell.clone())));
        let _remettre = Remettre(avant);
        // Les réactions de cette cellule écoutent avant que l'appel n'écrive.
        self.reactions_de_la_cellule_on(prepared, cell)?;
        self.call_on(prepared, name, args)
    }

    /// **Arrête un run en vol** de ce backend (C4), au nom de `by` : un appel
    /// d'outil, une réaction, un sous-graphe. Le run finit `requested`, et
    /// `RunFinished.cancelled_by` dit `by`. Un run qui n'est pas en vol est
    /// un refus nommé, et rien ne bouge.
    pub fn stop_run(&self, run: &str, by: &str) -> Result<(), String> {
        self.runs_in_flight.stop(run, by)
    }

    /// Les runs en vol de ce backend.
    pub fn runs_in_flight(&self) -> Vec<String> {
        self.runs_in_flight.runs()
    }

    /// Le registre des runs en vol de ce backend : une boucle d'agent (le chat
    /// de l'IDE) s'y inscrit par ce qui l'arrête.
    pub fn runs_in_flight_registry(&self) -> &crate::dataflow::RunsInFlight {
        &self.runs_in_flight
    }

    /// [`call_in`](Self::call_in) au nom de l'humain (l'IDE).
    pub fn call_in_humain(&self, cell: &crate::scope::Scope, name: &str, args: Value) -> Result<Value, String> {
        let _humain = AppelHumain::poser();
        self.call_in(cell, name, args)
    }

    /// **Un appel d'outil**, au nom de l'agent : sur un workspace à
    /// `task_writes`, un outil qui écrit les fichiers est refusé sur le
    /// principal — l'agent écrit dans une tâche. L'IDE appelle
    /// [`call_humain`](Self::call_humain).
    #[cfg(all(feature = "code", feature = "daemon"))]
    pub(crate) fn invoke_read(&self, authority: &crate::dataflow::invocation_nodes::InvocationAuthority,
        operation: &str, arguments: Value, cancel: crate::dataflow::node::CancelToken) -> Result<Value, String> {
        let prepared = self.prepared();
        self.invoke_read_on(&prepared, authority, operation, arguments, cancel)
    }

    #[cfg(all(feature = "code", feature = "daemon"))]
    fn invoke_read_on(&self, prepared: &PreparedBackend,
        authority: &crate::dataflow::invocation_nodes::InvocationAuthority,
        operation: &str, arguments: Value, cancel: crate::dataflow::node::CancelToken) -> Result<Value, String> {
        let tool = prepared.tools.get(operation).ok_or("opération cible non exposée")?;
        let attachment = &prepared.manifest.tools[operation];
        let policy = attachment.policy;
        if (policy.read_files && !authority.policy.read_files) || policy.write_files || policy.run_commands || policy.call_models || policy.attach_worktrees || policy.declare_tables {
            return Err("invocation refusée : capacités de lecture de l'appelant et de la cible incompatibles".into());
        }
        if !attachment.harness.before.is_empty() || !attachment.harness.after.is_empty() || !attachment.harness.on_accept.is_empty() {
            return Err("invocation refusée : effets du harnais cible non prouvés en lecture seule".into());
        }
        let mut resolved = arguments.as_object().ok_or("arguments cibles : objet attendu")?.clone();
        for key in attachment.bindings.keys() {
            if resolved.contains_key(key) { return Err(format!("cannot override binding {key}")); }
        }
        resolved.extend(attachment.bindings.clone());
        // `view` is the call's, not the tool's: the call reads it (`call_tool_on`), the instance never sees it.
        resolved.remove("view");
        let definition = tool.instantiate(&Value::Object(resolved)).map_err(|e| e.to_string())?;
        if !prepared.nodes.snapshot_safe(&definition) {
            return Err("invocation refusée : opération cible non prouvée en lecture seule (boucles comprises)".into());
        }
        if let Some(hook) = prepared.after_hooks.get(operation) {
            if !prepared.nodes.snapshot_safe(hook.template()) { return Err("invocation refusée : crochet cible non prouvé en lecture seule".into()); }
        }
        // **The cell from the read view**, without the catalog's lock (ticket « un appel d'outil attend derrière un
        // index sans le dire », 19 November 2026): an index holds that lock during its text phase. The lock only
        // before a view is published.
        let scope = match self.read_view.current() {
            Some(vue) => vue.scope.clone(),
            None => self.catalog.lock().map_err(|_| "catalogue cible indisponible")?.scope().clone(),
        };
        if scope != authority.scope { return Err("invocation refusée : domaines de l'appelant et de la cible différents".into()); }
        crate::dataflow::invocation_nodes::during_parent_cancel(cancel,
            || self.call_in_on(prepared, &authority.scope, operation, arguments))
    }

    /// How many times an edit of `nodes/` reloaded this backend by itself.
    pub fn automatic_reloads(&self) -> usize {
        self.auto_reloads.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// **The declared nodes follow their files** (Lucie, 21 November 2026: « que le code devienne un peu de la pâte à
    /// modeler »). Before a call, the `nodes/` folder is read for its files' names, sizes and modification times, no
    /// file opened; when it changed since the last call, the backend reloads, and the call runs on the new version. A
    /// refused reload keeps the version before, and says why in the journal; the same folder is not tried again until
    /// it changes once more.
    fn reload_if_nodes_changed(&self) {
        let dir = self.prepared().directory.join("nodes");
        let signature = nodes_signature(&dir);
        {
            let mut seen = self.nodes_seen.lock().unwrap_or_else(|p| p.into_inner());
            match seen.as_ref() {
                None => {
                    *seen = Some(signature);
                    return;
                }
                Some(s) if *s == signature => return,
                Some(_) => *seen = Some(signature),
            }
        }
        match self.reload() {
            Ok(_) => {
                self.auto_reloads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            Err(e) => eprintln!("[nodes] {} : {e}", dir.display()),
        }
    }

    pub fn call(&self, name: &str, args: Value) -> Result<Value, String> {
        self.reload_if_nodes_changed();
        self.call_on(&self.prepared(), name, args)
    }

    /// **A call made for an agent** (M7): as [`call`](Self::call), the rows it writes signed with `agent`'s key
    /// (`writes.author`); `None`, no author.
    pub fn call_as(&self, agent: Option<&str>, name: &str, args: Value) -> Result<Value, String> {
        as_agent(agent, || self.call(name, args))
    }

    fn call_on(&self, prepared: &PreparedBackend, name: &str, args: Value) -> Result<Value, String> {
        if !APPEL_HUMAIN.with(|h| h.get()) {
            self.refus_de_l_agent_hors_tache(prepared, name)?;
        }
        let mut response = self.call_tool_on(prepared, name, args)?;
        harness_presentation(&mut response);
        // **The version of the template the call ran on** (20 November 2026): its content hash and its reload number.
        // Only on the envelope of a call ({result, metadata…}): a tool that serves a bare object (a graph as JSON)
        // keeps it as it is.
        if let Some(o) = response.as_object_mut().filter(|o| o.contains_key("result")) {
            let version = self.version.load(std::sync::atomic::Ordering::SeqCst);
            let meta = o.entry("metadata").or_insert_with(|| json!({}));
            if let Some(m) = meta.as_object_mut() {
                m.insert("template".into(), json!({"hash": prepared.template_hash, "version": version}));
            }
        }
        Ok(response)
    }

    /// **Un appel d'outil au nom de l'humain** (l'IDE : l'édition de Lucie,
    /// B1) : `task_writes` ne vise que l'agent, l'humain écrit le principal
    /// tant que `read_only` ne l'interdit pas.
    pub fn call_humain(&self, name: &str, args: Value) -> Result<Value, String> {
        let _humain = AppelHumain::poser();
        self.call(name, args)
    }

    /// **Un appel discret** (8 novembre 2026, relecture d'everything declarative) : une
    /// lecture faite pour un rendu de la page (un symbole cité dans le chat), au nom
    /// de l'humain, dont le run ne se publie pas sur le bus du dépôt — rien au journal
    /// des runs, rien dans la barre ni dans le flux.
    pub fn call_discret(&self, name: &str, args: Value) -> Result<Value, String> {
        let _discret = AppelDiscret::poser();
        self.call_humain(name, args)
    }

    /// Le refus d'un outil d'écriture appelé par l'agent sur le principal
    /// d'un workspace à `task_writes` (une tâche, elle, a sa surcharge de
    /// workspace et écrit dans son worktree).
    fn refus_de_l_agent_hors_tache(&self, prepared: &PreparedBackend, name: &str) -> Result<(), String> {
        let task_writes = prepared.manifest.workspace.as_ref().is_some_and(|w| w.task_writes);
        let ecrit = prepared.manifest.tools.get(name).is_some_and(|t| t.policy.write_files);
        let dans_sa_vue = WRITABLE_VIEW.with(|c| c.borrow().is_some());
        if task_writes && ecrit && prepared.surcharges().workspace.is_none() && !dans_sa_vue {
            return Err(format!(
                "« {name} » écrit les fichiers, et sur ce backend l'agent n'écrit pas l'arbre principal (task_writes) : \
                 ouvrez une tâche (POST /ide/taches {{backend, nom}}) — sa branche agent/<nom>, relue puis fusionnée — \
                 et appelez « {name} » sur le backend de la tâche"
            ));
        }
        Ok(())
    }

    #[cfg(all(test, feature = "rag3db-native"))]
    fn call_tool(&self, name: &str, args: Value) -> Result<Value, String> {
        self.call_tool_on(&self.prepared(), name, args)
    }

    /// Un appel sur **une** version des déclarations, de bout en bout.
    /// **A call, then what its graphs prepared declared** (29 November 2026, `WriteTableNode`): the writings are
    /// declared by `declare_set` once the call has returned, all or nothing with its result — a call that fails
    /// declares nothing. The response says them (`pending`) and their commit (`declared`).
    fn call_tool_on(&self, prepared: &PreparedBackend, name: &str, args: Value) -> Result<Value, String> {
        let pending: crate::dataflow::table_node::PendingDeclarations = Default::default();
        let response = {
            struct Restore(Option<crate::dataflow::table_node::PendingDeclarations>);
            impl Drop for Restore {
                fn drop(&mut self) {
                    PENDING_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
                }
            }
            let _restore = Restore(PENDING_OF_CALL.with(|c| c.replace(Some(pending.clone()))));
            self.call_tool_on_its_graph(prepared, name, args)
        };
        let files = std::mem::take(&mut *pending.lock().unwrap_or_else(|p| p.into_inner()));
        let mut response = response?;
        if files.is_empty() {
            return Ok(response);
        }
        let said: Vec<Value> = files.iter().map(|f| json!({ "path": f.path, "reason": f.reason })).collect();
        let reason = files.iter().map(|f| f.reason.as_str()).collect::<Vec<_>>().join(" ; ");
        let set: Vec<(String, String)> = files.into_iter().map(|f| (f.path, f.text)).collect();
        let declared = self.declare_set(&set, &reason)?;
        if let Some(o) = response.as_object_mut() {
            o.insert("pending".into(), json!(said));
            o.insert("declared".into(), json!({ "commit": declared.commit, "paths": declared.paths }));
        }
        Ok(response)
    }

    fn call_tool_on_its_graph(
        &self,
        prepared: &PreparedBackend,
        name: &str,
        args: Value,
    ) -> Result<Value, String> {
        if prepared.manifest.graph_tool && name == GRAPH_TOOL {
            jsonschema::validator_for(&graph_tool_definition()["inputSchema"])
                .map_err(|e| e.to_string())?
                .validate(&args)
                .map_err(|e| schema_refusal(&e))?;
            return prepared.graph_json(&GraphTarget::from_args(&args)?);
        }
        if let Some(runs) = prepared.manifest.graph_runs.as_ref().filter(|_| name == VALIDATE_GRAPH) {
            jsonschema::validator_for(&validate_graph_definition()["inputSchema"])
                .map_err(|e| e.to_string())?
                .validate(&args)
                .map_err(|e| schema_refusal(&e))?;
            let request: SearchGraphRequest = serde_json::from_value(args).map_err(|e| e.to_string())?;
            let mut answer = prepared.validate_graph(runs, &request);
            // Its plan carries the arguments as given: bounded like a result.
            if let Some(plan) = answer.get_mut("plan") {
                *plan = crate::bounded_results::bound(plan.take(), &crate::dataflow::would_node::new_run());
            }
            return Ok(answer);
        }
        #[cfg(all(feature = "documents", feature = "code"))]
        if prepared.manifest.graph_runs.is_some() {
            let view: Option<fn(&crate::code_tools::RootPolicy, &Value) -> Result<Value, String>> = match &*name {
                crate::document_views::DESCRIBE => Some(crate::document_views::describe),
                crate::document_views::RANGE => Some(crate::document_views::range),
                crate::document_views::FIND => Some(crate::document_views::find),
                _ => None,
            };
            if let Some(view) = view {
                let def = crate::document_views::definitions().into_iter().find(|d| d["name"] == name).unwrap_or_default();
                jsonschema::validator_for(&def["inputSchema"]).map_err(|e| e.to_string())?.validate(&args).map_err(|e| schema_refusal(&e))?;
                return view(&prepared.file_access_policy(), &args).map_err(|e| format!("{name}: {e}"));
            }
        }
        if prepared.manifest.graph_runs.is_some() && name == READ_RESULT {
            jsonschema::validator_for(&read_result_definition()["inputSchema"])
                .map_err(|e| e.to_string())?
                .validate(&args)
                .map_err(|e| schema_refusal(&e))?;
            let at = |k: &str, d: u64| args[k].as_u64().unwrap_or(d) as usize;
            return crate::bounded_results::read_result(args["handle"].as_str().unwrap_or_default(), at("offset", 0), at("limit", crate::bounded_results::limits().read_default_items as u64));
        }
        if let Some(runs) = prepared.manifest.graph_runs.as_ref().filter(|_| name == RUN_GRAPH) {
            jsonschema::validator_for(&run_graph_definition()["inputSchema"])
                .map_err(|e| e.to_string())?
                .validate(&args)
                .map_err(|e| schema_refusal(&e))?;
            let request: RunGraphRequest = serde_json::from_value(args).map_err(|e| e.to_string())?;
            return self.run_graph_dry(prepared, runs, request);
        }
        if prepared.manifest.search_graphs && SEARCH_TOOLS.contains(&name) {
            let definition = search_tool_definitions()
                .into_iter()
                .find(|t| t["name"] == name)
                .unwrap();
            jsonschema::validator_for(&definition["inputSchema"])
                .map_err(|e| e.to_string())?
                .validate(&args)
                .map_err(|e| schema_refusal(&e))?;
            if name == "describe_backend" {
                return Ok(prepared.search_description());
            }
            let request: SearchGraphRequest =
                serde_json::from_value(args).map_err(|e| e.to_string())?;
            let (tool, def) = prepared.prepare_search(&request)?;
            if name == "validate_search" {
                return Ok(
                    json!({"valid":true,"read_only":true,"graph_hash":def.hash(),"plan":def,
                    "result":{"node":tool.result().0,"port":tool.result().1},
                    "validation":"structure, parameters, entities, relations and ports; no query executed"}),
                );
            }
            let mut response = self.execute_graph(
                prepared,
                &tool,
                &def,
                &request.metadata,
                &NodeTypePolicy::only(SEARCH_NODES.iter().copied()),
                Some(GraphTarget::Tool(name.to_string())),
            )?;
            response["graph_hash"] = json!(def.hash());
            return Ok(response);
        }
        let tool = prepared
            .tools
            .get(name)
            .ok_or_else(|| format!("unexposed tool {name}"))?;
        let attachment = &prepared.manifest.tools[name];
        if let Some(racine) = prepared.workspace_root() {
            if !racine.is_dir() {
                let touche_racine = attachment.policy.read_files
                    || attachment.policy.write_files
                    || attachment.policy.run_commands;
                if touche_racine {
                    return Err(format!(
                        "la racine du dépôt a disparu ({}) : rouvrez le backend sur une racine qui existe",
                        racine.display()
                    ));
                }
            }
        }
        let mut args = args
            .as_object()
            .ok_or("arguments must be an object")?
            .clone();
        // `view` est commun à tous les outils (page 28 d'arbre principal, l. 45) :
        // lu ici une fois, jamais un paramètre de graphe.
        // The view read: the call's, then the session's (`with_session_view`) for a tool that reads, then the
        // backend's. Its source is said in the answer (V1, page of 20 November 2026).
        let lit = !attachment.policy.write_files && !attachment.policy.run_commands;
        let (view, source) = match args.remove("view") {
            None | Some(Value::Null) => match SESSION_VIEW.with(|v| v.borrow().clone()).filter(|_| lit) {
                Some(v) => (Some(parse_view(&v).map_err(|e| format!("la vue par défaut de la session : {e}"))?), "session"),
                None => (None, "défaut"),
            },
            Some(v) => (Some(parse_view(&v)?), "appel"),
        };
        for key in args.keys() {
            if attachment.bindings.contains_key(key) {
                return Err(format!("cannot override binding {key}"));
            }
            if !tool.params().iter().any(|p| p.name == key.as_str()) {
                return Err(format!("unknown argument {key}"));
            }
        }
        let errors: Vec<Value> = prepared.tool_validators[name].iter_errors(&Value::Object(args.clone())).map(|e|json!({"code":"schema","path":e.instance_path().to_string(),"message":schema_refusal(&e)})).collect();
        if !errors.is_empty() {
            if attachment.harness.input_schema.is_none()
                && attachment.harness.before.is_empty()
                && attachment.harness.after.is_empty()
                && attachment.harness.on_accept.is_empty()
            {
                // The refusal names the field it is about (its path in the input), not only what is wrong with it
                // (22 November 2026: « "" is shorter than 1 character » left the caller guessing which field).
                let message = errors[0]["message"].as_str().unwrap_or("invalid input");
                return Err(match errors[0]["path"].as_str().filter(|p| !p.is_empty()) {
                    Some(path) => format!("{path}: {message}"),
                    None => message.to_string(),
                });
            }
            return Ok(
                json!({"validation":{"accepted":false,"errors":errors,"warnings":[]},"stage":"input_schema","executed":false}),
            );
        }
        let mut context = json!({"tool":name,"arguments":args,"result":null});
        let harness = &prepared.harnesses[name];
        let before = self.validate_hooks(prepared, &harness.before, &context);
        if !before.accepted {
            return Ok(json!({"validation":before,"stage":"before","executed":false}));
        }
        args.extend(attachment.bindings.clone());
        let args_for_hook = args.clone();
        let def = tool
            .instantiate(&Value::Object(args))
            .map_err(|e| e.to_string())?;
        // Un outil qui ne lit pas dans un instantané (il écrit, ou un de ses nœuds
        // n'est pas sûr sous instantané) ne lit pas la pile : `view` se refuse en
        // le nommant, avant toute exécution, au lieu d'être ignoré.
        if view.is_some() && !prepared.nodes.snapshot_safe(&def) {
            return Err(format!(
                "`view` : l'outil {name} ne lit pas sous une vue (il écrit, ou lit hors d'un instantané de lecture) ; appelez-le sans `view`"
            ));
        }
        // La politique **déclarée** de l'outil — vérifiée au chargement, elle
        // tient ici le runtime : la base déclarative, plus ce que l'outil a
        // déclaré (fichiers, commandes).
        let policy = prepared.with_scripted(crate::backend_code::allowed_nodes(&attachment.policy));
        // Le crochet qui veut les uuids des résultats les capture au passage
        // de l'outil, par un port de métadonnées de plus — jamais un
        // re-calcul.
        let mut metadata_ports = attachment.metadata.clone();
        if let Some(port) = attachment.after.as_ref().and_then(|h| h.results_port.as_ref()) {
            if !metadata_ports.iter().any(|p| p.node == port.node && p.port == port.port) {
                metadata_ports.push(port.clone());
            }
        }
        struct RestoreView(Option<crate::views::ViewRequest>);
        impl Drop for RestoreView {
            fn drop(&mut self) {
                CALL_VIEW.with(|v| *v.borrow_mut() = self.0.take());
                VIEW_READ.with(|v| *v.borrow_mut() = None);
            }
        }
        let previous = CALL_VIEW.with(|v| v.replace(view.clone()));
        VIEW_READ.with(|v| *v.borrow_mut() = None);
        let _restore = RestoreView(previous);
        // **A lagging index** (point 7 of Lucie's vision, 16 November 2026): a read
        // tool waits for it under `search.index_wait_s`, or answers at once and
        // says it is not ready. Before the graph, so that its snapshot sees the
        // catch-up; after the call's view is set, so that it waits for that view's layer only.
        // **The vectors too, for a search that reads them** (Lucie, 18 November 2026; page
        // `docs/recherche/19-11-2026/03-l-attente-des-recherches-sur-l-index.md`): a graph with a vector search, and a
        // call whose signals read the vectors. usages, outline, read_file, grep never wait for the vectors.
        let vectors = attachment.freshness
            && def.nodes.iter().any(|n| n.node_type == "VectorSearchNode")
            && self.call_reads_vectors(&args_for_hook);
        let index_state = if attachment.freshness { self.wait_for_a_lagging_index(prepared, vectors) } else { None };
        let mut response = self.execute_graph(prepared, tool, &def, &metadata_ports, &policy, Some(GraphTarget::Tool(name.to_string())))?;
        if view.is_some() {
            // La vue lue se dit dans la réponse ; un appel qui n'a pas posé de vue
            // (aucun instantané de lecture sur ce backend) ne rend rien de lu hors d'elle.
            let read = VIEW_READ.with(|v| v.borrow_mut().take()).ok_or_else(|| {
                format!("`view` : l'outil {name} n'a lu sous aucune vue (ce backend n'a pas d'instantané de lecture) ; la réponse n'est pas rendue")
            })?;
            response["view"] = read;
            response["view"]["source"] = json!(source);
        } else if lit {
            // Without a view, a reading tool reads the backend's layer, and says so.
            response["view"] = json!({ "layer": crate::generations::COUCHE_DU_BACKEND, "source": source });
        }
        context["result"] = response["result"].clone();
        let mut report = self.validate_hooks(prepared, &harness.after, &context);
        report.warnings.extend(before.warnings);
        if !report.accepted {
            response["validation"] = serde_json::to_value(report).unwrap();
            response["stage"] = json!("after");
            response["executed"] = json!(true);
            return Ok(response);
        }
        response["validation"] = serde_json::to_value(report).unwrap();
        let mut deliveries = Vec::new();
        for hook in &harness.on_accept {
            match self.call_hook(prepared, hook, &context) {
                Ok(value) => deliveries.push(value),
                Err(error) => {
                    response["delivery"] = json!({"ok":false,"error":error,"completed":deliveries});
                    return Ok(response);
                }
            }
        }
        response["delivery"] = json!({"ok":true,"results":deliveries});
        if attachment.after.is_some() {
            self.enrich_with_after_hook(prepared, name, &args_for_hook, &mut response);
        }
        if attachment.freshness {
            self.dire_la_fraicheur(&mut response);
        }
        // After the freshness line, which a text already headed by « > » would skip:
        // both lines are said.
        if let Some(state) = index_state {
            let line = not_ready_line(&state);
            response["index"] = state;
            for key in ["result", "presentation"] {
                if let Some(text) = response.get(key).and_then(Value::as_str) {
                    response[key] = Value::String(format!("> {line}\n{text}"));
                }
            }
        }
        Ok(response)
    }

    /// **The wait for a lagging index** of the call's cell, by the read view
    /// (never the catalog's mutex). `None`: the index is caught up, or caught
    /// up within the wait, and nothing is said. Otherwise the `index` field of
    /// the answer: `ready: false`, the estimate in seconds (`null` without an
    /// observed rate), the files still pending, and `waited_s` when it waited.
    ///
    /// **By view** (Lucie, 18 November 2026): the wait reads the lag of the layer the call reads — the layer
    /// of its `view`, else the backend's — and never waits for another layer. The other layers that lag are
    /// named (`other_views`), and then the answer says its own view is up to date (`ready: true`).
    /// The files noted in the layer of `key`: waited for under `search.index_wait_s` when the estimate fits in it,
    /// or said at once (`None` when the layer caught up within the wait).
    fn wait_for_noted_files(&self, prepared: &PreparedBackend, lag: &crate::catalog::retard::Lag, key: &crate::catalog::retard::LagKey) -> Option<Value> {
        let estimate = lag.estimate_of(key)?;
        let wait_s = prepared.manifest.search.as_ref().map_or_else(default_index_wait_s, |s| s.index_wait_s);
        let eta_s = estimate.eta_ms.map(|ms| ms.div_ceil(1000));
        if estimate.eta_ms.is_some_and(|ms| ms > wait_s * 1000) {
            return Some(json!({"ready": false, "eta_s": eta_s, "pending_files": estimate.pending_files}));
        }
        let start = std::time::Instant::now();
        if lag.wait_caught_up_of(key, start + std::time::Duration::from_secs(wait_s)) {
            return None;
        }
        let pending = lag.estimate_of(key).map_or(estimate.pending_files, |e| e.pending_files);
        Some(json!({"ready": false, "eta_s": eta_s, "pending_files": pending, "waited_s": start.elapsed().as_secs()}))
    }

    /// Whether a call reads the vectors: its `options.signals`, else the default signals of its `target` entity; never
    /// in `scan` mode.
    fn call_reads_vectors(&self, args: &serde_json::Map<String, Value>) -> bool {
        if args.get("mode").and_then(Value::as_str) == Some("scan") {
            return false;
        }
        match args.get("options").and_then(|o| o.get("signals")).filter(|v| !v.is_null()) {
            Some(asked) => serde_json::from_value::<crate::search::SearchSignals>(asked.clone()).is_ok_and(|s| s.vector()),
            None => {
                let target = args.get("target").and_then(Value::as_str);
                self.read_view
                    .current()
                    .and_then(|vue| target.and_then(|t| vue.entity_configs.get(t).map(|c| c.signals.vector())))
                    .unwrap_or(false)
            }
        }
    }

    /// **The vectors a view owes** (`Catalog::vectors_due_for_view`, by a try of the catalogue's lock, never a wait):
    /// `Err` the cause when no service will compute them; `Ok(None)` when the catalogue is held by a writer or the
    /// count failed (unknown); `Ok(Some((chunks, eta_s)))` otherwise, `eta_s` `None` without a known rate.
    fn vectors_owed(&self, vue: &crate::read_view::ReadView, layer: &str) -> Result<Option<(usize, Option<u64>, Option<&'static str>)>, String> {
        if let Some(e) = vue.search_services.get::<Arc<dyn crate::embedder::Embedder>>("embedder") {
            if e.is_absent() {
                return Err(format!("no embedding service ({})", crate::embedder::AVERTISSEMENT_EMBARQUEUR_ABSENT));
            }
        }
        let Ok(cat) = self.catalog.try_lock() else { return Ok(None) };
        let Ok(due) = cat.vectors_due_for_view(layer) else { return Ok(None) };
        let eta = if due.chunks == 0 {
            Some(0)
        } else {
            due.chars_per_s.filter(|r| *r > 0.0).map(|r| (due.chunks as f64 * due.mean_chars / r).ceil() as u64)
        };
        Ok(Some((due.chunks, eta, due.rate_from)))
    }

    /// **The wait of a search that reads the vectors**: the text and the vectors, each with its estimate. Beyond
    /// `search.index_wait_s` for either, the answer comes at once and says both (`text_eta_s`, `vectors_eta_s`);
    /// within it, the call waits for the text then the vectors, up to the setting. No embedding service: the vectors
    /// are not waited for and the cause is said (`vectors_unavailable`). `None`: nothing to say about the vectors
    /// (the text's own wait follows).
    fn wait_for_text_and_vectors(&self, prepared: &PreparedBackend, vue: &crate::read_view::ReadView, key: &crate::catalog::retard::LagKey) -> Option<Value> {
        let wait_s = prepared.manifest.search.as_ref().map_or_else(default_index_wait_s, |s| s.index_wait_s);
        let layer = key.layer.as_str();
        let owed = match self.vectors_owed(vue, layer) {
            Err(cause) => {
                let mut state = self.wait_for_noted_files(prepared, &vue.file_lag, key).unwrap_or_else(|| json!({"ready": true}));
                state["vectors_unavailable"] = json!(cause);
                return Some(state);
            }
            Ok(owed) => owed,
        };
        let text = vue.file_lag.estimate_of(key);
        let text_eta_s = match &text {
            None => Some(0),
            Some(e) => e.eta_ms.map(|ms| ms.div_ceil(1000)),
        };
        let pending = text.as_ref().map_or(0, |e| e.pending_files);
        let vectors_eta_s = owed.and_then(|(_, eta, _)| eta);
        let long = |eta: Option<u64>| eta.is_some_and(|s| s > wait_s);
        if long(text_eta_s) || long(vectors_eta_s) {
            let (chunks, rate_from) = owed.map_or((None, None), |(c, _, r)| (Some(c), r));
            return Some(json!({
                "ready": false,
                "eta_s": text_eta_s.zip(vectors_eta_s).map(|(t, v)| t.max(v)),
                "text_eta_s": text_eta_s,
                "vectors_eta_s": vectors_eta_s,
                "vectors_due": chunks,
                "vectors_rate_from": rate_from,
                "pending_files": pending,
            }));
        }
        let start = std::time::Instant::now();
        let deadline = start + std::time::Duration::from_secs(wait_s);
        let text_state = self.wait_for_noted_files(prepared, &vue.file_lag, key);
        if text_state.is_some() {
            return text_state;
        }
        loop {
            match self.vectors_owed(vue, layer) {
                Ok(Some((0, _, _))) => return None,
                Ok(_) if std::time::Instant::now() >= deadline => break,
                Ok(_) => std::thread::sleep(std::time::Duration::from_millis(200)),
                Err(_) => return None,
            }
        }
        let owed_now = self.vectors_owed(vue, layer).ok().flatten();
        Some(json!({
            "ready": false,
            "eta_s": owed_now.and_then(|(_, eta, _)| eta),
            "text_eta_s": 0,
            "vectors_eta_s": owed_now.and_then(|(_, eta, _)| eta),
            "vectors_due": owed_now.map(|(c, _, _)| c),
            "pending_files": 0,
            "waited_s": start.elapsed().as_secs(),
        }))
    }

    /// **The state of a view's index, now** (`POST /index_state`, the thin client's watch): what a read of `cell`
    /// under `view` would say, without waiting. `{"ready": true}` when its layer is caught up; otherwise the `index`
    /// field a read would carry (estimate, files pending, an index writing it).
    ///
    /// `vectors`: the watch was opened by a search that reads the vectors, which are then owed too.
    pub fn index_state_now(&self, cell: Option<&crate::scope::Scope>, view: Option<&Value>, vectors: bool) -> Result<Value, String> {
        use crate::catalog::retard::{LagKey, LayerId};
        let Some(vue) = self.read_view.current() else { return Ok(json!({"ready": true})) };
        let layer = match view.filter(|v| !v.is_null()) {
            Some(v) => LayerId(parse_view(v)?.layer),
            None => LayerId::backend(),
        };
        let key = LagKey { cell: cell.cloned().unwrap_or_else(|| vue.scope.clone()), layer: layer.clone() };
        if vue.file_lag.is_writing(&key) {
            let pending = vue.file_lag.summary_of(&key).map_or(0, |s| s.files);
            return Ok(json!({"ready": false, "indexing": true, "eta_s": null, "pending_files": pending}));
        }
        if let Some(e) = vue.file_lag.estimate_of(&key) {
            return Ok(json!({"ready": false, "eta_s": e.eta_ms.map(|ms| ms.div_ceil(1000)), "pending_files": e.pending_files}));
        }
        if vectors {
            match self.vectors_owed(&vue, layer.as_str()) {
                Ok(Some((0, _, _))) | Err(_) => {}
                Ok(Some((chunks, eta, _))) => return Ok(json!({"ready": false, "text_eta_s": 0, "vectors_eta_s": eta, "vectors_due": chunks})),
                Ok(None) => return Ok(json!({"ready": false, "text_eta_s": 0, "vectors_eta_s": null})),
            }
        }
        Ok(json!({"ready": true}))
    }

    fn wait_for_a_lagging_index(&self, prepared: &PreparedBackend, vectors: bool) -> Option<Value> {
        use crate::catalog::retard::{LagKey, LayerId};
        let vue = self.read_view.current()?;
        let cell = CELL_OF_CALL.with(|c| c.borrow().clone()).unwrap_or_else(|| vue.scope.clone());
        let layer = CALL_VIEW.with(|v| v.borrow().as_ref().map(|r| LayerId(r.layer.clone()))).unwrap_or_else(LayerId::backend);
        let key = LagKey { cell: cell.clone(), layer: layer.clone() };
        if vectors {
            if let Some(state) = self.wait_for_text_and_vectors(prepared, &vue, &key) {
                return Some(state);
            }
        }
        // **An index writes this view** (the view's state, `views::ViewState::indexing`, 18 November 2026): a full
        // index notes no file in the lag, and its length is unknown. The read answers at once and says so; before,
        // it kept silent for the whole index (46 s on rag3weaver/src, about 3 min on the whole repository).
        let own = if vue.file_lag.is_writing(&key) {
            let pending = vue.file_lag.summary_of(&key).map_or(0, |s| s.files);
            Some(json!({"ready": false, "indexing": true, "eta_s": null, "pending_files": pending}))
        } else {
            self.wait_for_noted_files(prepared, &vue.file_lag, &key)
        };
        let others: Vec<Value> = vue
            .file_lag
            .layers_behind(&cell)
            .into_iter()
            .filter(|(other, _)| *other != layer)
            .map(|(other, files)| json!({"layer": other.as_str(), "pending_files": files}))
            .collect();
        match (own, others.is_empty()) {
            (own, true) => own,
            (None, false) => Some(json!({"ready": true, "other_views": others})),
            (Some(mut own), false) => {
                own["other_views"] = json!(others);
                Some(own)
            }
        }
    }

    /// **La fraîcheur d'une réponse de lecture** (`ToolAttachment::freshness`) : le champ
    /// `freshness`, et la ligne en tête du texte rendu (le résultat en markdown, ou la
    /// présentation d'une recherche) quand le nœud ne l'y a pas déjà mise. Le catalogue se
    /// prend par un essai, jamais une attente : un écrivain qui le tient, et la réponse le dit
    /// (`writing`) sans retarder l'appel.
    fn dire_la_fraicheur(&self, response: &mut Value) {
        let cell = CELL_OF_CALL.with(|c| c.borrow().clone());
        // **Under the view of a worktree, the freshness says that worktree** (recherche's ticket of 21 November 2026):
        // its root, its commit, its branch and the view, read from git, without the catalog; the backend's noted tree is
        // the main one's, which misled. The view asked by the call (its name, `worktree:<path>`); the answer's
        // `view.layer` is the stack's id.
        let couche = CALL_VIEW.with(|v| v.borrow().as_ref().map(|r| r.layer.clone()));
        let de_la_vue = couche.as_deref().and_then(|c| c.strip_prefix("worktree:")).map(|racine| {
            let racine = std::path::Path::new(racine).canonicalize().unwrap_or_else(|_| PathBuf::from(racine));
            let git = |args: &[&str]| -> Option<String> {
                let out = std::process::Command::new("git").arg("-C").arg(&racine).args(args).output().ok()?;
                out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
            };
            json!({
                "root": racine.display().to_string(),
                "commit": git(&["rev-parse", "--short", "HEAD"]),
                "branch": git(&["rev-parse", "--abbrev-ref", "HEAD"]).filter(|b| !b.is_empty() && b != "HEAD"),
                "dirty": git(&["status", "--porcelain", "--untracked-files=no"]).is_some_and(|t| !t.is_empty()),
                "view": couche,
            })
        });
        // **The freshness line comes first, for every tool** (2 December 2026, one rule): `> {line}`, an empty line,
        // then the tool's own text, whose first line is its summary (list_files: its counts, the range shown, the next
        // offset). A page that shows a folded call shows the first line that does not start with « > »; a tool that
        // gives a summary gives it as its first line, and never starts it with « > ».
        let poser = |response: &mut Value, fraicheur: Value, ligne: &str| {
            response["freshness"] = fraicheur;
            for cle in ["result", "presentation"] {
                if let Some(texte) = response.get(cle).and_then(Value::as_str) {
                    if !texte.starts_with("> ") {
                        response[cle] = Value::String(format!("> {ligne}\n\n{texte}"));
                    }
                }
            }
        };
        let Ok(cat) = self.catalog.try_lock() else {
            // A writer holds the catalog: the answer says so without waiting; under a view, its worktree all the same.
            match de_la_vue {
                Some(mut vue) => {
                    vue["writing"] = json!(true);
                    let ligne = crate::catalog::indexed_tree_line_of(&vue, crate::catalog::retard::now_ms())
                        .map(|l| l.replace(", indexé à l'instant", ", catalogue en écriture"))
                        .unwrap_or_default();
                    poser(response, vue, &ligne);
                }
                None => response["freshness"] = json!({ "writing": true }),
            }
            return;
        };
        let cell = cell.unwrap_or_else(|| cat.scope().clone());
        let (Some(mut fraicheur), Some(mut ligne)) = (
            crate::dataflow::catalog_read::freshness_of(&cat, &cell),
            crate::dataflow::catalog_read::freshness_line(&cat, &cell),
        ) else {
            return;
        };
        let arbre = cat.indexed_tree(&cell);
        drop(cat);
        if let (Some(vue), Some(mut arbre)) = (de_la_vue, arbre) {
            let now = crate::catalog::retard::now_ms();
            let avant = crate::catalog::indexed_tree_line_of(&arbre, now);
            for cle in ["root", "commit", "branch", "dirty"] {
                arbre[cle] = vue[cle].clone();
                fraicheur[cle] = vue[cle].clone();
            }
            fraicheur["view"] = vue["view"].clone();
            if let (Some(avant), Some(apres)) = (avant, crate::catalog::indexed_tree_line_of(&arbre, now)) {
                ligne = ligne.replacen(&avant, &apres, 1);
            }
        }
        poser(response, fraicheur, &ligne);
    }

    /// **Le crochet après outil** : monte son graphe avec les mêmes arguments
    /// que l'outil (plus `threshold` s'il est déclaré), et ajoute sa section
    /// au rendu — ou se tait. Toute erreur se journalise et se tait aussi :
    /// le résultat de l'outil part toujours, entier, inchangé. Le journal du
    /// backend (stderr) rend le silence observable : déclenché / tu / en
    /// erreur — sans lui, le défaut sûr serait un défaut invisible.
    fn enrich_with_after_hook(
        &self,
        prepared: &PreparedBackend,
        tool_name: &str,
        args: &serde_json::Map<String, Value>,
        response: &mut Value,
    ) {
        let Some(hook) = prepared
            .manifest
            .tools
            .get(tool_name)
            .and_then(|a| a.after.as_ref())
        else {
            return;
        };
        let Some(graph) = prepared.after_hooks.get(tool_name) else {
            return;
        };
        if let Some(entite) = &hook.silent_unless_vectors_ready {
            let prets = self
                .catalog
                .try_lock()
                .ok()
                .and_then(|c| c.index_state_for(entite).ok())
                .is_some_and(|s| s.vectors == crate::catalog::Level::Ready);
            if !prets {
                eprintln!("[crochet {tool_name}] tu — les vecteurs de {entite} ne sont pas prêts{}", crate::host_log::caller_suffix());
                return;
            }
        }
        // Le crochet ne reçoit que ce que son gabarit déclare : les
        // arguments de l'outil qui l'intéressent, et le seuil s'il le
        // demande — `instantiate` refuse l'inconnu, à raison.
        let declares: std::collections::HashSet<&str> =
            graph.params().iter().map(|p| p.name.as_ref()).collect();
        let mut hargs: serde_json::Map<String, Value> = args
            .iter()
            .filter(|(k, _)| declares.contains(k.as_str()))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        if declares.contains("threshold") {
            if let Some(t) = hook.threshold {
                hargs.entry("threshold".to_string()).or_insert(json!(t));
            }
        }
        // Le chemin TEL QUE LA BASE L'INDEXE. Un crochet qui matche
        // l'égalité — l'impact d'un fichier — déclare `path_in_source`. Depuis
        // le 11 octobre 2026, `file_path` en base est relatif à la racine et
        // en « / » pour toute source (`workspace_path`) : c'est l'argument
        // `path` de l'outil, normalisé de la même façon. (Avant : racine +
        // chemin pour un arbre de travail, le chemin nu pour un instantané.)
        if declares.contains("path_in_source") {
            if let (Some(_), Some(Value::String(chemin))) =
                (prepared.manifest.workspace.as_ref(), args.get("path"))
            {
                hargs.insert("path_in_source".to_string(), json!(crate::workspace_path::slash(chemin)));
            }
        }
        if declares.contains("result_uuids") {
            if let Some(port) = &hook.results_port {
                let cle = format!("{}.{}", port.node, port.port);
                let uuids: Vec<String> = response["metadata"][&cle]
                    .as_array()
                    .map(|rs| {
                        rs.iter()
                            .filter_map(|r| r["uuid"].as_str())
                            .filter(|u| !u.starts_with("scan:"))
                            .map(str::to_string)
                            .collect()
                    })
                    .unwrap_or_default();
                hargs.insert("result_uuids".to_string(), json!(uuids));
                // La métadonnée empruntée pour le crochet ne reste dans la
                // réponse que si l'outil la déclarait lui-même.
                let declaree = prepared.manifest.tools.get(tool_name).is_some_and(|a| {
                    a.metadata
                        .iter()
                        .any(|p| p.node == port.node && p.port == port.port)
                });
                if !declaree {
                    response["metadata"].as_object_mut().map(|m| m.remove(&cle));
                }
            }
        }
        // **Un requis que l'appel ne porte pas tait le crochet** (8 novembre
        // 2026, essai 3 de c7 : « argument requis manquant : 'old' » quand le
        // modèle écrivait un fichier entier par edit_file). L'appel a pris une
        // autre forme de l'outil, que le crochet ne sait pas lire : rien à dire.
        if let Some(p) = graph.params().iter().find(|p| p.required && !hargs.contains_key(p.name.as_ref())) {
            eprintln!(
                "[crochet {tool_name}] tu — l'appel ne porte pas « {} », que le crochet exige (une autre forme de l'outil){}",
                p.name,
                crate::host_log::caller_suffix()
            );
            return;
        }
        // Un paramètre du gabarit absent des arguments garde son défaut.
        let outcome = graph
            .instantiate(&Value::Object(hargs))
            .map_err(|e| e.to_string())
            .and_then(|def| {
                self.execute_graph(
                    prepared,
                    graph,
                    &def,
                    &[],
                    &prepared.with_scripted(crate::backend_code::hook_nodes(&hook.policy)),
                    None,
                )
            });
        match outcome {
            Ok(hresp) => {
                let texte = hresp["result"].as_str().unwrap_or_default().trim().to_string();
                if texte.is_empty() {
                    eprintln!("[crochet {tool_name}] tu — rien à dire{}", crate::host_log::caller_suffix());
                    return;
                }
                // Un état de la porte read_catalog n'est pas un contenu :
                // une section d'appoint le tait — l'outil principal porte
                // déjà sa ligne d'état. Trois formes : le partiel (une ligne
                // en blockquote devant le résultat), l'occupé et le
                // jamais-indexé (leurs constantes).
                if texte.starts_with("> ")
                    || texte.starts_with(crate::dataflow::catalog_read::BUSY)
                    || texte.starts_with(crate::dataflow::catalog_read::NEVER_INDEXED)
                {
                    eprintln!("[crochet {tool_name}] tu — un état, pas un contenu{}", crate::host_log::caller_suffix());
                    return;
                }
                let lignes: Vec<&str> = texte.lines().collect();
                let coupees = lignes.len().saturating_sub(hook.max_lines);
                let mut section = lignes
                    .into_iter()
                    .take(hook.max_lines)
                    .collect::<Vec<_>>()
                    .join("\n");
                if coupees > 0 {
                    // Tronqué, et avoué — jamais une troncature muette.
                    section.push_str(&format!("\n_… et {coupees} lignes de plus._"));
                }
                eprintln!("[crochet {tool_name}] déclenché — {} lignes{}", hook.max_lines.min(texte.lines().count()), crate::host_log::caller_suffix());
                match response.get_mut("result") {
                    // Le rendu markdown gagne sa section à la suite.
                    Some(Value::String(r)) => {
                        r.push_str(&format!("\n\n### {}\n{}", hook.title, section));
                    }
                    // Un résultat structuré la porte à côté, sans le toucher.
                    _ => {
                        response["after"] = json!({"title": hook.title, "text": section});
                    }
                }
            }
            Err(e) => {
                eprintln!("[crochet {tool_name}] en erreur (l'outil répond quand même) : {e}{}", crate::host_log::caller_suffix());
            }
        }
    }
    fn call_hook(
        &self,
        prepared: &PreparedBackend,
        hook: &PreparedHook,
        context: &Value,
    ) -> Result<Value, String> {
        let mut context = context.clone();
        context["data"] = hook.data.clone();
        let def = hook
            .tool
            .instantiate(&json!({"context":context}))
            .map_err(|e| e.to_string())?;
        // Hook graphs compute over supplied facts. They cannot invoke shell or mutate the DB.
        let response = self.execute_graph(
            prepared,
            &hook.tool,
            &def,
            &[],
            &prepared.with_scripted(["RhaiNode", "ValidationRuleNode", "ValidationMergeNode"]),
            None,
        )?;
        Ok(response["result"].clone())
    }
    fn validate_hooks(
        &self,
        prepared: &PreparedBackend,
        hooks: &[PreparedHook],
        context: &Value,
    ) -> crate::harness::ValidationReport {
        use crate::harness::{ValidationIssue, ValidationReport};
        let mut combined = ValidationReport {
            accepted: true,
            errors: vec![],
            warnings: vec![],
        };
        for hook in hooks {
            match self
                .call_hook(prepared, hook, context)
                .and_then(ValidationReport::from_value)
            {
                Ok(report) => {
                    combined.warnings.extend(report.warnings);
                    combined.errors.extend(report.errors);
                    if !report.accepted {
                        combined.accepted = false;
                    }
                }
                Err(message) => {
                    combined.accepted = false;
                    combined.errors.push(ValidationIssue {
                        code: "hook_failed".into(),
                        path: "".into(),
                        message,
                        node: None,
                        params: Default::default(),
                    });
                }
            }
        }
        combined
    }
    /// **Les services d'un graphe de ce backend, en un seul endroit.** Le
    /// chemin des outils ([`Backend::execute_plan`]) et le montage des
    /// réactions ([`Backend::mount_reactions`]) donnent exactement les mêmes :
    /// sans ce partage, une réaction validée au chargement échouerait à
    /// l'exécution sur un service absent, et le manifeste aurait menti.
    ///
    /// `"events"` (lecture du bus, ce que demande `EventSourceNode`) n'est
    /// pas ici : le catalogue donne `"event_bus"`, par lequel on **publie**.
    /// C'est le montage qui ajoute le premier, parce que lui seul sait sur
    /// quel bus les curseurs ont été ouverts.
    /// **L'instantané d'un appel de lecture** (L6) : un graphe dont tous les
    /// nœuds ne font que lire ([`crate::dataflow::NodeRegistry::snapshot_safe`]),
    /// sur la cellule de la vue, lit dans une transaction READ ONLY d'une
    /// connexion du pool : toutes ses requêtes voient le même état, et un lot
    /// validé entre deux d'entre elles ne se voit pas à moitié. `"conn"`,
    /// `"texte_natif"` et la vue de l'appel passent sur cette connexion ; la
    /// garde tombe avec les services de l'appel, qui valide et rend la
    /// connexion. **Pool plein au-delà de l'attente : l'appel est refusé**, en
    /// le disant ; il ne lit jamais sans instantané (décision de Lucie, 14
    /// novembre 2026). Rend l'instantané de l'appel, pour que l'appelant sache
    /// s'il s'est rompu.
    fn poser_l_instantane(
        &self,
        prepared: &PreparedBackend,
        def: &GraphDefinition,
        services: &mut ServiceRegistry,
    ) -> Result<Option<Arc<crate::read_pool::Instantane>>, String> {
        if !prepared.nodes.snapshot_safe(def) {
            return Ok(None);
        }
        let Some(vue) = self.read_view.current() else { return Ok(None) };
        let cell = CELL_OF_CALL.with(|c| c.borrow().clone());
        if cell.as_ref().is_some_and(|c| *c != vue.scope) {
            return Ok(None);
        }
        let Some(pool) = vue.pool.clone() else { return Ok(None) };
        let Some(instantane) = pool.instantane(crate::read_pool::ATTENTE) else {
            return Err(crate::read_pool::refus_pool_plein(pool.occupation().1));
        };
        let conn = instantane.conn();
        let mut appel = vue.sur_connexion(conn.clone());
        // **La vue de l'appel** (`view`, 2b-C) : sa pile se charge dans cet
        // instantané, et compose la visibilité de la vue de l'appel. Une vue
        // inconnue se refuse ici, avant que le graphe ne lise.
        if let Some(requested) = CALL_VIEW.with(|v| v.borrow().clone()) {
            let settings = crate::views::view_settings(prepared.manifest.tracked.as_ref())?;
            let pile = load_call_view_stack(prepared, conn.as_ref(), vue.forme().dialect.as_ref(), &requested, &settings)?;
            let visibility = appel.generations.as_ref().ok_or_else(|| {
                "`view` : cette base n'a pas de générations (forme d'avant les versions de scope, à migrer)".to_string()
            })?;
            let tables = visibility.tables.clone();
            appel.generations = Some(visibility.with_stack(&pile));
            let top = pile.layers.first().ok_or("`view` : pile vide")?;
            // **L'écart avec le rang en attente** (c7, 16 novembre 2026) : tant que rien
            // ne publie de génération, une vue sans rang lit l'état de la bascule ; la
            // réponse dit le rang en attente, et s'il porte des lignes de cette couche.
            let pending_rows = rows_after_rank(conn.as_ref(), vue.forme().dialect.as_ref(), &tables, &top.layer, top.rank)?;
            let read = json!({"layer": top.layer, "rank": top.rank, "depth": pile.layers.len(), "pending": top.rank + 1, "pending_rows": pending_rows});
            VIEW_READ.with(|v| *v.borrow_mut() = Some(read));
        }
        services.register("conn", crate::dataflow::services::ConnService(conn.clone()));
        if vue.texte_natif {
            let natif: Arc<dyn crate::search_backend::SearchBackend> =
                Arc::new(crate::rag3db_search_backend::Rag3dbSearchBackend::new(conn));
            services.register("texte_natif", natif);
        }
        services.register(crate::read_view::READ_VIEW_SERVICE, Arc::new(crate::read_view::ReadViewCell::avec(appel)));
        let instantane = Arc::new(instantane);
        services.register(crate::read_pool::SERVICE, instantane.clone());
        Ok(Some(instantane))
    }

    fn build_services(&self, prepared: &PreparedBackend) -> ServiceRegistry {
        let mut services = ServiceRegistry::new();
        // La cellule de l'appel, si `call_in` l'a posée : ses index et sa
        // cellule remplacent ceux du catalogue pour les nœuds de cet appel.
        let cell = CELL_OF_CALL.with(|c| c.borrow().clone());
        let vue = self.read_view.current();
        match cell {
            // **La cellule de la vue** : ses services, sans le mutex, comme
            // un appel sans cellule — une session de l'hôte en porte une.
            Some(cell) if vue.as_ref().is_some_and(|v| v.scope == cell) => {
                services = ServiceRegistry::layered(vue.expect("la vue vient d'être lue").search_services.clone());
                services.register("scope", cell);
            }
            Some(cell) => {
                let mut cat = self.catalog.lock().unwrap();
                // Pas de repli sur la cellule du catalogue : ce serait chercher
                // ailleurs sans le dire. Les nœuds de recherche refuseront,
                // faute de leurs services.
                if let Err(e) = cat.register_search_services_in(&cell, &mut services) {
                    eprintln!("[backend] les services de recherche de la cellule {}/{} : {e}", cell.org, cell.project);
                }
                services.register("scope", cell);
            }
            // **Sans le mutex** (lot L2) : les services de recherche de la
            // vue, posés en parent. Le mutex seulement sans vue publiée.
            None => match vue {
                Some(vue) => services = ServiceRegistry::layered(vue.search_services.clone()),
                None => self.catalog.lock().unwrap().register_search_services(&mut services),
            },
        }
        services.register("catalog", self.catalog.clone());
        // The secrets' patterns (`writes.mask_secrets`): checked at load, so the fallback never serves.
        services.register(SECRETS_SERVICE, std::sync::Arc::new(prepared.manifest.secret_patterns().unwrap_or_default()));
        // The file boundary its manifest declares, or its default (1 December 2026).
        #[cfg(feature = "code")]
        services.register(crate::code_tools::FILE_ACCESS_SERVICE, std::sync::Arc::new(prepared.file_access_policy()));
        // The agent the call is made for, if the host said it (`as_agent`): `writes.author`.
        if let Some(agent) = AGENT_OF_CALL.with(|c| c.borrow().clone()) {
            services.register(AGENT_SERVICE, agent);
        }
        // The backend's folder, for its own tables (`ReadTableNode`, 29 November 2026): after the cell's branch, which
        // replaces the registry — before it, a call with a read view lost it.
        services.register(crate::dataflow::table_node::BACKEND_DIR_SERVICE, prepared.path(Path::new("")));
        // The writings this call's graphs prepare, declared at its end (`WriteTableNode`), after the cell's branch too.
        if let Some(p) = PENDING_OF_CALL.with(|c| c.borrow().clone()) {
            services.register(crate::dataflow::table_node::PENDING_DECLARATIONS_SERVICE, p);
        }
        // The task invocation, if the teammate set it (a background command of a task): as `GraphToolBox::call_with`.
        if let Some(qbox) = QUESTION_BOX_OF_CALL.with(|c| c.borrow().clone()) {
            services.register(crate::dataflow::ask_node::QUESTION_SERVICE, qbox);
        }
        // The agents the host lends the graphs of this call (`AgentTurnNode`, 30 November 2026).
        if let Some(adapters) = AGENT_ADAPTERS_OF_CALL.with(|c| c.borrow().clone()) {
            services.register(crate::dataflow::agent_turn_node::AGENT_ADAPTERS_SERVICE, adapters);
        }
        if let Some(inv) = INVOCATION_OF_CALL.with(|c| c.borrow().clone()) {
            services.register("tool_handle", inv.handle);
            services.register("agent_bus", inv.bus);
            services.register("agent_inbox", inv.inbox);
            services.register("run_scope", inv.scope);
        }
        services.register(crate::read_view::READ_VIEW_SERVICE, self.read_view.clone());
        // Le modèle d'embarquement déclaré : l'estimation et le reçu de
        // l'index le nomment, c'est celui qu'emploie l'index.
        services.register(crate::embedding_choice::DECLARED_MODEL_SERVICE, prepared.embed_source().model.clone());
        if let Some(decider) = &self.decider {
            services.register(crate::decider::DECIDER_SERVICE, decider.clone());
        }
        if let Some(llm) = &self.llm {
            services.register(crate::dataflow::LLM_SERVICE, llm.clone());
        }
        #[cfg(feature = "code")]
        if let Some(hote) = self.worktree_host.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            services.register(crate::dataflow::worktree_nodes::WORKTREE_HOST_SERVICE, hote);
        }
        if let Some(registry) = self.background.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            services.register(crate::dataflow::background::BACKGROUND_SERVICE, registry);
        }
        #[cfg(feature = "code")]
        if let Some(host) = self.invocation_host.lock().unwrap_or_else(|p| p.into_inner()).clone() {
            services.register(crate::dataflow::invocation_nodes::HOST_SERVICE, host);
        }
        // La surface de code déclarée : la source et la porte du manifeste,
        // montées comme sur le chemin agent — sans elles, les nœuds de code
        // refusent d'eux-mêmes.
        #[cfg(feature = "code")]
        {
            // **A view of a worktree reads that worktree** (tty's scenario 1, 21 November 2026, its point 3): under a
            // view `worktree:<path>`, the call's file source is that worktree's, built as the backend's (its
            // read-only, its index gate), not the backend's own root.
            // A writable view (the host posed it, see `with_writable_view`) is that worktree's, writable; the call's
            // view, when it names a worktree, goes first.
            let en_ecriture = WRITABLE_VIEW.with(|c| c.borrow().clone());
            let de_la_vue: Option<Arc<dyn crate::code_tools::FileSource>> = CALL_VIEW
                .with(|v| v.borrow().clone())
                .and_then(|r| r.layer.strip_prefix("worktree:").map(PathBuf::from))
                .or_else(|| en_ecriture.clone())
                .filter(|racine| racine.is_dir())
                .and_then(|racine| {
                    let mut w = prepared.manifest.workspace.clone()?;
                    if en_ecriture.as_ref() == Some(&racine) {
                        w.read_only = false;
                    }
                    w.root = racine;
                    crate::backend_code::build_source(&w, &prepared.directory, &prepared.manifest.name).ok()
                });
            if let Some(source) = de_la_vue.or_else(|| self.file_source.clone()) {
                services.register::<Arc<dyn crate::code_tools::FileSource>>(
                    crate::code_tools::FILE_SOURCE_SERVICE,
                    source,
                );
                if let Some(w) = &prepared.manifest.workspace {
                    services.register(
                        crate::generated::GENERATED_POLICY_SERVICE,
                        w.index_gate(),
                    );
                }
            }
            if let Some(garde) = &self.garde {
                services.register(crate::dataflow::run_nodes::GARDE_SERVICE, garde.clone());
                if let Some(w) = &prepared.manifest.workspace {
                    let racine_du_backend = if w.root.is_absolute() {
                        w.root.clone()
                    } else {
                        prepared.directory.join(&w.root)
                    };
                    let mut jetons = jetons_du_bac(prepared, &racine_du_backend);
                    // **Under a writable view, the commands run in its worktree** (ticket of 21 November 2026, « sous une
                    // vue, les commandes tournent dans le bac du backend »): the agent compiles and tests the tree it
                    // edits; the git of the shared repository is read from the backend's tree, as for a task.
                    let racine = WRITABLE_VIEW.with(|c| c.borrow().clone()).filter(|r| r.is_dir()).unwrap_or_else(|| racine_du_backend.clone());
                    // **Under a writable view, its own target** (ticket « sous une vue, cargo écrit le target partagé du
                    // dépôt »): `{repo_target}` is the target open_view noted for the view, `{task_dir}` a folder beside
                    // it; two views building at once no longer share the repository's target nor its lock.
                    if WRITABLE_VIEW.with(|c| c.borrow().is_some()) {
                        if let Some(cible) = WRITABLE_VIEW_TARGET.with(|c| c.borrow().clone()) {
                            jetons.task_dir = PathBuf::from(format!("{}-tache", cible.display()));
                            jetons.repo_target = cible;
                        }
                    }
                    if let Some(bac) = crate::backend_code::build_bac_a_sable(&w.sandbox, &racine, &jetons) {
                        // A root granted "read" is mounted read only, "write" read and write.
                        let bac = GRANTED_ROOTS.with(|c| {
                            c.borrow().iter().fold(bac, |b, (r, mode)| if mode == "write" { b.ecrire_en_plus(r.clone()) } else { b.lire_en_plus(r.clone()) })
                        });
                        // The outbound network the host sets for the call (the v1 defaults: open), else the manifest's.
                        let bac = match CALL_NETWORK.with(|c| c.get()) {
                            Some(reseau) => bac.avec_reseau(reseau),
                            None => bac,
                        };
                        let principale = prepared.surcharges.racine_principale.as_deref().unwrap_or(&racine_du_backend);
                        let bac = crate::backend_code::avec_lecture_git(bac, &racine, principale);
                        services.register(
                            crate::dataflow::run_nodes::BAC_A_SABLE_SERVICE,
                            std::sync::Arc::new(bac),
                        );
                    }
                }
            }
        }
        services.register("rhai_scripts", prepared.scripts.clone());
        // The declared hosts, never a caller's: an infra node refuses any other one before its guard.
        if let Some(infra) = &prepared.manifest.infra {
            services.register(crate::infra::INFRA_HOSTS_SERVICE, std::sync::Arc::new(infra.clone()));
        }
        services.register(
            "backend_relations",
            prepared.relation_defs.clone(),
        );
        // La politique d'écriture des relations (états permis), lue par les
        // nœuds qui posent des liens.
        services.register(
            crate::backend::RELATION_POLICIES_SERVICE,
            prepared.manifest.relations.clone(),
        );
        services.register("backend_mappings", prepared.mappings.clone());
        services.register(TEMPLATE_SERVICE, prepared.template_hash.clone());
        services.register(crate::dataflow::llm_nodes::PRESENTATIONS_SERVICE, prepared.presentations.clone());
        services.register("backend_validators", prepared.validators.clone());
        services.register(crate::fichiers_entite::SERVICE, prepared.miroirs.clone());
        services.register(
            "backend_write_policies",
            prepared
                .manifest
                .entities
                .iter()
                .map(|(k, v)| (k.clone(), v.writes.clone()))
                .collect::<HashMap<_, _>>(),
        );
        // **En vol** (C4), posé en dernier : une branche plus haut remplace le
        // registre par celui de la vue (une couche), et l'inscription s'y
        // perdait — l'arrêt depuis la page ne trouvait pas le run.
        services.register(crate::dataflow::RUNS_IN_FLIGHT_SERVICE, self.runs_in_flight.clone());
        // **The view the call asked for** (`view`, 2b-C), for the nodes: a search under an explicit
        // view never falls back on a scan of unmasked files, even before any index (Lucie, 18 November 2026).
        if let Some(requested) = CALL_VIEW.with(|v| v.borrow().clone()) {
            services.register(crate::views::REQUESTED_VIEW_SERVICE, requested);
        }
        services
    }
    /// **Sème les lignes déclarées par `seed`** qui manquent (voir
    /// [`BackendManifest::seed`]) et rend combien il en a posé. Chaque ligne
    /// passe par `EntityRecordNode` : d'abord `get` sur son identité, puis
    /// `put` si rien n'est là ; aucune autre sorte de nœud n'est permise.
    /// **Régénère tous les fichiers composés depuis la base** (à l'ouverture,
    /// lot M2c) : un arrêt brutal entre une écriture et sa réécriture laisse un
    /// fichier en retard ; c'est la base qui fait foi pour une vue. Rend combien
    /// ont été réécrits, et le dit.
    pub fn regenerer_les_fichiers_composes(&self) -> Result<usize, String> {
        let prepared = self.prepared();
        let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        let mut ecrits = 0;
        for m in prepared.miroirs.values().filter(|m| m.est_compose()) {
            ecrits += m.regenerer_tout(&cat)?;
        }
        if ecrits > 0 {
            eprintln!("[backend] {} : {ecrits} fichier(s) composé(s) régénéré(s) depuis la base", prepared.manifest.name);
        }
        Ok(ecrits)
    }

    /// **Reconstruit la base depuis les fichiers** (lot M3 de la mémoire,
    /// `docs/18-octobre-2026-memoire-longue/04-…` §5 et §5 bis). Une base neuve,
    /// ouverte sur les mêmes fichiers : chaque entité à fichier propre (la
    /// `Source`) est relue fichier par fichier ([`crate::fichiers_entite::Miroir::relire`])
    /// et chaque ligne posée par `EntityRecordNode` en **restauration** — dates
    /// et révision lues du fichier, uuid vérifié contre son identité. Une base
    /// qui porte autre chose que ses lignes semées est refusée, en le disant :
    /// une reconstruction ne fusionne pas.
    ///
    /// Rend, par entité : `restored`, `already_there` (une ligne semée à
    /// l'ouverture), `refused` (le fichier et la raison), `fields_not_carried`
    /// (ce que ses fichiers ne portent pas, donc ce qu'elle perdrait). Les
    /// entités à fichier composé sont dites (`composite`) : leurs fichiers sont
    /// des vues de la base, relus seulement quand la base est perdue (lot M3b).
    pub fn rebuild_from_files(&self) -> Result<Value, String> {
        let prepared = self.prepared();
        // Le dossier dit d'abord de quel schéma il parle : sans manifeste, ou
        // d'un autre gabarit, ou d'un format qu'aucune migration ne rejoint,
        // rien ne se reconstruit.
        if let Some(m) = prepared.miroirs.values().next() {
            match crate::fichiers_entite::lire_le_manifeste_du_dossier(&m.racine)? {
                None => {
                    return Err(format!(
                        "{} n'a pas de {} : rien ne dit de quel schéma ce dossier parle — rien n'est reconstruit",
                        m.racine.display(),
                        crate::fichiers_entite::MANIFESTE_DU_DOSSIER
                    ))
                }
                Some(lu) => m.format().juger_le_manifeste(&lu).map_err(|e| format!("{e} — rien n'est reconstruit"))?,
            }
        }
        {
            let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
            let mut pleines = Vec::new();
            let mut entites: Vec<&String> = prepared.manifest.entities.keys().collect();
            entites.sort();
            for e in entites {
                let n = cat.count(e).map_err(|e| e.to_string())?;
                let semees = prepared.manifest.seed.get(e).map(Vec::len).unwrap_or(0);
                if n > semees {
                    pleines.push(format!("{e} : {n} ligne(s), dont {semees} semée(s)"));
                }
            }
            if !pleines.is_empty() {
                return Err(format!(
                    "rebuild : la base n'est pas vide ({}) — une reconstruction part d'une base neuve ou perdue, \
                     elle ne fusionne pas",
                    pleines.join(" ; ")
                ));
            }
        }
        let policy = NodeTypePolicy::only(["EntityRecordNode"]);
        let mut rapport = serde_json::Map::new();
        let mut miroirs: Vec<(&String, &Arc<crate::fichiers_entite::Miroir>)> = prepared.miroirs.iter().collect();
        miroirs.sort_by(|a, b| a.0.cmp(b.0));
        // Les fichiers composés d'abord lus : leurs blocs machine portent des
        // lignes de plusieurs entités, posées après celles des fichiers propres.
        let mut du_bloc: BTreeMap<(String, String), crate::fichiers_entite::LigneDuBloc> = BTreeMap::new();
        let mut sans_bloc: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for (entite, m) in miroirs.iter().filter(|(_, m)| m.est_compose()) {
            for rel in m.lister()? {
                match m.lire(&rel).and_then(|t| m.relire_le_bloc(&t)) {
                    Ok(Some(lignes)) => {
                        for l in lignes {
                            du_bloc.entry((l.entity.clone(), l.uuid.clone())).or_insert(l);
                        }
                    }
                    Ok(None) => sans_bloc.entry((*entite).clone()).or_default().push(json!({"file": rel, "reason": "no machine block (written before M3b, or by hand): its rows cannot be read back"})),
                    Err(e) => sans_bloc.entry((*entite).clone()).or_default().push(json!({"file": rel, "reason": e})),
                }
            }
        }
        for (entite, m) in miroirs.iter().copied() {
            if m.est_compose() {
                continue;
            }
            let (mut restaurees, mut deja_la) = (0usize, 0usize);
            let mut refus = Vec::new();
            for rel in m.lister()? {
                let restaurer = || -> Result<(), String> {
                    let texte = m.lire(&rel)?;
                    let (uuid, champs) = m.relire(&texte)?;
                    let def = GraphDefinition {
                        nodes: vec![crate::dataflow::checkpoint::NodeDef {
                            name: "rebuild".into(),
                            node_type: "EntityRecordNode".into(),
                            config: json!({"entity": entite, "action": "restore", "record": champs, "uuid": uuid}),
                        }],
                        edges: vec![],
                    };
                    self.execute_plan_avec(&prepared, ("rebuild", "record"), &def, &[], &policy, None, true).map(|_| ())
                };
                match restaurer() {
                    Ok(()) => restaurees += 1,
                    Err(e) if e.contains("the row already exists") => deja_la += 1,
                    Err(e) => refus.push(json!({"file": rel, "reason": e})),
                }
            }
            rapport.insert(
                entite.clone(),
                json!({"restored": restaurees, "already_there": deja_la, "refused": refus, "fields_not_carried": m.champs_non_portes()}),
            );
        }
        // **Les lignes des blocs machine** (lot M3b), par entité, puis leurs liens.
        let mut par_entite: BTreeMap<String, (usize, usize, Vec<Value>)> = BTreeMap::new();
        for ((entite, uuid), l) in &du_bloc {
            let def = GraphDefinition {
                nodes: vec![crate::dataflow::checkpoint::NodeDef {
                    name: "rebuild".into(),
                    node_type: "EntityRecordNode".into(),
                    config: json!({"entity": entite, "action": "restore", "record": l.fields, "uuid": uuid}),
                }],
                edges: vec![],
            };
            let compte = par_entite.entry(entite.clone()).or_default();
            match self.execute_plan_avec(&prepared, ("rebuild", "record"), &def, &[], &policy, None, true) {
                Ok(_) => compte.0 += 1,
                Err(e) if e.contains("the row already exists") => compte.1 += 1,
                Err(e) => compte.2.push(json!({"uuid": uuid, "reason": e})),
            }
        }
        let mut poses = 0usize;
        let mut vers_absentes: BTreeMap<String, usize> = BTreeMap::new();
        let mut liens_refuses = Vec::new();
        {
            let mut cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
            let mut vus = std::collections::BTreeSet::new();
            for l in du_bloc.values() {
                for (relation, liens) in &l.links {
                    let Some(def) = cat.get_relation_def(relation).cloned() else {
                        liens_refuses.push(json!({"relation": relation, "reason": "relation not declared"}));
                        continue;
                    };
                    for lien in liens {
                        if !vus.insert((relation.clone(), l.uuid.clone(), lien.to.clone())) {
                            continue;
                        }
                        // Une cible qui n'est ni dans un fichier ni semée est
                        // perdue avec la base : comptée et dite, jamais devinée.
                        if cat.get(&def.to, &lien.to).map_err(|e| e.to_string())?.is_none() {
                            *vers_absentes.entry(def.to.clone()).or_default() += 1;
                            continue;
                        }
                        if cat.get(&l.entity, &l.uuid).map_err(|e| e.to_string())?.is_none() {
                            *vers_absentes.entry(l.entity.clone()).or_default() += 1;
                            continue;
                        }
                        let props: BTreeMap<String, crate::connection::CypherValue> =
                            serde_json::from_value(Value::Object(lien.props.clone())).map_err(|e| e.to_string())?;
                        match cat.link(relation, l.uuid.as_str(), lien.to.as_str(), props) {
                            Ok(_) => poses += 1,
                            Err(e) => liens_refuses.push(json!({"relation": relation, "from": l.uuid, "to": lien.to, "reason": e.to_string()})),
                        }
                    }
                }
            }
            cat.drain();
        }
        for (entite, refus) in &sans_bloc {
            let r = rapport.entry(entite.clone()).or_insert_with(|| json!({}));
            r["refused"] = json!(refus);
        }
        for (entite, (restaurees, deja_la, refus)) in par_entite {
            let r = rapport.entry(entite.clone()).or_insert_with(|| json!({"restored": 0, "already_there": 0, "refused": []}));
            r["restored"] = json!(r["restored"].as_u64().unwrap_or(0) as usize + restaurees);
            r["already_there"] = json!(r["already_there"].as_u64().unwrap_or(0) as usize + deja_la);
            let mut tous: Vec<Value> = r["refused"].as_array().cloned().unwrap_or_default();
            tous.extend(refus);
            r["refused"] = json!(tous);
            r["from_machine_blocks"] = json!(true);
        }
        for (entite, m) in miroirs.iter().filter(|(_, m)| m.est_compose()) {
            let r = rapport.entry((*entite).clone()).or_insert_with(|| json!({}));
            r["composite"] = json!(true);
            let _ = m;
        }
        rapport.insert(
            "links".into(),
            json!({"posed": poses, "to_absent_rows": vers_absentes, "refused": liens_refuses}),
        );
        Ok(Value::Object(rapport))
    }

    /// **Les lignes d'une entité**, par uuid : leurs champs, sans colonnes
    /// internes ni cellule — ce que comparent l'ouverture et la vérification.
    fn lignes_de(cat: &Catalog, entite: &str) -> Result<BTreeMap<String, serde_json::Map<String, Value>>, String> {
        crate::schema::validate_identifier(entite, "entity").map_err(|e| e.to_string())?;
        let uuids = cat.execute_raw(&format!("MATCH (n:`{entite}`) RETURN n._uuid")).map_err(|e| e.to_string())?;
        let mut out = BTreeMap::new();
        for row in &uuids.rows {
            let Some(u) = row.first().and_then(|v| v.as_str()) else { continue };
            let Some(ligne) = cat.get(entite, u).map_err(|e| e.to_string())? else { continue };
            let mut champs = serde_json::Map::new();
            for (k, v) in ligne {
                // Les vecteurs (`embedding…`) se recalculent : une base
                // reconstruite à blanc ne les a pas encore, et ils ne disent
                // rien de ce que les fichiers portent.
                if k.starts_with('_') || crate::scope::is_scope_column(&k) || crate::schema::is_builtin_column(&k) || matches!(v, crate::connection::CypherValue::Null) {
                    continue;
                }
                champs.insert(k, serde_json::to_value(v).map_err(|e| e.to_string())?);
            }
            out.insert(u.to_string(), champs);
        }
        Ok(out)
    }

    /// **Chaque fichier propre contre sa ligne, dans les deux sens** (lot M3c) :
    /// un fichier sans ligne, une ligne sans fichier, un fichier illisible, un
    /// champ porté par le fichier qui diffère de la base. Rend les écarts par
    /// entité et leur total. Les fichiers composés n'y sont pas : la base les
    /// régénère (§5 bis), elle fait foi.
    pub fn compare_files_to_base(&self) -> Result<(Value, usize), String> {
        let prepared = self.prepared();
        let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
        let mut par_entite = serde_json::Map::new();
        let mut total = 0usize;
        let mut miroirs: Vec<(&String, &Arc<crate::fichiers_entite::Miroir>)> = prepared.miroirs.iter().collect();
        miroirs.sort_by(|a, b| a.0.cmp(b.0));
        for (entite, m) in miroirs.into_iter().filter(|(_, m)| !m.est_compose()) {
            let lignes = Self::lignes_de(&cat, entite)?;
            let portes: Vec<&str> = m.decl.header.iter().map(String::as_str).chain(m.decl.body.as_deref()).collect();
            let mut ecarts = Vec::new();
            let mut vus = std::collections::BTreeSet::new();
            for rel in m.lister()? {
                let (uuid, champs) = match m.lire(&rel).and_then(|t| m.relire(&t)) {
                    Ok(x) => x,
                    Err(e) => {
                        ecarts.push(json!({"kind": "unreadable", "file": rel, "reason": e}));
                        continue;
                    }
                };
                vus.insert(uuid.clone());
                let Some(ligne) = lignes.get(&uuid) else {
                    ecarts.push(json!({"kind": "file_without_row", "file": rel, "uuid": uuid}));
                    continue;
                };
                for champ in &portes {
                    let (f, b) = (champs.get(*champ), ligne.get(*champ));
                    if f != b {
                        ecarts.push(json!({"kind": "field", "file": rel, "uuid": uuid, "field": champ, "file_value": f, "base_value": b}));
                    }
                }
            }
            for uuid in lignes.keys().filter(|u| !vus.contains(*u)) {
                ecarts.push(json!({"kind": "row_without_file", "uuid": uuid}));
            }
            total += ecarts.len();
            if !ecarts.is_empty() {
                par_entite.insert(entite.clone(), json!(ecarts));
            }
        }
        Ok((Value::Object(par_entite), total))
    }

    /// La comparaison de l'ouverture, gardée pour `index_state` : les fichiers
    /// composés régénérés depuis la base, et les écarts des fichiers propres.
    fn comparer_les_fichiers_a_l_ouverture(&self, regeneres: usize) {
        if self.prepared().miroirs.is_empty() {
            return;
        }
        // **Le manifeste du dossier d'abord** : un dossier qui parle d'un autre
        // schéma se dit, et son manifeste n'est pas réécrit par-dessus ; un
        // dossier qui a des fichiers sans manifeste se dit aussi.
        let dossier = self.juger_et_ecrire_le_manifeste_du_dossier();
        if let Some(e) = &dossier {
            eprintln!("[backend] {e}");
        }
        let mut etat = match self.compare_files_to_base() {
            Ok((par_entite, total)) => {
                if total > 0 {
                    eprintln!("[backend] dossier ≠ base : {total} écart(s) — index_state les nomme");
                }
                json!({"regenerated": regeneres, "gaps": total, "by_entity": par_entite})
            }
            Err(e) => json!({"regenerated": regeneres, "error": e}),
        };
        if let Some(e) = dossier {
            etat["manifest"] = json!(e);
        }
        *self.ecarts_des_fichiers.lock().unwrap_or_else(|e| e.into_inner()) = Some(etat);
    }

    /// Juge le manifeste du dossier contre ce gabarit et, s'il parle du même
    /// schéma (ou si le dossier est vide), le réécrit depuis le gabarit. Rend ce
    /// qui se dit quand il ne le réécrit pas.
    fn juger_et_ecrire_le_manifeste_du_dossier(&self) -> Option<String> {
        let prepared = self.prepared();
        let m = prepared.miroirs.values().next()?;
        let refus = match crate::fichiers_entite::lire_le_manifeste_du_dossier(&m.racine) {
            Ok(Some(lu)) => m.format().juger_le_manifeste(&lu).err(),
            Ok(None) if crate::fichiers_entite::a_des_fichiers(&m.racine) => Some(format!(
                "{} a des fichiers mais pas de {} : rien ne dit de quel schéma il parle",
                m.racine.display(),
                crate::fichiers_entite::MANIFESTE_DU_DOSSIER
            )),
            Ok(None) => None,
            Err(e) => Some(e),
        };
        if refus.is_some() {
            return refus;
        }
        crate::fichiers_entite::ecrire_le_manifeste_du_dossier(&m.racine, &self.manifeste_du_dossier()).err()
    }

    /// **Le manifeste du dossier**, depuis le gabarit : son nom et sa version,
    /// le format des fichiers, où chaque entité range les siens, les listes
    /// déclarées (`files_format.lists`, lues dans la base), les relations et
    /// leur sens, et l'instant.
    pub fn manifeste_du_dossier(&self) -> Value {
        let prepared = self.prepared();
        let mut entites = serde_json::Map::new();
        let mut miroirs: Vec<_> = prepared.miroirs.iter().collect();
        miroirs.sort_by(|a, b| a.0.cmp(b.0));
        for (e, m) in miroirs {
            entites.insert(
                e.clone(),
                json!({"dossier": m.decl.dir, "fichier": if m.est_compose() { "composé (vue de la base, avec son bloc machine)" } else { "propre (le fichier fait foi)" }}),
            );
        }
        let mut listes = serde_json::Map::new();
        {
            let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
            for (nom, cible) in &prepared.manifest.files_format.lists {
                let valeurs: Vec<Value> = cible
                    .split_once('.')
                    .filter(|(e, f)| {
                        crate::schema::validate_identifier(e, "entity").is_ok() && crate::schema::validate_identifier(f, "field").is_ok()
                    })
                    .and_then(|(e, f)| cat.execute_raw(&format!("MATCH (n:`{e}`) RETURN n.`{f}` ORDER BY n.`{f}`")).ok())
                    .map(|r| r.rows.iter().filter_map(|l| l.first().and_then(|v| v.as_str()).map(|v| json!(v))).collect())
                    .unwrap_or_default();
                listes.insert(nom.clone(), Value::Array(valeurs));
            }
        }
        let mut relations = serde_json::Map::new();
        let mut noms: Vec<&String> = prepared.manifest.relations.keys().collect();
        noms.sort();
        for nom in noms {
            let r = &prepared.manifest.relations[nom];
            relations.insert(
                nom.clone(),
                json!({"de": r.def.from, "vers": r.def.to,
                       "sens": r.description.clone().unwrap_or_else(|| format!("{} → {}", r.def.from, r.def.to))}),
            );
        }
        let ecrit = jiff::Timestamp::now().strftime("%Y-%m-%d %H:%M:%S UTC").to_string();
        json!({
            "gabarit": {"nom": prepared.manifest.name, "version": prepared.manifest.version},
            "format": prepared.manifest.files_format.version,
            "ecrit_le": ecrit,
            "entites": entites,
            "listes": listes,
            "relations": relations,
        })
    }

    /// **La vérification à blanc** (lot M3c, « memoire verifier ») : les
    /// dossiers copiés dans un répertoire temporaire, une base neuve à côté,
    /// ouverte sans réactions, reconstruite depuis la copie
    /// ([`Self::rebuild_from_files`]), puis comparée à la base vivante, entité
    /// par entité (les lignes, champ à champ) et relation par relation (les
    /// paires). Rien n'est écrit dans les vrais dossiers ni dans la vraie base.
    /// Une entité que les fichiers ne portent pas (ni fichier, ni bloc) rend
    /// ses lignes en `missing` : c'est ce qu'une base perdue perdrait.
    pub fn verify_files(&self) -> Result<Value, String> {
        let prepared = self.prepared();
        let Some(racine) = prepared.miroirs.values().next().map(|m| m.racine.clone()) else {
            return Ok(json!({"files": false, "ok": true}));
        };
        let tmp = RepertoireJetable::nouveau("verification")?;
        let copie = tmp.path().join("fichiers");
        copier_les_md(&racine, &copie)?;
        let surcharges = Surcharges {
            database: Some(tmp.path().join("verification.rag3db")),
            files_root: Some(copie),
            sans_reactions: true,
            ..prepared.surcharges.clone()
        };
        let p2 = PreparedBackend::load(&prepared.manifest_path)?.avec_surcharges(surcharges);
        let base = p2.path(&p2.manifest.database);
        let mut b2 = p2.open(base_de_verification(&base)?, None)?;
        let reconstruction = b2.rebuild_from_files();
        let mut entites = serde_json::Map::new();
        let mut relations = serde_json::Map::new();
        let mut ok = reconstruction.is_ok();
        if reconstruction.is_ok() {
            let vivante = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
            let refaite = b2.catalog.lock().unwrap_or_else(|e| e.into_inner());
            let mut noms: Vec<&String> = prepared.manifest.entities.keys().collect();
            noms.sort();
            for e in noms {
                let (a, b) = (Self::lignes_de(&vivante, e)?, Self::lignes_de(&refaite, e)?);
                let manquantes: Vec<&String> = a.keys().filter(|u| !b.contains_key(*u)).collect();
                let en_trop: Vec<&String> = b.keys().filter(|u| !a.contains_key(*u)).collect();
                let mut differentes = Vec::new();
                for (u, champs) in &a {
                    let Some(autres) = b.get(u) else { continue };
                    let cles: std::collections::BTreeSet<&String> = champs.keys().chain(autres.keys()).collect();
                    for k in cles {
                        if champs.get(k) != autres.get(k) {
                            differentes.push(json!({"uuid": u, "field": k, "live": champs.get(k), "rebuilt": autres.get(k)}));
                        }
                    }
                }
                ok &= manquantes.is_empty() && en_trop.is_empty() && differentes.is_empty();
                entites.insert(e.clone(), json!({"rows": a.len(), "missing": manquantes, "extra": en_trop, "differing": differentes}));
            }
            let mut rels: Vec<String> = vivante.relation_names();
            rels.sort();
            for r in rels {
                let Some(def) = vivante.get_relation_def(&r).cloned() else { continue };
                if !prepared.manifest.entities.contains_key(&def.from) || !prepared.manifest.entities.contains_key(&def.to) {
                    continue;
                }
                let q = format!("MATCH (a:`{}`)-[:`{r}`]->(b:`{}`) RETURN a._uuid, b._uuid", def.from, def.to);
                let paires = |c: &Catalog| -> Result<std::collections::BTreeSet<(String, String)>, String> {
                    Ok(c.execute_raw(&q)
                        .map_err(|e| e.to_string())?
                        .rows
                        .iter()
                        .filter_map(|l| Some((l.first()?.as_str()?.to_string(), l.get(1)?.as_str()?.to_string())))
                        .collect())
                };
                let (a, b) = (paires(&vivante)?, paires(&refaite)?);
                let manquantes: Vec<&(String, String)> = a.difference(&b).collect();
                let en_trop: Vec<&(String, String)> = b.difference(&a).collect();
                ok &= manquantes.is_empty() && en_trop.is_empty();
                relations.insert(r, json!({"pairs": a.len(), "missing": manquantes, "extra": en_trop}));
            }
        }
        let _ = b2.shutdown();
        Ok(json!({
            "ok": ok,
            "rebuild": reconstruction.unwrap_or_else(|e| json!({"error": e})),
            "entities": entites,
            "relations": relations,
        }))
    }

    pub fn seed(&self) -> Result<usize, String> {
        let prepared = self.prepared();
        if prepared.manifest.seed.is_empty() {
            return Ok(0);
        }
        let policy = NodeTypePolicy::only(["EntityRecordNode"]);
        let mut poses = 0;
        for (entity, rows) in &prepared.manifest.seed {
            if !prepared.manifest.entities.contains_key(entity) {
                return Err(format!(
                    "seed.{entity} : l'entité n'est pas déclarée dans `entities` — semez une entité du gabarit"
                ));
            }
            for (rang, row) in rows.iter().enumerate() {
                let nom = |row: &Value| -> String {
                    let identite: Vec<String> = prepared
                        .entities
                        .get(entity)
                        .and_then(|c| c.hashsafe.clone())
                        .unwrap_or_default()
                        .iter()
                        .map(|f| format!("{f}={}", row.get(f).map(Value::to_string).unwrap_or_else(|| "?".into())))
                        .collect();
                    format!("seed.{entity}[{rang}] ({})", identite.join(", "))
                };
                if !row.is_object() {
                    return Err(format!("{} : une ligne de seed est un objet, pas {row}", nom(row)));
                }
                let pas = |action: &str| -> Result<Value, String> {
                    let def = GraphDefinition {
                        nodes: vec![crate::dataflow::checkpoint::NodeDef {
                            name: "seed".into(),
                            node_type: "EntityRecordNode".into(),
                            config: json!({"entity": entity, "action": action, "record": row}),
                        }],
                        edges: vec![],
                    };
                    self.execute_plan(&prepared, ("seed", "record"), &def, &[], &policy, None)
                        .map(|r| r["result"].clone())
                        .map_err(|e| format!("{} : {e}", nom(row)))
                };
                if pas("get")?["data"].is_null() {
                    pas("put")?;
                    poses += 1;
                }
            }
        }
        if poses > 0 {
            eprintln!("[backend] {} : {poses} ligne(s) semée(s) par `seed`", prepared.manifest.name);
        }
        Ok(poses)
    }

    /// **A free graph played dry** (brick 10b, 30 November 2026): validated like `validate_graph`, then played with
    /// each node with an effect stood in for ([`crate::dataflow::would_node`]). The answer says the nodes played, what
    /// the others would have done, and the result when it did not depend on an effect.
    fn run_graph_dry(&self, prepared: &PreparedBackend, runs: &GraphRuns, request: RunGraphRequest) -> Result<Value, String> {
        // **A declared graph by its name, played once** (30 November 2026): its text and its bindings, under the same
        // bounds as a free graph; its trigger is neither wired nor activated.
        let (mermaid, arguments, named) = match (request.mermaid, request.graph) {
            (Some(_), Some(_)) => return Err("run_graph: give a graph by its « graph » name or by its « mermaid » text, not both".into()),
            (None, None) => return Err("run_graph: « graph » (a declared graph's name) or « mermaid » (your own graph) is expected".into()),
            (Some(m), None) => (m, request.arguments, None),
            (None, Some(name)) => {
                let (tool, bindings) = match (prepared.tools.get(&name), prepared.reactions.get(&name)) {
                    (Some(t), _) => (t, prepared.manifest.tools.get(&name).map(|a| a.bindings.clone()).unwrap_or_default()),
                    (None, Some(t)) => (t, prepared.manifest.reactions.get(&name).map(|a| a.bindings.clone()).unwrap_or_default()),
                    (None, None) => {
                        let mut known: Vec<&String> = prepared.tools.keys().chain(prepared.reactions.keys()).collect();
                        known.sort();
                        return Err(format!("run_graph: no graph « {name} » in this backend; its graphs are {}", known.iter().map(|k| k.as_str()).collect::<Vec<_>>().join(", ")));
                    }
                };
                let mut args = Value::Object(bindings);
                if let Some(given) = request.arguments.as_object() {
                    for (k, v) in given {
                        args[k] = v.clone();
                    }
                }
                (tool.to_mermaid(), args, Some(name))
            }
        };
        let search = SearchGraphRequest { mermaid, arguments, metadata: Vec::new() };
        let checked = prepared.validate_graph(runs, &search);
        if checked["valid"] != json!(true) {
            return Ok(checked);
        }
        let tool = GraphTool::from_mermaid(&search.mermaid).and_then(|t| t.bind(&prepared.nodes)).map_err(|e| e.to_string())?;
        let mut def = tool.instantiate(&search.arguments).map_err(|e| e.to_string())?;
        // Played once, a declared graph reads its events under a cursor of its own: its trigger's is not drained.
        if named.is_some() {
            let once = crate::dataflow::would_node::new_run();
            for node in def.nodes.iter_mut().filter(|n| n.node_type == "EventSourceNode") {
                let cursor = node.config["cursor"].as_str().unwrap_or("events").to_string();
                node.config["cursor"] = json!(format!("{cursor}@once-{once}"));
            }
        }
        let said_once = |mut answer: Value| {
            if let Some(name) = &named {
                answer["once"] = json!(true);
                answer["graph"] = json!(name);
            }
            answer
        };
        // **For real** (brick 10c, 30 November 2026): the graph as validated, under the declared node types and nothing
        // else; a refusal of a node is the run's error, its model calls counted like a dry run's.
        if !request.dry_run {
            use crate::dataflow::node_registry::DryRun;
            let model_nodes: Vec<String> = def.nodes.iter().filter(|n| prepared.nodes.dry_run(&n.node_type, &n.config) == Some(DryRun::Model)).map(|n| n.name.clone()).collect();
            let usage_ports: Vec<OutputPort> = model_nodes.iter().map(|n| OutputPort { node: n.clone(), port: "usage".into() }).collect();
            let response = self.execute_plan(prepared, tool.result(), &def, &usage_ports, &NodeTypePolicy::only(runs.nodes.iter().cloned()), None)?;
            // A declaration made: the backend reads its declarations again, for the next graph to know them (7e).
            let reloaded = if def.nodes.iter().any(|n| crate::dataflow::declare_nodes::Kind::of(&n.node_type).is_some()) {
                Some(self.reload().map(|_| json!(true)).unwrap_or_else(|e| json!({ "error": e })))
            } else {
                None
            };
            let run = response["run"].as_str().unwrap_or("graph").to_string();
            let mut answer = json!({"dry_run": false, "result": crate::bounded_results::bound(response.get("result").cloned().unwrap_or(Value::Null), &run),
                "models": self.model_calls(true, &model_nodes, &response["metadata"]), "run": response["run"]});
            if let Some(r) = reloaded {
                answer["reloaded"] = r;
            }
            return Ok(said_once(answer));
        }
        let run = crate::dataflow::would_node::new_run();
        let (plan, mut played, model_nodes) = prepared.dry_plan(&def, request.models, &run);
        let mut allowed = runs.nodes.clone();
        allowed.push(crate::dataflow::would_node::WOULD_NODE.to_string());
        // The usage of each model node played, read as a terminal port (10b2).
        let usage_ports: Vec<OutputPort> = model_nodes.iter().map(|n| OutputPort { node: n.clone(), port: "usage".into() }).collect();
        let outcome = self.execute_plan(prepared, tool.result(), &plan, &usage_ports, &NodeTypePolicy::only(allowed), None);
        // What the stand-ins received may be large too (the records an ingestion would write): bounded.
        let would: Vec<Value> = crate::dataflow::would_node::take_report(&run).into_iter().enumerate().map(|(i, w)| crate::bounded_results::bound(w, &format!("{run}/would/{i}"))).collect();
        played.sort();
        let mut answer = json!({"dry_run": true, "played": played, "would": would, "models": {"played": request.models, "calls": 0}});
        match outcome {
            Ok(response) => {
                answer["models"] = self.model_calls(request.models, &model_nodes, &response["metadata"]);
                answer["result"] = crate::bounded_results::bound(response.get("result").cloned().unwrap_or(Value::Null), &run);
            }
            // A result that waited for an effect is not given: said, not an error of the dry run.
            Err(e) => answer["not_played"] = json!(e),
        }
        Ok(said_once(answer))
    }

    /// **The model calls of a dry run, counted apart** (10b2, 30 November 2026): the calls, their tokens, and their
    /// cost at the shipped prices (`templates/prices.json`) for this backend's model — or the model said unpriced,
    /// never counted at zero. The calls themselves pass under the task's budget, like any call of the model.
    fn model_calls(&self, played: bool, model_nodes: &[String], metadata: &Value) -> Value {
        let (mut input, mut cached, mut output) = (0u64, 0u64, 0u64);
        let mut calls = 0;
        for n in model_nodes {
            let usage = &metadata[format!("{n}.usage")];
            if usage.is_object() {
                calls += 1;
                let prompt = usage["prompt_tokens"].as_u64().unwrap_or(0);
                let read = usage["cached_prompt_tokens"].as_u64().unwrap_or(0);
                input += prompt.saturating_sub(read);
                cached += read;
                output += usage["completion_tokens"].as_u64().unwrap_or(0);
            }
        }
        let tokens = crate::usage_ledger::Tokens { input, cache_write: 0, cache_read: cached, output };
        let mut answer = json!({"played": played, "calls": calls, "tokens": {"input": input, "cached": cached, "output": output}, "cost": null});
        if calls > 0 {
            let slug = self.llm.as_ref().map_or("llm", |l| l.name()).to_string();
            let prices = crate::usage_ledger::Prices::default_file();
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64);
            match prices.tariff(&slug, &crate::usage_ledger::utc_day(now)) {
                Some(tariff) => {
                    answer["cost"] = json!(tokens.cost(tariff, false));
                    answer["currency"] = json!(prices.currency);
                    answer["price"] = json!(format!("{slug}, at the shipped prices"));
                }
                None => answer["price"] = json!(format!("no shipped price for {slug}: its cost is not counted, never at zero")),
            }
        }
        answer
    }

    fn execute_graph(
        &self,
        prepared: &PreparedBackend,
        tool: &GraphTool,
        def: &GraphDefinition,
        metadata_ports: &[OutputPort],
        policy: &NodeTypePolicy,
        target: Option<GraphTarget>,
    ) -> Result<Value, String> {
        self.execute_plan(prepared, tool.result(), def, metadata_ports, policy, target)
    }
    /// `target` : ce que le run exécute, qu'il dit dans son `RunStarted`
    /// (l'outil appelé) ; `None` pour un graphe sans nom déclaré.
    fn execute_plan(
        &self,
        prepared: &PreparedBackend,
        result_port: (&str, &str),
        def: &GraphDefinition,
        metadata_ports: &[OutputPort],
        policy: &NodeTypePolicy,
        target: Option<GraphTarget>,
    ) -> Result<Value, String> {
        self.execute_plan_avec(prepared, result_port, def, metadata_ports, policy, target, false)
    }

    /// [`Self::execute_plan`], et, si `restauration`, le service qui permet
    /// l'action `restore` d'`EntityRecordNode` : la reconstruction depuis les
    /// fichiers seulement (lot M3), jamais un outil.
    ///
    /// **Un appel ne mêle jamais deux instantanés** (décision de Lucie, 14
    /// novembre 2026) : si l'instantané d'un appel s'est rompu (son ouverture
    /// refusée), l'appel recommence entier sous un neuf, au plus
    /// [`RENOUVELLEMENTS_MAX`] fois, et la réponse le dit (`instantane_renouvele`).
    #[allow(clippy::too_many_arguments)]
    fn execute_plan_avec(
        &self,
        prepared: &PreparedBackend,
        result_port: (&str, &str),
        def: &GraphDefinition,
        metadata_ports: &[OutputPort],
        policy: &NodeTypePolicy,
        target: Option<GraphTarget>,
        restauration: bool,
    ) -> Result<Value, String> {
        let mut renouvele = 0u32;
        loop {
            let mut instantane = None;
            let issue = self.execute_plan_une_fois(
                prepared, result_port, def, metadata_ports, policy, target.clone(), restauration, &mut instantane,
            );
            let rupture = instantane.as_ref().and_then(|i| i.rupture());
            drop(instantane);
            let Some((cause, a_rouvrir)) = rupture else {
                return issue.map(|mut reponse| {
                    if renouvele > 0 {
                        reponse["instantane_renouvele"] = json!(renouvele);
                    }
                    reponse
                });
            };
            // Une base à rouvrir romprait chaque essai : l'appel ne recommence pas.
            if a_rouvrir {
                return Err(format!(
                    "l'instantané de lecture de cet appel s'est rompu sur une base à rouvrir : la réponse n'est pas lue hors d'un instantané. Cause : {cause}"
                ));
            }
            if renouvele >= RENOUVELLEMENTS_MAX {
                return Err(format!(
                    "l'instantané de lecture de cet appel s'est rompu {} fois : la réponse n'est pas lue hors d'un instantané. Réessayez. Dernière cause : {cause}",
                    renouvele + 1
                ));
            }
            renouvele += 1;
        }
    }

    /// Un essai de [`Self::execute_plan_avec`] ; `instantane` reçoit celui de l'appel.
    #[allow(clippy::too_many_arguments)]
    fn execute_plan_une_fois(
        &self,
        prepared: &PreparedBackend,
        result_port: (&str, &str),
        def: &GraphDefinition,
        metadata_ports: &[OutputPort],
        policy: &NodeTypePolicy,
        target: Option<GraphTarget>,
        restauration: bool,
        instantane: &mut Option<Arc<crate::read_pool::Instantane>>,
    ) -> Result<Value, String> {
        let mut graph =
            build_definition(def, &prepared.nodes, policy).map_err(|e| e.to_string())?;
        // Des services neufs à chaque appel : les appels parallèles de l'hôte
        // (lot L5) ne partagent rien d'ici, et l'arrêt garde toutes les poignées.
        let mut services = self.build_services(prepared);
        #[cfg(feature = "code")]
        if let Some(GraphTarget::Tool(name)) = &target {
            if let Some(attachment) = prepared.manifest.tools.get(name) {
                let scope = services.get::<crate::scope::Scope>("scope").cloned()
                    .unwrap_or_else(|| self.catalog.lock().unwrap_or_else(|p| p.into_inner()).scope().clone());
                services.register(crate::dataflow::invocation_nodes::AUTHORITY_SERVICE,
                    crate::dataflow::invocation_nodes::InvocationAuthority {
                        manifest:prepared.manifest_path.clone(), policy:attachment.policy, scope
                    });
            }
        }
        if restauration {
            services.register(crate::backend_nodes::SERVICE_RESTAURATION, true);
        }
        *instantane = self.poser_l_instantane(prepared, def, &mut services)?;
        // **Le run se publie** (`RunStarted`, `NodeRun`, `RunFinished`) sur
        // `dataflow`, dans la cellule de l'appel : ce qu'un appel exécute se
        // voit (la trace, le DAG vivant de l'IDE). Sans `run_topic`, chaque
        // événement va à son sujet.
        //
        // Le bus vient de la vue, qui en porte un clone (le même `Arc`) : un
        // appel ne prend pas le mutex du catalogue pour publier, et une lecture
        // n'attend pas l'écrivain qui le tient (L4). Le mutex seulement sans vue.
        // Un appel discret publie sur un bus à lui, que personne ne suit.
        let bus = if APPEL_DISCRET.with(|d| d.get()) {
            crate::events::EventBus::new(64)
        } else {
            match self.read_view.current() {
                Some(vue) => match services.get::<crate::scope::Scope>("scope") {
                    Some(cell) => vue.event_bus.in_scope(cell),
                    None => vue.event_bus.in_scope(&vue.scope),
                },
                None => {
                    let cat = self.catalog.lock().unwrap_or_else(|e| e.into_inner());
                    match services.get::<crate::scope::Scope>("scope") {
                        Some(cell) => cat.event_bus_in(cell),
                        None => cat.event_bus(),
                    }
                }
            }
        };
        // The same bus in reading too, under the key `EventSourceNode` asks: a declared reaction played once by its name
        // reads its events (under a cursor of its own); a tool's policy never admits that node.
        services.register(crate::dataflow::trace_nodes::EVENTS_SERVICE, Arc::new(bus.clone()));
        services.register("event_bus", Arc::new(bus));
        let run = crate::events::new_run_id("graph");
        schedules_impl::note_run(&run);
        if let Some(target) = target {
            let role = match &target {
                GraphTarget::Tool(n) => prepared.manifest.tools.get(n).and_then(|a| a.role.clone()),
                _ => None,
            };
            services.register(crate::events::RUN_TARGET_SERVICE, crate::events::RunTarget { run: run.clone(), target, role });
        }
        // L'échéance de l'appel, s'il en porte une : une minuterie qui arrête ce
        // run par le registre des runs en vol, et se tait si le run finit avant.
        let _minuterie = DEADLINE_OF_CALL.with(|c| c.borrow().clone()).map(|d| {
            let (fini, attente) = std::sync::mpsc::channel::<()>();
            let (registre, run) = (self.runs_in_flight.clone(), run.clone());
            std::thread::spawn(move || {
                let reste = d.at.saturating_duration_since(std::time::Instant::now());
                if let Err(std::sync::mpsc::RecvTimeoutError::Timeout) = attente.recv_timeout(reste) {
                    d.fired.store(true, std::sync::atomic::Ordering::SeqCst);
                    let _ = registre.stop(&run, "deadline");
                }
            });
            fini
        });
        let runtime = DataflowRuntime::with_services(100, services);
        // **The stop of this run interrupts the statement its snapshot runs** on the engine (ticket
        // `2026-11-07-un-arret-ne-coupe-pas-une-requete-du-moteur-en-cours`): the snapshot's connection is this
        // call's alone, never the shared one; forgotten when the call returns.
        let _interruption = instantane.as_ref().map(|i| {
            let i = i.clone();
            runtime.cancel_handle().on_cancel(move || i.interrompre())
        });
        #[cfg(feature = "code")]
        crate::dataflow::invocation_nodes::with_parent_cancel(|cancel| {
            if let Some(cancel) = cancel {
                let handle = runtime.cancel_handle();
                cancel.on_cancel(move || handle.cancel_by("parent"));
            }
        });
        let depart = std::time::Instant::now();
        let output = runtime.execute_as(&mut graph, &run)?;
        let total_ms = depart.elapsed().as_millis() as u64;
        let read = |node: &str, port: &str| -> Result<Value, String> {
            let value = output
                .get(node, port)
                .ok_or_else(|| format!("output {node}.{port} absent; expose a terminal port"))?;
            let cp = port_value_to_checkpoint(value)?;
            match cp.data_json {
                Some(s) => serde_json::from_str(&s).map_err(|e| e.to_string()),
                None => Ok(Value::Null),
            }
        };
        let result = read(result_port.0, result_port.1)?;
        let mut metadata = serde_json::Map::new();
        for port in metadata_ports {
            metadata.insert(
                format!("{}.{}", port.node, port.port),
                read(&port.node, &port.port)?,
            );
        }
        // `run` : l'id du run de cet appel, pour que l'appelant (l'hôte) range ce
        // qu'il a rendu dans le journal du run (page 04 du 25 octobre 2026).
        if output.get(result_port.0, "metadata").is_some() {
            let terminal = read(result_port.0, "metadata")?;
            let fields = terminal.as_object().ok_or("les métadonnées terminales doivent être un objet")?;
            metadata.extend(fields.clone());
        }
        // **How long each node took, and the run** (23 November 2026): read by the bench and the IDE as they are.
        let mut timings: serde_json::Map<String, Value> =
            output.timings().iter().map(|(n, ms)| (n.clone(), json!(ms))).collect();
        timings.insert("total".into(), json!(total_ms));
        metadata.insert("timings_ms".into(), Value::Object(timings));
        let mut response = json!({"result":result,"metadata":metadata,"run":run});
        if result_port.1 == "results" && output.get(result_port.0, "text").is_some() {
            response["presentation"] = read(result_port.0, "text")?;
        }
        // **Ce que la page rend sous le tour** : le port `ui` du nœud du résultat, s'il en a
        // un (l'atelier : la carte de l'avancement d'un index). La boîte à outils de
        // l'agent l'ôte du texte du modèle (`backend_tools`).
        if output.get(result_port.0, "ui").is_some() {
            response["ui"] = read(result_port.0, "ui")?;
        }
        Ok(response)
    }
    /// **Le journal d'une conversation, écrit au fil de l'eau** (27 septembre
    /// 2026). L'hôte (pas l'agent : ce n'est pas un outil) envoie chaque
    /// événement dès qu'il arrive, avec l'instant où il est arrivé : `RunStarted`,
    /// `Message` — le format de [`crate::dataflow::trace_nodes::record_runs_and_messages`].
    /// Ils deviennent `Run`, `Message`, `Conversation`, `Participant` liés :
    /// cherchables comme le reste, et relisibles par un agent plus tard.
    /// **L'état de l'index**, et celui des dossiers d'entités (lot M3c) :
    /// `files` dit ce que la comparaison d'ouverture a trouvé, et
    /// « dossier ≠ base : N écarts » rejoint les avertissements.
    pub fn index_states(&self) -> Result<Value, String> {
        let mut etats = self.index_states_du_code()?;
        // Le plafond d'une requête embarquée, et d'où il vient.
        if let Some(o) = etats.as_object_mut() {
            let (valeur, source) = match self.prepared().embed_source().query_max_chars {
                Some(v) => (v, "déclaré"),
                None => (crate::search::DEFAULT_QUERY_MAX_CHARS, "défaut"),
            };
            o.insert("query_max_chars".into(), json!({"value": valeur, "source": source}));
        }
        // **La dernière maintenance nocturne du plein texte** : lue si le catalogue est libre (une
        // passe qui le tient ne fait pas attendre l'état).
        if let (Some(o), Ok(cat)) = (etats.as_object_mut(), self.catalog.try_lock()) {
            if let Some(note) = cat.derniere_maintenance_fts() {
                o.insert("fts_maintenance".into(), note);
            }
        }
        if let Some(fichiers) = self.ecarts_des_fichiers.lock().unwrap_or_else(|e| e.into_inner()).clone() {
            if let Some(o) = etats.as_object_mut() {
                let ecarts = fichiers["gaps"].as_u64().unwrap_or(0);
                let manifeste = fichiers["manifest"].as_str().map(|e| format!("dossier : {e}"));
                o.insert("files".into(), fichiers);
                let mut lignes = Vec::new();
                if ecarts > 0 {
                    lignes.push(format!("dossier ≠ base : {ecarts} écart(s) — files.by_entity les nomme"));
                }
                lignes.extend(manifeste);
                for ligne in lignes {
                    match o.get_mut("warnings").and_then(Value::as_array_mut) {
                        Some(a) => a.push(json!(ligne)),
                        None => {
                            o.insert("warnings".into(), json!([ligne]));
                        }
                    }
                }
            }
        }
        Ok(etats)
    }

    /// **L'état de l'index, par entité du schéma nommé** — pour la ligne de
    /// statut de l'application : ce qu'un harnais sait, il le dit lui-même
    /// plutôt que de compter sur le modèle pour le répéter (décision du
    /// 4 octobre, après les rejeux T1). Une indexation qui tient le verrou
    /// au-delà de l'attente d'une lecture rend `"busy": true`, avec ce qui se
    /// lit hors du catalogue (montres, reprise, embarquement, avertissements).
    fn index_states_du_code(&self) -> Result<Value, String> {
        #[cfg(not(feature = "code"))]
        {
            return Ok(json!({}));
        }
        #[cfg(feature = "code")]
        {
        let entites: &[&str] = match self
            .prepared()
            .manifest
            .workspace
            .as_ref()
            .and_then(|w| w.index.as_deref())
        {
            Some("code") => &[
                crate::code::FILE,
                crate::code::SCOPE,
                crate::code::LIBRARY,
                crate::code::SYMBOL,
            ],
            // Pas d'index de code déclaré : rien à rapporter, sauf un retard.
            _ => &[],
        };
        // **L'embarquement en cours, lu hors du verrou** que la passe tient : le
        // lot qui part (combien, le premier nommé, depuis quand), et les
        // morceaux laissés dus faute de réponse du service.
        let embarquement = crate::dataflow::index_nodes::embed_watch_of(&self.catalog).map(|w| {
            let now = w.now.lock().unwrap_or_else(|p| p.into_inner()).clone();
            let muets: Vec<String> = w.silent.lock().unwrap_or_else(|p| p.into_inner()).iter().map(|(_, nom)| nom.clone()).collect();
            let echecs = w.errors.lock().unwrap_or_else(|p| p.into_inner()).len();
            let mut v = json!({});
            if let Some(n) = now {
                let depuis = crate::catalog::retard::now_ms().saturating_sub(n.since_ms) / 1000;
                v["in_progress"] = json!({"chunks": n.chunks, "first": n.first, "since_s": depuis});
            }
            if !muets.is_empty() {
                v["silent"] = json!({"chunks": muets.len(), "named": muets.iter().take(10).collect::<Vec<_>>()});
            }
            if echecs > 0 {
                v["failed_passes"] = json!(echecs);
            }
            if let Some(etat) = w.provenance_state.lock().unwrap_or_else(|p| p.into_inner()).clone() {
                v["fallback"] = json!(etat);
            }
            // The repass of the analysis in progress (c7, 22 November 2026): how far, and that the answers read the
            // analysis of before.
            // Copied out of its lock first: the line below takes it again.
            let repasse = *w.analysis_repass.lock().unwrap_or_else(|p| p.into_inner());
            if let Some((passes, total)) = repasse {
                v["analysis_repass"] = json!({
                    "files_passed": passes,
                    "files_total": total,
                    "say": crate::dataflow::index_nodes::analysis_repass_line(&self.catalog),
                });
            }
            v
        }).filter(|v| v.as_object().is_some_and(|o| !o.is_empty()));
        // Ce que coûtent les montres, par phase : où passe le temps au repos.
        // Lu sur le backend, pas dans le catalogue : rendu même occupé.
        let montres: serde_json::Map<String, Value> = self
            .watches
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .map(|h| (h.name().to_string(), serde_json::to_value(h.stats()).unwrap_or_default()))
            .collect();
        // Une indexation entière en cours : combien de fichiers changés pendant
        // elle seront repris à sa fin. Hors du catalogue : rendu même occupé.
        let reprise = self
            .file_source
            .as_ref()
            .and_then(|s| crate::code_sync::pending_resume(s.as_ref()))
            .map(|n| json!({"indexing": true, "files": n}));
        // Les instantanés de lecture (L6) : les connexions ouvertes, le
        // plafond, et les appels passés sans (pool plein). Hors du catalogue.
        let lectures = self.read_view.current().and_then(|v| v.pool.clone()).map(|p| {
            let (ouvertes, plafond) = p.occupation();
            json!({"connections": ouvertes, "max": plafond, "refused_full": p.sans_instantane(), "broken_snapshots": p.rompus()})
        });
        // Un verrou court (la réindexation d'un fichier) s'attend ; seule une
        // tenue longue rend « busy ».
        let Some(cat) = crate::dataflow::catalog_read::lock_for_read(&self.catalog) else {
            let mut occupe = json!({"busy": true});
            if let Some(l) = &lectures {
                occupe["reads"] = l.clone();
            }
            if let Some(r) = reprise {
                occupe["resume"] = r;
            }
            if let Some(e) = embarquement {
                occupe["embedding"] = e;
            }
            if !montres.is_empty() {
                occupe["watches"] = Value::Object(montres);
            }
            // Les avertissements d'ouverture, même occupé.
            let avertissements = self.avertissements();
            if !avertissements.is_empty() {
                occupe["warnings"] = json!(avertissements);
            }
            return Ok(occupe);
        };
        let mut etats = serde_json::Map::new();
        // Hors d'un index, l'embarqueur dit lui-même son repli.
        let embarquement = match (embarquement, cat.embedder_provenance_state()) {
            (Some(mut e), Some(etat)) if e.get("fallback").is_none() => {
                e["fallback"] = json!(etat);
                Some(e)
            }
            (None, Some(etat)) => Some(json!({"fallback": etat})),
            (e, _) => e,
        };
        if let Some(e) = embarquement {
            etats.insert("embedding".to_string(), e);
        }
        let vides = cat.chunks_sans_texte_notes();
        if vides > 0 {
            etats.insert("chunks_without_text".to_string(), json!(vides));
        }
        let ambigues = cat.aretes_ambigues_notees();
        if ambigues > 0 {
            etats.insert("ambiguous_edges".to_string(), json!(ambigues));
        }
        // Les manifestes lus à la dernière synchronisation : d'où vient la provenance `dependency` /
        // `project` des noms importés (14 novembre 2026). Rien de deviné : les chemins sont dits.
        if let Some(m) = cat.manifestes_notes() {
            etats.insert("manifests_read".to_string(), json!(m.lus));
            // La limite admise (14 novembre 2026, ticket « relire les manifestes quand l'un d'eux change ») :
            // dite à côté, pas tue.
            etats.insert(
                "manifests_refresh".to_string(),
                json!("relus à chaque synchronisation de la source ; un manifeste édité seul n'est relu qu'à la synchronisation suivante"),
            );
        }
        for entite in entites {
            if let Ok(state) = cat.index_state_for(entite) {
                let mut v = serde_json::to_value(state).map_err(|e| e.to_string())?;
                // Les index de l'entité qui n'ont pas pu s'ouvrir ou se créer, et
                // pourquoi (19 octobre 2026) : jusque-là sur stderr seulement.
                let echecs = cat.index_failures_for(Some(entite));
                if !echecs.is_empty() {
                    v["failures"] = json!(echecs.iter().map(|(genre, raison)| json!({"index": genre, "reason": raison})).collect::<Vec<_>>());
                }
                etats.insert(entite.to_string(), v);
            }
        }
        // Le retard de l'index sur le disque : des fichiers changés pas encore
        // réindexés (la montre de fichiers).
        if let Some(lag) = cat.file_lag().summary_of(&crate::catalog::retard::LagKey::backend(cat.scope())) {
            etats.insert("lag".to_string(), json!({"files": lag.files, "since_ms": lag.since_ms}));
        }
        if let Some(r) = reprise {
            etats.insert("resume".to_string(), r);
        }
        // **Une indexation tourne** (c7, 8 novembre 2026 : pendant le premier index d'un
        // worktree, l'état des entités restait vide, et list_worktrees disait « 0/4 ») :
        // le compte, que la phrase de l'atelier dit « en cours ».
        let tournent = crate::dataflow::index_nodes::indexings_running(&self.catalog);
        if tournent > 0 {
            etats.insert("indexings".to_string(), json!(tournent));
        }
        if !montres.is_empty() {
            etats.insert("watches".to_string(), Value::Object(montres));
        }
        if let Some(l) = lectures {
            etats.insert("reads".to_string(), l);
        }
        // Les avertissements, à côté des entités (leurs noms commencent par
        // une majuscule, `warnings` ne peut pas en être une) : sans service
        // d'embarquement, et une base d'avant la règle des chemins relatifs
        // (au lieu de doublons silencieux à la prochaine synchro, qui refuse).
        let mut avertissements = self.avertissements();
        if !entites.is_empty() && crate::code_sync::avant_la_regle(&cat).unwrap_or(false) {
            avertissements.push(crate::code_sync::AVANT_LA_REGLE.to_string());
        }
        // **Les couches des dépôts** (les suivies, `crate::suivies`) : la racine dans sa nature, chaque
        // couche sur sa parente et son genre, les couches de travail, les flux ; sans déclaration, le
        // défaut (le worktree du backend et les tâches). Lu sans rien écrire.
        if !entites.is_empty() {
            let mut racines: Vec<std::path::PathBuf> = vec![self.prepared().directory.clone()];
            if let Some(w) = self.prepared().manifest.workspace.as_ref() {
                racines.push(if w.root.is_absolute() { w.root.clone() } else { self.prepared().directory.join(&w.root) });
            }
            let mut couches = Vec::new();
            let mut vus = std::collections::BTreeSet::new();
            for r in &racines {
                match crate::suivies::rapport_des_suivies(&cat, r, self.prepared().manifest.tracked.as_ref()) {
                    Ok(Some((rapport, avert))) => {
                        if vus.insert(rapport["repo"].to_string()) {
                            couches.push(rapport);
                            avertissements.extend(avert);
                        }
                    }
                    Ok(None) => {}
                    Err(e) => avertissements.push(format!("couches de {} : {e}", r.display())),
                }
            }
            if !couches.is_empty() {
                etats.insert("layers".to_string(), Value::Array(couches));
            }
        }
        // Une base de code de la forme d'avant les versions de scope : elle
        // sert comme avant, et se dit à migrer (lot 1a, décision de c7).
        match (entites.is_empty(), crate::code::scope_form(&cat).ok()) {
            (false, Some(crate::code::ScopeForm::SansVersions)) => avertissements.push(crate::code::SANS_VERSIONS.to_string()),
            // Une base à versions d'avant les générations (2a′) : elle se lit comme avant, et le dit.
            (false, Some(crate::code::ScopeForm::Versions)) if cat.dialect_arc().sait_les_generations() => {
                avertissements.push(crate::code::SANS_COUCHES.to_string())
            }
            _ => {}
        }
        // **La garde des comptes du dernier index** : documents contre
        // lignes, par entité ; un écart se dit aussi en avertissement.
        if let Some(Value::Object(comptes)) = cat.comptes_notes_du_plein_texte() {
            for (entite, c) in &comptes {
                if c["documents"] != c["rows"] {
                    // The age of the reading: a figure from an old index is said old, never as the present state.
                    let when = match c["measured_at_ms"].as_u64() {
                        Some(at) => format!("au relevé d'il y a {} min", crate::catalog::retard::now_ms().saturating_sub(at) / 60_000),
                        None => "au dernier index (relevé non daté)".to_string(),
                    };
                    let orphans = c["orphans"].as_u64().map(|n| format!(", dont {n} orphelin(s)")).unwrap_or_default();
                    avertissements.push(format!(
                        "plein texte de « {entite} » {when} : {} documents pour {} lignes{orphans} — des écritures ont été perdues",
                        c["documents"], c["rows"]
                    ));
                }
            }
            // **Une note « en cours » périmée** (c7, 8 novembre 2026 : code-essais-c7 disait
            // `text: running` depuis le 25 octobre, rebâtie depuis, rien ne tournait) : la
            // note d'avant un arrêt ne se recalcule qu'à l'index suivant. Sans indexation
            // vivante ni rebâti en cours (`text_percent`), des comptes complets disent prêt.
            if tournent == 0 {
                // Une entité sans compte noté (rien à indexer en plein texte, comme Library
                // d'un dépôt sans bibliothèque) ne tient pas non plus un « en cours ».
                for entite in entites.iter().copied() {
                    let c = comptes.get(entite);
                    let complet = c.is_none_or(|c| c["rows"].is_u64() && c["documents"] == c["rows"]);
                    // Une entité vide au dernier index (0 ligne, comme Library d'un dépôt sans
                    // bibliothèque) : rien n'y manque, « jamais » n'y est pas un retard.
                    let vide = c.is_some_and(|c| c["rows"] == 0);
                    if let Some(e) = etats.get_mut(entite) {
                        if complet && e["text"] == "running" && e["text_percent"].is_null() {
                            e["text"] = json!("ready");
                            e["text_stale_note"] = json!("la note « en cours » d'avant un arrêt, sans indexation vivante : prêt d'après les comptes du dernier index");
                        } else if vide && e["text"] == "never" {
                            e["text"] = json!("ready");
                            e["text_stale_note"] = json!("aucune ligne au dernier index : rien à indexer");
                        }
                    }
                }
            }
            etats.insert("fts_counts".into(), Value::Object(comptes));
        }
        // **The files the last index set aside, and their rule** (Lucie, 20 November 2026): a bundle, a minified
        // file, a build output — named, so that « why is this file not found » has its answer in the state.
        if let Some(Value::Object(ecartes)) = cat.fichiers_ecartes_notes() {
            if !ecartes.is_empty() {
                etats.insert("excluded_files".into(), Value::Object(ecartes));
            }
        }
        // **Un index vectoriel retiré se dit en clair** : la recherche dense
        // de cette entité ne répond pas tant qu'il manque, et ce n'est pas
        // « running 97 % » (hôte de Lucie, 25 octobre 2026). Ce qui reste à
        // embarquer, et qu'il revient dès que c'est soldé.
        for (table, _, index) in cat.index_vectoriels_retires().unwrap_or_default() {
            let reste = cat.vector_storage(&table).map(|s| cat.count_marqueur_manquant(&table, &s.marker)).unwrap_or(0);
            let indexee = table.strip_suffix("_Chunk").unwrap_or(&table).to_string();
            // L'entité que l'utilisateur voit : celle dont les recherches passent
            // par cet index (`Scope` pour `ScopeContent`, version de scope).
            let entite = cat
                .entity_configs()
                .iter()
                .find(|(_, c)| c.search_index.as_deref() == Some(indexee.as_str()))
                .map(|(nom, _)| nom.clone())
                .unwrap_or(indexee);
            if let Some(Value::Object(e)) = etats.get_mut(&entite) {
                e.insert("vector_index".into(), json!({ "dropped": index, "missing": reste }));
            }
            avertissements.push(format!(
                "index vectoriel `{index}` retiré le temps d'un rattrapage : {reste} morceau(x) de « {entite} » sans vecteur ; \
                 la recherche dense de « {entite} » ne répond pas avant son retour, dès la dette soldée (par la montre ou un index)"
            ));
        }
        if !avertissements.is_empty() {
            etats.insert("warnings".into(), json!(avertissements));
        }
        Ok(Value::Object(etats))
        }
    }

    pub fn journal(&self, events: &[Value]) -> Result<Value, String> {
        let mut cat = self.catalog.lock().map_err(|_| "catalog lock poisoned")?;
        crate::dataflow::trace_nodes::register_trace_schema(&mut cat).map_err(|e| e.to_string())?;
        let (mut runs, mut messages) = (0, 0);
        for event in events {
            // Chaque événement garde **son** instant : un lot ne les aplatit pas.
            let at_ms = event.get("at_ms").and_then(Value::as_i64).ok_or("journal event without at_ms")?;
            let (r, m) = crate::dataflow::trace_nodes::record_runs_and_messages(&mut cat, std::slice::from_ref(event), at_ms)?;
            runs += r;
            messages += m;
        }
        Ok(json!({"runs": runs, "messages": messages}))
    }

    /// Les messages d'un fil, dans l'ordre où ils sont arrivés (`at_ms`).
    pub fn journal_read(&self, conversation: &str, since_ms: i64) -> Result<Value, String> {
        // Par la vue de lecture, sans le mutex (lot L4) ; sinon le catalogue.
        let vue = self.read_view.current();
        let garde;
        let cat: &dyn crate::read_view::ReadCatalog = match &vue {
            Some(v) => &**v,
            None => {
                garde = self.catalog.lock().map_err(|_| "catalog lock poisoned")?;
                &garde
            }
        };
        if cat.entity_config(crate::dataflow::trace_nodes::MESSAGE_ENTITY).is_none() {
            return Ok(json!({"messages": []}));
        }
        use crate::dataflow::trace_nodes::{CONVERSATION_ENTITY, IN_CONVERSATION, MESSAGE_ENTITY};
        // La conversation par son uuid (son identifiant est son identité),
        // puis ses messages par un saut que dit le dialecte.
        let cle = std::collections::BTreeMap::from([("conversation_id".to_string(), crate::connection::CypherValue::String(conversation.to_string()))]);
        let uuid = cat.entity_uuid(CONVERSATION_ENTITY, &cle).map_err(|e| e.to_string())?;
        let mut saut = rag3weaver_ir::Hop::new(CONVERSATION_ENTITY, IN_CONVERSATION, MESSAGE_ENTITY, rag3weaver_ir::Direction::Incoming);
        saut.returns = ["at_ms", "at", "from", "to", "content"].map(|f| rag3weaver_ir::Column::Node(f.into())).to_vec();
        saut.filter = Some(rag3weaver_ir::Predicate::AtLeast { field: "at_ms".into(), param: "since".into() });
        saut.order_by = vec!["at_ms".into(), "seq".into()];
        let q = cat.dialect_arc().hop(&saut).map_err(|e| e.to_string())?;
        let rows = cat
            .execute_read_with_params(
                &q,
                &[
                    crate::dataflow::graph_walk::uuid_param(&[uuid]),
                    crate::connection::QueryParam::new("since", since_ms),
                ],
            )
            .map_err(|e| e.to_string())?;
        let messages: Vec<Value> = rows
            .rows
            .iter()
            .map(|r| {
                let v = |i: usize| r.get(i).map(|c| serde_json::to_value(c).unwrap_or(Value::Null)).unwrap_or(Value::Null);
                // La première colonne est l'uuid de la conversation.
                json!({"at_ms": v(1), "at": v(2), "from": v(3), "to": v(4), "content": v(5)})
            })
            .collect();
        Ok(json!({"messages": messages}))
    }

    /// La base doit-elle être rouverte ? Voir [`Catalog::must_reopen`] ; un
    /// hôte le demande après chaque requête.
    ///
    /// **Sans attendre l'écrivain** : un appel servi par la vue pendant que
    /// la montre tient le catalogue attendait ici, sa réponse prête, la fin
    /// de la tenue (sixième rejeu de codeparsers, 1 869 ms). Catalogue tenu,
    /// la raison se lit sur la connexion de la vue, qui partage l'état de
    /// réouverture de la base ; seul le compte des opérations en file manque
    /// alors à la phrase, et l'appel suivant la dit entière.
    pub fn must_reopen(&self) -> Option<String> {
        match self.catalog.try_lock() {
            Ok(cat) => cat.must_reopen(),
            Err(std::sync::TryLockError::Poisoned(p)) => p.into_inner().must_reopen(),
            Err(std::sync::TryLockError::WouldBlock) => self.read_view.current().and_then(|v| v.conn.must_reopen()),
        }
    }

    /// **Arrête ce backend : les réactions d'abord, le catalogue ensuite.**
    ///
    /// L'ordre n'est pas négociable, et il manquait au premier jet du montage
    /// (11 octobre 2026, trouvé en jouant la passe MCP) : une réaction qui
    /// finit d'écrire pendant que le catalogue se ferme écrirait dans un
    /// catalogue en train de partir. L'arrêt est ATTENDU, pas espéré par un
    /// `Drop`.
    ///
    /// Les erreurs des réactions arrêtées sont **dites** ici : leur réacteur
    /// est parti avec elles, et personne d'autre ne les relira.
    /// Une seule tentative est faite et son résultat conservé. Un succès est
    /// idempotent ; une erreur reste une erreur aux appels suivants et au Drop,
    /// sans nouvelle fermeture sous une réaction détachée. Après une erreur,
    /// le catalogue n'est pas garanti fermé.
    pub fn shutdown(&mut self) -> Result<(), String> {
        // Une seule tentative : les réacteurs figés ont été détachés et ne
        // peuvent plus être attendus par un nouvel appel. Conserver aussi
        // l'erreur, sinon le second appel annoncerait une fermeture fictive.
        if let Some(resultat) = &self.resultat_arret {
            return resultat.clone();
        }
        let resultat = self.arreter_une_fois();
        self.resultat_arret = Some(resultat.clone());
        resultat
    }

    fn arreter_une_fois(&mut self) -> Result<(), String> {
        self.stop_schedules();
        self.close_schedules();
        let mut figees = Vec::new();
        for erreur in self.stop_reactions() {
            eprintln!("[réaction] {erreur}");
            if erreur.starts_with(REACTION_FIGEE) {
                figees.push(erreur);
            }
        }
        // **Un réacteur figé tient peut-être le catalogue** (un verrou du moteur, une
        // ingestion à mi-chemin) : le fermer sous lui bloquerait l'arrêt à son tour, ou
        // pire. On ne le ferme pas ; ce qui est validé est dans le journal du moteur,
        // rejoué à la prochaine ouverture (ticket « l'arrêt de l'hôte attend sans
        // borne une réaction figée »).
        if !figees.is_empty() {
            return Err(format!(
                "{} réacteur(s) figé(s) — catalogue laissé ouvert, rejoué à la prochaine ouverture : {}",
                figees.len(),
                figees.join(" ; ")
            ));
        }
        // **Les fils de fond du catalogue s'arrêtent au prochain paquet**, et on
        // les attend avant de fermer la base : ses indexations (la relance
        // reprendra là, marche 0 de la forme C) et son rebâti du plein texte (il
        // reprendra à l'ouverture). Un fil de fond tient le catalogue paquet par
        // paquet, d'où l'arrêt avant le verrou. Un seul registre pour tous
        // (`catalog_threads`, 8 novembre 2026).
        let attendus = crate::catalog_threads::stop_and_join(&self.catalog);
        if attendus > 0 {
            eprintln!("[backend] {attendus} fil(s) de fond arrêté(s) au prochain paquet ; relancer index reprend là");
        }
        self.catalog
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .shutdown()
            .map_err(|e| e.to_string())
    }
}

/// **Un backend qu'on laisse tomber se ferme comme `shutdown()`** (8 novembre 2026,
/// ticket « un backend écrit encore dans son dossier après son Drop ») : ses
/// réactions attendues, ses fils de fond arrêtés au prochain paquet et attendus,
/// puis son catalogue fermé, vue de lecture comprise. Sans lui, un backend lâché
/// sans `shutdown()` (les tests, une erreur qui remonte) laissait ses réacteurs et
/// ses fils tenir le catalogue, qui se fermait plus tard sur un autre fil, quand
/// son dossier n'était peut-être plus là : des TempDir à moitié effacés, une
/// fermeture du plein texte en erreur, un SIGSEGV à la sortie. Une réaction figée
/// se dit ici comme à `shutdown()`, et le catalogue reste alors ouvert. Le
/// résultat de l'unique tentative est conservé : un arrêt échoué est encore
/// dit au Drop, jamais remplacé par un succès.
impl Drop for Backend {
    fn drop(&mut self) {
        if let Err(e) = self.shutdown() {
            eprintln!("[backend] arrêt au Drop : {e}");
        }
    }
}

/// The declared schedules of a backend: the tick, the execution, the thread of a library.
#[path = "backend_schedules.rs"]
mod schedules_impl;
pub use schedules_impl::SCHEDULE_TICK;

/// Le début du message d'un réacteur qui ne s'arrête pas dans le délai.
pub const REACTION_FIGEE: &str = "réaction figée";

/// Le délai d'arrêt d'un réacteur : `RAG3WEAVER_STOP_WAIT_S` secondes, 30 par défaut.
fn reaction_stop_wait() -> std::time::Duration {
    let s = std::env::var("RAG3WEAVER_STOP_WAIT_S").ok().and_then(|v| v.parse::<u64>().ok()).unwrap_or(30);
    std::time::Duration::from_secs(s)
}

fn payload_schema(
    schema: &Value,
    entity: &BackendEntity,
    view: &PayloadView,
) -> Result<Value, String> {
    let mut result = schema.clone();
    let props = result
        .get_mut("properties")
        .and_then(Value::as_object_mut)
        .ok_or("input payload views require root object properties")?;
    let generated: Vec<&String> = [
        &entity.writes.created_at,
        &entity.writes.updated_at,
        &entity.writes.revision,
    ]
    .into_iter()
    .flatten()
    .chain(
        entity
            .writes
            .transition_dates
            .iter()
            .map(|t| &t.timestamp_field),
    )
    .collect();
    let identity = entity.config.hashsafe.as_ref().ok_or("identity missing")?;
    props.retain(|key, _| match view {
        PayloadView::Identity => identity.contains(key),
        PayloadView::Editable => !generated.contains(&key),
    });
    let names: Vec<String> = props.keys().cloned().collect();
    if let Some(required) = result.get_mut("required").and_then(Value::as_array_mut) {
        required.retain(|v| v.as_str().is_some_and(|k| names.iter().any(|n| n == k)));
    }
    result["additionalProperties"] = json!(false);
    // Entity-local $refs must resolve inside this payload even when embedded in a tool schema.
    fn inline_refs(value: &mut Value, root: &Value, depth: usize) -> Result<(), String> {
        if depth > 32 {
            return Err("payload schema reference nesting too deep".into());
        }
        if let Some(reference) = value.get("$ref").and_then(Value::as_str).map(str::to_owned) {
            let pointer = reference
                .strip_prefix('#')
                .ok_or("only local schema references supported")?;
            let resolved = root
                .pointer(pointer)
                .ok_or("unresolved payload schema reference")?
                .clone();
            let mut siblings = value.as_object().cloned().unwrap_or_default();
            siblings.remove("$ref");
            *value = if siblings.is_empty() {
                resolved
            } else {
                json!({"allOf":[resolved,siblings]})
            };
        }
        match value {
            Value::Object(map) => {
                for child in map.values_mut() {
                    inline_refs(child, root, depth + 1)?;
                }
            }
            Value::Array(items) => {
                for child in items {
                    inline_refs(child, root, depth + 1)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    result.as_object_mut().unwrap().remove("$defs");
    inline_refs(&mut result, schema, 0)?;
    Ok(result)
}

/// **A slow read, for the tests only**: one statement on the call's read snapshot (service `conn`), a sum computed on
/// four billion rows (about 20 s alone). The witness of the stop of a call through the host's path (ticket
/// `2026-11-07-un-arret-ne-coupe-pas-une-requete-du-moteur-en-cours`): no node of the product runs a slow or arbitrary
/// statement on the snapshot.
#[cfg(test)]
pub(crate) mod lecture_lente {
    use crate::dataflow::node::{Node, NodeContext};
    use crate::dataflow::node_registry::{NodeFactory, NodeSchema};
    use crate::dataflow::port::{PortDef, PortType, PortValue};

    pub const STATEMENT: &str = "UNWIND range(1, 40000) AS x UNWIND range(1, 100000) AS y RETURN sum(x * y % 13)";

    pub struct SlowReadNodeFactory;

    impl NodeFactory for SlowReadNodeFactory {
        fn node_type(&self) -> &'static str {
            "SlowReadNode"
        }
        fn schema(&self) -> NodeSchema {
            NodeSchema {
                node_type: "SlowReadNode".into(),
                description: "Tests only: a long sum on the call's read snapshot".into(),
                inputs: vec![],
                outputs: vec![PortDef::value("result", PortType::Map, false)],
                config_params: vec![],
            }
        }
        fn create(&self, name: &str, _config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
            Ok(Box::new(SlowReadNode(name.to_string())))
        }
        fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
            true
        }
    }

    struct SlowReadNode(String);

    impl Node for SlowReadNode {
        fn name(&self) -> &str {
            &self.0
        }
        fn node_type(&self) -> &'static str {
            "SlowReadNode"
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("result", PortType::Map, false)]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            let conn = ctx
                .service::<crate::dataflow::services::ConnService>("conn")
                .ok_or("SlowReadNode: no 'conn' service (the call has no read snapshot)")?
                .0
                .clone();
            let r = conn.execute(STATEMENT).map_err(|e| e.to_string())?;
            ctx.set_output("result", PortValue::new(serde_json::json!({"rows": r.rows.len()})));
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    /// **L'extension se cherche d'abord à côté de la lib réellement chargée**
    /// (lot 3e du magasin), puis à côté de `RAG3DB_LIBRARY_DIR`, puis dans
    /// l'arbre ; un même dossier n'est cherché qu'une fois.
    /// **Un champ inconnu dit quel binaire le lit** : le refus de serde garde le champ, et
    /// nomme le commit de ce binaire avec la raison probable (un manifeste plus récent).
    #[test]
    fn an_unknown_manifest_field_names_this_binary() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path().join("backend.json");
        std::fs::write(&p, r#"{"version": 1, "name": "x", "database": "x.rag3db", "un_champ_de_demain": true}"#).unwrap();
        let e = PreparedBackend::load(&p).err().expect("refusé");
        assert!(e.contains("un_champ_de_demain") && e.contains("ce binaire (commit ") && e.contains("binaire plus récent"), "{e}");
    }

    #[test]
    fn the_vector_extension_is_looked_up_next_to_the_loaded_lib_first() {
        let c = super::vector_extension_candidates(
            "vector",
            Some(Path::new("/magasin/rag3db-build-L")),
            Some("/arbre".into()),
            Some("/magasin/rag3db-build-A".into()),
            Some(PathBuf::from("/bin-dir")),
        );
        assert_eq!(c[0], PathBuf::from("/magasin/rag3db-build-L/libvector.rag3db_extension"));
        assert_eq!(c[1], PathBuf::from("/magasin/rag3db-build-A/libvector.rag3db_extension"));
        assert_eq!(c[2], PathBuf::from("/arbre/extension/vector/build/libvector.rag3db_extension"));
        assert_eq!(c[3], PathBuf::from("/bin-dir/libvector.rag3db_extension"));
        let sans_lib = super::vector_extension_candidates("vector", None, Some("/arbre".into()), None, None);
        assert_eq!(sans_lib[0], PathBuf::from("/arbre/extension/vector/build/libvector.rag3db_extension"));
        let meme = super::vector_extension_candidates("vector", Some(Path::new("/m/L")), None, Some("/m/L".into()), None);
        assert_eq!(meme.iter().filter(|p| p.starts_with("/m/L")).count(), 1, "{meme:?}");
    }

    /// Une extension factice qui porte (ou non) un identifiant de bâti, comme
    /// la chaîne que rend sa fonction `build_id`.
    fn extension_factice(dir: &Path, id: Option<&str>) -> PathBuf {
        std::fs::create_dir_all(dir).unwrap();
        let p = dir.join("libvector.rag3db_extension");
        let mut octets = b"\x7fELF factice\0".to_vec();
        if let Some(id) = id {
            octets.extend_from_slice(id.as_bytes());
            octets.push(0);
        }
        std::fs::write(&p, octets).unwrap();
        p
    }

    /// **L'identifiant décide** (lot 3e) : sans aucune variable, l'extension à
    /// côté de la lib chargée ; `RAG3DB_LIBRARY_DIR` sur un autre bâti ne la
    /// supplante pas ; une extension d'un autre bâti est passée quand elle est
    /// cherchée, refusée quand elle est forcée, et le refus nomme les deux.
    #[test]
    fn an_extension_of_another_build_is_passed_when_searched_and_refused_when_forced() {
        use crate::build_check::{tests::elf, LIB_SECTION};
        let d = tempfile::tempdir().unwrap();
        let (l, x) = ("rag3db-build-L", "rag3db-build-X");
        let dossier_l = d.path().join("lib-L");
        std::fs::create_dir_all(&dossier_l).unwrap();
        let lib = elf(&dossier_l, "librag3db.so", LIB_SECTION, Some(l));
        let bonne = extension_factice(&dossier_l, Some(l));
        let autre = extension_factice(&d.path().join("autre"), Some(x));
        let nom = Path::new("vector");
        let resoudre = |declare: &Path, lib: &Path, lib_dir: Option<&Path>| {
            super::resolve_vector_extension(declare, d.path(), Some(lib), None, lib_dir.map(|p| p.as_os_str().to_owned()), None)
        };

        assert_eq!(resoudre(nom, &lib, None).unwrap(), bonne, "sans aucune variable : à côté de la lib chargée");
        assert_eq!(resoudre(nom, &lib, Some(&d.path().join("autre"))).unwrap(), bonne, "la lib chargée passe avant la variable");

        let seule = d.path().join("lib-seule");
        std::fs::create_dir_all(&seule).unwrap();
        let lib_seule = elf(&seule, "librag3db.so", LIB_SECTION, Some(l));
        let err = resoudre(nom, &lib_seule, Some(&d.path().join("autre"))).unwrap_err();
        assert!(err.contains(l) && err.contains(x) && err.contains("écartées"), "{err}");

        let err = resoudre(Path::new("autre/libvector.rag3db_extension"), &lib, None).unwrap_err();
        assert!(err.contains("refusée") && err.contains(l) && err.contains(x), "{err}");
        assert_eq!(resoudre(Path::new("lib-L/libvector.rag3db_extension"), &lib, None).unwrap(), bonne);

        let sans_id = extension_factice(&d.path().join("ancienne"), None);
        assert_eq!(resoudre(Path::new("ancienne/libvector.rag3db_extension"), &lib, None).unwrap(), sans_id, "sans identifiant : le moteur dira");
        assert_eq!(crate::build_check::extension_build_id(&autre).unwrap().as_deref(), Some(x));
    }

    /// **De bout en bout, sans aucune variable** (lot 3e) : la lib que ce
    /// processus a réellement chargée désigne son extension, du même
    /// identifiant, et le moteur la charge. Sous le magasin (le défaut de
    /// `cargo_magasin.sh`), c'est le dossier de l'identifiant.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn the_extension_next_to_the_loaded_lib_is_loaded_without_any_variable() {
        let lib = crate::build_check::loaded_lib().expect("le moteur est lié en partagé : sa lib est dans /proc/self/maps");
        let d = tempfile::tempdir().unwrap();
        let resolue = super::resolve_vector_extension(Path::new("vector"), d.path(), Some(&lib), None, None, None);
        let id_lib = crate::build_check::read_section(&lib, crate::build_check::LIB_SECTION).unwrap();
        let Some(dossier) = lib.parent().filter(|p| p.join("libvector.rag3db_extension").is_file()) else {
            // Un dossier de bâti (`build/lecteurs-csv/src`) n'a pas l'extension à
            // côté : sans variable, ce qui est trouvé (l'arbre de ce crate) n'est
            // jamais d'un autre bâti.
            if let Ok(ext) = &resolue {
                let id_ext = crate::build_check::extension_build_id(ext).unwrap();
                assert!(id_ext.is_none() || id_ext == id_lib, "{} : {id_ext:?} contre {id_lib:?}", ext.display());
            }
            eprintln!("[témoin] la lib chargée ({}) n'a pas d'extension à côté (hors magasin) : {resolue:?}", lib.display());
            return;
        };
        let ext = resolue.unwrap();
        assert_eq!(ext, dossier.join("libvector.rag3db_extension"));
        assert_eq!(crate::build_check::extension_build_id(&ext).unwrap(), id_lib, "le même identifiant");
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        conn.execute(&format!("LOAD EXTENSION {}", crate::connection::cypher_path_literal(&ext))).expect("le moteur charge l'extension");
        eprintln!("[témoin] {} chargée, bâti {:?}", ext.display(), id_lib);
    }

    /// **Les tests chargent l'extension de leur lib, pas celle de l'arbre**
    /// (lot 3f) : même avec `RAG3DB_ROOT` posé sur l'arbre que l'arbre
    /// principal rebâtit, l'aide des tests rend l'extension à côté de la lib
    /// réellement chargée quand elle y est (le magasin), du même identifiant.
    /// Le rouge du 12 octobre, 12 h 58 : un rebâti en place de l'arbre avait
    /// fait refuser au moteur l'extension d'un autre bâti.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn the_test_helper_loads_the_extension_of_the_loaded_lib_not_of_the_tree() {
        let lib = crate::build_check::loaded_lib().expect("le moteur est lié en partagé");
        let ext = PathBuf::from(extension_vector_de_test());
        let id_lib = crate::build_check::read_section(&lib, crate::build_check::LIB_SECTION).unwrap();
        match lib.parent().map(|d| d.join("libvector.rag3db_extension")).filter(|p| p.is_file()) {
            Some(a_cote) => assert_eq!(ext, a_cote, "RAG3DB_ROOT = {:?}", std::env::var_os("RAG3DB_ROOT")),
            None => eprintln!("[témoin] hors magasin : {} (la lib chargée {})", ext.display(), lib.display()),
        }
        let id_ext = crate::build_check::extension_build_id(&ext).unwrap();
        assert!(id_ext.is_none() || id_ext == id_lib, "{} : {id_ext:?} contre {id_lib:?}", ext.display());
    }

    /// **L'extension vector des tests** : celle de ce processus
    /// ([`super::vector_extension_of_this_process`]), à côté de la lib
    /// réellement chargée d'abord. Elle lisait `RAG3DB_ROOT` seule : un rebâti
    /// en place de l'arbre faisait tomber un rejeu qui tournait sur la lib du
    /// magasin (« Extension VECTOR was built from… », 12 octobre, 12 h 58).
    /// Introuvable, le refus nomme chaque endroit cherché.
    #[allow(dead_code)]
    fn extension_vector_de_test() -> String {
        super::vector_extension_of_this_process().unwrap_or_else(|e| panic!("{e}")).display().to_string()
    }
    /// Une fiche réactive en mémoire, pour éprouver les refus sans manifeste.
    ///
    /// Elle est calquée sur la vraie
    /// (`templates/backends/memory/graphs/review_anchored.mmd`) : le port
    /// s'appelle `events`, la clé `topics`. Une fiche de test qui parle une
    /// syntaxe supposée éprouve la supposition, pas le code.
    fn fiche(entete: &str, corps: &str, result: &str) -> crate::dataflow::GraphTool {
        crate::dataflow::GraphTool::from_mermaid(&format!(
            "%% tool: r\n%% description: d\n{entete}%% result: {result}\n\ngraph LR\n{corps}"
        ))
        .expect("fiche lisible")
    }

    /// La fiche réactive de référence : une source d'événements, une
    /// transition, et le port `events` entre les deux.
    fn fiche_reactive(entete: &str) -> crate::dataflow::GraphTool {
        fiche(
            entete,
            "    events[\"EventSourceNode(topics='catalog', cursor='r', limit=1000)\"]\n    \
             react[\"ReactTransitionNode(target=$target)\"]\n    events -->|events| react\n",
            "react.report",
        )
    }

    /// **Les sept refus d'une réaction disent chacun quoi faire.**
    ///
    /// Ils sont la valeur de la section `"reactions"` : sans eux, un manifeste
    /// faux se découvre à la première panne, dans un flux que personne ne lit.
    /// Le test regarde donc le **texte** du refus, pas seulement qu'il y en
    /// ait un — un refus qui ne nomme pas le remède ne sert ni à une personne
    /// ni à un modèle.
    #[test]
    fn les_refus_d_une_reaction_nomment_le_remede() {
        use serde_json::Map;
        let vide = Map::new();
        let bonne =
            fiche_reactive("%% on: catalog\n%% policy: debounce 500\n%% param: target string = \"Memory\" -- la cible\n");

        // Vert d'abord : la forme attendue passe, sinon les rouges ci-dessous
        // ne prouveraient rien.
        super::valider_une_reaction("r", &bonne, &vide, false, &BTreeSet::new()).expect("la forme attendue");

        // 1. Homonyme d'un outil — le curseur du réacteur EST ce nom.
        let e = super::valider_une_reaction("r", &bonne, &vide, true, &BTreeSet::new()).unwrap_err();
        assert!(e.contains("curseur"), "{e}");

        // 2. Un nœud hors de la liste réactive, avec sa capacité : le refus
        //    renvoie vers `tools` ET nomme la politique à déclarer.
        let lit = fiche(
            "%% on: catalog\n",
            "    lu[\"ReadFileNode(path='x')\"]\n",
            "lu.content",
        );
        let e = super::valider_une_reaction("r", &lit, &vide, false, &BTreeSet::new()).unwrap_err();
        assert!(e.contains("read_files") && e.contains("tools"), "{e}");

        // 3. Pas de `%% on:` — et l'autre porte de sortie est nommée.
        let muette = fiche_reactive("%% param: target string = \"Memory\" -- la cible\n");
        let e = super::valider_une_reaction("r", &muette, &vide, false, &BTreeSet::new()).unwrap_err();
        assert!(e.contains("%% on:") && e.contains("tools"), "{e}");

        // 4. Une liaison que la fiche ne déclare pas.
        let mut inconnue = Map::new();
        inconnue.insert("cible".into(), json!("Memory"));
        let e = super::valider_une_reaction("r", &bonne, &inconnue, false, &BTreeSet::new()).unwrap_err();
        assert!(e.contains("liaison inconnue cible"), "{e}");

        // 5. Non déterminée par ses liaisons : un paramètre obligatoire que
        //    personne ne remplira à l'exécution.
        let exigeante = fiche_reactive("%% on: catalog\n%% param: target string! -- la cible\n");
        let e = super::valider_une_reaction("r", &exigeante, &vide, false, &BTreeSet::new()).unwrap_err();
        assert!(e.contains("n'est pas déterminée par ses liaisons"), "{e}");
        // Liée, la même fiche passe.
        let mut liee = Map::new();
        liee.insert("target".into(), json!("Memory"));
        super::valider_une_reaction("r", &exigeante, &liee, false, &BTreeSet::new()).expect("liée");

        // 6. **La clé n'est pas le nom de la fiche** — et le curseur, c'est le
        //    nom de la fiche. Le refus donne le nom à écrire.
        let e = super::valider_une_reaction("revoir", &bonne, &vide, false, &BTreeSet::new())
            .unwrap_err();
        assert!(e.contains("« r »") && e.contains("curseur"), "{e}");

        // 7. **Le curseur du graphe nomme autre chose que la réaction.** Le
        //    réacteur ouvre le curseur au `watch`, avant ce qu'on observe :
        //    deux noms, et la réaction manque son premier lot sans rien dire.
        let ailleurs = fiche(
            "%% on: catalog\n%% param: target string = \"Memory\" -- la cible\n",
            "    events[\"EventSourceNode(topics='catalog', cursor='autre', limit=1000)\"]\n    \
             react[\"ReactTransitionNode(target=$target)\"]\n    events -->|events| react\n",
            "react.report",
        );
        let e = super::valider_une_reaction("r", &ailleurs, &vide, false, &BTreeSet::new())
            .unwrap_err();
        assert!(e.contains("cursor='r'") && e.contains("avant"), "{e}");
    }

    /// **Le compte de chaque liste blanche est épinglé.**
    ///
    /// Une liste de sécurité s'élargit par accident : on ajoute un nœud à
    /// `BASE_NODES` « pour un cas », et la surface de tous les outils et de
    /// toutes les réactions grandit sans que personne l'ait voulu. Ce test ne
    /// juge pas le contenu — il exige seulement qu'un ajout soit **décidé**,
    /// en faisant rougir la lib au lieu de passer.
    #[test]
    fn les_listes_blanches_ne_s_elargissent_pas_en_silence() {
        let outil = crate::backend_code::allowed_nodes(&Default::default());
        let reactif = crate::backend_code::reaction_nodes();
        assert_eq!(
            outil.len(),
            // Le relais est admis sous code sans conférer read_files : une lecture
            // pure en base reste possible ; les effets de la cible sont revérifiés.
            // Collect (lot B1, 19 nov. 2026) : rassembler dans un ordre déclaré, pur comme RhaiNode.
            // ExactNameNode (20 November 2026): the rows named by the whole query, read by the name under the
            // query's filter.
            // CallersHopNode (23 November 2026): one hop along the calls around the first ranks of the search, a
            // read of the usages and of the callers' rows, nothing written.
            // KeepQuoted (24 November 2026, the lot judge): keeps the findings whose excerpt a diff it receives
            // quotes; it compares text, reads and writes nothing.
            // ValueNode (28 November 2026, the workflow editor): gives a value from its configuration, reads and writes
            // nothing.
            // ListenNode (29 November 2026, the listening node): waits on the handles its own graph launches, reading
            // the registry of the ends, like WaitOutputNode its journals; a channel named in text is refused in a tool.
            // AskNode (29 November 2026, the catalogue's review pause): puts a question to whoever the graph runs for,
            // reads and writes nothing; its answer is checked against its choices and grants nothing.
            // ReadTableNode (29 November 2026, the catalogue): reads a declared data table by its name, a flat one or under
            // a prefix of dataflow/readable_tables.json (never templates/secrets/), and writes nothing.
            // RepeatNode (1 December 2026, G1 of the teammate's loop as a graph): a cited graph played again within a
            // bound; its graph's node types stay under the tool's policy, as GraphNode's and ForEachNode's do.
            // CollapseCopiesNode (5 December 2026, the copies of a content in search_code's first ten): folds the
            // results with the same declared field under the first, reading that field from the base, nothing written.
            54 + usize::from(cfg!(feature = "code"))
                // SlowReadNode, in the test builds only (`backend::lecture_lente`): the slow read on the call's
                // snapshot that the host-path witness of the interruption stops. Never in the product.
                + usize::from(cfg!(test)),
            "la liste des nœuds d'outil a changé ({} entrées) : si c'est voulu, corrigez \
             ce compte dans le même commit — et dites pourquoi dans son message",
            outil.len()
        );
        assert_eq!(
            reactif.len(),
            // SlowReadNode is a tool node of the test builds only, never a reactive one.
            // ListenNode is a tool node, not a reactive one: a reaction launches nothing it could wait on.
            // AskNode neither: a reaction serves no one to ask.
            outil.len() + 3 - usize::from(cfg!(test)) - 2,
            "la liste réactive est la base plus EventSourceNode, ReactTransitionNode et \
             ReindexFileNode (écrire l'index d'un fichier changé sous une montre, W2), \
             soit trois entrées — elle en a {}",
            reactif.len() - outil.len()
        );
    }

    #[test]
    fn un_status_non_cable_s_avertit_au_chargement() {
        use crate::dataflow::GraphTool;
        // Câblé : aucun avertissement.
        let cable = GraphTool::from_mermaid(
            "%% tool: t\n%% description: d\n%% result: fuse.results\n\ngraph LR\n    v[\"VectorSearchNode\"]\n    fuse[\"FuseResultsNode\"]\n    v -->|results:vector| fuse\n    v -->|status| fuse\n",
        )
        .expect("gabarit câblé");
        assert!(super::statuts_non_cables("t", cable.template()).is_empty());
        // Non câblé : l'avertissement nomme le nœud et la conséquence.
        let nu = GraphTool::from_mermaid(
            "%% tool: t\n%% description: d\n%% result: fuse.results\n\ngraph LR\n    v[\"VectorSearchNode\"]\n    fuse[\"FuseResultsNode\"]\n    v -->|results:vector| fuse\n",
        )
        .expect("gabarit nu");
        let avert = super::statuts_non_cables("t", nu.template());
        assert_eq!(avert.len(), 1, "{avert:?}");
        assert!(avert[0].contains("status non câblé"), "{}", avert[0]);
        // Sans fusion : un signal seul n'a rien à câbler, pas d'avertissement.
        let seul = GraphTool::from_mermaid(
            "%% tool: t\n%% description: d\n%% result: v.results\n\ngraph LR\n    v[\"VectorSearchNode\"]\n",
        )
        .expect("gabarit à signal seul");
        assert!(super::statuts_non_cables("t", seul.template()).is_empty());
    }


    use super::*;

    /// Le refus d'un tableau trop long dit sa taille et la limite, sans le
    /// recopier (ticket de G : 2 Mo de JSON dans le message d'`ingest_snapshot`).
    #[test]
    fn un_refus_de_schema_dit_la_taille_sans_recopier_la_donnee() {
        let schema = json!({"type":"object","properties":{"records":{"type":"array","maxItems":512}}});
        let records: Vec<Value> = (0..20_000).map(|i| json!({"id": i, "texte": "une ligne assez longue"})).collect();
        let args = json!({ "records": records });
        let validator = jsonschema::validator_for(&schema).unwrap();
        let e = validator.validate(&args).unwrap_err();
        let message = schema_refusal(&e);
        assert!(message.len() < 200, "le refus recopie la donnée ({} octets) : {}", message.len(), &message[..message.len().min(300)]);
        assert!(message.contains("20000") && message.contains("512"), "{message}");
        // Une petite valeur reste dite telle quelle : elle aide à comprendre.
        let petite = json!({"records": "pas un tableau"});
        let e = validator.validate(&petite).unwrap_err();
        assert!(schema_refusal(&e).contains("pas un tableau"), "{}", schema_refusal(&e));
    }
    #[test]
    fn search_verbs_run_through_library_without_a_transport() {
        use crate::connection::{CallbackConnection, CypherValue, QueryResult};
        use crate::dataflow::search_chain::{Chain, SearchProgram};
        use crate::embedder::HashEmbedder;
        let (prepared, _) = search_fixture();
        let program = SearchProgram {
            branches: BTreeMap::new(),
            pipeline: Chain::select(
                "Note",
                serde_json::from_value(json!({
                    "field":{"key":"text","value":"$literal"}
                }))
                .unwrap(),
            )
            .page(5, 0)
            .render("tree"),
        };
        let plan = prepared.compile_search_program(&program).unwrap();
        assert_eq!(plan.entity, "Note");
        let conn = CallbackConnection::new(|q, _| {
            Ok(if q.starts_with("MATCH (m:`Note`)") {
                QueryResult {
                    columns: vec![],
                    rows: vec![vec![CypherValue::Map(
                        [
                            ("_uuid".into(), CypherValue::String("note-1".into())),
                            ("text".into(), CypherValue::String("$literal".into())),
                        ]
                        .into(),
                    )]],
                }
            } else {
                QueryResult::default()
            })
        });
        let mut catalog = Catalog::new(
            Box::new(conn),
            Box::new(HashEmbedder::new(8)),
            CatalogConfig {
                allow_mock_embedder: true,
                embedding_dim: 8,
                ..Default::default()
            },
        );
        catalog.initialize().unwrap();
        for (name, config) in &prepared.entities {
            let mut config = config.clone();
            config.signals = crate::search::SearchSignals::NONE;
            catalog.register_entity(name, config).unwrap();
        }
        let backend = Backend {
            decider: None,
            #[cfg(feature = "code")]
            worktree_host: Mutex::new(None),
            #[cfg(feature = "code")]
            invocation_host: Mutex::new(None),
            background: Mutex::new(None),
            llm: None,
            avertissement_sans_service: None,
            avertissement_du_creux: None,
            avertissement_du_modele: None,
            avertissement_d_extension: None,
            embarqueur_a_retenter: None,
            prepared: std::sync::RwLock::new(Arc::new(prepared)),
            version: std::sync::atomic::AtomicU64::new(0),
            read_view: {
                catalog.publish_read_view();
                catalog.read_view_cell()
            },
            catalog: Arc::new(Mutex::new(catalog)),
            #[cfg(feature = "code")]
            file_source: None,
            #[cfg(feature = "code")]
            garde: None,
            reactions: Mutex::new(None),
            cell_reactions: Mutex::new(HashMap::new()),
            miroir_reacteur: Mutex::new(None),
            watches: Mutex::new(Vec::new()),
            #[cfg(feature = "code")]
            layer_sync: Mutex::new(None),
            nodes_seen: Mutex::new(None),
            schedules: Default::default(),
            auto_reloads: std::sync::atomic::AtomicUsize::new(0),
            components_watch: Mutex::new(None),
            propositions: Default::default(),
            reaction_stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            runs_in_flight: crate::dataflow::RunsInFlight::new(),
            ecarts_des_fichiers: Mutex::new(None),
            resultat_arret: None,
        };
        let response = backend.run_search_program(&program).unwrap();
        assert_eq!(response["result"][0]["uuid"], "note-1");
        assert_eq!(response["result"][0]["data"]["text"], "$literal");
        assert_eq!(response["candidate_bounded"], false);
        assert!(response["presentation"].is_string());
        assert_eq!(response["graph_hash"], plan.graph.hash());
    }
    #[test]
    fn notebook_describes_typed_inputs_without_opening_storage() {
        let prepared = PreparedBackend::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json"),
        )
        .unwrap();
        let descriptor = prepared.describe();
        let tools = descriptor["tools"].as_array().unwrap();
        let put = tools.iter().find(|t| t["name"] == "put_note").unwrap();
        let schema = &put["inputSchema"];
        assert!(schema["properties"].get("entity").is_none());
        assert!(schema["properties"]["record"]["properties"]
            .get("created_at")
            .is_none());
        let validator = jsonschema::validator_for(schema).unwrap();
        let valid =
            json!({"record":{"key":"id","text":"hello","labels":["Blue"],"stage":"working"}});
        assert!(validator.is_valid(&valid));
        let mut invalid = valid.clone();
        invalid["record"]["labels"] = json!("Blue");
        assert!(!validator.is_valid(&invalid));
        invalid = valid.clone();
        invalid["record"]["created_at"] = json!(0);
        assert!(!validator.is_valid(&invalid));
        invalid = valid;
        invalid["entity"] = json!("Snapshot");
        assert!(!validator.is_valid(&invalid));
    }
    fn search_fixture() -> (PreparedBackend, SearchGraphRequest) {
        let p = PreparedBackend::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json"),
        )
        .unwrap();
        let request = SearchGraphRequest { mermaid: "%% tool: select\n%% description: Select records\n%% param: entity string! -- Entity\n%% param: filter json! -- Filter\n%% result: select.results\ngraph LR\n select[\"SelectRecordsNode(entity=$entity, filter=$filter)\"]".into(), arguments: json!({"entity":"Note","filter":{"must":[]}}), metadata:vec![] };
        (p, request)
    }

    /// **Every `script_id` is checked at load** (20 November 2026: a script was only resolved at the call, so a
    /// proposal of a template whose graph named an undeclared script loaded, and failed in service on « unknown
    /// registered script »): a graph that names a script the manifest does not declare is refused at load, naming
    /// the script and the tool — in a tool's graph, and in a graph it cites.
    #[test]
    fn an_undeclared_script_id_is_refused_at_load_naming_it() {
        for cited in [false, true] {
            let (dir, _) = fixture_avec_descriptions();
            let manifest_path = dir.path().join("backend.json");
            let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
            let rhai = "    s[\"RhaiNode(script_id=no_such_script)\"]\n";
            if cited {
                std::fs::write(dir.path().join("inner.mmd"), format!("%% tool: inner\n%% description: cited\n%% result: s.result\n\ngraph LR\n{rhai}")).unwrap();
                std::fs::write(dir.path().join("outer.mmd"), "%% tool: outer\n%% description: cites\n%% result: g.result\n\ngraph LR\n    g[\"GraphNode(graph='@inner.mmd')\"]\n").unwrap();
                m["tools"]["outer"] = json!({"graph": "outer.mmd"});
            } else {
                std::fs::write(dir.path().join("outer.mmd"), format!("%% tool: outer\n%% description: names a script\n%% result: s.result\n\ngraph LR\n{rhai}")).unwrap();
                m["tools"]["outer"] = json!({"graph": "outer.mmd"});
            }
            std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
            let e = PreparedBackend::load(&manifest_path).err().unwrap_or_else(|| panic!("cited={cited}: an undeclared script is refused at load"));
            assert!(e.contains("no_such_script") && e.contains("outer"), "cited={cited}: {e}");
        }
    }

    /// **A type's presentation is checked at load** (lot B2): `x-presentation` in an entity's schema is
    /// `{template}` (a text template on the row's fields) or `{form}` (json, kv, markdown); a template that does
    /// not compile, or an unknown form, is refused naming the entity.
    #[test]
    fn a_bad_presentation_in_a_schema_is_refused_at_load_naming_the_entity() {
        for (bad, says) in [(json!({"template": "{{ key "}), "template"), (json!({"form": "fancy"}), "fancy"), (json!({"template": "x", "form": "kv"}), "x-presentation")] {
            let (dir, _) = fixture_avec_descriptions();
            let schema = dir.path().join("schemas/note.json");
            let mut s: Value = serde_json::from_slice(&std::fs::read(&schema).unwrap()).unwrap();
            s["x-presentation"] = bad.clone();
            std::fs::write(&schema, serde_json::to_vec_pretty(&s).unwrap()).unwrap();
            let e = PreparedBackend::load(&dir.path().join("backend.json")).err().unwrap_or_else(|| panic!("{bad} is refused"));
            assert!(e.contains("Note") && e.contains(says), "{bad}: {e}");
        }
        // A good one loads.
        let (dir, _) = fixture_avec_descriptions();
        let schema = dir.path().join("schemas/note.json");
        let mut s: Value = serde_json::from_slice(&std::fs::read(&schema).unwrap()).unwrap();
        s["x-presentation"] = json!({"template": "{{ key }}: {{ body }}"});
        std::fs::write(&schema, serde_json::to_vec_pretty(&s).unwrap()).unwrap();
        PreparedBackend::load(&dir.path().join("backend.json")).expect("a good presentation loads");
    }

    /// Le backend notebook copié dans un dossier jetable, avec les
    /// descriptions du pas produit : l'entité `Note` en gagne une, l'outil
    /// `get_note` une surcharge — `put_note` garde le texte de son gabarit.
    fn fixture_avec_descriptions() -> (tempfile::TempDir, PreparedBackend) {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
        let dir = tempfile::tempdir().unwrap();
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        copier(&src, dir.path());
        // Le gabarit partagé `../../tools/search_structured.mmd` sort du
        // dossier copié : on le rapatrie et on pointe dessus.
        let partage = src.join("../../tools/search_structured.mmd");
        std::fs::copy(&partage, dir.path().join("search_structured.mmd")).unwrap();
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
        manifest["entities"]["Note"]["description"] = json!(
            "Une note de travail : un texte court sous une clé stable. À prendre quand la question porte sur ce que l'utilisateur a écrit."
        );
        manifest["tools"]["get_note"]["description"] = json!("Relit une note précise par sa clé exacte.");
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let p = PreparedBackend::load(&chemin).unwrap();
        (dir, p)
    }

    /// **La description d'entité se reprend dans les outils** (la leçon du
    /// deck builder : deux outils de même forme ne se distinguent que par
    /// elle) ; la surcharge d'attachement prime sur le gabarit ; sans
    /// surcharge, le gabarit garde son texte ; et le schéma des options de
    /// recherche commence par l'entité.
    #[test]
    fn la_description_d_entite_se_reprend_dans_les_outils() {
        let (_garde, p) = fixture_avec_descriptions();
        let d = p.describe();
        let outil = |nom: &str| -> Value {
            d["tools"].as_array().unwrap().iter().find(|t| t["name"] == nom).unwrap().clone()
        };
        let put = outil("put_note");
        let texte = put["description"].as_str().unwrap();
        assert!(texte.contains("note de travail"), "l'entité visée se dit : {texte}");
        assert!(texte.contains("révision attendue"), "le texte du gabarit reste : {texte}");
        let get = outil("get_note");
        let texte = get["description"].as_str().unwrap();
        assert!(texte.starts_with("Relit une note précise"), "la surcharge prime : {texte}");
        assert!(texte.contains("note de travail"), "et l'entité se dit aussi : {texte}");
        let search = outil("search_notes");
        let texte = search["description"].as_str().unwrap();
        assert!(texte.contains("note de travail"), "le binding `target` suffit à viser : {texte}");
        let filtre = &search["inputSchema"]["properties"]["options"]["properties"]["filter_condition"]["description"];
        assert!(
            filtre.as_str().unwrap().starts_with("Une note de travail"),
            "le schéma du filtre commence par l'entité : {filtre}"
        );
    }

    /// Le notebook copié avec un workspace et les outils de code attachés —
    /// deux manifestes du même moteur, la politique seule les distingue.
    #[cfg(feature = "code")]
    fn fixture_code(
        source: &str,
        read_only: bool,
        outils: Value,
    ) -> (tempfile::TempDir, Result<PreparedBackend, String>) {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
        let dir = tempfile::tempdir().unwrap();
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        copier(&src, dir.path());
        let outils_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        for mmd in ["read.mmd", "edit.mmd", "run.mmd"] {
            std::fs::copy(outils_dir.join(mmd), dir.path().join(mmd)).unwrap();
        }
        std::fs::copy(src.join("../../tools/search_structured.mmd"), dir.path().join("search_structured.mmd")).unwrap();
        let sources = dir.path().join("sources");
        std::fs::create_dir(&sources).unwrap();
        std::fs::write(sources.join("main.rs"), "fn main() { depart(); }\n").unwrap();
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
        manifest["workspace"] = json!({"source": source, "root": "sources", "read_only": read_only});
        for (nom, attachement) in outils.as_object().unwrap() {
            manifest["tools"][nom] = attachement.clone();
        }
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let p = PreparedBackend::load(&chemin);
        (dir, p)
    }

    /// [`fixture_code`], plus un patch libre du manifeste.
    #[cfg(feature = "code")]
    pub(super) fn fixture_code_avec(
        source: &str,
        read_only: bool,
        outils: Value,
        patch: &dyn Fn(&mut Value),
    ) -> (tempfile::TempDir, Result<PreparedBackend, String>) {
        let (dir, _) = fixture_code(source, read_only, outils);
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value =
            serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        patch(&mut manifest);
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let p = PreparedBackend::load(&chemin);
        (dir, p)
    }

    /// **Une activation nommée se cite par son nom** (décision de c7, 14 novembre
    /// 2026 : « une abstraction, pas trois configs qui divergent ») :
    /// `activations: { "groupe": {…} }` au niveau du manifeste, et
    /// `models.<capacité>.activation: "groupe"` ; chaque déclaration reçoit le
    /// bloc et son nom. Un nom cité qui n'existe pas se refuse au chargement, en
    /// le nommant.
    #[cfg(feature = "code")]
    #[test]
    fn une_activation_nommee_se_cite_et_un_nom_inconnu_se_refuse() {
        let bloc = json!({"modele": "bge-m3", "programme": "/bin/false", "profil": "p", "peripherique": "cpu",
            "coordination": "/tmp/coordination-inutile", "journal": "/tmp/journal-inutile",
            "budget_activation_secs": 5, "budget_attente_secs": 5,
            "residence": {"a_demande": {"inactivite_secs": 60, "rendre_le_bail_secs": 30}}});
        let citer = |nom: &'static str| {
            let bloc = bloc.clone();
            move |m: &mut Value| {
                m["activations"] = json!({"groupe": bloc.clone()});
                m["models"]["sparse"] = json!({"provider": "service", "model": "bge-m3", "address": "127.0.0.1:7891", "activation": "groupe"});
                m["models"]["rerank"] = json!({"provider": "service", "model": "bge-reranker-v2-m3", "address": "127.0.0.1:7891", "activation": nom});
            }
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &citer("groupe"));
        let p = p.unwrap_or_else(|e| panic!("le manifeste qui cite « groupe » se charge : {e}"));
        let modeles = serde_json::to_value(&p.manifest.models).unwrap();
        for capacite in ["sparse", "rerank"] {
            let a = &modeles[capacite]["activation"];
            assert_eq!(a["nom"], "groupe", "{capacite} reçoit le bloc nommé : {a}");
            assert_eq!(a["modele"], "bge-m3", "{capacite} : le modèle du processus : {a}");
        }
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &citer("absent"));
        let e = p.err().expect("un nom cité inconnu se refuse");
        assert!(e.contains("« absent »") && e.contains("activations"), "le refus nomme le nom et dit où il manque : {e}");
    }

    /// Un bloc d'activation de chargement (rien ne se lance au chargement).
    #[cfg(feature = "code")]
    fn activation_block(peripherique: &str) -> Value {
        json!({"modele": "bge-m3", "programme": "/bin/false", "profil": "p", "peripherique": peripherique,
            "coordination": "/tmp/coordination-inutile", "journal": "/tmp/journal-inutile",
            "budget_activation_secs": 5, "budget_attente_secs": 5,
            "residence": {"a_demande": {"inactivite_secs": 60, "rendre_le_bail_secs": 30}}})
    }

    /// `models.embed` sur l'activation `principale`, repli par l'activation citée.
    #[cfg(feature = "code")]
    fn declare_fallback(m: &mut Value, repli: Value, cite: &str) {
        m["activations"] = json!({"principale": activation_block("carte-a"), "repli": repli});
        embed_declare(m, json!({"activation": "principale", "fallback": {"activation": cite}}));
    }

    /// **Repli par activation, 4. Un nom de repli inconnu se refuse au
    /// chargement**, avec les noms déclarés.
    #[cfg(feature = "code")]
    #[test]
    fn fallback_by_activation_unknown_name_is_refused_at_load() {
        let mut repli = activation_block("carte-b");
        repli["address"] = json!("127.0.0.1:0");
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| declare_fallback(m, repli.clone(), "absente"));
        let e = p.err().expect("un repli cité inconnu se refuse");
        assert!(e.contains("models.embed.fallback.activation cite « absente »") && e.contains("principale") && e.contains("repli"), "{e}");
    }

    /// **Repli par activation, 3. Un repli qui ne diffère que par le placement
    /// est accepté** : `peripherique`, les variables de carte de l'env, et
    /// `address` ; il est résolu en son bloc, nommé.
    #[cfg(feature = "code")]
    #[test]
    fn fallback_by_activation_differing_only_by_placement_is_accepted() {
        let mut repli = activation_block("carte-b");
        repli["address"] = json!("127.0.0.1:7893");
        repli["env"] = json!({"RAG3WEAVER_BURN_DEVICE_EMBEDDER": "igpu:0", "HIP_VISIBLE_DEVICES": "1"});
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| declare_fallback(m, repli.clone(), "repli"));
        let p = p.unwrap_or_else(|e| panic!("un repli au placement près se charge : {e}"));
        let embed = serde_json::to_value(&p.manifest.models).unwrap()["embed"].clone();
        assert_eq!(embed["fallback"]["activation"]["nom"], "repli", "{embed}");
        assert_eq!(embed["fallback"]["activation"]["address"], "127.0.0.1:7893", "{embed}");
    }

    /// **Repli par activation, 2. Un repli qui diffère hors placement se refuse
    /// au chargement**, en nommant ce qui diffère (un arg, une variable qui
    /// n'est pas de carte, le modèle) ; un repli sans `address` aussi.
    #[cfg(feature = "code")]
    #[test]
    fn fallback_by_activation_differing_outside_placement_is_refused_at_load() {
        for (ecart, attendu) in [
            (json!({"args": ["--autre"]}), "args"),
            (json!({"env": {"RAG3WEAVER_REGIME": "doux"}}), "env.RAG3WEAVER_REGIME"),
            (json!({"modele": "granite-278m"}), "modele"),
            (json!({"address": null}), "address"),
        ] {
            let mut repli = activation_block("carte-b");
            repli["address"] = json!("127.0.0.1:7893");
            for (k, v) in ecart.as_object().unwrap() {
                if v.is_null() { repli.as_object_mut().unwrap().remove(k); } else { repli[k] = v.clone(); }
            }
            let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| declare_fallback(m, repli.clone(), "repli"));
            let e = p.err().unwrap_or_else(|| panic!("un repli qui diffère par {attendu} se refuse"));
            assert!(e.contains("le repli « repli »") && e.contains(attendu), "le refus nomme l'écart {attendu} : {e}");
        }
    }

    /// `models.embed` à la place du bloc `embeddings` du gabarit, avec `extra`.
    #[cfg(feature = "code")]
    fn embed_declare(m: &mut Value, extra: Value) {
        m.as_object_mut().unwrap().remove("embeddings");
        let mut e = json!({"provider": "service", "model": "bge-m3", "address": "127.0.0.1:7891", "dimensions": 1024});
        for (k, v) in extra.as_object().unwrap() {
            e[k] = v.clone();
        }
        m["models"]["embed"] = e;
    }

    /// **5. Un `query_max_chars` au-dessus de `context_tokens − 2` se refuse au
    /// chargement**, en disant les deux. Le 15 novembre, la borne était
    /// `context_tokens × 3` (trois caractères par jeton) ; le 18, le pire ratio
    /// mesuré vaut un jeton par caractère (accents, emojis, CJK, hexadécimal :
    /// `docs/embarquement/18-11-2026/02-bornes-en-caracteres-et-limites-en-jetons.md`,
    /// point D), plus les deux jetons spéciaux.
    #[cfg(feature = "code")]
    #[test]
    fn plafond_de_requete_au_dessus_du_contexte_se_refuse_au_chargement() {
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| {
            embed_declare(m, json!({"context_tokens": 8192, "query_max_chars": 8191}));
        });
        let e = p.err().expect("a cap above the window at one token per character is refused");
        assert!(e.contains("query_max_chars (8191)") && e.contains("8190"), "the refusal says both : {e}");
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| {
            embed_declare(m, json!({"context_tokens": 8192, "query_max_chars": 8190}));
        });
        assert!(p.is_ok(), "at the window minus the special tokens, it passes : {:?}", p.err());
    }

    /// **6. L'état dit le plafond de la requête et sa source.**
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn plafond_de_requete_dit_dans_l_etat_avec_sa_source() {
        let (d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| embed_declare(m, json!({"query_max_chars": 4000})));
        let b = backend_de_code(d.path(), p.unwrap());
        assert_eq!(b.index_states().unwrap()["query_max_chars"], json!({"value": 4000, "source": "déclaré"}));
        let (d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| embed_declare(m, json!({})));
        let b = backend_de_code(d.path(), p.unwrap());
        assert_eq!(b.index_states().unwrap()["query_max_chars"], json!({"value": crate::search::DEFAULT_QUERY_MAX_CHARS, "source": "défaut"}));
    }

    /// **Un creux qui déclare une autre dimension que le dense se refuse à
    /// l'ouverture** (garde de c7, 14 novembre 2026) : le dual rendrait des
    /// vecteurs d'une autre taille que ceux du catalogue.
    #[cfg(feature = "code")]
    #[test]
    fn un_creux_d_une_autre_dimension_que_le_dense_se_refuse_au_chargement() {
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| {
            m["models"]["sparse"] = json!({"provider": "service", "model": "bge-m3", "address": "127.0.0.1:7891", "dimensions": 384});
        });
        let e = p.err().expect("un creux d'une autre dimension que le dense se refuse");
        // La dimension du dense est celle du gabarit de la fixture (1024) : le refus dit les deux.
        assert!(e.contains("models.sparse") && e.contains("(384)") && e.contains("diffère de la dimension du dense ("), "le refus dit les deux dimensions : {e}");
    }

    /// **A sparse of another model than the dense attaches no dual ; one of the
    /// same model does** (ticket
    /// `2026-11-15-aucun-temoin-qu-un-creux-d-un-autre-modele-que-le-dense-n-attache-pas-de-dual.md`).
    /// At the same dimension, nothing refuses the manifest : only the condition
    /// `source.model == self.embed.model` in `open_with_reason` keeps a dense
    /// « fixture-dense » from receiving vectors of « fixture-other » by the dual.
    /// The sparse is activated on demand on the fixture provider : opening
    /// launches nothing, and the witness checks it.
    #[cfg(all(feature = "code", feature = "rag3db-native", feature = "daemon", unix))]
    #[test]
    fn a_sparse_of_another_model_attaches_no_dual_and_the_same_model_does() {
        for (sparse_model, dual_expected) in [("fixture-other", false), ("fixture-dense", true)] {
            let place = tempfile::tempdir().unwrap();
            let journal = place.path().join("events.jsonl");
            let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &|m: &mut Value| {
                embed_declare(m, json!({"model": "fixture-dense", "dimensions": 384}));
                m["workspace"]["index"] = json!("code");
                m["workspace"]["index_signals"] = json!({"Scope": ["bm25", "vector", "sparse"]});
                m["models"]["sparse"] = json!({
                    "provider": "service", "model": sparse_model, "address": "127.0.0.1:0", "timeout_secs": 5, "dimensions": 384,
                    "activation": {
                        "nom": "groupe", "modele": sparse_model,
                        "programme": concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/residence/fournisseur.py"),
                        "args": ["--journal", journal.display().to_string(), "--generation", "dual-witness", "--modele", sparse_model, "--sparse", "--dual"],
                        "profil": "fixture-cpu", "peripherique": "cpu",
                        "coordination": place.path().join("coordination").display().to_string(),
                        "journal": place.path().join("journaux").display().to_string(),
                        "budget_activation_secs": 10, "budget_attente_secs": 10,
                        "residence": {"a_demande": {"inactivite_secs": 60, "rendre_le_bail_secs": 30}},
                    },
                });
            });
            let prepared = p.unwrap_or_else(|e| panic!("a sparse « {sparse_model} » at the dense's dimension loads : {e}"));
            let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
            conn.execute(&format!("LOAD EXTENSION '{}'", extension_vector_de_test())).unwrap();
            let backend = prepared.open(Box::new(conn), None).unwrap_or_else(|e| panic!("the backend opens : {e}"));
            assert_eq!(
                backend.catalog.lock().unwrap().has_dual(),
                dual_expected,
                "sparse « {sparse_model} », dense « fixture-dense » : a dual attached is {dual_expected}"
            );
            let launched = std::fs::read_to_string(&journal).unwrap_or_default().matches("constructeur_demarre").count();
            assert_eq!(launched, 0, "opening launches no provider");
        }
    }

    /// **The stop cause of a service posed by hand is said from its log**
    /// (entry 7, design `docs/embarquement/18-11-2026/03-conception-cause-d-arret-d-un-service-pose.md`) :
    /// the fixture, posed apart and stopped by its first `/embed` (`--arret-nomme`),
    /// writes « ✗ arrêt : … (code 70) » as its last line ; the declaration that
    /// names its log has the reason « service d'embarquement arrêté : <cause> »,
    /// and one without stays « pas joint ». A relative log, or a log with an
    /// activation, is refused at load.
    #[cfg(all(feature = "code", feature = "daemon", unix))]
    #[test]
    fn a_posed_service_stop_cause_is_said_from_its_log() {
        use std::io::{Read, Write};
        let place = tempfile::tempdir().unwrap();
        let events = place.path().join("events.jsonl");
        let log = place.path().join("service.log");
        let mut child = std::process::Command::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/residence/fournisseur.py"))
            .args(["--adresse", "127.0.0.1:0", "--generation", "posed-stop", "--modele", "bge-m3", "--dim", "1024", "--journal"])
            .arg(&events)
            .arg("--arret-nomme")
            .arg(place.path().join("marker"))
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::fs::File::create(&log).unwrap())
            .spawn()
            .expect("the fixture posed by hand");
        let start = std::time::Instant::now();
        let address = loop {
            let text = std::fs::read_to_string(&events).unwrap_or_default();
            if let Some(a) = text.lines().filter_map(|l| serde_json::from_str::<Value>(l).ok())
                .find(|v| v["event"] == "pret").and_then(|v| v["adresse"].as_str().map(String::from)) {
                break a;
            }
            assert!(start.elapsed() < std::time::Duration::from_secs(10), "the fixture said ready : {text}");
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        // Its first /embed stops it, with its stop line.
        let mut s = std::net::TcpStream::connect(&address).unwrap();
        let body = r#"{"texts":["x"]}"#;
        write!(s, "POST /embed HTTP/1.0\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        let _ = s.read_to_string(&mut String::new());
        let stopped = loop {
            if let Some(status) = child.try_wait().unwrap() { break status; }
            assert!(start.elapsed() < std::time::Duration::from_secs(20), "the fixture stops");
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        assert_eq!(stopped.code(), Some(70));

        let declare = |extra: Value| {
            let address = address.clone();
            move |m: &mut Value| embed_declare(m, {
                let mut e = json!({"address": address.clone()});
                for (k, v) in extra.as_object().unwrap() { e[k] = v.clone(); }
                e
            })
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &declare(json!({"log": log.display().to_string()})));
        let reason = p.unwrap().embedder_or_absent().1.expect("a reason");
        assert!(reason.contains("service d'embarquement arrêté : le calcul a paniqué"), "the cause from the log : {reason}");
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &declare(json!({})));
        let reason = p.unwrap().embedder_or_absent().1.expect("a reason");
        assert!(reason.contains("pas joint"), "without a log, as before : {reason}");
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &declare(json!({"log": "relative/service.log"})));
        let e = p.err().expect("a relative log is refused at load");
        assert!(e.contains("log") && e.contains("relative/service.log"), "{e}");
    }

    /// Un Backend sans base réelle, comme `search_verbs_…` : le catalogue
    /// répond à vide, la source vient du manifeste — ce qu'on éprouve est la
    /// politique et le chemin des fichiers, pas la persistance.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    pub(super) fn backend_de_code(dir: &Path, prepared: PreparedBackend) -> Backend {
        backend_de_code_avec(dir, prepared, Box::new(crate::embedder::HashEmbedder::new(8)))
    }

    /// [`backend_de_code`], l'embarqueur donné (un compteur, pour un témoin).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn backend_de_code_avec(dir: &Path, prepared: PreparedBackend, embarqueur: Box<dyn crate::embedder::Embedder>) -> Backend {
        backend_de_code_decoupe(dir, prepared, embarqueur, crate::code::default_scope_chunking())
    }

    /// [`backend_de_code_avec`], with the scope chunking given (the bound of a chunk for an embedder, a witness).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn backend_de_code_decoupe(
        dir: &Path,
        prepared: PreparedBackend,
        embarqueur: Box<dyn crate::embedder::Embedder>,
        decoupage: crate::config::ChunkingConfig,
    ) -> Backend {
        // Une VRAIE base en mémoire : depuis que `edit` réindexe par la
        // synchronisation déclarée, la session fine s'écrit puis se RELIT en
        // base — une connexion factice qui rend des résultats vides la
        // trouvait « fermée » (le rouge du 3 octobre au soir ; le scénario
        // de tuyauterie, sur une vraie base, passait). Trouvé par ce test.
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        conn.execute(&format!("LOAD EXTENSION '{}'", extension_vector_de_test()))
        .unwrap();
        let mut catalog = Catalog::new(
            Box::new(conn),
            embarqueur,
            CatalogConfig { allow_mock_embedder: true, embedding_dim: 8, ..Default::default() },
        );
        // The manifest's positions policy, read as the opening reads it (`BackendManifest::fts_positions`).
        catalog.set_fts_positions(prepared.manifest.fts_positions());
        catalog.set_fts_lookup_cache(prepared.manifest.fts_lookup_cache());
        catalog.initialize().unwrap();
        // Les nœuds de code consultent File/Scope : le schéma de code
        // s'enregistre, la connexion à vide absorbe les DDL.
        crate::code::register_code_schema(&mut catalog, decoupage).unwrap();
        let workspace = prepared.manifest.workspace.clone().unwrap();
        let file_source =
            crate::backend_code::build_source(&workspace, dir, &prepared.manifest.name).unwrap();
        Backend {
            decider: None,
            #[cfg(feature = "code")]
            worktree_host: Mutex::new(None),
            #[cfg(feature = "code")]
            invocation_host: Mutex::new(None),
            background: Mutex::new(None),
            llm: None,
            avertissement_sans_service: None,
            avertissement_du_creux: None,
            avertissement_du_modele: None,
            avertissement_d_extension: None,
            embarqueur_a_retenter: None,
            prepared: std::sync::RwLock::new(Arc::new(prepared)),
            version: std::sync::atomic::AtomicU64::new(0),
            read_view: {
                catalog.publish_read_view();
                catalog.read_view_cell()
            },
            catalog: Arc::new(Mutex::new(catalog)),
            file_source: Some(file_source),
            garde: crate::backend_code::build_garde(&workspace),
            reactions: Mutex::new(None),
            cell_reactions: Mutex::new(HashMap::new()),
            miroir_reacteur: Mutex::new(None),
            watches: Mutex::new(Vec::new()),
            #[cfg(feature = "code")]
            layer_sync: Mutex::new(None),
            nodes_seen: Mutex::new(None),
            schedules: Default::default(),
            auto_reloads: std::sync::atomic::AtomicUsize::new(0),
            components_watch: Mutex::new(None),
            propositions: Default::default(),
            reaction_stop: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            runs_in_flight: crate::dataflow::RunsInFlight::new(),
            ecarts_des_fichiers: Mutex::new(None),
            resultat_arret: None,
        }
    }


    /// **Les outils de lecture rendent du JSON sur demande, et le même
    /// markdown sans elle** (l'IDE, page 05 §3.1, lot A1). Six graphes de
    /// lecture déclarent `format` (défaut `markdown`) ; la recherche rendait
    /// déjà sa liste structurée. Sans le paramètre et
    /// avec `format=markdown`, la réponse est la même octet pour octet — ce
    /// que lisent les agents ne bouge pas ; avec `format=json`, elle est
    /// structurée et porte ce dont une interface fait des liens (chemins,
    /// lignes, uuid).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_read_tools_render_json_on_request_and_the_same_markdown_without() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let graphes = ["read.mmd", "list.mmd", "grep.mmd", "usages.mmd", "impact.mmd", "callees.mmd", "search_workspace.mmd"];
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            for (outil, graphe) in [
                ("list_files", "list.mmd"),
                ("grep_files", "grep.mmd"),
                ("usages", "usages.mmd"),
                ("impact", "impact.mmd"),
                ("callees", "callees.mmd"),
            ] {
                m["tools"][outil] = json!({"graph": graphe, "policy": {"read_files": true}});
            }
            m["tools"]["read_file"] = json!({"graph": "read.mmd", "policy": {"read_files": true}});
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        for g in graphes {
            std::fs::copy(tools.join(g), dir.path().join(g)).unwrap();
        }
        std::fs::write(dir.path().join("sources/outils.rs"), "pub fn depart() {}\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        }
        let appels: [(&str, Value, &[&str]); 6] = [
            ("read_file", json!({"path": "outils.rs"}), &["\"scopes\"", "\"uuid\"", "\"start_line\""]),
            ("list_files", json!({}), &["\"path\"", "outils.rs", "\"indexed\""]),
            ("grep_files", json!({"pattern": "depart"}), &["\"path\"", "\"line\"", "\"uuid\""]),
            ("usages", json!({"name": "depart"}), &["\"uuid\"", "\"path\"", "outils.rs"]),
            // `main.rs` n'appelle `depart` que par le nom : impact et callees
            // le comptent sans le lister ; leur départ, lui, est structuré.
            ("impact", json!({"name": "depart"}), &["\"starts\"", "\"uuid\"", "outils.rs"]),
            ("callees", json!({"name": "main"}), &["\"starts\"", "\"uuid\"", "main.rs"]),
        ];
        for (outil, args, attendus) in appels {
            let avec = |format: Option<&str>| {
                let mut a = args.clone();
                if let Some(f) = format {
                    a["format"] = json!(f);
                }
                let mut r = backend.call(outil, a).unwrap_or_else(|e| panic!("{outil} {format:?} : {e}"));
                // `run` est l'identité de l'appel, pas sa réponse : chaque appel a le sien.
                assert!(r.as_object_mut().and_then(|o| o.remove("run")).is_some_and(|run| run.is_string()), "{outil} : la réponse porte son run");
                // The durations of the nodes are a measure of the call, not its answer: each call has its own.
                assert!(r.pointer_mut("/metadata").and_then(Value::as_object_mut).and_then(|m| m.remove("timings_ms")).is_some(), "{outil} : la réponse porte ses durées");
                r
            };
            let nu = avec(None);
            let markdown = avec(Some("markdown"));
            assert!(nu["result"].is_string(), "{outil} sans format rend du markdown : {nu}");
            assert_eq!(nu, markdown, "{outil} : sans format = format=markdown, la réponse entière");
            let structure = avec(Some("json"));
            assert!(
                structure["result"].is_object() || structure["result"].is_array(),
                "{outil} en json rend une structure : {}",
                structure["result"]
            );
            let texte = structure["result"].to_string();
            for a in attendus {
                assert!(texte.contains(a), "{outil} en json porte {a} : {}", &texte[..texte.len().min(600)]);
            }
        }
        // La recherche n'a pas besoin du paramètre : son `result` est déjà la
        // liste structurée (uuid, chemin, lignes), son markdown va à
        // `presentation`.
        let r = backend.call("search_code", json!({"query": "depart", "options": {}})).unwrap();
        assert!(r["result"].is_array() && r["presentation"].is_string(), "{r}");
        let texte = r["result"].to_string();
        assert!(texte.contains("\"uuid\"") && texte.contains("\"file_path\"") && texte.contains("\"start_line\""), "{texte}");
        // Un format inconnu est refusé, pas rendu en markdown sans le dire.
        assert!(backend.call("read_file", json!({"path": "outils.rs", "format": "html"})).is_err());
    }

    /// A code backend, its sources written, indexed, with `search_code`; `patch` edits its manifest.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn indexed_code_backend(files: &[(&str, &str)], patch: &dyn Fn(&mut Value)) -> (tempfile::TempDir, Backend) {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
            patch(m);
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        for (path, text) in files {
            std::fs::write(dir.path().join("sources").join(path), text).unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the manifest loads");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the index");
        }
        (dir, backend)
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn scope_positions(backend: &Backend) -> Option<bool> {
        let cat = backend.catalog.lock().unwrap();
        let table = cat.resolve_search_target(crate::code::SCOPE).unwrap().parent_table;
        cat.fts_handles().get(&table).expect("the full text of Scope").config.positions
    }

    /// **A manifest without `fts_positions` builds its full text without positions** (19 November 2026,
    /// c7, on the measure of the code base: −29 % on disk, every query under 100 ms, the same answers).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_manifest_without_fts_positions_builds_the_full_text_without_them() {
        let (_dir, backend) = indexed_code_backend(&[("outils.rs", "pub fn depart() {}\n")], &|_| {});
        assert_eq!(scope_positions(&backend), Some(false), "the light profile is the default");
        let (_dir, backend) = indexed_code_backend(&[("outils.rs", "pub fn depart() {}\n")], &|m| m["fts_positions"] = json!(true));
        assert_eq!(scope_positions(&backend), Some(true), "fts_positions: true keeps them");
    }

    /// **The bounds of lucivy's lookup cache come from the manifest** (lucivy 4.6.2, 5 December 2026): `fts.lookup_cache`
    /// sets them on the full-text indexes the backend creates; without it, lucivy's defaults (`None`).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_manifest_bounds_the_lookup_cache_of_the_full_text_it_creates() {
        let cache = |backend: &Backend| {
            let cat = backend.catalog.lock().unwrap();
            let table = cat.resolve_search_target(crate::code::SCOPE).unwrap().parent_table;
            let c = &cat.fts_handles().get(&table).expect("the full text of Scope").config;
            (c.lookup_cache_min_slots, c.lookup_cache_max_slots)
        };
        let (_dir, backend) = indexed_code_backend(&[("outils.rs", "pub fn depart() {}\n")], &|_| {});
        assert_eq!(cache(&backend), (None, None), "without fts.lookup_cache, lucivy's defaults");
        let (_dir, backend) = indexed_code_backend(&[("outils.rs", "pub fn depart() {}\n")], &|m| {
            m["fts"] = json!({"lookup_cache": {"min_slots": 1024, "max_slots": 8192}})
        });
        assert_eq!(cache(&backend), (Some(1024), Some(8192)), "fts.lookup_cache bounds the cache at the creation");
        let e = serde_json::from_value::<FtsPolicy>(json!({"lookup_cache": {"min": 1}})).unwrap_err().to_string();
        assert!(e.contains("min"), "an unknown key of fts.lookup_cache is refused: {e}");
    }

    /// **The same code search answers the same with and without positions** (19 November 2026): the light
    /// profile loses nothing a search of rag3weaver gives. `search_code` (lucivy's spans, their attachment to
    /// the chunks, the ranking, the rendering) on the same sources, one index with positions and one without:
    /// the same answer, byte for byte, for words, a phrase, a short word, a fuzzy word and several words.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_same_code_search_answers_the_same_with_and_without_positions() {
        let files: [(&str, &str); 3] = [
            ("compte.rs", "/// Compte les lignes d'un fichier, puis les mots.\npub fn compte_les_lignes(texte: &str) -> usize {\n    texte.lines().count()\n}\n\npub fn compte_les_mots(texte: &str) -> usize {\n    texte.split_whitespace().count()\n}\n"),
            ("commit.rs", "/// Le commit du plein texte : chaque commit publie les documents.\npub fn commit_le_plein_texte(n: usize) -> usize {\n    let commit = n + 1;\n    commit * 2\n}\n"),
            ("outils.rs", "pub fn depart() { let lignes = 3; let mots = lignes * 2; }\npub fn arrivee() -> &'static str { \"le plein texte compte les lignes\" }\n"),
        ];
        let answers = |positions: Option<bool>| {
            let (_dir, backend) = indexed_code_backend(&files, &move |m| {
                if let Some(p) = positions {
                    m["fts_positions"] = json!(p);
                }
            });
            let queries = ["compte les lignes", "\"plein texte\"", "commit", "lignse", "depart mots arrivee", "compte_les_mots"];
            let rendered: Vec<Value> = queries
                .iter()
                .map(|q| {
                    let mut r = backend.call("search_code", json!({"query": q, "options": {}})).unwrap_or_else(|e| panic!("{q}: {e}"));
                    r.as_object_mut().and_then(|o| o.remove("run"));
                    // The durations of the nodes are a measure of the call, not its answer.
                    r.pointer_mut("/metadata").and_then(Value::as_object_mut).and_then(|m| m.remove("timings_ms"));
                    // The two manifests differ by `fts_positions`: their template versions differ, and only that
                    // field. The hash is set aside; everything else, its reload number included, stays compared.
                    let hash = r.pointer_mut("/metadata/template").and_then(Value::as_object_mut).and_then(|t| t.remove("hash"));
                    assert!(hash.is_some(), "{q}: the answer says its template version: {r}");
                    assert!(r["result"].as_array().is_some_and(|a| !a.is_empty()), "{q} finds something: {r}");
                    r
                })
                .collect();
            (scope_positions(&backend), rendered)
        };
        let (with, kept) = answers(Some(true));
        let (without, light) = answers(None);
        assert_eq!((with, without), (Some(true), Some(false)), "one index with positions, one without");
        for (k, l) in kept.iter().zip(&light) {
            assert_eq!(k, l, "the same answer with and without positions");
        }
    }

    /// **A content copied in several files takes one place in `search_code`'s answer, its other files listed under
    /// it** (ticket « les dix premiers de search_code rendent plusieurs copies d'un même contenu », 14 November 2026):
    /// the same function in two files is one result, whose `copies` name the other file and line; the markdown says
    /// it too; a function that only resembles it keeps its own place.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_copied_content_takes_one_place_in_search_code_with_its_other_files_under_it() {
        let copied = "pub fn somme_des_valeurs(values: &[u32]) -> u32 {\n    values.iter().sum()\n}\n";
        let files: [(&str, &str); 3] = [
            ("copie_a.rs", copied),
            ("copie_b.rs", copied),
            ("autre.rs", "pub fn moyenne_des_valeurs(values: &[u32]) -> u32 {\n    values.iter().sum::<u32>() / values.len() as u32\n}\n"),
        ];
        let (_dir, backend) = indexed_code_backend(&files, &|_| {});
        let r = backend.call("search_code", json!({"query": "values", "options": {}})).expect("search_code");
        let results = r["result"].as_array().unwrap_or_else(|| panic!("a list: {r}"));
        let name = |x: &Value| x.to_string();
        let sums: Vec<&Value> = results.iter().filter(|x| name(x).contains("somme_des_valeurs")).collect();
        assert_eq!(sums.len(), 1, "the copied function takes one place: {}", Value::Array(results.clone()));
        let kept = sums[0]["data"]["file_path"].as_str().unwrap_or_else(|| panic!("a file_path: {}", sums[0]));
        let other = if kept.ends_with("copie_a.rs") { "copie_b.rs" } else { "copie_a.rs" };
        let copies = sums[0]["copies"].as_array().unwrap_or_else(|| panic!("its copies: {}", sums[0]));
        assert_eq!(copies.len(), 1, "{}", sums[0]);
        assert!(copies[0]["file_path"].as_str().is_some_and(|p| p.ends_with(other)) && copies[0]["start_line"].as_u64() == Some(1), "the copy names its file and line: {}", sums[0]);
        assert!(results.iter().any(|x| name(x).contains("moyenne_des_valeurs")), "a resembling function keeps its place: {r}");
        let md = r["presentation"].as_str().unwrap_or_default();
        assert!(md.contains(other), "the markdown names the other file: {md}");
    }

    /// La base des témoins de la vue (2a′-2) : une base à générations, un fichier de 150 fonctions
    /// distinctes (150 versions), indexé, et l'outil `search_code`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn base_de_la_vue() -> (tempfile::TempDir, Backend) {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        let corps: String = (0..150).map(|i| format!("pub fn fonction_{i}() -> u32 {{\n    {i} * 3 + 1\n}}\n\n")).collect();
        std::fs::write(dir.path().join("sources/beaucoup.rs"), corps).unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
            assert_eq!(crate::code::scope_form(&cat).unwrap(), crate::code::ScopeForm::Generations);
        }
        (dir, backend)
    }

    /// **A short declaration keeps its rank by its name among rivals that have both signals** (the bench, 20
    /// November 2026: `CONFIGS` fell from rank 1 to 26, `ROOT` from 2 to 40, while their full-text rank did not move:
    /// the fusion gave nothing for the dense signal they cannot have, and every rival with both passed them). A
    /// constant set aside from the vector, cited in the bodies of fifteen functions: found first by the full text
    /// alone, it must stay in the first three by the default signals.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_short_declaration_keeps_its_rank_by_its_name_among_rivals() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        // As `ROOT` on luciepc: the same short constant declared in several scripts (all set aside from the vector),
        // and functions that cite it, with both signals. The target is one declaration among its namesakes.
        let mut fichiers: Vec<(String, String)> = (0..6)
            .map(|k| (format!("script_{k}.py"), format!("SEUILS_DU_BANC = {{\"bas\": {k}, \"haut\": 9}}\n")))
            .collect();
        let mut regles = String::new();
        for i in 0..15 {
            regles.push_str(&format!(
                "def regler_{i}(v):\n    return SEUILS_DU_BANC[v] + SEUILS_DU_BANC[\"haut\"] * SEUILS_DU_BANC[\"bas\"] + {i}\n\n"
            ));
        }
        fichiers.push(("regles.py".to_string(), regles));
        for (f, texte) in &fichiers {
            std::fs::write(dir.path().join(format!("sources/{f}")), texte).unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            // The ingestion that embeds in line: the rivals carry their vectors, as on a base whose debt is paid.
            let mut cat = backend.catalog.lock().unwrap();
            cat.ingest_code(&crate::code::analyze("/banc", fichiers.clone())).expect("l'ingestion");
            let manque = cat.index_progress().map(|p| p.dense_missing()).unwrap_or(1);
            assert_eq!(manque, 0, "every chunk has its vector");
        }
        let rang = |options: serde_json::Value| {
            let r = backend.call("search_code", json!({"query": "SEUILS_DU_BANC", "options": options})).expect("search_code");
            let noms: Vec<String> = r["result"]
                .as_array()
                .unwrap_or(&Vec::new())
                .iter()
                .map(|l| format!("{}@{}", l["data"]["name"].as_str().unwrap_or(""), l["data"]["file_path"].as_str().unwrap_or("")))
                .collect();
            (noms.iter().position(|n| n.starts_with("SEUILS_DU_BANC@") && n.ends_with("script_3.py")), noms)
        };
        for options in [json!({"signals": ["dense"], "limit": 20, "format": "json"}), json!({"signals": ["bm25"], "limit": 20, "format": "json"}), json!({"limit": 20, "format": "json"})] {
            let (r, n) = rang(options.clone());
            eprintln!("[témoin] {options} : rang {r:?} : {n:?}");
        }
        let (par_le_texte, noms) = rang(json!({"signals": ["bm25"], "limit": 20, "format": "json"}));
        let par_le_texte = par_le_texte.unwrap_or_else(|| panic!("the full text finds the constant: {noms:?}"));
        let (par_defaut, noms) = rang(json!({"limit": 20, "format": "json"}));
        // The default signals rank it no worse than the full text alone: the dense signal it cannot have costs nothing.
        assert!(
            par_defaut.is_some_and(|r| r <= par_le_texte),
            "by the default signals, the constant keeps its full-text rank {par_le_texte}: {par_defaut:?} {noms:?}"
        );
    }

    /// **A search called without `options` answers with its defaults** (tty, scenario 1, 21 November 2026: `search_code`
    /// without `options` was refused, the client quoting the whole schema). Every shipped search tool takes `options`
    /// as optional, `{}` by default.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_search_without_options_answers_with_its_defaults() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let fichiers = vec![("depart.rs".to_string(), "pub fn depart() -> usize {\n    41 + 1\n}\n".to_string())];
        backend.catalog.lock().unwrap().ingest_code(&crate::code::analyze("/banc", fichiers)).expect("l'ingestion");
        let r = backend.call("search_code", json!({"query": "depart"})).unwrap_or_else(|e| panic!("search_code without options: {e}"));
        assert!(r.to_string().contains("depart"), "{r}");
        for gabarit in ["search_workspace.mmd", "atelier_search_code.mmd", "search_structured.mmd", "search_dense_related.mmd", "search_related_scoped.mmd"] {
            let texte = std::fs::read_to_string(tools.join(gabarit)).unwrap();
            assert!(!texte.contains("%% param: options json!"), "{gabarit} still requires options");
        }
    }

    /// **A short `variable` is not a vector candidate, and keeps its full text** (c7, 20 November 2026: since the content
    /// of a scope is bounded to its node's bytes, 57bfc142bf, a Python `variable` of one statement on a line `a;b;c`
    /// carries 18 characters, `s=index.read_text()`, and wins by the vector alone — luciepc's 88 %). Its chunks go;
    /// its full-text document stays, so a short constant is still found by its name; the reopening's guard rebuilds
    /// nothing.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_short_variable_has_no_chunk_and_keeps_its_full_text() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        std::fs::write(
            dir.path().join("sources/plant.py"),
            "import pathlib\nindex = pathlib.Path('index.html'); s=index.read_text(); print(len(s))\nPLANTE_MAX_KG = 1024\nseuil_de_la_plante = 7\n\ndef aire(x): return x * x\n\n\
             def mesurer_la_plante(hauteur, largeur):\n    \"\"\"La surface d'une feuille de la plante, en centimetres carres.\"\"\"\n\
                 surface = hauteur * largeur * 0.5\n    return surface + PLANTE_MAX_KG / 1000.0\n",
        )
        .unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let source = backend.file_source.clone().unwrap();
        {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        }
        // The variables of the file and their chunks, by the table that carries the chunks.
        let (table, chunks) = {
            let cat = backend.catalog.lock().unwrap();
            let t = crate::code::SCOPE_CONTENT;
            let r = cat
                .execute_raw(&format!(
                    "MATCH (v:{t}) WHERE v.scope_type = 'variable' OPTIONAL MATCH (c:{t}_Chunk)-[:{t}_CHUNKED_FROM]->(v) \
                     RETURN v.name, v.content, count(c)"
                ))
                .expect("the variables");
            (t, r.rows)
        };
        let _ = table;
        // A short constant too (a type of its own in codeparsers): the rule is by size, not by type (Lucie, 10 h 36).
        let constante = {
            let cat = backend.catalog.lock().unwrap();
            let t = crate::code::SCOPE_CONTENT;
            cat.execute_raw(&format!(
                "MATCH (v:{t}) WHERE v.name = 'PLANTE_MAX_KG' OPTIONAL MATCH (c:{t}_Chunk)-[:{t}_CHUNKED_FROM]->(v) RETURN v.scope_type, count(c)"
            ))
            .expect("the constant")
            .rows
        };
        assert!(!constante.is_empty(), "the short constant is a scope");
        assert!(
            constante.iter().all(|l| l.get(1).and_then(|v| v.as_i64()) == Some(0)),
            "a short constant is a leaf under the threshold: no chunk, whatever its type: {constante:?}"
        );
        // A short function keeps its vector: its name and body carry a meaning (c7, 20 November 2026: the rule holds
        // for the declarations of a value, by size whatever their type among them, not for the callables).
        let fonction = {
            let cat = backend.catalog.lock().unwrap();
            let t = crate::code::SCOPE_CONTENT;
            cat.execute_raw(&format!(
                "MATCH (v:{t}) WHERE v.name = 'aire' OPTIONAL MATCH (c:{t}_Chunk)-[:{t}_CHUNKED_FROM]->(v) RETURN v.scope_type, count(c)"
            ))
            .expect("the function")
            .rows
        };
        assert!(
            !fonction.is_empty() && fonction.iter().all(|l| l.get(1).and_then(|v| v.as_i64()).unwrap_or(0) > 0),
            "a short function keeps its chunk: {fonction:?}"
        );
        let vues: Vec<String> = chunks.iter().map(|l| format!("{:?}", l)).collect();
        assert!(!chunks.is_empty(), "the file has variables: {vues:?}");
        let avec_morceau: Vec<&Vec<crate::connection::CypherValue>> = chunks.iter().filter(|l| l.get(2).and_then(|v| v.as_i64()).unwrap_or(0) > 0).collect();
        assert!(avec_morceau.is_empty(), "a short variable is not a vector candidate, yet has chunks: {avec_morceau:?}");
        // Found by its name all the same: its full-text document stays.
        // A short `variable` (not a constant, which has its own type) found by its name, by the full text alone.
        // By the default signals, as the bench plays them (its red of 20 November 2026: 12 short names of 14 left the
        // top 10), and by the full text alone; rank ≤ 3 either way.
        for nom in ["seuil_de_la_plante", "PLANTE_MAX_KG"] {
            for options in [json!({"limit": 10, "format": "json"}), json!({"signals": ["bm25"], "limit": 10, "format": "json"})] {
                let r = backend.call("search_code", json!({"query": nom, "options": options})).expect("search_code");
                let noms: Vec<String> = r["result"].as_array().unwrap_or(&Vec::new()).iter().map(|l| l["data"]["name"].as_str().unwrap_or("").to_string()).collect();
                let rang = noms.iter().position(|n| n == nom);
                assert!(rang.is_some_and(|r| r < 3), "the short {nom} is found by its name (options {options}), rank {rang:?}: {noms:?}");
            }
        }
        // The reopening's guard rebuilds nothing: the variable kept its document.
        let mut cat = backend.catalog.lock().unwrap();
        let comptes = cat.comptes_du_plein_texte();
        assert!(comptes.iter().all(|(_, d, l)| d == l), "documents and candidate rows: {comptes:?}");
        assert!(cat.check_fts_counts().expect("the guard").is_empty(), "the reopening's guard rebuilds; counts {comptes:?}");
    }

    /// **A code base chunked for granite has no chunk over its window** (ticket of embarquement, 20 November 2026), on
    /// the densest of the engine's headers, scope by scope as the index cuts them. Every chunk written is counted by
    /// granite's own tokenizer.
    #[cfg(all(feature = "code", feature = "rag3db-native", feature = "token-count"))]
    #[test]
    fn a_code_base_chunked_for_granite_has_no_chunk_over_its_window() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|_| {});
        drop(p);
        let moteur = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src/include");
        for (i, f) in ["common/null_mask.h", "common/types/types.h", "common/types/int128_t.h", "common/types/uint128_t.h"].iter().enumerate() {
            let texte = std::fs::read_to_string(moteur.join(f)).unwrap_or_else(|e| panic!("{f}: {e}"));
            std::fs::write(dir.path().join(format!("sources/dense{i}.h")), texte).unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let decoupage = crate::code::scope_chunking_for(crate::code::CONTAINER_MIN_CHARS, crate::code::VARIABLE_MIN_CHARS, ["granite-278m"]);
        let backend = backend_de_code_decoupe(dir.path(), prepared, Box::new(crate::embedder::HashEmbedder::new(8)), decoupage);
        let compte = crate::tokens::counter("granite-278m").unwrap_or_else(|e| panic!("the witness counts with granite's tokenizer: {e}"));
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        let table = format!("{}_Chunk", crate::code::SCOPE_CONTENT);
        let r = cat.execute_raw(&format!("MATCH (c:`{table}`) WHERE c._text <> '' RETURN c._text")).expect("the chunks");
        let textes: Vec<String> = r.rows.iter().filter_map(|l| l.first().and_then(|v| v.as_str()).map(str::to_string)).collect();
        assert!(textes.len() > 50, "the dense headers give chunks: {}", textes.len());
        let trop: Vec<usize> = textes.iter().map(|t| compte(t)).filter(|n| *n > 512).collect();
        assert!(trop.is_empty(), "{} chunks of {} over granite's 512 tokens: {trop:?}", trop.len(), textes.len());
    }

    /// **A folded container is not a search candidate** (2.12, ticket of 16 November 2026, « un scope de namespace
    /// passe devant une classe du même nom »; c7's rule: a `namespace` or `module` whose folded content and
    /// docstring together are shorter than `workspace.container_min_chars`, 80 by default, is in neither the full
    /// text nor the chunks). Thirty headers each open `namespace zorg {` around one class: thirty folded scopes
    /// named exactly « zorg ». `api.h` holds a documented `struct zorg_database` and a documented `namespace zorg`.
    /// The query « zorg », by the default signals: the struct is in the first ten, the documented namespace stays
    /// a candidate, and no folded namespace is a result.
    /// **A base whose containers are set aside keeps its full text at its reopening** (the repetition of G, 20
    /// November 2026: « 67 610 documents pour 75 246 lignes — index rebâti depuis les lignes » at every opening, and
    /// three `en_fichiers` tests of e2e_tx_par_paquet_arret red on master). A container set aside has no document by
    /// design: the count guard compares the documents with the **candidate** rows.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_base_with_containers_set_aside_keeps_its_full_text_at_its_reopening() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|_| {});
        drop(p);
        for i in 0..12 {
            std::fs::write(
                dir.path().join(format!("sources/h{i}.h")),
                format!("#pragma once\n\nnamespace zorg {{\nclass Thing{i} {{\n  int a{i};\n  int b{i};\n}};\n}}\n"),
            )
            .unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        let rapport = crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        let _ = rapport;
        let comptes = cat.comptes_du_plein_texte();
        let ecarts: Vec<_> = comptes.iter().filter(|(_, d, l)| d != l).collect();
        assert!(ecarts.is_empty(), "documents and candidate rows differ after the index: {ecarts:?}");
        // The reopening's guard rebuilds nothing.
        let a_rebatir = cat.check_fts_counts().expect("the guard");
        assert!(a_rebatir.is_empty(), "the reopening's guard rebuilds {a_rebatir:?}; counts {comptes:?}");
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_folded_container_is_not_a_search_candidate() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        for i in 0..30 {
            std::fs::write(
                dir.path().join(format!("sources/h{i}.h")),
                format!("#pragma once\n\nnamespace zorg {{\nclass Thing{i} {{\n  int a{i};\n  int b{i};\n}};\n}}\n"),
            )
            .unwrap();
        }
        // **The case of the bench** (c7, 19 November 2026): the outer namespace of a real header carries only a forward
        // declaration in a nested namespace and the folded inner namespace; past 80 characters by its structure
        // alone. The real `src/include/binder/bound_standalone_call.h`, « rag3db » renamed « zorg ».
        std::fs::write(dir.path().join("sources/bound_standalone_call.h"), "#pragma once\n\n#include \"binder/bound_statement.h\"\n#include \"binder/expression/expression.h\"\n\nnamespace zorg {\nnamespace main {\nstruct Option;\n}\nnamespace binder {\n\nclass BoundStandaloneCall final : public BoundStatement {\n    static constexpr common::StatementType type_ = common::StatementType::STANDALONE_CALL;\n\npublic:\n    BoundStandaloneCall(const main::Option* option, std::shared_ptr<Expression> optionValue)\n        : BoundStatement{type_, BoundStatementResult::createEmptyResult()}, option{option},\n          optionValue{std::move(optionValue)} {}\n\n    const main::Option* getOption() const { return option; }\n\n    std::shared_ptr<Expression> getOptionValue() const { return optionValue; }\n\nprivate:\n    const main::Option* option;\n    std::shared_ptr<Expression> optionValue;\n};\n\n} // namespace binder\n} // namespace zorg\n").unwrap();
        std::fs::write(
            dir.path().join("sources/api.h"),
            "#pragma once\n\n/// The zorg engine: the public API of zorg, its handle and its state.\nnamespace zorg {\nint version();\n}\n\n\
             /// A zorg database: the handle to an open zorg store.\nstruct zorg_database {\n  void* handle;\n  int state;\n};\n",
        )
        .unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        }
        let r = backend.call("search_code", json!({"query": "zorg", "options": {"signals": ["bm25"], "limit": 50, "format": "json"}})).expect("search_code");
        for l in r["result"].as_array().unwrap_or(&Vec::new()) {
            if l["data"]["scope_type"] == "namespace" {
                let c = l["data"]["content"].as_str().unwrap_or("");
                eprintln!("[témoin] namespace {} de {} : {} caractères : {c:?}", l["data"]["name"], l["data"]["file_path"], c.chars().count());
            }
        }
        let lignes: Vec<(String, String, String)> = r["result"]
            .as_array()
            .unwrap_or(&Vec::new())
            .iter()
            .map(|l| {
                let d = &l["data"];
                (d["name"].as_str().unwrap_or("").to_string(), d["scope_type"].as_str().unwrap_or("").to_string(), d["file_path"].as_str().unwrap_or("").to_string())
            })
            .collect();
        assert!(lignes.iter().take(10).any(|(n, _, _)| n == "zorg_database"), "the struct is in the first ten: {lignes:?}");
        assert!(
            !lignes.iter().any(|(n, t, f)| n == "zorg" && t == "namespace" && f != "api.h"),
            "no folded namespace is a result: {lignes:?}"
        );
        assert!(lignes.iter().any(|(n, t, f)| n == "zorg" && t == "namespace" && f == "api.h"), "the documented namespace stays a candidate: {lignes:?}");
    }

    /// **A base indexed before the rule loses its folded containers at the next index** (2.12, c7's gesture): the
    /// versions of a base written before the rule keep their render, and the writer would never rewrite them. The
    /// gesture at the start of a sync takes them out of the full text and their chunks, counts them, and a second
    /// sync removes nothing. A gesture with another threshold than the base's is refused, naming both.
    /// **Scopes left without their `File` are retired by the next full sync** (G and codeparsers, 20 November 2026:
    /// on the repository's live base, `templates/ide/app/app.js` had 160 visible scopes since rank 0, no `File` under any
    /// version and no `DEFINED_IN`, while the minified rule set it aside; the sync read the indexed files from the
    /// `File` rows only, so that path was neither set aside nor gone for it, forever). Two files indexed; the `File` of
    /// one removed by hand, as the base was left; that file then leaves the disk; a full sync retires its scopes.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn scopes_left_without_their_file_are_retired_by_the_next_sync() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|_| {});
        drop(p);
        std::fs::write(dir.path().join("sources/garde.rs"), "pub fn garde() -> u32 {\n    1\n}\n").unwrap();
        std::fs::write(dir.path().join("sources/orphelin.rs"), "pub fn orpheline_un() -> u32 {\n    1\n}\npub fn orpheline_deux() -> u32 {\n    2\n}\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("le premier index");
        let scopes_visibles = |cat: &Catalog| -> i64 {
            cat.execute_raw(&format!(
                "MATCH (s:{}) WHERE s.file_path ENDS WITH 'orphelin.rs' AND s._jusqu_a IS NULL RETURN count(s)",
                crate::code::SCOPE
            ))
            .unwrap()
            .rows[0][0]
            .as_i64()
            .unwrap_or(-1)
        };
        assert!(scopes_visibles(&cat) >= 2, "the file's scopes are indexed");
        // The base as it was left: the scopes, and no `File` for their path under any version.
        cat.execute_raw(&format!("MATCH (f:{}) WHERE f.path ENDS WITH 'orphelin.rs' DETACH DELETE f", crate::code::FILE)).unwrap();
        std::fs::remove_file(dir.path().join("sources/orphelin.rs")).unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the next full sync");
        assert_eq!(scopes_visibles(&cat), 0, "the scopes left without their file are retired");
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_base_indexed_before_the_rule_loses_its_folded_containers() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        for i in 0..12 {
            std::fs::write(dir.path().join(format!("sources/h{i}.h")), format!("#pragma once\n\nnamespace zorg {{\nclass Thing{i} {{\n  int a{i};\n}};\n}}\n")).unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let regle = backend.catalog.lock().unwrap().entity_config(crate::code::SCOPE_CONTENT).and_then(|c| c.chunking.not_candidate.first().cloned()).expect("the rule is declared");
        let source = backend.file_source.clone().unwrap();
        let replies = |backend: &Backend| -> usize {
            let r = backend.call("search_code", json!({"query": "zorg", "options": {"signals": ["bm25"], "limit": 20, "format": "json"}})).expect("search_code");
            r["result"].as_array().map(|a| a.iter().filter(|l| l["data"]["scope_type"] == "namespace").count()).unwrap_or(0)
        };
        // Before the rule: the folded namespaces are indexed.
        {
            let mut cat = backend.catalog.lock().unwrap();
            cat.poser_la_regle_des_non_candidats(crate::code::SCOPE_CONTENT, None);
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the index before the rule");
        }
        assert!(replies(&backend) >= 10, "before the rule, the folded namespaces are results");
        // A host that has just opened the base: no full-text handle yet (they open at their first use).
        backend.catalog.lock().unwrap().fermer_les_poignees_du_plein_texte();
        // Under the rule: the next index sets them aside, and says how many — **whatever path the sync takes**. Here a
        // source the base has never indexed (the bench, 19 November 2026: a source repointed for the measure), so the
        // snapshot path, not the writer's.
        let ecartees = {
            let mut cat = backend.catalog.lock().unwrap();
            cat.poser_la_regle_des_non_candidats(crate::code::SCOPE_CONTENT, Some(regle.clone()));
            let autre = crate::code_tools::Snapshot::new("autre", [("autre.rs".to_string(), "pub fn autre() {}\n".to_string())]);
            crate::code_sync::sync_source(&mut cat, &autre, &Default::default(), &mut |_| {}).expect("an index of another source under the rule").non_candidates_set_aside
        };
        assert!(ecartees >= 10, "the gesture counts the versions it set aside: {ecartees}");
        assert_eq!(replies(&backend), 0, "no folded namespace is a result after the gesture");
        // Replayable: nothing left to set aside.
        let encore = {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the index again").non_candidates_set_aside
        };
        assert_eq!(encore, 0, "a second gesture removes nothing");
        // The threshold is the base's.
        let mut cat = backend.catalog.lock().unwrap();
        cat.poser_la_regle_des_non_candidats(crate::code::SCOPE_CONTENT, Some(crate::config::NotCandidate { min_chars: 50, ..regle }));
        let refus = cat.set_aside_non_candidates(crate::code::SCOPE_CONTENT).expect_err("another threshold is refused");
        assert!(refus.to_string().contains("80") && refus.to_string().contains("50"), "the refusal names both thresholds: {refus}");
    }

    /// **lucivy 4.4.0 : un plein texte étiqueté reçoit encore les écritures et le geste** (21 novembre 2026). Sur un
    /// index qui a reçu un `commit_tagged`, lucivy refuse `commit()` ; les commits de rag3weaver qui ne créent pas de
    /// version (le tampon d'écriture, le nœud de flush, le geste des non-candidats, les rebâtis) passent par
    /// `commit_keeping_generation()`, et la génération reste celle qu'ils ont trouvée.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_tagged_full_text_index_keeps_taking_the_writes_and_the_gesture() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        std::fs::copy(tools.join("search_workspace.mmd"), dir.path().join("search_workspace.mmd")).unwrap();
        for i in 0..12 {
            std::fs::write(dir.path().join(format!("sources/h{i}.h")), format!("#pragma once\n\nnamespace zorg {{\nclass Thing{i} {{\n  int a{i};\n}};\n}}\n")).unwrap();
        }
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        let regle = backend.catalog.lock().unwrap().entity_config(crate::code::SCOPE_CONTENT).and_then(|c| c.chunking.not_candidate.first().cloned()).expect("the rule is declared");
        let source = backend.file_source.clone().unwrap();
        {
            let mut cat = backend.catalog.lock().unwrap();
            cat.poser_la_regle_des_non_candidats(crate::code::SCOPE_CONTENT, None);
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the first index");
            // The caller's database names generation 1: every full-text index is tagged.
            for (entity, h) in cat.fts_handles() {
                h.commit_tagged(1).unwrap_or_else(|e| panic!("commit_tagged(1) on {entity}: {e}"));
            }
        }
        let tagged: Vec<String> = backend.catalog.lock().unwrap().fts_handles().keys().cloned().collect();
        assert!(!tagged.is_empty(), "the first index opened full-text indexes");
        // The writes: a file changes, the next index writes and commits its full text.
        std::fs::write(dir.path().join("sources/h0.h"), "#pragma once\n\nnamespace zorg {\nclass Changed0 {\n  int b0;\n};\n}\n").unwrap();
        {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("an index of a changed file, on tagged full-text indexes");
        }
        let r = backend.call("search_code", json!({"query": "Changed0", "options": {"signals": ["bm25"], "limit": 5, "format": "json"}})).expect("search_code");
        assert!(r["result"].as_array().is_some_and(|a| !a.is_empty()), "the changed file is found: {r}");
        // The gesture: under the rule, the next index sets the folded containers aside and commits.
        let ecartees = {
            let mut cat = backend.catalog.lock().unwrap();
            cat.poser_la_regle_des_non_candidats(crate::code::SCOPE_CONTENT, Some(regle));
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the gesture on tagged full-text indexes").non_candidates_set_aside
        };
        assert!(ecartees >= 10, "the gesture sets the folded containers aside: {ecartees}");
        // No commit made a new generation: each index is where the caller tagged it.
        let cat = backend.catalog.lock().unwrap();
        for (entity, h) in cat.fts_handles() {
            if tagged.contains(entity) {
                assert_eq!(h.tagged_generations().unwrap_or_else(|e| panic!("{entity}: {e}")), (vec![1], 1), "{entity} stays at generation 1");
            }
        }
    }

    /// **Témoin 1 de la vue : aucune projection n'écrit de liste** (2a′-2, page 05, § 5). Une recherche
    /// dense filtrée par chemin, sur une base à générations, projette un Cypher court : moins de 4 Kio,
    /// quelle que soit la taille de la base. Aujourd'hui, le masque des versions y est écrit en clair.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn une_recherche_dense_filtree_ne_projette_aucune_liste() {
        use std::sync::atomic::Ordering;
        let (_dir, backend) = base_de_la_vue();
        let avant = crate::rag3db_search_backend::PROJECTIONS_POSEES.load(Ordering::Relaxed);
        let r = backend
            .call("search_code", json!({"query": "fonction", "options": {"signals": ["vector"]}, "scope": "beaucoup.rs"}))
            .expect("search_code");
        assert!(
            crate::rag3db_search_backend::PROJECTIONS_POSEES.load(Ordering::Relaxed) > avant,
            "la recherche dense filtrée n'a rien projeté : le témoin ne prouve rien ({r})"
        );
        let plus_long = crate::rag3db_search_backend::PLUS_LONG_CYPHER_PROJETE.load(Ordering::Relaxed);
        assert!(plus_long <= 4096, "une projection de {plus_long} octets : une liste s'écrit encore en clair");
    }

    /// **Témoin 3 de la vue : le masque ne se résout plus par liste** (2a′-2, page 05, § 5, au mot de
    /// c7). Deux recherches lexicales filtrées, sur une base à générations, ne résolvent jamais le masque
    /// des versions en liste (`derived_references` par lots, puis `_uuid IN [...]`) : le masque est un
    /// prédicat. Aujourd'hui, chaque recherche le résout en liste.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn le_masque_ne_se_resout_plus_par_liste() {
        let (_dir, backend) = base_de_la_vue();
        let avant = backend.catalog.lock().unwrap().resolutions_du_masque().expect("une base à générations");
        for _ in 0..2 {
            backend
                .call("search_code", json!({"query": "fonction", "options": {"signals": ["bm25"]}, "scope": "beaucoup.rs"}))
                .expect("search_code");
        }
        let apres = backend.catalog.lock().unwrap().resolutions_du_masque().unwrap();
        assert_eq!(apres - avant, 0, "le masque des versions s'est résolu {} fois en liste pour deux recherches", apres - avant);
    }

    /// **Une recherche lexicale sans filtre ne perd pas la ligne visible au profit de l'histoire** (ED,
    /// 16 novembre, la question de c7 : un filtre après coup ôte, il ne promeut pas). La visibilité arrive
    /// au nœud BM25 en condition de filtre explicite, et descend donc en `allowed_ids`, avant le top-k. Le
    /// témoin la garde. `depart` mentionne d'abord « zorglub »
    /// quatre fois, en un corps court, sous trois générations publiées ; à la quatrième, il le mentionne une
    /// fois dans un long corps. La version fermée classe mieux ; la recherche lexicale sans filtre à un résultat rend la
    /// ligne ouverte, pas zéro.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn une_recherche_lexicale_sans_filtre_ne_perd_pas_la_ligne_visible() {
        let (dir, backend) = base_de_la_vue();
        let source = backend.file_source.clone().unwrap();
        // Trois versions fermées mieux classées que l'ouverte : plus que les deux candidats que lucivy rend
        // pour un résultat (`budget_de_recherche`, deux fois la limite).
        let neuf = format!("pub fn depart() {{\n    // zorglub, puis {}\n}}\n", "beaucoup d'autres mots qui allongent le corps ".repeat(12));
        let versions: Vec<(String, String)> = ["un", "deux", "trois"]
            .iter()
            .enumerate()
            .map(|(i, m)| (format!("c{}", i + 1), format!("pub fn depart() {{\n    // zorglub zorglub zorglub zorglub {m}\n}}\n")))
            .chain(std::iter::once(("c4".to_string(), neuf.clone())))
            .collect();
        for (rang, texte) in versions {
            let rang = rang.as_str();
            std::fs::write(dir.path().join("sources/outils.rs"), &texte).unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_tools::reingest_file(&mut cat, source.as_ref(), "outils.rs", &texte).expect("la réindexation");
            cat.publier_la_generation(rang, 0).expect("publier");
        }
        let fermees = backend.catalog.lock().unwrap().conn().execute("MATCH (s:Scope) WHERE s.name = 'depart' AND s._jusqu_a IS NOT NULL RETURN count(*)").unwrap().rows[0][0].as_i64();
        assert_eq!(fermees, Some(3), "trois lignes fermées de depart : le témoin a de quoi perdre");
        let r = backend
            .call("search_code", json!({"query": "zorglub", "options": {"signals": ["bm25"], "limit": 1}}))
            .expect("search_code");
        let rendu = r.to_string();
        assert!(rendu.contains("allongent"), "la recherche sans filtre rend la ligne ouverte de depart : {rendu}");
    }

    /// **Ties keep the same order from a rewritten base to a fresh one** (lucivy's ticket of 16 November 2026: strict
    /// ties of `search_code` changed rank between the migrated copy and the fresh index). Six twin scopes, the same
    /// score: in X they are written, published, then rewritten (their rows are reborn, their uuid carries `_depuis`);
    /// in Y the final contents are written once. A lexical `search_code` gives them in the same order in both.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn ties_keep_the_same_order_from_a_rewritten_base_to_a_fresh_one() {
        let twin = |k: usize, word: &str| format!("pub fn tie_{k}() {{\n    // zorglub {word}\n}}\n");
        let names_in_order = |backend: &Backend| -> Vec<String> {
            let r = backend
                .call("search_code", json!({"query": "zorglub", "options": {"signals": ["bm25"], "limit": 10, "format": "json"}}))
                .expect("search_code");
            let rendu = r.to_string();
            let mut names: Vec<String> = Vec::new();
            for k in 1..=6 {
                let name = format!("tie_{k}");
                if let Some(at) = rendu.find(&format!("\"name\":\"{name}\"")) {
                    names.push(format!("{at:08}:{name}"));
                }
            }
            names.sort();
            names.into_iter().map(|n| n.split(':').nth(1).unwrap().to_string()).collect()
        };
        let write = |dir: &std::path::Path, backend: &Backend, word: &str| {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            for k in 1..=6 {
                let texte = twin(k, word);
                let chemin = format!("tie_{k}.rs");
                std::fs::write(dir.join("sources").join(&chemin), &texte).unwrap();
                crate::code_tools::reingest_file(&mut cat, source.as_ref(), &chemin, &texte).expect("reingest");
            }
        };
        let (dx, x) = base_de_la_vue();
        write(dx.path(), &x, "first");
        x.catalog.lock().unwrap().publier_la_generation("c1", 0).expect("publish");
        write(dx.path(), &x, "final");
        let (dy, y) = base_de_la_vue();
        write(dy.path(), &y, "final");
        let (in_x, in_y) = (names_in_order(&x), names_in_order(&y));
        assert_eq!(in_x.len(), 6, "the six ties are found: {in_x:?}");
        assert_eq!(in_x, in_y, "the same order of ties in the rewritten base and in the fresh one");
    }

    /// **Témoin 0 de 2a′ : la non-fuite** (page 03, § 4). Chaque ligne de `Scope` et de `File` est
    /// recopiée deux fois, avec ses arêtes : dans une autre couche, et retirée au rang lu. Aucune
    /// des deux copies n'est visible ; les outils de lecture rendent donc, au caractère près, ce
    /// qu'ils rendaient avant. Les arêtes elles-mêmes n'ont pas de prédicat avant 2a′-2 : la copie
    /// d'une arête n'est atteinte que par son bout recopié, que le prédicat du nœud écarte.
    /// `outline` n'y est pas : son plan ne se charge pas dans ce gabarit, qui ne déclare pas `Scope`
    /// au chargement du manifeste ; il passe par `run_read_plan`, que le témoin 4 tient.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn une_generation_invisible_ne_change_aucune_reponse_des_outils() {
        use crate::connection::{CypherValue, QueryParam};
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let graphes = ["read.mmd", "list.mmd", "grep.mmd", "usages.mmd", "impact.mmd", "callees.mmd", "search_workspace.mmd"];
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            for (outil, graphe) in [
                ("list_files", "list.mmd"),
                ("grep_files", "grep.mmd"),
                ("usages", "usages.mmd"),
                ("impact", "impact.mmd"),
                ("callees", "callees.mmd"),
                ("read_file", "read.mmd"),
            ] {
                m["tools"][outil] = json!({"graph": graphe, "policy": {"read_files": true}});
            }
            m["tools"]["search_code"] =
                json!({"graph": "search_workspace.mmd", "bindings": {"target": "Scope"}, "policy": {"read_files": true}});
        });
        drop(p);
        for g in graphes {
            std::fs::copy(tools.join(g), dir.path().join(g)).unwrap();
        }
        std::fs::write(dir.path().join("sources/outils.rs"), "pub fn depart() {}\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        }
        let appels: Vec<(&str, Value)> = vec![
            ("read_file", json!({"path": "outils.rs", "format": "json"})),
            ("read_file", json!({"path": "main.rs"})),
            ("list_files", json!({"format": "json"})),
            ("grep_files", json!({"pattern": "depart", "format": "json"})),
            ("usages", json!({"name": "depart", "format": "json"})),
            ("impact", json!({"name": "depart", "format": "json"})),
            ("callees", json!({"name": "main", "format": "json"})),
            ("search_code", json!({"query": "depart", "options": {}})),
        ];
        let reponses = || -> Vec<String> {
            appels
                .iter()
                .map(|(outil, args)| {
                    let mut r = backend.call(outil, args.clone()).unwrap_or_else(|e| panic!("{outil} : {e}"));
                    r.as_object_mut().map(|o| o.remove("run"));
                    // The durations of the nodes are a measure of the call, not its answer.
                    r.pointer_mut("/metadata").and_then(Value::as_object_mut).map(|m| m.remove("timings_ms"));
                    format!("{outil} {args} → {r}")
                })
                .collect()
        };
        let avant = reponses();
        assert!(avant.iter().any(|r| r.starts_with("usages") && r.contains("main.rs")), "le témoin a de quoi fuir : {avant:#?}");

        {
            let mut cat = backend.catalog.lock().unwrap();
            let conn = cat.conn();
            let lire = |q: &str, params: &[QueryParam]| conn.execute_with_params(q, params).unwrap_or_else(|e| panic!("{q} : {e}"));
            // (suffixe d'uuid, couche, rang retiré)
            let copies = [("-autre", "autre", None), ("-retiree", crate::code::COUCHE_DU_BACKEND, Some(0i64))];
            let internes = ["_label", "_id", "_src", "_dst"];
            let creer = |label: &str, mut props: std::collections::BTreeMap<String, CypherValue>| {
                props.retain(|k, v| !internes.contains(&k.as_str()) && !matches!(v, CypherValue::Null));
                let noms: Vec<String> = props.keys().cloned().collect();
                let liste = noms.iter().enumerate().map(|(i, k)| format!("`{k}`: $p{i}")).collect::<Vec<_>>().join(", ");
                let params: Vec<QueryParam> = noms.iter().enumerate().map(|(i, k)| QueryParam::new(format!("p{i}"), props[k].clone())).collect();
                lire(&format!("CREATE (:`{label}` {{{liste}}})"), &params);
            };
            let mut lignes = 0;
            for table in [crate::code::FILE, crate::code::SCOPE] {
                let rows = lire(&format!("MATCH (n:`{table}`) RETURN n"), &[]);
                for row in &rows.rows {
                    let Some(CypherValue::Map(n)) = row.first() else { panic!("{table} : {row:?}") };
                    let uuid = n["_uuid"].as_str().unwrap().to_string();
                    for (suffixe, couche, retire) in copies {
                        let mut c = n.clone();
                        c.insert("_uuid".into(), CypherValue::String(format!("{uuid}{suffixe}")));
                        c.insert(crate::generations::COUCHE.into(), CypherValue::String(couche.into()));
                        if let Some(r) = retire {
                            c.insert(crate::generations::JUSQU_A.into(), CypherValue::Int(r));
                        }
                        creer(table, c);
                        lignes += 1;
                    }
                }
            }
            // Les arêtes qui touchent une ligne recopiée, recopiées vers (ou depuis) sa copie.
            let mut aretes = 0;
            for rel in cat.relation_names() {
                let rows = lire(
                    &format!("MATCH (a)-[r:`{rel}`]->(b) WHERE label(a) IN ['File', 'Scope'] OR label(b) IN ['File', 'Scope'] RETURN label(a), a._uuid, label(b), b._uuid, r"),
                    &[],
                );
                for row in &rows.rows {
                    let s = |i: usize| row[i].as_str().unwrap().to_string();
                    let (la, ua, lb, ub) = (s(0), s(1), s(2), s(3));
                    let Some(CypherValue::Map(mut props)) = row.get(4).cloned() else { panic!("{rel} : {row:?}") };
                    props.retain(|k, v| !internes.contains(&k.as_str()) && !matches!(v, CypherValue::Null));
                    let noms: Vec<String> = props.keys().cloned().collect();
                    let liste = noms.iter().enumerate().map(|(i, k)| format!("`{k}`: $p{i}")).collect::<Vec<_>>().join(", ");
                    for (suffixe, _, _) in copies {
                        let recopie = |l: &str, u: &str| if ["File", "Scope"].contains(&l) { format!("{u}{suffixe}") } else { u.to_string() };
                        let mut params: Vec<QueryParam> = noms.iter().enumerate().map(|(i, k)| QueryParam::new(format!("p{i}"), props[k].clone())).collect();
                        params.push(QueryParam::new("a", CypherValue::String(recopie(&la, &ua))));
                        params.push(QueryParam::new("b", CypherValue::String(recopie(&lb, &ub))));
                        lire(&format!("MATCH (a:`{la}` {{_uuid: $a}}), (b:`{lb}` {{_uuid: $b}}) CREATE (a)-[:`{rel}` {{{liste}}}]->(b)"), &params);
                        aretes += 1;
                    }
                }
            }
            assert!(lignes > 0 && aretes > 0, "rien de recopié : {lignes} lignes, {aretes} arêtes");
            cat.marquer_des_lignes_invisibles();
        }

        let apres = reponses();
        let changees: Vec<String> =
            avant.iter().zip(&apres).filter(|(a, b)| a != b).map(|(a, b)| format!("avant : {a}\naprès : {b}")).collect();
        assert!(changees.is_empty(), "une génération invisible a changé {} réponse(s) :\n{}", changees.len(), changees.join("\n\n"));
    }

    /// **Chaque nœud atteint dit d'où il vient** (`from`, l'IDE, lot A5) :
    /// une chaîne `a → b → c` dans un fichier (des appels résolus), et le JSON
    /// d'impact et de callees relie chaque niveau au précédent — ce qui fait un
    /// graphe du voisinage plutôt que des anneaux. Le markdown ne bouge pas.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn each_reached_node_says_where_it_comes_from() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["impact"] = json!({"graph": "impact.mmd", "policy": {"read_files": true}});
            m["tools"]["callees"] = json!({"graph": "callees.mmd", "policy": {"read_files": true}});
        });
        drop(p);
        for g in ["impact.mmd", "callees.mmd"] {
            std::fs::copy(tools.join(g), dir.path().join(g)).unwrap();
        }
        std::fs::write(dir.path().join("sources/chaine.rs"), "fn c() {}\nfn b() { c(); }\nfn a() { b(); }\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        }
        // Un nom vers son uuid, d'après un rapport (départs et atteints).
        let uuid_de = |r: &Value, nom: &str| -> String {
            r["starts"].as_array().unwrap().iter().chain(r["reached"].as_array().unwrap())
                .find(|x| x["title"] == nom).map(|x| x["uuid"].as_str().unwrap().to_string())
                .unwrap_or_else(|| panic!("{nom} absent : {r}"))
        };
        let niveau = |r: &Value, nom: &str| -> (u64, String) {
            let x = r["reached"].as_array().unwrap().iter().find(|x| x["title"] == nom).unwrap_or_else(|| panic!("{nom} non atteint : {r}"));
            (x["level"].as_u64().unwrap(), x["from"].as_str().unwrap_or_else(|| panic!("{nom} sans from : {x}")).to_string())
        };
        for (outil, depart, premier, second) in [("callees", "a", "b", "c"), ("impact", "c", "b", "a")] {
            let r = backend.call(outil, json!({"name": depart, "format": "json"})).unwrap()["result"].clone();
            let (n1, de1) = niveau(&r, premier);
            let (n2, de2) = niveau(&r, second);
            assert_eq!((n1, n2), (1, 2), "{outil} : {r}");
            assert_eq!(de1, uuid_de(&r, depart), "{outil} : {premier} vient du départ");
            assert_eq!(de2, uuid_de(&r, premier), "{outil} : {second} vient de {premier}");
            let md = backend.call(outil, json!({"name": depart})).unwrap();
            assert!(md["result"].is_string() && !md["result"].as_str().unwrap().contains("\"from\""), "le markdown ne change pas");
        }
    }

    /// Un backend de code qui **surveille son workspace** : la montre `code`
    /// (période courte), la réaction `reindex_on_change` du gabarit code et
    /// l'outil `usages`. `sources/outils.rs` définit `depart`, `main.rs`
    /// l'appelle.
    /// **Un modèle de langage dont le fournisseur n'est pas compilé ne refuse pas l'ouverture** (décision de
    /// c7, ticket d'embarquement du 15 novembre 2026) : sans la feature `openai-llm`, un backend qui déclare
    /// `models.llm` en `compatible/openai` s'ouvre, et ses avertissements disent le modèle indisponible et la
    /// feature absente. C'est le tour de chat qui refuse, pas l'ouverture.
    #[cfg(all(feature = "code", feature = "rag3db-native", not(feature = "openai-llm")))]
    #[test]
    fn un_modele_de_langage_sans_sa_feature_n_empeche_pas_l_ouverture() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["models"]["llm"] = json!({"name": "m-fin", "provider": "compatible", "protocol": "openai", "model": "m-fin", "address": "http://127.0.0.1:1/v1"});
            m["vector_extension"] = json!(extension_vector_de_test());
        });
        let _garde = dir;
        let prepared = p.expect("le manifeste se charge");
        // Par le vrai chemin d'ouverture (`open`), pas par le bâti de test, qui construit le backend à la main.
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let backend = prepared.open(Box::new(conn), None).expect("le backend s'ouvre sans la feature du fournisseur");
        let avertissements = backend.avertissements();
        assert!(
            avertissements.iter().any(|a| a.contains("m-fin") && a.contains("indisponible") && a.contains("openai-llm")),
            "l'avertissement dit le modèle et la feature : {avertissements:?}"
        );
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn backend_qui_surveille() -> (tempfile::TempDir, Backend) {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["watches"] = json!({"code": {"source": "workspace", "every_ms": 20, "settle_ms": 0}});
            m["reactions"] = json!({"reindex_on_change": {"graph": "reindex_on_change.mmd"}});
            m["tools"]["usages"] = json!({"graph": "usages.mmd"});
        });
        drop(p);
        std::fs::copy(tools.join("backends/code/graphs/reindex_on_change.mmd"), dir.path().join("reindex_on_change.mmd")).unwrap();
        std::fs::copy(tools.join("tools/usages.mmd"), dir.path().join("usages.mmd")).unwrap();
        std::fs::write(dir.path().join("sources/outils.rs"), "pub fn depart() {}\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste qui surveille se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index de départ");
        }
        (dir, backend)
    }

    /// **Stopping a call interrupts its read snapshot's statement, through the host's path** (ticket
    /// `2026-11-07-un-arret-ne-coupe-pas-une-requete-du-moteur-en-cours`). A tool whose one node runs a long sum on the
    /// call's snapshot (about 20 s alone) is called by `call_in` on the catalogue's cell, as a session of the host
    /// does; once its run is in flight, `stop_run` stops it. The call gives the hand back in under a second, and the
    /// run ends stopped, not with its sum.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn stopping_a_call_interrupts_its_snapshot_statement_through_the_host_path() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["lente"] = json!({"graph": "lente.mmd"});
        });
        drop(p);
        std::fs::write(
            dir.path().join("lente.mmd"),
            "%% tool: lente\n%% description: tests only, a long read on the call's snapshot\n%% result: lente.result\ngraph LR\n    lente[\"SlowReadNode\"]\n",
        )
        .unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the manifest with the slow tool loads");
        let backend = backend_de_code(dir.path(), prepared);
        let cellule = backend.catalog.lock().unwrap().scope().clone();
        let vue = backend.read_view.current().expect("a published read view");
        assert!(vue.scope == cellule && vue.pool.is_some(), "the call reads under a snapshot of the catalogue's cell");

        // The backend may have runs of its own in flight (its index): only the run that appears with the call is its.
        let avant: std::collections::BTreeSet<String> = backend.runs_in_flight().into_iter().collect();
        std::thread::scope(|s| {
            let appel = s.spawn(|| {
                let r = backend.call_in(&cellule, "lente", json!({}));
                (r, std::time::Instant::now())
            });
            let echeance = std::time::Instant::now() + std::time::Duration::from_secs(10);
            let run = loop {
                if let Some(run) = backend.runs_in_flight().into_iter().find(|r| !avant.contains(r)) {
                    break run;
                }
                assert!(std::time::Instant::now() < echeance, "the slow call never got in flight");
                std::thread::sleep(std::time::Duration::from_millis(20));
            };
            // In flight, and in its statement.
            std::thread::sleep(std::time::Duration::from_millis(500));
            let arret = std::time::Instant::now();
            backend.stop_run(&run, "ide").expect("the run is in flight");
            let (r, fin) = appel.join().unwrap();
            assert_eq!(r.as_ref().ok().and_then(|v| v["run"].as_str()).map_or(run.as_str(), |x| x), run, "the stopped run is the call's");
            let rendu = fin.duration_since(arret);
            assert!(rendu < std::time::Duration::from_secs(1), "the call gives the hand back in under a second: {rendu:?} ({r:?})");
            assert!(
                r.as_ref().map_or(true, |v| v["result"]["rows"].is_null()),
                "a stopped call does not answer with its sum: {r:?}"
            );
        });
    }

    /// A code backend whose `search_code` declares `freshness`, its text indexed and **its vectors due** (the text
    /// ingested without embedding), under `embarqueur`. Page `docs/recherche/19-11-2026/03-…`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn backend_owing_vectors(embarqueur: Box<dyn crate::embedder::Embedder>) -> (tempfile::TempDir, Backend) {
        let graphe = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/search_workspace.mmd");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] = json!({
                "graph": graphe.to_string_lossy(),
                "bindings": {"target": "Scope"},
                "metadata": [{"node": "render", "port": "meta"}],
                "policy": {"read_files": true},
                "freshness": true,
            });
        });
        drop(p);
        let texte = "pub fn depart() -> u32 {\n    1\n}\n";
        std::fs::write(dir.path().join("sources/outils.rs"), texte).unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the manifest with search_code loads");
        let backend = backend_de_code_avec(dir.path(), prepared, embarqueur);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            let lot = vec![("outils.rs".to_string(), Some(texte.to_string()))];
            crate::code_sync::reingest_files(&mut cat, source.as_ref(), &lot, crate::disponibilite::Disponibilites::RECHERCHE_TEXTE)
                .expect("the text, without its vectors");
        }
        (dir, backend)
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn search_code_in(backend: &Backend, signals: Value) -> (Value, std::time::Duration) {
        let cellule = backend.catalog.lock().unwrap().scope().clone();
        let t = std::time::Instant::now();
        let r = backend
            .call_in(&cellule, "search_code", json!({"query": "depart", "options": {"signals": signals, "limit": 5}}))
            .expect("search_code answers");
        (r, t.elapsed())
    }

    /// **A search that reads the vectors waits for them too** (Lucie, 18 November 2026; page
    /// `docs/recherche/19-11-2026/03-l-attente-des-recherches-sur-l-index.md`). Its text is caught up, but its view owes
    /// chunks at a rate of 1 character a second: well beyond `search.index_wait_s`. A hybrid search answers at once,
    /// not ready, and says the vectors' estimate apart from the text's; a bm25 search of the same view does not wait
    /// and says nothing.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_hybrid_search_owing_long_vectors_answers_at_once_and_says_them() {
        let (_dir, backend) = backend_owing_vectors(Box::new(crate::embedder::HashEmbedder::new(8)));
        backend.catalog.lock().unwrap().note_measured_embedding_rate(crate::estimate::Rate { chars_per_second: 1.0 }).unwrap();
        let (r, duree) = search_code_in(&backend, json!(["bm25", "vector"]));
        assert!(duree < std::time::Duration::from_secs(3), "a long estimate answers at once: {duree:?}");
        let index = &r["index"];
        assert_eq!(index["ready"], json!(false), "the vectors due are not said: {r}");
        assert!(index["vectors_eta_s"].as_u64().is_some_and(|s| s > 6), "the vectors' estimate apart: {index}");
        assert_eq!(index["text_eta_s"], json!(0), "the text is caught up, and said apart: {index}");
        let (r, _) = search_code_in(&backend, json!(["bm25"]));
        assert!(r["index"].is_null(), "bm25 alone does not wait for the vectors: {}", r["index"]);
    }

    /// **No embedding service: no wait for the vectors, and the cause said** (same page). The view owes chunks that
    /// nothing will compute; a hybrid search answers at once, and its `index` says why the vectors are not there.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_hybrid_search_without_an_embedding_service_does_not_wait_and_says_why() {
        let (_dir, backend) = backend_owing_vectors(Box::new(crate::embedder::AbsentEmbedder::new("absent", 8)));
        let (r, duree) = search_code_in(&backend, json!(["bm25", "vector"]));
        assert!(duree < std::time::Duration::from_secs(3), "nothing to wait for: {duree:?}");
        assert!(
            r["index"]["vectors_unavailable"].as_str().is_some_and(|c| c.contains("embedding")),
            "the cause of the missing vectors is said: {}",
            r["index"]
        );
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn usages_de(backend: &Backend, name: &str) -> String {
        backend.call("usages", json!({"name": name})).map(|v| v.to_string()).unwrap_or_else(|e| e)
    }

    /// Attend (10 s au plus) que `ok` tienne sur ce que rend `usages`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn attendre_les_usages(backend: &Backend, name: &str, ok: impl Fn(&str) -> bool) -> String {
        // Sondé toutes les 200 ms : une lecture partage désormais le verrou avec
        // la réaction (elle lui cède), une sonde trop serrée la ralentirait.
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
        loop {
            let u = usages_de(backend, name);
            if ok(&u) || std::time::Instant::now() > fin {
                return u;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        }
    }

    /// **L'index suit le disque** (W2) : un fichier édité à la main — hors de
    /// nos outils — et `usages` voit le nouvel appel sans `index` manuel ; un
    /// fichier supprimé, et ses usages disparaissent. La montre et la
    /// réaction sont montées par le backend, comme à l'ouverture.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_index_follows_files_edited_by_hand() {
        let (dir, backend) = backend_qui_surveille();
        let montees = backend.mount_reactions().expect("montre et réaction se montent");
        assert_eq!(montees, ["reindex_on_change"]);
        let avant = usages_de(&backend, "depart");
        assert!(avant.contains("main") && !avant.contains("ailleurs"), "{avant}");

        // Une édition à la main : un second appelant.
        std::fs::write(dir.path().join("sources/main.rs"), "fn main() { depart(); }\nfn ailleurs() { depart(); }\n").unwrap();
        let apres = attendre_les_usages(&backend, "depart", |u| u.contains("ailleurs"));
        assert!(apres.contains("ailleurs"), "l'édition n'a pas été réindexée : {apres}");

        // **Le disque décide, pas l'événement** : un « removed » forgé pour
        // `outils.rs`, qui existe, ne le retire pas. Une édition qui le suit
        // prouve que le lot qui le portait est passé.
        backend.catalog.lock().unwrap().event_bus().emit(crate::events::Event::FileChanged {
            watch: "code".into(),
            path: "outils.rs".into(),
            change: "removed".into(),
            hash: String::new(),
            at_ms: 0,
        });
        std::fs::write(dir.path().join("sources/main.rs"), "fn main() { depart(); }\nfn ailleurs() { depart(); }\nfn encore() { depart(); }\n").unwrap();
        let suivi = attendre_les_usages(&backend, "depart", |u| u.contains("encore"));
        assert!(suivi.contains("encore") && suivi.contains("outils.rs"), "un removed forgé a retiré un fichier présent : {suivi}");

        // Le fichier supprimé : ses usages partent.
        std::fs::remove_file(dir.path().join("sources/main.rs")).unwrap();
        let sans = attendre_les_usages(&backend, "depart", |u| !u.contains("ailleurs") && !u.contains("main.rs"));
        assert!(!sans.contains("ailleurs") && !sans.contains("main.rs"), "le fichier supprimé est resté : {sans}");

        let erreurs = backend.stop_reactions();
        assert!(erreurs.is_empty(), "{erreurs:?}");
    }


    /// **Le retard se dit** (W3) : la montre en service, sans sa réaction —
    /// une édition à la main n'est pas réindexée. L'état de l'index dit le
    /// retard, et `usages` le dit en tête de sa réponse au lieu de rendre
    /// l'index d'avant comme sûr. La réaction montée, une nouvelle édition
    /// est réindexée et le retard tombe.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_lag_is_said_between_an_edit_and_its_reindexing() {
        let (dir, backend) = backend_qui_surveille();
        assert_eq!(backend.mount_watches().unwrap(), ["code"]);
        assert!(!usages_de(&backend, "depart").contains("pas encore réindexé"));

        std::fs::write(dir.path().join("sources/main.rs"), "fn main() { depart(); }\nfn ailleurs() { depart(); }\n").unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let etat = loop {
            let e = backend.index_states().unwrap();
            if e["lag"]["files"] == 1 || std::time::Instant::now() > fin {
                break e;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        assert_eq!(etat["lag"]["files"], 1, "l'état ne dit pas le retard : {etat}");
        let u = usages_de(&backend, "depart");
        assert!(u.contains("1 fichier changé") && u.contains("pas encore réindexé"), "{u}");
        assert!(!u.contains("ailleurs"), "rien n'est réindexé sans la réaction : {u}");

        // Une cellule voisine n'a pas ce retard, et le sien ne déborde pas ici.
        let voisine = crate::scope::Scope { org: "voisine".into(), project: "p".into() };
        let lag = backend.catalog.lock().unwrap().file_lag();
        assert_eq!(lag.summary_of(&crate::catalog::retard::LagKey::backend(&voisine)), None);
        lag.note_in(&crate::catalog::retard::LagKey::backend(&voisine), "autre.rs", 0);
        let u = usages_de(&backend, "depart");
        assert!(u.contains("1 fichier changé"), "seul le retard de la cellule de l'appel compte : {u}");
        lag.done_in(&crate::catalog::retard::LagKey::backend(&voisine), "autre.rs", u64::MAX);

        // La réaction montée : l'édition suivante est réindexée, le retard tombe.
        backend.mount_reactions().unwrap();
        std::fs::write(dir.path().join("sources/main.rs"), "fn main() { depart(); }\nfn ailleurs() { depart(); }\nfn encore() { depart(); }\n").unwrap();
        let apres = attendre_les_usages(&backend, "depart", |u| u.contains("encore") && !u.contains("pas encore réindexé"));
        assert!(apres.contains("encore") && !apres.contains("pas encore réindexé"), "{apres}");
        assert!(backend.index_states().unwrap().get("lag").is_none());
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Chaque outil de lecture dit sa fraîcheur** (graine de l'hôte d'équipe) : un dépôt propre
    /// donne « index : … @ <commit> de <branche>, indexé à l'instant, à jour » en tête et le champ
    /// `freshness` ; un fichier changé à la main (la montre le voit, sans réaction) apparaît en
    /// retard ; la réaction montée, il est rattrapé et le retard tombe.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn les_outils_de_lecture_disent_leur_fraicheur() {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["watches"] = json!({"code": {"source": "workspace", "every_ms": 20, "settle_ms": 0}});
            m["reactions"] = json!({"reindex_on_change": {"graph": "reindex_on_change.mmd"}});
            m["tools"]["usages"] = json!({"graph": "usages.mmd", "freshness": true});
            m["tools"]["read_file"] = json!({"graph": "read.mmd", "policy": {"read_files": true}, "freshness": true});
        });
        drop(p);
        std::fs::copy(tools.join("backends/code/graphs/reindex_on_change.mmd"), dir.path().join("reindex_on_change.mmd")).unwrap();
        std::fs::copy(tools.join("tools/usages.mmd"), dir.path().join("usages.mmd")).unwrap();
        std::fs::copy(tools.join("tools/read.mmd"), dir.path().join("read.mmd")).unwrap();
        let racine = dir.path().join("sources");
        std::fs::write(racine.join("outils.rs"), "pub fn depart() {}\n").unwrap();
        let git = |args: &[&str]| {
            let ok = std::process::Command::new("git")
                .arg("-C")
                .arg(&racine)
                .args(["-c", "user.email=t@t", "-c", "user.name=t", "-c", "init.defaultBranch=principale"])
                .args(args)
                .output()
                .unwrap();
            assert!(ok.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&ok.stderr));
            String::from_utf8_lossy(&ok.stdout).trim().to_string()
        };
        git(&["init", "-q"]);
        git(&["add", "-A"]);
        git(&["commit", "-q", "-m", "départ"]);
        let commit = git(&["rev-parse", "--short", "HEAD"]);
        let branche = git(&["rev-parse", "--abbrev-ref", "HEAD"]);
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index de départ");
            let cell = cat.scope().clone();
            cat.note_indexed_tree(&cell, &crate::catalog::indexed_tree_of(&racine.to_string_lossy())).unwrap();
        }
        let lire = |format: &str| backend.call("read_file", json!({"path": "outils.rs", "format": format})).unwrap();

        // Un dépôt propre.
        let md = lire("markdown");
        let texte = md["result"].as_str().unwrap();
        let attendu = format!("> index : {} @ {commit} de {branche}, indexé à l'instant, à jour\n\n", racine.to_string_lossy());
        assert!(texte.starts_with(&attendu), "en tête attendu {attendu:?} : {texte}");
        assert_eq!(md["freshness"]["commit"], commit);
        assert_eq!(md["freshness"]["branch"], branche);
        assert_eq!(md["freshness"]["lag_files"], 0);
        let js = lire("json");
        assert!(js["result"].is_object() || js["result"].is_array(), "le résultat JSON reste structuré : {js}");
        assert_eq!(js["freshness"]["dirty"], false);
        // `usages` a déjà sa ligne : pas de doublon.
        let u = backend.call("usages", json!({"name": "depart"})).unwrap();
        let u = u["result"].as_str().unwrap_or_default().to_string();
        assert_eq!(u.matches("> index :").count(), 1, "{u}");
        assert!(u.contains(&format!("@ {commit} de {branche}")), "{u}");

        // Un fichier modifié : la montre le voit, il est en retard.
        assert_eq!(backend.mount_watches().unwrap(), ["code"]);
        std::fs::write(racine.join("outils.rs"), "pub fn depart() {}\npub fn arrivee() {}\n").unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let en_retard = loop {
            let r = lire("markdown");
            if r["freshness"]["lag_files"] == 1 || std::time::Instant::now() > fin {
                break r;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
        };
        assert_eq!(en_retard["freshness"]["lag_files"], 1, "{en_retard}");
        assert!(en_retard["result"].as_str().unwrap().contains("1 fichier changé"), "{en_retard}");

        // Rattrapé : la réaction réindexe, le retard tombe.
        backend.mount_reactions().unwrap();
        std::fs::write(racine.join("outils.rs"), "pub fn depart() {}\npub fn arrivee() {}\npub fn encore() {}\n").unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(30);
        let rattrape = loop {
            let r = lire("markdown");
            let fait = r["freshness"]["lag_files"] == 0 && r["result"].as_str().unwrap_or_default().contains("encore");
            if fait || std::time::Instant::now() > fin {
                break r;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        };
        assert_eq!(rattrape["freshness"]["lag_files"], 0, "{rattrape}");
        assert!(rattrape["result"].as_str().unwrap().contains(", à jour"), "{rattrape}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **La synchronisation efface le retard en relisant** : un retard noté
    /// avant une synchronisation de la source tombe quand elle relit le
    /// fichier — c'est elle qui reprend ce qu'une réaction a mis en reprise.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_sync_clears_the_lag_of_the_files_it_reads() {
        let (_dir, backend) = backend_qui_surveille();
        let (lag, cell) = {
            let cat = backend.catalog.lock().unwrap();
            (cat.file_lag(), cat.scope().clone())
        };
        lag.note_in(&crate::catalog::retard::LagKey::backend(&cell), "outils.rs", crate::catalog::retard::now_ms());
        assert_eq!(lag.summary_of(&crate::catalog::retard::LagKey::backend(&cell)).map(|s| s.files), Some(1));
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).unwrap();
        assert_eq!(lag.summary_of(&crate::catalog::retard::LagKey::backend(&cell)), None, "relu par la synchronisation, le retard tombe");
    }

    /// **Un fichier créé est vu** : la montre relit la liste de la source à
    /// chaque balayage, pas celle de l'index — un fichier neuf, avec une
    /// définition et son appelant, et `usages` les voit sans `index`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_file_created_by_hand_is_indexed() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        assert!(usages_de(&backend, "arrivee").contains("Définitions (0)"));
        std::fs::write(dir.path().join("sources/nouveau.rs"), "pub fn arrivee() {}\nfn appelant() { arrivee(); }\n").unwrap();
        let u = attendre_les_usages(&backend, "arrivee", |u| u.contains("appelant"));
        assert!(u.contains("nouveau.rs") && u.contains("appelant"), "le fichier créé n'a pas été indexé : {u}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **La montre réconcilie au démarrage** : l'index est fait, des fichiers
    /// changent pendant que rien ne surveille (la montre n'est pas encore
    /// montée) ; au démarrage de la montre, le disque est comparé à
    /// l'empreinte que l'index garde par fichier, et `usages` voit l'édition
    /// et la suppression sans `index` (la base de Lucie, le 11 octobre).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_watch_reconciles_what_moved_before_it_started() {
        let (dir, backend) = backend_qui_surveille();
        std::fs::write(dir.path().join("sources/main.rs"), "fn main() { depart(); }\nfn pendant() { depart(); }\n").unwrap();
        std::fs::write(dir.path().join("sources/neuf.rs"), "fn neuf() { depart(); }\n").unwrap();
        backend.mount_reactions().unwrap();
        let u = attendre_les_usages(&backend, "depart", |u| u.contains("pendant") && u.contains("neuf"));
        assert!(u.contains("pendant") && u.contains("neuf"), "ce qui a bougé avant la montre n'est pas repris : {u}");
        // Ce que la montre coûte se lit dans l'état.
        let montre = &backend.index_states().unwrap()["watches"]["code"];
        assert!(montre["scans"].as_u64().unwrap_or(0) > 0, "{montre}");
        assert!(backend.stop_reactions().is_empty());
        // Et une suppression faite pendant l'arrêt : reprise au redémarrage.
        std::fs::remove_file(dir.path().join("sources/neuf.rs")).unwrap();
        backend.mount_reactions().unwrap();
        let u = attendre_les_usages(&backend, "depart", |u| !u.contains("neuf"));
        assert!(!u.contains("neuf"), "la suppression faite à l'arrêt n'est pas reprise : {u}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **A long hold of the catalog does not refuse a tool's read** (ticket of 12 October 2026, « une lecture refusée
    /// pendant une réaction une fois sur neuf », seen only before the read view of L2): the catalog is held for as long
    /// as the read takes; `usages` answers from the read view, says that a write is in progress, and is never
    /// « Catalogue occupé ».
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_long_hold_of_the_catalog_does_not_refuse_a_tool_read() {
        let (_dir, backend) = backend_qui_surveille();
        let catalog = backend.catalog.clone();
        let (pris, prends) = std::sync::mpsc::channel();
        let (fini, finir) = std::sync::mpsc::channel::<()>();
        let tenu = std::thread::spawn(move || {
            let _g = catalog.lock().unwrap();
            pris.send(()).unwrap();
            // Held until the read has answered: longer than any wait of a reader, an order, not a duration.
            let _ = finir.recv();
        });
        prends.recv().unwrap();
        let u = usages_de(&backend, "depart");
        fini.send(()).unwrap();
        tenu.join().unwrap();
        assert!(!u.contains(crate::dataflow::catalog_read::BUSY), "a read refused under a long hold: {u}");
        assert!(u.contains(crate::dataflow::catalog_read::WRITER_HOLDS) && u.contains("main"), "the read answers from the view, and says so: {u}");
    }

    /// **Un changement localisé ne fait pas refuser une lecture** : le
    /// catalogue tenu le temps d'une réindexation (ici 300 ms), `usages` attend
    /// et répond — « catalogue occupé » est réservé à une tenue longue.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_short_hold_of_the_catalog_does_not_refuse_a_read() {
        let (_dir, backend) = backend_qui_surveille();
        let catalog = backend.catalog.clone();
        let (pris, prends) = std::sync::mpsc::channel();
        let tenu = std::thread::spawn(move || {
            let _g = catalog.lock().unwrap();
            pris.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(300));
        });
        prends.recv().unwrap();
        let u = usages_de(&backend, "depart");
        tenu.join().unwrap();
        assert!(!u.contains("Catalogue occupé") && u.contains("main"), "{u}");
    }

    /// **Un catalogue tenu un instant ne fait pas balayer une recherche** (14 novembre 2026,
    /// trouvé par le témoin des vues de l'IDE) : la recherche en mode auto prenait le catalogue
    /// par un `try_lock` nu ; tenu le temps d'une lecture d'état (`/ide/etat` à chaque
    /// chargement de page, par `lock_for_read`), elle disait « occupé ou illisible » et
    /// répondait par balayage — ou, sans source de fichiers comme ici, « état illisible ». Tenu 100 ms, elle doit attendre et répondre par l'index, comme
    /// `usages` ([`a_short_hold_of_the_catalog_does_not_refuse_a_read`]) ; une tenue longue
    /// (une indexation entière) se balaye toujours, et la réponse le dit.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_short_hold_of_the_catalog_does_not_turn_a_search_into_a_scan() {
        let gabarits = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let (_dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["tools"]["search_code"] = json!({
                "graph": gabarits.join("tools/search_workspace.mmd").to_string_lossy(),
                "bindings": { "target": "Scope" },
                "metadata": [{ "node": "render", "port": "meta" }],
                "policy": { "read_files": true },
            });
        });
        let p = p.expect("le manifeste avec search_code se charge");
        let backend = backend_de_code(_dir.path(), p);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index du banc");
        }
        let avant = backend.call("search_code", json!({ "query": "depart", "options": {} })).map(|v| v.to_string()).unwrap_or_else(|e| e);
        assert!(avant.contains("main.rs") && !avant.contains("illisible") && !avant.contains("balayage"), "catalogue libre, pas de réponse par l'index : {avant}");
        let catalog = backend.catalog.clone();
        let (pris, prends) = std::sync::mpsc::channel();
        let tenu = std::thread::spawn(move || {
            let _g = catalog.lock().unwrap();
            pris.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(100));
        });
        prends.recv().unwrap();
        let pendant = backend.call("search_code", json!({ "query": "depart", "options": {} })).map(|v| v.to_string()).unwrap_or_else(|e| e);
        tenu.join().unwrap();
        assert!(pendant.contains("main.rs") && !pendant.contains("illisible") && !pendant.contains("balayage"), "tenu 100 ms, la recherche dit l'état illisible ou balaye : {pendant}");
        // Tenu plus que l'attente d'une lecture (une indexation entière) : le balayage reste,
        // et la réponse dit pourquoi (c7, 14 novembre 2026).
        let catalog = backend.catalog.clone();
        let (pris, prends) = std::sync::mpsc::channel();
        let tenu = std::thread::spawn(move || {
            let _g = catalog.lock().unwrap();
            pris.send(()).unwrap();
            std::thread::sleep(crate::dataflow::catalog_read::READ_WAIT + std::time::Duration::from_millis(500));
        });
        prends.recv().unwrap();
        let long = backend.call("search_code", json!({ "query": "depart", "options": {} })).map(|v| v.to_string()).unwrap_or_else(|e| e);
        tenu.join().unwrap();
        assert!(long.contains("catalogue tenu plus de 1 s") && !long.contains("illisible"), "tenu longtemps, la réponse ne dit pas pourquoi : {long}");
    }

    /// **Le reçu « occupé » dit encore ce qui se lit sans le catalogue** : une
    /// indexation qui tient le catalogue plus longtemps que l'attente d'une
    /// lecture rend `busy`, mais le coût des montres se lit quand même — un
    /// état qui le perdait faisait rougir une fois sur cinq la réconciliation
    /// (ticket du 11 octobre, trouvé par G).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_busy_index_state_still_tells_the_watches() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        let catalog = backend.catalog.clone();
        let (pris, prends) = std::sync::mpsc::channel();
        let tenu = std::thread::spawn(move || {
            let _g = catalog.lock().unwrap();
            pris.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_millis(2500));
        });
        prends.recv().unwrap();
        let etat = backend.index_states().unwrap();
        tenu.join().unwrap();
        assert_eq!(etat["busy"], true, "le catalogue tenu ne rend pas busy : {etat}");
        assert!(etat["watches"]["code"].is_object(), "le reçu occupé perd les montres : {etat}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// Un embarqueur qui note chaque texte qu'on lui donne, puis rend ceux d'un `HashEmbedder`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    struct Compteur(crate::embedder::HashEmbedder, std::sync::Arc<std::sync::Mutex<Vec<String>>>);

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    impl crate::embedder::Embedder for Compteur {
        fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, crate::embedder::EmbedError> {
            self.1.lock().unwrap().extend(texts.iter().cloned());
            self.0.embed(texts)
        }
        fn dim(&self) -> usize {
            self.0.dim()
        }
        fn is_mock(&self) -> bool {
            self.0.is_mock()
        }
        fn name(&self) -> &str {
            self.0.name()
        }
    }

    /// **Un scope seulement déplacé ne se réembarque pas** (la conception des vues, 8 novembre
    /// 2026 : sur dix branches, 72 % des scopes des fichiers changés ont le même contenu à
    /// d'autres lignes). Une fonction neuve insérée au-dessus d'une fonction inchangée : la
    /// réindexation du fichier ne doit rendre à l'embarqueur aucun des textes que cette fonction
    /// avait déjà fait embarquer. Comparé texte pour texte : un morceau dont le texte change (le
    /// module, la neuve) s'embarque, c'est juste.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_scope_that_only_moves_is_not_embedded_again() {
        let vus = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|_| {});
        drop(p);
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        let backend = backend_de_code_avec(dir.path(), prepared, Box::new(Compteur(crate::embedder::HashEmbedder::new(8), vus.clone())));
        let source = backend.file_source.clone().unwrap();
        let deplacee = "pub fn deplacee() {\n    let marque_de_la_deplacee = 41;\n    let _ = marque_de_la_deplacee + 1;\n}\n";
        let mut cat = backend.catalog.lock().unwrap();
        std::fs::write(dir.path().join("sources/deplace.rs"), deplacee).unwrap();
        crate::code_tools::reingest_file(&mut cat, source.as_ref(), "deplace.rs", deplacee).unwrap();
        let avant: Vec<String> = std::mem::take(&mut *vus.lock().unwrap()).into_iter().filter(|t| t.contains("marque_de_la_deplacee")).collect();
        assert!(!avant.is_empty(), "la fonction n'a jamais été embarquée : le témoin ne mesure rien");
        let apres_texte = format!("pub fn neuve() {{\n    let marque_de_la_neuve = 7;\n}}\n\n{deplacee}");
        std::fs::write(dir.path().join("sources/deplace.rs"), &apres_texte).unwrap();
        crate::code_tools::reingest_file(&mut cat, source.as_ref(), "deplace.rs", &apres_texte).unwrap();
        let apres = std::mem::take(&mut *vus.lock().unwrap());
        assert!(apres.iter().any(|t| t.contains("marque_de_la_neuve")), "la fonction neuve n'est pas embarquée : {apres:?}");
        let reembarques: Vec<&String> = apres.iter().filter(|t| avant.contains(t)).collect();
        assert!(reembarques.is_empty(), "la fonction seulement déplacée a été réembarquée, {} texte(s) sur {} : {reembarques:?}", reembarques.len(), avant.len());
    }

    /// **La ligne [montre] dit l'embarquement sans la variable du profil** :
    /// les durées des nœuds ne s'écoutaient que sous `RAG3WEAVER_INGEST_PROFILE`,
    /// et « embarquer » manquait à toute ligne de production (relecture de la
    /// recherche, 12 octobre).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_recorded_reingestion_tells_the_embedding_without_the_profile() {
        assert!(!crate::ingest_profile::enabled(), "le témoin se joue sans RAG3WEAVER_INGEST_PROFILE");
        let (dir, backend) = backend_qui_surveille();
        let source = backend.file_source.clone().unwrap();
        let contenu = "pub fn neuve() { depart(); }\npub fn partante() { depart(); }\n";
        std::fs::write(dir.path().join("sources/neuve.rs"), contenu).unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        let (r, etapes) = crate::ingest_profile::record(|| {
            crate::code_tools::reingest_file(&mut cat, source.as_ref(), "neuve.rs", contenu)
        });
        r.unwrap();
        assert!(etapes.iter().any(|(e, _)| *e == "nœud embed"), "pas d'embarquement dans les étapes : {etapes:?}");
        // Une fonction retirée supprime son scope : la suppression du drain se
        // chronomètre aussi, sans la variable.
        let modifie = "pub fn neuve() { depart(); }\n";
        std::fs::write(dir.path().join("sources/neuve.rs"), modifie).unwrap();
        let (r, etapes) = crate::ingest_profile::record(|| {
            crate::code_tools::reingest_file(&mut cat, source.as_ref(), "neuve.rs", modifie)
        });
        r.unwrap();
        assert!(etapes.iter().any(|(e, _)| *e == "drain · suppressions"), "pas de suppression du drain dans les étapes : {etapes:?}");
        // Ce qui courait sans nom : la fin d'instantané (ou, sous les générations, l'écrivain qui la
        // remplace : rien ne s'efface d'une génération publiée) et les symboles.
        let fin: &[&str] = if cat.generations.is_some() {
            &["réindexer · l'écrivain des générations"]
        } else {
            &["instantané · mettre de côté", "instantané · noter la fin"]
        };
        for attendue in fin.iter().copied().chain([
            "symboles · mise en file DEFINES/MENTIONS",
            "drain · construction du graphe",
            // Ce que la relecture des arêtes fait, instruction par instruction.
            "symboles · lire les DEFINES",
            "symboles · lire les MENTIONS",
            "symboles · parents et fichiers",
            "symboles · choisir et lier",
        ]) {
            assert!(etapes.iter().any(|(e, _)| *e == attendue), "« {attendue} » manque aux étapes : {etapes:?}");
        }
    }

    /// **La fin d'un fichier atteint ses scopes par l'arête** : depuis la clé
    /// du `File`, par `DEFINED_IN`, et non en balayant `Scope` sur
    /// `file_path` — un balayage qui grandit avec la base (546 ms pour un
    /// fichier sur 102 469 morceaux, 12 octobre). Le plan trouve exactement les
    /// lignes que le filtre sur les champs trouverait.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_fine_plan_reaches_the_scopes_of_a_file_by_its_edge() {
        use crate::catalog::SnapshotFinishOptions;
        use crate::connection::{CypherValue, QueryParam};
        let (_dir, backend) = backend_qui_surveille();
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        let (source_id, chemin) = crate::code_tools::indexed_name(source.as_ref(), "main.rs");
        let grain = crate::code_sync::grain_du_fichier(&source_id, &chemin);
        let open = cat.begin_snapshot(crate::code::SCOPE, &grain, true).unwrap();
        let plan = cat
            .plan_snapshot_finish(crate::code::SCOPE, &grain, &open.session, SnapshotFinishOptions { allow_empty: true, force: true })
            .unwrap();
        cat.abort_snapshot(crate::code::SCOPE, &grain, &open.session).unwrap();
        assert_eq!(plan.by_relation.as_deref(), Some("DEFINED_IN"), "le plan n'est pas passé par l'arête");
        let par_champs = cat
            .execute_raw_with_params(
                "MATCH (n:Scope) WHERE n.source = $s AND n.file_path = $p RETURN count(n)",
                &[QueryParam::new("s", CypherValue::String(source_id.clone())), QueryParam::new("p", CypherValue::String(chemin.clone()))],
            )
            .unwrap()
            .rows[0][0]
            .as_i64()
            .unwrap() as usize;
        assert!(par_champs > 0, "le fichier n'a pas de scope : le témoin ne prouverait rien");
        assert_eq!(plan.in_scope, par_champs, "le plan par l'arête ne trouve pas les lignes du filtre");
    }

    /// **Un lot de fichiers se réindexe en un passage**, et l'index en sort
    /// tel que des réindexations une à une l'auraient laissé : deux fichiers
    /// modifiés (une fonction retirée, une ajoutée), un supprimé, vus ensemble.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_batch_of_files_is_reindexed_in_one_pass() {
        use crate::connection::{CypherValue, QueryParam};
        let (dir, backend) = backend_qui_surveille();
        let s = dir.path().join("sources");
        std::fs::write(s.join("a.rs"), "pub fn a1() { depart(); }\npub fn a2() { depart(); }\n").unwrap();
        std::fs::write(s.join("b.rs"), "pub fn b1() { depart(); }\n").unwrap();
        std::fs::write(s.join("c.rs"), "pub fn c1() { depart(); }\n").unwrap();
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).unwrap();
        let a = "pub fn a1() { depart(); }\n";
        let b = "pub fn b1() { depart(); }\npub fn b2() { depart(); }\n";
        std::fs::write(s.join("a.rs"), a).unwrap();
        std::fs::write(s.join("b.rs"), b).unwrap();
        std::fs::remove_file(s.join("c.rs")).unwrap();
        let lot = [("a.rs".to_string(), Some(a.to_string())), ("b.rs".to_string(), Some(b.to_string())), ("c.rs".to_string(), None)];
        let rapport = crate::code_sync::reingest_files(&mut cat, source.as_ref(), &lot, crate::disponibilite::Disponibilites::TOUT).unwrap();
        assert!(rapport.deferred_to.is_none(), "{rapport:?}");
        let (source_id, _) = crate::code_tools::indexed_name(source.as_ref(), "a.rs");
        let noms = |chemin: &str| -> Vec<String> {
            let mut v: Vec<String> = cat
                .execute_raw_with_params(
                    "MATCH (n:Scope) WHERE n.source = $s AND n.file_path = $p RETURN n.name",
                    &[QueryParam::new("s", CypherValue::String(source_id.clone())), QueryParam::new("p", CypherValue::String(chemin.into()))],
                )
                .unwrap()
                .rows
                .iter()
                .filter_map(|r| r[0].as_str().map(str::to_string))
                .collect();
            v.sort();
            v
        };
        assert_eq!(noms("a.rs"), ["a1"], "a2 retirée");
        assert_eq!(noms("b.rs"), ["b1", "b2"], "b2 ajoutée");
        assert!(noms("c.rs").is_empty(), "c.rs supprimé : plus de scope");
        let fichiers = cat
            .execute_raw_with_params(
                "MATCH (f:File) WHERE f.source = $s AND f.path = 'c.rs' RETURN count(f)",
                &[QueryParam::new("s", CypherValue::String(source_id.clone()))],
            )
            .unwrap()
            .rows[0][0]
            .as_i64();
        assert_eq!(fichiers, Some(0), "c.rs supprimé : plus de ligne File");
        assert_eq!(rapport.scopes_deleted, 2, "a2 et c1 retirées : {rapport:?}");
    }

    /// **La résolution d'un lot ne relit que ce qui le concerne** : trente
    /// fichiers appellent `commun()`, un seul est réingéré. Une mention ne
    /// devient une arête que si sa cible est un scope du lot ou son
    /// mentionneur en est un ; `commun` est défini hors du lot, donc seules
    /// les mentions du fichier réingéré comptent, pas les trente (sur la base
    /// entière, relire toutes les mentions des noms courants coûtait ~0,7 s).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_batch_resolution_reads_only_the_mentions_that_concern_it() {
        let (dir, backend) = backend_qui_surveille();
        let s = dir.path().join("sources");
        std::fs::write(s.join("commun.rs"), "pub fn commun() {}\n").unwrap();
        for i in 0..30 {
            std::fs::write(s.join(format!("f{i}.rs")), format!("pub fn f{i}() {{ commun(); }}\n")).unwrap();
        }
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).unwrap();
        let contenu = "pub fn f0() { commun(); commun(); }\n";
        let cursor = source.cursor();
        let root = crate::workspace_path::worktree_root(&cursor).unwrap().to_string();
        let projet = source.list().ok();
        let mut analyse = crate::code::analyze_in_project(&root, vec![("f0.rs".to_string(), contenu.to_string())], &cursor, projet.as_deref());
        for f in &mut analyse.files {
            f.cursor = cursor.clone();
        }
        // Sous les générations, l'ingestion directe suit le pas de l'écrivain, comme tout chemin d'écriture.
        crate::code_sync::preparer_par_generations(&mut cat, source.as_ref(), &analyse).unwrap();
        let rapport = cat.ingest_code_jusqu_a(&analyse, crate::disponibilite::Disponibilites::TOUT).unwrap();
        assert!(rapport.mentions_read <= 3, "la résolution a relu {} mentions pour un fichier : {rapport:?}", rapport.mentions_read);
        // Et l'arête de f0 vers commun est là, comme celles des autres.
        drop(cat);
        let u = usages_de(&backend, "commun");
        assert!(u.contains("Usages (30)") && u.contains("f0.rs"), "{u}");
    }

    /// Les fichiers que l'index entier écarte, et un fichier admis qui sert de
    /// témoin de passage : un dossier `generated`, un marqueur « DO NOT EDIT »
    /// en tête, un binaire (des octets nuls, sous une extension qu'aucune règle
    /// ne connaît : les `.wal` de l'hôte de Lucie).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn poser_des_exclus_et_un_admis(sources: &Path) {
        std::fs::create_dir_all(sources.join("generated")).unwrap();
        std::fs::write(sources.join("generated/genere.rs"), "pub fn genere() { depart(); }\n").unwrap();
        std::fs::write(sources.join("marque.rs"), "// DO NOT EDIT\npub fn marque() { depart(); }\n").unwrap();
        std::fs::write(sources.join("journal.wal"), b"\x00\x01wal\x00binaire\x00").unwrap();
        std::fs::write(sources.join("admis.rs"), "pub fn admis() { depart(); }\n").unwrap();
    }

    /// Les lignes `File` de ces chemins, en base.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn fichiers_en_base(backend: &Backend, chemins: &[&str]) -> Vec<String> {
        use crate::connection::{CypherValue, QueryParam};
        let cat = backend.catalog.lock().unwrap();
        chemins
            .iter()
            .filter(|c| {
                cat.execute_raw_with_params(
                    "MATCH (f:File) WHERE f.path = $p RETURN count(f)",
                    &[QueryParam::new("p", CypherValue::String(c.to_string()))],
                )
                .unwrap()
                .rows[0][0]
                .as_i64()
                    > Some(0)
            })
            .map(|c| c.to_string())
            .collect()
    }

    /// **A base that declares nothing excludes the bundles by default** (Lucie, 20 November 2026, 17 h 00: « exclus de
    /// l'index par défaut »). The manifest has no `index_exclude`: a one-line minified file, a file under `dist/` and a
    /// `*.min.js` are not indexed, by the defaults of the code template; a file written by hand is.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_base_that_declares_nothing_excludes_the_bundles_by_default() {
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|_| {});
        drop(p);
        let mut bundle = String::new();
        for i in 0..400 {
            bundle.push_str(&format!("function f{i}(a){{return a*{i}+{i}}};"));
        }
        std::fs::write(dir.path().join("sources/app.js"), &bundle).unwrap();
        std::fs::create_dir_all(dir.path().join("sources/dist")).unwrap();
        std::fs::write(dir.path().join("sources/dist/lib.js"), "function servie(a) {\n  return a + 1;\n}\n").unwrap();
        std::fs::write(dir.path().join("sources/outil.min.js"), "function reduite(a) {\n  return a * 2;\n}\n").unwrap();
        std::fs::write(dir.path().join("sources/ecran.bundle.js"), "function montee(a) {\n  return a - 1;\n}\n").unwrap();
        std::fs::write(dir.path().join("sources/garde.rs"), "pub fn garde() -> u32 {\n    1\n}\n").unwrap();
        // A source named like a bundle (c7: `bundle.rs`, the code of a bundler) is not a produced file: indexed.
        std::fs::write(
            dir.path().join("sources/bundle.rs"),
            (0..10).map(|i| format!("pub fn assemble_{i}() -> u32 {{ {i} }}\n")).collect::<String>(),
        )
        .unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("le manifeste se charge");
        assert!(prepared.manifest.workspace.as_ref().is_some(), "a code workspace");
        let backend = backend_de_code(dir.path(), prepared);
        let source = backend.file_source.clone().unwrap();
        let mut cat = backend.catalog.lock().unwrap();
        let rapport = crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("l'index");
        // The report names each file set aside under its rule: the state takes it from there.
        let nomme = |raison: &str, chemin: &str| {
            rapport.files_set_aside_paths.get(raison).is_some_and(|v| v.iter().any(|p| p.ends_with(chemin)))
        };
        let nomme_sous_une_regle = |chemin: &str| rapport.files_set_aside_paths.values().flatten().any(|p| p.ends_with(chemin));
        let vu = &rapport.files_set_aside_paths;
        assert!(nomme(crate::exclusion::REASON_MINIFIED, "app.js"), "the minified bundle is named under its rule: {vu:?}");
        // A bundle by its name only, which no older rule sets aside: named under the rule of the paths.
        assert!(nomme(crate::exclusion::REASON_PATH, "ecran.bundle.js"), "the *bundle* is named under the rule of the paths: {vu:?}");
        // A *.min.js the older rule « généré ou minifié » already sets aside by its name: named under one rule or the
        // other. `dist/` is not listed at all by the source (its exclusions): it cannot be named, and is not indexed.
        assert!(nomme_sous_une_regle("outil.min.js"), "the *.min.js is named: {vu:?}");
        let scopes = |suffixe: &str| -> i64 {
            cat.execute_raw(&format!("MATCH (s:{}) WHERE s.file_path ENDS WITH '{suffixe}' RETURN count(s)", crate::code::SCOPE))
                .unwrap()
                .rows[0][0]
                .as_i64()
                .unwrap_or(-1)
        };
        assert!(scopes("garde.rs") >= 1, "a file written by hand is indexed");
        assert!(scopes("bundle.rs") >= 10, "a source named like a bundle is indexed: {}", scopes("bundle.rs"));
        for exclu in ["app.js", "dist/lib.js", "outil.min.js", "ecran.bundle.js"] {
            assert_eq!(scopes(exclu), 0, "{exclu} is excluded by default");
        }
    }

    /// **La montre n'indexe pas ce que l'index écarte** : un dossier généré,
    /// un marqueur en tête, un binaire, créés sous une montre qui tourne. Un
    /// fichier admis, créé en même temps, passe (720 fichiers réintégrés au
    /// redémarrage de l'hôte de Lucie, le 12 octobre : seize minutes, le
    /// verrou tenu jusqu'à 55 s).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_watch_does_not_index_what_the_index_excludes() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        poser_des_exclus_et_un_admis(&dir.path().join("sources"));
        let u = attendre_les_usages(&backend, "depart", |u| u.contains("admis"));
        assert!(u.contains("admis"), "le fichier admis n'est pas passé : {u}");
        assert!(backend.stop_reactions().is_empty());
        assert!(!u.contains("genere") && !u.contains("marque"), "un exclu est passé : {u}");
        let passes = fichiers_en_base(&backend, &["generated/genere.rs", "marque.rs", "journal.wal"]);
        assert!(passes.is_empty(), "des exclus sont en base : {passes:?}");
    }

    /// **La réconciliation de départ ne reprend pas ce que l'index écarte** :
    /// les mêmes fichiers, créés entre l'index et le démarrage de la montre.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_startup_reconciliation_does_not_index_what_the_index_excludes() {
        let (dir, backend) = backend_qui_surveille();
        poser_des_exclus_et_un_admis(&dir.path().join("sources"));
        backend.mount_reactions().unwrap();
        let u = attendre_les_usages(&backend, "depart", |u| u.contains("admis"));
        assert!(u.contains("admis"), "le fichier admis n'est pas repris : {u}");
        assert!(backend.stop_reactions().is_empty());
        let passes = fichiers_en_base(&backend, &["generated/genere.rs", "marque.rs", "journal.wal"]);
        assert!(passes.is_empty(), "la réconciliation a repris des exclus : {passes:?}");
    }

    /// **Une réingestion par nos outils passe la porte aussi** : un agent qui
    /// édite un fichier généré (`edit_file`) ne le fait pas entrer dans
    /// l'index. La réaction n'est pas le seul appelant de la réingestion
    /// (relecture de l'arbre principal, 12 octobre).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_reingested_generated_file_does_not_enter_the_index() {
        let (dir, backend) = backend_qui_surveille();
        let source = backend.file_source.clone().unwrap();
        let contenu = "// DO NOT EDIT\npub fn marque() { depart(); }\n";
        std::fs::write(dir.path().join("sources/marque.rs"), contenu).unwrap();
        {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_tools::reingest_file(&mut cat, source.as_ref(), "marque.rs", contenu).unwrap();
            let lot = [("marque.rs".to_string(), Some(contenu.to_string()))];
            crate::code_sync::reingest_files(&mut cat, source.as_ref(), &lot, crate::disponibilite::Disponibilites::TOUT).unwrap();
        }
        let passes = fichiers_en_base(&backend, &["marque.rs"]);
        assert!(passes.is_empty(), "un fichier généré est entré par la réingestion : {passes:?}");
    }

    /// **La réaction paie la dette de vecteurs de son lot**, hors du verrou du
    /// catalogue (`Catalog::embarquer_le_retard_hors_verrou`) : après elle, les
    /// morceaux ne doivent plus rien. Le garde-fou du branchement ; le témoin
    /// « le service n'est pas appelé sous le verrou » est au catalogue.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_reaction_pays_the_vector_debt_of_its_batch() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        std::fs::write(dir.path().join("sources/vecteurs.rs"), "pub fn vectorise() { depart(); }\n").unwrap();
        let u = attendre_les_usages(&backend, "depart", |u| u.contains("vectorise"));
        assert!(u.contains("vectorise"), "{u}");
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        let du = loop {
            let n = {
                let cat = backend.catalog.lock().unwrap();
                // La table des morceaux de la forme de cette base (version de
                // scope : ceux de `ScopeContent`), et au moins un morceau : un
                // compte sur une table vide passerait sans rien juger.
                let table = crate::code::scope_chunks(&cat).unwrap().table;
                let morceaux = cat.execute_raw(&format!("MATCH (c:`{table}`) WHERE c._text <> '' RETURN count(c)")).unwrap().rows[0][0].as_i64().unwrap_or(0);
                assert!(morceaux > 0, "aucun morceau dans {table} : le témoin ne jugerait rien");
                let marqueur = cat.vector_storage(&table).unwrap().marker;
                cat.execute_raw(&format!(
                    "MATCH (c:`{table}`) WHERE c._text <> '' AND (c.`{marqueur}` IS NULL OR c.`{marqueur}` = '') RETURN count(c)"
                ))
                .unwrap()
                .rows[0][0]
                .as_i64()
                .unwrap_or(-1)
            };
            if n == 0 || std::time::Instant::now() > fin {
                break n;
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
        };
        assert!(backend.stop_reactions().is_empty());
        assert_eq!(du, 0, "des morceaux doivent encore leur vecteur après la réaction");
    }

    /// **L'arrêt coupe une réaction longue au prochain lot** : cent fichiers
    /// supprimés font une longue réaction ; l'arrêt rend la main avant sa fin,
    /// ce qui est fait reste, et au redémarrage la réconciliation reprend le
    /// reste.
    ///
    /// Le témoin juge l'**ordre**, pas une durée : l'arrêt est demandé
    /// pendant la réaction (un lot déjà soldé), et il revient avant qu'elle
    /// ne finisse — du retard reste. Une borne de 3 s rougissait sous la
    /// charge de la lib entière (4,5 s : un premier lot de quatre fichiers à
    /// plus d'une seconde chacun), et dans la plupart des passes l'arrêt
    /// tombait avant le premier fichier, sans rien couper (le diagnostic du
    /// 19 octobre : `docs/tickets/closed/2026-10-19-…`).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn stopping_cuts_a_long_reaction_and_the_restart_resumes_it() {
        let (dir, backend) = backend_qui_surveille();
        let lot = dir.path().join("sources/lot");
        std::fs::create_dir(&lot).unwrap();
        // Cent fichiers : la réaction de retrait dure assez pour être coupée
        // (un retrait coûte des centaines de millisecondes sur ce moteur ; à
        // mesurer, chantier suivant), et la reprise tient dans le délai.
        for i in 0..100 {
            std::fs::write(lot.join(format!("f{i}.rs")), format!("fn f{i}() {{ depart(); }}\n")).unwrap();
        }
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).unwrap();
        }
        backend.mount_reactions().unwrap();
        std::fs::remove_dir_all(&lot).unwrap();
        // La réaction est en cours : son retard est noté (cent fichiers) et
        // au moins un lot en est soldé.
        let retard = || backend.index_states().unwrap()["lag"]["files"].as_u64().unwrap_or(0);
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(60);
        loop {
            let r = retard();
            if r > 0 && r < 100 {
                break;
            }
            assert!(std::time::Instant::now() < fin, "la réaction n'a soldé aucun lot en 60 s (retard {r})");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(backend.stop_reactions().is_empty());
        // **L'arrêt revient avant la fin de la réaction** : du retard reste.
        let reste = retard();
        assert!(reste > 0, "l'arrêt a attendu la fin de la réaction : plus aucun retard");
        // Au redémarrage, la réconciliation reprend ce qui restait. Le retard
        // seul ne suffit pas à le dire : la montre ne note la réconciliation
        // qu'à son premier tour, et si la réaction coupée avait soldé tout ce
        // qu'elle avait noté, aucun retard n'est visible juste après le
        // remontage (rouge sous charge, des deux côtés de 113e388fd :
        // docs/tickets/closed/2026-10-18-la-reprise-apres-arret-rougit-sous-charge.md).
        // On attend donc ce que le test garde : plus aucun usage dans `lot/`,
        // lu seulement quand le retard est tombé, dans le même délai.
        backend.mount_reactions().unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(120);
        let u = loop {
            if backend.index_states().unwrap().get("lag").is_none() {
                let u = usages_de(&backend, "depart");
                if !u.contains("lot/") || std::time::Instant::now() >= fin {
                    break u;
                }
            } else if std::time::Instant::now() >= fin {
                break usages_de(&backend, "depart");
            }
            std::thread::sleep(std::time::Duration::from_millis(500));
        };
        assert!(!u.contains("lot/"), "le reste n'est pas repris : {}", &u[..u.len().min(400)]);
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Une racine disparue met la montre en pause** : rien n'est retiré de
    /// l'index, l'état le dit, et la liste de la source nomme la racine.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_vanished_root_pauses_the_watch_and_keeps_the_index() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        let racine = dir.path().join("sources");
        let ailleurs = dir.path().join("ailleurs");
        std::fs::rename(&racine, &ailleurs).unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(10);
        let etat = loop {
            let e = backend.index_states().unwrap();
            if e["watches"]["code"]["paused"].is_string() || std::time::Instant::now() > fin {
                break e;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        };
        assert!(etat["watches"]["code"]["paused"].as_str().unwrap_or("").contains("racine absente"), "{etat}");
        std::thread::sleep(std::time::Duration::from_millis(300));
        let u = usages_de(&backend, "depart");
        assert!(u.contains("outils.rs") && u.contains("main"), "l'index a été vidé : {u}");
        let err = backend.file_source.clone().unwrap().list().unwrap_err();
        assert!(err.contains("racine du workspace absente") && err.contains("sources"), "{err}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Une lecture passe pendant une réaction qui enchaîne les fichiers** :
    /// la réaction reprend le verrou du catalogue fichier après fichier, et un
    /// verrou qui n'est pas équitable laisserait le lecteur perdre à chaque
    /// fois — « catalogue occupé » sans aucune tenue longue. Trois cents
    /// fichiers créés d'un coup ; pendant leur réindexation, `usages` répond.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_gets_through_a_reaction_that_chains_files() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        let lot = dir.path().join("sources/lot");
        std::fs::create_dir(&lot).unwrap();
        for i in 0..300 {
            std::fs::write(lot.join(format!("g{i}.rs")), format!("fn g{i}() {{ depart(); }}\n")).unwrap();
        }
        // La réaction a commencé : une partie est réindexée, pas tout.
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        loop {
            let u = usages_de(&backend, "depart");
            assert!(!u.contains("Catalogue occupé"), "une lecture refusée pendant la réaction : {}", &u[..u.len().min(300)]);
            if u.contains("lot/") || std::time::Instant::now() > fin {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        // Et encore pendant qu'elle continue.
        for _ in 0..10 {
            let u = usages_de(&backend, "depart");
            assert!(!u.contains("Catalogue occupé"), "une lecture refusée pendant la réaction : {}", &u[..u.len().min(300)]);
        }
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Un appel dont l'instantané se rompt recommence entier, et le dit**
    /// (décision de Lucie, 14 novembre 2026 : un appel ne mêle jamais deux
    /// instantanés). Une ouverture refusée rompt l'instantané : l'appel ne lit pas
    /// hors de lui, il recommence sous un neuf, et la réponse porte
    /// `instantane_renouvele`. Au-delà de `RENOUVELLEMENTS_MAX`, il est refusé.
    /// **`view` sur la vue du backend ne change rien, et la réponse dit la vue
    /// lue** (2b-C, part de recherche, page 01 d'arbre principal du 15 novembre
    /// 2026). Une pile d'un étage (`backend`) rend la même réponse, au bit près,
    /// que l'appel sans `view`. La réponse dit la couche, le rang et la
    /// profondeur de la pile lue.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_backend_view_gives_the_same_answer_and_reports_the_view_read() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let without = backend.call("usages", json!({"name": "depart"})).expect("usages sans vue");
        let with_view = backend
            .call("usages", json!({"name": "depart", "view": {"layer": "backend"}}))
            .unwrap_or_else(|e| panic!("usages sous la vue du backend : {e}"));
        assert_eq!(without["result"], with_view["result"], "une pile d'un étage ne change rien");
        assert_eq!(with_view["view"]["layer"], "backend", "la couche lue est dite : {with_view}");
        assert!(with_view["view"]["rank"].is_i64(), "le rang lu est dit : {with_view}");
        assert_eq!(with_view["view"]["depth"], 1, "la profondeur de la pile est dite : {with_view}");
        // Since V1 (page of 20 November 2026), a reading tool without `view` says the view it read: the backend's, by default.
        assert_eq!(without["view"], json!({"layer": "backend", "source": "défaut"}), "sans `view`, la réponse ne dit pas qu'elle lit le backend : {without}");
        assert_eq!(with_view["view"]["source"], "appel", "la source de la vue n'est pas dite : {with_view}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **A view by its worktree's path** (2a′-3, lot 7: the sugar of a view's name, ticket
    /// `docs/recherche/tickets/2026-11-16-la-vue-d-un-worktree-par-son-nom-court.md`). A work layer is named
    /// `worktree:<real path>`; `view: {"worktree": <path>}` reads it, the path canonicalized first, so that a path
    /// written otherwise (here with a trailing `/.`) reads the same view as `{"layer": "worktree:<real path>"}`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_view_by_its_worktree_path_reads_the_same_view_as_by_its_layer() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let under_backend = backend.call("usages", json!({"name": "depart", "view": {"layer": "backend"}})).expect("the backend's view");
        let rank = under_backend["view"]["rank"].as_i64().expect("the backend's rank");
        let wt = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(wt.path()).unwrap();
        let layer = format!("worktree:{}", real.display());
        backend
            .catalog
            .lock()
            .unwrap()
            .execute_raw(&format!(
                "CREATE (:_generation {{_key: '{layer}:1', couche: '{layer}', rang: 1, commit: '', base: '', recette: '', \
                 parente_couche: 'backend', parente_rang: {rank}, tombstones: '{{\"keys\": [], \"files\": [\"outils.rs\"]}}', publiee_le: 0}})"
            ))
            .expect("the generation of the work layer");
        let by_layer = backend.call("usages", json!({"name": "depart", "view": {"layer": layer}})).expect("usages under the layer");
        let written_otherwise = format!("{}/.", wt.path().display());
        let by_path = backend
            .call("usages", json!({"name": "depart", "view": {"worktree": written_otherwise}}))
            .unwrap_or_else(|e| panic!("usages under the worktree's path: {e}"));
        assert_eq!(by_path["view"], by_layer["view"], "the path reads the same view as the layer: {by_path}");
        assert_eq!(by_path["view"]["layer"], json!(layer), "the view read is said by its layer: {by_path}");
        assert_eq!(by_path["result"], by_layer["result"]);
        assert!(backend.stop_reactions().is_empty());
    }

    /// **A path that is no tracked worktree is refused before any read**, naming the layer it would be; a path that
    /// does not exist, or is relative, is refused naming the path.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_view_by_a_path_that_is_no_tracked_worktree_is_refused() {
        let (_dir, backend) = backend_qui_surveille();
        let untracked = tempfile::tempdir().unwrap();
        let real = std::fs::canonicalize(untracked.path()).unwrap();
        let e = backend.call("usages", json!({"name": "depart", "view": {"worktree": untracked.path()}})).expect_err("an untracked path is read");
        assert!(e.contains(&format!("worktree:{}", real.display())), "the refusal names the layer it would be: {e}");
        let e = backend.call("usages", json!({"name": "depart", "view": {"worktree": "/nowhere/at/all"}})).expect_err("a missing path is read");
        assert!(e.contains("/nowhere/at/all") && e.contains("introuvable"), "the refusal names the missing path: {e}");
        let e = backend.call("usages", json!({"name": "depart", "view": {"worktree": "relative/path"}})).expect_err("a relative path is read");
        assert!(e.contains("relative/path") && e.contains("absolu"), "the refusal asks for an absolute path: {e}");
    }

    /// **`worktree` and `layer` together are refused**, naming both: a view is read by one name.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_view_by_both_its_worktree_and_its_layer_is_refused() {
        let v = json!({"worktree": "/tmp", "layer": "backend"});
        let e = super::parse_view(&v).expect_err("both names are read");
        assert!(e.contains("worktree") && e.contains("layer") && e.contains("l'un ou l'autre"), "{e}");
    }

    /// **Une vue de deux étages se compose par `view`** (2b-C sur la
    /// composition de 2b′) : une couche « enfant » posée à la main sur la
    /// génération courante de `backend`, qui retire le fichier `outils.rs`. Sous
    /// `view: enfant`, `usages` ne trouve plus la définition de `depart` qu'il
    /// porte, et la réponse dit une pile de deux étages. Sans vue, rien ne change.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_two_layer_view_hides_what_the_child_removes() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let under_backend = backend.call("usages", json!({"name": "depart", "view": {"layer": "backend"}})).expect("la vue du backend");
        let rank = under_backend["view"]["rank"].as_i64().expect("le rang du backend");
        backend
            .catalog
            .lock()
            .unwrap()
            .execute_raw(&format!(
                "CREATE (:_generation {{_key: 'enfant:1', couche: 'enfant', rang: 1, commit: '', base: '', recette: '', \
                 parente_couche: 'backend', parente_rang: {rank}, tombstones: '{{\"keys\": [], \"files\": [\"outils.rs\"]}}', publiee_le: 0}})"
            ))
            .expect("la génération de l'enfant");
        let under_child = backend
            .call("usages", json!({"name": "depart", "view": {"layer": "enfant"}}))
            .unwrap_or_else(|e| panic!("usages sous la vue de l'enfant : {e}"));
        assert_eq!(under_child["view"], json!({"layer": "enfant", "rank": 1, "depth": 2, "pending": 2, "pending_rows": false, "source": "appel"}), "la pile lue est dite : {under_child}");
        assert!(!under_child["result"].to_string().contains("outils.rs"), "le fichier que l'enfant retire ne se voit plus : {under_child}");
        let without = backend.call("usages", json!({"name": "depart"})).expect("usages sans vue");
        assert!(without["result"].to_string().contains("outils.rs"), "sans vue, la vue courante reste celle du backend : {without}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Une vue sans rang lit le rang publié, et la réponse dit l'écart avec
    /// le rang en attente** (c7, 16 novembre 2026). L'appel sans vue lit le rang
    /// en attente w = n + 1, et `view: {layer: backend}` lit le rang publié n
    /// (promesse 1 de 2b′). Tant que rien du produit ne publie de génération, n
    /// reste 0, et une vue sans rang lirait l'état de la bascule sans le dire.
    /// Ici, un fichier écrit après l'index de départ se voit sans vue, mais pas
    /// sous `view: backend`, et la réponse dit `pending: w` et
    /// `pending_rows: true`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_view_reports_the_pending_rank_and_whether_it_holds_rows() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let before = backend.call("usages", json!({"name": "depart", "view": {"layer": "backend"}})).expect("the backend view");
        let rank = before["view"]["rank"].as_i64().expect("the published rank");
        assert_eq!(before["view"]["pending"], json!(rank + 1), "the pending rank is said: {before}");
        std::fs::write(dir.path().join("sources/arrivee.rs"), "pub fn arrivee() {}\n").unwrap();
        attendre_les_usages(&backend, "arrivee", |u| u.contains("arrivee.rs"));
        let live = backend.call("usages", json!({"name": "arrivee"})).expect("usages without a view");
        assert!(live["result"].to_string().contains("arrivee.rs"), "without a view, the live index is read: {live}");
        let under = backend.call("usages", json!({"name": "arrivee", "view": {"layer": "backend"}})).expect("usages under the backend view");
        assert_eq!(under["view"]["rank"], json!(rank), "the published rank is read: {under}");
        assert_eq!(under["view"]["pending"], json!(rank + 1), "{under}");
        assert_eq!(under["view"]["pending_rows"], json!(true), "the pending rank holds rows, and the answer says so: {under}");
        assert!(!under["result"].to_string().contains("arrivee.rs"), "a row of the pending rank is not read under the view: {under}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// The watching backend of `backend_qui_surveille`, with `freshness` on
    /// `usages` and, if given, `search.index_wait_s`.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn backend_with_read_freshness(index_wait_s: Option<u64>) -> (tempfile::TempDir, Backend) {
        let tools = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
        let (dir, p) = fixture_code_avec("working_tree", false, json!({}), &|m| {
            m["watches"] = json!({"code": {"source": "workspace", "every_ms": 20, "settle_ms": 0}});
            m["reactions"] = json!({"reindex_on_change": {"graph": "reindex_on_change.mmd"}});
            m["tools"]["usages"] = json!({"graph": "usages.mmd", "freshness": true});
            if let Some(s) = index_wait_s {
                m["search"] = json!({"index_wait_s": s});
            }
        });
        drop(p);
        std::fs::copy(tools.join("backends/code/graphs/reindex_on_change.mmd"), dir.path().join("reindex_on_change.mmd")).unwrap();
        std::fs::copy(tools.join("tools/usages.mmd"), dir.path().join("usages.mmd")).unwrap();
        std::fs::write(dir.path().join("sources/outils.rs"), "pub fn depart() {}\n").unwrap();
        let prepared = PreparedBackend::load(&dir.path().join("backend.json")).expect("the watching manifest loads");
        let backend = backend_de_code(dir.path(), prepared);
        {
            let source = backend.file_source.clone().unwrap();
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).expect("the initial index");
        }
        (dir, backend)
    }

    /// Waits (10 s at most) until the watch has noted `files` lagging files.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn wait_for_lag(backend: &Backend, files: u64) {
        let end = std::time::Instant::now() + std::time::Duration::from_secs(10);
        while backend.index_states().ok().and_then(|e| e["lag"]["files"].as_u64()).unwrap_or(0) < files {
            assert!(std::time::Instant::now() < end, "the watch never noted the change");
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    fn seed_rate(backend: &Backend, per_file: std::time::Duration) {
        let cat = backend.catalog.lock().unwrap();
        cat.file_lag().observe(&cat.scope().clone(), 1, per_file);
    }

    /// **Under a short estimate, a read waits and answers complete** (point 7
    /// of Lucie's vision, 16 November 2026). The observed rate is 100 ms per
    /// file; a file is written whose batch holds 2 s (`__pause_du_lot__`).
    /// `usages` waits for it, finds the new definition, and says nothing
    /// about the wait.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_under_a_short_estimate_waits_and_answers_complete() {
        let (dir, backend) = backend_with_read_freshness(None);
        backend.mount_reactions().unwrap();
        seed_rate(&backend, std::time::Duration::from_millis(100));
        std::fs::write(dir.path().join("sources/__pause_du_lot__.rs"), "pub fn arrivee() {}\n").unwrap();
        wait_for_lag(&backend, 1);
        let answer = backend.call("usages", json!({"name": "arrivee"})).expect("usages");
        assert!(answer["result"].to_string().contains("__pause_du_lot__"), "the read waited for the index: {answer}");
        assert!(answer.get("index").is_none(), "nothing is said about a wait under the setting: {answer}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Under a long estimate, a read answers at once and says the index is
    /// not ready.** No reaction runs, so the lag stays; the observed rate is
    /// 20 s per file.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_under_a_long_estimate_answers_at_once_and_says_not_ready() {
        let (dir, backend) = backend_with_read_freshness(None);
        backend.mount_watches().unwrap();
        seed_rate(&backend, std::time::Duration::from_secs(20));
        std::fs::write(dir.path().join("sources/arrivee.rs"), "pub fn arrivee() {}\n").unwrap();
        wait_for_lag(&backend, 1);
        let t = std::time::Instant::now();
        let answer = backend.call("usages", json!({"name": "depart"})).expect("usages");
        assert!(t.elapsed() < std::time::Duration::from_secs(1), "the read did not wait: {:?}", t.elapsed());
        assert_eq!(answer["index"], json!({"ready": false, "eta_s": 20, "pending_files": 1}), "{answer}");
        assert!(answer["result"].to_string().contains("index pas prêt, environ 20 s"), "{answer}");
        assert!(answer["result"].to_string().contains("1 fichier changé"), "the freshness line is still said: {answer}");
    }

    /// **The state of a view's index, said without waiting** (the thin client's watch, `POST /index_state`). A file
    /// noted behind at 20 s per file: not ready, with its estimate, at once; once the layer caught up: ready.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_index_state_of_a_view_is_said_now_without_waiting() {
        let (dir, backend) = backend_with_read_freshness(None);
        backend.mount_watches().unwrap();
        seed_rate(&backend, std::time::Duration::from_secs(20));
        std::fs::write(dir.path().join("sources/arrivee.rs"), "pub fn arrivee() {}\n").unwrap();
        wait_for_lag(&backend, 1);
        let t = std::time::Instant::now();
        let etat = backend.index_state_now(None, None, false).expect("the state");
        assert!(t.elapsed() < std::time::Duration::from_secs(1), "the state is said without waiting: {:?}", t.elapsed());
        assert_eq!(etat["ready"], json!(false), "{etat}");
        assert_eq!(etat["eta_s"], json!(20), "{etat}");
        let cell = backend.catalog.lock().unwrap().scope().clone();
        let lag = backend.catalog.lock().unwrap().file_lag();
        for chemin in ["arrivee.rs", "sources/arrivee.rs"] {
            lag.done_in(&crate::catalog::retard::LagKey::backend(&cell), chemin, u64::MAX);
        }
        assert_eq!(backend.index_state_now(None, None, false).unwrap(), json!({"ready": true}), "a caught-up layer is ready");
    }

    /// **Without an observed rate, a read waits at most the setting, and says
    /// it waited.** `search.index_wait_s` is 1; nothing reindexes.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_without_an_observed_rate_waits_at_most_the_setting() {
        let (dir, backend) = backend_with_read_freshness(Some(1));
        backend.mount_watches().unwrap();
        std::fs::write(dir.path().join("sources/arrivee.rs"), "pub fn arrivee() {}\n").unwrap();
        wait_for_lag(&backend, 1);
        let t = std::time::Instant::now();
        let answer = backend.call("usages", json!({"name": "depart"})).expect("usages");
        let waited = t.elapsed();
        assert!(waited >= std::time::Duration::from_secs(1) && waited < std::time::Duration::from_secs(3), "{waited:?}");
        assert_eq!(answer["index"], json!({"ready": false, "eta_s": null, "pending_files": 1, "waited_s": 1}), "{answer}");
        assert!(answer["result"].to_string().contains("index pas prêt, durée inconnue"), "{answer}");
    }

    /// **The observed rate is kept across an opening** (c7, 16 November 2026):
    /// otherwise the first index of a session never has an estimate.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn the_observed_rate_is_kept_across_an_opening() {
        // A base on disk, opened twice: the rate observed by the first opening is
        // read back by the second.
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rate.rag3db");
        let open = || {
            let conn = crate::Rag3dbConnection::new(&path).expect("the base on disk");
            conn.execute(&format!("LOAD EXTENSION '{}'", extension_vector_de_test())).unwrap();
            let mut catalog = Catalog::new(
                Box::new(conn),
                Box::new(crate::embedder::HashEmbedder::new(8)),
                CatalogConfig { allow_mock_embedder: true, embedding_dim: 8, ..Default::default() },
            );
            catalog.initialize().unwrap();
            catalog
        };
        {
            let catalog = open();
            assert_eq!(catalog.file_lag().rate(catalog.scope()), None, "a new base has no observed rate");
            catalog.observe_index_rate(1, std::time::Duration::from_millis(300));
        }
        let catalog = open();
        let cell = catalog.scope().clone();
        catalog.file_lag().note_in(&crate::catalog::retard::LagKey::backend(&cell), "x.rs", crate::catalog::retard::now_ms());
        assert_eq!(catalog.file_lag().estimate_of(&crate::catalog::retard::LagKey::backend(&cell)), Some(crate::catalog::retard::IndexEstimate { pending_files: 1, eta_ms: Some(300) }));
    }

    /// **A read under its up-to-date view does not wait for another layer** (Lucie, 18 November 2026: « if I
    /// index in my session for one worktree and someone else works on another, they should not be blocked in
    /// "indexing in progress", they should know theirs is already there »). A lag is put by hand in another
    /// layer; the read under the backend's view neither waits nor says « not ready »: its view is up to date,
    /// and the other one is named.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_under_its_up_to_date_view_does_not_wait_for_another_layer() {
        use crate::catalog::retard::{now_ms, LagKey, LayerId};
        let (_dir, backend) = backend_with_read_freshness(Some(3));
        {
            let cat = backend.catalog.lock().unwrap();
            let key = LagKey { cell: cat.scope().clone(), layer: LayerId("worktree-a".into()) };
            cat.file_lag().note_in(&key, "src/autre.rs", now_ms());
        }
        let t = std::time::Instant::now();
        let answer = backend.call("usages", json!({"name": "depart"})).expect("usages");
        assert!(t.elapsed() < std::time::Duration::from_secs(1), "no wait for another layer: {:?}", t.elapsed());
        assert_eq!(answer["index"], json!({"ready": true, "other_views": [{"layer": "worktree-a", "pending_files": 1}]}), "{answer}");
        let text = answer["result"].to_string();
        assert!(text.contains("ta vue est à jour") && text.contains("la vue worktree-a s'indexe : 1 fichier(s)"), "{text}");
    }

    /// **A read says when an index writes its view** (the wait decided by the view's state, 18 November 2026).
    /// The probe of a first index saw `usages` answer 0 lines for 46 s on rag3weaver/src while the state only
    /// said « busy »: a full index notes no file in the lag, so the read kept silent. The writing mark is put by
    /// hand on the backend's layer, with no file noted. The read answers at once (a full index is not short and
    /// nobody knows its length), and says its view is being indexed. Under another view, it is up to date; once
    /// the mark drops, nothing is said.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_says_when_an_index_writes_its_view() {
        use crate::catalog::retard::LagKey;
        let (_dir, backend) = backend_with_read_freshness(Some(3));
        let (lag, cell) = {
            let cat = backend.catalog.lock().unwrap();
            (cat.file_lag(), cat.scope().clone())
        };
        let guard = lag.writing_guard(LagKey::backend(&cell));
        let t = std::time::Instant::now();
        let answer = backend.call("usages", json!({"name": "depart"})).expect("usages during an index");
        assert!(t.elapsed() < std::time::Duration::from_secs(1), "no wait for a full index: {:?}", t.elapsed());
        assert_eq!(answer["index"], json!({"ready": false, "indexing": true, "eta_s": null, "pending_files": 0}), "{answer}");
        let text = answer["result"].to_string();
        assert!(text.contains("un index écrit ta vue"), "the answer says it: {text}");
        drop(guard);
        let after = backend.call("usages", json!({"name": "depart"})).expect("usages after the index");
        assert!(after.get("index").is_none(), "nothing is said once the mark drops: {after}");
    }

    /// **A read under another view waits only for its own layer.** The view « enfant » is posed by hand on the
    /// backend's generation; a lag is put in the backend's layer. Under `view: enfant`, the read does not wait
    /// for it, says its view is up to date, and names the backend's.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_under_another_view_waits_only_for_its_own_layer() {
        use crate::catalog::retard::{now_ms, LagKey};
        let (_dir, backend) = backend_with_read_freshness(Some(3));
        let under_backend = backend.call("usages", json!({"name": "depart", "view": {"layer": "backend"}})).expect("the backend view");
        let rank = under_backend["view"]["rank"].as_i64().expect("the backend's rank");
        {
            let cat = backend.catalog.lock().unwrap();
            cat.execute_raw(&format!(
                "CREATE (:_generation {{_key: 'enfant:1', couche: 'enfant', rang: 1, commit: '', base: '', recette: '', \
                 parente_couche: 'backend', parente_rang: {rank}, tombstones: '[]', publiee_le: 0}})"
            ))
            .expect("the child's generation");
            cat.file_lag().note_in(&LagKey::backend(cat.scope()), "outils.rs", now_ms());
        }
        let t = std::time::Instant::now();
        let answer = backend.call("usages", json!({"name": "depart", "view": {"layer": "enfant"}})).expect("usages under enfant");
        assert!(t.elapsed() < std::time::Duration::from_secs(1), "no wait for the backend's layer: {:?}", t.elapsed());
        assert_eq!(answer["index"], json!({"ready": true, "other_views": [{"layer": "backend", "pending_files": 1}]}), "{answer}");
        assert!(answer["result"].to_string().contains("la vue backend s'indexe : 1 fichier(s)"), "{answer}");
    }

    /// **Une vue inconnue est refusée avant toute lecture** (page 28 d'arbre,
    /// contre-exemple de la vue inconnue) : le refus la nomme, et rien n'est lu
    /// sous une autre vue, ni l'ancre ni le disque.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn an_unknown_view_is_refused_before_any_read() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let e = backend
            .call("usages", json!({"name": "depart", "view": {"layer": "nulle-part"}}))
            .expect_err("une vue inconnue se refuse");
        assert!(e.contains("nulle-part") && e.contains("couche inconnue"), "le refus nomme la vue : {e}");
        assert!(!e.contains("outils.rs"), "rien n'est lu : {e}");
        let e = backend
            .call("usages", json!({"name": "depart", "view": {"rank": 0}}))
            .expect_err("une vue sans couche se refuse");
        assert!(e.contains("view") && e.contains("layer"), "le refus dit ce qui manque : {e}");
        assert!(backend.stop_reactions().is_empty());
    }

    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn un_appel_dont_l_instantane_se_rompt_recommence_entier_et_le_dit() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let pool = backend.read_view.current().and_then(|v| v.pool.clone()).expect("un pool d'instantanés");
        pool.rompre_les_prochaines(1);
        let u = usages_de(&backend, "depart");
        assert!(u.contains("outils.rs"), "la réponse est lue, sous un instantané neuf : {u}");
        assert!(u.contains("\"instantane_renouvele\":1"), "elle dit qu'elle a changé d'instantané : {u}");
        pool.rompre_les_prochaines(RENOUVELLEMENTS_MAX as u64 + 1);
        let u = usages_de(&backend, "depart");
        assert!(u.contains(&format!("s'est rompu {} fois", RENOUVELLEMENTS_MAX + 1)), "refusé en le disant : {u}");
        assert!(!u.contains("outils.rs"), "rien n'est lu hors d'un instantané : {u}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Un instantané rompu sur une base à rouvrir ne recommence pas** : un
    /// appel neuf romprait de même. La réponse dit l'erreur d'origine du BEGIN,
    /// sans rien lire hors d'un instantané.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn un_instantane_rompu_sur_une_base_a_rouvrir_ne_recommence_pas_et_dit_sa_cause() {
        let (_dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let pool = backend.read_view.current().and_then(|v| v.pool.clone()).expect("un pool d'instantanés");
        pool.rompre_sur_une_base_a_rouvrir(1);
        let u = usages_de(&backend, "depart");
        assert!(u.contains(crate::read_pool::CAUSE_DU_CROCHET), "la réponse dit la cause du refus : {u}");
        assert!(!u.contains("instantane_renouvele"), "pas de second essai sur une base à rouvrir : {u}");
        assert!(!u.contains("outils.rs"), "rien n'est lu hors d'un instantané : {u}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Une lecture pendant un lot réindexé voit le lot d'avant, entier**
    /// (L3, page 12-octobre-2026-arbre-principal/02). Deux fichiers arrivent
    /// d'un seul coup (un dossier renommé) : l'un définit `arrivee`, l'autre
    /// l'appelle et tient le lot ouvert 2 s (le crochet `__pause_du_lot__`).
    /// Pendant ce temps, `usages arrivee` (par la vue de lecture, sans le
    /// mutex) voit soit rien, soit tout : jamais la définition sans son appel.
    /// Ses requêtes (le pivot, les définitions, les rendez-vous) lisent dans
    /// l'instantané de l'appel (L6) : un COMMIT du lot entre deux d'entre elles
    /// ne se voit plus (environ 1 rouge sur 10 sous charge avant L6).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_read_during_a_reindexed_batch_sees_the_batch_before_whole() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        let prep = dir.path().join("prep");
        std::fs::create_dir(&prep).unwrap();
        std::fs::write(prep.join("def.rs"), "pub fn arrivee() {}\n").unwrap();
        std::fs::write(prep.join("__pause_du_lot__.rs"), "fn h() { arrivee(); }\n").unwrap();
        std::fs::rename(&prep, dir.path().join("sources/neuf")).unwrap();
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(20);
        // Les compteurs des instantanés de lecture (L6) au départ : un appel passé sans instantané
        // (pool plein) ou dont l'instantané a été écourté par son plafond lit requête par requête,
        // et peut encadrer le COMMIT du lot (le cœur, 14 novembre 2026).
        let lectures = || backend.index_states().ok().map(|e| e["reads"].clone()).unwrap_or_default();
        let lectures_au_depart = lectures();
        let (mut avant, mut apres) = (0, false);
        while std::time::Instant::now() < fin {
            let u = usages_de(&backend, "arrivee");
            let (def, appel) = (u.contains("neuf/def.rs"), u.contains("__pause_du_lot__"));
            if def != appel {
                let lectures_au_rouge = lectures();
                // **Le départage avant l'échec** (ticket recherche du 13 novembre) : attendre
                // la fin des lots, pour que les lignes `[montre]` de la réaction (un lot de
                // deux fichiers, deux lots, ou un lot repris un à un) entrent dans la sortie
                // capturée de ce test.
                let fin_des_lots = std::time::Instant::now() + std::time::Duration::from_secs(20);
                while std::time::Instant::now() < fin_des_lots {
                    let v = usages_de(&backend, "arrivee");
                    if v.contains("neuf/def.rs") && v.contains("__pause_du_lot__") {
                        break;
                    }
                    std::thread::sleep(std::time::Duration::from_millis(100));
                }
                std::thread::sleep(std::time::Duration::from_millis(500));
                panic!(
                    "un lot vu à moitié (définition {def}, appel {appel}) ; instantanés de lecture au départ {lectures_au_depart}, au rouge {lectures_au_rouge}, à la fin {} ; la réponse entière : {u}",
                    lectures()
                );
            }
            if def {
                apres = true;
                break;
            }
            avant += 1;
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(apres, "le lot finit par être visible, entier");
        assert!(avant >= 10, "des lectures ont eu lieu pendant le lot ouvert : {avant}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Un lot en échec est défait sans empoisonner le catalogue** (L3) : le
    /// crochet `__echec_du_lot__` fait échouer le lot avant le COMMIT, puis
    /// chaque fichier repris seul. Ni le lot ni le fichier fautif ne restent
    /// dans l'index, le catalogue sert encore, et l'édition suivante est
    /// réindexée.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_failed_batch_is_undone_without_poisoning_the_catalog() {
        let (dir, backend) = backend_qui_surveille();
        backend.mount_reactions().unwrap();
        attendre_les_usages(&backend, "depart", |u| u.contains("outils.rs"));
        std::fs::write(dir.path().join("sources/__echec_du_lot__.rs"), "fn e() { depart(); }\n").unwrap();
        // Le lot échoue, puis le fichier seul échoue encore : le temps de deux
        // passes de la réaction.
        std::thread::sleep(std::time::Duration::from_secs(3));
        let u = usages_de(&backend, "depart");
        assert!(!u.contains("__echec_du_lot__"), "le lot défait ne laisse rien : {u}");
        assert!(!u.contains("rouvert") && !u.contains("Catalogue occupé"), "le catalogue sert encore : {u}");
        std::fs::write(dir.path().join("sources/apres.rs"), "fn k() { depart(); }\n").unwrap();
        let u = attendre_les_usages(&backend, "depart", |u| u.contains("apres.rs"));
        assert!(u.contains("apres.rs"), "l'édition suivante est réindexée : {u}");
        assert!(backend.stop_reactions().is_empty());
    }

    /// **Une base copiée se réconcilie par chemin relatif** : l'index fait sur
    /// une racine, la source ouverte sur une copie de cet arbre qui en diffère
    /// d'un fichier — la carte de l'index se lit à la racine que chaque ligne a
    /// enregistrée, et la réconciliation ne rend que le fichier changé.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_copied_base_reconciles_by_relative_path() {
        let (dir, backend) = backend_qui_surveille();
        let copie = dir.path().join("copie");
        std::fs::create_dir(&copie).unwrap();
        for f in ["main.rs", "outils.rs"] {
            std::fs::copy(dir.path().join("sources").join(f), copie.join(f)).unwrap();
        }
        std::fs::write(copie.join("main.rs"), "fn main() { depart(); }\nfn branche() { depart(); }\n").unwrap();
        let source: Arc<dyn crate::code_tools::FileSource> = Arc::new(crate::code_tools::WorkingTree::new(&copie));
        let indexed = crate::watch::indexed_files(&backend.catalog.lock().unwrap(), source.as_ref()).unwrap();
        assert_eq!(indexed.keys().cloned().collect::<Vec<_>>(), ["main.rs", "outils.rs"], "lu par chemin relatif");
        let scanner = crate::watch::Scanner::new(copie.clone(), source, &crate::watch::WatchConfig::default()).unwrap();
        let changes: Vec<_> = scanner.reconcile(&indexed).into_iter().map(|c| (c.path, c.change)).collect();
        assert_eq!(changes, [("main.rs".to_string(), crate::watch::Change::Modified)]);
    }

    /// **La mesure, phase par phase, de la réindexation d'un fichier** (les
    /// « 6 s » de Lucie). Joué à la demande : `RAG3WEAVER_INGEST_PROFILE=1
    /// cargo test … measure_one_file_reindexing -- --ignored --nocapture`.
    /// Les sources de ce crate indexées, puis un petit fichier réindexé cinq
    /// fois et un autre retiré : la durée de chacun, et les totaux par phase
    /// (le profileur d'ingestion). Sans la montre : ce qui est mesuré est le
    /// chemin du moteur, pas l'attente de l'événement.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    #[ignore]
    fn measure_one_file_reindexing() {
        fn copier(src: &Path, dst: &Path) -> usize {
            std::fs::create_dir_all(dst).unwrap();
            let mut n = 0;
            for e in std::fs::read_dir(src).unwrap() {
                let e = e.unwrap();
                let cible = dst.join(e.file_name());
                if e.file_type().unwrap().is_dir() {
                    n += copier(&e.path(), &cible);
                } else if e.path().extension().is_some_and(|x| x == "rs") {
                    std::fs::copy(e.path(), &cible).unwrap();
                    n += 1;
                }
            }
            n
        }
        let (dir, backend) = backend_qui_surveille();
        let arbre = dir.path().join("sources/arbre");
        let n = copier(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &arbre);
        let source = backend.file_source.clone().unwrap();
        let t = std::time::Instant::now();
        {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::sync_source(&mut cat, source.as_ref(), &Default::default(), &mut |_| {}).unwrap();
        }
        eprintln!("[mesure] index de {n} fichiers : {:?}", t.elapsed());
        let _ = crate::ingest_profile::take();
        let petit = "arbre/scope.rs";
        let original = std::fs::read_to_string(dir.path().join("sources").join(petit)).unwrap();
        for i in 0..5 {
            let contenu = format!("{original}\n// mesure {i}\nfn mesure_{i}() {{ depart(); }}\n");
            std::fs::write(dir.path().join("sources").join(petit), &contenu).unwrap();
            let t = std::time::Instant::now();
            let mut cat = backend.catalog.lock().unwrap();
            // La même ligne que la montre écrit, pour la lire ici aussi.
            let (r, etapes) = crate::ingest_profile::record(|| crate::code_tools::reingest_file(&mut cat, source.as_ref(), petit, &contenu));
            r.unwrap();
            let tenu = t.elapsed();
            eprintln!("[mesure] réindexer {petit} ({} octets), essai {i} : {tenu:?}", contenu.len());
            eprintln!(
                "{}",
                crate::dataflow::reindex_nodes::journal_line(petit, &Ok(crate::dataflow::reindex_nodes::Outcome::Reindexed), std::time::Duration::ZERO, tenu, &etapes)
            );
        }
        let retire = "arbre/meter.rs";
        std::fs::remove_file(dir.path().join("sources").join(retire)).unwrap();
        let t = std::time::Instant::now();
        {
            let mut cat = backend.catalog.lock().unwrap();
            crate::code_sync::remove_file(&mut cat, source.as_ref(), retire, crate::disponibilite::Disponibilites::TOUT).unwrap();
        }
        let retrait = t.elapsed();
        eprintln!("[mesure] retirer {retire} : {retrait:?}");
        for (etape, duree, fois) in crate::ingest_profile::take() {
            eprintln!("[mesure]   {etape} : {duree:?} ({fois} fois)");
        }
        // Le seul seuil de la mesure, large : retirer ce fichier (45 morceaux)
        // prenait 112 s quand chaque morceau supprimé portait encore son
        // vecteur indexé, 0,3 s quand on le vide d'abord (12 octobre 2026).
        assert!(retrait < std::time::Duration::from_secs(20), "retirer {retire} : {retrait:?}");
    }

    /// Une montre ne surveille qu'une copie de travail : sur un `snapshot`
    /// (une source chargée en mémoire), elle est refusée en le disant.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn a_watch_on_a_snapshot_is_refused() {
        let (dir, p) = fixture_code_avec("snapshot", false, json!({}), &|m| {
            m["watches"] = json!({"code": {}});
        });
        let backend = backend_de_code(dir.path(), p.unwrap());
        let err = backend.mount_watches().unwrap_err();
        assert!(err.contains("working_tree"), "{err}");
    }

    /// **La politique refuse au chargement, en disant quoi faire** — la
    /// leçon du deck builder : nommer le paramètre à changer, pas la règle.
    // Un espace de travail de code (`fixture_code`) : la clé `workspace` exige la feature.
    #[cfg(feature = "code")]
    #[test]
    fn la_politique_refuse_en_disant_quoi_faire() {
        // edit attaché sans write_files : le refus nomme la capacité.
        let (_d, p) = fixture_code("working_tree", false, json!({
            "edit_file": {"graph": "edit.mmd", "policy": {"read_files": true}}
        }));
        let erreur = p.err().unwrap();
        assert!(erreur.contains("write_files"), "{erreur}");
        assert!(erreur.contains("ajoutez"), "le refus dit quoi faire : {erreur}");

        // write_files sur un workspace read_only : incohérence dite au load.
        let (_d, p) = fixture_code("working_tree", true, json!({
            "edit_file": {"graph": "edit.mmd", "policy": {"write_files": true}}
        }));
        let erreur = p.err().unwrap();
        assert!(erreur.contains("read_only"), "{erreur}");

        // run sans porte : la clé à changer est nommée.
        let (_d, p) = fixture_code("working_tree", false, json!({
            "run_command": {"graph": "run.mmd", "policy": {"run_commands": true}}
        }));
        let erreur = p.err().unwrap();
        assert!(erreur.contains("workspace.commands"), "{erreur}");
    }

    /// **Le même moteur, deux politiques** : l'une lit un instantané sans
    /// rien pouvoir écrire, l'autre édite un arbre de travail — et le disque
    /// le prouve.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn le_meme_moteur_sous_deux_politiques() {
        // La politique cloud : un instantané, lecture seule.
        let (dir, p) = fixture_code("snapshot", true, json!({
            "read_file": {"graph": "read.mmd", "policy": {"read_files": true}}
        }));
        let backend = backend_de_code(dir.path(), p.unwrap());
        let lu = backend
            .call_tool("read_file", json!({"path": "main.rs"}))
            .unwrap();
        assert!(
            lu["result"].as_str().unwrap_or_default().contains("depart()"),
            "l'instantané se lit : {lu}"
        );

        // La politique de poste : l'arbre réel, l'édition permise.
        let (dir, p) = fixture_code("working_tree", false, json!({
            "read_file": {"graph": "read.mmd", "policy": {"read_files": true}},
            "edit_file": {"graph": "edit.mmd", "policy": {"write_files": true}}
        }));
        let backend = backend_de_code(dir.path(), p.unwrap());
        backend
            .call_tool("edit_file", json!({"path": "main.rs", "old": "depart()", "new": "arrivee()"}))
            .unwrap();
        assert!(
            std::fs::read_to_string(dir.path().join("sources/main.rs"))
                .unwrap()
                .contains("arrivee()"),
            "l'arbre de travail est édité sur le disque"
        );
    }

    /// **L'édition humaine par l'outil** (B1, 18 octobre 2026) : `read_file` en
    /// `format: "brut"` rend le fichier exact et son empreinte ; `edit_file` avec
    /// `content` seul écrit (les défauts vides du graphe ne le refusent plus), avec
    /// `expected_hash` ; une empreinte périmée refuse sans rien écrire.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    #[test]
    fn l_edition_humaine_lit_en_brut_et_ecrit_sur_l_empreinte_lue() {
        let (dir, p) = fixture_code("working_tree", false, json!({
            "read_file": {"graph": "read.mmd", "policy": {"read_files": true}},
            "edit_file": {"graph": "edit.mmd", "policy": {"write_files": true}}
        }));
        let backend = backend_de_code(dir.path(), p.unwrap());
        let fichier = dir.path().join("sources/main.rs");
        let lu = backend.call_tool("read_file", json!({"path": "main.rs", "format": "brut"})).unwrap();
        let lu = &lu["result"];
        assert_eq!(lu["content"].as_str().unwrap(), std::fs::read_to_string(&fichier).unwrap(), "{lu}");
        let empreinte = lu["content_hash"].as_str().unwrap().to_string();
        let neuf = format!("{}// ajouté par l'IDE\n", lu["content"].as_str().unwrap());
        backend
            .call_tool("edit_file", json!({"path": "main.rs", "content": neuf, "expected_hash": empreinte}))
            .unwrap();
        assert_eq!(std::fs::read_to_string(&fichier).unwrap(), neuf, "content seul, par l'outil, écrit tel quel");
        // L'ancienne empreinte est périmée : refus, rien d'écrit.
        let err = backend
            .call_tool("edit_file", json!({"path": "main.rs", "content": "écrasé\n", "expected_hash": empreinte}))
            .unwrap_err();
        assert!(err.contains(crate::code_tools::STALE_EDIT), "{err}");
        assert_eq!(std::fs::read_to_string(&fichier).unwrap(), neuf, "rien n'est écrit sur une empreinte périmée");
        // Hors du worktree : refus.
        assert!(backend
            .call_tool("edit_file", json!({"path": "../hors.rs", "content": "x", "expected_hash": empreinte}))
            .is_err());
        assert!(!dir.path().join("hors.rs").exists());
        // content et old ensemble : l'appel est refusé à l'exécution, avec le nom
        // des deux, et rien n'est écrit (le graphe, lui, se construit : cbe99e380).
        let err = backend
            .call_tool("edit_file", json!({"path": "main.rs", "content": "écrasé\n", "old": "arrivee", "new": "x", "expected_hash": empreinte}))
            .unwrap_err();
        assert!(err.contains("'content'") && err.contains("'old'") && err.contains("exclusive"), "{err}");
        assert_eq!(std::fs::read_to_string(&fichier).unwrap(), neuf, "rien n'est écrit sur un appel refusé");
    }

    /// **Un backend en mots seuls démarre sans service d'embarquement** —
    /// signalé par la session mémoire : connect était appelé à l'ouverture
    /// sans regarder les signaux, et une adresse injoignable empêchait un
    /// backend bm25-only de démarrer. Et l'inverse : un backend qui déclare
    /// du vecteur refuse l'absence de service en la nommant.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn un_backend_en_mots_seuls_demarre_sans_service() {
        // Le notebook, ramené aux mots seuls, avec une adresse injoignable.
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
        let dir = tempfile::tempdir().unwrap();
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        copier(&src, dir.path());
        std::fs::copy(
            src.join("../../tools/search_structured.mmd"),
            dir.path().join("search_structured.mmd"),
        )
        .unwrap();
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
        manifest["entities"]["Note"]["config"]["signals"] = json!(["bm25"]);
        manifest["embeddings"]["address"] = json!("127.0.0.1:9");
        manifest["vector_extension"] = json!(extension_vector_de_test());
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let prepared = PreparedBackend::load(&chemin).unwrap();
        assert!(!prepared.needs_embeddings(), "aucun signal vecteur déclaré");
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let backend = prepared
            .open(Box::new(conn), None)
            .expect("un backend en mots seuls démarre sans service");
        let r = backend
            .call_tool("put_note", json!({"record": {"key": "k1", "text": "le four ne chauffe plus", "labels": [], "stage": "working"}}))
            .unwrap();
        assert!(r.get("ok").map(|v| v != false).unwrap_or(true), "{r}");

        // Le notebook d'origine (vecteur déclaré) démarre aussi sans service
        // (10 octobre 2026), mais le dit dans son reçu, en nommant quoi
        // faire : `describe` et `index_state` portent l'avertissement, parce
        // que stderr n'est lu par personne quand le backend tourne en service.
        // Une seconde copie, ses signaux vecteur gardés : ses graphes pris au
        // gabarit par chemin absolu, et l'extension de l'arbre bâti — le
        // gabarit la cherche relativement à lui-même (ticket ouvert).
        let dir_vecteur = tempfile::tempdir().unwrap();
        copier(&src, dir_vecteur.path());
        let chemin = dir_vecteur.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        for outil in manifest["tools"].as_object_mut().unwrap().values_mut() {
            if let Some(graphe) = outil["graph"].as_str().filter(|g| g.starts_with("..")) {
                outil["graph"] = json!(src.join(graphe).to_string_lossy());
            }
        }
        manifest["vector_extension"] = json!(extension_vector_de_test());
        // Un service déclaré où personne n'écoute (port 1) : la raison dit
        // « pas joint » et l'adresse, donc « démarrez-le », pas « déclarez-le ».
        manifest["embeddings"]["address"] = json!("127.0.0.1:1");
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let prepared = PreparedBackend::load(&chemin).unwrap();
        assert!(prepared.needs_embeddings());
        let (embedder, raison) = prepared.embedder_or_absent();
        assert!(embedder.is_none(), "personne n'écoute au port 1");
        let raison = raison.expect("la porte connaît la raison");
        assert!(raison.contains("pas joint") && raison.contains("127.0.0.1:1"), "{raison}");
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let backend = prepared
            .open_with_reason(Box::new(conn), None, Some(raison))
            .expect("du vecteur déclaré sans service démarre en le disant");
        let avertissements = backend.avertissements();
        assert_eq!(avertissements.len(), 1, "{avertissements:?}");
        assert!(avertissements[0].contains("pas de service d'embarquement"), "{avertissements:?}");
        assert!(
            avertissements[0].contains("démarrez-le") && avertissements[0].contains("127.0.0.1:1"),
            "le reçu dit la raison et quoi faire, pas seulement stderr : {avertissements:?}"
        );
        assert_eq!(backend.describe()["warnings"], json!(avertissements), "le reçu de describe porte l'avertissement");
    }

    /// **Une extension notée qui ne se charge pas se dit à l'ouverture** (ticket
    /// `docs/coeur-cpp-hotfixs-tickets/tickets/2026-10-10-ouverture-sans-une-extension-dont-une-table-depend.md`,
    /// 15 novembre 2026). À chaque bascule de lib, la première ouverture lit dans `<base>.extensions`
    /// l'extension vecteur de la lib d'avant, que le moteur refuse ; il le range dans `extension_error`
    /// de SHOW_INDEXES, et l'index qui en dépend peut se retrouver détaché puis rebâti par
    /// `ensure_vector_index`. Ici, le fichier noté désigne un chemin absent : l'ouverture réussit, et
    /// son reçu (`avertissements`, `describe()["warnings"]`) doit nommer l'extension, son chemin et la
    /// cause — stderr n'est lu par personne quand le backend tourne en service.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn une_extension_notee_qui_ne_se_charge_pas_se_dit_a_l_ouverture() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
        let dir = tempfile::tempdir().unwrap();
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        copier(&src, dir.path());
        std::fs::copy(src.join("../../tools/search_structured.mmd"), dir.path().join("search_structured.mmd")).unwrap();
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
        manifest["vector_extension"] = json!(extension_vector_de_test());
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        let base = dir.path().join("notes.rag3db");
        let ouvrir = || -> Backend {
            let prepared = PreparedBackend::load(&chemin).unwrap();
            let conn = crate::Rag3dbConnection::new(&base).expect("base sur disque");
            // Sans embarqueur : l'ouverture refuse un embarqueur factice, et un notebook vectoriel sans
            // service démarre en le disant (`un_backend_en_mots_seuls_demarre_sans_service`). Les vecteurs ne
            // sont pas le sujet : l'index vectoriel et son extension le sont.
            prepared
                .open_with_reason(Box::new(conn), None, Some("pas de service : témoin de l'extension notée".into()))
                .expect("le notebook s'ouvre")
        };
        {
            let backend = ouvrir();
            assert!(
                !backend.avertissements().iter().any(|a| a.contains(".rag3db_extension")),
                "première ouverture : aucune extension dite manquante : {:?}",
                backend.avertissements()
            );
            for (cle, texte) in [("k1", "le four ne chauffe plus"), ("k2", "la porte du four grince"), ("k3", "acheter du pain")] {
                let r = backend
                    .call_tool("put_note", json!({"record": {"key": cle, "text": texte, "labels": [], "stage": "working"}}))
                    .unwrap();
                assert!(r.get("ok").map(|v| v != false).unwrap_or(true), "{r}");
            }
        }
        // Le fichier noté à côté de la base : l'extension vecteur, chargée par l'ouverture.
        let notees = PathBuf::from(format!("{}.extensions", base.display()));
        let avant = std::fs::read_to_string(&notees).expect("l'ouverture note l'extension chargée");
        assert!(avant.contains("VECTOR"), "{avant}");
        let absent = dir.path().join("lib-d-avant/libvector.rag3db_extension");
        std::fs::write(&notees, format!("VECTOR\t{}\n", absent.display())).unwrap();

        let backend = ouvrir();
        let recherche = backend.call_tool("search_notes", json!({"query": "four", "options": {"signals": ["vector"]}}));
        println!("[témoin] la recherche vectorielle après l'ouverture : {recherche:?}");
        let avertissements = backend.avertissements();
        println!("[témoin] les avertissements du reçu : {avertissements:?}");
        let dit = avertissements.iter().find(|a| a.contains(&absent.display().to_string()));
        assert!(
            dit.is_some_and(|a| a.to_lowercase().contains("vector")),
            "[check: extension-notee-dite] le reçu doit nommer l'extension notée qui ne s'est pas chargée et son chemin : {avertissements:?}"
        );
        assert_eq!(backend.describe()["warnings"], json!(avertissements), "describe porte les mêmes avertissements");
    }

    /// **Un gabarit copié hors de l'arbre trouve l'extension du bâti** (ticket
    /// « un gabarit livré cherche l'extension vector relativement à
    /// lui-même ») : le notebook copié ailleurs, comme un paquet installé ou
    /// un worktree sans moteur, son `vector_extension` **tel que livré**,
    /// s'ouvre en trouvant l'extension du bâti déclaré (RAG3DB_ROOT).
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn un_gabarit_copie_hors_de_l_arbre_trouve_l_extension_du_bati() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
        let dir = tempfile::tempdir().unwrap();
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        copier(&src, dir.path());
        std::fs::copy(src.join("../../tools/search_structured.mmd"), dir.path().join("search_structured.mmd")).unwrap();
        let chemin = dir.path().join("backend.json");
        let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
        manifest["entities"]["Note"]["config"]["signals"] = json!(["bm25"]);
        manifest["embeddings"]["address"] = json!("127.0.0.1:9");
        std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
        // Le bâti est déclaré par RAG3DB_ROOT, comme dans toute passe.
        let _ = extension_vector_de_test();
        let prepared = PreparedBackend::load(&chemin).unwrap();
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let backend = prepared
            .open(Box::new(conn), None)
            .unwrap_or_else(|e| panic!("le gabarit copié doit trouver l'extension du bâti : {e}"));
        let r = backend
            .call_tool("put_note", json!({"record": {"key": "k1", "text": "le four ne chauffe plus", "labels": [], "stage": "working"}}))
            .unwrap();
        assert!(r.get("ok").map(|v| v != false).unwrap_or(true), "{r}");
        assert_eq!(backend.prepared().manifest.vector_extension, Path::new(DEFAULT_VECTOR_EXTENSION), "le gabarit livré nomme l'extension");

        // Les refus nomment ce qui manque : un chemin forcé, puis un nom que
        // rien ne porte (la liste des endroits cherchés, et la variable).
        for (declare, attendus) in [
            ("ailleurs/libvector.rag3db_extension", vec!["introuvable", "ailleurs/libvector.rag3db_extension", "relatif"]),
            ("inexistante", vec!["« inexistante » introuvable", "libinexistante.rag3db_extension", "RAG3DB_ROOT"]),
        ] {
            manifest["vector_extension"] = json!(declare);
            std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
            let erreur = PreparedBackend::load(&chemin).unwrap().vector_extension_path().unwrap_err();
            for a in attendus {
                assert!(erreur.contains(a), "« {a} » absent du refus : {erreur}");
            }
        }
    }

    /// **Le crochet après outil** : la section s'ajoute au rendu, une
    /// erreur du crochet laisse l'outil entier, et un crochet qui demande
    /// un nœud interdit est refusé au chargement, en disant quoi faire.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn le_crochet_apres_outil_enrichit_se_tait_et_se_valide() {
        // Le montage notebook en mots seuls, comme le test des embarquements.
        fn montage(after: Value, gabarit: &str) -> (tempfile::TempDir, Result<PreparedBackend, String>) {
            let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
            let dir = tempfile::tempdir().unwrap();
            fn copier(src: &Path, dst: &Path) {
                std::fs::create_dir_all(dst).unwrap();
                for entry in std::fs::read_dir(src).unwrap() {
                    let entry = entry.unwrap();
                    let cible = dst.join(entry.file_name());
                    if entry.file_type().unwrap().is_dir() {
                        copier(&entry.path(), &cible);
                    } else {
                        std::fs::copy(entry.path(), &cible).unwrap();
                    }
                }
            }
            copier(&src, dir.path());
            std::fs::copy(
                src.join("../../tools/search_structured.mmd"),
                dir.path().join("search_structured.mmd"),
            )
            .unwrap();
            std::fs::write(dir.path().join("apres_essai.mmd"), gabarit).unwrap();
            let chemin = dir.path().join("backend.json");
            let mut manifest: Value =
                serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
            manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
            manifest["entities"]["Note"]["config"]["signals"] = json!(["bm25"]);
            manifest["embeddings"]["address"] = json!("127.0.0.1:9");
            manifest["tools"]["put_note"]["after"] = after;
            manifest["vector_extension"] = json!(extension_vector_de_test());
            std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
            let prepared = PreparedBackend::load(&chemin);
            (dir, prepared)
        }
        let carte = "%% tool: apres_essai\n%% description: essai\n%% result: schema.result\n\ngraph LR\n    schema[\"SchemaNode\"]\n";

        // (a) La section s'ajoute au rendu de l'outil.
        let (_d, prepared) = montage(json!({"graph": "apres_essai.mmd", "title": "À voir aussi"}), carte);
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let backend = prepared.unwrap().open(Box::new(conn), None).unwrap();
        let r = backend
            .call_tool("put_note", json!({"record": {"key": "k1", "text": "essai", "labels": [], "stage": "working"}}))
            .unwrap();
        let rendu = serde_json::to_string(&r).unwrap();
        assert!(rendu.contains("À voir aussi"), "la section du crochet manque : {rendu}");

        // (b) Un gabarit qui exige un paramètre que l'appel ne porte pas :
        // l'outil répond entier, sans section — le crochet se tait et le dit.
        let exigeant = "%% tool: apres_essai\n%% description: essai\n%% param: inconnu string! -- jamais fourni\n%% result: schema.result\n\ngraph LR\n    schema[\"SchemaNode(target=$inconnu)\"]\n";
        let (_d, prepared) = montage(json!({"graph": "apres_essai.mmd"}), exigeant);
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let backend = prepared.unwrap().open(Box::new(conn), None).unwrap();
        let r = backend
            .call_tool("put_note", json!({"record": {"key": "k2", "text": "essai", "labels": [], "stage": "working"}}))
            .unwrap();
        let rendu = serde_json::to_string(&r).unwrap();
        assert!(r.get("delivery").is_some(), "l'outil répond entier : {rendu}");
        assert!(!rendu.contains("À voir aussi"), "pas de section sur une erreur : {rendu}");

        // (c) Un nœud interdit dans le crochet : refus au chargement, qui
        // dit quoi faire.
        let interdit = "%% tool: apres_essai\n%% description: essai\n%% result: run.result\n\ngraph LR\n    run[\"RunCommandNode(command='ls')\"]\n";
        let (_d, prepared) = montage(json!({"graph": "apres_essai.mmd"}), interdit);
        let erreur = prepared.err().expect("un crochet qui lance se refuse au chargement");
        assert!(erreur.contains("crochet"), "{erreur}");
        assert!(erreur.contains("RunCommandNode"), "le refus nomme le nœud : {erreur}");

        // (d) Un gabarit qui demande les uuids des résultats sans dire d'où
        // ils viennent : refus au chargement, qui nomme results_port.
        let avide = "%% tool: apres_essai\n%% description: essai\n%% param: result_uuids json! -- les identités résolues\n%% result: src.query\n\ngraph LR\n    src[\"KBQuerySourceNode(kb_name='k', query='q', options=$result_uuids)\"]\n";
        let (_d, prepared) = montage(json!({"graph": "apres_essai.mmd"}), avide);
        let erreur = prepared.err().expect("result_uuids sans results_port se refuse");
        assert!(erreur.contains("results_port"), "le refus dit quoi déclarer : {erreur}");

        // (e) La porte des vecteurs : rien n'est indexé pour Note, le
        // crochet se tait — même graphe que (a), qui parlait.
        let (_d, prepared) = montage(
            json!({"graph": "apres_essai.mmd", "silent_unless_vectors_ready": "Note"}),
            carte,
        );
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let backend = prepared.unwrap().open(Box::new(conn), None).unwrap();
        let r = backend
            .call_tool("put_note", json!({"record": {"key": "k3", "text": "essai", "labels": [], "stage": "working"}}))
            .unwrap();
        let rendu = serde_json::to_string(&r).unwrap();
        assert!(
            !rendu.contains("À voir aussi"),
            "vecteurs pas prêts : le crochet se tait : {rendu}"
        );
    }

    /// **Les signaux du schéma nommé se valident dans les deux sens** : le
    /// signal sans modèle, la clé sans index, le signal inconnu — chacun
    /// refuse au chargement en disant quoi faire.
    // Un espace de travail de code (`fixture_code`) : la clé `workspace` exige la feature.
    #[cfg(feature = "code")]
    #[test]
    fn index_signals_se_valide_dans_les_deux_sens() {
        let (_d, p) = fixture_code("working_tree", false, json!({}));
        assert!(p.is_ok(), "le montage de base passe");

        // index_signals sans index.
        let patch = |m: &mut Value| {
            m["workspace"]["index_signals"] = json!({"Scope": ["sparse"]});
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("workspace.index"), "{e}");

        // sparse déclaré sans models.sparse.
        let patch = |m: &mut Value| {
            m["workspace"]["index"] = json!("code");
            m["workspace"]["index_signals"] = json!({"Scope": ["bm25", "vector", "sparse"]});
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("models.sparse"), "{e}");

        // signal inconnu.
        let patch = |m: &mut Value| {
            m["workspace"]["index"] = json!("code");
            m["workspace"]["index_signals"] = json!({"Scope": ["fuzzy"]});
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("fuzzy"), "{e}");
    }

    /// **Une entité sans champ de contenu est refusée au chargement**, en la
    /// nommant, et plus seulement à l'ouverture (relevé du lot 4 d'everything
    /// declarative). Et une erreur de la configuration d'une entité dit de
    /// quelle entité elle vient.
    #[test]
    fn une_entite_sans_contenu_est_refusee_au_chargement_en_la_nommant() {
        fn copier(src: &Path, dst: &Path) {
            std::fs::create_dir_all(dst).unwrap();
            for entry in std::fs::read_dir(src).unwrap() {
                let entry = entry.unwrap();
                let cible = dst.join(entry.file_name());
                if entry.file_type().unwrap().is_dir() {
                    copier(&entry.path(), &cible);
                } else {
                    std::fs::copy(entry.path(), &cible).unwrap();
                }
            }
        }
        let charger = |patch: &dyn Fn(&mut Value)| {
            let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook");
            let dir = tempfile::tempdir().unwrap();
            copier(&src, dir.path());
            std::fs::copy(src.join("../../tools/search_structured.mmd"), dir.path().join("search_structured.mmd")).unwrap();
            let chemin = dir.path().join("backend.json");
            let mut manifest: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
            manifest["tools"]["search_notes"]["graph"] = json!("search_structured.mmd");
            patch(&mut manifest);
            std::fs::write(&chemin, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
            let p = PreparedBackend::load(&chemin);
            (dir, p)
        };
        // Plein texte seul, aucun champ de contenu : refusée au chargement.
        let (_d, p) = charger(&|m: &mut Value| {
            m["entities"]["Note"]["config"]["fields"]["text"]["isContent"] = json!(false);
            m["entities"]["Note"]["config"]["signals"] = json!(["bm25"]);
        });
        let e = p.err().expect("refusée au chargement");
        assert!(e.starts_with("Note: aucun champ de contenu"), "{e}");
        assert!(e.contains("isContent"), "le refus dit quoi écrire : {e}");
        // Avec un signal vecteur, c'est `validate()` qui refuse : son erreur
        // porte maintenant le nom de l'entité.
        let (_d, p) = charger(&|m: &mut Value| {
            m["entities"]["Note"]["config"]["fields"]["text"]["isContent"] = json!(false);
        });
        let e = p.err().expect("refusée au chargement");
        assert!(e.starts_with("Note: "), "l'erreur nomme l'entité : {e}");
        // Le gabarit tel quel se charge.
        let (_d, p) = charger(&|_m: &mut Value| {});
        p.expect("le carnet tel quel se charge");
    }

    /// **Les fonctions de verrou déclarées** (`workspace.locks_via`) se
    /// lisent à l'ingestion du code : sans `index: "code"`, refusées au
    /// chargement ; avec, lues telles quelles.
    // Un espace de travail de code (`fixture_code`) : la clé `workspace` exige la feature.
    #[cfg(feature = "code")]
    #[test]
    fn locks_via_exige_le_schema_de_code() {
        let patch = |m: &mut Value| {
            m["workspace"]["locks_via"] = json!(["acquireLock"]);
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("workspace.locks_via"), "{e}");

        let patch = |m: &mut Value| {
            m["workspace"]["index"] = json!("code");
            m["workspace"]["locks_via"] = json!(["acquireLock", "lockRowForWrite"]);
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let p = p.expect("déclarées avec le schéma de code");
        assert_eq!(p.manifest.workspace.as_ref().unwrap().locks_via, vec!["acquireLock", "lockRowForWrite"]);
    }

    /// **Les renommages déclarés** (`workspace.imports`) : sans `index: "code"`, refusés ; une langue sans
    /// règles d'import, refusée en la nommant ; une langue connue, lue telle quelle.
    #[cfg(feature = "code")]
    #[test]
    fn imports_exige_le_schema_de_code_et_une_langue_connue() {
        let renommages = json!({ "python": { "distributions": { "mon-paquet": ["mon_module"] } } });
        let r = renommages.clone();
        let patch = move |m: &mut Value| {
            m["workspace"]["imports"] = r.clone();
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("workspace.imports"), "{e}");

        let patch = |m: &mut Value| {
            m["workspace"]["index"] = json!("code");
            m["workspace"]["imports"] = json!({ "cobol": { "distributions": {} } });
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let e = p.err().unwrap();
        assert!(e.contains("« cobol »") && e.contains("python"), "{e}");

        let r = renommages.clone();
        let patch = move |m: &mut Value| {
            m["workspace"]["index"] = json!("code");
            m["workspace"]["imports"] = r.clone();
        };
        let (_d, p) = fixture_code_avec("working_tree", false, json!({}), &patch);
        let p = p.expect("une langue connue se charge");
        let w = p.manifest.workspace.as_ref().unwrap();
        assert_eq!(w.imports["python"].distributions["mon-paquet"], vec!["mon_module"]);
        assert!(!w.imports["python"].replace);
        assert_eq!(w.index_gate().imports, w.imports, "la porte de l'index les porte jusqu'à la synchronisation");
    }

    /// **The search tools say when each is the right one** (P1, Algareth's empirical runs of 16 November 2026:
    /// `search_code` was never chosen, 0 of 82 calls, while `grep_files` was taken for questions of meaning). In
    /// the shipped `code` and `atelier` templates, in English: `search_code` is the first tool for a question in
    /// words, a "where is … decided", or a name one is not sure of; `grep_files` is for an exact string only,
    /// and sends a question of meaning to `search_code`.
    #[test]
    fn the_search_tool_descriptions_say_when_each_is_the_right_one() {
        for gabarit in ["templates/backends/code/backend.json", "templates/backends/code/snapshot.json", "templates/backends/atelier/backend.json"] {
            let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join(gabarit);
            let m: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
            let search = m["tools"]["search_code"]["description"].as_str().unwrap_or_default();
            let grep = m["tools"]["grep_files"]["description"].as_str().unwrap_or_default();
            for attendu in ["Use first", "where is", "not sure of the exact name"] {
                assert!(search.contains(attendu), "{gabarit}: search_code says « {attendu} »: {search}");
            }
            for attendu in ["exact string", "search_code"] {
                assert!(grep.contains(attendu), "{gabarit}: grep_files says « {attendu} »: {grep}");
            }
        }
    }

    /// **`models.embed` et `embeddings` disent la même chose** : l'une ou
    /// l'autre, jamais les deux, et l'absence des deux se dit au chargement.
    /// **Le nom de l'agent** (c7, 15 novembre, le nom des agents (1)) : « équipier » sans déclaration,
    /// `agent.name` du manifeste sinon, la surcharge de la tâche avant tout ; un nom vide ou de plusieurs
    /// lignes est refusé à la lecture, en le nommant. Le gabarit de code livré n'en impose aucun.
    #[test]
    fn le_nom_de_l_agent_se_declare_et_se_surcharge() {
        let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/code/backend.json");
        let base: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
        assert!(base.get("agent").is_none(), "le gabarit de code livré n'impose pas de nom");
        let sans: BackendManifest = serde_json::from_value(base.clone()).unwrap();
        assert_eq!(nom_de_l_agent(&sans, &Surcharges::default()), "équipier");
        let mut nomme = base.clone();
        nomme["agent"] = json!({"name": "Algareth"});
        let nomme: BackendManifest = serde_json::from_value(nomme).unwrap();
        assert_eq!(nom_de_l_agent(&nomme, &Surcharges::default()), "Algareth");
        let tache = Surcharges { nom_de_l_agent: Some("Ombre".into()), ..Default::default() };
        assert_eq!(nom_de_l_agent(&nomme, &tache), "Ombre", "la tâche surcharge le manifeste");
        // La persona : un texte court, plusieurs lignes permises, 600 caractères au plus ; vide ou absente,
        // rien. La tâche la surcharge comme le nom.
        assert_eq!(nomme.persona_de_l_agent(&Surcharges::default()), None, "sans persona, rien");
        let mut avec = base.clone();
        avec["agent"] = json!({"name": "Algareth", "persona": "Bref et précis.\nUn brin d'ironie."});
        let avec: BackendManifest = serde_json::from_value(avec).unwrap();
        assert_eq!(avec.persona_de_l_agent(&Surcharges::default()).as_deref(), Some("Bref et précis.\nUn brin d'ironie."));
        let autre = Surcharges { persona_de_l_agent: Some("Solennel.".into()), ..Default::default() };
        assert_eq!(avec.persona_de_l_agent(&autre).as_deref(), Some("Solennel."), "la tâche surcharge la persona");
        let mut vide = base.clone();
        vide["agent"] = json!({"persona": "   "});
        assert_eq!(serde_json::from_value::<BackendManifest>(vide).unwrap().persona_de_l_agent(&Surcharges::default()), None, "une persona vide n'ajoute rien");
        let mut longue = base.clone();
        longue["agent"] = json!({"persona": "x".repeat(601)});
        let e = serde_json::from_value::<BackendManifest>(longue).expect_err("trop longue").to_string();
        assert!(e.contains("agent.persona") && e.contains("600"), "le refus nomme le champ et le plafond : {e}");
        for faux in [json!(""), json!("   "), json!("deux\nlignes")] {
            let mut m = base.clone();
            m["agent"] = json!({"name": faux});
            let e = serde_json::from_value::<BackendManifest>(m).expect_err("un nom vide ou de plusieurs lignes est refusé").to_string();
            assert!(e.contains("agent.name"), "le refus nomme le champ : {e}");
        }
    }

    #[test]
    fn l_embarquement_se_declare_par_models_embed_ou_par_embeddings() {
        use crate::model_source::{Capability, Provider};
        let chemin = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json");
        let base: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();

        // La section d'avant : une adresse explicite reste prioritaire,
        // indépendamment du routage par environnement du gabarit livré.
        let mut explicite = base.clone();
        explicite["embeddings"]["address"] = json!("service-explicite.test:1");
        let avant: BackendManifest = serde_json::from_value(explicite).unwrap();
        let s = avant.embed_source().unwrap();
        assert_eq!((s.provider, s.model.as_str(), s.dimensions), (Provider::Service, "bge-m3", Some(1024)));
        assert_eq!(s.address.0, ["service-explicite.test:1"]);

        // La même chose sous `models.embed`, sans adresse : elle viendra de l'environnement.
        let mut neuf = base.clone();
        neuf.as_object_mut().unwrap().remove("embeddings");
        neuf["models"] = json!({"embed": {"provider": "service", "model": "granite-278m", "dimensions": 768}});
        let neuf: BackendManifest = serde_json::from_value(neuf).unwrap();
        let s = neuf.embed_source().unwrap();
        assert_eq!((s.provider, s.model.as_str(), s.dimensions, s.address.is_empty()), (Provider::Service, "granite-278m", Some(768), true));
        assert!(neuf.models.contains_key(&Capability::Embed));

        // Les deux à la fois, ou aucune : une erreur qui dit laquelle.
        let mut deux = base.clone();
        deux["models"] = json!({"embed": {"model": "granite-278m", "dimensions": 768}});
        let e = serde_json::from_value::<BackendManifest>(deux).unwrap().embed_source().unwrap_err();
        assert!(e.contains("gardez-en un"), "{e}");
        let mut aucune = base.clone();
        aucune.as_object_mut().unwrap().remove("embeddings");
        let e = serde_json::from_value::<BackendManifest>(aucune).unwrap().embed_source().unwrap_err();
        assert!(e.contains("models.embed"), "{e}");
        // Une capacité inconnue est une faute de frappe, pas un modèle.
        let mut faute = base;
        faute["models"] = json!({"embedd": {"model": "x"}});
        assert!(serde_json::from_value::<BackendManifest>(faute).is_err());
    }

    /// Sans aucune description déclarée, rien ne change : les textes des
    /// gabarits se rendent tels quels — une base d'avant se relit et se
    /// décrit comme avant.
    #[test]
    fn sans_description_les_gabarits_gardent_leur_texte() {
        let p = PreparedBackend::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json"),
        )
        .unwrap();
        let d = p.describe();
        let put = d["tools"].as_array().unwrap().iter().find(|t| t["name"] == "put_note").unwrap();
        let texte = put["description"].as_str().unwrap();
        assert!(texte.contains("révision attendue"), "{texte}");
        assert!(!texte.contains("Cible «"), "pas d'entité à dire : {texte}");
    }
    /// **describe_backend says the highlighting's budget in force** (1 December 2026): an agent whose sparse
    /// highlighting fell back reads why — the default, or what the manifest declares.
    #[test]
    fn describe_backend_says_the_sparse_highlighting_budget() {
        let (mut p, _) = search_fixture();
        assert_eq!(p.search_description()["highlights"], json!({"sparse_timeout_ms": 1000}), "the default");
        p.manifest.highlights.sparse_timeout_ms = 30_000;
        assert_eq!(p.search_description()["highlights"], json!({"sparse_timeout_ms": 30000}), "the manifest's");
    }
    #[test]
    fn ad_hoc_search_validates_without_storage() {
        let (p, r) = search_fixture();
        let (_, def) = p.prepare_search(&r).unwrap();
        assert_eq!(def.nodes.len(), 1);
        let description = p.search_description();
        assert!(description["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .all(|n| n["type"] != "EntityRecordNode"));
    }
    #[test]
    fn ad_hoc_search_rejects_unknown_entities_parameters_fields_and_outputs() {
        let (p, mut r) = search_fixture();
        r.arguments["entity"] = json!("Missing");
        assert!(p.prepare_search(&r).unwrap_err().contains("unknown entity"));
        r.arguments["entity"] = json!("Note");
        r.arguments["typo"] = json!(1);
        assert!(p.prepare_search(&r).is_err());
        r.arguments.as_object_mut().unwrap().remove("typo");
        r.arguments["filter"] = json!({"path":{"path":["missing"],"value":true}});
        assert!(p.prepare_search(&r).is_err());
        r.arguments["filter"] = json!({"must":[]});
        r.metadata.push(OutputPort {
            node: "select".into(),
            port: "missing".into(),
        });
        assert!(p.prepare_search(&r).unwrap_err().contains("unknown output"));
    }
    #[test]
    fn ad_hoc_search_rejects_writes_and_oversized_graphs() {
        let (p, mut r) = search_fixture();
        r.arguments = json!({});
        // Use the existing known-valid write graph: rejection must be policy, not parsing.
        let tool = &p.tools["put_note"];
        r.mermaid = tool.to_mermaid();
        r.arguments =
            json!({"entity":"Note","record":{"key":"x","text":"x","labels":[],"stage":"working"}});
        let err = p.prepare_search(&r).unwrap_err();
        assert!(err.contains("EntityRecordNode"), "{err}");
        r.mermaid = " ".repeat(65537);
        assert!(p.prepare_search(&r).unwrap_err().contains("65536"));
    }
    /// **An agent declares an entity and a relation by a graph** (bricks 7c/7e, 1 December 2026): `DeclareEntityNode`
    /// writes `entities/<name>.json` (and its schema) and registers the entity at once, `DeclareRelationNode` writes
    /// `relations/<name>.json` and registers the relation; the backend loads them as declared. An evolution with loss on
    /// an entity that has records is refused, saying the count: played dry, the stand-in says the refusal it would have
    /// met; played for real, nothing is written. An entity the manifest declares is not the agent's to redeclare.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_agent_declares_an_entity_and_a_relation_by_a_graph() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "DeclareEntityNode", "DeclareRelationNode", "IngestEntitiesNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let declare = |kind: &str, name: &str, declaration: Value, dry: bool| {
            let mmd = format!("%% tool: probe\n%% description: declares\n%% param: d any! -- The declaration\n%% result: n.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$d)\"]\n    n[\"{kind}(name='{name}')\"]\n    v -->|value:declaration| n\n");
            backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"d": declaration}, "dry_run": dry}))
        };
        // The schema says the fields the config gives: a field the schema keeps is kept (the declared config takes the
        // schema's fields, as the loading does), so a loss drops it from both.
        let car = |fields: Value| {
            let properties: serde_json::Map<String, Value> = fields.as_object().unwrap().keys().map(|k| (k.clone(), json!({"type": "string"}))).collect();
            json!({"schema": {"type": "object", "properties": properties}, "config": {"fields": fields, "hashsafe": ["key"]}})
        };
        let full = json!({"key": {"type": "string", "isContent": true}, "fuel": {"type": "string", "values": ["Diesel", "Essence"]}});
        let r = declare("DeclareEntityNode", "Car", car(full.clone()), false).unwrap_or_else(|e| panic!("an entity declared: {e}"));
        assert_eq!(r["result"]["declared"], json!("Car"), "{r}");
        assert!(dir.path().join("entities/Car.json").is_file(), "its file is written");
        let loaded = PreparedBackend::load(&path).unwrap_or_else(|e| panic!("the backend loads its declared entity: {e}"));
        assert_eq!(loaded.describe()["entity_sources"]["Car"], json!("entities/Car.json"));

        let ingest = "%% tool: probe\n%% description: ingests\n%% param: rows list! -- Rows\n%% result: i.done\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Car')\"]\n    v -->|value:records| i\n";
        let ingested = backend.call("run_graph", json!({"mermaid": ingest, "arguments": {"rows": [{"key": "a", "fuel": "Diesel"}]}, "dry_run": false})).unwrap_or_else(|e| panic!("a record ingested: {e}"));
        assert_eq!(backend.catalog.lock().unwrap().count("Car").unwrap(), 1, "the record is in the catalog: {ingested}");
        let lossy = car(json!({"key": {"type": "string", "isContent": true}}));
        let dry = declare("DeclareEntityNode", "Car", lossy.clone(), true).unwrap_or_else(|e| panic!("a dry declaration answers: {e}"));
        let would = dry["would"][0]["detail"].to_string();
        assert!(would.contains("fuel") && would.contains("1"), "the refusal it would meet: {dry}");
        let e = declare("DeclareEntityNode", "Car", lossy, false).expect_err("an evolution with loss");
        assert!(e.contains("fuel") && e.contains("1"), "{e}");

        let rel = json!({"from": "Car", "to": "Car", "cardinality": "many-to-many", "match": {"from": "fuel", "to": "fuel"}});
        declare("DeclareRelationNode", "same_fuel", rel, false).unwrap_or_else(|e| panic!("a relation declared: {e}"));
        assert!(dir.path().join("relations/same_fuel.json").is_file(), "its file is written");
        let e = declare("DeclareEntityNode", "Note", car(full), false).expect_err("an entity of the manifest");
        assert!(e.contains("Note") && e.contains("manifest"), "{e}");
    }

    /// **A declared entity has at once every field of its inline schema** (2 December 2026, the agent team demo's
    /// witness 1: products declared by a graph, then ingested, refused « Cannot find property categories »). A backend
    /// that loads an entity's file adds to its fields those of its schema; the declaration by a graph registered its
    /// `config` alone, so a property only the schema gives had no column until the backend reopened. Declared with a
    /// schema whose `tags` the config does not name, an item is ingested with its tags and found by them.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_declared_entity_has_at_once_every_field_of_its_inline_schema() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "DeclareEntityNode", "IngestEntitiesNode", "SelectRecordsNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let play = |mmd: &str, arguments: Value| backend.call("run_graph", json!({"mermaid": mmd, "arguments": arguments, "dry_run": false}));
        let declaration = json!({
            "schema": {"type": "object", "properties": {"key": {"type": "string"}, "tags": {"type": "array", "items": {"type": "string"}}}},
            "config": {"fields": {"key": {"type": "string", "isContent": true}}, "hashsafe": ["key"]}
        });
        let declared = play(
            "%% tool: probe\n%% description: declares\n%% param: d any! -- The declaration\n%% result: n.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$d)\"]\n    n[\"DeclareEntityNode(name='Item')\"]\n    v -->|value:declaration| n\n",
            json!({"d": declaration}),
        )
        .unwrap_or_else(|e| panic!("the entity declared: {e}"));
        assert_eq!(declared["reloaded"], json!(true), "the backend reads its declarations again: {declared}");
        let ingested = play(
            "%% tool: probe\n%% description: ingests\n%% param: rows list! -- Rows\n%% result: i.report\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Item')\"]\n    v -->|value:records| i\n",
            json!({"rows": [{"key": "a", "tags": ["x", "y"]}, {"key": "b", "tags": ["z"]}]}),
        )
        .unwrap_or_else(|e| panic!("the items ingested with their tags: {e}"));
        assert_eq!(ingested["result"]["processed"], json!(2), "{ingested}");
        let found = play(
            "%% tool: probe\n%% description: selects\n%% param: filter json! -- The filter\n%% result: s.results\ngraph LR\n    s[\"SelectRecordsNode(entity='Item', filter=$filter, limit=0)\"]\n",
            json!({"filter": {"field": {"key": "tags", "value": [{"op": "has_any", "value": ["x"]}]}}}),
        )
        .unwrap_or_else(|e| panic!("the items found by their tags: {e}"));
        let keys: Vec<&str> = found["result"].as_array().unwrap_or_else(|| panic!("{found}")).iter().filter_map(|r| r["data"]["key"].as_str()).collect();
        assert_eq!(keys, vec!["a"], "the item tagged x, by the field only its schema gives: {found}");
    }

    /// **An ingestion links its records by the relation's matching key** (the catalogue's brick 7f, 1 December 2026).
    /// Vehicles ingested after their models are linked to them by `model` → `name`; a vehicle whose model is not there
    /// is not linked — never a link invented — and the report says how many were not matched, with their keys. A model
    /// ingested later links the vehicles waiting for it, the other way.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn an_ingestion_links_its_records_by_the_matching_key() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "IngestEntitiesNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        for d in ["entities", "relations", "schemas"] {
            std::fs::create_dir_all(dir.path().join(d)).unwrap();
        }
        let text = json!({"type": "string"});
        let declare = |name: &str, props: Value, fields: Value| {
            std::fs::write(dir.path().join(format!("schemas/{name}.json")), serde_json::to_vec(&json!({"type": "object", "properties": props})).unwrap()).unwrap();
            std::fs::write(dir.path().join(format!("entities/{name}.json")), serde_json::to_vec(&json!({"schema": format!("schemas/{name}.json"), "config": {"fields": fields, "hashsafe": ["key"]}})).unwrap()).unwrap();
        };
        declare("Model", json!({"key": text, "name": text}), json!({"key": {"type": "string", "isContent": true}, "name": {"type": "string"}}));
        declare("Vehicle", json!({"key": text, "model": text}), json!({"key": {"type": "string", "isContent": true}, "model": {"type": "string"}}));
        std::fs::write(dir.path().join("relations/of_model.json"), serde_json::to_vec(&json!({"from": "Vehicle", "to": "Model", "cardinality": "many-to-one", "match": {"from": "model", "to": "name"}})).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let ingest = |entity: &str, rows: Value| {
            let mmd = format!("%% tool: probe\n%% description: ingests\n%% param: rows list! -- Rows\n%% result: i.report\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='{entity}')\"]\n    v -->|value:records| i\n");
            backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"rows": rows}, "dry_run": false})).unwrap_or_else(|e| panic!("{entity} ingested: {e}"))
        };
        ingest("Model", json!([{"key": "m1", "name": "Clio"}, {"key": "m2", "name": "208"}]));
        {
            let cat = backend.catalog.lock().unwrap();
            let found = cat.find_by_field("Model", "name", crate::connection::CypherValue::String("Clio".into()), &["_uuid", "key"]);
            assert_eq!(cat.count("Model").unwrap(), 2, "the models are written; found by name: {found:?}");
            assert_eq!(found.as_ref().map(Vec::len).unwrap_or(0), 1, "Clio found by its name: {found:?}");
        }
        let r = ingest("Vehicle", json!([{"key": "v1", "model": "Clio"}, {"key": "v2", "model": "208"}, {"key": "v3", "model": "Zoe"}]));
        let of_model = &r["result"]["links"]["of_model"];
        assert_eq!((of_model["created"].clone(), of_model["unmatched"].clone()), (json!(2), json!(1)), "{r}");
        assert!(of_model["examples"].to_string().contains("Zoe"), "the key not matched: {r}");
        assert_eq!(backend.catalog.lock().unwrap().count_links("of_model").unwrap(), 2, "two links, none invented");
        let r = ingest("Model", json!([{"key": "m3", "name": "Zoe"}]));
        assert_eq!(r["result"]["links"]["of_model"]["created"], json!(1), "the vehicle waiting is linked: {r}");
        assert_eq!(backend.catalog.lock().unwrap().count_links("of_model").unwrap(), 3);
    }

    /// **A hand-edited entity file evolves without loss too** (1 December 2026, ca's condition on reloading the agent's
    /// declarations): at a reload, each entity file changed is compared with the entity in service by the evolution
    /// rule, with its records' count. Removing a field that has records is refused, naming it, and the old state stays in
    /// service; adding one passes and is registered at once.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_hand_edited_entity_file_evolves_without_loss_too() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "DeclareEntityNode", "IngestEntitiesNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let car = json!({"schema": {"type": "object", "properties": {"key": {"type": "string"}, "fuel": {"type": "string"}}},
            "config": {"fields": {"key": {"type": "string", "isContent": true}, "fuel": {"type": "string"}}, "hashsafe": ["key"]}});
        let declare = "%% tool: probe\n%% description: declares\n%% param: d any! -- The declaration\n%% result: n.result\ngraph LR\n    v[\"ValueNode(type='Any', value=$d)\"]\n    n[\"DeclareEntityNode(name='Car')\"]\n    v -->|value:declaration| n\n";
        backend.call("run_graph", json!({"mermaid": declare, "arguments": {"d": car}, "dry_run": false})).unwrap_or_else(|e| panic!("declared: {e}"));
        let ingest = "%% tool: probe\n%% description: ingests\n%% param: rows list! -- Rows\n%% result: i.done\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    i[\"IngestEntitiesNode(entity='Car')\"]\n    v -->|value:records| i\n";
        backend.call("run_graph", json!({"mermaid": ingest, "arguments": {"rows": [{"key": "a", "fuel": "Diesel"}]}, "dry_run": false})).unwrap_or_else(|e| panic!("ingested: {e}"));
        let file = dir.path().join("entities/Car.json");
        let mut written: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        written["config"]["fields"].as_object_mut().unwrap().remove("fuel");
        std::fs::write(&file, serde_json::to_vec_pretty(&written).unwrap()).unwrap();
        let e = backend.reload().err().expect("a populated field removed by hand");
        assert!(e.contains("fuel") && e.contains("1"), "{e}");
        assert!(backend.prepared().entities["Car"].fields.contains_key("fuel"), "the old state stays in service");
        written["config"]["fields"]["fuel"] = json!({"type": "string"});
        written["config"]["fields"]["doors"] = json!({"type": "int64"});
        std::fs::write(&file, serde_json::to_vec_pretty(&written).unwrap()).unwrap();
        // A field added by hand is added to its schema too, as a real edit is.
        let schema_file = dir.path().join("schemas/Car.json");
        let mut schema: Value = serde_json::from_str(&std::fs::read_to_string(&schema_file).unwrap()).unwrap();
        schema["properties"]["doors"] = json!({"type": "integer"});
        std::fs::write(&schema_file, serde_json::to_vec_pretty(&schema).unwrap()).unwrap();
        backend.reload().unwrap_or_else(|e| panic!("a field added by hand passes: {e}"));
        assert!(backend.catalog.lock().unwrap().entity_config("Car").is_some_and(|c| c.fields.contains_key("doors")), "registered at once");
    }

    /// **A declared graph is played once by its name** (30 November 2026, Lucie: « l'agent doit pouvoir exécuter une
    /// seule fois un graphe, s'il ne veut pas lui brancher un déclencheur ou activer celui qu'il a »). `run_graph
    /// {graph}` plays a tool's or a reaction's graph once, under the same bounds as a free graph, and says it was once;
    /// a reaction's trigger is left as it was — no reaction runs, none is mounted, and its event cursor is not drained.
    /// An unknown name is refused with the graphs there are; a name and a Mermaid text together are refused.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_declared_graph_is_played_once_by_its_name() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["SelectRecordsNode", "EventSourceNode", "EntityRecordNode"]});
        m["reactions"] = json!({"watch_notes": {"graph": "watch_notes.mmd"}});
        std::fs::write(dir.path().join("watch_notes.mmd"), "%% tool: watch_notes\n%% description: a reaction that reads its events\n%% on: components\n%% result: src.events\ngraph LR\n    src[\"EventSourceNode(topics='components', cursor='watch_notes')\"]\n").unwrap();
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let tool = "get_note";
        let r = backend.call("run_graph", json!({"graph": tool, "arguments": {"record": {"key": "absent"}}, "dry_run": false})).unwrap_or_else(|e| panic!("a tool played once by its name: {e}"));
        assert_eq!((r["once"].clone(), r["graph"].clone(), r["dry_run"].clone()), (json!(true), json!(tool), json!(false)), "{r}");
        let runs = backend.reaction_runs();
        let r = backend.call("run_graph", json!({"graph": "watch_notes", "dry_run": false})).unwrap_or_else(|e| panic!("a reaction played once by its name: {e}"));
        assert_eq!(r["once"], json!(true), "{r}");
        assert!(r["result"].is_array(), "the reaction's result: {r}");
        assert_eq!(backend.reaction_runs(), runs, "no reaction ran: its trigger is as it was");
        let e = backend.call("run_graph", json!({"graph": "nothing_such", "dry_run": true})).expect_err("an unknown graph");
        assert!(e.contains("nothing_such") && e.contains("watch_notes"), "the graphs there are: {e}");
        let e = backend.call("run_graph", json!({"graph": "watch_notes", "mermaid": "graph LR", "dry_run": true})).expect_err("both");
        assert!(e.contains("graph") && e.contains("mermaid"), "{e}");
    }

    /// **A relation is declared in its own file** (brick 7d, 1 December 2026): `relations/<name>.json` beside the
    /// manifest declares the relation `<name>` — its ends, its cardinality, its properties and its matching key, which an
    /// ingestion links by — read at load; the description says where each relation comes from. The same name in both
    /// places is refused naming both; a matching key on a field its entity does not declare is refused naming it.
    #[test]
    fn a_relation_is_declared_in_its_own_file() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        std::fs::create_dir_all(dir.path().join("relations")).unwrap();
        let cites = json!({"from": "Note", "to": "Note", "cardinality": "many-to-many", "match": {"from": "key", "to": "key"}, "description": "a note cites another"});
        std::fs::write(dir.path().join("relations/cites.json"), serde_json::to_vec_pretty(&cites).unwrap()).unwrap();
        let p = PreparedBackend::load(&path).unwrap_or_else(|e| panic!("a backend with a relation file loads: {e}"));
        let declared = serde_json::to_value(&p.manifest.relations["cites"]).unwrap();
        assert_eq!((declared["cardinality"].clone(), declared["match"].clone()), (json!("many-to-many"), json!({"from": "key", "to": "key"})), "{declared}");
        assert_eq!(p.describe()["relation_sources"]["cites"], json!("relations/cites.json"));
        let mut wrong = cites.clone();
        wrong["match"] = json!({"from": "nothing_such", "to": "key"});
        std::fs::write(dir.path().join("relations/cites.json"), serde_json::to_vec_pretty(&wrong).unwrap()).unwrap();
        let e = PreparedBackend::load(&path).err().expect("a matching key on an unknown field");
        assert!(e.contains("nothing_such") && e.contains("cites"), "{e}");
        std::fs::remove_file(dir.path().join("relations/cites.json")).unwrap();
        let m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        if let Some((name, def)) = m["relations"].as_object().and_then(|r| r.iter().next()) {
            std::fs::write(dir.path().join(format!("relations/{name}.json")), serde_json::to_vec_pretty(def).unwrap()).unwrap();
            let e = PreparedBackend::load(&path).err().expect("the same relation in both");
            assert!(e.contains(name.as_str()) && e.contains("manifest"), "{e}");
        }
    }

    /// **An entity is declared in its own file** (the catalogue's brick 7a, 1 December 2026): `entities/<name>.json`
    /// beside the manifest declares the entity `<name>`, in the manifest's own form, read when the backend loads, a
    /// proposal's files included. The description says where each entity comes from, the manifest or its file, for an
    /// agent to know which it may evolve. The same name in both is refused naming both; a file that does not read is
    /// refused with its path.
    #[test]
    fn an_entity_is_declared_in_its_own_file() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        std::fs::create_dir_all(dir.path().join("entities")).unwrap();
        std::fs::write(dir.path().join("entities/Fiche.json"), serde_json::to_vec_pretty(&m["entities"]["Note"]).unwrap()).unwrap();
        let p = PreparedBackend::load(&path).unwrap_or_else(|e| panic!("a backend with an entity file loads: {e}"));
        assert!(p.entities.contains_key("Fiche") && p.entities.contains_key("Note"), "{:?}", p.entities.keys().collect::<Vec<_>>());
        let sources = &p.describe()["entity_sources"];
        assert_eq!((sources["Fiche"].clone(), sources["Note"].clone()), (json!("entities/Fiche.json"), json!("manifest")), "{sources}");
        std::fs::write(dir.path().join("entities/Note.json"), serde_json::to_vec_pretty(&m["entities"]["Note"]).unwrap()).unwrap();
        let e = PreparedBackend::load(&path).err().expect("the same name in both");
        assert!(e.contains("Note") && e.contains("entities/Note.json") && e.contains("manifest"), "{e}");
        std::fs::remove_file(dir.path().join("entities/Note.json")).unwrap();
        std::fs::write(dir.path().join("entities/Broken.json"), "{ not json").unwrap();
        let e = PreparedBackend::load(&path).err().expect("a file that does not read");
        assert!(e.contains("entities/Broken.json"), "{e}");
    }

    /// **A free graph is validated without being played** (the catalogue's brick 10a, 30 November 2026). A manifest
    /// that declares `graph_runs` gives the tool `validate_graph`: the agent's `.mmd` is read, bound, given its
    /// arguments and built under the declared node types, then said valid with its result port, or refused by a
    /// stable kind with the detail, and the line of the node at fault when there is one. Nothing is played: an
    /// ingestion graph is said valid and writes nothing.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_free_graph_is_validated_without_being_played() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["SelectRecordsNode", "IngestEntitiesNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let p = PreparedBackend::load(&path).unwrap_or_else(|e| panic!("graph_runs is declared in a manifest: {e}"));
        let backend = p.open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let head = "%% tool: probe\n%% description: a free graph\n%% param: entity string! -- Entity\n%% param: filter json! -- Filter\n%% result: select.results\ngraph LR\n";
        let select = format!("{head} select[\"SelectRecordsNode(entity=$entity, filter=$filter)\"]\n");
        let args = json!({"entity": "Note", "filter": {"must": []}});
        let validate = |mermaid: &str, arguments: Value| backend.call("validate_graph", json!({"mermaid": mermaid, "arguments": arguments})).unwrap_or_else(|e| panic!("validate_graph answers: {e}"));
        let ok = validate(&select, args.clone());
        assert_eq!((ok["valid"].clone(), ok["result"].clone()), (json!(true), json!({"node": "select", "port": "results"})), "{ok}");
        let line_of = |mermaid: &str, what: &str| json!(mermaid.lines().position(|l| l.contains(what)).unwrap() + 1);
        let forbidden = format!("{select} script[\"RhaiNode(script='1')\"]\n");
        let r = validate(&forbidden, args.clone());
        assert_eq!((r["valid"].clone(), r["error"].clone(), r["line"].clone()), (json!(false), json!("forbidden_node_type"), line_of(&forbidden, "RhaiNode")), "{r}");
        assert!(r["detail"].as_str().is_some_and(|d| d.contains("RhaiNode")), "{r}");
        let unknown = format!("{select} b[\"BogusNode()\"]\n");
        assert_eq!(validate(&unknown, args.clone())["error"], json!("unknown_node_type"));
        let bad_port = format!("{select} other[\"SelectRecordsNode(entity=$entity, filter=$filter)\"]\n select -->|nowhere:results| other\n");
        assert_eq!(validate(&bad_port, args.clone())["error"], json!("build"), "a port that does not exist");
        let r = validate(&select, json!({"entity": "Nobody", "filter": {"must": []}}));
        assert!(r["error"] == json!("entity") && r["detail"].as_str().is_some_and(|d| d.contains("Nobody")), "{r}");
        assert_eq!(validate(&select, json!({"entity": "Note"}))["error"], json!("arguments"), "a required argument missing");
        // An ingestion is said valid, and nothing is written.
        let mut row = BTreeMap::new();
        for (k, v) in [("key", "validated-not-played"), ("text", "x"), ("stage", "working")] {
            row.insert(k.to_string(), crate::connection::CypherValue::String(v.into()));
        }
        row.insert("labels".to_string(), crate::connection::CypherValue::List(vec![]));
        let records = serde_json::to_value(vec![row.clone()]).unwrap().to_string();
        let ingest = "%% tool: probe\n%% description: an ingestion\n%% param: records string! -- Records\n%% result: i.done\ngraph LR\n i[\"IngestEntitiesNode(entity='Note', records_json=$records)\"]\n";
        let r = validate(ingest, json!({"records": records}));
        assert_eq!(r["valid"], json!(true), "{r}");
        let cat = backend.catalog.lock().unwrap();
        let uuid = cat.entity_uuid("Note", &row).unwrap();
        assert!(cat.get("Note", &uuid).unwrap().is_none(), "the validation played nothing");
    }

    /// **A free graph is played dry** (the catalogue's brick 10b, 30 November 2026). `run_graph` with `dry_run`
    /// plays every node that only reads or computes, and stands in for each node with an effect outside: the
    /// ingestion says what it would have written — its entity, how many records, the first ones, and the refusals it
    /// would have met — and writes nothing. A model node stands in too under `models: false`. A graph refused by the
    /// validation is said as by `validate_graph`.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_free_graph_is_played_dry() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "RhaiNode", "IngestEntitiesNode", "LlmNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let mmd = "%% tool: probe\n%% description: read, normalize, ingest\n%% param: rows json! -- Rows\n%% result: i.done\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    r[\"RhaiNode(script='input.items')\"]\n    i[\"IngestEntitiesNode(entity='Note')\"]\n    v -->|value:value| r\n    r -->|result:records| i\n";
        let note = |k: &str| json!({"key": k, "text": "x", "labels": [], "stage": "working"});
        let play = |rows: Value, models: bool| backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"rows": {"items": rows}}, "dry_run": true, "models": models})).unwrap_or_else(|e| panic!("run_graph answers: {e}"));
        let r = play(json!([note("dry-a"), note("dry-b")]), true);
        assert_eq!(r["dry_run"], json!(true), "{r}");
        let played: Vec<&str> = r["played"].as_array().map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
        assert_eq!(played, ["r", "v"], "the value and the script are played: {r}");
        let would = &r["would"][0];
        assert_eq!((would["node"].clone(), would["node_type"].clone(), would["effect"].clone()), (json!("i"), json!("IngestEntitiesNode"), json!("write")), "{r}");
        assert_eq!((would["detail"]["entity"].clone(), would["detail"]["records"].clone(), would["detail"]["first"][0]["key"].clone()), (json!("Note"), json!(2), json!("dry-a")), "{r}");
        {
            let cat = backend.catalog.lock().unwrap();
            let mut row = BTreeMap::new();
            for (k, v) in [("key", "dry-a"), ("text", "x"), ("stage", "working")] {
                row.insert(k.to_string(), crate::connection::CypherValue::String(v.into()));
            }
            row.insert("labels".to_string(), crate::connection::CypherValue::List(vec![]));
            let uuid = cat.entity_uuid("Note", &row).unwrap();
            assert!(cat.get("Note", &uuid).unwrap().is_none(), "a dry run writes nothing");
        }
        let r = play(json!([note("twice"), note("twice")]), true);
        assert!(r["would"][0]["detail"]["refusals"].to_string().contains("on_duplicate"), "the refusal it would have met: {r}");
        let refused = backend.call("run_graph", json!({"mermaid": mmd.replace("RhaiNode", "BogusNode"), "arguments": {"rows": {"items": []}}, "dry_run": true})).unwrap();
        assert_eq!((refused["valid"].clone(), refused["error"].clone()), (json!(false), json!("unknown_node_type")), "{refused}");
    }

    /// **A free graph is played for real** (the catalogue's brick 10c, 30 November 2026). `run_graph` with
    /// `dry_run: false` plays the graph the agent wrote, validated first, under the node types the manifest declares
    /// in `graph_runs` and nothing else: the ingestion writes its records, and a batch the ingestion refuses writes
    /// nothing and says why. Its model calls are counted like a dry run's.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_free_graph_is_played_for_real() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "RhaiNode", "IngestEntitiesNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let mmd = "%% tool: probe\n%% description: normalize, ingest\n%% param: rows list! -- Rows\n%% result: i.done\ngraph LR\n    v[\"ValueNode(type='Any', value=$rows)\"]\n    r[\"RhaiNode(script='input')\"]\n    i[\"IngestEntitiesNode(entity='Note')\"]\n    v -->|value:value| r\n    r -->|result:records| i\n";
        let note = |k: &str| json!({"key": k, "text": "x", "labels": [], "stage": "working"});
        let written = |k: &str| {
            let cat = backend.catalog.lock().unwrap();
            let mut row = BTreeMap::new();
            for (f, v) in [("key", k), ("text", "x"), ("stage", "working")] {
                row.insert(f.to_string(), crate::connection::CypherValue::String(v.into()));
            }
            row.insert("labels".to_string(), crate::connection::CypherValue::List(vec![]));
            let uuid = cat.entity_uuid("Note", &row).unwrap();
            cat.get("Note", &uuid).unwrap().is_some()
        };
        let play = |rows: Value| backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"rows": rows}, "dry_run": false}));
        let r = play(json!([note("real-a"), note("real-b")])).unwrap_or_else(|e| panic!("a real run is open: {e}"));
        assert_eq!((r["dry_run"].clone(), r["models"]["calls"].clone()), (json!(false), json!(0)), "{r}");
        assert!(written("real-a") && written("real-b"), "the records are written: {r}");
        let e = play(json!([note("twice"), note("twice")])).expect_err("a refused batch");
        assert!(e.contains("on_duplicate"), "{e}");
        assert!(!written("twice"), "nothing written by a refused batch");
    }

    /// **The bounded views of a document** (the study of the office formats, 1 December 2026; Lucie: « jamais un agent
    /// ne lit un xlsx en recevant tout dans sa sortie »). On a sheet of 2,000 rows under the backend's `files/`:
    /// `describe_document` says its sheets, size, header, column kinds and five rows; `document_range` gives at most the
    /// table's `read_max_items` rows and says how many remain; `document_find` pages the rows that equal, contain or fall
    /// within; a handle of a free graph's bounded result is read by its source; a file changed since its fingerprint is
    /// said changed; a path outside the boundary is refused; every answer stays small.
    #[cfg(all(feature = "rag3db-native", feature = "documents", feature = "code"))]
    #[test]
    fn a_document_is_read_by_bounded_views_never_whole() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ReadDocumentNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        std::fs::create_dir_all(dir.path().join("files")).unwrap();
        crate::documents::fixture::rows(&dir.path().join("files/lignes.xlsx"), 2000);
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let call = |tool: &str, args: Value| {
            let r = backend.call(tool, args).unwrap_or_else(|e| panic!("{tool} answers: {e}"));
            assert!(r.to_string().len() < 16_384, "{tool}: the answer stays small ({} bytes)", r.to_string().len());
            r
        };

        let d = call("describe_document", json!({"path": "lignes.xlsx"}));
        let s = &d["sheets"][0];
        assert_eq!((s["name"].clone(), s["rows"].clone(), s["header"].clone()), (json!("Lignes"), json!(2000), json!(["Réf", "Marque", "Énergie", "Prix"])), "{d}");
        assert_eq!(s["sample"].as_array().map(Vec::len), Some(5), "five rows: {d}");
        assert_eq!(s["columns"][3]["name"], json!("Prix"), "the columns' profile: {d}");
        let sha = d["sha256"].as_str().expect("its fingerprint").to_string();
        assert_eq!(sha.len(), 64, "{d}");

        let r = call("document_range", json!({"path": "lignes.xlsx", "start": 100, "limit": 500}));
        assert_eq!(r["rows"].as_array().map(Vec::len), Some(50), "capped by the table: {}", r["rows"].as_array().map_or(0, Vec::len));
        assert_eq!((r["rows"][0]["row"].clone(), r["rows"][0]["values"]["Réf"].clone()), (json!(101), json!("R0100")), "{}", r["rows"][0]);
        assert_eq!(r["remaining"], json!(1850), "{}", r["remaining"]);
        let r = call("document_range", json!({"path": "lignes.xlsx", "start": 0, "limit": 3, "columns": ["Prix"]}));
        assert_eq!(r["rows"][2]["values"], json!({"Prix": 1020.0}), "the columns asked: {}", r["rows"][2]);

        let f = call("document_find", json!({"path": "lignes.xlsx", "column": "Énergie", "equals": "électrique", "limit": 20}));
        assert_eq!((f["matches"].clone(), f["rows"].as_array().map(Vec::len), f["remaining"].clone()), (json!(500), Some(20), json!(480)), "{f}");
        assert_eq!(f["rows"][0]["values"]["Réf"], json!("R0002"), "{f}");
        let f = call("document_find", json!({"path": "lignes.xlsx", "column": "Énergie", "equals": "électrique", "offset": 480, "limit": 50}));
        assert_eq!((f["rows"].as_array().map(Vec::len), f["remaining"].clone()), (Some(20), json!(0)), "the last page");
        let f = call("document_find", json!({"path": "lignes.xlsx", "contains": "r19"}));
        assert_eq!(f["matches"], json!(100), "R1900–R1999, case-insensitive, in any column: {}", f["matches"]);
        let f = call("document_find", json!({"path": "lignes.xlsx", "column": "Prix", "min": 1000, "max": 1090}));
        assert_eq!(f["matches"], json!(10), "{}", f["matches"]);

        // A handle of a free graph's bounded result is read by its source.
        let mmd = "%% tool: probe\n%% description: reads\n%% result: doc.document\ngraph LR\n    doc[\"ReadDocumentNode(path='lignes.xlsx')\"]\n";
        let played = backend.call("run_graph", json!({"mermaid": mmd, "dry_run": false})).unwrap_or_else(|e| panic!("run_graph: {e}"));
        let b = &played["result"];
        assert_eq!((b["bounded"].clone(), b["kind"].clone()), (json!(true), json!("document")), "{}", played.to_string().chars().take(400).collect::<String>());
        assert_eq!(b["source"]["sha256"], json!(sha), "the bounded document carries its source: {b}");
        let h = call("describe_document", json!({"handle": b["handle"]}));
        assert_eq!(h["sheets"][0]["rows"], json!(2000), "{h}");

        // A file changed since its fingerprint is said changed, never read in its place.
        crate::documents::fixture::rows(&dir.path().join("files/lignes.xlsx"), 10);
        let e = backend.call("document_range", json!({"path": "lignes.xlsx", "sha256": sha})).expect_err("changed");
        assert!(e.contains("changed"), "{e}");
        // Outside the boundary: refused, with the key to declare.
        crate::documents::fixture::rows(&dir.path().join("elsewhere.xlsx"), 10);
        let e = backend.call("describe_document", json!({"path": dir.path().join("elsewhere.xlsx")})).expect_err("outside");
        assert!(e.contains("file_access"), "{e}");
    }

    /// **The default folder files/ is created when a node writes in it, never before** (1 December 2026): a PDF written at
    /// a relative `output` by a backend that declares no boundary lands in its files/, created then.
    #[cfg(all(feature = "rag3db-native", feature = "documents", feature = "code", feature = "pdf"))]
    #[test]
    fn the_default_files_folder_is_created_when_a_node_writes_in_it() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "RenderPdfNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        assert!(!dir.path().join("files").exists(), "nothing before a write");
        let mmd = "%% tool: probe\n%% description: writes a book\n%% result: p.pdf\ngraph LR\n    v[\"ValueNode(type='Map', value={\"title\": \"A book\", \"entries\": [{\"title\": \"One\"}]})\"]\n    p[\"RenderPdfNode(template='builtin:pdf/book.typ', output='livre.pdf')\"]\n    v -->|value:data| p\n";
        let r = backend.call("run_graph", json!({"mermaid": mmd, "dry_run": false})).unwrap_or_else(|e| panic!("the book is written: {e}"));
        let written = std::fs::read(dir.path().join("files/livre.pdf")).unwrap_or_else(|e| panic!("under files/: {e} ({r})"));
        assert!(written.starts_with(b"%PDF"), "a PDF");
    }

    /// **The file boundary of a backend** (the ticket « aucun backend ne déclare sa frontière de fichiers », 1 December
    /// 2026). Without the key `file_access`, a graph reads under the backend's `files/` (a path relative to it too) and
    /// nothing outside; declared roots replace that default; `[]` closes everything; `"*"` opens everything; a secret is
    /// refused even under a root; a refusal names the allowed roots and the key to declare.
    #[cfg(all(feature = "rag3db-native", feature = "documents", feature = "code"))]
    #[test]
    fn a_backend_reads_files_under_its_declared_boundary_and_under_files_by_default() {
        use crate::documents::fixture;
        let open = |access: Option<Value>| {
            let (dir, _) = fixture_avec_descriptions();
            let path = dir.path().join("backend.json");
            let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
            m["graph_runs"] = json!({"nodes": ["ReadDocumentNode"]});
            if let Some(a) = access {
                m["file_access"] = a;
            }
            std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
            let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
            (dir, backend)
        };
        let read = |backend: &Backend, p: &str| {
            let mmd = format!("%% tool: probe\n%% description: reads a document\n%% result: doc.document\ngraph LR\n    doc[\"ReadDocumentNode(path='{p}')\"]\n");
            backend.call("run_graph", json!({"mermaid": mmd, "dry_run": false}))
        };
        let at = |dir: &tempfile::TempDir, p: &str| dir.path().join(p).display().to_string();

        // Nothing is created by reading: a graph played without writing leaves the backend's folder as it was (1 December
        // 2026: the boundary created files/ at every graph played, in the shipped templates' folders too).
        let (dir, backend) = open(None);
        let _ = read(&backend, "nothing.xlsx");
        assert!(!dir.path().join("files").exists(), "reading creates no files/ folder");
        drop(backend);

        // The default: files/; a relative path is read under it.
        let (dir, backend) = open(None);
        std::fs::create_dir_all(dir.path().join("files/.vault")).unwrap();
        fixture::catalogue(&dir.path().join("files/catalogue.xlsx"));
        fixture::catalogue(&dir.path().join("elsewhere.xlsx"));
        fixture::catalogue(&dir.path().join("files/.vault/catalogue.xlsx"));
        for p in [at(&dir, "files/catalogue.xlsx"), "catalogue.xlsx".to_string()] {
            let r = read(&backend, &p).unwrap_or_else(|e| panic!("{p} is read under files/: {e}"));
            assert!(r.to_string().contains("Véhicules"), "{p}: {}", r.to_string().chars().take(300).collect::<String>());
        }
        let e = read(&backend, &at(&dir, "elsewhere.xlsx")).expect_err("outside files/");
        assert!(e.contains("files") && e.contains("file_access"), "the refusal names the root and the key: {e}");
        let e = read(&backend, &at(&dir, "files/.vault/catalogue.xlsx")).expect_err("a secret, even under the root");
        assert!(e.contains("secret"), "{e}");

        // Declared roots replace the default.
        let (dir, backend) = open(Some(json!(["data"])));
        std::fs::create_dir_all(dir.path().join("data")).unwrap();
        std::fs::create_dir_all(dir.path().join("files")).unwrap();
        fixture::catalogue(&dir.path().join("data/catalogue.xlsx"));
        fixture::catalogue(&dir.path().join("files/catalogue.xlsx"));
        read(&backend, &at(&dir, "data/catalogue.xlsx")).unwrap_or_else(|e| panic!("under the declared root: {e}"));
        let e = read(&backend, &at(&dir, "files/catalogue.xlsx")).expect_err("the default is replaced");
        assert!(e.contains("data") && e.contains("file_access"), "{e}");

        // [] closes everything.
        let (dir, backend) = open(Some(json!([])));
        std::fs::create_dir_all(dir.path().join("files")).unwrap();
        fixture::catalogue(&dir.path().join("files/catalogue.xlsx"));
        let e = read(&backend, &at(&dir, "files/catalogue.xlsx")).expect_err("closed");
        assert!(e.contains("file_access"), "{e}");

        // "*" opens everything.
        let (dir, backend) = open(Some(json!("*")));
        fixture::catalogue(&dir.path().join("elsewhere.xlsx"));
        read(&backend, &at(&dir, "elsewhere.xlsx")).unwrap_or_else(|e| panic!("anywhere: {e}"));
    }

    /// **A large result never comes back whole to the agent** (the ticket « un document lu revient entier à
    /// l'agent », 30 November 2026). Beyond the size the table `dataflow/agent_results.json` declares, a value of a
    /// free graph's result is replaced by its bounded form: what it is, a summary, its first elements and a handle,
    /// which `read_result` reads a bounded slice at a time, saying how many remain. A document says its sheets and
    /// rows; a small value comes back as it is.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_large_result_never_comes_back_whole_to_the_agent() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        let mmd = "%% tool: probe\n%% description: gives a value\n%% param: v any! -- The value\n%% result: v.value\ngraph LR\n    v[\"ValueNode(type='Any', value=$v)\"]\n";
        let play = |v: Value| backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"v": v}, "dry_run": false})).unwrap_or_else(|e| panic!("run_graph answers: {e}"));
        let small = play(json!([1, 2, 3]));
        assert_eq!(small["result"], json!([1, 2, 3]), "a small value comes back as it is");
        let rows: Vec<Value> = (0..2000).map(|i| json!({"key": format!("row-{i}"), "text": "x".repeat(40)})).collect();
        let r = play(Value::Array(rows));
        let b = &r["result"];
        assert_eq!((b["bounded"].clone(), b["kind"].clone(), b["count"].clone()), (json!(true), json!("list"), json!(2000)), "{}", r.to_string().chars().take(600).collect::<String>());
        assert_eq!(b["head"].as_array().map(Vec::len), Some(5), "its first elements");
        assert!(r.to_string().len() < 16_384, "the answer stays small: {} bytes", r.to_string().len());
        let handle = b["handle"].as_str().expect("a handle").to_string();
        let slice = backend.call("read_result", json!({"handle": handle, "offset": 10, "limit": 3})).unwrap_or_else(|e| panic!("read_result answers: {e}"));
        assert_eq!(slice["items"].as_array().map(|a| a.iter().map(|x| x["key"].clone()).collect::<Vec<_>>()), Some(vec![json!("row-10"), json!("row-11"), json!("row-12")]), "{slice}");
        assert_eq!(slice["remaining"], json!(1987), "{slice}");
        let sheet = json!({"name": "Véhicules", "rows": (0..300).map(|i| json!([format!("V{i}"), "Diesel", 12500])).collect::<Vec<_>>()});
        let doc = play(json!({"sheets": [sheet.clone(), sheet.clone(), sheet]}));
        assert_eq!(doc["result"]["kind"], json!("document"), "{}", doc.to_string().chars().take(400).collect::<String>());
        assert!(doc["result"]["summary"].as_str().is_some_and(|s| s.contains("3") && s.contains("900")), "sheets and rows said: {}", doc["result"]["summary"]);
        let e = backend.call("read_result", json!({"handle": "result:nothing/such", "offset": 0, "limit": 3})).expect_err("an unknown handle");
        assert!(e.contains("result:nothing/such"), "{e}");
    }

    /// **A dry run counts its model calls and their cost** (the catalogue's lot 10b2, 30 November 2026). The nodes
    /// that call a model are played in a dry run — the classing of a schema needs them — under the task's budget, and
    /// the answer counts them apart: the calls, their tokens, their cost at the shipped prices, or the model said
    /// unpriced. Under `models: false` they stand in, and nothing is called.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_dry_run_counts_its_model_calls() {
        let (dir, _) = fixture_avec_descriptions();
        let path = dir.path().join("backend.json");
        let mut m: Value = serde_json::from_slice(&std::fs::read(&path).unwrap()).unwrap();
        m["graph_runs"] = json!({"nodes": ["ValueNode", "LlmNode"]});
        std::fs::write(&path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
        let mut backend = PreparedBackend::load(&path).unwrap().open(Box::new(crate::Rag3dbConnection::in_memory().unwrap()), None).unwrap();
        backend.llm = Some(Arc::new(crate::llm::MockLlm::new("Diesel est un carburant")));
        let mmd = "%% tool: probe\n%% description: a model asked\n%% param: q json! -- The prompt\n%% result: m.text\ngraph LR\n    v[\"ValueNode(type='Any', value=$q)\"]\n    m[\"LlmNode(max_tokens=16)\"]\n    v -->|value:value| m\n";
        let play = |models: bool| backend.call("run_graph", json!({"mermaid": mmd, "arguments": {"q": {"prompt": "Quel carburant ?"}}, "dry_run": true, "models": models})).unwrap_or_else(|e| panic!("run_graph answers: {e}"));
        let r = play(true);
        assert_eq!(r["models"]["calls"], json!(1), "one model call, counted: {r}");
        assert!(r["models"]["tokens"]["output"].as_u64().is_some_and(|n| n > 0), "its tokens: {r}");
        assert!(r["models"]["cost"].is_null() && r["models"]["price"].as_str().is_some_and(|p| p.contains("mock-llm")), "an unpriced model is said, never counted at zero: {r}");
        let r = play(false);
        assert_eq!((r["would"][0]["node"].clone(), r["would"][0]["effect"].clone(), r["models"]["calls"].clone()), (json!("m"), json!("model"), json!(0)), "{r}");
    }

    /// **The node types still at the undeclared default of a dry run** (brick 10b, 30 November 2026): pinned. A new
    /// node type declares what it does when played dry — it plays, calls a model, or has an effect — or this witness
    /// names it: nobody forgets that a new effect must be marked. Declaring one of the list takes it out.
    #[test]
    fn the_node_types_without_a_dry_run_nature_are_pinned() {
        let p = PreparedBackend::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json")).unwrap();
        let mut undeclared: Vec<&str> = p
            .nodes
            .types()
            .into_iter()
            .filter(|t| p.nodes.dry_run(t, &json!({})) == Some(crate::dataflow::node_registry::DryRun::Undeclared))
            .collect();
        undeclared.sort_unstable();
        // The state of 30 November 2026: each stands in as « undeclared » in a dry run until its factory says more.
        const PINNED: &[&str] = &[
            "AddRefNode", "AdoptTemplateNode", "All", "Any", "CallTool", "ChunkRecordNode", "ClosingStepDone", "CodeIngestNode",
            "CohesionNode", "CreateRefTypeNode", "CypherNode", "Decide", "DefineRefNode", "DeleteRecordNode", "DeriveNode", "EcrireFichierNode",
            "EditFileNode", "EmbedNode", "EventSourceNode", "FirstMatch", "FlushNode", "ForEachNode", "GraphNode", "IndexNode",
            "InsertRecordNode", "InvokeToolNode", "KeepQuoted", "LinkRecordNode", "LireFichierNode", "ListenNode", "MarquerDecoupeNode", "Not",
            "OcrNode", "OpenCard", "ParseCodeNode", "PlaceTemplateNode", "ReactTransitionNode", "ReadTableNode", "RechunkDeleteNode", "ReindexFileNode",
            "RelationBatchNode", "RequestExpects", "Route", "SendMessageNode", "SnapshotFinishNode", "SnapshotSessionNode", "SnapshotUndoNode", "SparseCommitNode",
            "SpawnNode", "SplitSections", "Spot", "StepFull", "TextAfterLastTool", "TokenEvents", "TraceSinkNode", "TurnAskedBy",
            "TurnHasTeammateLine", "UpdateRecordNode", "UsedTools", "UsedToolsAmong", "ValidateNode", "ValidationMergeNode", "ValidationRuleNode", "WaitOutputNode",
            "WorktreeNode", "WroteInStep",
        ];
        assert_eq!(undeclared, PINNED, "a node type without a dry-run nature: declare `dry_run` on its factory");
    }

    #[test]
    fn local_refs_remain_valid_inside_derived_tool_input() {
        let prepared = PreparedBackend::load(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/backends/notebook/backend.json"),
        )
        .unwrap();
        let entity = &prepared.manifest.entities["Note"];
        let schema = json!({"type":"object","properties":{"key":{"$ref":"#/$defs/Id"}},"required":["key"],"$defs":{"Id":{"type":"string","minLength":1}}});
        let derived = payload_schema(&schema, entity, &PayloadView::Identity).unwrap();
        let outer = json!({"type":"object","properties":{"record":derived}});
        let validator = jsonschema::validator_for(&outer).unwrap();
        assert!(validator.is_valid(&json!({"record":{"key":"one"}})));
        assert!(!validator.is_valid(&json!({"record":{"key":""}})));
    }

    /// The witness of the lot `exact-name-by-name`, in a file of its own (rule of 21 November 2026).
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    mod exact_name_by_name;

    /// The witnesses of the lot `search-text-constraints` (22 November 2026), in a file of their own.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    mod search_text_constraints;
    /// The witness of the lot `name-within-a-typo` (22 November 2026), in a file of its own.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    mod a_name_with_a_typo;
    /// The witness of the lot `call-hop` (23 November 2026), in a file of its own.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    mod a_caller_one_call_away;
    /// The witnesses of `search_in_files` (2 December 2026), in a file of their own.
    #[cfg(all(feature = "code", feature = "rag3db-native"))]
    mod search_in_files;
    /// The witnesses of the read_file refusal of a verified XLSX (5 December 2026), in a file of their own.
    #[cfg(all(feature = "code", feature = "rag3db-native", feature = "documents"))]
    mod read_file_refusal;

    /// The witness of the lot `token-count-only-for-chunking` without the feature, in a file of its own.
    #[cfg(all(feature = "code", feature = "rag3db-native", not(feature = "token-count")))]
    mod token_count_only_for_chunking;
}

#[cfg(test)]
#[path = "backend_reload_tests.rs"]
mod reload_tests;
/// Witness: a data demo end to end — a dirty shop export cleaned, ingested and asked a customer's question (2 Dec 2026).
#[cfg(test)]
#[path = "backend_demo_shop_tests.rs"]
mod demo_shop_tests;
/// Witness: a second data demo end to end — a dirty car dealer's export linked to the ADEME models (2 Dec 2026).
#[cfg(test)]
#[path = "backend_demo_dealer_tests.rs"]
mod demo_dealer_tests;
/// Witness: a third data demo end to end — a fridge's list matched against recipes, ranked by what they miss (2 Dec 2026).
#[cfg(test)]
#[path = "backend_demo_recipes_tests.rs"]
mod demo_recipes_tests;
/// Witnesses: list_declarations says its paths are the backend's declarations, not the project's files (22 Nov 2026).
#[cfg(test)]
#[path = "declarations_not_project_tests.rs"]
mod declarations_not_project_tests;
/// Witnesses: a tool attached to an instance of a template, its values the template's defaults (28 November 2026).
#[cfg(test)]
#[path = "backend_instance_tests.rs"]
mod instance_tests;
/// Witness: an instance's template carries its version « vN · date · imprint » (29 November 2026).
#[cfg(test)]
#[path = "backend_instance_version_tests.rs"]
mod instance_version_tests;

#[path = "backend_schema.rs"]
mod backend_schema;

#[cfg(all(test, feature = "rag3db-native"))]
#[path = "backend_schedules_accounts_tests.rs"]
mod backend_schedules_accounts_tests;

#[cfg(all(test, feature = "rag3db-native"))]
#[path = "backend_schedules_tests.rs"]
mod backend_schedules_tests;

#[cfg(all(test, feature = "rag3db-native"))]
#[path = "backend_opening_tests.rs"]
mod opening_tests;

#[cfg(test)]
#[path = "backend_reactions_tests.rs"]
mod reactions_tests;

#[cfg(all(test, feature = "code", feature = "rag3db-native"))]
#[path = "backend_noted_counts_tests.rs"]
mod noted_counts_tests;

/// **Où chercher l'extension vectorielle, dans l'ordre.** D'abord **à côté de
/// la lib** (`RAG3DB_LIBRARY_DIR`) : sous le magasin de libs, le dossier d'un
/// identifiant porte la lib et l'extension du même bâti (page
/// 07-le-magasin-de-libs, §2.1). Un dossier de bâti sans extension
/// (`build/lecteurs-csv/src`) retombe sur l'arbre (`RAG3DB_ROOT`), comme avant.
pub(crate) fn vector_extension_candidates(
    name: &str,
    loaded_dir: Option<&Path>,
    root: Option<std::ffi::OsString>,
    lib_dir: Option<std::ffi::OsString>,
    exe_dir: Option<PathBuf>,
) -> Vec<PathBuf> {
    let fichier = format!("lib{name}.rag3db_extension");
    let mut cherches: Vec<PathBuf> = Vec::new();
    // **À côté de la lib réellement chargée, d'abord** (lot 3e du magasin) :
    // un binaire lié par RUNPATH au dossier d'un identifiant y trouve
    // l'extension du même bâti, sans aucune variable.
    if let Some(dossier) = loaded_dir {
        cherches.push(dossier.join(&fichier));
    }
    if let Some(lib) = lib_dir {
        cherches.push(PathBuf::from(lib).join(&fichier));
    }
    if let Some(racine) = root {
        cherches.push(PathBuf::from(racine).join("extension").join(name).join("build").join(&fichier));
    }
    if let Some(dossier) = exe_dir {
        cherches.push(dossier.join(&fichier));
    }
    cherches.push(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../extension").join(name).join("build").join(&fichier));
    let mut vus = std::collections::HashSet::new();
    cherches.retain(|p| vus.insert(p.clone()));
    cherches
}

/// **L'extension vector de ce processus** : la règle de
/// [`resolve_vector_extension`] (à côté de la lib réellement chargée d'abord,
/// puis `RAG3DB_LIBRARY_DIR`, `RAG3DB_ROOT`…) appliquée à l'état du processus.
/// C'est aussi l'aide des tests et des sondes (lot 3f du magasin) : un rebâti
/// en place de l'arbre ne change plus l'extension d'une passe qui tourne sur
/// la lib du magasin, quelle que soit la variable posée.
pub fn vector_extension_of_this_process() -> Result<PathBuf, String> {
    resolve_vector_extension(
        Path::new(DEFAULT_VECTOR_EXTENSION),
        Path::new("."),
        crate::build_check::loaded_lib().as_deref(),
        std::env::var_os("RAG3DB_ROOT"),
        std::env::var_os("RAG3DB_LIBRARY_DIR"),
        std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf)),
    )
}

/// **L'extension vectorielle à charger**, de ce qu'on lui donne : la valeur
/// du manifeste et son dossier, la lib du moteur chargée dans le processus,
/// et les variables. Un chemin déclaré est un forçage, relatif au manifeste.
/// Un nom est cherché, dans cet ordre : à côté de la lib chargée,
/// `RAG3DB_LIBRARY_DIR`, `RAG3DB_ROOT/extension/<nom>/build/`, le dossier de
/// l'exécutable (le paquet npm), l'arbre dont ce crate vient.
///
/// **L'identifiant doit être celui de la lib chargée** (lot 3e) : une
/// extension d'un autre bâti est passée quand elle est cherchée, refusée
/// quand elle est forcée, et le refus nomme les deux identifiants. Le moteur
/// la refuserait aussi au `LOAD`, mais après coup et sans dire d'où elle
/// venait. Une extension sans identifiant lisible est laissée au moteur.
pub(crate) fn resolve_vector_extension(
    declared: &Path,
    manifest_dir: &Path,
    loaded_lib: Option<&Path>,
    root: Option<std::ffi::OsString>,
    lib_dir: Option<std::ffi::OsString>,
    exe_dir: Option<PathBuf>,
) -> Result<PathBuf, String> {
    let loaded_id = loaded_lib.and_then(|l| crate::build_check::read_section(l, crate::build_check::LIB_SECTION).ok().flatten());
    // L'identifiant d'une extension qui n'est pas celui de la lib chargée.
    let autre = |ext: &Path| -> Option<String> {
        let id = loaded_id.as_deref()?;
        crate::build_check::extension_build_id(ext).ok().flatten().filter(|e| e != id)
    };
    let texte = declared.to_string_lossy();
    let est_un_chemin = texte.contains('/') || texte.contains('\\') || texte.ends_with(".rag3db_extension");
    if est_un_chemin {
        let chemin = manifest_dir.join(declared);
        if !chemin.is_file() {
            return Err(format!(
                "extension vectorielle introuvable : {} (`vector_extension` du manifeste, un chemin relatif à lui) — \
                 donnez un chemin qui existe, ou le nom « {DEFAULT_VECTOR_EXTENSION} » pour celle du bâti",
                chemin.display()
            ));
        }
        if let Some(sien) = autre(&chemin) {
            return Err(format!(
                "extension vectorielle refusée : {} (`vector_extension` du manifeste) est du bâti {sien}, \
                 la lib chargée ({}) du bâti {} — donnez le nom « {DEFAULT_VECTOR_EXTENSION} » pour celle de la lib, \
                 ou un chemin vers l'extension de ce bâti",
                chemin.display(),
                loaded_lib.map(|l| l.display().to_string()).unwrap_or_default(),
                loaded_id.as_deref().unwrap_or_default()
            ));
        }
        return Ok(chemin);
    }
    let cherches = vector_extension_candidates(&texte, loaded_lib.and_then(Path::parent), root, lib_dir, exe_dir);
    let mut ecartees = Vec::new();
    for p in cherches.iter().filter(|p| p.is_file()) {
        match autre(p) {
            None => return Ok(p.clone()),
            Some(sien) => ecartees.push(format!("{} (bâti {sien})", p.display())),
        }
    }
    let liste: Vec<String> = cherches.iter().map(|p| p.display().to_string()).collect();
    if !ecartees.is_empty() {
        return Err(format!(
            "extension vectorielle « {texte} » : aucune n'est du bâti de la lib chargée ({}) ; écartées : {}",
            loaded_id.as_deref().unwrap_or_default(),
            ecartees.join(" ; ")
        ));
    }
    Err(format!(
        "extension vectorielle « {texte} » introuvable ; cherchée dans : {} — posez RAG3DB_ROOT sur l'arbre où le moteur est bâti, \
         ou `vector_extension` sur le chemin du fichier",
        liste.join(" ; ")
    ))
}

/// La base jetable d'une vérification à blanc ([`Backend::verify_files`]) :
/// une base rag3db, donc seulement sous `rag3db-native`. Sans elle, la
/// vérification le dit au lieu de ne pas se compiler (le binaire du service
/// d'embarquement se bâtit sans le moteur).
fn base_de_verification(base: &Path) -> Result<Box<dyn DbConnection>, String> {
    #[cfg(feature = "rag3db-native")]
    {
        Ok(Box::new(crate::Rag3dbConnection::new(base).map_err(|e| e.to_string())?))
    }
    #[cfg(not(feature = "rag3db-native"))]
    {
        Err(format!("vérifier les fichiers demande la feature rag3db-native ({})", base.display()))
    }
}


impl Backend {
    /// A snapshot of this backend's configured sparse model, without keeping the backend locked during ranking.
    #[cfg(all(feature = "daemon", feature = "rag3db-native"))]
    pub(crate) fn tool_output_searcher(&self) -> Option<Arc<dyn crate::tool_outputs::OutputSearch>> {
        #[cfg(feature = "code")]
        {
            let services = self.build_services(&self.prepared());
            Some(Arc::new(crate::tool_outputs::HybridOutputSearch {
                sparse: services.get::<Arc<dyn crate::embedder::SparseEmbedder>>("sparse_embedder").cloned(),
            }))
        }
        #[cfg(not(feature = "code"))]
        { None }
    }
}
