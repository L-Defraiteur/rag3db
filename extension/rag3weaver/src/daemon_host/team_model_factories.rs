//! The disposable IDE bench's model boundary: pinned role sources, checked before connection,
//! then the returned client's identity checked on every call, outside the shared capture gate.
use crate::daemon_host::chat::{ChatModel, ModeleNomme};
use crate::daemon_host::navigateur::film::CaptureGate;
use crate::llm::{Finish, GenOptions, Llm, LlmError, TokenSink, Turn, Usage};
use crate::model_source::{Capability, ModelSource};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub(crate) struct Factories {
    pub gate: CaptureGate,
    pub events: Arc<Mutex<Vec<Value>>>,
    expected: BTreeMap<String, ModelSource>,
}

fn now() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}

impl Factories {
    pub fn new(gate: CaptureGate, expected: BTreeMap<String, ModelSource>) -> Self {
        Self {
            gate,
            expected,
            events: Default::default(),
        }
    }

    fn record(&self, role: &str, phase: &str, source: &ModelSource, ok: bool) {
        self.events
            .lock()
            .unwrap()
            .push(json!({"role":role,"phase":phase,"model":source.model,
            "source_blake3":blake3::hash(&serde_json::to_vec(source).unwrap()).to_hex().to_string(),
            "ok":ok,"at_ns":now()}));
    }

    pub fn verify(&self, role: &str, source: &ModelSource) -> Result<(), String> {
        let ok = self.expected.get(role) == Some(source);
        self.record(role, "resolved_before_factory", source, ok);
        if ok {
            Ok(())
        } else {
            Err(format!(
                "model identity refused for {role}: resolved source differs from the pinned role"
            ))
        }
    }

    fn protect(&self, role: &str, source: &ModelSource, model: Arc<dyn Llm>) -> Arc<dyn Llm> {
        Arc::new(Identity {
            owner: self.clone(),
            role: role.to_string(),
            source: source.clone(),
            inner: self.gate.protect(model),
        })
    }

    pub fn chat(&self, inner: ChatModel) -> ChatModel {
        let owner = self.clone();
        Arc::new(move |prepared| {
            let source = prepared
                .manifest
                .models
                .get(&Capability::Llm)
                .ok_or("orchestrator has no declared default model")?;
            owner.verify("orchestrator", source)?;
            let model = inner(prepared)?;
            Ok(owner.protect("orchestrator", source, model))
        })
    }

    fn campaign_model(
        &self,
        campaign: &super::campaign::Campaign,
        source: &ModelSource,
        vertex: super::campaign::Vertex,
    ) -> Result<Arc<dyn Llm>, String> {
        let role = self
            .expected
            .iter()
            .find(|(_, s)| *s == source)
            .map(|(r, _)| r.clone())
            .ok_or("campaign source has no pinned role")?;
        let owner = self.clone();
        let checked = Arc::new(move |s: &ModelSource, p: &str, l: &str, m: &str| {
            let client = vertex(s, p, l, m)?;
            let ok = client.name() == s.model;
            owner.record(&role, "connected_identity_before_generate", s, ok);
            if !ok {
                return Err(
                    "campaign constructed client model differs from its pinned source".into(),
                );
            }
            Ok(client)
        });
        campaign.model(source, checked)
    }

    /// The host and BOTH model factories share the explicit prospective Ledger, outside disposable homes.
    pub(super) fn campaign_host(
        &self,
        host: crate::daemon_host::DaemonHost,
        campaign: super::campaign::Campaign,
        vertex: super::campaign::Vertex,
    ) -> crate::daemon_host::DaemonHost {
        let chat_owner = self.clone();
        let named_owner = self.clone();
        let chat_campaign = campaign.clone();
        let chat_vertex = vertex.clone();
        let chat = self.chat(Arc::new(move |prepared| {
            let source = prepared
                .manifest
                .models
                .get(&Capability::Llm)
                .ok_or("campaign chat source absent")?;
            chat_owner.campaign_model(&chat_campaign, source, chat_vertex.clone())
        }));
        let ledger = campaign.ledger();
        let named = self.named(Arc::new(move |source| {
            named_owner.campaign_model(&campaign, source, vertex.clone())
        }));
        host.with_ledger((*ledger).clone())
            .with_chat_model(chat)
            .with_modele_nomme(named)
    }

    /// A real-path assembly remains fail-closed while the inventory certificate is UNKNOWN.
    pub(super) fn pending_real_host(
        &self,
        host: crate::daemon_host::DaemonHost,
    ) -> crate::daemon_host::DaemonHost {
        self.campaign_host(
            host,
            super::campaign::Campaign::real_pending(),
            super::campaign::vertex_from_env(),
        )
    }

    pub fn named(&self, inner: ModeleNomme) -> ModeleNomme {
        let owner = self.clone();
        Arc::new(move |source| {
            // Names only choose a candidate role. Its complete source still has to match.
            let role = owner
                .expected
                .iter()
                .find(|(_, s)| s.name == source.name && s.model == source.model)
                .map(|(r, _)| r.as_str());
            let Some(role) = role else {
                owner.record("unassigned", "resolved_before_factory", source, false);
                return Err("named model is not a pinned role".into());
            };
            owner.verify(role, source)?;
            let model = inner(source)?;
            Ok(owner.protect(role, source, model))
        })
    }
}

struct Identity {
    owner: Factories,
    role: String,
    source: ModelSource,
    inner: Arc<dyn Llm>,
}

impl Llm for Identity {
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(Finish, Usage), LlmError> {
        let ok = self.inner.name() == self.source.model;
        self.owner
            .record(&self.role, "identity_before_generate", &self.source, ok);
        if !ok {
            return Err(LlmError::Model(format!(
                "model identity refused for {}: client {} != resolved {}",
                self.role,
                self.inner.name(),
                self.source.model
            )));
        }
        self.inner.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize {
        self.inner.context_len()
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
}
