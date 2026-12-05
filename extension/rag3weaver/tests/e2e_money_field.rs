//! Money must remain exact across the declared type and native storage.
#![cfg(feature = "rag3db-native")]
use rag3weaver::{config::SimpleFieldDef, connection::{CypherValue, DbConnection, QueryParam}, Rag3dbConnection};
use serde_json::json;

#[test]
fn money_declarations_keep_their_currency_and_scale_and_refuse_invalid_ones() {
    use rag3weaver::config::EntityConfig;
    let make = |price| serde_json::from_value::<EntityConfig>(json!({"fields":{"key":{"type":"string","is_content":true},"price":price},"signals":[]}));
    let valid = make(json!({"type":"money","currency":"EUR","scale":6})).unwrap();
    valid.validate().unwrap();
    let encoded = serde_json::to_value(&valid).unwrap();
    assert_eq!(encoded["fields"]["price"]["currency"], "EUR");
    assert_eq!(encoded["fields"]["price"]["scale"], 6);
    for bad in [json!({"type":"money"}), json!({"type":"money","currency":"ZZZ"}),
        json!({"type":"money","currency":"EUR","scale":10}),
        json!({"type":"string","currency":"EUR"})] {
        let accepted = make(bad.clone()).and_then(|v| v.validate().map_err(serde::de::Error::custom));
        assert!(accepted.is_err(), "invalid declaration accepted: {bad}");
    }
}

#[test]
fn money_values_refuse_float_minor_missing_parts_and_value_scale() {
    let ty = serde_json::from_value(json!("money")).unwrap();
    for bad in [json!({"minor":1.5,"currency":"EUR"}), json!({"minor":1}),
        json!({"currency":"EUR"}), json!({"minor":1,"currency":"eur"}),
        json!({"minor":1,"currency":"EUR","scale":2}), json!("1.00 EUR")] {
        assert!(rag3weaver_ir::normalize(&ty, &bad).is_err(), "invalid money accepted: {bad}");
    }
}

#[test]
fn money_field_defaults_follow_iso_and_never_rescale_values() {
    for (currency, scale) in [("EUR",2),("JPY",0),("KWD",3)] {
        let field: SimpleFieldDef = serde_json::from_value(json!({"type":"money","currency":currency})).unwrap();
        assert_eq!(field.money_spec().unwrap().unwrap().scale, scale);
        let value = json!({"minor":i64::MIN,"currency":currency});
        assert_eq!(serde_json::to_value(field.normalize(&value).unwrap()).unwrap(), value);
        assert_eq!(field.normalize(&serde_json::Value::Null).unwrap(), CypherValue::Null);
    }
    let field: SimpleFieldDef = serde_json::from_value(json!({"type":"money","currency":"EUR","scale":6})).unwrap();
    assert_eq!(field.money_spec().unwrap().unwrap().scale, 6);
    assert!(field.normalize(&json!({"minor":1,"currency":"USD"})).is_err());
    assert_eq!(rag3weaver::schema::kuzu_default_value(&field.field_type), "NULL");
}

#[test]
fn json_schema_money_preserves_declaration_and_checks_records() {
    use rag3weaver::json_schema::JsonSchemaMapping;
    let mapping = JsonSchemaMapping::from_schema(&json!({"type":"object","properties":{
        "price":{"type":"object","format":"money","currency":"EUR","scale":6}
    }})).unwrap();
    assert_eq!(mapping.fields["price"].field_type, rag3weaver::config::FieldType::Money);
    assert_eq!(mapping.fields["price"].money_spec().unwrap().unwrap().scale, 6);
    assert!(mapping.record(&json!({"price":{"minor":1,"currency":"USD"}})).is_err());
    let value = json!({"price":{"minor":9_007_199_254_740_993_i64,"currency":"EUR"}});
    assert_eq!(serde_json::to_value(mapping.record(&value).unwrap()).unwrap(), value);
    for declaration in [json!({"type":"object","format":"money"}),
        json!({"type":"object","format":"money","currency":"EUR","scale":10}),
        json!({"type":"object","format":"money","currency":"EUR","scale":1.5})] {
        assert!(JsonSchemaMapping::from_schema(&json!({"type":"object","properties":{"price":declaration}})).is_err());
    }
}

#[test]
fn a_catalog_money_field_roundtrips_and_refuses_implicit_conversion() {
    use rag3weaver::{catalog::Catalog, config::{CatalogConfig, EntityConfig}, embedder::HashEmbedder};
    let mut cat = Catalog::new(Box::new(Rag3dbConnection::in_memory().unwrap()), Box::new(HashEmbedder::new(16)),
        CatalogConfig { embedding_dim:16, allow_mock_embedder:true, ..Default::default() });
    cat.initialize().unwrap();
    let declaration = json!({"fields":{"key":{"type":"string","is_content":true},"price":{"type":"money","currency":"EUR","scale":6}},
        "signals":[],"hashsafe":["key"]});
    let config: EntityConfig = serde_json::from_value(declaration.clone()).unwrap();
    cat.register_entity("Invoice", config.clone()).unwrap();
    let record = json!({"key":"exact","price":{"minor":9_007_199_254_740_993_i64,"currency":"EUR"}});
    let row = serde_json::from_value(record.clone()).unwrap();
    let uuid = cat.entity_uuid("Invoice", &row).unwrap();
    let result = cat.ingest_entities("Invoice", vec![row]).unwrap();
    assert_eq!(result.failed, 0, "{:?}", result.warnings);
    assert_eq!(serde_json::to_value(&cat.get("Invoice", &uuid).unwrap().unwrap()["price"]).unwrap(), record["price"]);
    let bad = serde_json::from_value(json!({"key":"wrong","price":{"minor":1,"currency":"USD"}})).unwrap();
    assert!(cat.ingest_entities("Invoice", vec![bad]).is_err());
    assert_eq!(cat.count("Invoice").unwrap(), 1);
    let bad = serde_json::from_value(json!({"price":{"minor":2,"currency":"USD"}})).unwrap();
    assert!(cat.update("Invoice", &uuid, bad).is_err());
    for change in [json!({"type":"money","currency":"EUR","scale":2}), json!({"type":"money","currency":"USD","scale":6})] {
        let mut next = declaration.clone(); next["fields"]["price"] = change;
        let next: EntityConfig = serde_json::from_value(next).unwrap();
        assert!(rag3weaver::entity_evolution::check_evolution("Invoice", &config, &next, 1).is_err());
        assert!(cat.register_entity("Invoice", next).is_err());
    }
    assert_eq!(serde_json::to_value(&cat.get("Invoice", &uuid).unwrap().unwrap()["price"]).unwrap(), record["price"]);
    let fee = || serde_json::from_value(json!({"type":"money","currency":"EUR","scale":6})).unwrap();
    cat.register_relation_with("FEE", "Invoice", "Invoice", std::collections::HashMap::from([("amount".into(),fee())])).unwrap();
    let props = |currency| serde_json::from_value(json!({"amount":{"minor":7,"currency":currency}})).unwrap();
    cat.link("FEE", uuid.clone(), uuid.clone(), props("EUR")).unwrap();
    assert!(cat.link("FEE", uuid.clone(), uuid.clone(), props("USD")).is_err());
    assert_eq!(cat.count_links("FEE").unwrap(), 1);
    let changed = serde_json::from_value(json!({"type":"money","currency":"EUR","scale":2})).unwrap();
    assert!(cat.register_relation_with("FEE", "Invoice", "Invoice", std::collections::HashMap::from([("amount".into(),changed)])).is_err());
    let row = serde_json::from_value(json!({"key":"missing-price"})).unwrap();
    let uuid = cat.entity_uuid("Invoice", &row).unwrap();
    let result = cat.ingest_entities("Invoice", vec![row]).unwrap();
    assert_eq!(result.failed, 0, "{:?}", result.warnings);
    assert_eq!(cat.get("Invoice", &uuid).unwrap().unwrap()["price"], CypherValue::Null);
}

#[test]
fn a_money_field_roundtrips_exact_minor_units_and_sums_by_currency() {
    let field: SimpleFieldDef = serde_json::from_value(json!({"type":"money","currency":"EUR"}))
        .expect("a money field declares its currency");
    let ty = rag3weaver::schema::field_type_to_kuzu(&field.field_type);
    assert_eq!(ty, "STRUCT(`currency` STRING, `minor` INT64)");
    let conn = Rag3dbConnection::in_memory().unwrap();
    conn.execute(&format!("CREATE NODE TABLE Price(id INT64, amount {ty}, PRIMARY KEY(id))")).unwrap();
    // The physical type is shared across currencies; the catalogue witness above
    // checks the field's single-currency policy. A float detour loses a cent above 2^53.
    for (id, minor, currency) in [(0,9_007_199_254_740_993_i64,"EUR"),(1,7,"EUR"),(2,23,"USD")] {
        let value = rag3weaver_ir::normalize(&field.field_type, &json!({"minor":minor,"currency":currency})).unwrap();
        conn.execute_with_params("CREATE (:Price {id: $id, amount: $amount})", &[
            QueryParam::new("id", id as i64), QueryParam::new("amount", value.clone())
        ]).unwrap();
        let got = conn.execute(&format!("MATCH (p:Price) WHERE p.id = {id} RETURN p.amount")).unwrap();
        assert_eq!(got.rows, vec![vec![value]]);
    }
    let sums = conn.execute("MATCH (p:Price) RETURN p.amount.currency, sum(p.amount.minor) ORDER BY p.amount.currency").unwrap();
    assert_eq!(sums.rows, vec![
        vec![CypherValue::String("EUR".into()), CypherValue::Int(9_007_199_254_741_000)],
        vec![CypherValue::String("USD".into()), CypherValue::Int(23)]
    ]);
}
