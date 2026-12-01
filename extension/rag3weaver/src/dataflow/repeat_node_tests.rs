//! **A cited graph played again, within its bound** (G1 of the loop as a graph, 1 Dec 2026): a step graph that counts
//! in its state and says `continue` until three is played three times, its last state given back, `stopped: done`; a
//! step graph that always says `continue` stops at `max`, `stopped: bound`, said. By a declared graph, its cited step
//! resolved as a manifest's loader resolves it (`continue` is a word of Rhai: the scripts set it by index). A module of
//! its own.

use super::*;
use crate::dataflow::foreach_node::resoudre_les_sous_graphes;
use crate::dataflow::graph_tool::{build_definition, NodeTypePolicy};
use crate::dataflow::node_factories::register_builtins;
use crate::dataflow::runtime::DataflowRuntime;
use crate::dataflow::services::ServiceRegistry;
use std::sync::Arc;

const COUNT: &str = "%% tool: step\n%% description: one iteration\n%% param: state json! -- the loop's state\n%% result: s.result\n\ngraph LR\n    s[\"RhaiNode(script='let n = input.state.n + 1; let m = #{state: #{n: n}}; m[`continue`] = n < 3; m', inputs='state', state=$state)\"]\n";
const FOREVER: &str = "%% tool: step\n%% description: one iteration\n%% param: state json! -- the loop's state\n%% result: s.result\n\ngraph LR\n    s[\"RhaiNode(script='let m = #{state: input.state}; m[`continue`] = true; m', inputs='state', state=$state)\"]\n";

fn play(step: &str, max: u64) -> Result<(Value, Value), String> {
    let mut parent = GraphTool::from_mermaid(&format!(
        "%% tool: loop\n%% description: d\n%% result: boucle.report\n\ngraph LR\n    init[\"RhaiNode(script='#{{n: 0}}', value=0)\"]\n    boucle[\"RepeatNode(graph='@graphs/step.mmd', max={max})\"]\n    init -->|result:state| boucle\n"
    ))
    .map_err(|e| e.to_string())?;
    let sous = RegistreDesSousGraphes::default();
    let mut r = NodeRegistry::new();
    register_builtins(&mut r);
    r.register(Box::new(RepeatNodeFactory { registre: sous.clone() }));
    let reg = Arc::new(r);
    sous.poser(&reg);
    let step = step.to_string();
    let lire = move |chemin: &str| -> Result<String, String> {
        match chemin {
            "graphs/step.mmd" => Ok(step.clone()),
            autre => Err(format!("fichier introuvable : {autre}")),
        }
    };
    resoudre_les_sous_graphes(&mut parent, &lire, &reg)?;
    let def = parent.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let mut g = build_definition(&def, &reg, &NodeTypePolicy::All).map_err(|e| e.to_string())?;
    let sortie = DataflowRuntime::with_services(100, ServiceRegistry::new()).execute(&mut g)?;
    let get = |p: &str| sortie.get("boucle", p).and_then(|v| v.downcast::<Value>().cloned()).unwrap_or(Value::Null);
    Ok((get("state"), get("report")))
}

#[test]
fn a_step_that_says_continue_is_played_again_until_it_stops() {
    let (state, report) = play(COUNT, 10).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((report["iterations"].clone(), report["stopped"].clone()), (json!(3), json!("done")), "three calls, stopped by the step: {report}");
    assert_eq!(state, json!({ "n": 3 }), "the last state given back: {state}");
}

#[test]
fn a_step_that_never_stops_stops_at_the_bound_said() {
    let (_, report) = play(FOREVER, 5).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!((report["iterations"].clone(), report["stopped"].clone()), (json!(5), json!("bound")), "stopped at max: {report}");
    assert!(report["said"].as_str().is_some_and(|s| s.contains("borne de 5")), "the bound said: {report}");
}
