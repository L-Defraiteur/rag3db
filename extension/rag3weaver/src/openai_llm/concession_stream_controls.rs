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
fn backend(root: &std::path::Path) -> crate::backend::Backend {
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
    crate::backend::PreparedBackend::load(&path)
        .unwrap()
        .open(
            Box::new(crate::Rag3dbConnection::in_memory().unwrap()),
            None,
        )
        .unwrap()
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
    let result =
        crate::backend_tools::BackendTools { backend: &backend }.call(&finish.tool_calls[0]);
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
    let result =
        crate::backend_tools::BackendTools { backend: &backend }.call(&finish.tool_calls[0]);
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
