//! The bench's prospective campaign authority: one explicit Ledger, no opening balance invented.
//! G owns coverage/cutover; the existing ledger owns the atomic prospective reservations.
use crate::llm::{Finish, GenOptions, Llm, LlmError, ReasoningEffort, TokenSink, Turn, Usage};
use crate::model_source::{ModelSource, Provider};
use crate::openai_llm::OpenAiLlm;
use crate::usage_ledger::{Ledger, Prices};
use serde_json::{json, Value};
use std::path::Path;
use std::sync::{Arc, OnceLock};

pub(super) const MODEL: &str = "deepseek-ai/deepseek-v4.1-flash-maas";
pub(super) const REAL_BASE: &str = "/home/lucied/.local/state/rag3weaver/demo-campaign";
pub(super) type Vertex =
    Arc<dyn Fn(&ModelSource, &str, &str, &str) -> Result<OpenAiLlm, String> + Send + Sync>;

/// Validated coverage/cutover data, never inferred from an empty prospective folder.
/// The adapter of G's real certificate remains pending; fixtures supply explicit synthetic bounds.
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

pub(super) fn day() -> String {
    crate::usage_ledger::utc_day(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64,
    )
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
    /// Lookup never initializes the live registry. UNKNOWN remains until G's real certificate is validated.
    pub fn real_pending() -> Self {
        Self::new(Path::new(REAL_BASE), None)
    }

    pub fn state(&self) -> Result<Value, String> {
        let opening = self
            .opening
            .as_ref()
            .ok_or("campaign spending UNKNOWN: opening inventory not covered")?;
        let today = day();
        if opening.day != today
            || !opening.exclusive
            || [opening.upper_spent, opening.upper_held]
                .iter()
                .any(|v| !v.is_finite() || *v < 0.0)
        {
            return Err(
                "campaign spending UNKNOWN: UTC coverage/cutover or opening upper bounds invalid"
                    .into(),
            );
        }
        // Pre-cutover reservations remain charged here even if their original PID dies.
        let allowance = (10.0 - opening.upper_spent - opening.upper_held).clamp(0.0, 10.0);
        let prices = Prices::load(&self.ledger.prices_path)?;
        if prices.currency != "USD"
            || prices.free_private_hosts
            || prices
                .daily_cap
                .is_none_or(|v| (v - allowance).abs() > 1e-12)
        {
            return Err("campaign policy refused: prospective daily allowance must account for G's opening spent AND held bounds".into());
        }
        let tariff = prices
            .tariff(MODEL, &today)
            .ok_or("campaign spending UNKNOWN: expected DeepSeek has no current tariff")?;
        let rates = tariff.rates(0);
        if !tariff.tiers.is_empty()
            || [
                rates.input - 0.3,
                rates.cache_write - 0.3,
                rates.cache_read - 0.03,
                rates.output - 1.2,
            ]
            .iter()
            .any(|v| v.abs() > 1e-12)
        {
            return Err("campaign policy refused: expected DeepSeek tariff changed".into());
        }
        let (calls, bad) = self.ledger.calls(&prices, &today[..7]);
        if !bad.is_empty()
            || calls.iter().any(|c| {
                c.cost.is_none()
                    || c.tokens.is_none()
                    || c.line.free
                    || c.line.caller.human
                    || c.line.caller.agent.is_empty()
                    || c.line.caller.session.is_empty()
                    || c.line.caller.run.is_empty()
                    || (c.line.kind == "reserve" && !c.open)
            })
        {
            return Err("campaign spending UNKNOWN: corrupt, unpriced, unattributed or abandoned/unsettled call".into());
        }
        let prospective = self.ledger.spent_on_day(&prices, &today);
        if !prospective.is_finite() || prospective > allowance + 1e-12 {
            return Err("campaign daily allowance exceeded".into());
        }
        Ok(
            json!({"utc_day":today,"daily_limit":10,"opening_upper_spent":opening.upper_spent,"opening_upper_held":opening.upper_held,"prospective_allowance":allowance,"prospective_spent_and_held":prospective,"remaining":(allowance-prospective).max(0.0),"ledger":self.ledger.month_path(&today[..7])}),
        )
    }

    pub fn model(&self, source: &ModelSource, vertex: Vertex) -> Result<Arc<dyn Llm>, String> {
        if source.provider != Provider::Compatible
            || source.protocol.as_deref() != Some("vertex")
            || source.model != MODEL
            || source.params.get("project").map(String::as_str) != Some("lr-hub-472010")
            || source.params.get("location").map(String::as_str) != Some("global")
            || source.reasoning != Some(ReasoningEffort::Medium)
            || source.reasoning_param.as_ref().and_then(|v| v.as_deref())
                != Some("reasoning_effort")
            || source.request_extras.as_ref().is_none_or(|v| !v.is_empty())
        {
            return Err(
                "campaign model refused: expected DeepSeek/Vertex/global/medium contract".into(),
            );
        }
        Ok(Arc::new(LazyCampaignModel {
            campaign: self.clone(),
            source: source.clone(),
            vertex,
            client: OnceLock::new(),
        }))
    }
}

/// No provider object/authentication is constructed until the outer identity/capture gates and campaign state admit.
struct LazyCampaignModel {
    campaign: Campaign,
    source: ModelSource,
    vertex: Vertex,
    client: OnceLock<Result<Arc<dyn Llm>, String>>,
}
impl Llm for LazyCampaignModel {
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(Finish, Usage), LlmError> {
        let state = self.campaign.state().map_err(LlmError::Model)?;
        if state["remaining"].as_f64().unwrap_or(0.0) <= 0.0 {
            return Err(LlmError::Model(
                "campaign daily allowance exhausted before provider construction".into(),
            ));
        }
        let scope = crate::usage_ledger::delegation::current().ok_or_else(|| {
            LlmError::Model("campaign model needs the controller's B2 scope".into())
        })?;
        scope.check().map_err(LlmError::Model)?;
        let caller = scope.caller();
        if caller.human
            || caller.agent.is_empty()
            || caller.session.is_empty()
            || caller.run.is_empty()
        {
            return Err(LlmError::Model(
                "campaign model needs a non-human controller identity".into(),
            ));
        }
        let client = self.client.get_or_init(|| {
            // Exactly ONE MeteredLlm is supplied by the existing connector, with the explicit common Ledger.
            let (client, _) = crate::model_source::connect_llm_with_vertex(
                &self.source,
                self.campaign.ledger(),
                |p, l, m| (self.vertex)(&self.source, p, l, m),
            )?;
            if client.name() != self.source.model {
                return Err(
                    "campaign connected client identity differs from expected model".into(),
                );
            }
            Ok(client)
        });
        match client {
            Ok(client) => client.generate(turns, opts, sink),
            Err(e) => Err(LlmError::Model(e.clone())),
        }
    }
    fn name(&self) -> &str {
        &self.source.model
    }
    fn context_len(&self) -> usize {
        self.source.context_tokens.unwrap_or(32768)
    }
}

/// Capturing this closure does not load credentials or fetch a token. Only an admitted generation calls it.
pub(super) fn vertex_from_env() -> Vertex {
    Arc::new(|_source, project, location, model| {
        let tokens = crate::gcp_auth::TokenSource::from_env()
            .map_err(|e| format!("Vertex credentials: {e}"))?;
        Ok(OpenAiLlm::vertex_with_source(
            project,
            location,
            Arc::new(tokens),
            model,
        ))
    })
}

#[path = "campaign_registry_tests.rs"]
mod tests;
