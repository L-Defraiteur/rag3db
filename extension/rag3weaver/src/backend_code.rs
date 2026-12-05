//! **La surface de code du backend déclaratif** (3 octobre 2026, doc du
//! même jour : « la surface d'outils de l'agent de code ») — la clé
//! `workspace` du manifeste : quelle source de fichiers, sous quelle
//! racine, en lecture seule ou non, avec quelle porte de commandes. C'est
//! la coupe des deux produits : un agent cloud lit un instantané d'un
//! dépôt cloné, un agent de poste travaille l'arbre réel — **un moteur,
//! deux politiques**, et la différence tient dans ce que le manifeste
//! déclare, pas dans le code.
//!
//! Module à part : le banc indexe `src/` comme corpus vivant, on
//! n'alourdit pas `backend.rs` (leçon du 18 septembre).

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

/// Une identité git déclarée : le nom et l'adresse d'un auteur de commit.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GitIdentity {
    pub name: String,
    pub email: String,
}

/// **L'identité des commits de rag3weaver** : celle que le manifeste déclare
/// (`workspace.git_identity`), sinon `rag3weaver <rag3weaver@localhost>`. Elle se
/// passe à git par `-c user.name=… -c user.email=…` ([`GitIdentity::git_args`]),
/// jamais par la config globale ni par celle du dépôt.
pub fn git_identity_or_default(declared: Option<&GitIdentity>) -> GitIdentity {
    declared.cloned().unwrap_or_else(|| GitIdentity { name: "rag3weaver".into(), email: "rag3weaver@localhost".into() })
}

impl GitIdentity {
    /// Les arguments qui posent cette identité pour une seule commande git.
    pub fn git_args(&self) -> [String; 4] {
        ["-c".into(), format!("user.name={}", self.name), "-c".into(), format!("user.email={}", self.email)]
    }
}

/// **Le refus d'écrire d'une source en lecture seule.** `task_writes` : les écritures se font
/// dans les tâches ; `dans_une_tache` : ce backend EST une tâche (sa surcharge), et le refus ne
/// lui conseille donc pas d'en ouvrir une.
pub fn refus_d_ecriture(path: &str, cursor: &str, task_writes: bool, dans_une_tache: bool) -> String {
    if dans_une_tache {
        format!(
            "{path} : cette tâche n'a pas le droit d'écrire, parce que son backend parent ne le permet pas \
             (workspace.read_only sans task_writes) ; lis, cherche, et dis à l'utilisateur ce qu'il faudrait \
             changer ou de poser task_writes"
        )
    } else if task_writes {
        format!(
            "{path} : l'arbre principal est en lecture seule ; l'agent écrit dans une tâche \
             (POST /ide/taches : sa branche agent/<nom>, relue puis fusionnée)"
        )
    } else {
        format!("{cursor} is read-only")
    }
}

/// La clé `workspace` d'un `backend.json`.
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct WorkspaceConfig {
    /// `snapshot` : les fichiers sont chargés en mémoire à l'ouverture —
    /// la politique cloud (rien ne touche le disque ensuite) ;
    /// `working_tree` : le disque, sous la racine — la politique de poste.
    pub source: WorkspaceSource,
    /// La racine, relative au dossier du manifeste ou absolue. Elle doit
    /// exister au chargement.
    pub root: PathBuf,
    /// Refuse toute écriture, quelle que soit la source.
    #[serde(default)]
    pub read_only: bool,
    /// **Les écritures dans les tâches seulement** (avec `read_only`) : le
    /// backend principal refuse toute écriture, et une tâche de l'agent
    /// (page 09 de everything declarative) écrit dans son worktree, sur sa
    /// branche, relue puis fusionnée. Un outil d'écriture est alors permis
    /// au chargement. C'est la forme d'un arbre de code inscrit par
    /// `code-tree add` : le dépôt de l'utilisateur n'est jamais écrit par
    /// l'agent hors d'une fusion.
    #[serde(default)]
    pub task_writes: bool,
    /// **Faire de la racine un dépôt, sur demande** (page 03 d'everything
    /// declarative, § 1 « Sans git ») : une racine qu'aucun git ne suit devient
    /// un dépôt (`git init` et un premier commit) à l'ouverture de la première
    /// tâche, qui est alors une branche. Sans l'option, jamais d'office : la
    /// tâche travaille dans une copie de la racine.
    #[serde(default)]
    pub git_init: bool,
    /// **L'identité des commits que rag3weaver pose** (le premier commit de
    /// `git_init`, les déclarations d'un worktree attaché) : absente,
    /// `rag3weaver <rag3weaver@localhost>` ([`git_identity_or_default`]). Jamais la
    /// config git de la machine : la CI n'en a pas, et celle d'un poste peut porter
    /// une adresse qui ne doit pas entrer dans ces dépôts.
    #[serde(default)]
    pub git_identity: Option<GitIdentity>,
    /// **Ce qu'une tâche sans git ne copie pas** : des noms de dossiers, pris à
    /// toute profondeur. Absent : `target`, `node_modules`, `.venv` (un build ou
    /// des dépendances, que la tâche n'a pas à relire ni à fusionner).
    #[serde(default)]
    pub exclude: Option<Vec<String>>,
    /// **The shortest container that is a search candidate** (2.12, c7's rule of 19 November 2026): a folded
    /// `namespace` or `module` whose folded content and docstring together hold fewer characters is in neither the
    /// full text nor the chunks. A property of the base: it joins the version of the analysis. Absent: 80.
    #[serde(default)]
    pub container_min_chars: Option<usize>,
    /// **The shortest leaf scope that is a vector candidate** (20 November 2026): a scope that folds no child, whatever
    /// its type, whose content and docstring hold fewer characters has no chunk (so no vector) and keeps its
    /// full-text document. A property of the base, like `container_min_chars`. Absent: 80.
    #[serde(default)]
    pub variable_min_chars: Option<usize>,
    /// La porte des commandes (`run`/`run_bg`) : absente ou `off`, le
    /// service n'est pas monté et `run` refuse tout — c'est le défaut.
    #[serde(default)]
    pub commands: CommandGate,
    /// **La porte ouverte hors des tâches** (Lucie, 8 novembre 2026 : l'atelier « qu'il
    /// ait commande shell ») : le chat lance des commandes par la porte même hors d'une
    /// tâche. Pour l'atelier, dont l'espace est le poste et non une branche de code ;
    /// un dépôt de code garde ses commandes dans ses tâches (défaut : faux).
    #[serde(default)]
    pub commands_outside_tasks: bool,
    /// **Les écritures hors des tâches** (Lucie, 8 novembre 2026 au soir : l'atelier lit
    /// et écrit, « il doit rester capable de tout faire ») : le chat garde ses outils
    /// d'écriture même hors d'une tâche. Pour l'atelier, dont l'espace est le poste ; un
    /// dépôt de code écrit dans ses tâches (défaut : faux).
    #[serde(default)]
    pub writes_outside_tasks: bool,
    /// Le dossier d'où l'atelier a été posé (noté par `rag3weaver-backend atelier`, à la
    /// pose neuve ; sa racine en découle).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub launched_from: Option<PathBuf>,
    /// **Des signaux montés sur les entités du schéma nommé** — la clé
    /// EXPLICITE : un signal de plus sur une entité se déclare, il ne
    /// découle pas de `models.sparse` tout seul. Générique : n'importe
    /// quelle entité du schéma, n'importe quel signal (`bm25`, `vector`,
    /// `sparse`). Exemple : `"index_signals": {"Scope": ["bm25", "vector",
    /// "sparse"]}` — avec `models.sparse` déclaré, l'indexation du code
    /// écrit AUSSI le signal creux, et la fusion le pèse
    /// (`default_weights` mesurés du 4 octobre). Validé au chargement dans
    /// les deux sens : `sparse` ici sans `models.sparse` refuse, et
    /// `models.sparse` sans aucun signal creux nulle part refuse — une
    /// déclaration que rien ne lit est la famille de défauts qu'on chasse.
    #[serde(default)]
    pub index_signals: std::collections::BTreeMap<String, Vec<String>>,
    /// **Le bac à sable des commandes** : ce que `run` a le droit de VOIR,
    /// tenu par le noyau (Landlock) — le domaine en lecture-écriture, le
    /// système en lecture seule, rien du dossier de l'utilisateur, pas de
    /// réseau TCP sans la clé. `commands: "auto"` REFUSE de s'armer sans
    /// bac à sable : c'est la condition qui rend ce mode honnête.
    #[serde(default)]
    pub sandbox: SandboxConfig,
    /// **Les scripts du dépôt déclarés** (page 07-novembre-2026-everything-declarative/01,
    /// § 1, lot 2) : chacun par son nom et sa commande exacte (argv), accordé d'avance par
    /// la porte — un agent les lance sans demander, rien d'autre ne change. Jamais en dur
    /// dans le code : c'est ce que Lucie veut pouvoir redéclarer.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scripts: Vec<DeclaredScript>,
    /// Le schéma **nommé** que ce workspace indexe — `"code"` enregistre le
    /// schéma de code du moteur (`register_code_schema`) à l'ouverture ;
    /// absent, rien ne s'enregistre. Un nom plutôt qu'une copie JSON : la
    /// vérité d'un schéma vit dans le moteur (un schéma de payload ne sait
    /// pas dire `Text`, une copie dériverait) — et un nom plutôt qu'un
    /// booléen : un workspace est une source de fichiers, pas du code par
    /// nature ; un dossier de documents nommera le sien.
    #[serde(default)]
    pub index: Option<String>,
    /// Les fichiers générés, écartés de l'indexation et de son estimation
    /// avec leur raison (`crate::generated`). Absente : les défauts —
    /// dossier `generated`, marqueur en tête de fichier ; `{"skip": false}`
    /// lève la règle, `dirs` et `markers` la règlent pour un dossier qui
    /// n'est pas du code.
    #[serde(default)]
    pub generated: crate::generated::GeneratedPolicy,
    /// **Ce que l'index de code n'indexe pas** ([`crate::exclusion`]) : un fichier de code
    /// minifié, un fichier de code trop gros, un bundle ou une sortie de bâti par son chemin.
    /// Absent : les défauts valent (Lucie, 20 novembre 2026) ; une base qui veut ses bundles le dit.
    #[serde(default)]
    pub index_exclude: crate::exclusion::ExclusionPolicy,
    /// **Les noms importés d'un dépôt qui ne sont pas ceux de leur distribution**, par langue
    /// (`imports: { python: { replace: false, distributions: { "mon-paquet": ["mon_module"] } } }`) :
    /// ils complètent la table livrée de la langue, ou la remplacent si `replace`. Une langue sans
    /// règles d'import est refusée au chargement. Exige `index: "code"`.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub imports: std::collections::BTreeMap<String, crate::manifestes::Renommages>,
    /// **Les fonctions de verrou applicatives de ce dépôt** (le gestionnaire
    /// de verrous d'une transaction : `["acquireLock", "lockRowForWrite"]`) :
    /// un scope qui en appelle une la verrouille — la relation LOCKS vers le
    /// symbole de la fonction, posée à l'ingestion, comme les gardes sur un
    /// mutex que l'analyse relève seule. Par le nom nu. Exige
    /// `index: "code"`.
    #[serde(default)]
    pub locks_via: Vec<String>,
    /// **Les tests par requêtes de ce dépôt** (`crate::queries_via`) : les
    /// fichiers de test par leur chemin, les noms qu'une classe enregistre,
    /// et la table des mots-clés de requête vers les symboles qu'ils
    /// atteignent. Absente : rien n'est relié, et `impact` le dit. Exige
    /// `index: "code"`.
    #[serde(default)]
    pub queries_via: Option<QueriesVia>,
    /// **Ce backend est une tâche** (posé par sa surcharge, jamais déclaré) : le refus d'écrire le
    /// dit sans conseiller d'ouvrir une tâche.
    #[serde(skip)]
    pub dans_une_tache: bool,
}

impl WorkspaceConfig {
    /// **La porte de l'index de ce workspace** : la politique des générés, avec les seuils
    /// d'`index_exclude` posés dedans. Ce qu'admettent l'index, la montre et l'estimation.
    pub fn index_gate(&self) -> crate::generated::GeneratedPolicy {
        let mut porte = self.generated.clone();
        porte.index_exclude = self.index_exclude.clone();
        porte.imports = self.imports.clone();
        porte
    }
}

/// **Ce qu'un dépôt déclare pour relier ses tests par requêtes au code**
/// (`workspace.queries_via`). Des expressions régulières et une table : rien
/// n'y est propre à un langage.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QueriesVia {
    /// Les fichiers de test, par une expression sur leur chemin relatif
    /// (`^test/test_files/.*\.test$`) : leurs scopes `texte_brut` sans marque
    /// deviennent des suites de tests (`test_role=suite`,
    /// `test_certainty=declared`), lues en entier.
    #[serde(default)]
    pub test_files: Option<String>,
    /// Dans un test marqué par sa grammaire, le texte des requêtes : le
    /// groupe 1 de chaque correspondance (par défaut, les chaînes entre
    /// guillemets doubles).
    #[serde(default = "default_query_text")]
    pub query_text: String,
    /// Le nom qu'une classe enregistre, groupe 1, lu dans son contenu
    /// (`static constexpr const char\* name = "([A-Za-z_]+)"`). Comparé sans
    /// casse aux appels des requêtes.
    #[serde(default)]
    pub registered_name: Option<String>,
    /// Les genres de scope où lire `registered_name`.
    #[serde(default = "default_registered_kinds")]
    pub registered_kinds: Vec<String>,
    /// Un appel dans une requête, groupe 1 : le nom appelé
    /// (`storage_info(` → `STORAGE_INFO`).
    #[serde(default = "default_call_pattern")]
    pub call_pattern: String,
    /// **La table des mots-clés**, écrite à la main : un mot de requête
    /// (`COPY`) vers les symboles qu'il atteint (`NodeBatchInsert`). La seule
    /// chose qui ne se lit pas dans le code : le moteur aiguille ses clauses
    /// par `switch`, pas par un nom.
    #[serde(default)]
    pub keywords: std::collections::BTreeMap<String, Vec<String>>,
    /// Quand la table a été relevée, et sur quoi : elle vieillit avec le
    /// moteur, et la page des manques compte ce qu'elle ne couvre pas.
    #[serde(default)]
    pub keywords_dated: Option<String>,
}

fn default_query_text() -> String {
    r#""((?:[^"\\]|\\.)*)""#.to_string()
}

fn default_registered_kinds() -> Vec<String> {
    vec!["class".to_string(), "struct".to_string()]
}

fn default_call_pattern() -> String {
    r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(".to_string()
}

impl Default for QueriesVia {
    fn default() -> Self {
        Self {
            test_files: None,
            query_text: default_query_text(),
            registered_name: None,
            registered_kinds: default_registered_kinds(),
            call_pattern: default_call_pattern(),
            keywords: Default::default(),
            keywords_dated: None,
        }
    }
}

/// Les schémas de workspace que le moteur sait enregistrer.
pub const KNOWN_INDEX_SCHEMAS: &[&str] = &["code"];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceSource {
    Snapshot,
    WorkingTree,
}

/// Un script du dépôt déclaré au manifeste (`workspace.scripts`).
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DeclaredScript {
    pub name: String,
    /// La commande exacte, en argv (`["bash", "scripts/check_features.sh"]`).
    pub command: Vec<String>,
}

/// Le mode de la porte des commandes, par backend (`commande::Mode`, plus
/// `off` qui ne monte rien).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CommandGate {
    #[default]
    Off,
    /// La liste de lecture seule, rien d'autre — pour un agent sans humain.
    Standard,
    /// La liste librement ; le reste demande à l'humain.
    Approval,
    /// La liste librement ; le reste, la sentinelle tranche.
    Auto,
}

/// Le bac à sable déclaré au manifeste. Voir [`crate::commande::BacASable`].
#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct SandboxConfig {
    /// `landlock` (défaut) : le noyau tient, ou le chargement refuse en le
    /// disant ; `off` : pas de bac à sable — un poste de confiance peut le
    /// vouloir, et `commands: "auto"` le refuse. (`bubblewrap` : pas encore
    /// branché — refusé en le disant plutôt que promis.)
    #[serde(default)]
    pub mode: SandboxMode,
    /// Ouvre le réseau TCP aux commandes. Faux par défaut.
    #[serde(default)]
    pub network: bool,
    /// Lectures en plus du système (ex. `~/.cargo/registry`). `~` s'étend.
    #[serde(default)]
    pub extra_read: Vec<String>,
    /// Écritures en plus du domaine (ex. `~/.cargo/registry/cache`).
    #[serde(default)]
    pub extra_write: Vec<String>,
    /// **L'environnement des commandes** (8 novembre 2026), posé par-dessus
    /// celui de l'hôte. Deux jetons, valables aussi dans `extra_read` et
    /// `extra_write` : `{task_dir}`, le dossier de la tâche (hors tâche, un
    /// dossier du backend sous le cache), écrit d'office ; `{repo_target}`, le
    /// target partagé des tâches du dépôt (`taches-<dépôt>` sous
    /// `RAG3WEAVER_TARGETS_DIR`, défaut `~/.cache/rag3weaver-build`), écrit
    /// d'office, tenu sous un verrou pendant chaque commande et plafonné par
    /// `RAG3WEAVER_TARGET_MAX_GO`. Une valeur qui porte un jeton est un dossier,
    /// créé au montage. Ex. `{"CARGO_TARGET_DIR": "{repo_target}", "TMPDIR":
    /// "{task_dir}/tmp", "CARGO_NET_OFFLINE": "true"}`.
    #[serde(default)]
    pub env: std::collections::BTreeMap<String, String>,
}

/// Les valeurs des jetons de `sandbox` pour un backend.
#[derive(Debug, Clone, PartialEq)]
pub struct JetonsDuBac {
    pub task_dir: std::path::PathBuf,
    pub repo_target: std::path::PathBuf,
}

/// Étend `~/`, `{task_dir}` et `{repo_target}` ; dit lesquels des deux jetons
/// la valeur portait.
fn etendre_jetons(v: &str, j: &JetonsDuBac) -> (String, bool, bool) {
    let tache = v.contains("{task_dir}");
    let depot = v.contains("{repo_target}");
    let e = v.replace("{task_dir}", &j.task_dir.to_string_lossy()).replace("{repo_target}", &j.repo_target.to_string_lossy());
    (etendre_tilde(&e).to_string_lossy().into_owned(), tache, depot)
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SandboxMode {
    #[default]
    Landlock,
    Off,
}

/// Le `~` des chemins déclarés, étendu — un manifeste parle à un humain.
pub fn etendre_tilde(p: &str) -> std::path::PathBuf {
    if let Some(reste) = p.strip_prefix("~/") {
        if let Ok(home) = std::env::var("HOME") {
            return std::path::Path::new(&home).join(reste);
        }
    }
    std::path::PathBuf::from(p)
}

/// **La politique d'un outil** : ce qu'il a le droit de faire — c'est elle
/// qui fait deux produits d'un même moteur. Tout `false` par défaut : un
/// manifeste d'avant ne change pas, et un outil de code se déclare.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ToolPolicy {
    /// Lire des fichiers du workspace (`read`, `grep`, `list`).
    #[serde(default)]
    pub read_files: bool,
    /// Écrire des fichiers du workspace (`edit`) — la réindexation qui suit
    /// une édition écrit aussi en base, par le catalogue : ce n'est pas un
    /// nœud de plus, c'est le même geste.
    #[serde(default)]
    pub write_files: bool,
    /// Lancer des commandes (`run`, `run_bg`, `wait`) — derrière la porte
    /// déclarée par `workspace.commands`.
    #[serde(default)]
    pub run_commands: bool,
    /// **Appeler un modèle de langage** (`Decide`), celui que le manifeste déclare
    /// (`models.llm`, joint à l'ouverture). L'appel envoie un texte à un fournisseur
    /// et dépense un quota : il se déclare outil par outil, comme les fichiers et les
    /// commandes (M4, l'archiviste, 7 novembre 2026). `LlmNode` n'y est pas : avec
    /// `with_tools`, il appellerait des outils.
    #[serde(default)]
    pub call_models: bool,
    /// **Attacher des worktrees par l'hôte** (l'atelier, page 03 du 7 novembre 2026) :
    /// inscrire un worktree, l'ouvrir et lancer son index. Un geste de l'hôte, pas une
    /// écriture du workspace : il se déclare outil par outil, comme les commandes.
    #[serde(default)]
    pub attach_worktrees: bool,
    /// **Declare tables in its backend** (`WriteTableNode`, 29 November 2026): a graph that learns (the catalogue's
    /// accepted synonyms) writes `tables/<name>`, declared at the end of its call, committed with the backend. A new
    /// power — what the next ingestions do changes without a model —, declared tool by tool.
    #[serde(default)]
    pub declare_tables: bool,
    /// **Reach the network** (`HttpRequestNode`, 5 December 2026): a connector's operation calls a declared host. A
    /// request leaves the machine, with credentials and against a quota: declared tool by tool, never in the base.
    #[serde(default)]
    pub network: bool,
    /// **Appelable d'un écran** (un `Effet` d'un graphe de clic, par `/ide/call`) : `"lecture"`
    /// ou `"ecriture"` (alors derrière un `Confirmer`). Sans lui, aucun écran ne l'appelle —
    /// tranché par l'orchestration le 18 octobre 2026, à relire par Lucie : les droits d'écran
    /// vivent ici, à côté des autres capacités, pas dans le graphe.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecran: Option<crate::dataflow::clic::Ecran>,
}

/// La base déclarative, permise à tout outil de backend : les nœuds
/// d'écriture d'entités et de synchronisation, la sélection, la recherche
/// et le rendu. (La liste vivait en dur dans `backend.rs` — elle porte
/// notamment les nœuds d'instantané et de lot que les outils `begin_` /
/// `ingest_` / `finish_` / `abort_` / `undo_snapshot` traversent.)
/// **Les nœuds qui lisent le creux** (`models.sparse`) sans signal creux de la
/// recherche : un outil qui en contient un fait vivre la déclaration, et se
/// replie si le service manque (7 novembre 2026).
pub const SPARSE_READER_NODES: &[&str] = &["HighlightNode"];

/// **Les nœuds qui font d'un outil une recherche** (vue « mes recherches », 8
/// novembre 2026) : un outil dont le graphe, sous-graphes compris, en porte un
/// est une recherche ; son appel journalisé entre dans la vue, et un clic sur
/// l'un de ses résultats s'y range. Aucun nom d'outil en dur.
pub const SEARCH_NODES: &[&str] = &["SearchSourceNode"];

const BASE_NODES: &[&str] = &[
    // Le relais ne confère aucune capacité : la cible contrôle ses effets réels.
    // Une lecture pure en base ne requiert pas de workspace de fichiers.
    #[cfg(feature = "code")]
    "InvokeToolNode",
    "RhaiNode",
    // **Gather in a declared order, touching nothing** (lot B1, 19 November 2026): pure like `RhaiNode`.
    "Collect",
    // **Aiguiller et découper, sans rien toucher** (M4, 7 novembre 2026) : `Route`
    // pose un élément sur le port de sa clé, `SplitSections` rend les sections d'un
    // texte reçu. Ni fichier, ni réseau, ni écriture : purs comme `RhaiNode`.
    "Route",
    "SplitSections",
    // **Keep the findings a diff quotes** (the lot judge, 24 November 2026): it compares an excerpt to the lines of a
    // diff it receives, and touches nothing.
    "KeepQuoted",
    // **A value set in one place** (the workflow editor, 28 November 2026): it gives a value from its configuration,
    // and reads and writes nothing.
    "ValueNode",
    // Un Plan déclaré : il ne fait que lire.
    "PlanNode",
    // Un sous-graphe cité, appelé une fois ou par élément : ses propres types de
    // nœuds passent sous la politique de l'outil (backend.rs), il n'élargit rien.
    "GraphNode",
    "ForEachNode",
    // Un sous-graphe cité, rejoué dans une borne (G1 de la boucle en graphe, 1er décembre 2026).
    "RepeatNode",
    "EntityRecordNode",
    "EntityBatchNode",
    "SnapshotFinishNode",
    "SnapshotUndoNode",
    "SnapshotSessionNode",
    "RelationBatchNode",
    "KBQuerySourceNode",
    "SelectRecordsNode",
    "RelatedResultsNode",
    "IntersectResultsNode",
    "LabelResultsNode",
    "SearchSourceNode",
    "BM25SearchNode",
    "VectorSearchNode",
    "SparseSearchNode",
    // The rows named by the whole query, read by the name: a read under the query's filter, nothing written.
    "ExactNameNode",
    "FuseResultsNode",
    "FieldWeightNode",
    // Le filtre de résultats : un seuil, une exclusion — rien n'est relu.
    "FilterResultsNode",
    "RerankNode",
    // Le saut d'appel : une lecture des usages et des lignes des appelants, rien n'est écrit.
    "CallersHopNode",
    // Le repli des copies : une lecture du champ déclaré des résultats, rien n'est écrit.
    "CollapseCopiesNode",
    // Le surlignage à l'affichage : il lit la page, le service creux est hors de la base.
    "HighlightNode",
    "PaginateNode",
    "ResolveParentNode",
    "RenderResultsNode",
    "FetchRelatedNode",
    "ComposeNode",
    "GroupFrameNode",
    // La carte du catalogue : une lecture, sûre pour tout outil.
    "SchemaNode",
    // L'estimation d'indexation : liste par la source (noms et tailles,
    // aucun fichier lu hors sonde), rien n'écrit — sûre pour tout outil.
    "EstimateNode",
    "UsagesNode",
    "NeighborhoodNode",
    "LinksNode",
    "CohesionNode",
    "CohesionBoostNode",
    // **Citer une chose, et apprendre un genre de chose.** Les deux n'écrivent
    // qu'en base et par les verbes du catalogue — donc la garde de cycle de vie
    // s'applique —, ne lisent aucun fichier et ne lancent aucune commande. Le
    // harnais d'un genre est un script rhai joué par le même `harness` borné
    // que `RhaiNode`, déjà de la liste : pur, plafonné, sans entrée-sortie.
    "AddRefNode",
    "DefineRefNode",
    "CreateRefTypeNode",
    // **Et pas `ReactTransitionNode`** : je l'y avais mis, je le retire. Un
    // outil de backend est appelé par l'agent, et ce nœud ne sert à rien dans
    // ce cadre — il lit ses uuid par un **port**, qu'un paramètre d'outil ne
    // peut pas alimenter. Sa place est la liste blanche des graphes
    // **réactifs**, qui reste à écrire (avec `EventSourceNode`). Une liste de
    // sécurité ne s'élargit pas « au cas où » : une entrée inutile est une
    // entrée que personne ne saura retirer.
    // L'indexation en fond : n'écrit qu'en base, par le catalogue, et rend
    // un journal. Refuse d'elle-même sans confirmation quand l'estimation
    // dépasse le seuil — le produit cloud doit pouvoir indexer sans
    // `run_commands`.
    "IndexNode",
    // L'attente sur un journal : bornée au dossier des journaux par une
    // garde canonisée (`..` et liens symboliques refusés) — elle ne lit
    // rien d'autre, donc elle n'a pas à attendre `run_commands`.
    "WaitOutputNode",
    // **The wait on asynchronous nodes** (29 November 2026), for the same reason: it reads the registry of the ends
    // and waits. In a tool, only on the handles its own graph launches: a channel named in text is refused below, and
    // a handle another execution launched is a typed error at the run (`foreign`).
    "ListenNode",
    // **A question to whoever the graph runs for** (29 November 2026): it reads and writes nothing; its card says it is
    // the graph's, its text is bounded, its answer is checked against its choices and grants nothing.
    "AskNode",
    // **A declared data table, read by its name** (29 November 2026): a flat name or under a prefix of
    // dataflow/readable_tables.json, checked at load below — templates/ also holds templates/secrets/. It writes nothing.
    "ReadTableNode",
];

// Le balayage lit les fichiers de la source : il demande le même droit que
// `read` et `grep` — c'est pour lui que `search_code` déclare `read_files`.
const READ_NODES: &[&str] = &["ReadFileNode", "GrepNode", "ListFilesNode", "GlobNode", "ChunkTextNode", "SparseRankNode", "ScanFilesNode", "LireFichierNode", "SymbolNavigationNode"];
const WRITE_NODES: &[&str] = &["EditFileNode", "EcrireFichierNode"];
const RUN_NODES: &[&str] = &["RunCommandNode"];
/// The nodes that reach the network (a connector's operations), under `network` alone.
const NETWORK_NODES: &[&str] = &["HttpRequestNode", "AuthNode"];
/// `AgentTurnNode` (30 Nov 2026): one turn of an agent calls its model; the tools it is offered keep their own policy.
const MODEL_NODES: &[&str] = &["Decide", "AgentTurnNode"];
const WORKTREE_NODES: &[&str] = &["WorktreeNode"];
/// The nodes that declare tables in their backend, under `declare_tables` (never in a reaction).
const TABLE_NODES: &[&str] = &["WriteTableNode"];

/// **Les deux nœuds réservés aux graphes réactifs.** Un outil est appelé par
/// l'agent, une réaction par un événement, et ces deux nœuds n'ont de sens
/// que du second côté : `EventSourceNode` draine un sujet du bus depuis un
/// curseur nommé, `ReactTransitionNode` lit les uuid de ces événements par un
/// **port** — qu'aucun paramètre d'outil ne peut alimenter. C'est le moteur
/// qui a tranché avant moi : déclarer une fiche réactive dans `tools` faisait
/// refuser le manifeste entier.
/// `ReindexFileNode` : écrire l'index du code pour un fichier changé sous une
/// montre — une capacité nommée, pas la porte de fichiers ni de commandes
/// (W2, page 04 des agents qui se parlent).
const REACTION_NODES: &[&str] = &["EventSourceNode", "ReactTransitionNode", "ReindexFileNode"];

/// **Les nœuds d'un graphe réactif** : la base, plus les deux ci-dessus.
///
/// Et rien d'autre — **une réaction n'a aucune capacité de fichier ni de
/// commande**, par construction et non par défaut : il n'y a pas de
/// `policy` sur une réaction. Personne n'est devant l'écran quand elle part,
/// donc une réaction qui lirait l'arbre ou lancerait un processus le ferait
/// sans témoin. Le jour où un cas honnête se présente, il s'ajoute avec son
/// intention écrite ; une liste de sécurité ne s'élargit pas « au cas où ».
pub fn reaction_nodes() -> Vec<&'static str> {
    // A reaction launches nothing: a listening node would wait only on channels named in text, handles of other tools
    // or tasks, which no reaction may read (29 November 2026).
    // A reaction serves no one either: no one to put a question to (AskNode).
    let mut nodes: Vec<&'static str> = BASE_NODES.iter().copied().filter(|n| !matches!(*n, "ListenNode" | "AskNode")).collect();
    nodes.extend_from_slice(REACTION_NODES);
    nodes
}

/// Ce type de nœud est-il réservé aux graphes réactifs ? Sert à ce qu'un
/// refus d'outil puisse dire « déclare-le dans `reactions` » au lieu de la
/// seule règle violée.
pub fn est_un_noeud_reactif(node_type: &str) -> bool {
    REACTION_NODES.contains(&node_type)
}

/// **Les nœuds d'un crochet après outil** : la base MOINS tout ce qui
/// écrit, bloque ou lance — un crochet enrichit un rendu, il ne peut ni
/// écrire ni retarder l'outil qu'il suit. `read_files` s'ouvre par
/// `after.policy` (le client « motif ailleurs » balaye) ; les commandes,
/// jamais : un crochet qui lance un processus sur une lecture de fichier
/// n'a pas de cas d'usage honnête, et c'est écrit ici plutôt que découvert.
const HOOK_FORBIDDEN: &[&str] = &[
    "WorktreeNode",
    "EcrireFichierNode",
    "EntityRecordNode",
    "EntityBatchNode",
    "RelationBatchNode",
    "SnapshotFinishNode",
    "SnapshotUndoNode",
    "SnapshotSessionNode",
    "IndexNode",
    "WaitOutputNode",
    "RunCommandNode",
    "EditFileNode",
];

/// Le bac à sable d'un workspace, prêt à poser sur l'Atelier — `None` en
/// mode `off`.
pub fn build_bac_a_sable(
    sandbox: &SandboxConfig,
    domaine: &std::path::Path,
    jetons: &JetonsDuBac,
) -> Option<crate::commande::BacASable> {
    if sandbox.mode == SandboxMode::Off {
        return None;
    }
    let mut bac = crate::commande::BacASable::autour(domaine).avec_reseau(sandbox.network);
    let (mut tache, mut depot) = (false, false);
    for p in &sandbox.extra_read {
        let (e, t, d) = etendre_jetons(p, jetons);
        (tache, depot) = (tache | t, depot | d);
        bac = bac.lire_en_plus(e);
    }
    for p in &sandbox.extra_write {
        let (e, t, d) = etendre_jetons(p, jetons);
        (tache, depot) = (tache | t, depot | d);
        bac = bac.ecrire_en_plus(e);
    }
    for (k, v) in &sandbox.env {
        let (e, t, d) = etendre_jetons(v, jetons);
        // Une valeur à jeton est un dossier : Landlock saute sans un mot une
        // règle sur un chemin absent, il doit donc exister avant la commande.
        if t || d {
            let _ = std::fs::create_dir_all(&e);
        }
        (tache, depot) = (tache | t, depot | d);
        bac = bac.avec_env(k.clone(), e);
    }
    if tache {
        let _ = std::fs::create_dir_all(&jetons.task_dir);
        bac = bac.ecrire_en_plus(jetons.task_dir.clone());
    }
    if depot {
        let _ = std::fs::create_dir_all(&jetons.repo_target);
        bac = bac.avec_cible_partagee(jetons.repo_target.clone());
    }
    Some(bac)
}

/// Lecture Git d'un worktree lié : administration propre et contenu commun,
/// jamais les écritures du principal ni les administrations de ses voisins.
/// Le principal est celui porté par l'hôte, pas un chemin fourni à l'outil.
/// **The host's git identity** (`user.name`, `user.email` of its global configuration), read once
/// at start. The sandbox sets `GIT_CONFIG_GLOBAL=/dev/null`: without this, a first commit fails, and
/// the agent made one up (the night of 20 Nov 2026: `Lucie <lucied@example.com>`).
pub(crate) fn identite_de_l_hote() -> Option<(String, String)> {
    static IDENTITE: std::sync::OnceLock<Option<(String, String)>> = std::sync::OnceLock::new();
    IDENTITE
        .get_or_init(|| {
            let lire = |cle: &str| {
                let sortie = std::process::Command::new("git").args(["config", "--global", "--get", cle]).output().ok()?;
                let v = String::from_utf8(sortie.stdout).ok()?.trim().to_string();
                (sortie.status.success() && !v.is_empty()).then_some(v)
            };
            Some((lire("user.name")?, lire("user.email")?))
        })
        .clone()
}

/// The identity given to the sandbox: the one the workshop's manifest declares (`sandbox.env`)
/// wins, key by key; the host's fills the rest; none, nothing is set (the commit fails, and says so).
pub(crate) fn avec_l_identite(bac: crate::commande::BacASable, identite: Option<(String, String)>) -> crate::commande::BacASable {
    let Some((nom, courriel)) = identite else { return bac };
    let mut bac = bac;
    for (cle, valeur) in [
        ("GIT_AUTHOR_NAME", &nom),
        ("GIT_AUTHOR_EMAIL", &courriel),
        ("GIT_COMMITTER_NAME", &nom),
        ("GIT_COMMITTER_EMAIL", &courriel),
    ] {
        if !bac.env.iter().any(|(k, _)| k == cle) {
            bac = bac.avec_env(cle, valeur.clone());
        }
    }
    bac
}

pub fn avec_lecture_git(
    mut bac: crate::commande::BacASable,
    racine: &std::path::Path,
    principale: &std::path::Path,
) -> crate::commande::BacASable {
    fn administration(racine: &std::path::Path) -> Option<(PathBuf, PathBuf)> {
        let racine = racine.canonicalize().ok()?;
        let marque = racine.join(".git");
        if std::fs::symlink_metadata(&marque).ok()?.file_type().is_symlink() { return None; }
        if marque.is_dir() {
            let admin = marque.canonicalize().ok()?;
            return admin.starts_with(&racine).then(|| (admin.clone(), admin));
        }
        let texte = std::fs::read_to_string(&marque).ok()?;
        let cible = PathBuf::from(texte.trim().strip_prefix("gitdir:")?.trim());
        let admin = racine.join(cible).canonicalize().ok()?;
        let retour = std::fs::read_to_string(admin.join("gitdir")).ok()?;
        if admin.join(retour.trim()).canonicalize().ok()? != marque.canonicalize().ok()? {
            return None;
        }
        let commun = std::fs::read_to_string(admin.join("commondir")).ok()?;
        let commun = admin.join(commun.trim()).canonicalize().ok()?;
        if admin.parent()? != commun.join("worktrees") || !commun.join("objects").is_dir() || !commun.join("HEAD").is_file() {
            return None;
        }
        Some((admin, commun))
    }
    // Git ne doit pas charger implicitement les réglages personnels hors
    // domaine. Une configuration explicitement déclarée reste explicite.
    for (cle, valeur) in [("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_OPTIONAL_LOCKS", "0")] {
        if !bac.env.iter().any(|(k, _)| k == cle) {
            bac = bac.avec_env(cle, valeur);
        }
    }
    // **Le fichier d'exclusion personnel** (`~/.config/git/ignore`, lu par défaut quand
    // `core.excludesFile` n'est pas réglé) est hors domaine : le bac le refuse, et `git status`
    // s'arrête (« impossible d'utiliser … comme fichier d'exclusion », 15 novembre 2026). Une
    // configuration déclarée par le manifeste reste la sienne.
    if !bac.env.iter().any(|(k, _)| k == "GIT_CONFIG_COUNT") {
        for (cle, valeur) in [("GIT_CONFIG_COUNT", "1"), ("GIT_CONFIG_KEY_0", "core.excludesFile"), ("GIT_CONFIG_VALUE_0", "/dev/null")] {
            bac = bac.avec_env(cle, valeur);
        }
    }
    // **The host's identity**, never one made up by the agent (the night of 20 Nov 2026).
    let mut bac = avec_l_identite(bac, identite_de_l_hote());
    let Some((admin, commun)) = administration(racine) else { return bac };
    let Some((_, principal_commun)) = administration(principale) else { return bac };
    if commun != principal_commun { return bac; }
    if admin != commun {
        bac = bac.lire_en_plus(admin.clone());
    }
    // Ne pas accorder le dossier commun entier : il contient les autres
    // worktrees. Aucun alias, même interne, ne nomme une racine nouvelle.
    // `info/` : `git status` y lit `info/exclude` (et `info/attributes`).
    for nom in ["objects", "refs", "HEAD", "config", "packed-refs", "shallow", "info"] {
        let chemin = commun.join(nom);
        if let Ok(reel) = chemin.canonicalize() {
            if reel == chemin { bac = bac.lire_en_plus(reel); }
        }
    }
    // **A commit from the worktree** (scenario 2 of tty, the night of 20 Nov 2026): the worktree's
    // own gitdir (index, its lock, HEAD, logs), `objects/`, the folder of its branch's ref and of
    // its log. Never the common `config`, `hooks/` or `info/` (a hooksPath or a hook would run
    // outside the sandbox), nor `packed-refs`, nor another worktree's gitdir.
    if admin != commun {
        for chemin in ecritures_d_un_commit(&admin, &commun) {
            bac = bac.ecrire_en_plus(chemin);
        }
    }
    bac
}

/// What a commit of the worktree whose gitdir is `admin` writes, under the common `commun`: the
/// gitdir, `objects/`, and the folders of its branch's ref and reflog (each one that exists, read
/// from `admin/HEAD`; a detached HEAD writes no ref).
fn ecritures_d_un_commit(admin: &std::path::Path, commun: &std::path::Path) -> Vec<PathBuf> {
    let mut chemins = vec![admin.to_path_buf()];
    let objets = commun.join("objects");
    if objets.canonicalize().ok().as_deref() == Some(objets.as_path()) {
        chemins.push(objets);
    }
    let tete = std::fs::read_to_string(admin.join("HEAD")).unwrap_or_default();
    if let Some(reference) = tete.trim().strip_prefix("ref: ") {
        let reference = std::path::Path::new(reference);
        let sure = reference.starts_with("refs/heads")
            && reference.components().all(|c| matches!(c, std::path::Component::Normal(_)));
        if let (true, Some(dossier)) = (sure, reference.parent()) {
            for base in [commun.to_path_buf(), commun.join("logs")] {
                let d = base.join(dossier);
                if d.canonicalize().ok().as_deref() == Some(d.as_path()) {
                    chemins.push(d);
                }
            }
        }
    }
    chemins
}

/// Les types de nœuds qu'un crochet peut traverser, selon sa politique.
pub fn hook_nodes(policy: &ToolPolicy) -> Vec<&'static str> {
    allowed_nodes(policy)
        .into_iter()
        .filter(|n| !HOOK_FORBIDDEN.contains(n))
        .collect()
}

/// Les types de nœuds que cette politique permet.
pub fn allowed_nodes(policy: &ToolPolicy) -> Vec<&'static str> {
    let mut nodes: Vec<&'static str> = BASE_NODES.to_vec();
    // The slow read of the tests (`backend::lecture_lente`), never in the product.
    #[cfg(test)]
    nodes.push("SlowReadNode");
    if policy.read_files {
        nodes.extend_from_slice(READ_NODES);
    }
    if policy.write_files {
        nodes.extend_from_slice(WRITE_NODES);
    }
    if policy.run_commands {
        nodes.extend_from_slice(RUN_NODES);
    }
    if policy.call_models {
        nodes.extend_from_slice(MODEL_NODES);
        // LlmNode runs under call_models too, at the top of a tool graph as in a cited one; the
        // load-time check (validate_tool_policy) still refuses it without its response_schema.
        nodes.push("LlmNode");
    }
    if policy.attach_worktrees {
        nodes.extend_from_slice(WORKTREE_NODES);
    }
    if policy.declare_tables {
        nodes.extend_from_slice(TABLE_NODES);
    }
    if policy.network {
        nodes.extend_from_slice(NETWORK_NODES);
    }
    nodes
}

/// La capacité qui couvrirait un type de nœud — pour qu'un refus dise quoi
/// faire, pas seulement la règle violée (la leçon du deck builder).
pub fn capacite_pour(node_type: &str) -> Option<&'static str> {
    if READ_NODES.contains(&node_type) {
        Some("read_files")
    } else if WRITE_NODES.contains(&node_type) {
        Some("write_files")
    } else if RUN_NODES.contains(&node_type) {
        Some("run_commands")
    } else if MODEL_NODES.contains(&node_type) {
        Some("call_models")
    } else if WORKTREE_NODES.contains(&node_type) {
        Some("attach_worktrees")
    } else if TABLE_NODES.contains(&node_type) {
        Some("declare_tables")
    } else if NETWORK_NODES.contains(&node_type) {
        Some("network")
    } else {
        None
    }
}

/// Valide au **chargement** qu'un graphe d'outil tient dans sa politique et
/// que le manifeste porte ce qu'elle exige — chaque refus dit quoi faire.
pub fn validate_tool_policy(
    tool_name: &str,
    nodes: impl IntoIterator<Item = (String, serde_json::Value)>,
    policy: &ToolPolicy,
    workspace: Option<&WorkspaceConfig>,
) -> Result<(), String> {
    let permis = allowed_nodes(policy);
    for (node_type, config) in nodes {
        // **LlmNode, borné par son schéma** (15 novembre 2026, la garde de M4 complétée) : `call_models`
        // dit « cet outil demande une décision bornée à un modèle ». Decide est borné par ses
        // candidates ; un LlmNode l'est par son `response_schema`, et sans lui il générerait du texte
        // libre (un coût sans borne, une porte à injection) : il n'est permis dans aucun outil.
        if node_type == "LlmNode" {
            if config.get("response_schema").map_or(true, serde_json::Value::is_null) {
                return Err(format!(
                    "l'outil « {tool_name} » contient LlmNode sans response_schema : un outil ne génère pas de texte libre — \
                     déclarez response_schema (la forme JSON de la réponse) sur le nœud, et \"policy\": {{\"call_models\": true}}"
                ));
            }
            if !policy.call_models {
                return Err(format!(
                    "l'outil « {tool_name} » contient LlmNode mais sa politique ne déclare pas call_models : \
                     ajoutez \"policy\": {{\"call_models\": true}} à son attachement, ou retirez le nœud"
                ));
            }
            continue;
        }
        // The registry of the ends keeps every launch of the host, other tools and tasks included: a tool's listening
        // node waits only on handles wired in its own graph.
        if node_type == "ReadTableNode" {
            if let Some(name) = config.get("name").and_then(serde_json::Value::as_str) {
                crate::dataflow::table_node::readable_name(name).map_err(|e| format!("l'outil « {tool_name} » : {e}"))?;
            }
        }
        if node_type == "ListenNode" && config.get("channels").is_some_and(|c| !c.is_null() && c != &serde_json::json!([]) && c != &serde_json::json!("")) {
            return Err(format!(
                "l'outil « {tool_name} » : canal en texte interdit dans un outil de backend — son ListenNode attend un canal \
                 nommé en texte ; branchez sur `channels` la poignée d'un nœud du même graphe"
            ));
        }
        if permis.contains(&node_type.as_str()) {
            continue;
        }
        return Err(match capacite_pour(&node_type) {
            Some(capacite) => format!(
                "l'outil « {tool_name} » contient {node_type} mais sa politique ne déclare pas \
                 {capacite} : ajoutez \"policy\": {{\"{capacite}\": true}} à son attachement, ou retirez le nœud"
            ),
            // Le refus le plus fréquent de cette famille, et celui que j'ai
            // déclenché moi-même : une fiche réactive déclarée parmi les
            // outils. Il dit maintenant où elle va.
            None if est_un_noeud_reactif(&node_type) => format!(
                "l'outil « {tool_name} » contient {node_type}, qui est un nœud de graphe \
                 réactif : déclarez cette fiche dans \"reactions\", pas dans \"tools\" — un \
                 outil est appelé par l'agent, une réaction par un événement"
            ),
            None => format!(
                "l'outil « {tool_name} » contient {node_type}, qui n'est pas un nœud d'outil de backend"
            ),
        });
    }
    let veut_fichiers = policy.read_files || policy.write_files;
    if veut_fichiers && workspace.is_none() {
        return Err(format!(
            "l'outil « {tool_name} » déclare une politique de fichiers mais le manifeste n'a pas \
             de clé workspace : déclarez workspace {{ source, root }} — c'est elle qui dit où lire et écrire"
        ));
    }
    if policy.write_files {
        if let Some(w) = workspace {
            if w.read_only && !w.task_writes {
                return Err(format!(
                    "l'outil « {tool_name} » déclare write_files mais le workspace est read_only : \
                     retirez read_only, posez task_writes (les écritures dans les tâches seulement), \
                     ou retirez l'outil d'écriture"
                ));
            }
        }
    }
    if policy.run_commands {
        let porte = workspace.map(|w| w.commands).unwrap_or(CommandGate::Off);
        if porte == CommandGate::Off {
            return Err(format!(
                "l'outil « {tool_name} » déclare run_commands mais la porte est fermée : \
                 mettez workspace.commands à standard, approval ou auto"
            ));
        }
    }
    Ok(())
}

#[cfg(feature = "code")]
mod monte {
    use std::path::Path;
    use std::sync::Arc;

    use super::{CommandGate, WorkspaceConfig, WorkspaceSource};
    use crate::code_tools::{FileSource, Snapshot, WorkingTree};
    use crate::commande::{Garde, Mode};

    /// Une source que la politique interdit d'écrire : délègue tout, et
    /// laisse au trait son `write` par défaut — `Err("… is read-only")`.
    /// Une source en lecture seule ; le booléen : les écritures se font
    /// dans les tâches (`task_writes`), et le refus le dit.
    struct ReadOnly(Arc<dyn FileSource>, bool, bool);

    impl FileSource for ReadOnly {
        fn cursor(&self) -> String {
            self.0.cursor()
        }
        fn write(&self, path: &str, _content: &str) -> Result<(), String> {
            Err(super::refus_d_ecriture(path, &self.0.cursor(), self.1, self.2))
        }
        fn list(&self) -> Result<Vec<String>, String> {
            self.0.list()
        }
        fn read(&self, path: &str) -> Result<Option<String>, String> {
            self.0.read(path)
        }
        /// The authorized bytes of the source it wraps (5 December 2026): without them, `read_file` fell back to the
        /// lossy text and a verified XLSX was read as a ZIP dump in a read-only workspace.
        fn open_bytes(&self, path: &str) -> Result<crate::code_tools::ByteRead, String> {
            self.0.open_bytes(path)
        }
        fn modified(&self, path: &str) -> Option<std::time::SystemTime> {
            self.0.modified(path)
        }
        fn size(&self, path: &str) -> Option<u64> {
            self.0.size(path)
        }
    }

    /// Construit la source déclarée. `snapshot` lit l'arbre une fois
    /// (`read_sources`) et vit en mémoire ; `working_tree` est le disque.
    pub fn build_source(
        config: &WorkspaceConfig,
        manifest_dir: &Path,
        backend_name: &str,
    ) -> Result<Arc<dyn FileSource>, String> {
        let root = if config.root.is_absolute() {
            config.root.clone()
        } else {
            manifest_dir.join(&config.root)
        };
        if !root.is_dir() {
            return Err(format!(
                "workspace : la racine {} n'existe pas — donnez un dossier existant, relatif au manifeste ou absolu",
                root.display()
            ));
        }
        let source: Arc<dyn FileSource> = match config.source {
            WorkspaceSource::WorkingTree => Arc::new(WorkingTree::new(&root)),
            WorkspaceSource::Snapshot => {
                let racine = root
                    .to_str()
                    .ok_or_else(|| format!("workspace : racine non UTF-8 : {}", root.display()))?;
                let fichiers = crate::code::read_sources(racine)
                    .map_err(|e| format!("workspace : lecture de {racine} : {e}"))?;
                Arc::new(Snapshot::new(format!("backend:{backend_name}"), fichiers))
            }
        };
        let source = if config.read_only {
            Arc::new(ReadOnly(source, config.task_writes, config.dans_une_tache))
        } else {
            source
        };
        // La porte de l'index lit la politique des générés de cette source,
        // quel que soit l'appelant de la réingestion.
        crate::code_sync::declare_generated_policy(source.as_ref(), config.index_gate());
        Ok(source)
    }

    /// La porte des commandes déclarée — `Off` ne monte rien, et `run`
    /// refuse tout, comme toujours sans service.
    pub fn build_garde(config: &WorkspaceConfig) -> Option<Arc<Garde>> {
        let mode = match config.commands {
            CommandGate::Off => return None,
            CommandGate::Standard => Mode::Standard,
            CommandGate::Approval => Mode::Approbation,
            CommandGate::Auto => Mode::Auto,
        };
        let garde = Garde::new(mode);
        for s in &config.scripts {
            if let Some((programme, args)) = s.command.split_first() {
                garde.acquis().accorder_commande(crate::commande::Commande::new(programme.clone(), args.iter().cloned()).lisible());
            }
        }
        Some(Arc::new(garde))
    }
}

#[cfg(feature = "code")]
pub use monte::{build_garde, build_source};

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(all(test, feature = "code"))]
mod tests {

    /// **Dans une tâche, le refus d'écrire ne conseille pas d'ouvrir une tâche** (les quinze
    /// « oui » de Lucie, 15 novembre 2026 : le modèle, lisant « l'agent écrit dans une tâche
    /// (POST /ide/taches …) », croyait ne pas en être une et passait par les commandes).
    #[test]
    fn dans_une_tache_le_refus_d_ecrire_dit_le_droit_de_la_tache() {
        let dans = super::refus_d_ecriture("docs/a.md", "arbre", true, true);
        assert!(!dans.contains("POST /ide/taches"), "{dans}");
        assert!(dans.contains("cette tâche n'a pas le droit d'écrire") && dans.contains("task_writes"), "{dans}");
        let principal = super::refus_d_ecriture("docs/a.md", "arbre", true, false);
        assert!(principal.contains("POST /ide/taches"), "le principal garde son conseil : {principal}");
    }

    /// **`git status` passe sous le bac d'un worktree** (même relevé : rendu 128, « impossible
    /// d'accéder à …/.git/info/exclude ») : le bac lit `info/` du dossier git commun.
    #[cfg(target_os = "linux")]
    #[test]
    fn le_bac_git_laisse_git_status_lire_info_exclude() {
        use crate::commande::{Atelier, Commande, Contexte, Garde, Mode};
        let d = tempfile::tempdir().unwrap();
        let principal = d.path().join("principal");
        let lie = d.path().join("lie");
        std::fs::create_dir(&principal).unwrap();
        let git = |racine: &std::path::Path, args: &[&str]| {
            let o = std::process::Command::new("git").arg("-C").arg(racine).args(args).output().unwrap();
            assert!(o.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&o.stderr));
        };
        git(&principal, &["init", "-q"]);
        std::fs::write(principal.join("fichier"), "avant\n").unwrap();
        git(&principal, &["add", "fichier"]);
        git(&principal, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-qm", "fixture"]);
        git(&principal, &["worktree", "add", "-qb", "lie", lie.to_str().unwrap()]);
        std::fs::create_dir_all(principal.join(".git/info")).unwrap();
        std::fs::write(principal.join(".git/info/exclude"), "*.tmp\n").unwrap();
        std::fs::write(lie.join("fichier"), "apres\n").unwrap();
        let bac = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal);
        bac.ruleset().expect("Landlock effectif");
        let atelier = Atelier::dans(&lie).avec_bac_a_sable(bac);
        let garde = Garde::new(Mode::Approbation);
        let commande = Commande::new("git", ["status", "--porcelain"]);
        let sortie = crate::commande::executer(garde.autoriser(&commande, &Contexte::default()).unwrap(), &atelier).unwrap();
        assert!(sortie.a_reussi(), "git status sous le bac : {sortie:?}");
        assert!(!sortie.stderr.contains("info/exclude") && !sortie.stderr.contains("git/ignore"), "aucun fichier d'exclusion refusé : {sortie:?}");
        assert!(sortie.stdout.contains("fichier"), "le changement est vu : {sortie:?}");
    }

    /// **A commit passes from a task in a linked worktree, and only it** (scenario 2 of tty, the
    /// night of 20 Nov 2026: `.git/worktrees/<x>/index.lock` refused, the teammate went round its
    /// rights). The sandbox writes the worktree's gitdir, `objects/`, its branch's ref folder and
    /// its log; never the common `config`, `hooks/`, `info/`, nor another worktree's gitdir.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_commit_passes_from_a_linked_worktree_and_nothing_else_is_written() {
        use crate::commande::{Atelier, Commande, Contexte, Garde, Mode};
        let d = tempfile::tempdir().unwrap();
        let principal = d.path().join("principal");
        let lie = d.path().join("lie");
        let voisin = d.path().join("voisin");
        std::fs::create_dir(&principal).unwrap();
        let git = |racine: &std::path::Path, args: &[&str]| {
            let o = std::process::Command::new("git").arg("-C").arg(racine).args(args).output().unwrap();
            assert!(o.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&o.stderr));
            String::from_utf8_lossy(&o.stdout).trim().to_string()
        };
        git(&principal, &["init", "-q"]);
        std::fs::write(principal.join("fichier"), "avant\n").unwrap();
        git(&principal, &["add", "fichier"]);
        git(&principal, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-qm", "fixture"]);
        git(&principal, &["worktree", "add", "-qb", "agent/tache", lie.to_str().unwrap()]);
        git(&principal, &["worktree", "add", "-qb", "voisin", voisin.to_str().unwrap()]);
        let avant = git(&principal, &["rev-parse", "agent/tache"]);
        std::fs::write(lie.join("fichier"), "apres\n").unwrap();
        let bac = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal)
            .avec_env("GIT_AUTHOR_NAME", "Témoin").avec_env("GIT_AUTHOR_EMAIL", "temoin@example.org")
            .avec_env("GIT_COMMITTER_NAME", "Témoin").avec_env("GIT_COMMITTER_EMAIL", "temoin@example.org");
        bac.ruleset().expect("Landlock effectif");
        let atelier = Atelier::dans(&lie).avec_bac_a_sable(bac);
        let garde = Garde::new(Mode::Approbation);
        let accorde = Contexte { accorde_par_l_utilisateur: true, ..Default::default() };
        let jouer = |args: &[&str]| {
            let c = Commande::new("git", args.iter().copied());
            crate::commande::executer(garde.autoriser(&c, &accorde).unwrap(), &atelier).unwrap()
        };
        let s = jouer(&["add", "fichier"]);
        assert!(s.a_reussi(), "git add in the task: {s:?}");
        let s = jouer(&["commit", "-qm", "from the task"]);
        assert!(s.a_reussi(), "git commit in the task: {s:?}");
        assert_ne!(git(&principal, &["rev-parse", "agent/tache"]), avant, "the task's branch moved");
        // Nothing else: the common config (a hooksPath would run outside the sandbox), the
        // hooks, and the neighbour worktree's gitdir stay closed.
        let config = std::fs::read_to_string(principal.join(".git/config")).unwrap();
        assert!(!jouer(&["config", "core.hooksPath", "/tmp/ailleurs"]).a_reussi(), "the common config is not written");
        assert_eq!(std::fs::read_to_string(principal.join(".git/config")).unwrap(), config);
        let hooks = principal.join(".git/hooks");
        std::fs::create_dir_all(&hooks).unwrap();
        assert!(!jouer(&["-C", hooks.to_str().unwrap(), "init", "-q"]).a_reussi() || !hooks.join(".git").exists(), "hooks/ is not written");
        let tete_voisin = std::fs::read_to_string(principal.join(".git/worktrees/voisin/HEAD")).unwrap();
        assert!(!jouer(&["--git-dir", principal.join(".git/worktrees/voisin").to_str().unwrap(), "symbolic-ref", "HEAD", "refs/heads/agent/tache"]).a_reussi());
        assert_eq!(std::fs::read_to_string(principal.join(".git/worktrees/voisin/HEAD")).unwrap(), tete_voisin, "the neighbour's gitdir is not written");
    }

    /// **`run_command` dit de lancer `git status` nu** (même relevé : l'équipier inventait
    /// `git -c core.excludesFile=/dev/null status`).
    #[test]
    fn run_command_dit_de_lancer_git_status_nu() {
        let m: serde_json::Value = serde_json::from_slice(crate::builtin_templates::get("backends/code/backend.json").expect("le gabarit code")).unwrap();
        let d = m["tools"]["run_command"]["description"].as_str().unwrap_or_default();
        assert!(d.contains("git status") && d.contains("git -c"), "elle nomme git status et écarte git -c : {d}");
    }

    /// **A listening node in a backend tool waits only on what its graph launches** (29 November 2026): it is a base
    /// node, like `WaitOutputNode`; a channel named in text — a handle of another tool or task — is refused at load.
    #[test]
    fn a_listening_node_in_a_backend_tool_refuses_a_channel_named_in_text() {
        let wired = [("ListenNode".to_string(), serde_json::json!({ "mode": "all" }))];
        validate_tool_policy("t", wired, &ToolPolicy::default(), None).expect("a listening node is a base node");
        let named = [("ListenNode".to_string(), serde_json::json!({ "channels": "#spawn-3" }))];
        let e = validate_tool_policy("t", named, &ToolPolicy::default(), None).expect_err("a channel in text");
        assert!(e.contains("canal en texte interdit dans un outil de backend"), "{e}");
    }

    /// **Decide se déclare** (M4, 7 novembre 2026) : sans `call_models`, un outil qui
    /// contient `Decide` est refusé au chargement, et le refus dit la ligne à ajouter ;
    /// avec, il passe. `Route` et `SplitSections` passent sans rien déclarer.
    #[test]
    fn decide_demande_call_models_et_le_refus_dit_la_ligne() {
        let types = || ["RhaiNode", "SplitSections", "Decide", "Route"].map(|t| (t.to_string(), serde_json::Value::Null));
        let e = validate_tool_policy("archive", types(), &ToolPolicy::default(), None).expect_err("Decide sans call_models");
        assert!(e.contains("Decide") && e.contains("\"policy\": {\"call_models\": true}"), "{e}");
        let avec = ToolPolicy { call_models: true, ..ToolPolicy::default() };
        validate_tool_policy("archive", types(), &avec, None).expect("Decide avec call_models");
        // LlmNode is allowed under call_models at run time; at load, validate_tool_policy refuses it
        // without its response_schema (backend_opening_tests, a_tool_llm_node_needs_its_schema_and_call_models).
        assert!(allowed_nodes(&avec).contains(&"LlmNode"), "LlmNode runs under call_models");
        assert!(!allowed_nodes(&ToolPolicy::default()).contains(&"LlmNode"), "and only under call_models");
        validate_tool_policy("t", ["Route", "SplitSections"].map(|t| (t.to_string(), serde_json::Value::Null)), &ToolPolicy::default(), None)
            .expect("Route et SplitSections sont de la base");
    }
    use super::*;

    fn config(source: WorkspaceSource, read_only: bool) -> WorkspaceConfig {
        WorkspaceConfig {
            source,
            root: "sources".into(),
            read_only,
            task_writes: false,
            git_init: false,
            git_identity: None,
            exclude: None,
            container_min_chars: None,
            variable_min_chars: None,
            commands: CommandGate::Off,
            commands_outside_tasks: false,
            writes_outside_tasks: false,
            launched_from: None,
            index_signals: std::collections::BTreeMap::new(),
            sandbox: SandboxConfig::default(),
            index: Some("code".into()),
            generated: Default::default(),
            index_exclude: Default::default(),
            imports: Default::default(),
            locks_via: Vec::new(),
            queries_via: None,
            scripts: Vec::new(),
            dans_une_tache: false,
        }
    }

    fn arbre() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let racine = dir.path().join("sources");
        std::fs::create_dir(&racine).unwrap();
        std::fs::write(racine.join("main.rs"), "fn main() {}\n").unwrap();
        std::fs::write(racine.join("lib.rs"), "pub fn f() {}\n").unwrap();
        dir
    }

    /// Un instantané se charge une fois et vit en mémoire : écrire dedans ne
    /// touche pas le disque.
    #[test]
    fn un_instantane_se_charge_et_le_disque_ne_bouge_pas() {
        let dir = arbre();
        let source =
            build_source(&config(WorkspaceSource::Snapshot, false), dir.path(), "essai").unwrap();
        assert_eq!(source.cursor(), "snapshot:backend:essai");
        assert_eq!(source.list().unwrap(), vec!["lib.rs", "main.rs"]);
        assert_eq!(source.read("main.rs").unwrap().unwrap(), "fn main() {}\n");
        source.write("main.rs", "fn main() { patché }\n").unwrap();
        assert!(
            std::fs::read_to_string(dir.path().join("sources/main.rs"))
                .unwrap()
                .contains("fn main() {}"),
            "le disque n'a pas bougé"
        );
    }

    /// L'arbre de travail écrit le disque ; en lecture seule, il refuse en
    /// nommant la source.
    #[test]
    fn l_arbre_de_travail_ecrit_et_la_lecture_seule_refuse() {
        let dir = arbre();
        let source =
            build_source(&config(WorkspaceSource::WorkingTree, false), dir.path(), "essai").unwrap();
        source.write("main.rs", "fn main() { écrit }\n").unwrap();
        assert!(std::fs::read_to_string(dir.path().join("sources/main.rs"))
            .unwrap()
            .contains("écrit"));

        let fige =
            build_source(&config(WorkspaceSource::WorkingTree, true), dir.path(), "essai").unwrap();
        let refus = fige.write("main.rs", "x").unwrap_err();
        assert!(refus.contains("read-only"), "{refus}");
        assert_eq!(fige.read("main.rs").unwrap().unwrap(), "fn main() { écrit }\n");
    }

    /// Une racine absente se refuse au chargement, en disant quoi donner.
    #[test]
    fn une_racine_absente_se_refuse_en_disant_quoi_faire() {
        let dir = tempfile::tempdir().unwrap();
        let erreur = match build_source(&config(WorkspaceSource::Snapshot, false), dir.path(), "essai") {
            Err(e) => e,
            Ok(_) => panic!("une racine absente doit se refuser"),
        };
        assert!(erreur.contains("n'existe pas"), "{erreur}");
        assert!(erreur.contains("relatif au manifeste"), "le refus dit quoi faire : {erreur}");
    }

    /// Git voit son worktree et les objets communs, pas les autres domaines.
    #[cfg(target_os = "linux")]
    #[test]
    fn le_bac_git_lit_le_diff_sans_ouvrir_les_voisins() {
        use crate::commande::{Atelier, Commande, Contexte, Garde, Mode};
        let d = tempfile::tempdir().unwrap();
        let principal = d.path().join("principal");
        let lie = d.path().join("lie avec espace");
        let voisin = d.path().join("voisin");
        std::fs::create_dir(&principal).unwrap();
        let git = |racine: &std::path::Path, args: &[&str]| {
            let o = std::process::Command::new("git").arg("-C").arg(racine).args(args).output().unwrap();
            assert!(o.status.success(), "git {args:?} : {}", String::from_utf8_lossy(&o.stderr));
        };
        git(&principal, &["init", "-q"]);
        std::fs::write(principal.join("fichier"), "avant\n").unwrap();
        git(&principal, &["add", "fichier"]);
        git(&principal, &["-c", "user.name=Fixture", "-c", "user.email=fixture@example.org", "commit", "-qm", "fixture"]);
        git(&principal, &["worktree", "add", "-qb", "lie", lie.to_str().unwrap()]);
        git(&principal, &["worktree", "add", "-qb", "voisin", voisin.to_str().unwrap()]);
        std::fs::write(lie.join("fichier"), "apres\n").unwrap();
        let bac = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal);
        // Ce témoin exige Landlock : un noyau qui ne peut confiner est rouge.
        bac.ruleset().expect("Landlock effectif");
        let atelier = Atelier::dans(&lie).avec_bac_a_sable(bac.clone());
        let garde = Garde::new(Mode::Approbation);
        let contexte = Contexte::default();
        let commande = Commande::new("git", ["diff", "--", "fichier"]);
        let sortie = crate::commande::executer(garde.autoriser(&commande, &contexte).unwrap(), &atelier).unwrap();
        assert!(sortie.a_reussi() && sortie.stdout.contains("-avant") && sortie.stdout.contains("+apres"), "{sortie:?}");
        let secret = principal.join("prive");
        std::fs::write(&secret, "hors domaine").unwrap();
        let voisin_admin = principal.join(".git/worktrees/voisin/HEAD");
        for chemin in [&secret, &voisin_admin] {
            let commande = Commande::new("cat", [chemin.to_str().unwrap()]);
            let sortie = crate::commande::executer(garde.autoriser(&commande, &contexte).unwrap(), &atelier).unwrap();
            assert!(!sortie.a_reussi(), "lecture interdite : {chemin:?}");
        }
        // Besides the tree, only what a commit of this worktree writes (the night of 21 Nov 2026):
        // its gitdir, objects/, its branch's ref folder and its log — never the common config nor
        // a neighbour's gitdir (checked by the kernel below).
        let commun = principal.join(".git").canonicalize().unwrap();
        let mut attendu = crate::commande::BacASable::autour(&lie).ecritures;
        attendu.extend([commun.join("worktrees/lie-avec-espace"), commun.join("objects"), commun.join("refs/heads"), commun.join("logs/refs/heads")]);
        assert_eq!(bac.ecritures, attendu);
        // Test du noyau seul : aucun accord de l'agent n'est simulé.
        use std::os::unix::process::CommandExt;
        for (destination, permis) in [(lie.join("copie"), true), (secret.clone(), false), (principal.join(".git/config"), false), (voisin_admin.clone(), false)] {
            let mut regle = Some(bac.ruleset().unwrap());
            let mut commande = std::process::Command::new("/bin/cp");
            commande.arg(lie.join("fichier")).arg(&destination);
            unsafe {
                commande.pre_exec(move || {
                    regle.take().ok_or_else(|| std::io::Error::other("ruleset déjà posé"))?
                        .restrict_self().map_err(|e| std::io::Error::other(e.to_string()))?;
                    Ok(())
                });
            }
            assert_eq!(commande.output().unwrap().status.success(), permis, "écriture {destination:?}");
        }
        // Une autre racine ne devient pas ce worktree par un simple gitfile.
        let faux = d.path().join("faux");
        std::fs::create_dir(&faux).unwrap();
        std::fs::copy(lie.join(".git"), faux.join(".git")).unwrap();
        let ferme = crate::commande::BacASable::autour(&faux);
        assert_eq!(avec_lecture_git(ferme.clone(), &faux, &principal).lectures, ferme.lectures);
        std::fs::remove_file(faux.join(".git")).unwrap();
        std::os::unix::fs::symlink(lie.join(".git"), faux.join(".git")).unwrap();
        assert_eq!(avec_lecture_git(ferme.clone(), &faux, &principal).lectures, ferme.lectures, "gitfile symbolique ne vaut pas inscription du worktree");
        let autre = d.path().join("autre");
        std::fs::create_dir(&autre).unwrap();
        git(&autre, &["init", "-q"]);
        assert_eq!(avec_lecture_git(ferme.clone(), &lie, &autre).lectures, ferme.lectures, "administration étrangère refusée");
        let ordinaire = avec_lecture_git(crate::commande::BacASable::autour(&principal), &principal, &principal);
        let atelier = Atelier::dans(&principal).avec_bac_a_sable(ordinaire);
        let commande = Commande::new("git", ["diff", "--", "fichier"]);
        assert!(crate::commande::executer(garde.autoriser(&commande, &contexte).unwrap(), &atelier).unwrap().a_reussi());
        let refs = principal.join(".git/refs");
        std::fs::rename(&refs, principal.join(".git/refs-gardees")).unwrap();
        let admin_voisin = principal.join(".git/worktrees/voisin");
        std::os::unix::fs::symlink(&admin_voisin, &refs).unwrap();
        let ferme = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal);
        assert!(!ferme.lectures.contains(&admin_voisin.canonicalize().unwrap()), "alias interne vers administration voisine refusé");
        let atelier = Atelier::dans(&lie).avec_bac_a_sable(ferme);
        let commande = Commande::new("cat", [voisin_admin.to_str().unwrap()]);
        assert!(!crate::commande::executer(garde.autoriser(&commande, &contexte).unwrap(), &atelier).unwrap().a_reussi(), "le noyau ferme aussi l'alias interne");
        std::fs::remove_file(&refs).unwrap();
        std::os::unix::fs::symlink(&autre, &refs).unwrap();
        let ferme = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal);
        assert!(!ferme.lectures.contains(&autre.canonicalize().unwrap()), "symlink sortant non accordé");
        let config = principal.join(".git/config");
        std::fs::rename(&config, principal.join(".git/config-gardee")).unwrap();
        std::os::unix::fs::symlink(&voisin_admin, &config).unwrap();
        let ferme = avec_lecture_git(crate::commande::BacASable::autour(&lie), &lie, &principal);
        assert!(!ferme.lectures.contains(&voisin_admin.canonicalize().unwrap()), "alias de fichier interne refusé");
        let explicite = crate::commande::BacASable::autour(&lie).avec_env("GIT_CONFIG_GLOBAL", "/configuration-declaree");
        let explicite = avec_lecture_git(explicite, &lie, &principal);
        assert_eq!(explicite.env.iter().find(|(k, _)| k == "GIT_CONFIG_GLOBAL").unwrap().1, "/configuration-declaree");
    }

    /// **A commit in the sandbox carries the host's identity, never a made-up one** (the night of
    /// 20 Nov 2026). Under the sandbox's `GIT_CONFIG_GLOBAL=/dev/null`, the commit takes the identity
    /// given by the host; one declared by the manifest wins.
    #[test]
    fn a_commit_in_the_sandbox_carries_the_hosts_identity() {
        let d = tempfile::tempdir().unwrap();
        let depot = d.path().join("depot");
        std::fs::create_dir_all(&depot).unwrap();
        let git = |env: &[(String, String)], args: &[&str]| {
            let mut c = std::process::Command::new("git");
            c.current_dir(&depot).env_clear().env("PATH", std::env::var_os("PATH").unwrap()).env("HOME", d.path());
            for (k, v) in env { c.env(k, v); }
            c.args(args).output().unwrap()
        };
        let hote = Some(("Hôte Témoin".to_string(), "hote@temoin.invalid".to_string()));
        let bac = avec_lecture_git(avec_l_identite(crate::commande::BacASable::autour(&depot), hote.clone()), &depot, &depot);
        assert!(git(&bac.env, &["init", "-q"]).status.success());
        let commit = git(&bac.env, &["commit", "-q", "--allow-empty", "-m", "premier"]);
        assert!(commit.status.success(), "the first commit finds an identity: {}", String::from_utf8_lossy(&commit.stderr));
        let auteur = String::from_utf8(git(&bac.env, &["log", "-1", "--format=%an <%ae> / %cn <%ce>"]).stdout).unwrap();
        assert_eq!(auteur.trim(), "Hôte Témoin <hote@temoin.invalid> / Hôte Témoin <hote@temoin.invalid>");
        // The manifest's declaration wins.
        let declare = crate::commande::BacASable::autour(&depot).avec_env("GIT_AUTHOR_EMAIL", "atelier@declare.invalid");
        let declare = avec_l_identite(declare, hote);
        assert_eq!(declare.env.iter().find(|(k, _)| k == "GIT_AUTHOR_EMAIL").unwrap().1, "atelier@declare.invalid");
        assert_eq!(declare.env.iter().find(|(k, _)| k == "GIT_COMMITTER_EMAIL").unwrap().1, "hote@temoin.invalid");
        // No identity on the host: nothing is set.
        assert!(!avec_l_identite(crate::commande::BacASable::autour(&depot), None).env.iter().any(|(k, _)| k.starts_with("GIT_AUTHOR") || k.starts_with("GIT_COMMITTER")));
    }

    /// La porte : `off` ne monte rien, les trois modes montent la Garde.
    #[test]
    fn la_porte_suit_la_cle_commands() {
        let mut c = config(WorkspaceSource::Snapshot, false);
        assert!(build_garde(&c).is_none(), "off = pas de service, run refuse tout");
        c.commands = CommandGate::Approval;
        assert!(build_garde(&c).is_some());
    }

    /// **Un crochet ne peut ni écrire, ni bloquer, ni lancer** — quelle que
    /// soit la politique déclarée.
    #[test]
    fn un_crochet_n_ecrit_pas_ne_bloque_pas_ne_lance_pas() {
        let tout = ToolPolicy { read_files: true, write_files: true, run_commands: true, call_models: true, attach_worktrees: true, declare_tables: true, network: true, ecran: None };
        let nodes = hook_nodes(&tout);
        for interdit in ["EntityRecordNode", "SnapshotFinishNode", "IndexNode", "WaitOutputNode", "RunCommandNode", "EditFileNode"] {
            assert!(!nodes.contains(&interdit), "{interdit} permis dans un crochet");
        }
        // La lecture déclarée passe : le balayage du « motif ailleurs ».
        assert!(nodes.contains(&"ScanFilesNode"));
        assert!(nodes.contains(&"SearchSourceNode"));
        // Sans déclaration, pas de lecture de fichiers.
        let base = ToolPolicy::default();
        assert!(!hook_nodes(&base).contains(&"ReadFileNode"));
    }

    /// **La surface cloud ne lance aucun processus.** Le manifeste réel :
    /// aucune politique d'outil n'ouvre `run_commands`, et la seule pièce du
    /// crate qui lance un processus — `RunCommandNode` — n'entre dans aucune
    /// liste de nœuds permise sans elle. (Demandé après la passe Gemini : un
    /// modèle fort contourne par là où un processus se lance.)
    #[test]
    fn la_surface_cloud_ne_lance_aucun_processus() {
        let manifest: serde_json::Value = serde_json::from_slice(
            &std::fs::read(
                std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("templates/backends/code/snapshot.json"),
            )
            .unwrap(),
        )
        .unwrap();
        for (nom, outil) in manifest["tools"].as_object().unwrap() {
            let run = outil
                .get("policy")
                .and_then(|p| p.get("run_commands"))
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            assert!(!run, "l'outil cloud `{nom}` ouvre run_commands");
            let policy = ToolPolicy {
                read_files: true,
                write_files: true,
                run_commands: run,
                call_models: false,
                attach_worktrees: false,
                declare_tables: false,
                network: false,
                ecran: None,
            };
            assert!(
                !allowed_nodes(&policy).contains(&"RunCommandNode"),
                "`{nom}` : RunCommandNode permis sans run_commands"
            );
        }
    }
}
