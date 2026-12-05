//! **The menus of a reference** (5 December 2026, the catalogue's rule; design in
//! `docs/rag3weaver-archi/05-12-2026/05-show-menu-et-act.md`): two tools with a fixed schema, `show_menu {ref}` and
//! `act {ref, action, args}`.
//!
//! - **A genre's menu is a template**, `templates/teammate/menus/<genre>.json`: its `resolver`, the state labels it
//!   knows (`states`), and its `actions`, each naming an **existing tool** (`tool`), the parameters the reference
//!   gives it (`bind`, where `$ref` is the reference and `$ref.<field>` one of its fields), and the states it is
//!   offered in (`when`, one of them; absent, in every state). The person's copy under their configuration takes an
//!   action's place by its name, `null` taking it out; a key this mechanism does not know (`probable`, read by the
//!   reference hint) is left to whoever reads it.
//! - **The genre comes from the reference**: `#…` is a `command`, `<genre>:…` is that genre.
//! - **Rust is the mechanism only**: a resolver reads its genre (the object, its state, its fields); `act` checks the
//!   action against the state and the tools the turn may call, binds the reference, and plays the tool **by the box
//!   below**, the way a direct call goes, with its validation, its gate and its cards. An action whose tool the turn
//!   may not call is neither offered nor played: holding a reference grants nothing.
use crate::agent::{ToolBox, ToolInvocation};
use crate::llm::{ToolCall, Turn};
use crate::tools::ToolDef;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::Path;

pub const SHOW_MENU: &str = "show_menu";
pub const ACT: &str = "act";
/// Where the menus live, under `templates/`.
pub const MENUS_DIR: &str = "teammate/menus/";

/// The resolvers this build knows, by the name a menu gives.
const RESOLVERS: &[(&str, &[&str])] = &[
    ("background_command", &["running", "ended"]),
    ("kept_output", &["kept"]),
    ("bounded_result", &["kept"]),
];

#[derive(Debug, Clone)]
struct Action {
    tool: String,
    label: String,
    bind: Map<String, Value>,
    when: Option<Vec<String>>,
}

#[derive(Debug, Clone)]
struct Genre {
    resolver: String,
    actions: BTreeMap<String, Action>,
}

/// The menus in force: the shipped ones, then the person's copies, action by action.
#[derive(Debug, Default)]
pub struct Menus {
    genres: BTreeMap<String, Genre>,
}

impl Menus {
    /// **A reference's genre and state**, as its menu's resolver reads them: the state is a set of labels (`running`
    /// or `ended` for a command, `kept` for an output or a value), which an action's `when` is matched against. Read
    /// by the reference hint, which offers a result's probable actions.
    pub fn state_of(&self, reference: &str, keep: Option<&crate::tool_outputs::OutputKeep>) -> Result<(String, Vec<String>), String> {
        let name = genre_of(reference).ok_or_else(|| format!("« {reference} » is not a reference"))?;
        let genre = self.genres.get(name).ok_or_else(|| format!("no menu for the genre « {name} »"))?;
        Ok((name.to_string(), resolve(&genre.resolver, reference, keep)?.state))
    }

    /// The menus under `templates/teammate/menus/`, the person's copies under `config` merged in. A menu that names
    /// an unknown resolver, an action without its tool, or a state its resolver does not know, is refused, naming it.
    pub fn load(config: Option<&Path>) -> Result<Menus, String> {
        let mut names: Vec<String> = crate::builtin_templates::names_under(MENUS_DIR)
            .filter_map(|n| n.strip_prefix(MENUS_DIR)?.strip_suffix(".json").map(String::from))
            .collect();
        let copies = config.map(|c| c.join("templates").join(MENUS_DIR));
        if let Some(Ok(entries)) = copies.as_ref().map(std::fs::read_dir) {
            for e in entries.flatten() {
                if let Some(n) = e.file_name().to_str().and_then(|n| n.strip_suffix(".json")) {
                    names.push(n.to_string());
                }
            }
        }
        names.sort();
        names.dedup();
        let mut genres = BTreeMap::new();
        for name in names {
            let file = format!("{MENUS_DIR}{name}.json");
            let parse = |b: &[u8], whence: &str| serde_json::from_slice::<Value>(b).map_err(|e| format!("{file} ({whence}): {e}"));
            let mut menu = match crate::builtin_templates::get(&file) {
                Some(b) => parse(b, "shipped")?,
                None => json!({}),
            };
            if let Some(path) = copies.as_ref().map(|c| c.join(format!("{name}.json"))).filter(|p| p.exists()) {
                let copy = parse(&std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?, "your copy")?;
                merge(&mut menu, copy);
            }
            genres.insert(name.clone(), genre(&file, &menu)?);
        }
        Ok(Menus { genres })
    }
}

/// The copy over the shipped menu: its keys in their place, its actions by name (`null` takes one out).
fn merge(menu: &mut Value, copy: Value) {
    let Value::Object(copy) = copy else { return };
    for (k, v) in copy {
        if k == "actions" {
            let mine = menu["actions"].as_object().cloned().unwrap_or_default();
            let mut actions = mine;
            for (name, a) in v.as_object().cloned().unwrap_or_default() {
                if a.is_null() {
                    actions.remove(&name);
                } else {
                    actions.insert(name, a);
                }
            }
            menu["actions"] = Value::Object(actions);
        } else {
            menu[k] = v;
        }
    }
}

fn genre(file: &str, menu: &Value) -> Result<Genre, String> {
    let resolver = menu["resolver"].as_str().ok_or_else(|| format!("{file}: `resolver` is expected"))?.to_string();
    let known = RESOLVERS
        .iter()
        .find(|(r, _)| *r == resolver)
        .map(|(_, s)| *s)
        .ok_or_else(|| format!("{file}: no resolver « {resolver} »; the resolvers: {}", RESOLVERS.iter().map(|(r, _)| *r).collect::<Vec<_>>().join(", ")))?;
    let mut actions = BTreeMap::new();
    for (name, a) in menu["actions"].as_object().cloned().unwrap_or_default() {
        let tool = a["tool"].as_str().ok_or_else(|| format!("{file}: action « {name} »: `tool` is expected"))?.to_string();
        let when: Option<Vec<String>> = a.get("when").and_then(Value::as_array).map(|w| w.iter().filter_map(Value::as_str).map(String::from).collect());
        if let Some(bad) = when.iter().flatten().find(|s| !known.contains(&s.as_str())) {
            return Err(format!("{file}: action « {name} »: the state « {bad} » is not one of {resolver}'s ({})", known.join(", ")));
        }
        actions.insert(
            name.clone(),
            Action { tool, label: a["label"].as_str().unwrap_or(&name).to_string(), bind: a["bind"].as_object().cloned().unwrap_or_default(), when },
        );
    }
    Ok(Genre { resolver, actions })
}

/// The genre a reference names: `#…` a command, `<genre>:…` that genre.
fn genre_of(reference: &str) -> Option<&str> {
    if reference.starts_with('#') {
        return Some("command");
    }
    let (g, rest) = reference.split_once(':')?;
    (!g.is_empty() && !rest.is_empty() && g.bytes().all(|b| b.is_ascii_lowercase() || b == b'_' || b == b'-')).then_some(g)
}

/// What a resolver reads of a reference.
struct Resolved {
    state: Vec<String>,
    about: String,
    fields: Map<String, Value>,
}

fn resolve(resolver: &str, reference: &str, keep: Option<&crate::tool_outputs::OutputKeep>) -> Result<Resolved, String> {
    match resolver {
        "background_command" => command(reference),
        "kept_output" => {
            let keep = keep.ok_or("no output is kept in this turn")?;
            let text = keep.load(reference)?;
            Ok(Resolved { state: vec!["kept".into()], about: format!("a kept tool output, {} lines", text.lines().count()), fields: Map::new() })
        }
        "bounded_result" => match crate::bounded_results::resolve_handle(reference) {
            Some(_) => Ok(Resolved { state: vec!["kept".into()], about: "a graph's value, kept whole".into(), fields: Map::new() }),
            None => Err(format!("the result « {reference} » is unknown or expired")),
        },
        other => Err(format!("no resolver « {other} »")),
    }
}

#[cfg(feature = "code")]
fn command(reference: &str) -> Result<Resolved, String> {
    let c = crate::dataflow::run_nodes::background_command(reference)
        .ok_or_else(|| format!("no background command « {reference} » in this host (a command is known while the host that ran it lives)"))?;
    let mut fields = Map::new();
    if let Some(p) = &c.stdout {
        fields.insert("stdout".into(), json!(p.display().to_string()));
    }
    if let Some(p) = &c.stderr {
        fields.insert("stderr".into(), json!(p.display().to_string()));
    }
    let state = if c.ended { "ended" } else { "running" };
    Ok(Resolved { state: vec![state.into()], about: format!("`{}`, {state}", c.line), fields })
}

#[cfg(not(feature = "code"))]
fn command(reference: &str) -> Result<Resolved, String> {
    Err(format!("« {reference} »: background commands are not in this build"))
}

/// `$ref` and `$ref.<field>` in a bound value, wherever they stand.
fn bound(v: &Value, reference: &str, fields: &Map<String, Value>) -> Result<Value, String> {
    Ok(match v {
        Value::String(s) if s == "$ref" => json!(reference),
        Value::String(s) if s.starts_with("$ref.") => {
            let f = &s["$ref.".len()..];
            fields.get(f).cloned().ok_or_else(|| format!("this reference has no « {f} »"))?
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| bound(x, reference, fields)).collect::<Result<_, _>>()?),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| Ok((k.clone(), bound(x, reference, fields)?))).collect::<Result<_, String>>()?),
        other => other.clone(),
    })
}

/// The tool's schema, without the parameters the reference gives.
fn remaining(def: &ToolDef, bind: &Map<String, Value>) -> Value {
    let mut p = def.parameters.clone();
    if let Some(props) = p["properties"].as_object_mut() {
        props.retain(|k, _| !bind.contains_key(k));
    }
    if let Some(req) = p["required"].as_array_mut() {
        req.retain(|k| k.as_str().is_none_or(|k| !bind.contains_key(k)));
    }
    p
}

fn refusal(call: &ToolCall, why: impl Into<String>) -> Turn {
    Turn::tool_result(&call.id, &call.name, json!({ "ok": false, "error": why.into() }).to_string())
}

pub fn show_menu_def() -> ToolDef {
    ToolDef {
        name: SHOW_MENU.into(),
        description: "Open the menu of a reference a result gave you (a command's `#run_command-3`, an `output:…` or `result:…` handle): what it is, its state, and the actions you can take on it now, each with the schema of its arguments. Reads only; take an action with `act`.".into(),
        parameters: json!({ "type": "object", "additionalProperties": false, "required": ["ref"], "properties": {
            "ref": { "type": "string", "description": "The reference, as the result gave it." } } }),
    }
}

pub fn act_def() -> ToolDef {
    ToolDef {
        name: ACT.into(),
        description: "Take an action of a reference's menu (see `show_menu`): the reference, the action's name, and its arguments as the menu shows them. The action runs the tool it names, with that tool's checks and confirmations.".into(),
        parameters: json!({ "type": "object", "additionalProperties": false, "required": ["ref", "action"], "properties": {
            "ref": { "type": "string", "description": "The reference, as the result gave it." },
            "action": { "type": "string", "description": "The action's name, from the menu." },
            "args": { "type": "object", "description": "The action's arguments, as the menu's schema says (the reference's own are given)." } } }),
    }
}

/// The tools of a turn, with the two of the menus. The tools the turn may call are those of the box below.
pub struct RefMenus<'a> {
    pub inner: &'a (dyn ToolBox + Sync),
    pub menus: &'a Menus,
    pub keep: Option<&'a crate::tool_outputs::OutputKeep>,
}

impl RefMenus<'_> {
    /// The genre, its menu and what the resolver reads, or why not.
    fn open(&self, reference: &str) -> Result<(String, &Genre, Resolved), String> {
        let known = || self.menus.genres.keys().cloned().collect::<Vec<_>>().join(", ");
        let name = genre_of(reference).ok_or_else(|| format!("« {reference} » is not a reference; the genres: {}", known()))?;
        let genre = self.menus.genres.get(name).ok_or_else(|| format!("no menu for the genre « {name} »; the genres: {}", known()))?;
        let r = resolve(&genre.resolver, reference, self.keep)?;
        Ok((name.to_string(), genre, r))
    }

    /// The actions offered: in the state, and whose tool the turn may call.
    fn offered<'g>(&self, genre: &'g Genre, r: &Resolved) -> Vec<(&'g String, &'g Action, ToolDef)> {
        let defs = self.inner.tool_defs();
        genre
            .actions
            .iter()
            .filter(|(_, a)| a.when.as_ref().is_none_or(|w| w.iter().any(|s| r.state.contains(s))))
            .filter_map(|(n, a)| defs.iter().find(|d| d.name == a.tool).map(|d| (n, a, d.clone())))
            .collect()
    }

    fn show_menu(&self, call: &ToolCall) -> Turn {
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let Some(reference) = args["ref"].as_str() else { return refusal(call, "show_menu: « ref » is expected") };
        let (name, genre, r) = match self.open(reference) {
            Ok(x) => x,
            Err(e) => return refusal(call, e),
        };
        let actions: Vec<Value> = self
            .offered(genre, &r)
            .into_iter()
            .map(|(n, a, d)| json!({ "name": n, "label": a.label, "tool": a.tool, "arguments": remaining(&d, &a.bind) }))
            .collect();
        Turn::tool_result(&call.id, &call.name, json!({ "ref": reference, "genre": name, "state": r.state, "about": r.about, "actions": actions }).to_string())
    }

    /// The call `act` stands for, or its refusal.
    fn act_call(&self, call: &ToolCall) -> Result<(String, ToolCall), Turn> {
        let args: Value = serde_json::from_str(&call.arguments).unwrap_or(Value::Null);
        let (Some(reference), Some(action)) = (args["ref"].as_str(), args["action"].as_str()) else {
            return Err(refusal(call, "act: « ref » and « action » are expected"));
        };
        let (name, genre, r) = self.open(reference).map_err(|e| refusal(call, e))?;
        let offered = self.offered(genre, &r);
        let Some((_, a, _)) = offered.iter().find(|(n, _, _)| n.as_str() == action) else {
            let names: Vec<&str> = offered.iter().map(|(n, _, _)| n.as_str()).collect();
            return Err(refusal(
                call,
                format!("act: « {action} » is not an action of this {name} in its state ({}); its actions now: {}", r.state.join(", "), if names.is_empty() { "none".into() } else { names.join(", ") }),
            ));
        };
        let mut given = match args.get("args") {
            None | Some(Value::Null) => Map::new(),
            Some(Value::Object(o)) => o.clone(),
            Some(_) => return Err(refusal(call, "act: « args » is an object")),
        };
        for (k, v) in &a.bind {
            if given.contains_key(k) {
                return Err(refusal(call, format!("act: « {k} » is given by the reference; leave it out")));
            }
            given.insert(k.clone(), bound(v, reference, &r.fields).map_err(|e| refusal(call, format!("act: {e}")))?);
        }
        Ok((action.to_string(), ToolCall { id: call.id.clone(), name: a.tool.clone(), arguments: Value::Object(given).to_string(), provider_extra: None, at_ms: call.at_ms }))
    }

    /// The tool's answer, as the answer of `act`: an error says the action it came from.
    fn as_act(call: &ToolCall, action: &str, mut turn: Turn) -> Turn {
        let failed = serde_json::from_str::<Value>(&turn.content).ok().filter(|v| v.get("error").is_some() || v["ok"] == false);
        if let Some(v) = failed {
            turn.content = json!({ "ok": false, "action": action, "error": v }).to_string();
        }
        turn.tool_call_id = Some(call.id.clone());
        turn.tool_name = Some(call.name.clone());
        turn
    }

    fn route(&self, call: &ToolCall, below: impl Fn(&ToolCall) -> Turn) -> Turn {
        match call.name.as_str() {
            SHOW_MENU => self.show_menu(call),
            ACT => match self.act_call(call) {
                Ok((action, tool_call)) => Self::as_act(call, &action, below(&tool_call)),
                Err(refused) => refused,
            },
            _ => below(call),
        }
    }
}

impl ToolBox for RefMenus<'_> {
    fn call(&self, call: &ToolCall) -> Turn {
        self.route(call, |c| self.inner.call(c))
    }
    fn call_in(&self, call: &ToolCall, run: &str) -> Turn {
        self.route(call, |c| self.inner.call_in(c, run))
    }
    fn call_with(&self, call: &ToolCall, run: &str, inv: &ToolInvocation) -> Turn {
        self.route(call, |c| self.inner.call_with(c, run, inv))
    }
    fn tool_defs(&self) -> Vec<ToolDef> {
        let mut defs = self.inner.tool_defs();
        for d in [show_menu_def(), act_def()] {
            if !defs.iter().any(|x| x.name == d.name) {
                defs.push(d);
            }
        }
        defs
    }
    fn is_async(&self, tool: &str) -> bool {
        self.inner.is_async(tool)
    }
}

#[cfg(test)]
#[path = "ref_menus_tests.rs"]
mod tests;
