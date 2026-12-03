//! Explicit JSON Schema → native rag3db payload types. No inference from sample rows.
//! This is a storage mapping, not a full JSON Schema validator (format, pattern,
//! numeric bounds, etc. remain the source validator's responsibility).
use std::collections::{BTreeMap, HashMap};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use crate::config::{FieldType, SimpleFieldDef};
use crate::connection::CypherValue;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterField {
    pub path: Vec<String>,
    pub field_type: FieldType,
    /// Array-object scopes that must be entered with a `nested` condition.
    pub nested_scopes: Vec<Vec<String>>,
    pub operators: Vec<String>,
    /// **Le vocabulaire déclaré** (`enum` du schéma, ou de ses `items`) :
    /// ce qu'un agent peut écrire dans un filtre sans deviner `"Red"` ou
    /// `"R"`. Absent pour un vocabulaire ouvert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub values: Option<Vec<Value>>,
    /// Le premier des `examples` déclarés par le schéma : c'est lui que
    /// l'exemple de filtre montre, plutôt qu'une valeur devinée.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub example: Option<Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonSchemaMapping {
    pub fields: HashMap<String, SimpleFieldDef>,
    pub filter_fields: Vec<FilterField>,
    /// Open objects remain JSON text. They are preserved, not advertised as typed filters.
    pub opaque_paths: Vec<Vec<String>>,
}

impl JsonSchemaMapping {
    pub fn from_schema(root: &Value) -> Result<Self, String> {
        let mut opaque_paths = vec![];
        let ty = map_type(root, root, &mut vec![], &mut opaque_paths, 0)?;
        let FieldType::Struct(properties) = ty else { return Err("root must be a fixed object".into()); };
        let mut filter_fields = vec![];
        for (name, ty) in &properties {
            describe(ty, vec![name.clone()], vec![], &mut filter_fields);
        }
        let props = resolve(root, root, 0).and_then(|r| r.get("properties")).and_then(Value::as_object);
        for f in filter_fields.iter_mut().filter(|f| f.path.len() == 1) {
            let schema = props.and_then(|p| p.get(&f.path[0]));
            f.values = schema.and_then(|s| declared_values(root, s));
            f.example = schema
                .and_then(|s| resolve(root, s, 0))
                .and_then(|s| s.get("examples"))
                .and_then(Value::as_array)
                .and_then(|e| e.first().cloned());
        }
        // **The schema's `enum` is the entity's vocabulary** (30 November 2026): one truth, checked at ingestion. Only
        // an `enum` of texts: `values` names texts.
        let vocabulary = |k: &str| -> Option<Vec<String>> {
            let declared = declared_values(root, props?.get(k)?)?;
            declared.iter().map(|v| v.as_str().map(str::to_string)).collect::<Option<Vec<_>>>().filter(|v| !v.is_empty())
        };
        let fields = properties
            .into_iter()
            .map(|(k, field_type)| {
                let values = vocabulary(&k);
                let mut field = SimpleFieldDef { field_type, values, ..Default::default() };
                if field.field_type == FieldType::Money {
                    let schema = props.and_then(|p| p.get(&k)).and_then(|s| resolve(root, s, 0)).ok_or("missing money declaration")?;
                    field.currency = schema.get("currency").and_then(Value::as_str).map(str::to_owned);
                    field.scale = schema.get("scale").map(|v| v.as_u64().and_then(|n| u8::try_from(n).ok()).ok_or("money scale must be an integer up to 9")).transpose()?;
                    field.money_spec()?;
                }
                Ok((k, field))
            })
            .collect::<Result<_, String>>()?;
        Ok(Self { fields, filter_fields, opaque_paths })
    }

    /// Preserve objects/lists as Cypher values; only explicitly opaque JSON becomes text.
    /// Missing fields become NULL, never fake zero/empty values. Required/enum checks
    /// are the source JSON Schema validator's responsibility.
    pub fn record(&self, value: &Value) -> Result<BTreeMap<String, CypherValue>, String> {
        let fields = self.fields.iter().map(|(k,v)| (k.clone(), v.field_type.clone())).collect();
        match normalize(&FieldType::Struct(fields), value)? {
            CypherValue::Map(m) => {
                for (name, field) in &self.fields {
                    if field.field_type == FieldType::Money {
                        field.normalize(value.get(name).unwrap_or(&Value::Null)).map_err(|e| format!("{name}: {e}"))?;
                    }
                }
                Ok(m)
            }
            _ => Err("record must be an object".into()),
        }
    }
}

fn map_type(root: &Value, s: &Value, path: &mut Vec<String>, opaque: &mut Vec<Vec<String>>, depth: usize) -> Result<FieldType, String> {
    let err = |message: &str| format!("{}: {message}", path.join("."));
    if depth > 32 { return Err(err("recursive schema or nesting exceeds 32")); }
    if let Some(reference) = s.get("$ref").and_then(Value::as_str) {
        let pointer = reference.strip_prefix('#').ok_or_else(|| err("only local $ref supported"))?;
        let target = root.pointer(pointer).ok_or_else(|| err("unknown $ref"))?;
        return map_type(root, target, path, opaque, depth + 1);
    }
    for keyword in ["anyOf", "oneOf"] {
        if let Some(variants) = s.get(keyword).and_then(Value::as_array) {
            let nonnull: Vec<_> = variants.iter().filter(|v| v.get("type").and_then(Value::as_str) != Some("null")).collect();
            if nonnull.len() != 1 { return Err(err("heterogeneous unions need an explicit mapping")); }
            return map_type(root, nonnull[0], path, opaque, depth + 1);
        }
    }
    if s.get("allOf").is_some() { return Err(err("allOf must be resolved before mapping")); }
    if s.get("format").and_then(Value::as_str) == Some("money") {
        if s.get("type").and_then(Value::as_str) != Some("object") { return Err(err("money is an object {minor, currency}")); }
        if path.len() != 1 { return Err(err("money currency and scale must be declared on an entity field")); }
        return Ok(FieldType::Money);
    }
    let typename = match s.get("type") {
        Some(Value::String(t)) => t.as_str(),
        Some(Value::Array(types)) => {
            let types: Vec<_> = types.iter().filter_map(Value::as_str).filter(|t| *t != "null").collect();
            if types.len() != 1 { return Err(err("heterogeneous types need an explicit mapping")); }
            types[0]
        }
        _ if s.get("properties").is_some() => "object",
        _ => return Err(err("missing concrete type")),
    };
    Ok(match typename {
        "string" => FieldType::String,
        "integer" => FieldType::Int64,
        "number" => FieldType::Double,
        "boolean" => FieldType::Boolean,
        "array" => {
            let item = s.get("items").ok_or_else(|| err("array requires items"))?;
            FieldType::List(Box::new(map_type(root, item, path, opaque, depth + 1)?))
        }
        "object" => {
            let props = s.get("properties").and_then(Value::as_object);
            if props.is_none_or(|p| p.is_empty()) || s.get("additionalProperties").is_some_and(|v| v != &Value::Bool(false)) {
                opaque.push(path.clone());
                FieldType::Json
            } else {
                let mut fields = BTreeMap::new();
                for (k,v) in props.unwrap() {
                    crate::schema::validate_identifier(k, "JSON property").map_err(|e| e.to_string())?;
                    path.push(k.clone());
                    let ty = map_type(root, v, path, opaque, depth + 1)?;
                    path.pop();
                    fields.insert(k.clone(), ty);
                }
                FieldType::Struct(fields)
            }
        }
        _ => return Err(err("unsupported type")),
    })
}

/// Suit les `$ref` locaux et les unions nullables jusqu'au schéma concret.
fn resolve<'a>(root: &'a Value, s: &'a Value, depth: usize) -> Option<&'a Value> {
    if depth > 32 {
        return None;
    }
    if let Some(reference) = s.get("$ref").and_then(Value::as_str) {
        return resolve(root, root.pointer(reference.strip_prefix('#')?)?, depth + 1);
    }
    for keyword in ["anyOf", "oneOf"] {
        if let Some(variants) = s.get(keyword).and_then(Value::as_array) {
            let nonnull: Vec<_> = variants.iter().filter(|v| v.get("type").and_then(Value::as_str) != Some("null")).collect();
            return match nonnull.as_slice() {
                [one] => resolve(root, one, depth + 1),
                _ => None,
            };
        }
    }
    Some(s)
}

/// L'`enum` d'un champ, ou celui de ses éléments pour une liste.
fn declared_values(root: &Value, s: &Value) -> Option<Vec<Value>> {
    let s = resolve(root, s, 0)?;
    let s = match s.get("items") {
        Some(items) => resolve(root, items, 0)?,
        None => s,
    };
    s.get("enum").and_then(Value::as_array).map(|v| v.iter().filter(|x| !x.is_null()).cloned().collect())
}

/// **A range**: an object with two bounds, `min` and `max`, of one ordered type (a price written `10-15`, a date
/// with its precision and its first and last day). Its other fields do not make it less a range. It is filtered by
/// `overlaps`; the type of its bounds is returned.
pub fn range_bound(ty: &FieldType) -> Option<&FieldType> {
    let FieldType::Struct(fields) = ty else { return None };
    match (fields.get("min"), fields.get("max")) {
        (Some(low), Some(high)) if low == high && matches!(low, FieldType::Int64 | FieldType::Integer | FieldType::Double | FieldType::Number | FieldType::String | FieldType::Timestamp) => Some(low),
        _ => None,
    }
}

fn describe(ty: &FieldType, path: Vec<String>, scopes: Vec<Vec<String>>, out: &mut Vec<FilterField>) {
    let ops: &[&str] = match ty {
        FieldType::Money => {
            for (k,v) in FieldType::money_fields() { let mut p = path.clone(); p.push(k.clone()); describe(v,p,scopes.clone(),out); }
            return;
        }
        // A range is one field for the agent, with its operator; its two bounds stay reachable by `path`.
        FieldType::Struct(fields) if range_bound(ty).is_some() => {
            out.push(FilterField { path: path.clone(), field_type: ty.clone(), nested_scopes: scopes.clone(), operators: vec!["overlaps".into(), "is_null".into()], values: None, example: None });
            for (k,v) in fields { let mut p = path.clone(); p.push(k.clone()); describe(v,p,scopes.clone(),out); }
            return;
        }
        FieldType::Struct(fields) => {
            for (k,v) in fields { let mut p = path.clone(); p.push(k.clone()); describe(v,p,scopes.clone(),out); }
            return;
        }
        FieldType::List(item) if matches!(item.as_ref(), FieldType::Struct(_)) => {
            let mut scopes = scopes; scopes.push(path.clone());
            describe(item,path,scopes,out); return;
        }
        FieldType::Secret | FieldType::Json | FieldType::Tags => return,
        FieldType::List(item) if matches!(item.as_ref(), FieldType::Json | FieldType::List(_)) => return,
        FieldType::List(_) => &["has_any", "has_all", "has_none", "is_null", "is_empty", "values_count"],
        FieldType::Int64 | FieldType::Integer | FieldType::Double | FieldType::Number => &["eq", "neq", "gt", "gte", "lt", "lte", "in", "is_null"],
        FieldType::Boolean => &["eq", "neq", "is_null"],
        _ => &["eq", "neq", "in", "starts_with", "contains", "is_null"],
    };
    out.push(FilterField { path, field_type: ty.clone(), nested_scopes: scopes, operators: ops.iter().map(|s| s.to_string()).collect(), values: None, example: None });
}

// ─── Filtres exposés aux agents ──────────────────────────────────────────────
//
// Un paramètre `filter` ou `options` d'un outil n'était annoncé que comme
// « json » : l'agent ne connaissait ni la grammaire, ni les champs, ni leur
// vocabulaire. Il écrivait `{}` (refusé), mettait « instant cost {1} » dans
// le texte de la requête, ou `"filter"` au lieu de `"filter_condition"` —
// ignoré sans bruit. Tout ce qu'il faut savoir est dans le schéma de
// l'entité : on le génère ici, pour n'importe quel backend (27 septembre 2026).

/// Les champs qu'un filtre peut nommer par `key` : ceux du premier niveau,
/// hors listes d'objets (celles-là passent par `nested`).
fn champs_simples(fields: &[FilterField]) -> Vec<&FilterField> {
    fields.iter().filter(|f| f.path.len() == 1 && f.nested_scopes.is_empty() && !f.path[0].starts_with('_')).collect()
}

fn nom_de_type(ty: &FieldType) -> &'static str {
    match ty {
        FieldType::Int64 | FieldType::Integer => "entiers",
        FieldType::Double | FieldType::Number => "nombres",
        FieldType::Boolean => "booléens",
        FieldType::List(_) => "listes",
        FieldType::Timestamp => "dates",
        FieldType::Struct(_) => "intervalles",
        _ => "textes",
    }
}

/// Le schéma JSON d'une condition de filtre : **sa forme seulement**. Les
/// clés, les opérateurs et les niveaux imbriqués sont vérifiés par le moteur,
/// avec ses propres messages ; les recopier ici dans chaque outil coûtait
/// ~16 000 jetons par tour au modèle (27 septembre 2026).
pub fn filter_condition_schema() -> Value {
    // Une clé, ou must / should / must_not ensemble (la forme booléenne de
    // Qdrant ou d'Elasticsearch) ; le moteur refuse les autres mélanges.
    serde_json::json!({"type":"object","additionalProperties":false,"properties":{
        "field":{"type":"object","additionalProperties":false,"required":["key","value"],"description":"one condition on one field","properties":{
            "key":{"type":"string","description":"the field's name (example: « state »)"},
            "value":{"description":"the value to match, or a list of values (any of them)"}}},
        "must":{"type":"array","items":{"type":"object"},"description":"conditions that all hold"},
        "should":{"type":"array","items":{"type":"object"},"description":"conditions of which at least one holds"},
        "must_not":{"type":"array","items":{"type":"object"},"description":"conditions that none may hold"},
        "path":{"description":"the list field a nested condition reads"},
        "nested":{"description":"the condition each element of path must meet"}
    }})
}

/// La description d'un paramètre de filtre : la grammaire en une ligne, les
/// champs **groupés par type** avec leurs opérateurs et leur vocabulaire, et
/// un exemple construit depuis les champs réels. Compacte : elle part vers
/// le modèle à chaque tour.
pub fn filter_description(fields: &[FilterField]) -> String {
    let simples = champs_simples(fields);
    let mut groupes: BTreeMap<&str, (Vec<String>, Vec<String>)> = BTreeMap::new();
    for f in &simples {
        let g = groupes.entry(nom_de_type(&f.field_type)).or_default();
        let nom = match &f.values {
            Some(v) if !v.is_empty() => format!(
                "{} [{}]",
                f.path[0],
                v.iter().map(|x| x.as_str().map(str::to_string).unwrap_or_else(|| x.to_string())).collect::<Vec<_>>().join(", ")
            ),
            _ => f.path[0].clone(),
        };
        g.0.push(nom);
        if g.1.is_empty() {
            g.1 = f.operators.clone();
        }
    }
    let champs = groupes
        .iter()
        .map(|(t, (noms, ops))| format!("{t} ({}) : {}", ops.join(", "), noms.join(", ")))
        .collect::<Vec<_>>()
        .join(" ; ");
    format!(
        "{{}} : aucun filtre. field.value : [{{\"op\":…,\"value\":…}}], une liste (in) ou une valeur (eq) ; must/should/must_not : liste de filtres. Champs — {champs}. Exemple : {}",
        filter_example(&simples)
    )
}

/// Un exemple réaliste. D'abord les `examples` déclarés par le schéma (deux
/// au plus, combinés par `must`) ; sinon une liste au vocabulaire déclaré et
/// un nombre, en évitant les champs techniques (`key`, `…_id`, `…_code`) et
/// les valeurs vides de sens (`unknown`, `none`, `other`).
fn filter_example(simples: &[&FilterField]) -> String {
    let condition = |f: &FilterField, v: &Value| match (&f.field_type, v) {
        (FieldType::List(_), Value::Array(_)) => serde_json::json!({"field":{"key":f.path[0],"value":[{"op":"has_any","value":v}]}}),
        (FieldType::List(_), _) => serde_json::json!({"field":{"key":f.path[0],"value":[{"op":"has_any","value":[v]}]}}),
        _ => serde_json::json!({"field":{"key":f.path[0],"value":[v]}}),
    };
    let mut conditions: Vec<Value> = simples
        .iter()
        .filter_map(|f| f.example.as_ref().map(|v| condition(f, v)))
        .take(2)
        .collect();
    if conditions.is_empty() {
        let technique = |f: &&&FilterField| {
            let n = f.path[0].as_str();
            n == "key" || n.ends_with("_id") || n.ends_with("_code") || n.ends_with("_ids")
        };
        let parlante = |v: &&Value| !matches!(v.as_str(), Some("unknown" | "none" | "other" | ""));
        let vocabulaire = simples
            .iter()
            .filter(|f| !technique(f))
            .filter_map(|f| f.values.as_ref().and_then(|v| v.iter().find(parlante)).map(|v| (f, v)))
            .min_by_key(|(f, _)| !matches!(f.field_type, FieldType::List(_)));
        if let Some((f, v)) = vocabulaire {
            conditions.push(condition(f, v));
        }
        if let Some(f) = simples.iter().filter(|f| !technique(f)).find(|f| {
            matches!(f.field_type, FieldType::Int64 | FieldType::Integer | FieldType::Double | FieldType::Number)
        }) {
            conditions.push(serde_json::json!({"field":{"key":f.path[0],"value":[{"op":"lte","value":2}]}}));
        }
    }
    match conditions.len() {
        0 => "{}".into(),
        1 => conditions.remove(0).to_string(),
        _ => serde_json::json!({"must":conditions}).to_string(),
    }
}

/// Le schéma des `options` d'une recherche exposée : le filtre typé, la
/// pagination, et **rien d'autre** — une clé inconnue (`filter` pour
/// `filter_condition`) devient une erreur au lieu d'être ignorée.
pub fn search_options_schema(filter_description: &str) -> Value {
    let mut filtre = filter_condition_schema();
    filtre["description"] = Value::String(filter_description.to_string());
    serde_json::json!({
        "type":"object","additionalProperties":false,
        "description":"Options : filter_condition (critères structurés sur les champs de l'entité — jamais dans le texte de la requête), limit, offset.",
        "properties":{
            "filter_condition":filtre,
            "limit":{"type":"integer","minimum":1,"maximum":200,"description":"the most results to return (1 to 200)"},
            "offset":{"type":"integer","minimum":0,"description":"the results to skip first, for the next page (default: 0)"},
            "signals":{"description":"the search signals to use: a list of « bm25 », « vector », « sparse »; absent: the entity's own"},
            "consistency":{"description":"what must be indexed before searching: « immediate » (nothing), « eventual » (the pending writes, the default) or « strict » (the whole queue)"}
        }
    })
}

pub(crate) use rag3weaver_ir::normalize;

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Un champ inconnu est refusé avant la base, avec les champs qui existent ;
    /// jointures et colonnes internes passent.
    #[test]
    fn un_champ_inconnu_est_refuse_avec_la_liste() {
        let mapping = JsonSchemaMapping::from_schema(&json!({"type":"object","properties":{
            "kind":{"type":"string"},"effects":{"type":"array","items":{"type":"string"}}}})).unwrap();
        let f = |v| serde_json::from_value::<crate::filter::FilterCondition>(v).unwrap();
        let e = check_field_names(&f(json!({"must":[{"field":{"key":"card_types","value":["Artifact"]}}]})), &mapping.fields).unwrap_err();
        assert!(e.contains("card_types") && e.contains("effects, kind"), "{e}");
        for ok in [json!({"field":{"key":"kind","value":"activated"}}), json!({"field":{"key":"deck.name","value":"x"}}), json!({"field":{"key":"_uuid","value":"x"}})] {
            check_field_names(&f(ok.clone()), &mapping.fields).unwrap_or_else(|e| panic!("{ok} : {e}"));
        }
    }

    /// Le filtre d'un outil se décrit depuis le schéma de l'entité : les
    /// champs par type, le vocabulaire déclaré, un exemple tiré des
    /// `examples` ; la forme refuse deux clés, les options une clé inconnue.
    #[test]
    fn le_filtre_d_un_outil_se_decrit_depuis_le_schema() {
        let schema = json!({"type":"object","properties":{
            "key":{"type":"string"},
            "types":{"type":"array","items":{"type":"string","enum":["Creature","Instant"]},"examples":[["Instant"]]},
            "rarity":{"type":"string","enum":["unknown","common","rare"]},
            "cost":{"type":"integer","examples":[2]},
            "owned":{"type":"integer"}
        }});
        let mapping = JsonSchemaMapping::from_schema(&schema).unwrap();
        let d = filter_description(&mapping.filter_fields);
        assert!(d.contains("types [Creature, Instant]") && d.contains("rarity [unknown, common, rare]"), "{d}");
        assert!(d.contains(r#"{"must":[{"field":{"key":"cost","value":[2]}},{"field":{"key":"types","value":[{"op":"has_any","value":["Instant"]}]}}]}"#), "{d}");
        let sans_exemples = JsonSchemaMapping::from_schema(&json!({"type":"object","properties":{
            "rarity":{"type":"string","enum":["unknown","common"]},"owned":{"type":"integer"},"set_id":{"type":"integer"}}})).unwrap();
        let d = filter_description(&sans_exemples.filter_fields);
        assert!(d.contains(r#""key":"rarity","value":["common"]"#) && d.contains(r#""key":"owned""#) && !d.contains(r#""key":"set_id""#), "{d}");

        let filtre = jsonschema::validator_for(&filter_condition_schema()).unwrap();
        for ok in [json!({}), json!({"field":{"key":"cost","value":[{"op":"lte","value":2}]}}), json!({"must":[{"field":{"key":"a","value":1}}]})] {
            assert!(filtre.is_valid(&ok), "{ok}");
        }
        assert!(filtre.is_valid(&json!({"must":[{"field":{"key":"a","value":1}}],"must_not":[],"should":[]})), "forme booléenne combinée");
        for ko in [json!({"owned":1}), json!({"field":{"key":"a"}})] {
            assert!(!filtre.is_valid(&ko), "{ko}");
        }
        let options = jsonschema::validator_for(&search_options_schema("…")).unwrap();
        assert!(options.is_valid(&json!({"limit":20,"filter_condition":{"field":{"key":"cost","value":[1]}}})));
        assert!(!options.is_valid(&json!({"filter":{"field":{"key":"cost","value":[1]}}})), "une clé inconnue est refusée");
    }
    #[test]
    fn nullable_refs_and_nested_arrays_preserve_types() {
        let schema = json!({"type":"object", "properties": {
            "colors":{"type":"array","items":{"type":"string"}},
            "abilities":{"type":"array","items":{"$ref":"#/$defs/Ability"}},
            "attributes":{"type":"object","additionalProperties":{"type":"string"}}
        }, "$defs":{"Ability":{"type":"object","properties":{
            "name":{"type":"string"}, "level":{"anyOf":[{"type":"integer"},{"type":"null"}]}
        }}}});
        let mapping = JsonSchemaMapping::from_schema(&schema).unwrap();
        let row = mapping.record(&json!({"colors":[],"abilities":[{"name":"Flying","level":null}],"attributes":{"custom":"yes"}})).unwrap();
        assert_eq!(row["colors"], CypherValue::List(vec![]));
        assert!(matches!(&row["abilities"], CypherValue::List(v) if matches!(&v[0], CypherValue::Map(_))));
        assert_eq!(mapping.opaque_paths, vec![vec!["attributes"]]);
        assert!(mapping.filter_fields.iter().any(|f| f.path == ["abilities", "level"] && f.nested_scopes == [vec!["abilities"]]));
        assert!(mapping.record(&json!({"colors":[3]})).is_err());
        let serialized = serde_json::to_value(&mapping).unwrap();
        let _: JsonSchemaMapping = serde_json::from_value(serialized).unwrap();
    }
    #[test]
    fn rejects_ambiguous_or_recursive_schema() {
        for s in [json!({"type":"array"}),json!({"anyOf":[{"type":"integer"},{"type":"string"}]}),json!({"$ref":"#"})] {
            assert!(JsonSchemaMapping::from_schema(&s).is_err());
        }
    }

    /// **The schema's `enum` is the entity's vocabulary** (30 November 2026): one truth of the vocabulary. A field
    /// whose `enum` (or its items' `enum`) is made of texts declares them as its `values`, so an ingestion checks them
    /// like any closed vocabulary; an `enum` of numbers declares none, a field without `enum` stays open.
    #[test]
    fn the_schema_enum_is_the_entity_vocabulary() {
        let schema = json!({"type":"object","properties":{
            "key":{"type":"string"},
            "fuel":{"anyOf":[{"type":"string","enum":["Diesel","Essence",null]},{"type":"null"}]},
            "options":{"type":"array","items":{"type":"string","enum":["GPS","Clim"]}},
            "doors":{"type":"integer","enum":[3,5]}
        }});
        let mapping = JsonSchemaMapping::from_schema(&schema).unwrap();
        let values = |k: &str| mapping.fields[k].values.clone();
        assert_eq!(values("fuel"), Some(vec!["Diesel".to_string(), "Essence".to_string()]), "the enum of a text, null aside");
        assert_eq!(values("options"), Some(vec!["GPS".to_string(), "Clim".to_string()]), "the enum of a list's items");
        assert_eq!((values("doors"), values("key")), (None, None), "no texts, no vocabulary; no enum, open");
        let mut cat = crate::catalog::Catalog::new(Box::new(crate::connection::MockConnection::new()), Box::new(crate::embedder::MockEmbedder::new(4)), crate::config::CatalogConfig { embedding_dim: 4, allow_mock_embedder: true, ..Default::default() });
        cat.initialize().unwrap();
        let mut fields = mapping.fields.clone();
        fields.get_mut("key").unwrap().is_content = true;
        let entity = crate::config::EntityConfig { fields, signals: crate::search::SearchSignals::NONE, hashsafe: Some(vec!["key".into()]), ..Default::default() };
        cat.register_entity("Car", entity).unwrap();
        let record = mapping.record(&json!({"key":"a","fuel":"Gazole","options":["GPS"],"doors":3})).unwrap();
        let outside = cat.values_outside_vocabulary("Car", &[record]).unwrap();
        assert_eq!(outside.iter().map(|o| (o.field.as_str(), o.value.as_str())).collect::<Vec<_>>(), [("fuel", "Gazole")]);
    }

    /// **A mixed field is filtered as a text, never by order** (1 December 2026): a field declared `kind: "mixed"` — a
    /// heterogeneous column kept as written — is a text; asking it « less than 15 000 » is refused before the base,
    /// naming it, for its values are not numbers.
    #[test]
    fn a_mixed_field_is_never_filtered_by_order() {
        let fields: HashMap<String, SimpleFieldDef> = serde_json::from_value(json!({
            "price": {"type": "string", "kind": "mixed"}, "doors": {"type": "int64"}
        })).unwrap_or_else(|e| panic!("a field says it is mixed: {e}"));
        let f = |v| serde_json::from_value::<crate::filter::FilterCondition>(v).unwrap();
        let e = check_field_names(&f(json!({"field": {"key": "price", "value": [{"op": "lt", "value": 15000}]}})), &fields).expect_err("an order on a mixed field");
        assert!(e.contains("price") && e.contains("mixed"), "{e}");
        check_field_names(&f(json!({"field": {"key": "price", "value": [{"op": "contains", "value": "demande"}]}})), &fields).unwrap_or_else(|e| panic!("a text operator passes: {e}"));
        check_field_names(&f(json!({"field": {"key": "doors", "value": [{"op": "lt", "value": 4}]}})), &fields).unwrap_or_else(|e| panic!("an order on a number passes: {e}"));
    }

    /// **A range is advertised and filtered by overlap** (the catalogue's brick 8a, 30 November 2026). A price
    /// written `10-15` is stored as an object of two bounds, `min` and `max`; the question « between 12 and 22 »
    /// keeps every range that meets it, an absent bound leaves that side open, the bounds are inclusive. The
    /// agent is told the field and its operator: an object was cut into `price.min` and `price.max`, which no
    /// filter description shows. An overlap on a field that is not a range is refused before the base.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_range_field_is_advertised_and_filtered_by_overlap() {
        let schema = json!({"type":"object","properties":{
            "key":{"type":"string"},
            "price":{"type":"object","properties":{"min":{"type":"number"},"max":{"type":"number"}}},
            "doors":{"type":"integer"}
        }});
        let mut mapping = JsonSchemaMapping::from_schema(&schema).unwrap();
        let d = filter_description(&mapping.filter_fields);
        assert!(d.contains("(overlaps") && d.contains(": price"), "the range is advertised with its operator: {d}");
        mapping.fields.get_mut("key").unwrap().is_content = true;
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::config::CatalogConfig { name: Some("ranges".into()), embedding_dim: 4, ..Default::default() };
        let mut cat = crate::catalog::Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        cat.initialize().unwrap();
        let entity = crate::config::EntityConfig { fields: mapping.fields.clone(), signals: crate::search::SearchSignals::NONE, hashsafe: Some(vec!["key".into()]), ..Default::default() };
        cat.register_entity("Offer", entity).unwrap();
        // `d` is « from 40 »: its high bound is absent, the range is open above.
        let rows: Vec<_> = [("a", json!(10.0), json!(15.0)), ("b", json!(20.0), json!(30.0)), ("c", json!(5.0), json!(8.0)), ("d", json!(40.0), Value::Null)]
            .iter()
            .map(|(k, lo, hi)| mapping.record(&json!({"key": k, "price": {"min": lo, "max": hi}, "doors": 3})).unwrap())
            .collect();
        let res = cat.ingest_entities("Offer", rows).unwrap();
        assert_eq!(res.failed, 0, "{:?}", res.warnings);
        let relations = HashMap::new();
        let keys = |filter: Value| -> Vec<String> {
            let c: crate::filter::FilterCondition = serde_json::from_value(filter.clone()).unwrap_or_else(|e| panic!("{filter}: {e}"));
            validate_structured_filter(&c, &mapping.fields).unwrap_or_else(|e| panic!("{filter}: {e}"));
            let parsed = crate::filter::FilterParser::new(&relations, &crate::dialect::Rag3dbDialect).parse_condition(&c, "Offer", "n").unwrap();
            let cypher = format!("MATCH (n:Offer) WHERE {} RETURN n.key ORDER BY n.key", parsed.combine_where());
            let r = cat.conn().execute_with_params(&cypher, &parsed.params).unwrap_or_else(|e| panic!("{cypher}: {e}"));
            r.rows.iter().map(|row| match &row[0] { CypherValue::String(s) => s.clone(), v => panic!("{v:?}") }).collect()
        };
        let overlaps = |bounds: Value| json!({"field":{"key":"price","value":[{"op":"overlaps","value":bounds}]}});
        assert_eq!(keys(overlaps(json!({"min": 12, "max": 22}))), ["a", "b"]);
        assert_eq!(keys(overlaps(json!({"min": 25}))), ["b", "d"], "an open upper bound, asked and stored");
        assert_eq!(keys(overlaps(json!({"max": 9}))), ["c"], "an open lower bound");
        assert_eq!(keys(overlaps(json!({"min": 15, "max": 15}))), ["a"], "the bounds are inclusive");
        let on_doors: crate::filter::FilterCondition =
            serde_json::from_value(json!({"path":{"path":["doors"],"value":[{"op":"overlaps","value":{"min":1}}]}})).expect("overlaps is read");
        let e = validate_structured_filter(&on_doors, &mapping.fields).expect_err("an overlap on a number is refused");
        assert!(e.contains("overlaps") && e.contains("min") && e.contains("max"), "{e}");
    }

    /// **A date with its precision is a range** (the catalogue's brick 8b, 30 November 2026). `parse_date` gives the
    /// date as written, its precision, and its first and last day, `min` and `max`: the object is advertised as one
    /// field with `overlaps`, and « in March 2024 » keeps the year 2024, the month of March 2024 and its days, not
    /// November 2023. Its other fields do not make it less a range.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn a_date_with_its_precision_is_filtered_by_overlap() {
        let text = json!({"type":"string"});
        let schema = json!({"type":"object","properties":{
            "key":{"type":"string"},
            "registered":{"type":"object","properties":{"iso":text,"precision":text,"min":text,"max":text}}
        }});
        let mut mapping = JsonSchemaMapping::from_schema(&schema).unwrap();
        let d = filter_description(&mapping.filter_fields);
        assert!(d.contains("(overlaps") && d.contains(": registered"), "the date is advertised as a range: {d}");
        mapping.fields.get_mut("key").unwrap().is_content = true;
        let conn = crate::Rag3dbConnection::in_memory().expect("in-memory base");
        let config = crate::config::CatalogConfig { name: Some("dates".into()), embedding_dim: 4, ..Default::default() };
        let mut cat = crate::catalog::Catalog::new(Box::new(conn), Box::new(crate::embedder::AbsentEmbedder::new("absent", 4)), config);
        cat.initialize().unwrap();
        let entity = crate::config::EntityConfig { fields: mapping.fields.clone(), signals: crate::search::SearchSignals::NONE, hashsafe: Some(vec!["key".into()]), ..Default::default() };
        cat.register_entity("Car", entity).unwrap();
        let rows: Vec<_> = [("year", "2024", "year", "2024-01-01", "2024-12-31"), ("month", "2024-03", "month", "2024-03-01", "2024-03-31"), ("day", "2024-03-12", "day", "2024-03-12", "2024-03-12"), ("before", "2023-11", "month", "2023-11-01", "2023-11-30")]
            .iter()
            .map(|(k, iso, precision, lo, hi)| mapping.record(&json!({"key": k, "registered": {"iso": iso, "precision": precision, "min": lo, "max": hi}})).unwrap())
            .collect();
        let res = cat.ingest_entities("Car", rows).unwrap();
        assert_eq!(res.failed, 0, "{:?}", res.warnings);
        let relations = HashMap::new();
        let keys = |bounds: Value| -> Vec<String> {
            let c: crate::filter::FilterCondition = serde_json::from_value(json!({"field":{"key":"registered","value":[{"op":"overlaps","value":bounds}]}})).unwrap();
            let parsed = crate::filter::FilterParser::new(&relations, &crate::dialect::Rag3dbDialect).parse_condition(&c, "Car", "n").unwrap();
            let cypher = format!("MATCH (n:Car) WHERE {} RETURN n.key ORDER BY n.key", parsed.combine_where());
            let r = cat.conn().execute_with_params(&cypher, &parsed.params).unwrap_or_else(|e| panic!("{cypher}: {e}"));
            r.rows.iter().map(|row| match &row[0] { CypherValue::String(s) => s.clone(), v => panic!("{v:?}") }).collect()
        };
        assert_eq!(keys(json!({"min":"2024-03-01","max":"2024-03-31"})), ["day", "month", "year"]);
        // Asked bounds with an hour or a zone are brought to their day (30 November 2026): « 2024-03-12 » is not
        // after « 2024-03-12T10:00 » as a text, and the day of the 12th was lost.
        assert_eq!(keys(json!({"min":"2024-03-12T10:00","max":"2024-03-12T18:00:00+02:00"})), ["day", "month", "year"], "an asked hour keeps the day");
    }
}

/// Validate the explicit structured branches against the declared payload types.
/// Legacy Field joins keep their existing semantics; inside Nested, Field is local.
pub fn validate_structured_filter(condition: &crate::filter::FilterCondition, fields: &HashMap<String, SimpleFieldDef>) -> Result<(), String> {
    let root = FieldType::Struct(fields.iter().map(|(k,v)| (k.clone(),v.field_type.clone())).collect());
    validate_condition(condition, &root, false, 0)
}

/// **Un champ inconnu est refusé avant la base**, avec les champs qui existent.
/// Il descendait jusqu'au moteur de requêtes : « Binder exception: Cannot find
/// property card_types for p » — vrai, et inutilisable par un agent, qui
/// réessayait le même champ (27 septembre 2026). Les jointures (`a.b`) et les
/// colonnes internes (`_…`) gardent leur sens ; les `nested` sont vérifiés
/// plus bas, dans leur portée.
/// À n'appeler que là où `fields` fait foi : une entité **dérivée** (une base
/// de connaissances traduite) filtre aussi sur les champs de ses sources.
pub fn check_field_names(c: &crate::filter::FilterCondition, fields: &HashMap<String, SimpleFieldDef>) -> Result<(), String> {
    use crate::filter::FilterCondition as C;
    match c {
        C::Field { key, .. } if !key.contains('.') && !key.starts_with('_') && !fields.contains_key(key) => {
            let mut known: Vec<&str> = fields.keys().map(String::as_str).filter(|k| !k.starts_with('_')).collect();
            known.sort_unstable();
            Err(format!("champ inconnu « {key} » pour cette entité ; champs filtrables : {}", known.join(", ")))
        }
        // **A mixed field is filtered as a text, never by order** (1 December 2026): its values are not numbers.
        C::Field { key, value: crate::filter::FilterValue::Ops(ops) }
            if fields.get(key).is_some_and(|f| f.kind == Some(crate::config::FieldKind::Mixed))
                && ops.iter().any(|o| {
                    use crate::filter::FilterOp as O;
                    matches!(o, O::Lt(_) | O::Lte(_) | O::Gt(_) | O::Gte(_) | O::Between(..) | O::Overlaps { .. })
                }) =>
        {
            Err(format!("the field « {key} » is mixed (a heterogeneous column kept as written): filter it as a text — contains, eq, in — never by order"))
        }
        C::Must(cs) | C::Should(cs) | C::MustNot(cs) => cs.iter().try_for_each(|c| check_field_names(c, fields)),
        _ => Ok(()),
    }
}
fn validate_condition(c: &crate::filter::FilterCondition, root: &FieldType, nested: bool, depth: usize) -> Result<(), String> {
    use crate::filter::FilterCondition as C;
    if depth > 32 { return Err("filter nesting exceeds 32".into()); }
    fn at<'a>(mut ty: &'a FieldType, path: &[String]) -> Result<&'a FieldType,String> {
        if path.is_empty() { return Err("empty filter path".into()); }
        for part in path {
            crate::schema::validate_identifier(part, "filter path").map_err(|e|e.to_string())?;
            let fields = match ty {
                FieldType::Money => FieldType::money_fields(),
                FieldType::Struct(fields) => fields,
                _ => return Err(format!("{part}: object expected; enter arrays with nested")),
            };
            ty = fields.get(part).ok_or_else(||format!("unknown filter path component {part}"))?;
        }
        Ok(ty)
    }
    match c {
        C::Path {path,value} => validate_filter_value(at(root,path)?,value),
        C::Nested {path,condition} => {
            let FieldType::List(item) = at(root,path)? else { return Err("nested requires an array".into()); };
            if !matches!(item.as_ref(), FieldType::Struct(_)) { return Err("nested requires object elements".into()); }
            validate_condition(condition,item,true,depth+1)
        }
        C::Field {key,value} if nested => validate_filter_value(at(root,std::slice::from_ref(key))?,value),
        C::Field {..} => Ok(()),
        C::Must(cs) | C::Should(cs) | C::MustNot(cs) => cs.iter().try_for_each(|c| validate_condition(c,root,nested,depth+1)),
    }
}
fn validate_filter_value(ty: &FieldType, value: &crate::filter::FilterValue) -> Result<(), String> {
    if matches!(ty,FieldType::Secret) { return Err("Secret value filters are unsupported".into()); }
    use crate::filter::{FilterOp as O, FilterValue as V};
    let check = |t: &FieldType, v: &CypherValue| normalize(t,&serde_json::to_value(v).map_err(|e|e.to_string())?).map(|_|());
    match value {
        V::Direct(v) => check(ty,v),
        V::List(vs) => vs.iter().try_for_each(|v|check(ty,v)),
        V::Ops(ops) => {
            if ops.is_empty() { return Err("empty filter predicate".into()); }
            for op in ops {
                match op {
                    O::HasAny(vs) | O::HasAll(vs) | O::HasNone(vs) => {
                        let FieldType::List(item) = ty else { return Err("list operator on non-array".into()); };
                        vs.iter().try_for_each(|v|check(item,v))?;
                    }
                    O::Gt(v) | O::Gte(v) | O::Lt(v) | O::Lte(v) => {
                        if !matches!(ty,FieldType::Int64|FieldType::Integer|FieldType::Double|FieldType::Number|FieldType::String|FieldType::Timestamp) { return Err("ordered scalar expected".into()); }
                        check(ty,v)?;
                    }
                    O::Eq(v) | O::Neq(v) => check(ty,v)?,
                    O::In(vs) | O::NotIn(vs) => vs.iter().try_for_each(|v|check(ty,v))?,
                    O::Between(a,b) => { check(ty,a)?; check(ty,b)?; }
                    O::Overlaps { min, max } => {
                        let Some(bound) = range_bound(ty) else {
                            return Err("overlaps needs a range: an object with two bounds, min and max, of one ordered type".into());
                        };
                        min.iter().chain(max).try_for_each(|v| check(bound,v))?;
                    }
                    O::Contains(_) | O::ContainsFold(_) | O::WithinEdits { .. } | O::StartsWith(_) if !matches!(ty,FieldType::String|FieldType::Text) => return Err("text operator on non-text".into()),
                    O::ValuesCount {..} | O::IsEmpty | O::IsNotEmpty if !matches!(ty,FieldType::List(_) | FieldType::String | FieldType::Text) => return Err("size operator on scalar".into()),
                    _ => (),
                }
            }
            Ok(())
        }
    }
}
