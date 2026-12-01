//! **A trial's cap** (Lucie, 30 Nov 2026: « 5 euros d'essai gratuit, uniquement pour cet usage, pas pour contraindre
//! nos démos »). Off by default: only an instance whose configuration holds `templates/billing/trial.json` is on trial,
//! and nothing is shipped under that name. The table says `{cap, currency, eur_per_usd, since}`: what the whole
//! instance may spend, in the trial's currency, since `since` (seconds), at the ledger's prices converted by
//! `eur_per_usd`; a call to a model of this machine or the next, free for the user, counts at its tariff when the
//! table gives it one: on a trial instance, hosted by us, a private address is our own GPU (validated 1 Dec 2026). The
//! table is documented in `templates/billing/README.md`. Past the cap, the step in progress finishes and no other starts: the task stops with « essai
//! épuisé », in both currencies.

use serde::Deserialize;

use super::DaemonHost;

const TRIAL: &str = "templates/billing/trial.json";

#[derive(Deserialize)]
struct Trial {
    cap: f64,
    currency: String,
    eur_per_usd: f64,
    #[serde(default)]
    since: u64,
}

impl DaemonHost {
    /// `None` when the instance is not on trial or its trial still holds; else what to say, the task stopping. A trial
    /// table that cannot be read stops all the same: a trial instance never spends without its cap.
    pub(crate) fn trial_exhausted(&self) -> Option<String> {
        let path = self.racines_de_code().ok()?.config.join(TRIAL);
        let text = std::fs::read_to_string(&path).ok()?;
        let t: Trial = match serde_json::from_str(&text) {
            Ok(t) => t,
            Err(e) => return Some(format!("essai épuisé : la table d'essai {} ne se lit pas ({e}), et une instance d'essai ne dépense pas sans son plafond", path.display())),
        };
        let ledger = crate::usage_ledger::user_ledger();
        let prices = match crate::usage_ledger::Prices::in_force(&ledger.prices_path) {
            Ok(p) => p,
            Err(e) => return Some(format!("essai épuisé : les prix ne se lisent pas ({e}), et une instance d'essai ne dépense pas sans les compter")),
        };
        let spent = super::journal::spent_since(&ledger, &prices, None, t.since.saturating_mul(1000), true);
        let local = spent * t.eur_per_usd;
        (local >= t.cap).then(|| {
            format!(
                "essai épuisé : {local:.2} {cur} dépensés sur les {cap:.2} {cur} de l'essai ({spent:.2} {usd}) ; la tâche s'arrête après son pas",
                cur = t.currency,
                cap = t.cap,
                usd = prices.currency
            )
        })
    }
}
