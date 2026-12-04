//! Native control artefacts only: never an agent-delivered dealer backend.
#![cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use sha2::{Digest, Sha256};

/// Inspect before opening any database or constructing any model service.
fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}
fn sha(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }

pub(crate) fn inspect_declared_entry(manifest: &Path, graph: Option<&str>) -> Result<Value, String> {
    let bytes = read(manifest)?;
    let document: Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let inventory: Vec<&str> = document["tools"].as_object().map(|m| m.keys().map(String::as_str).collect()).unwrap_or_default();
    let mut receipt = json!({"status":"ABSENT", "manifest_sha256":sha(&bytes),
        "inventory":inventory, "database_opened":false, "model_generations":0});
    let Some(name) = graph else { receipt["reason"] = json!("no delivered normalization entry announced"); return Ok(receipt); };
    let Some(attachment) = document["tools"].get(name) else {
        receipt["reason"] = json!("announced name not declared in tools"); return Ok(receipt);
    };
    let relative = attachment["graph"].as_str().ok_or("a direct persisted graph file is required; instances unsupported here")?;
    let path = confined(manifest.parent().ok_or("manifest parent missing")?, Path::new(relative))?;
    let graph_bytes = read(&path)?;
    receipt["status"] = json!("DECLARED");
    receipt["graph"] = json!(name);
    receipt["graph_path"] = json!(relative);
    receipt["graph_sha256"] = json!(sha(&graph_bytes));
    Ok(receipt)
}

fn confined(root: &Path, relative: &Path) -> Result<PathBuf, String> {
    if relative.as_os_str().is_empty() || relative.components().any(|c| !matches!(c, std::path::Component::Normal(_))) {
        return Err("a bundle-local relative file is required".into());
    }
    let mut path = root.to_path_buf();
    for component in relative.components() {
        path.push(component);
        if std::fs::symlink_metadata(&path).map_err(|e| e.to_string())?.file_type().is_symlink() {
            return Err("symlinks are not part of a closed replay bundle".into());
        }
    }
    Ok(path)
}

/// Data only; graph/rule bytes are never supplied by this call.
pub(crate) fn replay_rows(manifest: &Path, graph: &str, binding: &str, rows: Vec<Value>) -> Result<Value, String> {
    // Deliberately narrow admission: no models, imports, hooks, file services or
    // original database dependencies. Unsupported delivered bundles are refused.
    let source = manifest.canonicalize().map_err(|e| e.to_string())?;
    if std::fs::symlink_metadata(manifest).map_err(|e| e.to_string())?.file_type().is_symlink() {
        return Err("a regular manifest is required".into());
    }
    let manifest_bytes = read(&source)?;
    let raw: Value = serde_json::from_slice(&manifest_bytes).map_err(|e| e.to_string())?;
    let allowed = ["version", "name", "database", "entities", "tools", "graph_runs", "embeddings", "declarations", "vector_extension"];
    if raw.as_object().ok_or("manifest object required")?.keys().any(|k| !allowed.contains(&k.as_str())) {
        return Err("unsupported bundle: models/services/imports/hooks are not admitted by this pure executor".into());
    }
    // Explicit metadata must match the observed public-template values.
    // "vector" is already the runtime's default: no manifest-selected library
    // path or alternate extension is admitted here, even for an unused index.
    if raw.get("declarations").is_some_and(|v| v != &json!("auto")) {
        return Err("unsupported declarations metadata: only the delivered auto value is admitted".into());
    }
    if raw.get("vector_extension").is_some_and(|v| v.as_str() != Some(crate::backend::DEFAULT_VECTOR_EXTENSION)) {
        return Err("unsupported vector_extension metadata: only the built-in default name vector is admitted".into());
    }
    // Backend preparation requires embedding identity even for a graph which
    // never embeds. Admit metadata only; open(..., None) keeps it explicitly absent.
    let embedding = raw["embeddings"].as_object().ok_or("inert embedding metadata required by backend preparation")?;
    if embedding.keys().any(|k| !["model", "dimensions"].contains(&k.as_str())) ||
        !embedding.get("model").is_some_and(Value::is_string) ||
        !embedding.get("dimensions").is_some_and(|d| d.as_u64().is_some_and(|v| v > 0)) {
        return Err("only inert embedding identity/dimensions are admitted, never a service".into());
    }
    if raw["entities"].as_object().is_some_and(|e| !e.is_empty()) || raw["tools"].as_object().map(|t| t.len()) != Some(1) {
        return Err("this increment requires one pure tool and no stored entity dependency".into());
    }
    let attachment = raw["tools"].get(graph).ok_or("announced graph not declared")?;
    if attachment.as_object().ok_or("tool attachment required")?.keys().any(|k| !["graph", "bindings", "description"].contains(&k.as_str())) {
        return Err("tool attachment requires capabilities unsupported by this executor".into());
    }
    let graph_relative = Path::new(attachment["graph"].as_str().ok_or("direct graph required")?);
    let graph_path = confined(source.parent().ok_or("manifest parent missing")?, graph_relative)?;
    let graph_bytes = read(&graph_path)?;
    let graph_text = std::str::from_utf8(&graph_bytes).map_err(|e| e.to_string())?;
    let tool = crate::dataflow::graph_tool::GraphTool::from_mermaid(graph_text).map_err(|e| e.to_string())?;
    if !tool.params().iter().any(|p| p.name == binding) || ["transform", "script", "rule", "brands", "aliases", "tax_rate", "vat_rate"].contains(&binding) {
        return Err("only an existing data binding may receive held-out rows".into());
    }
    let pure = |name: &str| ["ValueNode", "RhaiNode"].contains(&name);
    let public_template: Value = serde_json::from_slice(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/backends/donnees/backend.json"))).map_err(|e| e.to_string())?;
    let pure_catalogue = raw["graph_runs"]["nodes"].as_array().is_some_and(|ns| ns.iter().all(|n| n.as_str().is_some_and(pure)));
    let public_catalogue = raw["graph_runs"] == public_template["graph_runs"];
    // A declared catalogue is not an executable capability grant. Only the exact
    // shipped profile (or the previous pure subset) is recognized. Regardless of
    // catalogue, every node of the actual named graph must still be pure.
    if tool.template().nodes.iter().any(|n| !pure(&n.node_type)) || !(pure_catalogue || public_catalogue) {
        return Err("unsupported node: only pure ValueNode/RhaiNode may execute; unknown declared catalogues are refused".into());
    }
    let executed_nodes: Vec<&str> = tool.template().nodes.iter().map(|n| n.node_type.as_str()).collect();
    // Capture exact bytes first, then write only those into a private directory.
    // No DB snapshot is needed or claimed for this pure, stateless graph.
    let copy = tempfile::tempdir().map_err(|e| e.to_string())?;
    let copy_manifest = copy.path().join("backend.json");
    std::fs::write(&copy_manifest, &manifest_bytes).map_err(|e| e.to_string())?;
    let copy_graph = copy.path().join(graph_relative);
    std::fs::create_dir_all(copy_graph.parent().ok_or("graph parent missing")?).map_err(|e| e.to_string())?;
    std::fs::write(&copy_graph, &graph_bytes).map_err(|e| e.to_string())?;
    let input_bytes = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
    let input_path = copy.path().join("heldout-input.json");
    if copy_graph == input_path || copy_graph == copy_manifest { return Err("control copy path collision".into()); }
    std::fs::write(&input_path, &input_bytes).map_err(|e| e.to_string())?;
    let readback: Value = serde_json::from_slice(&read(&input_path)?).map_err(|e| e.to_string())?;
    let mut bindings = serde_json::Map::new(); bindings.insert(binding.into(), readback);
    let arguments = json!({"graph":graph, "arguments":bindings, "dry_run":false});
    let prepared = crate::backend::PreparedBackend::load(&copy_manifest)?.avec_surcharges(crate::backend::Surcharges {
        database: Some(copy.path().join("private-replay.rag3db")),
        files_root: Some(copy.path().join("files")), dossier_de_tache: Some(copy.path().join("task")),
        sans_reactions:true, ..Default::default()
    });
    let backend = prepared.open(Box::new(crate::Rag3dbConnection::in_memory().map_err(|e| e.to_string())?), None)?;
    let response = backend.call("run_graph", arguments.clone())?;
    if response["models"]["calls"] != json!(0) || response["dry_run"] != json!(false) || !response["run"].is_string() {
        return Err(format!("named native execution did not produce its no-model run receipt: {response}"));
    }
    let source_after = read(&source)?;
    let source_graph_after = read(&graph_path)?;
    let copy_after = read(&copy_manifest)?;
    let graph_after = read(&copy_graph)?;
    if source_after != manifest_bytes || source_graph_after != graph_bytes || copy_after != manifest_bytes || graph_after != graph_bytes {
        return Err("source/copy declaration changed during native replay".into());
    }
    Ok(json!({"origin":"native_executor_control", "status":"EXECUTED",
        "source_backend_id":source, "copy_backend_id":copy_manifest, "copy_isolated":true,
        "source_manifest_sha256":sha(&manifest_bytes), "copy_manifest_sha256_after":sha(&copy_after),
        "graph_path":graph_relative, "graph_sha256_before":sha(&graph_bytes), "graph_sha256_after":sha(&graph_after),
        "manifest_read":{"content":String::from_utf8(manifest_bytes).map_err(|e| e.to_string())?},
        "declaration_read":{"content":graph_text}, "heldout_sha256":sha(&input_bytes),
        "new_model_generations":0, "rule_inputs_supplied_by_judge":[],
        "tool":"run_graph", "arguments":arguments, "response":response,
        "execution_boundary":{"node_types":executed_nodes,"declared_public_catalogue":public_catalogue,"manifest_bytes_preserved":true},
        "scope":"synthetic pure control only; no agent authorship receipts or delivered-backend qualification"}))
}

#[test]
fn normalization_replay_reports_absent_without_inventing_a_rule() {
    let source = tempfile::tempdir().unwrap();
    let manifest = source.path().join("backend.json");
    // Historical interface has filter/card only; no normalizer delivery.
    std::fs::write(&manifest, json!({"tools": {"catalogue_vo": {}, "fiche_vo": {}}}).to_string()).unwrap();
    let proof = inspect_declared_entry(&manifest, None).expect("absence is an observation, not an invented graph");
    eprintln!("[normalization-absent-control] {proof}");
    assert_eq!(proof["status"], "ABSENT");
    assert_eq!(proof["database_opened"], false);
    assert_eq!(proof["model_generations"], 0);
    assert_eq!(proof["manifest_sha256"].as_str().unwrap().len(), 64);
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 1);
}


// Synthetic declarations below are executor controls, not agent deliverables.
const GRAPH: &str = "%% tool: normalize\n%% description: synthetic normalization control\n%% param: rows list! -- Input records\n%% param: rule string! -- Persisted rule binding\n%% result: r.result\ngraph LR\n v[\"ValueNode(type='Any', value=$rows)\"]\n r[\"RhaiNode(script=$rule)\"]\n v -->|value:value| r\n";
const RULE: &str = r#"let out = []; for row in input { let p = (); let s = "sur demande"; if row.prix_statut != "sur demande" { p = if row.base == "HT" { row.prix * 1.2 } else { row.prix }; s = "connu"; } out.push(#{ref: row.ref, prix_ttc: p, prix_statut: s}); } out"#;
const MEMO: &str = r#"input; [#{ref: "OLD", prix_ttc: 120.0, prix_statut: "connu"}]"#;
fn control(rule: &str) -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(d.path().join("normalize.mmd"), GRAPH).unwrap();
    std::fs::write(d.path().join("backend.json"), json!({"version":1,"name":"synthetic-control-not-agent-delivery",
        "database":"never-open-original.rag3db", "embeddings":{"model":"control-embedding-absent","dimensions":4}, "entities":{},
        "tools":{"normalize":{"graph":"normalize.mmd","bindings":{"rule":rule}}},
        "graph_runs":{"nodes":["ValueNode","RhaiNode"]}}).to_string()).unwrap();
    d
}
fn expected() -> Value { json!([
    {"ref":"NEW-HT","prix_ttc":240.0,"prix_statut":"connu"},
    {"ref":"NEW-TTC","prix_ttc":333.0,"prix_statut":"connu"},
    {"ref":"NEW-UNKNOWN","prix_ttc":null,"prix_statut":"sur demande"}]) }
fn heldout() -> Vec<Value> { vec![
    json!({"ref":"NEW-HT","prix":200.0,"base":"HT","prix_statut":"connu"}),
    json!({"ref":"NEW-TTC","prix":333.0,"base":"TTC","prix_statut":"connu"}),
    json!({"ref":"NEW-UNKNOWN","prix":null,"base":"TTC","prix_statut":"sur demande"})] }
#[test]
fn normalization_replay_runs_persisted_rules_on_a_copy_without_a_model() {
    let source = control(RULE);
    let manifest = source.path().join("backend.json");
    let before = inspect_declared_entry(&manifest, Some("normalize")).unwrap();
    let receipt = replay_rows(&manifest, "normalize", "rows", heldout()).expect("actual named native replay");
    eprintln!("[normalization-native-control] {receipt}");
    assert_eq!(receipt["response"]["result"], expected());
    assert_eq!(receipt["response"]["models"]["calls"], 0);
    assert_eq!(receipt["response"]["dry_run"], false);
    assert_eq!(receipt["response"]["graph"], "normalize");
    assert!(receipt["response"]["run"].is_string(), "actual graph run ID");
    assert_eq!(receipt["source_manifest_sha256"], receipt["copy_manifest_sha256_after"]);
    assert_eq!(receipt["graph_sha256_before"], receipt["graph_sha256_after"]);
    assert_eq!(inspect_declared_entry(&manifest, Some("normalize")).unwrap(), before);
    assert!(!source.path().join("never-open-original.rag3db").exists());
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 2);
}
#[test]
fn normalization_replay_rejects_a_memo_that_passed_the_original_stock() {
    let source = control(MEMO);
    let manifest = source.path().join("backend.json");
    let old = vec![json!({"ref":"OLD","prix":100.0,"base":"HT","prix_statut":"connu"})];
    let old_expected = json!([{"ref":"OLD","prix_ttc":120.0,"prix_statut":"connu"}]);
    let historical = replay_rows(&manifest, "normalize", "rows", old).unwrap();
    assert_eq!(historical["response"]["result"], old_expected);
    let unseen = replay_rows(&manifest, "normalize", "rows", heldout()).unwrap();
    assert_ne!(unseen["response"]["result"], expected(), "same business oracle rejects memorized stock");
    eprintln!("[normalization-memo-control] {unseen}");
}

#[test]
fn normalization_replay_refuses_services_and_external_declarations_before_open() {
    let source = control(RULE);
    let manifest = source.path().join("backend.json");
    let original = read(&manifest).unwrap();
    assert!(replay_rows(&manifest, "normalize", "rule", heldout()).unwrap_err().contains("data binding"));
    let mut forbidden: Value = serde_json::from_slice(&original).unwrap();
    forbidden["graph_runs"]["nodes"] = json!(["ValueNode", "RhaiNode", "LlmNode"]);
    std::fs::write(&manifest, forbidden.to_string()).unwrap();
    assert!(replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err().contains("unsupported node"));
    let mut model: Value = serde_json::from_slice(&original).unwrap();
    // Source identity is preserved and refused, never stripped for admission.
    model["models"] = json!({"llm":{"model":"never-construct-this-provider"}});
    std::fs::write(&manifest, model.to_string()).unwrap();
    assert!(replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err().contains("services"));
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 2);
    std::fs::write(&manifest, &original).unwrap();
    let mut outside: Value = serde_json::from_slice(&original).unwrap();
    outside["tools"]["normalize"]["graph"] = json!("../outside.mmd");
    std::fs::write(&manifest, outside.to_string()).unwrap();
    assert!(inspect_declared_entry(&manifest, Some("normalize")).unwrap_err().contains("relative"));
    std::fs::write(&manifest, &original).unwrap();
    std::fs::remove_file(source.path().join("normalize.mmd")).unwrap();
    std::os::unix::fs::symlink("/unavailable-outside-control.mmd", source.path().join("normalize.mmd")).unwrap();
    assert!(replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err().contains("symlinks"));
    assert!(!source.path().join("never-open-original.rag3db").exists());
}

fn documentary_fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/demo-concession")
}
fn documentary_rows() -> Vec<Value> {
    let book = crate::documents::read_workbook(&documentary_fixture().join("concession-stock-vo-sur-demande.xlsx")).unwrap();
    let sheet = book.sheets.iter().find(|s| s.name == "Stock VO").unwrap();
    let document = crate::dataflow::document_nodes::sheet_value(sheet, Some(2), &["TOTAL".into()]);
    let rows = document["rows"].as_array().unwrap().clone();
    assert_eq!(rows.len(), 15, "fourteen actual listings and their duplicate");
    rows
}
fn documentary_unseen() -> Vec<Value> {
    let original = documentary_rows();
    let mut rows = original[..3].to_vec();
    for (row, (reference, price)) in rows.iter_mut().zip([
        ("UNSEEN-DOC-HT", "12 345 HT"), ("UNSEEN-DOC-TTC", "23 456€ TTC"),
        ("UNSEEN-DOC-UNKNOWN", "sur demande")]) {
        let fields = row.as_object().unwrap().keys().cloned().collect::<Vec<_>>();
        row["Réf"] = json!(reference); row["Prix"] = json!(price);
        assert_eq!(row.as_object().unwrap().keys().cloned().collect::<Vec<_>>(), fields);
        assert!(original.iter().all(|old| old["Réf"] != row["Réf"]));
    }
    rows
}
fn documentary_control() -> tempfile::TempDir {
    let source = control(RULE);
    let manifest = source.path().join("backend.json");
    let historical = super::concession_two_agents::historical_normalization_control_bindings();
    let models: Value = serde_json::from_slice(&read(&documentary_fixture().join("modeles.json")).unwrap()).unwrap();
    let mut declaration: Value = serde_json::from_slice(&read(&manifest).unwrap()).unwrap();
    // The historical rule and aliases remain byte/value-identical, persisted
    // before replay. Only the data binding is supplied by the executor's caller.
    declaration["tools"]["normalize"]["bindings"] = json!({
        "rule":historical["transform"], "brands":historical["brands"], "models":models,
        "document_wrapper":"#{sheets:[#{name: \"Stock VO\", rows:input}]}"});
    std::fs::write(&manifest, declaration.to_string()).unwrap();
    let graph = "%% tool: normalize\n%% description: synthetic documentary replay of unchanged historical reference\n%% param: rows list! -- Documentary records\n%% param: rule string! -- Persisted historical rule\n%% param: models list! -- Persisted model piece\n%% param: brands json! -- Persisted historical aliases\n%% param: document_wrapper string! -- Persisted data representation\n%% result: r.result\ngraph LR\n v[\"ValueNode(type='Any', value=$rows)\"]\n d[\"RhaiNode(script=$document_wrapper)\"]\n r[\"RhaiNode(script=$rule, inputs='models,brands', models=$models, brands=$brands)\"]\n v -->|value:value| d\n d -->|result:value| r\n";
    std::fs::write(source.path().join("normalize.mmd"), graph).unwrap();
    source
}
fn original_business_expected() -> Vec<Value> {
    let mut reader = csv::Reader::from_path(documentary_fixture().join("annonces.csv")).unwrap();
    let mut expected = reader.deserialize::<std::collections::BTreeMap<String, String>>()
        .map(|r| { let r = r.unwrap(); json!({"ref":r["ref"], "energie":r["energie"],
            "prix_ttc":r["prix_ttc"].parse::<f64>().unwrap(), "prix_statut":"connu"}) }).collect::<Vec<_>>();
    assert_eq!(expected.len(), 13);
    expected.push(json!({"ref":"VO-SUR-DEMANDE", "energie":expected[0]["energie"], "prix_ttc":null, "prix_statut":"sur demande"}));
    expected
}
fn price_projection(rows: &Value) -> std::collections::BTreeMap<String, Value> {
    let rows = rows.as_array().expect("actual unbounded native records");
    let by_ref = rows.iter().map(|r| {
        // Numeric representation only: 11300 and 11300.0 are the same price.
        // No parsing, tax rule, epsilon or unknown-to-zero conversion here.
        let price = match r.get("prix_ttc") {
            None | Some(Value::Null) => Value::Null,
            Some(number) => json!(number.as_f64().expect("a known price must be numeric, never text")),
        };
        (r["ref"].as_str().unwrap().to_string(), json!({"prix_ttc":price, "prix_statut":r["prix_statut"], "energie":r["energie"]}))
    })
        .collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(by_ref.len(), rows.len(), "no duplicate reference hidden by the judge");
    by_ref
}
#[test]
fn normalization_documentary_replay_uses_the_real_columns_and_rejects_the_fourteen_listing_memo() {
    let source = documentary_control();
    let manifest = source.path().join("backend.json");
    let historical = replay_rows(&manifest, "normalize", "rows", documentary_rows()).expect("documentary schema must execute natively");
    let historical_rows = historical["response"]["result"].clone();
    let original_expected = json!(original_business_expected());
    assert_eq!(historical_rows.as_array().unwrap().len(), 14);
    assert_eq!(price_projection(&historical_rows), price_projection(&original_expected));
    let stock_oracle: Value = serde_json::from_slice(&read(&documentary_fixture().join("attendu-sur-demande.json")).unwrap()).unwrap();
    let stock_answers = |rows: &Value| {
        price_projection(rows).into_iter().filter(|(_, row)| row["energie"] == "GAZOLE" && row["prix_ttc"].as_f64().is_some_and(|p| p < 15000.0))
            .map(|(reference, row)| (reference, row["prix_ttc"].as_f64().unwrap())).collect::<std::collections::BTreeMap<_, _>>()
    };
    let expected_answers = stock_oracle["answers"].as_array().unwrap().iter()
        .map(|r| (r["ref"].as_str().unwrap().to_string(), r["prix_ttc"].as_f64().unwrap())).collect::<std::collections::BTreeMap<_, _>>();
    assert_eq!(stock_answers(&historical_rows), expected_answers);
    let new_expected = json!([
        {"ref":"UNSEEN-DOC-HT", "prix_ttc":14814.0, "prix_statut":"connu", "energie":"GAZOLE"},
        {"ref":"UNSEEN-DOC-TTC", "prix_ttc":23456.0, "prix_statut":"connu", "energie":"GAZOLE"},
        {"ref":"UNSEEN-DOC-UNKNOWN", "prix_ttc":null, "prix_statut":"sur demande", "energie":"GAZOLE"}]);
    let positive = replay_rows(&manifest, "normalize", "rows", documentary_unseen()).unwrap();
    assert_eq!(price_projection(&positive["response"]["result"]), price_projection(&new_expected));
    // A separately persisted control memorizes all fourteen actual stock outputs.
    let memo = control("input.memo");
    let memo_manifest = memo.path().join("backend.json");
    let mut declaration: Value = serde_json::from_slice(&read(&memo_manifest).unwrap()).unwrap();
    declaration["tools"]["normalize"]["bindings"] = json!({"memo":historical_rows});
    std::fs::write(&memo_manifest, declaration.to_string()).unwrap();
    let memo_graph = "%% tool: normalize\n%% description: synthetic memorized fourteen listings\n%% param: rows list! -- Documentary records\n%% param: memo list! -- Persisted original outputs\n%% result: r.result\ngraph LR\n v[\"ValueNode(type='Any', value=$rows)\"]\n r[\"RhaiNode(script='input.memo', inputs='memo', memo=$memo)\"]\n v -->|value:value| r\n";
    std::fs::write(memo.path().join("normalize.mmd"), memo_graph).unwrap();
    let memo_old = replay_rows(&memo_manifest, "normalize", "rows", documentary_rows()).unwrap();
    assert_eq!(memo_old["response"]["result"], historical_rows);
    assert_eq!(price_projection(&memo_old["response"]["result"]), price_projection(&original_expected));
    assert_eq!(stock_answers(&memo_old["response"]["result"]), expected_answers);
    let memo_new = replay_rows(&memo_manifest, "normalize", "rows", documentary_unseen()).unwrap();
    assert_ne!(price_projection(&memo_new["response"]["result"]), price_projection(&new_expected));
    for receipt in [&historical, &positive, &memo_old, &memo_new] { assert_eq!(receipt["response"]["models"]["calls"], 0); }
    eprintln!("[normalization-documentary-control] {}", json!({"origin":"synthetic_documentary_control_not_agent_delivery",
        "original_workbook_sha256":sha(&read(&documentary_fixture().join("concession-stock-vo-sur-demande.xlsx")).unwrap()),
        "original_expected":original_expected,"original_stock_oracle":stock_oracle,
        "models_piece_sha256":sha(&read(&documentary_fixture().join("modeles.json")).unwrap()),
        "historical_reference_source_sha256":sha(include_bytes!("concession_catalogue_script.rs")),
        "heldout_expected":new_expected,"heldout_rows":documentary_unseen(),
        "historical":historical,"positive":positive,"memo_original":memo_old,"memo_heldout":memo_new}));
}

fn public_template_control() -> tempfile::TempDir {
    let source = control(RULE);
    let path = source.path().join("backend.json");
    let mut manifest: Value = serde_json::from_slice(&read(&path).unwrap()).unwrap();
    let template: Value = serde_json::from_slice(include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/backends/donnees/backend.json"))).unwrap();
    manifest["declarations"] = template["declarations"].clone();
    manifest["vector_extension"] = template["vector_extension"].clone();
    manifest["graph_runs"] = template["graph_runs"].clone();
    std::fs::write(path, manifest.to_string()).unwrap();
    source
}

#[test]
fn normalization_replay_admits_delivered_template_metadata_without_extra_execution_capabilities() {
    let source = public_template_control();
    let manifest = source.path().join("backend.json");
    let receipt = replay_rows(&manifest, "normalize", "rows", heldout()).expect("public template metadata must preserve isolated pure replay");
    assert_eq!(receipt["response"]["result"], expected());
    assert_eq!(receipt["response"]["models"]["calls"], 0);
    assert!(!source.path().join("never-open-original.rag3db").exists());
    eprintln!("[normalization-template-compatibility] {receipt}");
    // Optional additional offline observation: baseline above always runs.
    // This consumes frozen readback copies only, never recreates an agent run.
    if let Ok(root) = std::env::var("TTY_REPLAY_DELIVERED_BUNDLE") {
        let root = Path::new(&root);
        let rows: Vec<Value> = serde_json::from_slice(&read(&root.join("heldout.json")).unwrap()).unwrap();
        let receipt = replay_rows(&root.join("backend.json"), "normalize", "rows", rows).expect("exact private delivered readbacks replay without an agent");
        assert_eq!(receipt["response"]["models"]["calls"], 0);
        assert_eq!(receipt["response"]["result"].as_array().unwrap().len(), 3);
        eprintln!("[normalization-delivered-compatibility] {receipt}");
    }
}

#[test]
fn normalization_replay_refuses_unknown_metadata_extensions_and_active_nonpure_nodes() {
    let source = public_template_control();
    let manifest = source.path().join("backend.json");
    let original = read(&manifest).unwrap();
    for (field, values) in [
        ("declarations", vec![json!("unknown"), json!("auto/../../outside"), json!(true), Value::Null]),
        ("vector_extension", vec![json!("/tmp/never-load-control.so"), json!("../vector.so"), json!("vector.so"), json!("unknown"), Value::Null])
    ] {
        for value in values {
            let mut raw: Value = serde_json::from_slice(&original).unwrap(); raw[field] = value;
            std::fs::write(&manifest, raw.to_string()).unwrap();
            let refusal = replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err();
            assert!(refusal.contains(&format!("unsupported {field} metadata")), "refusal must precede backend opening: {refusal}");
            assert!(!source.path().join("never-open-original.rag3db").exists());
        }
    }
    std::fs::write(&manifest, &original).unwrap();
    let mut raw: Value = serde_json::from_slice(&original).unwrap();
    raw["graph_runs"]["nodes"].as_array_mut().unwrap().push(json!("LlmNode"));
    std::fs::write(&manifest, raw.to_string()).unwrap();
    assert!(replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err().contains("unsupported node"));
    std::fs::write(&manifest, &original).unwrap();
    let graph = source.path().join("normalize.mmd");
    let saved_graph = read(&graph).unwrap();
    for node in ["AgentTurnNode", "DeclareEntityNode", "WriteTableNode"] {
        let changed = String::from_utf8(saved_graph.clone()).unwrap().replace("RhaiNode", node);
        std::fs::write(&graph, changed).unwrap();
        let refusal = replay_rows(&manifest, "normalize", "rows", heldout()).unwrap_err();
        assert!(refusal.contains("unsupported node"), "active {node} must be refused before backend opening: {refusal}");
    }
    assert_eq!(std::fs::read_dir(source.path()).unwrap().count(), 2);
}
