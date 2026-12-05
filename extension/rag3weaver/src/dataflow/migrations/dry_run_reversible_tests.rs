//! **A dry run says whether a migration can be undone** (5 December 2026): `DryRunPlan.all_reversible` is the one place
//! that answers it, since `check_reversible`, the same computation with no caller, left with the lot `dead-code-1`.
//! A migration is reversible when every node of its graph can undo what it did: a `CypherNode` can when it declares
//! the `capture` that its undo replays, and cannot without it.

use super::*;

fn plan_of(source: &str) -> DryRunPlan {
    let mut registry = NodeRegistry::new();
    crate::dataflow::node_factories::register_builtins(&mut registry);
    let runner = MigrationRunner::new(Arc::new(registry));
    let file = MigrationFile {
        version: 1,
        name: "under_test".into(),
        path: PathBuf::from("001_under_test.mmd"),
        content: source.into(),
        checksum: content_hash(source),
    };
    let result = runner.dry_run_migration(&file, &HashMap::new()).expect("the migration parses and its graph builds");
    assert_eq!(result.state, MigrationState::Pending, "a dry run applies nothing");
    result.dry_run_plan.expect("a dry run gives its plan")
}

#[test]
fn a_dry_run_says_a_migration_is_reversible_only_when_every_node_can_undo() {
    let every_node_captures = "graph TD\n\
        a[\"CypherNode(query='MATCH (n:T) SET n.x = 1', capture='MATCH (n:T) RETURN n.x')\"]\n\
        b[\"CypherNode(query='MATCH (n:T) SET n.y = 2', capture='MATCH (n:T) RETURN n.y')\"]\n";
    let plan = plan_of(every_node_captures);
    assert_eq!(plan.node_count, 2);
    assert!(plan.all_reversible, "every node captures what its undo replays: {:?}", plan.nodes);

    let one_node_does_not = "graph TD\n\
        a[\"CypherNode(query='MATCH (n:T) SET n.x = 1', capture='MATCH (n:T) RETURN n.x')\"]\n\
        b[\"CypherNode(query='MATCH (n:T) DELETE n')\"]\n";
    let plan = plan_of(one_node_does_not);
    assert!(!plan.all_reversible, "one node cannot undo, so the migration cannot: {:?}", plan.nodes);
    let cannot: Vec<&str> = plan.nodes.iter().filter(|n| !n.can_undo).map(|n| n.name.as_str()).collect();
    assert_eq!(cannot, ["b"], "the plan names the node that cannot undo");
}
