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
//! GOOGLE_APPLICATION_CREDENTIALS=<your service account file> GOOGLE_CLOUD_PROJECT=<your project> \
//!   cargo test --test e2e e2e_sonde_vertex_labels:: -- --ignored --nocapture
//! ```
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

    fn host(&self) -> String {
        if self.location == "global" { "aiplatform.googleapis.com".into() } else { format!("{}-aiplatform.googleapis.com", self.location) }
    }

    fn compatible(&self) -> String {
        format!("https://{}/v1/projects/{}/locations/{}/endpoints/openapi/chat/completions", self.host(), self.project, self.location)
    }

    fn native(&self) -> String {
        format!("https://{}/v1/projects/{}/locations/{}/publishers/google/models/{}:generateContent", self.host(), self.project, self.location, self.model)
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

#[test]
#[ignore]
fn which_labels_form_vertex_takes_on_a_chat_call() {
    let a = Access::from_env().unwrap_or_else(|e| panic!("the probe needs your Vertex access in the environment: {e}"));
    let labels = json!({ LABEL: "labels-1" });
    let chat = |extra: Option<(&str, Value)>| {
        let mut b = json!({
            "model": format!("google/{}", a.model),
            "messages": [{ "role": "user", "content": "Réponds ok." }],
            "max_tokens": 8,
        });
        if let Some((k, v)) = extra {
            b[k] = v;
        }
        b
    };
    let native = json!({
        "contents": [{ "role": "user", "parts": [{ "text": "Réponds ok." }] }],
        "generationConfig": { "maxOutputTokens": 8 },
        "labels": labels,
    });
    let forms: Vec<(&str, String, Value)> = vec![
        ("compatible, without labels (control)", a.compatible(), chat(None)),
        ("compatible, extra_body.google.labels", a.compatible(), chat(Some(("extra_body", json!({ "google": { "labels": labels } }))))),
        ("compatible, top-level labels", a.compatible(), chat(Some(("labels", labels.clone())))),
        ("native generateContent, labels", a.native(), native),
    ];
    let mut seen = Vec::new();
    for (name, url, body) in &forms {
        let (status, error) = a.post(url, body);
        eprintln!("[labels] {name}: HTTP {status}{}", if error.is_empty() { String::new() } else { format!(" — {error}") });
        seen.push((*name, status));
    }
    eprintln!("[labels] the label to look for in the billing export, a day later: {LABEL}");
    assert_eq!(seen[0].1, 200, "the control call without labels must pass, or the probe says nothing of the labels: {seen:?}");
}
