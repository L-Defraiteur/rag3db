//! Admission and physical completion are distinct; all models are local Callback doubles.
use super::*;
use crate::llm::{CallbackLlm, GenOptions, Llm, MockLlm, StringSink, Turn};
use serde_json::json;
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    mpsc, Arc, Condvar, Mutex,
};

fn caller() -> Caller {
    Caller {
        agent: "offline-controller".into(),
        session: "offline-session".into(),
        run: "offline-root".into(),
        human: false,
    }
}
fn limits() -> Limits {
    Limits {
        max_depth: 1,
        max_usd: 0.1,
        timeout: Duration::from_secs(120),
    }
}
fn ledger() -> (tempfile::TempDir, Arc<Ledger>) {
    let d = tempfile::tempdir().unwrap();
    let prices = d.path().join("prices.json");
    std::fs::write(&prices,json!({"currency":"USD","monthly_cap":100,"prices":{"offline":[{"from":"2020-01-01","input":0,"output":1}]}}).to_string()).unwrap();
    let ledger = Arc::new(Ledger::new(d.path().join("usage"), prices));
    (d, ledger)
}
fn generate(model: &dyn Llm) -> Result<(), crate::llm::LlmError> {
    model
        .generate(
            &[Turn::user("offline")],
            &GenOptions {
                max_tokens: 8,
                ..Default::default()
            },
            &mut StringSink::default(),
        )
        .map(|_| ())
}
#[test]
fn expired_scope_refuses_new_admission_without_callback_or_reservation() {
    let (_d, ledger) = ledger();
    let calls = Arc::new(AtomicUsize::new(0));
    let seen = calls.clone();
    let raw: Arc<dyn Llm> = Arc::new(CallbackLlm::new("offline", 8192, move |t, o, s| {
        seen.fetch_add(1, Ordering::SeqCst);
        MockLlm::new("ok").generate(t, o, s)
    }));
    // Keep the 120-second policy intact; set up an already expired root for this clock fixture.
    let scope = Scope::root_at(
        caller(),
        limits(),
        Instant::now() - Duration::from_secs(121),
    )
    .unwrap();
    let deadline = scope.deadline();
    let model = scope.bind_model(Arc::new(super::super::MeteredLlm::new(
        raw,
        ledger.clone(),
        "offline",
        "fixture",
        false,
    )));
    for _ in 0..2 {
        assert!(generate(model.as_ref())
            .unwrap_err()
            .to_string()
            .contains("delegation timeout reached"));
        assert_eq!(
            scope.clone().deadline(),
            deadline,
            "cloning/admission never resets the deadline"
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(ledger
        .lines(&super::super::utc_day(super::super::now_secs())[..7])
        .0
        .is_empty());
    eprintln!(
        "[offline-scope-denied] {}",
        json!({"declared_timeout_s":120,"attempts":2,"callbacks":0,"ledger_lines":0,"physical_cancellation_tested":false})
    );
}
#[test]
fn a_child_and_clones_keep_the_root_deadline_at_the_exact_boundary() {
    let t0 = Instant::now();
    let root = Scope::root_at(caller(), limits(), t0).unwrap();
    let child = root
        .child_at(
            "offline-child",
            "offline-child-run",
            limits(),
            t0 + Duration::from_secs(10),
        )
        .unwrap();
    assert_eq!(child.deadline(), root.deadline());
    assert!(child.check_at(t0 + Duration::from_secs(119)).is_ok());
    assert!(root.check_at(t0 + Duration::from_secs(120)).is_err());
    assert!(child.check_at(t0 + Duration::from_secs(120)).is_err());
    assert!(root
        .clone()
        .check_at(t0 + Duration::from_secs(200))
        .is_err());
}
struct Held {
    released: Mutex<bool>,
    changed: Condvar,
}
struct Cleanup {
    held: Arc<Held>,
    worker: Option<std::thread::JoinHandle<Result<(), crate::llm::LlmError>>>,
}
impl Drop for Cleanup {
    fn drop(&mut self) {
        *self.held.released.lock().unwrap() = true;
        self.held.changed.notify_all();
        if let Some(w) = self.worker.take() {
            let _ = w.join();
        }
    }
}
#[test]
fn scope_expiry_denies_the_next_call_but_does_not_cancel_an_admitted_callback() {
    let (_d, ledger) = ledger();
    let calls = Arc::new(AtomicUsize::new(0));
    let held = Arc::new(Held {
        released: Mutex::new(false),
        changed: Condvar::new(),
    });
    let (started_tx, started_rx) = mpsc::channel();
    let seen = calls.clone();
    let retained = held.clone();
    let raw: Arc<dyn Llm> = Arc::new(CallbackLlm::new("offline", 8192, move |t, o, s| {
        seen.fetch_add(1, Ordering::SeqCst);
        started_tx.send(()).unwrap();
        let (released, wait) = retained
            .changed
            .wait_timeout_while(
                retained.released.lock().unwrap(),
                Duration::from_secs(5),
                |v| !*v,
            )
            .unwrap();
        assert!(
            *released && !wait.timed_out(),
            "the test releases its admitted callback"
        );
        MockLlm::new("ok").generate(t, o, s)
    }));
    // A real one-second remaining window, with the production 120-second policy unchanged.
    let scope = Scope::root_at(
        caller(),
        limits(),
        Instant::now() - Duration::from_secs(119),
    )
    .unwrap();
    let model = scope.bind_model(Arc::new(super::super::MeteredLlm::new(
        raw,
        ledger.clone(),
        "offline",
        "fixture",
        false,
    )));
    let worker_model = model.clone();
    let worker = std::thread::spawn(move || generate(worker_model.as_ref()));
    let mut cleanup = Cleanup {
        held: held.clone(),
        worker: Some(worker),
    };
    started_rx
        .recv_timeout(Duration::from_secs(1))
        .expect("local callback admitted before deadline");
    std::thread::sleep(
        scope.deadline().saturating_duration_since(Instant::now()) + Duration::from_millis(5),
    );
    assert!(scope.check().is_err());
    assert!(
        !cleanup.worker.as_ref().unwrap().is_finished(),
        "Scope supplies no physical cancellation to a blocked callback"
    );
    *held.released.lock().unwrap() = true;
    held.changed.notify_all();
    cleanup.worker.take().unwrap().join().unwrap().unwrap();
    assert!(generate(model.as_ref())
        .unwrap_err()
        .to_string()
        .contains("delegation timeout reached"));
    let lines = ledger
        .lines(&super::super::utc_day(super::super::now_secs())[..7])
        .0;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(
        lines.len(),
        2,
        "the admitted call settles once, denied next call adds no reservation"
    );
    eprintln!(
        "[offline-scope-inflight] {}",
        json!({"declared_timeout_s":120,"callbacks":1,"ledger_lines":2,"admitted_callback_completed_after_expiry":true,"next_admission_denied":true,"automatic_physical_cancellation":false})
    );
}
