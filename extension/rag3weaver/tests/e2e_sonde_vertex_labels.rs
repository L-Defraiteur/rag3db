//! **Which form of `labels` does Vertex take on a chat call?** (29 Nov 2026: Google's invoice counted 10 to 20 % more
//! than our ledgers, and a label on each call would tell, in the billing export, which poste and which agent spent
//! what.) Google documents `labels` only on the native `generateContent`; on the OpenAI-compatible endpoint, which the
//! host uses, nothing is documented, and a request carrying labels that a model does not take errs.
//!
//! The probe makes four calls, each of at most 8 output tokens, with the label `rag3weaver_probe`:
//! 1. the compatible endpoint without labels (the control: it must answer 200);
//! 2. the compatible endpoint with `extra_body.google.labels`;
//! 3. the compatible endpoint with a top-level `labels`;
//! 4. the native `generateContent` with `labels`, the documented form.
//!
//! It says, for each, the HTTP status and the start of an error. A form that answers 200 is taken by the request;
//! whether its label reaches the bill is read in the billing export a day later (label `rag3weaver_probe`).
//!
//! Played by hand only, with your own access, read from the environment and never printed:
//!
//! ```sh
//! RAG3WEAVER_PROBE_VERTEX_LABELS=1 GOOGLE_APPLICATION_CREDENTIALS=<your service account file> \
//!   GOOGLE_CLOUD_PROJECT=<your project> cargo test --test e2e e2e_sonde_vertex_labels:: -- --ignored --nocapture
//! ```
//!
//! **Only on that word**: the suites' runner plays the `#[ignore]` cases too, and a battery that had your access in its
//! environment would otherwise pay these calls at each pass; without `RAG3WEAVER_PROBE_VERTEX_LABELS=1` the probe
//! calls nothing and says so. What proves the lot is the witness without access,
//! `the_four_forms_carry_the_label_where_they_say`.
//!
//! `VERTEX_LABELS_LOCATION` (default `us-central1`) and `VERTEX_LABELS_MODEL` (default `gemini-2.5-flash-lite`) choose
//! where and what. These four calls are not written to the spending ledger: the e2e binary runs with a state folder of
//! its own.
#![cfg(feature = "openai-llm")]

use serde_json::{json, Value};

const LABEL: &str = "rag3weaver_probe";

struct Access {
    project: String,
    location: String,
    model: String,
    token: String,
    client: reqwest::blocking::Client,
}

impl Access {
    fn from_env() -> Result<Self, String> {
        let project = std::env::var("GOOGLE_CLOUD_PROJECT").map_err(|_| "GOOGLE_CLOUD_PROJECT is not set".to_string())?;
        let location = std::env::var("VERTEX_LABELS_LOCATION").unwrap_or_else(|_| "us-central1".into());
        let model = std::env::var("VERTEX_LABELS_MODEL").unwrap_or_else(|_| "gemini-2.5-flash-lite".into());
        let token = rag3weaver::gcp_auth::TokenSource::from_env().and_then(|s| s.token()).map_err(|e| format!("no access token: {e}"))?;
        let client = reqwest::blocking::Client::builder().timeout(std::time::Duration::from_secs(60)).build().map_err(|e| e.to_string())?;
        Ok(Self { project, location, model, token, client })
    }

    /// The HTTP status and the start of the body when it is not a success.
    fn post(&self, url: &str, body: &Value) -> (u16, String) {
        match self.client.post(url).bearer_auth(&self.token).json(body).send() {
            Ok(r) => {
                let status = r.status().as_u16();
                let text = r.text().unwrap_or_default();
                (status, if status == 200 { String::new() } else { text.chars().take(300).collect() })
            }
            Err(e) => (0, e.to_string()),
        }
    }
}

/// **The four forms the probe tries**: (name, url, body), built from plain values, without any access.
fn forms(project: &str, location: &str, model: &str) -> Vec<(&'static str, String, Value)> {
    let host = if location == "global" { "aiplatform.googleapis.com".to_string() } else { format!("{location}-aiplatform.googleapis.com") };
    let compatible = format!("https://{host}/v1/projects/{project}/locations/{location}/endpoints/openapi/chat/completions");
    let native = format!("https://{host}/v1/projects/{project}/locations/{location}/publishers/google/models/{model}:generateContent");
    let labels = json!({ LABEL: "labels-1" });
    let chat = |extra: Option<(&str, Value)>| {
        let mut b = json!({
            "model": format!("google/{model}"),
            "messages": [{ "role": "user", "content": "Réponds ok." }],
            "max_tokens": 8,
        });
        if let Some((k, v)) = extra {
            b[k] = v;
        }
        b
    };
    vec![
        ("compatible, without labels (control)", compatible.clone(), chat(None)),
        ("compatible, extra_body.google.labels", compatible.clone(), chat(Some(("extra_body", json!({ "google": { "labels": labels } }))))),
        ("compatible, top-level labels", compatible, chat(Some(("labels", labels.clone())))),
        (
            "native generateContent, labels",
            native,
            json!({
                "contents": [{ "role": "user", "parts": [{ "text": "Réponds ok." }] }],
                "generationConfig": { "maxOutputTokens": 8 },
                "labels": labels,
            }),
        ),
    ]
}

#[test]
fn the_four_forms_carry_the_label_where_they_say() {
    let f = forms("p", "us-central1", "gemini-2.5-flash-lite");
    assert_eq!(f.len(), 4, "four forms: {f:?}");
    let label = |v: &Value| v.get(LABEL).and_then(Value::as_str).map(str::to_string);
    assert!(f[0].2.get("labels").is_none() && f[0].2.get("extra_body").is_none(), "the control carries no label: {}", f[0].2);
    assert_eq!(label(&f[1].2["extra_body"]["google"]["labels"]).as_deref(), Some("labels-1"), "{}", f[1].2);
    assert_eq!(label(&f[2].2["labels"]).as_deref(), Some("labels-1"), "{}", f[2].2);
    assert_eq!(label(&f[3].2["labels"]).as_deref(), Some("labels-1"), "{}", f[3].2);
    assert!(f[0].1.ends_with("/locations/us-central1/endpoints/openapi/chat/completions") && f[0].1.starts_with("https://us-central1-aiplatform"), "{}", f[0].1);
    assert!(f[3].1.ends_with("/publishers/google/models/gemini-2.5-flash-lite:generateContent"), "{}", f[3].1);
    assert_eq!(f[1].2["max_tokens"], json!(8), "each call writes at most 8 tokens: {}", f[1].2);
    assert_eq!(f[3].2["generationConfig"]["maxOutputTokens"], json!(8), "{}", f[3].2);
    let g = forms("p", "global", "m");
    assert!(g[0].1.starts_with("https://aiplatform.googleapis.com/"), "the global location has no region prefix: {}", g[0].1);
}

#[test]
#[ignore]
fn which_labels_form_vertex_takes_on_a_chat_call() {
    if std::env::var("RAG3WEAVER_PROBE_VERTEX_LABELS").as_deref() != Ok("1") {
        eprintln!("[labels] not asked (RAG3WEAVER_PROBE_VERTEX_LABELS=1): no call made");
        return;
    }
    let a = Access::from_env().unwrap_or_else(|e| panic!("the probe needs your Vertex access in the environment: {e}"));
    let forms = forms(&a.project, &a.location, &a.model);
    let mut seen = Vec::new();
    for (name, url, body) in &forms {
        let (status, error) = a.post(url, body);
        eprintln!("[labels] {name}: HTTP {status}{}", if error.is_empty() { String::new() } else { format!(" — {error}") });
        seen.push((*name, status));
    }
    eprintln!("[labels] the label to look for in the billing export, a day later: {LABEL}");
    assert_eq!(seen.len(), 4, "{seen:?}");
    assert_eq!(seen[0].1, 200, "the control call without labels must pass, or the probe says nothing of the labels: {seen:?}");
}
