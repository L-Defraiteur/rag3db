//! **A view goes to the backend that carries it** (5 December 2026, way B): a call under `worktree:<path>` served by a
//! backend that has no such layer (the workshop, whose `read_file` delegates to the worktree's own code backend) is
//! served with that worktree as its root, read only, and the view is not passed to it: the backend would look for the
//! layer's stack in its own base, where it is not. A backend that carries the layer receives the view as before. A view
//! with a rank, a layer that is not a worktree, or a worktree no longer on disk (a closed view), always goes to the
//! backend, which refuses what it cannot read (« couche finie »).

use std::path::PathBuf;

use serde_json::Value;

/// The name a view gives: its layer, or `worktree:<path>` for the `{worktree}` form.
fn layer_name(view: &Value) -> Option<String> {
    view["layer"].as_str().map(str::to_string).or_else(|| view["worktree"].as_str().map(|w| format!("worktree:{w}")))
}

/// How a call's view (or the session's, when the call names none) is routed: the arguments and the session view to
/// pass to the backend, and the worktree root to serve the call with when the backend does not carry its layer.
/// `carried` lists the backend's layers; it is only asked for a worktree view.
pub(crate) fn route_the_view(
    mut arguments: Value,
    session_view: Option<Value>,
    carried: impl FnOnce() -> Vec<String>,
) -> (Value, Option<Value>, Option<PathBuf>) {
    let call_view = arguments.get("view").filter(|v| !v.is_null()).cloned();
    let Some(effective) = call_view.clone().or_else(|| session_view.clone()) else { return (arguments, session_view, None) };
    let ranked = effective.get("rank").is_some_and(|r| !r.is_null());
    let Some(path) = layer_name(&effective).filter(|_| !ranked).and_then(|n| n.strip_prefix("worktree:").map(PathBuf::from)) else {
        return (arguments, session_view, None);
    };
    if !path.is_dir() {
        return (arguments, session_view, None);
    }
    let name = format!("worktree:{}", path.display());
    if carried().iter().any(|c| *c == name) {
        return (arguments, session_view, None);
    }
    if call_view.is_some() {
        if let Some(o) = arguments.as_object_mut() {
            o.remove("view");
        }
        (arguments, session_view, Some(path))
    } else {
        (arguments, None, Some(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_worktree_view_a_backend_does_not_carry_becomes_the_calls_root_and_leaves_the_arguments() {
        let d = tempfile::tempdir().unwrap();
        let w = d.path().display().to_string();
        let (a, s, root) = route_the_view(json!({"path": "src/lib.rs", "view": {"layer": format!("worktree:{w}")}}), None, Vec::new);
        assert_eq!(a, json!({"path": "src/lib.rs"}));
        assert_eq!((s, root), (None, Some(d.path().to_path_buf())));
        let (a, s, root) = route_the_view(json!({"path": "x"}), Some(json!({"worktree": w})), Vec::new);
        assert_eq!((a, s, root), (json!({"path": "x"}), None, Some(d.path().to_path_buf())));
    }

    /// A closed view's worktree is gone: its view goes to the backend, which refuses its ended layer.
    #[test]
    fn a_worktree_no_longer_on_disk_goes_to_the_backend_unchanged() {
        let args = json!({"name": "un", "view": {"layer": "worktree:/nowhere/closed-view"}});
        let (a, s, root) = route_the_view(args.clone(), None, || panic!("the layers are only asked for an existing worktree"));
        assert_eq!((a, s, root), (args, None, None));
    }

    #[test]
    fn a_view_the_backend_carries_or_cannot_reroute_goes_to_it_unchanged() {
        let carried = || vec!["backend".to_string(), "worktree:/w/pr".to_string()];
        for (args, session) in [
            (json!({"q": "x", "view": {"layer": "worktree:/w/pr"}}), None),
            (json!({"q": "x"}), Some(json!({"layer": "worktree:/w/pr"}))),
        ] {
            let (a, s, root) = route_the_view(args.clone(), session.clone(), carried);
            assert_eq!((a, s, root), (args, session, None));
        }
        for args in [json!({"q": "x", "view": {"layer": "refs/heads/feature"}}), json!({"q": "x", "view": {"layer": "worktree:/w/pr", "rank": 3}}), json!({"q": "x"})] {
            let (a, s, root) = route_the_view(args.clone(), None, || panic!("the layers are only asked for a worktree view"));
            assert_eq!((a, s, root), (args, None, None));
        }
    }
}
