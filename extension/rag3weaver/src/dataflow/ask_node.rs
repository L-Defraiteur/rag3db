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

/// Who a graph's question comes from, on the bus of the task it runs for: the task's thread writes it as a line of the
/// graph's own (`from: graph`).
pub const QUESTION_FROM: &str = "#question";

/// The bounds of the questions (`dataflow/questions.json`, the user's copy in its place): open at once per execution,
/// and a question's characters.
fn bounds() -> (usize, usize) {
    static BOUNDS: std::sync::OnceLock<(usize, usize)> = std::sync::OnceLock::new();
    *BOUNDS.get_or_init(|| {
        let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
        let t = super::table_node::read_table("dataflow/questions.json", config.as_deref()).map(|(v, _)| v).unwrap_or_default();
        (t["open_per_run"].as_u64().unwrap_or(8) as usize, t["text_chars"].as_u64().unwrap_or(600) as usize)
    })
}

/// **The box of a task**: its background bus and inbox, which the task's thread reads (as a background command's
/// end); `tool` names the tool the question's graph runs as, for the card.
pub struct BusQuestionBox {
    pub bus: crate::events::EventBus,
    pub inbox: String,
    pub tool: String,
}

impl QuestionBox for BusQuestionBox {
    fn ask(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>) -> Result<(), String> {
        let content = json!({ "handle": handle, "question": question, "choices": choices, "default": default, "tool": self.tool });
        self.bus.send_message(&self.inbox, QUESTION_FROM, &self.inbox, &content.to_string());
        Ok(())
    }
}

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
        let asked: Option<SharedQuestionBox> = ctx.service::<SharedQuestionBox>(QUESTION_SERVICE).cloned();
        if asked.is_none() && self.default.is_none() {
            return Err(format!(
                "AskNode « {} »: no one to ask (this graph runs for no task and no caller) and no default to apply past the delay",
                self.name
            ));
        }
        let registry = registry_of_ctx(ctx);
        let run = Some(ctx.run_id().to_string()).filter(|r| !r.is_empty());
        let (most, chars) = bounds();
        // The text may come from the data: shown as text, cut at the declared length.
        let question: String = self.question.chars().take(chars).collect();
        let handle = match registry.open_question_within(&self.name, run.clone(), &question, most) {
            Ok(h) => h,
            Err(why) => {
                // Past the bound: not put; its default at once, said.
                let h = registry.open_question(&self.name, run.clone(), &question);
                registry.close_unanswered_because(&h, self.default.clone(), Some(&why));
                ctx.set_output("run", PortValue::new(json!({ "handle": h, "run": run, "statut": "lancé" })));
                return Ok(());
            }
        };
        // Its own question only: a handle is free again once its end is gone, and the question opened since under it
        // is another's (2 December 2026). Whoever answers is given the handle with its question's number
        // (`#q@17`): a late answer, once a later question took the handle, is refused.
        let Some(token) = registry.question_token(&handle) else {
            ctx.set_output("run", PortValue::new(json!({ "handle": handle, "run": run, "statut": "lancé" })));
            return Ok(());
        };
        if let Some(b) = &asked {
            if let Err(e) = b.ask(&format!("{handle}@{token}"), &question, &self.choices, self.default.as_ref()) {
                registry.close_unanswered(&handle, self.default.clone());
                return Err(format!("AskNode « {} »: the question could not be put: {e}", self.name));
            }
        }
        // The delay: past it, unanswered, the default (or the end unanswered). An agent never blocks on a human.
        let (timer, h, default, delay) = (registry.clone(), handle.clone(), self.default.clone(), self.timeout);
        let _ = std::thread::Builder::new().name(format!("question-{h}")).spawn(move || {
            let t0 = Instant::now();
            while t0.elapsed() < delay && timer.question_token(&h) == Some(token) {
                std::thread::sleep(Duration::from_millis(100));
            }
            timer.close_unanswered_own(&h, token, default);
        });
        ctx.set_output("run", PortValue::new(json!({ "handle": handle, "run": run, "statut": "lancé" })));
        Ok(())
    }
}

pub struct AskNodeFactory;

impl NodeFactory for AskNodeFactory {
    // It asks a human.
    fn dry_run(&self, _config: &serde_json::Value) -> crate::dataflow::node_registry::DryRun {
        crate::dataflow::node_registry::DryRun::Effect("question")
    }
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
