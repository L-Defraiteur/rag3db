//! Compose the existing search capability over authorized, already filtered current ticket sources.
use super::TicketTools;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

impl TicketTools<'_> {
    pub(super) fn search(&self, args: &Value) -> Result<Value, String> {
        let searcher = self.searcher.as_ref().ok_or("hybrid ticket search is unavailable in this build/context")?;
        args["query"].as_str().filter(|s| !s.trim().is_empty()).ok_or("search_tickets requires a nonempty question or exact term")?;
        // Every business predicate is evaluated BEFORE the corpus is built, not after top-k.
        let mut selection = self.select(args, true)?;
        if selection.get("error").is_some() { return Ok(selection); }
        let snapshot = selection.clone();
        let rows = selection["tickets"].as_array().ok_or("ticket selection is not an array")?;
        let mut by_path = BTreeMap::new();
        let mut sources = Vec::new();
        for row in rows {
            let path = row["path"].as_str().ok_or("ticket has no source path")?;
            let text = std::fs::read_to_string(crate::tickets::ticket_source(&self.root, path)?).map_err(|e| e.to_string())?;
            if row["source_hash"] != crate::hash::content_hash(&text) {
                return Ok(json!({"ok":false,"code":"ticket_sources_changed","error":"a ticket changed after selection; search the current sources again"}));
            }
            by_path.insert(path.to_string(), (row.clone(), text.clone()));
            sources.push((path.to_string(), text));
        }
        let mut options = args.clone();
        options["format"] = json!("json");
        let raw = searcher.search(&sources, &options)?;
        let mut found: Value = serde_json::from_str(&raw).map_err(|e| format!("ticket search receipt: {e}"))?;
        let passages = found["passages"].as_array_mut().ok_or("ticket search did not return passages")?;
        let mut ranked_rows = Vec::new();
        let mut seen = HashSet::new();
        for passage in passages {
            let path = passage["path"].as_str().ok_or("search passage has no source")?.to_string();
            let (row, text) = by_path.get(&path).ok_or("search passage is outside the authorized filtered ticket corpus")?;
            let start = passage["start_line"].as_u64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n > 0).ok_or("search passage has invalid lines")?;
            let end = passage["end_line"].as_u64().and_then(|n| usize::try_from(n).ok()).filter(|n| *n >= start).ok_or("search passage has invalid lines")?;
            let lines: Vec<_> = text.lines().collect();
            if end > lines.len() || passage["text"].as_str() != Some(lines[start-1..end].join("\n").as_str()) {
                return Err("search passage does not match the selected source version".into());
            }
            passage["id"] = row["id"].clone();
            passage["source_hash"] = row["source_hash"].clone();
            if seen.insert(path) { ranked_rows.push(row.clone()); }
        }
        // Re-evaluate the same current declaration, source versions and all eligibility predicates.
        // A changed corpus is not published as old text under a new hash; no unbounded retry.
        if self.select(args, true)? != snapshot {
            return Ok(json!({"ok":false,"code":"ticket_sources_changed","error":"ticket versions, filters or effective board membership changed during ranking; search again"}));
        }
        found["unit"] = json!("passages");
        found["distinct_tickets_returned"] = json!(ranked_rows.len());
        found["unsearched_unknown_tickets"] = json!(selection["unknown_tickets"].as_array().map_or(0, Vec::len));
        selection["tickets"] = json!(ranked_rows);
        selection["search"] = found;
        Ok(selection)
    }
}
