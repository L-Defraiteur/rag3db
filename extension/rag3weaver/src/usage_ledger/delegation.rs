//! B2's independent delegation scopes and inherited resource budgets.
//! Calls retain their own identity, and their exact ancestors, in the existing ledger.
//! The controller, its delegated turns and bound auxiliary models share the same admission authority.

use super::{Call, Caller, Ledger, Line, Prices, Reservation, Tariff, Tokens};
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub struct Limits {
    pub max_depth: usize,
    pub max_usd: f64,
    pub timeout: Duration,
}

#[derive(Debug, Clone)]
pub struct Bound {
    pub run: String,
    pub max_usd: f64,
}

/// A controller-issued context. Cloning keeps every bound and the original deadline.
#[derive(Debug, Clone)]
pub struct Scope {
    caller: Caller,
    ancestors: Vec<String>,
    bounds: Vec<Bound>,
    limits: Limits,
    deadline: Instant,
}

fn validate_limits(limits: &Limits) -> Result<(), String> {
    if !limits.max_usd.is_finite() || limits.max_usd < 0.0 {
        return Err("delegation max_usd must be finite and nonnegative".into());
    }
    if limits.timeout.is_zero() { return Err("delegation timeout must be positive".into()); }
    Ok(())
}

fn identity(name: &str, value: &str) -> Result<(), String> {
    if value.trim().is_empty() || value.len() > super::LINE_MAX {
        return Err(format!("delegation {name} must be nonempty and fit intact in a ledger line"));
    }
    Ok(())
}

impl Scope {
    pub fn root(caller: Caller, limits: Limits) -> Result<Self, String> {
        Self::root_at(caller, limits, Instant::now())
    }

    fn root_at(caller: Caller, limits: Limits, now: Instant) -> Result<Self, String> {
        validate_limits(&limits)?;
        identity("session", &caller.session)?;
        identity("run", &caller.run)?;
        identity("agent", &caller.agent)?;
        if caller.human { return Err("delegation cannot use a human exemption".into()); }
        let deadline = now.checked_add(limits.timeout).ok_or("delegation timeout overflow")?;
        let bounds = vec![Bound { run: caller.run.clone(), max_usd: limits.max_usd }];
        Ok(Self { caller, ancestors: Vec::new(), bounds, limits, deadline })
    }

    pub fn child(&self, agent: &str, run: &str, limits: Limits) -> Result<Self, String> {
        self.child_at(agent, run, limits, Instant::now())
    }

    fn child_at(&self, agent: &str, run: &str, limits: Limits, now: Instant) -> Result<Self, String> {
        self.check_at(now)?;
        validate_limits(&limits)?;
        identity("agent", agent)?;
        identity("run", run)?;
        if run == self.caller.run || self.ancestors.iter().any(|a| a == run) {
            return Err("delegation run identity would form a cycle".into());
        }
        if self.depth() >= self.limits.max_depth || self.depth() >= limits.max_depth || limits.max_depth > self.limits.max_depth {
            return Err(format!("delegation max_depth {} refuses another level or a wider bound", self.limits.max_depth));
        }
        if limits.max_usd > self.limits.max_usd {
            return Err("delegation child cannot widen max_usd".into());
        }
        let caller = Caller { agent: agent.into(), run: run.into(), ..self.caller.clone() };
        let mut ancestors = self.ancestors.clone();
        ancestors.push(self.caller.run.clone());
        let mut bounds = self.bounds.clone();
        bounds.push(Bound { run: run.into(), max_usd: limits.max_usd });
        let own_end = now.checked_add(limits.timeout).ok_or("delegation timeout overflow")?;
        let deadline = self.deadline.min(own_end);
        Ok(Self { caller, ancestors, bounds, limits, deadline })
    }

    pub fn caller(&self) -> &Caller { &self.caller }
    pub fn ancestor_runs(&self) -> &[String] { &self.ancestors }
    pub fn bounds(&self) -> &[Bound] { &self.bounds }
    pub fn limits(&self) -> &Limits { &self.limits }
    pub fn deadline(&self) -> Instant { self.deadline }
    pub fn depth(&self) -> usize { self.ancestors.len() }

    /// Admission only: the caller still has to propagate cancellation to an executing provider.
    pub fn check(&self) -> Result<(), String> { self.check_at(Instant::now()) }
    fn check_at(&self, now: Instant) -> Result<(), String> {
        if now >= self.deadline { Err("delegation timeout reached".into()) } else { Ok(()) }
    }

    pub fn reserve(&self, ledger: &Ledger, slug: &str, provider: &str, private: bool, bound: Tokens, batch: bool) -> Result<Reservation, String> {
        self.reserve_on(ledger, super::utc_day(super::now_secs()), slug, provider, private, bound, batch)
    }

    #[allow(clippy::too_many_arguments)]
    fn reserve_on(&self, ledger: &Ledger, day: String, slug: &str, provider: &str, private: bool, bound: Tokens, batch: bool) -> Result<Reservation, String> {
        if !cfg!(unix) { return Err("delegation reservations require Unix file locking".into()); }
        self.check()?;
        let month = month_of(&day)?.to_string();
        // A stable lock across months, then the ordinary month lock: no read/append gap between siblings.
        let _delegation_lock = ledger.lock("delegation-budget")?;
        let _month_lock = ledger.lock(&month)?;
        self.check()?;
        let prices = usd_prices(ledger)?;
        let tariff = prices.tariff(slug, &day).ok_or_else(|| format!("delegation budget: no price for `{slug}` on {day}"))?;
        let at_most = cost(bound, tariff, batch)?;
        for budget in &self.bounds {
            let spent = spending_for(ledger, &prices, &self.caller.session, &budget.run, Some(&month))?;
            if spent + at_most > budget.max_usd {
                return Err(format!("delegation max_usd reached for {}: {spent:.6} spent, {at_most:.6} reserved, cap {:.6} USD", budget.run, budget.max_usd));
            }
        }
        // Keep the normal monthly check, including its policy for free private hosts, unchanged.
        let free = ledger.check_locked(&day, slug, private, bound, &self.caller, batch)?;
        let line = Line {
            t: crate::host_log::now_iso(), day, id: super::new_id(), kind: "reserve".into(),
            slug: slug.into(), provider: provider.into(), tokens: Some(bound), free, batch,
            caller: self.caller.clone(), ancestor_runs: self.ancestors.clone(),
            pid: Some(std::process::id()), started: super::process_start(std::process::id()),
        };
        // The ordinary append may shorten oversized caller fields; a delegation must keep its identity exact.
        if serde_json::to_string(&line).map_err(|e| e.to_string())?.len() > super::LINE_MAX {
            return Err("delegation ledger line is too long to preserve its identity".into());
        }
        self.check()?;
        ledger.append(&month, &line)?;
        Ok(Reservation { line })
    }

    /// Resource cost, not the user's invoice: private calls count at their tariff too.
    pub fn spending(&self, ledger: &Ledger) -> Result<f64, String> {
        let _delegation_lock = ledger.lock("delegation-budget")?;
        let prices = usd_prices(ledger)?;
        spending_for(ledger, &prices, &self.caller.session, &self.caller.run, None)
    }
}

fn usd_prices(ledger: &Ledger) -> Result<Prices, String> {
    let prices = Prices::in_force(&ledger.prices_path)?;
    if prices.currency != "USD" { return Err("delegation max_usd requires prices in USD; no implicit conversion".into()); }
    Ok(prices)
}

fn month_of(day: &str) -> Result<&str, String> {
    let b = day.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' || !b.iter().enumerate().all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit()) {
        return Err("delegation requires a YYYY-MM-DD day".into());
    }
    let month: u8 = day[5..7].parse().map_err(|_| "invalid month")?;
    let date: u8 = day[8..].parse().map_err(|_| "invalid day")?;
    if !(1..=12).contains(&month) || !(1..=31).contains(&date) { return Err("invalid delegation month or day".into()); }
    Ok(&day[..7])
}

fn cost(tokens: Tokens, tariff: &Tariff, batch: bool) -> Result<f64, String> {
    tokens.input.checked_add(tokens.cache_write).and_then(|n| n.checked_add(tokens.cache_read))
        .and_then(|n| n.checked_add(tokens.output)).ok_or("delegation token bound overflow")?;
    let amount = tokens.cost(tariff, batch);
    if !amount.is_finite() || amount < 0.0 { return Err("delegation resource cost is unknown or invalid".into()); }
    Ok(amount)
}

/// Read once and fail closed. Reports retain their ordinary tolerant reader; both share materialization.
fn checked_calls(ledger: &Ledger, prices: &Prices, month: &str) -> Result<Vec<Call>, String> {
    let path = ledger.month_path(month);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("delegation ledger {}: {e}", path.display()))?;
    let mut lines = Vec::new();
    let mut reservations: std::collections::BTreeMap<String, Line> = std::collections::BTreeMap::new();
    for (n, text) in text.lines().enumerate().filter(|(_, s)| !s.trim().is_empty()) {
        let line: Line = serde_json::from_str(text).map_err(|e| format!("delegation ledger {} line {}: {e}", path.display(), n+1))?;
        if !matches!(line.kind.as_str(), "reserve" | "settle") || line.id.is_empty() || line.day.get(..7) != Some(month) {
            return Err(format!("delegation ledger {} line {} has invalid identity, kind or month", path.display(), n+1));
        }
        if line.kind == "reserve" {
            if reservations.insert(line.id.clone(), line.clone()).is_some() {
                return Err(format!("delegation ledger {} line {} repeats a reservation id", path.display(), n+1));
            }
        } else {
            let reserved = reservations.get(&line.id).ok_or_else(|| format!("delegation ledger {} line {} has no matching reservation", path.display(), n+1))?;
            if reserved.caller != line.caller || reserved.ancestor_runs != line.ancestor_runs
                || reserved.slug != line.slug || reserved.provider != line.provider || reserved.day != line.day
                || reserved.free != line.free || reserved.batch != line.batch
                || reserved.pid != line.pid || reserved.started != line.started {
                return Err(format!("delegation ledger {} line {} changes the reservation identity", path.display(), n+1));
            }
        }
        lines.push(line);
    }
    Ok(Ledger::materialize_calls(prices, lines))
}

fn spending_for(ledger: &Ledger, prices: &Prices, session: &str, run: &str, held_month: Option<&str>) -> Result<f64, String> {
    let mut months = Vec::new();
    for entry in std::fs::read_dir(&ledger.dir).map_err(|e| format!("delegation ledger directory: {e}"))? {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().and_then(|s| s.to_str()) != Some("jsonl") { continue; }
        let month = path.file_stem().and_then(|s| s.to_str()).ok_or("invalid ledger month name")?.to_string();
        month_of(&format!("{month}-01"))?;
        months.push(month);
    }
    months.sort();
    let mut spent = 0.0;
    for month in months {
        let _month_lock = if held_month == Some(month.as_str()) { None } else { Some(ledger.lock(&month)?) };
        for call in checked_calls(ledger, prices, &month)? {
            if call.line.caller.session != session || !(call.line.caller.run == run || call.line.ancestor_runs.iter().any(|a| a == run)) { continue; }
            // Even an orphaned or old open reservation keeps its bound for this controller's resource budget.
            let tokens = if call.line.kind == "reserve" { call.line.tokens } else { call.tokens }
                .ok_or("delegation call has neither usage nor a reservation bound")?;
            let tariff = prices.tariff(&call.line.slug, &call.line.day)
                .ok_or_else(|| format!("delegation budget: no price for `{}` on {}", call.line.slug, call.line.day))?;
            spent += cost(tokens, tariff, call.line.batch)?;
            if !spent.is_finite() { return Err("delegation total is not finite".into()); }
        }
    }
    Ok(spent)
}

#[cfg(test)]
mod tests;

thread_local! {
    static CURRENT: std::cell::RefCell<Option<Scope>> = const { std::cell::RefCell::new(None) };
}

/// The controller's scope on this thread. Captured explicitly before a graph crosses threads.
pub fn current() -> Option<Scope> { CURRENT.with(|s| s.borrow().clone()) }

/// A lexical controller authority; cannot be transferred to another thread.
pub struct Entered {
    before: Option<Scope>,
    _caller: super::Attribution,
    _local: std::marker::PhantomData<std::rc::Rc<()>>,
}

impl Scope {
    pub fn enter(&self) -> Entered {
        Entered {
            before: CURRENT.with(|s| s.borrow_mut().replace(self.clone())),
            _caller: super::attribute(self.caller.clone()),
            _local: std::marker::PhantomData,
        }
    }
}

impl Drop for Entered {
    fn drop(&mut self) { CURRENT.with(|s| *s.borrow_mut() = self.before.take()); }
}

#[cfg(test)]
mod runtime_tests;

impl Limits {
    /// A declaration can only narrow its controller's bounds. A root needs explicit money and time.
    pub fn from_value(v: &serde_json::Value, parent: Option<&Limits>) -> Result<Self, String> {
        if !v.is_null() && !v.is_object() { return Err("delegation limits must be an object".into()); }
        let integer = |key: &str| -> Result<Option<u64>, String> {
            match v.get(key) { None => Ok(None), Some(n) => n.as_u64().map(Some).ok_or_else(|| format!("delegation {key} must be a nonnegative integer")) }
        };
        let max_depth = match integer("max_depth")? {
            Some(n) => usize::try_from(n).map_err(|_| "delegation max_depth overflows")?,
            None => parent.map_or(1, |p| p.max_depth),
        };
        let max_usd = match v.get("max_usd") {
            Some(n) => n.as_f64().ok_or("delegation max_usd must be a number")?,
            None => parent.map(|p| p.max_usd).ok_or("delegation root needs explicit max_usd")?,
        };
        let timeout = match integer("timeout_s")? {
            Some(n) => Duration::from_secs(n),
            None => parent.map(|p| p.timeout).ok_or("delegation root needs explicit timeout_s")?,
        };
        let limits = Self { max_depth, max_usd, timeout };
        validate_limits(&limits)?;
        if parent.is_some_and(|p| max_depth > p.max_depth || max_usd > p.max_usd || timeout > p.timeout) {
            return Err("delegation cannot widen max_depth, max_usd or timeout_s".into());
        }
        Ok(limits)
    }
}

impl Scope {
    /// A model service carries its controller's authority across execution threads.
    pub fn bind_model(&self, model: std::sync::Arc<dyn crate::llm::Llm>) -> std::sync::Arc<dyn crate::llm::Llm> {
        std::sync::Arc::new(BoundModel { scope: self.clone(), inner: model })
    }
}

/// A call context, not another meter: the inner MeteredLlm remains the sole reserver/settler.
struct BoundModel {
    scope: Scope,
    inner: std::sync::Arc<dyn crate::llm::Llm>,
}

impl crate::llm::Llm for BoundModel {
    fn generate(&self, turns: &[crate::llm::Turn], opts: &crate::llm::GenOptions, sink: &mut dyn crate::llm::TokenSink)
        -> Result<(crate::llm::Finish, crate::llm::Usage), crate::llm::LlmError> {
        self.scope.check().map_err(crate::llm::LlmError::Model)?;
        let _authority = self.scope.enter();
        self.inner.generate(turns, opts, sink)
    }
    fn context_len(&self) -> usize { self.inner.context_len() }
    fn name(&self) -> &str { self.inner.name() }
}

#[cfg(test)]
mod concession_scope_controls;
