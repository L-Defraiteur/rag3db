//! Node registry: declarative schemas, factories, and central instantiation.
//!
//! - [`NodeSchema`] — declares ports, config params for a node type
//! - [`NodeFactory`] — creates `Box<dyn Node>` from name + JSON config
//! - [`NodeRegistry`] — maps node_type → factory, enables checkpoint/mermaid integration

use std::borrow::Cow;
use std::collections::HashMap;

use super::node::Node;
use super::port::PortDef;

// ─── ConfigParam ─────────────────────────────────────────────────────────────

/// Type of a configuration parameter.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConfigParamType {
    String,
    Int,
    Float,
    Bool,
    Json,
    /// A JSON array (30 November 2026): a graph parameter announced and checked as a list.
    List,
    /// Any JSON value (30 November 2026): a graph parameter announced without a type.
    Any,
}

/// D'où viennent les valeurs admises d'un paramètre de chaîne.
///
/// Un modèle ne peut pas inventer `HAS_SIGNALS` si le schéma ne le permet
/// pas : une liste close devient un `enum` JSON Schema, et une valeur hors
/// liste est refusée avant d'instancier quoi que ce soit, avec la liste dans
/// l'erreur. Le savoir est déclaré **par le nœud** qui consomme le
/// paramètre (`FetchRelatedNode` sait que `direction` vaut `Outgoing` ou
/// `Incoming`) ; une fiche de graphe-outil qui expose ce paramètre en
/// hérite par câblage — voir `GraphTool::bind`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choices {
    /// Une liste close, connue à l'écriture.
    Fixed(Vec<String>),
    /// Les cibles qu'accepte `Catalog::resolve_search_target` (`@targets`) —
    /// résolues contre le catalogue au moment où la fiche est rendue.
    Targets,
    /// Les relations déclarées dans le schéma du catalogue (`@relations`), et
    /// **ce que le nœud en fait** : la lire, l'écrire, ou les deux.
    ///
    /// Le sens n'a pas d'effet sur les valeurs admises ; il dit au chargement
    /// d'un manifeste quelles relations ses outils **écrivent** et ses
    /// réactions **lisent** — le huitième refus de `"reactions"` (une réaction
    /// qui remonte une relation qu'aucun outil n'écrit) se lit dessus, sans
    /// nommer un type de nœud en dur (relecture de rag3db-97, 11 octobre 2026).
    /// Une fiche qui déclare `%% choices: p = @relations` ne dit que les
    /// valeurs admises : son accès est vide, et c'est par câblage qu'un
    /// paramètre d'outil hérite de celui des nœuds qu'il alimente.
    Relations { access: RelationAccess },
    /// **Les valeurs distinctes d'un champ d'une entité** (`@values:Entité.champ`),
    /// relues contre le catalogue chaque fois que la fiche est rendue.
    ///
    /// C'est la liste close qui **grandit** : un genre de référence créé à
    /// l'instant paraît dans le schéma de l'appel suivant, sans mécanisme neuf.
    /// Générique exprès — rien ici ne nomme `RefType` : toute liste close qui
    /// vit dans une table devient disponible, ce qui est la règle du dépôt (une
    /// organisation nouvelle se décrit dans la déclaration, jamais en dur pour
    /// un cas).
    Values { entity: String, field: String },
}

/// **Ce qu'un nœud fait d'une relation qu'il nomme.** Un ensemble, pas un
/// choix : un paramètre d'outil câblé sur un nœud qui lit et sur un autre qui
/// écrit la même relation fait les deux, et l'union le dit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RelationAccess {
    pub read: bool,
    pub write: bool,
}

impl RelationAccess {
    pub const READ: Self = Self { read: true, write: false };
    pub const WRITE: Self = Self { read: false, write: true };

    pub fn union(self, other: Self) -> Self {
        Self { read: self.read || other.read, write: self.write || other.write }
    }
}

impl Choices {
    /// Les relations déclarées, lues par le nœud.
    pub fn relations_read() -> Self {
        Self::Relations { access: RelationAccess::READ }
    }

    /// Les relations déclarées, écrites par le nœud.
    pub fn relations_written() -> Self {
        Self::Relations { access: RelationAccess::WRITE }
    }

    pub fn fixed<S: Into<String>, I: IntoIterator<Item = S>>(values: I) -> Self {
        Self::Fixed(values.into_iter().map(Into::into).collect())
    }

    /// La forme qui s'écrit dans une fiche (`%% choices: p = …`).
    pub fn spec(&self) -> String {
        match self {
            Self::Fixed(values) => values.join(" | "),
            Self::Targets => "@targets".to_string(),
            Self::Relations { .. } => "@relations".to_string(),
            Self::Values { entity, field } => format!("@values:{entity}.{field}"),
        }
    }

    /// Les valeurs, résolues contre un catalogue quand il en faut un, et un
    /// complément de description (les relations avec leurs extrémités : un
    /// `enum` ne sait pas dire que `DEFINED_IN` va de `Scope` à `File`).
    ///
    /// `None` quand la source manque (pas de catalogue) ou qu'elle est vide
    /// (rien d'enregistré) : un `enum` vide interdirait tout, et une fiche
    /// rendue sans catalogue reste utilisable — juste moins contrainte.
    pub fn resolve(&self, catalog: Option<&crate::catalog::Catalog>) -> Option<(Vec<String>, Option<String>)> {
        match self {
            Self::Fixed(values) => Some((values.clone(), None)),
            Self::Targets => {
                let names = catalog?.search_target_names();
                (!names.is_empty()).then_some((names, None))
            }
            Self::Values { entity, field } => {
                // **Les deux noms entrent dans du Cypher** : ils viennent d'une
                // fiche, et une fiche peut avoir été écrite par un modèle. On
                // les vérifie avant, et un nom qui n'est pas un nom rend `None`
                // — la fiche reste utilisable, juste moins contrainte, ce qui
                // est déjà le contrat de cette fonction.
                let nom = |s: &str| {
                    !s.is_empty() && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
                };
                if !nom(entity) || !nom(field) {
                    return None;
                }
                let cat = catalog?;
                let q = cat
                    .dialect_arc()
                    .select(&rag3weaver_ir::Select::all(entity, vec![rag3weaver_ir::Column::Node(field.to_string())]))
                    .ok()?;
                let rows = cat.execute_raw(&q).ok()?.rows;
                let mut vues: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
                for l in &rows {
                    if let Some(v) = l.first().and_then(|v| v.as_str()) {
                        if !v.is_empty() {
                            vues.insert(v.to_string());
                        }
                    }
                }
                let values: Vec<String> = vues.into_iter().collect();
                (!values.is_empty()).then_some((values, None))
            }
            Self::Relations { .. } => {
                let rels = catalog?.relation_summaries();
                if rels.is_empty() {
                    return None;
                }
                let hint = format!(
                    "Relations du schéma : {}.",
                    rels.iter()
                        .map(|(name, from, to)| format!("{name} ({from}→{to})"))
                        .collect::<Vec<_>>()
                        .join(", ")
                );
                Some((rels.into_iter().map(|(name, _, _)| name).collect(), Some(hint)))
            }
        }
    }
}

/// Describes a configuration parameter accepted by a node factory.
#[derive(Debug, Clone)]
pub struct ConfigParam {
    pub name: Cow<'static, str>,
    pub param_type: ConfigParamType,
    pub required: bool,
    pub default: Option<serde_json::Value>,
    pub description: Cow<'static, str>,
    /// Valeurs admises d'un paramètre `String` — `enum` dans le schéma,
    /// refus avant instanciation. `None` : chaîne libre.
    pub choices: Option<Choices>,
    /// Sous-schéma d'un paramètre `Json` — sans lui, un objet libre, ce qui
    /// est justement le cas où un décodage contraint ne borne plus rien.
    pub json_schema: Option<serde_json::Value>,
}

/// Refuse, au point central d'instanciation, une valeur hors d'une liste
/// close : une fabrique de base qui retombe silencieusement sur son défaut
/// (`direction` inconnue → `Outgoing`) ne doit pas masquer une faute de
/// frappe. Les listes du catalogue (`@targets`, `@relations`) demandent le
/// catalogue et se vérifient à la fiche.
pub fn check_fixed_choices(params: &[ConfigParam], config: &serde_json::Value) -> Result<(), String> {
    for p in params {
        let Some(Choices::Fixed(values)) = &p.choices else { continue };
        let Some(value) = config.get(&*p.name).and_then(|v| v.as_str()) else { continue };
        if !values.iter().any(|v| v == value) {
            return Err(format!(
                "'{}' : '{value}' n'est pas une valeur admise ; admises : {}",
                p.name,
                values.join(", ")
            ));
        }
    }
    Ok(())
}

// ─── NodeSchema ──────────────────────────────────────────────────────────────

/// Declarative schema for a node type: ports + config params.
///
/// Used for introspection, validation, Mermaid graph rendering, and documentation.
#[derive(Debug, Clone)]
pub struct NodeSchema {
    pub node_type: Cow<'static, str>,
    pub description: Cow<'static, str>,
    pub inputs: Vec<PortDef>,
    pub outputs: Vec<PortDef>,
    pub config_params: Vec<ConfigParam>,
}

// ─── NodeFactory ─────────────────────────────────────────────────────────────

/// Abstract factory for creating node instances from JSON config.
///
/// Heavy dependencies (DbConnection, Catalog, Embedder) are NOT passed at
/// creation time — they are resolved at execution time via `ctx.service()`.
pub trait NodeFactory: Send + Sync {
    /// Create a node instance.
    ///
    /// - `name` — unique instance name (e.g. "primary_search", "fetch_related_0")
    /// - `config` — JSON configuration (e.g. `{"relation": "HAS_FILE", "limit": 10}`)
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String>;

    /// Node type identifier (must match `Node::node_type()`). Emprunté à la
    /// fabrique : un type déclaré (sous-graphe, nœud scripté) possède son nom.
    fn node_type(&self) -> &str;

    /// Declarative schema for this node type.
    fn schema(&self) -> NodeSchema;

    /// Le schéma **d'une configuration** : pour un type dont les ports en
    /// dépendent (les sorties d'un `Route` sont ses routes). Au défaut,
    /// [`Self::schema`] — les ports de presque tous les types sont fixes.
    fn schema_for(&self, _config: &serde_json::Value) -> NodeSchema {
        self.schema()
    }

    /// **The ports of this node are deduced from its wiring** (29 November 2026, `ListenNode`): the wiring pass
    /// ([`crate::dataflow::wiring::wire`]) gives it, before the graph is checked and built, one source per edge into
    /// its input `channels`, under [`crate::dataflow::wiring::WIRED_KEY`] in its configuration.
    fn wired(&self) -> bool {
        false
    }

    /// **The type of the result an asynchronous node's handle stands for** (a `SpawnNode`'s launched node), for the
    /// port a waiting node deduces from it; `None` for a node whose output is its result.
    fn result_type(&self, _config: &serde_json::Value, _registry: &NodeRegistry) -> Option<super::port::PortType> {
        None
    }

    /// **Le nœud lit, et rien d'autre** (L6) : un graphe dont tous les nœuds
    /// le disent lit dans un instantané de lecture, toutes ses requêtes sur le
    /// même état. Faux au défaut : un nœud qui écrit, ou lance un run en fond,
    /// ne le pose pas — un oubli ne fait que perdre l'instantané, jamais lire
    /// faux. La configuration compte : `EntityRecordNode` lit sous
    /// `action='get'` et écrit sous `action='put'`.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        false
    }

    /// **What the node does when its graph is played dry** (brick 10b, 30 November 2026). The default is prudent: a
    /// node that only reads is played, any other stands in as an effect not declared, so a forgotten node never acts
    /// in a dry run. A node that computes says [`DryRun::Play`], one that calls a model [`DryRun::Model`], one with an
    /// effect outside [`DryRun::Effect`].
    fn dry_run(&self, config: &serde_json::Value) -> DryRun {
        if self.snapshot_safe(config) {
            DryRun::Play
        } else {
            DryRun::Undeclared
        }
    }
}

/// What a node does when its graph is played dry ([`NodeFactory::dry_run`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DryRun {
    /// It only reads or computes: played.
    Play,
    /// It calls a model: played under the task's budget, stood in for under `models: false`.
    Model,
    /// It has an effect outside — a write, a command, a network call, a question to a human: stood in for, saying
    /// what it would have done.
    Effect(&'static str),
    /// It declares nothing and does not only read: stood in for, as an effect not declared.
    Undeclared,
}

// ─── NodeRegistry ────────────────────────────────────────────────────────────

/// Central registry mapping node_type → factory.
///
/// Used by checkpoint restore, Mermaid parser, and graph builder helpers.
pub struct NodeRegistry {
    factories: HashMap<String, Box<dyn NodeFactory>>,
}

/// Les ports **déclarés** d'un type de nœud, lus là où ils le sont : le
/// schéma de sa fabrique.
///
/// Existe pour qu'il n'y ait qu'un seul rédacteur. Il y avait deux
/// écritures des mêmes ports — le schéma, que lit la composition de
/// graphes, et `Node::inputs`/`outputs`, que lit le montage d'un graphe
/// plat — et elles avaient dérivé : le port `meta` de `BM25SearchNode` et
/// de `RenderResultsNode` existait sur le nœud et manquait au schéma, donc
/// l'outil `search`, qui **compose**, ne le voyait pas.
///
/// Le schéma reste la source parce qu'il est le seul disponible **avant**
/// d'avoir une instance : le sondeur de `GraphNodeFactory::templated` lit
/// des schémas de type sur une définition où les `$param` peuvent encore
/// traîner (voir `graph_node.rs`).
pub fn ports_declares(factory: &dyn NodeFactory) -> (Vec<PortDef>, Vec<PortDef>) {
    let s = factory.schema();
    (s.inputs, s.outputs)
}

impl NodeRegistry {
    pub fn new() -> Self {
        Self {
            factories: HashMap::new(),
        }
    }

    /// Register a factory. Keyed by `factory.node_type()`.
    pub fn register(&mut self, factory: Box<dyn NodeFactory>) {
        self.factories.insert(factory.node_type().to_string(), factory);
    }

    /// Create a node instance from type, name, and config.
    pub fn create(
        &self,
        node_type: &str,
        name: &str,
        config: &serde_json::Value,
    ) -> Result<Box<dyn Node>, String> {
        let factory = self
            .factories
            .get(node_type)
            .ok_or_else(|| format!("unknown node type: {node_type}"))?;
        check_fixed_choices(&factory.schema().config_params, config)
            .map_err(|e| format!("{node_type} '{name}': {e}"))?;
        factory.create(name, config)
    }

    /// Get the schema for a registered node type.
    pub fn schema(&self, node_type: &str) -> Option<NodeSchema> {
        self.factories.get(node_type).map(|f| f.schema())
    }

    /// Le schéma d'un type **sous une configuration** (voir
    /// [`NodeFactory::schema_for`]).
    pub fn schema_for(&self, node_type: &str, config: &serde_json::Value) -> Option<NodeSchema> {
        self.factories.get(node_type).map(|f| f.schema_for(config))
    }

    /// Whether the ports of `node_type` are deduced from its wiring ([`NodeFactory::wired`]).
    pub fn wired(&self, node_type: &str) -> bool {
        self.factories.get(node_type).is_some_and(|f| f.wired())
    }

    /// The type of the result a node's handle stands for ([`NodeFactory::result_type`]).
    pub fn result_type(&self, node_type: &str, config: &serde_json::Value) -> Option<super::port::PortType> {
        self.factories.get(node_type).and_then(|f| f.result_type(config, self))
    }

    /// List all registered node types.
    /// Tous les nœuds de `def` lisent seulement ([`NodeFactory::snapshot_safe`]) :
    /// le graphe peut lire dans un instantané. Un type inconnu dit non.
    pub fn snapshot_safe(&self, def: &crate::dataflow::checkpoint::GraphDefinition) -> bool {
        !def.nodes.is_empty()
            && def.nodes.iter().all(|n| self.factories.get(&n.node_type).is_some_and(|f| f.snapshot_safe(&n.config)))
    }

    pub fn types(&self) -> Vec<&str> {
        self.factories.keys().map(String::as_str).collect()
    }

    /// Check if a node type is registered.
    /// What a node of `node_type` does when played dry; `None` for an unknown type.
    pub fn dry_run(&self, node_type: &str, config: &serde_json::Value) -> Option<DryRun> {
        self.factories.get(node_type).map(|f| f.dry_run(config))
    }

    pub fn has(&self, node_type: &str) -> bool {
        self.factories.contains_key(node_type)
    }
}

// ─── simple_factory! macro ───────────────────────────────────────────────────

/// Generates a trivial NodeFactory for nodes whose constructor is `Type::new()` (no config).
///
/// Usage:
/// ```ignore
/// simple_factory!(ComposeNodeFactory, ComposeNode, "ComposeNode",
///     "Attaches fetched children to root results",
///     &[PortDef::value("results", PortType::Results, true),
///       PortDef::value("children", PortType::Children, false)],
///     &[PortDef::value("results", PortType::Results, false)],
/// );
/// ```
#[macro_export]
macro_rules! simple_factory {
    ($factory:ident, $node:ty, $type_name:expr, $desc:expr, $inputs:expr, $outputs:expr $(, $lecture:ident)? $(,)?) => {
        pub struct $factory;

        impl $crate::dataflow::node_registry::NodeFactory for $factory {
            fn create(
                &self,
                _name: &str,
                _config: &serde_json::Value,
            ) -> Result<Box<dyn $crate::dataflow::node::Node>, String> {
                Ok(Box::new(<$node>::new()))
            }

            fn node_type(&self) -> &'static str {
                $type_name
            }

            // `lecture` en dernier argument : le nœud ne fait que lire (L6).
            $(
                fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
                    let _ = stringify!($lecture);
                    true
                }
            )?

            fn schema(&self) -> $crate::dataflow::node_registry::NodeSchema {
                $crate::dataflow::node_registry::NodeSchema {
                    node_type: ($type_name).into(),
                    description: ($desc).into(),
                    inputs: $inputs.to_vec(),
                    outputs: $outputs.to_vec(),
                    config_params: vec![],
                }
            }
        }
    };
}

/// Like `simple_factory!` but for nodes whose constructor is `Type::new(name: &str)`.
#[macro_export]
macro_rules! named_factory {
    ($factory:ident, $node:ty, $type_name:expr, $desc:expr, $inputs:expr, $outputs:expr $(, $lecture:ident)? $(,)?) => {
        pub struct $factory;

        impl $crate::dataflow::node_registry::NodeFactory for $factory {
            fn create(
                &self,
                name: &str,
                _config: &serde_json::Value,
            ) -> Result<Box<dyn $crate::dataflow::node::Node>, String> {
                Ok(Box::new(<$node>::new(name)))
            }

            fn node_type(&self) -> &'static str {
                $type_name
            }

            // `lecture` en dernier argument : le nœud ne fait que lire (L6).
            $(
                fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
                    let _ = stringify!($lecture);
                    true
                }
            )?

            fn schema(&self) -> $crate::dataflow::node_registry::NodeSchema {
                $crate::dataflow::node_registry::NodeSchema {
                    node_type: ($type_name).into(),
                    description: ($desc).into(),
                    inputs: $inputs.to_vec(),
                    outputs: $outputs.to_vec(),
                    config_params: vec![],
                }
            }
        }
    };
}

// ─── Tests ───────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::port::{PortDef, PortType, PortValue};
    use super::super::node::NodeContext;

    // ── Fake node for testing ────────────────────────────────────────

    struct FakeNode {
        node_name: String,
        #[allow(dead_code)] // présent pour la désérialisation, pas relu
        value: i64,
    }

    impl FakeNode {
        fn new() -> Self {
            Self { node_name: "fake".into(), value: 0 }
        }
    }

    
    impl Node for FakeNode {
        fn name(&self) -> &str { &self.node_name }
        fn inputs(&self) -> Vec<PortDef> { vec![] }
        fn outputs(&self) -> Vec<PortDef> {
            vec![PortDef::value("out", PortType::Empty, false)]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            ctx.set_output("out", PortValue::Trigger);
            Ok(())
        }
        fn node_type(&self) -> &'static str { "FakeNode" }
    }

    // ── Fake factory ─────────────────────────────────────────────────

    struct FakeNodeFactory;

    impl NodeFactory for FakeNodeFactory {
        fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
            let value = config.get("value").and_then(|v| v.as_i64()).unwrap_or(0);
            Ok(Box::new(FakeNode { node_name: name.into(), value }))
        }
        fn node_type(&self) -> &'static str { "FakeNode" }
        fn schema(&self) -> NodeSchema {
            NodeSchema {
                node_type: "FakeNode".into(),
                description: "A fake node for testing".into(),
                inputs: vec![],
                outputs: vec![PortDef::value("out", PortType::Empty, false)],
                config_params: vec![ConfigParam {
                    name: "value".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(0)),
                    description: "A fake value".into(),
                    choices: None,
                    json_schema: None,
                }],
            }
        }
    }

    // ── Tests ────────────────────────────────────────────────────────

    #[test]
    fn registry_create_node() {
        let mut registry = NodeRegistry::new();
        registry.register(Box::new(FakeNodeFactory));

        let node = registry.create("FakeNode", "my_fake", &serde_json::json!({"value": 42})).unwrap();
        assert_eq!(node.name(), "my_fake");
        assert_eq!(node.node_type(), "FakeNode");
    }

    #[test]
    fn registry_unknown_type_errors() {
        let registry = NodeRegistry::new();
        let result = registry.create("Nonexistent", "n", &serde_json::json!({}));
        match result {
            Err(e) => assert!(e.contains("unknown node type")),
            Ok(_) => panic!("expected error"),
        }
    }

    #[test]
    fn registry_schema() {
        let mut registry = NodeRegistry::new();
        registry.register(Box::new(FakeNodeFactory));

        let schema = registry.schema("FakeNode").unwrap();
        assert_eq!(schema.node_type, "FakeNode");
        assert_eq!(schema.outputs.len(), 1);
        assert_eq!(schema.config_params.len(), 1);
        assert_eq!(schema.config_params[0].name, "value");
    }

    #[test]
    fn registry_types_and_has() {
        let mut registry = NodeRegistry::new();
        assert!(!registry.has("FakeNode"));
        assert!(registry.types().is_empty());

        registry.register(Box::new(FakeNodeFactory));
        assert!(registry.has("FakeNode"));
        assert_eq!(registry.types(), vec!["FakeNode"]);
    }

    #[test]
    fn schema_no_type_returns_none() {
        let registry = NodeRegistry::new();
        assert!(registry.schema("Unknown").is_none());
    }

    // ── Macro tests ──────────────────────────────────────────────────

    simple_factory!(
        SimpleFakeFactory,
        FakeNode,
        "SimpleFake",
        "Simple fake node",
        &[],
        &[PortDef::value("out", PortType::Empty, false)],
    );

    #[test]
    fn simple_factory_macro_works() {
        let factory = SimpleFakeFactory;
        assert_eq!(factory.node_type(), "SimpleFake");
        let node = factory.create("test", &serde_json::json!({})).unwrap();
        assert_eq!(node.node_type(), "FakeNode");

        let schema = factory.schema();
        assert_eq!(schema.node_type, "SimpleFake");
        assert!(schema.config_params.is_empty());
        assert_eq!(schema.outputs.len(), 1);
    }
}
