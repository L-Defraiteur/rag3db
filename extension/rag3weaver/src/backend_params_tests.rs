//! Witnesses of the parameters of a base: a template declares them, a base gets their values at its birth (at the
//! opening, or in its manifest), a field refers to one by `{"param": …}`, and the values are frozen in the base.
use crate::backend::PreparedBackend;
use serde_json::{json, Map, Value};

/// One tenant template, as nect4r ships it: a required `currency`, an invoice whose total is money in it.
fn tenant(dir: &std::path::Path, extra: Value) -> std::path::PathBuf {
    std::fs::create_dir_all(dir.join("schemas")).unwrap();
    let mut manifest = json!({"version": 1, "name": "tenant", "database": "data/tenant.rag3db", "tools": {}, "embeddings": {"model": "bge-m3", "dimensions": 1024},
        "params": {"currency": {"type": "string", "required": true, "description": "the tenant's currency, chosen at its birth"}},
        "entities": {"Invoice": {"schema": "schemas/invoice.json", "config": {
            "fields": {"key": {"type": "string"}, "label": {"type": "string", "isContent": true},
                       "total": {"type": "money", "currency": {"param": "currency"}, "scale": 2}},
            "hashsafe": ["key"], "signals": ["bm25"]}}}});
    for (k, v) in extra.as_object().unwrap() {
        manifest[k] = v.clone();
    }
    std::fs::write(dir.join("schemas/invoice.json"), json!({"type": "object", "properties": {
        "key": {"type": "string"}, "label": {"type": "string"},
        "total": {"type": "object", "format": "money", "currency": {"param": "currency"}, "scale": 2}}}).to_string()).unwrap();
    let path = dir.join("backend.json");
    std::fs::write(&path, manifest.to_string()).unwrap();
    path
}

fn given(v: Value) -> Map<String, Value> {
    v.as_object().unwrap().clone()
}

fn currency_of(p: &PreparedBackend) -> Option<String> {
    p.manifest.entities["Invoice"].config.fields["total"].currency.clone()
}

/// **A base without its required parameter refuses to be born, naming it**; with it, the field's currency is it.
#[test]
fn a_base_without_its_required_parameter_refuses_to_be_born_naming_it() {
    let d = tempfile::tempdir().unwrap();
    let path = tenant(d.path(), json!({}));
    let e = PreparedBackend::load(&path).err().expect("no currency, no base");
    assert!(e.contains("currency") && e.contains("required"), "the parameter is named: {e}");
    let p = PreparedBackend::load_with_params(&path, &given(json!({"currency": "EUR"}))).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(currency_of(&p).as_deref(), Some("EUR"));
}

/// An unknown parameter, a value of another type, a field naming an undeclared one, and two different values for one
/// parameter (the manifest's and the opening's) are refused, each named; the manifest's values alone serve.
#[test]
fn a_parameter_unknown_mistyped_undeclared_or_given_twice_is_refused() {
    let d = tempfile::tempdir().unwrap();
    let path = tenant(d.path(), json!({}));
    for (values, said) in [(json!({"currency": "EUR", "language": "fr"}), "language"), (json!({"currency": 3}), "string")] {
        let e = PreparedBackend::load_with_params(&path, &given(values.clone())).err().unwrap_or_else(|| panic!("{values} is refused"));
        assert!(e.contains(said), "{values}: « {said} » said: {e}");
    }
    let d2 = tempfile::tempdir().unwrap();
    let path2 = tenant(d2.path(), json!({"param_values": {"currency": "USD"}}));
    assert_eq!(currency_of(&PreparedBackend::load(&path2).unwrap_or_else(|e| panic!("{e}"))).as_deref(), Some("USD"), "the manifest's value");
    let e = PreparedBackend::load_with_params(&path2, &given(json!({"currency": "EUR"}))).err().expect("two values");
    assert!(e.contains("USD") && e.contains("EUR"), "both values said: {e}");
    let d3 = tempfile::tempdir().unwrap();
    let path3 = tenant(d3.path(), json!({}));
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&path3).unwrap()).unwrap();
    m["entities"]["Invoice"]["config"]["fields"]["total"]["currency"] = json!({"param": "unit"});
    std::fs::write(&path3, m.to_string()).unwrap();
    let e = PreparedBackend::load_with_params(&path3, &given(json!({"currency": "EUR"}))).err().expect("an undeclared parameter");
    assert!(e.contains("unit") && e.contains("total"), "the parameter and its field said: {e}");
}

/// **Two bases of one template hold two currencies; a base reopened with another value is refused** (nect4r's case,
/// embarquement, 5 December 2026): each base writes money in its own currency and refuses the other's; the value is
/// frozen at the first opening.
#[cfg(feature = "rag3db-native")]
#[test]
fn two_bases_of_one_template_hold_two_currencies_and_a_reopen_with_another_is_refused() {
    use rag3weaver_ir::Value as V;
    let invoice = |key: &str, currency: &str| {
        std::collections::BTreeMap::from([
            ("key".to_string(), V::String(key.into())),
            ("label".to_string(), V::String(format!("facture {key}"))),
            ("total".to_string(), V::Map(std::collections::BTreeMap::from([
                ("currency".to_string(), V::String(currency.into())), ("minor".to_string(), V::Int(1250))]))),
        ])
    };
    let (de, du) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (pe, pu) = (tenant(de.path(), json!({})), tenant(du.path(), json!({})));
    for (path, mine, other) in [(&pe, "EUR", "USD"), (&pu, "USD", "EUR")] {
        let b = PreparedBackend::load_with_params(path, &given(json!({"currency": mine}))).unwrap().open_on_disk().unwrap_or_else(|e| panic!("{e}"));
        let mut cat = b.catalog.lock().unwrap();
        let r = cat.ingest_entities("Invoice", vec![invoice("f1", mine)]).unwrap_or_else(|e| panic!("{mine}: {e}"));
        assert_eq!(r.failed, 0, "{mine}: its own currency is written");
        assert!(cat.ingest_entities("Invoice", vec![invoice("f2", other)]).is_err(), "{mine}: {other} is refused");
        assert_eq!(cat.count("Invoice").unwrap(), 1);
    }
    let e = PreparedBackend::load_with_params(&pe, &given(json!({"currency": "USD"}))).unwrap().open_on_disk().err().expect("EUR at its birth");
    assert!(e.contains("currency") && e.contains("EUR") && e.contains("USD"), "the parameter and both values: {e}");
    let b = PreparedBackend::load_with_params(&pe, &given(json!({"currency": "EUR"}))).unwrap().open_on_disk().unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(b.catalog.lock().unwrap().count("Invoice").unwrap(), 1, "reopened with its own value");
}
