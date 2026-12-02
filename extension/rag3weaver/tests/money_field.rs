//! Money must remain exact across the declared type and native storage.
#![cfg(feature = "rag3db-native")]
use rag3weaver::{config::SimpleFieldDef, connection::{CypherValue, DbConnection, QueryParam}, Rag3dbConnection};
use serde_json::json;

#[test]
fn a_money_field_roundtrips_exact_minor_units_and_sums_by_currency() {
    let field: SimpleFieldDef = serde_json::from_value(json!({"type":"money","currency":"EUR"}))
        .expect("a money field declares its currency");
    let ty = rag3weaver::schema::field_type_to_kuzu(&field.field_type);
    assert_eq!(ty, "STRUCT(`currency` STRING, `minor` INT64)");
    let conn = Rag3dbConnection::in_memory().unwrap();
    conn.execute(&format!("CREATE NODE TABLE Price(id INT64, amount {ty}, PRIMARY KEY(id))")).unwrap();
    // Above the exact integer range of IEEE double: a float detour loses a cent.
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
