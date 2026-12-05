use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::{Credential, CredentialSource, EnvCredentialSource, CREDENTIAL_SOURCE_SERVICE};
use crate::agent::ToolBox;
use crate::dataflow::http_request_node::{HttpRequest, HttpResponse, HttpTransport, HTTP_TRANSPORT_SERVICE};
use crate::dataflow::node::NodeContext;
use crate::dataflow::node_registry::{DryRun, NodeRegistry};

const TOKEN: &str = "fake-toy-token-0123456789abcdef";

/// Handles to values, for the witnesses: the host's source without touching its environment.
struct Map(HashMap<&'static str, &'static str>);
impl CredentialSource for Map {
    fn resolve(&self, handle: &str) -> Result<String, String> {
        self.0.get(handle).map(|v| v.to_string()).ok_or_else(|| format!("{handle}: unknown"))
    }
}

/// A recorded host that answers every request, or fails with a message that repeats what it was sent.
struct Fake {
    fail: bool,
    asked: Mutex<Vec<HttpRequest>>,
}
impl HttpTransport for Fake {
    fn send(&self, request: &HttpRequest) -> Result<HttpResponse, String> {
        self.asked.lock().unwrap().push(request.clone());
        if self.fail {
            return Err(format!("connection reset while sending {:?}", request.headers));
        }
        Ok(HttpResponse { status: 200, body: json!({"user": "u1"}) })
    }
}

fn registry() -> NodeRegistry {
    let mut r = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut r);
    r
}

fn services(fake: &Arc<Fake>) -> crate::dataflow::ServiceRegistry {
    let mut s = crate::dataflow::ServiceRegistry::new();
    s.register::<Arc<dyn HttpTransport>>(HTTP_TRANSPORT_SERVICE, fake.clone());
    s.register::<Arc<dyn CredentialSource>>(
        CREDENTIAL_SOURCE_SERVICE,
        Arc::new(Map(HashMap::from([("secret://env/TOY_HOST_TOKEN", TOKEN), ("secret://env/TOY_PASSWORD", "pass")]))),
    );
    s
}

fn template(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/connectors").join(path)).unwrap()
}

/// The credential a declared AuthNode hands on, run alone.
fn credential(config: Value) -> Result<Credential, String> {
    let mut node = registry().create("AuthNode", "auth", &config)?;
    let mut s = crate::dataflow::ServiceRegistry::new();
    s.register::<Arc<dyn CredentialSource>>(
        CREDENTIAL_SOURCE_SERVICE,
        Arc::new(Map(HashMap::from([("secret://env/TOY_HOST_TOKEN", TOKEN), ("secret://env/TOY_PASSWORD", "pass")]))),
    );
    let mut ctx = NodeContext::with_services(Arc::new(s));
    node.execute(&mut ctx)?;
    Ok(ctx.drain_outputs().get("credential").and_then(|v| v.downcast::<Credential>()).cloned().unwrap())
}

#[test]
fn a_bearer_token_reaches_the_request_and_never_the_output() {
    let nodes = registry();
    let tool = crate::dataflow::GraphTool::from_mermaid(&template("toy-host/operations/whoami.mmd")).and_then(|t| t.bind(&nodes)).unwrap();
    let mut tools = crate::dataflow::GraphToolRegistry::new();
    tools.register(tool).unwrap();
    let fake = Arc::new(Fake { fail: false, asked: Mutex::new(vec![]) });
    let toolbox = crate::agent::GraphToolBox::new(&tools, &nodes, Arc::new(services(&fake)));
    let reply = toolbox.call(&crate::llm::ToolCall::new("toy-2", "toy_whoami", json!({}).to_string()));
    assert!(reply.content.contains("u1"), "{}", reply.content);
    assert!(!reply.content.contains(TOKEN), "the token never comes back: {}", reply.content);
    let asked = fake.asked.lock().unwrap();
    assert!(asked[0].headers.contains(&("Authorization".to_string(), format!("Bearer {TOKEN}"))), "{:?}", asked[0].headers);
    let shown = format!("{:?}", credential(json!({"scheme": "bearer", "token": "secret://env/TOY_HOST_TOKEN"})).unwrap());
    assert!(!shown.contains(TOKEN) && shown.contains("••••"), "{shown}");
}

#[test]
fn an_unknown_scheme_or_a_credential_in_clear_is_refused() {
    let nodes = registry();
    let e = nodes.create("AuthNode", "auth", &json!({"scheme": "digest"})).err().unwrap();
    assert!(e.contains("digest is not one of none, bearer, api_key, basic, headers"), "{e}");
    let e = nodes.create("AuthNode", "auth", &json!({"scheme": "bearer", "token": TOKEN})).err().unwrap();
    assert!(e.contains("a secret:// handle") && !e.contains(TOKEN), "{e}");
}

#[test]
fn an_env_name_outside_the_hosts_list_is_refused() {
    std::env::set_var("RAG3WEAVER_K2_WITNESS_TOKEN", "fake-env-value-0123456789");
    let source = EnvCredentialSource::new(["RAG3WEAVER_K2_WITNESS_TOKEN".to_string()]);
    assert_eq!(source.resolve("secret://env/RAG3WEAVER_K2_WITNESS_TOKEN").unwrap(), "fake-env-value-0123456789");
    let e = source.resolve("secret://env/HOME").unwrap_err();
    assert!(e.contains("HOME is not among the names this host allows"), "{e}");
    let e = source.resolve("secret://vault/shop/prod/KEY").unwrap_err();
    assert!(e.contains("secret://env/<NAME> only"), "{e}");
}

#[test]
fn api_key_and_basic_are_laid_on_as_declared() {
    let c = credential(json!({"scheme": "basic", "basic": {"username": "user", "password": "secret://env/TOY_PASSWORD"}})).unwrap();
    assert_eq!(c.headers, [("Authorization".to_string(), "Basic dXNlcjpwYXNz".to_string())]);
    let c = credential(json!({"scheme": "api_key", "api_key": {"key": "secret://env/TOY_HOST_TOKEN", "in": "query", "name": "key"}})).unwrap();
    assert_eq!(c.query, [("key".to_string(), TOKEN.to_string())]);
    assert!(c.headers.is_empty());
    let c = credential(json!({"scheme": "api_key", "api_key": {"key": "secret://env/TOY_HOST_TOKEN", "name": "X-Api-Key"}})).unwrap();
    assert_eq!(c.headers, [("X-Api-Key".to_string(), TOKEN.to_string())]);
}

#[test]
fn an_error_never_repeats_the_credential() {
    let nodes = registry();
    let tool = crate::dataflow::GraphTool::from_mermaid(&template("toy-host/operations/whoami.mmd")).and_then(|t| t.bind(&nodes)).unwrap();
    let mut tools = crate::dataflow::GraphToolRegistry::new();
    tools.register(tool).unwrap();
    let fake = Arc::new(Fake { fail: true, asked: Mutex::new(vec![]) });
    let toolbox = crate::agent::GraphToolBox::new(&tools, &nodes, Arc::new(services(&fake)));
    let reply = toolbox.call(&crate::llm::ToolCall::new("toy-3", "toy_whoami", json!({}).to_string()));
    assert!(reply.content.contains("connection reset"), "{}", reply.content);
    assert!(!reply.content.contains(TOKEN), "the transport's error is masked: {}", reply.content);
}

#[test]
fn no_secret_is_resolved_without_a_source_nor_in_a_dry_run_and_only_network_opens_it() {
    let nodes = registry();
    let config = json!({"scheme": "bearer", "token": "secret://env/TOY_HOST_TOKEN"});
    assert_eq!(nodes.dry_run("AuthNode", &config), Some(DryRun::Effect("credential")));
    let mut node = nodes.create("AuthNode", "auth", &config).unwrap();
    let e = node.execute(&mut NodeContext::new()).unwrap_err();
    assert!(e.contains("no credential source"), "{e}");
    use crate::backend_code::{allowed_nodes, capacite_pour, ToolPolicy};
    assert!(!allowed_nodes(&ToolPolicy::default()).contains(&"AuthNode"));
    assert!(allowed_nodes(&ToolPolicy { network: true, ..ToolPolicy::default() }).contains(&"AuthNode"));
    assert_eq!(capacite_pour("AuthNode"), Some("network"));
}
