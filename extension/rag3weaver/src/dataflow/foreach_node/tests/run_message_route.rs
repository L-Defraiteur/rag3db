use super::*;
use crate::dataflow::graph_tool::{execute_definition, NodeTypePolicy};
use crate::events::{inbox_topic, Event, EventBus};

#[test]
fn the_route_template_delivers_only_to_the_declared_run() {
    let source = crate::builtin_templates::get("patterns/run_messages/drain.mmd")
        .expect("shipped message route");
    let source = std::str::from_utf8(source).unwrap();
    let nested = RegistreDesSousGraphes::default();
    let mut reg = NodeRegistry::new();
    register_builtins(&mut reg);
    reg.register(Box::new(ForEachNodeFactory {
        registre: nested.clone(),
    }));
    let reg = Arc::new(reg);
    nested.poser(&reg);
    let bus = Arc::new(EventBus::new(64));
    let mut services = ServiceRegistry::new();
    services.register("events", bus.clone());
    services.register("event_bus", bus.clone());
    let services = Arc::new(services);
    let mut first = bus.subscribe(&inbox_topic("reviewer"));
    let mut next = bus.subscribe(&inbox_topic("editor"));
    let mut unrelated = bus.subscribe(&inbox_topic("unrelated"));
    let load = |template: &str| {
        let mut graph = GraphTool::from_mermaid(template).unwrap();
        resoudre_les_sous_graphes(&mut graph, &|p| Err(format!("undeclared file: {p}")), &reg)
            .unwrap();
        graph.bind(&reg).unwrap()
    };
    let run = |template: &str| {
        let graph = load(template);
        let args = graph.instantiate(&json!({})).unwrap();
        let result = execute_definition(
            &args,
            &reg,
            services.clone(),
            &NodeTypePolicy::only(["EventSourceNode", "ForEachNode", "SendMessageNode"]),
            graph.result(),
        )
        .unwrap();
        serde_json::from_str::<Value>(&result).unwrap()["ok"]
            .as_u64()
            .unwrap()
    };
    let publish = |text: &str| {
        bus.emit_on(
            "handoff.requests",
            Event::Message {
                run: "author".into(),
                from: "author".into(),
                to: "unrelated".into(),
                content: text.into(),
                conversation: "".into(),
            },
        );
    };
    let body = |event: Event| {
        if let Event::Message { content, .. } = event {
            content
        } else {
            panic!("expected a message")
        }
    };
    assert_eq!(run(source), 0); // opens the source's cursor
    publish("ticket 42");
    publish("line 1\nline 2");
    assert_eq!(run(source), 2);
    assert_eq!(body(first.try_recv().unwrap()), "ticket 42");
    assert_eq!(body(first.try_recv().unwrap()), "line 1\nline 2");
    assert!(next.try_recv().is_err());
    let edited = source.replace("recipient='reviewer'", "recipient='editor'");
    assert_ne!(edited, source);
    let reactor =
        crate::dataflow::reactor::Reactor::new(bus.shared(), reg.clone(), services.clone())
            .watch_bound(
                load(&edited),
                json!({}),
                NodeTypePolicy::only(["EventSourceNode", "ForEachNode", "SendMessageNode"]),
            )
            .unwrap()
            .spawn();
    publish("ready for review");
    assert!(reactor.wait_runs(1, std::time::Duration::from_secs(5)));
    assert!(reactor.errors().is_empty(), "{:?}", reactor.errors());
    reactor.stop();
    assert_eq!(body(next.try_recv().unwrap()), "ready for review");
    assert_eq!(run(&edited), 0);
    assert!(first.try_recv().is_err() && next.try_recv().is_err() && unrelated.try_recv().is_err());
}
