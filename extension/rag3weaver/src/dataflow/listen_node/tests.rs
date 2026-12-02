//! The witnesses of `ListenNode`: two asynchronous nodes joined in `all`, a port typed by each source; a wiring of the
//! wrong type refused at load by the port's name; a wait that expires, and a handle no one knows, each a typed error.

use std::sync::Arc;
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::dataflow::background::{Registry, BACKGROUND_SERVICE};
use crate::dataflow::graph_tool::{execute_definition, GraphTool, NodeTypePolicy};
use crate::dataflow::llm_nodes::NODE_REGISTRY_SERVICE;
use crate::dataflow::node::{Node, NodeContext};
use crate::dataflow::node_registry::{NodeFactory, NodeRegistry, NodeSchema};
use crate::dataflow::port::{take_or_clone, PortDef, PortType, PortValue};
use crate::dataflow::ServiceRegistry;
use crate::events::EventBus;

/// A node of the test: `Echo` answers a text (`hold`: until it is cancelled), `Picture` an image's path, `Viewer`
/// takes an image, `Pair` gives its two inputs of any type as a list.
struct Fake {
    name: String,
    kind: &'static str,
    hold: bool,
}

fn ports(kind: &str) -> (Vec<PortDef>, Vec<PortDef>) {
    match kind {
        "Echo" => (vec![PortDef::value("message", PortType::Any, true)], vec![PortDef::value("answer", PortType::Text, true)]),
        "Picture" => (vec![PortDef::value("message", PortType::Any, true)], vec![PortDef::value("picture", PortType::Image, true)]),
        "Pair" => (vec![PortDef::value("a", PortType::Any, true), PortDef::value("b", PortType::Any, true)], vec![PortDef::value("pair", PortType::Any, true)]),
        "Gather" => (vec![PortDef::value("items", PortType::Any, true).posture(crate::dataflow::port::Posture::PerElement)], vec![PortDef::value("list", PortType::Any, true)]),
        _ => (vec![PortDef::value("image", PortType::Image, true)], vec![]),
    }
}

impl Node for Fake {
    fn name(&self) -> &str {
        &self.name
    }
    fn node_type(&self) -> &str {
        self.kind
    }
    fn inputs(&self) -> Vec<PortDef> {
        ports(self.kind).0
    }
    fn outputs(&self) -> Vec<PortDef> {
        ports(self.kind).1
    }
    fn execute(&mut self, ctx: &mut NodeContext) -> Result<(), String> {
        let m = if self.kind == "Gather" { Value::Null } else { ctx.take_input("message").and_then(take_or_clone::<Value>).unwrap_or_default() };
        match self.kind {
            "Echo" if self.hold => {
                let c = ctx.cancellation();
                while !c.wait_timeout(Duration::from_millis(20)) {}
            }
            "Echo" => ctx.set_output("answer", PortValue::new(format!("écho: {}", m.as_str().unwrap_or("")))),
            "Picture" => ctx.set_output("picture", PortValue::new(json!("photos/clio.jpg"))),
            "Gather" => {
                let mut items = Vec::new();
                while let Some(v) = ctx.next("items").map_err(|e| format!("{e:?}"))? {
                    items.push(take_or_clone::<Value>(v).unwrap_or_default());
                }
                items.sort_by_key(|v| v.to_string());
                ctx.set_output("list", PortValue::new(json!(items)));
            }
            "Pair" => {
                let a = ctx.take_input("a").and_then(take_or_clone::<Value>).unwrap_or_default();
                let b = ctx.take_input("b").and_then(take_or_clone::<Value>).unwrap_or_default();
                ctx.set_output("pair", PortValue::new(json!([a, b])));
            }
            _ => {}
        }
        Ok(())
    }
}

struct FakeFactory(&'static str);

impl NodeFactory for FakeFactory {
    fn create(&self, name: &str, config: &Value) -> Result<Box<dyn Node>, String> {
        Ok(Box::new(Fake { name: name.into(), kind: self.0, hold: config.get("hold").and_then(Value::as_bool).unwrap_or(false) }))
    }
    fn node_type(&self) -> &str {
        self.0
    }
    fn schema(&self) -> NodeSchema {
        let (inputs, outputs) = ports(self.0);
        NodeSchema { node_type: self.0.into(), description: "a node of the test".into(), inputs, outputs, config_params: vec![] }
    }
}

fn registry() -> NodeRegistry {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    for kind in ["Echo", "Picture", "Viewer", "Pair", "Gather"] {
        r.register(Box::new(FakeFactory(kind)));
    }
    r
}

fn tool(graph: &str, result: &str) -> Result<GraphTool, String> {
    let mmd = format!("%% tool: t\n%% description: a witness\n%% result: {result}\ngraph LR\n{graph}");
    GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&registry())).map_err(|e| e.to_string())
}

fn run(tool: &GraphTool) -> Result<Value, String> {
    run_with(tool, Arc::new(Registry::new()))
}

/// [`run`], the registry of background runs given (shared by two executions).
fn run_with(tool: &GraphTool, runs: Arc<Registry>) -> Result<Value, String> {
    let r = registry();
    let mut s = ServiceRegistry::new();
    s.register("event_bus", Arc::new(EventBus::new(256)));
    s.register(BACKGROUND_SERVICE, runs);
    s.register(NODE_REGISTRY_SERVICE, Arc::new(registry()));
    let def = tool.instantiate(&json!({})).map_err(|e| e.to_string())?;
    let out = execute_definition(&def, &r, Arc::new(s), &NodeTypePolicy::All, tool.result()).map_err(|e| e.to_string())?;
    // A text result comes out as it is, not as JSON.
    Ok(serde_json::from_str(&out).unwrap_or(Value::String(out)))
}

const TWO: &str = "    m[\"ValueNode(type='Any', value='bonjour')\"]\n    a[\"SpawnNode(node_type='Echo', tie='parent')\"]\n    b[\"SpawnNode(node_type='Picture', tie='parent')\"]\n    l[\"ListenNode(mode='all', timeout_s=20)\"]\n    m -->|value:message| a\n    m -->|value:message| b\n    a -->|run:channels| l\n    b -->|run:channels| l\n";

/// **Two asynchronous nodes joined in `all`**: the listening node has a port per source, named after it, of the type of
/// its result (a text, an image), plus `errors`; each port carries its source's result.
#[test]
fn a_graph_joins_two_asynchronous_nodes_with_a_port_typed_by_each_source() {
    let t = tool(&format!("{TWO}    c[\"Pair\"]\n    l -->|a:a| c\n    l -->|b:b| c\n"), "c.pair").expect("the graph binds");
    let def = t.instantiate(&json!({})).unwrap();
    let schema = crate::dataflow::wiring::wired_schema(&def, "l", &registry()).expect("the listening node's schema");
    let outs: Vec<(String, PortType)> = schema.outputs.iter().map(|p| (p.name.to_string(), p.port_type)).collect();
    assert_eq!(outs, [("a".to_string(), PortType::Text), ("b".to_string(), PortType::Image), ("errors".to_string(), PortType::Map)]);
    assert_eq!(run(&t).expect("the graph runs"), json!(["écho: bonjour", "photos/clio.jpg"]), "each source's result on its port");
}

/// **A wiring of the wrong type is refused at load**, naming the deduced port, its type and the input that does not
/// take it — never at the run.
#[test]
fn a_wiring_of_the_wrong_type_is_refused_at_load_naming_the_port() {
    let e = tool(&format!("{TWO}    v[\"Viewer\"]\n    l -->|a:image| v\n"), "l.errors").err().expect("a text is not an image");
    assert!(e.contains("l.a") && e.contains("Text") && e.contains("v.image") && e.contains("Image"), "{e}");
}

/// **A wait that expires, and a handle no one knows, are typed errors**: `timeout` past the delay; `lost` at once for
/// a handle the registry has never seen or no longer keeps (a host restarted), never a silent wait to the delay.
#[test]
fn a_wait_that_expires_and_a_handle_no_one_knows_are_typed_errors() {
    let held = "    m[\"ValueNode(type='Any', value='x')\"]\n    a[\"SpawnNode(node_type='Echo', tie='parent', arguments={\"hold\": true})\"]\n    l[\"ListenNode(mode='all', timeout_s=1)\"]\n    m -->|value:message| a\n    a -->|run:channels| l\n";
    let errors = run(&tool(held, "l.errors").expect("binds")).expect("runs");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("a"), json!("timeout")), "{errors}");
    let started = Instant::now();
    let errors = run(&tool("    l[\"ListenNode(mode='all', timeout_s=30, channels='nowhere-1')\"]\n", "l.errors").expect("binds")).expect("runs");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("nowhere-1"), json!("lost")), "{errors}");
    assert!(started.elapsed() < Duration::from_secs(10), "lost at once, not at the delay: {:?}", started.elapsed());
}

/// **A handle another execution launched is refused**, a typed error `foreign`, never its result: the registry keeps
/// the ends of every launch of the host, and a graph waits only on what it launched itself.
#[test]
fn a_handle_another_execution_launched_is_refused_never_its_result() {
    let runs = Arc::new(Registry::new());
    let launch = "    m[\"ValueNode(type='Any', value='secret')\"]\n    a[\"SpawnNode(node_type='Echo')\"]\n    m -->|value:message| a\n";
    let launched = run_with(&tool(launch, "a.run").expect("binds"), runs.clone()).expect("the first execution launches");
    let handle = launched["handle"].as_str().expect("a handle").trim_start_matches('#').to_string();
    let t0 = Instant::now();
    while runs.end_of(&handle).is_none() && t0.elapsed() < Duration::from_secs(10) {
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(runs.end_of(&handle).is_some(), "the first launch has ended");
    let forged = format!("    f[\"ValueNode(type='Map', value={{\"handle\": \"{handle}\", \"statut\": \"lancé\"}})\"]\n    l[\"ListenNode(mode='all', timeout_s=5)\"]\n    f -->|value:channels| l\n");
    let t = tool(&forged, "l.errors").expect("binds");
    let errors = run_with(&t, runs.clone()).expect("the second execution runs");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("f"), json!("foreign")), "{errors}");
    assert!(!errors.to_string().contains("écho: secret"), "never the other's result: {errors}");
}

/// The schema of the listening node `l` of `graph`, its outputs as `(name, type)`.
fn outputs_of(graph: &str) -> Vec<(String, PortType)> {
    let t = tool(graph, "l.errors").expect("the graph binds");
    let def = t.instantiate(&json!({})).unwrap();
    let schema = crate::dataflow::wiring::wired_schema(&def, "l", &registry()).expect("the listening node's schema");
    schema.outputs.iter().map(|p| (p.name.to_string(), p.port_type)).collect()
}

/// **`any`: the first end**, on a port of the union of the sources' types; the others are not awaited.
#[test]
fn in_mode_any_the_first_end_comes_out_on_a_port_of_the_union_of_types() {
    let graph = "    m[\"ValueNode(type='Any', value='bonjour')\"]\n    a[\"SpawnNode(node_type='Echo', tie='parent')\"]\n    h[\"SpawnNode(node_type='Echo', tie='parent', arguments={\"hold\": true})\"]\n    l[\"ListenNode(mode='any', timeout_s=20)\"]\n    m -->|value:message| a\n    m -->|value:message| h\n    a -->|run:channels| l\n    h -->|run:channels| l\n";
    assert_eq!(outputs_of(graph), [("first".to_string(), PortType::Text), ("errors".to_string(), PortType::Map)], "two texts: a text");
    assert_eq!(outputs_of(&TWO.replace("mode='all'", "mode='any'")), [("first".to_string(), PortType::Any), ("errors".to_string(), PortType::Map)], "a text and an image: any");
    let started = Instant::now();
    assert_eq!(run(&tool(graph, "l.first").expect("binds")).expect("runs"), json!("écho: bonjour"));
    assert!(started.elapsed() < Duration::from_secs(10), "the held one is not awaited: {:?}", started.elapsed());
}

/// **`each`: every end, one at a time**, on a stream of the union of the sources' types.
#[test]
fn in_mode_each_every_end_comes_out_one_at_a_time_on_a_stream() {
    let graph = format!("{}    g[\"Gather\"]\n    l -->|each:items| g\n", TWO.replace("mode='all'", "mode='each'"));
    assert_eq!(outputs_of(&graph).iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["each", "errors"]);
    assert_eq!(run(&tool(&graph, "g.list").expect("binds")).expect("runs"), json!(["photos/clio.jpg", "écho: bonjour"]));
}

/// **A channel named in text has a port without a type**, named after it.
#[test]
fn a_channel_named_in_text_has_a_port_without_a_type() {
    assert_eq!(outputs_of("    l[\"ListenNode(mode='all', channels='nowhere-1')\"]\n"), [("nowhere-1".to_string(), PortType::Any), ("errors".to_string(), PortType::Map)]);
}

/// A tool sheet with its own header lines before `graph LR`.
fn sheet(header: &str, graph: &str, result: &str) -> Result<GraphTool, String> {
    let mmd = format!("%% tool: t\n%% description: a witness\n{header}%% result: {result}\ngraph LR\n{graph}");
    GraphTool::from_mermaid(&mmd).and_then(|t| t.bind(&registry())).map_err(|e| e.to_string())
}

/// **`%% async_nodes: e`**: the node runs in the background, launched where it stood, and its result is awaited
/// where it is read — a launch and a listening node in its place, the graph's reader unchanged.
#[test]
fn a_node_declared_async_runs_in_the_background_and_its_result_is_awaited_where_it_is_read() {
    let graph = "    m[\"ValueNode(type='Any', value='bonjour')\"]\n    e[\"Echo\"]\n    p[\"Picture\"]\n    c[\"Pair\"]\n    m -->|value:message| e\n    m -->|value:message| p\n    e -->|answer:a| c\n    p -->|picture:b| c\n";
    let t = sheet("%% async_nodes: e\n", graph, "c.pair").expect("the sheet binds");
    let types: Vec<(String, String)> = t.template().nodes.iter().map(|n| (n.name.clone(), n.node_type.clone())).collect();
    assert!(types.contains(&("e".into(), "SpawnNode".into())) && types.contains(&("e_result".into(), "ListenNode".into())), "launched, then awaited: {types:?}");
    assert_eq!(run(&t).expect("the graph runs"), json!(["écho: bonjour", "photos/clio.jpg"]), "the reader reads the result as before");
    let alone = sheet("%% async_nodes: e:5\n", "    m[\"ValueNode(type='Any', value='x')\"]\n    e[\"Echo\"]\n    m -->|value:message| e\n", "e.answer").expect("the result read on the node itself");
    assert_eq!(run(&alone).expect("runs"), json!("écho: x"), "the tool's result follows the node");
}

/// **A node that cannot be awaited where it is read is refused by its name**: one with two wired inputs (a launch
/// takes one message), one that does not exist.
#[test]
fn a_node_that_cannot_be_declared_async_is_refused_by_its_name() {
    let e = sheet("%% async_nodes: c\n", TWO.replace("    l[\"ListenNode(mode='all', timeout_s=20)\"]\n", "").replace("    a -->|run:channels| l\n    b -->|run:channels| l\n", "    c[\"Pair\"]\n    a -->|run:a| c\n    b -->|run:b| c\n").as_str(), "c.pair").err().expect("two inputs");
    assert!(e.contains("%% async_nodes") && e.contains("c") && e.contains("inputs"), "{e}");
    let e = sheet("%% async_nodes: nowhere\n", "    m[\"ValueNode(type='Any', value='x')\"]\n", "m.value").err().expect("no such node");
    assert!(e.contains("nowhere"), "{e}");
}

/// **`%% async:` says the whole tool, `%% async_nodes:` the nodes**: one directive meaning both would be a trap (the
/// day a node is named `true`); `%% async: e` is refused, proposing `async_nodes`.
#[test]
fn a_tools_async_directive_given_a_node_is_refused_proposing_async_nodes() {
    let e = sheet("%% async: e\n", "    m[\"ValueNode(type='Any', value='x')\"]\n    e[\"Echo\"]\n    m -->|value:message| e\n", "e.answer").err().expect("a node's name under async");
    assert!(e.contains("%% async: e") && e.contains("async_nodes"), "{e}");
}

/// The graph of a detached quick launch and a detached held one, joined by `ListenNode(<listen>)`.
fn quick_and_held(listen: &str) -> String {
    format!("    m[\"ValueNode(type='Any', value='bonjour')\"]\n    a[\"SpawnNode(node_type='Echo')\"]\n    h[\"SpawnNode(node_type='Echo', arguments={{\"hold\": true}})\"]\n    l[\"ListenNode({listen})\"]\n    m -->|value:message| a\n    m -->|value:message| h\n    a -->|run:channels| l\n    h -->|run:channels| l\n")
}

/// Waits until `runs` has no living launch, at most 5 s; whether it got there.
fn none_alive(runs: &Registry) -> bool {
    let t0 = Instant::now();
    while !runs.alive().is_empty() && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(20));
    }
    runs.alive().is_empty()
}

/// **`any` cancels its losers**, even detached ones, and says so — unless `keep_rest`: a first end that leaves the
/// others running wastes what they hold.
#[test]
fn in_mode_any_the_losers_are_cancelled_unless_kept() {
    let runs = Arc::new(Registry::new());
    let errors = run_with(&tool(&quick_and_held("mode='any', timeout_s=20"), "l.errors").expect("binds"), runs.clone()).expect("runs");
    assert!(errors.as_array().is_some_and(|e| e.iter().any(|e| e["channel"] == "h" && e["kind"] == "cancelled")), "the loser said cancelled: {errors}");
    assert!(none_alive(&runs), "no loser left running: {:?}", runs.alive().iter().map(|a| a.handle.clone()).collect::<Vec<_>>());
    let kept = Arc::new(Registry::new());
    let errors = run_with(&tool(&quick_and_held("mode='any', timeout_s=20, keep_rest=true"), "l.errors").expect("binds"), kept.clone()).expect("runs");
    assert_eq!(errors, json!([]), "kept, the loser is no error");
    assert_eq!(kept.alive().len(), 1, "kept running");
    kept.cancel_all();
}

/// **Past the delay of `all`, what has not ended is cancelled** and said `timeout`, unless `keep_rest`.
#[test]
fn in_mode_all_past_the_delay_what_has_not_ended_is_cancelled() {
    let runs = Arc::new(Registry::new());
    let held = "    m[\"ValueNode(type='Any', value='x')\"]\n    h[\"SpawnNode(node_type='Echo', arguments={\"hold\": true})\"]\n    l[\"ListenNode(mode='all', timeout_s=1)\"]\n    m -->|value:message| h\n    h -->|run:channels| l\n";
    let errors = run_with(&tool(held, "l.errors").expect("binds"), runs.clone()).expect("runs");
    assert_eq!((errors[0]["channel"].clone(), errors[0]["kind"].clone()), (json!("h"), json!("timeout")), "{errors}");
    assert!(none_alive(&runs), "nothing left running past the delay: {:?}", runs.alive().iter().map(|a| a.handle.clone()).collect::<Vec<_>>());
}

/// **A handle is not given again while its end is kept**: a second launch of the same node, after the first has
/// ended, has a handle of its own — a waiting node would otherwise read the first one's end as the second's.
#[test]
fn a_handle_is_not_given_again_while_its_end_is_kept() {
    let runs = Arc::new(Registry::new());
    let launch = "    m[\"ValueNode(type='Any', value='un')\"]\n    a[\"SpawnNode(node_type='Echo')\"]\n    m -->|value:message| a\n";
    let first = run_with(&tool(launch, "a.run").expect("binds"), runs.clone()).expect("runs");
    let h1 = first["handle"].as_str().unwrap().to_string();
    let t0 = Instant::now();
    while runs.end_of(&h1).is_none() && t0.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(10));
    }
    let second = run_with(&tool(launch, "a.run").expect("binds"), runs.clone()).expect("runs");
    assert_ne!(second["handle"].as_str().unwrap(), h1, "the first one's end is kept under {h1}");
}

/// **A waiting node sees a handle living or ended, never neither** (2 December 2026, the pusher's mixed witness:
/// `ListenNode` said `#q` « lost » when its answer came between its two reads — the end not kept yet, then the entry no
/// longer living). A thread opens and answers questions as fast as it can; a reader looks at each one until it ends:
/// it never finds it unknown.
#[test]
fn a_waiting_node_sees_a_handle_living_or_ended_never_neither() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let registry = Arc::new(Registry::new());
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    let closer = {
        let (registry, stop) = (registry.clone(), stop.clone());
        std::thread::spawn(move || {
            let mut n = 0u64;
            while !stop.load(Ordering::Relaxed) && n < 20_000 {
                let h = registry.open_question(&format!("q{n}"), Some("run".into()), "?");
                let _ = tx.send(h.clone());
                registry.answer(&h, json!(n)).expect("answered");
                n += 1;
            }
        })
    };
    let mut unknown = Vec::new();
    for h in rx.iter() {
        loop {
            match super::seen(&registry, &h) {
                super::Seen::Ended(_) => break,
                super::Seen::Living => continue,
                super::Seen::Unknown => {
                    unknown.push(h.clone());
                    break;
                }
            }
        }
        if unknown.len() >= 3 {
            stop.store(true, Ordering::Relaxed);
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    closer.join().unwrap();
    assert!(unknown.is_empty(), "handles seen neither living nor ended: {unknown:?}");
}
