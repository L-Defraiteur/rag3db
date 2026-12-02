//! The witnesses of the opening said (2 December 2026, ticket
//! 2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes).

use super::*;
use std::path::PathBuf;

/// The code template, on a one-file workspace, its database in `d`; no embedding service (an address where nothing
/// listens), and `warn_after_ms` declared.
fn code_backend(d: &Path, warn_after_ms: u64) -> PathBuf {
    crate::code_tree::copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &d.join("templates"), false).unwrap();
    std::fs::create_dir_all(d.join("ws")).unwrap();
    std::fs::write(d.join("ws/a.rs"), "pub fn a() -> u32 {\n    1\n}\n").unwrap();
    let p = d.join("templates/backends/code/backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&p).unwrap()).unwrap();
    m["database"] = json!(d.join("code.rag3db"));
    m["workspace"]["root"] = json!(d.join("ws"));
    m["vector_extension"] = json!(crate::backend::vector_extension_of_this_process().unwrap().display().to_string());
    m["embeddings"]["address"] = json!("127.0.0.1:1");
    m["opening"] = json!({"warn_after_ms": warn_after_ms});
    std::fs::write(&p, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    p
}

/// **An opening says its steps and their durations; past the declared threshold, it says it was slow.** The host keeps
/// the report of the last opening (its journal says the same lines): the engine's base, the embedder, the catalogue and
/// its indexes, the reactions, each with its milliseconds, and the total. A threshold of 0 ms: the alert names the
/// longest step. A threshold of an hour: no alert.
#[test]
fn an_opening_says_its_steps_and_a_slow_one_says_so() {
    for (warn, alerted) in [(0u64, true), (3_600_000, false)] {
        let d = tempfile::tempdir().unwrap();
        let m = code_backend(d.path(), warn);
        let host = DaemonHost::new();
        let s = host.open_session("ouverture", None, vec!["dev".into()], None);
        assert_eq!(host.open(Some(&s), &m)["ok"], true);
        let report = host.last_opening(&m).expect("the host keeps the report of the opening");
        let names: Vec<&str> = report.steps.iter().map(|(n, _)| n.as_str()).collect();
        for step in ["base", "embarqueur", "catalogue", "réactions"] {
            assert!(names.iter().any(|n| n.contains(step)), "the step « {step} » is said : {names:?}");
        }
        assert!(report.total_ms >= report.steps.iter().map(|(_, ms)| *ms).max().unwrap_or(0), "{report:?}");
        assert_eq!(report.alert.is_some(), alerted, "threshold {warn} ms : {report:?}");
        if let Some(alert) = &report.alert {
            assert!(alert.contains("LENTE") && alert.contains("étape la plus longue"), "{alert}");
        }
        host.shutdown();
    }
}
