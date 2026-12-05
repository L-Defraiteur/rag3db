use serde_json::{json, Value};

use super::{declaration_schema, DeclarationV2, Role, Source};
use crate::infra::declaration::InfraDeclaration;

fn template(name: &str) -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/infra").join(name)
}

fn example() -> Value {
    serde_json::from_slice(&std::fs::read(template("example-v2.json")).unwrap()).unwrap()
}

fn refusal(edit: impl FnOnce(&mut Value)) -> String {
    let mut v = example();
    edit(&mut v);
    DeclarationV2::parse(&v.to_string()).expect_err("refused")
}

#[test]
fn a_v2_declaration_reads_with_one_service_shape_for_every_host() {
    let d = DeclarationV2::parse(&example().to_string()).expect("the example reads");
    assert_eq!((d.project.as_str(), d.environment.as_str(), d.target.adapter.as_str()), ("shop", "staging", "cloud-run"));
    let api = &d.services["api"];
    assert_eq!(api.role, Role::Web);
    assert!(matches!(&api.source, Some(Source::Image(i)) if i.digest.as_deref().is_some_and(|g| g.starts_with("sha256:"))));
    assert_eq!(api.environment.secrets["DATABASE_URL"], "secret://vault/shop/staging/DATABASE_URL");
    assert_eq!(d.services["nightly"].role, Role::Cron);
    assert!(d.provider.contains_key("cloud-run"), "the adapter's own settings sit apart");
}

#[test]
fn a_secret_handle_of_another_environment_is_refused() {
    let e = refusal(|v| v["services"]["api"]["environment"]["secrets"]["DATABASE_URL"] = json!("secret://vault/shop/prod/DATABASE_URL"));
    assert!(e.contains("not a handle of this project and environment") && e.contains("secret://vault/shop/staging/"), "{e}");
    let e = refusal(|v| v["services"]["api"]["environment"]["secrets"]["DATABASE_URL"] = json!("postgres://user:pw@db/shop"));
    assert!(e.contains("DATABASE_URL") && !e.contains("pw@db"), "named, never repeated: {e}");
}

#[test]
fn a_variable_that_looks_like_a_secret_is_refused_and_a_handle_is_offered() {
    let value = format!("sk-ant-{}", "x".repeat(30));
    let e = refusal(|v| v["services"]["api"]["environment"]["variables"]["ANTHROPIC_KEY"] = json!(value.clone()));
    assert!(e.contains("looks like a secret") && e.contains("secret://vault/shop/staging/ANTHROPIC_KEY"), "{e}");
    assert!(!e.contains(&value), "a refusal never repeats the value: {e}");
}

#[test]
fn host_specific_fields_stay_in_extras() {
    let e = refusal(|v| v["services"]["api"]["units"] = json!(["api.service"]));
    assert!(e.contains("units"), "{e}");
    let mut v = example();
    v["services"]["api"]["extras"] = json!({"cloud-run": {"concurrency": 80}});
    DeclarationV2::parse(&v.to_string()).expect("an adapter's extras are accepted under its name");
}

#[test]
fn a_cron_without_schedule_a_build_without_git_or_inverted_instances_are_refused() {
    let cases: [(&str, fn(&mut Value)); 4] = [
        ("declares its schedule", |v| v["services"]["nightly"].as_object_mut().unwrap().remove("schedule").map(|_| ()).unwrap()),
        ("build applies to a source in git only", |v| v["services"]["api"]["build"] = json!({"mode": "auto"})),
        ("min 3 is above max 2", |v| v["services"]["api"]["resources"]["instances"] = json!({"min": 3, "max": 2})),
        ("declares its source", |v| v["services"]["api"].as_object_mut().unwrap().remove("source").map(|_| ()).unwrap()),
    ];
    for (said, edit) in cases {
        let e = refusal(edit);
        assert!(e.contains(said), "« {said} » expected: {e}");
    }
}

#[test]
fn a_v1_declaration_converts_to_v2_for_the_systemd_adapter() {
    let text = std::fs::read_to_string(template("example.json")).unwrap();
    let d = InfraDeclaration::parse(&text).unwrap().into_v2("luciform", "prod").expect("converts and checks");
    assert_eq!(d.target.adapter, "systemd");
    let host = &d.services["host"];
    assert!(matches!(&host.source, Some(Source::Binary(b)) if b.sha256 == "0".repeat(64) && b.libraries.len() == 1));
    assert_eq!(host.extras["systemd"]["units"], json!(["example-host.service", "example-host.socket"]));
    assert_eq!(host.network.health.as_ref().map(|h| (h.path.as_str(), h.port)), Some(("/sante", Some(7000))));
    assert!(d.services["pusher"].source.is_none(), "no source is invented for a unit without a declared binary");
    assert_eq!(d.services["pusher"].environment.secrets["GOOGLE_APPLICATION_CREDENTIALS"], "secret://vault/luciform/prod/VERTEX_SA");
    assert_eq!(d.services["nightly-cleanup"].role, Role::Cron);
    assert_eq!(d.provider["systemd"]["host"], "example-host");
}

#[test]
fn the_committed_schema_is_the_one_the_types_generate_with_its_form_hints() {
    let generated = declaration_schema().expect("every hint reaches its field");
    let path = template("declaration.schema.json");
    if std::env::var_os("RAG3WEAVER_WRITE_INFRA_SCHEMA").is_some() {
        std::fs::write(&path, serde_json::to_string_pretty(&generated).unwrap() + "\n").unwrap();
    }
    let committed: Value = serde_json::from_slice(&std::fs::read(&path).expect("the schema is committed")).unwrap();
    assert!(committed == generated, "templates/infra/declaration.schema.json differs from the types: RAG3WEAVER_WRITE_INFRA_SCHEMA=1 writes it");
    let steps: Vec<&str> = generated["x-steps"].as_array().unwrap().iter().map(|s| s["id"].as_str().unwrap()).collect();
    assert_eq!(steps, ["source", "build", "network", "resources", "environment"]);
    let service = &generated["$defs"]["Service"]["properties"];
    for step in steps {
        assert_eq!(service[step]["x-step"], step, "{step}");
    }
    let titles = generated["$defs"]["Source"]["oneOf"].as_array().unwrap().iter().map(|b| b["title"].as_str().unwrap_or("")).collect::<Vec<_>>();
    assert_eq!(titles, ["Git repository", "Container image", "Binary"]);
    assert_eq!(generated["$defs"]["Environment"]["properties"]["secrets"]["x-value-pattern"], "^secret://vault/");
    assert_eq!(generated["$defs"]["Resources"]["properties"]["cpu_millis"]["minimum"], 100);
    assert_eq!(generated["$defs"]["Resources"]["properties"]["cpu_millis"]["x-unit"], "m");
    assert!(service["role"]["description"].as_str().is_some_and(|d| d.contains("web, worker, cron")), "the help comes from the doc comment");
}

/// The form reads labels, order and the service-name rule from the schema, never from its own guesses.
#[test]
fn every_field_has_a_title_every_object_its_order_and_service_names_their_rule() {
    let schema = declaration_schema().unwrap();
    let mut objects = vec![("(root)".to_string(), &schema)];
    for (name, def) in schema["$defs"].as_object().unwrap() {
        objects.push((name.clone(), def));
    }
    for (name, def) in objects {
        let Some(properties) = def["properties"].as_object() else { continue };
        for (key, field) in properties {
            assert!(field["title"].as_str().is_some_and(|t| !t.is_empty()), "{name}.{key} has no title");
        }
        let order: Vec<&str> = def["x-order"].as_array().unwrap_or_else(|| panic!("{name} has no x-order")).iter().map(|k| k.as_str().unwrap()).collect();
        let mut sorted = order.clone();
        sorted.sort();
        assert_eq!(sorted, properties.keys().map(String::as_str).collect::<Vec<_>>(), "{name}: x-order names each property once");
    }
    assert_eq!(schema["$defs"]["GitSource"]["x-order"], json!(["repository", "branch", "root"]), "the order of declaration");
    assert_eq!(schema["properties"]["services"]["propertyNames"]["pattern"], "^[a-z0-9][a-z0-9-]{0,62}$");
}

/// **The schema speaks French too** (5 December 2026, Lucie wants every product in French): each object with a title, a
/// description or a help carries the same keys under `x-i18n.fr`, so a form in French has nothing left in English.
#[test]
fn every_text_of_the_schema_has_its_french() {
    let schema = declaration_schema().unwrap();
    let mut missing = Vec::new();
    fn walk(v: &Value, at: String, missing: &mut Vec<String>) {
        match v {
            Value::Object(o) => {
                for key in ["title", "description", "help"] {
                    if o.get(key).and_then(Value::as_str).is_some() {
                        let fr = o.get("x-i18n").and_then(|i| i["fr"][key].as_str()).unwrap_or("");
                        if fr.is_empty() {
                            missing.push(format!("{at}/{key}"));
                        }
                    }
                }
                for (k, child) in o {
                    if k != "x-i18n" {
                        walk(child, format!("{at}/{k}"), missing);
                    }
                }
            }
            Value::Array(a) => {
                for (i, child) in a.iter().enumerate() {
                    walk(child, format!("{at}/{i}"), missing);
                }
            }
            _ => {}
        }
    }
    walk(&schema, String::new(), &mut missing);
    assert!(missing.is_empty(), "texts without their French: {missing:?}");
    assert_eq!(schema["$defs"]["Health"]["properties"]["interval_s"]["x-i18n"]["fr"]["title"], "Intervalle de la sonde de santé (s)");
    assert_eq!(schema["x-steps"][0]["x-i18n"]["fr"]["help"], "D'où vient le code du service : un dépôt, une image ou un binaire.");
    assert_eq!(schema["$defs"]["Role"]["oneOf"][0]["x-i18n"]["fr"]["description"], "Répond à des requêtes.");
}
