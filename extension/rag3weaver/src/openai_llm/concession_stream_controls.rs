//! Offline read_sse -> real native BackendTools/write validation. No client or network.
use super::*;
use crate::agent::ToolBox;
use crate::llm::{FinishReason, StringSink};
use serde_json::json;

const PARTIAL: &str =
    include_str!("../../tests/fixtures/concession-stream/partial-write-699c0be587.txt");

fn assembled(arguments: &str, reason: &str) -> (Finish, crate::llm::Usage) {
    // One Unicode scalar per delta splits JSON escapes between packets. The actual byte reader
    // has capacity one, also splitting UTF-8 transport bytes before read_line reconstructs the frame.
    let mut body = String::new();
    for (i, c) in arguments.chars().enumerate() {
        let mut call = json!({"index":0,"function":{"arguments":c.to_string()}});
        if i == 0 {
            call["id"] = json!("offline-write");
            call["function"]["name"] = json!("write");
            call["index"] = json!(1);
        }
        if i == 1 {
            call["id"] = json!("offline-write");
        } // Same ID survives Vertex index reassignment.
        body.push_str(&format!(
            "data: {}\n\n",
            json!({"choices":[{"index":0,"delta":{"tool_calls":[call]},"finish_reason":null}]})
        ));
    }
    body.push_str(&format!(
        "data: {}\n\n",
        json!({"choices":[{"index":0,"delta":{},"finish_reason":reason}]})
    ));
    body.push_str(&format!("data: {}\n\n",json!({"choices":[],"usage":{"prompt_tokens":8,"completion_tokens":if reason=="length" {8192} else {32}}})));
    body.push_str("data: [DONE]\n\n");
    let mut reader = std::io::BufReader::with_capacity(1, body.as_bytes());
    let mut sink = StringSink::default();
    let (finish, usage) = read_sse(
        &mut reader,
        &GenOptions {
            max_tokens: 8192,
            ..Default::default()
        },
        &mut sink,
    )
    .unwrap();
    assert!(sink.text.is_empty());
    assert_eq!(finish.tool_calls.len(), 1);
    assert_eq!(finish.tool_calls[0].id, "offline-write");
    assert_eq!(finish.tool_calls[0].name, "write");
    assert_eq!(
        finish.tool_calls[0].arguments.as_bytes(),
        arguments.as_bytes()
    );
    (finish, usage)
}
struct Rig {
    host: std::sync::Arc<crate::daemon_host::DaemonHost>,
    id: String,
}
impl Rig {
    fn call(&self, call: &crate::llm::ToolCall) -> crate::llm::Turn {
        self.host
            .with_backend_id(&self.id, |backend| {
                crate::backend_tools::BackendTools { backend }.call(call)
            })
            .unwrap()
    }
}
impl Drop for Rig {
    fn drop(&mut self) {
        self.host.shutdown();
    }
}
fn backend(root: &std::path::Path) -> Rig {
    let workspace = root.join("workspace");
    std::fs::create_dir_all(&workspace).unwrap();
    let graph =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/atelier_write.mmd");
    let manifest = json!({"version":1,"name":"offline-stream","kind":"code","database":"private.rag3db",
        "embeddings":{"model":"toy","dimensions":8},"entities":{},
        "workspace":{"source":"working_tree","root":workspace,"index":"code","commands":"approval"},
        "tools":{"write":{"graph":graph,"policy":{"write_files":true}}}});
    let path = root.join("backend.json");
    std::fs::write(&path, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    let host = std::sync::Arc::new(
        crate::daemon_host::DaemonHost::new()
            .with_racines_de_code(crate::code_tree::Roots {
                config: root.join("config"),
                data: root.join("data"),
            })
            .with_background(std::sync::Arc::new(
                crate::dataflow::background::Registry::new(),
            ))
            .with_runs_root(root.join("runs"))
            .closes_with_its_witness(),
    );
    host.se_connaitre();
    let session = host.open_session("offline-stream-control", None, vec![], None);
    let opened = host.open(Some(&session), &path);
    assert_eq!(opened["ok"], true, "{opened}");
    let id = opened["result"]["id"].as_str().unwrap().to_string();
    Rig { host, id }
}
#[test]
fn a_complete_fragmented_write_reaches_the_real_file_node() {
    let d = tempfile::tempdir().unwrap();
    let backend = backend(d.path());
    let wanted = "print(\"été\")\n# \\ literal slash\n";
    let args = json!({"path":"control.py","text":wanted}).to_string();
    let (finish, usage) = assembled(&args, "tool_calls");
    assert_eq!(finish.reason, FinishReason::ToolCall);
    assert_eq!(usage.provider_finish, Some("tool_calls"));
    let result = backend.call(&finish.tool_calls[0]);
    eprintln!(
        "[offline-stream-complete] {}",
        json!({"finish":format!("{:?}",finish.reason),"arguments_bytes":args.len(),"result":result.content})
    );
    assert_eq!(
        std::fs::read_to_string(d.path().join("workspace/control.py")).unwrap(),
        wanted,
        "the real file effect, never Python execution"
    );
}
#[test]
fn an_incomplete_length_write_keeps_its_bytes_and_is_refused_before_mutation() {
    use sha2::Digest;
    assert_eq!(
        format!("{:x}", sha2::Sha256::digest(PARTIAL.as_bytes())),
        "7fb0eff46e1ef0d5c1057f9eec5605e4f2c2d6b5adc13133a3b80c8751feadc9"
    );
    let d = tempfile::tempdir().unwrap();
    let backend = backend(d.path());
    let (finish, usage) = assembled(PARTIAL, "length");
    assert_eq!(finish.reason, FinishReason::MaxTokens);
    assert_eq!(usage.provider_finish, Some("length"));
    assert_eq!(usage.completion_tokens, 8192);
    assert!(serde_json::from_str::<Value>(&finish.tool_calls[0].arguments).is_err());
    let result = backend.call(&finish.tool_calls[0]);
    let error: Value = serde_json::from_str(&result.content).unwrap();
    assert!(
        error["error"]
            .as_str()
            .unwrap()
            .contains("EOF while parsing a string"),
        "{error}"
    );
    assert!(!d
        .path()
        .join("workspace/catalogue/preparer_donnees.py")
        .exists());
    assert_eq!(
        std::fs::read_dir(d.path().join("workspace"))
            .unwrap()
            .count(),
        0,
        "invalid JSON cannot create a directory or partial file"
    );
    eprintln!(
        "[offline-stream-refused] {}",
        json!({"finish":format!("{:?}",finish.reason),"provider_finish":usage.provider_finish,"arguments_bytes":PARTIAL.len(),"result":error,"file_exists":false,"physical_cancellation_tested":false})
    );
}

#[test]
fn a_complete_call_with_length_is_still_valid_for_tool_validation() {
    let d = tempfile::tempdir().unwrap();
    let backend = backend(d.path());
    let wanted = "# Complete arguments before the output limit; never execute this file.\n";
    let args = json!({"path":"length-control.py","text":wanted}).to_string();
    let (finish, usage) = assembled(&args, "length");
    assert_eq!(finish.reason, FinishReason::MaxTokens);
    assert_eq!(usage.provider_finish, Some("length"));
    assert!(serde_json::from_str::<Value>(&finish.tool_calls[0].arguments).is_ok());
    let result = backend.call(&finish.tool_calls[0]);
    assert_eq!(
        std::fs::read_to_string(d.path().join("workspace/length-control.py")).unwrap(),
        wanted
    );
    eprintln!(
        "[offline-stream-complete-length] {}",
        json!({"finish":format!("{:?}",finish.reason),"arguments_complete":true,"written":true,"result":result.content})
    );
}
