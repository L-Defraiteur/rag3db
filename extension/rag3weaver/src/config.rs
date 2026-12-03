//! Catalog configuration structures.
//!
//! All structs support both camelCase and snake_case JSON keys for compatibility
//! with the TypeScript counterpart. Defaults are provided via `#[serde(default)]`.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

// ─── Field Types ─────────────────────────────────────────────────────────────

/// Le type déclaré d'un champ vit dans `rag3weaver-ir`.
pub use rag3weaver_ir::{validate_payload_type, FieldType};

// ─── Field Definition ────────────────────────────────────────────────────────

/// Definition of a single field within an entity.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FieldDef {
    #[serde(default, rename = "type", alias = "field_type", alias = "fieldType")]
    pub field_type: FieldType,

    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<u8>,

    #[serde(default, alias = "title_for")]
    pub title_for: Option<String>,

    #[serde(
        default,
        alias = "content_for",
        deserialize_with = "deserialize_string_or_vec"
    )]
    pub content_for: Option<Vec<String>>,

    /// **Accepté mais non appliqué** (vérifié le 25 août 2026) : aucun chemin
    /// de recherche ne lit ce champ — lucivy n'a pas de pondération par
    /// champ. Conservé pour la compatibilité des configs existantes.
    #[serde(default)]
    pub boost: Option<f64>,

    #[serde(default, rename = "default", alias = "default_value")]
    pub default_value: Option<serde_json::Value>,
}

impl FieldDef {
    pub fn money_spec(&self) -> Result<Option<crate::money::MoneyField>, String> {
        crate::money::MoneyField::from_declaration(&self.field_type, self.currency.as_deref(), self.scale)
    }

    pub fn normalize(&self, value: &serde_json::Value) -> Result<rag3weaver_ir::Value, String> {
        match self.money_spec()? {
            Some(spec) => spec.normalize(value),
            None => rag3weaver_ir::normalize(&self.field_type, value),
        }
    }
    /// A field is chunked if it is content for at least one knowledge base.
    pub fn is_chunked(&self) -> bool {
        self.content_for.is_some()
    }
}

fn deserialize_string_or_vec<'de, D>(deserializer: D) -> Result<Option<Vec<String>>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de;

    struct StringOrVec;

    impl<'de> de::Visitor<'de> for StringOrVec {
        type Value = Option<Vec<String>>;

        fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
            f.write_str("null, a string, or a list of strings")
        }

        fn visit_none<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_unit<E: de::Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_str<E: de::Error>(self, v: &str) -> Result<Self::Value, E> {
            Ok(Some(vec![v.to_owned()]))
        }

        fn visit_string<E: de::Error>(self, v: String) -> Result<Self::Value, E> {
            Ok(Some(vec![v]))
        }

        fn visit_seq<A: de::SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
            let mut v = Vec::new();
            while let Some(s) = seq.next_element::<String>()? {
                v.push(s);
            }
            Ok(Some(v))
        }
    }

    deserializer.deserialize_any(StringOrVec)
}

// ─── Entity Definition ──────────────────────────────────────────────────────

/// Definition of an entity type in the catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EntityDef {
    #[serde(default)]
    pub fields: HashMap<String, FieldDef>,

    #[serde(default)]
    pub hashsafe: Option<Vec<String>>,

    /// L'entité racine, si celle-ci est dérivée ([`DerivedConfig`]) : la
    /// table reçoit alors `_source_entity`, `_source_uuid`, `_render_hash`,
    /// et la relation `{Entité}_DERIVED_FROM` vers la racine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derived_from: Option<String>,
}

// ─── Relation Definition ────────────────────────────────────────────────────

/// Definition of a relation type between entities.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RelationDef {
    pub from: String,
    pub to: String,

    #[serde(default)]
    pub properties: Option<HashMap<String, FieldDef>>,

    /// **The identity of a link, beyond its pair** (21 November 2026, the keyed links): the names of the properties
    /// that tell apart several links between the same two nodes. Empty — the default, and every relation before this
    /// field — a link is its pair, and a second write of the pair updates the first. With a key, a link is its pair and
    /// the values of these properties: the occurrences of a name (one link per site, its bytes as key), the calls of a
    /// function, the citations of a source. Every key is a declared property. Left out of the JSON when empty, so a
    /// base written before reads the same.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub key: Vec<String>,
}

// ─── Search & KB Config ─────────────────────────────────────────────────────


/// Chunking strategy.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ChunkStrategy {
    Semantic,
    Fixed,
    Sentence,
    /// **Par lignes**, pour du code : jusqu'à `max_lines` lignes ou `max_size`
    /// caractères par chunk, jamais coupé au milieu d'une ligne, et
    /// `overlap_lines` lignes de recouvrement **seulement** quand le texte
    /// dépasse. Un texte qui tient est un seul chunk, tel quel. C'est la
    /// découpe de ragforge (30 lignes, 1 500 caractères, 5 de recouvrement),
    /// reprise le 6 septembre 2026 pour les scopes.
    Lines,
    /// Markdown-aware splitting (respects headers, code blocks, lists).
    Markdown,
}

impl Default for ChunkStrategy {
    fn default() -> Self {
        Self::Semantic
    }
}

/// Chunking configuration for a knowledge base.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ChunkingConfig {
    #[serde(alias = "max_size")]
    pub max_size: usize,

    pub overlap: usize,

    pub strategy: ChunkStrategy,

    #[serde(alias = "fulltext_on_chunks")]
    pub fulltext_on_chunks: bool,

    /// Maximum chars reserved for the title prefix in embed_text.
    /// Title is truncated to this limit before being prepended to chunk text.
    /// The effective chunk max_size is reduced by this amount + separator length.
    /// Set to 0 to disable title prefix in embeddings.
    #[serde(default = "default_title_max_chars", alias = "title_max_chars")]
    pub title_max_chars: usize,

    /// Stratégie `Lines` : lignes par chunk, au plus. 0 = pas de borne.
    #[serde(alias = "max_lines")]
    pub max_lines: usize,

    /// Stratégie `Lines` : lignes partagées entre deux chunks voisins, quand
    /// le texte dépasse.
    #[serde(alias = "overlap_lines")]
    pub overlap_lines: usize,

    /// **The rules of the rows that are not search candidates** (2.12; a short `variable`, 20 November 2026): none
    /// when empty. Each rule is whole — its types, its threshold, what it takes out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub not_candidate: Vec<NotCandidate>,

    /// `Lines`: **the bound of a whole chunk**, core and context, in bytes — the window of the base's smallest
    /// embedder (ticket of embarquement, 20 November 2026). None: `max_size` bounds the core and each side.
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "max_chunk_size")]
    pub max_chunk_size: Option<usize>,

    /// `Lines`: **the bound of a whole chunk in tokens**, counted by the tokenizer of the base's smallest embedder.
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "token_bound")]
    pub token_bound: Option<crate::tokens::TokenBound>,
}

/// **A row that is not a search candidate** (2.12, c7's rule of 19 November 2026): a row whose `type_field` is one
/// of `types` and whose `text_fields` together hold fewer than `min_chars` characters gets neither chunks (so no
/// vectors owed) nor a full-text document. The row itself stays, with its edges. For code: a folded `namespace` or
/// `module` that carries only its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct NotCandidate {
    /// **The rule's name**: the key of its threshold in the base (`not_candidate_min_chars:<entity>:<name>`; the
    /// unnamed rule keeps 2.12's key, `not_candidate_min_chars:<entity>`, already noted on the bases).
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// **What the rule takes out**: the chunks and the full-text document (a folded container), or the chunks only
    /// (a short `variable`: its vector would win on 18 characters, its name must stay findable).
    #[serde(default)]
    pub takes_out: TakesOut,
    /// **The rule holds for leaves only, when given**: a row is a leaf when this field does not hold `fold_mark` —
    /// the mark a parent writes in its content in place of each child it folds (`own_texts`: « … »). With `types`
    /// empty, the rule holds for every leaf, by size, whatever its type (Lucie, 20 November 2026: « par taille, pas
    /// par type »). A leaf that holds the mark literally keeps its vector: the safe side.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub leaf_field: Option<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub fold_mark: String,
    pub type_field: String,
    pub types: Vec<String>,
    pub text_fields: Vec<String>,
    pub min_chars: usize,
    /// **What a container carries of its own is measured without its pure structure** (c7, 19 November 2026): in
    /// `structure_field`, the lines that are only structure in the row's language (`language_field`) are not
    /// counted. A namespace of forward declarations and folded inner namespaces carries nothing of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub structure_field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language_field: Option<String>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub structure: std::collections::BTreeMap<String, Vec<StructureLine>>,
}

/// **What a rule of non-candidates takes out of a row** (20 November 2026).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TakesOut {
    /// The chunks only, hence the vectors: the full-text document stays.
    Chunks,
    /// The chunks and the full-text document (2.12's folded containers).
    #[default]
    ChunksAndFullText,
}

impl NotCandidate {
    /// Whether the rule takes the full-text document out too.
    pub fn takes_full_text(&self) -> bool {
        self.takes_out == TakesOut::ChunksAndFullText
    }

    /// The key of the rule's threshold in the base's meta.
    pub fn threshold_key(&self, entity: &str) -> String {
        if self.name.is_empty() { format!("not_candidate_min_chars:{entity}") } else { format!("not_candidate_min_chars:{entity}:{}", self.name) }
    }

    /// The fields the rule reads: its type, its text fields, its structure and language fields.
    pub fn fields_read(&self) -> Vec<&str> {
        let mut v: Vec<&str> = std::iter::once(self.type_field.as_str())
            .chain(self.leaf_field.as_deref())
            .chain(self.text_fields.iter().map(String::as_str))
            .chain(self.structure_field.as_deref())
            .chain(self.language_field.as_deref())
            .collect();
        v.sort_unstable();
        v.dedup();
        v
    }
}

impl ChunkingConfig {
    /// **Whether a row gets no chunk**: one of the rules sets it aside.
    pub fn excludes_chunks(&self, data: &std::collections::BTreeMap<String, crate::connection::CypherValue>) -> bool {
        self.not_candidate.iter().any(|r| r.excludes(data))
    }

    /// **Whether a row gets no full-text document**: one of the rules that take the full text out sets it aside.
    pub fn excludes_full_text(&self, data: &std::collections::BTreeMap<String, crate::connection::CypherValue>) -> bool {
        self.not_candidate.iter().any(|r| r.takes_full_text() && r.excludes(data))
    }

    /// [`Self::excludes_full_text`], on string values.
    pub fn excludes_full_text_values(&self, values: &[(String, String)]) -> bool {
        self.not_candidate.iter().any(|r| r.takes_full_text() && r.excludes_values(values))
    }

    /// The rules that take the full-text document out.
    pub fn full_text_rules(&self) -> Vec<NotCandidate> {
        self.not_candidate.iter().filter(|r| r.takes_full_text()).cloned().collect()
    }
}

/// **A line of pure structure** in a language, declared rather than written as a regular expression.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind")]
pub enum StructureLine {
    /// Braces (and a semicolon) alone, a trailing `//` comment allowed: `}`, `};`, `} // namespace x`.
    BraceOnly,
    /// The opening of a container by its keyword, after visibility words (`pub`, `pub(crate)`, `inline`,
    /// `export`): `namespace x {`, `namespace x { … }`, `namespace x { …`, `mod x;`, `pub mod x {`.
    Opening { keyword: String },
    /// A declaration without a body, by one of its keywords: `class X;`, `struct X;`, `enum class X;`.
    ForwardDeclaration { keywords: Vec<String> },
}

impl StructureLine {
    /// Whether this line (already without its trailing `//` comment, trimmed) is this kind of structure.
    pub fn matches(&self, line: &str) -> bool {
        match self {
            StructureLine::BraceOnly => !line.is_empty() && line.chars().all(|c| matches!(c, '{' | '}' | ';' | ' ')),
            StructureLine::Opening { keyword } => {
                let mut reste = line;
                loop {
                    let avant = reste;
                    for v in ["pub(crate) ", "pub(super) ", "pub ", "inline ", "export "] {
                        reste = reste.strip_prefix(v).unwrap_or(reste);
                    }
                    if reste == avant {
                        break;
                    }
                }
                let Some(apres) = reste.strip_prefix(keyword.as_str()).filter(|a| a.starts_with(' ') || a.starts_with('{')) else { return false };
                let apres = apres.trim_end();
                // Open (`{`), declared (`;`), or folded: `{ … }`, and `{ …` when the fold keeps no closing brace.
                apres.ends_with('{') || apres.ends_with(';') || (apres.contains('{') && apres.contains('…') && (apres.ends_with('}') || apres.ends_with('…')))
            }
            StructureLine::ForwardDeclaration { keywords } => {
                line.ends_with(';')
                    && !line.contains(|c| matches!(c, '(' | '{' | '='))
                    && keywords.iter().any(|k| line.strip_prefix(k.as_str()).is_some_and(|a| a.starts_with(' ')))
            }
        }
    }
}

impl NotCandidate {
    /// [`Self::excludes`] on the text values a full-text write holds (`(field, value)` pairs).
    pub fn excludes_values(&self, values: &[(String, String)]) -> bool {
        let data: std::collections::BTreeMap<String, crate::connection::CypherValue> =
            values.iter().map(|(k, v)| (k.clone(), crate::connection::CypherValue::String(v.clone()))).collect();
        self.excludes(&data)
    }

    /// Whether the row of these fields is set aside.
    pub fn excludes(&self, data: &std::collections::BTreeMap<String, crate::connection::CypherValue>) -> bool {
        let du_type = self.types.is_empty() || data.get(&self.type_field).and_then(|v| v.as_str()).is_some_and(|t| self.types.iter().any(|x| x == t));
        let feuille = self.leaf_field.as_ref().is_none_or(|f| !data.get(f).and_then(|v| v.as_str()).is_some_and(|s| s.contains(self.fold_mark.as_str())));
        du_type && feuille && self.own_chars(data) < self.min_chars
    }

    /// **What the row carries of its own**, in characters: its text fields, the lines of pure structure of its
    /// language taken out of `structure_field`.
    pub fn own_chars(&self, data: &std::collections::BTreeMap<String, crate::connection::CypherValue>) -> usize {
        let langue = self.language_field.as_ref().and_then(|f| data.get(f)).and_then(|v| v.as_str()).unwrap_or("");
        let structure = self.structure.get(langue).filter(|s| !s.is_empty());
        let texte = |f: &str| {
            let Some(s) = data.get(f).and_then(|v| v.as_str()) else { return 0 };
            match structure.filter(|_| self.structure_field.as_deref() == Some(f)) {
                // What remains once the lines of pure structure are taken out.
                Some(lignes) => s
                    .lines()
                    .map(|l| l.split_once("//").map_or(l, |(avant, _)| avant).trim())
                    .filter(|l| !lignes.iter().any(|k| k.matches(l)))
                    .map(|l| l.chars().count())
                    .sum(),
                None => s.chars().count(),
            }
        };
        self.text_fields.iter().map(|f| texte(f)).sum::<usize>()
    }
}

fn default_title_max_chars() -> usize { 256 }

impl ChunkingConfig {
    /// Combien de chunks pour un contenu de `chars` caractères.
    ///
    /// Le titre est préfixé à chaque chunk pour l'embedding, donc il mange
    /// autant de place utile — c'est la partie qu'on oublie en estimant à la
    /// main, et elle compte : 256 caractères sur 1 500, c'est un sixième.
    ///
    /// Un contenu vide fait **un** chunk, pas zéro : la ligne existe.
    pub fn chunks_for(&self, chars: usize) -> usize {
        let effective = self.max_size.saturating_sub(self.title_max_chars).max(1);
        if chars <= effective {
            return 1;
        }
        // Chaque chunk suivant ne gagne que ce que le recouvrement ne reprend
        // pas. Un recouvrement >= à la taille utile n'avancerait jamais : on
        // le borne, sinon l'estimation partirait à l'infini au lieu de dire
        // que la configuration est absurde.
        let step = effective.saturating_sub(self.overlap).max(1);
        1 + (chars - effective).div_ceil(step)
    }
}

impl Default for ChunkingConfig {
    fn default() -> Self {
        Self {
            max_size: 1500,
            overlap: 200,
            strategy: ChunkStrategy::Semantic,
            fulltext_on_chunks: true,
            title_max_chars: default_title_max_chars(),
            max_lines: 30,
            overlap_lines: 5,
            not_candidate: Vec::new(),
            max_chunk_size: None,
            token_bound: None,
        }
    }
}

/// Knowledge base configuration.
///
/// JSON examples:
/// - `{ "signals": ["bm25", "vector", "sparse"] }`
/// - `{ "signals": ["bm25", "vector"], "signalConfigs": { "bm25": { "weight": 0.3, "role": "boost" } } }`
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KBConfig {
    /// Active search signals: `["bm25", "vector", "sparse"]`.
    pub signals: crate::search::SearchSignals,

    /// Per-signal config (weights, roles, boost types).
    /// Each value is a number (= weight) or an object (full config).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal_configs: Option<HashMap<String, crate::search::SignalConfig>>,

    /// Fusion strategy for "fuse" signals (default: rrf).
    #[serde(default)]
    pub fusion_strategy: crate::search::FusionStrategy,

    /// RRF k parameter (default: 60.0).
    #[serde(default = "default_rrf_k")]
    pub rrf_k: f64,

    /// BM25 weight in fusion (used when signal_configs is absent).
    #[serde(alias = "keyword_weight")]
    pub keyword_weight: f64,

    /// **Branché le 4 octobre 2026** : coule dans le `boost` du champ titre
    /// de l'entité dérivée (`derived_kb.rs`) — une autre écriture du poids de
    /// champ, pas un second chemin. Un hit dont le titre matche multiplie son
    /// score par ce facteur. Défaut 1,0 : l'ancien défaut 2,0 n'a jamais été
    /// appliqué, et le banc du 4 octobre mesure que le boost ne gagne rien
    /// quand le titre est indexé (il coûte même aux phrases en texte seul) —
    /// le neutre est la continuité du comportement réel.
    #[serde(alias = "title_boost")]
    pub title_boost: f64,

    /// **Accepté mais non appliqué** (vérifié le 25 août 2026, toujours vrai
    /// le 4 octobre) : gardé dans la config, jamais lu ensuite.
    #[serde(alias = "content_boost")]
    pub content_boost: f64,

    pub chunking: ChunkingConfig,

    /// **Accepté mais non appliqué** (vérifié le 25 août 2026) : désérialisé
    /// et jamais lu. Emplacement prévu pour `grep` / `read` (feuille de route
    /// `docs/vision_roadmap_09_2026/06` §2.2).
    #[serde(default, alias = "special_ops")]
    pub special_ops: Option<HashMap<String, serde_json::Value>>,

    /// Sparse weight in fusion (used when signal_configs is absent).
    #[serde(default = "default_sparse_weight", alias = "sparse_weight")]
    pub sparse_weight: f64,
}

fn default_sparse_weight() -> f64 { 0.2 }
fn default_rrf_k() -> f64 { 60.0 }

impl KBConfig {
    /// Build a [`FusionConfig`](crate::search::FusionConfig) from this KB config.
    ///
    /// If `signal_configs` is present, use it directly.
    /// Otherwise, derive from `keyword_weight` / `sparse_weight`.
    pub fn fusion_config(&self) -> crate::search::FusionConfig {
        use crate::search::{FusionConfig, SignalConfig};
        if let Some(ref configs) = self.signal_configs {
            let get = |name: &str| configs.get(name).copied().unwrap_or_default();
            FusionConfig {
                strategy: self.fusion_strategy,
                rrf_k: self.rrf_k,
                bm25: get("bm25"),
                vector: get("vector"),
                sparse: get("sparse"),
            }
        } else {
            let sparse_w = if self.signals.sparse() { self.sparse_weight } else { 0.0 };
            let vector_w = (1.0 - self.keyword_weight - sparse_w).max(0.0);
            FusionConfig {
                strategy: self.fusion_strategy,
                rrf_k: self.rrf_k,
                bm25: SignalConfig { weight: self.keyword_weight, ..SignalConfig::default() },
                vector: SignalConfig { weight: vector_w, ..SignalConfig::default() },
                sparse: SignalConfig { weight: self.sparse_weight, ..SignalConfig::default() },
            }
        }
    }
}

impl Default for KBConfig {
    fn default() -> Self {
        use crate::search::SearchSignals;
        Self {
            signals: SearchSignals::HYBRID,
            signal_configs: None,
            fusion_strategy: Default::default(),
            rrf_k: default_rrf_k(),
            keyword_weight: 0.3,
            title_boost: 1.0,
            content_boost: 1.0,
            chunking: ChunkingConfig::default(),
            special_ops: None,
            sparse_weight: default_sparse_weight(),
        }
    }
}

// ─── Embedding Config ───────────────────────────────────────────────────────

/// Configuration for the embedding provider.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EmbeddingConfig {
    pub provider: Option<String>,
    pub model: Option<String>,

    #[serde(alias = "max_input_tokens")]
    pub max_input_tokens: Option<usize>,
}

// ─── Simple Entity Config (registerEntity) ──────────────────────────────────

/// What a field is beyond its type ([`SimpleFieldDef::kind`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FieldKind {
    /// An address (a photo, a page): always returned, never indexed.
    Link,
    /// **A heterogeneous column kept as written** (1 December 2026): a text, indexed as one, never filtered by order.
    Mixed,
}

/// Field definition for a simple entity (registerEntity API).
/// Unlike `FieldDef`, uses `is_title`/`is_content` instead of KB references.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SimpleFieldDef {
    /// Type of the field (String, Text, Int64, Double, Boolean, Timestamp, etc.)
    #[serde(default, rename = "type", alias = "field_type", alias = "fieldType")]
    pub field_type: FieldType,

    /// The field's single currency and decimal exponent, never part of a stored value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub currency: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scale: Option<u8>,

    /// Title field — provides context for chunks. At most one per entity.
    /// Shortcut for `title_for: "self"` (simple pipeline, no KB).
    #[serde(default, alias = "is_title")]
    pub is_title: bool,

    /// Content field — concatenated for chunking/embedding. Multiple allowed.
    /// Shortcut for `content_for: ["self"]` (simple pipeline, no KB).
    #[serde(default, alias = "is_content")]
    pub is_content: bool,

    /// Explicit KB title assignment. This field provides the title for the named KB.
    /// Mutually exclusive with `is_title`.
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "title_for")]
    pub title_for: Option<String>,

    /// Explicit KB content assignment. This field provides content for the named KBs.
    /// Mutually exclusive with `is_content`.
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "content_for")]
    pub content_for: Option<Vec<String>>,

    /// **Le vocabulaire du champ, quand il en a un fermé.**
    ///
    /// Un champ indexé se filtre — mais un agent qui voit `scope_type` dans la
    /// carte du schéma n'a aucun moyen de deviner que `texte_brut` en est une
    /// valeur. Le filtre existe et reste théorique : il essaie `code`, `text`,
    /// `markdown`, n'obtient rien, et conclut que le filtre ne marche pas.
    ///
    /// Déclaré ici, pas découvert par requête : une liste de valeurs distinctes
    /// coûte un balayage, se périme, et ne dit pas ce qui est *prévu* — un
    /// genre légitime qu'aucune ligne ne porte encore disparaîtrait de la
    /// carte, ce qui est exactement l'inverse du but.
    ///
    /// À laisser vide pour un vocabulaire ouvert : `file_path` n'a pas de
    /// valeurs à énumérer, et en promettre une liste serait mentir.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<String>>,

    /// **What the field is, beyond its type** (30 November 2026, the catalogue's photos): `link`, an address — always
    /// returned with the record, never indexed (neither title nor content), and a text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<FieldKind>,

    /// **The original of another field** (30 November 2026): `price_raw` with `rawOf: "price"` keeps the price as
    /// written next to the normalized one. Always returned with the record, never indexed; the normalization is the
    /// graph's.
    #[serde(default, skip_serializing_if = "Option::is_none", alias = "raw_of")]
    pub raw_of: Option<String>,

    /// **Poids du champ au classement plein texte** — ne porte aujourd'hui
    /// que sur le champ TITRE : un résultat dont le titre matche voit son
    /// score multiplié par ce facteur (1,0 = neutre, absent = 1,0).
    /// Mesure au banc avant de le poser (4 octobre 2026) ; sur les autres
    /// champs il reste inerte, et `signaler_les_options_inertes` le dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub boost: Option<f64>,
}

impl SimpleFieldDef {
    pub fn money_spec(&self) -> Result<Option<crate::money::MoneyField>, String> {
        crate::money::MoneyField::from_declaration(&self.field_type, self.currency.as_deref(), self.scale)
    }

    pub fn normalize(&self, value: &serde_json::Value) -> Result<rag3weaver_ir::Value, String> {
        match self.money_spec()? {
            Some(spec) => spec.normalize(value),
            None => rag3weaver_ir::normalize(&self.field_type, value),
        }
    }
}

/// Configuration for a simple entity (registerEntity API).
/// Self-contained: declares fields, types, and search signals in one call.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct EntityConfig {
    /// Index dérivé qui sert cette cible publique. Son `from` doit désigner
    /// cette entité ; la relation de dérivation fournit les trajets aller/retour.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub search_index: Option<String>,
    pub fields: HashMap<String, SimpleFieldDef>,

    /// Search signals (default: Hybrid = BM25 + Vector).
    pub signals: crate::search::SearchSignals,

    /// Chunking configuration (default: Semantic, 1500 chars, 200 overlap).
    pub chunking: ChunkingConfig,

    /// Champs dont les valeurs, concaténées, déterminent l'`_uuid` de la
    /// ligne (`hashsafe_uuid(entity, values)`). Sans cette liste, l'uuid est
    /// dérivé de **tous** les champs : une ligne dont le contenu change est
    /// une autre ligne. Avec — `["path"]` pour un fichier, `["key"]` pour un
    /// scope de code — l'identité survit au changement de contenu, et une
    /// ré-ingestion met à jour au lieu de dupliquer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hashsafe: Option<Vec<String>>,

    /// Champs rendus par une recherche **en plus** du titre et des contenus.
    /// Un `Scope` de code trouvé par `search` doit dire son fichier et ses
    /// lignes, sinon le modèle ne peut pas le lire (25 août 2026, l'agent
    /// cloud a erré faute de `file_path` dans les résultats).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_fields: Option<Vec<String>>,

    /// **La vue par parent.** La relation qui mène de cette entité à son
    /// parent, et le champ du parent qui sert de cadre au rendu. Déclaré,
    /// les résultats d'une recherche se regroupent par parent — même quand le
    /// parent n'est pas lui-même un résultat — encadrés par ce champ : des
    /// méthodes sous `impl Catalog {`, des messages sous le titre de leur
    /// fil. Lucie, 6 septembre 2026. Générique : aucun nœud ne sait ce qu'est
    /// un scope.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_by: Option<GroupBy>,

    /// **The full text of this entity keeps its positions** (19 November 2026): the indexes are built
    /// without positions by default (the light profile: −29 % on the code base, every query under 100 ms,
    /// the same documents and spans). `ftsPositions: true` keeps them for this entity, `false` drops them
    /// whatever the manifest says. Read when the index is created; an existing index keeps its schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fts_positions: Option<bool>,

    /// **Le mode de checkpoint des ingestions de cette entité**, s'il diffère
    /// de celui du catalogue ([`CatalogConfig::checkpoint_mode`]). Un drain
    /// mêle des entités : lui suit toujours le catalogue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checkpoint: Option<CheckpointMode>,

    /// **Cette entité est rendue, pas ingérée** : ses lignes viennent d'une
    /// entité racine et de ses voisines, par gabarit (doc du 7 septembre 2026,
    /// « replier les bases de connaissances en entités dérivées »). Tout ce qui
    /// suit la ligne — découpe, embarquement, plein texte, recherche — est le
    /// chemin de n'importe quelle entité.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub derived: Option<DerivedConfig>,

    /// **Les poids de fusion par défaut** d'une recherche sur cette entité
    /// (ce que `KBConfig` portait). Précédence : appelant > entité > défaut.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fusion: Option<crate::search::FusionConfig>,

    /// Pondération par valeur de champ, déclarée par l'entité (pas C du
    /// 2 octobre 2026) : « les fichiers entiers pèsent moins » se dit ici,
    /// et aucun graphe n'a à le savoir. Un poids, jamais un filtre.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub field_weights: Vec<crate::search::FieldWeight>,
    /// **Des libellés déclarés pour des valeurs de champ**, que le rendu
    /// montre à côté du nom — « (test) » pour `test_role = case` — au lieu
    /// d'un `champ=valeur` brut. Générique : une table par champ, une
    /// entrée par valeur ; un champ listé ici ne repart pas dans les
    /// champs bruts de la fiche. Décision de l'orchestration du 4 octobre
    /// (la marque de test lisible), déclarée plutôt que codée.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub value_labels: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>>,

    /// `Some(false)` : cette entité **n'a pas de chunks**. Elle est écrite,
    /// indexée en plein texte et cherchable, mais sans ligne dans
    /// `{Entity}_Chunk` ni lien `CHUNKED_FROM`.
    ///
    /// Pour quoi faire : une entité dont le contenu *est* son titre — un
    /// nom de symbole de vingt caractères — paie sinon deux écritures pour
    /// rien. L'index plein texte, lui, vit sur la table **parente** : le
    /// BM25 ne perd rien (26 août 2026).
    ///
    /// Ce que ça coûte : pas d'extrait ni de lignes dans les résultats, et
    /// **aucune recherche vectorielle ni sparse** — la colonne `embedding`
    /// et l'index HNSW vivent sur la table de chunks. C'est pourquoi
    /// [`Self::validate`] refuse `Some(false)` avec un signal vecteur ou
    /// sparse : mieux vaut une erreur de configuration qu'une entité
    /// silencieusement introuvable.
    ///
    /// `None` (défaut) : comme avant, des chunks.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chunked: Option<bool>,

    /// L'état de cette entité et les passages autorisés, s'il y en a.
    ///
    /// `None` (défaut) : l'entité n'a pas d'état, et rien ne change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lifecycle: Option<Lifecycle>,

    /// **Ce qu'est le contenu de cette entité**, pour le rendu des extraits.
    /// Un document (du code, un long texte) a des lignes : l'extrait se lit
    /// entre ses bornes. Une fiche (une carte, un produit) n'en a pas : les
    /// positions ne veulent rien dire, et un extrait qui répète la fiche
    /// n'apprend rien. Lucie, 27 septembre 2026.
    #[serde(default, skip_serializing_if = "ContentKind::is_document")]
    pub content_kind: ContentKind,

    /// **Le champ dont les lignes sont celles d'un fichier**, et comment les
    /// retrouver. Sans cette déclaration, un extrait n'affiche aucun numéro :
    /// une position relative au champ, montrée à côté d'un chemin de fichier,
    /// enverrait un `replace` à la mauvaise ligne.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_lines: Option<SourceLines>,

    /// **La synchronisation par instantané**, s'il y en a une : un instantané
    /// complet d'un périmètre fait disparaître les lignes qu'il ne contient
    /// plus. Voir [`SnapshotConfig`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<SnapshotConfig>,
}

/// **La synchronisation par instantané d'une entité.**
///
/// Un instantané complet arrive en plusieurs lots, marqués d'un même
/// identifiant de session ; un appel de fin retire, **dans le périmètre
/// seulement**, les lignes qu'aucun lot de la session n'a portées. Le moteur
/// ne connaît aucun nom de champ : le périmètre est une liste de champs que
/// l'entité déclare (des cartes par extension, des documents par dossier, des
/// fichiers par dépôt), vide pour l'entité entière. Décidé avec Lucie le
/// 2 octobre 2026.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnapshotConfig {
    /// Les champs qui délimitent un périmètre. `[]` : l'entité entière.
    #[serde(default)]
    pub scope: Vec<String>,
    /// **Un grain fin**, facultatif : des champs qui raffinent `scope`. Une
    /// session s'ouvre soit sur `scope` (le grain large), soit sur `scope` et
    /// `fineScope` ensemble (le grain fin) — jamais les deux sur des lignes
    /// qui se recouvrent : une ligne n'a qu'une marque. Quand une session fine
    /// est refusée parce que la large tient le périmètre, l'appelant écrit
    /// simplement : la marque à l'écriture le compte pour la session large,
    /// et ce qui manque part à sa fin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fine_scope: Vec<String>,
    /// **Le grain fin atteint par une arête** plutôt que par un filtre sur
    /// les champs : la ligne parente se retrouve par sa clé, et les lignes du
    /// grain par la relation qui va d'elles vers elle. Un filtre sur
    /// `fineScope` balaie la table entière, un coût qui grandit avec elle ; un
    /// saut depuis une clé lit les seules lignes du grain. Absent : le filtre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fine_scope_via: Option<SnapshotVia>,
    /// Au-delà de cette part du périmètre, la fin refuse de retirer sans
    /// `force` — c'est ce qui attrape un instantané tronqué qui paraît complet.
    #[serde(default = "SnapshotConfig::default_max_missing_ratio")]
    pub max_missing_ratio: f64,
    /// Ce que devient une ligne disparue.
    #[serde(default)]
    pub on_missing: OnMissing,
    /// **La mise de côté avant purge** : combien de temps une ligne retirée
    /// par une fin reste gardée, pour revenir sans réembarquement si elle
    /// reparaît identique, et pour qu'une fin s'annule en bloc. Une durée
    /// suivie de son unité — `7d`, `12h`, `30m`, `45s` — ou `0` pour ne rien
    /// garder. Absente : 7 jours (Lucie, 3 octobre 2026).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keep_for: Option<String>,
}

/// D'où un grain fin s'atteint (voir [`SnapshotConfig::fine_scope_via`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SnapshotVia {
    /// L'entité parente, retrouvée par sa clé (`hashsafe`).
    pub entity: String,
    /// La relation qui va **des lignes du grain vers** la parente.
    pub relation: String,
    /// Chaque champ du grain (`scope` et `fineScope`), et le champ de la
    /// parente qui porte sa valeur. Ensemble, ils couvrent la clé de la
    /// parente.
    pub fields: std::collections::BTreeMap<String, String>,
}

impl SnapshotConfig {
    fn default_max_missing_ratio() -> f64 {
        0.5
    }

    /// La durée de garde par défaut : 7 jours.
    pub const DEFAULT_KEEP_FOR_MS: i64 = 7 * 24 * 3600 * 1000;

    /// `keepFor` en millisecondes ; `0` : la mise de côté est coupée.
    pub fn keep_for_ms(&self) -> Result<i64, String> {
        match &self.keep_for {
            None => Ok(Self::DEFAULT_KEEP_FOR_MS),
            Some(v) => parse_keep_for(v),
        }
    }
}

/// `7d`, `12h`, `30m`, `45s`, `0`. Une unité est exigée hors de `0` : « 7 »
/// seul ne dit pas s'il s'agit de jours ou de secondes.
fn parse_keep_for(v: &str) -> Result<i64, String> {
    let v = v.trim();
    if v == "0" {
        return Ok(0);
    }
    let refus = || format!("snapshot : keepFor '{v}' illisible — une durée et son unité (7d, 12h, 30m, 45s), ou 0");
    let unit = v.chars().last().ok_or_else(refus)?;
    let n: i64 = v[..v.len() - unit.len_utf8()].trim().parse().map_err(|_| refus())?;
    let ms = match unit {
        'd' => 24 * 3600 * 1000,
        'h' => 3600 * 1000,
        'm' => 60 * 1000,
        's' => 1000,
        _ => return Err(refus()),
    };
    if n < 0 {
        return Err(refus());
    }
    n.checked_mul(ms).ok_or_else(refus)
}

/// Ce que devient une ligne qu'un instantané complet ne porte plus.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum OnMissing {
    /// Retirée, avec ses chunks, ses entrées d'index, ses dérivées et ses
    /// relations (comptées).
    #[default]
    Delete,
    /// La transition de ce nom, déclarée par la machine à états de
    /// l'entité : la ligne reste, son historique aussi. On nomme le passage,
    /// pas l'état visé — la machine dit par où on passe. Une ligne absente
    /// dans un état d'où cette transition ne part pas est **gardée et nommée**
    /// dans le rapport de fin, pas supprimée.
    Transition(String),
}

impl SnapshotConfig {
    /// Les champs du périmètre existent, la proportion est une proportion, la
    /// transition est déclarée, `keepFor` se lit.
    pub fn validate(
        &self,
        fields: &HashMap<String, SimpleFieldDef>,
        lifecycle: Option<&Lifecycle>,
    ) -> Result<(), String> {
        for f in &self.scope {
            if !fields.contains_key(f) {
                return Err(format!("snapshot : le champ de périmètre '{f}' n'est pas un champ de cette entité"));
            }
        }
        for f in &self.fine_scope {
            if !fields.contains_key(f) {
                return Err(format!("snapshot : le champ du grain fin '{f}' n'est pas un champ de cette entité"));
            }
            if self.scope.contains(f) {
                return Err(format!("snapshot : '{f}' est déjà dans le périmètre ; le grain fin le raffine, il ne le répète pas"));
            }
        }
        if !(self.max_missing_ratio > 0.0 && self.max_missing_ratio <= 1.0) {
            return Err(format!(
                "snapshot : maxMissingRatio doit être dans ]0, 1], reçu {}",
                self.max_missing_ratio
            ));
        }
        if let OnMissing::Transition(name) = &self.on_missing {
            let Some(lc) = lifecycle else {
                return Err(format!("snapshot : onMissing nomme la transition '{name}', mais l'entité n'a pas de lifecycle"));
            };
            if !lc.transitions.iter().any(|t| &t.name == name) {
                let names: Vec<&str> = lc.transitions.iter().map(|t| t.name.as_str()).collect();
                return Err(format!(
                    "snapshot : la transition '{name}' n'est pas déclarée (déclarées : {})",
                    names.join(", ")
                ));
            }
        }
        self.keep_for_ms()?;
        Ok(())
    }
}

/// Voir [`EntityConfig::content_kind`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ContentKind {
    /// Du code, un long texte : l'extrait est encadré par ses lignes quand
    /// [`EntityConfig::source_lines`] les donne.
    #[default]
    Document,
    /// Une fiche autonome : ni positions ni bornes, et pas d'extrait quand
    /// son texte est déjà un champ rendu.
    Record,
}

impl ContentKind {
    pub fn is_document(&self) -> bool {
        *self == ContentKind::Document
    }
}

/// Voir [`EntityConfig::source_lines`]. La ligne 0 du champ `field` est la
/// ligne `start_line` du fichier (1 sans champ déclaré) ; les replis décalent
/// la suite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceLines {
    /// Le champ de contenu dont les lignes sont celles du fichier (`content`).
    pub field: String,
    /// Le champ entier qui donne sa première ligne dans le fichier, en
    /// commençant à 1. Absent : le champ est le fichier entier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_line: Option<String>,
    /// Le champ texte qui liste les lignes repliées : `ligne:début-fin`
    /// séparés par des virgules, la ligne comptée dans le champ depuis 0, les
    /// bornes dans le fichier. Une ligne repliée tient lieu de `début..=fin`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub folds: Option<String>,
}

/// Ce qui regroupe une entité sous son parent au rendu (voir
/// [`EntityConfig::group_by`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GroupBy {
    /// La relation sortante qui mène au parent (`HAS_PARENT`).
    pub relation: String,
    /// Le champ du parent affiché en cadre (`signature`).
    #[serde(alias = "frame_field")]
    pub frame_field: String,
}

/// Identité d'une dérivée : occurrence par racine, ou version immuable du rendu.
/// Le format nomme la recette sémantique ; changer ses règles exige un autre format.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "camelCase", deny_unknown_fields)]
pub enum DerivedIdentity {
    #[default]
    Root,
    Content { format: String },
}

impl DerivedIdentity {
    fn is_root(&self) -> bool { matches!(self, Self::Root) }
}

/// **Une entité dérivée** : une ligne par ligne de l'entité racine `from`,
/// rendue depuis les champs de la racine et les voisines rassemblées par
/// relation. Le gabarit de chaque champ rendu voit `root` (la racine) et une
/// liste par règle `gather`, sous son `name`. Rien ici ne sait ce qu'est un
/// titre ou un commentaire : c'est le schéma qui le dit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DerivedConfig {
    /// L'entité racine.
    pub from: String,
    /// Le mode historique reste implicite dans les déclarations existantes.
    #[serde(default, skip_serializing_if = "DerivedIdentity::is_root")]
    pub identity: DerivedIdentity,
    /// Les voisines rassemblées, par relation.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gather: Vec<GatherRule>,
    /// Un gabarit Jinja par champ rendu (`title`, `content`, …) : un nom de
    /// gabarit (`templates/render/<nom>.jinja`) ou la source en ligne.
    pub render: std::collections::BTreeMap<String, String>,
}

/// Une règle de rassemblement : les voisines de la racine par une relation.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GatherRule {
    /// Le nom sous lequel les lignes arrivent au gabarit.
    pub name: String,
    /// La relation entre la racine et les voisines.
    pub relation: String,
    /// `out` : la racine est la source de la relation ; `in` : sa cible.
    #[serde(default)]
    pub direction: GatherDirection,
    /// Les champs relus sur chaque voisine ; vides, tous les champs déclarés.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GatherDirection {
    #[default]
    Out,
    In,
}

impl DerivedConfig {
    /// Les mêmes dépendances vérifiées par le manifeste avant toute écriture
    /// et par le catalogue lors d'un enregistrement individuel.
    pub(crate) fn validate_context<'a>(&self, entity_name: &str,
        entity: impl Fn(&str) -> Option<&'a EntityConfig>,
        relation: impl Fn(&str) -> Option<&'a RelationDef>) -> Result<(), String> {
        if self.from == entity_name {
            return Err(format!("derived : « {entity_name} » ne peut pas dériver d'elle-même"));
        }
        let racine = entity(&self.from)
            .ok_or_else(|| format!("derived : la racine « {} » n'est pas une entité enregistrée", self.from))?;
        if racine.derived.is_some() {
            return Err(format!("derived : la racine « {} » est elle-même dérivée ; une dérivée de dérivée n'est pas prise en charge", self.from));
        }
        for regle in &self.gather {
            let rel = relation(&regle.relation)
                .ok_or_else(|| format!("derived : la relation « {} » (règle « {} ») n'est pas déclarée", regle.relation, regle.name))?;
            let (bout_racine, voisine) = match regle.direction {
                GatherDirection::Out => (&rel.from, &rel.to),
                GatherDirection::In => (&rel.to, &rel.from),
            };
            if bout_racine != &self.from {
                return Err(format!(
                    "derived : la relation « {} » va de « {} » vers « {} » ; en direction {:?} elle ne part pas de la racine « {} »",
                    regle.relation, rel.from, rel.to, regle.direction, self.from
                ));
            }
            let config_voisine = entity(voisine)
                .ok_or_else(|| format!("derived : la voisine « {voisine} » (règle « {} ») n'est pas une entité enregistrée", regle.name))?;
            if let Some(inconnu) = regle.fields.iter().find(|f| !config_voisine.fields.contains_key(*f)) {
                return Err(format!("derived : « {inconnu} » n'est pas un champ de « {voisine} » (règle « {} »)", regle.name));
            }
        }
        Ok(())
    }

    /// Les colonnes posées d'office sur une entité dérivée, en plus de ses champs.
    pub const SOURCE_ENTITY: &'static str = "_source_entity";
    pub const SOURCE_UUID: &'static str = "_source_uuid";
    /// Le hash des entrées au dernier rendu ; `''` veut dire « à re-rendre ».
    pub const RENDER_HASH: &'static str = "_render_hash";

    /// Ce que le gabarit ne peut pas nommer : la racine est `root`.
    pub const ROOT: &'static str = "root";

    /// La cohérence interne : ce qui se vérifie sans connaître les autres
    /// entités. Le reste (la racine existe, les relations la touchent) est
    /// vérifié à l'enregistrement, par le catalogue.
    pub fn validate(&self, fields: &HashMap<String, SimpleFieldDef>) -> Result<(), String> {
        if self.from.is_empty() {
            return Err("derived : `from` est obligatoire — une dérivée a une racine".into());
        }
        if matches!(&self.identity, DerivedIdentity::Content { format } if format.trim().is_empty()) {
            return Err("derived.identity : un format de contenu non vide est obligatoire".into());
        }
        if self.render.is_empty() {
            return Err("derived : `render` est vide — une dérivée rend au moins un champ".into());
        }
        if let Some((champ, _)) = self.render.iter().find(|(c, _)| !fields.contains_key(*c)) {
            return Err(format!("derived : `render.{champ}` n'est pas un champ de cette entité"));
        }
        if let Some((champ, _)) = self.render.iter().find(|(_, g)| g.trim().is_empty()) {
            return Err(format!("derived : le gabarit de `{champ}` est vide"));
        }
        let mut noms: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for regle in &self.gather {
            if regle.name.is_empty() || regle.relation.is_empty() {
                return Err("derived : une règle `gather` veut un `name` et une `relation`".into());
            }
            if regle.name == Self::ROOT {
                return Err(format!("derived : `{}` est le nom de la racine dans le gabarit, une règle ne peut pas le prendre", Self::ROOT));
            }
            if !noms.insert(regle.name.as_str()) {
                return Err(format!("derived : deux règles `gather` nommées '{}'", regle.name));
            }
        }
        Ok(())
    }
}

impl Default for EntityConfig {
    fn default() -> Self {
        Self {
            fields: HashMap::new(),
            search_index: None,
            signals: crate::search::SearchSignals::HYBRID,
            chunking: ChunkingConfig::default(),
            hashsafe: None,
            return_fields: None,
            group_by: None,
            fts_positions: None,
            chunked: None,
            lifecycle: None,
            checkpoint: None,
            derived: None,
            fusion: None,
            field_weights: Vec::new(),
            value_labels: std::collections::BTreeMap::new(),
            content_kind: ContentKind::Document,
            source_lines: None,
            snapshot: None,
        }
    }
}

/// **Un passage d'un état à un autre**, nommé.
///
/// Le nom compte : c'est lui qui apparaît dans une trace, dans un événement et
/// dans une politique. `confirmed -> cancelled` ne dit pas s'il s'agit d'une
/// annulation par le client ou par le praticien ; `cancel_by_customer` le dit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Transition {
    pub name: String,
    pub from: String,
    pub to: String,
}

/// **L'état d'une entité, et les passages autorisés.**
///
/// C'est la première tranche de comportement que la déclaration sait décrire
/// ([doc 07](../docs/27-aout-2026-13h01/07-le-langage-de-declaration.md) §4).
/// Jusqu'ici, `EntityConfig` décrivait une **forme** et des **signaux** ;
/// rien de ce qu'une ligne a le droit de devenir.
///
/// Deux propriétés en font autre chose qu'un champ `status` avec une
/// convention :
///
/// 1. **Elle est vérifiable statiquement.** Un état inatteignable, une
///    transition vers un état qui n'existe pas, deux transitions du même nom :
///    tout ça se voit sans exécuter quoi que ce soit, donc avant d'écrire une
///    seule ligne. C'est exactement ce qu'on demande à une représentation
///    intermédiaire produite par un modèle.
/// 2. **Les états ne sont pas listés à part.** Ils se déduisent de `initial`
///    et des transitions — une seule source, donc rien à garder en accord.
///    Un état qu'aucune transition ne mentionne n'existe pas, ce qui est la
///    bonne réponse : personne ne pourrait l'atteindre.
///
/// **Où elle s'applique**, et c'est partout où l'on écrit :
///
/// - `Catalog::update` → `UpdateRecordNode`, qui lit l'état d'avant dans la
///   même requête que l'empreinte de contenu (27 août 2026) ;
/// - `Catalog::ingest_entities` → contre `split_unchanged`, qui relit déjà la
///   ligne champ par champ pour son court-circuit (18 septembre 2026).
///
/// Dans les deux cas la vérification est posée **là où la ligne est déjà
/// lue** : vérifier ailleurs coûterait une lecture de plus et mentirait sur
/// les écritures déjà en attente dans le même lot.
///
/// **Une naissance n'est pas une transition.** Quand il n'y a pas d'état
/// d'avant — table vide, ligne neuve, ou `Lifecycle` déclaré après coup —
/// `initial` s'applique si la donnée ne dit rien, et un état donné doit
/// seulement être **déclaré**. Sinon on ne pourrait pas importer un lot de
/// tickets déjà fermés sans les rouvrir un par un.
///
/// Ce commentaire disait le contraire jusqu'au 18 septembre 2026 — il
/// annonçait une garde « pas encore » posée depuis trois semaines. Un
/// commentaire périmé coûte plus cher qu'un commentaire absent : on le croit.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lifecycle {
    /// Le champ qui porte l'état. Doit exister, et être une chaîne.
    pub field: String,
    /// L'état d'une ligne qui vient d'être écrite.
    pub initial: String,
    pub transitions: Vec<Transition>,
}

impl Lifecycle {
    /// Tous les états, déduits — `initial` et les deux bouts de chaque
    /// transition. Triés, pour qu'un message d'erreur soit toujours le même.
    pub fn states(&self) -> Vec<&str> {
        let mut out: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        out.insert(self.initial.as_str());
        for t in &self.transitions {
            out.insert(t.from.as_str());
            out.insert(t.to.as_str());
        }
        out.into_iter().collect()
    }

    /// La transition qui mène de `from` à `to`, s'il y en a une.
    pub fn allows(&self, from: &str, to: &str) -> Option<&Transition> {
        self.transitions.iter().find(|t| t.from == from && t.to == to)
    }

    /// Ce qu'une ligne dans l'état `from` peut devenir.
    pub fn next_from(&self, from: &str) -> Vec<&Transition> {
        self.transitions.iter().filter(|t| t.from == from).collect()
    }

    /// Les états atteignables depuis `initial`.
    fn reachable(&self) -> std::collections::BTreeSet<&str> {
        let mut seen: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        let mut front = vec![self.initial.as_str()];
        seen.insert(self.initial.as_str());
        while let Some(at) = front.pop() {
            for t in self.transitions.iter().filter(|t| t.from == at) {
                if seen.insert(t.to.as_str()) {
                    front.push(t.to.as_str());
                }
            }
        }
        seen
    }

    /// Ce qui se voit **sans rien exécuter**.
    ///
    /// `fields` sert à vérifier que le champ d'état existe et porte bien une
    /// chaîne : une machine à états sur un entier serait acceptée par le type
    /// et fausse à l'écriture.
    pub fn validate(&self, fields: &HashMap<String, SimpleFieldDef>) -> Result<(), String> {
        if self.field.is_empty() || self.initial.is_empty() {
            return Err("lifecycle : `field` et `initial` sont obligatoires".into());
        }
        match fields.get(&self.field) {
            None => return Err(format!("lifecycle : '{}' n'est pas un champ de cette entité", self.field)),
            Some(f) if f.field_type != FieldType::String => {
                return Err(format!(
                    "lifecycle : le champ '{}' est {:?}, il doit être String — un état est un nom",
                    self.field, f.field_type
                ))
            }
            Some(_) => {}
        }
        let mut noms: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
        for t in &self.transitions {
            if t.name.is_empty() || t.from.is_empty() || t.to.is_empty() {
                return Err("lifecycle : une transition veut un nom, un départ et une arrivée".into());
            }
            if !noms.insert(t.name.as_str()) {
                return Err(format!("lifecycle : deux transitions nommées '{}'", t.name));
            }
        }
        // Un état qu'on ne peut pas atteindre est une déclaration morte : soit
        // il manque une transition, soit l'état est de trop. Les deux méritent
        // d'être dits maintenant plutôt que découverts en production.
        let atteignables = self.reachable();
        let orphelins: Vec<&str> = self.states().into_iter().filter(|s| !atteignables.contains(s)).collect();
        if !orphelins.is_empty() {
            return Err(format!(
                "lifecycle : état(s) inatteignable(s) depuis '{}' : {}",
                self.initial,
                orphelins.join(", ")
            ));
        }
        Ok(())
    }
}

/// **Ce qu'un schéma coûtera, avant qu'on le paie.**
///
/// Un coût qu'on ne voit pas est un coût qu'on ne discute pas. Celui-ci est
/// le plus facile à laisser filer, parce que rien ne casse : déclarer
/// « cherchable par le sens » est gratuit à écrire, et se paie en calcul,
/// en disque et en temps d'ingestion à chaque ligne, pour toujours.
///
/// **Ce sont des ordres de grandeur, pas des garanties** : le découpage
/// sémantique suit les frontières du texte, donc le nombre réel de chunks
/// s'écarte de ce calcul. Ça suffit pour la seule question qui compte au
/// moment de déclarer — *est-ce qu'on parle de mille ou de cent mille ?*
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SchemaCost {
    /// Les lignes de l'entité elle-même.
    pub rows: usize,
    /// Les lignes écrites dans `{Entity}_Chunk`.
    pub chunks: usize,
    /// Les vecteurs denses calculés **et** stockés.
    pub embeddings: usize,
    /// Les vecteurs creux.
    pub sparse_vectors: usize,
    /// Les documents indexés en plein texte — sur la table parente, et sur
    /// les chunks si `fulltext_on_chunks`.
    pub fulltext_documents: usize,
}

impl SchemaCost {
    /// Une ligne lisible, pour être **dite** — c'est tout l'objet.
    pub fn describe(&self, entity: &str) -> String {
        let mut parts = vec![format!("{} lignes", self.rows)];
        if self.chunks > 0 {
            parts.push(format!("{} chunks", self.chunks));
        }
        if self.embeddings > 0 {
            parts.push(format!("{} embeddings", self.embeddings));
        }
        if self.sparse_vectors > 0 {
            parts.push(format!("{} vecteurs creux", self.sparse_vectors));
        }
        parts.push(format!("{} documents plein texte", self.fulltext_documents));
        format!("{entity} : {}", parts.join(", "))
    }
}

impl EntityConfig {
    /// Association de lecture validée sur les faits réels du schéma complet.
    /// Elle ne donne aucune dépendance supplémentaire au montage des tables.
    pub(crate) fn validate_search_index_context<'a>(&self, entity_name: &str,
        entity: impl Fn(&str) -> Option<&'a EntityConfig>) -> Result<(), String> {
        let Some(index) = self.search_index.as_ref() else { return Ok(()) };
        if index == entity_name {
            return Err(format!("{entity_name} : association d'index récursive refusée"));
        }
        let config = entity(index).ok_or_else(|| format!("{entity_name} : index dérivé inconnu {index}"))?;
        if config.search_index.is_some() {
            return Err(format!("{entity_name} : association d'index récursive refusée ({index})"));
        }
        if !config.derived.as_ref().is_some_and(|d| d.from == entity_name && matches!(d.identity, DerivedIdentity::Content { .. })) {
            return Err(format!("{entity_name} : {index} doit être une dérivée par contenu de cette cible"));
        }
        if !config.has_simple_pipeline() {
            return Err(format!("{entity_name} : l'index {index} ne déclare aucun contenu cherchable"));
        }
        for field in config.content_fields().into_iter().chain(config.title_field()) {
            if !self.fields.contains_key(field) {
                return Err(format!("{entity_name} : le champ indexé {field} n'existe pas sur l'occurrence ; projection des coordonnées non déclarée"));
            }
        }
        Ok(())
    }

    /// **Le point de départ d'un schéma déclaré par un modèle.**
    ///
    /// [`Self::default`] vaut `HYBRID` — BM25 **et** vecteur — ce qui est un
    /// défaut raisonnable pour du code écrit à la main par quelqu'un qui sait
    /// ce qu'il déclare. Ça ne l'est pas du tout pour une déclaration produite
    /// par un modèle, qui cochera tout ce qui est cochable : dire
    /// « cherchable » est gratuit à écrire et cher à exécuter.
    ///
    /// **Ce n'est pas une inquiétude théorique.** Le défaut a déjà mordu, chez
    /// nous, dans du code écrit par des gens qui connaissent la maison : il
    /// faisait calculer et stocker un embedding pour chacun des 3 275 symboles
    /// de `src/dataflow`, que personne n'avait voulus (`code.rs`,
    /// `symbol_config`).
    ///
    /// Donc ici : **BM25, et rien d'autre**. Un vecteur se demande.
    pub fn declared() -> Self {
        Self { signals: crate::search::SearchSignals::BM25, ..Self::default() }
    }

    /// Ce que coûtera cette entité pour `rows` lignes dont le contenu fait en
    /// moyenne `avg_content_chars` caractères.
    ///
    /// Voir [`SchemaCost`] pour ce que ce chiffre vaut, et ne vaut pas.
    pub fn cost_for(&self, rows: usize, avg_content_chars: usize) -> SchemaCost {
        let chunks_per_row = if self.chunked == Some(false) {
            0
        } else {
            self.chunking.chunks_for(avg_content_chars)
        };
        let chunks = rows * chunks_per_row;
        SchemaCost {
            rows,
            chunks,
            embeddings: if self.signals.vector() { chunks } else { 0 },
            sparse_vectors: if self.signals.sparse() { chunks } else { 0 },
            // Le plein texte vit sur la table **parente** ; les chunks ne s'y
            // ajoutent que si on l'a demandé.
            fulltext_documents: if self.signals.bm25() {
                rows + if self.chunking.fulltext_on_chunks { chunks } else { 0 }
            } else {
                0
            },
        }
    }

    /// Get the title field name (first field with is_title=true or title_for="self").
    pub fn title_field(&self) -> Option<&str> {
        self.fields.iter()
            .find(|(_, f)| f.is_title || f.title_for.as_deref() == Some("self"))
            .map(|(name, _)| name.as_str())
    }

    /// Get content field names (fields with is_content=true or content_for containing "self"), sorted.
    /// **Les champs dont le texte de contenu est fait** — ceux que
    /// `Catalog::build_content_text` lit : les champs de contenu s'il y en a,
    /// sinon ceux qui portent `title_for` ou `content_for`. Une mise à jour qui
    /// n'en touche aucun ne change pas le contenu.
    pub fn content_source_fields(&self) -> Vec<&str> {
        let simples = self.content_fields();
        if !simples.is_empty() {
            return simples;
        }
        let mut champs: Vec<&str> = self
            .fields
            .iter()
            .filter(|(_, f)| f.title_for.is_some() || f.content_for.is_some())
            .map(|(name, _)| name.as_str())
            .collect();
        champs.sort();
        champs
    }

    pub fn content_fields(&self) -> Vec<&str> {
        let mut fields: Vec<&str> = self.fields.iter()
            .filter(|(_, f)| f.is_content || f.content_for.as_ref().map_or(false, |v| v.iter().any(|s| s == "self")))
            .map(|(name, _)| name.as_str())
            .collect();
        fields.sort();
        fields
    }

    /// Returns true if this entity has simple pipeline content fields (is_content or content_for="self").
    pub fn has_simple_pipeline(&self) -> bool {
        !self.content_fields().is_empty()
    }

    /// Returns true if any field participates in a KB (title_for or content_for pointing to a KB name, not "self").
    pub fn has_kb_participation(&self) -> bool {
        self.fields.values().any(|f| {
            f.title_for.as_ref().map_or(false, |v| v != "self")
                || f.content_for.as_ref().map_or(false, |v| v.iter().any(|s| s != "self"))
        })
    }

    /// **The fields a search returns besides the title and the contents**: `return_fields`, then the links and the
    /// original values, always returned (30 November 2026).
    pub fn returned_fields(&self) -> Vec<String> {
        let mut out = self.return_fields.clone().unwrap_or_default();
        let mut always: Vec<&String> = self.fields.iter().filter(|(_, f)| f.kind == Some(FieldKind::Link) || f.raw_of.is_some()).map(|(k, _)| k).collect();
        always.sort();
        for k in always {
            if !out.contains(k) {
                out.push(k.clone());
            }
        }
        out
    }

    /// The same confidentiality rules for registered entities, legacy definitions and metadata reloads.
    pub(crate) fn validate_secrets(&self) -> Result<(),String> {
        for (name,f) in &self.fields {
            if !f.field_type.contains_secret() { continue; }
            validate_payload_type(&f.field_type,0)?;
            if f.is_title || f.is_content || f.title_for.is_some() || f.content_for.is_some()
                || f.raw_of.is_some() || f.kind.is_some() || f.values.is_some() {
                return Err(format!("{name}: Secret is not indexed, a link, an original value or a declared vocabulary"));
            }
            if self.hashsafe.as_ref().is_none_or(|fields|fields.is_empty() || fields.iter().any(|field|self.fields.get(field).is_none_or(|f| f.field_type.contains_secret()))) || self.derived.is_some() {
                return Err(format!("{name}: Secret requires an explicit identity of non-secret fields (no derived Secret entity)"));
            }
            if self.fields.values().any(|other|other.raw_of.as_deref()==Some(name.as_str())) {
                return Err(format!("{name}: a Secret cannot have an unencrypted rawOf copy"));
            }
        }
        Ok(())
    }

    /// Validate field definitions (mutual exclusivity of is_title/title_for, is_content/content_for).
    pub fn validate(&self) -> Result<(), String> {
        self.validate_secrets()?;
        for (name, field) in &self.fields {
            validate_payload_type(&field.field_type, 0)?;
            field.money_spec().map_err(|e| format!("{name}: {e}"))?;
        }
        // A link and an original value are returned, never indexed (30 November 2026).
        for (name, f) in &self.fields {
            let indexed = f.is_title || f.is_content || f.title_for.is_some() || f.content_for.is_some();
            if f.kind == Some(FieldKind::Mixed) && !matches!(f.field_type, FieldType::String | FieldType::Text) {
                return Err(format!("{name}: a mixed field (kind: mixed) is a text, not {:?}", f.field_type));
            }
            if f.kind == Some(FieldKind::Link) {
                if !matches!(f.field_type, FieldType::String | FieldType::Text) {
                    return Err(format!("{name}: a link (kind: link) is a text, not {:?}", f.field_type));
                }
                if indexed {
                    return Err(format!("{name}: a link (kind: link) is never indexed, neither title nor content"));
                }
            }
            if let Some(of) = &f.raw_of {
                if of == name {
                    return Err(format!("{name}: rawOf names another field, not itself"));
                }
                if !self.fields.contains_key(of) {
                    return Err(format!("{name}: rawOf « {of} » is not a field of this entity"));
                }
                if indexed {
                    return Err(format!("{name}: an original value (rawOf: {of}) is never indexed, neither title nor content"));
                }
            }
        }
        if let Some(derivee) = &self.derived {
            derivee.validate(&self.fields)?;
            // L'identité d'une dérivée est sa racine : un uuid par ligne
            // racine, pas un hash de champs.
            if self.hashsafe.is_some() {
                return Err("derived : pas de `hashsafe` sur une entité dérivée, son identité est sa racine".into());
            }
        }
        if let Some(hs) = &self.hashsafe {
            if hs.is_empty() {
                return Err("hashsafe: empty list (omit it to hash all fields)".into());
            }
            if let Some(unknown) = hs.iter().find(|f| !self.fields.contains_key(*f)) {
                return Err(format!("hashsafe: '{unknown}' is not a field of this entity"));
            }
        }
        if let Some(rf) = &self.return_fields {
            if let Some(unknown) = rf.iter().find(|f| !self.fields.contains_key(*f)) {
                return Err(format!("return_fields: '{unknown}' is not a field of this entity"));
            }
        }
        if self.chunked == Some(false) {
            // Le vecteur et le sparse vivent sur la table de chunks : sans
            // chunk, l'entité serait invisible pour eux — en silence. On
            // refuse plutôt que de le laisser arriver.
            let mut absent = Vec::new();
            if self.signals.vector() {
                absent.push("vector");
            }
            if self.signals.sparse() {
                absent.push("sparse");
            }
            if !absent.is_empty() {
                return Err(format!(
                    "chunked = false est incompatible avec le(s) signal(aux) {} : \
                     leur index vit sur la table de chunks, l'entité serait introuvable. \
                     Garder les chunks, ou déclarer `signals: BM25`.",
                    absent.join(", ")
                ));
            }
        }
        if (self.signals.vector() || self.signals.sparse())
            && !self.has_simple_pipeline()
            && !self.has_kb_participation()
        {
            // Même famille que le refus ci-dessus, et même conséquence : les
            // chunks seraient vides, donc l'entité introuvable par ces
            // signaux — en silence. Une erreur de configuration vaut mieux.
            //
            // **Deux façons d'avoir du contenu**, et les oublier revient à
            // refuser une configuration légitime : le pipeline simple
            // (`is_content` / `content_for: ["self"]`), et la participation à
            // une base de connaissances (`content_for: ["knowledge"]`), où le
            // texte part alimenter les chunks de la KB. C'est le second qui
            // manquait, et `e2e_idempotent_registration` l'a dit tout de suite.
            return Err(
                "un signal vecteur ou sparse sans aucun champ de contenu — ni \
                 `is_content` / `content_for: [\"self\"]`, ni participation à une \
                 base de connaissances : il n'y aurait rien à embarquer, et \
                 l'entité serait introuvable par ces signaux. Déclarer un champ \
                 de contenu, ou `signals: BM25`."
                    .into(),
            );
        }
        if let Some(lc) = &self.lifecycle {
            lc.validate(&self.fields)?;
        }
        if let Some(snapshot) = &self.snapshot {
            snapshot.validate(&self.fields, self.lifecycle.as_ref())?;
        }
        for (name, f) in &self.fields {
            if crate::scope::is_scope_column(name) {
                return Err(format!("Field '{name}': nom réservé au scope (org/project)"));
            }
            if f.is_title && f.title_for.is_some() {
                return Err(format!("Field '{name}': is_title and title_for are mutually exclusive"));
            }
            if f.is_content && f.content_for.is_some() {
                return Err(format!("Field '{name}': is_content and content_for are mutually exclusive"));
            }
        }
        Ok(())
    }
}

// ─── Flush Config ───────────────────────────────────────────────────────────

/// Configuration for the auto-flush pipeline.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FlushConfig {
    #[serde(alias = "auto_flush")]
    pub auto_flush: bool,

    #[serde(alias = "max_count")]
    pub max_count: usize,

    #[serde(alias = "max_delay_ms")]
    pub max_delay_ms: u64,

    #[serde(alias = "completed_retention_ms")]
    pub completed_retention_ms: u64,

    #[serde(alias = "embed_batch_size")]
    pub embed_batch_size: usize,
}

impl Default for FlushConfig {
    fn default() -> Self {
        Self {
            auto_flush: true,
            max_count: 50,
            max_delay_ms: 100,
            completed_retention_ms: 3_600_000,
            embed_batch_size: 32,
        }
    }
}

// ─── Main Catalog Config ────────────────────────────────────────────────────

/// Top-level catalog configuration.
///
/// Defines the entity types, relation types, knowledge bases,
/// and embedding parameters for a rag3weaver instance.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CatalogConfig {

    /// **Assumer un embedder factice.**
    ///
    /// Un `HashEmbedder` rend des vecteurs déterministes sans aucun sens : il
    /// éprouve la plomberie, pas la recherche. Le catalogue refuse par défaut
    /// les montages où il servirait à embarquer les requêtes pendant qu'un
    /// vrai modèle indexe les documents — ça produit des scores plausibles et
    /// faux, ce qui est pire qu'une panne (issue du 29 août 2026).
    ///
    /// Un test qui veut vraiment le factice des deux côtés le déclare ici.
    #[serde(default)]
    pub allow_mock_embedder: bool,
    pub name: Option<String>,

    pub entities: HashMap<String, EntityDef>,

    pub relations: HashMap<String, RelationDef>,

    #[serde(alias = "knowledge_bases")]
    pub knowledge_bases: HashMap<String, KBConfig>,

    #[serde(alias = "embedding_dim")]
    pub embedding_dim: usize,

    /// **Le plafond d'une requête embarquée**, en caractères (`models.embed.query_max_chars`) :
    /// au-delà, la requête est coupée sur une frontière de mot avant l'embarqueur
    /// (dense, dual ou creux), et la recherche le dit ; le plein texte garde la
    /// requête entière. `None` : [`crate::search::DEFAULT_QUERY_MAX_CHARS`].
    #[serde(default)]
    pub query_max_chars: Option<usize>,

    pub embedding: Option<EmbeddingConfig>,

    pub flush: FlushConfig,
    /// **Le dossier des lots de checkpoints** (fichiers horodatés, un par lot,
    /// écrits par un fil de fond). `None` : sous le dossier temporaire, qui
    /// survit au processus. Un déploiement le pose à côté de sa base.
    #[serde(default)]
    pub checkpoint_dir: Option<std::path::PathBuf>,
    /// **Ce que le checkpoint garde** (Lucie, 6 septembre 2026 : « en prod les
    /// gens voudront de tout, et peut-être seulement sur certaines données »).
    #[serde(default)]
    pub checkpoint_mode: CheckpointMode,
    /// **The vector of a text, shared by its chunks** (21 November 2026, lot L1 of
    /// `docs/embarquement/21-11-2026/02-partager-le-vecteur-d-un-texte.md`) : off by default ;
    /// on, the catalog builds `<E>_Text` beside each chunk table (`crate::shared_text`).
    /// Nothing reads it before lot L3 : in L1 it serves the migration of copies.
    #[serde(default)]
    pub shared_text_vectors: bool,
}

/// **Ce qu'un checkpoint garde d'un graphe.**
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckpointMode {
    /// Les entrées, la sortie et le contexte d'undo de chaque nœud : la
    /// reprise repart du nœud qui a échoué, l'undo défait tout. Le défaut.
    #[default]
    Full,
    /// Les entrées seulement — les opérations demandées, pas l'état
    /// intermédiaire. La reprise rejoue le graphe entier (les nœuds sont
    /// idempotents) ; il n'y a rien à défaire automatiquement.
    Operations,
    /// Aucun checkpoint : ni reprise ni undo, et rien d'écrit à côté.
    Off,
}

impl Default for CatalogConfig {
    fn default() -> Self {
        Self {
            name: None,
            entities: HashMap::new(),
            relations: HashMap::new(),
            knowledge_bases: HashMap::new(),
            embedding_dim: 384,
            query_max_chars: None,
            embedding: None,
            flush: FlushConfig::default(),
            // Le défaut refuse : un montage qui veut vraiment le factice le dit.
            allow_mock_embedder: false,
            checkpoint_dir: None,
            checkpoint_mode: CheckpointMode::Full,
            shared_text_vectors: false,
        }
    }
}

#[cfg(test)]
mod tests_derived {
    use super::*;

    fn champs(noms: &[&str]) -> HashMap<String, SimpleFieldDef> {
        noms.iter().map(|n| (n.to_string(), SimpleFieldDef { field_type: FieldType::Text, is_content: true, ..Default::default() })).collect()
    }

    fn derivee() -> DerivedConfig {
        DerivedConfig {
            identity: DerivedIdentity::Root,
            from: "Ticket".into(),
            gather: vec![GatherRule { name: "comments".into(), relation: "HAS_COMMENT".into(), direction: GatherDirection::Out, fields: vec!["body".into()] }],
            render: [("content".to_string(), "{{ root.body }}{% for c in comments %}{{ c.body }}{% endfor %}".to_string())].into_iter().collect(),
        }
    }

    #[test]
    fn identite_par_racine_reste_le_format_implicite() {
        let value = serde_json::to_value(derivee()).unwrap();
        assert!(value.get("identity").is_none());
        let d: DerivedConfig = serde_json::from_value(value).unwrap();
        assert_eq!(d.identity, DerivedIdentity::Root);
        let mut d = d;
        d.identity = DerivedIdentity::Content { format: " ".into() };
        assert!(d.validate(&champs(&["content"])).unwrap_err().contains("format"));
        d.identity = DerivedIdentity::Content { format: "texte-v1".into() };
        assert!(d.validate(&champs(&["content"])).is_ok());
        assert_eq!(serde_json::from_value::<DerivedConfig>(serde_json::to_value(&d).unwrap()).unwrap(), d);
    }

    #[test]
    fn une_derivee_coherente_passe() {
        assert!(derivee().validate(&champs(&["content"])).is_ok());
    }

    #[test]
    fn un_champ_rendu_inconnu_est_refuse() {
        let err = derivee().validate(&champs(&["title"])).unwrap_err();
        assert!(err.contains("render.content"), "{err}");
    }

    #[test]
    fn une_regle_ne_peut_pas_s_appeler_root_ni_se_repeter() {
        let mut d = derivee();
        d.gather[0].name = "root".into();
        assert!(d.validate(&champs(&["content"])).unwrap_err().contains("root"));
        let mut d = derivee();
        d.gather.push(d.gather[0].clone());
        assert!(d.validate(&champs(&["content"])).unwrap_err().contains("deux règles"));
    }

    #[test]
    fn pas_de_hashsafe_sur_une_derivee() {
        let config = EntityConfig { fields: champs(&["content"]), derived: Some(derivee()), hashsafe: Some(vec!["content".into()]), ..Default::default() };
        assert!(config.validate().unwrap_err().contains("hashsafe"));
    }

    #[test]
    fn la_config_derivee_se_relit_depuis_le_json() {
        let json = r#"{"from":"Ticket","gather":[{"name":"comments","relation":"HAS_COMMENT","direction":"in","fields":["body"]}],"render":{"title":"{{ root.subject }}"}}"#;
        let d: DerivedConfig = serde_json::from_str(json).unwrap();
        assert_eq!(d.gather[0].direction, GatherDirection::In);
        assert_eq!(d.render["title"], "{{ root.subject }}");
        let sans_direction: GatherRule = serde_json::from_str(r#"{"name":"c","relation":"R"}"#).unwrap();
        assert_eq!(sans_direction.direction, GatherDirection::Out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_chunkless_entity_must_not_claim_a_vector_signal() {
        use crate::search::SearchSignals;
        let base = |signals: SearchSignals, chunked: Option<bool>| {
            let mut fields = HashMap::new();
            fields.insert(
                "name".to_string(),
                SimpleFieldDef { field_type: FieldType::String, is_title: true, is_content: true, ..Default::default() },
            );
            EntityConfig { fields, signals, chunked, ..Default::default() }
        };

        // Sans chunk et sans vecteur : le cas voulu (un nom de symbole).
        assert!(base(SearchSignals::BM25, Some(false)).validate().is_ok());
        // Avec chunks, tout est permis comme avant.
        assert!(base(SearchSignals::HYBRID, None).validate().is_ok());
        assert!(base(SearchSignals::HYBRID, Some(true)).validate().is_ok());

        // Sans chunk **et** avec un signal dont l'index vit sur les chunks :
        // refusé, avec la raison et le remède.
        let e = base(SearchSignals::HYBRID, Some(false)).validate().unwrap_err();
        assert!(e.contains("vector") && e.contains("introuvable") && e.contains("BM25"), "{e}");
        let e = base(SearchSignals::BM25 | SearchSignals::SPARSE, Some(false)).validate().unwrap_err();
        assert!(e.contains("sparse"), "{e}");
    }

    #[test]
    fn default_catalog_config() {
        let config = CatalogConfig::default();
        assert_eq!(config.embedding_dim, 384);
        assert!(config.entities.is_empty());
        assert!(config.knowledge_bases.is_empty());
        assert!(config.flush.auto_flush);
        assert_eq!(config.flush.max_count, 50);
    }

    #[test]
    fn serde_roundtrip() {
        let json_str = r#"{
            "name": "test-catalog",
            "entities": {
                "Document": {
                    "fields": {
                        "title": { "type": "text", "titleFor": "main", "boost": 2.0 },
                        "body": { "type": "text", "contentFor": "main" },
                        "page_count": { "type": "int64" }
                    },
                    "hashsafe": ["title"]
                }
            },
            "relations": {
                "REFERENCES": { "from": "Document", "to": "Document" }
            },
            "knowledgeBases": {
                "main": {
                    "search": "hybrid",
                    "keywordWeight": 0.4,
                    "chunking": { "maxSize": 2000, "overlap": 300 }
                }
            },
            "embeddingDim": 768
        }"#;

        let config: CatalogConfig = serde_json::from_str(json_str).unwrap();
        assert_eq!(config.name.as_deref(), Some("test-catalog"));
        assert_eq!(config.embedding_dim, 768);

        let doc = &config.entities["Document"];
        assert_eq!(doc.hashsafe.as_deref(), Some(&["title".to_string()][..]));

        let title = &doc.fields["title"];
        assert_eq!(title.field_type, FieldType::Text);
        assert_eq!(title.title_for.as_deref(), Some("main"));
        assert_eq!(title.boost, Some(2.0));

        let body = &doc.fields["body"];
        assert!(body.is_chunked());
        assert_eq!(
            body.content_for.as_deref(),
            Some(&["main".to_string()][..])
        );

        let kb = &config.knowledge_bases["main"];
        assert_eq!(kb.signals, crate::search::SearchSignals::HYBRID);
        assert_eq!(kb.keyword_weight, 0.4);
        assert_eq!(kb.chunking.max_size, 2000);
        assert_eq!(kb.chunking.overlap, 300);

        // Roundtrip
        let serialized = serde_json::to_string(&config).unwrap();
        let config2: CatalogConfig = serde_json::from_str(&serialized).unwrap();
        assert_eq!(config2.name, config.name);
        assert_eq!(config2.embedding_dim, config.embedding_dim);
    }

    #[test]
    fn snake_case_keys() {
        let json_str = r#"{
            "knowledge_bases": {
                "kb1": {
                    "keyword_weight": 0.5,
                    "title_boost": 3.0,
                    "content_boost": 1.5
                }
            },
            "embedding_dim": 512
        }"#;

        let config: CatalogConfig = serde_json::from_str(json_str).unwrap();
        assert_eq!(config.embedding_dim, 512);

        let kb = &config.knowledge_bases["kb1"];
        assert_eq!(kb.keyword_weight, 0.5);
        assert_eq!(kb.title_boost, 3.0);
        assert_eq!(kb.content_boost, 1.5);
    }

    #[test]
    fn content_for_single_string() {
        let json_str = r#"{ "type": "text", "contentFor": "main" }"#;
        let field: FieldDef = serde_json::from_str(json_str).unwrap();
        assert_eq!(field.content_for, Some(vec!["main".to_string()]));
    }

    #[test]
    fn content_for_array() {
        let json_str = r#"{ "type": "text", "contentFor": ["main", "summary"] }"#;
        let field: FieldDef = serde_json::from_str(json_str).unwrap();
        assert_eq!(
            field.content_for,
            Some(vec!["main".to_string(), "summary".to_string()])
        );
    }

    #[test]
    fn content_for_absent() {
        let json_str = r#"{ "type": "text" }"#;
        let field: FieldDef = serde_json::from_str(json_str).unwrap();
        assert_eq!(field.content_for, None);
    }

    #[test]
    fn defaults_fill_in() {
        let config: CatalogConfig = serde_json::from_str("{}").unwrap();
        assert_eq!(config.embedding_dim, 384);
        assert!(config.name.is_none());
        assert!(config.entities.is_empty());
        assert!(config.flush.auto_flush);
        assert_eq!(config.flush.embed_batch_size, 32);
    }

    #[test]
    fn field_type_enum_values() {
        for (json_val, expected) in [
            ("\"string\"", FieldType::String),
            ("\"text\"", FieldType::Text),
            ("\"int64\"", FieldType::Int64),
            ("\"double\"", FieldType::Double),
            ("\"boolean\"", FieldType::Boolean),
            ("\"timestamp\"", FieldType::Timestamp),
            ("\"json\"", FieldType::Json),
            ("\"tags\"", FieldType::Tags),
            ("\"choice\"", FieldType::Choice),
        ] {
            let ft: FieldType = serde_json::from_str(json_val).unwrap();
            assert_eq!(ft, expected, "failed for {json_val}");
        }
    }

    #[test]
    fn field_type_pascal_case() {
        for (json_val, expected) in [
            ("\"String\"", FieldType::String),
            ("\"Text\"", FieldType::Text),
            ("\"Int64\"", FieldType::Int64),
            ("\"Integer\"", FieldType::Integer),
            ("\"Double\"", FieldType::Double),
            ("\"Number\"", FieldType::Number),
            ("\"Boolean\"", FieldType::Boolean),
            ("\"Timestamp\"", FieldType::Timestamp),
            ("\"Json\"", FieldType::Json),
            ("\"JSON\"", FieldType::Json),
            ("\"Tags\"", FieldType::Tags),
            ("\"Choice\"", FieldType::Choice),
        ] {
            let ft: FieldType = serde_json::from_str(json_val).unwrap();
            assert_eq!(ft, expected, "failed for {json_val}");
        }
    }

    /// Reproduces the WASM test config exactly as JS sends it (camelCase keys,
    /// PascalCase FieldType values). This was the root cause of the Lucivy
    /// schema panic: "fieldType" key was not recognized, defaulting to String.
    #[test]
    fn js_style_config_deserialization() {
        let json_str = r#"{
            "name": "test-weaver",
            "entities": {
                "Document": {
                    "fields": {
                        "title": { "fieldType": "Text", "titleFor": "main" },
                        "body": { "fieldType": "Text" }
                    }
                }
            },
            "relations": {
                "REFERENCES": { "from": "Document", "to": "Document" }
            },
            "knowledgeBases": { "main": {} },
            "embeddingDim": 4
        }"#;

        let config: CatalogConfig = serde_json::from_str(json_str).unwrap();
        let doc = &config.entities["Document"];
        assert_eq!(doc.fields["title"].field_type, FieldType::Text,
            "title should be Text, not {:?}", doc.fields["title"].field_type);
        assert_eq!(doc.fields["body"].field_type, FieldType::Text,
            "body should be Text, not {:?}", doc.fields["body"].field_type);
    }

    #[test]
    fn chunking_defaults() {
        let c = ChunkingConfig::default();
        assert_eq!(c.max_size, 1500);
        assert_eq!(c.overlap, 200);
        assert_eq!(c.strategy, ChunkStrategy::Semantic);
        assert!(c.fulltext_on_chunks);
    }

    #[test]
    fn flush_config_snake_case() {
        let json_str = r#"{
            "auto_flush": false,
            "max_count": 100,
            "max_delay_ms": 500,
            "embed_batch_size": 64
        }"#;
        let fc: FlushConfig = serde_json::from_str(json_str).unwrap();
        assert!(!fc.auto_flush);
        assert_eq!(fc.max_count, 100);
        assert_eq!(fc.max_delay_ms, 500);
        assert_eq!(fc.embed_batch_size, 64);
    }

    #[test]
    fn relation_with_properties() {
        let json_str = r#"{
            "from": "Author",
            "to": "Book",
            "properties": {
                "role": { "type": "string" }
            }
        }"#;
        let rel: RelationDef = serde_json::from_str(json_str).unwrap();
        assert_eq!(rel.from, "Author");
        assert_eq!(rel.to, "Book");
        let props = rel.properties.unwrap();
        assert!(props.contains_key("role"));
        assert_eq!(props["role"].field_type, FieldType::String);
    }

    // ── Ce que le langage encourage (doc 07 §3) ─────────────────────────

    use crate::search::SearchSignals;

    fn with_content() -> EntityConfig {
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), SimpleFieldDef { is_title: true, ..Default::default() });
        fields.insert("body".to_string(), SimpleFieldDef { is_content: true, ..Default::default() });
        EntityConfig { fields, ..Default::default() }
    }

    /// Même famille que `chunked = false` + vecteur : les chunks seraient
    /// vides, donc l'entité introuvable — en silence.
    #[test]
    fn un_signal_semantique_sans_contenu_est_refuse() {
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), SimpleFieldDef { is_title: true, ..Default::default() });
        let c = EntityConfig { fields, ..Default::default() }; // HYBRID par défaut
        let err = c.validate().unwrap_err();
        assert!(err.contains("vecteur ou sparse"), "{err}");

        // Le même, en BM25 : parfaitement légitime.
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), SimpleFieldDef { is_title: true, ..Default::default() });
        let c = EntityConfig { fields, signals: SearchSignals::BM25, ..Default::default() };
        assert!(c.validate().is_ok());
    }

    /// **Il y a deux façons d'avoir du contenu**, et n'en connaître qu'une
    /// refuse des configurations légitimes. `Note` alimente la base
    /// « knowledge » : son texte part dans les chunks de la KB, pas dans les
    /// siens. `e2e_idempotent_registration::kb_vector_search_survives_migration`
    /// l'a dit à la première passe.
    #[test]
    fn alimenter_une_base_de_connaissances_compte_comme_du_contenu() {
        let mut fields = HashMap::new();
        fields.insert("title".to_string(), SimpleFieldDef {
            title_for: Some("knowledge".into()), ..Default::default()
        });
        fields.insert("content".to_string(), SimpleFieldDef {
            field_type: FieldType::Text,
            content_for: Some(vec!["knowledge".into()]),
            ..Default::default()
        });
        let c = EntityConfig { fields, ..Default::default() }; // HYBRID
        assert!(c.validate().is_ok(), "{:?}", c.validate());
        assert!(!c.has_simple_pipeline(), "pas de contenu à soi…");
        assert!(c.has_kb_participation(), "…mais il alimente une KB");
    }

    #[test]
    fn le_defaut_declare_par_un_modele_est_bm25_seul() {
        let d = EntityConfig::declared();
        assert!(d.signals.bm25());
        assert!(!d.signals.vector(), "un vecteur se demande, il ne s'hérite pas");
        assert!(!d.signals.sparse());
        // Et le défaut de la maison n'a pas changé : le casser casserait les
        // appelants, et il reste raisonnable pour du code écrit à la main.
        assert!(EntityConfig::default().signals.vector());
    }

    #[test]
    fn un_contenu_court_fait_un_chunk_pas_zero() {
        let c = ChunkingConfig::default();
        assert_eq!(c.chunks_for(0), 1);
        assert_eq!(c.chunks_for(10), 1);
        // 1500 - 256 = 1244 caractères utiles.
        assert_eq!(c.chunks_for(1_244), 1);
        assert_eq!(c.chunks_for(1_245), 2);
    }

    #[test]
    fn un_recouvrement_absurde_ne_part_pas_a_l_infini() {
        let c = ChunkingConfig { max_size: 500, overlap: 5_000, title_max_chars: 0, ..Default::default() };
        // Le pas est borné à 1 : le chiffre est énorme, et c'est exactement ce
        // qu'il faut voir avant de payer.
        assert_eq!(c.chunks_for(1_000), 1 + 500);
    }

    /// **Le chiffre du doc 07 §3.1, rendu exécutable.**
    ///
    /// 3 275 symboles, dont le contenu *est* le nom — une vingtaine de
    /// caractères. Sous le défaut de la maison, c'est 3 275 embeddings ;
    /// sous celui d'un schéma déclaré, zéro. Personne n'avait voulu les
    /// premiers.
    #[test]
    fn le_defaut_hybrid_aurait_coute_3275_embeddings() {
        let hybrid = with_content(); // HYBRID
        let cout = hybrid.cost_for(3_275, 20);
        assert_eq!(cout.embeddings, 3_275);

        let declare = EntityConfig { signals: SearchSignals::BM25, ..with_content() };
        assert_eq!(declare.cost_for(3_275, 20).embeddings, 0);

        // Et ce que `Symbol` déclare vraiment : sans chunks du tout.
        let symbole = EntityConfig { signals: SearchSignals::BM25, chunked: Some(false), ..with_content() };
        let c = symbole.cost_for(3_275, 20);
        assert_eq!((c.chunks, c.embeddings), (0, 0));
        assert_eq!(c.fulltext_documents, 3_275, "le plein texte vit sur la table parente");
        eprintln!("[coût] {}", cout.describe("Symbol (HYBRID)"));
        eprintln!("[coût] {}", c.describe("Symbol (déclaré)"));
    }

    /// Le plein texte vit sur la table **parente** — les chunks ne s'y
    /// ajoutent que si on l'a demandé. C'est le piège qui a coûté une nuit.
    #[test]
    fn le_plein_texte_compte_la_table_parente() {
        let mut c = with_content();
        c.chunking.fulltext_on_chunks = false;
        assert_eq!(c.cost_for(100, 10_000).fulltext_documents, 100);
        c.chunking.fulltext_on_chunks = true;
        let cout = c.cost_for(100, 10_000);
        assert_eq!(cout.fulltext_documents, 100 + cout.chunks);
    }

    // ── L'état et ses transitions (doc 07 §4) ───────────────────────────

    fn t(name: &str, from: &str, to: &str) -> Transition {
        Transition { name: name.into(), from: from.into(), to: to.into() }
    }

    /// Le premier usage sera le nôtre : un outil qui passe de brouillon à
    /// promu sur preuve (doc 49, doc 05).
    fn promotion() -> Lifecycle {
        Lifecycle {
            field: "status".into(),
            initial: "draft".into(),
            transitions: vec![
                t("promote", "draft", "promoted"),
                t("demote", "promoted", "draft"),
                t("archive", "promoted", "archived"),
            ],
        }
    }

    fn avec_status() -> HashMap<String, SimpleFieldDef> {
        let mut fields = HashMap::new();
        fields.insert("name".to_string(), SimpleFieldDef { is_title: true, ..Default::default() });
        fields.insert("status".to_string(), SimpleFieldDef::default());
        fields
    }

    #[test]
    fn les_etats_se_deduisent_des_transitions() {
        // Une seule source de vérité : rien à garder en accord.
        assert_eq!(promotion().states(), vec!["archived", "draft", "promoted"]);
    }

    #[test]
    fn une_machine_coherente_passe() {
        assert!(promotion().validate(&avec_status()).is_ok());
    }

    #[test]
    fn un_etat_inatteignable_est_refuse() {
        // Le cas qui ne se voit jamais à la lecture et jamais à l'exécution :
        // la ligne n'y arrive tout simplement pas.
        let mut lc = promotion();
        lc.transitions.push(t("purge", "archived", "purged"));
        lc.transitions.push(t("revive", "limbo", "draft"));
        let err = lc.validate(&avec_status()).unwrap_err();
        assert!(err.contains("inatteignable"), "{err}");
        assert!(err.contains("limbo"), "{err}");
        assert!(!err.contains("purged"), "purged s'atteint par archived : {err}");
    }

    #[test]
    fn le_champ_d_etat_doit_exister_et_etre_une_chaine() {
        let mut fields = avec_status();
        let err = promotion().validate(&HashMap::new()).unwrap_err();
        assert!(err.contains("n'est pas un champ"), "{err}");

        // Une machine à états sur un entier passe le typage et serait fausse
        // à l'écriture.
        fields.insert("status".to_string(), SimpleFieldDef { field_type: FieldType::Integer, ..Default::default() });
        let err = promotion().validate(&fields).unwrap_err();
        assert!(err.contains("String"), "{err}");
    }

    #[test]
    fn deux_transitions_du_meme_nom_sont_refusees() {
        // Le nom est ce qui apparaîtra dans une trace : deux identiques et on
        // ne sait plus laquelle a eu lieu.
        let mut lc = promotion();
        lc.transitions.push(t("promote", "archived", "promoted"));
        let err = lc.validate(&avec_status()).unwrap_err();
        assert!(err.contains("deux transitions"), "{err}");
    }

    #[test]
    fn ce_qu_une_ligne_peut_devenir() {
        let lc = promotion();
        assert!(lc.allows("draft", "promoted").is_some());
        assert!(lc.allows("draft", "archived").is_none(), "on n'archive pas un brouillon");
        assert_eq!(lc.allows("promoted", "archived").map(|t| t.name.as_str()), Some("archive"));
        let depuis_promu: Vec<&str> = lc.next_from("promoted").iter().map(|t| t.name.as_str()).collect();
        assert_eq!(depuis_promu, vec!["demote", "archive"]);
        assert!(lc.next_from("archived").is_empty(), "un état terminal");
    }

    #[test]
    fn une_entite_sans_etat_reste_valide() {
        // La promesse d'usage : ajouter ce champ ne change rien à ce qui existe.
        assert_eq!(EntityConfig::default().lifecycle, None);
        let c = EntityConfig { fields: avec_status(), signals: SearchSignals::BM25, ..Default::default() };
        assert!(c.validate().is_ok());
    }

    #[test]
    fn une_machine_incoherente_fait_echouer_l_entite() {
        // La garde est bien branchée sur `EntityConfig::validate`, pas
        // seulement disponible à côté.
        let mut lc = promotion();
        lc.transitions.push(t("revive", "limbo", "draft"));
        let c = EntityConfig {
            fields: avec_status(),
            signals: SearchSignals::BM25,
            lifecycle: Some(lc),
            ..Default::default()
        };
        assert!(c.validate().unwrap_err().contains("inatteignable"));
    }

    #[test]
    fn une_machine_survit_a_un_aller_retour_json() {
        let c = EntityConfig {
            fields: avec_status(),
            signals: SearchSignals::BM25,
            lifecycle: Some(promotion()),
            ..Default::default()
        };
        let json = serde_json::to_string(&c).unwrap();
        let relu: EntityConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(relu.lifecycle, c.lifecycle);
        // Et une entité sans machine n'écrit pas la clé.
        let nu = EntityConfig { fields: avec_status(), signals: SearchSignals::BM25, ..Default::default() };
        assert!(!serde_json::to_string(&nu).unwrap().contains("lifecycle"));
    }
}

/// Validate recursively before generating DDL (including direct Rust configs).
#[cfg(test)]
mod tests_field_weights_compat {
    use super::EntityConfig;
    use crate::search::SearchOptions;

    /// **Une base déjà en service se relit.** Les configs stockées avant le
    /// pas C (3 octobre 2026) n'ont pas `fieldWeights` : elles doivent se
    /// relire, le champ vide — `#[serde(default)]` au niveau du type le
    /// garantit, et ce test le prouve pour que personne ne l'enlève.
    #[test]
    fn pre_field_weights_json_still_deserializes() {
        let ec: EntityConfig = serde_json::from_str(
            r#"{"fields": {"name": {"fieldType": "string", "isTitle": true}}}"#,
        )
        .expect("une config d'avant le pas C se relit");
        assert!(ec.field_weights.is_empty());

        let options: SearchOptions =
            serde_json::from_str(r#"{"limit": 5}"#).expect("des options d'avant se relisent");
        assert!(options.field_weights.is_empty());
        assert_eq!(options.limit, 5);
    }
}

#[cfg(test)]
mod tests_keep_for {
    use super::*;

    fn avec(v: Option<&str>) -> SnapshotConfig {
        SnapshotConfig {
            fine_scope_via: None,
            scope: vec![],
            fine_scope: vec![],
            max_missing_ratio: 0.5,
            on_missing: OnMissing::Delete,
            keep_for: v.map(str::to_string),
        }
    }

    #[test]
    fn keep_for_se_lit_en_millisecondes() {
        assert_eq!(avec(None).keep_for_ms(), Ok(7 * 24 * 3600 * 1000), "7 jours par défaut");
        assert_eq!(avec(Some("0")).keep_for_ms(), Ok(0));
        assert_eq!(avec(Some("2d")).keep_for_ms(), Ok(2 * 24 * 3600 * 1000));
        assert_eq!(avec(Some("12h")).keep_for_ms(), Ok(12 * 3600 * 1000));
        assert_eq!(avec(Some("30m")).keep_for_ms(), Ok(30 * 60 * 1000));
        assert_eq!(avec(Some(" 45s ")).keep_for_ms(), Ok(45 * 1000));
        for illisible in ["7", "", "d", "-1d", "7w", "1.5d", "99999999999999999d"] {
            assert!(avec(Some(illisible)).keep_for_ms().is_err(), "« {illisible} »");
        }
    }
}

// The rule it tests is the code schema's (`crate::code`): under the `code` feature only.
#[cfg(all(test, feature = "code"))]
mod not_candidate_tests {
    use super::*;
    use crate::connection::CypherValue;

    fn regle() -> NotCandidate {
        crate::code::scope_chunking_with(80).not_candidate.into_iter().next().expect("the code rule")
    }

    fn ligne(t: &str, contenu: &str, doc: &str, langue: &str) -> std::collections::BTreeMap<String, CypherValue> {
        [("scope_type", t), ("content", contenu), ("docstring", doc), ("language", langue)]
            .into_iter()
            .map(|(k, v)| (k.to_string(), CypherValue::String(v.to_string())))
            .collect()
    }

    /// **A container that carries only structure is set aside, whatever its length** (c7, 19 November 2026): the
    /// outer namespace of a real header — a forward declaration in a nested namespace, the folded inner namespace,
    /// closing comments — measures 0 once its structure is out. A function, a `using` or a constant of its own, or a
    /// docstring, keep it a candidate.
    #[test]
    fn a_container_of_pure_structure_is_set_aside_whatever_its_length() {
        let r = regle();
        let structure = "namespace rag3db {\nnamespace main {\nstruct Option;\n}\nnamespace catalog {\nclass RAG3DB_API TableCatalogEntry;\nenum class Kind;\n}\nnamespace binder { … }\n} // namespace rag3db";
        assert!(structure.chars().count() > 80, "the witness is past the old threshold");
        assert!(r.excludes(&ligne("namespace", structure, "", "cpp")), "pure structure is set aside");
        assert!(r.excludes(&ligne("namespace", structure, "", "c")));
        for propre in ["int version();", "using Id = std::uint64_t;", "constexpr int MAX_DEPTH = 40000;"] {
            // Past the threshold by what it carries of its own (seven lines of it), not by its structure.
            let avec = format!("namespace rag3db {{\n{}\n}}", vec![propre; 7].join("\n"));
            assert!(!r.excludes(&ligne("namespace", &avec, "", "cpp")), "a container with {propre} of its own stays a candidate");
        }
        // **The three texts of the bench** (banc, 19 November 2026, on its index under the codeparsers stack): the fold
        // of a nested namespace written `namespace x { …`, its closing comment kept, blank lines; 80 to 83 characters.
        for banc in [
            "namespace rag3db {\nnamespace main { …\nnamespace binder { … // namespace binder\n}",
            "namespace rag3db {\nnamespace catalog { …\nnamespace binder { … // namespace binder\n}",
            "namespace rag3db {\n\nnamespace main { …\n\nnamespace common { … // namespace common\n}",
        ] {
            assert_eq!(r.own_chars(&ligne("namespace", banc, "", "cpp")), 0, "the bench's namespace carries nothing of its own: {banc:?}");
        }
        let doc = "The engine's namespace: every public type of the library, its handles and its states.";
        assert!(!r.excludes(&ligne("namespace", structure, doc, "cpp")), "a documented container stays a candidate");
        // Rust: `mod x;`, `pub mod x {`, a brace alone.
        assert!(r.excludes(&ligne("module", "pub mod a {\nmod b;\npub(crate) mod c { … }\n}", "", "rust")));
        // A language without declared structure is measured whole.
        assert!(!r.excludes(&ligne("module", &"x".repeat(90), "", "python")));
        // Not a container: never set aside.
        assert!(!r.excludes(&ligne("class", "class A;", "", "cpp")));
    }
}
