//! Replies of the orchestrator double: observations come exclusively from real tool responses.
use serde_json::{json, Value};

pub(super) fn records(raw: &str) -> Vec<Value> {
    let answer: Value = serde_json::from_str(raw).unwrap_or_default();
    let result = &answer["result"];
    result.as_array().or_else(|| result["head"].as_array()).into_iter().flatten()
        .map(|r| r.get("data").unwrap_or(r).clone()).collect()
}

fn delivery(results: &[String]) -> Value {
    results.get(9).and_then(|r| serde_json::from_str::<Value>(r).ok())
        .and_then(|r| r["result"]["report"].as_str().and_then(|s| serde_json::from_str(s).ok())).unwrap_or_default()
}

fn selection(backend: &str, protocol: &Value, kind: &str, filter: Value) -> (&'static str, Value) {
    let mut args = serde_json::Map::new();
    args.insert(protocol[kind]["param"].as_str().unwrap_or("filter").into(), filter);
    ("run_graph", json!({"backend": backend, "graph": protocol[kind]["graph"], "arguments": args, "dry_run": false}))
}

pub(super) fn steps(backend: &str, delegate: &str, results: &[String]) -> Vec<(&'static str, Value)> {
    let protocol = delivery(results);
    let c = &protocol["columns"];
    let price = c["price"].as_str().unwrap_or("prix_ttc");
    let energy = c["energy"].as_str().unwrap_or("energie");
    let reference = c["ref"].as_str().unwrap_or("ref");
    let filter = json!({"must": [
        {"field": {"key": energy, "value": [{"op": "eq", "value": "GAZOLE"}]}},
        {"field": {"key": price, "value": [{"op": "lt", "value": 15000}]}}
    ]});
    let first = results.get(12).map(|r| records(r)).unwrap_or_default();
    let first_ref = first.first().map(|r| r[reference].clone()).unwrap_or_default();
    let discovered = results.get(3).and_then(|r| serde_json::from_str::<Value>(r).ok()).unwrap_or_default();
    let unknown = discovered["rows"].as_array().into_iter().flatten().find_map(|r| {
        let values = r["values"].as_object()?;
        if !values.values().any(|v| v == "sur demande") { return None; }
        values.values().find(|v| v.as_str().is_some_and(|s| s.starts_with("VO-"))).cloned()
    }).unwrap_or_default();
    vec![
        selection(backend, &protocol, "filter", filter.clone()),
        ("run_graph", json!({"backend": backend, "mermaid": delegate, "dry_run": false,
            "arguments": {"tools": ["read_declaration", "declare"], "limits": {"max_steps": 6, "timeout_s": 30},
                "prompt": format!("Corrige le filtre du catalogue : la requête diesel à moins de 15000 a réellement retourné ceci : {}. Vérifie que le graphe ne limite pas silencieusement les réponses à une seule annonce. Lis son graphe puis corrige cette limite avant de livrer toutes les réponses du filtre.", results.get(10).map(String::as_str).unwrap_or("pas encore observé"))}})),
        selection(backend, &protocol, "filter", filter),
        selection(backend, &protocol, "card", json!({"field": {"key": reference, "value": [{"op": "eq", "value": first_ref}]}})),
        selection(backend, &protocol, "card", json!({"field": {"key": reference, "value": [{"op": "eq", "value": unknown}]}})),
    ]
}

pub(super) fn verified(results: &[String]) -> bool {
    if results.len() < 15 { return false; }
    let protocol = delivery(results);
    let c = &protocol["columns"];
    let reference = c["ref"].as_str().unwrap_or("ref");
    let price = c["price"].as_str().unwrap_or("prix_ttc");
    let energy = c["energy"].as_str().unwrap_or("energie");
    let status = c["price_status"].as_str().unwrap_or("prix_statut");
    let requested = |r: &&Value| r[energy] == "GAZOLE" && r[price].as_f64().is_some_and(|p| p < 15000.0);
    let initial = records(&results[10]);
    let filtered = records(&results[12]);
    let card = records(&results[13]);
    let unknown = records(&results[14]);
    let wanted: Vec<_> = initial.iter().map(|r| r[reference].to_string()).collect();
    let got: Vec<_> = filtered.iter().map(|r| r[reference].to_string()).collect();
    !got.is_empty() && initial.len() < filtered.len() && filtered.iter().all(requested)
        && wanted.iter().all(|r| got.contains(r))
        && card.len() == 1 && card[0][reference] == filtered[0][reference]
        && unknown.len() == 1 && unknown[0][price].is_null() && unknown[0][status] == "sur demande"
}

/// The model rewrites the ticket it actually read, preserving all header fields.
pub(super) fn closure_content(results: &[String]) -> String {
    let body = results.get(8).map(String::as_str).unwrap_or("").lines().filter_map(|line| {
        let (number, content) = line.split_once('|')?;
        if number.len() != 5 || !number.chars().all(|c| c.is_ascii_digit()) { return None; }
        Some(content.strip_prefix(' ').unwrap_or(content))
    }).collect::<Vec<_>>().join("\n");
    format!("{}\n\n## Preuves de résolution\n\nFiltre corrigé et fiches ouverts par les vrais outils :\n{}\n{}\n{}\n", body.replace("- **État** : ouvert", "- **État** : résolu"), results[12], results[13], results[14])
}
