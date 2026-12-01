//! **`RenderPdfNode`: a PDF written from a Typst template and JSON data** (the PDF brick, lot 2, 30 November 2026).
//!
//! Its template is a shipped one by name (`builtin:pdf/<name>.typ`) or a file under the declared access boundary (the
//! user's copy in its place); its data come on the port `data`, read by the template as `json("data.json")`; its images
//! are read under `root`; the PDF is written at `output`, under the same boundary. No package and no network (see
//! [`crate::pdf`]). Its nature in a dry run is a write: its stand-in renders in memory, writes nothing, and says the pages
//! and the size it would have written ([`dry_detail`]).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{json, Value};

use crate::code_tools::{RootPolicy, FILE_ACCESS_SERVICE};
use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use crate::dataflow::port::{PortDef, PortType, PortValue};

pub const NODE_TYPE: &str = "RenderPdfNode";

/// The node's settings, read from its configuration.
#[derive(Clone, Debug)]
pub struct Settings {
    template: String,
    output: String,
    root: Option<String>,
    fonts: Option<String>,
    max_pages: usize,
}

impl Settings {
    fn from(config: &Value) -> Result<Self, String> {
        let text = |k: &str| config.get(k).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(String::from);
        Ok(Settings {
            template: text("template").ok_or("RenderPdfNode: `template` (builtin:pdf/<name>.typ or a path) is required")?,
            output: text("output").ok_or("RenderPdfNode: `output` (the PDF's path) is required")?,
            root: text("root"),
            fonts: text("fonts"),
            max_pages: match config.get("max_pages") {
                None | Some(Value::Null) => 500,
                Some(v) => v.as_u64().filter(|n| *n > 0).ok_or_else(|| format!("RenderPdfNode: `max_pages` is a count above 0, not {v}"))? as usize,
            },
        })
    }
}

/// The output's path under the boundary: its folder must exist and be allowed; the file itself may not exist yet.
fn output_path(access: &RootPolicy, output: &str) -> Result<PathBuf, String> {
    let path = Path::new(output);
    let name = path.file_name().ok_or_else(|| format!("RenderPdfNode: `output` '{output}' names no file"))?;
    let folder = match path.parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    };
    // The backend's default files/ is created by its first write (1 December 2026).
    access.create_root_if_missing(folder);
    let folder = access.resolve(&folder.display().to_string()).map_err(|e| format!("RenderPdfNode: {e}"))?;
    Ok(folder.join(name))
}

/// Renders without writing: the PDF, its pages, and the output path it belongs at (resolved under the boundary).
pub fn render_with(access: &RootPolicy, settings: &Settings, data: &Value) -> Result<(crate::pdf::Rendered, PathBuf), String> {
    let output = output_path(access, &settings.output)?;
    let (template_name, template) = match settings.template.strip_prefix(crate::builtin_templates::PREFIX) {
        Some(name) => {
            let bytes = crate::builtin_templates::get(name).ok_or_else(|| format!("RenderPdfNode: no shipped template {name}"))?;
            let text = String::from_utf8(bytes.to_vec()).map_err(|_| format!("RenderPdfNode: {name} is not UTF-8"))?;
            (Path::new(name).file_name().map_or_else(|| name.to_string(), |f| f.to_string_lossy().into_owned()), text)
        }
        None => {
            if crate::commande::secret_file(&settings.template) {
                return Err(crate::commande::secret_refusal(&settings.template));
            }
            let path = access.resolve(&settings.template).map_err(|e| format!("RenderPdfNode: {e}"))?;
            let text = std::fs::read_to_string(&path).map_err(|e| format!("RenderPdfNode: {}: {e}", settings.template))?;
            (path.file_name().map_or_else(|| settings.template.clone(), |f| f.to_string_lossy().into_owned()), text)
        }
    };
    let root = match &settings.root {
        Some(r) => access.resolve(r).map_err(|e| format!("RenderPdfNode: {e}"))?,
        None => output.parent().map(Path::to_path_buf).unwrap_or_default(),
    };
    let fonts = match &settings.fonts {
        Some(f) => access.resolve(f).map_err(|e| format!("RenderPdfNode: {e}"))?,
        None => PathBuf::new(),
    };
    let rendered = crate::pdf::render(&crate::pdf::PdfRequest {
        template_name: &template_name,
        template: &template,
        data,
        root: &root,
        fonts: &fonts,
        max_pages: settings.max_pages,
    })?;
    Ok((rendered, output))
}

/// What the node would have written, for its stand-in in a dry run: the output, the pages and the bytes, or the error.
pub fn dry_detail(access: &RootPolicy, config: &Value, data: Option<&Value>) -> Value {
    let attempt = Settings::from(config).and_then(|s| render_with(access, &s, data.unwrap_or(&Value::Null)));
    match attempt {
        Ok((r, output)) => json!({"would_write": output.display().to_string(), "pages": r.pages, "bytes": r.pdf.len(), "refusals": []}),
        Err(e) => json!({"would_write": config.get("output").cloned().unwrap_or(Value::Null), "refusals": [e]}),
    }
}

pub struct RenderPdfNode {
    name: String,
    config: Value,
    settings: Settings,
}

impl Node for RenderPdfNode {
    fn node_type(&self) -> &'static str {
        NODE_TYPE
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("data", PortType::Any, true)]
    }
    fn outputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("pdf", PortType::Map, false)]
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let data = ctx.input("data").and_then(|v| v.downcast::<Value>().cloned()).unwrap_or(Value::Null);
        let access = ctx.service::<Arc<RootPolicy>>(FILE_ACCESS_SERVICE).cloned().unwrap_or_else(|| Arc::new(RootPolicy::closed()));
        let (rendered, output) = render_with(&access, &self.settings, &data)?;
        std::fs::write(&output, &rendered.pdf).map_err(|e| format!("RenderPdfNode: {}: {e}", output.display()))?;
        ctx.info(&format!("RenderPdfNode: {} pages, {} bytes in {}", rendered.pages, rendered.pdf.len(), output.display()));
        ctx.set_output("pdf", PortValue::new(json!({"path": output.display().to_string(), "bytes": rendered.pdf.len(), "pages": rendered.pages})));
        Ok(())
    }
}

pub struct RenderPdfNodeFactory;

impl NodeFactory for RenderPdfNodeFactory {
    // It writes a file; its stand-in renders in memory and says what it would have written.
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Effect("write")
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(RenderPdfNode { name: name.to_string(), config: config.clone(), settings: Settings::from(config)? }))
    }
    fn node_type(&self) -> &str {
        NODE_TYPE
    }
    fn schema(&self) -> NodeSchema {
        fn p(name: &'static str, t: ConfigParamType, required: bool, description: &'static str) -> ConfigParam {
            ConfigParam { name: name.into(), param_type: t, required, default: None, description: description.into(), choices: None, json_schema: None }
        }
        NodeSchema {
            node_type: NODE_TYPE.into(),
            description: "Writes a PDF from a Typst template and the JSON data on its port `data` (read by the template as \
                          json(\"data.json\")); images read under `root`, fonts from `fonts`, no package and no network; \
                          the PDF written at `output` under the declared access boundary. Gives {path, bytes, pages}."
                .into(),
            inputs: vec![PortDef::value("data", PortType::Any, true)],
            outputs: vec![PortDef::value("pdf", PortType::Map, false)],
            config_params: vec![
                p("template", ConfigParamType::String, true, "builtin:pdf/<name>.typ, or the path of a .typ under the boundary"),
                p("output", ConfigParamType::String, true, "the PDF's path, under the boundary"),
                p("root", ConfigParamType::String, false, "the folder the template's images are read under; by default the output's folder"),
                p("fonts", ConfigParamType::String, false, "the folder of the fonts; by default none"),
                p("max_pages", ConfigParamType::Int, false, "a bound on the pages, 500 by default"),
            ],
        }
    }
}

#[cfg(test)]
#[path = "render_pdf_tests.rs"]
mod tests;
