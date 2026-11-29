//! **`AskNode`: a question in a graph, its answer awaited by a `ListenNode`** (the catalogue's review pause,
//! 29 November 2026). The node puts its question to whoever the graph runs for (the [`QuestionBox`] the host lends: a
//! task's mailbox, a card « À intervenir »), registers a handle in the registry of the background runs, and gives it on
//! `run` at once, as a `SpawnNode` does: a `ListenNode` waits on it like on any launch. An answer comes back through
//! [`super::background::Registry::answer`], kept as the handle's end. Past `timeout_s` unanswered, the `default` is the
//! end, said as such — an agent never blocks on a human.

use std::sync::Arc;

use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

/// The service that puts a graph's questions to whoever it runs for.
pub const QUESTION_SERVICE: &str = "question_box";

/// Whoever a graph's questions go to: a task's mailbox, a card.
pub trait QuestionBox: Send + Sync {
    /// Puts `question` under `handle` (its answer is given to `Registry::answer(handle, …)`), with its `choices` if any.
    fn ask(&self, handle: &str, question: &str, choices: &[String]) -> Result<(), String>;
}

pub type SharedQuestionBox = Arc<dyn QuestionBox>;

pub struct AskNode {
    name: String,
    config: Value,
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
    fn execute(&mut self, _ctx: &mut NodeContext) -> Result<(), String> {
        Err("AskNode: no question asked yet".into())
    }
}

pub struct AskNodeFactory;

impl NodeFactory for AskNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(AskNode { name: name.to_string(), config: config.clone() }))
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
