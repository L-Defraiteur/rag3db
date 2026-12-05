//! Rendre des résultats **pour un modèle**, pas pour un programme.
//!
//! Le JSON brut d'une recherche coûte cher : `uuid`, `score` en flottant
//! long, `_content_hash`, le `content` entier de chaque résultat, et — pour
//! un voisin de graphe — **toutes** les colonnes de la table, nulles
//! comprises. Mesuré le 26 août : 370 000 jetons pour trois questions, dont
//! l'essentiel en champs que le modèle ne lit jamais
//! ([doc 11](../../docs/25-aout-2026-18h58/11-gemini-fiches-bornees-mesure.md)).
//!
//! `read` et `grep` rendent du markdown compact depuis le début ; ce nœud
//! fait la même chose pour les résultats. Il est **passe-plat** : le port
//! `results` ressort tel quel, pour qu'un graphe continue à composer (c'est
//! ce qui permet à `search_expand` de contenir `search`), et `text` porte la
//! version lisible.

use crate::connection::CypherValue;
use crate::search_strategy::UnifiedResult;

use super::node::{Node, NodeContext};
use super::node_registry::{Choices, ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue, QueryPayload};

/// Longueur d'un extrait, en caractères.
const DEFAULT_MAX_CHARS: usize = 300;
/// Longueur d'une valeur de champ, en caractères.
const FIELD_CHARS: usize = 120;

/// Une valeur de colonne, si elle vaut la peine d'être montrée.
///
/// `Null` disparaît — c'est la moitié du poids d'un voisin de graphe. Les
/// listes et les cartes aussi : personne ne lit un vecteur d'embedding.
fn scalar(v: &CypherValue) -> Option<String> {
    match v {
        CypherValue::String(s) if s.is_empty() => None,
        CypherValue::String(s) => Some(ellipsize(s, FIELD_CHARS)),
        CypherValue::Int(i) => Some(i.to_string()),
        CypherValue::Float(f) => Some(format!("{f:.4}")),
        CypherValue::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn ellipsize(s: &str, max: usize) -> String {
    let clean = s.replace(['\n', '\r'], " ");
    let clean = clean.trim();
    if clean.chars().count() <= max {
        return clean.to_string();
    }
    let cut: String = clean.chars().take(max).collect();
    format!("{cut}…")
}

/// Les champs internes du moteur — jamais pour le modèle.
fn is_internal(key: &str) -> bool {
    key.starts_with('_')
}

/// Les champs que le rendu consomme lui-même : ils deviennent le lien, le
/// titre hiérarchique ou l'en-tête de groupe, et ne sont donc pas répétés
/// dans la liste des champs.
const CONSUMED: [&str; 15] = [
    "file_path", "path", "start_line", "end_line", "parent_name", "language",
    // Une empreinte de 64 caractères hexadécimaux sur chaque voisin : elle ne
    // dit rien à un modèle, et elle coûte plus que la ligne qui la porte.
    "content_hash",
    // Le corps d'un scope : il est déjà dans l'extrait, en dessous. L'avoir
    // aussi en `content=…` le fait payer deux fois, tronqué différemment.
    "content",
    // Les coordonnées : elles servent à identifier, à filtrer et à écrire le
    // chemin — jamais à être récitées à côté de lui.
    "source", "repo", "repo_path", "revision",
    // Promus : ils ont leur place dans la fiche (`📝`, `🔹`, le type entre
    // parenthèses), pas dans la liste des colonnes restantes.
    "docstring", "signature", "scope_type",
];

/// **Par rapport à quoi on écrit un chemin.**
///
/// Le stockage est relatif à la racine de la source, en « / » (depuis le
/// 11 octobre 2026, `workspace_path`) ; l'affichage, lui, est un point de
/// vue, et il change à chaque tour de boucle sans que rien ne soit
/// réindexé. C'est la quatrième des quatre notions qui s'appelaient toutes
/// « racine », et la seule qui ait le droit de bouger si souvent.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum PathLens {
    /// Le chemin **dans son dépôt** quand on le connaît — `repo_path` est
    /// déjà stocké, donc c'est gratuit — et le chemin rangé sinon.
    #[default]
    Origin,
    /// Depuis un préfixe **relatif à la racine** (le répertoire courant de
    /// l'agent, ramené à la racine) : « montre-moi les chemins d'ici ». Le
    /// préfixe vide : le chemin rangé.
    From(String),
    /// Tel qu'il est rangé : relatif à la racine de la source.
    Absolute,
}

impl PathLens {
    /// Le chemin d'un résultat, vu par cette lentille.
    fn path_of(&self, data: Option<&Data>) -> Option<String> {
        let stored = text_field(data, "file_path").or_else(|| text_field(data, "path"))?;
        Some(match self {
            Self::Absolute => stored,
            Self::Origin => text_field(data, "repo_path").unwrap_or(stored),
            Self::From(prefix) => {
                let p = crate::workspace_path::slash(prefix);
                if p.is_empty() {
                    return Some(stored);
                }
                match stored.strip_prefix(&format!("{p}/")) {
                    // Hors du préfixe : on rend le chemin rangé plutôt qu'un
                    // chemin faux. Un `../../..` serait juste et illisible.
                    None => stored,
                    Some(rest) if rest.is_empty() => stored,
                    Some(rest) => rest.to_string(),
                }
            }
        })
    }
}

type Data = std::collections::BTreeMap<String, CypherValue>;

fn text_field(data: Option<&Data>, key: &str) -> Option<String> {
    match data?.get(key) {
        Some(CypherValue::String(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    }
}

fn int_field(data: Option<&Data>, key: &str) -> Option<i64> {
    match data?.get(key) {
        Some(CypherValue::Int(i)) => Some(*i),
        _ => None,
    }
}

/// `port.rs:101-140` — de quoi lancer `read(path, offset)` sans réfléchir.
/// C'est la forme que tout le monde sait lire, et la seule que le modèle
/// peut réutiliser telle quelle.
fn location(data: Option<&Data>, lens: &PathLens) -> Option<String> {
    let path = lens.path_of(data)?;
    match (int_field(data, "start_line"), int_field(data, "end_line")) {
        (Some(a), Some(b)) if b > a => Some(format!("{path}:{a}-{b}")),
        (Some(a), _) => Some(format!("{path}:{a}")),
        _ => Some(path),
    }
}

/// Le séparateur de portée de la langue : `Classe.methode` en Python et en
/// JavaScript, `Classe::methode` ailleurs. Détail, mais c'est ce qu'un
/// humain écrirait, donc ce qu'un modèle reconnaît.
fn scope_sep(data: Option<&Data>) -> &'static str {
    match text_field(data, "language").as_deref() {
        Some("python" | "javascript" | "typescript" | "ruby" | "java" | "csharp" | "go") => ".",
        _ => "::",
    }
}

/// Le nom d'un résultat : ce qu'un humain citerait.
fn title_of(
    data: Option<&std::collections::BTreeMap<String, CypherValue>>,
    uuid: &str,
    lens: &PathLens,
) -> String {
    let Some(data) = data else { return uuid.chars().take(8).collect() };
    for key in ["_title", "name", "title", "path", "file_path", "summary", "content"] {
        // Le titre d'un fichier **est** son chemin : il passe donc par la
        // lentille comme le reste.
        if matches!(key, "path" | "file_path") {
            if let Some(p) = lens.path_of(Some(data)) {
                return ellipsize(&p, 80);
            }
            continue;
        }
        if let Some(CypherValue::String(s)) = data.get(key) {
            if !s.is_empty() {
                return ellipsize(s, 80);
            }
        }
    }
    uuid.chars().take(8).collect()
}

/// Les champs à montrer, dans l'ordre du schéma, sans le titre ni les
/// internes ni les vides.
fn fields_of(
    data: Option<&std::collections::BTreeMap<String, CypherValue>>,
    title: &str,
    labelled: &[&str],
) -> Vec<String> {
    let Some(data) = data else { return Vec::new() };
    data.iter()
        .filter(|(k, _)| !is_internal(k) && !CONSUMED.contains(&k.as_str()))
        .filter(|(k, _)| !labelled.contains(&k.as_str()))
        .filter_map(|(k, v)| scalar(v).map(|s| (k, s)))
        .filter(|(_, s)| s != title)
        .map(|(k, s)| format!("{k}={s}"))
        .collect()
}

/// La clé de regroupement : le parent, dans son fichier. Vide = pas de
/// groupe.
fn group_key(r: &UnifiedResult, lens: &PathLens) -> Option<(String, String)> {
    // Par arête quand `GroupFrameNode` a posé le parent ; par nom sinon.
    if let Some(uuid) = text_field(r.data.as_ref(), crate::dataflow::search_nodes::FRAME_UUID) {
        return Some((String::new(), format!("@{uuid}")));
    }
    let parent = text_field(r.data.as_ref(), "parent_name")?;
    let file = lens.path_of(r.data.as_ref()).unwrap_or_default();
    Some((file, parent))
}

// ─── Le modèle de vue ───────────────────────────────────────────────────────

/// **Ce que le gabarit voit.**
///
/// La séparation est nette et c'est tout l'intérêt : Rust décide *quoi*
/// montrer — la lentille de chemin, le regroupement, les champs internes qui
/// disparaissent, les extraits bornés — et le gabarit décide *comment*. La
/// forme d'une fiche de recherche change beaucoup plus vite que le moteur ;
/// elle n'a rien à faire dans un `format!`.
#[derive(Debug, Clone, serde::Serialize)]
pub struct ResultsView {
    /// Full structured results for lossless product-specific templates.
    pub payload: serde_json::Value,
    /// Le texte cherché, quand le nœud le reçoit sur son port `query`.
    pub query: Option<String>,
    /// L'entité ou la base où l'on a cherché.
    pub target: Option<String>,
    pub count: usize,
    pub results: Vec<ResultView>,
    /// Le décompte par type, dans l'ordre décroissant.
    pub types: Vec<TypeCount>,
    /// Vrai si au moins un résultat a un voisin — de quoi décider d'écrire la
    /// section « graphe » sans la parcourir deux fois.
    pub has_graph: bool,
    /// Ce que le domaine de travail ne montre pas, en une phrase.
    pub domain: Option<String>,
    /// What was searched, when `exclude`, `must` or `phrase` narrowed it (`cherché : « … » ; sans « … » ; …`).
    pub searched: Option<String>,
    /// **Ce que le moteur a dit de cette recherche.** « La recherche floue
    /// ignore les séparateurs », un regex sans littéral, une attribution de
    /// chunk douteuse. Vide la plupart du temps ; quand ça ne l'est pas, c'est
    /// souvent la raison pour laquelle il n'y a aucun résultat.
    ///
    /// Sans ce champ, l'avertissement existait — le moteur le remplissait
    /// fidèlement — et personne ne le lisait (issue 02 du 29 août 2026).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub warnings: Vec<String>,
    /// **La ligne d'état de l'index**, extraite des avertissements par son
    /// préfixe ([`crate::search::INDEX_STATUS_PREFIX`]) et rendue EN TÊTE
    /// de fiche : les deux passes d'agent ont montré qu'aucun modèle ne
    /// relaie un ⚠ en pied de fiche. Index prêt = pas de ligne, rien ne
    /// change.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    /// **Ce que valent ces lignes**, dit par l'outil (`provenance=` du nœud) :
    /// « lu par l'analyseur, pas par un compilateur ». Un gabarit la rend.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
    /// Le total compté par un Plan (son entrée `total`), quand il est branché.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total: Option<serde_json::Value>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ResultView {
    pub rank: usize,
    /// `Classe::methode` quand le parent est connu.
    pub title: String,
    /// Le nom seul.
    pub name: String,
    pub entity: String,
    /// `function`, `class`, `struct`… — le `scope_type` du code, quand il existe.
    pub kind: Option<String>,
    /// Déjà arrondi : un gabarit n'a pas à savoir formater un flottant.
    pub score: String,
    pub signal: Option<String>,
    pub relation: Option<String>,
    /// `port.rs:120-140` — de quoi lancer un `read` sans réfléchir.
    pub location: Option<String>,
    /// Le chemin seul, sans les lignes.
    pub path: Option<String>,
    /// Where the same content is too (`port.rs:12-30`), folded under this result by `CollapseCopiesNode`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<String>,
    pub signature: Option<String>,
    pub doc: Option<String>,
    /// Les colonnes restantes, `clé=valeur`, sans les internes ni les nulles.
    pub fields: Vec<String>,
    /// Les libellés déclarés pour les valeurs de champs de ce résultat
    /// (`EntityConfig.value_labels`) — rendus « (test) » à côté du nom ;
    /// le champ source ne repart pas dans `fields`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub labels: Vec<String>,
    pub snippets: Vec<String>,
    pub more_snippets: usize,
    /// Présent **seulement sur le premier** d'un groupe : c'est lui qui porte
    /// l'en-tête.
    pub group: Option<GroupView>,
    /// Les voisins, regroupés par relation.
    pub relations: Vec<RelationGroup>,
    pub matched: Vec<MatchedView>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct GroupView {
    pub title: String,
    pub file: String,
    pub count: usize,
    /// Le cadre : le champ déclaré du parent (`impl Catalog {`), quand
    /// l'entité a un `group_by`.
    pub frame: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct RelationGroup {
    pub relation: String,
    pub items: Vec<NeighbourView>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct NeighbourView {
    pub entity: String,
    pub title: String,
    pub location: Option<String>,
    pub fields: Vec<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct MatchedView {
    pub entity: String,
    pub title: String,
    pub score: String,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct TypeCount {
    pub name: String,
    pub count: usize,
}

/// **Assez de décimales pour que l'étoile serve à quelque chose.**
///
/// Deux décimales conviennent à BM25 (`14.19`, `0.92`) et écrasent la fusion :
/// un score RRF vaut `poids / (60 + rang)`, donc quatre résultats sortaient
/// tous à `★ 0.01`. Un modèle qui lit quatre fois le même nombre n'apprend
/// rien — autant ne rien écrire.
///
/// On **ne normalise pas** sur le meilleur : mettre le premier à `1.00`
/// laisserait croire à une correspondance parfaite là où les quatre peuvent
/// être mauvais. On augmente la précision jusqu'à ce que les valeurs se
/// distinguent, et on s'arrête là.
fn score_scale(scores: &[f64]) -> usize {
    for decimals in 2..=5 {
        let mut rendered: Vec<String> = scores.iter().map(|s| format!("{s:.decimals$}")).collect();
        let before = rendered.len();
        rendered.sort();
        rendered.dedup();
        if rendered.len() == before {
            return decimals;
        }
    }
    5
}

/// Construit la vue : l'ordre de sortie, les groupes, les champs retenus.
///
/// Le regroupement **réordonne** — les groupes sortent dans l'ordre de leur
/// meilleur score, la numérotation reste globale, et un résultat seul dans son
/// groupe n'a pas d'en-tête. **Dans un groupe, l'ordre du code** (Lucie, 23
/// novembre 2026 : « si c'est dans l'ordre naturel du code, ok ») : les membres
/// suivent leurs lignes, et des scopes collés n'ont qu'un lieu, celui du bloc
/// (« un seul wrapper de lignes »).
pub fn build_view(
    results: &[UnifiedResult],
    max_chars: usize,
    group: bool,
    lens: &PathLens,
) -> ResultsView {
    build_view_with(results, max_chars, group, lens, None)
}

/// La même, en connaissant la configuration des entités : c'est elle qui dit
/// si un extrait a des lignes de fichier ou si c'est une fiche.
pub fn build_view_with(
    results: &[UnifiedResult],
    max_chars: usize,
    group: bool,
    lens: &PathLens,
    configs: Option<&std::collections::HashMap<String, crate::config::EntityConfig>>,
) -> ResultsView {
    let mut order: Vec<usize> = (0..results.len()).collect();
    let mut header_at: std::collections::HashMap<usize, GroupView> = std::collections::HashMap::new();
    // The location of a block of scopes that touch, on its first; `None` on the others of the block.
    let mut block_location: std::collections::HashMap<usize, Option<String>> = std::collections::HashMap::new();
    if group {
        // Un groupe par (fichier, parent) ; sans parent, chacun le sien.
        let mut groups: Vec<(Option<(String, String)>, Vec<usize>)> = Vec::new();
        for (i, r) in results.iter().enumerate() {
            let key = group_key(r, lens);
            match key.as_ref().and_then(|k| groups.iter_mut().find(|(g, _)| g.as_ref() == Some(k))) {
                Some((_, members)) => members.push(i),
                None => groups.push((key, vec![i])),
            }
        }
        order.clear();
        for (key, mut members) in groups {
            if key.is_some() && members.len() > 1 {
                // The order of the code: by first line, the score's order for scopes without lines.
                members.sort_by_key(|&m| int_field(results[m].data.as_ref(), "start_line").unwrap_or(i64::MAX));
                let lines = |m: usize| Some((int_field(results[m].data.as_ref(), "start_line")?, int_field(results[m].data.as_ref(), "end_line")?));
                let mut k = 0;
                while k < members.len() {
                    let Some((start, mut end)) = lines(members[k]) else { k += 1; continue };
                    let mut last = k;
                    while let Some((s2, e2)) = members.get(last + 1).and_then(|&m| lines(m)) {
                        if s2 > end + 1 {
                            break;
                        }
                        end = end.max(e2);
                        last += 1;
                    }
                    if last > k {
                        let path = lens.path_of(results[members[k]].data.as_ref());
                        block_location.insert(members[k], path.map(|p| format!("{p}:{start}-{end}")));
                        for &m in &members[k + 1..=last] {
                            block_location.insert(m, None);
                        }
                    }
                    k = last + 1;
                }
            }
            if let (Some((file, parent)), true) = (key, members.len() > 1) {
                let premier = &results[members[0]];
                let (title, file) = match text_field(premier.data.as_ref(), crate::dataflow::search_nodes::FRAME_TITLE) {
                    Some(t) => (t, lens.path_of(premier.data.as_ref()).unwrap_or_default()),
                    None => (parent, file),
                };
                let frame = text_field(premier.data.as_ref(), crate::dataflow::search_nodes::FRAME_TEXT)
                    .map(|f| ellipsize(&f, FIELD_CHARS));
                header_at.insert(members[0], GroupView { title, file, count: members.len(), frame });
            }
            order.extend(members);
        }
    }

    // Deux résultats *peuvent* légitimement avoir le même score ; c'est
    // seulement quand ils s'écrasent tous qu'il faut plus de précision.
    let decimals = score_scale(&results.iter().map(|r| r.score).collect::<Vec<_>>());

    let mut views = Vec::with_capacity(order.len());
    let mut types: Vec<TypeCount> = Vec::new();
    let mut has_graph = false;
    for (rank, &i) in order.iter().enumerate() {
        let r = &results[i];
        let name = title_of(r.data.as_ref(), &r.uuid, lens);
        let title = match text_field(r.data.as_ref(), "parent_name") {
            Some(parent) if parent != name => format!("{parent}{}{name}", scope_sep(r.data.as_ref())),
            _ => name.clone(),
        };
        let entity = r.entity.as_deref().unwrap_or("?").to_string();
        let kind = text_field(r.data.as_ref(), "scope_type");

        // Le décompte par type : le `scope_type` s'il existe, l'entité sinon.
        let bucket = kind.clone().unwrap_or_else(|| entity.clone());
        match types.iter_mut().find(|t| t.name == bucket) {
            Some(t) => t.count += 1,
            None => types.push(TypeCount { name: bucket, count: 1 }),
        }

        let signature = text_field(r.data.as_ref(), "signature").map(|s| ellipsize(&s, FIELD_CHARS));

        // Un extrait qui répète le titre ou la signature ne dit rien de plus,
        // et il le dit sur deux lignes. C'est le cas de tous les scopes d'une
        // ligne — une signature de fonction *est* son contenu.
        let redundant = |text: &str| {
            text.is_empty() || text == name || Some(text) == signature.as_deref()
        };

        let mut snippets = Vec::new();
        let mut more_snippets = 0;
        if let Some(chunk) = &r.chunk {
            let text = ellipsize(&chunk.text, max_chars);
            if !redundant(&text) {
                snippets.push(text);
            }
        }
        if let Some(chunks) = &r.chunks {
            for c in chunks.iter().take(3) {
                let text = ellipsize(&c.text, max_chars);
                if !redundant(&text) {
                    snippets.push(text);
                }
            }
            more_snippets = chunks.len().saturating_sub(3);
        }

        // Les voisins, regroupés par relation — l'ordre de première apparition.
        let mut relations: Vec<RelationGroup> = Vec::new();
        for child in r.other_children.iter().flatten() {
            let child_title = title_of(Some(&child.data), &child.uuid, lens);
            // Un `File` a pour titre son chemin : le répéter en « @ … » ne
            // dit rien de plus.
            let loc = location(Some(&child.data), lens).filter(|l| *l != child_title);
            let view = NeighbourView {
                entity: child.entity.clone(),
                fields: fields_of(Some(&child.data), &child_title, &[]),
                location: loc,
                title: child_title,
            };
            match relations.iter_mut().find(|g| g.relation == child.relation) {
                Some(g) => g.items.push(view),
                None => relations.push(RelationGroup { relation: child.relation.clone(), items: vec![view] }),
            }
        }
        has_graph |= !relations.is_empty();

        let matched = r
            .matched_children
            .iter()
            .flatten()
            .map(|child| MatchedView {
                entity: child.entity.as_deref().unwrap_or("?").to_string(),
                title: title_of(child.data.as_ref(), &child.uuid, lens),
                score: format!("{:.decimals$}", child.score),
            })
            .collect();

        // Les libellés déclarés pour cette entité : « (test) » plutôt que
        // `test_role=case`, et le champ source consommé.
        let (labels, labelled_fields): (Vec<String>, Vec<&str>) = configs
            .and_then(|c| r.entity.as_deref().and_then(|e| c.get(e)))
            .map(|config| {
                let mut out = Vec::new();
                let mut used = Vec::new();
                for (field, table) in &config.value_labels {
                    used.push(field.as_str());
                    if let Some(CypherValue::String(v)) =
                        r.data.as_ref().and_then(|d| d.get(field))
                    {
                        if let Some(label) = table.get(v) {
                            out.push(label.clone());
                        }
                    }
                }
                (out, used)
            })
            .unwrap_or_default();
        views.push(ResultView {
            rank: rank + 1,
            name: name.clone(),
            labels,
            fields: fields_of(r.data.as_ref(), &name, &labelled_fields),
            title,
            entity,
            kind,
            score: format!("{:.decimals$}", r.score),
            signal: r.signal.clone(),
            relation: r.relation.clone(),
            location: block_location.remove(&i).unwrap_or_else(|| location(r.data.as_ref(), lens)),
            path: lens.path_of(r.data.as_ref()),
            copies: r.copies.iter().filter_map(|c| location(Some(c), lens)).collect(),
            signature,
            doc: text_field(r.data.as_ref(), "docstring").map(|s| ellipsize(&s, max_chars)),
            snippets,
            more_snippets,
            group: header_at.remove(&i),
            relations,
            matched,
        });
    }
    types.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(&b.name)));

    ResultsView {
        payload: payload_view(serde_json::to_value(results).expect("serializable results"), configs),
        query: None,
        target: None,
        status: None,
        count: results.len(),
        results: views,
        types,
        has_graph,
        domain: None,
        searched: None,
        warnings: Vec::new(),
        provenance: None,
        total: None,
    }
}

// ─── Les gabarits ───────────────────────────────────────────────────────────

/// La fiche par défaut, reprise de la maquette d'origine (`LR_CodeRag`,
/// `BRAIN_SEARCH_OUTPUT_PROPOSAL.md`).
pub const DEFAULT_TEMPLATE: &str = include_str!("../../templates/render/results.md.jinja");
/// Une ligne par résultat — trois fois moins cher en jetons.
pub const COMPACT_TEMPLATE: &str = include_str!("../../templates/render/compact.md.jinja");

/// Les gabarits fournis, par nom.
pub fn builtin_template(name: &str) -> Option<&'static str> {
    match name {
        "" | "default" | "results" => Some(DEFAULT_TEMPLATE),
        "compact" => Some(COMPACT_TEMPLATE),
        "tree" => Some(include_str!("../../templates/render/tree.md.jinja")),
        "schema" => Some(SCHEMA_TEMPLATE),
        // Le plan d'un fichier, rendu par l'outil livré `outline`.
        "outline" => Some(include_str!("../../templates/render/outline.md.jinja")),
        _ => None,
    }
}

/// **La carte du graphe, en Mermaid.**
///
/// En Mermaid et pas en tableau parce que la chose décrite *est* un graphe, et
/// parce que c'est déjà la langue dans laquelle les outils sont écrits : un
/// agent qui lit une fiche d'outil lit du Mermaid, il n'a pas une seconde
/// grammaire à apprendre.
pub const SCHEMA_TEMPLATE: &str = include_str!("../../templates/render/schema.md.jinja");

/// Où chercher les gabarits écrits à la main. Défaut : `templates/render/`
/// depuis le répertoire courant.
pub const TEMPLATES_DIR_ENV: &str = "RAG3WEAVER_RENDER_TEMPLATES";

fn templates_dir() -> std::path::PathBuf {
    std::env::var_os(TEMPLATES_DIR_ENV)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("templates/render"))
}

/// **Ce que `template=` veut dire**, dans l'ordre où on essaie :
/// un nom fourni, puis — si ça ressemble à du Jinja — la source elle-même,
/// puis un gabarit posé dans `templates/render/<nom>.md.jinja`.
///
/// **Un nom, pas un chemin.** `template=` est une configuration de nœud, et un
/// graphe peut être écrit par un modèle : accepter un chemin quelconque ferait
/// de ce champ une lecture de fichier arbitraire, rendue au modèle, qui
/// contournerait le domaine de travail par lequel passent `read` et `grep`.
/// Le séparateur et le `..` sont donc refusés, et la lecture est confinée au
/// répertoire des gabarits.
pub fn resolve_template(spec: &str) -> Result<std::borrow::Cow<'static, str>, String> {
    resolve_template_in(spec, &templates_dir())
}

/// [`resolve_template`], le répertoire des gabarits en paramètre.
pub fn resolve_template_in(spec: &str, templates_dir: &std::path::Path) -> Result<std::borrow::Cow<'static, str>, String> {
    if let Some(builtin) = builtin_template(spec) {
        return Ok(std::borrow::Cow::Borrowed(builtin));
    }
    if spec.contains("{{") || spec.contains("{%") {
        return Ok(std::borrow::Cow::Owned(spec.to_string()));
    }
    if spec.contains('/') || spec.contains('\\') || spec.contains("..") {
        return Err(format!(
            "gabarit '{spec}' : un nom, pas un chemin — les gabarits écrits à la main vivent dans {} (voir ${TEMPLATES_DIR_ENV})",
            templates_dir.display()
        ));
    }
    let chemin = templates_dir.join(format!("{spec}.md.jinja"));
    // **Le gabarit livré du même nom, sinon** (8 novembre 2026, essai 3 de c7 : le
    // crochet d'edit_file d'un hôte lancé hors du crate ne trouvait pas
    // `motif-ailleurs`, « ni un nom fourni, ni du Jinja »). Le dossier des
    // gabarits se lit d'abord : une copie locale garde la main ; le binaire
    // embarque `templates/render/` pour tout hôte, d'où qu'il soit lancé.
    std::fs::read_to_string(&chemin).map(std::borrow::Cow::Owned).or_else(|e| {
        crate::builtin_templates::get(&format!("render/{spec}.md.jinja"))
            .and_then(|b| std::str::from_utf8(b).ok())
            .map(std::borrow::Cow::Borrowed)
            .ok_or_else(|| format!(
                "gabarit '{spec}' : ni un nom fourni (default, compact), ni du Jinja, ni {} ({e}), ni un gabarit livré (templates/render/{spec}.md.jinja)",
                chemin.display()
            ))
    })
}

/// Format a JSON value as a tree without shortening domain values or arrays.
/// Scalar siblings share one line; complex children remain explicit branches.
/// This is a view only: graph payloads are never modified.
/// La clé sous laquelle la vue range l'extrait d'un résultat, à la place de
/// son `chunk`.
const EXCERPT: &str = "excerpt";

/// **La vue d'un payload** : le même, sauf le `chunk` de chaque résultat,
/// remplacé par son extrait (voir [`excerpt`]). Le JSON des programmes, lui,
/// garde les chunks tels quels : seule la vue change.
fn payload_view(
    mut payload: serde_json::Value,
    configs: Option<&std::collections::HashMap<String, crate::config::EntityConfig>>,
) -> serde_json::Value {
    let Some(items) = payload.as_array_mut() else { return payload };
    for item in items {
        let Some(objet) = item.as_object_mut() else { continue };
        let Some(chunk) = objet.remove("chunk") else { continue };
        let config = objet.get("entity").and_then(|e| e.as_str()).and_then(|e| configs.and_then(|c| c.get(e)));
        if let Some(texte) = excerpt(&chunk, objet.get("data").and_then(|d| d.as_object()), config) {
            objet.insert(EXCERPT.into(), serde_json::Value::String(texte));
        }
    }
    payload
}

/// Les replis d'un champ (voir [`crate::config::SourceLines::folds`]) :
/// `(ligne du champ, première, dernière ligne du fichier)`. `None` pour `?`,
/// un champ dont les lignes ne sont pas celles du fichier.
fn parse_folds(texte: &str) -> Option<Vec<(usize, usize, usize)>> {
    if texte.trim() == "?" {
        return None;
    }
    let mut replis = Vec::new();
    for morceau in texte.split(',').map(str::trim).filter(|m| !m.is_empty()) {
        let (ligne, empan) = morceau.split_once(':')?;
        let (a, b) = empan.split_once('-')?;
        replis.push((ligne.parse().ok()?, a.parse().ok()?, b.parse().ok()?));
    }
    Some(replis)
}

/// **L'extrait d'un chunk, tel qu'on peut le croire.**
///
/// Une fiche (`contentKind: record`) n'a ni lignes ni bornes : pas d'extrait
/// quand il répète un champ déjà rendu, le texte seul sinon.
///
/// Un document a des lignes, mais celles du chunk comptent depuis le début
/// **de son champ**, depuis 0. Montrées à côté d'un chemin, elles enverraient
/// un `replace` ailleurs. Alors : quand l'entité déclare `sourceLines`, que
/// la découpe est par lignes et que le texte du chunk est **exactement** les
/// lignes annoncées du champ rendu, on écrit les lignes du fichier, à partir
/// de 1, en tenant compte des enfants repliés (`⟨142-168⟩`). `… 125` en haut
/// dit qu'il y a du texte avant, `125` seul que l'extrait commence au début ;
/// de même en bas. Sinon, aucun numéro : le texte, et `…` là où il est coupé.
/// Lucie, 27 septembre 2026.
fn excerpt(
    chunk: &serde_json::Value,
    data: Option<&serde_json::Map<String, serde_json::Value>>,
    config: Option<&crate::config::EntityConfig>,
) -> Option<String> {
    use crate::config::{ChunkStrategy, ContentKind};
    let texte = chunk.get("text").and_then(|t| t.as_str()).unwrap_or("").trim_end();
    if texte.trim().is_empty() {
        return None;
    }
    let chaine = |k: &str| data.and_then(|d| d.get(k)).and_then(|v| v.as_str());
    let entier = |k: &str| data.and_then(|d| d.get(k)).and_then(|v| v.as_u64()).map(|n| n as usize);
    let kind = config.map(|c| c.content_kind).unwrap_or_default();
    if kind == ContentKind::Record {
        let repete = data.is_some_and(|d| d.values().any(|v| v.as_str().is_some_and(|s| s.trim() == texte.trim())));
        return (!repete).then(|| texte.to_string());
    }

    // Les lignes du fichier, si elles sont prouvées.
    if let Some((config, sl)) = config.and_then(|c| c.source_lines.as_ref().map(|sl| (c, sl))) {
        let replis = match sl.folds.as_deref() {
            Some(champ) => parse_folds(chaine(champ).unwrap_or("")),
            None => Some(Vec::new()),
        };
        let debut_fichier = match sl.start_line.as_deref() {
            Some(champ) => entier(champ),
            None => Some(1),
        };
        let champ = chaine(&sl.field);
        let k0 = chunk.get("startLine").and_then(|v| v.as_u64()).map(|n| n as usize);
        if let (Some(replis), Some(debut), Some(champ), Some(k0), ChunkStrategy::Lines) =
            (replis, debut_fichier, champ, k0, &config.chunking.strategy)
        {
            let lignes: Vec<&str> = champ.lines().collect();
            let extrait: Vec<&str> = texte.lines().collect();
            let n = extrait.len();
            let exact = k0 + n <= lignes.len()
                && extrait.iter().zip(&lignes[k0..k0 + n]).all(|(a, b)| a.trim_end() == b.trim_end());
            if exact {
                let repli_a = |k: usize| replis.iter().find(|(l, _, _)| *l == k);
                let fichier = |k: usize| {
                    debut + k + replis.iter().filter(|(l, _, _)| *l < k).map(|(_, a, b)| b - a).sum::<usize>()
                };
                let k1 = k0 + n - 1;
                let premiere = fichier(k0);
                let derniere = repli_a(k1).map(|(_, _, b)| *b).unwrap_or_else(|| fichier(k1));
                let mut out = vec![if k0 > 0 { format!("… {premiere}") } else { premiere.to_string() }];
                for (i, ligne) in extrait.iter().enumerate() {
                    match repli_a(k0 + i) {
                        Some((_, a, b)) => out.push(format!("{ligne}   ⟨{a}-{b}⟩")),
                        None => out.push(ligne.to_string()),
                    }
                }
                let reste = lignes[k1 + 1..].iter().any(|l| !l.trim().is_empty());
                out.push(if reste { format!("… {derniere}") } else { derniere.to_string() });
                return Some(out.join("\n"));
            }
        }
    }

    // Sans lignes sûres : le texte, et `…` là où il est coupé. Retrouvé dans
    // un champ rendu, on sait où ; sinon, on le suppose coupé.
    let place = data.and_then(|d| {
        d.values().filter_map(|v| v.as_str()).find_map(|s| s.find(texte).map(|p| (s, p)))
    });
    let (avant, apres) = match place {
        Some((s, p)) => (!s[..p].trim().is_empty(), !s[p + texte.len()..].trim().is_empty()),
        None => (chunk.get("startChar").and_then(|v| v.as_u64()).unwrap_or(0) > 0, true),
    };
    if !avant && !apres && place.is_some() {
        // Tout le champ : il est déjà rendu.
        return None;
    }
    let mut out = Vec::new();
    if avant {
        out.push("…");
    }
    out.push(texte);
    if apres {
        out.push("…");
    }
    Some(out.join("\n"))
}

pub fn structured_tree(value: &serde_json::Value) -> String {
    use serde_json::Value;
    fn scalar(v: &Value) -> Option<String> {
        match v {
            Value::Object(_) => None,
            Value::Array(xs) if xs.iter().any(|x| x.is_object() || x.is_array()) => None,
            Value::Array(xs) => Some(format!("[{}]", xs.iter().map(|x| scalar(x).unwrap()).collect::<Vec<_>>().join("; "))),
            Value::String(s) => Some(s.replace('\r', "\\r").replace('\n', " ↵ ").replace('\t', "\\t")),
            _ => Some(v.to_string()),
        }
    }
    fn walk(v: &Value, prefix: &str, lines: &mut Vec<String>) {
        let children: Vec<(String, &Value)> = match v {
            Value::Object(o) => o.iter().map(|(k,v)| (k.clone(),v)).collect(),
            Value::Array(a) => a.iter().enumerate().map(|(i,v)| (format!("#{}",i+1),v)).collect(),
            _ => { lines.push(format!("{prefix}{}",scalar(v).unwrap())); return; }
        };
        // Un extrait se lit en bloc, ses lignes à leur place : aplati en
        // `↵`, ses bornes ne voudraient plus rien dire.
        let bloc=|k:&str,v:&Value| k==EXCERPT && v.as_str().is_some_and(|s| s.contains('\n'));
        let scalars=children.iter().filter(|(k,v)| !bloc(k,v)).filter_map(|(k,v)| scalar(v).map(|s| format!("{k}: {s}"))).collect::<Vec<_>>();
        if !scalars.is_empty() { lines.push(format!("{prefix}{}",scalars.join(" · "))); }
        let complex=children.iter().filter(|(k,v)| bloc(k,v) || scalar(v).is_none()).collect::<Vec<_>>();
        if children.is_empty() { lines.push(format!("{prefix}{}",if v.is_array(){"[]"}else{"{}"})); }
        for (i,(key,child)) in complex.iter().enumerate() {
            let last=i+1==complex.len();
            lines.push(format!("{prefix}{}{key}",if last {"`-- "} else {"|-- "}));
            let dedans=format!("{prefix}{}",if last {"    "}else{"|   "});
            if bloc(key,child) {
                lines.extend(child.as_str().unwrap_or("").lines().map(|l| format!("{dedans}{l}")));
                continue;
            }
            walk(child,&dedans,lines);
        }
    }
    let mut lines=Vec::new();walk(value,"",&mut lines);lines.join("\n")
}

/// Rend une vue à travers un gabarit.
/// **Rendre n'importe quoi par un gabarit.**
///
/// Jusqu'au 30 août, ce mécanisme ne servait qu'à `search` : tous les autres
/// outils fabriquaient leur affichage à la main, à coups de `push_str`. Douze
/// endroits, donc douze formes possibles, dont aucune n'était modifiable sans
/// recompiler — ce qui était pourtant tout l'argument des gabarits.
///
/// Lucie, en le voyant venir sur `schema` : *« attention au formatage, faut se
/// standardiser les affichages pour pas avoir 30 types de sorties
/// différentes »*.
/// Optional presentation projection for heterogeneous graph rows: remove engine
/// internals, vector columns and null padding. The structured payload stays intact.
fn public_payload(value: serde_json::Value) -> serde_json::Value {
    use serde_json::Value;
    match value {
        Value::Object(object) => Value::Object(object.into_iter()
            .filter(|(k,v)| !k.starts_with('_') && !k.starts_with("embedding__") && !v.is_null())
            .map(|(k,v)| (k, public_payload(v))).collect()),
        Value::Array(values) => Value::Array(values.into_iter().map(public_payload).collect()),
        other => other,
    }
}

pub fn rendre<T: serde::Serialize>(donnees: &T, gabarit: &str) -> Result<String, String> {
    let mut env = minijinja::Environment::new();
    env.add_filter("public_payload", |v: minijinja::Value| minijinja::Value::from_serialize(public_payload(serde_json::to_value(v).unwrap_or(serde_json::Value::Null))));
    env.add_filter("without_fields", |v: minijinja::Value, fields: Vec<String>| {
        let mut value = serde_json::to_value(v).unwrap_or(serde_json::Value::Null);
        if let Some(object) = value.as_object_mut() { for field in fields { object.remove(&field); } }
        minijinja::Value::from_serialize(value)
    });
    env.add_filter("tree", |v: minijinja::Value| structured_tree(&serde_json::to_value(v).unwrap_or(serde_json::Value::Null)));
    // `{{ n.created_at | date }}` : des millisecondes depuis l'époque, en
    // UTC, pour qu'un fichier réécrit sur un autre poste reste identique.
    env.add_filter("date", |v: minijinja::Value| -> String {
        match v.as_i64().and_then(|ms| jiff::Timestamp::from_millisecond(ms).ok()) {
            Some(t) => t.strftime("%Y-%m-%d %H:%M UTC").to_string(),
            None => v.to_string(),
        }
    });
    env.add_template("vue", gabarit).map_err(|e| format!("gabarit invalide : {e}"))?;
    let tpl = env.get_template("vue").map_err(|e| format!("gabarit : {e}"))?;
    tpl.render(donnees).map_err(|e| format!("gabarit : {e}"))
}

pub fn render_view(view: &ResultsView, template: &str) -> Result<String, String> {
    let out = rendre(view, template)?;
    Ok(out.trim_end().to_string())
}

/// Le rendu markdown d'une liste de résultats — la surface que le modèle lit.
pub fn render_results_markdown(results: &[UnifiedResult], max_chars: usize) -> String {
    render_results_with(results, max_chars, true)
}

/// La même, en choisissant de regrouper ou non les résultats qui partagent
/// une classe (ou une fonction englobante).
pub fn render_results_with(results: &[UnifiedResult], max_chars: usize, group: bool) -> String {
    render_results_through(results, max_chars, group, &PathLens::default())
}

/// La même, en choisissant **par rapport à quoi les chemins sont écrits**.
pub fn render_results_through(
    results: &[UnifiedResult],
    max_chars: usize,
    group: bool,
    lens: &PathLens,
) -> String {
    let view = build_view(results, max_chars, group, lens);
    render_view(&view, DEFAULT_TEMPLATE).unwrap_or_else(|e| format!("**Render failed.** {e}"))
}

// ─── RenderResultsNode ──────────────────────────────────────────────────────

/// Rend `results` en markdown sur `text`, et **laisse passer** les résultats
/// sur `results` — un graphe qui contient celui-ci continue à composer.
///
/// La forme est un **gabarit** (`templates/render/`), pas du `format!` :
/// `template=` prend un nom fourni, un chemin, ou la source elle-même.
pub struct RenderResultsNode {
    node_name: String,
    json: bool,
    /// En json : les lignes d'un Plan (`rows`, `total`) plutôt que `results`.
    json_of_rows: bool,
    provenance: Option<String>,
    max_chars: usize,
    group: bool,
    lens: PathLens,
    template: String,
}

impl RenderResultsNode {
    pub fn new(name: &str) -> Self {
        Self {
            node_name: name.to_string(),
            json: false,
            json_of_rows: false,
            provenance: None,
            max_chars: DEFAULT_MAX_CHARS,
            group: true,
            lens: PathLens::default(),
            template: "default".to_string(),
        }
    }
    /// Le gabarit : un nom fourni (`default`, `compact`), un chemin de
    /// fichier, ou la source Jinja elle-même.
    pub fn with_template(mut self, spec: impl Into<String>) -> Self {
        self.template = spec.into();
        self
    }
    /// `true` : le JSON brut, pour un appelant qui est un programme.
    pub fn with_json(mut self, json: bool) -> Self {
        self.json = json;
        self
    }
    /// En json, rendre les lignes d'un Plan (`rows`, `total`, `provenance`)
    /// plutôt que les résultats bruts.
    pub fn with_json_of_rows(mut self, rows: bool) -> Self {
        self.json_of_rows = rows;
        self
    }
    /// Ce que valent ces lignes, dit par l'outil.
    pub fn with_provenance(mut self, provenance: impl Into<String>) -> Self {
        self.provenance = Some(provenance.into());
        self
    }
    pub fn with_max_chars(mut self, max_chars: usize) -> Self {
        self.max_chars = max_chars;
        self
    }
    /// Regrouper les résultats d'une même classe (défaut : oui).
    pub fn with_group(mut self, group: bool) -> Self {
        self.group = group;
        self
    }
    /// Par rapport à quoi écrire les chemins (défaut : leur dépôt).
    pub fn with_lens(mut self, lens: PathLens) -> Self {
        self.lens = lens;
        self
    }

    /// La lentille dérivée du poste de travail : la racine de la source, plus
    /// le répertoire courant s'il existe.
    ///
    /// Rien de tout ça n'est obligatoire — sans `FileSource` dans le registre,
    /// on retombe sur `Origin`, qui est le bon défaut pour un catalogue qu'on
    /// interroge de l'extérieur.
    #[cfg(feature = "code")]
    fn lens_du_travail(&self, ctx: &mut NodeContext) -> PathLens {
        let Some(source) = ctx
            .service::<std::sync::Arc<dyn crate::code_tools::FileSource>>(crate::code_tools::FILE_SOURCE_SERVICE)
        else {
            return PathLens::Origin;
        };
        // `worktree:<racine>` — une source virtuelle (instantané) n'a pas de
        // racine sur le disque, donc rien à retrancher.
        let Some(racine) = crate::workspace_path::worktree_root(&source.cursor()).map(str::to_string) else {
            return PathLens::Origin;
        };
        // Le répertoire courant est absolu ; les chemins rangés sont relatifs
        // à la racine : la lentille est le répertoire courant **ramené à la
        // racine**. Sans lui, ou hors de la racine, le chemin rangé.
        let prefixe = ctx
            .service::<std::sync::Arc<crate::code_tools::Cwd>>(crate::code_tools::CWD_SERVICE)
            .and_then(|c| crate::workspace_path::relative_to(std::path::Path::new(&racine), &c.get()))
            .unwrap_or_default();
        PathLens::From(prefixe)
    }

    /// Sans la feature `code`, il n'y a ni source de fichiers ni répertoire
    /// courant : la lentille du poste de travail n'existe pas, et `Origin` est
    /// exactement le bon défaut — un catalogue interrogé de l'extérieur écrit
    /// ses chemins par rapport à leur dépôt.
    #[cfg(not(feature = "code"))]
    fn lens_du_travail(&self, _ctx: &mut NodeContext) -> PathLens {
        PathLens::Origin
    }
}

impl Node for RenderResultsNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "RenderResultsNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "format": if self.json { "json" } else { "markdown" },
            "json": if self.json_of_rows { "rows" } else { "results" },
            "provenance": self.provenance,
            "max_chars": self.max_chars,
            "group": self.group,
            "template": self.template,
            "relative_to": match &self.lens {
                PathLens::From(p) => p.clone(),
                PathLens::Absolute => "/".to_string(),
                PathLens::Origin => String::new(),
            },
        })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::render_nodes::RenderResultsNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::render_nodes::RenderResultsNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let results: Vec<UnifiedResult> = ctx
            .take_input("results")
            .and_then(take_or_clone::<Vec<UnifiedResult>>)
            .unwrap_or_default();
        let query: Option<QueryPayload> = ctx.take_input("query").and_then(take_or_clone::<QueryPayload>);
        let meta: Option<crate::search::SearchMeta> =
            ctx.take_input("meta").and_then(take_or_clone::<crate::search::SearchMeta>);
        // En markdown, rows est lu et laissé : le gabarit lit results (total et
        // provenance vont dans sa vue).
        let rows: Option<serde_json::Value> = ctx.take_input("rows").and_then(take_or_clone::<serde_json::Value>);
        let total: Option<serde_json::Value> = ctx.take_input("total").and_then(take_or_clone::<serde_json::Value>);
        if self.json && self.json_of_rows {
            // **Les lignes d'un Plan, pour une interface** : toujours les trois
            // clés, une interface lit un schéma stable. `rows` tel que PlanNode
            // le sort. `text` porte l'objet, pas sa chaîne : la réponse d'un
            // outil reste un objet, que la ligne de fraîcheur de l'index ne
            // préfixe pas (elle va dans `freshness`, comme pour read_file en json).
            let Some(rows) = rows else {
                return Err(format!("RenderResultsNode: {REFUS_SANS_ROWS}"));
            };
            ctx.set_output("text", PortValue::new(serde_json::json!({ "rows": rows, "total": total, "provenance": self.provenance })));
            ctx.set_output("results", PortValue::new(results));
            return Ok(());
        }
        let text = if self.json {
            if rows.is_some() || total.is_some() {
                return Err(format!("RenderResultsNode: {REFUS_ROWS_PERDUES}"));
            }
            serde_json::to_string(&results).map_err(|e| format!("RenderResultsNode: {e}"))?
        } else {
            // **Par rapport à où l'agent se tient.**
            //
            // Sans lentille explicite, on écrit les chemins relativement à la
            // source — et au répertoire courant s'il y en a un. C'est ce qui
            // rend un `📍` copiable tel quel dans `read` : ces outils parlent
            // en chemins relatifs à la source depuis toujours, alors que le
            // catalogue stocke l'absolu (doc 04 v3). L'agent n'a plus à
            // traduire, et chaque ligne cesse de porter soixante caractères de
            // préfixe payés en jetons.
            let lens = match &self.lens {
                PathLens::Origin => self.lens_du_travail(ctx),
                explicite => explicite.clone(),
            };
            let configs = ctx.service::<std::collections::HashMap<String, crate::config::EntityConfig>>("entity_configs");
            let mut view = build_view_with(&results, self.max_chars, self.group, &lens, configs.as_deref());
            if let Some(qp) = &query {
                view.query = Some(qp.query.clone());
                view.target = Some(qp.target_name.clone());
                view.searched = qp.options.text.describe(&qp.query);
            }
            // **Distinguer « ça n'existe pas » de « je n'ai pas cherché ce que
            // tu crois ».** C'est la même règle que le domaine juste en
            // dessous, appliquée au moteur de recherche.
            if let Some(m) = &meta {
                let (etat, reste): (Vec<String>, Vec<String>) = m
                    .warnings
                    .iter()
                    .cloned()
                    .partition(|w| w.starts_with(crate::search::INDEX_STATUS_PREFIX));
                view.status = etat.into_iter().next();
                view.warnings = reste;
            }
            view.provenance = self.provenance.clone();
            view.total = total;
            // **Le domaine dit ce qu'il ne montre pas.** Sans cette ligne, un
            // agent ne peut pas distinguer « ça n'existe pas » de « ce n'est
            // pas dans mon champ », et l'absence devient un mensonge par
            // omission — la famille de défauts qu'on passe nos journées à
            // débusquer.
            if let Some(domain) = ctx.service::<std::sync::Arc<crate::work_domain::WorkDomain>>(crate::work_domain::WORK_DOMAIN_SERVICE) {
                if !domain.is_everything() {
                    view.domain = Some(domain.describe());
                }
            }
            // Un gabarit cassé est une erreur de configuration : elle se voit,
            // elle ne se rattrape pas en silence.
            let tpl = resolve_template(&self.template).map_err(|e| format!("RenderResultsNode: {e}"))?;
            render_view(&view, &tpl).map_err(|e| format!("RenderResultsNode: {e}"))?
        };
        ctx.set_output("text", PortValue::new(text));
        ctx.set_output("results", PortValue::new(results));
        if let Some(m) = meta {
            ctx.set_output("meta", PortValue::new(m));
        }
        if let Some(qp) = query {
            ctx.set_output("query", PortValue::new(qp));
        }
        Ok(())
    }
}

/// json=rows sans les lignes d'un Plan.
const REFUS_SANS_ROWS: &str = "json=rows, mais l'entrée rows n'est pas branchée — branchez le port rows d'un PlanNode";
/// json=results avec les lignes d'un Plan branchées : elles seraient perdues.
const REFUS_ROWS_PERDUES: &str =
    "format json sur results, mais rows ou total est branchée — elles seraient perdues ; json=rows pour rendre les lignes d'un Plan";

/// **Le câblage d'un rendu, vu au chargement d'un outil** : la fabrique ne voit
/// pas les arêtes, le chargeur du manifeste si. `json=rows` sans arête vers
/// `rows`, ou `json=results` avec une arête vers `rows` ou `total`, refusent
/// le gabarit en le nommant, plutôt que de rougir au premier appel.
/// L'exécution garde ses refus, pour un graphe bâti hors d'un manifeste.
///
/// Le chargement n'est pas plus strict que l'exécution (relecture de l'arbre
/// principal) : il ne refuse que si le format peut valoir json (`json` écrit,
/// ou un paramètre `$…`) ; en markdown, total et rows vont à la vue. Et une
/// clé liée à un paramètre (`json=$json`) n'a pas de valeur au chargement :
/// elle se juge à l'exécution.
pub fn verifier_le_cablage(outil: &str, def: &super::GraphDefinition) -> Result<(), String> {
    let lie = |v: Option<&serde_json::Value>| v.and_then(|v| v.as_str()).is_some_and(|s| s.starts_with('$'));
    for n in def.nodes.iter().filter(|n| n.node_type == "RenderResultsNode") {
        let format = n.config.get("format");
        let peut_etre_json = lie(format) || format.and_then(|v| v.as_str()) == Some("json");
        if !peut_etre_json || lie(n.config.get("json")) {
            continue;
        }
        let vers = |port: &str| def.edges.iter().any(|e| e.to_node == n.name && e.to_port == port);
        let de_rows = n.config.get("json").and_then(|v| v.as_str()) == Some("rows");
        if de_rows && !vers("rows") {
            return Err(format!("{outil}: le rendu {} : {REFUS_SANS_ROWS}", n.name));
        }
        // En json=rows, `text` porte un objet, pas une chaîne : seul le résultat
        // de l'outil le lit (relecture de l'arbre principal).
        if de_rows {
            if let Some(e) = def.edges.iter().find(|e| e.from_node == n.name && e.from_port == "text") {
                return Err(format!(
                    "{outil}: le rendu {} : text porte un objet en json=rows, seul le résultat de l'outil le lit (arête vers {}.{})",
                    n.name, e.to_node, e.to_port
                ));
            }
        }
        if !de_rows && (vers("rows") || vers("total")) {
            return Err(format!("{outil}: le rendu {} : {REFUS_ROWS_PERDUES}", n.name));
        }
    }
    Ok(())
}

pub struct RenderResultsNodeFactory;

impl NodeFactory for RenderResultsNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let mut node = RenderResultsNode::new(name);
        match config.get("format").and_then(|v| v.as_str()) {
            None | Some("markdown") => {}
            Some("json") => node = node.with_json(true),
            Some(other) => return Err(format!("RenderResultsNode: unknown format '{other}' (markdown | json)")),
        }
        match config.get("json").and_then(|v| v.as_str()) {
            None | Some("results") => {}
            Some("rows") => node = node.with_json_of_rows(true),
            Some(other) => return Err(format!("RenderResultsNode: unknown json '{other}' (results | rows)")),
        }
        if let Some(p) = config.get("provenance").and_then(|v| v.as_str()) {
            node = node.with_provenance(p);
        }
        if let Some(n) = config.get("max_chars").and_then(|v| v.as_u64()) {
            node = node.with_max_chars(n as usize);
        }
        if let Some(g) = config.get("group").and_then(|v| v.as_bool()) {
            node = node.with_group(g);
        }
        if let Some(t) = config.get("template").and_then(|v| v.as_str()) {
            // Résolu ici, à la construction : un gabarit introuvable se dit au
            // montage du graphe, pas au milieu d'un tour d'agent.
            resolve_template(t).map_err(|e| format!("RenderResultsNode: {e}"))?;
            node = node.with_template(t);
        }
        // `relative_to` : vide = le chemin dans son dépôt ; `/` = le chemin
        // tel qu'il est rangé (relatif à la racine) ; un chemin relatif à la
        // racine = depuis là.
        if let Some(p) = config.get("relative_to").and_then(|v| v.as_str()) {
            node = node.with_lens(match p {
                "" => PathLens::Origin,
                "/" => PathLens::Absolute,
                other => PathLens::From(other.to_string()),
            });
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "RenderResultsNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "RenderResultsNode".into(),
            description: "Renders results as markdown on 'text' through a template (nulls, internal fields and embeddings dropped) and passes them through on 'results'. In format json with json=rows, 'text' carries a JSON object (a serde_json::Value, not its string) — {rows, total, provenance} — so a tool's response stays an object, like the 'result' (Map) of the code-reading tools in json".into(),
            inputs: vec![
                PortDef::value("results", PortType::Results, false),
                PortDef::value("query", PortType::Query, false),
                PortDef::value("meta", PortType::Meta, false),
                PortDef::value("rows", PortType::Map, false),
                PortDef::value("total", PortType::Map, false),
            ],
            outputs: vec![
                PortDef::value("text", PortType::Text, false),
                PortDef::value("results", PortType::Results, false),
                PortDef::value("query", PortType::Query, false),
                PortDef::value("meta", PortType::Meta, false),
            ],
            config_params: vec![
                ConfigParam {
                    name: "format".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("markdown")),
                    description: "markdown (compact, for a model) | json (raw, for a program)".into(),
                    choices: Some(Choices::fixed(["markdown", "json"])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "json".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("results")),
                    description: "En format json : results (les résultats bruts) | rows (les lignes d'un Plan : {rows, total, provenance}, les trois clés toujours là)".into(),
                    choices: Some(Choices::fixed(["results", "rows"])),
                    json_schema: None,
                },
                ConfigParam {
                    name: "provenance".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: None,
                    description: "Ce que valent ces lignes, d'où elles viennent, dit par l'outil (« lu par l'analyseur, pas par un compilateur ») : dans le json, et dans la vue du gabarit".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "max_chars".into(),
                    param_type: ConfigParamType::Int,
                    required: false,
                    default: Some(serde_json::json!(DEFAULT_MAX_CHARS)),
                    description: "Snippet length, in characters".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "group".into(),
                    param_type: ConfigParamType::Bool,
                    required: false,
                    default: Some(serde_json::json!(true)),
                    description: "Group results that share a parent scope under one header (reorders by best score)".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "template".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("default")),
                    description: "Gabarit de rendu : default, compact, tree, un nom dans le répertoire de templates, ou une source Jinja".into(),
                    choices: None,
                    json_schema: None,
                },
                ConfigParam {
                    name: "relative_to".into(),
                    param_type: ConfigParamType::String,
                    required: false,
                    default: Some(serde_json::json!("")),
                    description: "Par rapport à quoi écrire les chemins : vide = dans leur dépôt, '/' = absolu tel que stocké, un chemin = depuis là".into(),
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

    fn scope_config() -> crate::config::EntityConfig {
        crate::config::EntityConfig {
            chunking: crate::config::ChunkingConfig { strategy: crate::config::ChunkStrategy::Lines, ..Default::default() },
            source_lines: Some(crate::config::SourceLines {
                field: "content".into(),
                start_line: Some("start_line".into()),
                folds: Some("folds".into()),
            }),
            ..Default::default()
        }
    }
    const IMPL: &str = "impl Compteur {\n    pub fn inc(&mut self) { …\n\n    pub fn total(&self) -> u32 { …\n}";

    /// **Un gabarit nommé se trouve hors du crate** : un dossier de gabarits vide (l'hôte
    /// lancé ailleurs que dans extension/rag3weaver) rend le gabarit livré du même nom.
    #[test]
    fn a_named_template_falls_back_to_the_shipped_one() {
        let vide = tempfile::tempdir().unwrap();
        let g = resolve_template_in("motif-ailleurs", vide.path()).expect("le gabarit livré");
        assert_eq!(g.as_ref(), include_str!("../../templates/render/motif-ailleurs.md.jinja"));
        let e = resolve_template_in("n-existe-pas", vide.path()).err().expect("refusé");
        assert!(e.contains("ni un gabarit livré"), "{e}");
    }

    /// Un extrait de code se lit avec les lignes **du fichier** : la
    /// méthode repliée dit son empan, le bas finit l'impl, sans `…`.
    #[test]
    fn un_extrait_de_code_porte_les_lignes_du_fichier() {
        let data = serde_json::json!({"content": IMPL, "start_line": 4, "folds": "1:5-7,3:9-12"});
        let chunk = serde_json::json!({"text": "    pub fn total(&self) -> u32 { …\n}", "startLine": 3, "startChar": 60});
        let out = excerpt(&chunk, data.as_object(), Some(&scope_config())).unwrap();
        assert_eq!(out, "… 9\n    pub fn total(&self) -> u32 { …   ⟨9-12⟩\n}\n13");
        let debut = serde_json::json!({"text": "impl Compteur {\n    pub fn inc(&mut self) { …", "startLine": 0});
        let out = excerpt(&debut, data.as_object(), Some(&scope_config())).unwrap();
        assert_eq!(out, "4\nimpl Compteur {\n    pub fn inc(&mut self) { …   ⟨5-7⟩\n… 7");
    }

    /// Des lignes annoncées qui ne sont pas celles du champ (un chunk de la
    /// docstring, un index périmé) ne donnent **aucun** numéro.
    #[test]
    fn des_lignes_non_prouvees_ne_donnent_aucun_numero() {
        let data = serde_json::json!({"content": IMPL, "start_line": 4, "folds": "1:5-7,3:9-12", "docstring": "Compte.\nDeux lignes."});
        let chunk = serde_json::json!({"text": "Deux lignes.", "startLine": 1, "startChar": 8});
        assert_eq!(excerpt(&chunk, data.as_object(), Some(&scope_config())).unwrap(), "…\nDeux lignes.");
        let inconnu = serde_json::json!({"content": IMPL, "start_line": 4, "folds": "?"});
        let chunk = serde_json::json!({"text": "    pub fn total(&self) -> u32 { …", "startLine": 3, "startChar": 60});
        assert_eq!(excerpt(&chunk, inconnu.as_object(), Some(&scope_config())).unwrap(), "…\n    pub fn total(&self) -> u32 { …\n…");
    }

    /// Une fiche : pas d'extrait quand il répète un champ rendu, le texte seul
    /// sinon — jamais de positions.
    #[test]
    fn une_fiche_n_a_ni_positions_ni_extrait_redondant() {
        let config = crate::config::EntityConfig { content_kind: crate::config::ContentKind::Record, ..Default::default() };
        let data = serde_json::json!({"text": "Essence Scatter\nInstant\nCounter target creature spell."});
        let chunk = serde_json::json!({"text": "Essence Scatter\nInstant\nCounter target creature spell.", "startLine": 0, "endLine": 3, "startChar": 0, "endChar": 50});
        assert_eq!(excerpt(&chunk, data.as_object(), Some(&config)), None);
        let partiel = serde_json::json!({"text": "Counter target creature spell.", "startLine": 2});
        assert_eq!(excerpt(&partiel, data.as_object(), Some(&config)).unwrap(), "Counter target creature spell.");
        let vue = payload_view(serde_json::json!([{"entity": "Carte", "data": data, "chunk": chunk}]),
            Some(&std::collections::HashMap::from([("Carte".to_string(), config)])));
        assert_eq!(vue, serde_json::json!([{"entity": "Carte", "data": {"text": "Essence Scatter\nInstant\nCounter target creature spell."}}]));
    }

    /// L'arbre rend l'extrait en bloc, pas aplati en `↵`.
    #[test]
    fn l_arbre_rend_l_extrait_en_bloc() {
        let rendu = structured_tree(&serde_json::json!({"score": 1, "excerpt": "… 9\nfn a() {}\n10"}));
        assert_eq!(rendu, "score: 1\n`-- excerpt\n    … 9\n    fn a() {}\n    10");
    }

    /// Les trois lentilles sur le même résultat. Le stockage est absolu ; ce
    /// que le modèle lit ne l'est pas (doc 04 §5).
    #[test]
    fn the_same_result_is_written_three_ways_without_reindexing_anything() {
        let data = std::collections::BTreeMap::from([
            // Rangé relatif à la racine de la source, en « / » (11 octobre
            // 2026) ; la source est ouverte sur un sous-dossier du dépôt.
            ("file_path".to_string(), CypherValue::String("src/dataflow/port.rs".into())),
            ("repo_path".to_string(), CypherValue::String("extension/x/src/dataflow/port.rs".into())),
            ("repo".to_string(), CypherValue::String("github.com/o/dépôt".into())),
            ("name".to_string(), CypherValue::String("merge_port_values".into())),
            ("start_line".to_string(), CypherValue::Int(101)),
            ("end_line".to_string(), CypherValue::Int(140)),
        ]);
        let r = UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            uuid: "u1".into(),
            entity: Some("Scope".into()),
            score: 1.0,
            data: Some(data),
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signal: None,
            signals: Vec::new(),
            best_signal: None,
        };

        let through = |lens: PathLens| render_results_through(std::slice::from_ref(&r), 200, false, &lens);

        let origin = through(PathLens::Origin);
        assert!(origin.contains("📍 `extension/x/src/dataflow/port.rs:101-140`"), "le chemin dans le dépôt : {origin}");

        let absolute = through(PathLens::Absolute);
        assert!(absolute.contains("📍 `src/dataflow/port.rs:101-140`"), "tel qu'il est rangé : {absolute}");

        // Le répertoire courant, ramené à la racine : `src`.
        let from = through(PathLens::From("src".into()));
        assert!(from.contains("merge_port_values") && from.contains("📍 `dataflow/port.rs:101-140`"), "{from}");
        // Tapé à la Windows, le même préfixe.
        let from_w = through(PathLens::From("src\\".into()));
        assert!(from_w.contains("📍 `dataflow/port.rs:101-140`"), "{from_w}");
        // Le préfixe vide (le répertoire courant est la racine) : le rangé.
        assert!(through(PathLens::From(String::new())).contains("📍 `src/dataflow/port.rs:101-140`"));

        // Hors du préfixe : le chemin rangé, jamais un `../..` juste et illisible.
        let ailleurs = through(PathLens::From("autre/projet".into()));
        assert!(ailleurs.contains("📍 `src/dataflow/port.rs:101-140`"), "{ailleurs}");
        // Un préfixe qui n'est qu'un début de nom de dossier ne coupe pas.
        assert!(through(PathLens::From("sr".into())).contains("📍 `src/dataflow/port.rs:101-140`"));

        // Et les coordonnées ne sont jamais récitées à côté du chemin :
        // elles servent à l'écrire, pas à occuper la place qu'on a passé la
        // journée à libérer.
        for lens in [PathLens::Origin, PathLens::Absolute] {
            let out = through(lens);
            assert!(!out.contains("repo="), "{out}");
            assert!(!out.contains("repo_path="), "{out}");
        }
    }

    use crate::search::ChunkInfo;
    use crate::search_strategy::ChildSummary;

    fn data(pairs: &[(&str, CypherValue)]) -> Data {
        pairs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect()
    }

    fn scope(name: &str, parent: &str, start: i64, end: i64, score: f64) -> UnifiedResult {
        UnifiedResult { sans_vecteur: false, copies: Vec::new(),
            uuid: format!("uuid-of-{name}"),
            score,
            entity: Some("Scope".into()),
            data: Some(data(&[
                ("name", CypherValue::String(name.into())),
                ("parent_name", CypherValue::String(parent.into())),
                ("file_path", CypherValue::String("port.rs".into())),
                ("language", CypherValue::String("rust".into())),
                ("start_line", CypherValue::Int(start)),
                ("end_line", CypherValue::Int(end)),
                ("_content_hash", CypherValue::String("dead".into())),
                ("docstring", CypherValue::Null),
            ])),
            chunk: None,
            chunks: None,
            relation: None,
            matched_children: None,
            other_children: None,
            graph: None,
            signal: None,
            signals: Vec::new(),
            best_signal: None,
        }
    }

    #[test]
    fn a_result_carries_its_file_link_and_its_hierarchy() {
        let md = render_results_markdown(&[scope("take", "PortValue", 120, 140, 0.813)], 300);
        assert!(md.contains("### 1. PortValue::take ★ 0.81"), "{md}");
        assert!(md.contains("📍 `port.rs:120-140`"), "le lieu est sur sa ligne, copiable : {md}");
        // Les champs consommés ne sont pas répétés, les internes et les nuls
        // ont disparu.
        for absent in ["file_path=", "start_line=", "parent_name=", "_content_hash", "docstring", "uuid"] {
            assert!(!md.contains(absent), "{absent} devrait avoir disparu :\n{md}");
        }
    }

    #[test]
    fn the_separator_follows_the_language() {
        let mut r = scope("run", "Session", 1, 2, 0.5);
        r.data.as_mut().unwrap().insert("language".into(), CypherValue::String("python".into()));
        assert!(render_results_markdown(&[r], 300).contains("Session.run"));
    }

    #[test]
    fn results_of_one_class_are_grouped_once_and_numbered_globally() {
        let results = vec![
            scope("take", "PortValue", 120, 140, 0.81),
            scope("merge_port_values", "", 20, 50, 0.75),
            scope("downcast", "PortValue", 110, 118, 0.60),
        ];
        let md = render_results_with(&results, 300, true);
        assert_eq!(md.matches("**PortValue** · `port.rs` — 2 matches").count(), 1, "{md}");
        // Regroupés, donc réordonnés : les deux de la classe d'abord (leur
        // meilleur score), la numérotation reste globale et continue.
        let order: Vec<&str> = md.lines().filter(|l| l.starts_with("### ")).collect();
        assert_eq!(order.len(), 3, "{md}");
        // Dans le groupe, l'ordre du code (Lucie, 23 novembre 2026) : downcast (110) avant take (120).
        assert!(order[0].starts_with("### 1. PortValue::downcast"), "{md}");
        assert!(order[1].starts_with("### 2. PortValue::take"), "{md}");
        assert!(order[2].starts_with("### 3. merge_port_values"), "{md}");

        // Sans regroupement : l'ordre des scores, et aucun en-tête.
        let flat = render_results_with(&results, 300, false);
        assert!(!flat.contains("matches"), "{flat}");
        let order: Vec<&str> = flat.lines().filter(|l| l.starts_with("### ")).collect();
        assert!(order[1].starts_with("### 2. merge_port_values"), "{flat}");
    }

    /// **Inside a group, the order of the code** (Lucie, 23 November 2026: « si c'est dans l'ordre naturel du code,
    /// ok »): the group keeps the rank of its best hit, its members follow by line, not by score.
    #[test]
    fn inside_a_group_the_scopes_follow_the_code() {
        let results = vec![
            scope("take", "PortValue", 120, 140, 0.81),
            scope("merge_port_values", "", 20, 50, 0.75),
            scope("downcast", "PortValue", 60, 70, 0.60),
        ];
        let md = render_results_with(&results, 300, true);
        let order: Vec<&str> = md.lines().filter(|l| l.starts_with("### ")).collect();
        assert_eq!(order.len(), 3, "{md}");
        assert!(order[0].contains("PortValue::downcast"), "line 60 before line 120 in its group:\n{md}");
        assert!(order[1].contains("PortValue::take"), "{md}");
        assert!(order[2].contains("merge_port_values"), "the group keeps the rank of its best hit:\n{md}");
    }

    /// **Scopes that touch show one block of lines** (Lucie, 23 November 2026: « si scope 1 et scope 2 sont collés
    /// dans le code, un seul wrapper de lignes »): one location for the run, the next scope without its own; two
    /// scopes apart keep each theirs.
    #[test]
    fn scopes_that_touch_show_one_block_of_lines() {
        let results = vec![
            scope("take", "PortValue", 120, 140, 0.81),
            scope("put", "PortValue", 141, 188, 0.70),
            scope("downcast", "PortValue", 60, 70, 0.60),
        ];
        let md = render_results_with(&results, 300, true);
        assert!(md.contains("📍 `port.rs:120-188`"), "one block for the two that touch:\n{md}");
        assert!(!md.contains("port.rs:141-188"), "the second of the block has no location of its own:\n{md}");
        assert!(md.contains("📍 `port.rs:60-70`"), "a scope apart keeps its own:\n{md}");
    }

    #[test]
    fn a_neighbour_carries_its_link_too() {
        let mut r = scope("take", "PortValue", 120, 140, 0.8);
        r.other_children = Some(vec![ChildSummary {
            uuid: "u".into(),
            entity: "File".into(),
            relation: "DEFINED_IN".into(),
            data: data(&[
                ("path", CypherValue::String("src/dataflow/port.rs".into())),
                ("language", CypherValue::String("rust".into())),
                ("lines_of_code", CypherValue::Int(313)),
                ("cursor", CypherValue::Null),
            ]),
        }]);
        let md = render_results_markdown(&[r], 300);
        // Le voisin va dans le graphe de dépendances, groupé par relation.
        assert!(md.contains("## Dependency Graph"), "{md}");
        assert!(md.contains("└── ~ Defined in ~"), "{md}");
        assert!(md.contains("└── src/dataflow/port.rs (File)"), "{md}");
        assert!(md.contains("lines_of_code=313"), "{md}");
        assert!(!md.contains("cursor"), "un champ nul ne se rend pas : {md}");
        // Le chemin n'est pas récité deux fois quand il **est** le titre.
        assert_eq!(md.matches("src/dataflow/port.rs").count(), 1, "{md}");
    }

    #[test]
    fn a_snippet_is_bounded_and_single_line() {
        let mut r = scope("take", "PortValue", 1, 2, 0.5);
        r.chunk = Some(ChunkInfo {
            uuid: "c".into(),
            text: format!("ligne une\nligne deux{}", "x".repeat(500)),
            index: 0,
            score: 0.5,
            start_line: 1,
            end_line: 2,
            start_char: 0,
            end_char: 0,
            highlights: Vec::new(),
            signal: None,
        });
        let md = render_results_markdown(&[r], 40);
        let quoted = md.lines().find(|l| l.trim_start().starts_with("> ")).expect("un extrait");
        let _ = &md;
        assert!(quoted.chars().count() <= 50, "{quoted}");
        assert!(quoted.ends_with('…'), "{quoted}");
    }

    #[test]
    fn nothing_found_says_so() {
        assert_eq!(render_results_markdown(&[], 300), "**No results.**");
    }

    /// **Le gabarit est la forme, et il est remplaçable.**
    ///
    /// C'est la seule chose que ce test vérifie, et c'est celle qui compte :
    /// la même vue rend trois surfaces différentes sans qu'une ligne de Rust
    /// ne change. Jusqu'au 27 août 2026 la fiche était un `format!` — pour la
    /// bouger il fallait recompiler le moteur.
    #[test]
    fn the_same_results_render_three_ways_through_three_templates() {
        let results = vec![scope("take", "PortValue", 120, 140, 0.81)];
        let view = build_view(&results, 300, true, &PathLens::default());

        let defaut = render_view(&view, DEFAULT_TEMPLATE).unwrap();
        assert!(defaut.contains("### 1. PortValue::take ★ 0.81"), "{defaut}");

        // Le compact : une ligne, trois fois moins cher.
        let compact = render_view(&view, COMPACT_TEMPLATE).unwrap();
        assert!(compact.contains("1. `PortValue::take` — Scope · 0.81 · port.rs:120-140"), "{compact}");
        assert!(compact.lines().count() < defaut.lines().count(), "{compact}");

        // Et n'importe quel gabarit écrit à la main.
        let mien = render_view(&view, "{% for r in results %}{{ r.name }}@{{ r.location }}{% endfor %}").unwrap();
        assert_eq!(mien, "take@port.rs:120-140");
    }

    /// **La ligne d'état rend EN TÊTE, pas en ⚠.** Les deux passes d'agent
    /// ont montré qu'aucun modèle ne relaie un avertissement de pied de
    /// fiche ; l'état de l'index est la première chose qu'une fiche dit.
    #[test]
    fn la_ligne_d_etat_rend_en_tete_et_quitte_les_avertissements() {
        let mut view = build_view(&[], 200, true, &PathLens::Origin);
        // Comme à l'exécution : l'extraction sépare l'état des ⚠.
        let brut = vec![
            format!("{}jamais construit — lancez `index` avant de chercher", crate::search::INDEX_STATUS_PREFIX),
            "un autre avertissement".to_string(),
        ];
        let (etat, reste): (Vec<String>, Vec<String>) =
            brut.into_iter().partition(|w| w.starts_with(crate::search::INDEX_STATUS_PREFIX));
        view.status = etat.into_iter().next();
        view.warnings = reste;
        for tpl in [DEFAULT_TEMPLATE, COMPACT_TEMPLATE] {
            let rendu = render_view(&view, tpl).unwrap();
            let etat_pos = rendu.find("jamais construit").expect("la ligne d'état est rendue");
            let warn_pos = rendu.find("un autre avertissement").expect("le ⚠ reste");
            assert!(etat_pos < warn_pos, "l'état vient en tête : {rendu}");
            assert!(!rendu.contains("⚠️ _index"), "l'état n'est plus un ⚠ : {rendu}");
        }
    }

    /// **Un libellé déclaré pour une valeur de champ** : « (test) » à côté
    /// du nom, et le champ brut consommé — déclaré dans l'entité, pas codé.
    #[test]
    fn un_libelle_de_valeur_rend_a_cote_du_nom() {
        let mut results = vec![scope("take", "PortValue", 120, 140, 0.81)];
        if let Some(d) = results[0].data.as_mut() {
            d.insert("test_role".into(), CypherValue::String("case".into()));
        }
        results[0].entity = Some("Scope".into());
        let mut configs = std::collections::HashMap::new();
        let mut config = crate::config::EntityConfig::default();
        config.value_labels.insert(
            "test_role".into(),
            [("case".to_string(), "test".to_string())].into_iter().collect(),
        );
        configs.insert("Scope".to_string(), config);
        let view = build_view_with(&results, 300, true, &PathLens::default(), Some(&configs));
        let rendu = render_view(&view, DEFAULT_TEMPLATE).unwrap();
        assert!(rendu.contains("PortValue::take (test)"), "le libellé au nom : {rendu}");
        assert!(!rendu.contains("test_role=case"), "le champ brut est consommé : {rendu}");
    }

    /// Les trois façons de nommer un gabarit, et l'erreur quand il n'en est
    /// aucune — dite au montage du graphe, pas au milieu d'un tour d'agent.
    /// **Zéro résultat doit dire pourquoi.**
    ///
    /// C'est le cas qui compte : une recherche qui ne trouve rien et n'explique
    /// rien laisse un agent conclure « ça n'existe pas », alors que le moteur
    /// savait qu'il avait cherché autre chose. Le 29 août 2026, trois questions
    /// en français rendaient zéro et l'avertissement mourait dans un port que
    /// personne ne branchait.
    #[test]
    fn une_recherche_vide_dit_ce_que_le_moteur_a_averti() {
        let mut view = build_view(&[], 200, true, &PathLens::Origin);
        view.warnings = vec![
            "fuzzy search ignores separators: \"de quoi savoir\" is searched as \"dequoisavoir\"".into(),
        ];
        for tpl in [DEFAULT_TEMPLATE, COMPACT_TEMPLATE] {
            let rendu = render_view(&view, tpl).unwrap();
            assert!(rendu.contains("No results"), "rendu : {rendu}");
            assert!(
                rendu.contains("ignores separators"),
                "l'avertissement doit survivre au rendu vide : {rendu}"
            );
        }
    }

    /// Et sans avertissement, rien ne change : pas de section vide, pas de
    /// ligne parasite dans la fiche la plus fréquente.
    #[test]
    fn sans_avertissement_le_rendu_est_inchange() {
        let view = build_view(&[], 200, true, &PathLens::Origin);
        assert!(view.warnings.is_empty());
        for tpl in [DEFAULT_TEMPLATE, COMPACT_TEMPLATE] {
            let rendu = render_view(&view, tpl).unwrap();
            assert!(!rendu.contains("⚠"), "rendu : {rendu}");
            assert_eq!(rendu.trim(), "**No results.**");
        }
    }

    #[test]
    fn a_template_is_a_name_a_source_or_a_file() {
        assert_eq!(resolve_template("default").unwrap(), DEFAULT_TEMPLATE);
        assert_eq!(resolve_template("compact").unwrap(), COMPACT_TEMPLATE);
        assert_eq!(resolve_template("{{ count }}").unwrap(), "{{ count }}");

        let e = resolve_template("gabarit-qui-n-existe-pas").unwrap_err();
        assert!(e.contains("default, compact"), "{e}");

        // **Un nom, pas un chemin.** Un graphe peut être écrit par un modèle :
        // sans cette règle, `template=` serait une lecture de fichier
        // arbitraire, rendue au modèle, hors du domaine de travail.
        for tentative in ["/etc/passwd", "../../secret", "a/b"] {
            let e = resolve_template(tentative).unwrap_err();
            assert!(e.contains("un nom, pas un chemin"), "{tentative} : {e}");
        }

        // Un gabarit posé dans le répertoire prévu se charge par son nom.
        let dir = std::env::temp_dir().join("rag3weaver-gabarits-test");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("mien.md.jinja"), "{{ count }} trouvés").unwrap();
        assert_eq!(resolve_template_in("mien", &dir).unwrap(), "{{ count }} trouvés");

        let mut node = RenderResultsNodeFactory
            .create("render", &serde_json::json!({"template": "gabarit-qui-n-existe-pas"}));
        assert!(node.is_err(), "un gabarit introuvable refuse de se monter");
        node = RenderResultsNodeFactory.create("render", &serde_json::json!({"template": "compact"}));
        assert!(node.is_ok());
    }

    /// **La fiche du code, comme la maquette d'origine la voulait** : le nom
    /// et le type, le lieu copiable, la signature, et la phrase qui dit ce que
    /// ça fait. C'est cette dernière qui manquait — `docstring` ne remontait
    /// pas dans les `return_fields` de `Scope`, donc la ligne `📝` n'existait
    /// nulle part.
    #[test]
    fn a_code_result_reads_like_the_original_mockup() {
        let mut r = scope("merge_port_values", "", 192, 228, 0.0098);
        let d = r.data.as_mut().unwrap();
        d.insert("scope_type".into(), CypherValue::String("function".into()));
        d.insert("signature".into(), CypherValue::String("fn merge_port_values(a: PortValue, b: PortValue)".into()));
        d.insert("docstring".into(), CypherValue::String("Fusionne deux valeurs arrivant sur le même port.".into()));

        let md = render_results_markdown(&[r], 300);
        assert!(md.contains("### 1. merge_port_values (function) ★"), "{md}");
        assert!(md.contains("📍 `port.rs:192-228`"), "{md}");
        assert!(md.contains("🔹 `fn merge_port_values(a: PortValue, b: PortValue)`"), "{md}");
        assert!(md.contains("📝 Fusionne deux valeurs arrivant sur le même port."), "{md}");
        // Promus dans la fiche, donc absents de la liste des colonnes brutes.
        assert!(!md.contains("docstring=") && !md.contains("signature="), "{md}");
    }

    /// Un extrait qui répète la signature ne dit rien de plus, et il le dit
    /// sur deux lignes. C'est le cas de tout scope d'une ligne : sa signature
    /// **est** son contenu.
    #[test]
    fn a_snippet_that_repeats_the_signature_is_dropped() {
        let signature = "fn merge_port_values(a: PortValue, b: PortValue)";
        let mut r = scope("merge_port_values", "", 192, 228, 0.5);
        r.data.as_mut().unwrap().insert("signature".into(), CypherValue::String(signature.into()));
        r.chunk = Some(ChunkInfo {
            uuid: "c".into(),
            text: signature.into(),
            index: 0,
            score: 0.5,
            start_line: 192,
            end_line: 228,
            start_char: 0,
            end_char: 0,
            highlights: Vec::new(),
            signal: None,
        });
        let md = render_results_markdown(&[r], 300);
        assert_eq!(md.matches(signature).count(), 1, "une seule fois, pas deux :\n{md}");
        assert!(!md.contains("> fn merge_port_values"), "{md}");
    }

    /// **L'étoile doit distinguer.** Un score RRF vaut `poids / (60 + rang)` :
    /// à deux décimales, quatre résultats sortaient tous à `★ 0.01`, et un
    /// modèle qui lit quatre fois le même nombre n'apprend rien.
    #[test]
    fn the_star_gains_precision_until_it_separates() {
        let scores = [0.00983, 0.00641, 0.00632, 0.00625];
        let results: Vec<_> = scores
            .iter()
            .enumerate()
            .map(|(i, s)| scope(&format!("f{i}"), "", 1 + i as i64, 2 + i as i64, *s))
            .collect();
        let md = render_results_with(&results, 300, false);
        assert!(md.contains("★ 0.0098"), "{md}");
        assert!(md.contains("★ 0.0064") && md.contains("★ 0.0063"), "{md}");
        assert!(!md.contains("★ 0.01"), "quatre fois le même nombre n'apprend rien :\n{md}");

        // Et on ne dépense pas de décimales quand deux suffisent : la
        // précision est un remède, pas un défaut.
        let bm25: Vec<_> = [14.19, 12.95, 8.32]
            .iter()
            .enumerate()
            .map(|(i, s)| scope(&format!("g{i}"), "", 1 + i as i64, 2 + i as i64, *s))
            .collect();
        let md = render_results_with(&bm25, 300, false);
        assert!(md.contains("★ 14.19") && md.contains("★ 8.32"), "{md}");
    }

    /// La requête, quand elle est branchée, devient l'en-tête de la fiche.
    #[test]
    fn the_header_says_what_was_asked_and_where() {
        let mut view = build_view(&[scope("take", "PortValue", 1, 2, 0.5)], 300, true, &PathLens::default());
        view.query = Some("comment un port rend sa valeur".into());
        view.target = Some("Scope".into());
        let md = render_view(&view, DEFAULT_TEMPLATE).unwrap();
        assert!(md.starts_with("# Search: \"comment un port rend sa valeur\" — `Scope`"), "{md}");
    }

    /// Le décompte par type sort du `scope_type` quand il existe, de l'entité
    /// sinon — et il est trié.
    #[test]
    fn the_summary_counts_by_kind() {
        let mut a = scope("take", "PortValue", 1, 2, 0.9);
        a.data.as_mut().unwrap().insert("scope_type".into(), CypherValue::String("function".into()));
        let mut b = scope("downcast", "PortValue", 3, 4, 0.8);
        b.data.as_mut().unwrap().insert("scope_type".into(), CypherValue::String("function".into()));
        let mut c = scope("PortValue", "", 5, 6, 0.7);
        c.data.as_mut().unwrap().insert("scope_type".into(), CypherValue::String("struct".into()));

        let md = render_results_markdown(&[a, b, c], 300);
        assert!(md.contains("| function | 2 |"), "{md}");
        assert!(md.contains("| struct | 1 |"), "{md}");
        // Le type est dans la fiche, plus dans la liste des colonnes brutes.
        assert!(md.contains("(function) ★"), "{md}");
        assert!(!md.contains("scope_type="), "{md}");
    }
}

#[cfg(test)]
mod tree_tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn tree_keeps_nested_values_long_text_and_empty_values() {
        let long = "resurrection ".repeat(100);
        let value = json!({"name":"Example","colors":["Black","Green"],"owned":0,
            "abilities":[{"id":7,"text":long}],"missing":null,"empty":[],
            "matchedChildren":[{"uuid":"same","relation":"CardAbility","score":0.7}]});
        let output=structured_tree(&value);
        assert!(output.contains(&long));
        for expected in ["colors: [Black; Green]","owned: 0","missing: null","empty: []","abilities","matchedChildren","CardAbility","uuid: same"] {
            assert!(output.contains(expected),"missing {expected}: {output}");
        }
        assert_eq!(value["abilities"][0]["text"],long);
    }
    #[test]
    fn template_can_project_without_mutating_the_payload() {
        let value=json!({"name":"Card","internal":"hash","nested":{"x":[1,2,3]}});
        let output=rendre(&json!({"payload":value}),"{{ payload | without_fields(['internal']) | tree }}").unwrap();
        assert!(!output.contains("hash"));
        assert!(output.contains("x: [1; 2; 3]"));
        assert_eq!(value["internal"],"hash");
    }
    #[test]
    fn public_projection_preserves_domain_values_and_excludes_vector_padding() {
        let original=serde_json::json!({"uuid":"id","data":{"_hash":"secret","embedding__model":[0.1],"unused":null,"owned":0,"flag":false,"abilities":[{"text":"all rules"}]}});
        let projected=public_payload(original.clone());
        assert_eq!(projected["uuid"],"id");
        assert_eq!(projected["data"]["owned"],0);
        assert_eq!(projected["data"]["flag"],false);
        assert_eq!(projected["data"]["abilities"][0]["text"],"all rules");
        assert!(!projected["data"].as_object().unwrap().contains_key("embedding__model"));
        assert!(!projected["data"].as_object().unwrap().contains_key("unused"));
        assert!(original["data"].as_object().unwrap().contains_key("embedding__model"));
    }
    #[test]
    fn tree_template_uses_full_payload_instead_of_bounded_snippets() {
        let results: Vec<UnifiedResult>=serde_json::from_value(json!([{"uuid":"u","score":0.5,"entity":"Card","data":{"name":"Title","text":"z".repeat(1000),"abilities":[{"text":"unique nested effect"}]}}])).unwrap();
        let view=build_view(&results,10,false,&PathLens::default());
        let rendered=render_view(&view,builtin_template("tree").unwrap()).unwrap();
        assert!(rendered.contains(&"z".repeat(1000)));
        assert!(rendered.contains("unique nested effect"));
    }
}

/// **Les lignes d'un Plan, rendues pour une interface** (`json=rows`), et les
/// refus qui empêchent qu'elles se perdent.
#[cfg(test)]
mod rows_tests {
    use super::*;
    use crate::dataflow::{DataflowGraph, DataflowRuntime};
    use serde_json::{json, Value};

    /// Un amont qui pose ce qu'on lui donne sur `rows`, `total` et `results`.
    struct Amont {
        rows: Option<Value>,
        total: Option<Value>,
    }

    impl Node for Amont {
        fn name(&self) -> &str {
            "plan"
        }
        fn node_type(&self) -> &'static str {
            "Amont"
        }
        fn outputs(&self) -> Vec<PortDef> {
            vec![
                PortDef::value("rows", PortType::Map, false),
                PortDef::value("total", PortType::Map, false),
                PortDef::value("results", PortType::Results, false),
            ]
        }
        fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
            if let Some(r) = self.rows.take() {
                ctx.set_output("rows", PortValue::new(r));
            }
            if let Some(t) = self.total.take() {
                ctx.set_output("total", PortValue::new(t));
            }
            ctx.set_output("results", PortValue::new(Vec::<UnifiedResult>::new()));
            Ok(())
        }
    }

    const PROVENANCE: &str = "Lu par l’analyseur (tree-sitter), pas par un compilateur.";

    /// Rend avec `config`, l'amont branché sur `ports` ; le texte, ou le refus.
    fn rendre(config: Value, amont: Amont, ports: &[&str]) -> Result<String, String> {
        let mut g = DataflowGraph::new();
        g.add_node(Box::new(amont)).unwrap();
        g.add_node(RenderResultsNodeFactory.create("render", &config)?).unwrap();
        for p in ports {
            g.connect("plan", p, "render", p).unwrap();
        }
        let out = DataflowRuntime::new(10).execute(&mut g)?;
        // Un texte, ou l'objet que json=rows pose sur `text`.
        let v = out.get("render", "text").expect("le texte du rendu");
        Ok(v.downcast::<String>().cloned().or_else(|| v.downcast::<Value>().map(Value::to_string)).expect("du texte ou du json"))
    }

    fn lignes() -> Value {
        json!([{"name": "Compteur", "start_line": 1, "parent_name": null}, {"name": "inc", "start_line": 2, "parent_name": "Compteur"}])
    }

    /// json=rows : les trois clés, toujours ; `rows` tel que l'amont le sort.
    #[test]
    fn json_of_rows_has_three_fixed_keys() {
        let config = json!({"format": "json", "json": "rows", "provenance": PROVENANCE});
        let t = rendre(config.clone(), Amont { rows: Some(lignes()), total: Some(json!(7)) }, &["rows", "total", "results"]).unwrap();
        let v: Value = serde_json::from_str(&t).unwrap();
        assert_eq!(v, json!({"rows": lignes(), "total": 7, "provenance": PROVENANCE}));
        // Sans total ni provenance : les clés restent, à null.
        let t = rendre(json!({"format": "json", "json": "rows"}), Amont { rows: Some(json!([])), total: None }, &["rows"]).unwrap();
        let v: Value = serde_json::from_str(&t).unwrap();
        assert_eq!(v, json!({"rows": [], "total": null, "provenance": null}));
    }

    /// Le json par défaut (`results`) ne change pas : les résultats bruts.
    #[test]
    fn json_of_results_is_unchanged() {
        let t = rendre(json!({"format": "json"}), Amont { rows: None, total: None }, &["results"]).unwrap();
        assert_eq!(t, "[]");
    }

    /// La provenance et le total vont dans la vue du gabarit markdown.
    #[test]
    fn provenance_and_total_reach_the_markdown_view() {
        let config = json!({"json": "rows", "provenance": PROVENANCE, "template": "{{ provenance }} / {{ total }}"});
        let t = rendre(config, Amont { rows: Some(lignes()), total: Some(json!(7)) }, &["rows", "total", "results"]).unwrap();
        assert_eq!(t, format!("{PROVENANCE} / 7"));
    }

    /// Les refus, nommés : une valeur de `json` inconnue à la construction ;
    /// json=rows sans `rows`, json=results avec `rows` ou `total`, à
    /// l'exécution comme au chargement.
    #[test]
    fn what_would_be_lost_is_refused_by_name() {
        let e = RenderResultsNodeFactory.create("render", &json!({"json": "lignes"})).err().expect("une valeur inconnue");
        assert!(e.contains("lignes") && e.contains("results | rows"), "{e}");

        let e = rendre(json!({"format": "json", "json": "rows"}), Amont { rows: None, total: None }, &["results"]).unwrap_err();
        assert!(e.contains("json=rows") && e.contains("rows n'est pas branchée"), "{e}");
        let e = rendre(json!({"format": "json"}), Amont { rows: Some(lignes()), total: None }, &["rows", "results"]).unwrap_err();
        assert!(e.contains("elles seraient perdues"), "{e}");
        let e = rendre(json!({"format": "json"}), Amont { rows: None, total: Some(json!(3)) }, &["total", "results"]).unwrap_err();
        assert!(e.contains("elles seraient perdues"), "{e}");

        // Au chargement d'un outil : les mêmes, par les arêtes, quand le format
        // peut valoir json (écrit, ou lié à un paramètre comme outline).
        let def_avec = |config: Value, ports: &[&str]| crate::dataflow::GraphDefinition {
            nodes: vec![
                crate::dataflow::NodeDef { name: "plan".into(), node_type: "PlanNode".into(), config: json!({}) },
                crate::dataflow::NodeDef { name: "render".into(), node_type: "RenderResultsNode".into(), config },
            ],
            edges: ports
                .iter()
                .map(|p| crate::dataflow::EdgeDef { from_node: "plan".into(), from_port: (*p).into(), to_node: "render".into(), to_port: (*p).into() })
                .collect(),
        };
        let def = |json_de: &str, ports: &[&str]| def_avec(json!({"format": "json", "json": json_de}), ports);
        assert!(verifier_le_cablage("t", &def("rows", &["results", "rows", "total"])).is_ok());
        assert!(verifier_le_cablage("t", &def("results", &["results"])).is_ok());
        let e = verifier_le_cablage("t", &def("rows", &["results"])).unwrap_err();
        assert!(e.starts_with("t: le rendu render") && e.contains("rows n'est pas branchée"), "{e}");
        let e = verifier_le_cablage("t", &def("results", &["results", "total"])).unwrap_err();
        assert!(e.contains("elles seraient perdues"), "{e}");
        // Le format lié à un paramètre (format=$format) peut valoir json : jugé.
        let e = verifier_le_cablage("t", &def_avec(json!({"format": "$format"}), &["results", "rows"])).unwrap_err();
        assert!(e.contains("elles seraient perdues"), "{e}");
        // Le chargement n'est pas plus strict que l'exécution : en markdown (écrit,
        // ou par défaut), total et rows vont à la vue, rien n'est perdu.
        assert!(verifier_le_cablage("t", &def_avec(json!({"format": "markdown"}), &["results", "total"])).is_ok());
        assert!(verifier_le_cablage("t", &def_avec(json!({}), &["results", "rows", "total"])).is_ok());
        // En json=rows, rien ne lit `text` en aval : il porte un objet.
        let mut aval = def("rows", &["results", "rows"]);
        aval.edges.push(crate::dataflow::EdgeDef { from_node: "render".into(), from_port: "text".into(), to_node: "plan".into(), to_port: "params".into() });
        let e = verifier_le_cablage("t", &aval).unwrap_err();
        assert!(e.contains("text porte un objet") && e.contains("plan.params"), "{e}");
        // Une clé liée n'a pas de valeur au chargement : jugée à l'exécution.
        assert!(verifier_le_cablage("t", &def_avec(json!({"format": "$format", "json": "$json"}), &["results", "rows"])).is_ok());
    }
}
