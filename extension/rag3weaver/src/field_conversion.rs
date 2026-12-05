//! **A field converted into another, by a declared converter** (5 December 2026, c7: « le plus générique »; embarquement
//! for nect4r's amounts). [`Catalog::convert_field`] reads the field `from` of every record of an entity, converts it by
//! a converter of the bounded vocabulary `templates/catalog/converters.json` (each says the field types it reads and the
//! one it writes), and writes the result in the field `to` of the same record: **all or nothing**, in one atomic batch
//! of ordinary updates, so that the undo of updates undoes it. A record whose source is empty is left as it is; one
//! whose target already holds the converted value is unchanged; one that does not convert is a fault, and a real run
//! with any fault writes nothing and names the first, with its key. A dry run counts and names, and writes nothing.
//! The source field stays: removing it, once empty, is an ordinary evolution.
use std::collections::BTreeMap;

use serde_json::Value;

use crate::catalog::{Catalog, CatalogError};
use crate::config::FieldType;
use crate::connection::CypherValue;
use crate::money::{Money, MoneyField, Rate, Rounding};

/// How a conversion runs.
#[derive(Clone, Debug, Default)]
pub struct ConvertOptions {
    /// The rounding a converter may use where a value does not fall on the target's scale; none: such a value is a fault.
    pub rounding: Option<Rounding>,
    /// Count and check only: nothing is written.
    pub dry_run: bool,
}

/// What a conversion did, or would do.
#[derive(Clone, Debug, Default, PartialEq, serde::Serialize)]
pub struct ConversionReport {
    pub entity: String,
    pub from: String,
    pub to: String,
    pub converter: String,
    /// Records whose target receives a value.
    pub converted: usize,
    /// Records whose target already holds the converted value.
    pub unchanged: usize,
    /// Records whose source is empty: their target is left as it is.
    pub empty: usize,
    /// Records whose value does not convert; a real run with any writes nothing.
    pub faults: usize,
    /// The first of them, with its key and why.
    pub first_fault: Option<String>,
    pub written: bool,
}

/// A declared converter: the field types it reads and the one it writes.
struct Converter {
    from: Vec<String>,
    to: String,
}

fn converters() -> Result<BTreeMap<String, Converter>, String> {
    let bytes = crate::builtin_templates::get("catalog/converters.json").ok_or("catalog/converters.json is not shipped")?;
    let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("catalog/converters.json: {e}"))?;
    let o = v.get("converters").and_then(Value::as_object).ok_or("catalog/converters.json: `converters` is an object")?;
    let mut out = BTreeMap::new();
    for (name, c) in o {
        let from = c.get("from").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let to = c.get("to").and_then(Value::as_str).ok_or_else(|| format!("catalog/converters.json: {name} has no `to`"))?.to_string();
        out.insert(name.clone(), Converter { from, to });
    }
    Ok(out)
}

/// A field type as its declaration writes it (`double`, `json`, `money`…).
fn type_name(t: &FieldType) -> String {
    serde_json::to_value(t).ok().and_then(|v| v.as_str().map(str::to_string)).unwrap_or_else(|| format!("{t:?}").to_lowercase())
}

fn money_value(m: &Money) -> CypherValue {
    CypherValue::Map(BTreeMap::from([("currency".to_string(), CypherValue::String(m.currency.clone())), ("minor".to_string(), CypherValue::Int(m.minor))]))
}

/// A number, in its shortest decimal form, into exact money at the target's scale.
fn money_from_number(v: &CypherValue, spec: &MoneyField, rounding: Option<Rounding>) -> Result<Money, String> {
    let text = match v {
        CypherValue::Int(i) => i.to_string(),
        CypherValue::Float(f) if f.is_finite() => format!("{f}"),
        other => return Err(format!("{other:?} is not a number")),
    };
    let rate = Rate::parse(&text).map_err(|e| format!("{text}: {e}"))?;
    let unit = Money::new(10i64.pow(spec.scale as u32), &spec.currency, spec.scale)?;
    unit.times(&rate, rounding.unwrap_or(Rounding::Exact)).map_err(|_| {
        format!("{text} does not fall on scale {} of {}: name a rounding to convert it", spec.scale, spec.currency)
    })
}

/// A JSON amount `{minor, currency[, scale]}` into money at the target's scale, in its currency only.
fn money_from_json(v: &CypherValue, spec: &MoneyField, rounding: Option<Rounding>) -> Result<Money, String> {
    let json: Value = match v {
        CypherValue::String(s) => serde_json::from_str(s).map_err(|e| format!("{s}: not JSON ({e})"))?,
        other => serde_json::to_value(other).map_err(|e| e.to_string())?,
    };
    let shape = || format!("{json} is not an amount {{minor, currency[, scale]}}");
    let o = json.as_object().ok_or_else(shape)?;
    if o.keys().any(|k| !["minor", "currency", "scale"].contains(&k.as_str())) {
        return Err(shape());
    }
    let minor = o.get("minor").and_then(Value::as_i64).ok_or_else(shape)?;
    let currency = o.get("currency").and_then(Value::as_str).ok_or_else(shape)?;
    if currency != spec.currency {
        return Err(format!("{json} is in {currency}, and the field holds {}: a currency is never converted", spec.currency));
    }
    let scale = match o.get("scale") {
        None => spec.scale,
        Some(s) => s.as_u64().and_then(|s| u8::try_from(s).ok()).ok_or_else(shape)?,
    };
    let m = Money::new(minor, currency, scale)?;
    m.rescale(spec.scale, rounding.unwrap_or(Rounding::Exact))
        .map_err(|_| format!("{json} does not fall on scale {} of {currency}: name a rounding to convert it", spec.scale))
}

impl Catalog {
    /// **Converts the field `from` of every record of `entity` into its field `to`**, by the declared `converter`
    /// (see the module); all or nothing.
    pub fn convert_field(&mut self, entity: &str, from: &str, to: &str, converter: &str, options: &ConvertOptions) -> Result<ConversionReport, CatalogError> {
        let refused = |e: String| CatalogError::SchemaError(e);
        let declared = converters().map_err(refused)?;
        let c = declared.get(converter).ok_or_else(|| {
            refused(format!("the converter « {converter} » is not declared in catalog/converters.json (declared: {})", declared.keys().cloned().collect::<Vec<_>>().join(", ")))
        })?;
        let config = self.entity_config(entity).ok_or_else(|| CatalogError::UnknownEntity(entity.into()))?.clone();
        let mut names: Vec<String> = config.fields.keys().cloned().collect();
        names.sort();
        let field = |n: &str| {
            config.fields.get(n).ok_or_else(|| refused(format!("{entity} has no field « {n} » (fields: {})", names.join(", "))))
        };
        let (source, target) = (field(from)?, field(to)?);
        let (st, tt) = (type_name(&source.field_type), type_name(&target.field_type));
        if !c.from.contains(&st) {
            return Err(refused(format!("{converter} reads {}, and {entity}.{from} is {st}", c.from.join(", "))));
        }
        if tt != c.to {
            return Err(refused(format!("{converter} writes {}, and {entity}.{to} is {tt}", c.to)));
        }
        let spec = target.money_spec().map_err(refused)?.ok_or_else(|| refused(format!("{entity}.{to} declares no money")))?;
        let convert = |v: &CypherValue| -> Result<Money, String> {
            match converter {
                "money_from_number" => money_from_number(v, &spec, options.rounding),
                "money_from_json" => money_from_json(v, &spec, options.rounding),
                other => Err(format!("the converter « {other} » is declared but has no conversion in this build")),
            }
        };
        let keys = config.hashsafe.clone().unwrap_or_default();
        let mut columns = vec!["_uuid".to_string()];
        columns.extend(names.iter().cloned());
        let fields: Vec<&str> = columns.iter().map(String::as_str).collect();
        let cypher = self.dialect_arc().select_all(entity, &fields, None);
        let rows = self.conn().execute(&cypher).map_err(|e| CatalogError::DbError(e.to_string()))?.rows;
        let at = |name: &str| columns.iter().position(|c| c == name).unwrap_or(0);
        let mut report = ConversionReport { entity: entity.into(), from: from.into(), to: to.into(), converter: converter.into(), ..Default::default() };
        let mut updates = Vec::new();
        for row in &rows {
            let uuid = match row.first() {
                Some(CypherValue::String(s)) => s.clone(),
                _ => continue,
            };
            let key = if keys.is_empty() {
                format!("uuid {uuid}")
            } else {
                keys.iter().map(|k| format!("{k}={}", row.get(at(k)).map(|v| serde_json::to_string(v).unwrap_or_default()).unwrap_or_default())).collect::<Vec<_>>().join(", ")
            };
            let value = row.get(at(from)).cloned().unwrap_or(CypherValue::Null);
            if matches!(value, CypherValue::Null) {
                report.empty += 1;
                continue;
            }
            match convert(&value) {
                Err(why) => {
                    report.faults += 1;
                    report.first_fault.get_or_insert_with(|| format!("the record {key}: {why}"));
                }
                Ok(m) => {
                    let new = money_value(&m);
                    let old = row.get(at(to)).cloned().unwrap_or(CypherValue::Null);
                    if old == new {
                        report.unchanged += 1;
                    } else if !matches!(old, CypherValue::Null) {
                        report.faults += 1;
                        report.first_fault.get_or_insert_with(|| format!("the record {key}: {to} already holds {old:?}, not {new:?}"));
                    } else {
                        report.converted += 1;
                        let mut data: BTreeMap<String, CypherValue> =
                            names.iter().filter_map(|n| row.get(at(n)).map(|v| (n.clone(), v.clone()))).collect();
                        data.insert(to.to_string(), new);
                        updates.push((uuid, data));
                    }
                }
            }
        }
        if options.dry_run {
            return Ok(report);
        }
        if report.faults > 0 {
            return Err(refused(format!(
                "{entity}.{from} → {to} by {converter}: {} value(s) do not convert, nothing is written; the first: {}",
                report.faults,
                report.first_fault.clone().unwrap_or_default()
            )));
        }
        if updates.is_empty() {
            return Ok(report);
        }
        let in_batch = self.begin_lot()?;
        match self.update_many(entity, updates) {
            Ok(r) if r.failed == 0 => {
                if in_batch {
                    self.commit_lot()?;
                }
                report.written = true;
                Ok(report)
            }
            Ok(r) => {
                if in_batch {
                    self.rollback_lot();
                }
                Err(refused(format!("{entity}.{from} → {to}: {} update(s) failed, nothing is written", r.failed)))
            }
            Err(e) => {
                if in_batch {
                    self.rollback_lot();
                }
                Err(e)
            }
        }
    }
}
