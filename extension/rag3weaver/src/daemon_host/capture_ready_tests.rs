//! Capture admission exercised with a browser and local callbacks only, never provider credentials.
use super::*;
use crate::llm::{CallbackLlm, GenOptions, Llm, MockLlm, StringSink, Turn};
use std::sync::{
    atomic::{AtomicUsize, Ordering},
    Arc,
};

fn proof(name: &str, fallback: &std::path::Path) -> PathBuf {
    let root = std::env::var_os("RAG3WEAVER_CAPTURE_PROOF")
        .map(PathBuf::from)
        .unwrap_or_else(|| fallback.join("capture"));
    root.join(name)
}

fn page(out: &std::path::Path) -> Navigateur {
    let binary = navigateur_ou_saut("capture_ready_tests")
        .expect("a browser is required; a skip is not green");
    let mut browser = Navigateur::lancer(&binary);
    // End the optional campaign film before installing this attempt's own film.
    let _ = browser.end_the_film();
    browser.start_filming(film::Film::new(out, "capture before a scripted call"));
    browser.aller("data:text/html,<body><h1>Scripted capture witness</h1><p id=result>no model called</p></body>", "!!document.querySelector('h1')");
    browser
}

fn model(gate: &film::CaptureGate, count: &Arc<AtomicUsize>) -> Arc<dyn Llm> {
    let count = count.clone();
    gate.protect(Arc::new(CallbackLlm::new(
        "capture-scripted-only",
        4096,
        move |turns, opts, sink| {
            count.fetch_add(1, Ordering::SeqCst);
            MockLlm::new("A17 — scripted capture witness").generate(turns, opts, sink)
        },
    )))
}

fn invoke(llm: &dyn Llm) -> Result<String, crate::llm::LlmError> {
    let mut sink = StringSink::default();
    llm.generate(
        &[Turn::user("show the scripted result")],
        &GenOptions::default(),
        &mut sink,
    )?;
    Ok(sink.text)
}

fn record(out: &std::path::Path, value: Value) {
    std::fs::create_dir_all(out).unwrap();
    let f = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out.join("outcome.json"))
        .unwrap();
    serde_json::to_writer_pretty(f, &value).unwrap();
    eprintln!("[capture-proof] {value}");
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires the browser; a skip is not green"
)]
fn capture_is_durable_before_the_first_model_call() {
    let temporary = tempfile::tempdir().unwrap();
    let out = proof("ready", temporary.path());
    let mut browser = page(&out);
    let gate = browser
        .prepare_model_capture(std::path::Path::new("ffmpeg"))
        .expect("first persisted frame really encodes");
    let raw = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap()
        .path();
    let ready: Value =
        serde_json::from_slice(&std::fs::read(raw.join("capture-ready.json")).unwrap()).unwrap();
    assert!(
        std::path::Path::new(ready["frame"]["path"].as_str().unwrap()).is_file(),
        "durable image before any call"
    );
    let count = Arc::new(AtomicUsize::new(0));
    assert_eq!(count.load(Ordering::SeqCst), 0);
    // The same admission object protects independent root, child and auxiliary models.
    let mut answer = String::new();
    for _ in ["root", "child", "auxiliary"] {
        answer = invoke(model(&gate, &count).as_ref()).unwrap();
    }
    browser.evaluer(&format!(
        "document.getElementById('result').textContent = {}; true",
        serde_json::to_string(&answer).unwrap()
    ));
    assert!(browser
        .evaluer("document.getElementById('result').textContent")
        .as_str()
        .unwrap()
        .contains("A17"));
    let admissions = std::fs::read_to_string(raw.join("model-admissions.jsonl")).unwrap();
    assert_eq!(admissions.lines().count(), 3);
    for line in admissions.lines() {
        let admitted: Value = serde_json::from_str(line).unwrap();
        assert!(
            admitted["before_provider_ns"]
                .as_str()
                .unwrap()
                .parse::<u128>()
                .unwrap()
                > ready["ready_at_ns"]
                    .as_str()
                    .unwrap()
                    .parse::<u128>()
                    .unwrap()
        );
    }
    // The local callback finishes faster than a browser frame. Keep pumping CDP
    // until the film has also recorded the displayed result, not only "no model called".
    let deadline = Instant::now() + Duration::from_secs(5);
    while browser.film.as_ref().unwrap().frame_count() < 2 {
        assert!(Instant::now() < deadline, "the result was never filmed");
        browser.evaluer("document.getElementById('result').textContent");
        std::thread::sleep(Duration::from_millis(10));
    }
    let webm = browser.end_the_film().unwrap().unwrap();
    assert!(
        invoke(model(&gate, &count).as_ref()).is_err(),
        "stopped capture blocks subsequent calls"
    );
    assert_eq!(count.load(Ordering::SeqCst), 3);
    record(
        &out,
        json!({"model_kind":"scripted","calls":3,"ready":ready,"film":webm,"after_stop_refused":true}),
    );
}

#[test]
fn capture_without_a_frame_refuses_models() {
    let temporary = tempfile::tempdir().unwrap();
    let out = proof("no-frame", temporary.path());
    let mut film = film::Film::new(&out, "no frame");
    let gate = film.gate();
    let reason = film
        .prepare_models(std::path::Path::new("ffmpeg"))
        .err()
        .expect("no frame means no ready");
    let count = Arc::new(AtomicUsize::new(0));
    assert!(invoke(model(&gate, &count).as_ref()).is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    record(&out, json!({"refused":reason,"model_calls":0}));
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires the browser; a skip is not green"
)]
fn capture_without_an_encoder_refuses_models_and_keeps_frames() {
    let temporary = tempfile::tempdir().unwrap();
    for (name, encoder) in [
        ("encoder-missing", "/no-such-capture-encoder"),
        ("encoder-failed", "/bin/false"),
        ("encoder-no-output", "/bin/true"),
    ] {
        let out = proof(name, temporary.path());
        let mut browser = page(&out);
        let gate = browser.film.as_ref().unwrap().gate();
        let reason = browser
            .prepare_model_capture(std::path::Path::new(encoder))
            .err()
            .expect("encoder must work, not only exist");
        let count = Arc::new(AtomicUsize::new(0));
        assert!(invoke(model(&gate, &count).as_ref()).is_err());
        assert_eq!(count.load(Ordering::SeqCst), 0);
        let raw = std::fs::read_dir(&out)
            .unwrap()
            .flatten()
            .find(|e| e.path().is_dir())
            .unwrap()
            .path();
        assert!(
            std::fs::read_dir(&raw)
                .unwrap()
                .flatten()
                .any(|e| e.path().extension().is_some_and(|x| x == "jpg")),
            "failed attempt retains its images"
        );
        assert!(!raw.join("capture-ready.json").exists());
        let webm = browser.end_the_film().unwrap().unwrap();
        record(
            &out,
            json!({"refused":reason,"model_calls":0,"frames":raw,"diagnostic_film":webm}),
        );
    }
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires the browser; a skip is not green"
)]
fn capture_absent_or_unwritable_refuses_models() {
    let temporary = tempfile::tempdir().unwrap();
    let out = proof("capture-absent", temporary.path());
    let mut browser = page(&out);
    let _ = browser.end_the_film();
    assert!(browser
        .prepare_model_capture(std::path::Path::new("ffmpeg"))
        .is_err());
    let count = Arc::new(AtomicUsize::new(0));
    assert!(invoke(model(&film::CaptureGate::default(), &count).as_ref()).is_err());
    let blocked = temporary.path().join("not-a-directory");
    std::fs::write(&blocked, "unwritable capture root").unwrap();
    let mut film = film::Film::new(&blocked, "storage refused");
    let gate = film.gate();
    let reason = film
        .prepare_models(std::path::Path::new("ffmpeg"))
        .err()
        .unwrap();
    assert!(invoke(model(&gate, &count).as_ref()).is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    record(
        &out,
        json!({"no_film_refused":true,"storage_refused":reason,"model_calls":0}),
    );
}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "requires the browser; a skip is not green"
)]
fn capture_lost_after_ready_refuses_the_next_model() {
    let temporary = tempfile::tempdir().unwrap();
    let out = proof("capture-lost", temporary.path());
    let mut browser = page(&out);
    let gate = browser
        .prepare_model_capture(std::path::Path::new("ffmpeg"))
        .unwrap();
    let raw = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .find(|e| e.path().is_dir())
        .unwrap()
        .path();
    // Preserve the receipt while simulating its disappearance, never erase evidence.
    std::fs::rename(
        raw.join("capture-ready.json"),
        raw.join("capture-ready-before-loss.json"),
    )
    .unwrap();
    let count = Arc::new(AtomicUsize::new(0));
    assert!(invoke(model(&gate, &count).as_ref()).is_err());
    assert_eq!(count.load(Ordering::SeqCst), 0);
    let webm = browser.end_the_film().unwrap().unwrap();
    record(
        &out,
        json!({"capture_lost_refused":true,"model_calls":0,"film":webm}),
    );
}
