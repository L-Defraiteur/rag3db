//! **A task's thread, composed by the host** (D3b, 30 November 2026, Lucie: one conversation, « on garde uniquement la
//! belle vue de chat du haut »; the tool calls at their place in time; what she does not care about hidden unless
//! asked). The task's mailbox (the requests, the steps, the notices) and its chat's turns (the teammate's phrases and
//! tool calls) are merged in the order of their real times, by the shared table `teammate/thread.json`; the IDE and the
//! terminal show the items as they are (`GET /ide/teammate/thread`).
//!
//! The items: `message` (a person's or the teammate's words), `text` (a phrase of the teammate between its calls),
//! `tool` (one call on one line: tool, target, outcome, duration, to unfold), `tools` (more than `tools.one_by_one`
//! consecutive calls, one line « {n} appels d'outils » that unfolds into them), `conclusion` (a step: its summary at the
//! head, its report below), `notice` (an action done, its link), and, in `verbose` only, `detail` (every other line at
//! its place: step_done, turn_changes, ended, the host's instruction…).
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

fn strs(v: &Value) -> HashSet<String> {
    v.as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default()
}

/// **The summary line a tool declares for its result** (2 December 2026: a `list_files` cut at 200 of 336 files said so
/// only in its folded detail). The convention set with codeparsers: a json `summary` or `about`, else a json `error`'s
/// message, else the first non-empty line of the tool's text that does not start with « > » (the host's freshness
/// line, `backend.rs` `poser`, comes first and is set apart), its bold markers taken off.
fn declared_summary(output: &str, parsed: &Value) -> Option<String> {
    let short = |s: &str| -> String {
        let line = s.lines().find(|l| !l.trim().is_empty()).unwrap_or_default().trim();
        let n = line.chars().count();
        if n > 160 { format!("{}…", line.chars().take(159).collect::<String>()) } else { line.to_string() }
    };
    if let Some(s) = parsed["summary"].as_str().or_else(|| parsed["about"].as_str()).filter(|s| !s.trim().is_empty()) {
        return Some(short(s));
    }
    if let Some(e) = parsed["error"].as_str().filter(|s| !s.trim().is_empty()) {
        return Some(short(e));
    }
    if !parsed.is_null() {
        return None;
    }
    output.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('>')).map(|l| short(l).replace("**", "")).filter(|s| !s.is_empty())
}

/// The summary of a step_done: its text before « — reste », without « fait : » or « raté : ».
fn summary_of(text: &str) -> String {
    let head = text.split(" — reste").next().unwrap_or(text);
    let t = head.trim();
    for p in ["fait :", "raté :", "fait:", "raté:"] {
        if let Some(rest) = t.strip_prefix(p) {
            return rest.trim().to_string();
        }
    }
    t.to_string()
}

/// What a call aimed at, said on its line.
fn target_of(args: &Value) -> String {
    for k in ["path", "path_prefix", "query", "pattern", "command", "url", "name"] {
        if let Some(s) = args[k].as_str() {
            return s.chars().take(120).collect();
        }
    }
    String::new()
}

pub fn compose(table: &Value, lines: &[Value], turns: &[Value], verbosity: &str) -> Value {
    let verbose = verbosity == "verbose";
    let conversation = strs(&table["conversation"]);
    let control = strs(&table["tools"]["control"]);
    let one_by_one = table["tools"]["one_by_one"].as_u64().unwrap_or(2) as usize;
    let group_label = table["tools"]["group"].as_str().unwrap_or("{n} appels d'outils");
    let person = table["names"]["person"].as_str().unwrap_or("toi").to_string();
    let teammate = lines.iter().find(|l| l["from"] == "teammate").and_then(|l| l["name"].as_str()).or_else(|| table["names"]["teammate"].as_str()).unwrap_or("équipier").to_string();
    let host_instruction = table["host_instruction"].as_str().unwrap_or("consigne de l'hôte");
    let terminal_label = table["terminal"]["label"].as_str().unwrap_or("tour terminé");
    let clears_terminal = strs(&table["terminal"]["cleared_by"]);
    let mut terminal: Option<Value> = None;
    let at_of = |v: &Value, k: &str| v[k].as_u64().or_else(|| v[k].as_f64().map(|f| f as u64));

    let mut events: Vec<(u64, usize, Value)> = Vec::new();
    let push = |events: &mut Vec<(u64, usize, Value)>, at: u64, item: Value| {
        let seq = events.len();
        events.push((at, seq, item));
    };

    // The mailbox: a turn runs from a person's line to the next; a teammate's report belongs to the step_done before it
    // in its turn, else to the next one in its turn; a step reads as one conclusion.
    let lines: Vec<&Value> = lines.iter().filter(|l| l["kind"] != "gate_level").collect();
    let from = |l: &Value| l["from"].as_str().unwrap_or_default().to_string();
    let kind = |l: &Value| l["kind"].as_str().unwrap_or_default().to_string();
    let human: Vec<usize> = (0..lines.len()).filter(|&i| !matches!(from(lines[i]).as_str(), "teammate" | "host") && conversation.contains(&kind(lines[i]))).collect();
    let dones: Vec<usize> = (0..lines.len()).filter(|&i| kind(lines[i]) == "step_done" && from(lines[i]) == "teammate").collect();
    let step_of = |i: usize| -> Option<usize> {
        let start = human.iter().rev().find(|&&h| h < i).copied();
        let end = human.iter().find(|&&h| h > i).copied().unwrap_or(lines.len());
        dones.iter().rev().find(|&&d| d < i && start.is_none_or(|s| d > s)).copied().or_else(|| dones.iter().find(|&&d| d > i && d < end).copied())
    };
    let mut reports: HashMap<usize, Vec<usize>> = HashMap::new();
    for i in 0..lines.len() {
        if kind(lines[i]) == "report" && from(lines[i]) == "teammate" {
            if let Some(s) = step_of(i) {
                reports.entry(s).or_default().push(i);
            }
        }
    }
    let longest = |s: usize| reports.get(&s).and_then(|r| r.iter().copied().max_by_key(|&i| lines[i]["text"].as_str().map_or(0, str::len)));
    let detail = |l: &Value, label: Option<&str>| json!({ "kind": "detail", "line_kind": l["kind"], "label": label, "id": l["id"], "at": l["at"], "who": l["from"], "text": l["text"], "by": l["by"] });
    for (i, l) in lines.iter().enumerate() {
        let at = at_of(l, "at").unwrap_or(0);
        let (f, k) = (from(l), kind(l));
        // Mailbox order is authoritative, even when two receipts share their timestamp.
        if f != "host" && f != "teammate" && clears_terminal.contains(&k) {
            terminal = None;
        }
        if k == "ended" && f == "host" {
            let item = json!({"kind":"terminal", "line_kind":"ended", "id":l["id"],
                "at":l["at"], "who":f, "label":terminal_label, "text":l["text"], "by":l["by"], "spent":l["spent"]});
            terminal = Some(item.clone());
            push(&mut events, at, item);
        } else if k == "step_done" && f == "teammate" {
            let text = l["text"].as_str().unwrap_or_default();
            let body = longest(i).map(|r| lines[r]);
            push(&mut events, at, json!({
                "kind": "conclusion", "id": l["id"], "at": l["at"], "who": teammate, "head": summary_of(text),
                "failed": text.trim_start().starts_with("raté"), "text": text,
                "body": body.map(|b| b["text"].clone()), "body_id": body.map(|b| b["id"].clone()),
            }));
            if verbose {
                push(&mut events, at, detail(l, None));
            }
        } else if k == "report" && f == "teammate" && step_of(i).is_some() {
            if verbose && step_of(i).and_then(longest) != Some(i) {
                push(&mut events, at, detail(l, None));
            }
        } else if k == "notice" && l["text"].as_str().is_some_and(|t| !t.trim().is_empty()) {
            push(&mut events, at, json!({ "kind": "notice", "id": l["id"], "at": l["at"], "who": l["from"], "text": l["text"], "link": l["link"] }));
        } else if f != "host" && conversation.contains(&k) {
            let mine = f != "teammate";
            let who = if f == "session" { l["peer"].as_str().unwrap_or("session").to_string() } else if mine { person.clone() } else { teammate.clone() };
            push(&mut events, at, json!({ "kind": "message", "id": l["id"], "at": l["at"], "who": who, "role": if mine { "person" } else { "agent" }, "line_kind": k, "text": l["text"], "by": l["by"] }));
        } else if verbose {
            push(&mut events, at, detail(l, None));
        }
    }

    // The chat's turns: the teammate's phrases and calls, at their real times; the host's instruction only when asked.
    let results: HashMap<&str, &Value> = turns.iter().filter(|t| t["role"] == "tool").filter_map(|t| t["tool_call_id"].as_str().map(|id| (id, t))).collect();
    for t in turns {
        match t["role"].as_str() {
            Some("user") if t["metadata"]["origin"] == "host_instruction" => {
                if verbose {
                    if let Some(at) = at_of(t, "at_ms") {
                        push(&mut events, at, json!({ "kind": "detail", "line_kind": "host_instruction", "label": host_instruction, "at": at, "who": "host", "text": t["content"] }));
                    }
                }
            }
            Some("assistant") => {
                let calls = t["tool_calls"].as_array().cloned().unwrap_or_default();
                let Some(at) = at_of(t, "at_ms").or_else(|| calls.first().and_then(|c| at_of(c, "at_ms"))) else { continue };
                if let Some(text) = t["content"].as_str().filter(|s| !s.trim().is_empty()) {
                    push(&mut events, at, json!({ "kind": "text", "at": at, "who": teammate, "text": text }));
                }
                for c in calls {
                    let name = c["name"].as_str().unwrap_or_default();
                    if control.contains(name) {
                        continue;
                    }
                    let c_at = at_of(&c, "at_ms").unwrap_or(at);
                    let args: Value = c["arguments"].as_str().and_then(|a| serde_json::from_str(a).ok()).unwrap_or_else(|| c["arguments"].clone());
                    let result = c["id"].as_str().and_then(|id| results.get(id));
                    let output = result.and_then(|r| r["content"].as_str()).unwrap_or_default();
                    let parsed: Value = serde_json::from_str(output).unwrap_or(Value::Null);
                    let outcome = match result {
                        None => "running",
                        Some(_) if parsed["ok"] == false || !parsed["error"].is_null() => "error",
                        Some(_) => "ok",
                    };
                    let ms = result.and_then(|r| at_of(r, "at_ms")).map(|e| e.saturating_sub(c_at));
                    push(&mut events, c_at, json!({
                        "kind": "tool", "at": c_at, "tool": name, "target": target_of(&args), "outcome": outcome, "ms": ms,
                        "summary": declared_summary(output, &parsed),
                        "args": args, "output": output.chars().take(4000).collect::<String>(),
                    }));
                }
            }
            _ => {}
        }
    }
    events.sort_by_key(|(at, seq, _)| (*at, *seq));

    // Consecutive calls: up to `one_by_one` one after another, more as one line that unfolds.
    let mut items: Vec<Value> = Vec::new();
    let mut run: Vec<Value> = Vec::new();
    let flush = |items: &mut Vec<Value>, run: &mut Vec<Value>| {
        if run.len() > one_by_one {
            let n = run.len();
            items.push(json!({ "kind": "tools", "count": n, "at": run[0]["at"], "label": group_label.replace("{n}", &n.to_string()), "calls": std::mem::take(run) }));
        } else {
            items.append(run);
        }
    };
    for (_, _, item) in events {
        if item["kind"] == "tool" {
            run.push(item);
        } else {
            flush(&mut items, &mut run);
            items.push(item);
        }
    }
    flush(&mut items, &mut run);
    json!({ "verbosity": if verbose { "verbose" } else { "conversation" }, "names": { "person": person, "teammate": teammate }, "items": items, "terminal": terminal })
}

/// Add native actions of runs actually descended from this task's step. The final adapter JSON is never read.
/// Run/call identity is separate from the provider's call_id, which may repeat in another run.
pub fn compose_with_runs(table: &Value, lines: &[Value], turns: &[Value], verbosity: &str, task: &str, events: &[Value]) -> Value {
    let mut out = compose(table, lines, turns, verbosity);
    let starts: HashMap<&str, &Value> = events.iter().filter(|e| e["kind"] == "RunStarted")
        .filter_map(|e| e["run"].as_str().map(|run| (run, e))).collect();
    let roots: HashSet<&str> = starts.iter().filter(|(_, e)| e["step"]["task"] == task)
        .map(|(id, _)| *id).collect();
    let mut owned = roots.clone();
    loop {
        let n = owned.len();
        for (run, e) in &starts {
            if e["parent"].as_str().is_some_and(|p| owned.contains(p)) { owned.insert(*run); }
        }
        if n == owned.len() { break; }
    }
    let root_calls: HashSet<&str> = turns.iter().flat_map(|t| t["tool_calls"].as_array().into_iter().flatten())
        .filter_map(|c| c["id"].as_str()).collect();
    let control = strs(&table["tools"]["control"]);
    let mut calls: std::collections::BTreeMap<(String, String), Value> = std::collections::BTreeMap::new();
    for e in events {
        let (Some(run), Some(call)) = (e["run"].as_str(), e["call_id"].as_str()) else { continue };
        if !owned.contains(run) || control.contains(e["tool"].as_str().unwrap_or_default()) { continue; }
        if roots.contains(run) && root_calls.contains(call) { continue; }
        if e["kind"] == "ToolCallStarted" {
            let args: Value = e["arguments"].as_str().and_then(|s| serde_json::from_str(s).ok()).unwrap_or(Value::Null);
            let Some(actor) = starts.get(run).and_then(|s| s["name"].as_str()) else { continue };
            calls.insert((run.into(), call.into()), json!({"kind":"tool","id":format!("run:{run}:call:{call}"),
                "at":e["observed_at_ms"],"actor":actor,"run":run,"call_id":call,"tool":e["tool"],
                "target":target_of(&args),"args":args,"outcome":"running","parent":starts[run]["parent"]}));
        }
    }
    for e in events.iter().filter(|e| e["kind"] == "ToolCallFinished") {
        let key = (e["run"].as_str().unwrap_or_default().to_string(), e["call_id"].as_str().unwrap_or_default().to_string());
        if let Some(c) = calls.get_mut(&key) {
            c["outcome"] = json!(if e["ok"] == true { "ok" } else { "error" });
            c["ms"] = e["ms"].clone(); c["output"] = e["result_excerpt"].clone();
        }
    }
    let mut calls: Vec<Value> = calls.into_values().collect();
    calls.sort_by_key(|c| c["at"].as_u64().unwrap_or(0));
    let limited = calls.len() > 512;
    if limited { calls.drain(..calls.len()-512); }
    let items = out["items"].as_array_mut().expect("composed items");
    items.extend(calls);
    items.sort_by_key(|i| i["at"].as_u64().unwrap_or(0));
    out["activity_limited"] = json!(limited);
    out
}

#[cfg(test)]
#[path = "thread_view_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "delegation_projection_tests.rs"]
mod delegation_projection_tests;

#[cfg(test)]
#[path = "thread_view_terminal_tests.rs"]
mod terminal_tests;
