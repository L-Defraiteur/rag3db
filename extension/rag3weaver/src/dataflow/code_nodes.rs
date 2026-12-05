//! Le code dans le dataflow : `ParseCodeNode` (sources → [`CodeAnalysis`]) et
//! `CodeIngestNode` (analyse → catalogue). Deux nœuds parce que l'analyse est
//! utile seule — un outil « qu'y a-t-il dans ce dépôt ? » n'a pas besoin
//! d'écrire — et parce que la persistance passe par le catalogue, pas par un
//! chemin à part.

use std::sync::{Arc, Mutex};

use super::node::{Node, NodeContext};
use super::node_registry::{Choices, ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue};
use crate::catalog::Catalog;
use crate::code::{analyze, analyze_source, read_sources, CodeAnalysis};
use crate::code_tools::{
    grep_files, list_files, source_service, EditOp, GrepOptions, ToolFormat,
    DEFAULT_GREP_LIMIT, DEFAULT_LIST_DEPTH, DEFAULT_LIST_LIMIT, DEFAULT_READ_LIMIT,
};

/// **Input** (optionnel) : `sources` — `Vec<(String, String)>`, chemins
/// relatifs + contenus (PortType::Code). Sans entrée, le nœud lit `root` sur
/// le disque ([`read_sources`]).
///
/// **Output** : `code` — [`CodeAnalysis`] (PortType::Code).
///
/// **Config** : `root` — racine du projet (chemins relatifs à elle ; requis
/// si `sources` n'est pas connecté).
pub struct ParseCodeNode {
    node_name: String,
    root: Option<String>,
}

impl ParseCodeNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), root: None }
    }
    pub fn with_root(mut self, root: impl Into<String>) -> Self {
        self.root = Some(root.into());
        self
    }
}

impl Node for ParseCodeNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ParseCodeNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "root": self.root })))
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::ParseCodeNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::ParseCodeNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let root = self.root.clone().unwrap_or_default();
        let started = std::time::Instant::now();
        // Priorité : le port `sources`, puis la `file_source` du registre
        // (chemins virtuels, curseur rempli), puis `root` sur le disque.
        let analysis = match ctx.take_input("sources").and_then(take_or_clone::<Vec<(String, String)>>) {
            Some(sources) => analyze(&root, sources),
            None => match source_service(ctx) {
                Some(source) => analyze_source(source.as_ref()).map_err(|e| format!("ParseCodeNode: {e}"))?,
                None => {
                    if root.is_empty() {
                        return Err("ParseCodeNode: no 'sources' input, no 'file_source' service, no 'root' config".into());
                    }
                    let sources = read_sources(&root).map_err(|e| format!("ParseCodeNode: reading '{root}': {e}"))?;
                    let mut a = analyze(&root, sources);
                    for f in &mut a.files {
                        f.cursor = format!("worktree:{root}");
                    }
                    a
                }
            },
        };
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        ctx.metric("files", analysis.files.len() as f64);
        ctx.metric("scopes", analysis.scopes.len() as f64);
        ctx.metric("libraries", analysis.libraries.len() as f64);
        ctx.metric("relations", analysis.relations.len() as f64);
        ctx.metric("relations_dropped", analysis.relations_dropped as f64);
        ctx.metric("skipped", analysis.skipped.len() as f64);
        ctx.metric("parse_ms", ms);
        for (path, why) in analysis.skipped.iter().take(20) {
            ctx.warn(&format!("ParseCodeNode: skipped {path}: {why}"));
        }
        ctx.info(&format!(
            "ParseCodeNode: {} files, {} scopes, {} libraries, {} relations ({} dropped), {ms:.0} ms",
            analysis.files.len(), analysis.scopes.len(), analysis.libraries.len(),
            analysis.relations.len(), analysis.relations_dropped
        ));
        ctx.set_output("code", PortValue::new(analysis));
        Ok(())
    }
}

/// **Input** : `code` — [`CodeAnalysis`] (requis). **Output** : `done`.
/// Service : `catalog` (`Arc<Mutex<Catalog>>`), dont le schéma de code doit
/// être déclaré (`crate::code::register_code_schema`).
pub struct CodeIngestNode {
    node_name: String,
    bulk_index: bool,
}

impl CodeIngestNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), bulk_index: false }
    }

    /// Détruire l'index vectoriel, charger, reconstruire (doc 18). Pour une
    /// première ingestion volumineuse ; jamais pour un fichier.
    pub fn with_bulk_index(mut self, bulk: bool) -> Self {
        self.bulk_index = bulk;
        self
    }
}

impl Node for CodeIngestNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "CodeIngestNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::CodeIngestNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::CodeIngestNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let analysis = ctx
            .take_input("code")
            .and_then(take_or_clone::<CodeAnalysis>)
            .ok_or("CodeIngestNode: missing 'code' input (CodeAnalysis)")?;
        let catalog = ctx
            .service::<Arc<Mutex<Catalog>>>("catalog")
            .cloned()
            .ok_or("CodeIngestNode: 'catalog' service not found")?;
        let started = std::time::Instant::now();
        let mut cat = catalog.lock().unwrap(); // L4 : écriture (index)
        let report = if self.bulk_index {
            // Les trois entités que l'analyse écrit ; `bulk_vector_index`
            // ignore celles qui n'ont pas de signal vectoriel.
            cat.bulk_vector_index(&crate::code::ENTITES_EN_MASSE, |c| {
                c.ingest_code(&analysis)
            })
            .map_err(|e| format!("CodeIngestNode: {e}"))?
        } else {
            cat.ingest_code(&analysis)
        }
        .map_err(|e| format!("CodeIngestNode: {e}"))?;
        drop(cat);
        let ms = started.elapsed().as_secs_f64() * 1000.0;
        ctx.metric("files", report.files as f64);
        ctx.metric("scopes", report.scopes as f64);
        ctx.metric("libraries", report.libraries as f64);
        ctx.metric("relations", report.relations as f64);
        ctx.metric("failed", report.failed as f64);
        ctx.metric("ingest_ms", ms);
        ctx.info(&format!(
            "CodeIngestNode: {} files, {} scopes, {} libraries, {} relations, {} failed, {ms:.0} ms",
            report.files, report.scopes, report.libraries, report.relations, report.failed
        ));
        if report.failed > 0 {
            ctx.warn(&format!("CodeIngestNode: {} records failed", report.failed));
        }
        ctx.set_output("done", PortValue::Trigger);
        Ok(())
    }
}

// ─── ReadFileNode ────────────────────────────────────────────────────────────

/// `read` : un fichier de la `file_source`, à partir de `offset` (1-based),
/// au plus `limit` lignes, annoté par le catalogue s'il est là (scopes de la
/// fenêtre, péremption par hash). **Output** `result` : markdown (défaut) ou
/// JSON, PortType::Map.
pub struct ReadFileNode {
    node_name: String,
    path: String,
    offset: usize,
    limit: usize,
    format: ToolFormat,
    /// `format: "brut"` : le texte exact du fichier entier (un éditeur).
    brut: bool,
}

impl ReadFileNode {
    pub fn new(name: &str, path: impl Into<String>) -> Self {
        Self { node_name: name.to_string(), path: path.into(), offset: 1, limit: DEFAULT_READ_LIMIT, format: ToolFormat::Markdown, brut: false }
    }
    /// La lecture brute : le fichier entier, exact, avec son `content_hash`.
    pub fn brut(mut self) -> Self {
        self.brut = true;
        self
    }
    pub fn with_window(mut self, offset: usize, limit: usize) -> Self {
        self.offset = offset;
        self.limit = limit;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

impl Node for ReadFileNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ReadFileNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "path": self.path, "offset": self.offset, "limit": self.limit })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::ReadFileNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("ReadFileNode: 'file_source' service not found")?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned();
        // La frontière d'accès, si l'opérateur en a déclaré une : un chemin
        // hors de la source devient lisible, sous sa responsabilité.
        let access = ctx
            .service::<Arc<crate::code_tools::RootPolicy>>(crate::code_tools::FILE_ACCESS_SERVICE)
            .cloned()
            .unwrap_or_else(|| Arc::new(crate::code_tools::RootPolicy::closed()));
        if self.brut {
            let r = crate::code_tools::read_file_raw(source.as_ref(), &access, &self.path).map_err(|e| format!("ReadFileNode: {e}"))?;
            ctx.metric("bytes", r.bytes as f64);
            ctx.set_output("result", PortValue::new(serde_json::to_value(&r).map_err(|e| e.to_string())?));
            return Ok(());
        }
        let result = {
            // Par la vue de lecture, sans le mutex (lot L4) ; sinon le catalogue.
            let vue = super::generic_search_nodes::vue_de(ctx);
            let guard = if vue.is_none() { catalog.as_ref().map(|c| c.lock().unwrap()) } else { None }; // L4 : repli sans vue
            let lecteur: Option<&dyn crate::read_view::ReadCatalog> = match (&vue, &guard) {
                (Some(v), _) => Some(&**v),
                (None, Some(g)) => Some(&**g),
                (None, None) => None,
            };
            crate::code_tools::read_file_checked(source.as_ref(), lecteur, &access, &self.path, self.offset, self.limit)
                .map_err(|e| format!("ReadFileNode: {e}"))?
        };
        // A verified document is not read as text: the read's answer, not a failure of the graph — what it is and its
        // reference, as the result (the teammate's tool turn shows it at its first level, see `model_text`).
        let result = match result {
            Ok(result) => result,
            Err(document) => {
                ctx.set_output("result", PortValue::new(serde_json::json!({
                    "ok": true, "summary": document.summary, "format": document.format, "ref": document.reference,
                })));
                return Ok(());
            }
        };
        ctx.metric("lines_read", result.lines_read as f64);
        ctx.metric("total_lines", result.total_lines as f64);
        if result.stale == Some(true) {
            ctx.warn(&format!("ReadFileNode: index stale for {}", result.path));
        }
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(result.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&result).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

// ─── GrepNode ────────────────────────────────────────────────────────────────

/// `grep` : une regex sur les fichiers de la `file_source`, chaque
/// `(fichier, ligne)` rapproché du scope le plus étroit qui la contient.
/// **Output** `result` : markdown (défaut) ou JSON, PortType::Map.
pub struct GrepNode {
    node_name: String,
    pattern: String,
    opts: GrepOptions,
    format: ToolFormat,
}

impl GrepNode {
    pub fn new(name: &str, pattern: impl Into<String>) -> Self {
        Self {
            node_name: name.to_string(),
            pattern: pattern.into(),
            opts: GrepOptions { max_results: DEFAULT_GREP_LIMIT, ..Default::default() },
            format: ToolFormat::Markdown,
        }
    }
    pub fn with_options(mut self, opts: GrepOptions) -> Self {
        self.opts = opts;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

impl Node for GrepNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "GrepNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({
            "pattern": self.pattern,
            "path_prefix": self.opts.path_prefix,
            "extension": self.opts.extension,
            "max_results": self.opts.max_results,
            "context_lines": self.opts.context_lines,
            "symbol_hierarchy_depth": self.opts.symbol_hierarchy_depth,
        })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::GrepNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("GrepNode: 'file_source' service not found")?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned();
        let started = std::time::Instant::now();
        let result = {
            // Par la vue de lecture, sans le mutex (lot L4) ; sinon le catalogue.
            let vue = super::generic_search_nodes::vue_de(ctx);
            let guard = if vue.is_none() { catalog.as_ref().map(|c| c.lock().unwrap()) } else { None }; // L4 : repli sans vue
            let lecteur: Option<&dyn crate::read_view::ReadCatalog> = match (&vue, &guard) {
                (Some(v), _) => Some(&**v),
                (None, Some(g)) => Some(&**g),
                (None, None) => None,
            };
            grep_files(source.as_ref(), lecteur, &self.pattern, &self.opts).map_err(|e| format!("GrepNode: {e}"))?
        };
        ctx.metric("files_searched", result.files_searched as f64);
        ctx.metric("total_found", result.total_found as f64);
        ctx.metric("returned", result.returned as f64);
        ctx.metric("grep_ms", started.elapsed().as_secs_f64() * 1000.0);
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(result.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&result).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

// ─── ListFilesNode ───────────────────────────────────────────────────────────

/// `list` : les fichiers de la `file_source` sous un préfixe, avec leur état
/// d'indexation si `with_state`. **Output** `result` (PortType::Map).
pub struct ListFilesNode {
    node_name: String,
    path_prefix: Option<String>,
    page: crate::code_tools::ListPage,
    /// The depth as the call gave it, judged when the node runs: a refusal is the tool's answer, with `all` to write.
    depth_asked: Option<serde_json::Value>,
    with_state: bool,
    format: ToolFormat,
}

impl ListFilesNode {
    pub fn new(name: &str) -> Self {
        Self { node_name: name.to_string(), path_prefix: None, page: Default::default(), depth_asked: None, with_state: true, format: ToolFormat::Markdown }
    }
    pub fn with_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.path_prefix = Some(prefix.into());
        self
    }
    pub fn with_limit(mut self, limit: usize) -> Self {
        self.page.limit = limit;
        self
    }
    pub fn with_offset(mut self, offset: usize) -> Self {
        self.page.offset = offset;
        self
    }
    /// 0: every level (`all`).
    pub fn with_depth(mut self, depth: usize) -> Self {
        self.page.depth = depth;
        self
    }
    pub fn with_state(mut self, with_state: bool) -> Self {
        self.with_state = with_state;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

impl Node for ListFilesNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ListFilesNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(serde_json::json!({ "path_prefix": self.path_prefix, "limit": self.page.limit, "offset": self.page.offset, "depth": self.page.depth, "with_state": self.with_state })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::ListFilesNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        if let Some(d) = &self.depth_asked {
            self.page.depth = crate::code_tools::parse_list_depth(d).map_err(|e| format!("ListFilesNode: {e}"))?;
        }
        let source = source_service(ctx).ok_or("ListFilesNode: 'file_source' service not found")?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned();
        let result = {
            // Par la vue de lecture, sans le mutex (lot L4) ; sinon le catalogue.
            let vue = super::generic_search_nodes::vue_de(ctx);
            let guard = if vue.is_none() { catalog.as_ref().map(|c| c.lock().unwrap()) } else { None }; // L4 : repli sans vue
            let lecteur: Option<&dyn crate::read_view::ReadCatalog> = match (&vue, &guard) {
                (Some(v), _) => Some(&**v),
                (None, Some(g)) => Some(&**g),
                (None, None) => None,
            };
            list_files(source.as_ref(), lecteur, self.path_prefix.as_deref(), self.page, self.with_state)
                .map_err(|e| format!("ListFilesNode: {e}"))?
        };
        ctx.metric("total", result.total as f64);
        ctx.metric("returned", result.returned as f64);
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(result.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&result).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

// ─── GlobNode ────────────────────────────────────────────────────────────────

/// `glob` on the `file_source` (2 December 2026): the paths of patterns with a glob's sense, paged, its counts first
/// ([`crate::glob_listing`]). It reads the source as `list_files` does, so it reads under a view.
pub struct GlobNode {
    node_name: String,
    ask: serde_json::Value,
    format: ToolFormat,
}

impl Node for GlobNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "GlobNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.ask.clone()))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::GlobNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("GlobNode: 'file_source' service not found")?;
        let ask = crate::glob_listing::GlobAsk::from_args(&self.ask)?;
        let result = crate::glob_listing::glob_page(source.list()?, &ask, &|p| source.modified(p))?;
        ctx.metric("total", result.total as f64);
        ctx.metric("returned", result.returned as f64);
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(result.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&result).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

pub struct GlobNodeFactory;

impl NodeFactory for GlobNodeFactory {
    // Reads only.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let format = match config.get("format").and_then(|v| v.as_str()) {
            Some(f) => ToolFormat::parse(f).map_err(|e| format!("GlobNode: {e}"))?,
            None => ToolFormat::Markdown,
        };
        Ok(Box::new(GlobNode { node_name: name.to_string(), ask: config.clone(), format }))
    }
    fn node_type(&self) -> &'static str {
        "GlobNode"
    }
    fn schema(&self) -> NodeSchema {
        fn p(name: &'static str, t: ConfigParamType, d: serde_json::Value, description: &'static str) -> ConfigParam {
            ConfigParam {
            name: name.into(),
            param_type: t,
            required: false,
            default: Some(d),
            description: description.into(),
            choices: None,
            json_schema: None,
            }
        }
        NodeSchema {
            node_type: "GlobNode".into(),
            description: "The paths of the file source that match patterns with a glob's sense (`*` within a folder, `**` across), paged, its counts first".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                p("pattern", ConfigParamType::String, serde_json::json!(""), "A pattern: `**/*.rs`, `src/*.toml`, `*.md` (the root only)"),
                p("patterns", ConfigParamType::Any, serde_json::json!([]), "More patterns; `!pattern` excludes, as gitignore does"),
                p("path", ConfigParamType::String, serde_json::json!(""), "The folder the patterns start from"),
                p("sort", ConfigParamType::String, serde_json::json!("name"), "name (stable) or mtime (the newest first)"),
                p("case_insensitive", ConfigParamType::Bool, serde_json::json!(false), "Match without regard to case"),
                p("offset", ConfigParamType::Int, serde_json::json!(0), "Paths skipped: the next page starts at the offset the summary gives"),
                p("limit", ConfigParamType::Int, serde_json::json!(crate::glob_listing::DEFAULT_GLOB_LIMIT), "Paths per page (cap 2000); all are counted"),
                format_param(),
            ],
        }
    }
}

// ─── ChunkTextNode, SparseRankNode (search_in_files) ─────────────────────────

/// The most files a search reads at once.
const MAX_SEARCHED_FILES: usize = 8;

/// The files named, read by the `file_source` (under a view too), cut in overlapping blocks of lines
/// ([`crate::search_in_files::blocks_of`]). **Output** `blocks` (a list of `{path, start_line, end_line, text}`).
pub struct ChunkTextNode {
    node_name: String,
    paths: serde_json::Value,
}

impl Node for ChunkTextNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "ChunkTextNode"
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::ChunkTextNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let source = source_service(ctx).ok_or("ChunkTextNode: 'file_source' service not found")?;
        let paths: Vec<String> = match &self.paths {
            serde_json::Value::Array(a) => a.iter().filter_map(|x| x.as_str()).map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect(),
            serde_json::Value::String(s) if !s.trim().is_empty() => vec![s.trim().to_string()],
            _ => Vec::new(),
        };
        if paths.is_empty() {
            return Err("search_in_files: give the files to search (`paths`, one to eight paths)".into());
        }
        if paths.len() > MAX_SEARCHED_FILES {
            return Err(format!("search_in_files: {} files, at most {MAX_SEARCHED_FILES}; for a whole repository, search_code", paths.len()));
        }
        let mut blocks = Vec::new();
        for p in &paths {
            let text = source.read(p)?.ok_or_else(|| format!("search_in_files: « {p} » is not in this source (paths are relative to its root)"))?;
            blocks.extend(crate::search_in_files::blocks_of(p, &text));
        }
        ctx.metric("blocks", blocks.len() as f64);
        ctx.set_output("blocks", PortValue::new(serde_json::to_value(&blocks).map_err(|e| e.to_string())?));
        Ok(())
    }
}

pub struct ChunkTextNodeFactory;

impl NodeFactory for ChunkTextNodeFactory {
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(ChunkTextNode { node_name: name.to_string(), paths: config.get("paths").cloned().unwrap_or(serde_json::Value::Null) }))
    }
    fn node_type(&self) -> &'static str {
        "ChunkTextNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ChunkTextNode".into(),
            description: "Reads the files named from the file source and cuts them in overlapping blocks of lines, each with its lines".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("blocks", PortType::Any, false)],
            config_params: vec![ConfigParam { name: "paths".into(), param_type: ConfigParamType::List, required: false, default: Some(serde_json::json!([])), description: "The files, relative to the source's root (one to eight)".into(), choices: None, json_schema: None }],
        }
    }
}

/// The blocks ranked for a question: BM25 at once, the backend's sparse signal (`sparse_embedder`) under a deadline,
/// fused, cached ([`crate::search_in_files::search`]). **Output** `result`.
pub struct SparseRankNode {
    node_name: String,
    query: String,
    deadline_ms: u64,
    cache_s: u64,
    offset: usize,
    limit: usize,
    format: ToolFormat,
}

impl Node for SparseRankNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "SparseRankNode"
    }
    fn inputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::SparseRankNodeFactory).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::SparseRankNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        if self.query.trim().is_empty() {
            return Err("search_in_files: give the question (`query`)".into());
        }
        let blocks: Vec<crate::search_in_files::Block> = ctx
            .take_input("blocks")
            .and_then(|v| v.downcast::<serde_json::Value>().map(|v| (*v).clone()))
            .map(serde_json::from_value)
            .transpose()
            .map_err(|e| format!("SparseRankNode: the blocks: {e}"))?
            .unwrap_or_default();
        let sparse = ctx.service::<Arc<dyn crate::embedder::SparseEmbedder>>("sparse_embedder").cloned();
        let ask = crate::search_in_files::Ask {
            query: self.query.trim().to_string(),
            deadline: std::time::Duration::from_millis(self.deadline_ms.clamp(100, crate::search_in_files::MAX_DEADLINE_MS)),
            cache: std::time::Duration::from_secs(self.cache_s),
            offset: self.offset,
            limit: self.limit,
        };
        let found = crate::search_in_files::search(&blocks, &ask, sparse)?;
        ctx.metric("indexed", found.indexed as f64);
        ctx.metric("blocks", found.blocks as f64);
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(found.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&found).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

pub struct SparseRankNodeFactory;

impl NodeFactory for SparseRankNodeFactory {
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let n = |k: &str, d: u64| config.get(k).and_then(|v| v.as_u64().or_else(|| v.as_str().and_then(|s| s.trim().parse().ok()))).unwrap_or(d);
        let format = match config.get("format").and_then(|v| v.as_str()) {
            Some(f) => ToolFormat::parse(f).map_err(|e| format!("SparseRankNode: {e}"))?,
            None => ToolFormat::Markdown,
        };
        Ok(Box::new(SparseRankNode {
            node_name: name.to_string(),
            query: config.get("query").and_then(|v| v.as_str()).unwrap_or_default().to_string(),
            deadline_ms: n("deadline_ms", crate::search_in_files::DEFAULT_DEADLINE_MS),
            cache_s: n("cache_s", crate::search_in_files::DEFAULT_CACHE_S),
            offset: n("offset", 0) as usize,
            limit: n("limit", crate::search_in_files::DEFAULT_LIMIT as u64) as usize,
            format,
        }))
    }
    fn node_type(&self) -> &'static str {
        "SparseRankNode"
    }
    fn schema(&self) -> NodeSchema {
        fn p(name: &'static str, t: ConfigParamType, d: serde_json::Value, description: &'static str) -> ConfigParam {
            ConfigParam { name: name.into(), param_type: t, required: false, default: Some(d), description: description.into(), choices: None, json_schema: None }
        }
        NodeSchema {
            node_type: "SparseRankNode".into(),
            description: "Ranks blocks of text for a question: BM25 at once, the sparse signal under a deadline, fused; the sparse vectors cached".into(),
            inputs: vec![PortDef::value("blocks", PortType::Any, false)],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                p("query", ConfigParamType::String, serde_json::json!(""), "The question, in words"),
                p("deadline_ms", ConfigParamType::Int, serde_json::json!(crate::search_in_files::DEFAULT_DEADLINE_MS), "The time given to the sparse signal (100 ms to 60 s)"),
                p("cache_s", ConfigParamType::Int, serde_json::json!(crate::search_in_files::DEFAULT_CACHE_S), "How long the sparse vectors stay after their last use"),
                p("offset", ConfigParamType::Int, serde_json::json!(0), "Passages skipped: the next page"),
                p("limit", ConfigParamType::Int, serde_json::json!(crate::search_in_files::DEFAULT_LIMIT), "Passages per page (cap 50)"),
                format_param(),
            ],
        }
    }
}

// ─── EditFileNode ────────────────────────────────────────────────────────────

/// `edit` : remplace un texte unique (`old` → `new`) ou écrit tout le fichier
/// (`content`), dans la `file_source` ; puis ré-ingère le fichier si le
/// catalogue est là. Les préfixes `00042| ` recopiés depuis `read` sont
/// retirés. **Output** `result` (PortType::Map).
pub struct EditFileNode {
    node_name: String,
    path: String,
    /// L'opération, ou le refus des arguments de l'appel : l'exclusivité de
    /// `content` et `old` se juge à l'exécution (voir la fabrique).
    op: Result<EditOp, String>,
    format: ToolFormat,
    /// L'empreinte lue avant d'éditer ([`crate::code_tools::write_edit`]) : un
    /// fichier changé depuis refuse, et rien n'est écrit.
    expected_hash: Option<String>,
}

impl EditFileNode {
    pub fn new(name: &str, path: impl Into<String>, op: EditOp) -> Self {
        Self::avec_op(name, path, Ok(op))
    }
    fn avec_op(name: &str, path: impl Into<String>, op: Result<EditOp, String>) -> Self {
        Self { node_name: name.to_string(), path: path.into(), op, format: ToolFormat::Markdown, expected_hash: None }
    }
    pub fn with_expected_hash(mut self, hash: Option<String>) -> Self {
        self.expected_hash = hash;
        self
    }
    pub fn with_format(mut self, format: ToolFormat) -> Self {
        self.format = format;
        self
    }
}

impl Node for EditFileNode {
    fn name(&self) -> &str {
        &self.node_name
    }
    fn node_type(&self) -> &'static str {
        "EditFileNode"
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        let op = match &self.op {
            Ok(EditOp::Replace { old, new }) => serde_json::json!({ "replace": { "old_len": old.len(), "new_len": new.len() } }),
            Ok(EditOp::Write { content }) => serde_json::json!({ "write": { "len": content.len() } }),
            Err(refus) => serde_json::json!({ "refused": refus }),
        };
        Some(Box::new(serde_json::json!({ "path": self.path, "op": op })))
    }
    fn outputs(&self) -> Vec<PortDef> {
        crate::dataflow::node_registry::ports_declares(&crate::dataflow::code_nodes::EditFileNodeFactory).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let op = self.op.as_ref().map_err(|refus| refus.clone())?;
        let source = source_service(ctx).ok_or("EditFileNode: 'file_source' service not found")?;
        let catalog = ctx.service::<Arc<Mutex<Catalog>>>("catalog").cloned();
        // Le catalogue partagé : une indexation en cours ne fait pas attendre
        // l'édition.
        let result = match catalog.as_ref() {
            Some(c) => crate::code_sync::edit_file_shared_with_hash(source.as_ref(), c, &self.path, op, self.expected_hash.as_deref()),
            None => crate::code_tools::edit_file_with_hash(source.as_ref(), None, &self.path, op, self.expected_hash.as_deref()),
        }
        .map_err(|e| format!("EditFileNode: {e}"))?;
        ctx.metric("lines_after", result.lines_after as f64);
        if let Some(r) = &result.reingest {
            ctx.metric("scopes_upserted", r.scopes_upserted as f64);
            ctx.metric("scopes_deleted", r.scopes_deleted as f64);
        }
        let value = match self.format {
            ToolFormat::Markdown => serde_json::Value::String(result.to_markdown()),
            ToolFormat::Json => serde_json::to_value(&result).map_err(|e| e.to_string())?,
        };
        ctx.set_output("result", PortValue::new(value));
        Ok(())
    }
}

// ─── Factories ───────────────────────────────────────────────────────────────

fn format_param() -> ConfigParam {
    ConfigParam {
        name: "format".into(),
        param_type: ConfigParamType::String,
        required: false,
        default: Some(serde_json::json!("markdown")),
        description: "markdown (compact, pour le modèle) | json (structuré)".into(),
        choices: Some(Choices::fixed(["markdown", "json"])),
        json_schema: None,
    }
}

fn usize_param(config: &serde_json::Value, key: &str, node: &str) -> Result<Option<usize>, String> {
    match config.get(key) {
        None | Some(serde_json::Value::Null) => Ok(None),
        Some(v) => v.as_u64().map(|n| Some(n as usize)).ok_or_else(|| format!("{node}: '{key}' must be a non-negative integer")),
    }
}

pub struct ReadFileNodeFactory;

impl NodeFactory for ReadFileNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let path = config.get("path").and_then(|v| v.as_str()).ok_or("ReadFileNode: missing 'path' config")?;
        let offset = usize_param(config, "offset", "ReadFileNode")?.unwrap_or(1);
        let limit = usize_param(config, "limit", "ReadFileNode")?.unwrap_or(DEFAULT_READ_LIMIT);
        let node = ReadFileNode::new(name, path).with_window(offset, limit);
        let node = match config.get("format").and_then(|v| v.as_str()) {
            Some("brut") => node.brut(),
            Some(f) => node.with_format(ToolFormat::parse(f).map_err(|e| format!("ReadFileNode: {e} | brut"))?),
            None => node,
        };
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "ReadFileNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ReadFileNode".into(),
            description: "Reads a file from the file source (numbered lines, paginated), annotated with the scopes of the window and an index-staleness check".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam { name: "path".into(), param_type: ConfigParamType::String, required: true, default: None, description: "Chemin relatif à la source (tel que File.path)".into(), choices: None, json_schema: None },
                ConfigParam { name: "offset".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(1)), description: "Première ligne (1-based)".into(), choices: None, json_schema: None },
                ConfigParam { name: "limit".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(DEFAULT_READ_LIMIT)), description: "Nombre maximum de lignes (plafond 2000)".into(), choices: None, json_schema: None },
                ConfigParam {
                    choices: Some(Choices::fixed(["markdown", "json", "brut"])),
                    description: "markdown (compact, pour le modèle) | json (structuré) | brut (le fichier entier, exact, avec son content_hash : un éditeur)".into(),
                    ..format_param()
                },
            ],
        }
    }
}

pub struct GrepNodeFactory;

impl NodeFactory for GrepNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let pattern = config.get("pattern").and_then(|v| v.as_str()).ok_or("GrepNode: missing 'pattern' config")?;
        let opts = grep_options_of(config)?;
        let format = match config.get("format").and_then(|v| v.as_str()) {
            Some(f) => ToolFormat::parse(f).map_err(|e| format!("GrepNode: {e}"))?,
            None => ToolFormat::Markdown,
        };
        Ok(Box::new(GrepNode::new(name, pattern).with_options(opts).with_format(format)))
    }
    fn node_type(&self) -> &'static str {
        "GrepNode"
    }
    fn schema(&self) -> NodeSchema {
        grep_schema()
    }
}

/// The options of a grep node, from its config (the tool's template).
pub fn grep_options_of(config: &serde_json::Value) -> Result<GrepOptions, String> {
        let opts = GrepOptions {
            path_prefix: config.get("path_prefix").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
            extension: config.get("extension").and_then(|v| v.as_str()).filter(|s| !s.is_empty()).map(String::from),
            case_insensitive: config.get("case_insensitive").and_then(|v| v.as_bool()).unwrap_or(false),
            max_results: usize_param(config, "max_results", "GrepNode")?.unwrap_or(DEFAULT_GREP_LIMIT),
            context_lines: usize_param(config, "context_lines", "GrepNode")?.unwrap_or(0),
            refuse_above: usize_param(config, "refuse_above", "GrepNode")?.unwrap_or(crate::code_tools::DEFAULT_GREP_REFUSAL),
            relation: config.get("relation").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty()).map(String::from),
            relation_limit: usize_param(config, "relation_limit", "GrepNode")?.unwrap_or(0),
            symbol_hierarchy_depth: usize_param(config, "symbol_hierarchy_depth", "GrepNode")?.unwrap_or(0),
            refuse_bytes_above: config.get("refuse_bytes_above").and_then(|v| v.as_u64()).unwrap_or(0),
            large: config.get("large").and_then(|v| v.as_bool()).unwrap_or(false),
        };
        if opts.symbol_hierarchy_depth > crate::symbol_navigation::MAX_DEPTH { return Err("GrepNode: symbol_hierarchy_depth doit être entre0et16".into()); }
        Ok(opts)
}

fn grep_schema() -> NodeSchema {
        NodeSchema {
            node_type: "GrepNode".into(),
            description: "Regex search over the file source; each (file, line) is annotated with the narrowest scope containing it".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam { name: "pattern".into(), param_type: ConfigParamType::String, required: true, default: None, description: "Expression régulière".into(), choices: None, json_schema: None },
                ConfigParam { name: "path_prefix".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Ne chercher que sous ce préfixe de chemin".into(), choices: None, json_schema: None },
                ConfigParam { name: "extension".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Ne chercher que cette extension (ex. 'rs')".into(), choices: None, json_schema: None },
                ConfigParam { name: "case_insensitive".into(), param_type: ConfigParamType::Bool, required: false, default: Some(serde_json::json!(false)), description: "Ignorer la casse".into(), choices: None, json_schema: None },
                ConfigParam { name: "max_results".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(DEFAULT_GREP_LIMIT)), description: "Résultats rendus (plafond 500) ; tous sont comptés".into(), choices: None, json_schema: None },
                ConfigParam { name: "refuse_above".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(crate::code_tools::DEFAULT_GREP_REFUSAL)), description: "Refuse, returning no line, when more lines than this match; 0 never refuses".into(), choices: None, json_schema: None },
                ConfigParam { name: "context_lines".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(0)), description: "Lignes de contexte avant/après (plafond 5)".into(), choices: None, json_schema: None },
                ConfigParam { name:"symbol_hierarchy_depth".into(),param_type:ConfigParamType::Int,required:false,default:Some(serde_json::json!(0)),description:"0 : grep inchangé ; 1..16 : contenant du match puis au plus ce nombre de parents de plages qualifiées, sans corps. Index absent/périmé/ambigu explicite, budget global96Kio/200nœuds/8fichiers".into(),choices:None,json_schema:None },
                // **Le graphe se greffe là où les agents vont.** Mesuré le
                // 28 août 2026 : `grep` 10 appels, l'outil de graphe séparé 0.
                ConfigParam { name: "relation".into(), param_type: ConfigParamType::String, required: false, default: Some(serde_json::json!("")), description: "Relation du schéma à suivre depuis les scopes trouvés (CONSUMES, CONSUMED_BY…) ; vide = pas d'expansion".into(), choices: Some(Choices::relations_read()), json_schema: None },
                ConfigParam { name: "relation_limit".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(crate::code_tools::DEFAULT_RELATION_LIMIT)), description: "Voisins rendus par scope (plafond 20)".into(), choices: None, json_schema: None },
                ConfigParam { name: "refuse_bytes_above".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(0)), description: "Refuse before searching a scope heavier than this many bytes, saying where the mass is; 0 never refuses. The tool's template declares it".into(), choices: None, json_schema: None },
                ConfigParam { name: "large".into(), param_type: ConfigParamType::Bool, required: false, default: Some(serde_json::json!(false)), description: "Search a scope above refuse_bytes_above anyway".into(), choices: None, json_schema: None },
                format_param(),
            ],
        }
}

pub struct ParseCodeNodeFactory;

impl NodeFactory for ParseCodeNodeFactory {
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let mut node = ParseCodeNode::new(name);
        if let Some(root) = config.get("root").and_then(|v| v.as_str()) {
            node = node.with_root(root);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "ParseCodeNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ParseCodeNode".into(),
            description: "Parses source files (tree-sitter, 12 languages) into File/Scope/Library records and resolved relations".into(),
            inputs: vec![PortDef::value("sources", PortType::Code, false)],
            outputs: vec![PortDef::value("code", PortType::Code, false)],
            config_params: vec![ConfigParam {
                name: "root".into(),
                param_type: ConfigParamType::String,
                required: false,
                default: None,
                description: "Racine du projet ; lue sur le disque si 'sources' n'est pas connecté".into(),
                choices: None,
                json_schema: None,
            }],
        }
    }
}

pub struct CodeIngestNodeFactory;

impl NodeFactory for CodeIngestNodeFactory {
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let bulk = config.get("bulk_index").and_then(|v| v.as_bool()).unwrap_or(false);
        Ok(Box::new(CodeIngestNode::new(name).with_bulk_index(bulk)))
    }
    fn node_type(&self) -> &'static str {
        "CodeIngestNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "CodeIngestNode".into(),
            description: "Persists a code analysis into the catalog (File, Scope, Library and their relations)".into(),
            inputs: vec![PortDef::value("code", PortType::Code, true)],
            outputs: vec![PortDef::value("done", PortType::Empty, false)],
            config_params: vec![
                ConfigParam { name: "bulk_index".into(), param_type: ConfigParamType::Bool, required: false, default: Some(serde_json::json!(false)), description: "Détruire l'index vectoriel, charger, le reconstruire — 24x sur un gros lot, une perte sèche sur un petit".into(), choices: None, json_schema: None },
            ],
        }
    }
}

pub struct ListFilesNodeFactory;

impl NodeFactory for ListFilesNodeFactory {
    // L6 : ne fait que lire.
    fn snapshot_safe(&self, _config: &serde_json::Value) -> bool {
        true
    }
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let mut node = ListFilesNode::new(name);
        if let Some(p) = config.get("path_prefix").and_then(|v| v.as_str()).filter(|s| !s.is_empty()) {
            node = node.with_prefix(p);
        }
        if let Some(l) = usize_param(config, "limit", "ListFilesNode")? {
            node = node.with_limit(l);
        }
        if let Some(o) = usize_param(config, "offset", "ListFilesNode")? {
            node = node.with_offset(o);
        }
        if let Some(d) = config.get("depth").filter(|v| !v.is_null()) {
            node.depth_asked = Some(d.clone());
        }
        if let Some(w) = config.get("with_state").and_then(|v| v.as_bool()) {
            node = node.with_state(w);
        }
        if let Some(f) = config.get("format").and_then(|v| v.as_str()) {
            node = node.with_format(ToolFormat::parse(f).map_err(|e| format!("ListFilesNode: {e}"))?);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "ListFilesNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "ListFilesNode".into(),
            description: "Lists the files of the file source under a path prefix, with line counts and index state (indexed / stale)".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam { name: "path_prefix".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Ne lister que sous ce préfixe".into(), choices: None, json_schema: None },
                ConfigParam { name: "limit".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(DEFAULT_LIST_LIMIT)), description: "Fichiers rendus (plafond 2000) ; tous sont comptés".into(), choices: None, json_schema: None },
                ConfigParam { name: "offset".into(), param_type: ConfigParamType::Int, required: false, default: Some(serde_json::json!(0)), description: "Rows skipped: the next page starts at the offset the summary gives".into(), choices: None, json_schema: None },
                ConfigParam { name: "depth".into(), param_type: ConfigParamType::Any, required: false, default: Some(serde_json::json!(DEFAULT_LIST_DEPTH)), description: "Levels listed, like ls: 1 the folder's files and its sub-folders with their counts; n levels; `all` every file".into(), choices: None, json_schema: None },
                ConfigParam { name: "with_state".into(), param_type: ConfigParamType::Bool, required: false, default: Some(serde_json::json!(true)), description: "Lire chaque fichier pour compter ses lignes et comparer au catalogue".into(), choices: None, json_schema: None },
                format_param(),
            ],
        }
    }
}

pub struct EditFileNodeFactory;

impl NodeFactory for EditFileNodeFactory {
    fn create(&self, name: &str, config: &serde_json::Value) -> Result<Box<dyn Node>, String> {
        let path = config.get("path").and_then(|v| v.as_str()).ok_or("EditFileNode: missing 'path' config")?;
        let get = |k: &str| config.get(k).and_then(|v| v.as_str()).map(String::from);
        // **Un paramètre vide est un paramètre absent** (18 octobre 2026) : le
        // graphe `edit` donne `""` par défaut à old, new et content, et l'écriture
        // entière par l'outil ne passait jamais (old et new arrivaient en
        // `Some("")`). Un `new` vide reste un remplacement par rien.
        let plein = |k: &str| get(k).filter(|v| !v.is_empty());
        let expected_hash = plein("expected_hash");
        // **Les arguments se jugent à l'exécution** (18 octobre 2026) : la
        // fabrique refusait `content` et `old` donnés ensemble, et le filet des
        // gabarits livrés, qui bâtit chaque graphe avec une valeur neutre par
        // paramètre (« x » pour une chaîne), ne construisait plus edit.mmd
        // (cbe99e380). Le graphe est bien formé ; c'est l'appel qui est refusé,
        // avec le nom des deux paramètres. Une forme fausse (path, format) reste
        // refusée à la construction.
        let op = match (plein("content"), plein("old")) {
            (Some(_), Some(_)) => {
                Err("EditFileNode: 'content' (write the whole file) and 'old' (replace one occurrence) are exclusive".to_string())
            }
            (Some(content), None) => Ok(EditOp::Write { content }),
            (None, Some(old)) => Ok(EditOp::Replace { old, new: get("new").unwrap_or_default() }),
            // Vider un fichier : seulement sur une empreinte lue (l'édition humaine).
            (None, None) if expected_hash.is_some() && get("content").is_some() => Ok(EditOp::Write { content: String::new() }),
            (None, None) => {
                Err("EditFileNode: give either 'old' + 'new' (replace one occurrence) or 'content' (write the whole file)".to_string())
            }
        };
        let mut node = EditFileNode::avec_op(name, path, op).with_expected_hash(expected_hash);
        if let Some(f) = config.get("format").and_then(|v| v.as_str()) {
            node = node.with_format(ToolFormat::parse(f).map_err(|e| format!("EditFileNode: {e}"))?);
        }
        Ok(Box::new(node))
    }
    fn node_type(&self) -> &'static str {
        "EditFileNode"
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "EditFileNode".into(),
            description: "Edits a file of the file source — replace one unique occurrence (old → new) or write the whole content — then re-indexes it".into(),
            inputs: vec![],
            outputs: vec![PortDef::value("result", PortType::Map, false)],
            config_params: vec![
                ConfigParam { name: "path".into(), param_type: ConfigParamType::String, required: true, default: None, description: "Chemin relatif à la source".into(), choices: None, json_schema: None },
                ConfigParam { name: "old".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Texte à remplacer, exact et unique dans le fichier (préfixes de numéros de ligne tolérés)".into(), choices: None, json_schema: None },
                ConfigParam { name: "new".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Texte de remplacement".into(), choices: None, json_schema: None },
                ConfigParam { name: "content".into(), param_type: ConfigParamType::String, required: false, default: None, description: "Contenu entier du fichier (crée le fichier s'il n'existe pas)".into(), choices: None, json_schema: None },
                ConfigParam { name: "expected_hash".into(), param_type: ConfigParamType::String, required: false, default: None, description: "L'empreinte (content_hash) lue avant d'éditer : si le fichier a changé depuis, rien n'est écrit".into(), choices: None, json_schema: None },
                format_param(),
            ],
        }
    }
}
