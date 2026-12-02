//! B2's independent delegation contract. Baseline for the published red witnesses:
//! identity is carried in memory, but inherited admission and durable ancestry are not implemented yet.
//! No host or model adapter installs this contract in this lot.

use super::{Caller, Ledger, Prices, Reservation, Tokens};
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

#[derive(Debug, Clone)]
pub struct Scope {
    caller: Caller,
    ancestors: Vec<String>,
    bounds: Vec<Bound>,
    limits: Limits,
    deadline: Instant,
}

impl Scope {
    pub fn root(caller: Caller, limits: Limits) -> Result<Self, String> {
        Self::root_at(caller, limits, Instant::now())
    }

    fn root_at(caller: Caller, limits: Limits, now: Instant) -> Result<Self, String> {
        let deadline = now.checked_add(limits.timeout).ok_or("delegation timeout overflow")?;
        let bounds = vec![Bound { run: caller.run.clone(), max_usd: limits.max_usd }];
        Ok(Self { caller, ancestors: Vec::new(), bounds, limits, deadline })
    }

    pub fn child(&self, agent: &str, run: &str, limits: Limits) -> Result<Self, String> {
        self.child_at(agent, run, limits, Instant::now())
    }

    fn child_at(&self, agent: &str, run: &str, limits: Limits, now: Instant) -> Result<Self, String> {
        let caller = Caller { agent: agent.into(), run: run.into(), ..self.caller.clone() };
        let mut ancestors = self.ancestors.clone();
        ancestors.push(self.caller.run.clone());
        let mut bounds = self.bounds.clone();
        bounds.push(Bound { run: run.into(), max_usd: limits.max_usd });
        let deadline = now.checked_add(limits.timeout).ok_or("delegation timeout overflow")?;
        Ok(Self { caller, ancestors, bounds, limits, deadline })
    }

    pub fn caller(&self) -> &Caller { &self.caller }
    pub fn ancestor_runs(&self) -> &[String] { &self.ancestors }
    pub fn bounds(&self) -> &[Bound] { &self.bounds }
    pub fn limits(&self) -> &Limits { &self.limits }
    pub fn deadline(&self) -> Instant { self.deadline }
    pub fn depth(&self) -> usize { self.ancestors.len() }

    pub fn check(&self) -> Result<(), String> { self.check_at(Instant::now()) }
    fn check_at(&self, _now: Instant) -> Result<(), String> { Ok(()) }

    pub fn reserve(&self, ledger: &Ledger, slug: &str, provider: &str, private: bool, bound: Tokens, batch: bool) -> Result<Reservation, String> {
        self.reserve_on(ledger, super::utc_day(super::now_secs()), slug, provider, private, bound, batch)
    }

    #[allow(clippy::too_many_arguments)]
    fn reserve_on(&self, ledger: &Ledger, day: String, slug: &str, provider: &str, private: bool, bound: Tokens, batch: bool) -> Result<Reservation, String> {
        self.check()?;
        ledger.reserve_on(day, slug, provider, private, bound, &self.caller, batch)
    }

    pub fn spending(&self, ledger: &Ledger) -> Result<f64, String> {
        let prices = Prices::in_force(&ledger.prices_path)?;
        if !ledger.dir.exists() { return Ok(0.0); }
        let mut spent = 0.0;
        for entry in std::fs::read_dir(&ledger.dir).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().and_then(|s| s.to_str()) != Some("jsonl") { continue; }
            let month = path.file_stem().and_then(|s| s.to_str()).ok_or("invalid month")?;
            spent += ledger.calls(&prices, month).0.iter()
                .filter(|c| c.line.caller.session == self.caller.session && c.line.caller.run == self.caller.run)
                .map(|c| c.cost.unwrap_or(0.0)).sum::<f64>();
        }
        Ok(spent)
    }
}

#[cfg(test)]
mod tests;
