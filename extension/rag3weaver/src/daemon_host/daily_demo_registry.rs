//! The bench's persistent synthetic demo ledger. No B2 scope or provider is installed here.
use crate::llm::{Finish, GenOptions, Llm, LlmError, TokenSink, Turn, Usage};
use crate::model_source::ModelSource;
use crate::usage_ledger::{attribute, Caller, Ledger, MeteredLlm, Prices};
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

#[derive(Clone)]
pub(super) struct DemoRegistry {
    root: PathBuf,
}

pub(super) fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
}

fn fixture_prices() -> Value {
    json!({"currency":"USD","monthly_cap":100,"daily_cap":10,"free_private_hosts":false,
    "about":"synthetic demo only: 0.5 USD per output token, no actual provider", "prices": {
        "scripted-orchestrator":[{"from":"2026-01-01","input":0,"output":500000}],
        "scripted-analyst":[{"from":"2026-01-01","input":0,"output":500000}],
        "scripted-auxiliary":[{"from":"2026-01-01","input":0,"output":500000}]
    }})
}

impl DemoRegistry {
    pub fn open(root: &Path) -> Result<Self, String> {
        std::fs::create_dir_all(root).map_err(|e| e.to_string())?;
        let path = root.join("prices.json");
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                serde_json::to_writer_pretty(&mut file, &fixture_prices())
                    .map_err(|e| e.to_string())?;
                file.write_all(b"\n")
                    .and_then(|_| file.sync_all())
                    .map_err(|e| e.to_string())?;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e.to_string()),
        }
        let this = Self {
            root: root.to_path_buf(),
        };
        this.state()?;
        Ok(this)
    }

    pub fn ledger(&self) -> Ledger {
        Ledger::new(self.root.join("usage"), self.root.join("prices.json"))
    }

    /// The remaining amount comes only from the ledger, with no unpriced/corrupt call treated as zero.
    pub fn state(&self) -> Result<Value, String> {
        let ledger = self.ledger();
        let prices = Prices::load(&ledger.prices_path)?;
        let expected: Prices =
            serde_json::from_value(fixture_prices()).map_err(|e| e.to_string())?;
        if prices != expected {
            return Err("demo ledger policy changed: USD daily10, monthly100 and synthetic tariffs must stay pinned".into());
        }
        let today = day();
        let spent = ledger.spent(&prices, &today[..7]);
        if !spent.unreadable.is_empty() || !spent.unpriced.is_empty() {
            return Err("demo spending UNKNOWN: unreadable or unpriced ledger".into());
        }
        let (calls, bad) = ledger.calls(&prices, &today[..7]);
        if calls.iter().any(|c| c.line.kind == "reserve" && !c.open) {
            return Err("demo spending UNKNOWN: abandoned reservation without settlement".into());
        }
        if !bad.is_empty()
            || calls
                .iter()
                .any(|c| c.tokens.is_none() || c.cost.is_none() || c.line.free)
        {
            return Err(
                "demo spending UNKNOWN: call has no priced usage/bound or is incorrectly free"
                    .into(),
            );
        }
        let used = ledger.spent_on_day(&prices, &today);
        if !used.is_finite() || used > 10.0 {
            return Err(format!("demo daily spending exceeds its cap: {used}"));
        }
        Ok(
            json!({"utc_day":today,"currency":"USD","daily_cap":10.0,"spent":used,"remaining":10.0-used,
            "open_reservations":spent.open,"ledger":ledger.month_path(&day()[..7])}),
        )
    }

    /// The trusted synthetic controller supplies the actor; it cannot inherit a human exemption.
    pub fn meter(
        &self,
        source: &ModelSource,
        actor: Caller,
        model: Arc<dyn Llm>,
    ) -> Result<Arc<dyn Llm>, String> {
        if actor.human || actor.agent.is_empty() || actor.session.is_empty() || actor.run.is_empty()
        {
            return Err("demo model needs a non-human controller agent/session/run".into());
        }
        Ok(Arc::new(DemoMeter {
            demo: self.clone(),
            actor,
            // Exactly one ordinary reservation. No Scope.reserve stacked around MeteredLlm.
            inner: MeteredLlm::new(
                model,
                Arc::new(self.ledger()),
                &source.model,
                "synthetic-demo",
                true,
            ),
        }))
    }
}

struct DemoMeter {
    demo: DemoRegistry,
    actor: Caller,
    inner: MeteredLlm,
}
impl Llm for DemoMeter {
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(Finish, Usage), LlmError> {
        self.demo.state().map_err(LlmError::Model)?;
        let _actor = attribute(self.actor.clone());
        self.inner.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize {
        self.inner.context_len()
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
}
