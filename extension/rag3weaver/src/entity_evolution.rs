//! **An entity evolves without loss** (the catalogue's brick 7b, 1 December 2026; Lucie's rule): adding a field or
//! widening a vocabulary passes; removing, renaming or retyping a field that has records, narrowing a vocabulary its
//! records may use, or changing an identity that has records is refused, with its reason. An entity without records
//! may change in any way.

use crate::config::EntityConfig;

/// What changes from `old` to `new`, said one line each, when it passes; the refusal and its reasons otherwise.
/// `records` is how many records the entity holds.
pub fn check_evolution(entity: &str, old: &EntityConfig, new: &EntityConfig, records: u64) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    let mut losses = Vec::new();
    for (name, before) in &old.fields {
        let Some(after) = new.fields.get(name) else {
            losses.push(format!("the field « {name} » is removed (a renaming removes it too)"));
            continue;
        };
        if after.field_type != before.field_type {
            losses.push(format!("the field « {name} » changes type, {:?} → {:?}", before.field_type, after.field_type));
        }
        if before.money_spec()? != after.money_spec()? {
            losses.push(format!("the field « {name} » changes its monetary currency or scale; conversion must be explicit"));
        }
        match (&before.values, &after.values) {
            (Some(was), Some(is)) => {
                let lost: Vec<&str> = was.iter().filter(|v| !is.contains(v)).map(String::as_str).collect();
                if !lost.is_empty() {
                    losses.push(format!("the vocabulary of « {name} » loses {}", lost.join(", ")));
                }
                let gained: Vec<&str> = is.iter().filter(|v| !was.contains(v)).map(String::as_str).collect();
                if !gained.is_empty() {
                    said.push(format!("the vocabulary of « {name} » widens with {}", gained.join(", ")));
                }
            }
            (Some(_), None) => said.push(format!("the vocabulary of « {name} » opens")),
            (None, Some(_)) => losses.push(format!("the vocabulary of « {name} » closes, which values written may not be in")),
            (None, None) => {}
        }
    }
    let mut added: Vec<&String> = new.fields.keys().filter(|n| !old.fields.contains_key(*n)).collect();
    added.sort();
    for name in added {
        said.push(format!("the field « {name} » is added ({:?})", new.fields[name].field_type));
    }
    if old.hashsafe != new.hashsafe {
        losses.push(format!("the identity changes, {:?} → {:?}: every record would get another", old.hashsafe, new.hashsafe));
    }
    if losses.is_empty() {
        return Ok(said);
    }
    if records == 0 {
        said.extend(losses.into_iter().map(|l| format!("{l} — no records, it passes")));
        return Ok(said);
    }
    Err(format!(
        "the entity « {entity} » has {records} records, and an evolution keeps what is written: {} — add a field or widen a vocabulary instead, or empty the entity first",
        losses.join("; ")
    ))
}

/// **A relation evolves without loss** (brick 7d, 1 December 2026): adding a relation or a property passes; changing
/// the ends, the cardinality or the matching key of a relation that has links, or removing one of its properties, is
/// refused with the count of its links. `links` is how many links the relation holds.
pub fn check_relation_evolution(relation: &str, old: &crate::backend::BackendRelation, new: &crate::backend::BackendRelation, links: u64) -> Result<Vec<String>, String> {
    let mut said = Vec::new();
    let mut losses = Vec::new();
    if old.def.from != new.def.from || old.def.to != new.def.to {
        losses.push(format!("its ends change, from {} to {} → from {} to {}", old.def.from, old.def.to, new.def.from, new.def.to));
    }
    if old.cardinality != new.cardinality {
        losses.push(format!("its cardinality changes, {:?} → {:?}", old.cardinality, new.cardinality));
    }
    if old.matching != new.matching {
        losses.push(format!("its match changes, {:?} → {:?}", old.matching, new.matching));
    }
    let props = |r: &crate::backend::BackendRelation| -> std::collections::BTreeSet<String> { r.def.properties.as_ref().map(|p| p.keys().cloned().collect()).unwrap_or_default() };
    let (was, is) = (props(old), props(new));
    for name in was.intersection(&is) {
        let before = &old.def.properties.as_ref().unwrap()[name];
        let after = &new.def.properties.as_ref().unwrap()[name];
        if before.money_spec()? != after.money_spec()? {
            losses.push(format!("its property « {name} » changes its monetary currency or scale; conversion must be explicit"));
        }
    }
    for p in was.difference(&is) {
        losses.push(format!("its property « {p} » is removed"));
    }
    for p in is.difference(&was) {
        said.push(format!("the property « {p} » is added"));
    }
    if losses.is_empty() {
        return Ok(said);
    }
    if links == 0 {
        said.extend(losses.into_iter().map(|l| format!("{l} — no links, it passes")));
        return Ok(said);
    }
    Err(format!(
        "the relation « {relation} » has {links} links, and an evolution keeps what is written: {} — add a property or a relation instead, or empty it first",
        losses.join("; ")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{FieldType, SimpleFieldDef};

    fn entity(fields: &[(&str, FieldType, Option<&[&str]>)], identity: &[&str]) -> EntityConfig {
        EntityConfig {
            fields: fields
                .iter()
                .map(|(n, t, v)| (n.to_string(), SimpleFieldDef { field_type: t.clone(), values: v.map(|v| v.iter().map(|s| s.to_string()).collect()), ..Default::default() }))
                .collect(),
            hashsafe: Some(identity.iter().map(|s| s.to_string()).collect()),
            ..Default::default()
        }
    }

    /// **An entity evolves without loss**: with records, a field added and a vocabulary widened pass and are said;
    /// a field removed (or renamed), retyped, a vocabulary narrowed and an identity changed are refused, each with its
    /// reason and the records' count; without records, everything passes.
    #[test]
    fn an_entity_evolves_without_loss() {
        let fuel: &[&str] = &["Diesel", "Essence"];
        let old = entity(&[("key", FieldType::String, None), ("price", FieldType::Double, None), ("fuel", FieldType::String, Some(fuel))], &["key"]);
        let wider: &[&str] = &["Diesel", "Essence", "Électrique"];
        let grown = entity(&[("key", FieldType::String, None), ("price", FieldType::Double, None), ("fuel", FieldType::String, Some(wider)), ("doors", FieldType::Int64, None)], &["key"]);
        let said = check_evolution("Car", &old, &grown, 12).unwrap_or_else(|e| panic!("adding and widening pass: {e}"));
        assert!(said.iter().any(|l| l.contains("doors")) && said.iter().any(|l| l.contains("Électrique")), "{said:?}");

        let removed = entity(&[("key", FieldType::String, None), ("fuel", FieldType::String, Some(fuel))], &["key"]);
        let e = check_evolution("Car", &old, &removed, 12).expect_err("a field removed");
        assert!(e.contains("price") && e.contains("12"), "{e}");
        let renamed = entity(&[("key", FieldType::String, None), ("prix", FieldType::Double, None), ("fuel", FieldType::String, Some(fuel))], &["key"]);
        assert!(check_evolution("Car", &old, &renamed, 12).expect_err("a field renamed").contains("price"));
        let retyped = entity(&[("key", FieldType::String, None), ("price", FieldType::String, None), ("fuel", FieldType::String, Some(fuel))], &["key"]);
        assert!(check_evolution("Car", &old, &retyped, 12).expect_err("a field retyped").contains("price"));
        let narrow: &[&str] = &["Diesel"];
        let narrowed = entity(&[("key", FieldType::String, None), ("price", FieldType::Double, None), ("fuel", FieldType::String, Some(narrow))], &["key"]);
        assert!(check_evolution("Car", &old, &narrowed, 12).expect_err("a vocabulary narrowed").contains("Essence"));
        let identity = entity(&[("key", FieldType::String, None), ("price", FieldType::Double, None), ("fuel", FieldType::String, Some(fuel))], &["key", "price"]);
        assert!(check_evolution("Car", &old, &identity, 12).expect_err("an identity changed").contains("identity"));

        for any in [&removed, &renamed, &retyped, &narrowed, &identity] {
            check_evolution("Car", &old, any, 0).unwrap_or_else(|e| panic!("without records, everything passes: {e}"));
        }
    }

    /// **A relation evolves without loss**: a property added passes and is said; its ends, its cardinality, its
    /// matching key changed, or a property removed, are refused with the links' count; without links, all passes.
    #[test]
    fn a_relation_evolves_without_loss() {
        let rel = |v: serde_json::Value| -> crate::backend::BackendRelation { serde_json::from_value(v).unwrap() };
        let base = serde_json::json!({"from": "Vehicle", "to": "Model", "cardinality": "many-to-one", "match": {"from": "model", "to": "name"},
            "properties": {"since": {"type": "string"}}});
        let old = rel(base.clone());
        let mut grown = base.clone();
        grown["properties"]["source"] = serde_json::json!({"type": "string"});
        let said = check_relation_evolution("of_model", &old, &rel(grown), 40).unwrap_or_else(|e| panic!("a property added passes: {e}"));
        assert!(said.iter().any(|l| l.contains("source")), "{said:?}");
        for (what, change) in [
            ("to", serde_json::json!({"to": "Brand"})),
            ("cardinality", serde_json::json!({"cardinality": "many-to-many"})),
            ("match", serde_json::json!({"match": {"from": "model_code", "to": "code"}})),
            ("since", serde_json::json!({"properties": {}})),
        ] {
            let mut changed = base.clone();
            for (k, v) in change.as_object().unwrap() {
                changed[k] = v.clone();
            }
            let e = check_relation_evolution("of_model", &old, &rel(changed.clone()), 40).expect_err(what);
            assert!(e.contains(what) && e.contains("40"), "{what}: {e}");
            check_relation_evolution("of_model", &old, &rel(changed), 0).unwrap_or_else(|e| panic!("{what} without links passes: {e}"));
        }
    }
}
