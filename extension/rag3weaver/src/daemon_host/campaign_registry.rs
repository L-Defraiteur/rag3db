//! The bench's prospective campaign authority. Qualification starts at the existing connector.
use crate::llm::Llm;
use crate::model_source::ModelSource;
use crate::openai_llm::OpenAiLlm;
use crate::usage_ledger::Ledger;
use std::path::Path;
use std::sync::Arc;

pub(super) const MODEL: &str = "deepseek-ai/deepseek-v4.1-flash-maas";
pub(super) const REAL_BASE: &str = "/home/lucied/.local/state/rag3weaver/demo-campaign";
pub(super) type Vertex = Arc<dyn Fn(&str, &str, &str) -> Result<OpenAiLlm, String> + Send + Sync>;

#[derive(Clone)]
pub(super) struct Opening {
    pub day: String,
    pub upper_spent: f64,
    pub upper_held: f64,
    pub exclusive: bool,
}

#[derive(Clone)]
pub(super) struct Campaign {
    ledger: Arc<Ledger>,
    opening: Option<Opening>,
}

impl Campaign {
    pub fn new(base: &Path, opening: Option<Opening>) -> Self {
        Self {
            ledger: Arc::new(Ledger::new(base.join("usage"), base.join("prices.json"))),
            opening,
        }
    }
    pub fn ledger(&self) -> Arc<Ledger> {
        self.ledger.clone()
    }
    pub fn real_pending() -> Self {
        Self::new(Path::new(REAL_BASE), None)
    }
    pub fn model(&self, source: &ModelSource, vertex: Vertex) -> Result<Arc<dyn Llm>, String> {
        // Baseline for the red witnesses: the existing eager connector does not know inventory authority.
        let _ = self
            .opening
            .as_ref()
            .map(|o| (&o.day, o.upper_spent, o.upper_held, o.exclusive));
        crate::model_source::connect_llm_with_vertex(source, self.ledger(), |p, l, m| {
            vertex(p, l, m)
        })
        .map(|(model, _)| model)
    }
}

#[path = "campaign_registry_tests.rs"]
mod tests;
