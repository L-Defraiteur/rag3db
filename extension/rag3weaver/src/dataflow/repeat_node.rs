//! **A cited graph played again while it says so, within a bound** (G1 of the teammate's loop as a declared graph,
//! 1 December 2026). The dataflow engine is a DAG: no edge goes back. `RepeatNode(graph='@…/step.mmd', max=N)` holds
//! the loop inside one node: it calls the cited graph with a state (its parameter `state`, or the one `state=` names),
//! and the graph gives back `{state, continue}`; the next call receives that state. It stops when `continue` is false,
//! or at `max` calls, said in its report (`stopped: "done" | "bound"`). Each call is a run of its own under the
//! parent's, with the parent's services, as `GraphNode` calls its graph.
//!
//! Ports: `state` in (the first state; `{}` without an edge), `state` out (the last), `report` out
//! (`{iterations, stopped, said?}`).

use serde_json::{json, Value};

use super::foreach_node::{en_json, materialiser, param, parametres, resultat, RegistreDesSousGraphes};
use super::graph_tool::GraphTool;
use super::node::{Node, NodeContext};
use super::node_registry::{ConfigParamType, DryRun, NodeFactory, NodeRegistry, NodeSchema};
use super::port::{PortDef, PortType, PortValue};

pub const REPEAT_NODE: &str = "RepeatNode";

/// The parameter of the cited graph that receives the state, by default.
const STATE: &str = "state";

pub struct RepeatNodeFactory {
    pub registre: RegistreDesSousGraphes,
}

impl NodeFactory for RepeatNodeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        let qui = format!("{REPEAT_NODE} « {name} »");
        let registre = self.registre.get(&qui)?;
        let max = config.get("max").and_then(Value::as_u64).filter(|m| *m > 0).ok_or_else(|| format!("{qui} : `max`, la borne des appels, est un entier positif"))?;
        let state = config.get("state").and_then(Value::as_str).unwrap_or(STATE).to_string();
        let (cite, outil) = materialiser(config, &registre, &qui)?;
        if !outil.params().iter().any(|p| p.name.as_ref() == state.as_str()) {
            return Err(format!("{qui}, {cite} : le graphe cité ne déclare pas le paramètre `{state}` qui reçoit l'état"));
        }
        // The node's own keys are no parameters of the cited graph.
        let mut own = config.clone();
        if let Some(o) = own.as_object_mut() {
            o.remove("max");
            o.remove("state");
        }
        let args = parametres(&outil, &own, Some(&state), &qui)?;
        let resultat = resultat(&outil, config);
        Ok(Box::new(RepeatNode { name: name.to_string(), cite, outil, args, resultat, registre, max, state }))
    }

    fn node_type(&self) -> &str {
        REPEAT_NODE
    }

    fn schema(&self) -> NodeSchema {
        NodeSchema {
            node_type: REPEAT_NODE.into(),
            description: "Un graphe cité rejoué tant qu'il rend `continue`, dans une borne : il reçoit l'état et rend {state, continue}".into(),
            inputs: vec![PortDef::value("state", PortType::Any, false)],
            outputs: vec![PortDef::value("state", PortType::Any, false), PortDef::value("report", PortType::Any, false)],
            config_params: vec![
                param("graph", ConfigParamType::Json, true, None, "le graphe d'une itération, cité par @graphs/<fichier>.mmd ou @builtin:<chemin>", None),
                param("max", ConfigParamType::Int, true, None, "la borne des appels : atteinte, la boucle s'arrête et le dit", None),
                param("state", ConfigParamType::String, false, Some(json!(STATE)), "le paramètre du graphe cité qui reçoit l'état", None),
                param("result", ConfigParamType::String, false, None, "le port du résultat, nœud.port (défaut : le %% result du graphe cité)", None),
            ],
        }
    }

    /// The loop itself only calls; its cited graph's nodes say what they do.
    fn dry_run(&self, _config: &Value) -> DryRun {
        DryRun::Play
    }
}

struct RepeatNode {
    name: String,
    cite: String,
    outil: GraphTool,
    args: serde_json::Map<String, Value>,
    resultat: (String, String),
    registre: std::sync::Arc<NodeRegistry>,
    max: u64,
    state: String,
}

impl Node for RepeatNode {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &'static str {
        REPEAT_NODE
    }
    fn inputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("state", PortType::Any, false)]
    }
    fn outputs(&self) -> Vec<PortDef> {
        vec![PortDef::value("state", PortType::Any, false), PortDef::value("report", PortType::Any, false)]
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        // Not yet the loop: the witness first.
        let _ = (&self.cite, &self.outil, &self.args, &self.resultat, &self.registre, self.max, &self.state);
        let state = match ctx.input("state") {
            Some(v) => en_json(v)?,
            None => json!({}),
        };
        ctx.set_output("state", PortValue::new(state));
        ctx.set_output("report", PortValue::new(json!({ "iterations": 0, "stopped": "done" })));
        Ok(())
    }
}

#[cfg(test)]
#[path = "repeat_node_tests.rs"]
mod tests;
