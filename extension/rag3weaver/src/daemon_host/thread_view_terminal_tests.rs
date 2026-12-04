//! A terminal receipt is a lifecycle fact; it does not assert a successful task.
use super::*;
fn table() -> Value {
    serde_json::from_str(include_str!("../../templates/teammate/thread.json")).unwrap()
}
fn ended(id: &str, text: &str) -> Value {
    json!({"id":id,"from":"host","kind":"ended","at":10,"text":text})
}
#[test]
fn a_host_end_remains_visible_and_identical_in_both_verbosity_modes() {
    let receipt = ended("A/task:4", "erreur : spending cap reached");
    let lines = vec![
        json!({"id":"A/task:0","kind":"request","from":"ide","at":1,"text":"work"}),
        receipt.clone(),
    ];
    for mode in ["conversation", "verbose"] {
        let v = compose(&table(), &lines, &[], mode);
        assert_eq!(v["terminal"]["id"], receipt["id"]);
        assert_eq!(v["terminal"]["text"], receipt["text"]);
        let ends: Vec<_> = v["items"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|x| x["kind"] == "terminal")
            .collect();
        assert_eq!(ends.len(), 1);
        assert_eq!(ends[0]["line_kind"], "ended");
        assert!(ends[0].get("succeeded").is_none());
        assert!(!v["items"]
            .as_array()
            .unwrap()
            .iter()
            .any(|x| x["kind"] == "conclusion"));
    }
}
#[test]
fn new_work_clears_the_current_end_by_mailbox_order_even_with_equal_timestamps() {
    for kind in ["request", "instruction", "answer", "message"] {
        let lines = vec![
            ended("A/task:1", "old turn ended"),
            json!({"id":"A/task:2","kind":kind,"from":"ide","at":10,"text":"new work"}),
        ];
        let v = compose(&table(), &lines, &[], "conversation");
        assert!(
            v["terminal"].is_null(),
            "{kind} must not inherit a previous turn end: {v}"
        );
        assert_eq!(
            v["items"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|x| x["kind"] == "terminal")
                .count(),
            1,
            "history remains intact"
        );
    }
}
#[test]
fn only_the_hosts_end_can_supply_the_terminal_receipt() {
    let v = compose(
        &table(),
        &[
            json!({"id":"A/task:1","from":"teammate","kind":"ended","text":"not a host lifecycle receipt","at":1}),
        ],
        &[],
        "conversation",
    );
    assert!(v["terminal"].is_null());
    assert!(!v["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["kind"] == "terminal"));
}
#[test]
fn later_host_notices_preserve_the_last_terminal_reason_and_declared_label() {
    let mut t = table();
    t["terminal"]["label"] = json!("fin du tour privé");
    let lines = vec![
        ended("A/task:1", "stopped by controller"),
        json!({"kind":"notice","from":"host","at":12,"text":"late facts"}),
    ];
    let v = compose(&t, &lines, &[], "conversation");
    assert_eq!(v["terminal"]["id"], "A/task:1");
    assert_eq!(v["terminal"]["label"], "fin du tour privé");
}
