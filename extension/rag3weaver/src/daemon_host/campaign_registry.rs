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
    certificate_sha256: Option<String>,
    banc_declaration_sha256: Option<String>,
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
            certificate_sha256: None,
            banc_declaration_sha256: None,
        }
    }
    /// Lucie's explicit opening and the bench's closed list of its own launches, distinct from G's global inventory.
    pub fn from_banc_declaration(base: &Path, bytes: &[u8], sha256: &str) -> Result<Self, String> {
        use sha2::Digest;
        let actual=format!("{:x}",sha2::Sha256::digest(bytes));
        if actual!=sha256 { return Err("Banc opening fingerprint differs".into()); }
        let v:Value=serde_json::from_slice(bytes).map_err(|e|format!("Banc opening: {e}"))?;
        if v["schema"]!="banc-day-opening-v1" || v["authority"]!="Lucie" || v["day_utc"]!=day()
            || v["currency"]!="USD" || v["initial_usd"]!=10 || v["only_banc_spends"]!=true
            || v["our_launches_complete"]!=true || v["decision"].as_str().is_none_or(str::is_empty) {
            return Err("Banc opening lacks explicit day/authority/closed own launches".into());
        }
        let number=|x:&Value| x.as_f64().filter(|n|n.is_finite()&&*n>=0.).ok_or("Banc opening contains unknown cost".to_string());
        let launches=v["our_launches"].as_array().ok_or("Banc own launch list missing")?;
        let(mut spent,mut held)=(0.,0.);
        for launch in launches {
            if launch["id"].as_str().is_none_or(str::is_empty) || !launch["paid"].is_boolean() {return Err("Banc launch identity missing".into());}
            let s=number(&launch["spent_usd"])?;let h=number(&launch["held_usd"])?;
            if launch["paid"]==false && s+h!=0. {return Err("local double cannot carry real spend".into());}
            spent+=s;held+=h;
        }
        if (number(&v["our_prior_spent_usd"])?-spent).abs()>1e-12
            ||(number(&v["our_prior_held_usd"])?-held).abs()>1e-12 || !((spent+held).is_finite()) {
            return Err("Banc own ledger totals disagree with opening".into());
        }
        let mut c=Self::new(base,Some(Opening{day:day(),upper_spent:spent,upper_held:held,exclusive:true}));
        c.banc_declaration_sha256=Some(actual);Ok(c)
    }
    pub fn ledger(&self) -> Arc<Ledger> {
        self.ledger.clone()
    }
    /// Lookup never initializes the live registry. UNKNOWN remains until G's real certificate is validated.
    pub fn real_pending() -> Self {
        Self::new(Path::new(REAL_BASE), None)
    }

    /// G's certificate is supplied by its immutable artifact and an independently known SHA256.
    /// A prospective empty directory is never a certificate and UNKNOWN/NULL never become zeros.
    pub fn from_inventory(
        base: &Path,
        bytes: &[u8],
        expected_sha256: &str,
    ) -> Result<Self, String> {
        use sha2::Digest;
        let actual = format!("{:x}", sha2::Sha256::digest(bytes));
        if actual != expected_sha256 {
            return Err("campaign spending UNKNOWN: inventory fingerprint differs".into());
        }
        let v: Value = serde_json::from_slice(bytes)
            .map_err(|e| format!("campaign spending UNKNOWN: inventory JSON: {e}"))?;
        if v["schema_version"] != 1
            || v["day_utc"] != day()
            || v["currency"] != "USD"
            || v["campaign_cap_usd"] != 10
            || v["verdict"] != "KNOWN"
            || v["coverage"]["status"] != "complete"
            || v["coverage"]["all_paid_launches_enumerated"] != true
            || v["coverage"]["all_writer_routes_attested"] != true
            || v["observed_window"]["common_cutover"] != true
            || v["cutover"]["status"] != "READY"
            || v["cutover"]["prospective_root"].as_str() != base.to_str()
        {
            return Err(
                "campaign spending UNKNOWN: incomplete inventory or exclusive cutover not ready"
                    .into(),
            );
        }
        let cutoff = v["cutover"]["at_utc"]
            .as_str()
            .ok_or("campaign spending UNKNOWN: no UTC cutover")?;
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        if !(cutoff.ends_with('Z') || cutoff.ends_with("+00:00"))
            || cutoff.get(..10) != Some(day().as_str())
            || crate::usage_ledger::iso_secs(cutoff).is_none_or(|t| t > now)
        {
            return Err(
                "campaign spending UNKNOWN: cutover is not a past UTC instant of this day".into(),
            );
        }
        let bound = |key: &str| -> Result<f64, String> {
            v[key]
                .as_f64()
                .filter(|x| x.is_finite() && *x >= 0.0)
                .ok_or_else(|| {
                    format!("campaign spending UNKNOWN: {key} has no finite upper bound")
                })
        };
        let spent = bound("opening_spent_usd")?;
        let held = bound("opening_held_usd")?;
        if !((spent + held).is_finite())
            || v["spent"]["upper_usd"].as_f64() != Some(spent)
            || v["held"]["upper_usd"].as_f64() != Some(held)
            || v["prospective_daily_cap_usd"].as_f64()
                != Some((10.0 - spent - held).clamp(0.0, 10.0))
        {
            return Err("campaign spending UNKNOWN: opening and prospective cap disagree".into());
        }
        let provenance = v["real_ledger_provenance"]
            .as_array()
            .ok_or("campaign spending UNKNOWN: no source provenance")?;
        if provenance.is_empty()
            || v["coverage"]["real_files"].as_u64() != Some(provenance.len() as u64)
            || provenance.iter().any(|p| {
                p["path"].as_str().is_none_or(str::is_empty)
                    || p["sha256"]
                        .as_str()
                        .is_none_or(|h| h.len() != 64 || !h.bytes().all(|b| b.is_ascii_hexdigit()))
            })
        {
            return Err("campaign spending UNKNOWN: source provenance incomplete".into());
        }
        let mut campaign = Self::new(
            base,
            Some(Opening {
                day: day(),
                upper_spent: spent,
                upper_held: held,
                exclusive: true,
            }),
        );
        campaign.certificate_sha256 = Some(actual);
        Ok(campaign)
    }

    pub fn real_from_inventory(bytes: &[u8], sha256: &str) -> Result<Self, String> {
        let host = std::fs::read_to_string("/proc/sys/kernel/hostname")
            .map_err(|e| format!("campaign spending UNKNOWN: host identity: {e}"))?;
        if !host.trim().eq_ignore_ascii_case("luciepc") {
            return Err("campaign spending UNKNOWN: real demos run on luciepc only".into());
        }
        Self::from_inventory(Path::new(REAL_BASE), bytes, sha256)
    }

    pub fn state(&self) -> Result<Value, String> {
        if self.ledger.dir == Path::new(REAL_BASE).join("usage")
            && self.certificate_sha256.is_none()
            && self.banc_declaration_sha256.is_none()
        {
            return Err(
                "campaign spending UNKNOWN: real path requires a verified inventory certificate"
                    .into(),
            );
        }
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
            json!({"utc_day":today,"daily_limit":10,"certificate_sha256":self.certificate_sha256,"banc_declaration_sha256":self.banc_declaration_sha256,"opening_upper_spent":opening.upper_spent,"opening_upper_held":opening.upper_held,"prospective_allowance":allowance,"prospective_spent_and_held":prospective,"remaining":(allowance-prospective).max(0.0),"ledger":self.ledger.month_path(&today[..7])}),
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
        ).without_retry())
    })
}

#[path = "campaign_registry_tests.rs"]
mod tests;
