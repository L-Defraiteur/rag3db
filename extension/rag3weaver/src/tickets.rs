//! **A repository's tickets, for the board** (29 November 2026, lot A of the hive's home). Not yet written: the witness
//! comes first.
use serde_json::{json, Value};
use std::path::Path;

/// The table a ticket's header reads by.
pub struct TicketTable;

impl TicketTable {
    pub fn shipped() -> Result<Self, String> {
        Ok(TicketTable)
    }
}

/// The open tickets of a repository.
pub fn open_tickets(_repo: &Path, _table: &TicketTable) -> Value {
    json!({ "tickets": [], "misfiled": [] })
}

#[cfg(test)]
#[path = "tickets_tests.rs"]
mod tests;
