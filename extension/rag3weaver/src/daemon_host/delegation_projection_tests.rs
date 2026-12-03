//! Scope and identity of native run actions, independent of browser timing.
use super::*;
fn project(events: &[Value]) -> Value {
    compose_with_runs(
        &crate::daemon_host::thread_progress::table(),
        &[],
        &[],
        "conversation",
        "A",
        events,
    )
}
fn root(run: &str, task: &str) -> Value {
    json!({"kind":"RunStarted","run":run,"name":"parent","step":{"task":task,"number":1}})
}
fn child(run: &str, parent: &str, actor: &str) -> Value {
    json!({"kind":"RunStarted","run":run,"name":actor,"parent":parent})
}
fn call(run: &str, path: &str) -> Value {
    json!({"kind":"ToolCallStarted","run":run,"agent":"untrusted label ignored","call_id":"same","tool":"read_file","arguments":json!({"path":path}).to_string(),"observed_at_ms":3})
}
#[test]
fn a_live_action_belongs_to_its_task_not_to_every_task_of_the_backend() {
    let events = vec![
        call("child-B", "secret-B"),
        child("child-B", "root-B", "other"),
        root("root-B", "B"),
        call("child-A", "source-A"),
        child("child-A", "graph-A", "analyste"),
        child("graph-A", "root-A", "graph"),
        root("root-A", "A"),
        child("cycle-1", "cycle-2", "cycle"),
        child("cycle-2", "cycle-1", "cycle"),
        call("cycle-1", "unowned"),
    ];
    let out = project(&events);
    let items = out["items"].as_array().unwrap();
    assert_eq!(
        items.len(),
        1,
        "scope follows trusted StepRef and execution parents regardless of arrival order: {out}"
    );
    assert_eq!(items[0]["actor"], "analyste");
    assert_eq!(items[0]["target"], "source-A");
    assert!(!out.to_string().contains("secret-B"));
    assert!(!out.to_string().contains("unowned"));
}
#[test]
fn identical_provider_call_ids_in_different_runs_remain_two_actions() {
    let mut events = vec![
        root("r", "A"),
        child("c1", "r", "analyste"),
        child("c2", "r", "relecteur"),
        call("c1", "one"),
        call("c2", "two"),
    ];
    events.push(call("c1", "one"));
    events.push(json!({"kind":"ToolCallFinished","run":"c2","call_id":"same","ok":false,"ms":4,"result_excerpt":"refused"}));
    let out = project(&events);
    let items = out["items"].as_array().unwrap();
    assert_eq!(
        items.len(),
        2,
        "duplicate observations deduplicated, distinct runs preserved"
    );
    assert_ne!(items[0]["id"], items[1]["id"]);
    assert_eq!(
        items.iter().find(|i| i["run"] == "c1").unwrap()["outcome"],
        "running"
    );
    assert_eq!(
        items.iter().find(|i| i["run"] == "c2").unwrap()["outcome"],
        "error"
    );
}
#[test]
fn bounded_activity_says_that_it_omitted_older_calls() {
    let mut events = vec![root("r", "A"), child("c", "r", "analyste")];
    for i in 0..513 {
        let mut e = call("c", "p");
        e["call_id"] = json!(i.to_string());
        e["observed_at_ms"] = json!(i);
        events.push(e);
    }
    let out = project(&events);
    assert_eq!(out["items"].as_array().unwrap().len(), 512);
    assert_eq!(out["activity_limited"], true);
}
