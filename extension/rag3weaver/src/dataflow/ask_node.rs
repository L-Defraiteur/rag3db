//! **`AskNode`: a question in a graph, its answer awaited by a `ListenNode`** (the catalogue's review pause,
//! 29 November 2026). The node puts its question to whoever the graph runs for (the [`QuestionBox`] the host lends: a
//! task's mailbox, a card « À intervenir »), registers a handle in the registry of the background runs, and gives it on
//! `run` at once, as a `SpawnNode` does: a `ListenNode` waits on it like on any launch. An answer comes back through
//! [`super::background::Registry::answer`], kept as the handle's end. Past `timeout_s` unanswered, the `default` is the
//! end, said as such — an agent never blocks on a human. With no one to ask, the delay and the default apply all the
//! same; only a question with neither is refused.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::background::registry_of_ctx;
use super::port::{PortDef, PortType, PortValue};

/// How long a question waits by default, and at most.
const DEFAULT_SECONDS: f64 = 600.0;
const MOST_SECONDS: f64 = 86_400.0;

/// The service that puts a graph's questions to whoever it runs for.
pub const QUESTION_SERVICE: &str = "question_box";

/// Whoever a graph's questions go to: a task's mailbox, a card.
pub trait QuestionBox: Send + Sync {
    /// Puts `question` under `handle` (its answer is given to `Registry::answer(handle, …)`), with its `choices` if any
    /// and its `default`, said on the card.
    fn ask(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>) -> Result<(), String>;
}

pub type SharedQuestionBox = Arc<dyn QuestionBox>;

pub struct AskNode {
    name: String,
    config: Value,
    question: String,
    choices: Vec<String>,
    default: Option<Value>,
    timeout: Duration,
}

fn outputs() -> Vec<PortDef> {
    vec![PortDef::value("run", PortType::Map, false)]
}

impl Node for AskNode {
    fn node_type(&self) -> &'static str {
        "AskNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn outputs(&self) -> Vec<PortDef> {
        outputs()
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let asked = ctx.service::<SharedQuestionBox>(QUESTION_SERVICE).cloned();
        if asked.is_none() && self.default.is_none() {
            return Err(format!(
                "AskNode « {} »: no one to ask (this graph runs for no task and no caller) and no default to apply past the delay",
                self.name
            ));
        }
        let registry = registry_of_ctx(ctx);
        let run = Some(ctx.run_id().to_string()).filter(|r| !r.is_empty());
        let handle = registry.open_question(&self.name, run.clone(), &self.question);
        if let Some(b) = &asked {
            if let Err(e) = b.ask(&handle, &self.question, &self.choices, self.default.as_ref()) {
                registry.close_unanswered(&handle, self.default.clone());
                return Err(format!("AskNode « {} »: the question could not be put: {e}", self.name));
            }
        }
        // The delay: past it, unanswered, the default (or the end unanswered). An agent never blocks on a human.
        let (timer, h, default, delay) = (registry.clone(), handle.clone(), self.default.clone(), self.timeout);
        let _ = std::thread::Builder::new().name(format!("question-{h}")).spawn(move || {
            let t0 = Instant::now();
            while t0.elapsed() < delay && timer.contains(&h) {
                std::thread::sleep(Duration::from_millis(100));
            }
            timer.close_unanswered(&h, default);
        });
        ctx.set_output("run", PortValue::new(json!({ "handle": handle, "run": run, "statut": "lancé" })));
        Ok(())
    }
}

pub struct AskNodeFactory;

impl NodeFactory for AskNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let question = config.get("question").and_then(Value::as_str).filter(|q| !q.trim().is_empty()).ok_or("AskNode: `question` is required")?.to_string();
        let choices = match config.get("choices") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(a)) => a.iter().map(|c| c.as_str().map(str::to_string).ok_or_else(|| format!("AskNode: a choice is a text, not {c}"))).collect::<Result<_, _>>()?,
            Some(v) => return Err(format!("AskNode: `choices` is a list of texts, not {v}")),
        };
        let seconds = match config.get("timeout_s") {
            None | Some(Value::Null) => DEFAULT_SECONDS,
            Some(v) => v.as_f64().filter(|s| *s > 0.0).ok_or_else(|| format!("AskNode: `timeout_s` is a number of seconds above 0, not {v}"))?,
        };
        Ok(Box::new(AskNode {
            name: name.to_string(),
            config: config.clone(),
            question,
            choices,
            default: config.get("default").filter(|d| !d.is_null()).cloned(),
            timeout: Duration::from_secs_f64(seconds.min(MOST_SECONDS)),
        }))
    }
    fn node_type(&self) -> &str {
        "AskNode"
    }
    fn schema(&self) -> NodeSchema {
        let param = |name: &'static str, param_type, required, description: &'static str| ConfigParam {
            name: name.into(),
            param_type,
            required,
            default: None,
            description: description.into(),
            choices: None,
            json_schema: None,
        };
        NodeSchema {
            node_type: "AskNode".into(),
            description: "Puts a question to whoever the graph runs for and gives its handle on `run` at once; a ListenNode \
                          awaits the answer. Past timeout_s unanswered, the default is the answer, said as such."
                .into(),
            inputs: vec![],
            outputs: outputs(),
            config_params: vec![
                param("question", ConfigParamType::String, true, "the question"),
                param("choices", ConfigParamType::Json, false, "the answers offered, a list of texts"),
                param("default", ConfigParamType::Json, false, "the answer past the delay; without it, a graph that runs for no one cannot ask"),
                param("timeout_s", ConfigParamType::Float, false, "how long the question waits, 600 s by default, at most a day"),
            ],
        }
    }
}

#[cfg(test)]
mod tests;
