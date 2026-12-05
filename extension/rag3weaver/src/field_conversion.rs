//! **A field converted into another, by a declared converter** (5 December 2026). Not built yet.
use crate::catalog::{Catalog, CatalogError};

/// How a conversion runs.
#[derive(Clone, Debug, Default)]
pub struct ConvertOptions {
    /// The rounding a converter may use where a value does not fall on the target's scale; none: such a value is a fault.
    pub rounding: Option<crate::money::Rounding>,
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

impl Catalog {
    /// Converts the field `from` of every record of `entity` into its field `to` (not built yet).
    pub fn convert_field(&mut self, entity: &str, from: &str, to: &str, converter: &str, options: &ConvertOptions) -> Result<ConversionReport, CatalogError> {
        let _ = (entity, from, to, converter, options);
        Err(CatalogError::SchemaError("not built yet".into()))
    }
}
