//! Le code comme graphe (doc 02 du 25 août 2026) : `File`, `Scope`,
//! `Library` et leurs relations, extraits par `codeparsers` et persistés par le
//! chemin d'ingestion ordinaire du catalogue.
//!
//! - [`register_code_schema`] déclare les trois entités et les neuf relations
//!   — le `CODE_SCHEMA` de février, avec `hashsafe` pour des identités stables
//!   (`File` par chemin, `Scope` par clé déterministe, `Library` par nom).
//! - [`analyze`] parse un jeu de sources (chemin relatif + contenu) et rend
//!   une [`CodeAnalysis`] : des enregistrements plats, sérialisables, prêts à
//!   être ingérés — ou inspectés.
//! - [`Catalog::ingest_code`] les persiste : `ingest_entities` × 3, `link` par
//!   relation, `drain`.
//!
//! `File` **n'est jamais chunké** au sens du contenu : son seul champ de
//! contenu est son chemin (un chunk de quelques octets), ce qui le rend
//! cherchable par nom sans en faire un article de catalogue. Il porte le
//! `content_hash` et le curseur de source qui font de lui l'index du fichier
//! réel — `read` compare, et sait quand l'index est périmé.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde::{Deserialize, Serialize};

use codeparsers::parallel::project_parser::{
    detect_language_from_path, is_code_parser_supported, ParseProjectOptions, ProjectParser,
    ProjectParserOptions,
};
use codeparsers::relationship_resolution::types::{RelationshipResolverOptions, RelationshipType};
use codeparsers::scope_extraction::types::{ScopeInfoType, UsageKind, UsageSite};

use crate::catalog::{Catalog, CatalogError};
use crate::config::{ChunkStrategy, ChunkingConfig, EntityConfig, FieldType, RelationDef, SimpleFieldDef};
use crate::connection::CypherValue;
use crate::records::RefOrUuid;

pub const FILE: &str = "File";
pub const SCOPE: &str = "Scope";
pub const LIBRARY: &str = "Library";

/// `(relation, from, to)` — les neuf du `CODE_SCHEMA` de février.
/// Le point de rendez-vous entre celui qui définit un nom et ceux qui
/// l'attendent — voir [doc 17](../../docs/25-aout-2026-18h58/17-relations-a-travers-les-lots.md).
/// Invisible pour l'agent au sens où il n'a rien à y faire, mais parfaitement
/// interrogeable : « qui mentionne `merge_port_values` ? » est une vraie
/// question.
pub const SYMBOL: &str = "Symbol";

pub const RELATIONS: [(&str, &str, &str); 15] = [
    ("DEFINED_IN", SCOPE, FILE),
    ("CONSUMES", SCOPE, SCOPE),
    ("CONSUMED_BY", SCOPE, SCOPE),
    ("INHERITS_FROM", SCOPE, SCOPE),
    ("IMPLEMENTS", SCOPE, SCOPE),
    ("PARENT_OF", SCOPE, SCOPE),
    ("HAS_PARENT", SCOPE, SCOPE),
    ("DECORATES", SCOPE, SCOPE),
    ("USES_LIBRARY", SCOPE, LIBRARY),
    // La couche de rendez-vous : ce qu'un scope offre, ce qu'il attend.
    ("DEFINES", SCOPE, SYMBOL),
    ("MENTIONS", SCOPE, SYMBOL),
    // **Les verrous qu'un scope prend** : vers le symbole du champ mutex,
    // `Classe::champ`, que la classe définit (DEFINES). Posée à l'ingestion :
    // le propriétaire se lit sur place (`this`, `self`, un type lu).
    ("LOCKS", SCOPE, SYMBOL),
    // **Les tests par requêtes** (`workspace.queries_via`) : ce qu'un test
    // demande par une requête — le nom appelé, ou les symboles qu'un mot-clé
    // déclaré désigne — et le nom qu'une classe enregistre.
    ("QUERIES", SCOPE, SYMBOL),
    ("REGISTERS", SCOPE, SYMBOL),
    // **Chaque site d'un nom** (lot 2 de l'intra-scope, règles 18) : une arête par occurrence, du scope qui l'écrit
    // vers le symbole du nom, avec sa ligne, sa colonne, sa plage d'octets et son rôle. Clée par la plage : deux
    // sites d'un même scope restent deux arêtes. Ni plein texte, ni morceau, ni vecteur (Lucie, 20 novembre 2026).
    ("OCCURS", SCOPE, SYMBOL),
];

/// La clé d'`OCCURS` : la plage d'octets du site.
pub const OCCURS_KEY: [&str; 2] = ["byte_start", "byte_end"];

/// Répertoires qu'on ne parse jamais.
pub const SKIPPED_DIRS: [&str; 8] = ["target", "node_modules", ".git", "dist", "build", ".venv", "venv", "__pycache__"];

/// **Extensions qu'on n'ingère jamais** — artefacts de build, données, binaires.
///
/// La couche la moins chère des trois : elle se décide sur le **nom**, donc
/// avant d'ouvrir le fichier. Mesurée sur ce dépôt le 30 août 2026 : 494
/// fichiers, 365 Mo, dont 260 Mo de `.csv` de test.
///
/// Ce qui n'est pas ici n'est pas innocent pour autant : `.json` est parfois
/// une configuration écrite à la main et parfois un corpus de 21 Mo. C'est
/// [`TEXT_MAX_BYTES`] qui tranche ce que l'extension ne peut pas trahir.
pub const SKIPPED_EXTENSIONS: [&str; 28] = [
    // verrous et sorties de compilation
    "lock", "d", "o", "a", "so", "dylib", "rlib", "rmeta", "pyc", "class", "map",
    // journaux
    "log",
    // données
    "csv", "parquet", "npy", "db", "sqlite", "arrow",
    // binaires et médias
    "wasm", "node", "png", "jpg", "jpeg", "gif", "pdf", "gz", "zip", "bin",
];

/// Motifs de nom qu'on n'ingère jamais : minifiés et verrous de dépendances,
/// que l'extension seule ne distingue pas de leur source.
pub const SKIPPED_NAME_PATTERNS: [&str; 4] = [".min.js", ".min.css", "-lock.json", ".generated."];

/// **Au-delà, un fichier texte n'est plus de la prose.**
///
/// Un seuil est un proxy, et il sera faux un jour — une spécification écrite à
/// la main de 300 Kio serait écartée. Il est retenu parce que la mesure du
/// 30 août 2026 le rend franc : sur ce dépôt, les 26 fichiers texte au-dessus
/// sont des corpus de banc, des dictionnaires, des `consoledump` et du Cypher
/// généré, **sans exception**, tandis que le plus gros document écrit par
/// quelqu'un fait 72 Kio.
///
/// Ce qui rend le proxy acceptable n'est pas sa justesse : c'est que ce qu'il
/// écarte se **compte** dans `CodeAnalysis::skipped`, au lieu de disparaître.
pub const TEXT_MAX_BYTES: usize = 128 * 1024;

/// Ce qu'on fait d'un fichier — le fait, pas encore la conséquence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Une grammaire existe : scopes, imports, relations.
    Code,
    /// Aucune grammaire, mais quelqu'un l'a écrit : **un** scope
    /// `texte_brut` couvrant tout le fichier.
    Texte,
    /// Hors index, avec la raison — jamais en silence.
    Ecarte(&'static str),
}

/// **La politique, en un seul endroit.** codeparsers rend des faits ; c'est
/// ici qu'on décide, et la décision se dit.
///
/// L'ordre compte : la liste noire d'abord parce qu'elle est gratuite, le
/// seuil ensuite parce qu'il demande la taille.
pub fn verdict(path: &str, size: usize) -> Verdict {
    let nom = Path::new(path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if SKIPPED_NAME_PATTERNS.iter().any(|m| nom.contains(m)) {
        return Verdict::Ecarte("généré ou minifié");
    }
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    if SKIPPED_EXTENSIONS.contains(&ext.as_str()) {
        return Verdict::Ecarte("artefact de build ou données");
    }
    if is_code_parser_supported(path) {
        return Verdict::Code;
    }
    // Un fichier sans extension est presque toujours un outil ou un artefact
    // (`Makefile` mis à part), et sans extension on ne peut rien en dire.
    if ext.is_empty() {
        return Verdict::Ecarte("sans extension");
    }
    if size > TEXT_MAX_BYTES {
        return Verdict::Ecarte("texte trop gros pour être de la prose");
    }
    Verdict::Texte
}

/// La raison d'un fichier binaire écarté.
pub const REASON_BINARY: &str = "binaire";

/// **La porte unique de l'index** : ce qu'un fichier doit passer pour être
/// indexé, que ce soit par l'index entier (`code_sync::sync_source`), par la
/// montre (son scanner et sa réconciliation) ou par une réindexation. Avant
/// le 12 octobre 2026, la montre ne passait que la liste de la source :
/// 722 fichiers écartés par l'index (données, générés, binaires) étaient
/// réintégrés à chaque redémarrage de l'hôte de Lucie.
///
/// Sans contenu, le chemin seul : le verdict sans la taille, et le dossier des
/// générés. Avec le contenu : le verdict avec la taille, un binaire (un octet
/// nul dans la tête, la règle de git ; la lecture d'une source rend du texte
/// par `from_utf8_lossy`, qui garde les nuls), et les marqueurs des générés.
/// Rend la raison d'un refus, toujours nommée.
pub fn admission(path: &str, content: Option<&str>, generated: &crate::generated::GeneratedPolicy) -> Result<(), &'static str> {
    if let Verdict::Ecarte(raison) = verdict(path, content.map_or(0, str::len)) {
        return Err(raison);
    }
    if let Some(raison) = generated.reason_by_path(path) {
        return Err(raison);
    }
    if let Some(raison) = generated.index_exclude.reason_by_path(path) {
        return Err(raison);
    }
    if let Some(contenu) = content {
        let mut tete = contenu.len().min(8000);
        while !contenu.is_char_boundary(tete) {
            tete -= 1;
        }
        if contenu[..tete].contains('\0') {
            return Err(REASON_BINARY);
        }
        if let Some(raison) = generated.reason(path, contenu) {
            return Err(raison);
        }
        if let Some(raison) = generated.index_exclude.reason(path, contenu) {
            return Err(raison);
        }
    }
    Ok(())
}

// ─── Schéma ──────────────────────────────────────────────────────────────────

fn field(t: FieldType) -> SimpleFieldDef {
    SimpleFieldDef { field_type: t, ..Default::default() }
}
/// Un champ indexé **et** son vocabulaire : sans lui, le filtre existe sans
/// que personne puisse le nommer.
fn field_values(t: FieldType, values: &[&str]) -> SimpleFieldDef {
    SimpleFieldDef {
        field_type: t,
        values: Some(values.iter().map(|v| v.to_string()).collect()),
        ..Default::default()
    }
}
fn title_and_content(t: FieldType) -> SimpleFieldDef {
    SimpleFieldDef { field_type: t, is_title: true, is_content: true, ..Default::default() }
}
fn title(t: FieldType) -> SimpleFieldDef {
    SimpleFieldDef { field_type: t, is_title: true, ..Default::default() }
}
fn content(t: FieldType) -> SimpleFieldDef {
    SimpleFieldDef { field_type: t, is_content: true, ..Default::default() }
}

/// Chunking des scopes : 1000 / 100 depuis février (« ~250 tokens »). À
/// dériver de la fenêtre du modèle d'embedding quand on saura la lire.
/// The default shortest container that is a search candidate (2.12): the folded namespaces measured on the
/// rag3db repository held 41 to 61 characters.
pub const CONTAINER_MIN_CHARS: usize = 80;

/// **The scope types that declare a value** (c7, 20 November 2026): a variable, a constant (a type of its own in
/// codeparsers), a type alias; a field of a class is a `variable`. The callables are not among them.
pub const VALUE_DECLARATIONS: [&str; 3] = ["variable", "constant", "type_alias"];

/// **The shortest declaration of a value that is a vector candidate** (c7 and Lucie, 20 November 2026): a leaf of
/// [`VALUE_DECLARATIONS`] whose content and docstring hold fewer characters has no chunk, so no vector, whatever its
/// type among them; it keeps its full-text document, so it is still found by its name. luciepc's 88 %:
/// `s=index.read_text()`, 18 characters, won by the vector. A short function keeps its vector.
pub const VARIABLE_MIN_CHARS: usize = 80;

/// [`default_scope_chunking`], with the shortest container that is a search candidate given (2.12).
pub fn scope_chunking_with(container_min_chars: usize) -> ChunkingConfig {
    scope_chunking_with_thresholds(container_min_chars, VARIABLE_MIN_CHARS)
}

/// [`default_scope_chunking`], with both thresholds given: the shortest container (`workspace.container_min_chars`)
/// and the shortest `variable` (`workspace.variable_min_chars`).
pub fn scope_chunking_with_thresholds(container_min_chars: usize, variable_min_chars: usize) -> ChunkingConfig {
    ChunkingConfig {
        not_candidate: vec![
            crate::config::NotCandidate {
            name: String::new(),
            takes_out: crate::config::TakesOut::ChunksAndFullText,
            leaf_field: None,
            fold_mark: String::new(),
            type_field: "scope_type".into(),
            types: vec!["namespace".into(), "module".into()],
            text_fields: vec!["content".into(), "docstring".into()],
            min_chars: container_min_chars,
            structure_field: Some("content".into()),
            language_field: Some("language".into()),
            structure: container_structure(),
            },
            // A short declaration of a value, by size whatever its type among them: its chunks only (its name stays
            // findable by the full text). A short function keeps its vector: its name and body carry a meaning.
            crate::config::NotCandidate {
                name: "value".into(),
                takes_out: crate::config::TakesOut::Chunks,
                leaf_field: Some("content".into()),
                fold_mark: "…".into(),
                type_field: "scope_type".into(),
                types: VALUE_DECLARATIONS.iter().map(|t| t.to_string()).collect(),
                text_fields: vec!["content".into(), "docstring".into()],
                min_chars: variable_min_chars,
                structure_field: None,
                language_field: None,
                structure: Default::default(),
            },
        ],
        ..default_scope_chunking_without_rule()
    }
}

/// **The scope chunking for the embedders of a base** (ticket of embarquement, 20 November 2026): the container rule,
/// and the bound of a whole chunk set by the smallest of these embedders — in bytes first, then in tokens counted by
/// its tokenizer. An embedder none declares leaves `max_size` alone.
pub fn scope_chunking_for<'a>(
    container_min_chars: usize,
    variable_min_chars: usize,
    embedders: impl IntoIterator<Item = &'a str>,
) -> ChunkingConfig {
    let mut c = scope_chunking_with_thresholds(container_min_chars, variable_min_chars);
    if let Some((octets, borne)) = crate::tokens::bound_for(embedders, crate::tokens::DEFAULT_MARGIN) {
        c.max_chunk_size = Some(octets);
        c.token_bound = Some(borne);
    }
    c
}

/// **The lines of pure structure of a container, by language** (c7, 19 November 2026): C and C++, a brace alone,
/// `namespace x {` folded or not, a forward declaration; Rust, `mod x;`, `pub mod x {`, a brace alone. Python and
/// JavaScript come when they do.
fn container_structure() -> std::collections::BTreeMap<String, Vec<crate::config::StructureLine>> {
    use crate::config::StructureLine;
    let c_family = || {
        vec![
            StructureLine::BraceOnly,
            StructureLine::Opening { keyword: "namespace".into() },
            StructureLine::ForwardDeclaration {
                keywords: ["class", "struct", "union", "enum class", "enum struct", "enum"].map(String::from).to_vec(),
            },
        ]
    };
    let rust = vec![StructureLine::BraceOnly, StructureLine::Opening { keyword: "mod".into() }];
    std::collections::BTreeMap::from([("c".to_string(), c_family()), ("cpp".to_string(), c_family()), ("rust".to_string(), rust)])
}

/// The scope chunking, with the container rule at its default threshold.
pub fn default_scope_chunking() -> ChunkingConfig {
    scope_chunking_with(CONTAINER_MIN_CHARS)
}

fn default_scope_chunking_without_rule() -> ChunkingConfig {
    // **Par lignes, façon ragforge** (6 septembre 2026) : 30 lignes ou 1 500
    // caractères, jamais au milieu d'une ligne, 5 lignes de recouvrement
    // seulement au-delà. Avant : sémantique 1 000 / 100, une découpe de prose
    // qui ne connaît ni bloc ni accolade.
    ChunkingConfig {
        max_size: 1500,
        overlap: 0,
        strategy: ChunkStrategy::Lines,
        max_lines: 30,
        overlap_lines: 5,
        ..Default::default()
    }
}

pub fn file_config() -> EntityConfig {
    let mut fields = HashMap::new();
    // **Absolu dans sa source**, toujours (doc 04 v3). Pas relatif à la
    // racine d'analyse, qui n'est qu'un point de vue.
    fields.insert("path".into(), title_and_content(FieldType::String));
    // D'où viennent les octets : `file` pour le système de fichiers local,
    // `snapshot:…` pour un instantané. Connu à l'ingestion, jamais deviné.
    fields.insert("source".into(), field(FieldType::String));
    // Coordonnées : d'autres façons de nommer le même fichier, produites par
    // les fournisseurs souscrits ([`crate::origin::Coordinates`]). Des champs
    // comme les autres — donc `hashsafe` peut les prendre, et la politique
    // d'identité se change sans une ligne de moteur.
    fields.insert("repo".into(), field(FieldType::String));
    fields.insert("repo_path".into(), field(FieldType::String));
    fields.insert("revision".into(), field(FieldType::String));
    fields.insert("absolute_path".into(), field(FieldType::String));
    fields.insert("language".into(), field(FieldType::String));
    fields.insert("lines_of_code".into(), field(FieldType::Integer));
    fields.insert("size_bytes".into(), field(FieldType::Integer));
    fields.insert("content_hash".into(), field(FieldType::String));
    // Curseur de source (commit git, instant de balayage…) — vide tant que
    // `FileSource` n'existe pas ; le champ est là pour ne pas migrer.
    fields.insert("cursor".into(), field(FieldType::String));
    // **Les `#include` du fichier**, tels qu'écrits (sans guillemets ni chevrons), un par ligne :
    // C et C++ seulement. Ils disent ce que le fichier voit (`Inclusions`) ; nul pour une base
    // d'avant le champ, et la visibilité ne filtre alors rien.
    fields.insert("includes".into(), field(FieldType::String));
    // **La version de l'analyse** qui a écrit la ligne (page 06, § 13) : avec `content_hash`, l'empreinte
    // indexée du fichier. '' sur une ligne d'avant le champ : tout y repasse une fois.
    fields.insert("analyse".into(), field(FieldType::String));
    EntityConfig {
        fields,
        // La politique par défaut : **copie de travail**. Un fichier, un
        // nœud, mis à jour sur place ; la révision est une propriété. Un
        // gestionnaire de commits déclarerait `["repo", "revision",
        // "repo_path"]` et aurait un nœud par révision — même moteur, même
        // schéma, autre configuration (doc 04 §10).
        hashsafe: Some(vec!["source".into(), "path".into()]),
        return_fields: Some(vec!["language".into(), "lines_of_code".into(), "cursor".into()]),
        // Un fichier supprimé de sa source part à la fin de la synchronisation
        // de celle-ci (`code_sync::sync_source`) ; une édition n'en supprime
        // pas, le grain fin n'a donc pas lieu d'être ici.
        snapshot: Some(crate::config::SnapshotConfig {
            fine_scope_via: None,
            scope: vec!["source".into()],
            fine_scope: vec![],
            max_missing_ratio: 0.5,
            on_missing: crate::config::OnMissing::Delete,
            keep_for: None,
        }),
        ..Default::default()
    }
}

pub fn scope_config(chunking: ChunkingConfig) -> EntityConfig {
    let mut fields = HashMap::new();
    fields.insert("name".into(), title(FieldType::String));
    // **La signature n'est plus un champ de contenu** (6 septembre 2026) :
    // c'est la première ligne du texte propre, déjà dans `content`. L'embarquer
    // à part faisait un vecteur de plus par scope — 1 633 sur 4 240 — pour un
    // texte que le premier chunk porte déjà. Elle reste rendue et filtrable.
    fields.insert("signature".into(), field(FieldType::Text));
    fields.insert("content".into(), content(FieldType::Text));
    // La docstring, elle, précède la déclaration : hors de l'empan, donc hors
    // de `content`. Elle reste embarquée à part, comme chez ragforge.
    fields.insert("docstring".into(), content(FieldType::Text));
    // **Le vocabulaire, déclaré.** Les douze premiers viennent de
    // `ScopeInfoType` ; `texte_brut` est ce qu'on n'a pas essayé de parser.
    // C'est la réponse à « code ou texte ? » : `scope_type != 'texte_brut'`.
    fields.insert(
        "scope_type".into(),
        field_values(
            FieldType::String,
            &[
                "class", "interface", "function", "method", "enum", "type_alias", "namespace",
                "module", "variable", "lambda", "constant", "block", "texte_brut",
            ],
        ),
    );
    fields.insert("file_path".into(), field(FieldType::String));
    // La source du fichier qui le contient — le même chemin relatif peut
    // exister dans deux sources, ce sont deux fichiers.
    fields.insert("source".into(), field(FieldType::String));
    // Les coordonnées portables, dénormalisées depuis `File` : `repo` est ce
    // qu'un domaine d'agent filtrera, `repo_path` ce que le rendu affiche.
    // Une jointure par scope à l'affichage coûterait plus que ces deux
    // colonnes.
    fields.insert("repo".into(), field(FieldType::String));
    fields.insert("repo_path".into(), field(FieldType::String));
    fields.insert("parent_name".into(), field(FieldType::String));
    fields.insert("language".into(), field(FieldType::String));
    // **Ce que les tests sont** (codeparsers, `ScopeInfo.test`) : des champs
    // comme les autres, vides pour un scope qui n'est pas de test — vides et
    // non nuls, le cœur refusant un `SET` à champ nul qu'un `CREATE` accepte.
    // `test_role` : case (un test), suite, support (code qui n'existe que
    // pour les tests) ; `test_certainty` : certain (la syntaxe le dit) ou
    // convention (seul le nom) ; `test_name` : le nom du test quand ce n'est
    // pas celui du scope (`CalcTest.Adds` pour un `TEST` de gtest).
    fields.insert("test_role".into(), field(FieldType::String));
    fields.insert("test_certainty".into(), field(FieldType::String));
    fields.insert("test_name".into(), field(FieldType::String));
    // **Ce que le conteneur déclare** (une classe, un namespace) : ses
    // méthodes et fonctions, avec ligne et signature, en JSON
    // `[{name, line, signature, kind}]`, vide s'il n'en déclare pas. En C++,
    // une déclaration n'est pas un scope (son corps est ailleurs) : c'est ici
    // qu'elle se lit, et `usages` la rend (« déclaré foo.h:5 dans Foo »).
    fields.insert("declarations".into(), field(FieldType::String));
    // **Les types écrits** : les champs typés d'une classe (`[{name, type}]`,
    // le type tel qu'écrit) et le type de retour d'une fonction — de quoi
    // typer au rendez-vous un receveur qui passe par un champ ou un retour
    // déclaré dans un autre fichier (`info.table->update()`, le champ dans un
    // .h). Vides quand il n'y en a pas.
    fields.insert("field_types".into(), field(FieldType::String));
    fields.insert("return_type".into(), field(FieldType::String));
    // « oui » : une méthode portée par un bloc `impl Trait for Type` (codeparsers `trait_impl`). À
    // nom et type égaux, la méthode propre du type passe avant. Vide sinon.
    fields.insert("trait_impl".into(), field(FieldType::String));
    fields.insert("template_params".into(), field(FieldType::String));
    // **The bases of a class, as written** (`extends` / `implements`, a C++ `: public Base`), comma-separated
    // (16 November 2026): a typed call whose method is defined in a base is reached through it.
    fields.insert("base_types".into(), field(FieldType::String));
    // **Le chemin écrit du propriétaire** (codeparsers `parent_path`, 15 novembre 2026) : `kz::Foo` pour
    // une définition C++ `kz::Foo::qux`, `crate::a::Foo` pour un bloc `impl … for crate::a::Foo` et ses
    // méthodes ; vide quand le code ne l'écrit pas, jamais deviné. `parent_name` reste le nom court.
    fields.insert("parent_path".into(), field(FieldType::String));
    // « oui » : un bloc qui prolonge un type défini ailleurs (un `impl` Rust) — la navigation y lit un
    // bloc, pas le type lui-même. Vide sinon (une base d'avant le lit `''`, le défaut typé de l'ajout).
    fields.insert("extends_type".into(), field(FieldType::String));
    fields.insert("start_line".into(), field(FieldType::Integer));
    fields.insert("end_line".into(), field(FieldType::Integer));
    // Les enfants repliés dans `content` : de quoi rendre un extrait avec
    // les lignes du fichier, pas celles du texte propre.
    fields.insert("folds".into(), field(FieldType::String));
    fields.insert("start_byte".into(), field(FieldType::Integer));
    fields.insert("end_byte".into(), field(FieldType::Integer));
    // Clé déterministe de `codeparsers` : `blake3(file:name:type:signature)`,
    // stable quand les lignes bougent.
    fields.insert("key".into(), field(FieldType::String));
    EntityConfig {
        fields,
        chunking,
        hashsafe: Some(vec!["key".into()]),
        // Ce qu'un résultat de recherche doit dire pour qu'on puisse le lire.
        // **La documentation fait partie de ce qu'un résultat doit dire.** Elle
        // manquait : la fiche rendue n'avait donc jamais sa ligne `📝`, celle
        // qui, dans la maquette d'origine, dit en une phrase *ce que fait* le
        // scope — la seule ligne qu'on lit avant de décider d'ouvrir le
        // fichier. Elle est bornée au rendu (`max_chars`), pas ici.
        return_fields: Some(vec![
            "file_path".into(), "start_line".into(), "end_line".into(),
            "scope_type".into(), "parent_name".into(), "test_role".into(),
            "docstring".into(), "signature".into(), "folds".into(),
        ]),
        source_lines: Some(crate::config::SourceLines {
            field: "content".into(),
            start_line: Some("start_line".into()),
            folds: Some("folds".into()),
        }),
        // **La pondération par genre, tranchée par Lucie le 3 octobre 2026**
        // (doc des mesures du même jour) : les fonctions et méthodes à 1,0,
        // tout le reste à 0,85 — l'« ombre pondérée » du filtre G du banc,
        // qu'elle rejoint à sa variance près (0,407 contre 0,409) en gardant
        // tout : un poids, jamais un filtre. 0,85 est la plus douce des
        // valeurs qui y arrivent. **Ce que le banc ne voit pas** : aucune de
        // ses questions n'a un fichier entier, un module ou un espace de noms
        // pour bonne réponse — il mesure ce que la dévaluation rend aux
        // fonctions, pas ce qu'elle coûte à « quel fichier gère X » ; c'est
        // pour ces questions-là que la valeur reste douce. Un graphe
        // (`weights` du nœud) ou un appelant la surchargent par l'échelle du
        // pas C.
        // La marque de test, lisible : « (test) » à côté du nom plutôt que
        // `test_role=case` — un libellé déclaré pour une valeur de champ,
        // pas une règle du moteur (orchestration, 4 octobre).
        value_labels: [(
            "test_role".to_string(),
            [
                ("case".to_string(), "test".to_string()),
                ("suite".to_string(), "suite de tests".to_string()),
                ("support".to_string(), "support de test".to_string()),
            ]
            .into_iter()
            .collect(),
        )]
        .into_iter()
        .collect(),
        field_weights: vec![
            crate::search::FieldWeight {
                field: "scope_type".into(),
                weights: [("function".to_string(), 1.0), ("method".to_string(), 1.0)]
                    .into_iter()
                    .collect(),
                default: 0.85,
            },
            // **Les tests à 0,5** (session recherche, banc étagé, 3 octobre
            // 2026) : depuis que les fonctions d'un `mod tests` sont des
            // scopes, un test court qui nomme `f` passait devant la
            // définition de `f` (e2e_code, « la correspondance exacte en
            // tête »). Le poids rend au banc ce que ~2 500 scopes de test lui
            // coûtaient (0,361 → 0,405, R@1 11 → 13). De 0,4 à 0,7 le banc
            // fait un plateau ; 0,5 laisse 19 % de marge sous le plafond où
            // e2e_code rougit (0,597). **Ce que le banc ne voit pas** : aucune
            // de ses questions n'a un test pour bonne réponse — d'où une
            // valeur douce, et 1,0 pour tout ce qui n'est pas un test. Le
            // champ doit être dans `return_fields`, sans quoi le nœud de
            // pondération ne le voit pas et reste neutre.
            crate::search::FieldWeight {
                field: "test_role".into(),
                weights: [
                    ("case".to_string(), 0.5),
                    ("suite".to_string(), 0.5),
                    ("support".to_string(), 0.5),
                ]
                .into_iter()
                .collect(),
                default: 1.0,
            },
        ],
        // La vue par parent : les méthodes d'un même impl rendues ensemble,
        // sous sa signature, que l'impl soit ou non un résultat.
        group_by: Some(crate::config::GroupBy { relation: "HAS_PARENT".into(), frame_field: "signature".into() }),
        // **La synchronisation déclarée** : la source entière est le grain
        // large, le fichier le grain fin. Une édition finit son fichier
        // (`code_sync::reingest_file`) ; une synchronisation de la source
        // retire ce qui a disparu, fichiers supprimés compris.
        snapshot: Some(crate::config::SnapshotConfig {
            // Les scopes d'un fichier, depuis la clé du fichier, par
            // l'arête qui les y range : pas un balayage de Scope.
            fine_scope_via: Some(crate::config::SnapshotVia {
                entity: FILE.into(),
                relation: "DEFINED_IN".into(),
                fields: [("source", "source"), ("file_path", "path")]
                    .into_iter()
                    .map(|(a, b)| (a.to_string(), b.to_string()))
                    .collect(),
            }),
            scope: vec!["source".into()],
            fine_scope: vec!["file_path".into()],
            max_missing_ratio: 0.5,
            on_missing: crate::config::OnMissing::Delete,
            keep_for: None,
        }),
        ..Default::default()
    }
}

pub fn library_config() -> EntityConfig {
    let mut fields = HashMap::new();
    fields.insert("name".into(), title_and_content(FieldType::String));
    fields.insert("import_path".into(), field(FieldType::String));
    // **D'où vient la bibliothèque** (14 novembre 2026, décision de Lucie) : `builtin` (la bibliothèque
    // standard du langage), `dependency` (un gestionnaire de paquets), `inconnue` (codeparsers
    // `import_resolution::provenance`). Une base d'avant reçoit la colonne à l'enregistrement.
    fields.insert("provenance".into(), field(FieldType::String));
    EntityConfig { fields, hashsafe: Some(vec!["name".into()]), ..Default::default() }
}
/// Un nom, et rien d'autre. `hashsafe` sur le nom : l'uuid se calcule sans
/// requête, ce qui rend le rendez-vous gratuit.
pub fn symbol_config() -> EntityConfig {
    let mut fields = HashMap::new();
    // `title_and_content` et pas `title` seul : le catalogue refuse une entité
    // sans champ de contenu (« toute entité est cherchable »). Un `Symbol`
    // paie donc le pipeline complet — découpage, index plein texte — pour un
    // nom de vingt caractères. C'est 12,5 s sur 3 275 symboles, et c'est le
    // premier levier si l'ingestion devient gênante.
    fields.insert("name".into(), title_and_content(FieldType::String));
    EntityConfig {
        fields,
        hashsafe: Some(vec!["name".into()]),
        // BM25 seul, et sans chunks. Un nom de symbole n'a rien à gagner
        // d'un vecteur — et le défaut `HYBRID` faisait calculer et stocker
        // un embedding pour chacun des 3 275 symboles de `src/dataflow`,
        // ce que personne n'avait voulu. Le plein texte, lui, reste entier :
        // son index vit sur la table parente, et le mode BM25 `Symbol` est
        // fait pour les identifiants.
        signals: crate::search::SearchSignals::BM25,
        chunked: Some(false),
        ..Default::default()
    }
}


/// Les relations qui sont des usages : elles portent, sur l'arête, comment la
/// source se sert de la cible (`usage`, `usages`) et à quelle ligne (`line`).
/// Les relations de structure (`DEFINED_IN`, `PARENT_OF`, `HAS_PARENT`) et
/// le rendez-vous `DEFINES` n'en portent pas.
const USAGE_RELATIONS: [&str; 6] = ["CONSUMES", "CONSUMED_BY", "INHERITS_FROM", "IMPLEMENTS", "DECORATES", "USES_LIBRARY"];

fn field_def(field_type: FieldType) -> crate::config::FieldDef {
    crate::config::FieldDef { currency: None, scale: None, field_type, title_for: None, content_for: None, boost: None, default_value: None }
}

fn usage_property_defs() -> HashMap<String, crate::config::FieldDef> {
    HashMap::from([
        ("usage".to_string(), field_def(FieldType::String)),
        ("usages".to_string(), field_def(FieldType::String)),
        ("line".to_string(), field_def(FieldType::Int64)),
    ])
}

fn usage_name(u: &UsageKind) -> &'static str {
    match u {
        UsageKind::Call => "call",
        UsageKind::Type => "type",
        UsageKind::Import => "import",
        UsageKind::Inheritance => "inheritance",
        UsageKind::Other => "other",
        UsageKind::Lock => "lock",
        UsageKind::SharedLock => "shared_lock",
    }
}

/// Les propriétés d'une arête d'usage, tirées de ses sites :
/// - `usage`, le genre le plus fort présent (héritage, puis appel, type,
///   import, autre) : « tous les appels de X » ne doit pas manquer un appel
///   parce que X sert aussi de type au même endroit ;
/// - `usages`, tous les genres présents, triés, séparés par des virgules
///   (`call,type`) ;
/// - `line`, la première ligne d'un site.
///
/// Les trois clés sont toujours là (`line` peut être nulle) : le chemin COPY
/// écrit une colonne par propriété déclarée, un groupe à qui il en manque
/// une n'y entrerait pas.
fn usage_properties(sites: &[UsageSite]) -> BTreeMap<String, CypherValue> {
    const ORDRE: [UsageKind; 7] =
        [UsageKind::Inheritance, UsageKind::Call, UsageKind::Type, UsageKind::Import, UsageKind::Other, UsageKind::Lock, UsageKind::SharedLock];
    let Some(retenu) = ORDRE.iter().find(|k| sites.iter().any(|s| &s.usage == *k)) else {
        return BTreeMap::new();
    };
    let mut tous: Vec<&str> = sites.iter().map(|s| usage_name(&s.usage)).collect();
    tous.sort_unstable();
    tous.dedup();
    let line = sites.iter().filter_map(|s| s.line).min().map_or(CypherValue::Null, |l| CypherValue::Int(l as i64));
    BTreeMap::from([
        ("usage".to_string(), s(usage_name(retenu))),
        ("usages".to_string(), s(&tous.join(","))),
        ("line".to_string(), line),
    ])
}

/// Les configurations réelles du schéma nommé `code`, sans accès au catalogue.
/// Le planificateur, l'ouverture du backend et l'enregistrement partagent ainsi
/// les mêmes entités, extrémités et propriétés de relations.
/// **Les règles de rag3weaver qui font une ligne à partir de l'analyse** (clés, imports, appartenance,
/// provenance des manifestes) : à monter par tout lot qui les change. Une montée fait repasser toutes
/// les bases à leur prochaine synchronisation, et les nouveautés du lot le disent (page 06, § 13).
// 2 (16 novembre 2026, la pile de la résolution d'arêtes de codeparsers) : une variante d'enum lit son
// type, une méthode std sur une locale sans type lu ne se relie pas par le nom entre fichiers, une
// chaîne de méthodes du projet se type au rendez-vous (`DeferredType::OfType`).
// 3 (16 novembre 2026) : une méthode héritée se trouve par le type dérivé (les bases d'une classe,
// `base_types`).
// 4 (16 novembre 2026) : le membre d'une bibliothèque de provenance sûre ne prend pas de rendez-vous ;
// un membre lu au niveau du fichier garde son propriétaire (codeparsers).
// 5 (16 novembre 2026) : une locale d'un motif de tuple et une locale redéclarée lisent leur type
// (codeparsers, les liaisons différées situées).
// 6 (16 novembre 2026) : deux homonymes d'une même ligne gardent deux uuid et deux clés (les octets du
// nœud, codeparsers).
// 7 (16 novembre 2026) : le retour d'une fonction définie plusieurs fois se lit par celle que le fichier
// importe (`ReturnOf` porte son module, codeparsers).
// 8 (18 novembre 2026) : les mots vides de Rust sont ceux de Rust (la doc de std, en données) et un chemin
// d'une bibliothèque de provenance sûre (`std::fs::remove_file`) ne se relie pas à un homonyme du projet
// (la racine du chemin lue à la position de la mention).
// 9 (20 novembre 2026) : le type d'un appel `Type::f()` / `Type.f()` est un usage du type (`tetes_de_type`) — les
// sites qualifiés rejoignent leur type, en Rust, C++, Python, TypeScript et C# (`usages Catalog` perdait 41 sites).
// 10 (20 novembre 2026) : un conteneur replié n'est pas candidat à la recherche — ce qu'il porte à lui, hors lignes
// de structure (ouvertures, plis, déclarations avancées, fermetures et leurs commentaires), sous le seuil du
// manifeste (`container_min_chars`, 80 par défaut), le tient hors du plein texte et des morceaux (2.12).
// 11 (20 novembre 2026) : un paquet du dépôt importé par son nom (`use monlib::X` dans les tests d'un crate,
// `import … from "monpaquet"`) désigne ses fichiers, lus dans les manifestes ; les réexportations de Python
// (`__init__.py`) et de TypeScript (`export { X } from`) se suivent comme celles de Rust.
// 12 (20 novembre 2026) : le code de premier niveau Python a ses scopes de fichier (codeparsers), et
// `export * from './x'` se suit sans deviner, par les définitions de premier niveau de `./x`.
// 13 (20 novembre 2026) : une déclaration de valeur courte (variable, constante, alias de type ; contenu et docstring
// sous `workspace.variable_min_chars`, 80) n'a pas de morceau, donc pas de vecteur, quel que soit son type parmi
// elles ; elle garde son document de plein texte (le 88 % de luciepc : `s=index.read_text()`, 18 caractères,
// gagnait au vecteur). Une fonction courte garde son vecteur.
// 14 (20 novembre 2026) : un morceau de code tient dans la fenêtre du plus petit embarqueur de la base — borné en
// entier (cœur et contexte), en octets puis en jetons comptés par son tokenizer (granite : 512 ; ticket
// d'embarquement, 72,5 % des morceaux la dépassaient).
// 15 (20 novembre 2026) : un nom intégré du langage (`print`, `len`, `console`, `JSON`) n'est pas une référence du
// code de premier niveau relevé par le texte, et le suivi des imports ne le remet pas (codeparsers).
// 16 (21 novembre 2026) : une fermeture ou une compréhension repliée dans sa fonction (`fold_lambdas`) ne garde aucun
// rendez-vous : ils partaient d'un scope jamais écrit et le drain les écartait sans un mot (26 544 liens sur une
// réécriture de 419 fichiers). Le graphe ne change pas ; l'analyse, si.
// 17 (22 novembre 2026) : une référence appartient au scope qui la contient — une classe, une interface ou un bloc
// `impl` ne garde plus les références du corps de ses méthodes, et rien n'est recopié des méthodes vers une classe de
// même nom (codeparsers, ticket de recherche `2026-11-21-usages-rend-une-classe-comme-usage-de-type-d-une-fonction`).
// 18 (22 novembre 2026) : chaque référence dit sa plage d'octets, lue sur son nœud (codeparsers), et chaque site
// d'usage sa colonne et sa plage ; le graphe porte une arête `OCCURS` par site (Scope → Symbol, clée par la plage), et
// `usages` rend chaque site, `fichier:ligne:colonne`. Un appel Python ne fait plus deux références au même octet.
// 19 (22 novembre 2026) : un nom de type est une référence avec sa place — en TypeScript, JavaScript, C, C++ et Go, le
// type d'un paramètre, d'un retour, d'une locale ou d'un cast est relevé sur son nœud ; en C#, une déclaration ne fait
// plus de son type une locale, et un paramètre se lit par ses champs ; le trait d'un en-tête `impl` est placé sur son
// nœud (codeparsers).
// 20 (23 novembre 2026) : le graphe ne dépend plus de la taille des paquets de fichiers — une bibliothèque dont la
// provenance est sûre se décide par le fichier seul (la bibliothèque standard de sa langue, l'espace de noms `std` de
// C++ dit par codeparsers, une dépendance que son dépôt déclare), jamais par les bibliothèques des autres fichiers du
// paquet ; un fichier édité seul ne s'invente plus de rendez-vous vers des noms externes.
pub const REGLES_DE_L_ANALYSE: u32 = 20;

/// **La version de l'analyse** (page 06, § 13) : le commit du parseur lié, [`REGLES_DE_L_ANALYSE`] et le
/// gabarit du code (le découpage et les champs déclarés de `File` et de `Scope`), hachés.
pub fn version_de_l_analyse(chunking: &ChunkingConfig) -> String {
    let champs = |c: EntityConfig| {
        let mut v: Vec<String> = c.fields.iter().map(|(k, f)| format!("{k}:{:?}", f.field_type)).collect();
        v.sort();
        v.join(",")
    };
    let texte = format!(
        "parseur={}|regles={REGLES_DE_L_ANALYSE}|decoupage={chunking:?}|file={}|scope={}",
        option_env!("RAG3WEAVER_CODEPARSERS_COMMIT").unwrap_or("?"),
        champs(file_config()),
        champs(scope_config(chunking.clone())),
    );
    crate::hash::content_hash(&texte)
}

pub fn schema_configs(scope_chunking: ChunkingConfig) -> (BTreeMap<String, EntityConfig>, BTreeMap<String, RelationDef>) {
    let entities = [(FILE, file_config()), (SCOPE, scope_config(scope_chunking)), (LIBRARY, library_config()), (SYMBOL, symbol_config())]
        .into_iter()
        .map(|(name, config)| (name.to_string(), config))
        .collect();
    let relations = RELATIONS.into_iter().map(|(name, from, to)| {
        (name.to_string(), RelationDef {
            from: from.to_string(),
            to: to.to_string(),
            properties: Some(code_relation_properties(name)),
            key: if name == "OCCURS" { OCCURS_KEY.iter().map(|k| k.to_string()).collect() } else { Vec::new() },
        })
    }).collect();
    (entities, relations)
}

fn code_relation_properties(rel: &str) -> HashMap<String, crate::config::FieldDef> {
    if rel == "OCCURS" {
        return HashMap::from([
            ("line".to_string(), field_def(FieldType::Int64)),
            ("column".to_string(), field_def(FieldType::Int64)),
            ("byte_start".to_string(), field_def(FieldType::Int64)),
            ("byte_end".to_string(), field_def(FieldType::Int64)),
            ("role".to_string(), field_def(FieldType::String)),
        ]);
    }
    if rel == "MENTIONS" {
        // Le rendez-vous porte le **genre** de l'arête à poser quand la
        // cible arrivera : sans lui, un `IMPLEMENTS` dont l'interface est
        // ingérée au lot suivant se matérialiserait en `CONSUMES`, et
        // l'ordre d'ingestion changerait le graphe (doc 17 §10). Il porte
        // aussi l'usage, que l'arête matérialisée recopiera.
        let mut props = usage_property_defs();
        props.insert("kind".to_string(), field_def(FieldType::String));
        props.insert("qualifier_types".to_string(), field_def(FieldType::String));
        props.insert("import_modules".to_string(), field_def(FieldType::String));
        props.insert("self_types".to_string(), field_def(FieldType::String));
        // Le type à lire ailleurs (codeparsers `DeferredType`, en JSON) :
        // le champ d'une classe, le retour d'une fonction, et la chaîne
        // à peler — résolu à la matérialisation, quand les classes sont
        // en base.
        props.insert("deferred".to_string(), field_def(FieldType::String));
        // « oui » : toutes les références du mentionneur sont des appels
        // sur un receveur local non typé — jamais relié par le seul nom.
        props.insert("untyped_receiver".to_string(), field_def(FieldType::String));
        // Le module source d'une réexportation (`runtime` pour `pub use
        // runtime::X`) ; vide pour une mention ordinaire.
        props.insert("reexport_from".to_string(), field_def(FieldType::String));
        return props;
    }
    if rel == "QUERIES" {
        // `via` : « nom » (un appel de la requête, rapproché sans casse
        // d'un nom enregistré) ou « mot:COPY » (la table des mots-clés).
        let mut props = std::collections::HashMap::new();
        props.insert("via".to_string(), field_def(FieldType::String));
        return props;
    }
    if rel == "LOCKS" {
        // Le genre (`lock`, `shared_lock`) et la ligne du verrou ; `via` :
        // d'où il vient — « champ » (une garde sur un champ mutex, que
        // l'analyse relève) ou « appel » (l'appel d'une fonction de
        // verrou déclarée, `workspace.locks_via`). Une base d'avant reçoit
        // la colonne à l'enregistrement ; ses arêtes la lisent nulle.
        let mut props = usage_property_defs();
        props.insert("via".to_string(), field_def(FieldType::String));
        return props;
    }
    if USAGE_RELATIONS.contains(&rel) {
        // **Comment l'arête a été résolue** (`resolution`) : « fichier »
        // (l'analyseur, dans le fichier), « import », « type » ou « nom »
        // (le rendez-vous, voir `choose_target`). Une base d'avant reçoit
        // la colonne à l'enregistrement ; ses arêtes la lisent nulle.
        let mut props = usage_property_defs();
        props.insert("resolution".to_string(), field_def(FieldType::String));
        // C/C++ : par où le définisseur est visible du mentionneur — « inclusion » (son fichier
        // est dans la fermeture des #include), « entete » (un en-tête de même nom de base l'est :
        // la définition d'un .cpp que son .h déclare). Vide hors C/C++ et sur une base d'avant.
        props.insert("visibility".to_string(), field_def(FieldType::String));
        // Une liaison (marque « liaison ») : les provenances des noms importés qu'elle réunit
        // (`builtin`, `project`, `dependency`, `inconnue`, séparées par des virgules). Vide ailleurs.
        props.insert("provenances".to_string(), field_def(FieldType::String));
        return props;
    }
    HashMap::new()
}

/// Le schéma du code tel qu'un Plan déclaré le lit : les champs de chaque
/// entité (`_uuid` compris) et les extrémités de chaque relation.
pub fn plan_schema() -> (BTreeMap<String, std::collections::BTreeSet<String>>, BTreeMap<String, (String, String)>) {
    let (entities, relations) = schema_configs(ChunkingConfig::default());
    let tables = entities.into_iter()
        .map(|(name, config)| (name, config.fields.into_keys().chain(["_uuid".to_string()]).collect()))
        .collect();
    let relations = relations.into_iter().map(|(name, relation)| (name, (relation.from, relation.to))).collect();
    (tables, relations)
}

// ─── La version de scope (lot 1a des vues, 13 novembre 2026) ─────────────────
//
// Contrat : docs/arbre-principal/13-11-2026/29-contrat-de-la-version-de-scope.md.

/// L'entité dérivée qui porte le contenu partagé d'un scope : ses morceaux et
/// ses vecteurs, une fois par contenu, quelles que soient ses occurrences.
pub const SCOPE_CONTENT: &str = "ScopeContent";
/// Le format de l'identité par contenu de [`SCOPE_CONTENT`].
pub const SCOPE_CONTENT_FORMAT: &str = "code-scope-v1";
/// La clé de `_catalog_meta` qui dit la forme du schéma de code d'une base.
pub const SCOPE_FORM_KEY: &str = "code_scope_form";
/// L'estampille d'une base à versions de scope.
pub const SCOPE_FORM_VERSIONS: &str = "code-scope-v1/content";
/// **L'estampille d'une base à versions et à générations** (2a′) : `Scope` et `File` portent
/// `_couche`, `_depuis` et `_jusqu_a`, et une ligne n'est visible que dans sa couche, à un rang où
/// elle est vivante.
pub const SCOPE_FORM_GENERATIONS: &str = "code-scope-v1/content/generations";
/// **La couche des lignes d'aujourd'hui** : la suivie (`tracked`) qui couvre l'arbre que le backend
/// indexe, sa couche de travail comprise.
pub use crate::generations::COUCHE_DU_BACKEND;
/// Ce que dit une base de code d'avant les versions de scope.
pub const SANS_VERSIONS: &str = "base de code sans versions de scope (forme d'avant le 13 novembre 2026) : \
    chaque occurrence garde ses morceaux et ses vecteurs, et un contenu identique dans deux fichiers \
    s'embarque deux fois — à migrer (1b, une migration à part, sur une copie d'abord)";

/// **Ce que dit une base à versions sans générations** (2a′) : elle se lit comme avant, sans
/// couches ; ses générations viendront par la migration (1b).
pub const SANS_COUCHES: &str = "base de code sans couches (forme d'avant les générations du 14 novembre 2026) : \
    elle se lit comme avant, une seule couche et aucune vue ; ses générations viendront par la migration (1b)";

/// La forme du schéma de code d'une base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeForm {
    /// Estampillée [`SCOPE_FORM_VERSIONS`] : les scopes sont des occurrences
    /// d'un [`SCOPE_CONTENT`] partagé.
    Versions,
    /// Une table `Scope` sans estampille, vide ou peuplée : la forme d'avant,
    /// qui ouvre comme avant et se dit [`SANS_VERSIONS`].
    SansVersions,
    /// Aucune table `Scope` : une base neuve, qui recevra l'estampille.
    Neuve,
    /// Estampillée [`SCOPE_FORM_GENERATIONS`] : des versions, et des générations par couche.
    Generations,
}

/// **La forme se lit sur l'estampille, jamais sur le contenu de la base** (ED,
/// relecture du 13 novembre) : une base vidée ne bascule pas en silence.
pub fn scope_form(catalog: &Catalog) -> Result<ScopeForm, CatalogError> {
    match catalog.read_meta_key(SCOPE_FORM_KEY)?.as_deref() {
        Some(SCOPE_FORM_GENERATIONS) => return Ok(ScopeForm::Generations),
        Some(SCOPE_FORM_VERSIONS) => return Ok(ScopeForm::Versions),
        _ => {}
    }
    let mut select = rag3weaver_ir::Select::all(SCOPE, vec![rag3weaver_ir::Column::Node("_uuid".into())]);
    select.limit = Some(rag3weaver_ir::Limit::Literal(1));
    let q = catalog.dialect_arc().select(&select).map_err(|e| CatalogError::DbError(e.to_string()))?;
    Ok(match catalog.execute_raw_with_params(&q, &[]) {
        Ok(_) => ScopeForm::SansVersions,
        Err(_) => ScopeForm::Neuve,
    })
}

/// **La forme d'avant les versions de scope, telle quelle** : `Scope` porte ses
/// morceaux et ses vecteurs, sans estampille. Pour les témoins d'une base de
/// cette forme (et pour la migration 1b, qui la lira) ; le chemin ordinaire
/// est [`register_code_schema`], qui suit la base.
pub fn register_code_schema_sans_versions(catalog: &mut Catalog, scope_chunking: ChunkingConfig) -> Result<(), CatalogError> {
    let (mut entities, mut relations) = schema_configs(scope_chunking);
    for name in [FILE, SCOPE, LIBRARY, SYMBOL] {
        catalog.register_entity(name, entities.remove(name).expect("entité du schéma code"))?;
    }
    for (name, _, _) in RELATIONS {
        let relation = relations.remove(name).expect("relation du schéma code");
        catalog.register_keyed_relation(name, &relation.from, &relation.to, relation.properties.unwrap_or_default(), relation.key)?;
    }
    Ok(())
}

/// Les champs du scope qui font sa version : ce qui s'embarque (le titre `name`,
/// `content`, `docstring`) et, par choix strict pour 1a, `signature`,
/// `scope_type` et `language` — jamais un partage faux, au pire une version de
/// trop. Ni la position, ni le chemin, ni le parent : ils restent à l'occurrence.
pub const SCOPE_VERSION_FIELDS: [&str; 6] = ["name", "signature", "content", "docstring", "scope_type", "language"];

/// **L'occurrence et son contenu** : `Scope` garde ses champs, sa clé et ses
/// relations, sans morceaux ni signaux, et route ses recherches publiques par
/// [`SCOPE_CONTENT`], qui porte les morceaux, les vecteurs et les signaux.
pub fn scope_version_configs(scope: EntityConfig, chunking: ChunkingConfig) -> (EntityConfig, EntityConfig) {
    let mut occurrence = scope.clone();
    occurrence.search_index = Some(SCOPE_CONTENT.into());
    occurrence.chunked = Some(false);
    occurrence.signals = crate::search::SearchSignals::NONE;
    let fields = SCOPE_VERSION_FIELDS.iter().map(|f| (f.to_string(), scope.fields[*f].clone())).collect();
    let render = SCOPE_VERSION_FIELDS.iter().map(|f| (f.to_string(), format!("{{{{ root.{f} }}}}"))).collect();
    let contenu = EntityConfig {
        fields,
        chunking,
        signals: scope.signals,
        derived: Some(crate::config::DerivedConfig {
            from: SCOPE.into(),
            identity: crate::config::DerivedIdentity::Content { format: SCOPE_CONTENT_FORMAT.into() },
            gather: vec![],
            render,
        }),
        ..Default::default()
    };
    (occurrence, contenu)
}

/// **Où sont les morceaux du code d'une base**, selon sa forme : la table, et
/// le motif Cypher qui mène d'un morceau `c` à son occurrence `s:Scope`. Sur
/// une base à versions, un morceau rejoint ses occurrences par sa version
/// (`ScopeContent_DERIVED_FROM`) : un morceau partagé en a plusieurs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeChunks {
    /// La table des morceaux (`Scope_Chunk` ou `ScopeContent_Chunk`).
    pub table: String,
    /// Le parent direct d'un morceau (`Scope` ou `ScopeContent`).
    pub parent: String,
    /// La relation d'un morceau à son parent direct.
    pub chunked_from: String,
    /// Le motif d'un morceau `c` à son occurrence `s:Scope`.
    pub to_scope: String,
}

pub fn scope_chunks(catalog: &Catalog) -> Result<ScopeChunks, CatalogError> {
    Ok(match scope_form(catalog)? {
        ScopeForm::SansVersions => ScopeChunks {
            table: format!("{SCOPE}_Chunk"),
            parent: SCOPE.to_string(),
            chunked_from: format!("{SCOPE}_CHUNKED_FROM"),
            to_scope: format!("(c:{SCOPE}_Chunk)-[:{SCOPE}_CHUNKED_FROM]->(s:{SCOPE})"),
        },
        ScopeForm::Versions | ScopeForm::Neuve | ScopeForm::Generations => ScopeChunks {
            table: format!("{SCOPE_CONTENT}_Chunk"),
            parent: SCOPE_CONTENT.to_string(),
            chunked_from: format!("{SCOPE_CONTENT}_CHUNKED_FROM"),
            to_scope: format!(
                "(c:{SCOPE_CONTENT}_Chunk)-[:{SCOPE_CONTENT}_CHUNKED_FROM]->(:{SCOPE_CONTENT})-[:{SCOPE_CONTENT}_DERIVED_FROM]->(s:{SCOPE})"
            ),
        },
    })
}

/// **Les entités du code dont le chemin de masse retire puis rebâtit l'index vectoriel** (le
/// premier index : charger sans tenir le HNSW ligne à ligne). Sur une base à versions de scope,
/// les vecteurs du code sont sur [`SCOPE_CONTENT`] ; une entité sans signal dense, ou absente du
/// schéma, est ignorée.
pub const ENTITES_EN_MASSE: [&str; 4] = [FILE, SCOPE, LIBRARY, SCOPE_CONTENT];

/// Déclare les quatre entités et les quatorze relations du schéma nommé `code`.
/// L'ordre d'enregistrement reste celui du schéma historique.
///
/// **La forme suit la base** (lot 1a, décision de c7 du 13 novembre 2026) : une
/// base neuve reçoit l'estampille [`SCOPE_FORM_VERSIONS`], **avant** ses tables,
/// puis le schéma à versions ; une base de la forme d'avant garde son schéma et
/// se dit [`SANS_VERSIONS`] (`index_state`). Aucune base ne change de forme ici.
pub fn register_code_schema(catalog: &mut Catalog, scope_chunking: ChunkingConfig) -> Result<(), CatalogError> {
    catalog.version_de_l_analyse = version_de_l_analyse(&scope_chunking);
    let form = scope_form(catalog)?;
    // **Une base neuve reçoit les générations** (2a′) si son dialecte les sait ; une base de la
    // forme d'avant garde la sienne, et se lit comme avant (« forme sans couches »).
    let generations = match form {
        ScopeForm::Neuve => catalog.dialect_arc().sait_les_generations(),
        ScopeForm::Generations => true,
        ScopeForm::Versions | ScopeForm::SansVersions => false,
    };
    if form == ScopeForm::Neuve {
        catalog.persist_meta_key(SCOPE_FORM_KEY, if generations { SCOPE_FORM_GENERATIONS } else { SCOPE_FORM_VERSIONS })?;
    }
    let versions = form != ScopeForm::SansVersions;
    let (mut entities, mut relations) = schema_configs(scope_chunking.clone());
    for name in [FILE, SCOPE, LIBRARY, SYMBOL] {
        let config = entities.remove(name).expect("entité du schéma code");
        if name == SCOPE && versions {
            let (occurrence, contenu) = scope_version_configs(config, scope_chunking.clone());
            catalog.register_entity(SCOPE, occurrence)?;
            catalog.register_entity(SCOPE_CONTENT, contenu)?;
        } else {
            catalog.register_entity(name, config)?;
        }
    }
    for (name, _, _) in RELATIONS {
        let relation = relations.remove(name).expect("relation du schéma code");
        catalog.register_keyed_relation(name, &relation.from, &relation.to, relation.properties.unwrap_or_default(), relation.key)?;
    }
    if generations {
        catalog.poser_les_generations(&[FILE, SCOPE], COUCHE_DU_BACKEND)?;
        catalog.set_file_columns(&[(FILE, "path"), (SCOPE, "file_path")]);
    }
    Ok(())
}

/// **Monter une base à versions aux générations** (2a′-2, la migration de la page 03, § 5).
///
/// Une base de la forme [`SCOPE_FORM_VERSIONS`], au schéma déjà enregistré, reçoit les trois colonnes
/// sur `Scope` et `File` (défauts : la couche du backend, rang 0, vivante) et la génération 0 de la
/// couche, puis l'estampille [`SCOPE_FORM_GENERATIONS`]. Toutes ses lignes deviennent la génération 0 :
/// aucun uuid ne change, aucune arête n'est réécrite. L'estampille vient en dernier : une migration
/// interrompue laisse une base à versions, qui se relit comme avant et se remigre.
///
/// Refusée sur toute autre forme, et sur un dialecte qui ne sait pas les générations.
pub fn migrer_vers_les_generations(catalog: &mut Catalog) -> Result<(), CatalogError> {
    let forme = scope_form(catalog)?;
    if forme != ScopeForm::Versions {
        return Err(CatalogError::DbError(format!("migration vers les générations : la base est de la forme {forme:?}, pas à versions")));
    }
    if !catalog.dialect_arc().sait_les_generations() {
        return Err(CatalogError::DbError("migration vers les générations : ce dialecte ne les sait pas".into()));
    }
    catalog.poser_les_generations(&[FILE, SCOPE], COUCHE_DU_BACKEND)?;
    catalog.set_file_columns(&[(FILE, "path"), (SCOPE, "file_path")]);
    catalog.persist_meta_key(SCOPE_FORM_KEY, SCOPE_FORM_GENERATIONS)
}

// ─── Analyse ─────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FileRecord {
    /// **Absolu dans sa source** — pas relatif à la racine d'analyse, qui
    /// n'est qu'un point de vue (doc 04).
    pub path: String,
    /// D'où viennent les octets : `file`, `snapshot:…`.
    #[serde(default)]
    pub source: String,
    /// Les autres façons de nommer ce fichier, par fournisseur souscrit :
    /// `repo`, `repo_path`, `revision`. Vide quand personne ne sait.
    #[serde(default)]
    pub coordinates: BTreeMap<String, String>,
    /// Vide pour une source virtuelle (instantané, dépôt distant).
    pub absolute_path: String,
    pub language: String,
    pub lines_of_code: usize,
    pub size_bytes: usize,
    pub content_hash: String,
    /// Identité de la source (`worktree:…`, `snapshot:…`) — voir
    /// [`crate::code_tools::FileSource::cursor`]. Vide par [`analyze`],
    /// rempli par [`analyze_source`].
    #[serde(default)]
    pub cursor: String,
    /// Les `#include` du fichier, tels qu'écrits, un par ligne (C et C++ ; vide sinon).
    #[serde(default)]
    pub includes: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ScopeRecord {
    pub key: String,
    /// La source du fichier qui le contient.
    #[serde(default)]
    pub source: String,
    /// La coordonnée portable du dépôt, dénormalisée depuis `File`.
    #[serde(default)]
    pub repo: String,
    /// Le chemin du fichier **dans ce dépôt** — ce que le rendu affiche.
    #[serde(default)]
    pub repo_path: String,
    pub name: String,
    pub scope_type: String,
    pub signature: String,
    pub content: String,
    /// Les lignes repliées de `content` (voir [`crate::config::SourceLines`]),
    /// ou `?` quand ses lignes ne sont pas celles du fichier.
    #[serde(default)]
    pub folds: String,
    pub docstring: String,
    pub file_path: String,
    pub parent_name: String,
    pub language: String,
    /// La marque de test (vide si le scope n'en est pas un) : voir
    /// [`scope_config`].
    #[serde(default)]
    pub test_role: String,
    #[serde(default)]
    pub test_certainty: String,
    #[serde(default)]
    pub test_name: String,
    /// Les membres déclarés (méthodes, fonctions), en JSON ; vide sinon. Voir
    /// [`scope_config`].
    #[serde(default)]
    pub declarations: String,
    /// Les champs typés d'une classe, en JSON `[{name, type}]` ; vide sinon.
    #[serde(default)]
    pub field_types: String,
    /// Le type de retour écrit d'une fonction ; vide sinon.
    #[serde(default)]
    pub return_type: String,
    /// « oui » pour une méthode d'un `impl Trait for Type` ; vide sinon.
    #[serde(default)]
    pub trait_impl: String,
    /// Les paramètres d'une fonction gabarit, dans l'ordre, séparés par des
    /// virgules (`TO,FROM`) ; vide sinon. Le retour d'un appel à arguments
    /// explicites s'en lit (`ku_dynamic_cast<ProcessorTask*>(t)`).
    #[serde(default)]
    pub template_params: String,
    /// The bases of a class, as written in its heritage clauses, comma-separated (`CatalogEntry`) ; empty
    /// otherwise. A typed call whose method is defined in a base reaches it through them.
    #[serde(default)]
    pub base_types: String,
    /// Le chemin écrit du propriétaire (`kz::Foo`, `crate::a::Foo`) ; vide sinon. Voir [`scope_config`].
    pub parent_path: String,
    /// **Un bloc qui prolonge un type défini ailleurs** (un `impl` Rust,
    /// modificateur `impl` de codeparsers) : il porte le nom du type sans le
    /// définir — pas de DEFINES vers ce nom, sinon `Marteau` aurait deux
    /// définitions partout où un `impl` existe. Pas une colonne.
    #[serde(default)]
    pub extends_type: bool,
    pub start_line: usize,
    pub end_line: usize,
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LibraryRecord {
    pub name: String,
    pub import_path: String,
    pub symbols: Vec<String>,
    /// `builtin`, `dependency` ou `inconnue` (codeparsers) ; vide sur une analyse d'avant.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<String>,
}

/// Une arête, par entité et clé d'identité (pas par uuid : l'uuid est
/// l'affaire du catalogue, `hashsafe` le dérive de la clé).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeRelation {
    pub rel: String,
    pub from_entity: String,
    pub from_key: String,
    pub to_entity: String,
    pub to_key: String,
    /// Les usages qui font cette arête (genre, ligne) ; vide pour une
    /// relation de structure.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sites: Vec<UsageSite>,
    /// **Posée par le nom seul** (codeparsers `by_name`) : un appel sur un
    /// receveur non typé relié à un scope du fichier de ce nom. Marquée
    /// « nom », pas « fichier » : la marque dit comment le lien a été
    /// établi, pas où (décision du 11 octobre 2026).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub by_name: bool,
    /// **Liaison de module externe** (codeparsers `external_binding`, 8 novembre 2026) : un import
    /// JS/TS qui ne se résout pas (module hors de l'arbre, fichier absent) ; la mention va à la zone
    /// de sa ligne d'import. Marquée « liaison » : la cible est sûre, mais ce n'est pas la définition.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub external_binding: bool,
    /// **Les provenances des noms importés** d'une liaison (codeparsers `provenances`) : `builtin`,
    /// `project`, `dependency`, `inconnue`, distinctes et triées ; vide hors liaison.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provenances: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodeAnalysis {
    pub root: String,
    pub files: Vec<FileRecord>,
    pub scopes: Vec<ScopeRecord>,
    pub libraries: Vec<LibraryRecord>,
    pub relations: Vec<CodeRelation>,
    /// Fichiers écartés ou en échec : `(chemin, raison)`.
    pub skipped: Vec<(String, String)>,
    /// Relations dont une extrémité n'a pas été retrouvée.
    pub relations_dropped: usize,
    /// Toute référence externe d'un scope, par nom : `(clé du scope, nom
    /// cherché, **genre** de la relation à faire)`. Ce ne sont pas des
    /// échecs, ce sont des **rendez-vous** — le symbole sera peut-être défini
    /// par une ingestion ultérieure, et celui qui est déjà défini peut être
    /// détruit puis recréé
    /// ([doc 17](../../docs/25-aout-2026-18h58/17-relations-a-travers-les-lots.md)).
    ///
    /// Le genre est porté ici parce qu'il ne dépend **que de la source et du
    /// nom** : sans lui, un `IMPLEMENTS` dont l'interface arrive au lot
    /// suivant se matérialiserait en `CONSUMES`, et l'ordre d'ingestion
    /// changerait le graphe.
    pub pending: Vec<(String, String, String)>,
    /// Default exports offer an additional, file-qualified rendezvous symbol.
    /// The target remains an existing scope; no import-binding scope is created.
    #[serde(default)]
    pub default_exports: Vec<(String, String)>,
    /// (mentioning scope, local name, file-qualified default-export symbol).
    #[serde(default)]
    pub pending_defaults: Vec<(String, String, String)>,
    /// Les usages derrière chaque rendez-vous (clé du scope, nom) : toutes
    /// les références du scope à ce nom, pas seulement la première.
    #[serde(default)]
    pub pending_sites: Vec<(String, String, Vec<UsageSite>)>,
    /// Le type des variables par lesquelles le scope atteint le nom
    /// (`n.run()` avec `n: Node` donne `Node`), quand **toutes** ses
    /// références à ce nom en ont un ; absent sinon. Il départage les
    /// définisseurs homonymes à la matérialisation.
    #[serde(default)]
    pub pending_qualifier_types: Vec<(String, String, Vec<String>)>,
    /// Les modules d'où le scope importe le nom (`crate::estimate` pour
    /// `use crate::estimate::Rate`), quand **toutes** ses références à ce nom
    /// en portent un. Ils départagent les définisseurs homonymes à la
    /// matérialisation, comme le type lu.
    #[serde(default)]
    pub pending_import_modules: Vec<(String, String, Vec<String>)>,
    /// Le type englobant du scope, quand **toutes** ses références à ce nom
    /// passent par `self`, `Self` ou `this` (`self.f()` dans `impl Catalog`
    /// donne `Catalog`). Il préfère le définisseur de ce type, sans exclure
    /// les autres : une méthode héritée (défaut d'un trait, classe de base)
    /// n'en est pas un.
    #[serde(default)]
    pub pending_self_types: Vec<(String, String, Vec<String>)>,
    /// Les types à lire ailleurs (`DeferredType` en JSON), quand **toutes**
    /// les références du scope à ce nom sans type lu en portent un. Le
    /// rendez-vous les résout à la matérialisation, par les champs et les
    /// retours des scopes en base : le graphe ne dépend pas de l'ordre des
    /// fichiers, et codeparsers reste en fichier seul.
    #[serde(default)]
    pub pending_deferred: Vec<(String, String, Vec<String>)>,
    /// Les noms dont toutes les références sont des appels sur un receveur
    /// local non typé (codeparsers `untyped_receiver`) : le rendez-vous ne
    /// les relie jamais par le seul nom — visibles, non attribués (décision
    /// de Lucie, 11 octobre 2026).
    #[serde(default)]
    pub pending_untyped: Vec<(String, String)>,
    /// **Les réexportations** : `(scope du fichier, nom, module source)`
    /// pour chaque `pub use` d'un fichier (`pub use runtime::DataflowEvent`
    /// dans dataflow/mod.rs → `runtime`). Le rendez-vous les suit quand un
    /// import désigne ce fichier et que le nom n'y est pas défini (ticket du
    /// 4 octobre, lot 2 bis de la stèle du produit).
    #[serde(default)]
    pub pending_reexport: Vec<(String, String, String)>,
    /// Les verrous pris : (scope, symbole `Classe::champ`, sites).
    #[serde(default)]
    pub pending_locks: Vec<(String, String, Vec<UsageSite>)>,
    pub parse_ms: u128,
    pub relation_ms: u128,
}

/// **Un seul vocabulaire dans `language`.**
///
/// Les fichiers de code y portent le nom du langage — `rust`, `cpp`,
/// `typescript` — parce que [`language_name`] le dérive de
/// `SupportedLanguage`. Un fichier texte qui y porterait `md` mettrait deux
/// vocabulaires dans la même colonne indexée : un agent qui a appris
/// `language = 'rust'` essaierait `language = 'markdown'` et n'aurait rien.
///
/// Un langage qu'on ne sait pas parser garde quand même son nom — un `.java`
/// est du Java, `scope_type = 'texte_brut'` dit qu'on n'a pas su le lire. Les
/// deux champs ensemble répondent à « quel langage servons-nous mal ? ».
fn texte_language_name(path: &str) -> String {
    let ext = Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "md" | "mdx" | "markdown" => "markdown".to_string(),
        "txt" | "text" => "texte".to_string(),
        "rst" => "restructuredtext".to_string(),
        "toml" => "toml".to_string(),
        "yml" | "yaml" => "yaml".to_string(),
        "json" | "jsonc" => "json".to_string(),
        "xml" => "xml".to_string(),
        "ini" | "cfg" | "conf" => "config".to_string(),
        "sh" | "bash" | "zsh" | "fish" => "shell".to_string(),
        "sql" => "sql".to_string(),
        "cypher" | "cyp" => "cypher".to_string(),
        "java" => "java".to_string(),
        "kt" | "kts" => "kotlin".to_string(),
        "rb" => "ruby".to_string(),
        "php" => "php".to_string(),
        "swift" => "swift".to_string(),
        "lua" => "lua".to_string(),
        "r" => "r".to_string(),
        "pl" | "pm" => "perl".to_string(),
        "scala" => "scala".to_string(),
        "hs" => "haskell".to_string(),
        "ex" | "exs" => "elixir".to_string(),
        "dart" => "dart".to_string(),
        "zig" => "zig".to_string(),
        "vue" => "vue".to_string(),
        "svelte" => "svelte".to_string(),
        "css" => "css".to_string(),
        "scss" | "sass" => "scss".to_string(),
        "html" | "htm" => "html".to_string(),
        "test" => "test".to_string(),
        // Une extension inconnue se rend telle quelle plutôt que « unknown » :
        // c'est la seule chose qu'on sait du fichier, l'effacer ne sert rien.
        // (Le cas vide n'arrive pas : `verdict` écarte les fichiers sans
        // extension avant d'en venir ici.)
        autre => autre.to_string(),
    }
}

/// **Le langage d'un chemin**, comme l'indexation l'écrit dans `language` :
/// celui de la grammaire pour un fichier de code, celui du texte sinon. Le
/// balayage d'avant le premier index s'en sert pour la portée.
pub fn language_of_path(path: &str) -> String {
    match language_name(path) {
        l if l == "unknown" => texte_language_name(path),
        l => l,
    }
}

fn language_name(path: &str) -> String {
    detect_language_from_path(path)
        .map(|l| format!("{l:?}").to_lowercase())
        .unwrap_or_else(|| "unknown".to_string())
}

/// Parse des sources (chemin **relatif** à `root`, contenu) et résout les
/// relations. Aucun accès disque : c'est l'appelant qui lit — un arbre de
/// travail, un commit git, ou une fixture.
pub fn analyze(root: &str, sources: Vec<(String, String)>) -> CodeAnalysis {
    analyze_with(root, sources, "")
}

/// La source des octets d'un poste : **la racine locale de la base**. Une base
/// n'a qu'une racine locale (décision du 11 octobre 2026, « une base par
/// arbre ») ; l'identité d'un fichier y est relative, en « / »
/// ([`crate::workspace_path`]) — deux copies du même dépôt ont donc les mêmes
/// identités. Une seconde racine dans la même base se déclare sous un nom de
/// source (`WorkingTree::named`, curseur `worktree@<nom>:<racine>`).
pub const LOCAL_SOURCE: &str = "file";

/// D'où viennent les octets, à partir du curseur d'une [`crate::code_tools::FileSource`].
///
/// Une racine déclarée sous un nom (`worktree@<nom>:<racine>`) a ce nom pour
/// source : c'est ainsi qu'une base porte une seconde racine locale, dont les
/// chemins relatifs se confondraient sinon avec ceux de la première.
pub fn source_id(cursor: &str) -> String {
    if let Some(nom) = crate::workspace_path::worktree_name(cursor) {
        return nom.to_string();
    }
    if cursor.is_empty() || cursor.starts_with("worktree:") {
        LOCAL_SOURCE.to_string()
    } else {
        cursor.to_string()
    }
}

/// [`analyze`], en disant d'où viennent les fichiers.
///
/// `cursor` sert à une seule chose, mais elle est décisive : une source sans
/// système de fichiers — un instantané, un dépôt distant — **est sa propre
/// origine**. Sans le curseur, on irait chercher une ancre sur un disque qui
/// ne contient pas ces fichiers.
pub fn analyze_with(root: &str, sources: Vec<(String, String)>, cursor: &str) -> CodeAnalysis {
    analyze_in_project(root, sources, cursor, None)
}

/// **L'analyse d'une partie d'un projet** : `project_files` porte les chemins
/// de **tout** le projet (relatifs à `root`), pour que l'analyseur sache qu'un
/// import vers un fichier d'un autre paquet n'est pas une bibliothèque.
///
/// L'analyseur ne résout que **dans le fichier** (`resolve_cross_file`, décision
/// du 4 octobre 2026, journal : « un seul résolveur entre fichiers ») : tout
/// lien entre fichiers passe par la voie des `Symbol`, qui s'abstient sur un
/// nom ambigu. Résolu par l'analyseur entre les fichiers d'un même paquet, le
/// graphe dépendait de la taille du paquet, et 35 de ces liens sur 50 étaient
/// faux.
pub fn analyze_in_project(
    root: &str,
    sources: Vec<(String, String)>,
    cursor: &str,
    project_files: Option<&[String]>,
) -> CodeAnalysis {
    analyze_in_project_avec(root, sources, cursor, project_files, None)
}

/// [`analyze_in_project`], avec **les manifestes du dépôt** (14 novembre 2026) : leurs dépendances et
/// leurs paquets vont à codeparsers, qui pose la provenance `dependency` ou `project` d'un nom importé au
/// lieu d'`inconnue`.
pub fn analyze_in_project_avec(
    root: &str,
    sources: Vec<(String, String)>,
    cursor: &str,
    project_files: Option<&[String]>,
    manifestes: Option<&crate::manifestes::Manifestes>,
) -> CodeAnalysis {
    let mut content_map = HashMap::new();
    let mut files = Vec::new();
    let mut skipped = Vec::new();
    let mut sizes: HashMap<String, usize> = HashMap::new();
    // L'identité de chaque fichier : `chemin d'analyse → (source, chemin
    // relatif à la racine en « / », coordonnées)`. Aucune découverte, aucune
    // heuristique — la source est **connue** à l'ingestion (doc 04 v3).
    // Relative depuis le 11 octobre 2026 (décision (a), `workspace_path`) :
    // deux copies d'un même dépôt ont les mêmes identités, et sous Windows ce
    // que la synchro range et ce que l'agent tape désignent la même ligne.
    let source = source_id(cursor);
    let virtual_source = source != LOCAL_SOURCE;
    // **Une racine relative d'une source locale se résout, et se dit**
    // (ticket du 4 octobre, P3 de la stèle du produit) : laissée relative,
    // elle donnait des chemins « absolus » relatifs et doublés
    // (`r/r/a.rs`) — une identité fausse, en silence. Résolue depuis le
    // répertoire courant, sans toucher au disque.
    let racine_resolue: Option<String> = (!virtual_source && Path::new(root).is_relative())
        .then(|| std::path::absolute(root).ok().map(|p| p.to_string_lossy().to_string()))
        .flatten();
    if let Some(r) = &racine_resolue {
        eprintln!("[rag3weaver] analyze : racine relative « {root} » résolue en « {r} »");
    }
    let root: &str = racine_resolue.as_deref().unwrap_or(root);
    let registry = crate::origin::CoordinateRegistry::default();
    let mut named: HashMap<String, (String, BTreeMap<String, String>)> = HashMap::new();
    // Les fichiers sans grammaire, gardés de côté : ils ne passent pas par
    // `parse_project` — il n'y a rien à résoudre — mais ils entrent dans
    // l'index. `(chemin relatif, chemin absolu, contenu)`.
    let mut textes: Vec<(String, String, String)> = Vec::new();
    for (rel, content) in sources {
        let rel = crate::workspace_path::slash(&rel);
        let genre = verdict(&rel, content.len());
        if let Verdict::Ecarte(raison) = genre {
            skipped.push((rel, raison.to_string()));
            continue;
        }
        let abs = Path::new(root).join(&rel).to_string_lossy().to_string();
        // Le nom dans la source *est* l'identité : relatif à la racine, en
        // « / ». Seule une source sur disque a des coordonnées (dépôt,
        // chemin dans le dépôt), tirées du chemin absolu.
        let coords = if virtual_source { BTreeMap::new() } else { registry.of(Path::new(&abs)) };
        named.insert(rel.clone(), (rel.clone(), coords));
        sizes.insert(abs.clone(), content.len());
        match genre {
            Verdict::Code => {
                content_map.insert(abs.clone(), content);
                files.push(abs);
            }
            Verdict::Texte => textes.push((rel, abs, content)),
            Verdict::Ecarte(_) => unreachable!("écarté plus haut"),
        }
    }
    let identity_of = |rel: &str| -> (String, BTreeMap<String, String>) {
        let rel = crate::workspace_path::slash(rel);
        named.get(&rel).cloned().unwrap_or_else(|| (rel, BTreeMap::new()))
    };

    // Le texte brut de chaque fichier, gardé pour le texte propre des scopes
    // (`own_texts`) : l'analyseur ne le rend pas.
    let raw: HashMap<String, String> = content_map.clone();
    let parser = ProjectParser::new(ProjectParserOptions { verbose: false });
    let t_parse = std::time::Instant::now();
    let result = parser.parse_project(ParseProjectOptions {
        root: root.to_string(),
        files,
        content_map: Some(content_map),
        resolve_relationships: Some(true),
        // Une référence n'est portée que par le scope le plus interne qui la
        // contient : ni les références de niveau fichier attribuées à chaque
        // scope, ni celles des méthodes remontées à la classe. Sans ça, sur
        // notre propre code, 47 relations par scope — `PortType` « consommé »
        // par 1 347 scopes (doc 04 du 25 août).
        resolver_options: Some(RelationshipResolverOptions {
            include_file_level_refs: Some(false),
            include_child_refs: Some(false),
            resolve_cross_file: Some(false),
            project_files: project_files.map(<[String]>::to_vec),
            // Par langue seulement (14 novembre 2026) : un import ne se compare qu'aux manifestes de sa
            // langue, et un chemin de module Go garde sa casse. Les tables de toutes les langues
            // (`declared_dependencies`) mettraient le Go en minuscules.
            declared_dependencies_by_language: manifestes.map(|m| m.dependances_par_langue.iter().map(|(l, n)| (l.clone(), n.iter().cloned().collect())).collect()),
            project_packages_by_language: manifestes.map(|m| m.paquets_par_langue.iter().map(|(l, n)| (l.clone(), n.iter().cloned().collect())).collect()),
            // Les alias du dépôt : lus des tsconfig, et déclarés sous `workspace.imports.<langue>.local_prefixes`.
            local_prefixes_by_language: manifestes.map(|m| {
                let mut p: HashMap<String, Vec<String>> = m.prefixes_locaux_par_langue.iter().map(|(l, s)| (l.clone(), s.iter().cloned().collect())).collect();
                for (l, r) in &m.renommages {
                    p.entry(l.clone()).or_default().extend(r.local_prefixes.iter().cloned());
                }
                p
            }),
            import_renames: manifestes.filter(|m| !m.renommages.is_empty()).map(|m| {
                m.renommages
                    .iter()
                    .map(|(l, r)| (l.clone(), codeparsers::relationship_resolution::types::ImportRenames { replace: r.replace, distributions: r.distributions.clone().into_iter().collect() }))
                    .collect()
            }),
            ..Default::default()
        }),
    });
    crate::ingest_profile::add("analyse · parse_project (codeparsers, par fichier en parallèle)", t_parse);
    for e in &result.errors {
        skipped.push((relative(root, &e.file), e.error.clone()));
    }

    let mut analysis = CodeAnalysis {
        root: root.to_string(),
        skipped,
        parse_ms: result.stats.parse_time_ms,
        relation_ms: result.stats.relationship_time_ms.unwrap_or(0),
        ..Default::default()
    };

    // **Les fichiers dans l'ordre de leur chemin** : `result.files` est un
    // `HashMap`, dont l'ordre change d'un processus à l'autre. Les scopes, les
    // relations et les rendez-vous en héritaient, et le repli des fermetures
    // (le scope le plus étroit, à égalité d'empan) choisissait selon la passe :
    // une arête clignotait d'une exécution à l'autre (4 octobre 2026).
    let mut fichiers_tries: Vec<_> = result.files.iter().collect();
    fichiers_tries.sort_by(|a, b| a.0.cmp(b.0));
    let known_project_files: std::collections::HashSet<String> = result.files.keys().map(|p| relative(root, p))
        .chain(project_files.into_iter().flatten().map(|p| relative(root, p))).collect();

    // Fichiers
    for (abs, fa) in fichiers_tries.iter().copied() {
        let (name, coordinates) = identity_of(&relative(root, abs));
        analysis.files.push(FileRecord {
            path: name,
            source: source.clone(),
            coordinates,
            absolute_path: abs.clone(),
            language: language_name(abs),
            lines_of_code: fa.total_lines,
            size_bytes: sizes.get(abs).copied().unwrap_or(0),
            content_hash: fa.content_hash.clone().unwrap_or_default(),
            cursor: String::new(),
            includes: if famille_de_langage(abs) == Some("c++") {
                fa.import_references
                    .iter()
                    .filter(|imp| imp.kind == codeparsers::scope_extraction::types::ImportReferenceKind::SideEffect)
                    .map(|imp| imp.source.clone())
                    .collect::<Vec<_>>()
                    .join("\n")
            } else {
                String::new()
            },
        });
    }
    // ── Les fichiers sans grammaire ─────────────────────────────────────
    //
    // Un `File`, **un** `Scope` `texte_brut` qui couvre tout, et l'arête qui
    // les relie. Rien d'autre : pas d'import à résoudre, pas de référence à
    // rapprocher, pas de symbole à définir. Ils ne passent donc pas par le
    // résolveur, et leur clé est forgée ici — au même format que
    // [`stable_scope_keys`] pour un scope sans parent et sans homonyme.
    for (rel, abs, content) in &textes {
        let fa = codeparsers::parallel::parser_worker::analyser_texte_brut(rel, content);
        let (name, coordinates) = identity_of(rel);
        let repo = coordinates.get("repo").cloned().unwrap_or_default();
        let repo_path = coordinates.get("repo_path").cloned().unwrap_or_default();
        let language = texte_language_name(rel);
        analysis.files.push(FileRecord {
            path: name.clone(),
            source: source.clone(),
            coordinates,
            absolute_path: abs.clone(),
            language: language.clone(),
            lines_of_code: fa.total_lines,
            size_bytes: fa.octets,
            content_hash: fa.content_hash.clone().unwrap_or_default(),
            cursor: String::new(),
            includes: String::new(),
        });
        // Un gabarit (graphe, backend, composant, nœud scripté) se découpe en scopes nommés dont
        // les renvois sont des mentions par le nom (`code_gabarits`) ; sinon, un seul texte brut.
        if let Some(gabarits) = crate::code_gabarits::analyser_gabarit(rel, content) {
            let lignes: Vec<&str> = content.split_inclusive('\n').collect();
            let debut_de = |l: usize| -> usize { lignes.iter().take(l.saturating_sub(1)).map(|x| x.len()).sum() };
            let mut cles: Vec<String> = Vec::with_capacity(gabarits.len());
            for g in &gabarits {
                let chemin = match g.parent {
                    Some(p) => format!("{}.{}", gabarits[p].name, g.name),
                    None => g.name.clone(),
                };
                let key = format!("{source}#{name}#{chemin}:{}", g.scope_type);
                let texte: String = lignes
                    .iter()
                    .skip(g.start_line.saturating_sub(1))
                    .take(g.end_line + 1 - g.start_line.min(g.end_line))
                    .copied()
                    .collect();
                analysis.scopes.push(ScopeRecord {
                    key: key.clone(),
                    source: source.clone(),
                    repo: repo.clone(),
                    repo_path: repo_path.clone(),
                    name: g.name.clone(),
                    scope_type: g.scope_type.clone(),
                    extends_type: false,
                    signature: String::new(),
                    content: texte,
                    folds: String::new(),
                    docstring: String::new(),
                    file_path: name.clone(),
                    parent_name: g.parent.map(|p| gabarits[p].name.clone()).unwrap_or_default(),
                    language: language.clone(),
                    test_role: String::new(),
                    test_certainty: String::new(),
                    test_name: String::new(),
                    declarations: String::new(),
                    field_types: String::new(),
                    return_type: String::new(),
                    trait_impl: String::new(),
                    template_params: String::new(),
                    base_types: String::new(),
                    parent_path: String::new(),
                    start_line: g.start_line,
                    end_line: g.end_line,
                    start_byte: debut_de(g.start_line),
                    end_byte: debut_de(g.end_line + 1),
                });
                analysis.relations.push(CodeRelation {
                    rel: "DEFINED_IN".to_string(),
                    from_entity: SCOPE.to_string(),
                    from_key: key.clone(),
                    to_entity: FILE.to_string(),
                    to_key: name.clone(),
                    sites: Vec::new(),
                    by_name: false,
            external_binding: false,
            provenances: Vec::new(),
                });
                if let Some(p) = g.parent {
                    for (rel_nom, de, vers) in [("HAS_PARENT", &key, &cles[p]), ("PARENT_OF", &cles[p], &key)] {
                        analysis.relations.push(CodeRelation {
                            rel: rel_nom.to_string(),
                            from_entity: SCOPE.to_string(),
                            from_key: de.clone(),
                            to_entity: SCOPE.to_string(),
                            to_key: vers.clone(),
                            sites: Vec::new(),
                            by_name: false,
            external_binding: false,
            provenances: Vec::new(),
                        });
                    }
                }
                let mut vus: BTreeMap<&str, Vec<UsageSite>> = BTreeMap::new();
                for (mention, ligne) in &g.mentions {
                    if mention == &g.name {
                        continue; // un nom ne se mentionne pas lui-même
                    }
                    vus.entry(mention.as_str()).or_default().push(UsageSite::at_line(UsageKind::Call, Some(*ligne)));
                }
                for (mention, sites) in vus {
                    analysis.pending.push((key.clone(), mention.to_string(), "CONSUMES".to_string()));
                    analysis.pending_sites.push((key.clone(), mention.to_string(), sites));
                }
                cles.push(key);
            }
            continue;
        }
        let sc = &fa.scopes[0];
        let key = format!("{source}#{name}#{}:texte_brut", sc.name);
        analysis.scopes.push(ScopeRecord {
            key: key.clone(),
            source: source.clone(),
            repo,
            repo_path,
            name: sc.name.clone(),
            scope_type: "texte_brut".to_string(),
            extends_type: false,
            signature: String::new(),
            content: sc.content.clone(),
            folds: String::new(),
            docstring: String::new(),
            file_path: name.clone(),
            parent_name: String::new(),
            language,
            test_role: String::new(),
            test_certainty: String::new(),
            test_name: String::new(),
            declarations: String::new(),
            field_types: String::new(),
            return_type: String::new(),
            trait_impl: String::new(),
            template_params: String::new(),
            base_types: String::new(),
            parent_path: String::new(),
            start_line: sc.scope_start_line,
            end_line: sc.scope_end_line,
            start_byte: sc.scope_start_byte,
            end_byte: sc.scope_end_byte,
        });
        analysis.relations.push(CodeRelation {
            rel: "DEFINED_IN".to_string(),
            from_entity: SCOPE.to_string(),
            from_key: key,
            to_entity: FILE.to_string(),
            to_key: name,
            sites: Vec::new(),
            by_name: false,
            external_binding: false,
            provenances: Vec::new(),
        });
    }

    analysis.files.sort_by(|a, b| a.path.cmp(&b.path));

    let Some(rels) = result.relationships else {
        return analysis;
    };

    // L'identité d'un scope, la nôtre (voir `stable_scope_keys`), calculée sur
    // les scopes de chaque fichier ; l'uuid de l'analyseur ne sert qu'à y
    // rattacher ses relations.
    let (cle_du_scope, stable) = stable_scope_keys(&fichiers_tries, root, &rels.uuid_mapping, &named, &source);

    // uuid codeparsers → (entité, clé).
    let mut identity: HashMap<&str, (&str, String)> = HashMap::new();
    for (uuid, _entry) in &rels.uuid_mapping {
        let Some(key) = stable.get(uuid.as_str()) else { continue };
        identity.insert(uuid.as_str(), (SCOPE, key.clone()));
    }
    for (path, info) in &rels.files {
        identity.insert(info.uuid.as_str(), (FILE, identity_of(path).0));
    }
    for (name, lib) in &rels.external_libraries {
        identity.insert(lib.uuid.as_str(), (LIBRARY, name.clone()));
        analysis.libraries.push(LibraryRecord {
            name: name.clone(),
            import_path: name.clone(),
            symbols: lib.symbols.clone(),
            provenance: lib.provenance.map(|p| p.as_str().to_string()),
        });
    }
    analysis.libraries.sort_by(|a, b| a.name.cmp(&b.name));

    // Scopes : le ScopeInfo complet (contenu, docstring, octets) est dans
    // `result.files` ; son uuid dans `uuid_mapping`. Rapprochement par
    // (fichier relatif, nom, type, ligne de début).
    for (abs, fa) in fichiers_tries.iter().copied() {
        let rel = relative(root, abs);
        let (indexed_name, coords) = identity_of(&rel);
        let repo = coords.get("repo").cloned().unwrap_or_default();
        let repo_path = coords.get("repo_path").cloned().unwrap_or_default();
        let language = language_name(abs);
        // **Le texte propre de chaque scope**, calculé sur le fichier entier :
        // sa déclaration et son corps, chaque enfant direct remplacé par sa
        // ligne de signature. Décidé le 6 septembre 2026 (doc 19h57) : avant,
        // le `content` d'un `impl` était le corps entier, méthodes comprises,
        // et une méthode était embarquée deux ou trois fois.
        let owned = raw.get(abs).map(|texte| own_texts(texte, &fa.scopes)).unwrap_or_default();
        for (i, s) in fa.scopes.iter().enumerate() {
            let type_str = scope_type_name(&s.r#type).to_string();
            let Some(key) = cle_du_scope.get(&(rel.clone(), i)) else {
                continue;
            };
            // Sans texte propre, le repli de l'analyseur peut n'être que le
            // corps : sa ligne 0 n'est pas `start_line`, d'où `?` — pas de
            // numéros plutôt que des numéros faux.
            let (content, folds) = match owned.get(i) {
                Some(Some((propre, replis))) => (propre.clone(), replis.clone()),
                _ if s.content_dedented.is_empty() => (s.content.clone(), "?".to_string()),
                _ => (s.content_dedented.clone(), "?".to_string()),
            };
            analysis.scopes.push(ScopeRecord {
                key: key.clone(),
                source: source.clone(),
                repo: repo.clone(),
                repo_path: repo_path.clone(),
                name: s.name.clone(),
                extends_type: s.modifiers.iter().any(|m| m == "impl"),
                scope_type: type_str,
                signature: s.signature.clone(),
                content,
                folds,
                docstring: s.docstring.clone().unwrap_or_default(),
                file_path: indexed_name.clone(),
                parent_name: s.parent.clone().unwrap_or_default(),
                language: language.clone(),
                test_role: s.test.as_ref().map_or_else(String::new, |t| t.role.as_str().to_string()),
                test_certainty: s.test.as_ref().map_or_else(String::new, |t| t.certainty.as_str().to_string()),
                test_name: s.test.as_ref().and_then(|t| t.name.clone()).unwrap_or_default(),
                declarations: declarations_of(s),
                field_types: field_types_of(s),
                return_type: s.return_type.clone().unwrap_or_default(),
                trait_impl: if s.modifiers.iter().any(|m| m == "trait_impl") { "oui".into() } else { String::new() },
                template_params: s.generic_parameters.iter().flatten().map(|g| g.name.as_str()).collect::<Vec<_>>().join(","),
                base_types: s
                    .heritage_clauses
                    .iter()
                    .flatten()
                    .flat_map(|c| c.types.iter())
                    .filter_map(|t| codeparsers::scope_extraction::usage::base_type_name(t))
                    .collect::<Vec<_>>()
                    .join(","),
                parent_path: s.parent_path.clone().unwrap_or_default(),
                start_line: s.scope_start_line,
                end_line: s.scope_end_line,
                start_byte: s.scope_start_byte,
                end_byte: s.scope_end_byte,
            });
        }
    }
    analysis.scopes.sort_by(|a, b| (&a.file_path, a.start_line, &a.name).cmp(&(&b.file_path, b.start_line, &b.name)));

    // Relations
    let kept: std::collections::HashSet<&str> = RELATIONS.iter().map(|(r, _, _)| *r).collect();
    for r in &rels.relationships {
        let name = relation_name(&r.r#type);
        if !kept.contains(name) {
            continue;
        }
        let (Some(from), Some(to)) = (identity.get(r.from_uuid.as_str()), identity.get(r.to_uuid.as_str())) else {
            analysis.relations_dropped += 1;
            continue;
        };
        analysis.relations.push(CodeRelation {
            rel: name.to_string(),
            from_entity: from.0.to_string(),
            from_key: from.1.clone(),
            to_entity: to.0.to_string(),
            to_key: to.1.clone(),
            sites: r.metadata.as_ref().map(|m| m.sites.clone()).unwrap_or_default(),
            by_name: r.metadata.as_ref().and_then(|m| m.by_name).unwrap_or(false),
            external_binding: r.metadata.as_ref().and_then(|m| m.external_binding).unwrap_or(false),
            provenances: r.metadata.as_ref().map(|m| m.provenances.iter().map(|p| p.as_str().to_string()).collect()).unwrap_or_default(),
        });
    }
    // ── Ce que le lot référence, par nom ────────────────────────────────
    //
    // **Toutes** les références externes, y compris celles que le résolveur
    // du lot a su relier lui-même. Ne garder que ses abandons rendait la
    // couche de rendez-vous incomplète : le graphe savait *qu'*une arête
    // existe, pas *pourquoi*. Quand un scope est détruit puis recréé — un
    // `edit` qui change une signature change sa clé — les arêtes entrantes
    // meurent avec lui, et sans trace de la référence rien ne peut les
    // refaire sans relire les fichiers appelants (doc 17 §2 bis).
    //
    // Les `Builtin` et les `LocalScope` restent écartés : résolus, ou hors
    // projet. Les bibliothèques aussi — elles ont leur propre entité —, mais
    // **celles du fichier** : un nom n'est une bibliothèque que là où le
    // fichier l'importe. Pris sur tout le paquet, l'import de `uuid` par un
    // fichier faisait sauter toutes les références `uuid` des autres, et le
    // graphe changeait avec la taille du paquet (4 octobre 2026).
    let fichier_du_scope: HashMap<String, String> =
        analysis.scopes.iter().map(|s| (s.key.clone(), s.file_path.clone())).collect();
    let mut libraries_du_fichier: HashMap<String, std::collections::HashSet<String>> = HashMap::new();
    for r in analysis.relations.iter().filter(|r| r.rel == "USES_LIBRARY") {
        if let Some(f) = fichier_du_scope.get(&r.from_key) {
            libraries_du_fichier.entry(f.clone()).or_default().insert(r.to_key.clone());
        }
    }
    let aucune = std::collections::HashSet::new();
    // **A library's certain provenance, decided by the file alone** (23 November 2026, ticket
    // `2026-11-23-le-graphe-depend-de-la-taille-des-paquets`): a library of its language's standard
    // (`est_builtin`) or a dependency its repository declares (the manifests, by language), never the libraries of
    // the batch. The set `externes_sures` read them on the whole batch, keyed by name across languages: a member of a
    // declared dependency (`tempfile::tempdir()` in a file that does not `use tempfile`) was external when another
    // file of the batch imported it, a Rust `use std` made a C++ `std::to_string` external, and a library `queue` of
    // another language changed the provenance of Python's `queue` — a file edited alone invented rendez-vous.
    let dependances_du_depot: HashMap<String, std::collections::HashSet<String>> = manifestes
        .map(|m| {
            m.dependances_par_langue
                .iter()
                .map(|(l, d)| (l.clone(), d.iter().map(|n| n.trim().to_lowercase().replace('-', "_")).collect()))
                .collect()
        })
        .unwrap_or_default();
    let dependance_declaree = |fichier: &str, racine: &str| -> bool {
        let langue = match language_of_path(fichier).as_str() {
            "typescript" => "javascript".to_string(),
            l => l.to_string(),
        };
        dependances_du_depot.get(&langue).is_some_and(|d| d.contains(&racine.trim().to_lowercase().replace('-', "_")))
    };
    let sure = |fichier: &str, bibliotheque: &str| -> bool {
        codeparsers::import_resolution::provenance::est_builtin(fichier, bibliotheque) || dependance_declaree(fichier, bibliotheque)
    };
    // **Ce qu'un `export * from './x'` réexporte** (20 novembre 2026) : les noms de premier niveau que `./x` définit
    // dans ce lot, et eux seuls — on ne devine pas un nom qui n'y est pas.
    let mut premier_niveau: HashMap<String, Vec<String>> = HashMap::new();
    for s in &analysis.scopes {
        if s.parent_name.is_empty() && !s.name.is_empty() && !s.name.starts_with("file_scope") {
            let liste = premier_niveau.entry(crate::workspace_path::slash(&s.file_path)).or_default();
            if !liste.contains(&s.name) {
                liste.push(s.name.clone());
            }
        }
    }
    for (abs, fa) in fichiers_tries.iter().copied() {
        let rel = relative(root, abs);
        // Positions AST : lignes originales et colonnes en octets, avant tout trim ou découpage de scope.
        let reference_lines: Vec<&str> = raw.get(abs)
            .map(|content| content.split('\n').collect()).unwrap_or_default();
        // Les noms que le fichier réexporte, leur module source et la ligne
        // du `pub use`. Un renommage (`pub use a::X as Y`) n'est pas suivi :
        // le nom cherché n'est pas celui du définisseur.
        let reexportes: Vec<(String, String, Option<usize>)> = fa
            .import_references
            .iter()
            .filter(|imp| imp.reexport && imp.kind == codeparsers::scope_extraction::types::ImportReferenceKind::Named)
            .filter_map(|imp| {
                // Le nom réexporté : l'alias (Rust le pose toujours), sinon le nom importé (Python, TypeScript).
                let dernier = imp.imported.rsplit("::").next().unwrap_or(&imp.imported).rsplit('.').next().unwrap_or(&imp.imported);
                let nom = imp.alias.clone().unwrap_or_else(|| dernier.to_string());
                let source = imp.module_path.clone().unwrap_or_else(|| imp.source.clone());
                (dernier == nom).then(|| (nom, module_d_une_reexportation(&source, &rel), imp.line))
            })
            .collect();
        // `export * from './x'` (pas `export * as ns`, qui réexporte un objet) : un nom par définition de premier
        // niveau du fichier que `./x` désigne.
        let mut reexportes = reexportes;
        for imp in fa.import_references.iter().filter(|i| i.reexport && i.imported == "*" && i.alias.is_none()) {
            let module = module_d_une_reexportation(&imp.source, &rel);
            for (_, noms) in premier_niveau.iter().filter(|(f, _)| module_designe_fichier(&module, f)) {
                for nom in noms {
                    if !reexportes.iter().any(|(n, _, _)| n == nom) {
                        reexportes.push((nom.clone(), module.clone(), imp.line));
                    }
                }
            }
        }
        // **Le scope qui porte une réexportation est celui du `pub use`** :
        // le plus étroit qui contient sa ligne, et dont l'arête du nom est
        // déjà posée par la référence de la ligne (avec son site et son
        // module d'import). Le premier scope de fichier, faute de ligne ou de
        // scope qui la contienne. Le premier scope de fichier portait tout :
        // une seconde arête, sans site (ligne 0) et marquée « nom » (300 sur
        // rag3weaver, `lib.rs` → `RefError`, sonde des marques du 11 octobre).
        // Le repli, comme les porteurs, doit avoir une clé : sinon la boucle
        // le saute, et ses réexportations ne seraient posées nulle part.
        let premier_de_fichier = fa
            .scopes
            .iter()
            .enumerate()
            .position(|(i, sc)| sc.name.starts_with("file_scope") && cle_du_scope.contains_key(&(rel.clone(), i)));
        let porteur_de = |ligne: Option<usize>| -> Option<usize> {
            ligne
                .and_then(|l| {
                    fa.scopes
                        .iter()
                        .enumerate()
                        .filter(|(i, sc)| sc.scope_start_line <= l && l <= sc.scope_end_line && cle_du_scope.contains_key(&(rel.clone(), *i)))
                        .min_by_key(|(_, sc)| sc.scope_end_line.saturating_sub(sc.scope_start_line))
                        .map(|(i, _)| i)
                })
                .or(premier_de_fichier)
        };
        let reexportes: Vec<(String, String, Option<usize>, Option<usize>)> =
            reexportes.into_iter().map(|(nom, module, ligne)| (nom, module, ligne, porteur_de(ligne))).collect();
        // Consume the file-level fact, independently of the scope's owned text.
        // An instance identifies its export zone, never the constructor class.
        use codeparsers::scope_extraction::types::DefaultExportTarget;
        let target = match fa.default_export.as_ref() {
            Some(DefaultExportTarget::Name(name)) => {
                let mut candidates = fa.scopes.iter().enumerate()
                    .filter(|(_, sc)| sc.name == *name && sc.parent.is_none());
                candidates.next().and_then(|(i, _)| candidates.next().is_none().then_some(i))
            }
            Some(DefaultExportTarget::Instance { line }) => fa.scopes.iter().enumerate()
                .filter(|(i, sc)| sc.r#type == ScopeInfoType::Module
                    && sc.scope_start_line <= *line && *line <= sc.scope_end_line
                    && cle_du_scope.contains_key(&(rel.clone(), *i)))
                .min_by_key(|(_, sc)| sc.scope_end_line - sc.scope_start_line)
                .map(|(i, _)| i),
            None => None,
        };
        if let Some(key) = target.and_then(|i| cle_du_scope.get(&(rel.clone(), i))) {
            analysis.default_exports.push((key.clone(), default_export_symbol(&source, &rel)));
        }
        for (i, sc) in fa.scopes.iter().enumerate() {
            let Some(key) = cle_du_scope.get(&(rel.clone(), i)) else {
                continue;
            };
            let libraries = fichier_du_scope.get(key).and_then(|f| libraries_du_fichier.get(f)).unwrap_or(&aucune);
            let mut seen = std::collections::HashSet::new();
            let mut sites: BTreeMap<String, Vec<UsageSite>> = BTreeMap::new();
            // Par nom : les types lus, ou `None` dès qu'une référence n'en a pas.
            let mut types_lus: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
            // Par nom : les modules d'import, même règle.
            let mut modules_lus: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
            // Par nom : le type englobant, quand on l'atteint par `self`.
            let mut englobants_lus: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
            // Par nom : les types à lire ailleurs, pour les références sans type lu.
            let mut differes_lus: BTreeMap<String, Option<Vec<String>>> = BTreeMap::new();
            // Par nom : toutes ses références sont-elles des appels sur un
            // receveur local non typé ?
            let mut non_types_lus: BTreeMap<String, bool> = BTreeMap::new();
            // Les verrous pris : symbole `Classe::champ` → sites.
            let mut verrous: BTreeMap<String, Vec<UsageSite>> = BTreeMap::new();
            // **Le type d'un appel `Type::f()` / `Type.f()` est un usage du type** (19 novembre 2026) : la
            // référence relevée est `f`, qualifiée par `Type` ; sans la tête, `usages Type` perdait le site
            // quand `f` se résout par le type (41 sites de `Catalog` dans les tests de rag3weaver).
            let tetes = tetes_de_type(&sc.identifier_references);
            for r in sc.identifier_references.iter().chain(tetes.iter()) {
                // Un verrou : le champ mutex de son propriétaire, `this` /
                // `self` (la classe englobante) ou un receveur typé. Sans
                // propriétaire lu, rien : on ne devine pas la classe.
                if let Some(u @ (UsageKind::Lock | UsageKind::SharedLock)) = r.usage.clone() {
                    let proprietaire = match r.qualifier.as_deref() {
                        Some("this" | "self") => sc.parent.clone().map(|p| p.rsplit("::").next().unwrap_or(&p).to_string()),
                        _ => r.qualifier_type.clone(),
                    };
                    if let Some(p) = proprietaire.filter(|p| !p.is_empty()) {
                        let site = UsageSite { usage: u, ..UsageSite::of_reference(r) };
                        let liste = verrous.entry(format!("{p}::{}", r.identifier)).or_default();
                        if !liste.contains(&site) {
                            liste.push(site);
                        }
                    }
                    continue;
                }
                use codeparsers::scope_extraction::types::IdentifierReferenceKind as K;
                if matches!(r.kind, Some(K::Builtin) | Some(K::LocalScope)) {
                    continue;
                }
                let id = r.identifier.as_str();
                // Son propre nom : seul un appel depuis une fonction ou une
                // méthode passe — la récursion (`acquireLocks(child, ctx)`,
                // processor.cpp:69), un appelant comme un autre. Le nom d'une
                // classe dans son propre corps reste écarté.
                let recursion = id == sc.name
                    && r.usage == Some(UsageKind::Call)
                    && matches!(sc.r#type, ScopeInfoType::Function | ScopeInfoType::Method);
                if id.is_empty() || (id == sc.name && !recursion) || libraries.contains(id) {
                    continue;
                }
                // **A member of an external library is not a project homonym** (16 November 2026): the
                // qualifier comes from an import of a library of this file whose provenance is certain
                // (`process.platform` after `const process = require("process")`, `path.join(…)`): the
                // member is the library's.
                if r.import_origin.as_ref().is_some_and(|o| o.via_qualifier && libraries.contains(&o.source) && sure(abs, &o.source)) {
                    continue;
                }
                // Une abstention concerne cette occurrence seulement : un autre `std::env::var`
                // sur sa ligne ne doit pas masquer l'appel projet `var` (rouges056f, 16 novembre2026).
                let path_root = r.line.checked_sub(1).and_then(|row| reference_lines.get(row))
                    .and_then(|line| r.column.and_then(|column| reference_path_root(line, column, id)));
                if let Some(path_root) = path_root {
                    // **The file alone decides** (23 November 2026, ticket `2026-11-23-le-graphe-depend-de-la-taille-des-paquets`):
                    // a standard namespace of its language (`std::to_string` in C++), a library it uses itself whose
                    // provenance is certain, a dependency its repository declares. The batch's set (`externes_sures`) held the
                    // libraries of the whole batch, across languages: a Rust `use std::…` in the batch made a C++
                    // `std::to_string` external, and a batch without Rust made it a rendez-vous.
                    if codeparsers::import_resolution::provenance::est_builtin(abs, path_root)
                        || codeparsers::import_resolution::provenance::est_espace_standard(abs, path_root)
                        || dependance_declaree(abs, path_root)
                    {
                        continue;
                    }
                }
                // **Un accès de champ ne prend pas de rendez-vous** avec une
                // fonction homonyme (`r.chunk`, `self.config`) :
                // le résolveur de codeparsers écarte déjà une référence
                // qualifiée par une variable de type inconnu, cette voie le
                // fait aussi (banc des relations, 3 octobre 2026). Un appel
                // par `self`, un chemin (`Outil::f()`, `module::f()`, lu sur
                // la ligne), un import, une variable typée gardent le leur.
                if let Some(q) = r.qualifier.as_deref() {
                    let instance = matches!(q, "self" | "this");
                    let appel = r.usage == Some(UsageKind::Call);
                    let variable = !q.is_empty()
                        && q.chars().all(|c| c.is_alphanumeric() || c == '_')
                        && q.starts_with(|c: char| c.is_lowercase() || c == '_');
                    let chemin = r.context.as_deref().is_some_and(|ctx| ctx.contains(&format!("{q}::{id}")));
                    let importe = matches!(r.kind, Some(K::Import));
                    // Seul l'accès de **champ** est écarté : un appel de méthode
                    // sur une variable sans type lu (`cat.begin_snapshot(…)`)
                    // garde son rendez-vous par le nom — le banc l'a montré, le
                    // retirer perdait de vrais appelants.
                    if !appel && (instance || (variable && !chemin && !importe && r.qualifier_type.is_none())) {
                        continue;
                    }
                }
                let site = UsageSite::of_reference(r);
                let liste = sites.entry(id.to_string()).or_default();
                if !liste.contains(&site) {
                    liste.push(site);
                }
                let types = types_lus.entry(id.to_string()).or_insert_with(|| Some(Vec::new()));
                match (types.as_mut(), r.qualifier_type.as_ref()) {
                    (Some(v), Some(t)) => {
                        if !v.contains(t) {
                            v.push(t.clone());
                        }
                    }
                    _ => *types = None,
                }
                // Le module d'où vient le nom : `use crate::estimate::Rate` →
                // `crate::estimate` ; `connection::open()` après
                // `use crate::connection` → `crate::connection`. Sans `use`,
                // un appel par chemin dit son module lui-même :
                // `crate::estimate::probe_rate()` → `crate::estimate`.
                let module = r.import_origin.as_ref().map(|o| {
                    if o.via_qualifier { format!("{}::{}", o.source, o.imported) } else { o.source.clone() }
                });
                let module = module.or_else(|| {
                    let q = r.qualifier.as_deref()?;
                    let chemin = r.context.as_deref().is_some_and(|ctx| ctx.contains(&format!("{q}::{id}")));
                    if chemin { module_d_un_chemin(q, &rel) } else { None }
                });
                // Un paquet du dépôt nommé par son nom (`monlib::X` dans les tests d'un crate, `"monpaquet"`) :
                // ses fichiers candidats, lus dans les manifestes, au lieu du nom qui n'en désigne aucun.
                let modules_du_module: Option<Vec<String>> = module.map(|m| {
                    manifestes.and_then(|ms| modules_d_un_paquet_du_depot(&m, abs, &ms.paquets_du_depot, root)).unwrap_or_else(|| vec![m])
                });
                let modules = modules_lus.entry(id.to_string()).or_insert_with(|| Some(Vec::new()));
                match (modules.as_mut(), modules_du_module) {
                    (Some(v), Some(ms)) => {
                        for m in ms {
                            if !v.contains(&m) {
                                v.push(m);
                            }
                        }
                    }
                    _ => *modules = None,
                }
                let par_instance = r.qualifier.as_deref().is_some_and(|q| matches!(q, "self" | "Self" | "this"));
                // **Le `this` implicite** (C++, C#, Java) : un appel sans
                // receveur dans une méthode vise d'abord sa classe, comme
                // `this->f()` — la récursion, une méthode sœur. Pas en Rust ni
                // en Python, où un nom nu n'est jamais une méthode.
                let implicite = r.qualifier.is_none() && r.usage == Some(UsageKind::Call) && this_implicite(abs);
                let englobant = sc.parent.clone().filter(|p| (par_instance || implicite) && !p.is_empty());
                let englobants = englobants_lus.entry(id.to_string()).or_insert_with(|| Some(Vec::new()));
                match (englobants.as_mut(), englobant) {
                    (Some(v), Some(t)) => {
                        if !v.contains(&t) {
                            v.push(t);
                        }
                    }
                    _ => *englobants = None,
                }
                let non_type = non_types_lus.entry(id.to_string()).or_insert(true);
                // Une locale dont aucun type ne se lit, même ailleurs
                // (`receiver_type_unread`) : son lien par le nom reste dans le
                // fichier, jamais entre fichiers — `reste.is_zero()` n'est pas
                // l'`is_zero` d'un autre fichier.
                *non_type &= (r.untyped_receiver || r.receiver_type_unread) && r.qualifier_type.is_none();
                let differes = differes_lus.entry(id.to_string()).or_insert_with(|| Some(Vec::new()));
                if r.qualifier_type.is_none() {
                    match (differes.as_mut(), r.qualifier_deferred.as_ref().and_then(|d| serde_json::to_string(d).ok())) {
                        (Some(v), Some(d)) => {
                            if !v.contains(&d) {
                                v.push(d);
                            }
                        }
                        _ => *differes = None,
                    }
                }
                if !seen.insert(id.to_string()) {
                    continue;
                }
                // Le genre lu sur l'AST décide si la référence peut être un
                // héritage ; la devinette sur le texte ne choisit plus que
                // l'espèce (codeparsers f0faa82).
                let kind = relation_name(&codeparsers::relationship_resolution::relationship_resolver::detect_relationship_type_for_reference(
                    sc, id, "", r,
                ));
                analysis.pending.push((key.clone(), id.to_string(), kind.to_string()));
                // A default import names the export, independently of its local alias.
                // Bare modules and absent/generated files retain the existing binding policy.
                let imports: Vec<_> = fa.import_references.iter().filter(|imp|
                    imp.kind == codeparsers::scope_extraction::types::ImportReferenceKind::Default
                    && imp.alias.as_deref().unwrap_or(&imp.imported) == id
                    && imp.source.starts_with('.')).collect();
                if let [imp] = imports.as_slice() {
                    if let Some(module) = codeparsers::relationship_resolution::relationship_resolver::resolve_relative_js_module(
                        &rel, &imp.source, &known_project_files,
                    ) {
                        analysis.pending_defaults.push((key.clone(), id.to_string(), default_export_symbol(&source, &module)));
                    }
                }
            }
            // Les clauses d'héritage ne passent pas toujours par les
            // références d'identifiants — `codeparsers` les résout à part.
            // Sans ça, `class X implements Y` dans un fichier ingéré seul ne
            // laisse aucune trace.
            for clause in sc.heritage_clauses.iter().flatten() {
                let kind = match clause.clause {
                    codeparsers::scope_extraction::types::HeritageClauseClause::Implements => "IMPLEMENTS",
                    _ => "INHERITS_FROM",
                };
                for t in &clause.types {
                    if t.is_empty() || t == &sc.name || libraries.contains(t) {
                        continue;
                    }
                    analysis.pending.push((key.clone(), t.clone(), kind.to_string()));
                    let site = UsageSite::at_line(UsageKind::Inheritance, Some(sc.signature_start_line));
                    let liste = sites.entry(t.clone()).or_default();
                    if !liste.contains(&site) {
                        liste.push(site);
                    }
                }
            }
            // Les réexportations de ce scope : l'arête du nom et son site s'ils
            // manquent (une ligne sans référence lue, ou le repli sur le
            // premier scope de fichier), puis le module source.
            for (nom, module, ligne, _) in reexportes.iter().filter(|(_, _, _, porteur)| *porteur == Some(i)) {
                if !analysis.pending.iter().any(|(k, n, _)| k == key && n == nom) {
                    analysis.pending.push((key.clone(), nom.clone(), "CONSUMES".to_string()));
                }
                if let Some(l) = ligne {
                    let site = UsageSite::at_line(UsageKind::Import, Some(*l));
                    let liste = sites.entry(nom.clone()).or_default();
                    if !liste.iter().any(|s| s.line == Some(*l)) {
                        liste.push(site);
                    }
                }
                analysis.pending_reexport.push((key.clone(), nom.clone(), module.clone()));
            }
            for (name, liste) in sites {
                analysis.pending_sites.push((key.clone(), name, liste));
            }
            for (name, types) in types_lus {
                if let Some(mut v) = types.filter(|v| !v.is_empty()) {
                    v.sort();
                    analysis.pending_qualifier_types.push((key.clone(), name, v));
                }
            }
            for (name, modules) in modules_lus {
                if let Some(mut v) = modules.filter(|v| !v.is_empty()) {
                    v.sort();
                    analysis.pending_import_modules.push((key.clone(), name, v));
                }
            }
            for (name, englobants) in englobants_lus {
                if let Some(mut v) = englobants.filter(|v| !v.is_empty()) {
                    v.sort();
                    analysis.pending_self_types.push((key.clone(), name, v));
                }
            }
            for (symbole, liste) in verrous {
                analysis.pending_locks.push((key.clone(), symbole, liste));
            }
            for (name, differes) in differes_lus {
                if let Some(mut v) = differes.filter(|v| !v.is_empty()) {
                    v.sort();
                    analysis.pending_deferred.push((key.clone(), name, v));
                }
            }
            for (name, non_type) in non_types_lus {
                if non_type {
                    analysis.pending_untyped.push((key.clone(), name));
                }
            }
        }
    }
    // **Le parent d'ailleurs.** Une définition hors de sa classe
    // (`int Foo::bar() {…}` dans foo.cpp, la classe dans foo.h) a un parent
    // nommé, mais aucune arête `HAS_PARENT` dans son fichier : le parent
    // n'y est pas. Elle prend rendez-vous avec lui par son nom, comme un
    // appel ; la matérialisation ne la relie qu'à un conteneur (classe,
    // namespace…), et s'abstient s'il y en a plusieurs.
    // Un parent qui n'est pas un conteneur n'en est pas un : l'analyseur relie
    // par le nom, dans le fichier, et `Foo::bar` défini à côté du
    // constructeur `Foo::Foo` prenait le constructeur pour parent. Ces
    // arêtes-là partent, et la définition prend rendez-vous comme les autres.
    let genre_du_scope: HashMap<String, String> =
        analysis.scopes.iter().map(|sc| (sc.key.clone(), sc.scope_type.clone())).collect();
    let est_conteneur = |cle: &str| genre_du_scope.get(cle).is_some_and(|g| GENRES_CONTENEURS.contains(&g.as_str()));
    analysis.relations.retain(|r| match r.rel.as_str() {
        "HAS_PARENT" if r.to_entity == SCOPE => est_conteneur(&r.to_key),
        "PARENT_OF" if r.from_entity == SCOPE => est_conteneur(&r.from_key),
        _ => true,
    });
    // **Une définition hors de sa classe est une méthode** (15 novembre 2026, voie (a) de l'orchestration) :
    // `void Foo::f() {}` arrive de codeparsers en `function`, puisque `kz::f()` (une fonction d'un namespace)
    // a la même forme. Le genre se décide ici, quand le parent résolu dans le fichier est une classe ;
    // sous un namespace, elle reste une fonction. (Le parent d'un autre fichier : l'écrivain en décide avant
    // d'écrire, sur les classes visibles de la source, `code_sync::decide_methods_defined_elsewhere`.)
    let vers_une_classe: std::collections::HashSet<String> = analysis
        .relations
        .iter()
        .filter(|r| r.rel == "HAS_PARENT" && r.to_entity == SCOPE && genre_du_scope.get(&r.to_key).is_some_and(|g| g == "class"))
        .map(|r| r.from_key.clone())
        .collect();
    for sc in analysis.scopes.iter_mut().filter(|sc| sc.scope_type == "function" && vers_une_classe.contains(&sc.key)) {
        sc.scope_type = "method".to_string();
    }
    let deja_parent: std::collections::HashSet<&str> =
        analysis.relations.iter().filter(|r| r.rel == "HAS_PARENT").map(|r| r.from_key.as_str()).collect();
    let parents_d_ailleurs: Vec<(String, String)> = analysis
        .scopes
        .iter()
        .filter(|sc| !sc.parent_name.is_empty() && !deja_parent.contains(sc.key.as_str()))
        .filter_map(|sc| {
            let nom = sc.parent_name.rsplit("::").next().unwrap_or("").trim();
            (!nom.is_empty()).then(|| (sc.key.clone(), nom.to_string()))
        })
        .collect();
    for (key, nom) in parents_d_ailleurs {
        analysis.pending.push((key, nom, "HAS_PARENT".to_string()));
    }
    // **Un genre par (scope, nom), le plus fin** (ticket
    // `closed/2026-10-18-les-relations-d-un-index-dependent-du-chemin-d-ecriture`) :
    // une seule arête `MENTIONS` porte la paire, donc un seul genre en sort.
    // Une méthode hors ligne qui nomme aussi sa classe, une classe qui nomme
    // aussi sa base, poussaient deux entrées (`CONSUMES` et la relation fine),
    // et le genre gardé dépendait de l'ordre d'écriture des liens. La relation
    // fine l'emporte, nommément.
    fn rang(genre: &str) -> u8 {
        match genre {
            "HAS_PARENT" => 0,
            "INHERITS_FROM" => 1,
            "IMPLEMENTS" => 2,
            "CONSUMES" => 9,
            _ => 5,
        }
    }
    analysis.pending.sort_by(|a, b| (&a.0, &a.1, rang(&a.2), &a.2).cmp(&(&b.0, &b.1, rang(&b.2), &b.2)));
    analysis.pending.dedup_by(|suivant, garde| suivant.0 == garde.0 && suivant.1 == garde.1);

    fold_lambdas(&mut analysis);
    dedupe_relations(&mut analysis);
    analysis
}

/// L'identité d'un scope — la nôtre, pas celle de `codeparsers`.
///
/// `codeparsers` dérive son uuid de la **signature**, et quand il n'y en a
/// pas, du **contenu**. Deux conséquences, toutes deux vérifiées :
///
/// - changer une signature détruit le scope, et **toutes ses arêtes
///   entrantes** meurent avec lui ;
/// - toucher au corps d'un scope sans signature — un module, un fichier —
///   fait exactement la même chose, à chaque édition.
///
/// La couche `Symbol` sait refaire les `CONSUMES` après coup ; elle ne sait
/// pas refaire un `IMPLEMENTS`. Mieux vaut donc ne rien détruire.
///
/// Notre identité ne dépend ni de la signature ni du contenu :
/// `fichier#parent.nom:type`, plus un **rang** qui ne départage que des
/// homonymes de même parent, de même type, dans le même fichier — les
/// surcharges. Dans un langage qui n'en a pas, il n'apparaît jamais.
///
/// Ce qui change encore une identité : renommer, changer de parent, changer
/// de fichier. C'est-à-dire exactement ce qui *est* un autre symbole.
///
/// **Calculée sur les scopes de chaque fichier**, pas sur la table des uuids
/// de l'analyseur (4 octobre 2026) : les homonymes se numérotaient à partir de
/// cette table, qui ne rendait pas toujours les mêmes entrées d'un paquet à
/// l'autre (`s:variable` à 64 fichiers, `s:variable#1` à 512), et deux
/// homonymes sur une même ligne recevaient la même clé. Le rang départage par
/// ligne de début, ligne de fin, puis rang dans le fichier : un ordre que
/// l'analyseur rend identique quel que soit le paquet.
///
/// Rend la clé de chaque scope, par (fichier relatif, rang dans le fichier),
/// et celle de chaque uuid de l'analyseur, rattaché par (fichier, nom, type,
/// lignes de début et de fin).
#[allow(clippy::type_complexity)]
fn stable_scope_keys(
    fichiers: &[(&String, &codeparsers::scope_extraction::types::ScopeFileAnalysis)],
    root: &str,
    mapping: &codeparsers::relationship_resolution::types::UuidToScopeMapping,
    named: &HashMap<String, (String, BTreeMap<String, String>)>,
    source: &str,
) -> (HashMap<(String, usize), String>, HashMap<String, String>) {
    let mut cle_du_scope: HashMap<(String, usize), String> = HashMap::new();
    // The position adds the bytes of the scope's own node: two homonyms on one line (two comprehensions of
    // one Python line) share their lines, not their node (16 November 2026).
    type Position = (String, String, String, usize, usize, Option<usize>, Option<usize>);
    let mut cle_par_position: HashMap<Position, String> = HashMap::new();
    for (abs, fa) in fichiers.iter().copied() {
        let rel = relative(root, abs);
        // Le fichier se nomme dans sa source, pas dans la racine d'analyse.
        let file = named.get(&rel).map(|(n, _)| n.clone()).unwrap_or_else(|| rel.clone());
        // Les homonymes de même parent et de même type.
        let mut groupes: BTreeMap<(String, String, String), Vec<(usize, usize, usize, Option<usize>, Option<usize>)>> = BTreeMap::new();
        for (i, sc) in fa.scopes.iter().enumerate() {
            groupes
                .entry((sc.parent.clone().unwrap_or_default(), sc.name.clone(), scope_type_name(&sc.r#type).to_string()))
                .or_default()
                .push((sc.scope_start_line, sc.scope_end_line, i, sc.node_start_byte, sc.node_end_byte));
        }
        for ((parent, name, typ), mut membres) in groupes {
            membres.sort_unstable();
            let qualified = if parent.is_empty() { name.clone() } else { format!("{parent}.{name}") };
            for (rank, (debut, fin, i, octet_debut, octet_fin)) in membres.into_iter().enumerate() {
                let key = if rank == 0 {
                    format!("{source}#{file}#{qualified}:{typ}")
                } else {
                    format!("{source}#{file}#{qualified}:{typ}#{rank}")
                };
                cle_par_position.entry((rel.clone(), name.clone(), typ.clone(), debut, fin, octet_debut, octet_fin)).or_insert_with(|| key.clone());
                cle_du_scope.insert((rel.clone(), i), key);
            }
        }
    }
    let par_uuid = mapping
        .iter()
        .filter_map(|(uuid, e)| {
            cle_par_position
                .get(&(crate::workspace_path::slash(&e.file), e.name.clone(), e.r#type.clone(), e.start_line, e.end_line, e.start_byte, e.end_byte))
                .map(|k| (uuid.clone(), k.clone()))
        })
        .collect();
    (cle_du_scope, par_uuid)
}

/// Une fermeture n'est pas une entité qu'on cherche par son nom : ses
/// références sont attribuées au scope nommé qui l'englobe, et elle disparaît
/// des entités. Sur notre propre code : 244 « Closure » sur 1 402 scopes, et
/// 10 648 relations CONSUMES portées par elles.
fn fold_lambdas(a: &mut CodeAnalysis) {
    let mut to_parent: HashMap<String, String> = HashMap::new();
    for l in a.scopes.iter().filter(|s| s.scope_type == "lambda") {
        // Le scope nommé le plus étroit du même fichier qui contient la fermeture.
        let parent = a
            .scopes
            .iter()
            .filter(|p| {
                p.scope_type != "lambda"
                    && p.file_path == l.file_path
                    && p.start_line <= l.start_line
                    && p.end_line >= l.end_line
            })
            .min_by_key(|p| p.end_line - p.start_line);
        if let Some(p) = parent {
            to_parent.insert(l.key.clone(), p.key.clone());
        }
    }
    if to_parent.is_empty() {
        return;
    }
    // Résolution transitive (fermeture dans une fermeture).
    let resolve = |k: &str| -> String {
        let mut cur = k.to_string();
        for _ in 0..8 {
            match to_parent.get(&cur) {
                Some(p) => cur = p.clone(),
                None => break,
            }
        }
        cur
    };
    a.scopes.retain(|s| !to_parent.contains_key(&s.key));
    let mut kept = Vec::with_capacity(a.relations.len());
    for mut r in a.relations.drain(..) {
        let from_is_lambda = to_parent.contains_key(&r.from_key);
        let to_is_lambda = r.to_entity == SCOPE && to_parent.contains_key(&r.to_key);
        if (from_is_lambda || to_is_lambda)
            && matches!(r.rel.as_str(), "PARENT_OF" | "HAS_PARENT" | "DEFINED_IN")
        {
            continue; // la hiérarchie de la fermeture n'a plus de sens
        }
        if from_is_lambda {
            r.from_key = resolve(&r.from_key);
        }
        if to_is_lambda {
            r.to_key = resolve(&r.to_key);
        }
        // Une boucle née du repli (une fermeture vers son scope) n'a pas de
        // sens ; une boucle d'origine, si : l'appel récursif.
        if (from_is_lambda || to_is_lambda) && r.from_entity == r.to_entity && r.from_key == r.to_key {
            continue;
        }
        kept.push(r);
    }
    a.relations = kept;
    drop_rendezvous_of_folded_closures(a, &|k: &str| to_parent.contains_key(k));
}

/// **A folded closure makes no rendezvous** (21 November 2026, ticket
/// `docs/codeparsers/tickets/2026-11-21-une-reecriture-perd-les-mentions-d-un-nom-neuf.md`). The names a scope calls
/// that no file defines wait by name (`pending` and its companions), keyed by the scope. A closure folded into its
/// scope disappears from the entities, and its rendezvous kept its key, a scope never written: their `MENTIONS` left
/// from nowhere and the drain dropped them without a word — 26 544 on a rewrite of 419 files of rag3weaver. Measured
/// on that rewrite, 17 991 of them were names the holding scope already mentions; the 8 553 others were its own
/// locals read inside a comprehension, and the closure's link to its parent. Moving them to the scope would add false
/// links; they are dropped, as the closure's hierarchy is.
fn drop_rendezvous_of_folded_closures(a: &mut CodeAnalysis, folded: &dyn Fn(&str) -> bool) {
    a.pending.retain(|p| !folded(&p.0));
    a.pending_defaults.retain(|p| !folded(&p.0));
    a.pending_sites.retain(|p| !folded(&p.0));
    a.pending_qualifier_types.retain(|p| !folded(&p.0));
    a.pending_import_modules.retain(|p| !folded(&p.0));
    a.pending_self_types.retain(|p| !folded(&p.0));
    a.pending_deferred.retain(|p| !folded(&p.0));
    a.pending_untyped.retain(|p| !folded(&p.0));
    a.pending_reexport.retain(|p| !folded(&p.0));
    a.pending_locks.retain(|p| !folded(&p.0));
}

fn dedupe_relations(a: &mut CodeAnalysis) {
    // Une arête par (relation, source, cible) ; les sites des doublons — une
    // fermeture repliée sur son scope, par exemple — rejoignent la première.
    let mut index: HashMap<(String, String, String, String, String), usize> = HashMap::new();
    let mut kept: Vec<CodeRelation> = Vec::with_capacity(a.relations.len());
    for r in a.relations.drain(..) {
        let cle = (r.rel.clone(), r.from_entity.clone(), r.from_key.clone(), r.to_entity.clone(), r.to_key.clone());
        if let Some(&i) = index.get(&cle) {
            for site in r.sites {
                if !kept[i].sites.contains(&site) {
                    kept[i].sites.push(site);
                }
            }
            continue;
        }
        index.insert(cle, kept.len());
        kept.push(r);
    }
    a.relations = kept;
}

/// Les noms que le résolveur de `codeparsers` met dans `ScopeMappingEntry.type`
/// (sa fonction privée `scope_type_str`) — pas les noms serde de l'enum.
fn scope_type_name(t: &ScopeInfoType) -> &'static str {
    match t {
        ScopeInfoType::Class => "class",
        ScopeInfoType::Interface => "interface",
        ScopeInfoType::Function => "function",
        ScopeInfoType::Method => "method",
        ScopeInfoType::Enum => "enum",
        ScopeInfoType::TypeAlias => "type_alias",
        ScopeInfoType::Namespace => "namespace",
        ScopeInfoType::Module => "module",
        ScopeInfoType::Variable => "variable",
        ScopeInfoType::Lambda => "lambda",
        ScopeInfoType::Constant => "constant",
        ScopeInfoType::Block => "block",
        ScopeInfoType::TexteBrut => "texte_brut",
    }
}

fn relation_name(t: &RelationshipType) -> &'static str {
    match t {
        RelationshipType::CONSUMES => "CONSUMES",
        RelationshipType::CONSUMEDBY => "CONSUMED_BY",
        RelationshipType::INHERITSFROM => "INHERITS_FROM",
        RelationshipType::IMPLEMENTS => "IMPLEMENTS",
        RelationshipType::PARENTOF => "PARENT_OF",
        RelationshipType::HASPARENT => "HAS_PARENT",
        RelationshipType::DECORATES => "DECORATES",
        RelationshipType::DECORATEDBY => "DECORATED_BY",
        RelationshipType::DEFINEDIN => "DEFINED_IN",
        RelationshipType::USESLIBRARY => "USES_LIBRARY",
    }
}

/// Le chemin d'analyse relatif à la racine, en « / » ([`crate::workspace_path`]).
fn relative(root: &str, abs: &str) -> String {
    crate::workspace_path::relative_or_slash(Path::new(root), Path::new(abs))
}

/// [`analyze`] sur tout ce qu'une [`crate::code_tools::FileSource`] contient
/// de parsable, avec `File.cursor` = l'identité de la source et
/// `absolute_path` vide pour une source virtuelle.
pub fn analyze_source(source: &dyn crate::code_tools::FileSource) -> Result<CodeAnalysis, String> {
    let (root, virtual_source) = match crate::workspace_path::worktree_root(&source.cursor()) {
        Some(root) => (root.to_string(), false),
        None => ("/".to_string(), true),
    };
    let mut sources = Vec::new();
    for path in source.list()? {
        // Le tri fin est celui d'`analyze_with`, qui a la taille et qui **dit**
        // ce qu'il écarte. Ici on ne retire que ce qui se juge au nom seul,
        // pour ne pas lire un `.parquet` de 50 Mo afin de le jeter ensuite.
        if matches!(verdict(&path, 0), Verdict::Ecarte(_)) {
            continue;
        }
        if let Some(content) = source.read(&path)? {
            sources.push((path, content));
        }
    }
    let cursor = source.cursor();
    let mut analysis = analyze_with(&root, sources, &cursor);
    for f in &mut analysis.files {
        f.cursor = cursor.clone();
        if virtual_source {
            f.absolute_path.clear();
        }
    }
    Ok(analysis)
}

/// [`read_sources_report`], sans le compte rendu.
pub fn read_sources(root: &str) -> std::io::Result<Vec<(String, String)>> {
    Ok(read_sources_report(root)?.0)
}

/// Lit les sources d'un répertoire — code **et** texte — en rendant compte de
/// ce qui a été écarté : `(sources, (chemin, raison))`.
///
/// [`SKIPPED_DIRS`] est ignoré, et le [`verdict`] est appliqué **sur la
/// taille du fichier lue au passage**, avant d'ouvrir quoi que ce soit : un
/// `.parquet` de 50 Mo n'a pas à être lu pour être jeté.
///
/// Le compte rendu existe parce que sans lui, remplacer « on jette les
/// fichiers sans parseur » par « on jette les gros fichiers » serait le même
/// mensonge avec un autre critère.
pub fn read_sources_report(root: &str) -> std::io::Result<(Vec<(String, String)>, Vec<(String, String)>)> {
    fn walk(
        dir: &Path,
        root: &Path,
        out: &mut Vec<(String, String)>,
        skipped: &mut Vec<(String, String)>,
    ) -> std::io::Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();
            let genre = entry.file_type()?;
            if genre.is_symlink() {
                // Un lien peut désigner la racine du dépôt ; le suivre boucle.
                continue;
            }
            if genre.is_dir() {
                if SKIPPED_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                    continue;
                }
                walk(&path, root, out, skipped)?;
                continue;
            }
            let rel = crate::workspace_path::relative_or_slash(root, &path);
            let taille = entry.metadata().map(|m| m.len() as usize).unwrap_or(0);
            match verdict(&rel, taille) {
                Verdict::Ecarte(raison) => skipped.push((rel, raison.to_string())),
                _ => match std::fs::read_to_string(&path) {
                    Ok(content) => out.push((rel, content)),
                    // Un fichier non-UTF-8 est refusé franchement : des
                    // offsets d'octets sur un encodage inconnu seraient faux.
                    Err(_) => skipped.push((rel, "illisible ou non-UTF-8".to_string())),
                },
            }
        }
        Ok(())
    }
    let root_path = Path::new(root);
    let mut out = Vec::new();
    let mut skipped = Vec::new();
    walk(root_path, root_path, &mut out, &mut skipped)?;
    out.sort_by(|a, b| a.0.cmp(&b.0));
    skipped.sort_by(|a, b| a.0.cmp(&b.0));
    Ok((out, skipped))
}

// ─── Ingestion ───────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CodeIngestReport {
    pub files: usize,
    /// **The links dropped for lack of an end** by this ingestion's drains (21 November 2026): a link whose start or
    /// end is in no table is not written. Beside `failed`: they were dropped without a word.
    #[serde(default)]
    pub dangling_links: usize,
    pub scopes: usize,
    pub libraries: usize,
    pub relations: usize,
    pub failed: usize,
    /// Symboles touchés par ce lot (définis ou attendus).
    pub symbols: usize,
    /// Relations `CONSUMES` créées **après coup**, en reliant ce que le lot
    /// attendait à ce que la base connaissait, et l'inverse. C'est la mesure
    /// de ce qu'une résolution intra-lot laissait tomber.
    pub linked_across_batches: usize,
    /// Rendez-vous restés en attente : personne ne définit encore ce nom.
    /// Une incomplétude qui se **compte** plutôt que de se taire.
    pub still_pending: usize,
    /// Noms écartés parce que plusieurs scopes les définissent : une
    /// relation manquante vaut mieux qu'une relation fausse.
    pub ambiguous: usize,
    /// Arêtes posées vers plusieurs définisseurs que rien ne départageait, marquées `ambigu`.
    pub ambiguous_edges: usize,
    /// Mentions laissées sans arête : plus de candidats que la borne (`RAG3WEAVER_AMBIGU_MAX`).
    pub abstained_too_many: usize,
    /// Mentions dont tous les définisseurs sont d'un autre langage, ou qu'un seul définisseur de
    /// leur langage ne désignerait que par le nom : aucune arête (une résolution ne traverse pas
    /// les langages, et ce filtre ne désigne personne).
    pub abstained_cross_language: usize,
    /// Mentions C/C++ dont aucun définisseur n'est visible par les #include du mentionneur :
    /// aucune arête (une libc, une std ou une bibliothèque non indexée n'a pas de candidat).
    pub abstained_invisible: usize,
    /// Fichiers C/C++ dont les #include ont été lus pour la visibilité (toute la table File, une
    /// fois par résolution d'un lot qui a du C/C++) : le coût du pas 1, que les arêtes INCLUDES ôteront.
    pub include_files_read: usize,
    /// Requêtes des déclarants C/C++ (la forme exacte) : une pour les conteneurs du lot, une par
    /// tranche de fonctions libres restées invisibles. Leur nombre par lot, que le profil suit.
    pub declarant_queries: usize,
    /// Lignes que ces requêtes ont ramenées (des conteneurs et des scopes de fichier, avec leur
    /// JSON `declarations`) : le poids du pas 2, qu'un namespace commun à toute la base peut gonfler.
    pub declarant_rows_read: usize,
    /// Mentions relues pour résoudre les noms du lot : la mesure de ce que la
    /// résolution coûte en lecture, qui ne doit suivre que le lot, pas la base.
    pub mentions_read: usize,
    /// Millisecondes par phase — sans ça, « l'ingestion est lente » n'a pas
    /// de suite possible.
    pub entities_ms: u128,
    pub relations_ms: u128,
    pub symbols_ms: u128,
}

fn s(v: &str) -> CypherValue {
    CypherValue::String(v.to_string())
}
fn i(v: usize) -> CypherValue {
    CypherValue::Int(v as i64)
}

impl FileRecord {
    pub fn data(&self) -> BTreeMap<String, CypherValue> {
        BTreeMap::from([
            ("path".into(), s(&self.path)),
            ("source".into(), s(&self.source)),
            ("repo".into(), s(self.coordinates.get("repo").map(String::as_str).unwrap_or(""))),
            ("repo_path".into(), s(self.coordinates.get("repo_path").map(String::as_str).unwrap_or(""))),
            ("revision".into(), s(self.coordinates.get("revision").map(String::as_str).unwrap_or(""))),
            ("absolute_path".into(), s(&self.absolute_path)),
            ("language".into(), s(&self.language)),
            ("lines_of_code".into(), i(self.lines_of_code)),
            ("size_bytes".into(), i(self.size_bytes)),
            ("content_hash".into(), s(&self.content_hash)),
            ("cursor".into(), s(&self.cursor)),
            ("includes".into(), s(&self.includes)),
        ])
    }
}

impl ScopeRecord {
    pub fn data(&self) -> BTreeMap<String, CypherValue> {
        BTreeMap::from([
            ("key".into(), s(&self.key)),
            ("name".into(), s(&self.name)),
            ("scope_type".into(), s(&self.scope_type)),
            ("signature".into(), s(&self.signature)),
            ("content".into(), s(&self.content)),
            ("folds".into(), s(&self.folds)),
            ("docstring".into(), s(&self.docstring)),
            ("file_path".into(), s(&self.file_path)),
            ("source".into(), s(&self.source)),
            ("repo".into(), s(&self.repo)),
            ("repo_path".into(), s(&self.repo_path)),
            ("parent_name".into(), s(&self.parent_name)),
            ("language".into(), s(&self.language)),
            ("test_role".into(), s(&self.test_role)),
            ("test_certainty".into(), s(&self.test_certainty)),
            ("test_name".into(), s(&self.test_name)),
            ("declarations".into(), s(&self.declarations)),
            ("field_types".into(), s(&self.field_types)),
            ("return_type".into(), s(&self.return_type)),
            ("trait_impl".into(), s(&self.trait_impl)),
            ("template_params".into(), s(&self.template_params)),
            ("base_types".into(), s(&self.base_types)),
            ("parent_path".into(), s(&self.parent_path)),
            ("extends_type".into(), s(if self.extends_type { "oui" } else { "" })),
            ("start_line".into(), i(self.start_line)),
            ("end_line".into(), i(self.end_line)),
            ("start_byte".into(), i(self.start_byte)),
            ("end_byte".into(), i(self.end_byte)),
        ])
    }
}

impl LibraryRecord {
    pub fn data(&self) -> BTreeMap<String, CypherValue> {
        BTreeMap::from([
            ("name".into(), s(&self.name)),
            ("import_path".into(), s(&self.import_path)),
            ("provenance".into(), self.provenance.as_deref().map_or(CypherValue::Null, s)),
        ])
    }
}

/// Champ `hashsafe` d'une entité de code → sa clé dans une [`CodeRelation`].
/// **La clé d'identité d'une entité, entière.**
///
/// Entière, et c'est tout le sujet : `File` s'identifie par
/// `["source", "path"]` depuis le doc 04 v3 — « le même nom absolu dans deux
/// sources, ce sont deux fichiers ». Cette fonction ne posait que `path`, donc
/// l'uuid dérivé de la clé partielle ne tombait jamais sur celui du nœud
/// inséré, et **toutes les arêtes `DEFINED_IN` étaient silencieusement
/// perdues** — `link` posait une arête vers un uuid qui n'existait pas.
///
/// Trouvé le 28 août 2026 en cherchant pourquoi l'arbre de dépendances était
/// vide sur notre propre code : 36 scopes, 37 `CONSUMES`, 15 `HAS_PARENT`, et
/// zéro `DEFINED_IN`. `Scope` et `Library` ont une clé à un champ, donc eux
/// n'ont jamais rien perdu — l'ajout de `source` à l'identité d'un fichier
/// avait cassé la seule relation qui vise un fichier, sans faire échouer un
/// seul test.
impl Catalog {
    /// La rangée `File` d'un fichier analysé, avec la version de l'analyse qui l'écrit.
    pub(crate) fn donnees_du_fichier(&self, f: &FileRecord) -> BTreeMap<String, CypherValue> {
        let mut d = f.data();
        d.insert("analyse".into(), CypherValue::String(self.version_de_l_analyse.clone()));
        d
    }

    /// **Les données d'identité d'une clé, avec sa naissance** (2a′-2, page 06, § 11) : celles de
    /// `key_data`, plus la couche et le rang de naissance d'un `Scope` ou d'un `File` que l'écrivain a
    /// décidés pour l'écriture en cours. Hors d'une écriture, c'est `key_data` tel quel.
    pub(crate) fn donnees_de_cle(&self, entity: &str, key: &str, source: &str) -> BTreeMap<String, CypherValue> {
        let mut d = key_data(entity, key, source);
        match entity {
            SCOPE => self.poser_la_naissance(key, &mut d),
            FILE => self.poser_la_naissance(&cle_de_naissance_du_fichier(key), &mut d),
            _ => {}
        }
        d
    }

    /// Pose dans `d` la couche et le rang de naissance d'une clé de `Scope`, s'il y en a un de décidé.
    pub(crate) fn poser_la_naissance(&self, key: &str, d: &mut BTreeMap<String, CypherValue>) {
        let (Some(v), Some(depuis)) = (self.generations.as_ref(), self.naissances.get(key)) else { return };
        d.insert(crate::generations::COUCHE.into(), CypherValue::String(v.couche.clone()));
        d.insert(crate::generations::DEPUIS.into(), CypherValue::Int(*depuis));
    }
}

/// La clé de naissance d'une ligne `File` dans `Catalog::naissances` : préfixée, pour qu'un chemin ne se
/// confonde pas avec une clé de scope.
pub(crate) fn cle_de_naissance_du_fichier(path: &str) -> String {
    format!("\u{1}File:{path}")
}

fn key_data(entity: &str, key: &str, source: &str) -> BTreeMap<String, CypherValue> {
    match entity {
        FILE => BTreeMap::from([
            ("source".to_string(), s(source)),
            ("path".to_string(), s(key)),
        ]),
        SCOPE => BTreeMap::from([("key".to_string(), s(key))]),
        _ => BTreeMap::from([("name".to_string(), s(key))]),
    }
}

impl Catalog {
    /// Persiste une [`CodeAnalysis`] : entités par `ingest_entities`, relations
    /// par `link` (uuid dérivés des clés, comme le catalogue les dérivera),
    /// puis `drain`. Le schéma doit être déclaré ([`register_code_schema`]).
    pub fn ingest_code(&mut self, analysis: &CodeAnalysis) -> Result<CodeIngestReport, CatalogError> {
        self.ingest_code_jusqu_a(analysis, crate::disponibilite::Disponibilites::TOUT)
    }

    /// [`ingest_code`](Self::ingest_code), en disant **ce qui doit être prêt**
    /// quand il rend : `RECHERCHE_TEXTE` écrit les lignes et le plein texte,
    /// et laisse la dette de vecteurs en base, que
    /// [`embarquer_le_retard`](Self::embarquer_le_retard) solde.
    pub fn ingest_code_jusqu_a(
        &mut self,
        analysis: &CodeAnalysis,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<CodeIngestReport, CatalogError> {
        let mut report = self.ingest_code_interne(analysis, exige, None)?;
        report.dangling_links = self.take_dangling_links();
        Ok(report)
    }

    /// **Les nœuds maintenant, les relations plus tard** : les lignes (File,
    /// Scope, Library, Symbol) et leur plein texte sont posés ; les relations
    /// de l'analyse et les rendez-vous `DEFINES` / `MENTIONS` restent **en
    /// file**, et les noms touchés s'ajoutent à `noms`.
    /// [`finir_les_relations_differees`](Self::finir_les_relations_differees)
    /// les pose ensuite en une fois — chaque relation dépasse alors largement
    /// le seuil du chemin par COPY — et résout tous les noms d'un coup.
    /// C'est le chemin de masse d'une première indexation : une suite de
    /// petits lots de liens par MERGE coûtait de plus en plus cher à mesure
    /// que la base grossissait.
    pub fn ingest_code_differe(
        &mut self,
        analysis: &CodeAnalysis,
        exige: crate::disponibilite::Disponibilites,
        noms: &mut std::collections::BTreeSet<String>,
    ) -> Result<CodeIngestReport, CatalogError> {
        self.ingest_code_interne(analysis, exige, Some(noms))
    }

    /// La fin du chemin de masse : le drain des relations et des rendez-vous
    /// en file, puis la résolution de tous les noms touchés.
    pub fn finir_les_relations_differees(
        &mut self,
        noms: &std::collections::BTreeSet<String>,
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<CodeIngestReport, CatalogError> {
        let mut report = CodeIngestReport::default();
        let phase = std::time::Instant::now();
        let linked = self.drain_jusqu_a(exige);
        report.relations = linked.processed;
        report.failed += linked.failed;
        report.relations_ms = phase.elapsed().as_millis();
        let phase = std::time::Instant::now();
        let noms: Vec<String> = noms.iter().cloned().collect();
        let resolu = self.resoudre_les_symboles(&noms, exige)?;
        report.linked_across_batches = resolu.linked_across_batches;
        report.ambiguous = resolu.ambiguous;
        report.still_pending = resolu.still_pending;
        report.failed += resolu.failed;
        report.symbols = noms.len();
        report.symbols_ms = phase.elapsed().as_millis();
        Ok(report)
    }

    fn ingest_code_interne(
        &mut self,
        analysis: &CodeAnalysis,
        exige: crate::disponibilite::Disponibilites,
        mut differes: Option<&mut std::collections::BTreeSet<String>>,
    ) -> Result<CodeIngestReport, CatalogError> {
        // **La règle des chemins relatifs** : tout ce qui range une identité de
        // fichier passe ici (synchro, réédition, ingestion directe). Une base
        // d'avant la règle refuse ; une base neuve reçoit le marqueur.
        use crate::workspace_path::{CODE_IDENTITY_KEY, CODE_IDENTITY_RELATIVE};
        if self.read_meta_key(CODE_IDENTITY_KEY)?.as_deref() != Some(CODE_IDENTITY_RELATIVE) {
            if crate::code_sync::avant_la_regle(self).unwrap_or(false) {
                return Err(CatalogError::CodeIdentityBeforeRule);
            }
            self.persist_meta_key(CODE_IDENTITY_KEY, CODE_IDENTITY_RELATIVE)?;
        }
        let mut report = CodeIngestReport::default();
        let phase = std::time::Instant::now();

        let files_data = analysis
            .files
            .iter()
            .map(|f| {
                let mut d = self.donnees_du_fichier(f);
                self.poser_la_naissance(&cle_de_naissance_du_fichier(&f.path), &mut d);
                d
            })
            .collect();
        let files = self.ingest_entities_jusqu_a(FILE, files_data, exige)?;
        report.files = files.processed;
        report.failed += files.failed;
        // **Les tests par requêtes** déclarés : le relevé du lot, une fois.
        // Les fichiers de test déclarés reçoivent leur marque ici, à
        // l'écriture du scope ; leurs arêtes partent avec les autres plus bas.
        let requetes = self.declared_queries().map(|c| crate::queries_via::link_queries(c, &analysis.scopes)).unwrap_or_default();
        let scopes_data: Vec<_> = analysis
            .scopes
            .iter()
            .map(|sc| {
                let mut d = sc.data();
                // La naissance décidée par l'écrivain (2a′-2) : la ligne s'écrit à ce rang, et son uuid le porte.
                self.poser_la_naissance(&sc.key, &mut d);
                if let Some(nom) = requetes.marks.get(&sc.key) {
                    d.insert("test_role".into(), s(crate::queries_via::ROLE_SUITE));
                    d.insert("test_certainty".into(), s(crate::queries_via::CERTAINTY_DECLARED));
                    d.insert("test_name".into(), s(nom));
                }
                d
            })
            .collect();
        let scopes = self.ingest_entities_jusqu_a(SCOPE, scopes_data, exige)?;
        report.scopes = scopes.processed;
        report.failed += scopes.failed;
        let libs = self.ingest_entities_jusqu_a(LIBRARY, analysis.libraries.iter().map(LibraryRecord::data).collect(), exige)?;
        report.libraries = libs.processed;
        report.failed += libs.failed;

        report.entities_ms = phase.elapsed().as_millis();
        crate::ingest_profile::add("code · ingérer File, Scope, Library", phase);
        let phase = std::time::Instant::now();

        // La source des fichiers de ce lot : elle fait partie de leur identité,
        // et une relation ne la porte pas — elle nomme un fichier par son
        // chemin. On la retrouve donc ici, par chemin, avec un repli sur la
        // source commune du lot pour un chemin qu'on n'aurait pas ingéré.
        let source_of: std::collections::HashMap<&str, &str> = analysis
            .files
            .iter()
            .map(|f| (f.path.as_str(), f.source.as_str()))
            .collect();
        let source_commune = analysis.files.first().map(|f| f.source.as_str()).unwrap_or("");

        let mut par_relation: std::collections::BTreeMap<&str, Vec<(String, String, BTreeMap<String, CypherValue>)>> = Default::default();
        for r in &analysis.relations {
            let from_src = source_of.get(r.from_key.as_str()).copied().unwrap_or(source_commune);
            let to_src = source_of.get(r.to_key.as_str()).copied().unwrap_or(source_commune);
            let from = self.entity_uuid(&r.from_entity, &self.donnees_de_cle(&r.from_entity, &r.from_key, from_src))?;
            let to = self.entity_uuid(&r.to_entity, &self.donnees_de_cle(&r.to_entity, &r.to_key, to_src))?;
            let props = if USAGE_RELATIONS.contains(&r.rel.as_str()) {
                let mut p = usage_properties(&r.sites);
                // L'analyseur résout dans le fichier ; une bibliothèque, par
                // l'import qui la nomme.
                let resolution = if r.rel == "USES_LIBRARY" {
                    Resolution::Import
                } else if r.by_name {
                    Resolution::Name
                } else if r.external_binding {
                    Resolution::Liaison
                } else {
                    Resolution::File
                };
                p.insert("resolution".to_string(), s(resolution.as_str()));
                if !r.provenances.is_empty() {
                    p.insert("provenances".to_string(), s(&r.provenances.join(",")));
                }
                p
            } else {
                BTreeMap::new()
            };
            par_relation.entry(r.rel.as_str()).or_default().push((from, to, props));
        }
        let en_file: usize = par_relation.values().map(Vec::len).sum();
        for (rel, liens) in par_relation {
            self.mettre_en_file_les_liens(rel, liens)?;
        }
        if differes.is_some() {
            // En file : posées à la fin, en masse.
            report.relations = en_file;
        } else {
            let linked = self.drain_jusqu_a(exige);
            report.relations = linked.processed;
            report.failed += linked.failed;
        }
        report.relations_ms = phase.elapsed().as_millis();
        crate::ingest_profile::add("code · relations de l'analyse (identifiants, mise en file)", phase);

        let phase = std::time::Instant::now();
        self.resolve_across_batches(analysis, &requetes, &mut report, exige, differes.as_deref_mut())?;
        report.symbols_ms = phase.elapsed().as_millis();
        crate::ingest_profile::add("code · symboles (ingestion Symbol + rendez-vous)", phase);
        Ok(report)
    }

    /// La couche de rendez-vous : ce que le lot **offre**, ce qu'il
    /// **attend**, et la matérialisation dans les deux sens.
    ///
    /// C'est ce qui rend l'ingestion indépendante de l'ordre : un fichier
    /// ajouté seul retrouve ce qui existait, et l'existant retrouve ce que
    /// le fichier apporte — sans ré-analyser le dossier
    /// ([doc 17](../../docs/25-aout-2026-18h58/17-relations-a-travers-les-lots.md)).
    /// `exige` : ce que l'ingestion qui l'appelle demande d'être prêt. Ses
    /// drains le respectent — un drain complet solderait au passage la dette
    /// d'embarquement de toute la base (le rattrapage opportuniste), ce
    /// qu'une ingestion en plein texte seul ne veut pas payer.
    fn resolve_across_batches(
        &mut self,
        analysis: &CodeAnalysis,
        requetes: &crate::queries_via::QueryLinks,
        report: &mut CodeIngestReport,
        exige: crate::disponibilite::Disponibilites,
        differes: Option<&mut std::collections::BTreeSet<String>>,
    ) -> Result<(), CatalogError> {
        use std::collections::{BTreeMap as Map, BTreeSet};

        // Les noms en jeu : ceux que le lot définit, ceux qu'il attend.
        // Les champs typés d'une classe : chacun un symbole `Classe::champ`,
        // que la classe définit — l'identité d'un mutex que des scopes
        // verrouillent (LOCKS).
        let champs_definis: Vec<(usize, String)> = analysis
            .scopes
            .iter()
            .enumerate()
            .filter(|(_, sc)| !sc.field_types.is_empty())
            .flat_map(|(i, sc)| {
                let liste: Vec<serde_json::Value> = serde_json::from_str(&sc.field_types).unwrap_or_default();
                liste
                    .into_iter()
                    .filter_map(move |c| c.get("name").and_then(|n| n.as_str()).map(|n| (i, format!("{}::{n}", sc.name))))
            })
            .collect();
        let offered: BTreeSet<&str> =
            analysis.scopes.iter().map(|s| s.name.as_str()).chain(champs_definis.iter().map(|(_, n)| n.as_str())).chain(analysis.default_exports.iter().map(|(_, n)| n.as_str())).collect();
        let expected: BTreeSet<&str> =
            analysis.pending.iter().map(|(_, n, _)| n.as_str()).chain(analysis.pending_locks.iter().map(|(_, n, _)| n.as_str())).collect();
        let mut names: BTreeSet<&str> = offered.union(&expected).copied().collect();
        names.extend(analysis.pending_defaults.iter().map(|(_, _, n)| n.as_str()));
        // Les noms des tests par requêtes : ce qui est demandé, ce qui est
        // enregistré — des symboles comme les autres.
        names.extend(requetes.queries.iter().map(|(_, n, _)| n.as_str()));
        names.extend(requetes.registers.iter().map(|(_, n)| n.as_str()));
        if names.is_empty() {
            return Ok(());
        }

        // Un symbole par nom — `hashsafe`, donc idempotent.
        let records: Vec<Map<String, CypherValue>> = names
            .iter()
            .map(|n| {
                let mut d = Map::new();
                d.insert("name".into(), s(n));
                d
            })
            .collect();
        report.symbols = records.len();
        let profil = crate::ingest_profile::enabled();
        let mut t = std::time::Instant::now();
        // Chaque étape s'enregistre (la ligne [montre] la nomme) ; elle ne
        // s'imprime que sous la variable.
        let etape = |nom: &'static str, t: &mut std::time::Instant| {
            crate::ingest_profile::add(nom, *t);
            if profil {
                eprintln!("[ingest-profile] {:>6} ms  {nom}", t.elapsed().as_millis());
            }
            *t = std::time::Instant::now();
        };
        let ingested = self.ingest_entities_jusqu_a(SYMBOL, records, exige)?;
        etape("symboles · ingestion", &mut t);
        report.failed += ingested.failed;

        let symbol_uuid = |cat: &Self, name: &str| -> Result<String, CatalogError> {
            let mut d = Map::new();
            d.insert("name".into(), s(name));
            cat.entity_uuid(SYMBOL, &d)
        };

        // Ce que le lot offre, et ce qu'il attend — en file par relation.
        let mut definitions: Vec<(String, String, BTreeMap<String, CypherValue>)> = Vec::with_capacity(analysis.scopes.len());
        let mut mentions: Vec<(String, String, BTreeMap<String, CypherValue>)> = Vec::with_capacity(analysis.pending.len());
        for sc in analysis.scopes.iter().filter(|sc| !sc.extends_type) {
            let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, &sc.key, ""))?;
            let to = symbol_uuid(self, &sc.name)?;
            definitions.push((from, to, BTreeMap::new()));
        }
        for (key, name) in &analysis.default_exports {
            let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, key, ""))?;
            definitions.push((from, symbol_uuid(self, name)?, BTreeMap::new()));
        }
        for (i, champ) in &champs_definis {
            let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, &analysis.scopes[*i].key, ""))?;
            definitions.push((from, symbol_uuid(self, champ)?, BTreeMap::new()));
        }
        let mut verrous: Vec<(String, String, BTreeMap<String, CypherValue>)> = Vec::with_capacity(analysis.pending_locks.len());
        for (scope_key, symbole, sites) in &analysis.pending_locks {
            let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
            let mut props = usage_properties(sites);
            props.insert("via".to_string(), s("champ"));
            verrous.push((from, symbol_uuid(self, symbole)?, props));
        }
        // Les fonctions de verrou déclarées (`workspace.locks_via`) : un appel
        // à l'une d'elles est un verrou pris, vers le symbole de la fonction —
        // l'appel résolu dans le fichier comme celui qui attend le
        // rendez-vous. Par le nom : la liste est celle de ce dépôt.
        if !self.declared_lock_calls().is_empty() {
            let declarees: BTreeSet<&str> = self.declared_lock_calls().iter().map(String::as_str).collect();
            let en_verrou = |sites: &[UsageSite]| -> Vec<UsageSite> {
                sites.iter().filter(|x| x.usage == UsageKind::Call).map(|x| UsageSite { usage: UsageKind::Lock, ..x.clone() }).collect()
            };
            let nom_de: HashMap<&str, &str> = analysis.scopes.iter().map(|sc| (sc.key.as_str(), sc.name.as_str())).collect();
            let mut appels: Vec<(&str, &str, Vec<UsageSite>)> = Vec::new();
            for r in analysis.relations.iter().filter(|r| r.rel == "CONSUMES" && r.from_entity == SCOPE) {
                if let Some(nom) = nom_de.get(r.to_key.as_str()).filter(|n| declarees.contains(**n)) {
                    appels.push((r.from_key.as_str(), nom, en_verrou(&r.sites)));
                }
            }
            for (scope_key, nom, sites) in &analysis.pending_sites {
                if declarees.contains(nom.as_str()) {
                    appels.push((scope_key.as_str(), nom.as_str(), en_verrou(sites)));
                }
            }
            for (scope_key, nom, sites) in appels {
                if sites.is_empty() {
                    continue;
                }
                let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
                let mut props = usage_properties(&sites);
                props.insert("via".to_string(), s("appel"));
                verrous.push((from, symbol_uuid(self, nom)?, props));
            }
        }
        self.mettre_en_file_les_liens("LOCKS", verrous)?;
        // Les tests par requêtes : QUERIES du test vers le symbole demandé,
        // REGISTERS de la classe vers le nom qu'elle enregistre.
        if !requetes.queries.is_empty() || !requetes.registers.is_empty() {
            let mut demandes = Vec::with_capacity(requetes.queries.len());
            for (scope_key, symbole, via) in &requetes.queries {
                let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
                demandes.push((from, symbol_uuid(self, symbole)?, [("via".to_string(), s(via))].into_iter().collect()));
            }
            self.mettre_en_file_les_liens("QUERIES", demandes)?;
            // Les tests par requêtes sont reliés dans cet index : `impact` ne
            // dira plus « non suivis ».
            if !requetes.queries.is_empty() {
                self.persist_meta_key(&crate::dataflow::neighborhood_nodes::written_key("QUERIES"), "1")?;
            }
            let mut enregistres = Vec::with_capacity(requetes.registers.len());
            for (scope_key, nom) in &requetes.registers {
                let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
                enregistres.push((from, symbol_uuid(self, nom)?, BTreeMap::new()));
            }
            self.mettre_en_file_les_liens("REGISTERS", enregistres)?;
        }
        // Ce que le lot apporte : ses scopes (définisseurs possibles) et ses
        // mentionneurs — pour ne reposer que les arêtes neuves.
        let scopes_du_lot: std::collections::HashSet<String> = definitions.iter().map(|(f, _, _)| f.clone()).collect();
        self.mettre_en_file_les_liens("DEFINES", definitions)?;
        let sites_of: HashMap<(&str, &str), &Vec<UsageSite>> =
            analysis.pending_sites.iter().map(|(k, n, v)| ((k.as_str(), n.as_str()), v)).collect();
        let types_of: HashMap<(&str, &str), &Vec<String>> =
            analysis.pending_qualifier_types.iter().map(|(k, n, v)| ((k.as_str(), n.as_str()), v)).collect();
        let modules_of: HashMap<(&str, &str), &Vec<String>> =
            analysis.pending_import_modules.iter().map(|(k, n, v)| ((k.as_str(), n.as_str()), v)).collect();
        let englobants_of: HashMap<(&str, &str), &Vec<String>> =
            analysis.pending_self_types.iter().map(|(k, n, v)| ((k.as_str(), n.as_str()), v)).collect();
        let differes_of: HashMap<(&str, &str), &Vec<String>> =
            analysis.pending_deferred.iter().map(|(k, n, v)| ((k.as_str(), n.as_str()), v)).collect();
        let non_types: std::collections::HashSet<(&str, &str)> = analysis.pending_untyped.iter().map(|(k, n)| (k.as_str(), n.as_str())).collect();
        let reexports_of: HashMap<(&str, &str), &str> =
            analysis.pending_reexport.iter().map(|(k, n, m)| ((k.as_str(), n.as_str()), m.as_str())).collect();
        let defaults: HashMap<(&str, &str), &str> = analysis.pending_defaults.iter()
            .map(|(key, name, symbol)| ((key.as_str(), name.as_str()), symbol.as_str())).collect();
        for (scope_key, name, kind) in &analysis.pending {
            let from = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
            let to = symbol_uuid(self, defaults.get(&(scope_key.as_str(), name.as_str())).copied().unwrap_or(name))?;
            // Le genre voyage avec le rendez-vous : c'est lui qui décide de
            // l'arête à poser quand la cible arrivera ; l'usage aussi, que
            // l'arête recopiera.
            let mut props = sites_of.get(&(scope_key.as_str(), name.as_str())).map_or_else(BTreeMap::new, |v| usage_properties(v));
            if props.is_empty() {
                props = usage_properties(&[UsageSite::at_line(UsageKind::Other, None)]);
            }
            props.insert("kind".to_string(), s(kind));
            // Vide, pas nul, quand le type ne se lit pas partout.
            let types = types_of.get(&(scope_key.as_str(), name.as_str())).map(|v| v.join(",")).unwrap_or_default();
            props.insert("qualifier_types".to_string(), s(&types));
            let modules = modules_of.get(&(scope_key.as_str(), name.as_str())).map(|v| v.join(",")).unwrap_or_default();
            props.insert("import_modules".to_string(), s(&modules));
            let englobants = englobants_of.get(&(scope_key.as_str(), name.as_str())).map(|v| v.join(",")).unwrap_or_default();
            props.insert("self_types".to_string(), s(&englobants));
            let differes = differes_of.get(&(scope_key.as_str(), name.as_str())).map(|v| format!("[{}]", v.join(","))).unwrap_or_default();
            props.insert("deferred".to_string(), s(&differes));
            let non_type = if non_types.contains(&(scope_key.as_str(), name.as_str())) { "oui" } else { "" };
            props.insert("untyped_receiver".to_string(), s(non_type));
            props.insert("reexport_from".to_string(), s(reexports_of.get(&(scope_key.as_str(), name.as_str())).copied().unwrap_or("")));
            mentions.push((from, to, props));
        }
        let mentionneurs_du_lot: std::collections::HashSet<String> = mentions.iter().map(|(f, _, _)| f.clone()).collect();
        self.mettre_en_file_les_liens("MENTIONS", mentions)?;
        // **Chaque site, son arête OCCURS** (lot 2 de l'intra-scope) : les sites des rendez-vous (vers le symbole du
        // nom, ou de l'export par défaut, comme MENTIONS) et ceux des usages résolus d'un scope (vers le symbole du nom
        // de leur cible). Seuls les sites dont codeparsers a lu la plage d'octets : un type lu dans le texte d'une
        // signature n'en a pas, il reste à l'arête agrégée.
        let nom_de: HashMap<&str, &str> = analysis.scopes.iter().map(|sc| (sc.key.as_str(), sc.name.as_str())).collect();
        let mut par_site: Vec<(&str, &str, &UsageSite)> = Vec::new();
        for (scope_key, name, sites) in &analysis.pending_sites {
            let cible = defaults.get(&(scope_key.as_str(), name.as_str())).copied().unwrap_or(name.as_str());
            par_site.extend(sites.iter().map(|x| (scope_key.as_str(), cible, x)));
        }
        for r in analysis.relations.iter().filter(|r| r.from_entity == SCOPE && r.to_entity == SCOPE && USAGE_RELATIONS.contains(&r.rel.as_str())) {
            if let Some(nom) = nom_de.get(r.to_key.as_str()) {
                par_site.extend(r.sites.iter().map(|x| (r.from_key.as_str(), *nom, x)));
            }
        }
        let mut uuids_des_scopes: HashMap<&str, String> = HashMap::new();
        let mut vus_occurrences: std::collections::HashSet<(&str, usize)> = std::collections::HashSet::new();
        let mut occurrences = Vec::new();
        for (scope_key, nom, site) in par_site {
            let (Some(debut), Some(fin)) = (site.start_byte, site.end_byte) else { continue };
            if !vus_occurrences.insert((scope_key, debut)) {
                continue;
            }
            if !uuids_des_scopes.contains_key(scope_key) {
                let u = self.entity_uuid(SCOPE, &self.donnees_de_cle(SCOPE, scope_key, ""))?;
                uuids_des_scopes.insert(scope_key, u);
            }
            let props = BTreeMap::from([
                ("line".to_string(), site.line.map_or(CypherValue::Null, |l| CypherValue::Int(l as i64))),
                ("column".to_string(), site.column.map_or(CypherValue::Null, |c| CypherValue::Int(c as i64))),
                ("byte_start".to_string(), CypherValue::Int(debut as i64)),
                ("byte_end".to_string(), CypherValue::Int(fin as i64)),
                ("role".to_string(), s(usage_name(&site.usage))),
            ]);
            occurrences.push((uuids_des_scopes[scope_key].clone(), symbol_uuid(self, nom)?, props));
        }
        self.mettre_en_file_les_liens("OCCURS", occurrences)?;
        etape("symboles · mise en file DEFINES/MENTIONS", &mut t);
        if let Some(noms) = differes {
            // Le chemin de masse : les rendez-vous restent en file, la
            // résolution attend que toute la source soit là.
            noms.extend(names.iter().map(|n| n.to_string()));
            return Ok(());
        }
        let drained = self.drain_jusqu_a(exige);
        report.failed += drained.failed;
        etape("symboles · drain des rendez-vous", &mut t);

        // Matérialisation, dans les deux sens. **Deux requêtes en tout** :
        // une par relation, en `UNWIND` sur tous les symboles du lot. Une
        // requête par symbole coûtait 2,5 fois le temps d'ingestion.
        let uuids: Vec<String> = names.iter().map(|n| symbol_uuid(self, n)).collect::<Result<_, _>>()?;
        self.materialiser_les_symboles(&uuids, Some((&scopes_du_lot, &mentionneurs_du_lot)), report)?;
        etape("symboles · relecture et mise en file des arêtes", &mut t);
        let linked = self.drain_jusqu_a(exige);
        etape("symboles · drain des arêtes résolues", &mut t);
        report.failed += linked.failed;
        Ok(())
    }

    /// **Poser les arêtes résolues** de ces symboles : un seul définisseur →
    /// chaque mentionneur gagne l'arête du genre inscrit au rendez-vous ;
    /// plusieurs → on s'abstient ; aucun → le nom reste en attente.
    ///
    /// `lot` : ce qu'un lot apporte (ses scopes, ses mentionneurs). Avec lui,
    /// on ne pose que les arêtes **neuves** — toutes celles d'un définisseur
    /// du lot (il vient d'apparaître ou de changer), et celles des seuls
    /// mentionneurs du lot vers un définisseur qui était déjà là. Sans lui,
    /// toutes. Reposer à chaque lot toutes les arêtes des noms courants
    /// (`new`, `len`, `get`…) rendait l'ingestion d'une source quadratique :
    /// de 2,0 à 5,7 s par paquet de 64 fichiers d'un tiers à l'autre, sur
    /// `src/` du moteur (3 octobre 2026).
    fn materialiser_les_symboles(
        &mut self,
        uuids: &[String],
        lot: Option<(&std::collections::HashSet<String>, &std::collections::HashSet<String>)>,
        report: &mut CodeIngestReport,
    ) -> Result<(), CatalogError> {
        let t = std::time::Instant::now();
        let definers_by_symbol = self.linked_from_many("DEFINES", uuids)?;
        crate::ingest_profile::add("symboles · lire les DEFINES", t);
        let t = std::time::Instant::now();
        // **Ne relire que ce qui concerne le lot.** Une mention ne devient une
        // arête que si sa cible est un scope du lot ou son mentionneur en est
        // un. Pour un nom dont aucun définisseur n'est dans le lot, la cible
        // n'y est jamais : seules comptent les mentions venues du lot, plus
        // celles qui réexportent le nom (le choix de la cible les lit). Les
        // noms courants (`len`, `new`…) ne font plus relire toute la base.
        let mut mentioners_by_symbol = match lot {
            None => self.linked_from_many_with_kind("MENTIONS", uuids, true)?,
            Some((scopes, mentionneurs)) => {
                let (pleins, etroits): (Vec<String>, Vec<String>) = uuids.iter().cloned().partition(|sym| {
                    definers_by_symbol.get(sym).is_some_and(|ds| ds.iter().any(|d| scopes.contains(d)))
                });
                let mut m = self.linked_from_many_with_kind("MENTIONS", &pleins, true)?;
                let du_lot = self.linked_from_many_where("MENTIONS", &etroits, true, Some(mentionneurs), None)?;
                let reexports = self.linked_from_many_where(
                    "MENTIONS",
                    &etroits,
                    true,
                    None,
                    Some(rag3weaver_ir::EdgeExclusion { field: "reexport_from".into(), values: vec![String::new()] }),
                )?;
                for (sym, ms) in du_lot.into_iter().chain(reexports) {
                    let deja = m.entry(sym).or_default();
                    for mention in ms {
                        let cle = |x: &Mention| (x.from.clone(), x.kind.clone(), x.reexport_from.clone(), format!("{:?}", x.usage.get("line")));
                        if !deja.iter().any(|d| cle(d) == cle(&mention)) {
                            deja.push(mention);
                        }
                    }
                }
                m
            }
        };
        crate::ingest_profile::add("symboles · lire les MENTIONS", t);
        report.mentions_read += mentioners_by_symbol.values().map(Vec::len).sum::<usize>();
        self.resoudre_les_types_differes(&mut mentioners_by_symbol)?;
        // Le parent des définisseurs, pour les noms qu'une mention typée
        // atteint (`n.run()` avec `n: Node` vise le `run` de `Node`).
        // Et le fichier des définisseurs, pour les noms qu'une mention atteint
        // par un import (`use crate::estimate::Rate` vise le `Rate` de
        // `estimate.rs`).
        let a_departager: Vec<String> = uuids
            .iter()
            .filter(|sym| {
                mentioners_by_symbol
                    .get(*sym)
                    .is_some_and(|ms| {
                        ms.iter().any(|m| !m.qualifier_types.is_empty() || !m.import_modules.is_empty() || !m.self_types.is_empty() || m.kind == "HAS_PARENT")
                    })
            })
            .flat_map(|sym| definers_by_symbol.get(sym).cloned().unwrap_or_default())
            // Un nom ambigu : ses définisseurs et ses mentionneurs, pour le départager par le
            // fichier, le dossier et le dépôt (`departager`).
            .chain(uuids.iter().filter(|sym| definers_by_symbol.get(*sym).is_some_and(|d| d.len() > 1)).flat_map(|sym| {
                definers_by_symbol
                    .get(sym)
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .chain(mentioners_by_symbol.get(sym).into_iter().flatten().map(|m| m.from.clone()))
            }))
            // Et les scopes qui réexportent un nom : leur fichier dit d'où
            // part le chemin à suivre.
            .chain(mentioners_by_symbol.values().flatten().filter(|m| !m.reexport_from.is_empty()).map(|m| m.from.clone()))
            // Et tous les définisseurs et mentionneurs du lot : leur fichier dit leur langage, et
            // une résolution ne traverse pas les langages (`meme_langage`).
            .chain(uuids.iter().flat_map(|sym| definers_by_symbol.get(sym).cloned().unwrap_or_default()))
            .chain(uuids.iter().flat_map(|sym| mentioners_by_symbol.get(sym).into_iter().flatten().map(|m| m.from.clone())))
            .collect::<std::collections::BTreeSet<String>>()
            .into_iter()
            .collect();
        let t = std::time::Instant::now();
        let (parents, fichiers, genres, origines, de_trait) = self.parents_et_fichiers(&a_departager)?;
        // The bases of the types that typed mentions read, for a method defined in a base
        // (`newEntry->setOID()`, `setOID` in `CatalogEntry`, the base of `TableCatalogEntry`).
        let depth = inheritance_depth();
        let read_types: std::collections::BTreeSet<String> = mentioners_by_symbol
            .values()
            .flatten()
            .flat_map(|m| m.qualifier_types.iter().map(|t| nom_de_type(t).to_string()))
            .collect();
        let bases = self.base_types_of(&read_types, depth)?;
        let borne = borne_ambigu();
        let familles: HashMap<&str, Option<&'static str>> = fichiers.iter().map(|(u, f)| (u.as_str(), famille_de_langage(f))).collect();
        crate::ingest_profile::add("symboles · parents et fichiers", t);
        // Les #include du C/C++ indexé, lus une fois par lot quand un mentionneur en est.
        let t = std::time::Instant::now();
        let inclusions = if familles.values().any(|f| *f == Some("c++")) { Inclusions::charger(self)? } else { Inclusions::default() };
        report.include_files_read += inclusions.includes.len();
        crate::ingest_profile::add("symboles · includes", t);
        let mut vues: HashMap<String, Option<std::rc::Rc<Vue>>> = HashMap::new();
        // **Les déclarations des définisseurs C/C++ du lot** (la forme exacte, pas 2) : lues une
        // fois, avant la boucle. Les conteneurs (classes, namespaces) par le `parent_name` des
        // définisseurs ; les scopes de fichier, pour les seules fonctions libres qu'aucune vue ne
        // voit déjà par inclusion ou par l'en-tête homonyme.
        let t = std::time::Instant::now();
        let (noms, declarants) = if inclusions.includes.is_empty() {
            (HashMap::new(), Declarants::default())
        } else {
            let cpp = |u: &String| familles.get(u.as_str()).copied().flatten() == Some("c++");
            let noms = self.noms_des_symboles(uuids)?;
            let parent_de = |d: &String| parents.get(d).map_or("", |p| p.as_str());
            let conteneurs: std::collections::BTreeSet<String> = uuids
                .iter()
                .flat_map(|sym| definers_by_symbol.get(sym).into_iter().flatten())
                .filter(|d| cpp(d) && !parent_de(d).is_empty())
                .map(|d| parent_de(d).to_string())
                .collect();
            let mut libres: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
            // Les en-têtes des fermetures du lot : un déclarant hors de toutes ne rend rien visible
            // (relecture de l'arbre principal : la requête se borne par eux dès la base).
            let mut en_tetes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
            for sym in uuids {
                if !definers_by_symbol.get(sym).into_iter().flatten().any(|d| cpp(d)) {
                    continue;
                }
                for m in mentioners_by_symbol.get(sym).into_iter().flatten() {
                    if familles.get(m.from.as_str()).copied().flatten() != Some("c++") {
                        continue;
                    }
                    let Some(f) = fichiers.get(&m.from) else { continue };
                    if let Some(vue) = vues.entry(f.clone()).or_insert_with(|| inclusions.vue(f).map(std::rc::Rc::new)).clone() {
                        en_tetes.extend(vue.fichiers.iter().filter(|x| est_un_en_tete(x)).cloned());
                    }
                }
            }
            for sym in uuids {
                let Some(nom) = noms.get(sym) else { continue };
                let defs: Vec<&String> = definers_by_symbol.get(sym).into_iter().flatten().filter(|d| cpp(d) && parent_de(d).is_empty()).collect();
                if defs.is_empty() {
                    continue;
                }
                for m in mentioners_by_symbol.get(sym).into_iter().flatten() {
                    if familles.get(m.from.as_str()).copied().flatten() != Some("c++") {
                        continue;
                    }
                    let Some(f) = fichiers.get(&m.from) else { continue };
                    let Some(vue) = vues.entry(f.clone()).or_insert_with(|| inclusions.vue(f).map(std::rc::Rc::new)).clone() else { continue };
                    if defs.iter().any(|d| fichiers.get(*d).is_some_and(|fd| vue.visibilite(fd).is_none())) {
                        libres.insert(nom.clone());
                        break;
                    }
                }
            }
            let (declarants, requetes) = Declarants::charger_par(
                self.dialect_arc().as_ref(),
                |q, p| self.conn().execute_with_params(q, p).map_err(|e| CatalogError::DbError(e.to_string())),
                &conteneurs,
                &libres,
                &en_tetes,
            )?;
            report.declarant_queries += requetes.0;
            report.declarant_rows_read += requetes.1;
            // À la montre seulement (la ligne d'un fichier réindexé), le poids des déclarants se dit :
            // jamais à chaque lot d'une indexation entière.
            if crate::ingest_profile::recording() {
                eprintln!(
                    "[montre] déclarants : {} requête(s), {} ligne(s) lue(s), {} en-tête(s) de fermeture, {} conteneur(s), {} fonction(s) libre(s)",
                    requetes.0,
                    requetes.1,
                    en_tetes.len(),
                    conteneurs.len(),
                    libres.len()
                );
            }
            (noms, declarants)
        };
        crate::ingest_profile::add("symboles · déclarants", t);
        let _chrono = crate::ingest_profile::Chrono::new("symboles · choisir et lier");
        for sym in uuids {
            let no_definer: Vec<String> = Vec::new();
            let empty: Vec<Mention> = Vec::new();
            let definers = definers_by_symbol.get(sym).unwrap_or(&no_definer);
            if definers.is_empty() {
                report.still_pending += 1;
                continue;
            }
            if definers.len() > 1 {
                // Plusieurs définisseurs : le type, `self` ou l'import départagent d'abord
                // (`choose_target`), puis le fichier, le dossier et le dépôt (`departager`) ;
                // sinon une arête vers chacun, marquée `ambigu` — la relation douteuse se dit.
                report.ambiguous += 1;
            }
            // Les fichiers qui réexportent ce nom, et le module d'où ils le
            // tiennent.
            let reexports: Vec<(String, String)> = mentioners_by_symbol
                .get(sym)
                .unwrap_or(&empty)
                .iter()
                .filter(|m| !m.reexport_from.is_empty())
                .filter_map(|m| fichiers.get(&m.from).map(|f| (f.clone(), m.reexport_from.clone())))
                .collect();
            for m in mentioners_by_symbol.get(sym).unwrap_or(&empty).iter().cloned() {
                // Une résolution ne traverse pas les langages : les définisseurs d'une autre
                // famille ne sont pas candidats (révisé par c7 sur la mesure du 19 octobre 2026).
                let homonymes = definers.len();
                // La famille se lit une fois par scope (`familles`), et la liste ne se recopie que
                // si le filtre en retire un : le cas courant (un seul langage) ne coûte rien.
                let de_ma_famille = familles.get(m.from.as_str()).copied().flatten();
                let garde = |d: &String| meme_famille(de_ma_famille, familles.get(d.as_str()).copied().flatten());
                let filtres: std::borrow::Cow<[String]> = if definers.iter().all(garde) {
                    std::borrow::Cow::Borrowed(definers.as_slice())
                } else {
                    std::borrow::Cow::Owned(definers.iter().filter(|d| garde(d)).cloned().collect())
                };
                if filtres.is_empty() {
                    report.abstained_cross_language += 1;
                    continue;
                }
                let definers: &[String] = &filtres;
                // **La visibilité par les #include** (C/C++, révisé par c7 le 25 octobre 2026) : un
                // définisseur n'est candidat que si son fichier est dans la fermeture des #include
                // du mentionneur, ou si un en-tête de même nom de base l'est (la définition d'un
                // .cpp que son .h déclare : marquée « entete », mesurée à part). Une classe éclatée en
                // plusieurs .cpp, dont l'en-tête déclarant porte un autre nom de base (transformer.h →
                // transform_ddl.cpp), n'est pas vue : c'est le ticket de la forme exacte,
                // docs/tickets/2026-10-25-une-definition-cpp-se-lie-a-sa-declaration-d-en-tete.md. La
                // règle « une source qui inclut un en-tête de la fermeture est visible » a été mesurée
                // et retirée : l'en-tête commun la rend presque toujours vraie (sur code-lourd, elle
                // rendait 143 des 169 arêtes fausses que le filtre ôtait). Une base sans les includes
                // (nuls) ne filtre rien.
                //
                // **La visibilité ôte des candidats, elle n'en désigne jamais** (mesure du 25 octobre
                // sur code-lourd : recompter les homonymes après le filtre promouvait 6 089 arêtes par
                // le nom, fausses à 80 % selon clangd) : `homonymes` reste le compte d'avant, comme
                // pour la garde de langage.
                let mut par_entete: std::collections::HashSet<String> = std::collections::HashSet::new();
                let mut par_declaration: std::collections::HashSet<String> = std::collections::HashSet::new();
                let nom_du_symbole = noms.get(sym).map_or("", |n| n.as_str());
                let vue = if de_ma_famille == Some("c++") && m.kind != "HAS_PARENT" {
                    fichiers.get(&m.from).and_then(|f| vues.entry(f.clone()).or_insert_with(|| inclusions.vue(f).map(std::rc::Rc::new)).clone())
                } else {
                    None
                };
                let visibles: std::borrow::Cow<[String]> = match &vue {
                    Some(vue) => std::borrow::Cow::Owned(
                        definers
                            .iter()
                            .filter(|d| match fichiers.get(*d).map(|f| vue.visibilite(f)) {
                                Some(Some("entete")) => {
                                    par_entete.insert((*d).clone());
                                    true
                                }
                                Some(Some(_)) => true,
                                Some(None) if declarants.voit(vue, nom_du_symbole, parents.get(*d).map_or("", |p| p.as_str())) => {
                                    par_declaration.insert((*d).clone());
                                    true
                                }
                                Some(None) => false,
                                None => true,
                            })
                            .cloned()
                            .collect(),
                    ),
                    None => std::borrow::Cow::Borrowed(definers),
                };
                if visibles.is_empty() {
                    report.abstained_invisible += 1;
                    continue;
                }
                let definers: &[String] = &visibles;
                let choisi = choose_target(&m, definers, &parents, &fichiers, &genres, &de_trait, &reexports)
                    .or_else(|| choose_inherited(&m, definers, &parents, &origines, &bases, depth));
                let cibles: Vec<(String, Resolution)> = match choisi {
                    // Le filtre des langages ôte des candidats, il n'en désigne pas : un nom que
                    // plusieurs langages définissent, unique dans le sien, ne se résout pas par le
                    // seul nom (sur code-lourd, la moitié de ces arêtes étaient fausses). Un parent
                    // (HAS_PARENT), qui se lit par la portée, garde sa résolution.
                    Some((_, Resolution::Name)) if homonymes > 1 && m.kind != "HAS_PARENT" => {
                        report.abstained_cross_language += 1;
                        continue;
                    }
                    Some(c) => vec![c],
                    None => match departager(&m, definers, &fichiers, &origines, borne) {
                        Choix::Un(d, r) => vec![(d, r)],
                        Choix::Plusieurs(ds) => ds.into_iter().map(|d| (d, Resolution::Ambigu)).collect(),
                        Choix::Trop(_) => {
                            report.abstained_too_many += 1;
                            continue;
                        }
                        Choix::Rien => continue,
                    },
                };
                for (target, resolution) in cibles {
                let tous = lot.is_none_or(|(scopes, _)| scopes.contains(&target));
                // Une arête d'un scope vers lui-même ne vient plus que d'un
                // appel récursif (le nom propre n'entre au rendez-vous que
                // par lui) : elle se pose. Le parcours d'impact s'en garde par
                // son ensemble « déjà vus ».
                if !tous && !lot.is_some_and(|(_, mentionneurs)| mentionneurs.contains(&m.from)) {
                    continue;
                }
                // L'arête est du genre inscrit au rendez-vous. Seul `CONSUMES`
                // a une réciproque déclarée ; `IMPLEMENTS` et `INHERITS_FROM`
                // n'en ont pas, et on n'en invente pas.
                let rel = if RELATIONS.iter().any(|(r, _, _)| *r == m.kind) { m.kind.as_str() } else { "CONSUMES" };
                // L'usage ne voyage que vers une relation qui le porte : une
                // `HAS_PARENT` n'a pas ces colonnes, et l'arête ne se posait pas.
                let mut usage = if USAGE_RELATIONS.contains(&rel) { m.usage.clone() } else { BTreeMap::new() };
                if USAGE_RELATIONS.contains(&rel) {
                    usage.insert("resolution".to_string(), s(resolution.as_str()));
                    if vue.is_some() {
                        let par = if par_declaration.contains(&target) {
                            "declaration"
                        } else if par_entete.contains(&target) {
                            "entete"
                        } else {
                            "inclusion"
                        };
                        usage.insert("visibility".to_string(), s(par));
                    }
                }
                self.link_jusqu_a(rel, RefOrUuid::Uuid(m.from.clone()), RefOrUuid::Uuid(target.clone()), usage.clone(), crate::disponibilite::Disponibilites::AUCUNE)?;
                if rel == "CONSUMES" {
                    self.link_jusqu_a("CONSUMED_BY", RefOrUuid::Uuid(target.clone()), RefOrUuid::Uuid(m.from.clone()), usage, crate::disponibilite::Disponibilites::AUCUNE)?;
                } else if rel == "HAS_PARENT" {
                    self.link_jusqu_a("PARENT_OF", RefOrUuid::Uuid(target.clone()), RefOrUuid::Uuid(m.from.clone()), BTreeMap::new(), crate::disponibilite::Disponibilites::AUCUNE)?;
                }
                if resolution == Resolution::Ambigu {
                    report.ambiguous_edges += 1;
                }
                report.linked_across_batches += 1;
                }
            }
        }
        Ok(())
    }

    /// **Résoudre de nouveau des noms**, toutes leurs arêtes : après le
    /// retrait de scopes, un nom ambigu peut être redevenu unique, et ses
    /// mentionneurs — d'autres fichiers, qu'aucun lot ne repasse — doivent
    /// gagner leur arête. Les synchronisations du code
    /// (`code_sync::reingest_file`, `code_sync::sync_source`) l'appellent
    /// avec les noms des scopes qu'elles viennent de retirer.
    pub fn resoudre_les_symboles(
        &mut self,
        names: &[String],
        exige: crate::disponibilite::Disponibilites,
    ) -> Result<CodeIngestReport, CatalogError> {
        let mut report = CodeIngestReport::default();
        if names.is_empty() {
            return Ok(report);
        }
        let uuids: Vec<String> = names
            .iter()
            .map(|n| self.entity_uuid(SYMBOL, &BTreeMap::from([("name".to_string(), s(n))])))
            .collect::<Result<_, _>>()?;
        self.materialiser_les_symboles(&uuids, None, &mut report)?;
        let linked = self.drain_jusqu_a(exige);
        report.failed += linked.failed;
        Ok(report)
    }

    /// Pour chaque uuid donné, ceux qui le pointent par `rel` — en une seule
    /// requête (`UNWIND`), le même idiome que l'expansion de recherche.
    fn linked_from_many(
        &self,
        rel: &str,
        to_uuids: &[String],
    ) -> Result<std::collections::HashMap<String, Vec<String>>, CatalogError> {
        Ok(self
            .linked_from_many_with_kind(rel, to_uuids, false)?
            .into_iter()
            .map(|(k, v)| (k, v.into_iter().map(|m| m.from).collect()))
            .collect())
    }

    /// Le `parent_name` et le fichier de scopes, par uuid.
    #[allow(clippy::type_complexity)]
    /// Le nom de chaque symbole (`uuids`), lu par le dialecte : la clé des déclarants.
    fn noms_des_symboles(&self, uuids: &[String]) -> Result<HashMap<String, String>, CatalogError> {
        if uuids.is_empty() {
            return Ok(HashMap::new());
        }
        let lire = rag3weaver_ir::Select::by_uuids(SYMBOL, vec![rag3weaver_ir::Column::Node("name".into())]);
        let requete = crate::read_view::ReadCatalog::traduire_select(self, &lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let param = CypherValue::List(uuids.iter().map(|u| CypherValue::String(u.clone())).collect());
        let rows = self
            .conn()
            .execute_with_params(&requete, &[crate::connection::QueryParam::new("uuids", param)])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        Ok(rows
            .rows
            .iter()
            .filter_map(|r| match (r.first(), r.get(1)) {
                (Some(CypherValue::String(u)), Some(CypherValue::String(n))) => Some((u.clone(), n.clone())),
                _ => None,
            })
            .collect())
    }

    fn parents_et_fichiers(
        &self,
        uuids: &[String],
    ) -> Result<
        (
            std::collections::HashMap<String, String>,
            std::collections::HashMap<String, String>,
            std::collections::HashMap<String, String>,
            std::collections::HashMap<String, (String, String)>,
            std::collections::HashSet<String>,
        ),
        CatalogError,
    > {
        let mut parents = std::collections::HashMap::new();
        let mut fichiers = std::collections::HashMap::new();
        let mut genres = std::collections::HashMap::new();
        let mut origines = std::collections::HashMap::new();
        let mut de_trait = std::collections::HashSet::new();
        if uuids.is_empty() {
            return Ok((parents, fichiers, genres, origines, de_trait));
        }
        let param = CypherValue::List(uuids.iter().map(|u| CypherValue::String(u.clone())).collect());
        // Par le dialecte : l'uuid donné en tête, puis les trois champs.
        let lire = rag3weaver_ir::Select::by_uuids(
            SCOPE,
            ["parent_name", "file_path", "scope_type", "source", "repo", "trait_impl"].map(|f| rag3weaver_ir::Column::Node(f.into())).to_vec(),
        );
        let requete = crate::read_view::ReadCatalog::traduire_select(self, &lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let result = self
            .conn()
            .execute_with_params(&requete, &[crate::connection::QueryParam::new("uuids", param)])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        for row in &result.rows {
            let Some(CypherValue::String(u)) = row.first() else { continue };
            if let Some(CypherValue::String(p)) = row.get(1) {
                parents.insert(u.clone(), p.clone());
            }
            if let Some(CypherValue::String(f)) = row.get(2) {
                fichiers.insert(u.clone(), f.clone());
            }
            if let Some(CypherValue::String(g)) = row.get(3) {
                genres.insert(u.clone(), g.clone());
            }
            let texte = |i: usize| match row.get(i) {
                Some(CypherValue::String(x)) => x.clone(),
                _ => String::new(),
            };
            origines.insert(u.clone(), (texte(4), texte(5)));
            if texte(6) == "oui" {
                de_trait.insert(u.clone());
            }
        }
        Ok((parents, fichiers, genres, origines, de_trait))
    }

    /// **Les types différés, résolus** : pour une mention sans type lu qui en
    /// porte un, le type du champ (`FieldOf`) ou du retour (`ReturnOf`) lu
    /// sur les scopes en base, pelé par sa chaîne (`receveur`), devient son
    /// `qualifier_types` — la branche du type lu fait le reste. Une chaîne de
    /// champs (`tableInfo.table`) se suit pas à pas : chaque tour charge les
    /// classes que le tour d'avant a demandées, quatre tours au plus. Un nom
    /// de classe ou de fonction porté par deux scopes aux types différents
    /// ne donne rien : on ne devine pas.
    fn resoudre_les_types_differes(&self, mentions: &mut std::collections::HashMap<String, Vec<Mention>>) -> Result<(), CatalogError> {
        // **Bornée à la source et au dépôt** : une classe homonyme d'une autre
        // source (un instantané, un dépôt distant) ou d'un autre dépôt de la
        // même base ne compte pas — chaque mention se résout avec les types
        // écrits de la source et du dépôt de son scope.
        let froms: Vec<String> = mentions
            .values()
            .flatten()
            .filter(|m| m.qualifier_types.is_empty() && !m.deferred.is_empty())
            .map(|m| m.from.clone())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        if froms.is_empty() {
            return Ok(());
        }
        let param = CypherValue::List(froms.iter().map(|u| CypherValue::String(u.clone())).collect());
        // Par le dialecte : l'uuid donné en tête, puis la source et le dépôt.
        let lire = rag3weaver_ir::Select::by_uuids(SCOPE, ["source", "repo"].map(|f| rag3weaver_ir::Column::Node(f.into())).to_vec());
        let requete = crate::read_view::ReadCatalog::traduire_select(self, &lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let result = self
            .conn()
            .execute_with_params(&requete, &[crate::connection::QueryParam::new("uuids", param)])
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        let texte = |r: &[CypherValue], i: usize| r.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
        let source_de: std::collections::HashMap<String, (String, String)> =
            result.rows.iter().filter_map(|r| Some((r.first()?.as_str()?.to_string(), (texte(r, 1), texte(r, 2))))).collect();
        let sources: std::collections::BTreeSet<(String, String)> = source_de.values().cloned().collect();
        for source in sources {
            self.resoudre_les_types_differes_de(mentions, &source, &source_de)?;
        }
        Ok(())
    }

    /// [`Self::resoudre_les_types_differes`] pour les mentions d'une source.
    fn resoudre_les_types_differes_de(
        &self,
        mentions: &mut std::collections::HashMap<String, Vec<Mention>>,
        source: &(String, String),
        source_de: &std::collections::HashMap<String, (String, String)>,
    ) -> Result<(), CatalogError> {
        use codeparsers::scope_extraction::types::DeferredType as D;
        use std::collections::{BTreeSet, HashMap};
        let debut = std::time::Instant::now();
        let de_la_source = |m: &Mention| source_de.get(&m.from) == Some(source);
        let mut noms: BTreeSet<String> = BTreeSet::new();
        for m in mentions.values().flatten().filter(|m| m.qualifier_types.is_empty() && de_la_source(m)) {
            for d in &m.deferred {
                noms.insert(match d {
                    D::FieldOf { owner, .. } => owner.clone(),
                    D::ReturnOf { function, .. } | D::TemplateReturnOf { function, .. } => function.clone(),
                    // Le premier maillon d'une chaîne sur un type connu : la méthode de ce type.
                    D::OfType { ty, peel } => peel.first().cloned().unwrap_or_else(|| ty.clone()),
                });
            }
        }
        if noms.is_empty() {
            return Ok(());
        }
        // (classe, champ) → type écrit ; fonction → (retour écrit, parent).
        // `None` : deux déclarations qui ne s'accordent pas.
        let mut champs: HashMap<(String, String), Option<String>> = HashMap::new();
        let mut retours: HashMap<String, Option<(String, String)>> = HashMap::new();
        // Every definition of a function, with its file: (written return, parent, file). When `retours` has
        // no single answer, the module the mention's file imports the function from picks one.
        let mut par_fichier: HashMap<String, Vec<(String, String, String)>> = HashMap::new();
        // Gabarit → (retour écrit, paramètres) : sans le parent, puisque la
        // même méthode gabarit (`constCast`) est déclarée par plusieurs classes.
        let mut gabarits: HashMap<String, Option<(String, Vec<String>)>> = HashMap::new();
        // (type, méthode) → retour écrit : les maillons d'une chaîne de méthodes du projet.
        let mut methodes: HashMap<(String, String), Option<String>> = HashMap::new();
        let mut charges: BTreeSet<String> = BTreeSet::new();
        type Lecteur<'a> = &'a dyn Fn(&str, &str) -> Option<String>;
        let nom_du_type = |ecrit: &str, peel: &[String], champ: Lecteur, retour: Lecteur| -> Option<String> {
            if peel.is_empty() {
                codeparsers::scope_extraction::usage::base_type_name(ecrit)
            } else {
                codeparsers::scope_extraction::receveur::peel_complet(ecrit, peel, champ, retour).and_then(|t| codeparsers::scope_extraction::receveur::type_name(&t))
            }
        };
        type Gabarits = HashMap<String, Option<(String, Vec<String>)>>;
        type ParFichier = HashMap<String, Vec<(String, String, String)>>;
        let resoudre = |d: &D, champs: &HashMap<(String, String), Option<String>>, retours: &HashMap<String, Option<(String, String)>>, par_fichier: &ParFichier, gabarits: &Gabarits, champ: Lecteur, retour: Lecteur| -> Option<String> {
            match d {
                D::TemplateReturnOf { function, args, peel, .. } => gabarits.get(function).cloned().flatten().and_then(|(t, params)| {
                    nom_du_type(&codeparsers::scope_extraction::usage::substitute_template(&t, &params, args), peel, champ, retour)
                }),
                D::FieldOf { owner, field, peel } => champs.get(&(owner.clone(), field.clone())).cloned().flatten().and_then(|t| nom_du_type(&t, peel, champ, retour)),
                D::ReturnOf { function, unwrap, peel, module } => retours.get(function).cloned().flatten().or_else(|| {
                    // Defined several times with different returns: the one in the file the import designates.
                    let module = module.as_deref()?;
                    let mut lus: Vec<(String, String)> = par_fichier
                        .get(function)?
                        .iter()
                        .filter(|(_, _, f)| module_designe_fichier(module, f))
                        .map(|(t, p, _)| (t.clone(), p.clone()))
                        .collect();
                    lus.sort();
                    lus.dedup();
                    match lus.as_slice() {
                        [un] => Some(un.clone()),
                        _ => None,
                    }
                }).and_then(|(t, parent)| {
                    // `f()?` : le `Result` ou l'`Option` se déballe d'abord.
                    let chaine: Vec<String> = unwrap.then(|| "?".to_string()).into_iter().chain(peel.iter().cloned()).collect();
                    let lu = nom_du_type(&t, &chaine, champ, retour)?;
                    if lu == "Self" { Some(parent).filter(|p| !p.is_empty()) } else { Some(lu) }
                }),
                // Un type connu (`self`, un paramètre typé, `Type::f(…)`), puis sa chaîne.
                D::OfType { ty, peel } => nom_du_type(ty, peel, champ, retour),
            }
        };
        let mut tours = 0;
        loop {
            let a_charger: Vec<String> = noms.difference(&charges).cloned().collect();
            if a_charger.is_empty() || tours == 4 {
                break;
            }
            tours += 1;
            self.charger_les_types_ecrits(&a_charger, source, &mut champs, &mut retours, &mut par_fichier, &mut gabarits, &mut methodes)?;
            charges.extend(a_charger);
            // Les classes qu'un pas de champ demande, et les méthodes qu'un
            // maillon de chaîne demande, pas encore chargées.
            let demandes = std::cell::RefCell::new(BTreeSet::new());
            let champ = |classe: &str, f: &str| -> Option<String> {
                if !charges.contains(classe) {
                    demandes.borrow_mut().insert(classe.to_string());
                }
                champs.get(&(classe.to_string(), f.to_string())).cloned().flatten()
            };
            let retour = |classe: &str, m: &str| -> Option<String> {
                if !charges.contains(m) {
                    demandes.borrow_mut().insert(m.to_string());
                }
                methodes.get(&(classe.to_string(), m.to_string())).cloned().flatten()
            };
            for m in mentions.values().flatten().filter(|m| m.qualifier_types.is_empty() && de_la_source(m)) {
                for d in &m.deferred {
                    let _ = resoudre(d, &champs, &retours, &par_fichier, &gabarits, &champ, &retour);
                }
            }
            noms.extend(demandes.into_inner());
        }
        let champ = |classe: &str, f: &str| champs.get(&(classe.to_string(), f.to_string())).cloned().flatten();
        let retour = |classe: &str, m: &str| methodes.get(&(classe.to_string(), m.to_string())).cloned().flatten();
        for m in mentions.values_mut().flatten().filter(|m| m.qualifier_types.is_empty() && !m.deferred.is_empty() && de_la_source(m)) {
            let lus: Option<Vec<String>> = m.deferred.iter().map(|d| resoudre(d, &champs, &retours, &par_fichier, &gabarits, &champ, &retour)).collect();
            if let Some(mut v) = lus {
                v.sort();
                v.dedup();
                m.qualifier_types = v;
            }
        }
        crate::ingest_profile::add("symboles · types différés", debut);
        if crate::ingest_profile::enabled() {
            eprintln!("[ingest-profile] {:>6} ms  types différés ({} noms, {tours} tours)", debut.elapsed().as_millis(), charges.len());
        }
        Ok(())
    }

    /// Les champs typés et les types de retour des scopes de ces noms, versés
    /// dans les tables de [`Self::resoudre_les_types_differes`].
    fn charger_les_types_ecrits(
        &self,
        noms: &[String],
        source: &(String, String),
        champs: &mut std::collections::HashMap<(String, String), Option<String>>,
        retours: &mut std::collections::HashMap<String, Option<(String, String)>>,
        par_fichier: &mut std::collections::HashMap<String, Vec<(String, String, String)>>,
        gabarits: &mut std::collections::HashMap<String, Option<(String, Vec<String>)>>,
        methodes: &mut std::collections::HashMap<(String, String), Option<String>>,
    ) -> Result<(), CatalogError> {
        let param = CypherValue::List(noms.iter().map(|n| CypherValue::String(n.clone())).collect());
        // Par le dialecte : les scopes dont le nom est dans la liste, de cette
        // source et de ce dépôt ; le nom en tête, comme avant.
        use rag3weaver_ir::{Column, Predicate};
        let filtre = Predicate::AllOf(vec![
            Predicate::In { field: "name".into(), param: "noms".into() },
            Predicate::Equals { field: "source".into(), param: "source".into() },
            Predicate::Equals { field: "repo".into(), param: "repo".into() },
        ]);
        let lire = rag3weaver_ir::Select::filtered(
            SCOPE,
            filtre,
            ["name", "field_types", "return_type", "parent_name", "template_params", "file_path"].map(|f| Column::Node(f.into())).to_vec(),
        );
        let requete = crate::read_view::ReadCatalog::traduire_select(self, &lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let result = self
            .conn()
            .execute_with_params(
                &requete,
                &[
                    crate::connection::QueryParam::new("noms", param),
                    crate::connection::QueryParam::new("source", CypherValue::String(source.0.clone())),
                    crate::connection::QueryParam::new("repo", CypherValue::String(source.1.clone())),
                ],
            )
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        for row in &result.rows {
            let texte = |i: usize| row.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
            let nom = texte(0);
            if let Ok(serde_json::Value::Array(liste)) = serde_json::from_str::<serde_json::Value>(&texte(1)) {
                for c in liste {
                    let (Some(f), Some(t)) = (c.get("name").and_then(|v| v.as_str()), c.get("type").and_then(|v| v.as_str())) else { continue };
                    champs
                        .entry((nom.clone(), f.to_string()))
                        .and_modify(|v| {
                            if v.as_deref() != Some(t) {
                                *v = None;
                            }
                        })
                        .or_insert_with(|| Some(t.to_string()));
                }
            }
            let retour = texte(2);
            // Une base indexée avant `template_params` reçoit la colonne à
            // l'ouverture (l'enregistrement de l'entité l'ajoute), vide : ses
            // fonctions gabarits ne se résolvent qu'une fois leur fichier
            // réindexé — un `index` complet le règle, sans rien casser avant.
            let params: Vec<String> = texte(4).split(',').map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect();
            if !retour.trim().is_empty() && !params.is_empty() {
                let g = (retour.clone(), params.clone());
                gabarits
                    .entry(nom.clone())
                    .and_modify(|o| {
                        if o.as_ref() != Some(&g) {
                            *o = None;
                        }
                    })
                    .or_insert(Some(g));
            }
            if !retour.trim().is_empty() {
                // Par type : `Ctx::cancellation`, distinct d'un homonyme d'un autre type. Un retour
                // qui nomme un paramètre de gabarit de la méthode (`-> Result<R, _>`) ne dit rien.
                let generique = codeparsers::scope_extraction::receveur::nomme_un_parametre(&retour, &params);
                if let Some(parent) = codeparsers::scope_extraction::usage::base_type_name(&texte(3)).filter(|_| !generique) {
                    methodes
                        .entry((parent, nom.clone()))
                        .and_modify(|o| {
                            if o.as_deref() != Some(retour.as_str()) {
                                *o = None;
                            }
                        })
                        .or_insert_with(|| Some(retour.clone()));
                }
                par_fichier.entry(nom.clone()).or_default().push((retour.clone(), texte(3), texte(5)));
                let v = (retour, texte(3));
                retours
                    .entry(nom)
                    .and_modify(|o| {
                        if o.as_ref() != Some(&v) {
                            *o = None;
                        }
                    })
                    .or_insert(Some(v));
            }
        }
        Ok(())
    }

    /// Comme [`Self::linked_from_many`], mais rend aussi la propriété `kind`
    /// et l'usage (`usage`, `usages`, `line`)
    /// de l'arête quand `with_kind` — le genre inscrit au rendez-vous.
    fn linked_from_many_with_kind(
        &self,
        rel: &str,
        to_uuids: &[String],
        with_kind: bool,
    ) -> Result<std::collections::HashMap<String, Vec<Mention>>, CatalogError> {
        self.linked_from_many_where(rel, to_uuids, with_kind, None, None)
    }

    /// La même lecture, restreinte : aux mentionneurs `de` (des uuids de
    /// scopes), ou aux arêtes qu'une exclusion ne retire pas.
    fn linked_from_many_where(
        &self,
        rel: &str,
        to_uuids: &[String],
        with_kind: bool,
        de: Option<&std::collections::HashSet<String>>,
        exclure: Option<rag3weaver_ir::EdgeExclusion>,
    ) -> Result<std::collections::HashMap<String, Vec<Mention>>, CatalogError> {
        let mut out: std::collections::HashMap<String, Vec<Mention>> = std::collections::HashMap::new();
        if to_uuids.is_empty() || de.is_some_and(|d| d.is_empty()) {
            return Ok(out);
        }
        // Étiqueté au départ : sans `:Symbol`, le moteur cherchait le nœud
        // dans toutes les tables, à chaque symbole de chaque lot. L'arrivée
        // est de table quelconque. Le saut est dit par le dialecte.
        let mut saut = rag3weaver_ir::Hop::untyped(rel, rag3weaver_ir::Direction::Incoming);
        saut.start = Some(SYMBOL.to_string());
        // **L'arrivée est un `Scope`** (DEFINES et MENTIONS n'arrivent que de lui), nommée : le saut se
        // borne alors aux lignes visibles (`Visibilite::borner_hop`). Sans elle, une ligne fermée qui
        // garde son DEFINES (son histoire) comptait comme un second définisseur, et le nom passait pour
        // ambigu (témoin 17 : la ligne neuve de `a` n'appelait plus `f`).
        saut.end = Some(SCOPE.to_string());
        if with_kind {
            saut.returns.extend(
                ["kind", "usage", "usages", "line", "qualifier_types", "import_modules", "self_types", "deferred", "untyped_receiver", "reexport_from"].map(|f| rag3weaver_ir::Column::Edge(f.into())),
            );
        }
        let mut params = vec![crate::connection::QueryParam::new(
            "uuids",
            CypherValue::List(to_uuids.iter().map(|u| CypherValue::String(u.clone())).collect()),
        )];
        if let Some(de) = de {
            saut.filter = Some(rag3weaver_ir::Predicate::In { field: "_uuid".into(), param: "de".into() });
            params.push(crate::connection::QueryParam::new("de", CypherValue::List(de.iter().map(|u| CypherValue::String(u.clone())).collect())));
        }
        saut.exclude = exclure;
        let cypher = crate::read_view::ReadCatalog::traduire_hop(self, &saut).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let result = self
            .conn()
            .execute_with_params(&cypher, &params)
            .map_err(|e| CatalogError::DbError(e.to_string()))?;
        for row in &result.rows {
            if let (Some(CypherValue::String(to)), Some(CypherValue::String(from))) = (row.first(), row.get(1)) {
                let kind = row.get(2).and_then(|v| v.as_str()).unwrap_or("CONSUMES").to_string();
                // L'usage du rendez-vous, que l'arête matérialisée recopie ;
                // vide pour un rendez-vous posé avant qu'il existe.
                let mut usage = BTreeMap::new();
                if let Some(u) = row.get(3).and_then(|v| v.as_str()) {
                    usage.insert("usage".to_string(), s(u));
                    usage.insert("usages".to_string(), row.get(4).cloned().unwrap_or(CypherValue::Null));
                    usage.insert("line".to_string(), row.get(5).cloned().unwrap_or(CypherValue::Null));
                }
                let types: Vec<String> = row
                    .get(6)
                    .and_then(|v| v.as_str())
                    .map(|t| t.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
                    .unwrap_or_default();
                let liste = |i: usize| -> Vec<String> {
                    row.get(i)
                        .and_then(|v| v.as_str())
                        .map(|t| t.split(',').filter(|x| !x.is_empty()).map(String::from).collect())
                        .unwrap_or_default()
                };
                let import_modules = liste(7);
                let self_types = liste(8);
                let deferred: Vec<codeparsers::scope_extraction::types::DeferredType> =
                    row.get(9).and_then(|v| v.as_str()).filter(|t| !t.is_empty()).and_then(|t| serde_json::from_str(t).ok()).unwrap_or_default();
                let untyped = row.get(10).and_then(|v| v.as_str()) == Some("oui");
                let reexport_from = row.get(11).and_then(|v| v.as_str()).unwrap_or("").to_string();
                out.entry(to.clone())
                    .or_default()
                    .push(Mention { from: from.clone(), kind, usage, qualifier_types: types, import_modules, self_types, deferred, untyped, reexport_from });
            }
        }
        Ok(out)
    }
}

/// Les genres de scope qui peuvent être le parent d'une définition faite
/// ailleurs.
/// Un graphe et un backend (`code_gabarits`) contiennent leurs nœuds et leurs outils.
const GENRES_CONTENEURS: [&str; 7] = ["class", "interface", "namespace", "module", "enum", "graphe", "backend"];

/// Racine du chemin de cette mention vérifiée dans sa ligne originale.
/// Aucun repli vers un homonyme du contexte ; position/chemin indéterminable laisse la règle antérieure.
fn reference_path_root<'a>(line: &'a str, column: usize, identifier: &str) -> Option<&'a str> {
    let suffix = line.get(column..)?.strip_prefix(identifier)?;
    if identifier.is_empty() || suffix.starts_with(|c: char| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let mut prefix = line.get(..column)?;
    let mut root = None;
    loop {
        prefix = prefix.trim_end();
        let Some(path) = prefix.strip_suffix("::") else { return root; };
        prefix = path.trim_end();
        // Un préfixe absolu `::std` ne nomme pas un segment vide.
        if prefix.is_empty() {
            return root;
        }
        let start = prefix.char_indices().rev()
            .find(|(_, c)| !(c.is_alphanumeric() || *c == '_'))
            .map(|(index, c)| index + c.len_utf8()).unwrap_or(0);
        let segment = prefix.get(start..)?;
        if !segment.starts_with(|c: char| c.is_alphabetic() || c == '_') {
            return None;
        }
        root = Some(segment);
        prefix = prefix.get(..start)?;
    }
}

#[cfg(test)]
mod reference_path_tests {
    use super::reference_path_root;

    #[test]
    fn reference_paths_use_raw_utf8_columns_and_exact_identifier_boundaries() {
        let line = "    /* é */ std::env::var(\"HOME\"); var(\"X\");";
        let first = line.find("var").unwrap();
        let second = line.rfind("var").unwrap();
        assert_eq!(reference_path_root(line, first, "var"), Some("std"));
        assert_eq!(reference_path_root(line, second, "var"), None);
        assert_eq!(reference_path_root(line, line.find('é').unwrap() + 1, "var"), None);
        let spaced = "::std :: env :: var()";
        assert_eq!(reference_path_root(spaced, spaced.find("var").unwrap(), "var"), Some("std"));
        let distinct = "std::collections::HashMap";
        assert_eq!(reference_path_root(distinct, distinct.find("collections").unwrap(), "collect"), None);
        let generic = "std::fmt::Formatter";
        assert_eq!(reference_path_root(generic, generic.find("Formatter").unwrap(), "F"), None);
    }
}

/// Les champs typés d'un scope, en JSON `[{name, type}]` (le type tel
/// qu'écrit, génériques compris) ; vide s'il n'en a pas.
fn field_types_of(s: &codeparsers::scope_extraction::types::ScopeInfo) -> String {
    use codeparsers::scope_extraction::types::ClassMemberInfoMemberType as M;
    let liste: Vec<serde_json::Value> = s
        .members
        .iter()
        .flatten()
        .filter(|m| m.member_type == M::Property)
        .filter_map(|m| m.r#type.as_deref().map(str::trim).filter(|t| !t.is_empty()).map(|t| serde_json::json!({ "name": m.name, "type": t })))
        .collect();
    if liste.is_empty() {
        String::new()
    } else {
        serde_json::Value::Array(liste).to_string()
    }
}

/// Les méthodes et fonctions qu'un scope déclare, en JSON
/// `[{name, line, signature, kind}]` ; vide s'il n'en déclare aucune.
fn declarations_of(s: &codeparsers::scope_extraction::types::ScopeInfo) -> String {
    use codeparsers::scope_extraction::types::ClassMemberInfoMemberType as M;
    let liste: Vec<serde_json::Value> = s
        .members
        .iter()
        .flatten()
        .filter_map(|m| {
            let kind = match m.member_type {
                M::Method => "method",
                M::Function => "function",
                _ => return None,
            };
            Some(serde_json::json!({ "name": m.name, "line": m.line, "signature": m.signature.clone().unwrap_or_default(), "kind": kind }))
        })
        .collect();
    if liste.is_empty() {
        String::new()
    } else {
        serde_json::Value::Array(liste).to_string()
    }
}

/// Le nom d'un type sans ses paramètres : l'`impl<'a> Wrap<'a>` a pour
/// parent `Wrap<'a>`, la variable qui l'appelle est lue `Wrap`.
fn nom_de_type(t: &str) -> &str {
    t.split('<').next().unwrap_or(t).trim()
}

/// Un rendez-vous relu : qui mentionne, le genre d'arête inscrit, l'usage à
/// recopier, et les types par lesquels le nom est atteint.
#[derive(Debug, Clone)]
struct Mention {
    from: String,
    kind: String,
    usage: BTreeMap<String, CypherValue>,
    qualifier_types: Vec<String>,
    /// Les modules d'où le mentionneur importe le nom.
    import_modules: Vec<String>,
    /// Le type englobant, quand le mentionneur atteint le nom par `self`.
    self_types: Vec<String>,
    /// Les types à lire ailleurs (champ, retour), résolus à la
    /// matérialisation en `qualifier_types`.
    deferred: Vec<codeparsers::scope_extraction::types::DeferredType>,
    /// Un appel sur un receveur local non typé : sans type lu (même
    /// différé), aucune arête — jamais le repli par le seul nom.
    untyped: bool,
    /// Le module source quand le mentionneur réexporte le nom (`pub use`) ;
    /// vide sinon.
    reexport_from: String,
}

/// **Comment une arête du rendez-vous a été résolue** : la marque qu'elle
/// portera, pour qu'un consommateur sache taire ou signaler une arête
/// devinée. `File` est la marque des relations de l'analyseur, résolues dans
/// le fichier ; elles ne passent pas par le rendez-vous.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Resolution {
    /// Relation de l'analyseur, dans le fichier.
    File,
    /// Le type lu (`x: T`, champ, retour) a choisi la cible.
    Type,
    /// Un import du mentionneur désigne le fichier de la cible.
    Import,
    /// Seul définisseur du nom, rien d'autre ne le confirme.
    Name,
    /// **Plusieurs définisseurs que rien ne départage** : l'arête est posée vers chacun, et le
    /// dit. « Une relation douteuse se dit, elle ne se tait pas » (tranché par l'orchestration
    /// le 18 octobre 2026, à relire par Lucie) : elle remplace « une relation manquante vaut
    /// mieux qu'une relation fausse », qui laissait tomber l'arête en silence.
    Ambigu,
    /// **Liaison de module externe** : l'import ne se résout pas, la mention va à la zone de sa
    /// ligne d'import (JS/TS, 8 novembre 2026). Sûre, mais ce n'est pas la définition.
    Liaison,
}

/// Clé méta : le compte des arêtes ambiguës de la base, recompté en fin
/// d'indexation ; l'état de l'index le dit sans recompter.
pub const AMBIGUOUS_EDGES_KEY: &str = "ambiguous_edges";
/// Clé méta : les manifestes du dépôt lus à la dernière synchronisation (`manifestes::Manifestes`, JSON).
pub const MANIFESTS_KEY: &str = "manifests_read";

impl Catalog {
    /// **Les arêtes ambiguës de la base**, recomptées par relation d'usage
    /// (`resolution = ambigu`) : une synchronisation n'en voit que le delta,
    /// la base les a toutes. `CONSUMED_BY` double `CONSUMES`, elle ne compte
    /// pas. Une base sans le schéma du code rend 0.
    pub fn compter_les_aretes_ambigues(&self) -> usize {
        use rag3weaver_ir::{Count, Predicate};
        let marque = [crate::connection::QueryParam::new("marque", CypherValue::String(Resolution::Ambigu.as_str().to_string()))];
        USAGE_RELATIONS
            .iter()
            .filter(|r| **r != "CONSUMED_BY")
            .filter(|r| self.get_relation_def(r).and_then(|d| d.properties.as_ref()).is_some_and(|p| p.contains_key("resolution")))
            .filter_map(|r| {
                let compte = Count::EdgesMatching { relation: r.to_string(), filter: Predicate::Equals { field: "resolution".into(), param: "marque".into() } };
                let q = crate::read_view::ReadCatalog::traduire_count(self, &compte).ok()?;
                let rows = self.execute_read_with_params(&q, &marque).ok()?;
                rows.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64())
            })
            .map(|n| n.max(0) as usize)
            .sum()
    }

    /// Noter le compte des arêtes ambiguës (fin d'indexation).
    pub fn note_aretes_ambigues(&self, n: usize) -> Result<(), CatalogError> {
        self.persist_meta_key(AMBIGUOUS_EDGES_KEY, &n.to_string())
    }

    /// Le dernier compte noté des arêtes ambiguës (0 sans note).
    pub fn aretes_ambigues_notees(&self) -> usize {
        self.read_meta_key(AMBIGUOUS_EDGES_KEY).ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(0)
    }

    /// Noter les manifestes lus à la synchronisation (leurs chemins, leurs dépendances, les paquets du
    /// dépôt) : la réindexation d'un fichier les relit d'ici, et l'état d'index dit les chemins.
    pub fn note_manifestes(&self, m: &crate::manifestes::Manifestes) -> Result<(), CatalogError> {
        self.persist_meta_key(MANIFESTS_KEY, &serde_json::to_string(m).unwrap_or_default())
    }

    /// Les derniers manifestes notés (`None` avant la première synchronisation qui les lit).
    pub fn manifestes_notes(&self) -> Option<crate::manifestes::Manifestes> {
        self.read_meta_key(MANIFESTS_KEY).ok().flatten().and_then(|v| serde_json::from_str(&v).ok())
    }
}

impl Resolution {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Resolution::File => "fichier",
            Resolution::Type => "type",
            Resolution::Import => "import",
            Resolution::Name => "nom",
            Resolution::Ambigu => "ambigu",
            Resolution::Liaison => "liaison",
        }
    }
}

/// **La cible d'une mention, et comment elle a été choisie** ; `None` quand
/// on s'abstient. Une relation manquante vaut mieux qu'une relation fausse.
///
/// - Le parent d'une définition faite ailleurs (`HAS_PARENT`) : seul un
///   conteneur peut l'être (pas le constructeur `Foo` de la classe `Foo`) ;
///   s'il y en a plusieurs, l'import les départage.
/// - Un type lu choisit, et il est seul juge : un définisseur d'un autre type
///   n'est pas la cible, même s'il est le seul.
/// - Un seul définisseur : lui — marqué `Import` si un import du mentionneur
///   désigne son fichier, `Name` sinon.
/// - Plusieurs, et un import : le définisseur du fichier de ce module, s'il
///   est seul.
/// Le langage du fichier a-t-il un `this` implicite (un appel nu dans une
/// méthode peut viser une méthode de la classe) ?
fn this_implicite(fichier: &str) -> bool {
    let ext = fichier.rsplit('.').next().unwrap_or("");
    matches!(ext, "cpp" | "cc" | "cxx" | "c++" | "h" | "hh" | "hpp" | "hxx" | "cs" | "java")
}

/// **How far up the bases a typed call looks** for its method (`RAG3WEAVER_INHERITANCE_DEPTH`, 16 November
/// 2026): a level is one `extends` / `: public` step. 0 turns the search off.
fn inheritance_depth() -> usize {
    std::env::var("RAG3WEAVER_INHERITANCE_DEPTH").ok().and_then(|v| v.parse().ok()).unwrap_or(DEFAULT_INHERITANCE_DEPTH)
}

/// The default of [`inheritance_depth`], measured on the frozen tree (ticket of the header definition).
const DEFAULT_INHERITANCE_DEPTH: usize = 4;

/// (source, repo, class) → its bases as written. Loaded by levels from the read types, `depth` levels.
type Bases = HashMap<(String, String, String), Vec<String>>;

impl Catalog {
    /// **The bases of the read types**, level by level, by their `base_types`: one query per level, a
    /// class read with its source and repo (a homonymous class of another source does not lend its bases).
    fn base_types_of(&self, names: &std::collections::BTreeSet<String>, depth: usize) -> Result<Bases, CatalogError> {
        use rag3weaver_ir::{Column, Predicate, Select};
        let mut out: Bases = HashMap::new();
        let mut loaded: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let mut next: std::collections::BTreeSet<String> = names.clone();
        for _ in 0..depth {
            let level: Vec<String> = next.difference(&loaded).cloned().collect();
            if level.is_empty() {
                break;
            }
            loaded.extend(level.iter().cloned());
            next.clear();
            let read = Select::filtered(
                SCOPE,
                Predicate::In { field: "name".into(), param: "names".into() },
                ["name", "base_types", "source", "repo"].map(|f| Column::Node(f.into())).to_vec(),
            );
            let query = crate::read_view::ReadCatalog::traduire_select(self, &read).map_err(|e| CatalogError::DbError(e.to_string()))?;
            let param = CypherValue::List(level.iter().map(|n| CypherValue::String(n.clone())).collect());
            let rows = self
                .conn()
                .execute_with_params(&query, &[crate::connection::QueryParam::new("names", param)])
                .map_err(|e| CatalogError::DbError(e.to_string()))?;
            for r in &rows.rows {
                let text = |i: usize| r.get(i).and_then(|v| v.as_str()).unwrap_or("").to_string();
                let written = text(1);
                if written.is_empty() {
                    continue;
                }
                let list: Vec<String> = written.split(',').map(str::trim).filter(|b| !b.is_empty()).map(String::from).collect();
                next.extend(list.iter().cloned());
                let entry = out.entry((text(2), text(3), text(0))).or_default();
                for b in list {
                    if !entry.contains(&b) {
                        entry.push(b);
                    }
                }
            }
        }
        Ok(out)
    }
}

/// **A typed call whose method is defined in a base** (16 November 2026): when no definer has the read
/// type for parent, the bases of that type are searched, nearest level first, within the definer's source
/// and repo. One definer at the nearest level that has any: the target, by type. Two (a diamond, or a
/// redefinition along two branches): abstain — we do not guess.
fn choose_inherited(
    m: &Mention,
    definers: &[String],
    parents: &HashMap<String, String>,
    origins: &HashMap<String, (String, String)>,
    bases: &Bases,
    depth: usize,
) -> Option<(String, Resolution)> {
    if m.qualifier_types.is_empty() || m.kind == "HAS_PARENT" || depth == 0 {
        return None;
    }
    let mut seen: std::collections::BTreeSet<String> = m.qualifier_types.iter().map(|t| nom_de_type(t).to_string()).collect();
    let mut level: Vec<String> = seen.iter().cloned().collect();
    for _ in 0..depth {
        let found: Vec<&String> = definers
            .iter()
            .filter(|d| {
                let Some((source, repo)) = origins.get(*d) else { return false };
                let Some(parent) = parents.get(*d) else { return false };
                level.iter().any(|t| {
                    bases.get(&(source.clone(), repo.clone(), t.clone())).is_some_and(|bs| bs.iter().any(|b| nom_de_type(b) == nom_de_type(parent)))
                })
            })
            .collect();
        match found.as_slice() {
            [one] => return Some(((*one).clone(), Resolution::Type)),
            [] => {}
            _ => return None,
        }
        let mut up: Vec<String> = Vec::new();
        for ((_, _, class), bs) in bases.iter() {
            if level.contains(class) {
                for b in bs {
                    if seen.insert(nom_de_type(b).to_string()) {
                        up.push(nom_de_type(b).to_string());
                    }
                }
            }
        }
        if up.is_empty() {
            return None;
        }
        level = up;
    }
    None
}

fn choose_target(
    m: &Mention,
    definers: &[String],
    parents: &HashMap<String, String>,
    fichiers: &HashMap<String, String>,
    genres: &HashMap<String, String>,
    de_trait: &std::collections::HashSet<String>,
    reexports: &[(String, String)],
) -> Option<(String, Resolution)> {

    // Le définisseur qu'un import atteint au travers des réexportations du
    // fichier qu'il désigne (`crate::dataflow` → dataflow/mod.rs → `pub use
    // runtime::X` → dataflow/runtime.rs) : il vaut un import direct.
    let via_reexport = par_reexportation(&m.import_modules, definers, fichiers, reexports);
    let par_import = |d: &String| {
        fichiers.get(d).is_some_and(|f| m.import_modules.iter().any(|mo| module_designe_fichier(mo, f))) || via_reexport.as_ref() == Some(d)
    };
    let seul_ou_import = |d: &String| (d.clone(), if par_import(d) { Resolution::Import } else { Resolution::Name });
    if m.kind == "HAS_PARENT" {
        let conteneurs: Vec<&String> = definers
            .iter()
            .filter(|d| genres.get(*d).is_some_and(|g| GENRES_CONTENEURS.contains(&g.as_str())))
            .collect();
        if conteneurs.len() > 1 && !m.import_modules.is_empty() {
            let choisis: Vec<&String> = conteneurs.into_iter().filter(|d| par_import(d)).collect();
            return match choisis.as_slice() {
                [un] => Some(((*un).clone(), Resolution::Import)),
                _ => None,
            };
        }
        return match conteneurs.as_slice() {
            [un] => Some(seul_ou_import(un)),
            _ => None,
        };
    }
    // Un receveur local non typé, dont aucun type ne s'est lu : visible au
    // rendez-vous, jamais relié par le seul nom.
    if m.untyped && m.qualifier_types.is_empty() {
        return None;
    }
    if !m.qualifier_types.is_empty() {
        let du_type: Vec<&String> = definers
            .iter()
            .filter(|d| parents.get(*d).is_some_and(|p| m.qualifier_types.iter().any(|t| nom_de_type(t) == nom_de_type(p))))
            .collect();
        let du_type = propre_d_abord(du_type, de_trait);
        return match du_type.as_slice() {
            [un] => Some(((*un).clone(), Resolution::Type)),
            _ => None,
        };
    }
    // Par `self` : le définisseur du type englobant, s'il est seul. Sinon la
    // suite — une méthode héritée (défaut d'un trait, classe de base) n'est
    // pas définie dans le type, et ne se perd pas pour autant.
    if !m.self_types.is_empty() {
        let du_type: Vec<&String> = definers
            .iter()
            .filter(|d| parents.get(*d).is_some_and(|p| m.self_types.iter().any(|t| nom_de_type(t) == nom_de_type(p))))
            .collect();
        let du_type = propre_d_abord(du_type, de_trait);
        if let [un] = du_type.as_slice() {
            return Some(((*un).clone(), Resolution::Type));
        }
    }
    if let [un] = definers {
        return Some(seul_ou_import(un));
    }
    if !m.import_modules.is_empty() {
        let du_module: Vec<&String> = definers.iter().filter(|d| par_import(d)).collect();
        return match du_module.as_slice() {
            [un] => Some(((*un).clone(), Resolution::Import)),
            _ => None,
        };
    }
    None
}

/// **La méthode propre passe avant celle d'un trait** : à nom et type égaux (`Catalog::get` et le
/// `get` de `impl ReadCatalog for Catalog`), un appel par la méthode vise la méthode propre du type,
/// comme Rust le résout. Le définisseur d'un `impl Trait for Type` (codeparsers `trait_impl`) ne se
/// retient que s'il est seul.
fn propre_d_abord<'a>(v: Vec<&'a String>, de_trait: &std::collections::HashSet<String>) -> Vec<&'a String> {
    if v.len() > 1 {
        let propres: Vec<&'a String> = v.iter().copied().filter(|d| !de_trait.contains(*d)).collect();
        if !propres.is_empty() {
            return propres;
        }
    }
    v
}

/// Ce que le départage d'un nom ambigu rend.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Choix {
    /// Un définisseur, et comment.
    Un(String, Resolution),
    /// Plusieurs, que rien ne départage : une arête vers chacun, marquée `Ambigu`.
    Plusieurs(Vec<String>),
    /// Plus de candidats que la borne : on s'abstient, et on le compte.
    Trop(usize),
    /// Rien : la mention vise ailleurs (un import qui ne désigne aucun d'eux).
    Rien,
}

/// **La borne des candidats d'un nom ambigu** (`RAG3WEAVER_AMBIGU_MAX`, 8 par défaut) : au-delà,
/// on s'abstient et on compte, plutôt que de poser une arête vers chacun.
/// Par défaut 1 : au-delà d'un candidat, l'abstention, comptée. Sur code-lourd, la borne 8
/// posait 209 290 arêtes « ambigu » (CONSUMES ×2,6), vers `result`, `i`, `len`, `clone`, des
/// variables : du bruit, pas un doute (révisé par c7 sur cette mesure, 19 octobre 2026).
fn borne_ambigu() -> usize {
    std::env::var("RAG3WEAVER_AMBIGU_MAX").ok().and_then(|v| v.parse().ok()).unwrap_or(1)
}

/// **La famille de langage d'un fichier**, par son extension : C et C++ ensemble (en-têtes
/// compris), JavaScript et TypeScript ensemble. `gabarit` pour les déclarations de rag3weaver
/// (`.mmd`, `.json`), qui nomment par dessein le type Rust de leurs nœuds. `None` : inconnue.
fn famille_de_langage(chemin: &str) -> Option<&'static str> {
    let ext = chemin.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
    Some(match ext.as_str() {
        "c" | "h" | "cc" | "cpp" | "cxx" | "c++" | "hh" | "hpp" | "hxx" | "h++" | "inl" | "ipp" | "tpp" => "c++",
        "rs" => "rust",
        "py" | "pyi" => "python",
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts" => "js",
        "go" => "go",
        "java" => "java",
        "kt" | "kts" => "kotlin",
        "cs" => "c#",
        "rb" => "ruby",
        "php" => "php",
        "swift" => "swift",
        "mmd" | "json" => "gabarit",
        _ => return None,
    })
}

/// **Les mentions qu'aucun définisseur visible ne reçoit**, relu par un outil de lecture
/// (`usages`, `impact`) : pour chaque couple (uuid du scope mentionneur, uuids des scopes qui
/// définissent le nom), `true` si le mentionneur est C/C++, que sa fermeture d'includes est complète, et qu'aucune
/// définition C/C++ ne lui est visible par la règle de la résolution ([`Vue::visibilite`]). C'est
/// l'abstention que la résolution a comptée, dite à qui lit (décidé par c7 le 25 octobre 2026 :
/// « un appelant perdu en silence ment par omission »). Les includes se lisent par `catalog`, la
/// vue de lecture de l'outil, jamais par le catalogue derrière son mutex, et seulement si un
/// mentionneur est C/C++.
pub fn mentions_sans_definisseur_visible(catalog: &dyn crate::read_view::ReadCatalog, nom: &str, couples: &[(&str, Vec<&str>)]) -> Result<Vec<bool>, CatalogError> {
    let cpp = |f: &str| famille_de_langage(f) == Some("c++");
    // Les fichiers par `Scope.file_path`, la clé que la résolution compare aux includes (`repo_path`,
    // que le rendu affiche, peut en différer).
    let uuids: Vec<CypherValue> = couples
        .iter()
        .flat_map(|(m, defs)| std::iter::once(*m).chain(defs.iter().copied()))
        .collect::<std::collections::BTreeSet<&str>>()
        .into_iter()
        .map(|u| CypherValue::String(u.to_string()))
        .collect();
    let lire = rag3weaver_ir::Select::by_uuids(SCOPE, vec![rag3weaver_ir::Column::Node("file_path".into()), rag3weaver_ir::Column::Node("parent_name".into())]);
    let requete = catalog.traduire_select(&lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
    let lignes = catalog.execute_read_with_params(&requete, &[crate::connection::QueryParam::new("uuids", CypherValue::List(uuids))])?;
    let mut fichier: HashMap<String, String> = HashMap::new();
    let mut parent: HashMap<String, String> = HashMap::new();
    for r in &lignes.rows {
        let Some(CypherValue::String(u)) = r.first() else { continue };
        if let Some(CypherValue::String(f)) = r.get(1) {
            fichier.insert(u.clone(), f.clone());
        }
        if let Some(CypherValue::String(p)) = r.get(2) {
            parent.insert(u.clone(), p.clone());
        }
    }
    // (fichier, parent) de chaque définition ; le fichier du mentionneur.
    let couples: Vec<(&str, Vec<(&str, &str)>)> = couples
        .iter()
        .map(|(m, defs)| {
            (
                fichier.get(*m).map_or("", |f| f.as_str()),
                defs.iter().map(|d| (fichier.get(*d).map_or("", |f| f.as_str()), parent.get(*d).map_or("", |p| p.as_str()))).collect(),
            )
        })
        .collect();
    if !couples.iter().any(|(m, _)| cpp(m)) {
        return Ok(vec![false; couples.len()]);
    }
    let dialecte = catalog.dialect_arc();
    let inclusions = Inclusions::charger_par(dialecte.as_ref(), |q| catalog.execute_read_with_params(q, &[]))?;
    // Les mêmes déclarants que la résolution : les conteneurs des définitions, et le nom s'il est libre.
    let conteneurs: std::collections::BTreeSet<String> =
        couples.iter().flat_map(|(_, ds)| ds.iter()).filter(|(f, p)| cpp(f) && !p.is_empty()).map(|(_, p)| p.to_string()).collect();
    let libres: std::collections::BTreeSet<String> =
        if couples.iter().flat_map(|(_, ds)| ds.iter()).any(|(f, p)| cpp(f) && p.is_empty()) { [nom.to_string()].into() } else { Default::default() };
    let mut vues: HashMap<&str, Option<Vue>> = HashMap::new();
    let mut en_tetes: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for (m, _) in &couples {
        if cpp(m) {
            if let Some(vue) = vues.entry(m).or_insert_with(|| inclusions.vue(m)) {
                en_tetes.extend(vue.fichiers.iter().filter(|x| est_un_en_tete(x)).cloned());
            }
        }
    }
    let (declarants, _) = Declarants::charger_par(dialecte.as_ref(), |q, p| catalog.execute_read_with_params(q, p), &conteneurs, &libres, &en_tetes)?;
    Ok(couples
        .iter()
        .map(|(m, defs)| {
            if !cpp(m) {
                return false;
            }
            let Some(vue) = vues.entry(m).or_insert_with(|| inclusions.vue(m)) else { return false };
            // Sans définition C/C++, l'abstention est celle de la garde de langage, pas des
            // includes ; une définition sans fichier connu ne s'ôte pas, comme à la résolution.
            let defs_cpp: Vec<&(&str, &str)> = defs.iter().filter(|(f, _)| f.is_empty() || cpp(f)).collect();
            !defs_cpp.is_empty() && !defs_cpp.iter().any(|(f, p)| f.is_empty() || vue.visibilite(f).is_some() || declarants.voit(vue, nom, p))
        })
        .collect())
}

/// **Les déclarations C/C++ connues d'un lot** (la forme exacte, pas 2, 25 octobre 2026) : ce que
/// codeparsers relève déjà sans en faire un scope — les lignes du champ `declarations` d'une classe,
/// d'un namespace ou, pour un prototype au niveau du fichier, du scope de fichier. Un définisseur
/// est visible d'un mentionneur si une de ses déclarations est dans la fermeture des #include de
/// celui-ci, avec le même nom et le même conteneur. Une déclaration n'est jamais un définisseur
/// (pas de DEFINES, pas d'homonyme). Ses limites, mesurées dans le ticket de la forme exacte : le
/// conteneur se compare par le dernier segment de son nom (deux classes homonymes de deux
/// namespaces se confondent, comme pour HAS_PARENT), et les surcharges ne se distinguent pas.
#[derive(Debug, Default)]
struct Declarants {
    /// Conteneur (classe, namespace) → (fichier, noms qu'il y déclare).
    par_conteneur: HashMap<String, Vec<(String, std::collections::HashSet<String>)>>,
    /// Fonction libre → fichiers dont le scope de fichier la déclare.
    libres: HashMap<String, Vec<String>>,
}

/// Le genre d'un scope de fichier (`scope_type_name(ScopeInfoType::Module)`).
const SCOPE_DE_FICHIER: &str = "module";
/// Les genres d'un conteneur qui déclare (une struct C++ est une `class` pour codeparsers).
const GENRES_DECLARANTS: [&str; 3] = ["class", "interface", "namespace"];

/// Un en-tête C/C++, par son extension.
fn est_un_en_tete(fichier: &str) -> bool {
    matches!(fichier.rsplit_once('.').map_or("", |(_, e)| e), "h" | "hh" | "hpp" | "hxx" | "h++" | "inl" | "ipp" | "tcc")
}

/// Les fonctions libres dont on lit les déclarants, par requête (une tranche de `AnyOf`).
const LIBRES_PAR_REQUETE: usize = 200;

/// Les noms déclarés d'un JSON `declarations` (`[{name, line, signature, kind}]`), de genre
/// fonction ou méthode. Le JSON se relit ici : la base ne fait qu'un crible par sous-chaîne, et
/// `"function"` s'y trouve aussi dans chaque `kind` (relecture de l'arbre principal).
fn noms_declares(json: &str) -> std::collections::HashSet<String> {
    let Ok(serde_json::Value::Array(entrees)) = serde_json::from_str::<serde_json::Value>(json) else { return Default::default() };
    entrees
        .iter()
        .filter(|e| matches!(e.get("kind").and_then(|k| k.as_str()), Some("function" | "method")))
        .filter_map(|e| e.get("name").and_then(|n| n.as_str()).map(String::from))
        .collect()
}

impl Declarants {
    /// Lit les déclarants des `conteneurs` (une requête, `In` sur le nom) et ceux des fonctions
    /// `libres` (par tranches, `AnyOf` de `Contains` sur `declarations`, confirmés en relisant le
    /// JSON). Rend aussi le nombre de requêtes faites et de lignes ramenées.
    fn charger_par(
        dialecte: &dyn crate::dialect::SchemaDialect,
        executer: impl Fn(&str, &[crate::connection::QueryParam]) -> Result<crate::connection::QueryResult, CatalogError>,
        conteneurs: &std::collections::BTreeSet<String>,
        libres: &std::collections::BTreeSet<String>,
        en_tetes: &std::collections::BTreeSet<String>,
    ) -> Result<(Self, (usize, usize)), CatalogError> {
        use crate::connection::QueryParam;
        use rag3weaver_ir::{Column, Predicate, Select};
        let mut out = Declarants::default();
        let mut requetes = 0;
        let mut lignes = 0;
        let colonnes = |extra: &str| vec![Column::Node(extra.into()), Column::Node("file_path".into()), Column::Node("declarations".into())];
        // Aucun en-tête dans les fermetures : aucun déclarant ne peut rien rendre visible.
        if en_tetes.is_empty() {
            return Ok((out, (0, 0)));
        }
        // Un seul paramètre liste (`IN $fichiers`, `= ANY($fichiers)`), quel que soit son nombre.
        let fichiers = CypherValue::List(en_tetes.iter().map(|f| CypherValue::String(f.clone())).collect());
        let dans_les_fermetures = || Predicate::In { field: "file_path".into(), param: "fichiers".into() };
        if !conteneurs.is_empty() {
            // Les conteneurs par leur nom **et leur genre** : sans le genre, le In ramènerait aussi les
            // Function homonymes de leur classe (un constructeur `Transformer::Transformer()`), que
            // seul un JSON vide écarterait, par hasard (relecture de l'arbre principal).
            let lire = Select::filtered(
                SCOPE,
                Predicate::AllOf(vec![
                    Predicate::In { field: "name".into(), param: "conteneurs".into() },
                    Predicate::In { field: "scope_type".into(), param: "genres".into() },
                    dans_les_fermetures(),
                ]),
                colonnes("name"),
            );
            let requete = dialecte.select(&lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
            let liste = CypherValue::List(conteneurs.iter().map(|c| CypherValue::String(c.clone())).collect());
            let genres = CypherValue::List(GENRES_DECLARANTS.iter().map(|g| CypherValue::String(g.to_string())).collect());
            let rows = executer(&requete, &[QueryParam::new("conteneurs", liste), QueryParam::new("genres", genres), QueryParam::new("fichiers", fichiers.clone())])?;
            requetes += 1;
            lignes += rows.rows.len();
            for r in &rows.rows {
                let (Some(CypherValue::String(c)), Some(CypherValue::String(f)), Some(CypherValue::String(j))) = (r.first(), r.get(1), r.get(2)) else { continue };
                // Un en-tête : une source ne déclare guère pour une autre, et sa propre définition
                // est déjà vue par inclusion.
                if famille_de_langage(f) != Some("c++") || !est_un_en_tete(f) || j.is_empty() {
                    continue;
                }
                out.par_conteneur.entry(c.clone()).or_default().push((f.clone(), noms_declares(j)));
            }
        }
        let libres: Vec<&String> = libres.iter().collect();
        for tranche in libres.chunks(LIBRES_PAR_REQUETE) {
            let crible = Predicate::AnyOf(
                (0..tranche.len()).map(|i| Predicate::Contains { field: "declarations".into(), param: format!("nom{i}") }).collect(),
            );
            let lire = Select::filtered(
                SCOPE,
                Predicate::AllOf(vec![Predicate::Equals { field: "scope_type".into(), param: "genre".into() }, dans_les_fermetures(), crible]),
                colonnes("scope_type"),
            );
            let requete = dialecte.select(&lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
            let mut params = vec![QueryParam::new("genre", CypherValue::String(SCOPE_DE_FICHIER.into())), QueryParam::new("fichiers", fichiers.clone())];
            params.extend(tranche.iter().enumerate().map(|(i, n)| QueryParam::new(&format!("nom{i}"), CypherValue::String(format!("\"{n}\"")))));
            let rows = executer(&requete, &params)?;
            requetes += 1;
            lignes += rows.rows.len();
            let voulus: std::collections::HashSet<&str> = tranche.iter().map(|n| n.as_str()).collect();
            for r in &rows.rows {
                let (Some(CypherValue::String(f)), Some(CypherValue::String(j))) = (r.get(1), r.get(2)) else { continue };
                if famille_de_langage(f) != Some("c++") {
                    continue;
                }
                for n in noms_declares(j) {
                    if voulus.contains(n.as_str()) {
                        out.libres.entry(n).or_default().push(f.clone());
                    }
                }
            }
        }
        Ok((out, (requetes, lignes)))
    }

    /// `nom`, de conteneur `parent` (vide : une fonction libre), est-il déclaré dans un fichier
    /// de `vue` ?
    fn voit(&self, vue: &Vue, nom: &str, parent: &str) -> bool {
        if parent.is_empty() {
            self.libres.get(nom).is_some_and(|fs| fs.iter().any(|f| vue.fichiers.contains(f)))
        } else {
            self.par_conteneur.get(parent).is_some_and(|ds| ds.iter().any(|(f, noms)| vue.fichiers.contains(f) && noms.contains(nom)))
        }
    }
}

/// **Ce qu'un fichier C/C++ voit** : la fermeture de ses #include (lui compris), et les noms de
/// base des en-têtes qu'elle contient.
#[derive(Debug, Default)]
struct Vue {
    fichiers: std::collections::HashSet<String>,
    radicaux: std::collections::HashSet<String>,
}

impl Vue {
    /// **La règle de visibilité, une seule** : par où `fichier` (celui d'un définisseur) est vu
    /// du mentionneur dont c'est la vue — « inclusion », « entete », ou `None` (invisible). La
    /// résolution et la lecture (`usages`, `impact`) la partagent : jamais deux règles qui divergent.
    fn visibilite(&self, fichier: &str) -> Option<&'static str> {
        if self.fichiers.contains(fichier) {
            Some("inclusion")
        } else if self.par_entete(fichier) {
            Some("entete")
        } else {
            None
        }
    }

    /// Un .c/.cc/.cpp que la fermeture ne contient pas, mais dont un en-tête de même nom de base y
    /// est : la définition que cet en-tête déclare (`node_table.cpp` ↔ `node_table.h`).
    fn par_entete(&self, fichier: &str) -> bool {
        let (radical, ext) = match fichier.rsplit_once('/').map_or(fichier, |(_, n)| n).rsplit_once('.') {
            Some((r, e)) => (r, e),
            None => return false,
        };
        matches!(ext, "c" | "cc" | "cpp" | "cxx" | "c++") && self.radicaux.contains(radical)
    }
}

/// **Les #include du C/C++ indexé** : par fichier, ses includes tels qu'écrits (`None` : une base
/// d'avant le champ) ; et les fichiers par nom de base, pour résoudre un include par suffixe.
#[derive(Debug, Default)]
struct Inclusions {
    includes: HashMap<String, Option<Vec<String>>>,
    par_nom: HashMap<String, Vec<String>>,
}

impl Inclusions {
    /// Par la connexion du catalogue : la résolution voit les fichiers de son propre lot.
    fn charger(cat: &Catalog) -> Result<Self, CatalogError> {
        Self::charger_par(cat.dialect_arc().as_ref(), |q| cat.conn().execute_with_params(q, &[]).map_err(|e| CatalogError::DbError(e.to_string())))
    }

    /// Lit `path` et `includes` de toute la table File par `executer` : la connexion d'écriture pour
    /// la résolution, la vue de lecture (son instantané) pour un outil.
    fn charger_par(
        dialecte: &dyn crate::dialect::SchemaDialect,
        executer: impl Fn(&str) -> Result<crate::connection::QueryResult, CatalogError>,
    ) -> Result<Self, CatalogError> {
        use rag3weaver_ir::{Column, Select};
        let lire = Select::all(FILE, vec![Column::Node("path".into()), Column::Node("includes".into())]);
        let requete = dialecte.select(&lire).map_err(|e| CatalogError::DbError(e.to_string()))?;
        let rows = executer(&requete)?;
        let mut out = Inclusions::default();
        for row in &rows.rows {
            let Some(CypherValue::String(chemin)) = row.first() else { continue };
            if famille_de_langage(chemin) != Some("c++") {
                continue;
            }
            let incs = match row.get(1) {
                Some(CypherValue::String(t)) => Some(t.lines().filter(|l| !l.is_empty()).map(String::from).collect()),
                _ => None,
            };
            out.includes.insert(chemin.clone(), incs);
            let nom = chemin.rsplit_once('/').map_or(chemin.as_str(), |(_, n)| n).to_string();
            out.par_nom.entry(nom).or_default().push(chemin.clone());
        }
        Ok(out)
    }

    /// **Les fichiers qu'un include désigne** : ceux dont le chemin finit par ce qu'il écrit
    /// (`storage/table/x.h` → `src/include/storage/table/x.h`), comme un module désigne un fichier
    /// ([`module_designe_fichier`]). Plusieurs : tous, un sur-ensemble qui n'ôte jamais une arête
    /// juste. `../` se lit depuis le dossier de l'includeur.
    fn cibles(&self, de: &str, include: &str) -> Vec<&String> {
        let ecrit = include.trim_start_matches("./");
        let ecrit = if ecrit.starts_with("../") {
            let mut parties: Vec<&str> = de.rsplit_once('/').map_or("", |(d, _)| d).split('/').filter(|p| !p.is_empty()).collect();
            let mut reste = ecrit;
            while let Some(r) = reste.strip_prefix("../") {
                parties.pop();
                reste = r;
            }
            parties.push(reste);
            std::borrow::Cow::Owned(parties.join("/"))
        } else {
            std::borrow::Cow::Borrowed(ecrit)
        };
        let nom = ecrit.rsplit_once('/').map_or(ecrit.as_ref(), |(_, n)| n);
        self.par_nom
            .get(nom)
            .map(|v| v.iter().filter(|p| p.as_str() == ecrit.as_ref() || p.ends_with(&format!("/{ecrit}"))).collect())
            .unwrap_or_default()
    }

    /// **Ce que voit `fichier`** : la fermeture de ses #include. `None` si les includes d'un fichier
    /// de la fermeture ne sont pas connus (une base d'avant le champ, ou mi-réanalysée : la montre
    /// ne repose que les fichiers changés) : la fermeture est incomplète, la visibilité ne filtre
    /// alors rien, plutôt qu'abstenir à tort ce qu'un en-tête inconnu inclut. Un include qui ne
    /// désigne aucun fichier indexé (une std, une libc) n'est pas une inconnue.
    fn vue(&self, fichier: &str) -> Option<Vue> {
        self.includes.get(fichier)?.as_ref()?;
        let mut vue = Vue::default();
        let mut a_suivre = vec![fichier.to_string()];
        while let Some(f) = a_suivre.pop() {
            if !vue.fichiers.insert(f.clone()) {
                continue;
            }
            match self.includes.get(&f) {
                Some(None) => return None,
                Some(Some(incs)) => {
                    for inc in incs {
                        a_suivre.extend(self.cibles(&f, inc).into_iter().filter(|c| !vue.fichiers.contains(*c)).cloned());
                    }
                }
                None => {}
            }
        }
        for f in &vue.fichiers {
            let nom = f.rsplit_once('/').map_or(f.as_str(), |(_, n)| n);
            if let Some((radical, _)) = nom.rsplit_once('.') {
                vue.radicaux.insert(radical.to_string());
            }
        }
        Some(vue)
    }
}

/// **Une résolution ne traverse pas les langages** : une mention ne vise qu'un définisseur de sa
/// famille. Un fichier de langage inconnu ne restreint rien ; un gabarit peut nommer du code
/// (le lien déclaré entre langages : un nœud et son type Rust).
#[cfg(test)]
fn meme_langage(mentionneur: Option<&String>, definisseur: Option<&String>) -> bool {
    meme_famille(mentionneur.and_then(|f| famille_de_langage(f)), definisseur.and_then(|f| famille_de_langage(f)))
}

/// [`meme_langage`] sur des familles déjà lues.
fn meme_famille(mentionneur: Option<&'static str>, definisseur: Option<&'static str>) -> bool {
    match (mentionneur, definisseur) {
        (Some("gabarit"), _) | (None, _) | (_, None) => true,
        (Some(a), Some(b)) => a == b,
    }
}


/// **Départager un nom que [`choose_target`] laisse à plusieurs définisseurs**, pour une mention
/// sans type lu ni receveur non typé (ces deux-là restent seuls juges, comme le parent) :
///
/// 1. seulement les définisseurs de la même source et du même dépôt que le mentionneur (la copie
///    d'un instantané n'est pas « à côté ») ;
/// 2. un import du mentionneur qui n'en désigne aucun : la mention vise ailleurs, rien ;
///    s'il en désigne plusieurs, ce sont eux les candidats ;
/// 3. le même fichier, puis le même dossier : un seul y est, c'est lui ; plusieurs, ce sont eux ;
/// 4. sinon, chacun — au plus [`borne_ambigu`], au-delà on s'abstient.
fn departager(
    m: &Mention,
    definers: &[String],
    fichiers: &HashMap<String, String>,
    origines: &HashMap<String, (String, String)>,
    borne: usize,
) -> Choix {
    if m.kind == "HAS_PARENT" || m.untyped || !m.qualifier_types.is_empty() || definers.len() < 2 {
        return Choix::Rien;
    }
    let mienne = origines.get(&m.from);
    let mut candidats: Vec<&String> = definers.iter().filter(|d| mienne.is_none() || origines.get(*d) == mienne).collect();
    if !m.import_modules.is_empty() {
        candidats.retain(|d| fichiers.get(*d).is_some_and(|f| m.import_modules.iter().any(|mo| module_designe_fichier(mo, f))));
        if candidats.is_empty() {
            return Choix::Rien;
        }
    }
    // Ni le même fichier ni le même dossier ne choisissent : une proximité est une devinette, et
    // « une relation douteuse se compte et se dit, elle ne se devine pas » (révisé par c7 sur la
    // mesure du 19 octobre 2026 : sur code-lourd, ces deux choix posaient 13 308 arêtes, des
    // appels à receveur vers la méthode homonyme d'à côté, le mentionneur vers lui-même).
    match candidats.as_slice() {
        [] => Choix::Rien,
        // Un seul candidat ne se désigne que par un import. Réduit à un par la source ou le dépôt,
        // ce serait encore une devinette : sur code-lourd, 935 `.collect()` vers le seul
        // `collect` du dépôt d'à côté. L'abstention, comptée.
        [un] if !m.import_modules.is_empty() => Choix::Un((*un).clone(), Resolution::Import),
        [_] => Choix::Trop(definers.len()),
        plusieurs if plusieurs.len() > borne => Choix::Trop(plusieurs.len()),
        plusieurs => Choix::Plusieurs(plusieurs.iter().map(|d| (*d).clone()).collect()),
    }
}

/// **Le définisseur qu'un import atteint par les réexportations** (décision
/// du 4 octobre) : le module importé désigne un fichier ; si ce fichier
/// réexporte le nom (`pub use runtime::X`), le module source, résolu depuis
/// le module qui réexporte, désigne le fichier suivant — trois sauts au plus.
/// `Some` seulement quand un seul définisseur est atteint.
fn par_reexportation(modules: &[String], definers: &[String], fichiers: &HashMap<String, String>, reexports: &[(String, String)]) -> Option<String> {
    if reexports.is_empty() {
        return None;
    }
    let mut front: Vec<String> = modules.to_vec();
    for _ in 0..3 {
        let mut suivant: Vec<String> = Vec::new();
        for module in &front {
            for (_, source) in reexports.iter().filter(|(f, _)| module_designe_fichier(module, f)) {
                let resolu = joindre_les_modules(module, source);
                let atteints: Vec<&String> =
                    definers.iter().filter(|d| fichiers.get(*d).is_some_and(|f| module_designe_fichier(&resolu, f))).collect();
                match atteints.as_slice() {
                    [un] => return Some((*un).clone()),
                    [] => suivant.push(resolu),
                    _ => {}
                }
            }
        }
        if suivant.is_empty() {
            return None;
        }
        front = suivant;
    }
    None
}

/// **Les têtes de type des appels qualifiés d'un scope** : pour `Type::f()` (Rust, C++) ou `Type.f()` (Python,
/// TypeScript, C#), une référence de plus vers `Type`, usage `type`, à la ligne de l'appel. Le qualificatif doit être
/// écrit tel quel devant le nom sur la ligne (un chemin ou un accès), et nommer un type : un identifiant simple en
/// capitale (le dernier segment d'un chemin `a::B`). Seulement quand le scope ne nomme pas déjà le type : sinon sa
/// propre référence décide de l'arête (une arête « fichier » devenait « nom », 433 sur rag3weaver/src).
fn tetes_de_type(
    refs: &[codeparsers::scope_extraction::types::IdentifierReference],
) -> Vec<codeparsers::scope_extraction::types::IdentifierReference> {
    let mut out: Vec<codeparsers::scope_extraction::types::IdentifierReference> = Vec::new();
    for r in refs {
        let Some(q) = r.qualifier.as_deref() else { continue };
        let ctx = r.context.as_deref().unwrap_or("");
        let chemin = ctx.contains(&format!("{q}::{}", r.identifier));
        let acces = !chemin && ctx.contains(&format!("{q}.{}", r.identifier));
        if !chemin && !acces {
            continue;
        }
        let tete = if chemin { q.rsplit("::").next().unwrap_or(q) } else { q };
        let simple = !tete.is_empty() && tete.chars().all(|c| c.is_alphanumeric() || c == '_');
        if !simple || !tete.starts_with(|c: char| c.is_uppercase()) || tete == "Self" || tete == r.identifier {
            continue;
        }
        // Un scope qui nomme déjà le type ailleurs en est déjà l'usager : sa référence (résolue dans le fichier
        // par codeparsers, ou par un rendez-vous) décide de l'arête, la tête n'en pose pas une seconde.
        let deja = |x: &codeparsers::scope_extraction::types::IdentifierReference| x.identifier == tete;
        if refs.iter().any(deja) || out.iter().any(deja) {
            continue;
        }
        out.push(codeparsers::scope_extraction::types::IdentifierReference {
            identifier: tete.to_string(),
            line: r.line,
            column: r.column.map(|c| c.saturating_sub(tete.len() + if chemin { 2 } else { 1 })),
            context: r.context.clone(),
            qualifier: if chemin { q.rsplit_once("::").map(|(p, _)| p.to_string()) } else { None },
            usage: Some(UsageKind::Type),
            kind: r.kind.clone(),
            import_origin: r.import_origin.as_ref().filter(|o| o.via_qualifier).map(|o| codeparsers::scope_extraction::types::ImportOrigin {
                source: o.source.clone(),
                imported: o.imported.clone(),
                via_qualifier: false,
            }),
            ..Default::default()
        });
    }
    out
}

/// **Les fichiers candidats d'un module qui nomme un paquet du dépôt** (20 novembre 2026), relatifs à `racine` et
/// sans extension, ou `None` si le module ne commence pas par un paquet du dépôt de la langue du fichier :
/// - Rust : `monlib` → la racine du crate (`src/lib`) ; `monlib::a::B` → `src/a/B` et `src/a` (le module, ou
///   l'item d'un module ; `src/lib` pour un item de la racine) ;
/// - JavaScript, TypeScript : `monpaquet` → ses points d'entrée (`types`, `module`, `main`, `src/index`,
///   `index`) ; `monpaquet/x` → `x` et `src/x` sous son dossier.
fn modules_d_un_paquet_du_depot(
    module: &str,
    fichier: &str,
    paquets: &BTreeMap<String, BTreeMap<String, crate::manifestes::PaquetDuDepot>>,
    racine: &str,
) -> Option<Vec<String>> {
    let rel = |chemin: &str| {
        let r = relative(racine, chemin);
        let r = r.trim_start_matches("./").trim_start_matches('/');
        if r == "." { String::new() } else { r.to_string() }
    };
    let sous = |dossier: &str, suite: &str| {
        let d = rel(dossier);
        if d.is_empty() { suite.to_string() } else { format!("{d}/{suite}") }
    };
    // Un module désigne un dossier par son fichier d'index (`module_designe_fichier` retire `/index`, `/mod`,
    // `/__init__` du fichier) : `src/index` se dit `src`.
    let candidats = |v: Vec<String>| -> Vec<String> {
        let mut v: Vec<String> = v
            .into_iter()
            .map(|c| ["/index", "/mod", "/__init__"].iter().find_map(|s| c.strip_suffix(s)).map(str::to_string).unwrap_or(c))
            .collect();
        v.dedup();
        v
    };
    match famille_de_langage(fichier)? {
        "rust" => {
            let mut segments = module.split("::");
            let tete = segments.next()?;
            let p = paquets.get("rust")?.get(tete)?;
            let suite: Vec<&str> = segments.filter(|s| !s.is_empty()).collect();
            Some(candidats(match suite.as_slice() {
                [] => p.entrees.iter().map(|e| rel(e)).collect(),
                [seul] => vec![sous(&p.dossier, &format!("src/{seul}")), sous(&p.dossier, "src/lib")],
                [avant @ .., _] => vec![sous(&p.dossier, &format!("src/{}", suite.join("/"))), sous(&p.dossier, &format!("src/{}", avant.join("/")))],
            }))
        }
        "js" => {
            let table = paquets.get("javascript")?;
            let (nom, p) = table.iter().filter(|(n, _)| module == n.as_str() || module.starts_with(&format!("{n}/"))).max_by_key(|(n, _)| n.len())?;
            let reste = module[nom.len()..].trim_start_matches('/');
            Some(candidats(if reste.is_empty() {
                p.entrees.iter().map(|e| rel(e)).collect()
            } else {
                let reste = reste.rsplit_once('.').filter(|(_, x)| !x.contains('/')).map(|(a, _)| a).unwrap_or(reste);
                vec![sous(&p.dossier, reste), sous(&p.dossier, &format!("src/{reste}"))]
            }))
        }
        _ => None,
    }
}

/// **Le module d'une réexportation, lu depuis son fichier** (20 novembre 2026) : un import relatif de Python
/// (`.lib`, `..outils.x` dans `monpaquet/__init__.py`) ou de TypeScript (`./catalog`, `../a` dans `src/index.ts`)
/// devient le chemin du module depuis la racine (`monpaquet/lib`, `src/catalog`) ; un autre reste tel quel
/// (`crate::a`, `monpaquet.lib`).
fn module_d_une_reexportation(source: &str, fichier: &str) -> String {
    let fichier = crate::workspace_path::slash(fichier);
    let mut dossier: Vec<&str> = fichier.split('/').filter(|s| !s.is_empty()).collect();
    dossier.pop();
    if source.starts_with("./") || source.starts_with("../") {
        for seg in source.split('/') {
            match seg {
                "." | "" => {}
                ".." => {
                    dossier.pop();
                }
                s => dossier.push(s),
            }
        }
        let chemin = dossier.join("/");
        return chemin.rsplit_once('.').filter(|(_, x)| !x.contains('/')).map(|(a, _)| a.to_string()).unwrap_or(chemin);
    }
    if let Some(reste) = source.strip_prefix('.') {
        let mut reste = reste;
        while let Some(r) = reste.strip_prefix('.') {
            dossier.pop();
            reste = r;
        }
        dossier.extend(reste.split('.').filter(|s| !s.is_empty()));
        return dossier.join("/");
    }
    source.to_string()
}

/// Le module que désigne `source`, écrit dans `module` : `runtime` →
/// `module::runtime`, `self::x` → `module::x`, `super::x` → le parent de
/// `module` puis `x`, `crate::…` tel quel.
fn default_export_symbol(source: &str, file: &str) -> String {
    format!("@default:{source}#{file}")
}

fn joindre_les_modules(module: &str, source: &str) -> String {
    if source.starts_with("crate::") || source == "crate" {
        return source.to_string();
    }
    // Un chemin (une réexportation relative de Python ou de TypeScript, déjà lue depuis son fichier) ou un
    // module Python absolu (`monpaquet.lib`) se suffit.
    if source.contains('/') || (!source.contains("::") && source.contains('.')) {
        return source.to_string();
    }
    let mut base: Vec<&str> = module.split("::").filter(|s| !s.is_empty()).collect();
    let mut segments = source.split("::").filter(|s| !s.is_empty()).peekable();
    while let Some(&seg) = segments.peek() {
        match seg {
            "self" => {
                segments.next();
            }
            "super" => {
                base.pop();
                segments.next();
            }
            _ => break,
        }
    }
    base.extend(segments);
    base.join("::")
}

/// **Le module d'un appel par chemin**, lu comme un import : le qualificatif
/// tel qu'écrit (`crate::a`, `module`), ou, s'il part de `self` / `super`,
/// le chemin du module qu'il désigne depuis le fichier de l'appel —
/// `super::x` dans `…/src/dataflow/port.rs` est `…/src/dataflow/x`. `None`
/// quand `super` remonte au-delà de la racine. Un type en qualificatif
/// (`Outil::fabrique`) ne désigne un fichier que s'il en porte le nom.
fn module_d_un_chemin(qualifier: &str, fichier: &str) -> Option<String> {
    if qualifier == "Self" {
        // Le type englobant, pas un module : `self_types` s'en charge.
        return None;
    }
    let mut segments = qualifier.split("::").filter(|s| !s.is_empty()).peekable();
    if !matches!(segments.peek(), Some(&"self") | Some(&"super")) {
        return Some(qualifier.to_string());
    }
    // `fichier` est le chemin rangé : relatif à la racine, en « / » ; on le
    // découpe en texte, jamais par les composants du système.
    let fichier = crate::workspace_path::slash(fichier);
    let mut module: Vec<String> = fichier.split('/').map(String::from).collect();
    let nom = module.pop().unwrap_or_default();
    let tige = nom.rsplit_once('.').map(|(t, _)| t).unwrap_or(&nom).to_string();
    let tige = tige.as_str();
    if !matches!(tige, "mod" | "lib" | "main") {
        module.push(tige.to_string());
    }
    while let Some(s) = segments.peek() {
        match *s {
            "self" => {}
            "super" => {
                module.pop()?;
            }
            _ => break,
        }
        segments.next();
    }
    module.extend(segments.map(String::from));
    Some(module.join("/"))
}

/// **Un module d'import désigne-t-il ce fichier ?** `crate::estimate` désigne
/// `…/src/estimate.rs` (ou `…/estimate/mod.rs`), `pkg.models` désigne
/// `…/pkg/models.py` (ou `…/pkg/models/__init__.py`), `./util` désigne
/// `…/util.ts`. Les segments de tête qui ne nomment pas un fichier (`crate`,
/// `self`, `super`, les points relatifs) sont retirés ; le reste doit finir
/// le chemin du fichier, sans son extension. Lu sur les chemins, rien de
/// deviné : un module qui ne finit aucun chemin ne désigne rien.
fn module_designe_fichier(module: &str, fichier: &str) -> bool {
    // Un import JS/TS écrit avec son extension (`./prepared_statement.js`) : l'extension n'est pas
    // un segment du module (8 novembre 2026, le ticket du require relatif).
    let module = [".js", ".jsx", ".mjs", ".cjs", ".ts", ".tsx", ".mts", ".cts"]
        .iter()
        .find_map(|e| module.strip_suffix(e))
        .unwrap_or(module);
    let segments: Vec<&str> = module
        .split(|c| c == ':' || c == '.' || c == '/')
        .filter(|s| !s.is_empty() && !matches!(*s, "crate" | "self" | "super" | "@"))
        .collect();
    if segments.is_empty() {
        return false;
    }
    let sans_ext = fichier.rsplit_once('.').map_or(fichier, |(a, b)| if b.contains('/') { fichier } else { a });
    let sans_index = ["/mod", "/__init__", "/index"].iter().find_map(|f| sans_ext.strip_suffix(f)).unwrap_or(sans_ext);
    let attendu = segments.join("/");
    sans_index == attendu || sans_index.ends_with(&format!("/{attendu}"))
}

/// **Le texte propre de chaque scope d'un fichier.**
///
/// Pour un scope, c'est la tranche du fichier de sa déclaration à sa fin,
/// où chaque **enfant direct** (le scope le plus large strictement contenu)
/// est remplacé par sa ligne de signature suivie de `…`. Une méthode garde
/// tout son texte ; un `impl` garde ce qu'il déclare et la liste de ses
/// méthodes ; un module, ses déclarations. Puis dé-indenté comme l'analyseur
/// le fait, en sautant la première ligne.
///
/// `None` pour un scope sans empan (les `file_scope_NN`, dont le texte est
/// déjà celui d'un trou entre déclarations) : on garde ce que l'analyseur a
/// donné. Les fermetures et les blocs ne sont pas des enfants à remplacer :
/// ils font partie du corps qui les contient.
///
/// C'est ce que ragforge fait dans son analyseur (une classe = sa ligne de
/// déclaration, la hiérarchie en relations). Ici comme là, c'est
/// l'**analyseur** qui décide ce qu'est le contenu d'un scope ; le catalogue
/// ne sait pas ce qu'est du code, et `content` reste son champ de contenu
/// (doc du 6 septembre 2026, 19h57).
fn own_texts(texte: &str, scopes: &[codeparsers::scope_extraction::types::ScopeInfo]) -> Vec<Option<(String, String)>> {
    let n = scopes.len();
    // **L'empan d'un scope : celui de son nœud** quand codeparsers le donne (`node_start_byte`,
    // `node_end_byte`), sinon celui de ses lignes (un trou entre déclarations). Borné à ses lignes,
    // le contenu d'une fonction d'un bundle minifié d'une seule ligne était la ligne entière
    // (mesure de lucivy, 14 novembre 2026 : 844 Mo, un même morceau de 133 Ko répété 484 fois).
    let empan = |i: usize| -> (usize, usize) {
        let s = &scopes[i];
        match (s.node_start_byte, s.node_end_byte) {
            (Some(d), Some(f)) if f > d => (d, f),
            _ => (s.scope_start_byte, s.scope_end_byte),
        }
    };
    let empan_valide = |i: usize| {
        let (d, f) = empan(i);
        f > d && f <= texte.len() && texte.is_char_boundary(d) && texte.is_char_boundary(f)
    };
    // Les empans réels, du plus large au plus étroit à même début.
    let mut ordre: Vec<usize> = (0..n).filter(|&i| empan_valide(i)).collect();
    ordre.sort_by_key(|&i| (empan(i).0, std::cmp::Reverse(empan(i).1)));
    // Le parent direct de chaque scope, par imbrication d'empans.
    let mut enfants: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut pile: Vec<usize> = Vec::new();
    for &i in &ordre {
        let (debut, fin) = empan(i);
        while let Some(&haut) = pile.last() {
            if debut >= empan(haut).0 && fin <= empan(haut).1 {
                break;
            }
            pile.pop();
        }
        let remplacable = !matches!(scope_type_name(&scopes[i].r#type), "lambda" | "block");
        if let Some(&parent) = pile.last() {
            if remplacable {
                enfants[parent].push(i);
            }
        }
        pile.push(i);
    }
    (0..n)
        .map(|i| {
            if !empan_valide(i) {
                return None;
            }
            let mut propre = String::new();
            // Les replis, au format de `SourceLines::folds` : la ligne du
            // texte propre qui tient lieu d'un enfant de plusieurs lignes, et
            // l'empan de cet enfant dans le fichier.
            let mut replis: Vec<String> = Vec::new();
            let (debut_i, fin_i) = empan(i);
            let mut curseur = debut_i;
            for &c in &enfants[i] {
                let (cd, cf) = empan(c);
                if cd < curseur || cf > fin_i {
                    continue;
                }
                propre.push_str(&texte[curseur..cd]);
                let tranche = &texte[cd..cf];
                propre.push_str(tranche.lines().next().unwrap_or("").trim_end());
                if tranche.contains('\n') {
                    propre.push_str(" …");
                    let ligne = propre.matches('\n').count();
                    replis.push(format!("{ligne}:{}-{}", scopes[c].scope_start_line, scopes[c].scope_end_line));
                }
                curseur = cf;
            }
            propre.push_str(&texte[curseur..fin_i]);
            Some((dedent_after_first_line(&propre), replis.join(",")))
        })
        .collect()
}

/// Retire l'indentation commune des lignes **après la première** — la
/// première est livrée sans indentation par tree-sitter, comme dans
/// `codeparsers::dedent_content`.
fn dedent_after_first_line(texte: &str) -> String {
    let lignes: Vec<&str> = texte.lines().collect();
    let commun = lignes
        .iter()
        .skip(1)
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let mut out = String::with_capacity(texte.len());
    for (i, l) in lignes.iter().enumerate() {
        if i == 0 {
            // L'empan commence au début de la ligne, indentation comprise.
            out.push_str(l.trim_start());
            continue;
        }
        {
            out.push('\n');
            if !l.trim().is_empty() {
                let coupe = l.char_indices().nth(commun).map(|(b, _)| b).unwrap_or(l.len());
                out.push_str(&l[coupe..]);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **L'appartenance d'une méthode hors du bloc de son type** (15 novembre 2026) : une définition C++
    /// hors classe est une méthode quand son parent du fichier est une classe, une fonction sous un
    /// namespace ; un bloc `impl` dit `extends_type = "oui"`, et `parent_path` porte le chemin écrit.
    #[test]
    fn une_definition_hors_classe_et_un_bloc_impl_disent_leur_appartenance() {
        let cpp = "class Foo {\npublic:\n    void f();\n};\nnamespace kz {\nvoid g();\n}\nvoid Foo::f() {}\nvoid kz::g() {}\n";
        let a = analyze("/virtual", vec![("a.cpp".into(), cpp.into())]);
        let genre = |nom: &str| a.scopes.iter().find(|s| s.name == nom).map(|s| (s.scope_type.clone(), s.parent_name.clone()));
        assert_eq!(genre("f"), Some(("method".to_string(), "Foo".to_string())), "{:?}", a.scopes.iter().map(|s| (&s.name, &s.scope_type, &s.parent_name)).collect::<Vec<_>>());
        assert_eq!(genre("g").map(|g| g.0), Some("function".to_string()), "sous un namespace, une fonction");

        let rs = "pub struct Foo<U> { u: U }\nimpl<U> Foo<U> {\n    pub fn neuf(u: U) -> Self { Foo { u } }\n}\npub mod a { pub struct Barre; }\nimpl crate::a::Barre {\n    pub fn b(&self) {}\n}\n";
        let a = analyze("/virtual", vec![("lib.rs".into(), rs.into())]);
        let champ = |nom: &str, f: &str| a.scopes.iter().filter(|s| s.name == nom).map(|s| s.data().get(f).cloned()).collect::<Vec<_>>();
        assert!(champ("Foo", "extends_type").contains(&Some(s("oui"))), "le bloc impl le dit");
        assert!(champ("Foo", "extends_type").contains(&Some(s(""))), "la struct ne le dit pas");
        assert_eq!(champ("neuf", "parent_name"), vec![Some(s("Foo"))], "sans <U>");
        assert_eq!(champ("b", "parent_path"), vec![Some(s("crate::a::Barre"))]);
        assert_eq!(champ("neuf", "parent_path"), vec![Some(s(""))], "pas de chemin écrit : vide");
    }

    #[test]
    fn named_schema_preserves_configs_properties_and_plan() {
        let mut chunking = default_scope_chunking();
        chunking.max_lines = 17;
        chunking.overlap_lines = 3;
        let (entities, relations) = schema_configs(chunking.clone());
        for (name, expected) in [
            (FILE, file_config()), (SCOPE, scope_config(chunking)),
            (LIBRARY, library_config()), (SYMBOL, symbol_config()),
        ] {
            assert_eq!(serde_json::to_value(&entities[name]).unwrap(), serde_json::to_value(expected).unwrap(), "{name}");
        }
        assert_eq!(entities.len(), 4);
        assert_eq!(relations.len(), 15);
        for (name, from, to) in RELATIONS {
            let relation = &relations[name];
            assert_eq!((&*relation.from, &*relation.to), (from, to));
            let expected: &[&str] = match name {
                "MENTIONS" => &["usage", "usages", "line", "kind", "qualifier_types", "import_modules", "self_types", "deferred", "untyped_receiver", "reexport_from"],
                "LOCKS" => &["usage", "usages", "line", "via"],
                "QUERIES" => &["via"],
                "OCCURS" => &["line", "column", "byte_start", "byte_end", "role"],
                "CONSUMES" | "CONSUMED_BY" | "INHERITS_FROM" | "IMPLEMENTS" | "DECORATES" | "USES_LIBRARY" => &["usage", "usages", "line", "resolution", "visibility", "provenances"],
                _ => &[],
            };
            let properties = relation.properties.as_ref().unwrap();
            assert_eq!(properties.len(), expected.len(), "{name}");
            for property in expected {
                let entier = matches!(*property, "line" | "column" | "byte_start" | "byte_end");
                let expected = field_def(if entier { FieldType::Int64 } else { FieldType::String });
                assert_eq!(serde_json::to_value(&properties[*property]).unwrap(), serde_json::to_value(expected).unwrap(), "{name}.{property}");
            }
        }
        let (tables, endpoints) = plan_schema();
        assert_eq!(tables.len(), entities.len());
        assert_eq!(endpoints.len(), relations.len());
        for (name, entity) in entities {
            let fields = entity.fields.into_keys().chain(["_uuid".to_string()]).collect::<std::collections::BTreeSet<_>>();
            assert_eq!(tables[&name], fields, "{name}");
        }
        for (name, relation) in relations {
            assert_eq!(endpoints[&name], (relation.from, relation.to), "{name}");
        }
    }

    const RUST_SRC: &str = "use serde::Serialize;\n\npub struct Point {\n    x: i32,\n}\n\nimpl Point {\n    pub fn norm(&self) -> i32 {\n        self.x.abs()\n    }\n}\n\npub fn twice(p: &Point) -> i32 {\n    p.norm() * 2\n}\n";

    /// **Le rendez-vous porte le type par lequel le nom est atteint**, quand
    /// toutes les références en ont un.
    #[test]
    fn le_rendez_vous_porte_le_type_du_qualificatif() {
        let src = "pub fn go(n: &Node) {\n    n.run();\n}\n\npub fn mixte(n: &Node) {\n    n.stop();\n    stop();\n}\n";
        let a = analyze("/virtual", vec![("go.rs".into(), src.into())]);
        let types = |scope: &str, nom: &str| {
            let key = &a.scopes.iter().find(|s| s.name == scope).unwrap().key;
            a.pending_qualifier_types.iter().find(|(k, n, _)| k == key && n == nom).map(|(_, _, v)| v.clone())
        };
        assert_eq!(types("go", "run"), Some(vec!["Node".to_string()]));
        assert_eq!(types("mixte", "stop"), None, "une référence sans type : pas de type sur le rendez-vous");
    }

    /// **Un scope de test le dit dans ses champs ; les autres les ont vides.**
    #[test]
    fn un_scope_de_test_porte_sa_marque_les_autres_des_champs_vides() {
        let src = "pub fn add(a: u32) -> u32 { a }\n\n#[cfg(test)]\nmod tests {\n    use super::*;\n\n    #[test]\n    fn adds() {\n        assert_eq!(add(1), 1);\n    }\n}\n";
        let a = analyze("/virtual", vec![("t.rs".into(), src.into())]);
        let par_nom = |n: &str| a.scopes.iter().find(|s| s.name == n).unwrap_or_else(|| panic!("scope {n}"));
        let adds = par_nom("adds");
        assert_eq!((adds.test_role.as_str(), adds.test_certainty.as_str()), ("case", "certain"));
        assert_eq!(par_nom("tests").test_role, "suite");
        let add = par_nom("add");
        assert!(add.test_role.is_empty() && add.test_certainty.is_empty() && add.test_name.is_empty());
        let data = add.data();
        assert_eq!(data.get("test_role"), Some(&s("")), "vide et non nul");
    }

    /// **Un accès de champ ne prend pas de rendez-vous avec une fonction
    /// homonyme.** `r.chunk` (un champ, `r` sans type lu) se reliait à la
    /// méthode `chunk`, `self.config` (un champ) à un scope `config` ; le banc
    /// des relations l'a montré (3 octobre 2026). Un appel par `self`, un
    /// chemin (`Outil::fabrique()`), un import gardent le leur.
    #[test]
    fn un_acces_de_champ_ne_prend_pas_de_rendez_vous() {
        let src = "pub struct S { config: u32 }\n\nimpl S {\n    pub fn lit(&self) -> u32 {\n        self.config\n    }\n    pub fn appelle(&self) -> u32 {\n        self.compute()\n    }\n}\n\npub fn somme(items: &[Item]) -> u32 {\n    items.iter().map(|r| r.chunk).sum()\n}\n\npub fn fabrique_un() -> u32 {\n    Outil::fabrique()\n}\n";
        let a = analyze("/virtual", vec![("s.rs".into(), src.into())]);
        let cle = |nom: &str| a.scopes.iter().find(|s| s.name == nom).unwrap_or_else(|| panic!("scope {nom}")).key.clone();
        let a_un = |scope: &str, nom: &str| a.pending.iter().any(|(k, n, _)| *k == cle(scope) && n == nom);
        assert!(!a_un("lit", "config"), "self.config est un champ : {:?}", a.pending);
        assert!(!a_un("somme", "chunk"), "r.chunk est un champ d'une variable sans type : {:?}", a.pending);
        assert!(a_un("appelle", "compute"), "self.compute() est un appel : {:?}", a.pending);
        assert!(a_un("fabrique_un", "fabrique"), "Outil::fabrique() est un chemin : {:?}", a.pending);
    }

    /// **Une arête d'usage porte comment on se sert de la cible, et où.**
    /// `twice` prend un `&Point` (ligne 13) : son `CONSUMES` vers `Point` dit
    /// « type » et la ligne ; une relation de structure ne porte rien.
    #[test]
    fn une_arete_d_usage_porte_son_genre_et_sa_ligne() {
        let a = analyze("/virtual", vec![("a.rs".into(), RUST_SRC.into())]);
        let twice = a.scopes.iter().find(|s| s.name == "twice").expect("twice");
        let points: Vec<&str> = a.scopes.iter().filter(|s| s.name == "Point").map(|s| s.key.as_str()).collect();
        let r = a.relations.iter()
            .find(|r| r.rel == "CONSUMES" && r.from_key == twice.key && points.contains(&r.to_key.as_str()))
            .expect("twice CONSUMES Point");
        let props = usage_properties(&r.sites);
        assert_eq!(props.get("usage"), Some(&s("type")), "sites : {:?}", r.sites);
        assert_eq!(props.get("line"), Some(&CypherValue::Int(13)), "sites : {:?}", r.sites);
        let structure = a.relations.iter().find(|r| r.rel == "DEFINED_IN").expect("un DEFINED_IN");
        assert!(structure.sites.is_empty() && usage_properties(&structure.sites).is_empty());
    }

    /// **L'usage retenu est le plus fort présent**, pas le plus fréquent :
    /// une arête qui appelle une fois et nomme le type trois fois est un appel.
    #[test]
    fn l_usage_retenu_est_le_plus_fort_present() {
        let site = |usage, line| UsageSite::at_line(usage, Some(line));
        let props = usage_properties(&[
            site(UsageKind::Type, 4),
            site(UsageKind::Type, 5),
            site(UsageKind::Call, 7),
            site(UsageKind::Other, 2),
        ]);
        assert_eq!(props.get("usage"), Some(&s("call")));
        assert_eq!(props.get("usages"), Some(&s("call,other,type")));
        assert_eq!(props.get("line"), Some(&CypherValue::Int(2)));
        let sans_ligne = usage_properties(&[UsageSite::at_line(UsageKind::Import, None)]);
        assert_eq!(sans_ligne.get("line"), Some(&CypherValue::Null), "la clé reste, pour le chemin COPY");
    }

    /// **Le contenu d'un scope est borné à ses propres octets, pas à ses lignes** (mesure de
    /// lucivy du 14 novembre 2026 : dans un bundle minifié d'une ligne, chaque fonction recevait la
    /// ligne entière, un même morceau de 133 Ko répété 484 fois, 844 Mo de trop). codeparsers donne
    /// l'empan du nœud (`node_start_byte`, `node_end_byte`) ; ses octets à la ligne restent ceux de
    /// `File`.
    #[test]
    fn le_contenu_d_un_scope_est_borne_a_ses_octets() {
        let src = "function a(){return 1}function b(){return 2}\n";
        let a = analyze("/virtual", vec![("bundle.js".into(), src.into())]);
        let contenu = |nom: &str| a.scopes.iter().find(|s| s.name == nom).unwrap_or_else(|| panic!("scope {nom}")).content.clone();
        assert_eq!(contenu("a"), "function a(){return 1}");
        assert_eq!(contenu("b"), "function b(){return 2}");
    }

    /// **Un scope qui occupe ses lignes entières garde son texte** : sur du code ordinaire, le
    /// contenu ne change pas, et l'adresse de sa version non plus.
    #[test]
    fn un_scope_de_lignes_entieres_garde_son_texte() {
        let src = "fn un() -> u32 {\n    1\n}\n\nfn deux() -> u32 {\n    let x = 2;\n    x\n}\n";
        let a = analyze("/virtual", vec![("lib.rs".into(), src.into())]);
        let deux = a.scopes.iter().find(|s| s.name == "deux").expect("deux");
        assert_eq!(deux.content, "fn deux() -> u32 {\n    let x = 2;\n    x\n}");
    }

    /// **Un scope embarque son texte propre, pas celui de ses enfants.** Un
    /// `impl` à deux méthodes garde ses deux signatures et aucun corps ; une
    /// méthode garde tout son texte, signature comprise ; le module qui
    /// contient l'impl ne voit que la ligne `impl`.
    #[test]
    fn un_scope_embarque_son_texte_propre_pas_celui_de_ses_enfants() {
        let src = "mod calcul {\n    pub struct Compteur { n: u32 }\n\n    impl Compteur {\n        pub fn inc(&mut self) {\n            self.n += 1;\n        }\n\n        pub fn total(&self) -> u32 {\n            let f = |x: u32| x * 2;\n            f(self.n)\n        }\n    }\n}\n";
        let a = analyze("/virtual", vec![("c.rs".into(), src.into())]);
        let par_nom = |nom: &str| a.scopes.iter().find(|s| s.name == nom).unwrap_or_else(|| panic!("scope {nom}"));
        let imp = a.scopes.iter().find(|s| s.content.starts_with("impl Compteur")).expect("l'impl");
        assert!(imp.content.contains("pub fn inc(&mut self) {"), "{}", imp.content);
        assert!(imp.content.contains("pub fn total(&self) -> u32 {"), "{}", imp.content);
        assert!(!imp.content.contains("self.n += 1"), "le corps d'une méthode n'est pas dans l'impl : {}", imp.content);
        assert!(imp.content.contains("…"), "{}", imp.content);
        let inc = par_nom("inc");
        assert!(inc.content.starts_with("pub fn inc"), "la méthode garde sa signature : {}", inc.content);
        assert!(inc.content.contains("self.n += 1"), "{}", inc.content);
        let total = par_nom("total");
        assert!(total.content.contains("|x: u32| x * 2"), "une fermeture fait partie du corps : {}", total.content);
        let m = par_nom("calcul");
        assert!(m.content.contains("impl Compteur {"), "{}", m.content);
        assert!(!m.content.contains("pub fn inc"), "le module ne voit que la ligne impl : {}", m.content);
    }

    /// **Les replis rendent les lignes du fichier.** Dans l'`impl`, chaque
    /// méthode tient en une ligne : `folds` dit laquelle et l'empan qu'elle
    /// remplace. Pour tout scope aux lignes connues, chaque ligne non repliée
    /// de `content` est bien celle du fichier à la position calculée.
    #[test]
    fn les_replis_rendent_les_lignes_du_fichier() {
        let src = "mod calcul {\n    pub struct Compteur { n: u32 }\n\n    impl Compteur {\n        pub fn inc(&mut self) {\n            self.n += 1;\n        }\n\n        pub fn total(&self) -> u32 {\n            let f = |x: u32| x * 2;\n            f(self.n)\n        }\n    }\n}\n";
        let a = analyze("/virtual", vec![("c.rs".into(), src.into()), ("a.rs".into(), RUST_SRC.into())]);
        let imp = a.scopes.iter().find(|s| s.content.starts_with("impl Compteur")).expect("l'impl");
        assert_eq!(imp.start_line, 4);
        assert_eq!(imp.folds, "1:5-7,3:9-12");
        for (fichier, texte) in [("c.rs", src), ("a.rs", RUST_SRC)] {
            let lignes: Vec<&str> = texte.lines().collect();
            // Le chemin rangé est relatif à la racine : sans scope trouvé, la
            // boucle ne vérifierait rien (elle cherchait « /virtual/… »).
            assert!(a.scopes.iter().any(|s| s.file_path == fichier), "des scopes de {fichier}");
            for s in a.scopes.iter().filter(|s| s.file_path == fichier && s.folds != "?") {
                let replis: Vec<(usize, usize, usize)> = s.folds.split(',').filter(|m| !m.is_empty()).map(|m| {
                    let (l, e) = m.split_once(':').unwrap();
                    let (d, f) = e.split_once('-').unwrap();
                    (l.parse().unwrap(), d.parse().unwrap(), f.parse().unwrap())
                }).collect();
                for (k, ligne) in s.content.lines().enumerate() {
                    let n = s.start_line + k + replis.iter().filter(|(l, _, _)| *l < k).map(|(_, d, f)| f - d).sum::<usize>();
                    let attendu = lignes[n - 1].trim();
                    if replis.iter().any(|(l, _, _)| *l == k) {
                        assert!(ligne.trim().starts_with(attendu.trim_end_matches('{').trim()), "{} ligne {k} : {ligne:?} / {attendu:?}", s.name);
                    } else {
                        assert_eq!(ligne.trim(), attendu, "{} ligne {k} → fichier {n}", s.name);
                    }
                }
            }
        }
    }

    #[test]
    fn analyze_yields_files_scopes_and_relations_by_key() {
        let a = analyze(
            "/virtual",
            vec![
                ("a.rs".into(), RUST_SRC.into()),
                // Depuis le 30 août 2026, un fichier sans grammaire **entre**.
                ("README.md".into(), "# un titre\n".into()),
                // Ce qui sort encore, et pourquoi : un artefact de build.
                ("Cargo.lock".into(), "[[package]]\n".into()),
            ],
        );
        assert_eq!(a.files.len(), 2, "le code et le texte entrent, l'artefact non");
        let rs = a.files.iter().find(|f| f.path.ends_with("a.rs")).expect("a.rs");
        // L'identité d'un fichier est son chemin **relatif à la racine de sa
        // source, en « / »** (11 octobre 2026, `workspace_path`) ; l'absolu
        // ne reste que dans `absolute_path`.
        assert_eq!(rs.path, "a.rs");
        assert_eq!(rs.absolute_path, "/virtual/a.rs");
        assert_eq!(rs.source, LOCAL_SOURCE);
        assert_eq!(rs.language, "rust");
        assert!(!rs.content_hash.is_empty());

        // ── Le fichier sans grammaire : un File, un Scope, une arête ──────
        let md = a.files.iter().find(|f| f.path.ends_with("README.md")).expect("README.md entre dans l'index");
        // Le même vocabulaire que le code : `markdown`, pas `md`.
        assert_eq!(md.language, "markdown");
        let texte = a.scopes.iter().find(|s| s.scope_type == "texte_brut").expect("un scope texte_brut");
        assert_eq!(texte.file_path, "README.md");
        assert_eq!(texte.language, "markdown");
        assert_eq!(texte.start_byte, 0);
        assert_eq!(texte.end_byte, "# un titre\n".len(), "le scope couvre tout le fichier");
        assert!(texte.signature.is_empty(), "pas de signature inventée");
        assert!(
            a.relations.iter().any(|r| r.rel == "DEFINED_IN" && r.from_key == texte.key && r.to_key == "README.md"),
            "le scope texte est relié à son fichier"
        );
        // Rien d'autre : pas de rendez-vous, il n'y a aucun nom à résoudre.
        assert!(!a.pending.iter().any(|(k, _, _)| *k == texte.key), "un texte ne prend pas de rendez-vous");

        // ── Ce qui est écarté le dit ──────────────────────────────────────
        assert_eq!(a.skipped.len(), 1, "{:?}", a.skipped);
        // Retrouvé par son nom, pas par son rang : ce qu'on veut dire est
        // « le verrou a été écarté », pas « le premier écarté est le verrou ».
        // Le jour où un second fichier sort, une assertion accrochée au rang
        // lirait la ligne d'à côté au lieu d'échouer.
        let (chemin, raison) =
            a.skipped.iter().find(|(c, _)| c.ends_with("Cargo.lock")).expect("le verrou est écarté");
        assert!(chemin.ends_with("Cargo.lock"));
        assert!(!raison.is_empty(), "un refus se nomme");

        let names: Vec<&str> = a.scopes.iter().map(|s| s.name.as_str()).collect();
        let norm = a.scopes.iter().find(|s| s.name == "norm").unwrap_or_else(|| panic!("norm not in {names:?}"));
        assert_eq!(norm.scope_type, "method");
        assert!(norm.end_byte > norm.start_byte);
        assert!(RUST_SRC[norm.start_byte..norm.end_byte].contains("fn norm"));
        assert!(a.relations.iter().any(|r| r.rel == "DEFINED_IN" && r.from_key == norm.key && r.to_entity == FILE && r.to_key == "a.rs"),
            "{:?}", a.relations.iter().map(|r| (&r.rel, &r.from_entity, &r.to_entity)).collect::<Vec<_>>());
        let twice = a.scopes.iter().find(|s| s.name == "twice").expect("twice");
        let named = |k: &str| a.scopes.iter().find(|s| s.key == k).map(|s| s.name.clone()).unwrap_or_else(|| k.to_string());
        let edges: Vec<String> = a.relations.iter().map(|r| format!("{} {} {}", named(&r.from_key), r.rel, if r.to_entity == SCOPE { named(&r.to_key) } else { r.to_key.clone() })).collect();
        // `p.norm()` sur un paramètre n'est pas résolu (pas d'inférence de
        // type) ; l'usage du type `Point` par `twice` l'est, et la hiérarchie.
        let point_struct = a.scopes.iter().find(|s| s.name == "Point" && s.scope_type == "class").expect("struct Point");
        assert!(a.relations.iter().any(|r| r.rel == "CONSUMES" && r.from_key == twice.key && r.to_key == point_struct.key),
            "twice CONSUMES Point expected; edges: {edges:#?}");
        assert!(a.relations.iter().any(|r| r.rel == "PARENT_OF" && r.to_key == norm.key), "Point PARENT_OF norm; edges: {edges:#?}");
        assert!(a.relations.iter().all(|r| a.scopes.iter().any(|s| s.key == r.from_key)), "every from is a known scope");
    }

    #[test]
    fn schema_is_consistent_with_records() {
        for (cfg, data) in [
            (file_config(), FileRecord::default().data()),
            (scope_config(default_scope_chunking()), ScopeRecord::default().data()),
            (library_config(), LibraryRecord::default().data()),
        ] {
            cfg.validate().unwrap();
            for k in data.keys() {
                assert!(cfg.fields.contains_key(k), "record field '{k}' missing from schema");
            }
            for h in cfg.hashsafe.as_ref().unwrap() {
                assert!(data.contains_key(h), "hashsafe field '{h}' missing from record");
            }
        }
    }
}

#[cfg(test)]
mod own_source_tests {
    /// Parse notre propre `src/dataflow/` — sans base, sans nœud : isole le
    /// parseur. Ignoré par défaut (quelques secondes), lancé explicitement.
    #[test]
    #[ignore]
    fn analyze_own_dataflow_dir_does_not_crash() {
        let root = format!("{}/src/dataflow", env!("CARGO_MANIFEST_DIR"));
        let sources = super::read_sources(&root).unwrap();
        eprintln!("{} sources", sources.len());
        for (path, content) in &sources {
            eprintln!("  parsing {path} ({} bytes)", content.len());
            let a = super::analyze(&root, vec![(path.clone(), content.clone())]);
            eprintln!("    {} scopes, {} skipped", a.scopes.len(), a.skipped.len());
        }
        eprintln!("all together:");
        let a = super::analyze(&root, sources);
        eprintln!("  {} files, {} scopes, {} relations ({} dropped), {} skipped, parse {} ms, relations {} ms",
            a.files.len(), a.scopes.len(), a.relations.len(), a.relations_dropped, a.skipped.len(), a.parse_ms, a.relation_ms);
        assert!(a.relations.len() > 200);
        // Histogramme : par type, puis les cibles les plus reliées.
        let mut by_type: std::collections::BTreeMap<&str, usize> = Default::default();
        let mut by_target: std::collections::HashMap<String, usize> = Default::default();
        let name_of = |e: &str, k: &str| -> String {
            if e == super::SCOPE { a.scopes.iter().find(|s| s.key == k).map(|s| format!("{}:{}", s.scope_type, s.name)).unwrap_or_else(|| k.to_string()) } else { format!("{e}:{k}") }
        };
        for r in &a.relations {
            *by_type.entry(r.rel.as_str()).or_default() += 1;
            if r.rel == "CONSUMES" { *by_target.entry(name_of(&r.to_entity, &r.to_key)).or_default() += 1; }
        }
        eprintln!("by type: {by_type:?}");
        let mut top: Vec<_> = by_target.into_iter().collect();
        top.sort_by(|x, y| y.1.cmp(&x.1));
        eprintln!("top CONSUMES targets: {:?}", &top[..top.len().min(25)]);
        let distinct_targets = a.relations.iter().filter(|r| r.rel == "CONSUMES").map(|r| &r.to_key).collect::<std::collections::HashSet<_>>().len();
        eprintln!("CONSUMES: {} edges → {} distinct targets", by_type.get("CONSUMES").copied().unwrap_or(0), distinct_targets);
        let mut by_source_type: std::collections::BTreeMap<String, usize> = Default::default();
        let mut dup_through_nesting = 0usize;
        let scope_of = |k: &str| a.scopes.iter().find(|s| s.key == k);
        for r in a.relations.iter().filter(|r| r.rel == "CONSUMES") {
            if let Some(src) = scope_of(&r.from_key) {
                *by_source_type.entry(src.scope_type.clone()).or_default() += 1;
                // même cible depuis un scope enfant du même fichier ?
                if a.relations.iter().any(|o| o.rel == "CONSUMES" && o.to_key == r.to_key && o.from_key != r.from_key
                    && scope_of(&o.from_key).map_or(false, |c| c.file_path == src.file_path && c.start_line >= src.start_line && c.end_line <= src.end_line && (c.start_line, c.end_line) != (src.start_line, src.end_line))) {
                    dup_through_nesting += 1;
                }
            }
        }
        let mut by_scope_type: std::collections::BTreeMap<String, usize> = Default::default();
        for sc in &a.scopes { *by_scope_type.entry(sc.scope_type.clone()).or_default() += 1; }
        eprintln!("scopes by type: {by_scope_type:?}");
        let lambdas: Vec<String> = a.scopes.iter().filter(|s| s.scope_type == "lambda").take(6).map(|s| format!("{}@{}:{} parent={}", s.name, s.file_path, s.start_line, s.parent_name)).collect();
        eprintln!("lambda samples: {lambdas:?}");
        eprintln!("CONSUMES by source type: {by_source_type:?}");
        eprintln!("CONSUMES also emitted by an enclosed child scope (nesting duplicates): {dup_through_nesting}");
    }
}

#[cfg(test)]
mod tests_vocabulaire {
    use super::*;

    /// **Un genre de scope qui n'est pas dans la carte n'est pas filtrable.**
    ///
    /// `scope_type` est indexé, donc `search(filter="scope_type != 'texte_brut'")`
    /// marche — mais seulement pour qui sait que `texte_brut` existe. Ce test
    /// tient la promesse : ajouter une variante à `ScopeInfoType` sans
    /// l'annoncer casse ici, pas chez un agent qui filtre dans le vide.
    #[test]
    fn le_vocabulaire_de_scope_type_couvre_tous_les_genres() {
        let cfg = scope_config(default_scope_chunking());
        let declares = cfg.fields["scope_type"].values.clone().expect("scope_type déclare ses valeurs");

        use codeparsers::scope_extraction::types::ScopeInfoType as T;
        let tous = [
            T::Class, T::Interface, T::Function, T::Method, T::Enum, T::TypeAlias,
            T::Namespace, T::Module, T::Variable, T::Lambda, T::Constant, T::Block,
            T::TexteBrut,
        ];
        for genre in &tous {
            let nom = scope_type_name(genre);
            assert!(declares.iter().any(|v| v == nom), "le genre '{nom}' n'est pas dans le vocabulaire déclaré");
        }
        assert_eq!(declares.len(), tous.len(), "le vocabulaire annonce un genre qui n'existe pas");
    }

    /// Les deux vocabulaires de `language` avaient divergé : le code portait des
    /// noms (`rust`, `cpp`), le texte des extensions brutes (`md`, `sh`). Un
    /// agent qui a appris l'un échouait silencieusement sur l'autre.
    #[test]
    fn language_ne_porte_qu_un_vocabulaire() {
        assert_eq!(texte_language_name("notes/README.md"), "markdown");
        assert_eq!(texte_language_name("deploy.sh"), "shell");
        assert_eq!(texte_language_name("ci.yml"), "yaml");
        assert_eq!(texte_language_name("q.cypher"), "cypher");
        // Un langage qu'on ne sait pas parser garde son nom : c'est
        // `scope_type` qui dit qu'on ne l'a pas lu, pas `language`.
        assert_eq!(texte_language_name("Value.java"), "java");
        // Une extension inconnue se rend telle quelle plutôt que « unknown ».
        assert_eq!(texte_language_name("truc.zzz"), "zzz");
    }

    /// La politique se lit dans un seul sens, et chaque refus se nomme.
    #[test]
    fn le_verdict_dit_toujours_pourquoi() {
        assert!(matches!(verdict("src/main.rs", 100), Verdict::Code));
        assert!(matches!(verdict("README.md", 100), Verdict::Texte));
        assert!(matches!(verdict("Cargo.lock", 100), Verdict::Ecarte(_)));
        assert!(matches!(verdict("data/big.csv", 100), Verdict::Ecarte(_)));
        assert!(matches!(verdict("app.min.js", 100), Verdict::Ecarte(_)));
        assert!(matches!(verdict("Makefile", 100), Verdict::Ecarte(_)));
        // Le seuil ne s'applique qu'au texte : un fichier de code de 200 Kio
        // reste du code, on sait le lire.
        assert!(matches!(verdict("gros.rs", 200 * 1024), Verdict::Code));
        assert!(matches!(verdict("dump.md", 200 * 1024), Verdict::Ecarte(_)));
    }
}

#[cfg(test)]
mod tests_resolution {

    /// **Une racine relative n'est pas un corpus vide** (ticket du 4
    /// octobre, P3 de la stèle du produit) : `analyze("rel", …)` rendait zéro
    /// scope, sans erreur ni entrée dans `skipped`.
    #[test]
    fn une_racine_relative_n_est_pas_un_corpus_vide() {
        let a = super::analyze("racine/relative", vec![("a.rs".to_string(), "pub fn f() -> i32 {\n    1\n}\n".to_string())]);
        assert!(a.scopes.iter().any(|s| s.name == "f"), "le scope f est rendu : {:?}", a.scopes.iter().map(|s| &s.name).collect::<Vec<_>>());
        assert!(a.skipped.is_empty(), "rien d'écarté : {:?}", a.skipped);
        assert!(a.files.iter().all(|f| std::path::Path::new(&f.absolute_path).is_absolute()), "chemins absolus : {:?}", a.files.iter().map(|f| &f.absolute_path).collect::<Vec<_>>());
    }

    use super::*;

    fn mention(kind: &str, types: &[&str], imports: &[&str]) -> Mention {
        Mention {
            from: "run".into(),
            kind: kind.into(),
            usage: BTreeMap::new(),
            qualifier_types: types.iter().map(|t| t.to_string()).collect(),
            import_modules: imports.iter().map(|t| t.to_string()).collect(),
            self_types: Vec::new(),
            deferred: Vec::new(),
            untyped: false,
            reexport_from: String::new(),
        }
    }

    fn table(paires: &[(&str, &str)]) -> HashMap<String, String> {
        paires.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    fn ids(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn un_seul_definisseur_sans_rien_est_par_le_nom() {
        // La recette du ticket : `v.clear()` sans type lu, une seule `clear`.
        let m = mention("CONSUMES", &[], &[]);
        let t = choose_target(&m, &ids(&["clear@a.rs"]), &HashMap::new(), &HashMap::new(), &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, Some(("clear@a.rs".into(), Resolution::Name)));
        assert_eq!(Resolution::Name.as_str(), "nom");
    }

    #[test]
    fn un_seul_definisseur_designe_par_un_import_est_par_l_import() {
        let m = mention("CONSUMES", &[], &["crate::estimate"]);
        let fichiers = table(&[("rate", "/p/src/estimate.rs")]);
        let t = choose_target(&m, &ids(&["rate"]), &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, Some(("rate".into(), Resolution::Import)));
        // Un import qui ne désigne pas son fichier ne confirme rien.
        let ailleurs = mention("CONSUMES", &[], &["crate::autre"]);
        let t = choose_target(&ailleurs, &ids(&["rate"]), &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, Some(("rate".into(), Resolution::Name)));
    }

    #[test]
    fn le_type_lu_choisit_et_reste_seul_juge() {
        let parents = table(&[("run@node", "Node<'a>"), ("run@reactor", "Reactor")]);
        let m = mention("CONSUMES", &["Node"], &[]);
        let t = choose_target(&m, &ids(&["run@node", "run@reactor"]), &parents, &HashMap::new(), &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, Some(("run@node".into(), Resolution::Type)));
        // Seul définisseur, mais d'un autre type : l'abstention.
        let t = choose_target(&m, &ids(&["run@reactor"]), &parents, &HashMap::new(), &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, None);
    }

    #[test]
    fn plusieurs_definisseurs_l_import_departage_sinon_abstention() {
        let fichiers = table(&[("get@a", "/p/src/a.rs"), ("get@b", "/p/src/b.rs")]);
        let definers = ids(&["get@a", "get@b"]);
        let m = mention("CONSUMES", &[], &["crate::b"]);
        assert_eq!(choose_target(&m, &definers, &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &[]), Some(("get@b".into(), Resolution::Import)));
        let rien = mention("CONSUMES", &[], &[]);
        assert_eq!(choose_target(&rien, &definers, &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &[]), None);
    }

    #[test]
    fn un_appel_par_chemin_dit_son_module() {
        assert_eq!(module_d_un_chemin("crate::a", "/p/src/b.rs").as_deref(), Some("crate::a"));
        // `super` depuis un fichier : le module parent, puis le reste.
        assert_eq!(module_d_un_chemin("super::x", "/p/src/dataflow/port.rs").as_deref(), Some("p/src/dataflow/x"));
        assert_eq!(module_d_un_chemin("super::x", "/p/src/dataflow/mod.rs").as_deref(), Some("p/src/x"));
        // `self` : un sous-module du fichier.
        assert_eq!(module_d_un_chemin("self::inner", "/p/outer.rs").as_deref(), Some("p/outer/inner"));
        assert!(module_designe_fichier("p/src/dataflow/x", "/p/src/dataflow/x.rs"));
        assert!(!module_designe_fichier("p/src/dataflow/x", "/p/src/x.rs"));
        // Un import JS/TS écrit avec son extension désigne son fichier.
        assert!(module_designe_fichier("./prepared_statement.js", "tools/wasm/src_js/prepared_statement.js"));
        assert!(module_designe_fichier("./query_result", "tools/wasm/src_js/query_result.js"));
        assert!(!module_designe_fichier("./prepared_statement.js", "tools/wasm/src_js/connection.js"));
        // Au-delà de la racine : rien.
        assert_eq!(module_d_un_chemin("super::super::super::x", "/p/b.rs"), None);
    }

    /// **Départager des homonymes** (« une relation douteuse se dit », 18 octobre 2026) : le même
    /// fichier, puis le même dossier, choisissent ; sinon une arête vers chacun, au-delà de la
    /// borne l'abstention ; un import qui n'en désigne aucun, rien ; une autre source n'est pas
    /// candidate ; une mention typée reste seule juge.
    #[test]
    fn une_resolution_ne_traverse_pas_les_langages() {
        let f = |x: &str| Some(x.to_string());
        assert!(meme_langage(f("/p/a.cpp").as_ref(), f("/p/include/a.h").as_ref()), "C++ et ses en-têtes");
        assert!(meme_langage(f("/p/a.ts").as_ref(), f("/p/b.js").as_ref()));
        assert!(!meme_langage(f("/p/a.cpp").as_ref(), f("/p/b.rs").as_ref()), "C++ vers Rust : non");
        assert!(!meme_langage(f("/p/run.py").as_ref(), f("/p/third_party/re2/regexp.h").as_ref()), "Python vers C++ : non");
        assert!(meme_langage(f("/p/templates/trace.mmd").as_ref(), f("/p/src/trace_nodes.rs").as_ref()), "un gabarit nomme son type Rust");
        assert!(!meme_langage(f("/p/src/a.rs").as_ref(), f("/p/templates/trace.mmd").as_ref()), "le code ne vise pas un gabarit par le nom");
        assert!(meme_langage(f("/p/Makefile").as_ref(), f("/p/b.rs").as_ref()) && meme_langage(None, f("/p/b.rs").as_ref()), "inconnu : rien ne restreint");
    }

    /// **Ce qu'un fichier C/C++ voit** (la visibilité par les #include, 25 octobre 2026) : un
    /// include se résout par suffixe, `../` depuis le dossier de l'includeur ; la fermeture suit
    /// les includes des includes ; un .cpp est visible par son en-tête de même nom ; une base sans
    /// le champ ne filtre rien.
    #[test]
    fn la_visibilite_suit_les_includes() {
        let mut inc = Inclusions::default();
        let poser = |inc: &mut Inclusions, f: &str, incs: Option<&[&str]>| {
            inc.includes.insert(f.to_string(), incs.map(|v| v.iter().map(|x| x.to_string()).collect()));
            inc.par_nom.entry(f.rsplit_once('/').unwrap().1.to_string()).or_default().push(f.to_string());
        };
        poser(&mut inc, "/p/src/main/db.cpp", Some(&["main/db.h", "../common/util.h", "vector"]));
        poser(&mut inc, "/p/src/include/main/db.h", Some(&["storage/table.h"]));
        poser(&mut inc, "/p/src/include/storage/table.h", Some(&[]));
        poser(&mut inc, "/p/src/storage/table.cpp", Some(&["storage/table.h"]));
        poser(&mut inc, "/p/src/common/util.h", Some(&[]));
        poser(&mut inc, "/p/src/other/util.h", Some(&[]));
        poser(&mut inc, "/p/src/other/helper.cpp", Some(&[]));
        poser(&mut inc, "/p/old/legacy.cpp", None);

        assert_eq!(inc.cibles("/p/src/main/db.cpp", "main/db.h"), vec!["/p/src/include/main/db.h"], "par suffixe");
        assert_eq!(inc.cibles("/p/src/main/db.cpp", "../common/util.h"), vec!["/p/src/common/util.h"], "../ depuis le dossier de l'includeur");
        assert_eq!(inc.cibles("/p/src/main/db.cpp", "util.h").len(), 2, "un include ambigu les désigne tous");
        assert!(inc.cibles("/p/src/main/db.cpp", "vector").is_empty(), "une std non indexée ne désigne rien");
        assert!(inc.cibles("/p/src/main/db.cpp", "able.h").is_empty(), "un suffixe se coupe à un /");

        let vue = inc.vue("/p/src/main/db.cpp").unwrap();
        assert!(vue.fichiers.contains("/p/src/main/db.cpp"), "un fichier se voit");
        assert!(vue.fichiers.contains("/p/src/include/storage/table.h"), "la fermeture suit les includes des includes");
        assert!(!vue.fichiers.contains("/p/src/other/util.h"), "un homonyme non inclus n'est pas vu");
        assert!(vue.par_entete("/p/src/storage/table.cpp"), "un .cpp est vu par son en-tête de même nom");
        assert!(!vue.par_entete("/p/src/other/helper.cpp"), "un .cpp sans en-tête inclus ne l'est pas");
        assert!(!vue.par_entete("/p/src/include/storage/table.h"), "par_entete ne vaut que pour une source");
        assert!(inc.vue("/p/old/legacy.cpp").is_none(), "une base sans le champ ne filtre rien");
        assert!(inc.vue("/p/inconnu.cpp").is_none());

        // **Une base mi-réanalysée** (relecture de l'arbre principal, 25 octobre 2026) : a.cpp est
        // connu, mais b.h, qu'il inclut, a ses includes encore nuls ; c.h, que b.h inclut, définit
        // helper. La fermeture est incomplète : elle ne filtre rien, au lieu d'abstenir helper.
        poser(&mut inc, "/q/a.cpp", Some(&["b.h"]));
        poser(&mut inc, "/q/b.h", None);
        poser(&mut inc, "/q/c.h", Some(&[]));
        assert!(inc.vue("/q/a.cpp").is_none(), "une fermeture qui touche des includes inconnus ne filtre rien");
    }

    /// **La visibilité par la déclaration** (la forme exacte, pas 2) : une méthode se voit par sa
    /// classe déclarante dans la fermeture, une fonction libre par le scope de fichier qui la
    /// déclare ; le JSON se relit, un nom qui vaut un `kind` (`function`) ne trouve rien par lui.
    #[test]
    fn un_definisseur_se_voit_par_sa_declaration() {
        assert_eq!(
            noms_declares(r#"[{"name":"drop_it","line":4,"signature":"int drop_it();","kind":"method"},{"name":"n","line":5,"signature":"","kind":"field"}]"#),
            ["drop_it".to_string()].into(),
            "un champ n'est pas une déclaration de fonction"
        );
        assert!(noms_declares(r#"[{"name":"aire","line":2,"signature":"double aire();","kind":"function"}]"#).get("function").is_none(), "« function » est un kind, pas un nom déclaré");
        let mut vue = Vue::default();
        vue.fichiers.insert("t/transformer.h".into());
        let mut d = Declarants::default();
        d.par_conteneur.insert("Transformer".into(), vec![("t/transformer.h".into(), ["drop_it".to_string()].into())]);
        d.par_conteneur.insert("Other".into(), vec![("o/other.h".into(), ["drop_it".to_string()].into())]);
        d.libres.insert("compute2".into(), vec!["t/transformer.h".into()]);
        assert!(d.voit(&vue, "drop_it", "Transformer"), "la classe déclarante est dans la fermeture");
        assert!(!d.voit(&vue, "drop_it", "Other"), "la classe d'un homonyme ne l'est pas");
        assert!(!d.voit(&vue, "transform", "Transformer"), "un nom que la classe ne déclare pas");
        assert!(d.voit(&vue, "compute2", ""), "une fonction libre par son prototype");
        assert!(!d.voit(&vue, "function", ""), "une fonction libre nommée « function », non déclarée dans la fermeture, reste invisible");
    }

    #[test]
    fn departager_ne_devine_pas() {
        let origine = |ids: &[&str]| -> HashMap<String, (String, String)> { ids.iter().map(|i| (i.to_string(), ("src".to_string(), "depot".to_string()))).collect() };
        let m = mention("CONSUMES", &[], &[]);
        let fichiers = table(&[("run", "/p/a/x.rs"), ("h1", "/p/a/x.rs"), ("h2", "/p/a/y.rs"), ("h3", "/p/b/z.rs")]);
        let tous = origine(&["run", "h1", "h2", "h3"]);
        // Ni le même fichier ni le même dossier ne choisissent (« ne se devine pas ») : à la
        // borne 1, plusieurs candidats sont une abstention comptée ; au-delà, une arête vers chacun.
        assert!(matches!(departager(&m, &ids(&["h1", "h2", "h3"]), &fichiers, &tous, 1), Choix::Trop(3)));
        assert!(matches!(departager(&m, &ids(&["h1", "h2"]), &fichiers, &tous, 8), Choix::Plusieurs(ref v) if v.len() == 2));
        // Une autre source n'est pas candidate ; le seul qui reste n'est pas désigné pour autant
        // (une devinette), sauf par un import qui le nomme.
        let mut ailleurs = tous.clone();
        ailleurs.insert("h2".into(), ("autre".into(), "depot".into()));
        assert!(matches!(departager(&m, &ids(&["h1", "h2"]), &fichiers, &ailleurs, 1), Choix::Trop(2)));
        let par_import = mention("CONSUMES", &[], &["p::a::x"]);
        assert!(matches!(departager(&par_import, &ids(&["h1", "h2"]), &fichiers, &ailleurs, 1), Choix::Un(ref d, Resolution::Import) if d == "h1"));
        // Un import qui ne désigne aucun d'eux : rien.
        let importe = mention("CONSUMES", &[], &["ailleurs"]);
        assert!(matches!(departager(&importe, &ids(&["h1", "h2"]), &fichiers, &tous, 8), Choix::Rien));
        // Une mention typée, un parent : seuls juges, jamais départagés ici.
        assert!(matches!(departager(&mention("CONSUMES", &["T"], &[]), &ids(&["h1", "h2"]), &fichiers, &tous, 8), Choix::Rien));
        assert!(matches!(departager(&mention("HAS_PARENT", &[], &[]), &ids(&["h1", "h2"]), &fichiers, &tous, 8), Choix::Rien));
    }

    /// **La méthode propre passe avant celle d'un trait** (19 octobre 2026) : `catalog.get(…)`,
    /// typé `Catalog`, vise `Catalog::get` et non le `get` de `impl ReadCatalog for Catalog`. Seule,
    /// la méthode de trait reste retenue ; deux méthodes propres de même type restent une abstention.
    #[test]
    fn la_methode_propre_passe_avant_celle_du_trait() {
        let parents = table(&[("get@catalog", "Catalog"), ("get@read_view", "Catalog"), ("get@autre", "Postures")]);
        let de_trait: std::collections::HashSet<String> = ["get@read_view".to_string()].into();
        let m = mention("CONSUMES", &["Catalog"], &[]);
        let tous = ids(&["get@catalog", "get@read_view", "get@autre"]);
        assert_eq!(choose_target(&m, &tous, &parents, &HashMap::new(), &HashMap::new(), &de_trait, &[]), Some(("get@catalog".into(), Resolution::Type)));
        assert_eq!(choose_target(&m, &tous, &parents, &HashMap::new(), &HashMap::new(), &Default::default(), &[]), None, "sans la marque, deux du même type : rien");
        assert_eq!(choose_target(&m, &ids(&["get@read_view", "get@autre"]), &parents, &HashMap::new(), &HashMap::new(), &de_trait, &[]), Some(("get@read_view".into(), Resolution::Type)), "seule, la méthode de trait est retenue");
        let deux_propres = table(&[("a", "Catalog"), ("b", "Catalog")]);
        assert_eq!(choose_target(&m, &ids(&["a", "b"]), &deux_propres, &HashMap::new(), &HashMap::new(), &de_trait, &[]), None);
        // Par `self` aussi.
        let par_self = Mention { self_types: vec!["Catalog".into()], ..mention("CONSUMES", &[], &[]) };
        assert_eq!(choose_target(&par_self, &tous, &parents, &HashMap::new(), &HashMap::new(), &de_trait, &[]), Some(("get@catalog".into(), Resolution::Type)));
    }

    #[test]
    fn self_prefere_le_type_englobant_sans_exclure_l_heritage() {
        let parents = table(&[("new@foo", "Foo"), ("new@bar", "Bar")]);
        let par_self = |englobant: &str| Mention { self_types: vec![englobant.to_string()], ..mention("CONSUMES", &[], &[]) };
        // `Self::new()` dans `impl Foo`, `new` défini pour Foo et Bar : Foo.
        let t = choose_target(&par_self("Foo"), &ids(&["new@foo", "new@bar"]), &parents, &HashMap::new(), &HashMap::new(), &Default::default(), &[]);
        assert_eq!(t, Some(("new@foo".into(), Resolution::Type)));
        // `self.f()` dans une méthode par défaut du trait `Outil`, `f` défini
        // par deux impls : le trait ne choisit pas au hasard.
        let parents2 = table(&[("f@a", "A"), ("f@b", "B")]);
        assert_eq!(choose_target(&par_self("Outil"), &ids(&["f@a", "f@b"]), &parents2, &HashMap::new(), &HashMap::new(), &Default::default(), &[]), None);
        // … et s'il n'y en a qu'un : la règle d'avant, par le nom.
        assert_eq!(choose_target(&par_self("Outil"), &ids(&["f@a"]), &parents2, &HashMap::new(), &HashMap::new(), &Default::default(), &[]), Some(("f@a".into(), Resolution::Name)));
    }

    #[test]
    fn le_parent_est_un_conteneur() {
        let genres = table(&[("Foo@class", "class"), ("Foo@ctor", "method"), ("Foo@ns", "namespace")]);
        let m = mention("HAS_PARENT", &[], &[]);
        // Le constructeur homonyme n'est pas un parent.
        let t = choose_target(&m, &ids(&["Foo@class", "Foo@ctor"]), &HashMap::new(), &HashMap::new(), &genres, &Default::default(), &[]);
        assert_eq!(t, Some(("Foo@class".into(), Resolution::Name)));
        // Deux conteneurs sans import : l'abstention ; l'import départage.
        let deux = ids(&["Foo@class", "Foo@ns"]);
        assert_eq!(choose_target(&m, &deux, &HashMap::new(), &HashMap::new(), &genres, &Default::default(), &[]), None);
        let fichiers = table(&[("Foo@class", "/p/foo.h"), ("Foo@ns", "/p/ns.h")]);
        let par_import = mention("HAS_PARENT", &[], &["foo"]);
        assert_eq!(choose_target(&par_import, &deux, &HashMap::new(), &fichiers, &genres, &Default::default(), &[]), Some(("Foo@class".into(), Resolution::Import)));
    }

    /// **Les réexportations** : le module source se résout depuis le module
    /// qui réexporte, et un import qui désigne `dataflow/mod.rs` atteint la
    /// définition de `dataflow/runtime.rs` par son `pub use`.
    #[test]
    fn un_import_suit_les_reexportations() {
        assert_eq!(joindre_les_modules("crate::dataflow", "runtime"), "crate::dataflow::runtime");
        assert_eq!(joindre_les_modules("crate::dataflow", "self::runtime"), "crate::dataflow::runtime");
        assert_eq!(joindre_les_modules("crate::dataflow::noeuds", "super::runtime"), "crate::dataflow::runtime");
        assert_eq!(joindre_les_modules("crate::dataflow", "crate::ailleurs"), "crate::ailleurs");
        let fichiers: HashMap<String, String> = [
            ("E@runtime".to_string(), "/p/src/dataflow/runtime.rs".to_string()),
            ("E@autre".to_string(), "/p/src/autre.rs".to_string()),
        ]
        .into_iter()
        .collect();
        let definers = ids(&["E@runtime", "E@autre"]);
        let reexports = vec![("/p/src/dataflow/mod.rs".to_string(), "runtime".to_string())];
        let m = Mention { import_modules: vec!["crate::dataflow".into()], ..mention("CONSUMES", &[], &[]) };
        assert_eq!(choose_target(&m, &definers, &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &reexports), Some(("E@runtime".into(), Resolution::Import)));
        assert_eq!(choose_target(&m, &definers, &HashMap::new(), &fichiers, &HashMap::new(), &Default::default(), &[]), None, "sans la réexportation, rien");
    }
}

/// **Une base d'avant s'ouvre avec les colonnes neuves de `Scope`** (15 novembre 2026, condition de
/// l'orchestration au lot de l'appartenance) : `parent_path` et `extends_type` s'ajoutent par la migration
/// additive des champs déclarés, sans refus. Elle passe par `alter_add_column_default` avec le défaut typé
/// du dialecte (`''` pour un texte) — le même mécanisme que 2a′-1 : une ligne écrite avant les lit `''`.
#[cfg(all(test, feature = "rag3db-native"))]
mod tests_des_colonnes_neuves {
    use super::*;

    #[test]
    fn une_base_d_avant_s_ouvre_et_lit_les_colonnes_neuves_vides() {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        // La base d'avant : le schéma de code sans les deux champs, et une ligne écrite sous lui.
        let (mut entities, mut relations) = schema_configs(default_scope_chunking());
        let scope = entities.get_mut(SCOPE).unwrap();
        assert!(scope.fields.remove("parent_path").is_some() && scope.fields.remove("extends_type").is_some());
        for name in [FILE, SCOPE, LIBRARY, SYMBOL] {
            cat.register_entity(name, entities.remove(name).unwrap()).unwrap();
        }
        for (name, _, _) in RELATIONS {
            let relation = relations.remove(name).unwrap();
            cat.register_keyed_relation(name, &relation.from, &relation.to, relation.properties.unwrap_or_default(), relation.key).unwrap();
        }
        cat.execute_raw("CREATE (s:Scope {_uuid: 'uuid-avant', key: 'avant', name: 'ancien'})").unwrap();
        // La réouverture sous le schéma d'aujourd'hui : la migration additive pose les colonnes.
        register_code_schema_sans_versions(&mut cat, default_scope_chunking()).expect("une base d'avant s'ouvre sans refus");
        let r = cat.execute_raw("MATCH (s:Scope {key: 'avant'}) RETURN s.parent_path, s.extends_type, s.name").unwrap();
        assert_eq!(r.rows.len(), 1, "{:?}", r.rows);
        let ligne = &r.rows[0];
        assert_eq!(ligne[0], crate::connection::CypherValue::String(String::new()), "parent_path");
        assert_eq!(ligne[1], crate::connection::CypherValue::String(String::new()), "extends_type");
    }
}

#[cfg(all(test, feature = "rag3db-native"))]
mod tests_du_chemin_de_masse {
    use super::*;

    /// Sur une base à versions de scope, le chemin de masse du premier index retire et rebâtit
    /// l'index vectoriel des versions (`ScopeContent_Chunk`), là où vivent les vecteurs du code :
    /// sans lui, le premier index tenait le HNSW ligne à ligne, en silence.
    #[test]
    fn le_chemin_de_masse_rebatit_l_index_vectoriel_des_versions() {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        cat.ensure_embedding_model().unwrap();
        let tables: Vec<String> = cat.vector_indexes_of(&ENTITES_EN_MASSE).into_iter().map(|(t, _, _)| t).collect();
        assert!(tables.contains(&format!("{SCOPE_CONTENT}_Chunk")), "{tables:?}");
    }
}

/// **Les générations de l'ancre, 2a′-1 : la visibilité** (14 novembre 2026, page
/// `docs/everything-declarative/14-11-2026/03-le-pas-2a-prime-stocker-les-generations-sans-fuite.md`).
/// Une base neuve porte `_couche`, `_depuis` et `_jusqu_a` sur `Scope` et `File` ; une ligne n'est
/// visible que dans sa couche, à un rang où elle est vivante. Toutes les lignes écrites aujourd'hui
/// sont dans la couche du backend au rang 0 : le prédicat est toujours vrai pour elles.
#[cfg(all(test, feature = "rag3db-native"))]
mod tests_des_generations {
    use super::*;
    use crate::connection::{CypherValue, QueryParam};
    use rag3weaver_ir::{Column, Count, Direction, Hop, Predicate, Select};

    fn base_neuve() -> Catalog {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        let a = analyze("/virtual", vec![("lib.rs".into(), "fn un() -> u32 {\n    deux()\n}\n\nfn deux() -> u32 {\n    2\n}\n".into())]);
        cat.ingest_code(&a).unwrap();
        cat
    }

    fn texte(v: &CypherValue) -> String {
        match v { CypherValue::String(s) => s.clone(), autre => format!("{autre:?}") }
    }

    /// **Une base à versions monte aux générations** (2a′-2, la migration de la page 03, § 5) : une
    /// base de la forme `code-scope-v1/content`, peuplée, reçoit les trois colonnes et la génération 0,
    /// puis l'estampille. Toutes ses lignes sont de la génération 0 de la couche du backend, aucun
    /// uuid ne change, et elle se rouvre dans la forme à générations.
    #[test]
    fn une_base_a_versions_monte_aux_generations() {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        // Une base à versions, comme celles d'avant 2a′-1.
        cat.persist_meta_key(SCOPE_FORM_KEY, SCOPE_FORM_VERSIONS).unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        assert_eq!(scope_form(&cat).unwrap(), ScopeForm::Versions);
        let a = analyze("/virtual", vec![("lib.rs".into(), "fn un() -> u32 {\n    deux()\n}\n\nfn deux() -> u32 {\n    2\n}\n".into())]);
        cat.ingest_code(&a).unwrap();
        let uuids = |cat: &Catalog| -> Vec<String> {
            let r = cat.conn().execute("MATCH (s:Scope) RETURN s._uuid ORDER BY s._uuid").unwrap();
            r.rows.iter().map(|l| texte(&l[0])).collect()
        };
        let avant = uuids(&cat);
        assert!(!avant.is_empty());

        migrer_vers_les_generations(&mut cat).expect("la migration");
        assert_eq!(scope_form(&cat).unwrap(), ScopeForm::Generations);
        assert_eq!(uuids(&cat), avant, "aucun uuid ne change");
        let r = cat
            .conn()
            .execute("MATCH (s:Scope) RETURN s._couche, s._depuis, s._jusqu_a IS NULL, count(*)")
            .unwrap();
        assert_eq!(
            r.rows,
            vec![vec![CypherValue::String(COUCHE_DU_BACKEND.into()), CypherValue::Int(0), CypherValue::Bool(true), CypherValue::Int(avant.len() as i64)]],
            "toutes les lignes sont de la génération 0 de la couche du backend"
        );
        let g = cat.conn().execute(&format!("MATCH (g:{}) RETURN g.couche, g.rang", crate::generations::TABLE)).unwrap();
        assert_eq!(g.rows, vec![vec![CypherValue::String(COUCHE_DU_BACKEND.into()), CypherValue::Int(0)]]);
        assert!(cat.generations.is_some(), "la visibilité est posée sans rouvrir");
        // Rouverte, elle reste à générations : un second enregistrement du schéma ne réécrit rien.
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        assert_eq!(scope_form(&cat).unwrap(), ScopeForm::Generations);
        // Une base déjà à générations, ou sans versions, n'est pas migrée par cette voie.
        assert!(migrer_vers_les_generations(&mut cat).is_err());
    }

    /// **Témoin 4, le prédicat** : une ligne d'une autre couche, et une ligne retirée au rang 0, ne
    /// sont vues ni par une sélection, ni par un compte, ni au bout d'un saut.
    #[test]
    fn une_ligne_d_une_autre_couche_ou_retiree_n_est_pas_vue() {
        let cat = base_neuve();
        let r = cat.execute_raw_with_params("MATCH (s:Scope) WHERE s.name = 'un' RETURN s.file_path, s._uuid", &[]).unwrap();
        let (fichier, un) = (texte(&r.rows[0][0]), texte(&r.rows[0][1]));
        for q in [
            format!("CREATE (:Scope {{_uuid: 'fantome-de-couche', name: 'fantome', file_path: '{fichier}', _couche: 'une-autre-suivie', _depuis: 0}})"),
            format!("CREATE (:Scope {{_uuid: 'fantome-retire', name: 'retire', file_path: '{fichier}', _couche: '{COUCHE_DU_BACKEND}', _depuis: 0, _jusqu_a: 0}})"),
            format!("MATCH (a:Scope {{_uuid: '{un}'}}), (b:Scope) WHERE b._uuid IN ['fantome-de-couche', 'fantome-retire'] CREATE (a)-[:CONSUMES]->(b)"),
        ] {
            cat.execute_raw_with_params(&q, &[]).unwrap_or_else(|e| panic!("{q} : {e}"));
        }
        // Par les chemins de lecture : un plan (outline, la navigation des symboles) et un saut
        // (usages, impact).
        let filtre = Predicate::Equals { field: "file_path".into(), param: "f".into() };
        let mut plan = rag3weaver_ir::Plan::new();
        plan.nodes.push(rag3weaver_ir::PlanNode {
            id: "lignes".into(),
            form: rag3weaver_ir::Form::Select(Select::filtered(SCOPE, filtre.clone(), vec![Column::Node("name".into())])),
            params: vec![rag3weaver_ir::QueryParam::new("f", rag3weaver_ir::Value::String(fichier.clone()))],
        });
        plan.nodes.push(rag3weaver_ir::PlanNode {
            id: "compte".into(),
            form: rag3weaver_ir::Form::Count(Count::Matching { table: SCOPE.into(), filter: Some(filtre) }),
            params: vec![rag3weaver_ir::QueryParam::new("f", rag3weaver_ir::Value::String(fichier.clone()))],
        });
        plan.outputs = vec!["lignes".into(), "compte".into()];
        let rapport = crate::read_view::ReadCatalog::run_read_plan(&cat, &plan, Default::default()).unwrap();
        let noms: Vec<String> = rapport.outputs["lignes"].rows.iter().map(|l| texte(&l[0])).collect();
        assert!(!noms.iter().any(|n| n == "fantome" || n == "retire"), "une sélection voit une ligne invisible : {noms:?}");
        assert!(noms.contains(&"un".to_string()) && noms.contains(&"deux".to_string()), "{noms:?}");
        assert_eq!(texte(&rapport.outputs["compte"].rows[0][0]), format!("{:?}", CypherValue::Int(noms.len() as i64)), "le compte voit une ligne invisible");
        let saut = Hop { returns: vec![Column::Node("name".into())], ..Hop::new(SCOPE, "CONSUMES", SCOPE, Direction::Outgoing) };
        let atteints: Vec<String> = crate::dataflow::graph_walk::run_hop(&cat, &saut, &[QueryParam::new("uuids", CypherValue::List(vec![CypherValue::String(un)]))])
            .unwrap().rows.iter().map(|l| texte(&l[0])).collect();
        assert!(!atteints.iter().any(|n| n == "fantome" || n == "retire"), "un saut atteint une ligne invisible : {atteints:?}");
    }

    /// **Une base neuve porte l'estampille des générations**, et une base de la forme d'avant ne
    /// gagne pas les colonnes en silence : elle se lit comme avant.
    #[test]
    fn une_base_neuve_porte_l_estampille_des_generations() {
        let cat = base_neuve();
        assert_eq!(cat.read_meta_key(SCOPE_FORM_KEY).unwrap().as_deref(), Some(SCOPE_FORM_GENERATIONS));
        assert_eq!(scope_form(&cat).unwrap(), ScopeForm::Generations);
        // **L'entité `Generation`** (page 03, § 2) : la génération 0 de la couche du backend est
        // enregistrée, et c'est elle que les lectures voient.
        let g = cat
            .conn()
            .execute(&format!("MATCH (g:{t}) RETURN g.couche, g.rang ORDER BY g.rang", t = crate::generations::TABLE))
            .unwrap();
        assert_eq!(g.rows, vec![vec![CypherValue::String(COUCHE_DU_BACKEND.into()), CypherValue::Int(0)]]);
        // Le rang publié est la génération 0 ; le rang lu sans vue est le rang en attente, au-dessus (2a′-2).
        assert_eq!(cat.generations.as_ref().map(|v| (v.couche.as_str(), v.rang_publie, v.rang)), Some((COUCHE_DU_BACKEND, 0, 1)));
    }
}

/// **Les témoins de l'écrivain de 2a′-2** (page
/// `docs/everything-declarative/14-11-2026/06-l-ecrivain-de-2a-prime-2-et-le-cache-par-rang.md`, § 6),
/// rouges d'abord. Le dépôt : `a()` dans `a.rs` appelle `f()` dans `b.rs`. Les versions de `f` se
/// distinguent par leur ligne de fin, lue sur `Scope` (le contenu, lui, vit dans `ScopeContent`).
#[cfg(test)]
mod tests_de_l_ecrivain {
    use super::*;
    use crate::connection::{CypherValue, QueryParam};
    use crate::code_tools::Snapshot;

    const A: &str = "pub fn a() -> u32 {\n    f()\n}\n";
    const F1: &str = "pub fn f() -> u32 {\n    1\n}\n";
    const F2: &str = "pub fn f() -> u32 {\n    let x = 2;\n    x\n}\n";

    fn base() -> (Catalog, Snapshot) {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        assert_eq!(scope_form(&cat).unwrap(), ScopeForm::Generations);
        let src = Snapshot::new("ancre", [("a.rs".to_string(), A.to_string()), ("b.rs".to_string(), F1.to_string())]);
        cat.ingest_code(&analyze_source(&src).unwrap()).unwrap();
        (cat, src)
    }

    fn sauver(cat: &mut Catalog, src: &Snapshot, chemin: &str, texte: &str) {
        src.insert(chemin, texte);
        crate::code_tools::reingest_file(cat, src, chemin, texte).expect("la réindexation");
    }

    fn texte(v: &CypherValue) -> String {
        match v { CypherValue::String(s) => s.clone(), autre => format!("{autre:?}") }
    }

    /// Toutes les lignes `Scope` d'un nom, sans visibilité : (uuid, fin, `_depuis`, `_jusqu_a`).
    fn lignes(cat: &Catalog, nom: &str) -> Vec<(String, i64, i64, Option<i64>)> {
        let r = cat
            .conn()
            .execute_with_params(
                "MATCH (s:Scope) WHERE s.name = $n RETURN s._uuid, s.end_line, s._depuis, s._jusqu_a ORDER BY s._depuis",
                &[QueryParam::new("n", CypherValue::String(nom.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| (texte(&l[0]), l[1].as_i64().unwrap_or(-1), l[2].as_i64().unwrap_or(-1), l[3].as_i64())).collect()
    }

    /// Les fins des lignes `Scope` d'un nom visibles au rang lu, par le chemin des lecteurs (un plan).
    fn fins_visibles(cat: &Catalog, nom: &str) -> Vec<i64> {
        use crate::read_view::ReadCatalog;
        let select = rag3weaver_ir::Select::filtered(
            SCOPE,
            rag3weaver_ir::Predicate::Equals { field: "name".into(), param: "n".into() },
            vec![rag3weaver_ir::Column::Node("end_line".into())],
        );
        let mut plan = rag3weaver_ir::Plan::new();
        plan.nodes.push(rag3weaver_ir::PlanNode {
            id: "fins".into(),
            form: rag3weaver_ir::Form::Select(select),
            params: vec![rag3weaver_ir::QueryParam::new("n", rag3weaver_ir::Value::String(nom.into()))],
        });
        plan.outputs = vec!["fins".into()];
        let rapport = ReadCatalog::run_read_plan(cat, &plan, Default::default()).expect("le plan");
        let mut fins: Vec<i64> = rapport.outputs["fins"].rows.iter().filter_map(|l| l.first().and_then(|v| v.as_i64())).collect();
        fins.sort();
        fins
    }

    /// Les appelants de `nom` visibles au rang lu : les deux bouts sous la visibilité.
    fn appelants(cat: &Catalog, nom: &str) -> Vec<String> {
        let v = cat.generations.clone().expect("une base à générations");
        let d = cat.dialect_arc();
        let (pa, pf) = (d.condition_visible_sur("a", &v.couche, v.rang).unwrap(), d.condition_visible_sur("f", &v.couche, v.rang).unwrap());
        let r = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (a:Scope)-[:CONSUMES]->(f:Scope) WHERE f.name = $n AND {pa} AND {pf} RETURN a.name ORDER BY a.name"),
                &[QueryParam::new("n", CypherValue::String(nom.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| texte(&l[0])).collect()
    }

    /// Les uuid des lignes `Scope` d'un nom visibles au rang lu.
    fn uuids_visibles(cat: &Catalog, nom: &str) -> Vec<String> {
        let v = cat.generations.clone().expect("une base à générations");
        let p = cat.dialect_arc().condition_visible_sur("s", &v.couche, v.rang).unwrap();
        let r = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (s:Scope) WHERE s.name = $n AND {p} RETURN s._uuid ORDER BY s._uuid"),
                &[QueryParam::new("n", CypherValue::String(nom.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| texte(&l[0])).collect()
    }

    fn generations_publiees(cat: &Catalog) -> i64 {
        let r = cat.conn().execute(&format!("MATCH (g:{}) RETURN count(*)", crate::generations::TABLE)).unwrap();
        r.rows[0][0].as_i64().unwrap()
    }

    /// What `lire` reads under the view of `couche` (its last published rank): the stack loaded from
    /// `_generation`, composed with the catalog's visibility, as a tool call with `view` does.
    fn dans_la_vue<T>(cat: &mut Catalog, couche: &str, lire: impl FnOnce(&Catalog) -> T) -> T {
        let pile = crate::views::load_stack(cat, &crate::views::ViewRequest { layer: couche.into(), rank: None }, &Default::default())
            .unwrap_or_else(|e| panic!("la vue {couche} : {e}"));
        let avant = cat.generations.clone();
        cat.generations = avant.as_ref().map(|v| v.with_stack(&pile));
        let rendu = lire(cat);
        cat.generations = avant;
        rendu
    }

    /// **2a′-3, lot 1: two layers in one catalog, each view sees its own.** A write in layer `t`, pinned on the
    /// backend's published rank, changes `f`: a read without view (the backend's) still gives the old `f`; the
    /// view of `t` gives the new one, and `a`, which `t` does not rewrite, from its parent; the view of the
    /// backend gives the old one. The generation of `t` names its parent and tombstones the file it rewrote.
    #[test]
    fn two_layers_in_one_catalog_each_view_sees_its_own() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let t = crate::catalog::LayerWrite { layer: "t".into(), parent: Some((crate::generations::COUCHE_DU_BACKEND.into(), n)) };
        let rang_t = cat
            .write_in_layer(&t, |c| {
                sauver(c, &src, "b.rs", F2);
                c.publier_la_generation("c-t", 0)
            })
            .expect("l'écriture dans t")
            .expect("publier t");
        assert_eq!(fins_visibles(&cat, "f"), vec![3], "a read without view sees layer t's f");
        assert_eq!(cat.rang_publie(), Some(n), "the backend's published rank moved with layer t");
        assert_eq!(dans_la_vue(&mut cat, crate::generations::COUCHE_DU_BACKEND, |c| fins_visibles(c, "f")), vec![3], "the backend's view sees t's f");
        assert_eq!(dans_la_vue(&mut cat, "t", |c| fins_visibles(c, "f")), vec![4], "the view of t does not see its own f");
        assert_eq!(dans_la_vue(&mut cat, "t", |c| fins_visibles(c, "a")), vec![3], "the view of t loses a, which its parent holds");
        let g = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (g:{}) WHERE g.couche = 't' AND g.rang = $r RETURN g.parente_couche, g.parente_rang, g.tombstones", crate::generations::TABLE),
                &[QueryParam::new("r", CypherValue::Int(rang_t))],
            )
            .unwrap();
        assert_eq!(g.rows.len(), 1, "no generation of t at {rang_t}");
        assert_eq!((texte(&g.rows[0][0]), g.rows[0][1].as_i64()), (crate::generations::COUCHE_DU_BACKEND.to_string(), Some(n)), "the parent of t");
        assert!(texte(&g.rows[0][2]).contains("b.rs"), "t does not tombstone the file it rewrote: {}", texte(&g.rows[0][2]));
    }

    /// **Témoin 1 : l'ancre garde son passé.** Après une réindexation qui change `f` et un commit, la
    /// génération d'avant rend l'ancien `f`, et la courante le neuf. Aucune ligne n'est effacée.
    #[test]
    fn l_ancre_garde_son_passe() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        sauver(&mut cat, &src, "b.rs", F2);
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert!(m > n, "un rang neuf : {n} puis {m}");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "la génération d'avant rend l'ancien f");
        assert_eq!(cat.au_rang(m, |c| fins_visibles(c, "f")), vec![4], "la génération courante rend le neuf");
        assert_eq!(lignes(&cat, "f").len(), 2, "les deux lignes de f restent : {:?}", lignes(&cat, "f"));
    }

    /// **Témoin 2 : aucune ligne publiée ne change.** Chaque uuid visible à un rang publié garde, après
    /// une écriture et une publication, la même ligne de fin.
    #[test]
    fn aucune_ligne_publiee_ne_change() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let avant: Vec<_> = ["a", "f"].iter().flat_map(|nom| lignes(&cat, nom)).map(|(u, fin, _, _)| (u, fin)).collect();
        sauver(&mut cat, &src, "b.rs", F2);
        cat.publier_la_generation("c2", 0).expect("publier");
        let apres: Vec<_> = ["a", "f"].iter().flat_map(|nom| lignes(&cat, nom)).map(|(u, fin, _, _)| (u, fin)).collect();
        for ligne in &avant {
            assert!(apres.contains(ligne), "la ligne publiée {ligne:?} a changé ou disparu : {apres:?}");
        }
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3]);
    }

    /// **Témoin 3 : les arêtes entrantes suivent.** `a` appelle `f` ; `f` change ; `a` reste l'appelant
    /// de `f` à la génération courante comme à celle d'avant.
    #[test]
    fn les_aretes_entrantes_suivent() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        assert_eq!(cat.au_rang(n, |c| appelants(c, "f")), vec!["a".to_string()], "le dépôt du témoin relie a à f");
        let f_avant = cat.au_rang(n, |c| uuids_visibles(c, "f"));
        sauver(&mut cat, &src, "b.rs", F2);
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        let f_apres = cat.au_rang(m, |c| uuids_visibles(c, "f"));
        assert_ne!(f_avant, f_apres, "f changé prend une ligne neuve : {f_avant:?} puis {f_apres:?}");
        assert_eq!(cat.au_rang(m, |c| appelants(c, "f")), vec!["a".to_string()], "l'arête de a suit la ligne neuve de f");
        assert_eq!(cat.au_rang(n, |c| appelants(c, "f")), vec!["a".to_string()], "à la génération d'avant");
    }

    /// **Témoin 4 : la couche de travail.** Dix sauvegardes ne publient aucune génération et ne laissent
    /// qu'une ligne en attente ; le rang publié ne les voit pas ; un commit en publie une.
    #[test]
    fn dix_sauvegardes_ne_publient_rien() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let publiees = generations_publiees(&cat);
        for i in 0..10 {
            let corps: String = (0..=i).map(|k| format!("    let x{k} = {k};\n")).collect();
            sauver(&mut cat, &src, "b.rs", &format!("pub fn f() -> u32 {{\n{corps}    1\n}}\n"));
        }
        assert_eq!(generations_publiees(&cat), publiees, "une sauvegarde ne publie rien");
        assert_eq!(lignes(&cat, "f").len(), 2, "la ligne publiée et une seule ligne en attente : {:?}", lignes(&cat, "f"));
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "le rang publié ne voit pas l'attente");
        cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(generations_publiees(&cat), publiees + 1, "un commit publie une génération");
    }

    /// **Témoin 5 : un retour en arrière s'efface.** Sauvegarder une édition, puis revenir au texte
    /// publié, laisse la couche comme avant l'édition : aucune ligne en attente, la ligne publiée vivante.
    #[test]
    fn un_retour_en_arriere_s_efface() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let avant = lignes(&cat, "f");
        sauver(&mut cat, &src, "b.rs", F2);
        let pendant = lignes(&cat, "f");
        assert_eq!(pendant.len(), 2, "l'édition écrit une ligne en attente à côté de la publiée : {pendant:?}");
        assert!(pendant.iter().any(|(_, _, depuis, _)| *depuis == n + 1), "la ligne en attente est née au rang n + 1 : {pendant:?}");
        sauver(&mut cat, &src, "b.rs", F1);
        assert_eq!(cat.rang_en_attente(), Some(n + 1), "le rang en attente suit le rang publié");
        assert_eq!(lignes(&cat, "f"), avant, "la couche est revenue à l'identique");
        assert!(lignes(&cat, "f").iter().all(|(_, _, _, fin)| fin.is_none()), "la ligne publiée est vivante");
    }

    /// Les empreintes des lignes `File` d'un chemin visibles au rang lu.
    fn fichiers_visibles(cat: &Catalog, chemin: &str) -> Vec<String> {
        let v = cat.generations.clone().expect("une base à générations");
        let p = cat.dialect_arc().condition_visible_sur("f", &v.couche, v.rang).unwrap();
        let r = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (f:File) WHERE f.path = $p AND {p} RETURN f.content_hash ORDER BY f.content_hash"),
                &[QueryParam::new("p", CypherValue::String(chemin.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| texte(&l[0])).collect()
    }

    fn lignes_file(cat: &Catalog, chemin: &str) -> usize {
        let r = cat
            .conn()
            .execute_with_params("MATCH (f:File) WHERE f.path = $p RETURN count(*)", &[QueryParam::new("p", CypherValue::String(chemin.into()))])
            .unwrap();
        r.rows[0][0].as_i64().unwrap() as usize
    }

    /// **Témoin 7 : un fichier supprimé garde son passé.** `remove_file` sous les générations retire les
    /// scopes et la ligne `File` au rang en attente : la génération d'avant les rend encore, la suivante
    /// non, et aucune ligne publiée n'est effacée.
    #[test]
    fn un_fichier_supprime_garde_son_passe() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        src.remove("b.rs");
        crate::code_sync::remove_file(&mut cat, &src, "b.rs", crate::disponibilite::Disponibilites::TOUT).expect("retirer");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "la génération d'avant rend encore f");
        assert_eq!(cat.au_rang(m, |c| fins_visibles(c, "f")), Vec::<i64>::new(), "la suivante ne le rend plus");
        assert_eq!(cat.au_rang(n, |c| fichiers_visibles(c, "b.rs")).len(), 1, "la ligne File d'avant reste visible à n");
        assert!(cat.au_rang(m, |c| fichiers_visibles(c, "b.rs")).is_empty(), "et plus à m");
        assert_eq!(lignes(&cat, "f").len(), 1, "la ligne de f est retirée, pas effacée");
    }

    /// **Témoin 8 : un lot suit la règle.** `reingest_files` qui change `b.rs` et supprime `a.rs` : la
    /// génération d'avant rend l'ancien `f` et `a`, la suivante le neuf `f` et plus de `a`.
    #[test]
    fn un_lot_suit_la_regle() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        src.insert("b.rs", F2);
        src.remove("a.rs");
        let lot = vec![("b.rs".to_string(), Some(F2.to_string())), ("a.rs".to_string(), None)];
        crate::code_sync::reingest_files(&mut cat, &src, &lot, crate::disponibilite::Disponibilites::TOUT).expect("le lot");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "l'ancien f à n");
        assert_eq!(cat.au_rang(m, |c| fins_visibles(c, "f")), vec![4], "le neuf à m");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "a")).len(), 1, "a à n");
        assert!(cat.au_rang(m, |c| fins_visibles(c, "a")).is_empty(), "plus de a à m");
        assert_eq!(lignes(&cat, "f").len(), 2, "les deux lignes de f restent : {:?}", lignes(&cat, "f"));
    }

    /// **Témoin 9 : la ligne `File` garde son passé.** Le contenu de `b.rs` change : la génération d'avant
    /// rend l'ancienne empreinte, la suivante la neuve, et les deux lignes restent.
    #[test]
    fn la_ligne_file_garde_son_passe() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let avant = cat.au_rang(n, |c| fichiers_visibles(c, "b.rs"));
        assert_eq!(avant.len(), 1, "une ligne File pour b.rs : {avant:?}");
        sauver(&mut cat, &src, "b.rs", F2);
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        let apres = cat.au_rang(m, |c| fichiers_visibles(c, "b.rs"));
        assert_eq!(cat.au_rang(n, |c| fichiers_visibles(c, "b.rs")), avant, "la génération d'avant rend l'ancienne empreinte");
        assert_eq!(apres.len(), 1, "une ligne File visible à m : {apres:?}");
        assert_ne!(apres, avant, "l'empreinte neuve à m");
        assert_eq!(lignes_file(&cat, "b.rs"), 2, "les deux lignes File restent");
    }

    /// **Témoin 10 : une synchronisation entière suit la règle.** `sync_source` sur une source déjà
    /// indexée, `b.rs` changé et `a.rs` supprimé : la génération d'avant rend l'ancien `f`, `a` et leurs
    /// lignes `File` ; la suivante le neuf `f` seul. Aucune ligne publiée n'est effacée par la fin.
    #[test]
    fn une_synchronisation_suit_la_regle() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        src.insert("b.rs", F2);
        src.remove("a.rs");
        crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "l'ancien f à n");
        assert_eq!(cat.au_rang(m, |c| fins_visibles(c, "f")), vec![4], "le neuf à m");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "a")).len(), 1, "a à n");
        assert!(cat.au_rang(m, |c| fins_visibles(c, "a")).is_empty(), "plus de a à m");
        assert_eq!(cat.au_rang(n, |c| fichiers_visibles(c, "a.rs")).len(), 1, "la ligne File de a.rs à n");
        assert!(cat.au_rang(m, |c| fichiers_visibles(c, "a.rs")).is_empty(), "plus à m");
        assert_eq!(lignes(&cat, "f").len(), 2, "les deux lignes de f restent : {:?}", lignes(&cat, "f"));
        assert_eq!(lignes(&cat, "a").len(), 1, "la ligne de a est retirée, pas effacée");
    }

    /// Les arêtes recopiées que la génération publiée au rang `rang` dit.
    fn recopiees_a(cat: &Catalog, rang: i64) -> i64 {
        let r = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (g:{}) WHERE g.rang = $r RETURN g.aretes_recopiees", crate::generations::TABLE),
                &[QueryParam::new("r", CypherValue::Int(rang))],
            )
            .unwrap();
        r.rows[0][0].as_i64().unwrap()
    }

    /// **Témoin 11 : la publication dit les arêtes recopiées.** `f` change sous l'appel de `a` : la
    /// génération qui le publie dit une arête recopiée au moins ; la suivante, sans changement, zéro.
    #[test]
    fn la_publication_dit_les_aretes_recopiees() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        assert_eq!(recopiees_a(&cat, n), 0, "rien de recopié avant le premier changement");
        // Une arête vers f que la résolution des symboles ne repose pas (ses CONSUMES, eux, se reposent par
        // le DEFINES du f neuf) : seule la recopie la fait suivre.
        cat.conn().execute("MATCH (x:Scope {name: 'a'}), (y:Scope {name: 'f'}) CREATE (x)-[:INHERITS_FROM]->(y)").unwrap();
        sauver(&mut cat, &src, "b.rs", F2);
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(recopiees_a(&cat, m), 1, "l'arête INHERITS_FROM de a vers f recopiée, et elle seule : {}", recopiees_a(&cat, m));
        let o = cat.publier_la_generation("c3", 0).expect("publier");
        assert_eq!(recopiees_a(&cat, o), 0, "le compte repart de zéro à chaque publication");
    }

    /// **Témoin 12 : la version de l'analyse entre dans l'empreinte** (page 06, § 13). Une
    /// synchronisation sans changement saute tous les fichiers ; une fois la version de l'analyse
    /// changée, elle réanalyse les fichiers au contenu identique, et les réponses restent les mêmes.
    #[test]
    fn la_version_de_l_analyse_fait_repasser_un_fichier_identique() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let r = crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        assert_eq!(r.files_ingested, 0, "version et contenu égaux : tout est sauté ({r:?})");
        cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
        let r = crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        assert_eq!(r.files_ingested, 2, "la version a changé : les deux fichiers au contenu identique repassent ({r:?})");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(cat.au_rang(m, |c| fins_visibles(c, "f")), vec![3], "le même f");
        assert_eq!(cat.au_rang(n, |c| fins_visibles(c, "f")), vec![3], "et à la génération d'avant");
        let r = crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        assert_eq!(r.files_ingested, 0, "repassés une fois, sautés ensuite ({r:?})");
    }

    /// Les noms des `Scope` visibles au rang lu qui n'ont aucun `DEFINED_IN` vers un `File` visible.
    fn scopes_sans_fichier_visible(cat: &Catalog) -> Vec<String> {
        let v = cat.generations.clone().expect("une base à générations");
        let d = cat.dialect_arc();
        let (ps, pf) = (d.condition_visible_sur("s", &v.couche, v.rang).unwrap(), d.condition_visible_sur("f", &v.couche, v.rang).unwrap());
        let tous = cat.conn().execute(&format!("MATCH (s:Scope) WHERE {ps} RETURN s.name ORDER BY s.name")).unwrap();
        let relies = cat
            .conn()
            .execute(&format!("MATCH (s:Scope)-[:DEFINED_IN]->(f:File) WHERE {ps} AND {pf} RETURN DISTINCT s.name ORDER BY s.name"))
            .unwrap();
        let relies: std::collections::BTreeSet<String> = relies.rows.iter().map(|l| texte(&l[0])).collect();
        tous.rows.iter().map(|l| texte(&l[0])).filter(|n| !relies.contains(n)).collect()
    }

    /// **Témoin 13 : un scope inchangé mène à son fichier visible** (les relevés de banc du 15 novembre :
    /// 73 335 `DEFINED_IN` restés vers les `File` fermés, 542 vers les neufs). Après un repassage qui ne
    /// change que les lignes `File`, puis une publication, chaque `Scope` visible a un `DEFINED_IN` vers un
    /// `File` visible, au rang courant comme au rang d'avant.
    #[test]
    fn un_scope_inchange_mene_a_son_fichier_visible() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        assert_eq!(cat.au_rang(n, |c| scopes_sans_fichier_visible(c)), Vec::<String>::new(), "avant : chaque scope a son fichier");
        cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
        crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(lignes_file(&cat, "b.rs"), 2, "la ligne File de b.rs est retirée et renaît");
        assert_eq!(cat.au_rang(m, |c| scopes_sans_fichier_visible(c)), Vec::<String>::new(), "au rang courant, chaque scope mène à son fichier visible");
        assert_eq!(cat.au_rang(n, |c| scopes_sans_fichier_visible(c)), Vec::<String>::new(), "et au rang d'avant, au fichier d'avant");
    }
    /// **Témoin 14 : le rattrapage se dit** (c7, condition de l'atterrissage) : une synchronisation qui
    /// repasse des fichiers pour la version de l'analyse le dit dans son avancement, avec leur nombre.
    #[test]
    fn le_repassage_pour_la_version_se_dit_dans_l_avancement() {
        let (mut cat, src) = base();
        cat.publier_la_generation("c1", 0).expect("publier");
        let mut vus = Vec::new();
        crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |p| vus.push(p.repasses_pour_l_analyse)).expect("la synchronisation");
        assert!(vus.iter().all(|n| *n == 0), "version égale : rien à dire ({vus:?})");
        cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
        let mut vus = Vec::new();
        crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |p| vus.push(p.repasses_pour_l_analyse)).expect("la synchronisation");
        assert!(vus.contains(&2), "la version a changé : les deux fichiers repassent, et l'avancement le dit ({vus:?})");
    }
    /// Les arêtes entre deux lignes visibles au rang lu, par étiquette (les bouts sans générations comptent
    /// toujours).
    fn aretes_visibles_par_etiquette(cat: &Catalog) -> BTreeMap<String, i64> {
        let v = cat.generations.clone().expect("une base à générations");
        let d = cat.dialect_arc();
        let mut compte = BTreeMap::new();
        for (rel, from, to) in RELATIONS {
            let cond = |alias: &str, table: &str| if v.tables.contains(table) { d.condition_visible_sur(alias, &v.couche, v.rang) } else { None };
            let clauses: Vec<String> = [cond("a", from), cond("b", to)].into_iter().flatten().collect();
            let filtre = if clauses.is_empty() { String::new() } else { format!(" WHERE {}", clauses.join(" AND ")) };
            let r = cat.conn().execute(&format!("MATCH (a:`{from}`)-[r:`{rel}`]->(b:`{to}`){filtre} RETURN count(r)")).unwrap();
            let n = r.rows[0][0].as_i64().unwrap_or(0);
            if n > 0 {
                compte.insert(rel.to_string(), n);
            }
        }
        compte
    }

    /// **Témoin 16 : un repassage ne change pas le graphe visible** (c7, le juge étendu de banc du
    /// 15 novembre : DEFINED_IN en double, CONSUMES perdus). Les arêtes entre lignes visibles, par
    /// étiquette, sont les mêmes avant et après un repassage de la seule version de l'analyse.
    #[test]
    fn un_repassage_ne_change_pas_le_graphe_visible() {
        let (mut cat, src) = base();
        let n = cat.publier_la_generation("c1", 0).expect("publier");
        let avant = cat.au_rang(n, |c| aretes_visibles_par_etiquette(c));
        assert!(avant.get("CONSUMES").copied().unwrap_or(0) >= 1 && avant.get("DEFINED_IN").copied().unwrap_or(0) >= 2, "le dépôt du témoin a ses arêtes : {avant:?}");
        cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
        crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation");
        let m = cat.publier_la_generation("c2", 0).expect("publier");
        assert_eq!(cat.au_rang(m, |c| aretes_visibles_par_etiquette(c)), avant, "au rang courant, le même graphe");
        assert_eq!(cat.au_rang(n, |c| aretes_visibles_par_etiquette(c)), avant, "au rang d'avant, le même graphe");
    }

    /// **Témoin 17 : une arête vers une ligne née au rang en attente** (le même juge : CONSUMES perdus).
    /// `f` change, puis `a`, qui l'appelle, change à son tour : la ligne neuve de `a` appelle la ligne
    /// neuve de `f`.
    #[test]
    fn une_arete_vers_une_ligne_nee_au_rang_en_attente_se_pose() {
        let (mut cat, src) = base();
        cat.publier_la_generation("c1", 0).expect("publier");
        sauver(&mut cat, &src, "b.rs", F2);
        assert_eq!(appelants(&cat, "f"), vec!["a".to_string()], "après f changé, a l'appelle toujours");
        sauver(&mut cat, &src, "a.rs", "pub fn a() -> u32 {\n    f() + 1\n}\n");
        let brutes = cat
            .conn()
            .execute("MATCH (a:Scope)-[r:CONSUMES]->(f:Scope) RETURN a.name, a._depuis, a._jusqu_a, f.name, f._depuis, f._jusqu_a")
            .unwrap()
            .rows;
        assert_eq!(appelants(&cat, "f"), vec!["a".to_string()], "a changé à son tour appelle le f neuf ; les CONSUMES bruts : {brutes:?}");
    }

    /// Les instructions qu'un repassage complet (la version de l'analyse changée) de `n` fichiers envoie.
    fn statements_of_a_repass(n: usize) -> usize {
        let conn = crate::Rag3dbConnection::in_memory().unwrap();
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        let fichiers: Vec<(String, String)> =
            (0..n).map(|i| (format!("f{i}.rs"), format!("pub fn f{i}() -> u32 {{\n    g{i}()\n}}\npub fn g{i}() -> u32 {{\n    {i}\n}}\n"))).collect();
        let src = Snapshot::new("grain", fichiers);
        cat.ingest_code(&analyze_source(&src).unwrap()).unwrap();
        cat.publier_la_generation("c1", 0).expect("publier");
        cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
        let (r, instructions) = crate::rag3db_connection::thread_statements::during(|| {
            crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la synchronisation")
        });
        assert_eq!(r.files_ingested, n, "tout repasse");
        instructions
    }

    /// **Témoin 15 : le repassage coûte le paquet, pas le fichier** (ticket du 15 novembre, dix fois le
    /// parent). Deux fois plus de fichiers dans un même paquet n'envoient pas deux fois plus
    /// d'instructions au moteur : au plus un quart de plus.
    #[test]
    fn a_repass_costs_the_batch_not_the_file() {
        let (quarante, quatre_vingts) = (statements_of_a_repass(40), statements_of_a_repass(80));
        assert!(
            quatre_vingts * 4 <= quarante * 5,
            "40 fichiers : {quarante} instructions ; 80 fichiers : {quatre_vingts} — le coût suit le nombre de fichiers"
        );
    }

    /// **Témoin 19 : un repassage paquet par paquet garde les CONSUMES** (banc, le juge étendu sur la base
    /// du dépôt : 2 533 CONSUMES perdus vers un nom unique, `examples/c/main.c` → `src/c_api/connection.cpp`).
    /// La perte venait du parent, qui gardait des arêtes d'une règle plus ancienne : le repassage refait ce
    /// qu'une première indexation pose. Le témoin le garde : le même repassage de la version, en un paquet puis
    /// un fichier par paquet, en Rust et sur les vrais fichiers C, rend le graphe de la première indexation.
    #[test]
    fn un_repassage_paquet_par_paquet_garde_les_consumes() {
        for par_paquet in [2_048usize, 1] {
            let conn = crate::Rag3dbConnection::in_memory().unwrap();
            let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
                allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
            });
            cat.initialize().unwrap();
            register_code_schema(&mut cat, default_scope_chunking()).unwrap();
            // Les vrais fichiers du dépôt : l'exemple C, l'API C et son en-tête.
            let lire = |chemin: &str| std::fs::read_to_string(format!("{}/../../{chemin}", env!("CARGO_MANIFEST_DIR"))).expect(chemin);
            let src = Snapshot::new("ancre", [
                ("a.rs".to_string(), A.to_string()),
                ("b.rs".to_string(), F1.to_string()),
                ("examples/c/main.c".to_string(), lire("examples/c/main.c")),
                ("src/c_api/connection.cpp".to_string(), lire("src/c_api/connection.cpp")),
            ]);
            crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("la première synchronisation");
            let n = cat.publier_la_generation("c1", 0).expect("publier");
            let avant = cat.au_rang(n, |c| aretes_visibles_par_etiquette(c));
            // L'appel C → C++ de `main` vers `rag3db_connection_init` n'est pas résolu par la règle actuelle,
            // même à la première indexation : ticket de codeparsers du 15 novembre. Le témoin juge la non-perte
            // au repassage, quel que soit ce que la première indexation pose.
            let appelants_c = appelants(&cat, "rag3db_connection_init");
            cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
            let options = crate::code_sync::SourceSyncOptions { batch_files: par_paquet, ..Default::default() };
            crate::code_sync::sync_source(&mut cat, &src, &options, &mut |_| {}).expect("le repassage");
            assert_eq!(appelants(&cat, "rag3db_connection_init"), appelants_c, "les appelants C, comme à la première indexation ({par_paquet} fichiers par paquet)");
            assert_eq!(appelants(&cat, "f"), vec!["a".to_string()], "a appelle toujours f ({par_paquet} fichiers par paquet)");
            let m = cat.publier_la_generation("c2", 0).expect("publier");
            assert_eq!(cat.au_rang(m, |c| aretes_visibles_par_etiquette(c)), avant, "le même graphe ({par_paquet} fichiers par paquet)");
        }
    }

    /// Les noms que mentionnent les lignes visibles d'un scope nommé.
    fn mentions_visibles(cat: &Catalog, nom: &str) -> Vec<String> {
        let v = cat.generations.clone().expect("une base à générations");
        let p = cat.dialect_arc().condition_visible_sur("s", &v.couche, v.rang).unwrap();
        let r = cat
            .conn()
            .execute_with_params(
                &format!("MATCH (s:Scope)-[:MENTIONS]->(y:Symbol) WHERE s.name = $n AND {p} RETURN y.name ORDER BY y.name"),
                &[QueryParam::new("n", CypherValue::String(nom.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| texte(&l[0])).collect()
    }

    /// **Témoin 20 : une ligne renée porte ses MENTIONS** (la sonde des arêtes perdues, base du dépôt :
    /// 985 MENTIONS perdues, 938 de lignes renées ; elles restent sur la ligne fermée, la neuve n'en a pas).
    /// `a` se déplace de deux lignes sans changer : sa ligne neuve mentionne toujours `f`. Par la sauvegarde,
    /// puis par un repassage de la version.
    #[test]
    fn une_ligne_renee_porte_ses_mentions() {
        for par_repassage in [false, true] {
            let (mut cat, src) = base();
            cat.publier_la_generation("c1", 0).expect("publier");
            let avant = mentions_visibles(&cat, "a");
            assert!(avant.contains(&"f".to_string()), "la base : a mentionne f ({avant:?})");
            let deplace = format!("\n\n{A}");
            if par_repassage {
                src.insert("a.rs", &deplace);
                cat.version_de_l_analyse = format!("{}-autre", cat.version_de_l_analyse);
                crate::code_sync::sync_source(&mut cat, &src, &Default::default(), &mut |_| {}).expect("le repassage");
            } else {
                sauver(&mut cat, &src, "a.rs", &deplace);
            }
            let lignes_a = lignes(&cat, "a");
            assert_eq!(mentions_visibles(&cat, "a"), avant, "a déplacé mentionne les mêmes noms (repassage : {par_repassage}) ; ses lignes : {lignes_a:?}");
        }
    }

    /// Un catalogue de code sur une base **sur disque** : un second catalogue la rouvre comme un autre hôte.
    fn sur_disque(chemin: &std::path::Path) -> Catalog {
        let conn = crate::Rag3dbConnection::new(chemin).expect("la base sur disque");
        let mut cat = Catalog::new(Box::new(conn), Box::new(crate::embedder::HashEmbedder::new(8)), crate::CatalogConfig {
            allow_mock_embedder: true, embedding_dim: 8, ..Default::default()
        });
        cat.initialize().unwrap();
        register_code_schema(&mut cat, default_scope_chunking()).unwrap();
        cat
    }

    /// **Témoin 21 : une base rouverte sait qu'elle a une histoire** (le juge de banc contre l'index neuf,
    /// 16 novembre : la copie du lot, rouverte, cherchait sans masque sur les 136 181 morceaux). L'écrivain
    /// ferme une ligne dans un premier catalogue ; un second, neuf, rouvre la base : un lecteur sans filtre y
    /// porte la clause de visibilité. Une base rouverte sans histoire garde le raccourci « tout visible ».
    #[test]
    fn une_base_rouverte_sait_qu_elle_a_une_histoire() {
        let d = tempfile::tempdir().unwrap();
        let chemin = d.path().join("histoire.rag3db");
        {
            let mut cat = sur_disque(&chemin);
            let src = Snapshot::new("ancre", [("a.rs".to_string(), A.to_string()), ("b.rs".to_string(), F1.to_string())]);
            cat.ingest_code(&analyze_source(&src).unwrap()).unwrap();
            cat.publier_la_generation("c1", 0).expect("publier");
            let rouverte = sur_disque(&d.path().join("sans-histoire.rag3db"));
            drop(rouverte);
            let rouverte = sur_disque(&d.path().join("sans-histoire.rag3db"));
            assert!(rouverte.generations.as_ref().unwrap().tout_visible, "sans histoire, le raccourci reste");
            sauver(&mut cat, &src, "b.rs", F2);
            cat.publier_la_generation("c2", 0).expect("publier");
            assert!(lignes(&cat, "f").iter().any(|l| l.3.is_some()), "une ligne de f est fermée : {:?}", lignes(&cat, "f"));
        }
        let cat = sur_disque(&chemin);
        let v = cat.generations.clone().expect("une base à générations");
        assert!(!v.tout_visible, "la base rouverte a une ligne fermée : elle n'est pas « tout visible »");
        let (clause, _, _) = cat.compile_filter_for_vector(SCOPE, None).unwrap();
        assert!(clause.as_deref().is_some_and(|c| c.contains(crate::generations::JUSQU_A)), "un lecteur sans filtre porte la visibilité : {clause:?}");
    }

    /// Les arêtes visibles d'un côté sans leur miroir de l'autre : `CONSUMED_BY (b → a)` sans
    /// `CONSUMES (a → b)`, puis l'inverse, les deux bouts sous la visibilité.
    fn miroirs_manquants(cat: &Catalog) -> (Vec<(String, String)>, Vec<(String, String)>) {
        let v = cat.generations.clone().expect("une base à générations");
        let d = cat.dialect_arc();
        let (pa, pb) = (d.condition_visible_sur("a", &v.couche, v.rang).unwrap(), d.condition_visible_sur("b", &v.couche, v.rang).unwrap());
        let lire = |q: String| -> Vec<(String, String)> {
            cat.conn().execute(&q).unwrap().rows.iter().map(|l| (texte(&l[0]), texte(&l[1]))).collect()
        };
        let sans_consumes = lire(format!(
            "MATCH (b:Scope)-[:CONSUMED_BY]->(a:Scope) WHERE {pa} AND {pb} AND NOT EXISTS {{ MATCH (a)-[:CONSUMES]->(b) }} RETURN b.name, a.name ORDER BY b.name, a.name"
        ));
        let sans_miroir = lire(format!(
            "MATCH (a:Scope)-[:CONSUMES]->(b:Scope) WHERE {pa} AND {pb} AND NOT EXISTS {{ MATCH (b)-[:CONSUMED_BY]->(a) }} RETURN b.name, a.name ORDER BY b.name, a.name"
        ));
        (sans_consumes, sans_miroir)
    }

    /// **Témoin 18 : CONSUMES et CONSUMED_BY restent miroirs** (arbre principal, la répétition sur
    /// code-principal du 15 novembre : 1 947 `CONSUMED_BY` visibles sans leur `CONSUMES`). `a` renaît et
    /// ne consomme plus `f` : le `CONSUMED_BY` de `f` vers l'ancien `a` ne suit pas la ligne neuve. Deux
    /// cas : `f` inchangé (né à 0), puis `f` réécrit avant `a` dans la même couche (né au rang en attente).
    #[test]
    fn consumes_et_consumed_by_restent_miroirs() {
        for f_change_d_abord in [false, true] {
            let (mut cat, src) = base();
            cat.publier_la_generation("c1", 0).expect("publier");
            assert_eq!(miroirs_manquants(&cat), (vec![], vec![]), "la base du témoin est en miroir");
            if f_change_d_abord {
                sauver(&mut cat, &src, "b.rs", F2);
                assert_eq!(miroirs_manquants(&cat), (vec![], vec![]), "f réécrit : toujours en miroir");
            }
            sauver(&mut cat, &src, "a.rs", "pub fn a() -> u32 {\n    2\n}\n");
            assert_eq!(appelants(&cat, "f"), Vec::<String>::new(), "a ne consomme plus f (f réécrit d'abord : {f_change_d_abord})");
            assert_eq!(miroirs_manquants(&cat), (vec![], vec![]), "CONSUMES et CONSUMED_BY visibles en miroir (f réécrit d'abord : {f_change_d_abord})");
            let m = cat.publier_la_generation("c2", 0).expect("publier");
            assert_eq!(cat.au_rang(m, |c| miroirs_manquants(c)), (vec![], vec![]), "au rang publié aussi (f réécrit d'abord : {f_change_d_abord})");
        }
    }

    /// The live `scope_type` of the scopes of a name in a file: the rows not retired (`_jusqu_a` unset).
    fn live_kinds(cat: &Catalog, name: &str, path: &str) -> Vec<String> {
        let r = cat
            .conn()
            .execute_with_params(
                "MATCH (s:Scope) WHERE s.name = $n AND s.file_path ENDS WITH $p AND s._jusqu_a IS NULL RETURN s.scope_type",
                &[QueryParam::new("n", CypherValue::String(name.into())), QueryParam::new("p", CypherValue::String(path.into()))],
            )
            .unwrap();
        r.rows.iter().map(|l| texte(&l[0])).collect()
    }

    /// **A method defined in another file than its class is a method** (ticket of 16 November 2026, from
    /// codeparsers): `void Foo::f() {}` in foo.cpp, `class Foo` in foo.h. In the file, its parent does not
    /// resolve, so the analysis leaves it `function`; the writer decides the kind from the visible classes of
    /// the source. Without a visible class of that name, it stays a function.
    #[test]
    fn a_method_defined_in_another_file_than_its_class_is_a_method() {
        let (mut cat, src) = base();
        sauver(&mut cat, &src, "foo.h", "class Foo {\npublic:\n    void f();\n};\n");
        sauver(&mut cat, &src, "foo.cpp", "#include \"foo.h\"\n\nvoid Foo::f() {}\n");
        assert_eq!(live_kinds(&cat, "f", "foo.cpp"), vec!["method".to_string()], "Foo is a visible class of the source");
        sauver(&mut cat, &src, "bar.cpp", "void Bar::g() {}\n");
        assert_eq!(live_kinds(&cat, "g", "bar.cpp"), vec!["function".to_string()], "no visible class Bar");
    }
}
