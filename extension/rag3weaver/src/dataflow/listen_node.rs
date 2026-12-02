//! **`ListenNode`: waiting on asynchronous nodes** (the ticket of 24 November 2026, « La forme du nœud d'attente »).
//! Its input `channels` takes the handles of asynchronous nodes (a `SpawnNode`'s `run`); `channels` in its
//! configuration names handles in text. Its outputs are deduced from the wiring at validation
//! ([`super::wiring::wire`]): one per source, named after it, of the type of its result, plus `errors`.
//!
//! `mode: all` joins them: each source's result on its port, as soon as all have ended or the delay has passed;
//! `any` gives the first end on `first`, `each` every end as it comes on the stream `each`, both of the union of the
//! sources' types. A channel named in text has a port without a type, named after it.
//! `timeout_s`, bounded, expires as a typed error. The ends are read in the registry of the background runs, which
//! keeps them (`dataflow/background_ends.json`): an end that came before the wait is not lost, and a handle the
//! registry neither runs nor keeps — it ended long ago, or the host restarted — is `lost` at once.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::background::{registry_of_ctx, Launcher, Registry};
use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{take_or_clone, PortDef, PortType, PortValue};
use super::wiring::{sources, CHANNELS};

/// The longest a listening node waits.
const MOST_SECONDS: f64 = 3600.0;
const DEFAULT_SECONDS: f64 = 60.0;

/// How the ends come out: all joined, the first one, or each one as it comes.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    All,
    Any,
    Each,
}

impl Mode {
    fn of(config: &Value) -> Result<Self, String> {
        match config.get("mode").and_then(Value::as_str).unwrap_or("all") {
            "all" => Ok(Mode::All),
            "any" => Ok(Mode::Any),
            "each" => Ok(Mode::Each),
            other => Err(format!("ListenNode: `mode` is all, any or each, not « {other} »")),
        }
    }
}

pub struct ListenNode {
    name: String,
    config: Value,
    mode: Mode,
    sources: Vec<(String, PortType)>,
    named: Vec<String>,
    timeout: Duration,
    /// Leave the sources not awaited running (the losers of `any`, what has not ended past the delay).
    keep_rest: bool,
}

/// The channels named in text in the configuration: a text or a list of texts.
fn named_of(config: &Value) -> Result<Vec<String>, String> {
    match config.get(CHANNELS) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::String(s)) if s.is_empty() => Ok(Vec::new()),
        Some(Value::String(s)) => Ok(vec![s.clone()]),
        Some(Value::Array(a)) => a.iter().map(|v| v.as_str().map(str::to_string).ok_or_else(|| format!("ListenNode: a channel is a text, not {v}"))).collect(),
        Some(v) => Err(format!("ListenNode: `channels` is a text or a list of texts, not {v}")),
    }
}

/// The port of a channel named in text: its name without the hash of a handle.
fn port_of_named(name: &str) -> String {
    name.trim_start_matches('#').to_string()
}

/// Every channel's port and type: the wired sources, then the channels named in text, without a type.
fn channels_of(sources: &[(String, PortType)], named: &[String]) -> Vec<(String, PortType)> {
    sources.iter().cloned().chain(named.iter().map(|n| (port_of_named(n), PortType::Any))).collect()
}

/// The union of the channels' types: their type when they all share it, else any.
fn union(channels: &[(String, PortType)]) -> PortType {
    match channels.split_first() {
        Some(((_, t), rest)) if rest.iter().all(|(_, u)| u == t) => *t,
        _ => PortType::Any,
    }
}

fn inputs_of(sources: &[(String, PortType)]) -> Vec<PortDef> {
    let mut v = vec![PortDef::value(CHANNELS, PortType::Any, false)];
    v.extend(sources.iter().map(|(n, _)| PortDef::value(n.clone(), PortType::Any, false)));
    v
}

fn outputs_of(mode: Mode, channels: &[(String, PortType)]) -> Vec<PortDef> {
    let mut v: Vec<PortDef> = match mode {
        Mode::All => channels.iter().map(|(n, t)| PortDef::value(n.clone(), *t, false)).collect(),
        Mode::Any => vec![PortDef::value("first", union(channels), false)],
        Mode::Each => vec![PortDef::value("each", union(channels), false).stream(super::port::PortKind::Finite)],
    };
    v.push(PortDef::value("errors", PortType::Map, false));
    v
}

/// What a listening node sees of a handle: its end, kept; still living; or neither.
#[derive(Debug)]
pub(crate) enum Seen {
    Ended(Value),
    Living,
    Unknown,
}

/// The end of `handle`, or whether it still lives.
pub(crate) fn seen(registry: &Registry, handle: &str) -> Seen {
    match registry.end_and_living(handle) {
        (Some(end), _) => Seen::Ended(end),
        (None, true) => Seen::Living,
        (None, false) => Seen::Unknown,
    }
}

impl Node for ListenNode {
    fn node_type(&self) -> &'static str {
        "ListenNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        inputs_of(&self.sources)
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs_of(self.mode, &channels_of(&self.sources, &self.named))
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let registry: Arc<Registry> = registry_of_ctx(ctx);
        let mut errors: Vec<Value> = Vec::new();
        // The channels to wait on: (its port, or None for one named in text; its name; its handle).
        let mut pending: Vec<(Option<String>, String, String)> = Vec::new();
        let run = ctx.run_id().to_string();
        // A handle is this execution's when the run that launched it is this one; an unknown one is said lost below.
        let ours = |h: &str| match registry.launcher_of(h) {
            Launcher::Run(parent) => parent.unwrap_or_default() == run,
            Launcher::Unknown => true,
        };
        for (port, _) in &self.sources {
            let Some(v) = ctx.take_input(port).and_then(take_or_clone::<Value>) else { continue };
            match v.get("handle").and_then(Value::as_str).or_else(|| v.as_str()) {
                // **Only what this execution launched** (29 November 2026): the registry keeps every launch of the host;
                // a wired handle another run launched is refused, never its result read.
                Some(h) if !ours(h) => {
                    errors.push(json!({ "channel": port, "kind": "foreign", "message": format!("{h} was launched by another execution: a graph waits only on what it launches") }))
                }
                Some(h) if v.get("statut").is_none_or(|s| s == "lancé") => pending.push((Some(port.clone()), port.clone(), h.to_string())),
                _ => errors.push(json!({ "channel": port, "kind": "failed", "message": format!("the source was not launched: {v}") })),
            }
        }
        for name in &self.named {
            pending.push((Some(port_of_named(name)), name.clone(), name.clone()));
        }
        let started = Instant::now();
        // Who cancels the losers: this run, their launcher.
        let by = Some(run.as_str()).filter(|r| !r.is_empty());
        let mut results: Vec<(String, Value)> = Vec::new();
        while !pending.is_empty() {
            let mut ended: Vec<(String, Value)> = Vec::new();
            pending.retain(|(port, name, handle)| match seen(&registry, handle) {
                Seen::Ended(end) => {
                    match end["statut"].as_str() {
                        Some("terminé") => {
                            // A question's default, past its delay: the port carries it, and the report says so.
                            if end["défaut"] == true {
                                let why = end["pourquoi"].as_str().map_or_else(|| format!("no answer to {handle} within its delay"), str::to_string);
                                errors.push(json!({ "channel": name, "kind": "default", "message": format!("{why}: its default applied ({})", end["résultat"]) }));
                            }
                            ended.push((port.clone().unwrap_or_else(|| name.clone()), result_of(&end["résultat"])))
                        }
                        Some("annulé") => errors.push(json!({ "channel": name, "kind": "cancelled", "message": end.get("cause").cloned().unwrap_or(json!("cancelled")) })),
                        Some("perdu") => errors.push(json!({ "channel": name, "kind": "lost", "message": end.get("erreur").cloned().unwrap_or(json!("lost")) })),
                        _ => errors.push(json!({ "channel": name, "kind": "failed", "message": end.get("erreur").cloned().unwrap_or(json!("failed")) })),
                    }
                    false
                }
                Seen::Living => true,
                Seen::Unknown => {
                    errors.push(json!({ "channel": name, "kind": "lost", "message": format!("no run of {handle} is known: it ended long ago, or the host restarted") }));
                    false
                }
            });
            match self.mode {
                Mode::All => results.extend(ended),
                Mode::Any => {
                    if let Some(first) = ended.into_iter().next() {
                        results.push(first);
                        // The first end is the answer: the others are cancelled, unless kept — left running, they
                        // would hold what they hold for nothing (29 November 2026).
                        for (_, name, handle) in pending.drain(..) {
                            if !self.keep_rest {
                                let _ = registry.cancel_or_close(&handle, "another source ended first (any)", by);
                                errors.push(json!({ "channel": name, "kind": "cancelled", "message": format!("{handle} cancelled: another source ended first") }));
                            }
                        }
                    }
                }
                Mode::Each => {
                    for (_, value) in ended {
                        if ctx.emit("each", PortValue::new(value)).is_err() {
                            pending.clear();
                            break;
                        }
                    }
                }
            }
            if pending.is_empty() {
                break;
            }
            if started.elapsed() >= self.timeout {
                for (_, name, handle) in pending.drain(..) {
                    // Past the delay, what has not ended is cancelled, unless kept.
                    let cancelled = !self.keep_rest && registry.cancel_or_close(&handle, "the listening node's delay passed", by).is_ok();
                    let said = if cancelled { ", cancelled" } else { "" };
                    errors.push(json!({ "channel": name, "kind": "timeout", "message": format!("{handle} has not ended after {:?}{said}", self.timeout) }));
                }
                break;
            }
            if ctx.cancellation().wait_timeout(Duration::from_millis(50)) {
                for (_, name, _) in pending.drain(..) {
                    errors.push(json!({ "channel": name, "kind": "cancelled", "message": "the run was cancelled during the wait" }));
                }
                break;
            }
        }
        ctx.metric("waited_ms", started.elapsed().as_millis() as f64);
        let channels = channels_of(&self.sources, &self.named);
        for (port, value) in results {
            match self.mode {
                Mode::All if channels.iter().any(|(n, _)| *n == port) => ctx.set_output(&port, PortValue::new(value)),
                Mode::Any => ctx.set_output("first", PortValue::new(value)),
                _ => {}
            }
        }
        ctx.set_output("errors", PortValue::new(Value::Array(errors)));
        Ok(())
    }
}

/// A launched node's result on its port: its one output's value, else the map of its outputs.
fn result_of(rendered: &Value) -> Value {
    match rendered.as_object() {
        Some(m) if m.len() == 1 => m.values().next().cloned().unwrap_or_default(),
        _ => rendered.clone(),
    }
}

pub struct ListenNodeFactory;

fn timeout_of(config: &Value) -> Result<Duration, String> {
    let s = match config.get("timeout_s") {
        None | Some(Value::Null) => DEFAULT_SECONDS,
        Some(v) => v.as_f64().filter(|s| *s > 0.0).ok_or_else(|| format!("ListenNode: `timeout_s` is a number of seconds above 0, not {v}"))?,
    };
    Ok(Duration::from_secs_f64(s.min(MOST_SECONDS)))
}

impl NodeFactory for ListenNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(ListenNode {
            name: name.to_string(),
            config: config.clone(),
            mode: Mode::of(config)?,
            sources: sources(config),
            named: named_of(config)?,
            timeout: timeout_of(config)?,
            keep_rest: config.get("keep_rest").and_then(Value::as_bool).unwrap_or(false),
        }))
    }
    fn node_type(&self) -> &str {
        "ListenNode"
    }
    fn wired(&self) -> bool {
        true
    }
    fn schema_for(&self, config: &Value) -> NodeSchema {
        let s = sources(config);
        let channels = channels_of(&s, &named_of(config).unwrap_or_default());
        NodeSchema { inputs: inputs_of(&s), outputs: outputs_of(Mode::of(config).unwrap_or(Mode::All), &channels), ..self.schema() }
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required: false,
            default: None,
            description: description.into(),
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "ListenNode".into(),
            description: "Waits on asynchronous nodes (a SpawnNode's run wired to `channels`): one output per source, named \
                          after it and of the type of its result, deduced from the wiring at load, plus `errors` \
                          ({channel, kind: timeout|failed|cancelled|lost, message}). A handle no one runs or keeps any \
                          more (the host restarted) is lost at once."
                .into(),
            inputs: inputs_of(&[]),
            outputs: outputs_of(Mode::All, &[]),
            config_params: vec![
                param("mode", ConfigParamType::String, "all: every source, one port each (the default); any: the first end, on `first`; each: every end as it comes, on the stream `each` — any and each of the union of the sources' types"),
                param("timeout_s", ConfigParamType::Float, "how long to wait, 60 s by default, at most 3600; past it, a typed error"),
                param("channels", ConfigParamType::Json, "handles named in text (#spawn-3), a text or a list"),
                param("keep_rest", ConfigParamType::Bool, "leave the sources not awaited running: by default the losers of any, and what has not ended past the delay, are cancelled"),
            ],
        }
    }
}

#[cfg(test)]
mod tests;
