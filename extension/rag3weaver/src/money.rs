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

const ROUNDINGS: &str = "half_even (the default), half_up, down, up or exact";

impl std::str::FromStr for Rounding {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        Ok(match s {
            "half_even" => Rounding::HalfEven,
            "half_up" => Rounding::HalfUp,
            "down" => Rounding::Down,
            "up" => Rounding::Up,
            "exact" => Rounding::Exact,
            _ => return Err(format!("rounding « {s} » unknown: {ROUNDINGS}")),
        })
    }
}

/// The exponents of the currencies, as declared.
pub struct Currencies {
    exponents: std::collections::BTreeMap<String, u8>,
}

impl Currencies {
    /// The shipped table, `templates/money/currencies.json`.
    pub fn shipped() -> Result<Currencies, String> {
        Self::from_json(crate::builtin_templates::get("money/currencies.json").ok_or("money/currencies.json is not shipped")?)
    }

    /// A table `{"exponents": {"EUR": 2, …}}`.
    pub fn from_json(bytes: &[u8]) -> Result<Currencies, String> {
        let v: serde_json::Value = serde_json::from_slice(bytes).map_err(|e| format!("currencies.json: {e}"))?;
        let map = v.get("exponents").and_then(serde_json::Value::as_object).ok_or("currencies.json: `exponents` is an object, code → exponent")?;
        let mut exponents = std::collections::BTreeMap::new();
        for (code, e) in map {
            if !is_code(code) {
                return Err(format!("currencies.json: « {code} » is not an ISO 4217 code (three capital letters)"));
            }
            let e = e.as_u64().filter(|e| *e <= MAX_SCALE as u64).ok_or_else(|| format!("currencies.json: the exponent of {code} is a whole number up to {MAX_SCALE}"))?;
            exponents.insert(code.clone(), e as u8);
        }
        Ok(Currencies { exponents })
    }

    /// A currency's exponent, `None` when it is not declared.
    pub fn exponent(&self, code: &str) -> Option<u8> {
        self.exponents.get(code).copied()
    }
}

fn is_code(s: &str) -> bool {
    s.len() == 3 && s.bytes().all(|b| b.is_ascii_uppercase())
}

/// A field's monetary unit. Resolving a declaration never rescales a value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MoneyField {
    pub currency: String,
    pub scale: u8,
}

impl MoneyField {
    pub fn from_declaration(ty: &crate::config::FieldType, currency: Option<&str>, scale: Option<u8>) -> Result<Option<Self>, String> {
        if *ty != crate::config::FieldType::Money {
            return if currency.is_some() || scale.is_some() {
                Err("currency and scale are only valid on a money field".into())
            } else { Ok(None) };
        }
        let currency = currency.ok_or("a money field requires one currency")?;
        static CURRENCIES: std::sync::OnceLock<Result<Currencies, String>> = std::sync::OnceLock::new();
        let exponent = CURRENCIES.get_or_init(Currencies::shipped).as_ref().map_err(Clone::clone)?.exponent(currency)
            .ok_or_else(|| format!("unknown money currency « {currency} »"))?;
        let scale = scale.unwrap_or(exponent);
        if scale > MAX_SCALE { return Err(format!("money scale must be at most {MAX_SCALE}")); }
        Ok(Some(Self { currency: currency.into(), scale }))
    }

    /// Check exact units and the declared currency, without parsing decimals or converting.
    pub fn normalize(&self, value: &serde_json::Value) -> Result<rag3weaver_ir::Value, String> {
        let value = rag3weaver_ir::normalize(&crate::config::FieldType::Money, value)?;
        if let rag3weaver_ir::Value::Map(fields) = &value {
            if fields["currency"].as_str() != Some(self.currency.as_str()) {
                return Err(format!("money currency must be {}; conversion must be explicit", self.currency));
            }
        }
        Ok(value)
    }
}

/// An exact decimal: a sign, digits, a point and digits; no grouping, no exponent. Its mantissa and its decimals.
fn decimal(text: &str) -> Option<(i128, u32)> {
    let (negative, body) = match text.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, text.strip_prefix('+').unwrap_or(text)),
    };
    let (int, frac) = match body.split_once('.') {
        Some((i, f)) if !f.is_empty() => (i, f),
        Some(_) => return None,
        None => (body, ""),
    };
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if int.is_empty() || !digits(int) || !digits(frac) || int.len() + frac.len() > 36 {
        return None;
    }
    let m: i128 = format!("{int}{frac}").parse().ok()?;
    Some((if negative { -m } else { m }, frac.len() as u32))
}

fn pow10(n: u32) -> i128 {
    10i128.pow(n)
}

/// `n / d` (d > 0) rounded as said; `None` when `exact` meets a remainder.
fn div_round(n: i128, d: i128, rounding: Rounding) -> Option<i128> {
    let (q, rem) = (n / d, n % d);
    if rem == 0 {
        return Some(q);
    }
    let away = q + n.signum();
    let twice = 2 * rem.abs();
    Some(match rounding {
        Rounding::Exact => return None,
        Rounding::Down => q,
        Rounding::Up => away,
        Rounding::HalfUp => if twice >= d { away } else { q },
        Rounding::HalfEven => match twice.cmp(&d) {
            Ordering::Greater => away,
            Ordering::Less => q,
            Ordering::Equal => if q % 2 == 0 { q } else { away },
        },
    })
}

/// An exact decimal rate (`1.2`, `0.04`, `4%`), never a float.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    mantissa: i128,
    scale: u32,
}

impl Rate {
    pub fn parse(text: &str) -> Result<Rate, String> {
        let refused = || format!("« {text} » is not a rate (a decimal such as 1.2 or 0.04, or a percentage such as 4%)");
        let (number, percent) = match text.strip_suffix('%') {
            Some(n) => (n, 2),
            None => (text, 0),
        };
        let (mut mantissa, decimals) = decimal(number).ok_or_else(refused)?;
        let mut scale = decimals + percent;
        if scale > 18 {
            return Err(format!("« {text} » has more than 18 decimals"));
        }
        while scale > 0 && mantissa % 10 == 0 {
            mantissa /= 10;
            scale -= 1;
        }
        Ok(Rate { mantissa, scale })
    }
}

impl std::fmt::Display for Rate {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&digits_at(self.mantissa, self.scale))
    }
}

/// `n` units of 10⁻`scale` as a decimal text.
fn digits_at(n: i128, scale: u32) -> String {
    if scale == 0 {
        return n.to_string();
    }
    let (a, p) = (n.abs(), pow10(scale));
    format!("{}{}.{:0width$}", if n < 0 { "-" } else { "" }, a / p, a % p, width = scale as usize)
}

/// An amount: `minor` units of 10⁻`scale` of `currency`.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Money {
    pub minor: i64,
    pub currency: String,
    pub scale: u8,
}

impl Money {
    pub fn new(minor: i64, currency: &str, scale: u8) -> Result<Money, String> {
        if scale > MAX_SCALE {
            return Err(format!("scale {scale} is finer than the finest, {MAX_SCALE}"));
        }
        if !is_code(currency) {
            return Err(format!("currency « {currency} » is not an ISO 4217 code (three capital letters)"));
        }
        Ok(Money { minor, currency: currency.to_string(), scale })
    }

    /// A decimal text (`12500`, `-9.99`), exactly, at `scale`.
    pub fn parse(text: &str, currency: &str, scale: u8) -> Result<Money, String> {
        let probe = Money::new(0, currency, scale)?;
        let (m, decimals) = decimal(text).ok_or_else(|| format!("« {text} » is not a decimal amount (digits and a point, no grouping)"))?;
        if decimals > scale as u32 {
            return Err(format!("« {text} » has {decimals} decimals, more than the scale {scale} of its {currency} field: refused, not rounded"));
        }
        let minor = m.checked_mul(pow10(scale as u32 - decimals)).and_then(|m| i64::try_from(m).ok());
        let minor = minor.ok_or_else(|| format!("« {text} » is beyond what {currency} holds at scale {scale}"))?;
        Ok(Money { minor, ..probe })
    }

    /// The amount as a decimal text at its scale (`12500.00`).
    pub fn decimal_text(&self) -> String {
        digits_at(self.minor as i128, self.scale as u32)
    }

    /// One currency and one scale, or the refusal that names them.
    fn same(&self, other: &Money) -> Result<(), String> {
        if self.currency != other.currency {
            return Err(format!("{} and {}: two currencies do not add, compare or sort together", self.currency, other.currency));
        }
        if self.scale != other.scale {
            return Err(format!(
                "{} at scale {} and at scale {}: convert one by rescale(scale, rounding) first",
                self.currency, self.scale, other.scale
            ));
        }
        Ok(())
    }

    fn with(&self, minor: Option<i64>, what: impl FnOnce() -> String) -> Result<Money, String> {
        let minor = minor.ok_or_else(|| format!("{} overflows what {} holds at scale {}", what(), self.currency, self.scale))?;
        Ok(Money { minor, currency: self.currency.clone(), scale: self.scale })
    }

    pub fn checked_add(&self, other: &Money) -> Result<Money, String> {
        self.same(other)?;
        self.with(self.minor.checked_add(other.minor), || format!("{} + {}", self.decimal_text(), other.decimal_text()))
    }

    pub fn checked_sub(&self, other: &Money) -> Result<Money, String> {
        self.same(other)?;
        self.with(self.minor.checked_sub(other.minor), || format!("{} − {}", self.decimal_text(), other.decimal_text()))
    }

    /// The amount times a whole quantity.
    pub fn times_quantity(&self, quantity: i64) -> Result<Money, String> {
        self.with(self.minor.checked_mul(quantity), || format!("{} × {quantity}", self.decimal_text()))
    }

    /// The amount times an exact rate, rounded as said.
    pub fn times(&self, rate: &Rate, rounding: Rounding) -> Result<Money, String> {
        let what = || format!("{} × {rate}", self.decimal_text());
        let n = (self.minor as i128).checked_mul(rate.mantissa).ok_or_else(|| format!("{} overflows", what()))?;
        let q = div_round(n, pow10(rate.scale), rounding)
            .ok_or_else(|| format!("{} does not fall on scale {}: refused by the exact rounding", what(), self.scale))?;
        self.with(i64::try_from(q).ok(), what)
    }

    /// The amount at another scale, rounded as said.
    pub fn rescale(&self, scale: u8, rounding: Rounding) -> Result<Money, String> {
        if scale > MAX_SCALE {
            return Err(format!("scale {scale} is finer than the finest, {MAX_SCALE}"));
        }
        let what = || format!("{} {} at scale {scale}", self.decimal_text(), self.currency);
        let n = self.minor as i128;
        let q = if scale >= self.scale {
            Some(n * pow10((scale - self.scale) as u32))
        } else {
            Some(div_round(n, pow10((self.scale - scale) as u32), rounding).ok_or_else(|| format!("{} does not fall exactly: refused by the exact rounding", what()))?)
        };
        let minor = q.and_then(|q| i64::try_from(q).ok()).ok_or_else(|| format!("{} overflows", what()))?;
        Ok(Money { minor, currency: self.currency.clone(), scale })
    }

    /// The order of two amounts of one currency and one scale.
    pub fn compare(&self, other: &Money) -> Result<Ordering, String> {
        self.same(other)?;
        Ok(self.minor.cmp(&other.minor))
    }

    /// `{"minor": …, "currency": …}`, the scale staying the field's.
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"minor": self.minor, "currency": self.currency})
    }

    pub fn from_json(value: &serde_json::Value, scale: u8) -> Result<Money, String> {
        let shape = || format!("{value} is not an amount {{\"minor\": <whole number>, \"currency\": <ISO 4217 code>}}");
        let o = value.as_object().filter(|o| o.len() == 2).ok_or_else(shape)?;
        let minor = o.get("minor").and_then(serde_json::Value::as_i64).ok_or_else(shape)?;
        let currency = o.get("currency").and_then(serde_json::Value::as_str).ok_or_else(shape)?;
        Money::new(minor, currency, scale)
    }
}

/// **Spreads `total` over parts in proportion to `weights`**, by the largest remainder: the parts sum to `total`
/// exactly, each within one minor unit of its exact share. A commission rounded once on the whole, then said per line.
pub fn spread(total: &Money, weights: &[Money]) -> Result<Vec<Money>, String> {
    let mut sum: i128 = 0;
    for w in weights {
        if w.currency != total.currency {
            return Err(format!("{} spread over {}: two currencies", total.currency, w.currency));
        }
        if w.minor < 0 {
            return Err(format!("a weight is not negative: {}", w.decimal_text()));
        }
        sum += w.minor as i128;
    }
    if sum == 0 {
        return Err("no weight to spread over".into());
    }
    let shares: Vec<(i128, i128)> = weights.iter().map(|w| {
        let n = total.minor as i128 * w.minor as i128;
        (n.div_euclid(sum), n.rem_euclid(sum))
    }).collect();
    let mut left = total.minor as i128 - shares.iter().map(|s| s.0).sum::<i128>();
    let mut order: Vec<usize> = (0..shares.len()).collect();
    order.sort_by(|a, b| shares[*b].1.cmp(&shares[*a].1).then(a.cmp(b)));
    let mut parts: Vec<i128> = shares.iter().map(|s| s.0).collect();
    for i in order {
        if left == 0 {
            break;
        }
        parts[i] += 1;
        left -= 1;
    }
    Ok(parts.into_iter().map(|p| Money { minor: p as i64, currency: total.currency.clone(), scale: total.scale }).collect())
}

/// Sorts amounts of one currency and one scale; refuses a mix, naming it.
pub fn sort(amounts: &mut [Money]) -> Result<(), String> {
    if let Some(first) = amounts.first() {
        for a in amounts.iter() {
            first.same(a)?;
        }
    }
    amounts.sort_by_key(|a| a.minor);
    Ok(())
}

#[cfg(test)]
#[path = "money_tests.rs"]
mod tests;
