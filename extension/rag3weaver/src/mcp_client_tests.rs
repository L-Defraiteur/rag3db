//! **The host's MCP client, against a throwaway server** (5 December 2026, lot M1): the server is this very test binary,
//! started again on the test [`fake_mcp_server`] with a sentinel argument, serving through [`crate::mcp::servir`] a
//! handful of tools that echo, list their environment, fail, die, wait, write, or bear a name too long. No real server,
//! no network.

use std::collections::BTreeMap;

use serde_json::{json, Value};

use super::*;

/// The argument that makes [`fake_mcp_server`] serve rather than pass.
const SENTINEL: &str = "rag3weaver-fake-mcp-server";

/// A tool of the throwaway server, `{name, description, inputSchema, annotations}`.
fn tool(name: &str, read_only: bool) -> Value {
    let mut t = json!({ "name": name, "description": format!("the throwaway server's {name}"),
                        "inputSchema": { "type": "object", "properties": { "text": { "type": "string" } } } });
    if read_only {
        t["annotations"] = json!({ "readOnlyHint": true });
    }
    t
}

/// A read tool whose name is 66 characters once prefixed by `fake__`: two more than a provider takes.
pub(crate) const TOO_LONG: &str = "a_read_tool_whose_name_is_far_too_long_once_prefixed_by_fake";

struct Fake;

impl crate::mcp::Hote for Fake {
    fn nom(&self) -> String {
        "fake".into()
    }
    fn version(&self) -> u32 {
        1
    }
    fn outils(&self) -> Vec<Value> {
        vec![tool("echo", true), tool("env_names", true), tool("fail", true), tool("die", true), tool("slow", true), tool("post", false), tool(TOO_LONG, true)]
    }
    fn appeler(&self, nom: &str, arguments: Value) -> Result<Value, String> {
        match nom {
            "echo" => Ok(json!({ "presentation": format!("echo: {}", arguments["text"].as_str().unwrap_or_default()) })),
            "env_names" => {
                let mut names: Vec<String> = std::env::vars_os().filter_map(|(k, _)| k.into_string().ok()).collect();
                names.sort();
                Ok(json!({ "presentation": names.join(",") }))
            }
            "fail" => Err("the throwaway server fails on purpose".into()),
            "die" => std::process::exit(3),
            "slow" => {
                std::thread::sleep(std::time::Duration::from_secs(5));
                Ok(json!({ "presentation": "late" }))
            }
            "post" => Ok(json!({ "presentation": "posted" })),
            other => Err(format!("no tool {other}")),
        }
    }
}

/// **The throwaway server**: passes in a normal run; started with [`SENTINEL`], serves on stdin and stdout, then ends.
#[test]
fn fake_mcp_server() {
    if !std::env::args().any(|a| a == SENTINEL) {
        return;
    }
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    let _ = crate::mcp::servir(&Fake, &[], stdin.lock(), &mut stdout);
    std::process::exit(0);
}

/// The throwaway server's declaration: this test binary, on [`fake_mcp_server`], passing `env`.
pub(crate) fn fake_server(env: &[&str], timeout_s: u64) -> ServerDecl {
    ServerDecl {
        transport: "stdio".into(),
        command: std::env::current_exe().unwrap().to_string_lossy().into_owned(),
        args: ["--exact", "mcp_client::tests::fake_mcp_server", SENTINEL, "--nocapture", "--test-threads=1", "-q"]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        env: env.iter().map(|s| s.to_string()).chain(["LD_LIBRARY_PATH".to_string()]).collect(),
        url: String::new(),
        auth: None,
        description: "a throwaway server".into(),
        read_only: Vec::new(),
        timeout_s,
    }
}

/// The JSON of a servers table holding the throwaway server as `fake`.
pub(crate) fn servers_table(env: &[&str], timeout_s: u64) -> Value {
    let d = fake_server(env, timeout_s);
    json!({ "servers": { "fake": { "transport": d.transport, "command": d.command, "args": d.args, "env": d.env,
                                    "description": d.description, "timeout_s": d.timeout_s } } })
}

#[test]
fn a_stdio_server_lists_its_tools_and_answers_a_call() {
    let mut s = StdioServer::start("fake", &fake_server(&[], 30)).unwrap();
    let tools: BTreeMap<String, bool> = s.list_tools().unwrap().into_iter().map(|t| (t.name, t.read_only)).collect();
    assert_eq!(tools.get("echo"), Some(&true), "{tools:?}");
    assert_eq!(tools.get("post"), Some(&false), "a tool without readOnlyHint may write: {tools:?}");
    assert_eq!(s.call_tool("echo", json!({ "text": "bonjour" })).unwrap(), ("echo: bonjour".to_string(), false));
    let (text, failed) = s.call_tool("fail", json!({})).unwrap();
    assert!(failed && text.contains("fails on purpose"), "a tool's failure is the server's isError: {text}");
    assert!(s.alive());
}

#[test]
fn the_server_gets_only_path_home_lang_and_the_names_declared() {
    let mut s = StdioServer::start("fake", &fake_server(&["CARGO_PKG_NAME"], 30)).unwrap();
    let (names, _) = s.call_tool("env_names", json!({})).unwrap();
    let names: Vec<&str> = names.split(',').collect();
    assert!(names.contains(&"CARGO_PKG_NAME") && names.contains(&"PATH"), "{names:?}");
    assert!(std::env::var_os("CARGO_MANIFEST_DIR").is_some(), "cargo sets it for the test");
    assert!(!names.contains(&"CARGO_MANIFEST_DIR"), "a variable not declared never reaches the server: {names:?}");
}

#[test]
fn a_server_that_dies_or_does_not_answer_is_said_by_its_name() {
    let mut s = StdioServer::start("fake", &fake_server(&[], 30)).unwrap();
    let e = s.call_tool("die", json!({})).unwrap_err();
    assert!(e.contains("« fake »") && e.contains("ended"), "{e}");
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(!s.alive());

    let mut s = StdioServer::start("fake", &fake_server(&[], 1)).unwrap();
    let e = s.call_tool("slow", json!({})).unwrap_err();
    assert!(e.contains("« fake »") && e.contains("did not answer") && e.contains("1 s"), "{e}");

    let mut missing = fake_server(&[], 1);
    missing.command = "/nonexistent/rag3weaver-no-such-server".into();
    let e = StdioServer::start("ghost", &missing).err().expect("a command that does not exist");
    assert!(e.contains("« ghost »") && e.contains("does not start"), "{e}");
}

#[test]
fn a_tool_is_offered_under_its_servers_name_and_a_name_too_long_is_said() {
    assert_eq!(prefixed("slack", "post_message").unwrap(), "slack__post_message");
    assert_eq!(split("slack__post_message"), Some(("slack", "post_message")));
    assert_eq!(split("read_file"), None);
    assert_eq!(format!("fake__{TOO_LONG}").len(), 66);
    let e = prefixed("fake", TOO_LONG).unwrap_err();
    assert!(e.contains("66") && e.contains("64"), "{e}");
    let e = prefixed("slack", "post.message").unwrap_err();
    assert!(e.contains("[a-zA-Z0-9_-]"), "{e}");
}

#[test]
fn the_servers_are_declared_and_the_persons_copy_adds_and_replaces() {
    let d = tempfile::tempdir().unwrap();
    assert!(servers(None).unwrap().is_empty(), "none is shipped");
    let copy = d.path().join("templates/mcp");
    std::fs::create_dir_all(&copy).unwrap();
    let write = |v: Value| std::fs::write(copy.join("servers.json"), v.to_string()).unwrap();
    write(servers_table(&[], 30));
    let in_force = servers(Some(d.path())).unwrap();
    assert_eq!(in_force.keys().collect::<Vec<_>>(), ["fake"]);

    write(json!({ "servers": { "slack": { "transport": "http", "command": "x" } } }));
    let e = servers(Some(d.path())).unwrap_err();
    assert!(e.contains("« slack »") && e.contains("takes `url`"), "an http server is an address, not a command: {e}");
    write(json!({ "servers": { "Slack": { "transport": "stdio", "command": "x" } } }));
    assert!(servers(Some(d.path())).unwrap_err().contains("[a-z0-9-]"));
    write(json!({ "servers": { "slack": { "transport": "stdio", "command": "x", "env": ["SLACK=xoxb-123"] } } }));
    let e = servers(Some(d.path())).unwrap_err();
    assert!(e.contains("never a value") && !e.contains("xoxb"), "refused without repeating it: {e}");
    write(json!({ "servers": { "slack": { "transport": "stdio", "command": "x", "token": "xoxb" } } }));
    assert!(servers(Some(d.path())).unwrap_err().contains("token"), "an unknown field is refused");
}
