//! **A `view` that designates nothing in the folder is ignored, said, never an error** (the measure of DeepSeek V4.1
//! Flash on 29 Nov 2026: the model filled `view` by itself, in five forms, on a folder without such views; each read
//! was refused « couche inconnue », and twice the same error closed the step, every step). An unknown layer, or a form
//! that reads as none, leaves the tool reading the folder's current view; its answer says the view asked and why it
//! was ignored. By the backend's tool, as the teammate calls it. A module of its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_view_that_designates_nothing_is_ignored_and_said() {
    let d = tempfile::tempdir().unwrap();
    let (depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        Ok(Arc::new(CallbackLlm::new("faux-equipier", 8192, |turns, opts, sink| answer(turns, opts, sink, "", calls(&[])))))
    });
    let host = hote(d.path(), model);
    let h = host.hosted(&manifeste).unwrap();
    let depot = depot.canonicalize().unwrap();
    for view in [json!({ "layer": "ui" }), json!({ "layer": "master" }), json!({ "layer": "" }), json!({ "worktree": depot.display().to_string() })] {
        let r = host.with_backend(&h, |b| b.call("read_file", json!({ "path": "src/lib.rs", "view": view.clone() }))).unwrap();
        let v = r.unwrap_or_else(|e| panic!("`view` {view} designates nothing here: the read is not refused: {e}"));
        let text = v["result"].to_string();
        assert!(text.contains("bonjour"), "the file is read in the folder's current view, {view}: {v}");
        assert_eq!(v["view"]["ignored"]["asked"], view, "the answer says the view asked: {}", v["view"]);
        assert!(v["view"]["ignored"]["why"].as_str().is_some_and(|w| !w.is_empty()), "and why it was ignored, {view}: {}", v["view"]);
    }
}
