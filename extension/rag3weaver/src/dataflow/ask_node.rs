//! **`AskNode`: a question in a graph, its answer awaited by a `ListenNode`** (the catalogue's review pause,
//! 29 November 2026). The node puts its question to whoever the graph runs for (the [`QuestionBox`] the host lends: a
//! task's mailbox, a card « À intervenir »), registers a handle in the registry of the background runs, and gives it on
//! `run` at once, as a `SpawnNode` does: a `ListenNode` waits on it like on any launch. An answer comes back through
//! [`super::background::Registry::answer`], kept as the handle's end. Past `timeout_s` unanswered, the `default` is the
//! end, said as such — an agent never blocks on a human. With no one to ask, the delay and the default apply all the
//! same; only a question with neither is refused. With someone to ask but no answer or default at the deadline,
//! the question ends as lost, with its reason in the listening node's `errors`.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::background::registry_of_ctx;
use super::port::{PortDef, PortType, PortValue};

/// How long a question waits at most, and by default when the table says nothing of its recipient.
const MOST_SECONDS: f64 = 86_400.0;
const DEFAULT_SECONDS: f64 = 900.0;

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
        let t = questions_table();
        (t["open_per_run"].as_u64().unwrap_or(8) as usize, t["text_chars"].as_u64().unwrap_or(600) as usize)
    })
}

/// The declared table of the questions (`dataflow/questions.json`, the user's copy in its place).
fn questions_table() -> &'static Value {
    static TABLE: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let config = crate::code_tree::Roots::of_user().ok().map(|r| r.config);
        super::table_node::read_table("dataflow/questions.json", config.as_deref()).map(|(v, _)| v).unwrap_or_default()
    })
}

/// How long a question waits for `recipient` when its node declares no delay: the table's, at most a day.
fn delay_for(recipient: &str) -> Duration {
    let s = questions_table()["delay_s_by_recipient"][recipient].as_f64().filter(|s| *s > 0.0).unwrap_or(DEFAULT_SECONDS);
    Duration::from_secs_f64(s.min(MOST_SECONDS))
}

/// A delay written `90s`, `15m`, `2h`, `1d`, or a number of seconds.
fn parse_within(v: &Value) -> Result<f64, String> {
    let bad = || format!("AskNode: `within` is a delay like 90s, 15m, 2h or 1d, not {v}");
    let seconds = match v {
        Value::Number(n) => n.as_f64().ok_or_else(bad)?,
        Value::String(s) => {
            let s = s.trim();
            let (n, unit) = s.split_at(s.find(|c: char| c.is_alphabetic()).unwrap_or(s.len()));
            let n: f64 = n.trim().parse().map_err(|_| bad())?;
            n * match unit.trim() {
                "" | "s" => 1.0,
                "m" | "min" => 60.0,
                "h" => 3600.0,
                "d" | "j" => 86_400.0,
                _ => return Err(bad()),
            }
        }
        _ => return Err(bad()),
    };
    if seconds > 0.0 { Ok(seconds) } else { Err(bad()) }
}

/// **The box of a task**: its background bus and inbox, which the task's thread reads (as a background command's
/// end); `tool` names the tool the question's graph runs as, for the card.
pub struct BusQuestionBox {
    pub bus: crate::events::EventBus,
    pub inbox: String,
    pub tool: String,
}

impl QuestionBox for BusQuestionBox {
    // A task's card « À intervenir » is answered by a person.
    fn recipient(&self) -> &str {
        "person"
    }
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
    /// Who answers: `agent` (an agent, an MCP caller) or `person`; the question's delay, when its node declares none,
    /// is the declared table's for it.
    fn recipient(&self) -> &str {
        "agent"
    }
    /// [`Self::ask`], with how long the question waits before its default is taken, for a box that says it.
    fn ask_within(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>, _within: Duration) -> Result<(), String> {
        self.ask(handle, question, choices, default)
    }
}

pub type SharedQuestionBox = Arc<dyn QuestionBox>;

pub struct AskNode {
    name: String,
    config: Value,
    question: String,
    choices: Vec<String>,
    default: Option<Value>,
    /// The node's own delay (`within`, `timeout_s`); without it, the recipient's.
    timeout: Option<Duration>,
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
        let delay = self.timeout.unwrap_or_else(|| delay_for(asked.as_ref().map_or("agent", |b| b.recipient())));
        if let Some(b) = &asked {
            if let Err(e) = b.ask_within(&format!("{handle}@{token}"), &question, &self.choices, self.default.as_ref(), delay) {
                registry.close_unanswered(&handle, self.default.clone());
                return Err(format!("AskNode « {} »: the question could not be put: {e}", self.name));
            }
        }
        // The delay: past it, unanswered, the default (or the end unanswered). An agent never blocks on a human.
        let (timer, h, default) = (registry.clone(), handle.clone(), self.default.clone());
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
        let seconds = match (config.get("within").filter(|v| !v.is_null()), config.get("timeout_s").filter(|v| !v.is_null())) {
            (Some(_), Some(_)) => return Err("AskNode: `within` or `timeout_s`, not both".to_string()),
            (Some(w), None) => Some(parse_within(w)?),
            (None, Some(v)) => Some(v.as_f64().filter(|s| *s > 0.0).ok_or_else(|| format!("AskNode: `timeout_s` is a number of seconds above 0, not {v}"))?),
            (None, None) => None,
        };
        Ok(Box::new(AskNode {
            name: name.to_string(),
            config: config.clone(),
            question,
            choices,
            default: config.get("default").filter(|d| !d.is_null()).cloned(),
            timeout: seconds.map(|s| Duration::from_secs_f64(s.min(MOST_SECONDS))),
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
                          awaits the answer. Past its delay (within; else the declared table's for whoever answers) unanswered, the default is the answer, said as such; without a default the question is lost (ListenNode.errors: kind=lost)."
                .into(),
            inputs: vec![],
            outputs: outputs(),
            config_params: vec![
                param("question", ConfigParamType::String, true, "the question"),
                param("choices", ConfigParamType::Json, false, "the answers offered, a list of texts"),
                param("default", ConfigParamType::Json, false, "the answer past the delay; without it, a graph that runs for no one cannot ask"),
                param("within", ConfigParamType::String, false, "how long the question waits: 90s, 15m, 2h, 1d; by default the declared table's for whoever answers (an agent 15 min, a person a day), at most a day"),
                param("timeout_s", ConfigParamType::Float, false, "the delay in seconds, in place of within"),
            ],
        }
    }
}

#[cfg(test)]
mod tests;
