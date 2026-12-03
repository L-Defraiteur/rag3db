//! **A graph's question returns the call, and its answer resumes it** (the MCP path of a graph's questions, Lucie's
//! « voie 1 », 1 December 2026). A `/call` whose tool asks (`AskNode`) plays its graph on a thread of its own, with a
//! question box that tells the caller: the call gives the hand back at once with `{status: "question", question,
//! choices, handle}`, the run waiting for its answer in the registry. `POST /questions/answer {handle, answer}` checks
//! the answer against the declared choices, gives it to the run, and waits for the call's next event: its result, or
//! the next question with a new handle.

use std::collections::HashMap;
use std::path::Path;
use std::sync::{mpsc, Arc, Mutex, OnceLock};

use serde_json::{json, Value};

use super::DaemonHost;
use crate::dataflow::ask_node::{QuestionBox, SharedQuestionBox};

/// What a call running on its own thread tells its caller.
enum CallEvent {
    Question(Value),
    Done(Value),
}

/// The question box of such a call: each question goes to the caller.
struct ChannelBox {
    sender: Mutex<mpsc::Sender<CallEvent>>,
    /// Opaque public call identity, independent of the registry's process-local counter.
    public_prefix: String,
}

impl ChannelBox {
    fn put(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>, within: Option<std::time::Duration>) -> Result<(), String> {
        let mut q = json!({
            "handle": format!("{}:{handle}", self.public_prefix), "registry_handle": handle,
            "question": question, "choices": choices, "default": default,
        });
        if let Some(within) = within { q["within_s"] = json!(within.as_secs()); }
        self.sender.lock().map_err(|e| e.to_string())?.send(CallEvent::Question(q)).map_err(|_| "the caller is gone".to_string())
    }
}

impl QuestionBox for ChannelBox {
    fn ask(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>) -> Result<(), String> {
        self.put(handle, question, choices, default, None)
    }
    fn ask_within(&self, handle: &str, question: &str, choices: &[String], default: Option<&Value>, within: std::time::Duration) -> Result<(), String> {
        self.put(handle, question, choices, default, Some(within))
    }
}

/// A call waiting for the answer to its question: its next events, and the choices the answer is checked against.
struct Waiting {
    events: mpsc::Receiver<CallEvent>,
    choices: Vec<String>,
    registry_handle: String,
}

/// The calls waiting for an answer, by the handle of their question.
/// Keyed by the host's registry and the handle: two hosts in one process (tests) each have their `#q`.
fn waiting() -> &'static Mutex<HashMap<(usize, String), Waiting>> {
    static WAITING: OnceLock<Mutex<HashMap<(usize, String), Waiting>>> = OnceLock::new();
    WAITING.get_or_init(Default::default)
}

/// The call's next event: its answer when it ends; its question, kept by its handle, when it asks.
fn next_event(registry: usize, events: mpsc::Receiver<CallEvent>) -> Value {
    match events.recv() {
        Ok(CallEvent::Done(answer)) => answer,
        Ok(CallEvent::Question(q)) => {
            let handle = q["handle"].as_str().unwrap_or_default().to_string();
            let registry_handle = q["registry_handle"].as_str().expect("the channel supplies the internal question identity").to_string();
            let choices = q["choices"].as_array().map(|c| c.iter().filter_map(|x| x.as_str().map(str::to_string)).collect()).unwrap_or_default();
            waiting().lock().unwrap_or_else(|p| p.into_inner()).insert((registry, handle), Waiting { events, choices, registry_handle });
            json!({ "ok": true, "result": {
                "status": "question", "question": q["question"], "choices": q["choices"], "default": q["default"], "handle": q["handle"],
                "within_s": q["within_s"],
                "answer_with": "POST /questions/answer {handle, answer}, or the tool answer_question",
            } })
        }
        Err(_) => json!({ "ok": false, "error": "the call ended without giving its result" }),
    }
}

impl DaemonHost {
    /// The key of this host's registry in the table of the waiting calls.
    fn registry_key(&self) -> usize {
        Arc::as_ptr(&self.background) as usize
    }

    /// Whether the tool's graph asks a question (`AskNode`).
    pub(super) fn tool_asks(&self, manifest: &Path, name: &str) -> bool {
        self.hosted(manifest).ok().and_then(|h| self.with_backend(&h, |b| b.prepared().tool_uses_node(name, "AskNode")).ok()).unwrap_or(false)
    }

    /// The call, on a thread of its own, giving the hand back at its first question or at its end.
    pub(super) fn call_with_questions(&self, session: Option<&str>, manifest: &Path, name: &str, arguments: Value) -> Value {
        let Some(host) = self.soi.get().and_then(std::sync::Weak::upgrade) else {
            return self.call_sans_delai(session, manifest, name, arguments);
        };
        // Generate a public identity BEFORE starting any graph. This is only an
        // identifier: no user authentication token is read, written or renewed.
        let identity = match crate::daemon_lifecycle::new_token() {
            Ok(identity) => identity,
            Err(error) => return json!({"ok": false, "error": format!("the question call could not be identified: {error}")}),
        };
        let (tx, rx) = mpsc::channel();
        let qbox: SharedQuestionBox = Arc::new(ChannelBox { sender: Mutex::new(tx.clone()), public_prefix: format!("#question-{identity}") });
        let (session, manifest, name) = (session.map(str::to_string), manifest.to_path_buf(), name.to_string());
        let thread = format!("call-{name}");
        let spawned = std::thread::Builder::new().name(thread).spawn(move || {
            let answer = crate::backend::with_question_box(Some(qbox), || host.call_sans_delai(session.as_deref(), &manifest, &name, arguments));
            let _ = tx.send(CallEvent::Done(answer));
        });
        if let Err(e) = spawned {
            return json!({ "ok": false, "error": format!("the call could not start: {e}") });
        }
        next_event(self.registry_key(), rx)
    }

    /// `answer_question {handle, answer}`, the tool's arguments, for a teammate as for an MCP caller.
    pub fn answer_question_call(&self, arguments: &Value) -> Value {
        match arguments["handle"].as_str().filter(|h| !h.is_empty()) {
            Some(h) => self.answer_question(h, arguments["answer"].clone()),
            None => json!({ "ok": false, "error": "answer_question: « handle » is expected, the one the call gave back with its question" }),
        }
    }

    /// **An answer to a call's question**: checked against its choices, given to the waiting run; the call's next event.
    pub fn answer_question(&self, handle: &str, answer: Value) -> Value {
        let Some(w) = waiting().lock().unwrap_or_else(|p| p.into_inner()).remove(&(self.registry_key(), handle.to_string())) else {
            // Lost means that no continuation is resolvable in THIS host. It
            // does not invent a durable history, nor promise to resume a run.
            return json!({ "ok": false, "error_kind": "lost", "resumed": false,
                "error": format!("no question « {handle} » is waiting in this host: answered already, past its delay, unknown, or lost when the host restarted; the run was not resumed") });
        };
        if !w.choices.is_empty() {
            let given = answer.as_str().map(str::to_string).unwrap_or_else(|| answer.to_string());
            if !w.choices.contains(&given) {
                let choices = w.choices.join(", ");
                waiting().lock().unwrap_or_else(|p| p.into_inner()).insert((self.registry_key(), handle.to_string()), w);
                return json!({ "ok": false, "error": format!("« {given} » is not among the choices of « {handle} »: {choices}") });
            }
        }
        if let Err(e) = self.background.answer(&w.registry_handle, answer) {
            return json!({ "ok": false, "error": e });
        }
        next_event(self.registry_key(), w.events)
    }
}
