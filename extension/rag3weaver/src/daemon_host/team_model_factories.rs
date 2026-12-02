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
pub(super) struct Factories {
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
