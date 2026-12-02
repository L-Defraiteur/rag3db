//! Admission of model calls after capture has produced a durable frame and encoded it.
//! Used by the bench, not a budget or a substitute for the agents' accounting.
use crate::llm::{Finish, GenOptions, Llm, LlmError, TokenSink, Turn, Usage};
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::sync::{Arc, Mutex};

#[derive(Default)]
struct State {
    ready: Option<Value>,
    failure: Option<String>,
}

#[derive(Clone, Default)]
pub(crate) struct CaptureGate(Arc<Mutex<State>>);

pub(super) fn digest(path: &Path) -> Result<String, String> {
    std::fs::read(path)
        .map(|b| blake3::hash(&b).to_hex().to_string())
        .map_err(|e| format!("{}: {e}", path.display()))
}

pub(super) fn now_ns() -> String {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos()
        .to_string()
}

impl CaptureGate {
    pub(super) fn fail(&self, why: impl Into<String>) {
        self.0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .failure
            .get_or_insert(why.into());
    }

    pub(super) fn failure(&self) -> Option<String> {
        self.0
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .failure
            .clone()
    }

    pub(super) fn ready(&self, receipt: Value) {
        self.0.lock().unwrap_or_else(|p| p.into_inner()).ready = Some(receipt);
    }

    /// Wrap every model factory used by the attempt, including child/auxiliary roles.
    pub(crate) fn protect(&self, model: Arc<dyn Llm>) -> Arc<dyn Llm> {
        Arc::new(Captured {
            gate: self.clone(),
            model,
        })
    }

    fn admit(&self, model: &str) -> Result<(), String> {
        let mut state = self.0.lock().unwrap_or_else(|p| p.into_inner());
        if let Some(why) = &state.failure {
            return Err(why.clone());
        }
        let receipt = state
            .ready
            .clone()
            .ok_or("capture not ready: no durable frame and encoder receipt")?;
        let result = (|| {
            for key in ["frame", "probe"] {
                let p = Path::new(
                    receipt[key]["path"]
                        .as_str()
                        .ok_or("invalid capture receipt")?,
                );
                if digest(p)?
                    != receipt[key]["blake3"]
                        .as_str()
                        .ok_or("invalid frame digest")?
                {
                    return Err(format!("capture lost: {key} no longer matches its receipt"));
                }
            }
            let root = Path::new(
                receipt["directory"]
                    .as_str()
                    .ok_or("invalid capture directory")?,
            );
            let ready_path = root.join("capture-ready.json");
            let recorded: Value =
                serde_json::from_slice(&std::fs::read(&ready_path).map_err(|e| e.to_string())?)
                    .map_err(|e| e.to_string())?;
            if recorded != receipt {
                return Err("capture lost: readiness receipt changed".into());
            }
            let mut log = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(root.join("model-admissions.jsonl"))
                .map_err(|e| e.to_string())?;
            writeln!(log, "{}", json!({"model":model,"before_provider_ns":now_ns(),"ready_blake3":digest(&ready_path)?})).map_err(|e| e.to_string())?;
            log.sync_data().map_err(|e| e.to_string())
        })();
        if let Err(why) = &result {
            state.failure = Some(why.clone());
        }
        result
    }
}

struct Captured {
    gate: CaptureGate,
    model: Arc<dyn Llm>,
}

impl Llm for Captured {
    fn generate(
        &self,
        turns: &[Turn],
        opts: &GenOptions,
        sink: &mut dyn TokenSink,
    ) -> Result<(Finish, Usage), LlmError> {
        self.gate
            .admit(self.model.name())
            .map_err(LlmError::Model)?;
        self.model.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize {
        self.model.context_len()
    }
    fn name(&self) -> &str {
        self.model.name()
    }
}
