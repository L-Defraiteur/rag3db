//! **The real pass of the team's witness 1, up to the button** (5 December 2026). The shop's dirty export and its
//! products in a repository, a real host served on a free port (never 7991), the IDE's page filmed by the browser
//! (`start_filming`), and the request typed and launched as a person does, in its own words, with no recipe: the
//! teammate is to find out, create its backend, declare, ingest and answer by itself. **Up to the button**, the model is
//! a guard: at its first call it keeps what a provider would have received — the system rendered, the request, the
//! tools offered with their descriptions — then refuses, and no provider is ever built. The pass is judged on what it
//! proves before any spending: the film made from the page, the request intact, no recipe in it, the tools a teammate
//! needs offered. The real mode (DeepSeek, the expected model guarded, a cap per attempt) comes when the demo host's cap
//! is decided. Played by hand, never in a pass: `#[ignore]`, `--features navigateur`; its proofs in
//! `RAG3WEAVER_PASSE_PREUVES` (a folder kept), else a temporary one.
//!
//! **The real model is a private declaration** (Lucie, 5 December 2026: the internal trials of real agents go through her
//! personal plan, by a relay of her machine): `RAG3WEAVER_PASSE_MODELES` names a copy, outside the repository, of the
//! relay's `models.example.json` — `models.llm`, its address, its model and the environment variable of its local key,
//! which the relay's client gives to the command. Nothing of the relay is in the repository, nor any key. Before any
//! recurring use, one real turn with one tool checks the model, the result and the usage
//! (`a_real_turn_with_one_tool_reaches_the_declared_model`).
#![cfg(all(feature = "rag3db-native", feature = "code", target_os = "linux"))]

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use serde_json::{json, Value};

use super::chat::ChatModel;
use crate::daemon_host::atelier_fichiers::tests::{atelier_avec, attendre_l_index as wait_for_the_index};
use crate::llm::{CallbackLlm, Llm, LlmError};

const EXPORT: &str = "magasin-export-sale.xlsx";
const PRODUCTS: &str = "produits.json";

/// The request, as the customer writes it: the question and where the pieces are, nothing of how.
const REQUEST: &str = "Voici l'export de mon magasin (pieces/magasin-export-sale.xlsx) et la liste de nos produits (pieces/produits.json). Quelles céréales sans gluten avons-nous à moins de 3 € ?";

/// Words of the solution that must never be in the request: the witness's own path, not the customer's.
const RECIPE: &[&str] = &["donnees", "create_backend", "DeclareEntityNode", "IngestEntitiesNode", "NormalizeTableNode", "releve_de", "Releve", "run_graph"];

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-magasin")
}

/// The customer's repository: the two pieces under `pieces/`, committed.
fn the_shop_repository(within: &Path) -> PathBuf {
    let repo = within.join("magasin");
    std::fs::create_dir_all(repo.join("pieces")).unwrap();
    for piece in [EXPORT, PRODUCTS] {
        std::fs::copy(fixture().join(piece), repo.join("pieces").join(piece)).unwrap();
    }
    std::fs::write(repo.join("README.md"), "# Le magasin\n\nL'export de la caisse et la liste des produits.\n").unwrap();
    for args in [&["init", "-q", "-b", "main"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"], &["add", "-A"], &["commit", "-q", "-m", "les pièces"]] {
        let ok = std::process::Command::new("git").arg("-C").arg(&repo).args(args).status().unwrap().success();
        assert!(ok, "git {args:?}");
    }
    repo
}

/// **The guard up to the button**: every call is kept as the provider would have received it, then refused; no provider
/// is built.
fn the_guard(kept: Arc<Mutex<Vec<Value>>>) -> ChatModel {
    Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
        let kept = kept.clone();
        Ok(Arc::new(CallbackLlm::new("garde-du-bouton", 65536, move |turns, opts, _sink| {
            kept.lock().unwrap().push(json!({
                "turns": turns.iter().map(|t| json!({"role": t.role, "content": t.content})).collect::<Vec<_>>(),
                "tools": opts.tools.iter().map(|d| json!({"name": d.name, "description": d.description, "parameters": d.parameters})).collect::<Vec<_>>(),
            }));
            Err(LlmError::Model("up to the button: no provider is called".into()))
        })))
    })
}

#[test]
#[ignore = "passe réelle du témoin 1, jouée à la main : --features navigateur -- --ignored a_real_pass_of_the_shop"]
fn a_real_pass_of_the_shop_is_ready_up_to_the_button() {
    use crate::daemon_host::navigateur::{film::Film, navigateur_ou_saut, Navigateur};
    let Some(binary) = navigateur_ou_saut("a_real_pass_of_the_shop_is_ready_up_to_the_button") else {
        return;
    };
    let dir = tempfile::tempdir().unwrap();
    let kept_dir = tempfile::tempdir().unwrap();
    let proofs = std::env::var_os("RAG3WEAVER_PASSE_PREUVES").map(PathBuf::from).unwrap_or_else(|| kept_dir.path().to_path_buf());
    std::fs::create_dir_all(&proofs).unwrap();
    let kept = Arc::new(Mutex::new(Vec::new()));
    let workshop = atelier_avec(dir.path(), the_guard(kept.clone()));
    let repository = the_shop_repository(&dir.path().join("depots"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    assert_ne!(port, 7991, "never the demo host's port");
    let base = format!("http://127.0.0.1:{port}");
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));
    let set_value = |n: &mut Navigateur, selector: &str, value: &str, prototype: &str| {
        n.evaluer(&format!(
            "(() => {{ const i = document.querySelector({}); Object.getOwnPropertyDescriptor({prototype}.prototype, 'value').set.call(i, {}); i.dispatchEvent(new Event('input', {{ bubbles: true }})); return true; }})()",
            serde_json::to_string(selector).unwrap(),
            serde_json::to_string(value).unwrap()
        ));
    };
    let mut n = Navigateur::lancer(&binary);
    n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1600, "height": 1000, "deviceScaleFactor": 1, "mobile": false }));
    n.start_filming(Film::new(&proofs, "passe-reelle-magasin-bouton"));

    // The home, a project and the shop's repository, as a person does it.
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "!!document.querySelector('[data-new-project]') && !!document.querySelector('#board [data-column]')");
    n.cliquer("[data-new-project]");
    n.attendre("!!document.querySelector('[data-new-project-dialog] input')", "the new project's dialog");
    set_value(&mut n, "[data-new-project-dialog] input", "Magasin", "HTMLInputElement");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Magasin\"]') && !document.querySelector('[data-new-project-dialog]')", "the project on the left");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Magasin\"] [data-add-repo]");
    n.attendre("!!document.querySelector('[data-add-repo-dialog] [data-plug]')", "the repositories the host knows");
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Magasin\"] [data-repo]')", "the repository under the project");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Magasin\"] > button");
    n.attendre("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Magasin')", "the board scoped on the project");

    // The request, in its words, then « Lancer »: the button.
    let ask_prototype = n.evaluer("document.querySelector('[data-ask]') instanceof HTMLTextAreaElement ? 'HTMLTextAreaElement' : 'HTMLInputElement'");
    set_value(&mut n, "[data-ask]", REQUEST, ask_prototype.as_str().unwrap_or("HTMLInputElement"));
    std::thread::sleep(std::time::Duration::from_secs(2));
    n.cliquer("[data-launch]");

    // The first call reaches the guard: what a provider would have received.
    let until = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while kept.lock().unwrap().is_empty() {
        assert!(std::time::Instant::now() < until, "the teammate's first model call in 120 s");
        n.evaluer("true");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    for _ in 0..15 {
        n.evaluer("true");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let film = n.end_the_film().expect("a film").unwrap_or_else(|e| panic!("the film is made: {e}"));
    let first = kept.lock().unwrap()[0].clone();
    std::fs::write(proofs.join("model-inputs.json"), serde_json::to_vec_pretty(&*kept.lock().unwrap()).unwrap()).unwrap();

    // Judged before any spending: the film, the request intact and without recipe, the tools a teammate needs.
    let sheet: Value = serde_json::from_slice(&std::fs::read(film.with_extension("json")).unwrap()).unwrap();
    assert!(sheet["frames"].as_u64().is_some_and(|f| f >= 10) && sheet["duration_s"].as_f64().is_some_and(|d| d >= 5.0), "the page filmed from the home to the launch: {sheet}");
    let users: Vec<&str> = first["turns"].as_array().unwrap().iter().filter(|t| t["role"] == "user").filter_map(|t| t["content"].as_str()).collect();
    assert!(users.iter().any(|u| u.contains(REQUEST)), "the request reaches the model intact: {users:?}");
    for word in RECIPE {
        assert!(!users.iter().any(|u| u.contains(word)), "no recipe in what the person wrote: « {word} » in {users:?}");
    }
    let tools: Vec<&str> = first["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
    for needed in ["list_files", "read_file", "create_backend", "step_done"] {
        assert!(tools.contains(&needed), "{needed} offered to the teammate: {tools:?}");
    }
    let system = first["turns"].as_array().unwrap().iter().find(|t| t["role"] == "system").and_then(|t| t["content"].as_str()).unwrap_or_default().to_string();
    assert!(!system.is_empty(), "a system rendered");
    std::fs::write(
        proofs.join("verdict.json"),
        serde_json::to_vec_pretty(&json!({
            "mode": "button", "port": port, "film": film, "film_sheet": sheet, "model_calls_refused": kept.lock().unwrap().len(),
            "tools_offered": tools, "system_chars": system.chars().count(), "request": REQUEST,
        }))
        .unwrap(),
    )
    .unwrap();
    eprintln!("[passe] up to the button: {} — film {}", proofs.display(), film.display());
    assert!(n.erreurs.is_empty(), "no error of the page: {:?}", n.erreurs);
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
}

/// The private declaration of the real model (`RAG3WEAVER_PASSE_MODELES`), its `models.llm`.
#[cfg(feature = "openai-llm")]
fn private_llm() -> crate::model_source::ModelSource {
    let path = std::env::var_os("RAG3WEAVER_PASSE_MODELES").unwrap_or_else(|| panic!("RAG3WEAVER_PASSE_MODELES: the private copy of the relay's models.example.json"));
    let v: Value = serde_json::from_slice(&std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", Path::new(&path).display()))).unwrap();
    serde_json::from_value(v["models"]["llm"].clone()).unwrap_or_else(|e| panic!("models.llm: {e}"))
}

/// **One real turn with one tool reaches the declared model** (the relay's own rule, before any recurring use): the
/// model asks the one tool offered, with the argument the question gives; given its result, it answers with it; each
/// call says its usage. Its receipt in `RAG3WEAVER_PASSE_PREUVES`.
#[cfg(feature = "openai-llm")]
#[test]
#[ignore = "un tour réel sur le relais privé, joué à la main : -- --ignored a_real_turn_with_one_tool"]
fn a_real_turn_with_one_tool_reaches_the_declared_model() {
    use crate::llm::{GenOptions, StringSink, Turn};
    let source = private_llm();
    let (llm, origin) = crate::model_source::connect_llm(&source).unwrap_or_else(|e| panic!("the declared model connects: {e}"));
    let tool = crate::tools::ToolDef {
        name: "count_rows".into(),
        description: "Counts the data rows of one sheet of the shop's export, its title, empty lines and TOTAL line left out.".into(),
        parameters: json!({"type": "object", "properties": {"sheet": {"type": "string", "description": "The sheet's name"}}, "required": ["sheet"], "additionalProperties": false}),
    };
    let opts = GenOptions { tools: vec![tool], max_tokens: 1024, ..Default::default() };
    let mut turns = vec![
        Turn::system("You answer by using the tools offered when they give the answer."),
        Turn::user("How many data rows does the sheet « Rayons Magasin Centre » of the shop's export have?"),
    ];
    let mut sink = StringSink { text: String::new() };
    let (first, first_usage) = llm.generate(&turns, &opts, &mut sink).unwrap_or_else(|e| panic!("the first call: {e}"));
    assert_eq!(first.tool_calls.len(), 1, "one call of the one tool: {first:?} {}", sink.text);
    let call = first.tool_calls[0].clone();
    let args: Value = serde_json::from_str(&call.arguments).unwrap_or_else(|e| panic!("its arguments as JSON ({e}): {}", call.arguments));
    assert_eq!((call.name.as_str(), args["sheet"].as_str()), ("count_rows", Some("Rayons Magasin Centre")), "the tool and its argument: {call:?}");
    turns.push(Turn::assistant_with_calls(sink.text.clone(), vec![call.clone()]));
    turns.push(Turn::tool_result(&call.id, &call.name, "17"));
    let mut sink2 = StringSink { text: String::new() };
    let (second, second_usage) = llm.generate(&turns, &opts, &mut sink2).unwrap_or_else(|e| panic!("the second call: {e}"));
    assert!(second.tool_calls.is_empty() && sink2.text.contains("17"), "the answer given with the tool's result: {second:?} « {} »", sink2.text);
    for (n, u) in [(1, &first_usage), (2, &second_usage)] {
        assert!(u.prompt_tokens > 0 && u.completion_tokens > 0, "call {n} says its usage: {u:?}");
    }
    let receipt = json!({
        "declared_model": source.model, "llm_name": llm.name(), "origin": format!("{origin:?}"),
        "call": {"name": call.name, "arguments": args}, "answer": sink2.text,
        "usage": [{"prompt": first_usage.prompt_tokens, "completion": first_usage.completion_tokens, "reasoning": first_usage.reasoning_tokens, "finish": first_usage.provider_finish},
                  {"prompt": second_usage.prompt_tokens, "completion": second_usage.completion_tokens, "reasoning": second_usage.reasoning_tokens, "finish": second_usage.provider_finish}],
    });
    eprintln!("[tour-reel] {}", serde_json::to_string_pretty(&receipt).unwrap());
    if let Some(dir) = std::env::var_os("RAG3WEAVER_PASSE_PREUVES") {
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(Path::new(&dir).join("real-turn-one-tool.json"), serde_json::to_vec_pretty(&receipt).unwrap()).unwrap();
    }
}

/// **The real model, guarded** (c7, 5 December 2026): every call must be made by the declared model, or it is refused and
/// the pass stops; and the attempt has its cap, in tokens since the plan bills no call
/// (`RAG3WEAVER_PASSE_PLAFOND_JETONS`, 1 000 000 by default): past it, every call is refused and the pass stops, its
/// film kept.
#[cfg(feature = "openai-llm")]
struct Guarded {
    inner: Arc<dyn Llm>,
    expected: String,
    cap: usize,
    used: Arc<std::sync::atomic::AtomicUsize>,
    calls: Arc<std::sync::atomic::AtomicUsize>,
    tripped: Arc<Mutex<Option<String>>>,
}

#[cfg(feature = "openai-llm")]
impl Llm for Guarded {
    fn generate(&self, turns: &[crate::llm::Turn], opts: &crate::llm::GenOptions, sink: &mut dyn crate::llm::TokenSink) -> Result<(crate::llm::Finish, crate::llm::Usage), LlmError> {
        use std::sync::atomic::Ordering;
        if let Some(why) = self.tripped.lock().unwrap().clone() {
            return Err(LlmError::Model(format!("the pass is stopped: {why}")));
        }
        if self.inner.name() != self.expected {
            let why = format!("the model is « {} », not the declared « {} »", self.inner.name(), self.expected);
            *self.tripped.lock().unwrap() = Some(why.clone());
            return Err(LlmError::Model(why));
        }
        let used = self.used.load(Ordering::SeqCst);
        if used >= self.cap {
            let why = format!("the attempt's cap is reached: {used} tokens of {}", self.cap);
            *self.tripped.lock().unwrap() = Some(why.clone());
            return Err(LlmError::Model(why));
        }
        self.calls.fetch_add(1, Ordering::SeqCst);
        let r = self.inner.generate(turns, opts, sink);
        if let Ok((_, u)) = &r {
            self.used.fetch_add(u.prompt_tokens + u.completion_tokens, Ordering::SeqCst);
        }
        r
    }
    fn context_len(&self) -> usize {
        self.inner.context_len()
    }
    fn name(&self) -> &str {
        self.inner.name()
    }
}

/// The run journals the host wrote, read back: the trace `agent_path_align.py` aligns on the ideal path.
fn the_journals(root: &Path) -> Vec<Value> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&d) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.to_string_lossy().ends_with(".json.zst") || p.extension().is_some_and(|x| x == "json") {
                if let Ok(j) = super::journal_des_runs::lire_le_fichier(&p) {
                    if j.get("evenements").is_some() {
                        out.push(j);
                    }
                }
            }
        }
    }
    out
}

/// **The real pass of the shop, filmed** (played by hand, at c7's signal): the same page and request as up to the button,
/// the teammate on the private declared model, guarded; the pass ends when the task's card reaches « À relire », or the
/// guard stops it, or `RAG3WEAVER_PASSE_MINUTES` (25) pass. Kept in `RAG3WEAVER_PASSE_PREUVES`: the film, the run journals
/// (`trace.json`, for `agent_path_align.py` against the ideal path), the conclusion as shown, and the verdict — the
/// oracle's five true answers and its traps looked for in the thread, by code or by product name, said, not asserted: the pass measures the
/// model and our tools, it is not a witness of the product.
#[cfg(feature = "openai-llm")]
#[test]
#[ignore = "passe réelle filmée sur le relais privé, jouée à la main : --features navigateur -- --ignored a_real_pass_of_the_shop_on"]
fn a_real_pass_of_the_shop_on_the_declared_model() {
    real_pass("a_real_pass_of_the_shop_on_the_declared_model", REQUEST, "passe-reelle-magasin");
}

/// **The request that asks for a catalogue** (c7, 5 December 2026, after the first real pass: asked a one-off question,
/// the best agent rightly builds nothing). The customer asks for what others will query later, and for the answer to
/// one question already; nothing of how.
const CATALOGUE_REQUEST: &str = "Voici l'export de mon magasin (pieces/magasin-export-sale.xlsx) et la liste de nos produits (pieces/produits.json). Fais-en un catalogue que mes clients pourront interroger eux-mêmes, par exemple « céréales sans gluten à moins de 3 € », et donne-moi déjà la réponse à cette question.";

/// **The real pass of the shop asked for a catalogue**, filmed, on the private declared model: the same harness, the
/// request that asks for the durable deliverable. Its verdict says too whether a backend was created.
#[cfg(feature = "openai-llm")]
#[test]
#[ignore = "passe réelle filmée sur le relais privé, jouée à la main : --features navigateur -- --ignored a_real_catalogue_pass"]
fn a_real_catalogue_pass_of_the_shop_on_the_declared_model() {
    real_pass("a_real_catalogue_pass_of_the_shop_on_the_declared_model", CATALOGUE_REQUEST, "passe-reelle-magasin-catalogue");
}

/// One real pass: the page, the request, the guarded model, the proofs.
#[cfg(feature = "openai-llm")]
fn real_pass(test_name: &str, request: &str, film_name: &str) {
    use crate::daemon_host::navigateur::{film::Film, navigateur_ou_saut, Navigateur};
    use std::sync::atomic::Ordering;
    let Some(binary) = navigateur_ou_saut(test_name) else {
        return;
    };
    let source = private_llm();
    let expected = source.model.clone();
    let cap: usize = std::env::var("RAG3WEAVER_PASSE_PLAFOND_JETONS").ok().and_then(|v| v.parse().ok()).unwrap_or(1_000_000);
    let minutes: u64 = std::env::var("RAG3WEAVER_PASSE_MINUTES").ok().and_then(|v| v.parse().ok()).unwrap_or(25);
    let proofs = std::env::var_os("RAG3WEAVER_PASSE_PREUVES").map(PathBuf::from).expect("RAG3WEAVER_PASSE_PREUVES: a real pass keeps its proofs");
    std::fs::create_dir_all(&proofs).unwrap();
    let (used, calls, tripped) = (Arc::new(std::sync::atomic::AtomicUsize::new(0)), Arc::new(std::sync::atomic::AtomicUsize::new(0)), Arc::new(Mutex::new(None::<String>)));
    let model: ChatModel = {
        let (source, expected, used, calls, tripped) = (source.clone(), expected.clone(), used.clone(), calls.clone(), tripped.clone());
        Arc::new(move |_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> {
            let (inner, _) = crate::model_source::connect_llm(&source)?;
            Ok(Arc::new(Guarded { inner, expected: expected.clone(), cap, used: used.clone(), calls: calls.clone(), tripped: tripped.clone() }))
        })
    };
    let dir = tempfile::tempdir().unwrap();
    let workshop = atelier_avec(dir.path(), model);
    let repository = the_shop_repository(&dir.path().join("depots"));
    workshop.appeler("attach_worktree", json!({ "path": repository })).unwrap();
    wait_for_the_index(&workshop, &repository);
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    assert_ne!(port, 7991, "never the demo host's port");
    let base = format!("http://127.0.0.1:{port}");
    let server = tiny_http::Server::from_listener(listener, None).unwrap();
    let host = workshop.host.clone();
    let thread = std::thread::spawn(move || crate::daemon_host::DaemonServer::new(server, 2).serve(host, Some("j".to_string())));
    let set_value = |n: &mut Navigateur, selector: &str, value: &str, prototype: &str| {
        n.evaluer(&format!(
            "(() => {{ const i = document.querySelector({}); Object.getOwnPropertyDescriptor({prototype}.prototype, 'value').set.call(i, {}); i.dispatchEvent(new Event('input', {{ bubbles: true }})); return true; }})()",
            serde_json::to_string(selector).unwrap(),
            serde_json::to_string(value).unwrap()
        ));
    };
    let mut n = Navigateur::lancer(&binary);
    n.commande("Emulation.setDeviceMetricsOverride", json!({ "width": 1600, "height": 1000, "deviceScaleFactor": 1, "mobile": false }));
    n.start_filming(Film::new(&proofs, film_name));
    n.aller(&format!("{base}/ide/entrer?jeton=j"), "!!document.querySelector('[data-new-project]') && !!document.querySelector('#board [data-column]')");
    n.cliquer("[data-new-project]");
    n.attendre("!!document.querySelector('[data-new-project-dialog] input')", "the new project's dialog");
    set_value(&mut n, "[data-new-project-dialog] input", "Magasin", "HTMLInputElement");
    n.cliquer("[data-new-project-dialog] [data-create-project]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Magasin\"]') && !document.querySelector('[data-new-project-dialog]')", "the project on the left");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Magasin\"] [data-add-repo]");
    n.attendre("!!document.querySelector('[data-add-repo-dialog] [data-plug]')", "the repositories the host knows");
    n.cliquer("[data-add-repo-dialog] [data-plug]");
    n.attendre("!!document.querySelector('[data-zone=\"left\"] [data-project=\"Magasin\"] [data-repo]')", "the repository under the project");
    n.cliquer("[data-zone=\"left\"] [data-project=\"Magasin\"] > button");
    n.attendre("(document.querySelector('[data-board-scope]')?.innerText ?? '').includes('Magasin')", "the board scoped on the project");
    let ask_prototype = n.evaluer("document.querySelector('[data-ask]') instanceof HTMLTextAreaElement ? 'HTMLTextAreaElement' : 'HTMLInputElement'");
    set_value(&mut n, "[data-ask]", request, ask_prototype.as_str().unwrap_or("HTMLInputElement"));
    std::thread::sleep(std::time::Duration::from_secs(2));
    n.cliquer("[data-launch]");

    // Into the task's thread as soon as its card has one, then until its card is « À relire », the guard stops it, or the
    // time is out.
    let card = "[...document.querySelectorAll('#board [data-card-kind=\"task\"]')].find((c) => (c.querySelector('[data-card-title]')?.textContent ?? '').includes('Voici l'))";
    n.attendre(&format!("!!({card})?.querySelector('[data-thread-link]')"), "the card's thread shortcut");
    let thread_url = n.evaluer(&format!("({card}).querySelector('[data-thread-link]').href"));
    let started = std::time::Instant::now();
    let deadline = started + std::time::Duration::from_secs(minutes * 60);
    let thread_url = thread_url.as_str().unwrap_or_default().to_string();
    n.aller(&thread_url, "!!document.querySelector('[data-task-thread]')");
    let ended = loop {
        if tripped.lock().unwrap().is_some() {
            break "stopped by the guard";
        }
        if std::time::Instant::now() > deadline {
            break "out of time";
        }
        let done = n.evaluer("!!document.querySelector('[data-task-thread] [data-conclusion]')");
        if done == json!(true) {
            break "concluded";
        }
        std::thread::sleep(std::time::Duration::from_secs(2));
    };
    for _ in 0..10 {
        n.evaluer("true");
        std::thread::sleep(std::time::Duration::from_millis(300));
    }
    let conclusion = n.evaluer("document.querySelector('[data-task-thread] [data-conclusion]')?.innerText ?? ''").as_str().unwrap_or_default().to_string();
    let thread_text = n.evaluer("document.querySelector('[data-task-thread]')?.innerText ?? ''").as_str().unwrap_or_default().to_string();
    let film = n.end_the_film().expect("a film").unwrap_or_else(|e| panic!("the film is made: {e}"));
    let journals = the_journals(&dir.path().join("runs"));
    std::fs::write(proofs.join("trace.json"), serde_json::to_vec_pretty(&journals).unwrap()).unwrap();
    std::fs::write(proofs.join("thread.txt"), &thread_text).unwrap();
    let expected_answers = serde_json::from_slice::<Value>(&std::fs::read(fixture().join("attendu.json")).unwrap()).unwrap();
    // An answer is named by its code or by its product's name, as a person writes it.
    let products: std::collections::HashMap<String, String> = serde_json::from_slice::<Value>(&std::fs::read(fixture().join(PRODUCTS)).unwrap()).unwrap()
        .as_array().unwrap().iter().filter_map(|p| Some((p["code"].as_str()?.to_string(), p["nom"].as_str()?.to_string()))).collect();
    // The typographic apostrophe a model writes is the fixture's own.
    let plain = |t: &str| t.replace(['\u{2019}', '\u{02BC}'], "'");
    let thread_plain = plain(&thread_text);
    let named = |code: &str| conclusion.contains(code) || thread_text.contains(code) || products.get(code).is_some_and(|n| thread_plain.contains(plain(n).as_str()));
    let names = |codes: Vec<String>| -> Vec<String> { codes.into_iter().filter(|c| named(c)).collect() };
    let true_codes: Vec<String> = expected_answers["answers"].as_array().unwrap().iter().filter_map(|a| a["code"].as_str().map(str::to_string)).collect();
    let trap_codes: Vec<String> = expected_answers["traps"].as_object().unwrap().keys().cloned().collect();
    let created_backends = journals.iter().flat_map(|j| j["evenements"].as_array().cloned().unwrap_or_default()).filter(|e| e["kind"] == "ToolCallStarted" && e["tool"] == "create_backend").count();
    let verdict = json!({
        "mode": "real", "model": expected, "port": port, "ended": ended, "minutes": started.elapsed().as_secs() / 60,
        "model_calls": calls.load(Ordering::SeqCst), "tokens": used.load(Ordering::SeqCst), "cap_tokens": cap,
        "guard": tripped.lock().unwrap().clone(), "film": film, "journals": journals.len(),
        "conclusion": conclusion, "true_answers_named": names(true_codes.clone()), "of_true_answers": true_codes.len(),
        "traps_named": names(trap_codes), "request": request,
        "backend_created": created_backends,
    });
    std::fs::write(proofs.join("verdict.json"), serde_json::to_vec_pretty(&verdict).unwrap()).unwrap();
    eprintln!("[passe-reelle] {}", serde_json::to_string_pretty(&verdict).unwrap());
    drop(n);
    let (status, _) = crate::daemon_host::tests::demander("POST", &format!("{base}/arret"), Some("j"));
    assert_eq!(status, 200);
    thread.join().unwrap();
    assert!(verdict["guard"].is_null() || ended == "stopped by the guard", "{verdict}");
    assert!(!tripped.lock().unwrap().as_deref().is_some_and(|w| w.contains("not the declared")), "every call by the declared model: {verdict}");
}
