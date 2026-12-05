//! E2E: a field converted into another by a declared converter (5 December 2026, c7 and embarquement): a number or a
//! JSON amount into exact money, all or nothing, the first fault named with its key, a dry run that counts, an unknown
//! converter refused, and the conversion undone by the undo of its updates.
//!
//! Run with: ./run_e2e.sh --test e2e_convert_field

#![cfg(feature = "rag3db-native")]

use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use rag3weaver::config::FieldType;
use rag3weaver::connection::CypherValue as V;
use rag3weaver::dataflow::record_nodes::UpdateRecordNode;
use rag3weaver::dataflow::{CheckpointStore, CypherCheckpointStore, Node};
use rag3weaver::disponibilite::RegimeEcriture;
use rag3weaver::embedder::MockEmbedder;
use rag3weaver::field_conversion::ConvertOptions;
use rag3weaver::money::Rounding;
use rag3weaver::search::SearchSignals;
use rag3weaver::{Catalog, CatalogConfig, EntityConfig, Rag3dbConnection, SimpleFieldDef};

#[allow(unused_imports)]
use crate::common;

fn field(t: FieldType) -> SimpleFieldDef {
    SimpleFieldDef { field_type: t, ..Default::default() }
}

fn money(currency: &str, scale: u8) -> SimpleFieldDef {
    SimpleFieldDef { field_type: FieldType::Money, currency: Some(currency.into()), scale: Some(scale), ..Default::default() }
}

/// An invoice whose amount was a number and whose budget was JSON, beside the money fields they convert into.
fn invoice_config() -> EntityConfig {
    let mut fields = HashMap::new();
    fields.insert("key".into(), field(FieldType::String));
    fields.insert("label".into(), SimpleFieldDef { field_type: FieldType::Text, is_content: true, ..Default::default() });
    fields.insert("amount".into(), field(FieldType::Double));
    fields.insert("budget".into(), field(FieldType::Json));
    fields.insert("total".into(), money("EUR", 2));
    fields.insert("budget_money".into(), money("EUR", 6));
    EntityConfig { fields, hashsafe: Some(vec!["key".into()]), signals: SearchSignals::BM25, ..Default::default() }
}

fn setup() -> Catalog {
    let conn: Box<dyn rag3weaver::connection::DbConnection> = Box::new(Rag3dbConnection::in_memory().expect("in-memory DB"));
    conn.execute(&format!("LOAD EXTENSION '{}'", crate::common::vector_extension())).expect("vector");
    let config = CatalogConfig { name: Some("convert-test".into()), embedding_dim: 4, ..Default::default() };
    let mut cat = Catalog::new(conn, Box::new(MockEmbedder::new(4)), config);
    cat.initialize().unwrap();
    cat.register_entity("Invoice", invoice_config()).unwrap();
    cat.regime_d_ecriture(RegimeEcriture::ParLot);
    cat
}

fn invoice(key: &str, amount: V, budget: V) -> BTreeMap<String, V> {
    BTreeMap::from([
        ("key".to_string(), V::String(key.into())),
        ("label".to_string(), V::String(format!("facture {key}"))),
        ("amount".to_string(), amount),
        ("budget".to_string(), budget),
    ])
}

fn ingest(cat: &mut Catalog, rows: Vec<BTreeMap<String, V>>) {
    let n = rows.len();
    let r = cat.ingest_entities("Invoice", rows).unwrap();
    assert_eq!((r.processed, r.failed), (n, 0));
}

fn read(cat: &Catalog, key: &str, field: &str) -> V {
    let r = cat.conn().execute_with_params(
        &format!("MATCH (n:Invoice {{key: $k}}) RETURN n.{field}"),
        &[rag3weaver::connection::QueryParam::new("k", V::String(key.into()))],
    ).unwrap();
    assert!(!r.rows.is_empty(), "no invoice {key}");
    r.rows[0][0].clone()
}

fn eur(minor: i64) -> V {
    V::Map(BTreeMap::from([("currency".to_string(), V::String("EUR".into())), ("minor".to_string(), V::Int(minor))]))
}

/// **A number becomes exact money; a value that does not fall writes nothing**: 12.5 and 9.99 into cents, an empty
/// amount left empty, a dry run that only counts; then 9.999 is the first fault, named with its key, and no record is
/// written; with a named rounding it converts, and the records already converted are unchanged.
#[test]
#[ignore]
fn a_number_becomes_exact_money_and_a_value_that_does_not_fall_writes_nothing() {
    let mut cat = setup();
    ingest(&mut cat, vec![invoice("k1", V::Float(12.5), V::Null), invoice("k2", V::Float(9.99), V::Null),
                          invoice("k3", V::Null, V::Null), invoice("k4", V::Float(1000.0), V::Null)]);
    let dry = cat.convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions { dry_run: true, ..Default::default() }).unwrap();
    assert_eq!((dry.converted, dry.empty, dry.faults, dry.written), (3, 1, 0, false), "{dry:?}");
    assert_eq!(read(&cat, "k1", "total"), V::Null, "a dry run writes nothing");
    let r = cat.convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions::default()).unwrap();
    assert_eq!((r.converted, r.empty, r.written), (3, 1, true), "{r:?}");
    assert_eq!([read(&cat, "k1", "total"), read(&cat, "k2", "total"), read(&cat, "k3", "total"), read(&cat, "k4", "total")],
               [eur(1250), eur(999), V::Null, eur(100_000)]);
    ingest(&mut cat, vec![invoice("k5", V::Float(9.999), V::Null)]);
    let e = cat.convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions::default()).unwrap_err().to_string();
    assert!(e.contains("k5") && e.contains("9.999"), "the first fault, its key and its value: {e}");
    assert_eq!(read(&cat, "k5", "total"), V::Null, "nothing written");
    let dry = cat.convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions { dry_run: true, ..Default::default() }).unwrap();
    assert_eq!((dry.faults, dry.unchanged), (1, 3), "{dry:?}");
    assert!(dry.first_fault.as_deref().is_some_and(|f| f.contains("k5")), "{dry:?}");
    let r = cat.convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions { rounding: Some(Rounding::HalfEven), ..Default::default() }).unwrap();
    assert_eq!((r.converted, r.unchanged), (1, 3), "{r:?}");
    assert_eq!(read(&cat, "k5", "total"), eur(1000), "9.999 rounded half even to 10.00");
}

/// **A JSON amount becomes money**: `{minor, currency}` at the target's scale, `{minor, currency, scale}` brought to it
/// when it is exact; another currency is a fault named with its key, never converted.
#[test]
#[ignore]
fn a_json_amount_becomes_money_and_another_currency_is_refused() {
    let mut cat = setup();
    let j = |s: &str| V::String(s.into());
    ingest(&mut cat, vec![invoice("k1", V::Null, j(r#"{"minor": 1250000, "currency": "EUR", "scale": 6}"#)),
                          invoice("k2", V::Null, j(r#"{"minor": 5, "currency": "EUR"}"#)),
                          invoice("k3", V::Null, V::Null),
                          invoice("k5", V::Null, j(r#"{"minor": 1, "currency": "EUR", "scale": 2}"#))]);
    let r = cat.convert_field("Invoice", "budget", "budget_money", "money_from_json", &ConvertOptions::default()).unwrap();
    assert_eq!((r.converted, r.empty), (3, 1), "{r:?}");
    assert_eq!([read(&cat, "k1", "budget_money"), read(&cat, "k2", "budget_money"), read(&cat, "k5", "budget_money")],
               [eur(1_250_000), eur(5), eur(10_000)], "at scale 6; 0.01 EUR is 10 000 millionths");
    ingest(&mut cat, vec![invoice("k4", V::Null, j(r#"{"minor": 1, "currency": "USD"}"#))]);
    let e = cat.convert_field("Invoice", "budget", "budget_money", "money_from_json", &ConvertOptions::default()).unwrap_err().to_string();
    assert!(e.contains("k4") && e.contains("USD"), "{e}");
    assert_eq!(read(&cat, "k4", "budget_money"), V::Null);
}

/// An unknown converter, a source or a target of the wrong type, and an unknown field are refused, each named.
#[test]
#[ignore]
fn an_unknown_converter_or_unfit_fields_are_refused() {
    let mut cat = setup();
    for (from, to, converter, said) in [("amount", "total", "money_from_text", "money_from_number"),
                                        ("budget", "total", "money_from_number", "json"),
                                        ("amount", "label", "money_from_number", "money"),
                                        ("nope", "total", "money_from_number", "nope")] {
        let e = cat.convert_field("Invoice", from, to, converter, &ConvertOptions::default()).unwrap_err().to_string();
        assert!(e.contains(said), "{from} → {to} by {converter}: « {said} » said: {e}");
    }
}

/// **A conversion is undone like any update**: the undo of its updates gives the target back as it was.
#[test]
#[ignore]
fn a_conversion_is_undone_by_the_undo_of_its_updates() {
    let cat = Arc::new(Mutex::new(setup()));
    ingest(&mut cat.lock().unwrap(), vec![invoice("k1", V::Float(12.5), V::Null)]);
    cat.lock().unwrap().convert_field("Invoice", "amount", "total", "money_from_number", &ConvertOptions::default()).unwrap();
    assert_eq!(read(&cat.lock().unwrap(), "k1", "total"), eur(1250));
    let exec = {
        let c = cat.lock().unwrap();
        let r = c.conn().execute("MATCH (e:_DataflowExecution) WHERE e.status = 'completed' RETURN e._uuid ORDER BY e.created_at DESC LIMIT 1").unwrap();
        r.rows[0][0].as_str().unwrap().to_string()
    };
    let ctx = {
        let c = cat.lock().unwrap();
        let cp = CypherCheckpointStore::new(c.conn_arc()).load_execution(&exec).unwrap().unwrap();
        cp.nodes.get("updates").and_then(|n| n.undo_context.clone()).expect("the updates' undo context")
    };
    let mut node = UpdateRecordNode::new("updates");
    {
        let c = cat.lock().unwrap();
        node.bind_services(c.conn_arc(), c.dialect_arc());
        node.bind_fts(c.fts_handles().clone(), c.node_id_cache().clone(), c.entity_configs().clone());
    }
    node.undo(Box::new(ctx)).unwrap();
    assert_eq!(read(&cat.lock().unwrap(), "k1", "total"), V::Null, "the target as it was");
}
