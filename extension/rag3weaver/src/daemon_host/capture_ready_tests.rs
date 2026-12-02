//! Capture admission is exercised without a real provider or an API credential.
use super::*;

#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "requires the browser; a skip is not green")]
fn capture_is_durable_before_the_first_model_call() {
    let binary = navigateur_ou_saut("capture_is_durable_before_the_first_model_call")
        .expect("a browser is required");
    let temporary = tempfile::tempdir().unwrap();
    let out = std::env::var_os("RAG3WEAVER_CAPTURE_PROOF")
        .map(PathBuf::from)
        .unwrap_or_else(|| temporary.path().join("capture"));
    let mut browser = Navigateur::lancer(&binary);
    browser.start_filming(film::Film::new(&out, "capture before a scripted call"));
    browser.aller("data:text/html,<body><h1>Scripted capture witness</h1></body>", "!!document.querySelector('h1')");
    let frames: Vec<_> = std::fs::read_dir(&out).into_iter().flatten().flatten()
        .filter(|e| e.path().is_dir())
        .flat_map(|e| std::fs::read_dir(e.path()).into_iter().flatten().flatten())
        .filter(|e| e.path().extension().is_some_and(|x| x == "jpg"))
        .collect();
    assert!(!frames.is_empty(), "no durable image in {} before any model call", out.display());
}
