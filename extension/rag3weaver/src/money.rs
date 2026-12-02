//! **Exact money** (2 December 2026, asked by c7 for nect4r's billing and the data demos): an amount is an integer of
//! minor units of an ISO 4217 currency, at a scale (decimals) that is the currency's exponent unless a field declares a
//! finer one, up to 9 (a model call's cost). Never a float: a decimal text reads exactly, and a decimal too many is
//! refused, not rounded. A calculation that must round (a rate, a change of scale) says its rounding, `half_even` by
//! default; adding, comparing or sorting holds only within one currency and one scale. The currencies' exponents are
//! data (`templates/money/currencies.json`), not Rust.
use std::cmp::Ordering;

/// The finest scale a field may declare: 10⁻⁹ (9.2 × 10⁹ whole units fit an i64 at it).
pub const MAX_SCALE: u8 = 9;

/// How a calculation rounds what does not fall on its scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rounding {
    /// To the nearest, a tie to the even neighbour (the default: no drift over many lines).
    #[default]
    HalfEven,
    /// To the nearest, a tie away from zero.
    HalfUp,
    /// Toward zero.
    Down,
    /// Away from zero.
    Up,
    /// Refuses what does not fall exactly.
    Exact,
}

impl std::str::FromStr for Rounding {
    type Err = String;
    fn from_str(_s: &str) -> Result<Self, String> {
        Err("not built yet".into())
    }
}

/// The exponents of the currencies, as declared.
pub struct Currencies {
    exponents: std::collections::BTreeMap<String, u8>,
}

impl Currencies {
    /// The shipped table, `templates/money/currencies.json`.
    pub fn shipped() -> Result<Currencies, String> {
        Err("not built yet".into())
    }

    /// A currency's exponent, `None` when it is not declared.
    pub fn exponent(&self, code: &str) -> Option<u8> {
        self.exponents.get(code).copied()
    }
}

/// An exact decimal rate (`1.2`, `0.04`, `4%`), never a float.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    mantissa: i128,
    scale: u32,
}

impl Rate {
    pub fn parse(_text: &str) -> Result<Rate, String> {
        Err("not built yet".into())
    }
}

/// An amount: `minor` units of 10⁻`scale` of `currency`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Money {
    pub minor: i64,
    pub currency: String,
    pub scale: u8,
}

impl Money {
    pub fn new(_minor: i64, _currency: &str, _scale: u8) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// A decimal text (`12500`, `-9.99`), exactly, at `scale`.
    pub fn parse(_text: &str, _currency: &str, _scale: u8) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// The amount as a decimal text at its scale (`12500.00`).
    pub fn decimal_text(&self) -> String {
        String::new()
    }

    pub fn checked_add(&self, _other: &Money) -> Result<Money, String> {
        Err("not built yet".into())
    }

    pub fn checked_sub(&self, _other: &Money) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// The amount times an exact rate, rounded as said.
    pub fn times(&self, _rate: &Rate, _rounding: Rounding) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// The amount times a whole quantity.
    pub fn times_quantity(&self, _quantity: i64) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// The amount at another scale, rounded as said.
    pub fn rescale(&self, _scale: u8, _rounding: Rounding) -> Result<Money, String> {
        Err("not built yet".into())
    }

    /// The order of two amounts of one currency and one scale.
    pub fn compare(&self, _other: &Money) -> Result<Ordering, String> {
        Err("not built yet".into())
    }

    /// `{"minor": …, "currency": …}`, the scale staying the field's.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::Value::Null
    }

    pub fn from_json(_value: &serde_json::Value, _scale: u8) -> Result<Money, String> {
        Err("not built yet".into())
    }
}

/// **Spreads `total` over parts in proportion to `weights`**, by the largest remainder: the parts sum to `total`
/// exactly, each within one minor unit of its exact share. A commission rounded once on the whole, then said per line.
pub fn spread(_total: &Money, _weights: &[Money]) -> Result<Vec<Money>, String> {
    Err("not built yet".into())
}

/// Sorts amounts of one currency and one scale; refuses a mix, naming it.
pub fn sort(_amounts: &mut [Money]) -> Result<(), String> {
    Err("not built yet".into())
}

#[cfg(test)]
#[path = "money_tests.rs"]
mod tests;
