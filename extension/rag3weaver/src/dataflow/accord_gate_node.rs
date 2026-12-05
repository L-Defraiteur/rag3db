//! **`AccordGateNode`**: what lets an application run, and nothing else. The question is `AskNode`'s, the wait
//! `ListenNode`'s; this node only checks, before anything downstream plays:
//!
//! 1. the question's end is a **yes**, and from a **human** (`by.kind == "human"`, set by the host from who answered,
//!    never from what a client writes); a default taken past the delay has no human author, and grants nothing;
//! 2. the plan shown in the question (`asked`) and the plan read again after the yes (`fresh`) have **the same
//!    fingerprint**: a state that moved in between, or a yes given to another plan, stops everything, and is said;
//! 3. an accord serves **once**: it is consumed by the application it lets through.
//!
//! It passes `fresh` on as `plan`, or fails naming the rule; then nothing downstream runs.

use serde::Deserialize;
use serde_json::Value;

use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParam, ConfigParamType, DryRun, NodeFactory, NodeSchema};
use super::port::{PortDef, PortType};

#[allow(dead_code)] // the red
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    /// The choice that means yes in the question (`yes`).
    #[serde(default = "yes")]
    yes: String,
}

fn yes() -> String {
    "yes".into()
}



pub struct AccordGateNode {
    name: String,
    config: Value,
}

impl Node for AccordGateNode {
    fn node_type(&self) -> &str {
        "AccordGateNode"
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn inputs(&self) -> Vec<PortDef> {
        AccordGateNodeFactory.schema().inputs
    }
    fn outputs(&self) -> Vec<PortDef> {
        AccordGateNodeFactory.schema().outputs
    }
    fn node_config(&self) -> Option<Box<dyn std::any::Any + Send>> {
        Some(Box::new(self.config.clone()))
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let _ = ctx;
        Err("AccordGateNode: not written yet".into())
    }
}

pub struct AccordGateNodeFactory;

impl NodeFactory for AccordGateNodeFactory {
    fn node_type(&self) -> &'static str {
        "AccordGateNode"
    }
    /// An accord is a question: stood in for in a dry run.
    fn dry_run(&self, _: &Value) -> DryRun {
        DryRun::Play
    }
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        serde_json::from_value::<Config>(config.clone()).map_err(|e| format!("AccordGateNode configuration: {e}"))?;
        Ok(Box::new(AccordGateNode { name: name.into(), config: config.clone() }))
    }
    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: "AccordGateNode".into(),
            description: "Lets an application through only on a person's yes to exactly this plan, read again, once.".into(),
            inputs: vec![
                PortDef::value("handle", PortType::Any, false),
                PortDef::value("asked", PortType::Map, false),
                PortDef::value("fresh", PortType::Map, false),
            ],
            outputs: vec![PortDef::value("plan", PortType::Map, false)],
            config_params: vec![ConfigParam {
                name: "yes".into(),
                param_type: ConfigParamType::String,
                required: false,
                description: "The choice that means yes in the question (yes).".into(),
                default: None,
                choices: None,
                json_schema: None,
            }],
        }
    }
}

#[cfg(test)]
#[path = "accord_gate_node_tests.rs"]
mod tests;
