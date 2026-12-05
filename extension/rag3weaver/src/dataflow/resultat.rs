//! **Le résultat unifié** — le type qui circule sur les ports `Results` de
//! toute la chaîne composable, et ses aides.
//!
//! Venu de `search_strategy.rs` le 18 septembre 2026 (pas D du doc 02) : ce
//! n'est pas la stratégie, c'est l'infrastructure du graphe. Dans son propre
//! module plutôt que dans `port.rs` : `e2e_code` indexe `port.rs` comme
//! corpus vivant, et 300 lignes de plus y diluaient ses correspondances.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::connection::CypherValue;
use crate::search::{AttributedChunk, ChunkInfo, ExploreGraph, SearchResult};

// ─── UnifiedResult ──────────────────────────────────────────────────────────

/// A flat search result type that processors can manipulate directly.
///
/// Combines the fields of `SearchResult` with expansion fields (children, graph).
/// All fields at the same level — no wrapper/composition drilling.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnifiedResult {
    pub uuid: String,
    pub score: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub entity: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<BTreeMap<String, CypherValue>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunk: Option<ChunkInfo>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub chunks: Option<Vec<AttributedChunk>>,
    /// Provenance: `None` = root search result, `Some("HAS_FILE")` = fetched via relation.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub relation: Option<String>,
    /// Children that matched a secondary search (future: SearchRelated).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub matched_children: Option<Vec<UnifiedResult>>,
    /// Children fetched via graph expansion (no search score, just data).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub other_children: Option<Vec<ChildSummary>>,
    /// Graph exploration sub-result.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub graph: Option<ExploreGraph>,
    /// Étiquette du signal qui a produit ce résultat (nom du nœud de recherche
    /// par défaut). C'est ce qui permet à `FuseResultsNode` de retrouver les
    /// listes d'origine après un fan-in sur son port `signals`, et de peser
    /// chaque branche par son nom.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signal: Option<String>,
    /// **Ce que chaque signal a dit de ce résultat** : son score brut et son
    /// rang dans sa propre liste, avant que la fusion n'en garde qu'un
    /// (`score`). Rempli par `FuseResultsNode`, complété par `RerankNode` ;
    /// vide hors fusion. C'est ce que la vue de recherche de l'IDE montre
    /// (docs/12-octobre-2026-recherche/06).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub signals: Vec<SignalScore>,
    /// **Le signal qui a porté la ligne** (8 novembre 2026, ticket du score
    /// non comparable) : parmi `signals`, celui qui pèse le plus dans le rang
    /// fusionné, poids / (k + rang). `score` (le rang fusionné), `chunk.score`
    /// (l'échelle de `chunk.signal`) et les scores bruts de `signals` ne se
    /// comparent pas entre eux ; celui-ci dit d'où vient la place de la ligne.
    /// Rempli par `FuseResultsNode`, remplacé par `RerankNode` quand il
    /// réordonne ; absent hors fusion. Ce n'est pas un score absolu : un seuil
    /// se mesure, sur des prompts étiquetés.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_signal: Option<SignalScore>,
    /// **The other occurrences of the same content** (ticket « les dix premiers de search_code rendent plusieurs
    /// copies d'un même contenu », 14 November 2026): filled by `CollapseCopiesNode`, each with its `uuid` and the
    /// fields it declares (its file and lines); empty elsewhere.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<BTreeMap<String, CypherValue>>,
    /// **A row that cannot carry a vector by design** (its parent has no chunk: a short declaration of a value,
    /// 20 November 2026). The fusion judges it by the signals it can have, not by a zero for the dense one.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub sans_vecteur: bool,
}

/// **Ce que la fusion a dit d'une ligne** : son étiquette, ce que chaque
/// signal en a dit, et celui qui l'a portée. `SearchResult` ne le porte pas :
/// un nœud qui fait l'aller-retour par lui (l'enrichissement) le met de côté
/// et le rend.
#[derive(Debug, Clone, Default)]
pub struct Provenance {
    pub signal: Option<String>,
    pub signals: Vec<SignalScore>,
    pub best_signal: Option<SignalScore>,
    /// La provenance par une relation (`via call` d'un appelant posé par le saut d'appel) : elle traverse
    /// l'enrichissement comme le signal.
    pub relation: Option<String>,
    /// The copies folded under the row (`CollapseCopiesNode`): they cross the enrichment as the signal does.
    pub copies: Vec<BTreeMap<String, CypherValue>>,
}

impl Provenance {
    pub fn of(u: &UnifiedResult) -> Self {
        Self { signal: u.signal.clone(), signals: u.signals.clone(), best_signal: u.best_signal.clone(), relation: u.relation.clone(), copies: u.copies.clone() }
    }

    /// La ligne `r` rendue avec cette provenance.
    pub fn restore(self, r: SearchResult) -> UnifiedResult {
        let mut u = UnifiedResult::from(r);
        u.signal = self.signal;
        u.signals = self.signals;
        u.best_signal = self.best_signal;
        u.relation = self.relation;
        u.copies = self.copies;
        u
    }
}

/// Le score brut d'un signal pour un résultat, et son rang (1 = premier) dans
/// la liste de ce signal.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalScore {
    pub label: String,
    pub score: f64,
    pub rank: usize,
}

impl From<SearchResult> for UnifiedResult {
    fn from(r: SearchResult) -> Self {
        Self {
            uuid: r.uuid,
            score: r.score,
            entity: r.entity,
            data: r.data,
            chunk: r.chunk,
            chunks: r.chunks,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signal: None,
            signals: Vec::new(),
            best_signal: None,
            copies: Vec::new(),
            sans_vecteur: r.sans_vecteur,
        }
    }
}

impl From<UnifiedResult> for SearchResult {
    fn from(u: UnifiedResult) -> Self {
        Self {
            uuid: u.uuid,
            score: u.score,
            entity: u.entity,
            data: u.data,
            chunk: u.chunk,
            chunks: u.chunks,
            sans_vecteur: u.sans_vecteur,
        }
    }
}

// ─── ChildSummary ───────────────────────────────────────────────────────────

/// Lightweight child fetched by FetchRelated (no search score).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChildSummary {
    pub uuid: String,
    pub entity: String,
    pub relation: String,
    pub data: BTreeMap<String, CypherValue>,
}

// ─── Helpers ────────────────────────────────────────────────────────────────

/// Extract source entity type and UUID from a `UnifiedResult`,
/// regardless of whether `ResultMode` was Aggregated or SourceResolved.
///
/// - **SourceResolved**: `entity` is the source type, `uuid` is the source UUID.
/// - **Aggregated** (entité dérivée) : la source est dans
///   `data._source_entity/_source_uuid`, qui gagnent quand ils sont là.
pub fn source_info(result: &UnifiedResult) -> Option<(String, String)> {
    if let Some(data) = result.data.as_ref() {
        if let (Some(entity), Some(uuid)) = (
            data.get("_source_entity").and_then(|v| v.as_str()),
            data.get("_source_uuid").and_then(|v| v.as_str()),
        ) {
            return Some((entity.to_string(), uuid.to_string()));
        }
    }
    let entity = result.entity.as_ref()?;
    Some((entity.clone(), result.uuid.clone()))
}

// ─── Tests ──────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unified_result_from_search_result() {
        let sr = SearchResult { sans_vecteur: false,
            uuid: "u1".into(),
            score: 0.9,
            entity: Some("TreeKB_Index".into()),
            data: None,
            chunk: None,
            chunks: None,
        };
        let ur: UnifiedResult = sr.into();
        assert_eq!(ur.uuid, "u1");
        assert_eq!(ur.score, 0.9);
        assert!(ur.relation.is_none());
        assert!(ur.matched_children.is_none());
        assert!(ur.other_children.is_none());
        assert!(ur.graph.is_none());
    }

    #[test]
    fn search_result_from_unified() {
        let ur = UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            signal: None,
            uuid: "u1".into(),
            score: 0.8,
            entity: Some("File".into()),
            data: None,
            chunk: None,
            chunks: None,
            relation: Some("HAS_FILE".into()),
            matched_children: None,
            other_children: Some(vec![]),
            graph: None,
            signals: Vec::new(),
            best_signal: None,
        };
        let sr: SearchResult = ur.into();
        assert_eq!(sr.uuid, "u1");
        assert_eq!(sr.score, 0.8);
        assert_eq!(sr.entity, Some("File".into()));
    }

    #[test]
    fn source_info_aggregated() {
        let mut data = BTreeMap::new();
        data.insert(
            "_source_entity".into(),
            CypherValue::String("Directory".into()),
        );
        data.insert(
            "_source_uuid".into(),
            CypherValue::String("dir-uuid-123".into()),
        );
        let ur = UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            signal: None,
            uuid: "index-entry-uuid".into(),
            score: 0.7,
            entity: Some("TreeKB_Index".into()),
            data: Some(data),
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signals: Vec::new(),
            best_signal: None,
        };
        let (entity, uuid) = source_info(&ur).unwrap();
        assert_eq!(entity, "Directory");
        assert_eq!(uuid, "dir-uuid-123");
    }

    #[test]
    fn source_info_source_resolved() {
        let ur = UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            signal: None,
            uuid: "dir-uuid-123".into(),
            score: 0.7,
            entity: Some("Directory".into()),
            data: Some(BTreeMap::new()),
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signals: Vec::new(),
            best_signal: None,
        };
        let (entity, uuid) = source_info(&ur).unwrap();
        assert_eq!(entity, "Directory");
        assert_eq!(uuid, "dir-uuid-123");
    }

    /// Sans donnée, l'entité du résultat est la source.
    #[test]
    fn source_info_no_data() {
        let ur = UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            signal: None,
            uuid: "x".into(),
            score: 0.0,
            entity: Some("SomeKB".into()),
            data: None,
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signals: Vec::new(),
            best_signal: None,
        };
        assert_eq!(source_info(&ur), Some(("SomeKB".to_string(), "x".to_string())));
    }
}
