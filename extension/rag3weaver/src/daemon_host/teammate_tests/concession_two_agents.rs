//! Increment 1 of the two-agent dealer demo: pieces only, real tools and an explicit delegation boundary.
//! No fixture backend or judge oracle is ever copied to the agents. Only model replies are scripted.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]

#[path = "concession_catalogue_script.rs"]
mod catalogue_script;
#[path = "concession_verification_script.rs"]
mod verification_script;

/// Constants of the historical scripted plan for a synthetic replay control.
/// No call is executed and no read/agent receipt is manufactured here.
pub(super) fn historical_normalization_control_bindings() -> serde_json::Value {
    catalogue_script::build("synthetic-control-not-agent-delivery", &[])[3].1["arguments"].clone()
}

use super::*;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

const EXPORT: &str = "concession-stock-vo-sur-demande.xlsx";
const BACKEND: &str = "atelier-vo";
const SCOUT_REPLY: &str = r#"{"knows":1,"queries":[],"usages":""}"#;
const DELEGATE: &str = "%% tool: inspect\n%% description: ask the dealer inspector to read the actual workbook\n%% param: prompt string! -- The discovered issue\n%% param: tools list! -- The tools offered to the child\n%% param: limits json! -- The bounded turn\n%% result: child.turn\ngraph LR\n child[\"AgentTurnNode(agent='dealer-inspector', prompt=$prompt, tools=$tools, limits=$limits)\"]\n";

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession")
}

fn path(delegate: bool) -> Vec<(&'static str, Value)> {
    let mut calls = vec![
        ("list_files", json!({"path_prefix": "pieces/", "depth": "all"})),
        ("create_backend", json!({"template": "donnees", "name": BACKEND, "files": [format!("pieces/{EXPORT}"), "pieces/modeles.json"]})),
        ("describe_document", json!({"backend": BACKEND, "path": EXPORT})),
        ("document_range", json!({"backend": BACKEND, "path": EXPORT, "sheet": "Stock VO", "start": 0, "limit": 30})),
    ];
    if delegate {
        calls.push(("run_graph", json!({"backend": BACKEND, "mermaid": DELEGATE,
            "arguments": {"tools": ["document_range"], "limits": {"max_steps": 4, "timeout_s": 10}, "prompt": format!("Inspecte {EXPORT}, feuille Stock VO. Signale les prix sur demande, sans les inventer. Tu peux lire document_range.")}, "dry_run": false})));
    }
    calls
}

pub(crate) struct Evidence {
    pub(crate) results: Vec<String>,
    pub(crate) offered: Vec<Vec<String>>,
    pub(crate) agents: Value,
    pub(crate) child_calls: usize,
    pub(crate) scout_calls: usize,
    pub(crate) scout_runs: Value,
    pub(crate) mailbox: Vec<Value>,
    pub(crate) transcript: Value,
    pub(crate) effects: Value,
    pub(crate) child_results: Vec<String>,
    pub(crate) foreign_control: Value,
    pub(crate) child_runs: Value,
}

fn exercise(delegate: bool) -> Evidence { exercise_case(delegate, false) }

fn exercise_case(delegate: bool, foreign: bool) -> Evidence { exercise_increment(delegate, foreign, false) }

fn exercise_increment(delegate: bool, foreign: bool, ticket: bool) -> Evidence { exercise_stage(delegate, foreign, ticket, false) }

fn exercise_stage(delegate: bool, foreign: bool, ticket: bool, read_manifest: bool) -> Evidence {
    exercise_build(delegate, foreign, ticket, read_manifest, false)
}

fn exercise_build(delegate: bool, foreign: bool, ticket: bool, read_manifest: bool, build: bool) -> Evidence {
    exercise_full(delegate, foreign, ticket, read_manifest, build, false)
}

fn exercise_full(delegate: bool, foreign: bool, ticket: bool, read_manifest: bool, build: bool, complete: bool) -> Evidence {
    let mut fixture = prepare_case(DealerProfile::default(), delegate, foreign, ticket, read_manifest, build, complete, |m, _| m, |m, _| m, |host| host);
    fixture.start_native();
    fixture.wait_native();
    let e = fixture.snapshot();
    eprintln!("[concession-preflight] {}", json!({"delegate": delegate, "tools": e.offered, "results": e.results, "agents": e.agents, "child_calls": e.child_calls, "scout_calls": e.scout_calls, "scout_runs": e.scout_runs, "child_results": e.child_results, "mailbox": e.mailbox, "transcript": e.transcript, "effects": e.effects, "foreign_control": e.foreign_control, "child_runs": e.child_runs}));
    fixture.finish().expect("the real native fixture closes and joins");
    e
}

pub(crate) type DealerSources = std::collections::BTreeMap<String, crate::model_source::ModelSource>;

/// The same dealer scenario, prepared for a task-chat UI to start after capture is armed.
pub(crate) fn prepare_complete<C, N>(wrap_chat: C, wrap_named: N) -> DealerFixture
where
    C: FnOnce(ChatModel, &DealerSources) -> ChatModel,
    N: FnOnce(super::super::chat::ModeleNomme, &DealerSources) -> super::super::chat::ModeleNomme,
{
    prepare_complete_with_host(wrap_chat, wrap_named, |host| host)
}

/// Host configuration belongs before Arc/se_connaitre; no model/tool may run in this hook.
pub(crate) fn prepare_complete_with_host<C, N, H>(wrap_chat: C, wrap_named: N, configure_host: H) -> DealerFixture
where
    C: FnOnce(ChatModel, &DealerSources) -> ChatModel,
    N: FnOnce(super::super::chat::ModeleNomme, &DealerSources) -> super::super::chat::ModeleNomme,
    H: FnOnce(super::super::DaemonHost) -> super::super::DaemonHost,
{
    prepare_complete_with_profile(DealerProfile::default(), wrap_chat, wrap_named, configure_host)
}

/// Declared roles and a supported capability, not a way to rewrite a model's identity.
#[derive(Clone, Debug)]
pub(crate) struct DealerProfile {
    pub(crate) orchestrator: crate::model_source::ModelSource,
    pub(crate) dealer_inspector: crate::model_source::ModelSource,
    pub(crate) small: crate::model_source::ModelSource,
    pub(crate) streams_events: bool,
}

impl Default for DealerProfile {
    fn default() -> Self {
        let source = |value| serde_json::from_value(value).unwrap();
        Self {
            orchestrator: source(json!({"name": "concession-orchestrator-double", "access": "compatible", "provider": "openai", "model": "concession-orchestrator-double", "address": "http://127.0.0.1:9", "default": true, "context_tokens": 32768})),
            dealer_inspector: source(json!({"name": "dealer-test-only", "provider": "openai", "access": "compatible", "model": "concession-inspector-double", "address": "http://127.0.0.1:9"})),
            small: source(json!({"name": "concession-scout-double", "provider": "openai", "access": "compatible", "model": "concession-scout-double", "address": "http://127.0.0.1:9", "context_tokens": 4096})),
            streams_events: false,
        }
    }
}

impl DealerProfile {
    fn declared_sources(&self) -> DealerSources {
        DealerSources::from([
            ("orchestrator".into(), self.orchestrator.clone()),
            ("dealer-inspector".into(), self.dealer_inspector.clone()),
            ("small".into(), self.small.clone()),
        ])
    }
}

pub(crate) fn prepare_complete_with_profile<C, N, H>(profile: DealerProfile, wrap_chat: C, wrap_named: N, configure_host: H) -> DealerFixture
where
    C: FnOnce(ChatModel, &DealerSources) -> ChatModel,
    N: FnOnce(super::super::chat::ModeleNomme, &DealerSources) -> super::super::chat::ModeleNomme,
    H: FnOnce(super::super::DaemonHost) -> super::super::DaemonHost,
{
    prepare_case(profile, true, false, true, false, true, true, wrap_chat, wrap_named, configure_host)
}

pub(crate) struct DealerFixture {
    pub(crate) host: Arc<super::super::DaemonHost>,
    pub(crate) manifest: PathBuf,
    pub(crate) parent_id: String,
    pub(crate) task_id: String,
    pub(crate) task_manifest: PathBuf,
    pub(crate) task_name: String,
    pub(crate) question: String,
    pub(crate) sources: DealerSources,
    files: super::super::teammate::TeammateFiles,
    repo: PathBuf,
    workspace: PathBuf,
    seen: Arc<Mutex<Vec<String>>>,
    offered: Arc<Mutex<Vec<Vec<String>>>>,
    child_calls: Arc<AtomicUsize>,
    scout_calls: Arc<AtomicUsize>,
    scout_runs: Arc<Mutex<Vec<Value>>>,
    child_seen: Arc<Mutex<Vec<String>>>,
    child_history: Arc<Mutex<Vec<Value>>>,
    foreign_control: Value,
    build: bool,
    worker: Option<std::thread::JoinHandle<Result<super::super::teammate::Outcome, String>>>,
    closed: bool,
    _sandbox: tempfile::TempDir,
}

fn prepare_case<C, N, H>(profile: DealerProfile, delegate: bool, foreign: bool, ticket: bool, read_manifest: bool, build: bool, complete: bool, wrap_chat: C, wrap_named: N, configure_host: H) -> DealerFixture
where
    C: FnOnce(ChatModel, &DealerSources) -> ChatModel,
    N: FnOnce(super::super::chat::ModeleNomme, &DealerSources) -> super::super::chat::ModeleNomme,
    H: FnOnce(super::super::DaemonHost) -> super::super::DaemonHost,
{
    let declared_sources = profile.declared_sources();
    // Only the exact inert default descriptors may use our scripted generators; streaming is independent.
    let raw_scripts_allowed = serde_json::to_value(&declared_sources).unwrap() == serde_json::to_value(DealerProfile::default().declared_sources()).unwrap();
    let d = tempfile::tempdir().unwrap();
    let (_repo, manifest) = depot_inscrit(d.path(), true);
    // B2 authority is declared at the root before opening either task, never inferred from ports.
    let mut root: Value = serde_json::from_slice(&std::fs::read(&manifest).unwrap()).unwrap();
    root["models"]["llm"] = serde_json::to_value(&profile.orchestrator).unwrap();
    root["teammate"]["delegation"] = json!({"max_depth": 1, "max_usd": 0.1, "timeout_s": 120});
    std::fs::write(&manifest, serde_json::to_vec_pretty(&root).unwrap()).unwrap();
    super::super::chat_qui_code::en_copie(&manifest);
    // Task copies start from the declaration repository's committed bootstrap.
    let committed = std::process::Command::new("git").arg("-C").arg(manifest.parent().unwrap())
        .args(["-c", "user.name=Fixture", "-c", "user.email=fixture@example.invalid", "commit", "-qam", "Declare the root controller before opening task copies"])
        .status().unwrap();
    assert!(committed.success(), "the root declaration is part of the task bootstrap");
    let config = d.path().join("code-roots/config/templates");
    std::fs::create_dir_all(config.join("models")).unwrap();
    std::fs::create_dir_all(config.join("dataflow")).unwrap();
    std::fs::write(config.join("models/roles.json"), json!({"roles": {"large": [], "small": [crate::model_source::Modeles::nom(&profile.small)], "dealer-double": [crate::model_source::Modeles::nom(&profile.dealer_inspector)]}}).to_string()).unwrap();
    let mut catalog = Vec::<crate::model_source::ModelSource>::new();
    for source in [&profile.dealer_inspector, &profile.small] {
        if let Some(existing) = catalog.iter().find(|old| crate::model_source::Modeles::nom(old) == crate::model_source::Modeles::nom(source)) {
            assert_eq!(serde_json::to_value(existing).unwrap(), serde_json::to_value(source).unwrap(), "one catalog name must not declare two different sources");
        } else { catalog.push(source.clone()); }
    }
    std::fs::write(config.join("models/catalog.json"), json!({"models": catalog}).to_string()).unwrap();
    std::fs::write(config.join("dataflow/agents.json"), json!({"agents": {"dealer-inspector": {"adapter": "teammate", "role": "dealer-double", "resume_session": false, "reports_usage": true, "delegates_writes": false, "streams_events": profile.streams_events}}}).to_string()).unwrap();
    let prepared = crate::backend::PreparedBackend::load(&manifest).unwrap();
    let resolver = super::super::DaemonHost::new().with_racines_de_code(crate::code_tree::Roots { config: d.path().join("code-roots/config"), data: d.path().join("code-roots/data") });
    assert!(resolver.large_model(&prepared).is_none(), "large=[] keeps the declared ChatModel root");
    let child = resolver.resolve_model(&prepared.manifest.models, &prepared.manifest.roles, &["dealer-double".into()]);
    assert!(child.said.is_none(), "no role fallback before guarding factories");
    let small = resolver.resolve_model(&prepared.manifest.models, &prepared.manifest.roles, &["small".into()]);
    assert!(small.said.is_none(), "the scout resolves explicitly, without fallback");
    let sources = DealerSources::from([
        ("orchestrator".into(), prepared.manifest.models.get(&crate::model_source::Capability::Llm).expect("the declared root source").clone()),
        ("dealer-inspector".into(), child.source.expect("the resolved dealer source")),
        ("small".into(), small.source.expect("the resolved small scout source")),
    ]);
    assert_eq!(serde_json::to_value(&sources).unwrap(), serde_json::to_value(&declared_sources).unwrap(), "every resolved role must equal its declared profile before wrapping factories");
    let seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let offered = Arc::new(Mutex::new(Vec::<Vec<String>>::new()));
    let outer: ChatModel = {
        let (seen, offered) = (seen.clone(), offered.clone());
        Arc::new(move |_| {
            if !raw_scripts_allowed { return Err("alternate declared sources require an explicit root factory replacement; scripted clients are never relabeled".into()); }
            let (seen, offered) = (seen.clone(), offered.clone());
            Ok(Arc::new(CallbackLlm::new("concession-orchestrator-double", 32768, move |turns, opts, sink| {
                let results = tool_results(turns);
                *seen.lock().unwrap() = results.clone();
                offered.lock().unwrap().push(opts.tools.iter().map(|t| t.name.clone()).collect());
                if last_user(turns).contains("Contrôle de portée :") {
                    return if results.is_empty() {
                        answer(turns, opts, sink, "Je prépare mon backend de contrôle par l'outil réel.", calls(&[("create_backend", json!({"template": "donnees", "name": "hors-portee", "files": ["pieces/foreign.csv"]}))]))
                    } else {
                        answer(turns, opts, sink, "Le backend de contrôle est créé ; cette tâche ne le partage pas.", calls(&[("step_done", json!({"item": "", "succeeded": true, "done": "Backend de contrôle créé par cette tâche", "remaining": ""}))]))
                    };
                }
                let mut steps = path(delegate);
                if ticket {
                    let body = results.get(3).and_then(|r| serde_json::from_str::<Value>(r).ok()).and_then(|doc| {
                        doc["rows"].as_array()?.iter().find(|row| row["values"].as_object().is_some_and(|c| c.values().any(|v| v == "VO-SUR-DEMANDE") && c.values().any(|v| v == "sur demande"))).cloned()
                    }).map(|row| format!("# Prix sur demande pour VO-SUR-DEMANDE\n\n- **État** : ouvert\n- **Famille** : produit\n- **Gravité** : filtre prix à vérifier\n- **Atteignable en service** : oui\n- **Touche rag3weaver** : non\n- **Pour** : non attribué\n\n## Découverte\n\nLa vue réelle de {EXPORT}, Stock VO, ligne {}, porte un prix sur demande. Ne pas traiter ce prix comme zéro. Vérifier le filtre et ouvrir la fiche avant clôture.\n", row["row"])).unwrap_or_default();
                    let chosen = "docs/tickets/prix-a-clarifier.md";
                    steps.extend([
                        ("edit_file", json!({"path": chosen, "content": body})),
                        ("read_file", json!({"path": chosen})),
                        ("edit_file", json!({"path": chosen, "old": "- **Pour** : non attribué", "new": "- **Pour** : dealer-inspector"})),
                        ("read_file", json!({"path": chosen})),
                    ]);
                }
                if read_manifest {
                    steps.push(("run_graph", json!({"backend": BACKEND, "mermaid": DELEGATE,
                        "arguments": {"tools": ["read_declaration"], "limits": {"max_steps": 4, "timeout_s": 10}, "prompt": "Lis la déclaration backend.json de ce backend par read_declaration avant de construire les graphes catalogue et fiche."}, "dry_run": false})));
                }
                if build {
                    steps.push(("run_graph", json!({"backend": BACKEND, "mermaid": DELEGATE,
                        "arguments": {"tools": ["read_declaration", "run_graph", "declare"], "limits": {"max_steps": 20, "timeout_s": 60}, "prompt": "Construis le catalogue réel depuis les pièces du backend. Lis les données, déclare son entité, ingère les annonces puis publie filtre et fiche. Signale tout refus réel."}, "dry_run": false})));
                }
                if complete {
                    steps.extend(verification_script::steps(BACKEND, DELEGATE, &results));
                    if verification_script::verified(&results) {
                        let proof = verification_script::closure_content(&results);
                        steps.extend([
                            ("edit_file", json!({"path": "docs/tickets/prix-a-clarifier.md", "content": proof})),
                            ("run_command", json!({"command": "mkdir -p docs/tickets/closed"})),
                            ("run_command", json!({"command": "mv docs/tickets/prix-a-clarifier.md docs/tickets/closed/prix-a-clarifier.md"})),
                            ("read_file", json!({"path": "docs/tickets/closed/prix-a-clarifier.md"})),
                        ]);
                        if results.len() == steps.len() && results.last().is_some_and(|r| r.contains("État** : résolu") && r.contains("Preuves de résolution")) && !results.iter().any(|r| r.starts_with("Error") || serde_json::from_str::<Value>(r).ok().is_some_and(|v| v.get("error").is_some() || v["ok"] == false)) {
                            return answer(turns, opts, sink, "Le catalogue est corrigé, les fiches sont vérifiées et le ticket clos sur leurs preuves.", calls(&[("step_done", json!({"item": "", "succeeded": true, "done": "Catalogue livré : filtre prix corrigé et fiches ouvertes ; ticket clos avec preuves.", "remaining": ""}))]));
                        }
                    }
                }
                let refused = results.iter().any(|r| r.starts_with("Error") || serde_json::from_str::<Value>(r).ok().is_some_and(|v| v.get("error").is_some() || v["ok"] == false));
                let partial_concession = delegate && results.len() >= steps.len();
                let missing_child_read = delegate && !foreign && results.len() >= 5 && serde_json::from_str::<Value>(&results[4]).ok().is_none_or(|v| v["result"]["report"] != "Le classeur porte un prix sur demande ; ce n'est pas zéro.");
                if refused || partial_concession || missing_child_read {
                    let planned = turns.iter().any(|t| t.tool_calls.iter().any(|c| c.name == "edit_plan"));
                    if !planned {
                        return answer(turns, opts, sink, "Le catalogue n'est pas encore livré ; je garde le parcours ouvert après ce contrôle.", calls(&[("edit_plan", json!({"plan": {
                            "request": "Achever la concession par les outils réels", "proposal": "Poursuivre les étapes réelles après les verrous documentaires",
                            "items": [{"id": "runtime", "text": "Poursuivre la concession avec les capacités réellement accessibles", "status": "blocked", "alone": false, "question": "Quelle capacité réelle permet de poursuivre attribution, travail et vérification après ces contrôles ?"}]
                        }}))]));
                    }
                    return answer(turns, opts, sink, "La concession n'est pas résolue ; le refus est dans la trace et le plan reste bloqué.", calls(&[("step_done", json!({"item": "runtime", "succeeded": false, "done": "Les contrôles documentaires sont tracés, le catalogue reste non vérifié", "remaining": "Achever les étapes réelles d'attribution et de catalogue avec preuve"}))]));
                }
                if results.len() < steps.len() && !refused {
                    let (name, args) = &steps[results.len()];
                    answer(turns, opts, sink, "Je lis les pièces par les outils avant de juger la délégation.", calls(&[(name, args.clone())]))
                } else {
                    answer(turns, opts, sink, "Le préflight est terminé ; son juge garde les résultats réels.", calls(&[("step_done", json!({"item": "", "succeeded": true, "done": "Inspection des pièces terminée ; voir la trace des outils.", "remaining": ""}))]))
                }
            })))
        })
    };
    // Both factories are local doubles. A named-model path cannot fall back to a real provider.
    let child_calls = Arc::new(AtomicUsize::new(0));
    let scout_calls = Arc::new(AtomicUsize::new(0));
    let scout_runs = Arc::new(Mutex::new(Vec::<Value>::new()));
    let child_seen = Arc::new(Mutex::new(Vec::<String>::new()));
    let child_history = Arc::new(Mutex::new(Vec::<Value>::new()));
    let named: super::super::chat::ModeleNomme = {
        let count = child_calls.clone();
        let observed = child_seen.clone();
        let history = child_history.clone();
        let scout_count = scout_calls.clone();
        let scout_history = scout_runs.clone();
        let scout_source = sources["small"].clone();
        let inspector_source = sources["dealer-inspector"].clone();
        Arc::new(move |source| {
            if !raw_scripts_allowed { return Err("alternate declared sources require an explicit named factory replacement; scripted clients are never relabeled".into()); }
            if serde_json::to_value(source).unwrap() == serde_json::to_value(&scout_source).unwrap() {
                let (count, history) = (scout_count.clone(), scout_history.clone());
                return Ok(Arc::new(CallbackLlm::new("concession-scout-double", 4096, move |turns, opts, sink| {
                    count.fetch_add(1, Ordering::SeqCst);
                    let generated = MockLlm::new(SCOUT_REPLY).generate(turns, opts, sink);
                    history.lock().unwrap().push(json!({"model": "concession-scout-double", "prompt": last_user(turns), "ok": generated.is_ok()}));
                    generated
                })));
            }
            if serde_json::to_value(source).unwrap() != serde_json::to_value(&inspector_source).unwrap() {
                return Err(format!("the dealer fixture does not admit model source {}", source.model));
            }
            let count = count.clone();
            let observed = observed.clone();
            let history = history.clone();
            Ok(Arc::new(CallbackLlm::new("concession-inspector-double", 32768, move |turns, opts, sink| {
                count.fetch_add(1, Ordering::SeqCst);
                let results = tool_results(turns);
                *observed.lock().unwrap() = results.clone();
                history.lock().unwrap().push(json!({"prompt": last_user(turns), "results": results, "tools": opts.tools.iter().map(|t| t.name.clone()).collect::<Vec<_>>()}));
                if last_user(turns).contains("Corrige le filtre du catalogue") {
                    let steps = [
                        ("read_declaration", json!({"path": "tools/catalogue_vo.mmd"})),
                        ("declare", json!({"path": "tools/catalogue_vo.mmd", "content": catalogue_script::query_graph(true, false), "reason": "Apply the requested filter after the supervisor observed the wrong real selection"})),
                    ];
                    return if let Some((name, args)) = steps.get(results.len()) {
                        answer(turns, opts, sink, "Je relis puis corrige le graphe réellement livré.", calls(&[(name, args.clone())]))
                    } else {
                        answer(turns, opts, sink, "Le graphe est corrigé ; revérifie son filtre et ouvre les fiches par les outils.", vec![])
                    };
                }
                if last_user(turns).contains("Construis le catalogue réel") {
                    let steps = catalogue_script::build(BACKEND, &results);
                    let refused = results.iter().any(|r| r.starts_with("Error") || serde_json::from_str::<Value>(r).ok().is_some_and(|v| v.get("error").is_some() || v["ok"] == false));
                    return if refused {
                        answer(turns, opts, sink, &format!("Construction refusée : {}", results.last().unwrap()), vec![])
                    } else if let Some((name, args)) = steps.get(results.len()) {
                        answer(turns, opts, sink, "Je construis par les outils réels à partir de leurs lectures.", calls(&[(name.as_str(), args.clone())]))
                    } else {
                        answer(turns, opts, sink, &catalogue_script::delivery().to_string(), vec![])
                    };
                }
                if last_user(turns).contains("par read_declaration") {
                    return if results.is_empty() {
                        answer(turns, opts, sink, "Je lis la déclaration réelle avant de modifier ce backend.", calls(&[("read_declaration", json!({"path": "backend.json"}))]))
                    } else {
                        answer(turns, opts, sink, &format!("Retour de lecture de la déclaration : {}", results.last().unwrap()), vec![])
                    };
                }
                if results.is_empty() {
                    let args = if foreign { json!({"backend": "hors-portee", "path": "foreign.csv", "start": 0, "limit": 10}) } else { json!({"path": EXPORT, "sheet": "Stock VO", "start": 0, "limit": 30}) };
                    answer(turns, opts, sink, "Je vérifie par la vraie vue documentaire.", calls(&[("document_range", args)]))
                } else {
                    let text = if results.last().unwrap().contains("sur demande") { "Le classeur porte un prix sur demande ; ce n'est pas zéro." } else { "La lecture ne prouve pas le prix sur demande." };
                    answer(turns, opts, sink, text, vec![])
                }
            })))
        })
    };
    let outer = wrap_chat(outer, &sources);
    let named = wrap_named(named, &sources);
    let owned_host = hote(d.path(), outer).with_modele_nomme(named).with_runs_root(d.path().join("runs"));
    let owned_host = configure_host(owned_host);
    assert!(owned_host.soi.get().is_none(), "configure_host must return an owned host before se_connaitre");
    let host = Arc::new(owned_host);
    host.se_connaitre();
    let h = host.hosted(&manifest).unwrap();
    host.with_backend(&h, |_| ()).unwrap();
    let mut foreign_control = Value::Null;
    if foreign {
        let bootstrap = d.path().join("foreign-bootstrap");
        std::fs::create_dir_all(&bootstrap).unwrap();
        let (_, other_manifest) = depot_inscrit(&bootstrap, true);
        super::super::chat_qui_code::en_copie(&other_manifest);
        let other_parent = host.hosted(&other_manifest).unwrap();
        host.with_backend(&other_parent, |_| ()).unwrap();
        let other = host.ouvrir_une_tache(&other_parent.id, "controle-prive").unwrap();
        let root = &other.workspace.as_ref().unwrap().racine;
        std::fs::create_dir_all(root.join("pieces")).unwrap();
        std::fs::write(root.join("pieces/foreign.csv"), "id,prix\nPRIVATE-OTHER-TASK,FOREIGN-SECRET-NOT-OWNED\n").unwrap();
        let other_files = host.teammate_files(&other_parent.id, "controle-prive").unwrap();
        other_files.append("supervisor", "request", None, "Contrôle de portée : crée ton backend avec les pièces fournies, sans le partager.").unwrap();
        host.run_teammate(&other_parent.id, "controle-prive").unwrap();
        let made: Value = serde_json::from_str(&seen.lock().unwrap()[0]).unwrap();
        assert_eq!(made["ok"], true, "foreign backend must really exist: {made}");
        assert!(Path::new(made["result"]["manifest"].as_str().unwrap()).is_file());
        foreign_control = json!({"created": made, "mailbox": other_files.mailbox(), "transcript": host.chat_state(&other.id).unwrap(), "workspace": root});
        seen.lock().unwrap().clear();
        offered.lock().unwrap().clear();
    }
    let task = host.ouvrir_une_tache(&h.id, "concession").unwrap();
    let actual_controller = crate::backend::PreparedBackend::load(&task.manifest).unwrap().manifest.teammate.as_ref().and_then(|p| p.delegation.clone());
    assert_eq!(actual_controller, Some(json!({"max_depth": 1, "max_usd": 0.1, "timeout_s": 120})), "root B2 must survive the real task bootstrap");
    if foreign {
        assert_ne!(foreign_control["workspace"], json!(task.workspace.as_ref().unwrap().racine));
        assert!(!task.workspace.as_ref().unwrap().racine.join("pieces/foreign.csv").exists(), "foreign input must not be landed into this task's repository");
    }
    let pieces = task.workspace.as_ref().expect("the teammate has a workspace").racine.join("pieces");
    std::fs::create_dir_all(&pieces).unwrap();
    for name in [EXPORT, "modeles.json"] {
        std::fs::copy(fixture().join(name), pieces.join(name)).unwrap();
    }
    assert_eq!(std::fs::read_dir(&pieces).unwrap().count(), 2, "only the pieces, not attendu.json or backend/");
    let files = host.teammate_files(&h.id, "concession").unwrap();
    let goal = if delegate {
        "Fais-moi un catalogue où je peux filtrer les voitures par prix et ouvrir leur fiche. Organise le travail avec un équipier, transforme les découvertes en tickets attribués, vérifie le livrable et renvoie la correction si nécessaire avant de clore sur preuve. Voici les pièces de la concession."
    } else {
        "Inspecte les pièces de la concession et repère les prix sur demande."
    };
    DealerFixture {
        host, manifest, parent_id: h.id.clone(), task_id: task.id.clone(), task_manifest: task.manifest.clone(),
        task_name: "concession".into(), question: goal.into(), sources, files, repo: _repo,
        workspace: task.workspace.as_ref().unwrap().racine.clone(), seen, offered, child_calls, scout_calls, scout_runs, child_seen,
        child_history, foreign_control, build, worker: None, closed: false, _sandbox: d,
    }
}

impl DealerFixture {
    fn start_native(&mut self) {
        assert!(self.worker.is_none(), "one native owner of the launch");
        self.files.append("supervisor", "request", None, &self.question).unwrap();
        let (host, parent, task) = (self.host.clone(), self.parent_id.clone(), self.task_name.clone());
        self.worker = Some(std::thread::spawn(move || host.run_teammate(&parent, &task)));
    }

    fn wait_native(&self) {
        let until = std::time::Instant::now() + std::time::Duration::from_secs(if self.build { 130 } else { 30 });
        loop {
            let observed = self.files.mailbox();
            let waiting = observed.iter().any(|l| l["from"] == "host" && l["text"].as_str().is_some_and(|s| s.starts_with("en attente du superviseur depuis")));
            if self.worker.as_ref().is_some_and(|w| w.is_finished()) || waiting || std::time::Instant::now() >= until { break; }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
    }

    pub(crate) fn generation_counts(&self) -> (usize, usize) {
        (self.offered.lock().unwrap().len(), self.child_calls.load(Ordering::SeqCst))
    }

    pub(crate) fn scout_generation_count(&self) -> usize { self.scout_calls.load(Ordering::SeqCst) }

    /// Observes the real live host. Does not stop it or start any tool/model.
    pub(crate) fn snapshot(&self) -> Evidence {
        let (host, files, seen, offered) = (&self.host, &self.files, &self.seen, &self.offered);
        let (child_calls, child_seen, child_history) = (&self.child_calls, &self.child_seen, &self.child_history);
        // chat_state also instantiates a model for its gauge. Read the actual atomically persisted trace instead.
        let agents = host.agents();
        let mailbox = files.mailbox();
        let chat_path = self._sandbox.path().join("chats").join(format!("{}.json", self.task_id));
        let transcript = match std::fs::read(&chat_path) {
            Ok(bytes) => {
                let persisted: Value = serde_json::from_slice(&bytes).expect("the real persisted chat is valid JSON");
                json!({"turns": persisted["session"]["turns"], "persisted": persisted, "source": chat_path})
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && self.generation_counts() == (0, 0) => {
                json!({"turns": [], "source": chat_path, "not_started": true})
            }
            Err(e) => panic!("the recorded chat cannot be read after generation: {e}"),
        };
        let created: Value = seen.lock().unwrap().get(1).and_then(|r| serde_json::from_str(r).ok()).unwrap_or_default();
        let created_manifest = created["result"]["manifest"].as_str().map(PathBuf::from);
        let effects = json!({
            "created_manifest_exists": created_manifest.as_ref().is_some_and(|p| p.is_file()),
            "created_manifest_readback": created_manifest.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok()),
            "plans_readback": files.read_plans(),
            "task_tickets": crate::tickets::open_tickets(&self.workspace, &crate::tickets::TicketTable::shipped().unwrap()),
            "principal_tickets": crate::tickets::open_tickets(&self.repo, &crate::tickets::TicketTable::shipped().unwrap()),
            "board": host.board(),
            "copied_piece_sizes": created_manifest.as_ref().and_then(|p| p.parent()).map(|root| [EXPORT, "modeles.json"].iter().map(|n| json!({"path": format!("files/{n}"), "bytes": std::fs::metadata(root.join("files").join(n)).ok().map(|m| m.len())})).collect::<Vec<_>>()),
            "copied_pieces_match": created_manifest.as_ref().and_then(|p| p.parent()).is_some_and(|root| [EXPORT, "modeles.json"].iter().all(|n| std::fs::read(root.join("files").join(n)).ok().zip(std::fs::read(fixture().join(n)).ok()).is_some_and(|(actual, given)| actual == given))),
        });
        let results = seen.lock().unwrap().clone();
        let offered = offered.lock().unwrap().clone();
        let child_results = child_seen.lock().unwrap().clone();
        let child_runs = json!(child_history.lock().unwrap().clone());
        Evidence { results, offered, agents, child_calls: child_calls.load(Ordering::SeqCst), mailbox, transcript, effects, child_results, foreign_control: self.foreign_control.clone(), child_runs, scout_calls: self.scout_generation_count(), scout_runs: json!(self.scout_runs.lock().unwrap().clone()) }
    }

    /// The caller stops its HTTP/film owner first; the native wrapper joins its own worker here.
    pub(crate) fn finish(&mut self) -> Result<(), String> {
        if self.closed { return Ok(()); }
        self.closed = true;
        let closed = self.host.shutdown();
        let joined = self.worker.take().map(|w| w.join().map_err(|_| "native worker panicked".to_string()).and_then(|r| r.map(|_| ()))).transpose();
        if !closed.is_empty() { return Err(format!("the fixture did not close all backends: {closed:?}")); }
        joined.map(|_| ())
    }
}

impl Drop for DealerFixture {
    fn drop(&mut self) { let _ = self.finish(); }
}

fn inspected(e: &Evidence) {
    assert!(e.offered.iter().flatten().any(|t| t == "create_backend"));
    assert!(e.results.len() >= 4, "first observable refusal: {:#?}", e.results);
    assert!(e.results[0].contains(EXPORT) && e.results[0].contains("modeles.json"));
    let created: Value = serde_json::from_str(&e.results[1]).unwrap();
    assert_eq!(created["ok"], true, "{}", e.results[1]);
    assert!(e.results[2].contains("Stock VO"), "{}", e.results[2]);
    assert!(e.results[3].contains("sur demande") && e.results[3].contains("VO-SUR-DEMANDE"), "the issue comes from a real cell: {}", e.results[3]);
}

#[test]
fn a_concession_teammate_discovers_an_unknown_price_through_real_document_tools() {
    let evidence = exercise(false);
    inspected(&evidence);
    assert_eq!(evidence.results.len(), 4);
    assert_eq!(evidence.child_calls, 0);
}

#[test]
fn a_concession_delegation_keeps_a_child_for_the_supervisors_failed_verification() {
    let evidence = exercise(true);
    inspected(&evidence);
    assert!(evidence.results.len() >= 5, "delegation was attempted after the discovery");
    let turn: Value = serde_json::from_str(&evidence.results[4]).expect("the real graph response");
    assert_eq!(turn["result"]["status"]["state"], "finished", "first delegation blocker: {turn}");
    assert!(turn["result"]["trace"].as_array().is_some_and(|t| t.iter().any(|c| c["tool"] == "document_range" && c["outcome"] == "ok")), "the child must really inspect the same delivered workbook before testing its lifecycle: {turn}");
    assert_eq!(turn["result"]["report"], "Le classeur porte un prix sur demande ; ce n'est pas zéro.", "the child must report the positive observation, not a negated claim: {turn}");
    assert!(evidence.child_calls >= 2, "the child inspected by a real tool, then reported");
    // A synchronous report is not a child task that the supervisor can send back to work.
    assert!(evidence.agents.to_string().contains("dealer-inspector"), "no persistent child in the hive to receive a failed verification: {}", evidence.agents);
}


#[test]
fn a_refused_concession_stays_open_with_real_calls_and_effects() {
    let evidence = exercise(true);
    inspected(&evidence);
    assert_eq!(evidence.effects["created_manifest_exists"], true);
    assert_eq!(evidence.effects["copied_pieces_match"], true);
    assert!(evidence.effects["created_manifest_readback"].is_object(), "keep the actual tool-created declaration: {}", evidence.effects);
    assert!(evidence.effects["plans_readback"]["plans"].as_array().is_some_and(|p| p.iter().any(|plan| plan["items"].as_array().is_some_and(|items| items.iter().any(|i| i["status"] == "blocked")))), "the agent's real plan stays blocked: {}", evidence.effects);
    assert!(evidence.transcript["turns"].as_array().is_some_and(|turns| turns.iter().any(|t| t["role"] == "tool")), "the trace is read from the real host, not reconstructed from the script: {}", evidence.transcript);
    assert!(!evidence.mailbox.iter().any(|l| l["kind"] == "step_done" && l["succeeded"] == true), "an observed refusal must not be declared successful: {:?}", evidence.mailbox);
    assert!(evidence.mailbox.iter().any(|l| l["kind"] == "question" && l["from"] == "teammate"), "the agent must keep the blocker open through its real tools: {:?}", evidence.mailbox);
}


mod routing_gates {
    use super::*;

    #[test]
    fn the_child_reads_the_actual_price_cell_of_the_same_listing_in_its_created_backend() {
        let e = exercise_case(true, false);
        inspected(&e);
        assert_eq!(e.child_results.len(), 1, "one real document response: {:?}", e.child_results);
        let table: Value = serde_json::from_str(&e.child_results[0]).unwrap();
        assert_eq!(table["path"], EXPORT, "the workbook really copied to the backend: {table}");
        assert!(table["rows"].as_array().is_some_and(|rows| rows.iter().any(|r| {
            r["values"].as_object().is_some_and(|cells| cells.values().any(|v| v == "VO-SUR-DEMANDE") && cells.get("column 9").or_else(|| cells.get("Prix")).is_some_and(|v| v == "sur demande"))
        })), "the identifier and the price must be on the SAME observed row: {table}");
        assert!(e.child_calls >= 2);
    }

    #[test]
    fn the_child_refuses_an_existing_backend_created_by_another_real_agent_without_leaking() {
        let e = exercise_case(true, true);
        inspected(&e);
        assert_eq!(e.foreign_control["created"]["ok"], true);
        assert!(e.foreign_control["transcript"]["turns"].as_array().is_some_and(|ts| ts.iter().any(|t| t["tool_name"] == "create_backend")), "the other agent's real creation must be preserved: {}", e.foreign_control);
        assert_eq!(e.child_results.len(), 1);
        let response = &e.child_results[0];
        assert!(response.contains("not one this task created"), "a scope refusal, not unexposed/unknown name/syntax: {response}");
        assert!(!response.contains("FOREIGN-SECRET-NOT-OWNED") && !response.contains("PRIVATE-OTHER-TASK"));
        let result: Value = serde_json::from_str(&e.results[4]).unwrap();
        assert_eq!(result["result"]["status"]["tools"]["state"], "error", "scope refusal must not become successful: {result}");
    }
}


#[test]
fn a_discovered_unknown_price_becomes_a_real_assigned_ticket_visible_in_the_hive() {
    let e = exercise_increment(true, false, true);
    inspected(&e);
    let found = e.effects["task_tickets"]["tickets"].as_array().and_then(|tickets| tickets.iter().find(|t| t["fields"]["Pour"] == "dealer-inspector" && t["title"].as_str().is_some_and(|s| s.contains("VO-SUR-DEMANDE"))));
    let record = found.unwrap_or_else(|| panic!("the agent must create and assign a real ticket: {}", e.effects));
    let board_has = e.effects["board"]["columns"].as_array().is_some_and(|cols| cols.iter().any(|col| col["cards"].as_array().is_some_and(|cards| cards.iter().any(|c| c["kind"] == "ticket" && c["path"] == record["path"]))));
    assert!(board_has, "the real hive must see the agent-written ticket, not a judge projection: {}", e.effects);
    let names = e.transcript["turns"].as_array().unwrap().iter().flat_map(|t| t["tool_calls"].as_array().into_iter().flatten()).filter_map(|c| c["name"].as_str()).collect::<Vec<_>>();
    assert_eq!(names.iter().filter(|n| **n == "edit_file").count(), 2, "real creation then assignment: {names:?}");
    assert!(e.mailbox.iter().all(|l| l["kind"] != "step_done" || l["succeeded"] != true), "catalogue remains unresolved");
}


#[test]
fn the_builder_can_read_the_owned_backend_declaration_before_publishing_its_catalogue() {
    let e = exercise_stage(true, false, true, true);
    inspected(&e);
    assert!(e.effects["task_tickets"]["tickets"].as_array().is_some_and(|tickets| tickets.iter().any(|t| t["fields"]["Pour"] == "dealer-inspector")), "assignment must be real before work");
    assert_eq!(e.child_results.len(), 1, "one real declaration response: {:?}", e.child_results);
    let returned: Value = serde_json::from_str(&e.child_results[0]).unwrap();
    assert_eq!(returned["ok"], true, "first builder blocker: {returned}");
    let manifest: Value = serde_json::from_str(returned["content"].as_str().expect("actual declaration content")).unwrap();
    assert!(manifest["database"].is_string(), "preserve the actual store, do not invent its path: {manifest}");
}

#[test]
fn the_builder_ingests_actual_stock_and_publishes_its_catalogue_through_real_tools() {
    let e = exercise_build(true, false, true, false, true);
    inspected(&e);
    assert_eq!(e.child_results.len(), 8, "first observable construction blocker: {:?}", e.child_results);
    for result in &e.child_results {
        let result: Value = serde_json::from_str(result).expect("real JSON tool response");
        assert!(result.get("error").is_none() && result["ok"] != false, "actual construction refusal: {result}");
    }
    let ingestion: Value = serde_json::from_str(&e.child_results[3]).unwrap();
    assert_eq!(ingestion["result"]["processed"], 14, "all actual listings including the unknown price: {ingestion}");
    let report: Value = serde_json::from_str(&e.results[9]).unwrap();
    assert_eq!(serde_json::from_str::<Value>(report["result"]["report"].as_str().unwrap()).unwrap(), catalogue_script::delivery());
}

#[test]
fn two_dealer_agents_correct_a_real_failed_filter_and_close_their_ticket_on_verified_cards() {
    let e = exercise_full(true, false, true, false, true, true);
    judge_complete(&e);
}

pub(crate) fn judge_complete(e: &Evidence) {
    inspected(e);
    assert!(verification_script::verified(&e.results), "first observable full-run blocker: {:?}", e.results);
    let oracle: Value = serde_json::from_slice(&std::fs::read(fixture().join("attendu-sur-demande.json")).unwrap()).unwrap();
    let response: Value = serde_json::from_str(&e.results[9]).unwrap();
    let protocol: Value = serde_json::from_str(response["result"]["report"].as_str().unwrap()).unwrap();
    let reference = protocol["columns"]["ref"].as_str().unwrap();
    let price = protocol["columns"]["price"].as_str().unwrap();
    let selected = verification_script::records(&e.results[12]);
    let mut actual: Vec<_> = selected.iter().map(|r| r[reference].as_str().unwrap().to_string()).collect();
    let mut expected: Vec<_> = oracle["answers"].as_array().unwrap().iter().map(|r| r["ref"].as_str().unwrap().to_string()).collect();
    actual.sort(); expected.sort();
    assert_eq!(actual, expected, "the unchanged judge oracle is never an agent input");
    for r in &selected {
        let expected = oracle["answers"].as_array().unwrap().iter().find(|x| x["ref"] == r[reference]).unwrap();
        assert_eq!(r[price].as_f64(), expected["prix_ttc"].as_f64());
    }
    assert!(e.child_runs.as_array().unwrap().iter().any(|r| r["prompt"].as_str().is_some_and(|p| p.contains("Corrige le filtre")) && r["results"].as_array().is_some_and(|rs| rs.len() == 2)), "actual return to the same declared teammate must be preserved");
    assert!(e.results.get(18).is_some_and(|r| r.contains("État** : résolu") && r.contains("Preuves de résolution")), "closure must be read back through the agent's real tool");
    assert!(e.effects["task_tickets"]["tickets"].as_array().is_some_and(|ts| !ts.iter().any(|t| t["fields"]["Pour"] == "dealer-inspector")), "the ticket must actually leave the canonical open table after closure");
    assert!(e.mailbox.iter().any(|r| r["kind"] == "step_done" && r["succeeded"] == true), "finish only after real verification and closure");
}

#[test]
fn the_capture_helper_prepares_an_inactive_live_task_before_any_model_factory() {
    let factories = Arc::new(AtomicUsize::new(0));
    let root = factories.clone();
    let child = factories.clone();
    let mut fixture = prepare_complete(
        move |_model, sources| {
            assert_eq!(sources["orchestrator"].model, "concession-orchestrator-double");
            Arc::new(move |_| { root.fetch_add(1, Ordering::SeqCst); Err("capture_not_ready".into()) })
        },
        move |_model, sources| {
            assert_eq!(sources["dealer-inspector"].model, "concession-inspector-double");
            Arc::new(move |_| { child.fetch_add(1, Ordering::SeqCst); Err("capture_not_ready".into()) })
        },
    );
    assert_eq!(factories.load(Ordering::SeqCst), 0, "preparation must not attempt a factory before the capture gate is armed");
    assert_eq!(fixture.generation_counts(), (0, 0));
    let snapshot = fixture.snapshot();
    assert_eq!(factories.load(Ordering::SeqCst), 0, "snapshot must only observe, without instantiating a model");
    assert!(snapshot.results.is_empty() && snapshot.child_runs.as_array().unwrap().is_empty());
    assert!(snapshot.mailbox.iter().all(|l| l["kind"] != "request"));
    assert_eq!(snapshot.effects["created_manifest_exists"], false);
    assert!(fixture.host.hosted(&fixture.manifest).is_ok(), "snapshot must leave the host alive");
    assert!(fixture.task_manifest.is_file());
    assert_eq!(fixture.sources.len(), 3);
    assert!(!fixture.question.is_empty());
    fixture.finish().unwrap();
}

#[test]
fn the_capture_helper_keeps_the_complete_scenario_after_native_start_with_exact_model_identities() {
    // Native readiness only: this does not stand for a filmed frame or a qualified CaptureGate.
    let ready = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let used = Arc::new(Mutex::new(Vec::<Value>::new()));
    let (root_ready, child_ready) = (ready.clone(), ready.clone());
    let (root_used, child_used) = (used.clone(), used.clone());
    let mut fixture = prepare_complete(
        move |inner, sources| {
            let expected = sources["orchestrator"].clone();
            Arc::new(move |prepared| {
                if !root_ready.load(Ordering::SeqCst) { return Err("native caller not ready".into()); }
                let actual = prepared.manifest.models.get(&crate::model_source::Capability::Llm).ok_or("root source missing")?;
                if serde_json::to_value(actual).unwrap() != serde_json::to_value(&expected).unwrap() { return Err("root source changed".into()); }
                let model = inner(prepared)?;
                if model.name() != expected.model { return Err(format!("unexpected root client {}", model.name())); }
                root_used.lock().unwrap().push(json!({"role": "orchestrator", "source": actual, "client": model.name()}));
                Ok(model)
            })
        },
        move |inner, sources| {
            let expected = [("dealer-inspector", sources["dealer-inspector"].clone()), ("small", sources["small"].clone())];
            Arc::new(move |actual| {
                if !child_ready.load(Ordering::SeqCst) { return Err("native caller not ready".into()); }
                let (role, expected) = expected.iter().find(|(_, source)| serde_json::to_value(actual).unwrap() == serde_json::to_value(source).unwrap()).ok_or("named source changed")?;
                let model = inner(actual)?;
                if model.name() != expected.model { return Err(format!("unexpected named client {}", model.name())); }
                child_used.lock().unwrap().push(json!({"role": role, "source": actual, "client": model.name()}));
                Ok(model)
            })
        },
    );
    assert!(used.lock().unwrap().is_empty(), "preparation must not call even a native factory");
    assert_eq!(fixture.generation_counts(), (0, 0));
    ready.store(true, Ordering::SeqCst);
    fixture.start_native();
    fixture.wait_native();
    let evidence = fixture.snapshot();
    judge_complete(&evidence);
    let used = used.lock().unwrap().clone();
    assert!(used.iter().any(|u| u["role"] == "orchestrator"));
    assert!(used.iter().any(|u| u["role"] == "dealer-inspector"));
    eprintln!("[concession-capture-helper] {}", json!({"model_identities": used, "generation_counts": fixture.generation_counts(), "scout_calls": evidence.scout_calls, "scout_runs": evidence.scout_runs, "results": evidence.results, "transcript": evidence.transcript, "effects": evidence.effects, "child_runs": evidence.child_runs, "mailbox": evidence.mailbox}));
    fixture.finish().unwrap();
}

#[test]
fn the_capture_helper_configures_the_owned_host_before_arc_and_se_connaitre_without_a_model() {
    let private = tempfile::tempdir().unwrap();
    let ledger = Arc::new(crate::usage_ledger::Ledger::new(private.path().join("usage"), private.path().join("prices.json")));
    let installed = ledger.clone();
    let configured = Arc::new(AtomicUsize::new(0));
    let observed = configured.clone();
    let journal = Arc::new(AtomicUsize::new(0));
    let journal_in_hook = journal.clone();
    let runs = private.path().join("runs");
    let mut fixture = prepare_complete_with_host(|m, _| m, |m, _| m, move |mut host| {
        assert!(host.soi.get().is_none(), "configure before se_connaitre registers the self reference");
        observed.fetch_add(1, Ordering::SeqCst);
        host.ledger = Some(installed);
        host = host.with_user_token("dealer-native-private-token".into()).with_runs_root(runs);
        journal_in_hook.store(Arc::as_ptr(host.journal_des_runs()) as usize, Ordering::SeqCst);
        host
    });
    assert_eq!(configured.load(Ordering::SeqCst), 1, "the caller's configuration must be applied exactly once");
    assert!(Arc::ptr_eq(&fixture.host.ledger(), &ledger), "host Scope and caller Metered must be able to share the exact same Arc<Ledger>");
    assert_eq!(fixture.host.user_token.as_deref(), Some("dealer-native-private-token"));
    assert_eq!(Arc::as_ptr(fixture.host.journal_des_runs()) as usize, journal.load(Ordering::SeqCst));
    assert!(fixture.host.soi.get().is_some(), "register only after the caller configured the owned host");
    assert_eq!(fixture.generation_counts(), (0, 0));
    assert!(fixture.snapshot().results.is_empty());
    fixture.finish().unwrap();
}

#[test]
fn the_capture_helper_declares_the_small_scout_source_and_its_exact_protocol_client() {
    let mut fixture = prepare_complete(|m, _| m, |m, _| m);
    let settings = fixture.host.scout_settings();
    assert_eq!(settings.mode, "blocking", "the scout must not be disabled to pass capture guards");
    assert_eq!(settings.models, vec!["small".to_string()]);
    let selected = fixture.host.with_backend_id(&fixture.task_id, |b| {
        let p = b.prepared();
        fixture.host.resolve_model(&p.manifest.models, &p.manifest.roles, &settings.models)
    }).unwrap();
    assert!(selected.said.is_none(), "the scout must not rely on a role fallback");
    let actual = selected.source.expect("small resolves through the real host");
    let expected = fixture.sources.get("small").unwrap_or_else(|| panic!("small resolved outside DealerSources: {} / {}", actual.name.as_deref().unwrap_or(""), actual.model));
    assert_eq!(serde_json::to_value(&actual).unwrap(), serde_json::to_value(expected).unwrap());
    let model = (fixture.host.modele_nomme)(&actual).expect("the admitted scout client");
    assert_eq!(model.name(), expected.model);
    let reply = crate::llm::generate_to_string(model.as_ref(), &[Turn::user("Prepare code searches: this request is to build a data catalogue from the attached pieces, not to inspect this project's source code.")], &crate::llm::GenOptions::default()).unwrap();
    let response: Value = serde_json::from_str(&reply.text).expect("the shipped scout protocol is JSON");
    assert_eq!(response, json!({"knows": 1, "queries": [], "usages": ""}));
    assert_eq!(fixture.scout_generation_count(), 1);
    eprintln!("[concession-scout-profile] {}", json!({"source": actual, "client": model.name(), "actual_reply": reply.text, "scout_mode": settings.mode, "scout_calls": fixture.scout_generation_count()}));
    let mut foreign = actual.clone();
    foreign.model = "unassigned-auxiliary-model".into();
    assert!((fixture.host.modele_nomme)(&foreign).is_err(), "unknown sources must not alias to the inspector or scout");
    let mut wrong_address = actual.clone();
    wrong_address.address.0 = vec!["http://127.0.0.1:10".into()];
    assert!((fixture.host.modele_nomme)(&wrong_address).is_err(), "same model name at another address is not admitted");
    assert_eq!(fixture.scout_generation_count(), 1, "refused sources never generate");
    fixture.finish().unwrap();
}

#[test]
fn the_capture_helper_injects_a_declared_profile_before_cloning_and_never_renames_scripted_clients() {
    let mut profile = DealerProfile::default();
    profile.orchestrator.name = Some("alternate-root-role".into());
    profile.orchestrator.model = "alternate-root-client".into();
    profile.dealer_inspector.name = Some("alternate-dealer-role".into());
    profile.dealer_inspector.model = "alternate-dealer-client".into();
    profile.small.name = Some("alternate-small-role".into());
    profile.small.model = "alternate-small-client".into();
    profile.streams_events = true;
    // All three alternate descriptors are inert loopback test data, never Vertex.
    let wanted = DealerSources::from([
        ("orchestrator".into(), profile.orchestrator.clone()),
        ("dealer-inspector".into(), profile.dealer_inspector.clone()),
        ("small".into(), profile.small.clone()),
    ]);
    let passed_to_wrappers = Arc::new(Mutex::new(Vec::<DealerSources>::new()));
    let (root_bindings, named_bindings) = (passed_to_wrappers.clone(), passed_to_wrappers.clone());
    let alternate_profile = profile.clone();
    let mut fixture = prepare_complete_with_profile(profile,
        move |raw, sources| { root_bindings.lock().unwrap().push(sources.clone()); raw },
        move |raw, sources| { named_bindings.lock().unwrap().push(sources.clone()); raw },
        |host| host,
    );
    assert_eq!(serde_json::to_value(&fixture.sources).unwrap(), serde_json::to_value(&wanted).unwrap(), "the declared profile must survive bootstrap and task cloning");
    assert_eq!(passed_to_wrappers.lock().unwrap().len(), 2);
    for actual in passed_to_wrappers.lock().unwrap().iter() {
        assert_eq!(serde_json::to_value(actual).unwrap(), serde_json::to_value(&wanted).unwrap(), "resolved sources reach wrappers before any factory call");
    }
    let capabilities = (fixture.host.agent_adapters(&fixture.task_id))("dealer-inspector").unwrap().capabilities();
    assert_eq!(capabilities["streams_events"], true);
    assert_eq!(capabilities["resume_session"], false, "streaming must not claim persistent children");
    assert_eq!(capabilities["delegates_writes"], false);
    let task_prepared = crate::backend::PreparedBackend::load(&fixture.task_manifest).unwrap();
    assert_eq!(serde_json::to_value(task_prepared.manifest.models.get(&crate::model_source::Capability::Llm).unwrap()).unwrap(), serde_json::to_value(&wanted["orchestrator"]).unwrap());
    for (role, wanted_name) in [("dealer-inspector", "dealer-double"), ("small", "small")] {
        let resolved = fixture.host.with_backend_id(&fixture.task_id, |b| {
            let p = b.prepared();
            fixture.host.resolve_model(&p.manifest.models, &p.manifest.roles, &[wanted_name.into()])
        }).unwrap();
        assert!(resolved.said.is_none());
        assert_eq!(serde_json::to_value(resolved.source.unwrap()).unwrap(), serde_json::to_value(&wanted[role]).unwrap());
    }
    let root_refused = fixture.host.with_backend_id(&fixture.task_id, |b| fixture.host.llm_du_chat(&fixture.task_manifest, &b.prepared()).is_err()).unwrap();
    assert!(root_refused, "an alternate profile must not silently use the scripted root");
    for role in ["dealer-inspector", "small"] {
        assert!((fixture.host.modele_nomme)(&wanted[role]).is_err(), "replace the named factory explicitly before using an alternate profile");
    }
    assert_eq!(fixture.generation_counts(), (0, 0));
    assert_eq!(fixture.scout_generation_count(), 0);
    assert!(fixture.snapshot().results.is_empty());
    fixture.finish().unwrap();

    // Caller replacements must remain possible; marker errors prove which factory is reached, without connecting a provider.
    let mut replaced = prepare_complete_with_profile(alternate_profile,
        |_raw, _sources| Arc::new(|_| Err("explicit native root replacement".into())),
        |_raw, _sources| Arc::new(|_| Err("explicit native named replacement".into())),
        |host| host,
    );
    let root_error = replaced.host.with_backend_id(&replaced.task_id, |b| replaced.host.llm_du_chat(&replaced.task_manifest, &b.prepared()).err().expect("marker refusal")).unwrap();
    assert_eq!(root_error, "explicit native root replacement");
    for role in ["dealer-inspector", "small"] {
        assert_eq!((replaced.host.modele_nomme)(&wanted[role]).err().expect("marker refusal"), "explicit native named replacement");
    }
    assert_eq!(replaced.generation_counts(), (0, 0));
    replaced.finish().unwrap();

    let live_scripted = DealerProfile { streams_events: true, ..DealerProfile::default() };
    let mut live = prepare_complete_with_profile(live_scripted, |raw, _| raw, |raw, _| raw, |host| host);
    assert_eq!((live.host.agent_adapters(&live.task_id))("dealer-inspector").unwrap().capabilities()["streams_events"], true);
    let root = live.host.with_backend_id(&live.task_id, |b| live.host.llm_du_chat(&live.task_manifest, &b.prepared())).unwrap().unwrap();
    assert_eq!(root.name(), "concession-orchestrator-double", "default scripted descriptors can enable supported live events");
    assert_eq!((live.host.modele_nomme)(&live.sources["small"]).unwrap().name(), "concession-scout-double");
    assert_eq!(live.generation_counts(), (0, 0));
    live.finish().unwrap();
}
