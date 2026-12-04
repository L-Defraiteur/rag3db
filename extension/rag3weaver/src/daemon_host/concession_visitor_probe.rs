//! Small collection controls and a short public-catalogue probe, never the full dealer build.
use super::*;

fn retain_before_cleanup(path:&Path,reason:&str,snapshot:impl FnOnce()->Value,cleanup:impl FnOnce()) {
    cleanup(); // red witness: the old ordering loses the live observation.
    let value=snapshot();
    let mut file=std::fs::File::create(path).unwrap();
    use std::io::Write;
    file.write_all(serde_json::to_string_pretty(&json!({"reason":reason,"observation":value})).unwrap().as_bytes()).unwrap();
    file.sync_all().unwrap();
}

#[test]
fn collection_retains_calls_responses_and_failed_terminal_before_cleanup(){
    use std::sync::Mutex;
    for reason in ["stopped","timeout"] {
        let d=tempfile::tempdir().unwrap();let path=d.path().join("retained.json");
        let state=Mutex::new(json!({"calls":[{"name":"step_done","arguments":{"succeeded":false}}],"responses":[{"ok":true,"succeeded":false}],"terminal":"failed","synthetic_control":true}));
        let expected=state.lock().unwrap().clone();
        retain_before_cleanup(&path,reason,||state.lock().unwrap().clone(),||*state.lock().unwrap()=Value::Null);
        let value:Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
        assert_eq!(value["observation"],expected,"cleanup must not destroy calls/responses/failed state before capture");
        assert!(state.lock().unwrap().is_null());
    }
}
