//! Model reply generation only: every declaration, read and ingestion below is executed by the real tools.
use serde_json::{json, Value};

pub(super) const ENTITY: &str = "Vehicule";
pub(super) const FILTER_GRAPH: &str = "catalogue_vo";
pub(super) const CARD_GRAPH: &str = "fiche_vo";

pub(super) fn query_graph(fixed: bool, card: bool) -> String {
    if !fixed && !card {
        // A valid but incomplete first implementation: energy applied, price omitted.
        return format!("%% tool: {FILTER_GRAPH}\n%% description: Filter the dealer catalogue\n%% param: filter json! -- The selection requested by the caller\n%% result: r.result\ngraph LR\n s[\"SelectRecordsNode(entity='{ENTITY}', filter={{}}, limit=0)\"]\n r[\"RhaiNode(script='input.value.filter(|hit| hit.data.energie == input.filter.must[0].field.value[0].value)', inputs='filter', filter=$filter)\"]\n s -->|results:value| r\n");
    }
    let name = if card { CARD_GRAPH } else { FILTER_GRAPH };
    let filter = if fixed || card { "$filter" } else { "{}" };
    format!("%% tool: {name}\n%% description: {}\n%% param: filter json! -- The selection requested by the caller\n%% result: s.results\ngraph LR\n s[\"SelectRecordsNode(entity='{ENTITY}', filter={filter}, limit=0)\"]\n", if card { "Open a vehicle card" } else { "Filter the dealer catalogue" })
}

fn graph(backend: &str, mermaid: String, arguments: Value) -> (String, Value) {
    ("run_graph".into(), json!({"backend": backend, "mermaid": mermaid, "arguments": arguments, "dry_run": false}))
}
fn declare(backend: &str, path: &str, content: String) -> (String, Value) {
    ("declare".into(), json!({"backend": backend, "path": path, "content": content, "reason": "Build the catalogue from the inspected dealer pieces"}))
}

fn entity() -> Value {
    let mut fields = serde_json::Map::new();
    let mut properties = serde_json::Map::new();
    for key in ["ref", "marque", "modele", "version", "energie", "prix_statut", "couleur", "site", "etat", "annee"] {
        fields.insert(key.into(), json!({"type": "string"}));
        properties.insert(key.into(), json!({"type": "string"}));
    }
    fields.insert("version".into(), json!({"type": "string", "isContent": true}));
    fields.insert("prix_ttc".into(), json!({"type": "double"}));
    properties.insert("prix_ttc".into(), json!({"type": "number"}));
    json!({"description": "A real stock listing; an unknown price is absent, never zero", "schema": {"type": "object", "properties": properties}, "config": {"fields": fields, "hashsafe": ["ref"], "signals": ["bm25"]}})
}

const TRANSFORM: &str = r#"
fn part(text) {
    let words = `${text}`.to_upper().split(" ").filter(|w| w != "");
    words.reduce(|s, w| if s == () { w } else { s + " " + w })
}
fn key(brand, model, version) {
    let version = regex_replace(`${version}`, "\\s+(19|20)\\d\\d\\s*$", "");
    part(brand) + "|" + part(model) + "|" + part(version)
}
let energies = #{};
for model in input.models {
    energies[key(model.marque, model.modele, model.version)] = model.energie;
}
let seen = #{};
let out = [];
for sheet in input.value.sheets {
    if sheet.name != "Stock VO" { continue; }
    for row in sheet.rows {
        let reference = `${row["Réf"]}`;
        if reference == "" || reference in seen { continue; }
        seen[reference] = true;
        let raw_brand = `${row["Marque"]}`;
        let brand = if raw_brand in input.brands { input.brands[raw_brand] } else { raw_brand };
        let model_key = key(brand, row["Modèle"], row["Version"]);
        if !(model_key in energies) { throw `No ADEME version for ${reference}: ${model_key}`; }
        let text = `${row["Prix"]}`;
        text.trim();
        let unknown = text.to_lower() == "sur demande";
        let record = #{ref: reference, marque: brand, modele: row["Modèle"], version: row["Version"],
            energie: energies[model_key], prix_statut: if unknown { "sur demande" } else { "connu" },
            couleur: `${row["Couleur"]}`, site: `${row["Site"]}`, etat: `${row["État"]}`, annee: `${row["Année/MEC"]}`};
        if !unknown {
            let digits = regex_replace(text, "[^0-9.,-]", "");
            digits.replace(",", ".");
            let price = parse_number(digits, ".", "");
            if price == () { throw `Unparseable price for ${reference}`; }
            record.prix_ttc = if text.to_upper().contains("HT") { price * 1.2 } else { price };
        }
        out.push(record);
    }
}
out
"#;

fn models(results: &[String]) -> Vec<Value> {
    results.get(1).and_then(|r| serde_json::from_str::<Value>(r).ok())
        .and_then(|answer| answer["content"].as_str().and_then(|s| serde_json::from_str::<Vec<Value>>(s).ok()))
        .unwrap_or_default()
}

pub(super) fn build(backend: &str, results: &[String]) -> Vec<(String, Value)> {
    let mut steps = vec![
        ("read_declaration".into(), json!({"path": "backend.json"})),
        ("read_declaration".into(), json!({"path": "files/modeles.json"})),
        graph(backend, format!("%% tool: entity\n%% description: Declare the stock entity\n%% param: d json! -- The declaration\n%% result: n.result\ngraph LR\n v[\"ValueNode(type='Any', value=$d)\"]\n n[\"DeclareEntityNode(name='{ENTITY}')\"]\n v -->|value:declaration| n\n"), json!({"d": entity()})),
        graph(backend, format!("%% tool: load_stock\n%% description: Read the real workbook, join actual model data and ingest stock\n%% param: headers json! -- Header row by sheet\n%% param: skip list! -- Footer prefixes\n%% param: models list! -- The models just read\n%% param: brands json! -- Inferred brand aliases\n%% param: transform string! -- The transformation\n%% result: i.report\ngraph LR\n d[\"ReadDocumentNode(path='concession-stock-vo-sur-demande.xlsx', header_row=$headers, skip_rows_starting_with=$skip)\"]\n t[\"RhaiNode(script=$transform, inputs='models,brands', models=$models, brands=$brands)\"]\n i[\"IngestEntitiesNode(entity='{ENTITY}')\"]\n d -->|document:value| t\n t -->|result:records| i\n"), json!({"headers": {"Stock VO": 2, "salissures": 0}, "skip": ["TOTAL"], "models": models(results), "brands": {"BMW": "B.M.W.", "Bmw": "B.M.W.", "VW": "VOLKSWAGEN", "Vw": "VOLKSWAGEN", "MG": "M.G."}, "transform": TRANSFORM})),
        declare(backend, "tools/catalogue_vo.mmd", query_graph(false, false)),
        declare(backend, "tools/fiche_vo.mmd", query_graph(true, true)),
        ("read_declaration".into(), json!({"path": "backend.json"})),
    ];
    let mut manifest = results.get(6).and_then(|r| serde_json::from_str::<Value>(r).ok()).and_then(|r| r["content"].as_str().and_then(|s| serde_json::from_str::<Value>(s).ok())).unwrap_or(Value::Null);
    if manifest.is_object() {
        manifest["tools"][FILTER_GRAPH] = json!({"graph": "tools/catalogue_vo.mmd"});
        manifest["tools"][CARD_GRAPH] = json!({"graph": "tools/fiche_vo.mmd"});
    }
    steps.push(declare(backend, "backend.json", serde_json::to_string_pretty(&manifest).unwrap()));
    steps
}

pub(super) fn delivery() -> Value {
    json!({"filter": {"graph": FILTER_GRAPH, "param": "filter"}, "card": {"graph": CARD_GRAPH, "param": "filter"}, "columns": {"ref": "ref", "price": "prix_ttc", "price_status": "prix_statut", "energy": "energie"}})
}
