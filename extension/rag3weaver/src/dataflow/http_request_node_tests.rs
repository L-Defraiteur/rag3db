use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::{check_destination, HttpRequest, HttpResponse, HttpTransport, HTTP_TRANSPORT_SERVICE};
use crate::agent::ToolBox;
use crate::dataflow::node_registry::{DryRun, NodeRegistry};

/// A recorded host: an answer per URL, and every request it was asked.
struct Fake {
    answers: Vec<(String, Value)>,
    asked: Mutex<Vec<HttpRequest>>,
}

impl HttpTransport for Fake {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        self.asked.lock().unwrap().push(request.clone());
        self.answers
            .iter()
            .find(|(url, _)| *url == request.url)
            .map(|(_, body)| HttpResponse { status: 200, body: body.clone() })
            .ok_or_else(|| format!("the fake has no answer for {}", request.url))
    }
}

fn template(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/connectors").join(path)).unwrap()
}

fn registry() -> NodeRegistry {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    r
}

#[test]
fn a_toy_connector_lists_through_the_generic_node_without_any_rust_of_its_own() {
    let card: Value = serde_json::from_str(&template("toy-host/connector.json")).unwrap();
    let nodes = registry();
    let tool = crate::dataflow::GraphTool::from_mermaid(&template("toy-host/operations/list_items.mmd")).and_then(|t| t.bind(&nodes)).unwrap();
    let mut tools = crate::dataflow::GraphToolRegistry::new();
    tools.register(tool).unwrap();
    let base = "https://api.toy-host.example/v1/projects/a%20b%2Fc/items";
    let fake = Arc::new(Fake {
        answers: vec![
            (base.into(), json!({"items": [{"id": "1"}, {"id": "2"}], "next": "p2"})),
            (format!("{base}?cursor=p2"), json!({"items": [{"id": "3"}], "next": ""})),
        ],
        asked: Mutex::new(vec![]),
    });
    let mut services = crate::dataflow::ServiceRegistry::new();
    services.register::<Arc<dyn HttpTransport>>(HTTP_TRANSPORT_SERVICE, fake.clone());
    let toolbox = crate::agent::GraphToolBox::new(&tools, &nodes, Arc::new(services));
    let call = crate::llm::ToolCall::new("toy-1", "toy_list_items", json!({"project": "a b/c"}).to_string());
    let reply = toolbox.call(&call);
    for id in ["\"1\"", "\"2\"", "\"3\""] {
        assert!(reply.content.contains(id), "every page's items come back: {}", reply.content);
    }
    let asked: Vec<String> = fake.asked.lock().unwrap().iter().map(|r| r.url.clone()).collect();
    assert_eq!(asked, [base.to_string(), format!("{base}?cursor=p2")], "a value never adds a path segment");
    assert_eq!(card["hosts"], json!(["api.toy-host.example"]), "the card declares where its operations may go");
}

#[test]
fn a_local_or_unlisted_destination_is_refused_after_templating() {
    let hosts = vec!["api.toy-host.example".to_string(), "*.run.app".to_string()];
    for (url, said) in [
        ("http://api.toy-host.example/x", "https only"),
        ("https://localhost/x", "local or private"),
        ("https://127.0.0.1/x", "local or private"),
        ("https://10.1.2.3/x", "local or private"),
        ("https://[::1]/x", "local or private"),
        ("https://evil.example/x", "not among the declared hosts"),
        ("https://run.app/x", "not among the declared hosts"),
        ("https://evilrun.app/x", "not among the declared hosts"),
        ("https://user:pw@api.toy-host.example/x", "credentials"),
    ] {
        let e = check_destination(url, &hosts, &[]).expect_err(url);
        assert!(e.contains(said), "{url}: « {said} » expected: {e}");
    }
    check_destination("https://shop-api-x7.a.run.app/x", &hosts, &[]).expect("a declared suffix");
    let e = check_destination("https://shop.a.run.app/x", &hosts, &["shop.a.run.app".into()]).unwrap_err();
    assert!(e.contains("network policy"), "the person can always narrow: {e}");
    // A value of vars cannot move the request to another host: it is encoded inside its segment.
    let nodes = registry();
    let mut node = nodes
        .create("HttpRequestNode", "get", &json!({"url": "https://api.toy-host.example/{p}", "hosts": ["api.toy-host.example"], "vars": {"p": "@evil.example/x"}}))
        .unwrap();
    let fake = Arc::new(Fake { answers: vec![], asked: Mutex::new(vec![]) });
    let mut services = crate::dataflow::ServiceRegistry::new();
    services.register::<Arc<dyn HttpTransport>>(HTTP_TRANSPORT_SERVICE, fake.clone());
    let _ = node.execute(&mut crate::dataflow::node::NodeContext::with_services(Arc::new(services)));
    let asked = fake.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert!(asked[0].url.starts_with("https://api.toy-host.example/%40evil.example%2Fx"), "{}", asked[0].url);
}

#[test]
fn a_read_is_not_played_dry_and_nothing_reaches_the_network_without_a_transport() {
    let nodes = registry();
    let config = json!({"method": "GET", "url": "https://api.toy-host.example/v1", "hosts": ["api.toy-host.example"]});
    assert_eq!(nodes.dry_run("HttpRequestNode", &config), Some(DryRun::Effect("network")));
    let mut node = nodes.create("HttpRequestNode", "get", &config).unwrap();
    let e = node.execute(&mut crate::dataflow::node::NodeContext::new()).unwrap_err();
    assert!(e.contains("no network transport"), "{e}");
}

#[test]
fn a_secret_handle_in_its_configuration_or_an_unknown_method_is_refused() {
    let nodes = registry();
    let e = nodes
        .create("HttpRequestNode", "get", &json!({"url": "https://api.toy-host.example/v1", "hosts": ["api.toy-host.example"], "headers": {"Authorization": "Bearer secret://env/TOKEN"}}))
        .err()
        .unwrap();
    assert!(e.contains("AuthNode"), "{e}");
    let e = nodes.create("HttpRequestNode", "get", &json!({"method": "TRACE", "url": "https://api.toy-host.example/v1", "hosts": ["api.toy-host.example"]})).err().unwrap();
    assert!(e.contains("TRACE is not one of"), "{e}");
}

#[test]
fn the_network_capability_opens_the_node_to_a_tool_and_nothing_else_does() {
    use crate::backend_code::{allowed_nodes, capacite_pour, ToolPolicy};
    assert!(!allowed_nodes(&ToolPolicy::default()).contains(&"HttpRequestNode"));
    let all_but = ToolPolicy { read_files: true, write_files: true, run_commands: true, call_models: true, attach_worktrees: true, declare_tables: true, ..ToolPolicy::default() };
    assert!(!allowed_nodes(&all_but).contains(&"HttpRequestNode"), "no other capability opens it");
    assert!(allowed_nodes(&ToolPolicy { network: true, ..ToolPolicy::default() }).contains(&"HttpRequestNode"));
    assert_eq!(capacite_pour("HttpRequestNode"), Some("network"));
}

fn run(config: Value, answers: Vec<(String, Value)>) -> (Result<std::collections::HashMap<String, crate::dataflow::port::PortValue>, String>, Vec<HttpRequest>) {
    let fake = Arc::new(Fake { answers, asked: Mutex::new(vec![]) });
    let mut services = crate::dataflow::ServiceRegistry::new();
    services.register::<Arc<dyn HttpTransport>>(HTTP_TRANSPORT_SERVICE, fake.clone());
    let mut node = registry().create("HttpRequestNode", "call", &config).unwrap();
    let mut ctx = crate::dataflow::node::NodeContext::with_services(Arc::new(services));
    let done = node.execute(&mut ctx).map(|_| ctx.drain_outputs());
    let asked = fake.asked.lock().unwrap().clone();
    (done, asked)
}

/// **A form body** (5 December 2026, Stripe writes only forms): objects nest with brackets, lists of values repeat
/// `key[]`, booleans and numbers as their text; no JSON body is sent beside it.
#[test]
fn a_form_body_nests_objects_and_lists_with_brackets() {
    let url = "https://api.toy-host.example/v1/prices";
    let (done, asked) = run(
        json!({"method": "POST", "url": url, "hosts": ["api.toy-host.example"], "body_encoding": "form",
               "body": {"product": "prod_1", "unit_amount": 2000, "currency": "eur", "recurring": {"interval": "month"},
                        "enabled_events": ["a", "b"], "metadata": {"k": "v"}, "active": false}}),
        vec![(url.into(), json!({"id": "price_2"}))],
    );
    done.expect("answered");
    let mut form = asked[0].form.clone();
    form.sort();
    let expected: Vec<(String, String)> = [
        ("active", "false"), ("currency", "eur"), ("enabled_events[]", "a"), ("enabled_events[]", "b"),
        ("metadata[k]", "v"), ("product", "prod_1"), ("recurring[interval]", "month"), ("unit_amount", "2000"),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    assert_eq!(form, expected);
    assert_eq!(asked[0].body, None, "a form is not sent as JSON too");
    let e = registry().create("HttpRequestNode", "call", &json!({"url": url, "hosts": ["api.toy-host.example"], "body_encoding": "xml"})).err().unwrap();
    assert!(e.contains("xml"), "an unknown encoding is refused: {e}");
}

/// **A list that resumes after its last item** (Stripe's `has_more` and `starting_after`): the cursor is the last
/// item's id, asked again while the response says there is more.
#[test]
fn a_list_follows_the_last_items_id_while_there_is_more() {
    let url = "https://api.toy-host.example/v1/prices?limit=2";
    let (done, asked) = run(
        json!({"url": url, "hosts": ["api.toy-host.example"], "items": "/data",
               "pagination": {"param": "starting_after", "after_last": "/id", "more": "/has_more"}}),
        vec![
            (url.into(), json!({"data": [{"id": "p1"}, {"id": "p2"}], "has_more": true})),
            (format!("{url}&starting_after=p2"), json!({"data": [{"id": "p3"}], "has_more": false})),
        ],
    );
    let out = done.expect("every page");
    assert_eq!(out["items"].downcast::<Value>().unwrap(), &json!([{"id": "p1"}, {"id": "p2"}, {"id": "p3"}]));
    assert_eq!(asked.len(), 2);
}
