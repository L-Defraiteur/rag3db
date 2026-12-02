//! E2E : le code comme graphe. Ingère `rag3weaver/src/dataflow/` — notre
//! propre code — par le graphe `ParseCodeNode → CodeIngestNode`, puis cherche
//! des scopes et des fichiers, et suit une relation.
//!
//! Run with: ./run_e2e.sh --test e2e_code

#![cfg(all(feature = "rag3db-native", feature = "code"))]

use std::sync::{Arc, Mutex};

use rag3weaver::code::{analyze_source, default_scope_chunking, read_sources, register_code_schema, FILE, SCOPE};
use rag3weaver::code_tools::{edit_file, grep_files, list_files, read_file, EditOp, FileSource, GrepOptions, Snapshot};
use rag3weaver::dataflow::graph_tool::builtin_graph_tools;
use rag3weaver::llm::ToolCall;
use rag3weaver::dataflow::{CodeIngestNode, DataflowGraph, DataflowRuntime, ParseCodeNode, ServiceRegistry};
use rag3weaver::embedder::HashEmbedder;
use rag3weaver::search::{BM25Mode, Consistency, SearchOptions, SearchSignals};
use rag3weaver::search_strategy::{ExpansionDirection, ExpansionRule, SearchStrategy};
use rag3weaver::{Catalog, CatalogConfig, Rag3dbConnection};

/// Le texte rendu sans la ligne de fraîcheur qu'un outil de lecture met en tête
/// (`> index : … @ <commit> de <branche>, …`) : ces tests lisent ce qui suit.
fn sans_fraicheur(s: &str) -> &str {
    match s.strip_prefix("> ") {
        Some(reste) => reste.split_once("\n\n").map(|(_, x)| x).unwrap_or(s),
        None => s,
    }
}

fn load_extensions(conn: &dyn rag3weaver::connection::DbConnection) {
    let ext_path = crate::common::vector_extension();
    assert!(std::path::Path::new(&ext_path).exists(), "vector extension not found at {ext_path} — ./run_e2e.sh --build-only");
    conn.execute(&format!("LOAD EXTENSION '{ext_path}'")).unwrap();
}

fn dataflow_dir() -> String {
    let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    format!("{manifest}/src/dataflow")
}

/// Le module entier — 25 fichiers, ~1 400 scopes. Il a d'abord été borné à
/// cinq fichiers : l'UPDATE de l'index HNSW segfautait au-delà de ~512 lignes
/// (voir `e2e_hnsw_scale`), corrigé le 25 août au soir.
fn subset_sources(root: &str) -> Vec<(String, String)> {
    read_sources(root).unwrap()
}

fn setup() -> Arc<Mutex<Catalog>> {
    setup_de_forme(true)
}

/// La forme d'avant les versions de scope : `Scope` porte ses morceaux. Pour
/// les sondes du masque vectoriel du moteur, qui joignent un morceau à son
/// `Scope` par `_parent_uuid` et `Scope_CHUNKED_FROM`.
fn setup_sans_versions() -> Arc<Mutex<Catalog>> {
    setup_de_forme(false)
}

fn setup_de_forme(versions: bool) -> Arc<Mutex<Catalog>> {
    let conn = Rag3dbConnection::in_memory().expect("in-memory DB");
    let boxed: Box<dyn rag3weaver::connection::DbConnection> = Box::new(conn);
    load_extensions(boxed.as_ref());
    let config = CatalogConfig { name: Some("code-e2e".into()), embedding_dim: 64, ..Default::default() };
    let mut catalog = Catalog::new(boxed, Box::new(HashEmbedder::new(64)), config);
    catalog.initialize().unwrap();
    if versions {
        register_code_schema(&mut catalog, default_scope_chunking()).unwrap();
    } else {
        rag3weaver::code::register_code_schema_sans_versions(&mut catalog, default_scope_chunking()).unwrap();
    }
    Arc::new(Mutex::new(catalog))
}

fn bm25(_query: &str) -> SearchOptions {
    SearchOptions {
        consistency: Consistency::Immediate,
        signals: Some(SearchSignals::BM25),
        bm25_mode: BM25Mode::Contains,
        limit: 10,
        ..Default::default()
    }
}

fn name_of(r: &rag3weaver::search::SearchResult) -> String {
    r.data.as_ref().and_then(|d| d.get("name").or_else(|| d.get("path"))).and_then(|v| v.as_str()).unwrap_or("?").to_string()
}

/// Ingestion par le graphe, puis recherche et relation.
#[test]
#[ignore]
fn ingest_our_own_dataflow_module_and_navigate_it() {
    let catalog = setup();
    let root = dataflow_dir();
    let sources = subset_sources(&root);
    assert!(sources.len() >= 20, "the dataflow module's files, got {}", sources.len());

    // ── Graphe : ParseCodeNode → CodeIngestNode ─────────────────────────
    // `sources` en entrée initiale (le sous-ensemble) plutôt que `root` lu
    // sur le disque — voir SUBSET.
    let mut graph = DataflowGraph::new();
    graph.add_node(Box::new(ParseCodeNode::new("parse").with_root(&root))).unwrap();
    graph.set_initial_input("parse", "sources", rag3weaver::dataflow::PortValue::new(sources.clone()));
    graph.add_node(Box::new(CodeIngestNode::new("ingest"))).unwrap();
    graph.connect("parse", "code", "ingest", "code").unwrap();
    let mut services = ServiceRegistry::new();
    services.register("catalog", catalog.clone());
    let runtime = DataflowRuntime::with_services(10, services);
    let started = std::time::Instant::now();
    let (_, report) = runtime.execute_with_report(&mut graph).unwrap();
    eprintln!("[graph] {:?} in {} ms", report.status, started.elapsed().as_millis());
    for n in &report.nodes {
        eprintln!("  {} {:?} {:?}", n.name, n.status, n.metrics);
    }
    let ingest = report.nodes.iter().find(|n| n.name == "ingest").unwrap();
    let m = |k: &str| ingest.metrics.get(k).and_then(|v| v.as_f64()).unwrap_or(-1.0);
    assert_eq!(m("files"), sources.len() as f64, "one File per source");
    assert!(m("scopes") > 1000.0, "the dataflow module has over a thousand scopes, got {}", m("scopes"));
    assert!(m("relations") > 1000.0, "and thousands of relations, got {}", m("relations"));
    assert_eq!(m("failed"), 0.0);

    // ── Un fichier par son nom ──────────────────────────────────────────
    let files = Catalog::rechercher(&catalog, FILE, "generic_search_nodes", bm25("generic_search_nodes")).unwrap();
    let names: Vec<String> = files.results.iter().map(name_of).collect();
    eprintln!("[File] {names:?}");
    // Le fichier se nomme **dans son dépôt**, pas dans la racine
    // d'analyse qu'on a passée — c'est tout l'objet du doc 04.
    // Le fichier se nomme par son chemin **relatif à la racine de sa source**,
    // en « / » (11 octobre 2026, `workspace_path`).
    assert_eq!(names.first().map(String::as_str), Some("generic_search_nodes.rs"));

    // ── Un scope par sa signature ───────────────────────────────────────
    let scopes = Catalog::rechercher(&catalog, SCOPE, "fn take_results", bm25("fn take_results")).unwrap();
    let names: Vec<String> = scopes.results.iter().map(name_of).collect();
    eprintln!("[Scope] {names:?}");
    assert!(names.iter().any(|n| n == "take_results"), "{names:?}");

    // ── Une relation : qui consomme take_results ? ──────────────────────
    let strategy = SearchStrategy {
        search: bm25("fn take_results"),
        expansions: vec![ExpansionRule {
            relation: "CONSUMED_BY".into(),
            direction: ExpansionDirection::Outgoing,
            source_entity: Some(SCOPE.into()),
            limit: 20,
        }],
        max_rounds: 3,
    };
    // Le graphe de stratégie et le runtime, directement (l'enveloppe
    // `search_with_strategy` est retirée le 2 octobre 2026).
    let (mut graph, services) = Catalog::build_dataflow_graph(catalog.clone(), SCOPE, "fn take_results", strategy).unwrap();
    let output = DataflowRuntime::with_services(64, services).execute(&mut graph).unwrap();
    let expanded: Vec<rag3weaver::search_strategy::UnifiedResult> = output
        .get("compose", "results")
        .and_then(|v| v.downcast::<Vec<rag3weaver::search_strategy::UnifiedResult>>())
        .cloned()
        .expect("compose: results");
    let take_results = expanded.iter()
        .find(|r| r.data.as_ref().and_then(|d| d.get("name")).and_then(|v| v.as_str()) == Some("take_results"))
        .expect("take_results in results");
    let consumers: Vec<String> = take_results.other_children.iter().flatten()
        .map(|c| c.data.get("name").and_then(|v| v.as_str()).unwrap_or("?").to_string())
        .collect();
    eprintln!("[take_results CONSUMED_BY] {consumers:?}");
    assert!(consumers.iter().any(|c| c == "execute"), "FuseResultsNode::execute calls take_results: {consumers:?}");
}

/// Ré-ingérer ne duplique rien : les identités sont `hashsafe` (chemin, clé, nom).
#[test]
#[ignore]
fn reingest_is_idempotent() {
    let catalog = setup();
    let root = dataflow_dir();
    let analysis = rag3weaver::code::analyze(&root, subset_sources(&root));
    let first = catalog.lock().unwrap().ingest_code(&analysis).unwrap();
    let before = Catalog::rechercher(&catalog, SCOPE, "fn take_results", bm25("fn take_results")).unwrap().results.len();
    let second = catalog.lock().unwrap().ingest_code(&analysis).unwrap();
    let after = Catalog::rechercher(&catalog, SCOPE, "fn take_results", bm25("fn take_results")).unwrap().results.len();
    eprintln!("[first] {first:?}\n[second] {second:?}\n[hits] {before} → {after}");
    assert_eq!(first.files, second.files);
    assert_eq!(first.scopes, second.scopes);
    assert_eq!(before, after, "no duplicated rows");
    assert_eq!(second.failed, 0);
}

// ═══════════════════════════════════════════════════════════════════════════════
// read / grep : sur une source virtuelle, annotés par le graphe, péremption
// ═══════════════════════════════════════════════════════════════════════════════

/// Un instantané de deux de nos fichiers, ingéré comme un dépôt distant
/// (chemins virtuels, pas de disque), puis lu et grep-é à travers le graphe.
#[test]
#[ignore]
fn read_and_grep_annotate_from_the_graph_and_detect_staleness() {
    let root = dataflow_dir();
    let all = read_sources(&root).unwrap();
    let pick = |name: &str| all.iter().find(|(p, _)| p == name).cloned().expect(name);
    let snapshot = Snapshot::new("remote-demo", [pick("generic_search_nodes.rs"), pick("services.rs")]);

    let catalog = setup();
    let analysis = analyze_source(&snapshot).unwrap();
    assert!(analysis.files.iter().all(|f| f.cursor == "snapshot:remote-demo" && f.absolute_path.is_empty()), "virtual source: cursor set, no absolute path");
    catalog.lock().unwrap().ingest_code(&analysis).unwrap();

    // ── read : fenêtre, scopes, index à jour ─────────────────────────────
    let cat = catalog.lock().unwrap();
    let r = read_file(&snapshot, Some(&cat), "generic_search_nodes.rs", 1, 40).unwrap();
    eprintln!("{}", r.to_markdown().lines().take(6).collect::<Vec<_>>().join("\n"));
    assert_eq!(r.stale, Some(false), "fresh index");
    assert_eq!(r.lines_read, 40);
    assert!(r.text.starts_with("00001| //! Generic search nodes"), "{}", &r.text[..60]);
    assert!(r.has_more);

    // ── grep : chaque ligne trouvée porte son scope ──────────────────────
    let g = grep_files(&snapshot, Some(&cat), "fn take_results", &GrepOptions::default()).unwrap();
    eprintln!("{}", g.to_markdown());
    assert_eq!(g.total_found, 1);
    let m = &g.matches[0];
    assert_eq!(m.path, "generic_search_nodes.rs");
    let scope = m.scope.as_ref().expect("annotated with a scope");
    assert_eq!(scope.name, "take_results");
    assert_eq!(scope.scope_type, "function");
    assert!(scope.start_line <= m.line && m.line <= scope.end_line);
    assert_eq!(m.stale, Some(false));

    // Un appel dans le corps d'une méthode est rapproché de la MÉTHODE, pas de l'impl.
    let g2 = grep_files(&snapshot, Some(&cat), r#"take_results\(ctx, "signals"\)"#, &GrepOptions::default()).unwrap();
    assert_eq!(g2.total_found, 1, "{}", g2.to_markdown());
    assert_eq!(g2.matches[0].scope.as_ref().map(|s| s.name.as_str()), Some("execute"));

    // Un fichier connu de la source mais pas du catalogue : pas de verdict.
    drop(cat);
    snapshot.insert("NOTES.md", "grep me: take_results\n");
    let cat = catalog.lock().unwrap();
    let g3 = grep_files(&snapshot, Some(&cat), "take_results", &GrepOptions { extension: Some("md".into()), ..Default::default() }).unwrap();
    assert_eq!(g3.total_found, 1);
    assert!(g3.matches[0].stale.is_none() && g3.matches[0].scope.is_none());

    // ── péremption : le fichier change dans la source, pas dans l'index ─
    drop(cat);
    let (_, original) = pick("services.rs");
    snapshot.insert("services.rs", format!("{original}\n// edited after indexing\n"));
    let cat = catalog.lock().unwrap();
    let r2 = read_file(&snapshot, Some(&cat), "services.rs", 1, 5).unwrap();
    assert_eq!(r2.stale, Some(true), "the index is stale and says so");
    assert!(r2.to_markdown().contains("INDEX STALE"));
    let g4 = grep_files(&snapshot, Some(&cat), "edited after indexing", &GrepOptions::default()).unwrap();
    assert_eq!(g4.matches[0].stale, Some(true));
    assert!(g4.to_markdown().contains("⚠stale"));
}

/// Les mêmes, comme graphes-outils appelés par un modèle : `read` et `grep`
/// rendent du markdown nu (pas une chaîne JSON échappée).
#[test]
#[ignore]
fn read_and_grep_as_graph_tools() {
    let root = dataflow_dir();
    let all = read_sources(&root).unwrap();
    let snapshot: Arc<dyn FileSource> = Arc::new(Snapshot::new("remote-demo", all.into_iter().filter(|(p, _)| p == "port.rs")));
    let catalog = setup();
    let analysis = analyze_source(snapshot.as_ref()).unwrap();
    catalog.lock().unwrap().ingest_code(&analysis).unwrap();

    let (nodes, tools) = builtin_graph_tools().unwrap();
    let defs = rag3weaver::tools::graph_tool_defs(&tools);
    let names: Vec<&str> = defs.iter().map(|d| d.name.as_str()).collect();
    // Un seul outil de recherche depuis le 28 août 2026 : `search_expand` était
    // appelé zéro fois sur quarante, la relation est devenue un paramètre.
    //
    // Douze verbes depuis le 10 octobre (`tail`, la commande en fond), en quatre familles — la liste est épinglée
    // en entier pour qu'un ajout se voie ici plutôt que chez un modèle :
    //
    // - lire et écrire du code : `read`, `grep`, `list`, `edit`, `search` ;
    // - poser du connu : `place`, `adopt` (catalogue de gabarits) ;
    // - agir : `run` (et `background`), `run_bg`, `tail`, `wait` (commandes, avec la porte de `commande.rs`) ;
    // - voir : `schema` (la carte du catalogue, pas son DDL).
    assert_eq!(
        names,
        vec![
            "adopt", "edit", "grep", "list", "place", "read", "run", "run_bg", "schema",
            "search", "tail", "wait",
        ]
    );

    // Résolues contre le catalogue, les fiches bornent cibles et relations
    // à ce qui existe : un modèle ne peut plus inventer `HAS_SIGNALS`.
    let bound = rag3weaver::tools::graph_tool_defs_with(&tools, Some(&catalog.lock().unwrap()));
    let expand = bound.iter().find(|d| d.name == "search").unwrap();
    let targets = expand.parameters["properties"]["target"]["enum"].as_array().unwrap().clone();
    assert!(targets.contains(&serde_json::json!("Scope")) && targets.contains(&serde_json::json!("File")), "{targets:?}");
    let relations = expand.parameters["properties"]["relation"]["enum"].as_array().unwrap();
    assert_eq!(relations.len(), rag3weaver::code::RELATIONS.len(), "{relations:?}");
    let rel_desc = expand.parameters["properties"]["relation"]["description"].as_str().unwrap();
    assert!(rel_desc.contains("DEFINED_IN (Scope→File)"), "{rel_desc}");
    assert_eq!(expand.parameters["properties"]["direction"]["enum"], serde_json::json!(["Outgoing", "Incoming"]));
    // Le montage de production : une seule source, au lieu d'un montage par
    // test. La source est un instantané sans racine — `run` et `place` le
    // diront, et c'est le cas qu'on veut voir ici.
    let services = Arc::new(rag3weaver::agent::mount_agent_services_on(&catalog, snapshot.clone()).unwrap());

    let call = |name: &str, args: serde_json::Value| -> String {
        let tc = ToolCall { id: "c1".into(), name: name.into(), arguments: args.to_string(), provider_extra: None, at_ms: None };
        tools.call(&tc, &nodes, services.clone()).content.clone()
    };
    let grep = call("grep", serde_json::json!({"pattern": "pub fn merge_port_values", "extension": "rs"}));
    eprintln!("[grep tool]\n{grep}");
    assert!(sans_fraicheur(&grep).starts_with("**Pattern:**"), "raw markdown, not a JSON string: {grep}");
    assert!(grep.contains("| port.rs |") && grep.contains("`merge_port_values`"), "{grep}");

    // Le rendu compact, mesuré contre le JSON brut du même appel : c'est le
    // poids que payait chaque tour d'agent (doc 11).
    let args = serde_json::json!({"target": "Scope", "query": "merge_port_values", "limit": 5});
    let markdown = call("search", args.clone());
    let json = {
        let tool = tools.get("search").unwrap();
        let mut def = tool.instantiate(&args).unwrap();
        for node in &mut def.nodes {
            if node.name == "render" {
                node.config = serde_json::json!({"format": "json"});
            }
        }
        rag3weaver::dataflow::execute_definition(
            &def, &nodes, services.clone(),
            &rag3weaver::dataflow::NodeTypePolicy::All,
            ("render", "text"),
        ).unwrap()
    };
    eprintln!("[search markdown {} caractères]\n{markdown}", markdown.len());
    eprintln!("[search json] {} caractères", json.len());
    {
        // Un résultat par **parent**, pas un par chunk : la limite borne les
        // parents, et un scope rendu deux fois se paie deux fois (trouvé le
        // 26 août en lisant le rendu compact).
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        let mut uuids: Vec<&str> = v.as_array().unwrap().iter().map(|r| r["uuid"].as_str().unwrap()).collect();
        let before = uuids.len();
        uuids.sort_unstable();
        uuids.dedup();
        assert_eq!(uuids.len(), before, "un scope ne doit sortir qu'une fois : {json}");
    }
    assert!(sans_fraicheur(&markdown).starts_with("# Search:") || sans_fraicheur(&markdown).starts_with("**"), "{markdown}");
    // **Une correspondance exacte reste en tête.** Depuis que `search` est
    // hybride, le vecteur peut noyer un identifiant sous ce qui lui ressemble ;
    // les poids de la fusion penchent vers le plein texte pour cette raison.
    assert!(markdown.contains("### 1. merge_port_values"), "la correspondance exacte en tête, pas seulement citée dans le titre : {markdown}");
    // Le lien fichier, actionnable tel quel : `read(path, offset)`.
    assert!(markdown.contains("port.rs:"), "{markdown}");
    assert!(!markdown.contains("file_path=") && !markdown.contains("start_line="), "{markdown}");
    assert!(!markdown.contains("_content_hash") && !markdown.contains("uuid"), "{markdown}");
    assert!(
        markdown.len() * 3 < json.len(),
        "le markdown doit peser bien moins que le JSON : {} contre {}",
        markdown.len(), json.len()
    );

    let read = call("read", serde_json::json!({"path": "port.rs", "offset": 1, "limit": 5}));
    eprintln!("[read tool]\n{read}");
    assert!(read.contains("00001| ") && read.contains("Use offset=6 to continue"), "{read}");

    let bad = call("read", serde_json::json!({"path": "nope.rs"}));
    assert!(bad.contains("error"), "an unknown file is a tool error the model can read: {bad}");

    // La relation inventée du doc 06 : refusée avant le graphe, avec la liste.
    let invented = call("search", serde_json::json!({"target": "Scope", "query": "merge_port_values", "relation": "HAS_SIGNALS"}));
    eprintln!("[search HAS_SIGNALS]\n{invented}");
    assert!(invented.contains("\"bad_choice\"") && invented.contains("CONSUMED_BY"), "{invented}");
    let wrong_target = call("search", serde_json::json!({"target": "FuseResultsNode", "query": "signals"}));
    assert!(wrong_target.contains("\"bad_choice\"") && wrong_target.contains("Scope"), "{wrong_target}");

    // ── `grep` suit le graphe, si on le lui demande ─────────────────────
    //
    // Mesuré le 28 août 2026 : sur quarante appels d'outils, `grep` 10 et
    // l'outil de graphe séparé **0**. Le graphe doit se greffer là où les
    // agents vont déjà, pas les attendre ailleurs.
    let nu = call("grep", serde_json::json!({"pattern": "fn merge_port_values", "extension": "rs"}));
    assert!(!nu.contains("## Graphe"), "sans relation, grep reste un grep : {nu}");

    let avec = call("grep", serde_json::json!({
        "pattern": "fn merge_port_values", "extension": "rs", "relation": "CONSUMES",
    }));
    eprintln!("[grep + CONSUMES]\n{avec}");
    assert!(sans_fraicheur(&avec).starts_with("**Pattern:**"), "{avec}");
    assert!(avec.contains("## Graphe"), "{avec}");
    assert!(avec.contains("└── ~ Consumes ~"), "{avec}");
    assert!(avec.contains("merge_port_values"), "{avec}");

    // Une relation inventée est refusée **avec la liste**, comme partout.
    let faux = call("grep", serde_json::json!({
        "pattern": "fn merge_port_values", "extension": "rs", "relation": "HAS_SIGNALS",
    }));
    assert!(faux.contains("bad_choice") || faux.contains("inconnue"), "{faux}");

    // ── Les chemins, par rapport à où l'agent se tient ──────────────────
    //
    // `read`, `grep`, `list` et `edit` parlent en chemins relatifs à la source
    // depuis toujours ; `search` rendait l'absolu du catalogue. L'agent devait
    // traduire de tête entre ce qu'on lui montrait et ce qu'il avait le droit
    // d'écrire — et chaque ligne portait soixante caractères de préfixe payés
    // en jetons (mesuré dans `fil-search-repare.md`, 28 août 2026).
    let releve = call("search", serde_json::json!({"target": "Scope", "query": "merge_port_values", "limit": 3}));
    assert!(!releve.contains("/home/"), "aucun chemin de disque dans une fiche : {releve}");
    // Et ce qu'on montre se recolle tel quel dans `read`.
    assert!(releve.contains("📍 `port.rs:"), "{releve}");
    let relu = call("read", serde_json::json!({"path": "port.rs", "offset": 192, "limit": 3}));
    assert!(!relu.contains("error"), "le chemin montré doit se lire tel quel : {relu}");

    // ── L'arbre de dépendances, sur du vrai code ────────────────────────
    //
    // C'est la seconde moitié de la maquette d'origine
    // (`brain_search_example_output.md`) : après la liste, les voisins
    // groupés par relation, en arbre ASCII. On le vérifie ici plutôt que sur
    // une donnée fabriquée, parce que ce qu'on veut savoir n'est pas « le
    // gabarit sait dessiner un arbre » mais « le graphe qu'on a ingéré a bien
    // les arêtes qu'on croit ».
    {
        // **Une arête qui vise un fichier existe vraiment.**
        //
        // Elle n'existait pas : `File` s'identifie par `["source", "path"]`
        // depuis le doc 04 v3, et la résolution des relations ne posait que
        // `path`. L'uuid dérivé de la clé partielle ne tombait jamais sur
        // celui du nœud inséré, donc **toutes** les arêtes `DEFINED_IN`
        // étaient perdues en silence — et l'arbre de dépendances, qui est la
        // seconde moitié de la fiche, était vide sur tout code réel.
        //
        // Rien n'échouait : `Scope` et `Library` ont une clé à un seul champ,
        // donc `CONSUMES` et `HAS_PARENT` marchaient. Seule la relation qui
        // vise un fichier tombait, et personne ne la vérifiait.
        let cat = catalog.lock().unwrap();
        let compte = |q: &str| match cat.execute_raw(q).unwrap().rows.first() {
            Some(row) => match row.first() {
                Some(rag3weaver::connection::CypherValue::Int(n)) => *n,
                _ => -1,
            },
            None => -1,
        };
        let scopes = compte("MATCH (s:Scope) RETURN count(s)");
        let definis = compte("MATCH (s:Scope)-[:DEFINED_IN]->(f:File) RETURN count(s)");
        let documentes = compte("MATCH (s:Scope) WHERE s.docstring <> '' RETURN count(s)");
        eprintln!("[graphe] {scopes} scopes, {definis} DEFINED_IN, {documentes} documentés");
        assert_eq!(definis, scopes, "chaque scope est défini dans un fichier");

        // **La documentation arrive jusqu'au graphe.** Elle n'arrivait pas :
        // le parseur Rust posait `docstring: None` à ses sept points de
        // construction, comme C, C++, C# et Go — seuls Python et JS/TS
        // extrayaient la leur. La ligne `📝` de la fiche, celle qui dit en une
        // phrase *ce que fait* un scope avant qu'on ouvre le fichier, ne
        // pouvait donc exister sur aucun code que nous écrivons.
        assert!(documentes > 0, "port.rs est documenté : {documentes} scopes avec docstring");
    }
    let arbre = call("search", serde_json::json!({
        "target": "Scope", "query": "merge_port_values", "relation": "DEFINED_IN", "limit": 3,
    }));
    eprintln!("[arbre DEFINED_IN]\n{arbre}");
    assert!(arbre.contains("## Dependency Graph"), "{arbre}");
    assert!(arbre.contains("~ Defined in ~"), "{arbre}");
    assert!(arbre.contains("port.rs (File)"), "le voisin est le fichier réel : {arbre}");
    // Les branches de l'arbre, pas des puces : la forme de la maquette.
    assert!(arbre.contains("└── ") || arbre.contains("├── "), "{arbre}");
    // Un fichier a pour titre son chemin : ne pas l'écrire deux fois.
    assert!(!arbre.contains("port.rs (File) @ port.rs"), "{arbre}");

    // Et la même chose vers l'amont : qui appelle ce scope.
    let amont = call("search", serde_json::json!({
        "target": "Scope", "query": "merge_port_values", "relation": "CONSUMED_BY", "limit": 3,
    }));
    eprintln!("[arbre CONSUMED_BY]\n{amont}");
    // L'en-tête est là même avec une relation : `RenderResultsNode` laisse
    // passer la requête comme il laisse passer les résultats, donc l'étage
    // extérieur sait ce qu'on a cherché. Sans ce passe-plat, `source.query`
    // reste consommé dans le sous-graphe et invisible du dehors.
    assert!(sans_fraicheur(&amont).starts_with("# Search:") || sans_fraicheur(&amont).starts_with("**No results."), "{amont}");
    // Ce qui compte est là : les voisins, sans les champs internes.
    assert!(!amont.contains("content_hash"), "une empreinte de 64 caractères ne dit rien : {amont}");
}

/// `edit` sur un instantané indexé : le fichier est réécrit, ré-ingéré —
/// le scope renommé disparaît, le nouveau est trouvé avec son scope, et
/// `read` ne voit plus de péremption. Puis `list` dit l'état de chaque fichier.
#[test]
#[ignore]
fn edit_reingests_the_file_and_list_reports_state() {
    let root = dataflow_dir();
    let all = read_sources(&root).unwrap();
    let pick = |name: &str| all.iter().find(|(p, _)| p == name).cloned().expect(name);
    let snapshot = Snapshot::new("remote-demo", [pick("services.rs"), pick("port.rs")]);
    let catalog = setup();
    let analysis = analyze_source(&snapshot).unwrap();
    catalog.lock().unwrap().ingest_code(&analysis).unwrap();

    // Un fichier non indexé, pour que `list` ait les trois états.
    snapshot.insert("NOTES.md", "notes\n");

    let mut cat = catalog.lock().unwrap();
    // Renommer une fonction : `merge_port_values` → `merge_two_port_values`.
    let before = grep_files(&snapshot, Some(&cat), "fn merge_port_values", &GrepOptions::default()).unwrap();
    assert_eq!(before.total_found, 1);
    let r = edit_file(
        &snapshot,
        Some(&mut cat),
        "port.rs",
        &EditOp::Replace { old: "pub fn merge_port_values(".into(), new: "pub fn merge_two_port_values(".into() },
    )
    .unwrap();
    eprintln!("{}", r.to_markdown());
    let reingest = r.reingest.as_ref().expect("catalogue → ré-ingestion");
    assert_eq!(reingest.scopes_deleted, 1, "the old scope key is gone");
    assert!(reingest.scopes_upserted > 10);
    assert_eq!(reingest.failed, 0);

    // L'index est à jour : plus de péremption, et le nouveau nom porte son scope.
    let read = read_file(&snapshot, Some(&cat), "port.rs", r.first_changed_line.unwrap(), 3).unwrap();
    assert_eq!(read.stale, Some(false), "re-ingested → fresh");
    assert!(read.text.contains("merge_two_port_values"));
    let after = grep_files(&snapshot, Some(&cat), "fn merge_two_port_values", &GrepOptions::default()).unwrap();
    assert_eq!(after.total_found, 1);
    assert_eq!(after.matches[0].scope.as_ref().map(|s| s.name.as_str()), Some("merge_two_port_values"));
    assert_eq!(after.matches[0].stale, Some(false));
    let gone = cat.find_by_field(SCOPE, "name", rag3weaver::connection::CypherValue::String("merge_port_values".into()), &["key"]).unwrap();
    assert!(gone.is_empty(), "the renamed scope must not survive: {gone:?}");

    // `list` : indexé, périmé, non indexé.
    snapshot.insert("services.rs", format!("{}\n// touched\n", pick("services.rs").1));
    let l = list_files(&snapshot, Some(&cat), None, rag3weaver::code_tools::ListPage::all(0), true).unwrap();
    eprintln!("{}", l.to_markdown());
    let state = |p: &str| l.entries.iter().find(|e| e.path == p).map(|e| (e.indexed, e.stale)).unwrap();
    assert_eq!(state("port.rs"), (Some(true), Some(false)));
    assert_eq!(state("services.rs"), (Some(true), Some(true)));
    assert_eq!(state("NOTES.md"), (Some(false), None));
    let md = l.to_markdown();
    assert!(md.contains("`port.rs`") && md.contains("✓indexed") && md.contains("⚠stale") && md.contains("(not indexed)"), "{md}");
}

// ═════════════════════════════════════════════════════════════════════════════
// 6. L'ordre d'ingestion ne doit rien changer
// ═════════════════════════════════════════════════════════════════════════════

/// Deux fichiers, dont l'un référence l'autre. Ingérés ensemble, puis dans
/// les deux ordres possibles, **un par un** : les trois graphes doivent
/// porter la même relation `CONSUMES`. C'est le test que Lucie a posé, et
/// celui qui manquait à RAGForge (doc 17).
#[test]
#[ignore]
fn ingestion_order_does_not_change_the_graph() {
    use rag3weaver::code::{analyze, SCOPE};
    use rag3weaver::connection::CypherValue;

    const LIB: &str = "pub fn compute_total(x: i32) -> i32 {\n    x * 2\n}\n";
    const APP: &str = "use crate::lib_mod::compute_total;\n\npub fn run() -> i32 {\n    compute_total(21)\n}\n";

    // Les arêtes `CONSUMES` du graphe, en (nom source, nom cible).
    let edges = |cat: &mut rag3weaver::Catalog| -> Vec<(String, String)> {
        let rows = cat
            .execute_raw("MATCH (a:Scope)-[:CONSUMES]->(b:Scope) RETURN a.name, b.name")
            .unwrap();
        let mut out: Vec<(String, String)> = rows
            .rows
            .iter()
            .filter_map(|r| match (r.first(), r.get(1)) {
                (Some(CypherValue::String(a)), Some(CypherValue::String(b))) => Some((a.clone(), b.clone())),
                _ => None,
            })
            .collect();
        out.sort();
        out.dedup();
        out
    };

    let ingest = |sources: Vec<Vec<(String, String)>>| -> Vec<(String, String)> {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for batch in sources {
            let analysis = analyze("/projet", batch);
            let report = cat.ingest_code(&analysis).unwrap();
            eprintln!(
                "[lot] scopes={} relations={} symboles={} inter-lots={} en attente={} ambigus={}",
                report.scopes, report.relations, report.symbols,
                report.linked_across_batches, report.still_pending, report.ambiguous
            );
        }
        edges(&mut cat)
    };

    let lib = || ("lib_mod.rs".to_string(), LIB.to_string());
    let app = || ("app.rs".to_string(), APP.to_string());

    // Un `Symbol` n'a ni chunk ni vecteur — mais il reste **cherchable**,
    // parce que l'index plein texte vit sur la table parente. C'est tout
    // l'intérêt de garder BM25 dessus : retrouver un symbole par son nom.
    {
        let catalog = setup();
        catalog.lock().unwrap().ingest_code(&analyze("/projet", vec![lib(), app()])).unwrap();
        let found = Catalog::rechercher(&catalog, "Symbol", "compute_total", bm25("compute_total"))
            .unwrap();
        let names: Vec<String> = found.results.iter().map(name_of).collect();
        eprintln!("[symboles trouvés] {names:?}");
        assert!(names.iter().any(|n| n == "compute_total"), "{names:?}");
        // Sans chunk : pas d'extrait, et c'est attendu.
        assert!(found.results.iter().all(|r| r.chunk.is_none()), "un Symbol n'a pas de chunk");
        let chunks = catalog.lock().unwrap().execute_raw("MATCH (c:Symbol_Chunk) RETURN count(c)").unwrap();
        eprintln!("[chunks de Symbol] {:?}", chunks.rows.first());
    }

    let together = ingest(vec![vec![lib(), app()]]);
    let lib_first = ingest(vec![vec![lib()], vec![app()]]);
    let app_first = ingest(vec![vec![app()], vec![lib()]]);

    eprintln!("[ensemble]   {together:?}");
    eprintln!("[lib puis app] {lib_first:?}");
    eprintln!("[app puis lib] {app_first:?}");

    // La relation attendue est là quand tout arrive d'un coup…
    assert!(
        together.iter().any(|(a, b)| a == "run" && b == "compute_total"),
        "le lot complet doit relier run → compute_total : {together:?}"
    );
    // …et l'ordre n'y change rien, dans les deux sens.
    assert_eq!(lib_first, together, "définition d'abord");
    assert_eq!(app_first, together, "usage d'abord — c'est le sens que le résolveur intra-lot ne peut pas voir");

    // Et l'entité `Scope` de la cible est bien la bonne, pas un homonyme.
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    let analysis = analyze("/projet", vec![app()]);
    cat.ingest_code(&analysis).unwrap();
    let report = cat.ingest_code(&analyze("/projet", vec![lib()])).unwrap();
    // Deux rendez-vous : `run` attendait `compute_total`, et le scope de
    // module du fichier aussi.
    assert_eq!(report.linked_across_batches, 2, "{report:?}");
    assert_eq!(report.ambiguous, 0, "{report:?}");
    assert!(cat.count(SCOPE).unwrap() >= 2);
}

// ═════════════════════════════════════════════════════════════════════════════
// 7. L'index vectoriel : incrémental contre construction en masse
// ═════════════════════════════════════════════════════════════════════════════

/// Le profil dit que 90 % de l'ingestion est l'insertion HNSW, ligne par
/// ligne (doc 18). `CREATE_VECTOR_INDEX` sur une table déjà remplie est
/// pourtant son mode nominal, et `DROP_VECTOR_INDEX` existe dans le fork
/// sans être utilisé nulle part. On mesure les deux, sur les mêmes fichiers.
#[test]
#[ignore]
fn building_the_vector_index_in_bulk_beats_row_by_row() {
    use std::time::Instant;

    let root = dataflow_dir();
    let sources = read_sources(&root).unwrap();
    let analysis = rag3weaver::code::analyze(&root, sources);
    eprintln!("[hnsw] {} fichiers, {} scopes", analysis.files.len(), analysis.scopes.len());

    // ── Chemin actuel : l'index existe pendant l'ingestion ──────────────
    let incremental = {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        let t = Instant::now();
        let report = cat.ingest_code(&analysis).unwrap();
        let ms = t.elapsed().as_millis();
        eprintln!("[hnsw] incrémental : {ms} ms (entités {} ms, symboles {} ms)", report.entities_ms, report.symbols_ms);
        ms
    };

    // ── Chemin en masse : détruire, charger, construire ─────────────────
    let (bulk, build_ms, results_after) = {
        let catalog = setup();
        let (load, build) = {
            let mut cat = catalog.lock().unwrap();
            // L'index et la colonne sont ceux du modèle courant, résolus — plus
            // `Scope_Chunk_vec` / `embedding` en dur (7 septembre 2026). Sur un
            // catalogue neuf, le modèle ne s'enregistre qu'au premier embarquement :
            // on manipule son index, donc on l'enregistre d'abord.
            cat.ensure_embedding_model().expect("enregistrer le modèle courant");
            // La table des morceaux de la forme de la base (version de scope).
            let table = rag3weaver::code::scope_chunks(&cat).unwrap().table;
            let st = cat.vector_storage(&table).expect("stockage du modèle courant");
            cat.execute_raw(&format!("CALL DROP_VECTOR_INDEX('{table}', '{}', skip_if_not_exists := true)", st.index))
                .expect("l'index doit pouvoir être détruit");
            let t = Instant::now();
            cat.ingest_code(&analysis).unwrap();
            let load = t.elapsed().as_millis();
            let t = Instant::now();
            cat.execute_raw(&format!("CALL CREATE_VECTOR_INDEX('{table}', '{}', '{}', metric := 'cosine', skip_if_exists := true)", st.index, st.column))
                .expect("l'index doit pouvoir être construit sur une table pleine");
            (load, t.elapsed().as_millis())
        };
        eprintln!("[hnsw] en masse : {load} ms de chargement + {build} ms de construction = {} ms", load + build);

        // Et il faut que la recherche vectorielle marche après.
        let opts = SearchOptions {
            consistency: Consistency::Immediate,
            signals: Some(SearchSignals::SEMANTIC),
            limit: 5,
            ..Default::default()
        };
        let found = Catalog::rechercher(&catalog, rag3weaver::code::SCOPE, "merge port values", opts).unwrap();
        (load + build, build, found.results.len())
    };

    eprintln!("[hnsw] incrémental {incremental} ms | en masse {bulk} ms (dont {build_ms} ms de construction) | vecteur après : {results_after} résultats");
    assert!(results_after > 0, "la recherche vectorielle doit marcher après une construction en masse");
    // Pas d'assertion sur le rapport : c'est une mesure, pas une promesse.
    // Le chiffre est imprimé pour la décision (doc 18).
}

// ═════════════════════════════════════════════════════════════════════════════
// 8. La bascule explicite, et sa réparation
// ═════════════════════════════════════════════════════════════════════════════

/// Le chemin en masse doit rendre **le même graphe** et un index vectoriel qui
/// cherche. Le rapport de vitesse est mesuré au test 7 ; ici on teste la
/// correction, sur un corpus tenu à la main.
#[test]
#[ignore]
fn the_bulk_switch_yields_the_same_graph_and_a_working_vector_index() {
    let root = dataflow_dir();
    let sources: Vec<(String, String)> = read_sources(&root).unwrap().into_iter().take(4).collect();
    let analysis = rag3weaver::code::analyze(&root, sources);

    let semantic = || SearchOptions {
        consistency: Consistency::Immediate,
        signals: Some(SearchSignals::SEMANTIC),
        limit: 5,
        ..Default::default()
    };

    let normal = {
        let catalog = setup();
        let r = catalog.lock().unwrap().ingest_code(&analysis).unwrap();
        let found = Catalog::rechercher(&catalog, SCOPE, "merge port values", semantic()).unwrap();
        (r.files, r.scopes, r.relations, r.symbols, found.results.len())
    };

    let bulk = {
        let catalog = setup();
        let r = catalog
            .lock()
            .unwrap()
            .bulk_vector_index(&[FILE, SCOPE, "Library"], |c| c.ingest_code(&analysis))
            .unwrap()
            .unwrap();
        let found = Catalog::rechercher(&catalog, SCOPE, "merge port values", semantic()).unwrap();
        (r.files, r.scopes, r.relations, r.symbols, found.results.len())
    };

    eprintln!("[en masse] normal {normal:?} | en masse {bulk:?}");
    assert_eq!(normal.0, bulk.0, "mêmes fichiers");
    assert_eq!(normal.1, bulk.1, "mêmes scopes");
    assert_eq!(normal.2, bulk.2, "mêmes relations");
    assert_eq!(normal.3, bulk.3, "mêmes symboles");
    assert!(bulk.4 > 0, "la recherche vectorielle doit marcher après une construction en masse");
}

/// Et si le chargement s'interrompt entre la destruction et la reconstruction ?
/// La réouverture rebâtit — sans quoi la recherche vectorielle rendrait moins
/// de résultats **en silence**. L'interruption est une **panique rattrapée**
/// dans la fermeture, suivie d'une fermeture propre et d'une réouverture
/// **dans le même processus** : ce test prouve la réparation par le drapeau,
/// pas la reprise après une mort (journal §6, 3 octobre 2026). La mort par
/// SIGKILL et la réouverture dans un processus neuf sont dans
/// `e2e_arret_brutal`.
#[test]
#[ignore]
fn a_bulk_load_interrupted_by_a_caught_panic_is_repaired_on_reopen() {
    use std::panic::AssertUnwindSafe;

    // The base and its neighbours (`.fts`, `.extensions`, `.readers`) live in a temporary directory held to the end
    // of the test, dropped after the catalogue: nothing stays in the suite's TMPDIR (entry 7 of the handover).
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("rag3weaver-bulk");

    let open = |register: bool| {
        let conn = Rag3dbConnection::new(&dir).expect("base sur disque");
        let boxed: Box<dyn rag3weaver::connection::DbConnection> = Box::new(conn);
        load_extensions(boxed.as_ref());
        let config = CatalogConfig { name: Some("code-e2e".into()), embedding_dim: 64, ..Default::default() };
        let mut catalog = Catalog::new(boxed, Box::new(HashEmbedder::new(64)), config);
        catalog.initialize().unwrap();
        if register {
            register_code_schema(&mut catalog, default_scope_chunking()).unwrap();
        }
        catalog
    };

    let root = dataflow_dir();
    let sources: Vec<(String, String)> = read_sources(&root).unwrap().into_iter().take(3).collect();
    let analysis = rag3weaver::code::analyze(&root, sources);

    {
        let mut cat = open(true);
        cat.ingest_code(&analysis).unwrap();
        // Le processus meurt au milieu du chargement : l'index est détruit,
        // le drapeau est posé, la reconstruction n'a pas lieu.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let dead = std::panic::catch_unwind(AssertUnwindSafe(|| {
            let _ = cat.bulk_vector_index(&[SCOPE], |_| panic!("le processus meurt ici"));
        }));
        std::panic::set_hook(hook);
        assert!(dead.is_err(), "la panique doit traverser");
    }

    // Réouverture **sans** redéclarer le schéma : rien d'autre que la
    // réparation ne peut recréer l'index.
    let cat = Arc::new(Mutex::new(open(false)));
    let found = Catalog::rechercher(
        &cat,
        SCOPE,
        "merge port values",
        SearchOptions {
            consistency: Consistency::Immediate,
            signals: Some(SearchSignals::SEMANTIC),
            limit: 5,
            ..Default::default()
        },
    )
    .unwrap();
    eprintln!("[réparation] {} résultats après réouverture", found.results.len());
    assert!(found.results.len() > 0, "l'index vectoriel doit être rebâti à l'ouverture");

    drop(cat);
    let _ = std::fs::remove_dir_all(&dir);
}

// ═════════════════════════════════════════════════════════════════════════════
// 9. Un `edit` doit refaire les relations **entrantes**
// ═════════════════════════════════════════════════════════════════════════════

/// Le test qui manquait (doc 17 §7, point 4), et qui a servi deux fois.
///
/// `lib_mod.rs` définit `compute_total`, `app.rs` l'appelle, les deux sont
/// ingérés **ensemble**. Puis un `edit` change la **signature**.
///
/// Avant, l'identité d'un scope contenait le hash de sa signature : le scope
/// était détruit, ses arêtes entrantes mouraient, et la couche `Symbol`
/// devait les refaire — ce qu'elle ne savait faire que pour `CONSUMES`.
/// Maintenant l'identité n'en dépend plus : **rien n'est détruit**, et la
/// question ne se pose plus pour aucun type de relation.
#[test]
#[ignore]
fn editing_a_signature_destroys_nothing_and_keeps_the_incoming_edges() {
    use rag3weaver::connection::CypherValue;

    const LIB: &str = "pub fn compute_total(x: i32) -> i32 {\n    x * 2\n}\n";
    const APP: &str = "use crate::lib_mod::compute_total;\n\npub fn run() -> i32 {\n    compute_total(21)\n}\n";

    let snapshot = Snapshot::new("worktree:/projet", [
        ("lib_mod.rs".to_string(), LIB.to_string()),
        ("app.rs".to_string(), APP.to_string()),
    ]);
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze_source(&snapshot).unwrap()).unwrap();

    let key_of = |cat: &mut rag3weaver::Catalog, name: &str| -> Vec<String> {
        // Au rang lu : sous les générations, la ligne retirée garde la même clé.
        let visible = cat.condition_visible("s").map(|c| format!(" WHERE {c}")).unwrap_or_default();
        let rows = cat
            .execute_raw(&format!("MATCH (s:Scope {{name: '{name}'}}){visible} RETURN s.key"))
            .unwrap();
        rows.rows.iter().filter_map(|r| r.first().and_then(|v| v.as_str()).map(String::from)).collect()
    };

    let before_key = key_of(&mut cat, "compute_total");
    let before = edges(&mut cat, "CONSUMES");
    eprintln!("[avant] clé {before_key:?} | {before:?}");
    assert!(before.contains(&("run".to_string(), "compute_total".to_string())), "{before:?}");

    // La signature change. Le nom, le parent et le fichier, non.
    let r = edit_file(
        &snapshot,
        Some(&mut cat),
        "lib_mod.rs",
        &EditOp::Replace {
            old: "pub fn compute_total(x: i32) -> i32 {".into(),
            new: "pub fn compute_total(x: i32, factor: i32) -> i32 {".into(),
        },
    )
    .unwrap();
    let reingest = r.reingest.as_ref().expect("catalogue → ré-ingestion");
    eprintln!("[réingestion] {reingest:?}");
    assert_eq!(reingest.scopes_deleted, 0, "l'identité ne dépend plus de la signature");
    assert_eq!(key_of(&mut cat, "compute_total"), before_key, "la clé ne bouge pas");

    // Le contenu, lui, est bien à jour.
    let rows = cat
        .execute_raw("MATCH (s:Scope {name: 'compute_total'}) RETURN s.signature")
        .unwrap();
    let signatures: Vec<String> = rows
        .rows
        .iter()
        .filter_map(|r| r.first().and_then(|v| v.as_str()).map(String::from))
        .collect();
    eprintln!("[signature] {signatures:?}");
    assert!(signatures.iter().any(|s| s.contains("factor")), "{signatures:?}");

    // Et les entrantes n'ont jamais été touchées — `app.rs` n'a pas été relu.
    let after = edges(&mut cat, "CONSUMES");
    let back = edges(&mut cat, "CONSUMED_BY");
    eprintln!("[après] CONSUMES {after:?} | CONSUMED_BY {back:?}");
    assert!(after.contains(&("run".to_string(), "compute_total".to_string())), "{after:?}");
    assert!(back.contains(&("compute_total".to_string(), "run".to_string())), "{back:?}");
    let _ = CypherValue::Null;
}

/// Et quand une identité change pour de bon — un **renommage** —, le scope
/// est bien détruit, les entrantes meurent avec lui, et c'est la couche
/// `Symbol` qui les refait quand le nom revient. C'est le chemin de
/// réparation, celui qui reste nécessaire.
#[test]
#[ignore]
fn renaming_back_and_forth_rebuilds_the_incoming_edges_through_the_symbol() {
    const LIB: &str = "pub fn compute_total(x: i32) -> i32 {\n    x * 2\n}\n";
    const APP: &str = "use crate::lib_mod::compute_total;\n\npub fn run() -> i32 {\n    compute_total(21)\n}\n";

    let snapshot = Snapshot::new("worktree:/projet", [
        ("lib_mod.rs".to_string(), LIB.to_string()),
        ("app.rs".to_string(), APP.to_string()),
    ]);
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze_source(&snapshot).unwrap()).unwrap();
    assert!(edges(&mut cat, "CONSUMES").contains(&("run".to_string(), "compute_total".to_string())));

    // Renommer : l'ancien scope disparaît, et l'arête avec lui — `app.rs`
    // appelle un nom qui n'existe plus, c'est correct.
    let r = edit_file(&snapshot, Some(&mut cat), "lib_mod.rs",
        &EditOp::Replace { old: "pub fn compute_total(".into(), new: "pub fn compute_grand_total(".into() }).unwrap();
    eprintln!("[renommage] {:?}", r.reingest);
    assert_eq!(r.reingest.as_ref().unwrap().scopes_deleted, 1, "un renommage est bien une autre identité");
    let orphan = edges(&mut cat, "CONSUMES");
    eprintln!("[orphelin] {orphan:?}");
    assert!(!orphan.contains(&("run".to_string(), "compute_total".to_string())), "{orphan:?}");

    // Le nom revient : le rendez-vous est toujours inscrit dans le graphe,
    // et l'arête se refait sans qu'`app.rs` soit relu.
    let r = edit_file(&snapshot, Some(&mut cat), "lib_mod.rs",
        &EditOp::Replace { old: "pub fn compute_grand_total(".into(), new: "pub fn compute_total(".into() }).unwrap();
    eprintln!("[retour] {:?}", r.reingest);
    let back = edges(&mut cat, "CONSUMES");
    eprintln!("[refait] {back:?}");
    assert!(
        back.contains(&("run".to_string(), "compute_total".to_string())),
        "la couche Symbol doit refaire l'entrante : {back:?}"
    );
}

/// Et le cas symétrique : un fichier **nouveau** qui référence l'existant.
/// C'est la demande de départ — « j'indexe un dossier, puis j'indexe un
/// nouveau fichier du dossier, les relations doivent se créer ».
#[test]
#[ignore]
fn a_new_file_added_alone_finds_what_the_folder_already_defined() {
    use rag3weaver::connection::CypherValue;

    const LIB: &str = "pub fn compute_total(x: i32) -> i32 {\n    x * 2\n}\n";
    const APP: &str = "use crate::lib_mod::compute_total;\n\npub fn run() -> i32 {\n    compute_total(21)\n}\n";

    let snapshot = Snapshot::new("worktree:/projet", [("lib_mod.rs".to_string(), LIB.to_string())]);
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze_source(&snapshot).unwrap()).unwrap();

    // Le fichier apparaît, et l'outil d'édition le crée puis l'ingère seul.
    let r = edit_file(&snapshot, Some(&mut cat), "app.rs", &EditOp::Write { content: APP.into() }).unwrap();
    assert!(r.created);
    eprintln!("[réingestion] {:?}", r.reingest);

    let rows = cat
        .execute_raw("MATCH (a:Scope)-[:CONSUMES]->(b:Scope) RETURN a.name, b.name")
        .unwrap();
    let edges: Vec<(String, String)> = rows
        .rows
        .iter()
        .filter_map(|r| match (r.first(), r.get(1)) {
            (Some(CypherValue::String(a)), Some(CypherValue::String(b))) => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect();
    eprintln!("[arêtes] {edges:?}");
    assert!(
        edges.contains(&("run".to_string(), "compute_total".to_string())),
        "le fichier ajouté seul doit retrouver la définition déjà en base : {edges:?}"
    );
}

/// Les arêtes d'un type donné, en (nom source, nom cible), triées et dédupées.
fn edges(cat: &mut rag3weaver::Catalog, rel: &str) -> Vec<(String, String)> {
    use rag3weaver::connection::CypherValue;
    // Sous les générations, les deux bouts au rang lu : les lignes retirées gardent leurs arêtes, c'est
    // leur histoire, et une lecture brute la verrait.
    let visible = match (cat.condition_visible("a"), cat.condition_visible("b")) {
        (Some(a), Some(b)) => format!(" WHERE {a} AND {b}"),
        _ => String::new(),
    };
    let rows = cat
        .execute_raw(&format!("MATCH (a:Scope)-[:{rel}]->(b:Scope){visible} RETURN a.name, b.name"))
        .unwrap();
    let mut out: Vec<(String, String)> = rows
        .rows
        .iter()
        .filter_map(|r| match (r.first(), r.get(1)) {
            (Some(CypherValue::String(a)), Some(CypherValue::String(b))) => Some((a.clone(), b.clone())),
            _ => None,
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// L'invariant du doc 17 — « l'ordre d'ingestion ne change pas le graphe » —
/// n'a jamais été vérifié que sur `CONSUMES`. Ici on le vérifie sur **toutes**
/// les relations entre scopes, avec un trait et son implémentation dans deux
/// fichiers différents.
#[test]
#[ignore]
fn ingestion_order_does_not_change_the_typed_relations_either() {
    use rag3weaver::code::analyze;

    const LIB: &str = "pub trait Compute {\n    fn go(&self) -> i32;\n}\n\npub struct Base;\n";
    const APP: &str = "use crate::lib_mod::{Base, Compute};\n\npub struct Runner;\n\nimpl Compute for Runner {\n    fn go(&self) -> i32 {\n        21\n    }\n}\n";

    let lib = || ("lib_mod.rs".to_string(), LIB.to_string());
    let app = || ("app.rs".to_string(), APP.to_string());

    let all_edges = |cat: &mut rag3weaver::Catalog| -> Vec<(String, String, String)> {
        let mut out = Vec::new();
        for rel in ["CONSUMES", "INHERITS_FROM", "IMPLEMENTS", "DECORATES"] {
            for (a, b) in edges(cat, rel) {
                out.push((rel.to_string(), a, b));
            }
        }
        out.sort();
        out
    };

    let ingest = |batches: Vec<Vec<(String, String)>>| -> Vec<(String, String, String)> {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for batch in batches {
            cat.ingest_code(&analyze("/projet", batch)).unwrap();
        }
        all_edges(&mut cat)
    };

    let together = ingest(vec![vec![lib(), app()]]);
    let lib_first = ingest(vec![vec![lib()], vec![app()]]);
    let app_first = ingest(vec![vec![app()], vec![lib()]]);

    eprintln!("[ensemble]     {together:?}");
    eprintln!("[lib puis app] {lib_first:?}");
    eprintln!("[app puis lib] {app_first:?}");

    assert_eq!(lib_first, together, "définition d'abord");
    assert_eq!(app_first, together, "usage d'abord");

    // Et changer la signature du **trait** ne détruit pas l'implémentation
    // venue d'ailleurs — c'est le cas typé de l'identité stable, celui que le
    // test sur `compute_total` ne couvre que pour `CONSUMES`.
    let snapshot = Snapshot::new("worktree:/projet", [
        ("lib_mod.rs".to_string(), LIB.to_string()),
        ("app.rs".to_string(), APP.to_string()),
    ]);
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze_source(&snapshot).unwrap()).unwrap();
    assert!(edges(&mut cat, "IMPLEMENTS").contains(&("Runner".to_string(), "Compute".to_string())));

    let r = edit_file(&snapshot, Some(&mut cat), "lib_mod.rs",
        &EditOp::Replace { old: "pub trait Compute {".into(), new: "pub trait Compute: Send {".into() }).unwrap();
    eprintln!("[trait modifié] {:?}", r.reingest);
    assert_eq!(r.reingest.as_ref().unwrap().scopes_deleted, 0, "changer la signature d'un trait ne détruit rien");
    let after = edges(&mut cat, "IMPLEMENTS");
    eprintln!("[IMPLEMENTS après] {after:?}");
    assert!(
        after.contains(&("Runner".to_string(), "Compute".to_string())),
        "l'implémentation venue d'un autre fichier survit : {after:?}"
    );
}

/// L'ambiguïté : deux fichiers définissent `helper`, un troisième l'appelle.
/// La matérialisation **s'abstient** — une arête manquante vaut mieux qu'une
/// fausse. Ce test dit ce qu'on perd, et surtout ce qu'on **ne perd pas** :
/// le rendez-vous reste dans le graphe, donc les candidats restent
/// interrogeables. L'information n'est pas jetée, elle n'est pas *raccourcie*.
#[test]
#[ignore]
fn an_ambiguous_name_abstains_but_keeps_its_candidates_in_the_graph() {
    use rag3weaver::code::analyze;
    use rag3weaver::connection::CypherValue;

    let one = || ("one.rs".to_string(), "pub fn helper() -> i32 {\n    1\n}\n".to_string());
    let two = || ("two.rs".to_string(), "pub fn helper() -> i32 {\n    2\n}\n".to_string());
    let user = || ("user.rs".to_string(), "pub fn run() -> i32 {\n    helper()\n}\n".to_string());

    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    // Chacun seul : le résolveur du lot ne peut rien relier lui-même.
    for batch in [one(), two(), user()] {
        let report = cat.ingest_code(&analyze("/projet", vec![batch])).unwrap();
        eprintln!("[lot] ambigus={} en attente={} inter-lots={}", report.ambiguous, report.still_pending, report.linked_across_batches);
    }

    let linked = edges(&mut cat, "CONSUMES");
    eprintln!("[relié] {linked:?}");
    assert!(
        !linked.contains(&("run".to_string(), "helper".to_string())),
        "deux définisseurs : on s'abstient plutôt que de choisir au hasard — {linked:?}"
    );

    // Mais tout est là pour répondre « qui définit ce nom ? ».
    let rows = cat
        .execute_raw("MATCH (d:Scope)-[:DEFINES]->(s:Symbol {name: 'helper'}) RETURN d.file_path")
        .unwrap();
    let definers: Vec<String> = rows.rows.iter().filter_map(|r| r.first().and_then(|v| v.as_str()).map(String::from)).collect();
    let rows = cat
        .execute_raw("MATCH (m:Scope)-[:MENTIONS]->(s:Symbol {name: 'helper'}) RETURN m.name")
        .unwrap();
    let mentioners: Vec<String> = rows.rows.iter().filter_map(|r| r.first().and_then(|v| v.as_str()).map(String::from)).collect();
    eprintln!("[candidats] définis par {definers:?} | mentionné par {mentioners:?}");
    assert_eq!(definers.len(), 2, "les deux candidats restent interrogeables : {definers:?}");
    assert!(mentioners.contains(&"run".to_string()), "{mentioners:?}");
    let _ = CypherValue::Null;
}

/// **Une variable typée choisit sa méthode parmi les homonymes.** `run` est
/// défini par `Node` et par `Other` : la voie des rendez-vous s'abstenait.
/// `go(n: &Node)` appelle `n.run()` : le type lu par codeparsers
/// (`qualifier_type`) voyage sur `MENTIONS` et désigne le `run` de `Node`,
/// dans les deux ordres d'ingestion — y compris quand `Other` arrive avant
/// `Node` et que `run` n'a qu'un définisseur, du mauvais type. `vague()`
/// appelle `run()` sans type : l'abstention, comme avant.
#[test]
#[ignore]
fn a_typed_variable_picks_its_method_among_homonyms() {
    use rag3weaver::code::analyze;
    use rag3weaver::connection::CypherValue;

    let node = || ("node.rs".to_string(), "pub struct Node;\nimpl Node {\n    pub fn run(&self) -> i32 {\n        1\n    }\n}\n".to_string());
    let other = || ("other.rs".to_string(), "pub struct Other;\nimpl Other {\n    pub fn run(&self) -> i32 {\n        2\n    }\n}\n".to_string());
    // Un `impl` générique : son parent s'écrit `Wrap<'a>`, le type lu `Wrap`.
    let wrap = || ("wrap.rs".to_string(), "pub struct Wrap<'a> { s: &'a str }\nimpl<'a> Wrap<'a> {\n    pub fn run(&self) -> i32 {\n        3\n    }\n}\n".to_string());
    let user = || ("user.rs".to_string(), "pub fn go(n: &Node) -> i32 {\n    n.run()\n}\n\npub fn vague() -> i32 {\n    run()\n}\n\npub fn enveloppe(w: &Wrap) -> i32 {\n    w.run()\n}\n".to_string());

    for (i, ordre) in [vec![node(), other(), wrap(), user()], vec![user(), wrap(), other(), node()]].into_iter().enumerate() {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for lot in ordre {
            cat.ingest_code(&analyze("/projet", vec![lot])).unwrap();
        }
        let rows = cat
            .execute_raw("MATCH (a:Scope)-[:CONSUMES]->(b:Scope {name: 'run'}) RETURN a.name, b.parent_name")
            .unwrap();
        let appels: Vec<(String, String)> = rows
            .rows
            .iter()
            .filter_map(|r| match (r.first(), r.get(1)) {
                (Some(CypherValue::String(a)), Some(CypherValue::String(b))) => Some((a.clone(), b.clone())),
                _ => None,
            })
            .collect();
        eprintln!("[appels de run] {appels:?}");
        assert!(appels.contains(&("go".to_string(), "Node".to_string())), "go appelle le run de Node : {appels:?}");
        assert!(!appels.contains(&("go".to_string(), "Other".to_string())), "et pas celui d'Other : {appels:?}");
        assert!(
            appels.iter().any(|(a, p)| a == "enveloppe" && p.starts_with("Wrap")),
            "le type lu `Wrap` désigne le parent générique `Wrap<'a>` : {appels:?}"
        );
        if i == 0 {
            // Dans l'autre ordre, `vague` se relie au seul `run` connu quand
            // il arrive et le garde quand le nom devient ambigu : la
            // fragilité connue (« un nom unique devenu ambigu garde ses
            // anciennes arêtes »), pas l'objet de ce test.
            assert!(!appels.iter().any(|(a, _)| a == "vague"), "sans type, on s'abstient : {appels:?}");
        }
    }
}

/// **Une définition faite hors de sa classe rejoint sa classe** (4 octobre
/// 2026). En C++, `int Foo::bar(int x) const {…}` dans foo.cpp définit un
/// membre de la classe `Foo` déclarée dans foo.h. Le parent n'est pas dans
/// le fichier : la définition prend rendez-vous avec lui par son nom, et la
/// voie des `Symbol` la relie à la **classe** (`HAS_PARENT`, et `PARENT_OF`
/// en retour), pas au constructeur `Foo::Foo`, qui porte le même nom. La
/// classe, elle, garde ce qu'elle déclare (`declarations`, avec la ligne de
/// foo.h) : c'est ce que `usages` rendra (« déclaré foo.h:3 dans Foo »).
/// Dans les deux ordres d'ingestion.
#[test]
#[ignore]
fn an_out_of_class_definition_joins_its_class() {
    use rag3weaver::code::analyze;
    use rag3weaver::connection::CypherValue;

    let entete = || ("foo.h".to_string(), "class Foo {\npublic:\n    int bar(int x) const;\n    Foo();\n};\n".to_string());
    let corps = || {
        (
            "foo.cpp".to_string(),
            "#include \"foo.h\"\n\nFoo::Foo() {}\n\nint Foo::bar(int x) const {\n    return x;\n}\n".to_string(),
        )
    };
    for ordre in [vec![entete(), corps()], vec![corps(), entete()]] {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for lot in ordre {
            let rapport = cat.ingest_code(&analyze("/projet", vec![lot])).unwrap();
            assert_eq!(rapport.failed, 0, "aucun lien en échec : {rapport:?}");
        }
        let lignes = |q: &str| -> Vec<(String, String, String)> {
            cat.execute_raw(q)
                .unwrap()
                .rows
                .iter()
                .filter_map(|r| match (r.first(), r.get(1), r.get(2)) {
                    (Some(CypherValue::String(a)), Some(CypherValue::String(b)), Some(CypherValue::String(c))) => {
                        Some((a.clone(), b.clone(), c.clone()))
                    }
                    _ => None,
                })
                .collect()
        };
        let parents = lignes("MATCH (a:Scope)-[:HAS_PARENT]->(b:Scope) WHERE a.name = 'bar' RETURN a.file_path, b.name, b.scope_type");
        eprintln!("[parent de bar] {parents:?}");
        assert_eq!(parents.len(), 1, "bar a un seul parent : {parents:?}");
        assert!(parents[0].0.ends_with("foo.cpp") && parents[0].1 == "Foo" && parents[0].2 == "class", "la classe Foo de foo.h : {parents:?}");
        let enfants = lignes("MATCH (b:Scope)-[:PARENT_OF]->(a:Scope) WHERE a.name = 'bar' RETURN b.name, b.scope_type, a.file_path");
        assert_eq!(enfants.len(), 1, "et la réciproque : {enfants:?}");
        let declare = cat
            .execute_raw("MATCH (s:Scope) WHERE s.name = 'Foo' AND s.scope_type = 'class' RETURN s.declarations")
            .unwrap()
            .rows;
        let json = declare.first().and_then(|r| r.first()).and_then(|v| v.as_str()).unwrap_or("").to_string();
        eprintln!("[déclarations de Foo] {json}");
        let liste: serde_json::Value = serde_json::from_str(&json).unwrap_or_else(|e| panic!("JSON : {e} — {json}"));
        assert!(
            liste.as_array().is_some_and(|l| l.iter().any(|d| d["name"] == "bar" && d["line"] == 3 && d["kind"] == "method")),
            "Foo déclare bar à la ligne 3 de foo.h : {json}"
        );
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// 10. Grossir : un fichier, puis un autre, puis tout le projet
// ═════════════════════════════════════════════════════════════════════════════

/// Les quatre façons dont un index grossit dans la vraie vie :
/// fichier par fichier ; tout d'un coup ; **fichier par fichier puis tout
/// d'un coup** (on découvre le projet après coup) ; et **tout d'un coup puis
/// un fichier de plus**. Les quatre doivent converger vers le même graphe,
/// sans scope en double.
#[test]
#[ignore]
fn a_project_converges_however_it_was_ingested() {
    use rag3weaver::code::analyze;

    let a = || ("core.rs".to_string(),
        "pub trait Engine {\n    fn run(&self) -> i32;\n}\n\npub fn boot() -> i32 {\n    7\n}\n".to_string());
    let b = || ("app.rs".to_string(),
        "use crate::core::{boot, Engine};\n\npub struct Main;\n\nimpl Engine for Main {\n    fn run(&self) -> i32 {\n        boot()\n    }\n}\n".to_string());
    let c = || ("tools.rs".to_string(),
        "use crate::core::boot;\n\npub fn helper() -> i32 {\n    boot() + 1\n}\n".to_string());
    // Un manifeste : ce n'est pas du code, on veut voir ce qu'il devient.
    let manifest = || ("package.json".to_string(), "{\n  \"name\": \"demo\",\n  \"dependencies\": { \"left-pad\": \"1.0.0\" }\n}\n".to_string());

    let picture = |cat: &mut rag3weaver::Catalog| -> (Vec<(String, String, String)>, usize, usize) {
        let mut all = Vec::new();
        for rel in ["CONSUMES", "IMPLEMENTS", "INHERITS_FROM"] {
            for (x, y) in edges(cat, rel) {
                all.push((rel.to_string(), x, y));
            }
        }
        all.sort();
        (all, cat.count(SCOPE).unwrap(), cat.count(FILE).unwrap())
    };

    let run = |batches: Vec<Vec<(String, String)>>| -> (Vec<(String, String, String)>, usize, usize) {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for batch in batches {
            let r = cat.ingest_code(&analyze("/projet", batch)).unwrap();
            eprintln!("    lot : fichiers={} scopes={} symboles={} inter-lots={} attente={} ambigus={}",
                r.files, r.scopes, r.symbols, r.linked_across_batches, r.still_pending, r.ambiguous);
        }
        picture(&mut cat)
    };

    let whole = vec![a(), b(), c(), manifest()];

    eprintln!("[1] tout d'un coup");
    let at_once = run(vec![whole.clone()]);
    eprintln!("[2] un par un");
    let one_by_one = run(vec![vec![a()], vec![b()], vec![c()], vec![manifest()]]);
    eprintln!("[3] un par un, puis tout le projet");
    let then_whole = run(vec![vec![a()], vec![b()], vec![c()], whole.clone()]);
    eprintln!("[4] tout le projet, puis un fichier de plus");
    let then_one = run(vec![vec![a(), b(), manifest()], vec![c()]]);

    eprintln!("[1] {at_once:?}");
    eprintln!("[2] {one_by_one:?}");
    eprintln!("[3] {then_whole:?}");
    eprintln!("[4] {then_one:?}");

    assert_eq!(one_by_one, at_once, "un par un doit donner le même graphe que tout d'un coup");
    assert_eq!(then_whole, at_once, "découvrir le projet après coup ne doit rien dupliquer");
    assert_eq!(then_one, at_once, "un fichier de plus doit se raccrocher à l'existant");

    // Ce que le manifeste devient : rien, et il faut le savoir.
    let analysis = analyze("/projet", vec![manifest()]);
    eprintln!("[manifeste] fichiers={} scopes={} écartés={:?}",
        analysis.files.len(), analysis.scopes.len(), analysis.skipped);
}

/// Le même fichier ingéré depuis **deux copies du dépôt** — deux racines
/// différentes, le même chemin sous chacune — est **un seul fichier**.
/// Depuis le 11 octobre 2026 (décision (a), `workspace_path`), l'identité est
/// relative à la racine déclarée, en « / » : c'est ce qui permet à une base
/// née d'un reflink d'être ouverte sur un autre arbre du même dépôt sans
/// rien réindexer que le delta. (Avant : l'absolu dans l'ancre, et deux
/// copies ne partageaient rien.) Une même base n'a qu'une racine locale ; un
/// sous-dossier n'est pas une seconde racine, c'est un préfixe.
#[test]
#[ignore]
fn the_same_file_seen_from_two_copies_is_one_identity() {
    use rag3weaver::code::analyze;

    const SRC: &str = "pub fn boot() -> i32 {\n    7\n}\n";

    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze("/projet", vec![("src/core.rs".to_string(), SRC.to_string())])).unwrap();
    let after_first = (cat.count(FILE).unwrap(), cat.count(SCOPE).unwrap());
    // La copie, ailleurs sur le disque ; et son chemin donné à la Windows.
    cat.ingest_code(&analyze("/copie/projet", vec![("src\\core.rs".to_string(), SRC.to_string())])).unwrap();
    let after_second = (cat.count(FILE).unwrap(), cat.count(SCOPE).unwrap());

    eprintln!("[deux copies] après la première {after_first:?} | après la seconde {after_second:?}");
    assert_eq!(after_second, after_first, "deux copies, une seule identité");

    // Et le nom rangé est relatif à la racine, identique des deux côtés.
    let rows = cat.execute_raw("MATCH (f:File) RETURN f.path, f.source").unwrap();
    let named: Vec<(String, String)> = rows
        .rows
        .iter()
        .filter_map(|r| Some((r.first()?.as_str()?.to_string(), r.get(1)?.as_str()?.to_string())))
        .collect();
    eprintln!("[fichier] {named:?}");
    assert_eq!(named.len(), 1, "{named:?}");
    assert_eq!(named[0].0, "src/core.rs", "relatif à la racine, en « / »");
    assert_eq!(named[0].1, "file", "le système de fichiers est la source");
}

// ═════════════════════════════════════════════════════════════════════════════
// 11. Le domaine de travail : ce que l'agent a dans sa vision
// ═════════════════════════════════════════════════════════════════════════════

/// Un domaine est une **sélection**, pas un contenant : rien n'y est rangé,
/// tout y est reconnu. Trois fichiers dans trois endroits, un domaine qui
/// n'en reconnaît qu'un — et la recherche ne rend que celui-là, sans qu'on
/// ait rien réindexé (doc 05 §3).
#[test]
#[ignore]
fn a_work_domain_narrows_what_a_search_can_see() {
    use rag3weaver::code::analyze;
    use rag3weaver::work_domain::{Selector, WorkDomain};

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup();
    {
        let mut cat = catalog.lock().unwrap();
        // Trois endroits, aucun n'étant un dépôt : le domaine travaillera sur des
        // préfixes de chemin, ce qui est le cas le plus général.
        cat.ingest_code(&analyze("/projets", vec![("alpha/src/a.rs".to_string(), boot("alpha"))])).unwrap();
        cat.ingest_code(&analyze("/projets", vec![("beta/src/b.rs".to_string(), boot("beta"))])).unwrap();
        // Une seconde racine dans la même base se déclare sous un nom de source
        // (11 octobre 2026) : ses chemins relatifs ne se confondent pas.
        cat.ingest_code(&rag3weaver::code::analyze_with("/ailleurs", vec![("notes.rs".to_string(), boot("ailleurs"))], "worktree@ailleurs:/ailleurs")).unwrap();
    }

    let found = |catalog: &Arc<Mutex<Catalog>>, domain: &WorkDomain| -> Vec<String> {
        let opts = SearchOptions {
            consistency: Consistency::Immediate,
            signals: Some(SearchSignals::BM25),
            bm25_mode: BM25Mode::Contains,
            limit: 20,
            filter_condition: domain.to_filter("file_path"),
            ..Default::default()
        };
        let mut names: Vec<String> = Catalog::rechercher(catalog, SCOPE, "boot", opts).unwrap().results.iter().map(name_of).collect();
        names.sort();
        names.dedup();
        names
    };

    let tout = found(&catalog, &WorkDomain::everything());
    eprintln!("[tout] {tout:?}");
    assert!(tout.iter().any(|n| n == "boot_alpha") && tout.iter().any(|n| n == "boot_ailleurs"), "{tout:?}");

    // « Je travaille dans alpha » — beta et le reste sortent du champ.
    let alpha = WorkDomain::new("alpha").including(Selector { under: vec!["alpha/".into()], ..Default::default() });
    let vus = found(&catalog, &alpha);
    eprintln!("[alpha] {} → {vus:?}", alpha.describe());
    assert_eq!(vus, vec!["boot_alpha".to_string()], "{vus:?}");

    // Un domaine dispersé est une **union** : deux endroits qui n'ont rien à
    // voir, et rien d'autre.
    let deux = WorkDomain::new("les deux")
        .including(Selector { under: vec!["alpha/".into()], ..Default::default() })
        .including(Selector { sources: vec!["ailleurs".into()], ..Default::default() });
    let vus = found(&catalog, &deux);
    eprintln!("[dispersé] {} → {vus:?}", deux.describe());
    assert_eq!(vus, vec!["boot_ailleurs".to_string(), "boot_alpha".to_string()], "{vus:?}");

    // Et une exclusion l'emporte sur l'inclusion qui la contient.
    let sauf = WorkDomain::new("les projets sauf beta")
        .including(Selector { sources: vec!["file".into()], ..Default::default() })
        .excluding(Selector { under: vec!["beta/".into()], ..Default::default() });
    let vus = found(&catalog, &sauf);
    eprintln!("[exclusion] {} → {vus:?}", sauf.describe());
    assert_eq!(vus, vec!["boot_alpha".to_string()], "{vus:?}");
}

/// Le domaine **par câblage** : posé une fois dans le registre de services,
/// il rétrécit la recherche sans que la fiche ait rien à déclarer — et le
/// rendu dit ce qu'il ne montre pas.
#[test]
#[ignore]
fn a_domain_in_the_registry_narrows_the_graph_and_says_so() {
    use rag3weaver::code::analyze;
    use rag3weaver::dataflow::{DataflowGraph, DataflowRuntime, ServiceRegistry};
    use rag3weaver::work_domain::{Selector, WorkDomain, WORK_DOMAIN_SERVICE};

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup();
    {
        let mut cat = catalog.lock().unwrap();
        cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
        cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();
    }

    let render = |domain: Option<WorkDomain>| -> String {
        let mut graph = DataflowGraph::new();
        let opts = SearchOptions {
            consistency: Consistency::Immediate,
            signals: Some(SearchSignals::BM25),
            bm25_mode: BM25Mode::Contains,
            limit: 20,
            ..Default::default()
        };
        graph.add_node(Box::new(rag3weaver::dataflow::SearchSourceNode::new("src", SCOPE, "boot", opts))).unwrap();
        // Le composite `SearchTool` (search_base en un nœud, depuis la chute
        // de `KBSearchNode` le 18 septembre 2026) reçoit le payload par son
        // port `source.query`, donc il honore les options que
        // `SearchSourceNode` a posées — dont le domaine. Le chemin par
        // signal (`BM25SearchNode`) les **jette**, voir
        // `the_per_signal_path_drops_the_search_options_today`.
        let (composites, _outils) = rag3weaver::dataflow::builtin_graph_tools().unwrap();
        graph
            .add_from_registry(&composites, "SearchTool", "search", &serde_json::json!({"target": SCOPE, "query": "boot"}))
            .unwrap();
        graph.add_node(Box::new(rag3weaver::dataflow::RenderResultsNode::new("render"))).unwrap();
        graph.connect("src", "query", "search", "source.query").unwrap();
        graph.connect("search", "render.results", "render", "results").unwrap();

        let mut services = ServiceRegistry::new();
        {
            let cat = catalog.lock().unwrap();
            // Une seule source pour la liste : le catalogue la connaît.

            cat.register_search_services(&mut services);
        }
        services.register("catalog", catalog.clone());
        if let Some(d) = domain {
            services.register(WORK_DOMAIN_SERVICE, std::sync::Arc::new(d));
        }
        let runtime = DataflowRuntime::with_services(8, services);
        let out = runtime.execute(&mut graph).unwrap();
        out.get("render", "text").and_then(|v| v.downcast::<String>()).cloned().unwrap_or_default()
    };

    let tout = render(None);
    eprintln!("--- sans domaine ---\n{tout}");
    assert!(tout.contains("boot_alpha") && tout.contains("boot_beta"), "{tout}");
    assert!(!tout.contains("vision :"), "sans domaine, pas de ligne de vision : {tout}");

    let alpha = WorkDomain::new("alpha").including(Selector { under: vec!["alpha/".into()], ..Default::default() });
    let vu = render(Some(alpha));
    eprintln!("--- domaine alpha ---\n{vu}");
    assert!(vu.contains("boot_alpha"), "{vu}");
    assert!(!vu.contains("boot_beta"), "beta est hors du champ : {vu}");
    // La règle n° 3 : il dit ce qu'il ne montre pas.
    assert!(vu.contains("vision : alpha/"), "{vu}");
}

/// Le chemin **par signal** honore maintenant le filtre porté par la
/// requête — donc le domaine de travail.
///
/// Il le jetait : `extract_query_and_target` ne rendait que la chaîne et la
/// cible, si bien qu'un graphe composé à la main filtrait ou ne filtrait pas
/// selon le nœud branché, sans rien dire. La condition devient des offsets
/// lucivy (`Catalog::resolve_filter_to_ids`), que `search_bm25_chunked` prend comme
/// pré-filtre : le jeu d'ids descend jusqu'aux résolveurs et la `doc_freq`
/// est comptée sur le sous-ensemble.
///
/// Le vecteur et le sparse ne l'appliquent **pas encore** — leurs chemins ne
/// prennent pas d'offsets — mais ils le **disent** par un avertissement.
#[test]
#[ignore]
fn the_per_signal_path_honours_the_filter_carried_by_the_query() {
    use rag3weaver::code::analyze;
    use rag3weaver::dataflow::{DataflowGraph, DataflowRuntime, ServiceRegistry};
    use rag3weaver::work_domain::{Selector, WorkDomain, WORK_DOMAIN_SERVICE};

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup();
    {
        let mut cat = catalog.lock().unwrap();
        cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
        cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();
    }

    let opts = SearchOptions {
        consistency: Consistency::Immediate,
        signals: Some(SearchSignals::BM25),
        bm25_mode: BM25Mode::Contains,
        limit: 20,
        ..Default::default()
    };
    let mut graph = DataflowGraph::new();
    graph.add_node(Box::new(rag3weaver::dataflow::SearchSourceNode::new("src", SCOPE, "boot", opts))).unwrap();
    graph.add_node(Box::new(rag3weaver::dataflow::BM25SearchNode::new("bm25", 20))).unwrap();
    graph.connect("src", "query", "bm25", "query").unwrap();

    let mut services = ServiceRegistry::new();
    {
        let cat = catalog.lock().unwrap();
        // Une seule source pour la liste : le catalogue la connaît.

        cat.register_search_services(&mut services);
    }
    services.register("catalog", catalog.clone());
    services.register(
        WORK_DOMAIN_SERVICE,
        std::sync::Arc::new(WorkDomain::new("alpha").including(Selector { under: vec!["alpha/".into()], ..Default::default() })),
    );

    let out = DataflowRuntime::with_services(8, services).execute(&mut graph).unwrap();
    let results = out.get("bm25", "results")
        .and_then(|v| v.downcast::<Vec<rag3weaver::search_strategy::UnifiedResult>>())
        .cloned()
        .unwrap_or_default();
    let names: Vec<String> = results
        .iter()
        .filter_map(|r| r.data.as_ref()?.get("name")?.as_str().map(String::from))
        .collect();
    eprintln!("[par signal, domaine posé] {names:?}");
    assert_eq!(names, vec!["boot_alpha".to_string()], "le domaine restreint aussi le chemin par signal : {names:?}");
}

/// Le même domaine, sur le **chemin vectoriel**. Il ne se pré-filtre pas par
/// offsets — le HNSW ne connaît pas nos identités — mais par du Cypher sur
/// l'entité parente, que le catalogue compile (cellule comprise).
#[test]
#[ignore]
fn the_vector_path_honours_the_filter_too() {
    use rag3weaver::code::analyze;
    use rag3weaver::dataflow::{DataflowGraph, DataflowRuntime, ServiceRegistry};
    use rag3weaver::work_domain::{Selector, WorkDomain, WORK_DOMAIN_SERVICE};

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup();
    {
        let mut cat = catalog.lock().unwrap();
        cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
        cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();
    }

    let run = |domain: Option<WorkDomain>| -> Vec<String> {
        let opts = SearchOptions {
            consistency: Consistency::Immediate,
            signals: Some(SearchSignals::SEMANTIC),
            limit: 20,
            ..Default::default()
        };
        let mut graph = DataflowGraph::new();
        graph.add_node(Box::new(rag3weaver::dataflow::SearchSourceNode::new("src", SCOPE, "boot", opts))).unwrap();
        graph.add_node(Box::new(rag3weaver::dataflow::VectorSearchNode::new("vec", 20))).unwrap();
        graph.connect("src", "query", "vec", "query").unwrap();

        let mut services = ServiceRegistry::new();
        {
            let cat = catalog.lock().unwrap();
            cat.register_search_services(&mut services);
        }
        services.register("catalog", catalog.clone());
        if let Some(d) = domain {
            services.register(WORK_DOMAIN_SERVICE, std::sync::Arc::new(d));
        }
        let out = DataflowRuntime::with_services(8, services).execute(&mut graph).unwrap();
        let results = out.get("vec", "results")
            .and_then(|v| v.downcast::<Vec<rag3weaver::search_strategy::UnifiedResult>>())
            .cloned()
            .unwrap_or_default();
        let mut names: Vec<String> = results
            .iter()
            .filter_map(|r| r.data.as_ref()?.get("name")?.as_str().map(String::from))
            .collect();
        names.sort();
        names.dedup();
        names
    };

    let tout = run(None);
    eprintln!("[vecteur, sans domaine] {tout:?}");
    assert!(tout.contains(&"boot_alpha".to_string()) && tout.contains(&"boot_beta".to_string()), "{tout:?}");

    let vus = run(Some(WorkDomain::new("alpha").including(Selector { under: vec!["alpha/".into()], ..Default::default() })));
    eprintln!("[vecteur, domaine alpha] {vus:?}");
    assert_eq!(vus, vec!["boot_alpha".to_string()], "{vus:?}");
}

/// Un filtre sur un champ **parent** avec le signal vectoriel, par l'API
/// publique. Il **plantait** — « Cannot find property file_path for n » —
/// parce que le HNSW indexe la table de chunks et que le filtre était
/// compilé sur l'alias des chunks. Puis, la jointure faite, il ne filtrait
/// pas : `QUERY_VECTOR_INDEX` sur graphe projeté rend des nœuds hors
/// projection, bug du fork déjà connu et compensé pour la seule cellule.
///
/// Les deux sont corrigés : jointure vers le parent, et post-filtre.
#[test]
#[ignore]
fn catalog_search_with_a_vector_filter_on_a_parent_field() {
    use rag3weaver::code::analyze;
    use rag3weaver::work_domain::{Selector, WorkDomain};

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup();
    {
        let mut cat = catalog.lock().unwrap();
        cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
        cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();
    }

    let domain = WorkDomain::new("alpha").including(Selector { under: vec!["alpha/".into()], ..Default::default() });
    let opts = SearchOptions {
        consistency: Consistency::Immediate,
        signals: Some(SearchSignals::SEMANTIC),
        limit: 20,
        filter_condition: domain.to_filter("file_path"),
        ..Default::default()
    };
    let got = Catalog::rechercher(&catalog, SCOPE, "boot", opts);
    match &got {
        Ok(r) => {
            let names: Vec<String> = r.results.iter().map(name_of).collect();
            eprintln!("[catalog vecteur filtré] {names:?}");
        }
        Err(e) => eprintln!("[catalog vecteur filtré] ERREUR : {e}"),
    }
    let names: Vec<String> = got.expect("plus d'erreur de binder").results.iter().map(name_of).collect();
    assert_eq!(names, vec!["boot_alpha".to_string()], "et le filtre restreint vraiment : {names:?}");
}

/// **La question posée directement au moteur** : `QUERY_VECTOR_INDEX` sur un
/// graphe projeté respecte-t-il la projection ?
///
/// L'extension implémente pourtant un vrai semi-masque
/// (`query_hnsw_index.cpp`, « Pre-append semi mask before projection »). Ce
/// test dit ce qu'il en est **aujourd'hui, dans ce build**, plutôt que de
/// faire confiance à un commentaire écrit un autre jour.
#[test]
#[ignore]
fn does_the_projected_graph_actually_mask_the_vector_index() {
    use rag3weaver::code::analyze;

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup_sans_versions();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
    cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();

    let _ = cat.execute_raw("CALL DROP_PROJECTED_GRAPH('_probe', skip_if_not_exists := true)");
    let filter = "MATCH (n:Scope_Chunk) MATCH (n)-[:Scope_CHUNKED_FROM]->(p:Scope) WHERE p.file_path STARTS WITH 'alpha/' RETURN n";
    // Mêmes échappements que `search_vector_hnsw_filtered`.
    let escaped = filter.replace('\'', "\\'");
    cat.execute_raw(&format!("CALL PROJECT_GRAPH_CYPHER('_probe', '{escaped}')")).expect("projection");

    let dim = 64;
    let zeros = (0..dim).map(|_| "0.0").collect::<Vec<_>>().join(",");
    let idx = cat.vector_storage("Scope_Chunk").expect("stockage du modèle courant").index;
    let q = format!(
        "CALL QUERY_VECTOR_INDEX('_probe', '{idx}', [{zeros}], 20) \
         WITH node AS c MATCH (c)-[:Scope_CHUNKED_FROM]->(p:Scope) RETURN DISTINCT p.name"
    );
    match cat.execute_raw(&q) {
        Ok(r) => {
            let mut names: Vec<String> = r.rows.iter().filter_map(|x| x.first()?.as_str().map(String::from)).collect();
            names.sort();
            names.dedup();
            eprintln!("[masque vectoriel] {names:?}");
            eprintln!(
                "[verdict] {}",
                if names.iter().any(|n| n.contains("beta")) {
                    "LE MASQUE FUIT — des nœuds hors projection sortent"
                } else {
                    "le masque tient — la compensation par post-filtre est de la ceinture et bretelles"
                }
            );
        }
        Err(e) => eprintln!("[masque vectoriel] la requête échoue : {e}"),
    }
}

/// **Le vrai pré-filtre vectoriel** — deux formes de projection, et le
/// masque qui tient enfin.
///
/// Ce test a d'abord servi à traquer une fuite : `QUERY_VECTOR_INDEX` sur un
/// graphe projeté rendait des nœuds **hors** projection. Deux hypothèses
/// écartées au passage — ce n'était pas la jointure (un filtre à un seul
/// `MATCH` fuyait pareil), ni un vecteur de norme nulle (la première sonde
/// interrogeait avec des zéros, elle testait sa propre erreur).
///
/// La cause était ailleurs, et une trace l'a montrée en une exécution
/// (`RAG3DB_VECTOR_TRACE=1`) : le masque était **correctement construit**,
/// avec exactement les bons nœuds. C'est `searchFromUnCheckpointed` — le
/// balayage des lignes insérées depuis le dernier checkpoint — qui ne le
/// consultait pas. Sur un index créé puis rempli, aucune ligne n'est
/// checkpointée : le filtre ne servait donc jamais à rien.
///
/// Corrigé dans le fork, `hnsw_index.cpp`, une ligne. Le test garde son
/// verdict imprimé : il redeviendra notre canari si quelqu'un touche à ce
/// chemin.
#[test]
#[ignore]
fn where_the_vector_pre_filter_stands_today() {
    use rag3weaver::code::analyze;
    use rag3weaver::embedder::HashEmbedder;

    let boot = |n: &str| format!("pub fn boot_{n}() -> i32 {{\n    7\n}}\n");
    let catalog = setup_sans_versions();
    let mut cat = catalog.lock().unwrap();
    cat.ingest_code(&analyze("/projets", vec![("alpha/a.rs".to_string(), boot("alpha"))])).unwrap();
    cat.ingest_code(&analyze("/projets", vec![("beta/b.rs".to_string(), boot("beta"))])).unwrap();

    // Les uuid des scopes d'alpha — ce que la résolution du filtre produirait.
    let rows = cat
        .execute_raw("MATCH (p:Scope) WHERE p.file_path STARTS WITH 'alpha/' RETURN p._uuid")
        .unwrap();
    let uuids: Vec<String> = rows.rows.iter().filter_map(|r| r.first()?.as_str().map(String::from)).collect();
    assert!(!uuids.is_empty());
    let list = uuids.iter().map(|u| format!("\"{u}\"")).collect::<Vec<_>>().join(",");

    let probe = |name: &str, filter: &str| {
        let _ = cat.execute_raw(&format!("CALL DROP_PROJECTED_GRAPH('{name}', skip_if_not_exists := true)"));
        let escaped = filter.replace('\'', "\\'");
        cat.execute_raw(&format!("CALL PROJECT_GRAPH_CYPHER('{name}', '{escaped}')")).expect("projection");
        // Un **vrai** vecteur : en métrique cosinus, une norme nulle n'a pas
        // de sens et le moteur peut rendre n'importe quoi. Un zéro partout
        // aurait été une sonde qui teste sa propre erreur.
        let v = rag3weaver::embedder::Embedder::embed(&HashEmbedder::new(64), &["boot".to_string()]).unwrap();
        let coords = v[0].iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(",");
        let idx = cat.vector_storage("Scope_Chunk").expect("stockage du modèle courant").index;
        let q = format!(
            "CALL QUERY_VECTOR_INDEX('{name}', '{idx}', [{coords}], 20) \
             WITH node AS c MATCH (c)-[:Scope_CHUNKED_FROM]->(p:Scope) RETURN DISTINCT p.name"
        );
        let r = cat.execute_raw(&q).expect("requête vectorielle");
        let mut names: Vec<String> = r.rows.iter().filter_map(|x| x.first()?.as_str().map(String::from)).collect();
        names.sort();
        names.dedup();
        names
    };

    // Un seul MATCH, la condition portée par le chunk lui-même.
    let single = probe(
        "_probe_single",
        &format!("MATCH (n:Scope_Chunk) WHERE list_contains([{list}], n._parent_uuid) RETURN n"),
    );
    eprintln!("[un seul MATCH] {single:?}");

    // Deux MATCH, la condition portée par le parent — ce qu'on fait aujourd'hui.
    let joined = probe(
        "_probe_join",
        "MATCH (n:Scope_Chunk) MATCH (n)-[:Scope_CHUNKED_FROM]->(p:Scope) WHERE p.file_path STARTS WITH 'alpha/' RETURN n",
    );
    eprintln!("[avec jointure] {joined:?}");

    // Et la forme **native** de projection, que le C++ traite par un chemin
    // séparé (`ParsedNativeGraphEntry`, une seule table et un prédicat).
    let _ = cat.execute_raw("CALL DROP_PROJECTED_GRAPH('_probe_native', skip_if_not_exists := true)");
    let native = cat
        .execute_raw(&format!(
            "CALL PROJECT_GRAPH('_probe_native', {{'Scope_Chunk': 'list_contains([{list}], n._parent_uuid)'}}, {{}})"
        ))
        .map(|_| {
            let v = rag3weaver::embedder::Embedder::embed(&HashEmbedder::new(64), &["boot".to_string()]).unwrap();
            let coords = v[0].iter().map(|x| format!("{x}")).collect::<Vec<_>>().join(",");
            let idx = cat.vector_storage("Scope_Chunk").expect("stockage du modèle courant").index;
            let r = cat
                .execute_raw(&format!(
                    "CALL QUERY_VECTOR_INDEX('_probe_native', '{idx}', [{coords}], 20) \
                     WITH node AS c MATCH (c)-[:Scope_CHUNKED_FROM]->(p:Scope) RETURN DISTINCT p.name"
                ))
                .expect("requête vectorielle native");
            let mut names: Vec<String> = r.rows.iter().filter_map(|x| x.first()?.as_str().map(String::from)).collect();
            names.sort();
            names.dedup();
            names
        });
    eprintln!("[projection native] {native:?}");

    let verdict = |v: &[String]| if v.iter().any(|n| n.contains("beta")) { "FUIT" } else { "masque" };
    eprintln!(
        "[verdict] un seul MATCH : {} · avec jointure : {} · native : {}",
        verdict(&single),
        verdict(&joined),
        match &native { Ok(v) => verdict(v), Err(_) => "refusée" },
    );
}

/// **La vue par parent.** Plusieurs méthodes d'un même `impl` trouvées par
/// une seule recherche sont rendues ensemble, sous la signature de l'impl —
/// que l'impl soit ou non un résultat. Déclaré par `Scope.group_by`
/// (`HAS_PARENT`, `signature`), lu par `GroupFrameNode`, posé par
/// `ComposeNode`, regroupé par arête au rendu. Lucie, 6 septembre 2026.
#[test]
#[ignore]
fn les_methodes_d_un_meme_impl_sont_rendues_sous_sa_signature() {
    let root = dataflow_dir();
    let all = read_sources(&root).unwrap();
    let snapshot: Arc<dyn FileSource> = Arc::new(Snapshot::new("remote-demo", all.into_iter().filter(|(p, _)| p == "port.rs")));
    let catalog = setup();
    let analysis = analyze_source(snapshot.as_ref()).unwrap();
    catalog.lock().unwrap().ingest_code(&analysis).unwrap();
    let (nodes, tools) = builtin_graph_tools().unwrap();
    let services = Arc::new(rag3weaver::agent::mount_agent_services_on(&catalog, snapshot.clone()).unwrap());
    let call = |name: &str, args: serde_json::Value| -> String {
        let tc = ToolCall { id: "c1".into(), name: name.into(), arguments: args.to_string(), provider_extra: None, at_ms: None };
        tools.call(&tc, &nodes, services.clone()).content.clone()
    };
    let md = call("search", serde_json::json!({ "target": "Scope", "query": "downcast take new PortValue", "limit": 8 }));
    eprintln!("{md}");
    // Le parent que la relation `HAS_PARENT` donne à une méthode est le scope
    // nommé comme son impl — ici l'`enum PortValue`, que codeparsers résout
    // par nom. Le cadre est donc la déclaration du type, pas la ligne `impl`.
    // C'est la vue voulue : les méthodes sous ce qu'elles étendent.
    let cadre = md.lines().find(|l| l.starts_with("┌ `")).unwrap_or_default().to_string();
    assert!(md.contains("**PortValue** ·") && cadre.contains("PortValue"), "les méthodes de PortValue doivent être encadrées par la signature de leur parent :\n{md}");
}

/// **Une arête dit comment elle a été résolue** (`resolution`) : « fichier »
/// pour l'analyseur (un appel dans le même fichier), « nom » pour le
/// rendez-vous qui n'a que le nom (un seul définisseur ailleurs), et la
/// réciproque `CONSUMED_BY` porte la même marque que son `CONSUMES`.
#[test]
#[ignore]
fn an_edge_says_how_it_was_resolved() {
    use rag3weaver::code::analyze;
    use rag3weaver::connection::CypherValue;

    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    for lot in [
        ("aide.rs".to_string(), "pub fn aide() -> u32 {\n    1\n}\n".to_string()),
        (
            "appel.rs".to_string(),
            "fn local() -> u32 {\n    2\n}\n\npub fn appelle() -> u32 {\n    local() + aide()\n}\n".to_string(),
        ),
    ] {
        let rapport = cat.ingest_code(&analyze("/projet", vec![lot])).unwrap();
        assert_eq!(rapport.failed, 0, "{rapport:?}");
    }
    let marque = |rel: &str, de: &str, vers: &str| -> Vec<Option<String>> {
        cat.execute_raw(&format!(
            "MATCH (a:Scope)-[r:{rel}]->(b:Scope) WHERE a.name = '{de}' AND b.name = '{vers}' RETURN r.resolution"
        ))
        .unwrap()
        .rows
        .iter()
        .map(|r| match r.first() {
            Some(CypherValue::String(v)) => Some(v.clone()),
            _ => None,
        })
        .collect()
    };
    assert_eq!(marque("CONSUMES", "appelle", "local"), vec![Some("fichier".to_string())], "dans le fichier");
    assert_eq!(marque("CONSUMES", "appelle", "aide"), vec![Some("nom".to_string())], "par le seul nom");
    assert_eq!(marque("CONSUMED_BY", "aide", "appelle"), vec![Some("nom".to_string())], "la réciproque, même marque");
}

/// **Une liaison de module externe se dit** (8 novembre 2026, c7) : en JavaScript, la mention d'un
/// nom requis d'un module hors de l'arbre (`require("mtga-reader")`) va à la zone de sa ligne
/// d'import, marquée « liaison » — sûre, mais pas la définition (codeparsers `external_binding`).
#[test]
#[ignore]
fn an_external_module_binding_is_marked_liaison() {
    use rag3weaver::code::analyze;
    use rag3weaver::connection::CypherValue;

    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    let source = "\"use strict\";\n\nconst reader = require(\"mtga-reader\");\nconst path = require(\"node:path\");\n\nfunction lire() {\n  return reader.read(path.sep);\n}\n\nmodule.exports = lire;\n";
    let rapport = cat.ingest_code(&analyze("/projet", vec![("collect.js".to_string(), source.to_string())])).unwrap();
    assert_eq!(rapport.failed, 0, "{rapport:?}");
    let r = cat
        .execute_raw("MATCH (a:Scope)-[r:CONSUMES]->(b:Scope) WHERE a.name = 'lire' AND b.name STARTS WITH 'file_scope' RETURN r.resolution, r.provenances")
        .unwrap();
    let texte = |v: Option<&CypherValue>| match v { Some(CypherValue::String(t)) => Some(t.clone()), _ => None };
    let marques: Vec<(Option<String>, Option<String>)> = r.rows.iter().map(|r| (texte(r.first()), texte(r.get(1)))).collect();
    // Une liaison réunit les mentions de `lire` vers la zone des deux `require` : sa marque, et les
    // provenances de ses noms importés (14 novembre 2026, décision de Lucie).
    assert_eq!(marques, vec![(Some("liaison".to_string()), Some("builtin,inconnue".to_string()))], "la mention va à la zone de ses require, marquée liaison, avec ses provenances");
    let libs = cat.execute_raw("MATCH (l:Library) RETURN l.name, l.provenance ORDER BY l.name").unwrap();
    let libs: Vec<(Option<String>, Option<String>)> = libs.rows.iter().map(|r| (texte(r.first()), texte(r.get(1)))).collect();
    assert_eq!(
        libs,
        vec![(Some("mtga-reader".to_string()), Some("inconnue".to_string())), (Some("node:path".to_string()), Some("builtin".to_string()))],
        "chaque bibliothèque dit sa provenance"
    );
}

// Navigation vers une définition et définition LSP de la liaison locale sont deux contrats.
// Ces témoins ne changent ni l'oracle ni le repli des imports externes.
fn require_navigation_rows(files: &[(&str, &str)]) -> Vec<Vec<rag3weaver::connection::CypherValue>> {
    require_navigation_rows_where(files, "a.name = 'utiliser'")
}

fn require_navigation_rows_where(files: &[(&str, &str)], filter: &str) -> Vec<Vec<rag3weaver::connection::CypherValue>> {
    let catalog = setup();
    let mut cat = catalog.lock().unwrap();
    let sources = files.iter().map(|(p, s)| (p.to_string(), s.to_string())).collect();
    let report = cat.ingest_code(&rag3weaver::code::analyze("/projet", sources)).unwrap();
    assert_eq!(report.failed, 0, "{report:?}");
    cat.execute_raw(&format!("MATCH (a:Scope)-[r:CONSUMES]->(b:Scope) WHERE {filter} RETURN b.name, b.file_path, r.resolution")).unwrap().rows
}

#[test]
#[ignore]
fn require_alias_navigates_to_default_export() {
    use rag3weaver::connection::CypherValue::String as S;
    for definition in [
        "class Outil {\n  agir() {}\n}\nmodule.exports = Outil;\n",
        "export default class Outil {\n  agir() {}\n}\n",
        "class Outil {\n  agir() {}\n}\nexport default Outil;\n",
    ] {
        let rows = require_navigation_rows(&[
            ("outil.js", definition),
            ("app.js", "const Alias = require('./outil.js');\nfunction utiliser() {\n  return new Alias();\n}\n"),
        ]);
        assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n == "Outil" && f == "outil.js" && m == "import")), "navigation vers l'export {definition} malgré l'alias : {rows:?}");
    }
}

#[test]
#[ignore]
fn require_instance_navigates_to_export_zone() {
    use rag3weaver::connection::CypherValue::String as S;
    let rows = require_navigation_rows(&[
        ("outil.js", "class Outil {\n  agir() {}\n}\nmodule.exports = new Outil();\n"),
        ("app.js", "const Outil = require('./outil.js');\nfunction utiliser() {\n  return Outil;\n}\n"),
    ]);
    assert!(!rows.iter().any(|r| matches!((&r[0], &r[1]), (S(n), S(f)) if n == "Outil" && f == "outil.js")), "une instance ne désigne pas la classe : {rows:?}");
    assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n.starts_with("file_scope") && f == "outil.js" && m == "import")), "navigation vers la zone d'export : {rows:?}");
}

#[test]
#[ignore]
fn require_reexport_navigates_past_local_binding() {
    use rag3weaver::connection::CypherValue::String as S;
    let rows = require_navigation_rows(&[
        ("outil.js", "class Outil {\n  agir() {}\n}\nmodule.exports = Outil;\n"),
        ("index.js", "const Alias = require('./outil.js');\nfunction utiliser() {\n  return { Alias };\n}\nmodule.exports = utiliser;\n"),
    ]);
    // Le LSP peut désigner la ligne const Alias : cette navigation plus loin n'est pas
    // une récupération automatique des 17 verdicts stricts perdus de l'A/B.
    assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n == "Outil" && f == "outil.js" && m == "import")), "réexportation : {rows:?}");
}

#[test]
#[ignore]
fn require_missing_generated_and_external_keep_liaison() {
    use rag3weaver::connection::CypherValue::String as S;
    for module in ["mtga-reader", "./generated.js"] {
        let app = format!("const reader = require('{module}');\nfunction utiliser() {{\n  return reader;\n}}\n");
        let rows = require_navigation_rows(&[("app.js", &app)]);
        assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n.starts_with("file_scope") && f == "app.js" && m == "liaison")), "repli inchangé pour {module} : {rows:?}");
    }
}

/// Default exports must meet aliases even when files arrive in separate batches.
#[test]
#[ignore]
fn require_default_export_links_across_batches_in_both_orders() {
    use rag3weaver::connection::CypherValue::String as S;
    let files = [
        ("outil.js", "class Outil {\n  agir() {}\n}\nmodule.exports = Outil;\n"),
        ("app.js", "const Alias = require('./outil.js');\nfunction utiliser() {\n  return new Alias();\n}\n"),
    ];
    let known: Vec<String> = files.iter().map(|(p, _)| format!("/projet/{p}")).collect();
    for order in [[0, 1], [1, 0]] {
        let catalog = setup();
        let mut cat = catalog.lock().unwrap();
        for i in order {
            let analysis = rag3weaver::code::analyze_in_project("/projet",
                vec![(files[i].0.to_string(), files[i].1.to_string())], "worktree:/projet", Some(&known));
            assert_eq!(cat.ingest_code(&analysis).unwrap().failed, 0);
        }
        let rows = cat.execute_raw("MATCH (a:Scope)-[r:CONSUMES]->(b:Scope) WHERE a.name = 'utiliser' RETURN b.name, b.file_path, r.resolution").unwrap().rows;
        assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n == "Outil" && f == "outil.js" && m == "import")), "order {order:?}: {rows:?}");
    }
}

/// Exact CommonJS object re-export found in the historical index.js losses.
/// Navigation follows the export; the strict LSP may still choose the local binding.
#[test]
#[ignore]
fn require_object_reexport_navigates_from_module_exports() {
    use rag3weaver::connection::CypherValue::String as S;
    let rows = require_navigation_rows_where(&[
        ("outil.js", "class Outil {\n  agir() {}\n}\nmodule.exports = Outil;\n"),
        ("index.js", "const Alias = require('./outil.js');\nmodule.exports = { Alias };\n"),
    ], "a.file_path = 'index.js' AND a.name STARTS WITH 'file_scope'");
    assert!(rows.iter().any(|r| matches!((&r[0], &r[1], &r[2]), (S(n), S(f), S(m)) if n == "Outil" && f == "outil.js" && m == "import")), "module.exports object: {rows:?}");
}

/// An explicit module extension must not admit the sibling with another extension.
#[test]
#[ignore]
fn require_explicit_js_does_not_choose_a_typescript_sibling() {
    use rag3weaver::connection::CypherValue::String as S;
    for sibling in [
        "export default class OutilTs {\n  agir() {}\n}\n",
        "class OutilTs {\n  agir() {}\n}\nexport default OutilTs;\n",
        "class OutilTs {\n  agir() {}\n}\nmodule.exports = OutilTs;\n",
    ] {
        let rows = require_navigation_rows(&[
            ("outil.js", "class OutilJs {\n  agir() {}\n}\nmodule.exports = OutilJs;\n"),
            ("outil.ts", sibling),
            ("app.js", "const Alias = require('./outil.js');\nfunction utiliser() {\n  return new Alias();\n}\n"),
        ]);
        assert_eq!(rows.len(), 1, "one explicit module, one export, sibling {sibling}: {rows:?}");
        assert!(matches!((&rows[0][0], &rows[0][1], &rows[0][2]), (S(n), S(f), S(m)) if n == "OutilJs" && f == "outil.js" && m == "import"), "no typescript sibling: {rows:?}");
    }
}

/// Multiple writes do not establish a single static export target.
#[test]
#[ignore]
fn require_multiple_default_exports_do_not_guess() {
    let rows = require_navigation_rows(&[
        ("outil.js", "class Premier {}\nclass Second {}\nmodule.exports = Premier;\nmodule.exports = Second;\n"),
        ("app.js", "const Alias = require('./outil.js');\nfunction utiliser() {\n  return new Alias();\n}\n"),
    ]);
    assert!(rows.is_empty(), "ambiguous export must remain unresolved: {rows:?}");
}
