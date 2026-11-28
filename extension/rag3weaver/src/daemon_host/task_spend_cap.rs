//! **A task's spending cap, read during its turn** (28 Nov 2026: the base measure spent 2.71 $ for a cap of 2 $, read
//! only between two runs). The table `templates/teammate/graphs/task_spend_cap.json` (the user's own file of that name
//! under her configuration takes its place) gives `max_usd`; the host signs the teammate's model calls with their task
//! in the ledger (`teammate:<backend>/<task>`), and each work tool of the turn reads what the task spent this month.

use std::sync::Arc;

use serde::Deserialize;

use super::DaemonHost;

const USER_TABLE: &str = "templates/teammate/graphs/task_spend_cap.json";
const SHIPPED_TABLE: &str = include_str!("../../templates/teammate/graphs/task_spend_cap.json");

#[derive(Deserialize)]
struct Table {
    #[serde(default = "on")]
    on: bool,
    max_usd: f64,
}

fn on() -> bool {
    true
}

/// **The cap of one task**: its amount, the session its calls are signed with, and the ledger that counts them.
pub(crate) struct TaskSpendCap {
    pub max_usd: f64,
    pub session: String,
    ledger: Arc<crate::usage_ledger::Ledger>,
}

impl TaskSpendCap {
    /// What the task spent this month, when it is at or past its cap.
    pub(crate) fn over(&self) -> Option<f64> {
        let spent = self.ledger.spent_by_session(&self.session);
        (spent >= self.max_usd).then_some(spent)
    }
}

/// The session a task's model calls are signed with in the ledger.
pub(crate) fn task_session(parent: &str, task: &str) -> String {
    format!("teammate:{parent}/{task}")
}

impl DaemonHost {
    /// **The cap of a task whose turn starts now**: the user's table when she has one, the shipped one otherwise;
    /// `None` when it is off, or when no table reads (said on stderr).
    pub(crate) fn task_spend_cap(&self, parent: &str, task: &str) -> Option<Arc<TaskSpendCap>> {
        let read = |text: &str| -> Result<Option<f64>, String> {
            let t: Table = serde_json::from_str(text).map_err(|e| format!("task_spend_cap.json : {e}"))?;
            if !t.max_usd.is_finite() || t.max_usd < 0.0 {
                return Err(format!("task_spend_cap.json : max_usd {} is not an amount", t.max_usd));
            }
            Ok(t.on.then_some(t.max_usd))
        };
        let user = self.racines_de_code().ok().and_then(|r| std::fs::read_to_string(r.config.join(USER_TABLE)).ok()).filter(|t| !t.trim().is_empty());
        let max = match user.as_deref().map(read) {
            Some(Ok(m)) => m,
            Some(Err(e)) => {
                eprintln!("[équipier] {e} : la table livrée s'applique");
                read(SHIPPED_TABLE).ok().flatten()
            }
            None => read(SHIPPED_TABLE).map_err(|e| eprintln!("[équipier] livrée : {e}")).ok().flatten(),
        }?;
        Some(Arc::new(TaskSpendCap { max_usd: max, session: task_session(parent, task), ledger: self.ledger() }))
    }
}
