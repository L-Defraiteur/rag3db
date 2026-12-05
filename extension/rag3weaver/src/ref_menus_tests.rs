//! **The menus of a reference, as the mechanism serves them** (5 December 2026): `show_menu` and `act` over a real
//! [`OutputKeep`], the shipped menus and the person's copy under a configuration folder. The teammate's witness, by a
//! real host, is `daemon_host::teammate_tests::ref_menus`.
use super::*;
use crate::agent::ToolBox;
use crate::llm::{ToolCall, Turn};
use crate::tool_outputs::OutputKeep;
use crate::tools::ToolDef;
use serde_json::{json, Value};

/// The tools below the menus: those named, each answering with its name and arguments.
struct Below(Vec<&'static str>);

impl ToolBox for Below {
    fn call(&self, call: &ToolCall) -> Turn {
        Turn::tool_result(&call.id, &call.name, json!({ "played": call.name, "args": serde_json::from_str::<Value>(&call.arguments).unwrap_or(Value::Null) }).to_string())
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        let all = [crate::tool_outputs::read_result_def(), crate::tool_outputs::output_search_def()];
        all.into_iter().filter(|d| self.0.contains(&d.name.as_str())).collect()
    }
}

fn call(name: &str, args: Value) -> ToolCall {
    ToolCall { id: "c1".into(), name: name.into(), arguments: args.to_string(), provider_extra: None, at_ms: None }
}

fn answer(turn: &Turn) -> Value {
    serde_json::from_str(&turn.content).unwrap_or_else(|_| json!({ "text": turn.content }))
}

fn offered(menu: &Value) -> Vec<String> {
    menu["actions"].as_array().map(|a| a.iter().filter_map(|x| x["name"].as_str().map(String::from)).collect()).unwrap_or_default()
}

/// A kept output of the task « task/mine », and its handle.
fn kept(d: &std::path::Path) -> (OutputKeep, String) {
    let keep = OutputKeep::new(d.join("outputs"), "task/mine");
    let (handle, _) = keep.keep("run", "grep_files", "c0", &"une ligne trouvée\n".repeat(400)).unwrap();
    (keep, handle)
}

/// An action whose tool is not in the task's authorised catalogue is neither offered nor played: the offer follows
/// what the agent may call, never the menu alone.
#[test]
fn an_action_whose_tool_the_task_may_not_call_is_neither_offered_nor_played() {
    let d = tempfile::tempdir().unwrap();
    let (keep, handle) = kept(d.path());
    let menus = Menus::load(None).expect("the shipped menus load");
    let below = Below(vec!["read_result"]);
    let tools = RefMenus { inner: &below, menus: &menus, keep: Some(&keep) };
    let names: Vec<String> = tools.tool_defs().into_iter().map(|d| d.name).collect();
    assert!(names.contains(&SHOW_MENU.to_string()) && names.contains(&ACT.to_string()), "both are offered: {names:?}");

    let menu = answer(&tools.call(&call(SHOW_MENU, json!({ "ref": handle }))));
    assert_eq!(menu["genre"], "output", "{menu}");
    assert_eq!(menus.state_of(&handle, Some(&keep)), Ok(("output".to_string(), vec!["kept".to_string()])), "the state a hint reads is the menu's");
    assert_eq!(offered(&menu), ["read_result"], "search_in_files is not the task's: not offered: {menu}");
    let read = menu["actions"][0].clone();
    assert!(read["arguments"]["properties"].get("handle").is_none(), "the bound parameter is not asked for: {read}");
    assert!(read["arguments"]["properties"].get("offset").is_some(), "the rest of the tool's schema is: {read}");

    let refused = answer(&tools.call(&call(ACT, json!({ "ref": handle, "action": "search_in_files", "args": { "query": "ligne" } }))));
    assert_eq!(refused["ok"], false, "{refused}");
    assert!(refused["error"].as_str().unwrap_or_default().contains("search_in_files"), "the refusal names the action: {refused}");

    let played = answer(&tools.call(&call(ACT, json!({ "ref": handle, "action": "read_result", "args": { "offset": 10 } }))));
    assert_eq!(played["played"], "read_result", "act plays the tool itself: {played}");
    assert_eq!(played["args"], json!({ "handle": handle, "offset": 10 }), "with the reference bound: {played}");
}

/// The person's copy of a menu takes an action's place by its name: `null` takes it out of the offer, without
/// recompiling.
#[test]
fn the_persons_copy_of_a_menu_changes_the_offer() {
    let d = tempfile::tempdir().unwrap();
    let (keep, handle) = kept(d.path());
    let below = Below(vec!["read_result", "search_in_files"]);
    let shipped = Menus::load(None).unwrap();
    let both = answer(&RefMenus { inner: &below, menus: &shipped, keep: Some(&keep) }.call(&call(SHOW_MENU, json!({ "ref": handle }))));
    assert_eq!(offered(&both), ["read_result", "search_in_files"], "the shipped menu: {both}");

    let config = d.path().join("config");
    let copy = config.join("templates").join(MENUS_DIR).join("output.json");
    std::fs::create_dir_all(copy.parent().unwrap()).unwrap();
    std::fs::write(&copy, json!({ "actions": { "search_in_files": null } }).to_string()).unwrap();
    let theirs = Menus::load(Some(&config)).expect("the person's copy loads");
    let tools = RefMenus { inner: &below, menus: &theirs, keep: Some(&keep) };
    let one = answer(&tools.call(&call(SHOW_MENU, json!({ "ref": handle }))));
    assert_eq!(offered(&one), ["read_result"], "the copy took search_in_files out: {one}");
    let refused = answer(&tools.call(&call(ACT, json!({ "ref": handle, "action": "search_in_files", "args": { "query": "x" } }))));
    assert_eq!(refused["ok"], false, "{refused}");
}

/// A reference of another task is refused by both, without saying what it designates.
#[test]
fn a_reference_of_another_task_is_refused_by_both() {
    let d = tempfile::tempdir().unwrap();
    let (_, theirs) = kept(d.path());
    let mine = OutputKeep::new(d.path().join("outputs"), "task/other");
    let menus = Menus::load(None).unwrap();
    let below = Below(vec!["read_result"]);
    let tools = RefMenus { inner: &below, menus: &menus, keep: Some(&mine) };
    for turn in [tools.call(&call(SHOW_MENU, json!({ "ref": theirs }))), tools.call(&call(ACT, json!({ "ref": theirs, "action": "read_result", "args": {} })))] {
        let r = answer(&turn);
        assert_eq!(r["ok"], false, "another task's output: {r}");
        assert!(r.get("played").is_none(), "nothing is played: {r}");
        assert!(!turn.content.contains("une ligne trouvée"), "nothing of it is shown: {}", turn.content);
    }
    let unknown = answer(&tools.call(&call(SHOW_MENU, json!({ "ref": "zzz:1" }))));
    assert_eq!(unknown["ok"], false);
    assert!(unknown["error"].as_str().unwrap_or_default().contains("output"), "an unknown genre lists the known ones: {unknown}");
}
