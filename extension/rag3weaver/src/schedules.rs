//! **Declared schedules** (2 December 2026): graphs a backend plays on a timetable, declared in its manifest under
//! `schedules`, played by the backend itself ([`crate::backend::Backend::schedules_due`], mounted by
//! [`crate::backend::Backend::mount_schedules`]) or by the host that keeps it, which opens a closed backend for a
//! schedule that is due.
//!
//! What is computed here is pure: the declaration, its checks at load, the occurrences in a time zone, the count of
//! the occurrences missed, and the period a monthly occurrence bills. What runs is in [`ScheduledRun`].
//!
//! # The declaration
//!
//! ```json
//! "timezone": "Europe/Paris",
//! "schedules": [
//!   { "name": "monthly_bill", "graph": "bill", "at": "03:00", "days_of_month": [1],
//!     "params": { "plan": "pro" }, "catch_up": "once" },
//!   { "name": "sweep", "graph": "sweep", "every": "30m", "catch_up": "skip" }
//! ]
//! ```
//!
//! - `name`: unique in the backend; letters, digits, `_`, `-` and `.`.
//! - `graph`: a tool (a graph) declared by the backend, called by its name.
//! - exactly one of `at` (`"HH:MM"`, a time of day in the schedule's zone) and `every` (a fixed period: a number and
//!   `s`, `m`, `h`, `d` or `w`, as `"30m"`, `"1h"`, `"7d"`). An `every` counts fixed durations from
//!   1970-01-01T00:00:00Z, whatever the zone: `"1d"` falls at midnight UTC. A time of day is an `at`.
//! - with `at` only: `days_of_week` (`["mon", "tue", "wed", "thu", "fri", "sat", "sun"]`) and `days_of_month`
//!   (`[1, 15]`, 1 to 31). Given both, a day must match both. A day of the month a month lacks (31 in April) is not
//!   played that month.
//! - `timezone`: an IANA name. **The zone of a schedule** is, in this order, its own `timezone`, the backend's
//!   (`timezone` at the root of the manifest), then the host's (the system's, UTC on a server). The journal of each
//!   execution says the zone that was used.
//! - `params`: a JSON object given to the tool. The execution adds `scheduled_for`, the instant the occurrence was
//!   planned for (RFC 3339, UTC, `Z`), never the instant it runs; and for an `at` with `days_of_month`,
//!   `period_start` and `period_end`, the first and last days (ISO dates in the schedule's zone) of the month before
//!   the occurrence. A catch-up on the 3rd bills the month the occurrence of the 1st was for. These keys are given
//!   only when the tool declares them, or when its input schema admits other keys.
//! - `catch_up`: `"once"` (default) or `"skip"`; see below.
//! - `enabled`: `true` by default.
//! - `per: "account"`, with `accounts`: the schedule is declined **once per account** (see below).
//!
//! A declaration at fault (no trigger or two, an unknown zone, a period that does not read, a `graph` that names no
//! declared tool, an unknown key) is refused when the manifest loads, with its reason.
//!
//! # Per account
//!
//! ```json
//! { "name": "invoice", "graph": "bill", "at": "00:00", "days_of_month": [1], "per": "account",
//!   "accounts": { "entity": "Account", "id_field": "_uuid", "timezone_field": "timezone",
//!                 "filter": { "must_not": [ { "field": { "key": "state", "value": "closed" } } ] },
//!                 "day_of_month_field": "billing_day" } }
//! ```
//!
//! - `accounts.entity`: a declared entity; `id_field` (default `_uuid`) names an account; `timezone_field` (optional)
//!   gives an account its zone; `filter` (optional) is a filter condition, the form the declared reads and searches
//!   take (`field`, `must`, `should`, `must_not`, operators `eq`, `neq`, `lt`, `gte`…), each comparing **a field with a
//!   value**: two fields of the account cannot be compared with each other; `day_of_month_field` (optional, `at`
//!   only) gives an account its own day of the month, which takes the place of `days_of_month` — a 31 falls on the
//!   last day of a shorter month (the 28th or 29th in February).
//! - **The zone of an account** is its `timezone_field`; empty or unknown, the general order (the schedule's, the
//!   backend's, the system's), and the journal says so with the zone used. An `every` counts fixed durations whatever
//!   the zone; its journal still says the account's.
//! - **One read per tick**: the entity is read once, with the filter, for the ids, zones and days; the declinations
//!   due are computed from it at once, their last occurrences read and written in one pass over the catalog. There is
//!   no timer per account. An account that appeared since the last tick is taken; an account that left the `filter`
//!   is no longer played.
//! - **Each declination** has its key `schedule_last:<name>:<account>`, its catch-up and its « never two at once »,
//!   as a schedule of its own. An account seen for the first time sets its reference and catches nothing up.
//! - The graph receives `account` (the id) besides `scheduled_for`, and, with a day of the month, `period_start` and
//!   `period_end` of the calendar month before the occurrence, in the account's zone. `ScheduleFailed` carries the
//!   account.
//! - A host does not know the accounts of a closed backend: it opens it for a schedule per account as soon as an
//!   occurrence may be due in some zone (every offset from UTC−12 to UTC+14, by quarters of an hour; any day when a
//!   day of the account is declared) since its last tick of it.
//!
//! # When it plays
//!
//! At each tick, the **last occurrence due** (the most recent ≤ now, computed in the schedule's zone with
//! [`jiff::Zoned`]) is compared with the last occurrence played, kept in the backend's catalog under the meta key
//! `schedule_last:<name>` as an instant in UTC: it survives a stop. A schedule seen for the first time plays nothing
//! of what came before it: its reference is the last occurrence due at that moment.
//!
//! - **Catch-up**: when several occurrences were missed (a host stopped, a backend closed), `once` plays **one** run
//!   for all of them (the most recent; the journal says how many were folded into it), and `skip` plays none. A
//!   `skip` occurrence plays only if it is the only one due since the last and is at most [`SKIP_GRACE`] late.
//!   Either way the last occurrence moves to the most recent due.
//! - **Changes of the clock**: an `at` that does not exist that day (spring forward) or exists twice (fall back)
//!   plays **exactly once**, by jiff's `compatible` rule (RFC 5545, as Temporal): in a gap, the time after the gap
//!   (02:30 on the day Paris jumps from 02:00 to 03:00 plays at 03:30 CEST); in a fold, the first of the two (02:30
//!   CEST, not 02:30 CET). Each day has one occurrence at most, by construction.
//! - **Never two at once**: when the previous execution of the same schedule on the same backend still runs, the
//!   occurrence is not launched; it is noted « sautée : la précédente tourne encore », and the last occurrence moves
//!   anyway.
//! - **Traced**: each execution is a background run in the run registry (stoppable, visible: handle `schedule-<name>`,
//!   tool the graph, caller `schedule:<name>`), and its end is kept there with the schedule's name, the occurrence,
//!   the zone, the caller, the duration and the outcome. A failure also publishes
//!   [`crate::events::Event::ScheduleFailed`] on the backend's bus (topic `schedules`), to which a declared reaction can
//!   answer. The model calls of the run are attributed to `schedule:<name>` in the spending ledger, never as a
//!   human's, on the run's thread (a node a graph runs on a thread of its own does not carry the attribution: the
//!   ledger's caller is a thread-local).
//! - **A bounded pool**: the executions due go into the backend's queue, and at most `schedule_concurrency` of them
//!   (at the root of the manifest, for the whole backend; 4 by default) play at once, the others waiting their turn.
//!   A thousand accounts due at the same midnight are a queue of a thousand, not a thousand threads. An execution
//!   queued is never lost by a later tick: its declination counts as running from the moment it is queued, so it is
//!   neither queued twice nor relaunched. When the backend shuts down, what has not started is not played: its end
//!   says `not_played`, and the journal says how many were dropped; what plays ends on its own. Its last occurrence
//!   has moved already, so a dropped execution is not caught up.
//! - **No one's rights**: an execution's caller is `by: {kind: "schedule", client: "schedule:<name>", name}`, never
//!   `human`. Every guard treats it as an agent: a writing tool on a backend whose agent does not write the main tree
//!   (`workspace.task_writes`) is refused to it. What a schedule may do is said by the backend's declaration (its
//!   tools' policies, its workspace), not by its caller.
use std::collections::{HashMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use jiff::civil::{Date, Time, Weekday};
use jiff::tz::TimeZone;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

/// The prefix of the meta key that keeps the last occurrence played: `schedule_last:<name>[:<account>]`.
pub const LAST_KEY_PREFIX: &str = "schedule_last:";

/// How late a `catch_up: "skip"` occurrence may still play.
pub const SKIP_GRACE: std::time::Duration = std::time::Duration::from_secs(10 * 60);

/// How many executions a backend keeps in memory ([`crate::backend::Backend::schedule_history`]).
const HISTORY_KEPT: usize = 256;

/// What a schedule does with the occurrences missed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CatchUp {
    /// One run for all the occurrences missed.
    #[default]
    Once,
    /// None.
    Skip,
}

/// The accounts a schedule `per: "account"` is declined on (see the module).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Accounts {
    pub entity: String,
    #[serde(default = "Accounts::uuid")]
    pub id_field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone_field: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<crate::filter::FilterCondition>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_of_month_field: Option<String>,
}

impl Accounts {
    fn uuid() -> String {
        "_uuid".into()
    }

    /// The fields one read returns: the id, then the zone and the day when declared.
    pub fn fields(&self) -> Vec<&str> {
        std::iter::once(self.id_field.as_str()).chain(self.timezone_field.as_deref()).chain(self.day_of_month_field.as_deref()).collect()
    }
}

/// An account as one read gives it.
#[derive(Debug, Clone, PartialEq)]
pub struct Account {
    pub id: String,
    pub timezone: Option<String>,
    pub day_of_month: Option<i64>,
}

/// A schedule, as the manifest declares it (see the module).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Schedule {
    pub name: String,
    pub graph: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub every: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days_of_week: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub days_of_month: Vec<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
    #[serde(default, skip_serializing_if = "Map::is_empty")]
    pub params: Map<String, Value>,
    #[serde(default)]
    pub catch_up: CatchUp,
    #[serde(default = "Schedule::yes")]
    pub enabled: bool,
    /// `"account"`: declined once per account of `accounts`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub accounts: Option<Accounts>,
}

/// When a schedule falls.
#[derive(Debug, Clone, PartialEq)]
pub enum Trigger {
    /// `month_end`: a day past the month's last falls on its last (an account's own day).
    At { time: Time, days_of_week: Vec<Weekday>, days_of_month: Vec<i8>, month_end: bool },
    Every { seconds: i64 },
}

/// The zone a schedule's occurrences are computed in, and the name the journal says.
#[derive(Debug, Clone)]
pub struct Zone {
    pub tz: TimeZone,
    pub name: String,
}

impl Schedule {
    fn yes() -> bool {
        true
    }

    /// Its trigger, read.
    pub fn trigger(&self) -> Result<Trigger, String> {
        match (&self.at, &self.every) {
            (None, None) => Err("ni `at` ni `every` : il en faut exactement un".into()),
            (Some(_), Some(_)) => Err("`at` et `every` à la fois : il en faut exactement un".into()),
            (Some(at), None) => {
                let time = parse_at(at)?;
                let days_of_week = self.days_of_week.iter().map(|d| parse_weekday(d)).collect::<Result<Vec<_>, _>>()?;
                let days_of_month = self
                    .days_of_month
                    .iter()
                    .map(|d| if (1..=31).contains(d) { Ok(*d as i8) } else { Err(format!("days_of_month : {d} n'est pas un jour du mois (1 à 31)")) })
                    .collect::<Result<Vec<_>, _>>()?;
                Ok(Trigger::At { time, days_of_week, days_of_month, month_end: false })
            }
            (None, Some(every)) => {
                if !self.days_of_week.is_empty() || !self.days_of_month.is_empty() {
                    return Err("days_of_week et days_of_month vont avec `at`, pas avec `every`".into());
                }
                Ok(Trigger::Every { seconds: parse_every(every)? })
            }
        }
    }

    /// Its trigger for an account whose own day of the month is `day` (it takes the place of `days_of_month`, and a day
    /// past the month's last falls on its last). An unreadable day is the declared trigger, said by the error.
    pub fn trigger_for(&self, day: Option<i64>) -> Result<Trigger, String> {
        match (self.trigger()?, day) {
            (Trigger::At { time, days_of_week, .. }, Some(d)) => {
                if !(1..=31).contains(&d) {
                    return Err(format!("le jour du mois du compte, {d}, n'est pas un jour (1 à 31)"));
                }
                Ok(Trigger::At { time, days_of_week, days_of_month: vec![d as i8], month_end: true })
            }
            (t, _) => Ok(t),
        }
    }

    /// The zone of an account: its own when it reads, else the general order; the name says the fallback.
    pub fn zone_of_account(&self, account: &Account, backend_timezone: Option<&str>) -> Result<Zone, String> {
        match account.timezone.as_deref().map(str::trim) {
            Some(name) if !name.is_empty() => match zone_named(name) {
                Ok(tz) => Ok(Zone { tz, name: name.to_string() }),
                Err(_) => {
                    let z = self.zone(backend_timezone)?;
                    Ok(Zone { name: format!("{} (le fuseau du compte, « {name} », ne se lit pas)", z.name), tz: z.tz })
                }
            },
            _ => {
                let z = self.zone(backend_timezone)?;
                Ok(Zone { name: format!("{} (le compte n'a pas de fuseau)", z.name), tz: z.tz })
            }
        }
    }

    /// Its zone: its own `timezone`, else the backend's, else the host's.
    pub fn zone(&self, backend_timezone: Option<&str>) -> Result<Zone, String> {
        match self.timezone.as_deref().or(backend_timezone) {
            Some(name) => Ok(Zone { tz: zone_named(name)?, name: name.to_string() }),
            None => {
                let tz = TimeZone::system();
                let name = tz.iana_name().map(str::to_string).unwrap_or_else(|| "système (sans nom IANA)".into());
                Ok(Zone { tz, name })
            }
        }
    }

    /// The meta key of its last occurrence played; `account` is the declination per account to come.
    pub fn last_key(&self, account: Option<&str>) -> String {
        match account {
            Some(a) => format!("{LAST_KEY_PREFIX}{}:{a}", self.name),
            None => format!("{LAST_KEY_PREFIX}{}", self.name),
        }
    }
}

/// A time zone by its IANA name.
pub fn zone_named(name: &str) -> Result<TimeZone, String> {
    TimeZone::get(name).map_err(|e| format!("fuseau « {name} » inconnu ({e})"))
}

fn parse_at(at: &str) -> Result<Time, String> {
    let b = at.as_bytes();
    let shape = b.len() == 5 && b[2] == b':' && b.iter().enumerate().all(|(i, c)| i == 2 || c.is_ascii_digit());
    if !shape {
        return Err(format!("at « {at} » : HH:MM attendu"));
    }
    format!("{at}:00").parse::<Time>().map_err(|e| format!("at « {at} » : {e} (HH:MM attendu)"))
}

fn parse_weekday(d: &str) -> Result<Weekday, String> {
    Ok(match d {
        "mon" => Weekday::Monday,
        "tue" => Weekday::Tuesday,
        "wed" => Weekday::Wednesday,
        "thu" => Weekday::Thursday,
        "fri" => Weekday::Friday,
        "sat" => Weekday::Saturday,
        "sun" => Weekday::Sunday,
        _ => return Err(format!("days_of_week : « {d} » n'est pas un jour (mon, tue, wed, thu, fri, sat, sun)")),
    })
}

/// A period: a positive number and `s`, `m`, `h`, `d` or `w`; in seconds.
pub fn parse_every(every: &str) -> Result<i64, String> {
    let refuse = || format!("every « {every} » : une période attendue, un nombre et s, m, h, d ou w (« 30m », « 1h », « 7d »)");
    let unit = every.chars().last().ok_or_else(refuse)?;
    let n: i64 = every[..every.len() - unit.len_utf8()].parse().map_err(|_| refuse())?;
    let per = match unit {
        's' => 1,
        'm' => 60,
        'h' => 3600,
        'd' => 86_400,
        'w' => 7 * 86_400,
        _ => return Err(refuse()),
    };
    if n <= 0 {
        return Err(refuse());
    }
    n.checked_mul(per).ok_or_else(refuse)
}

/// **The checks at load**: each schedule reads, names a declared tool, and its name is unique.
pub fn validate(
    schedules: &[Schedule],
    backend_timezone: Option<&str>,
    declared_tool: impl Fn(&str) -> bool,
    declared_entity: impl Fn(&str) -> bool,
) -> Result<(), String> {
    if let Some(name) = backend_timezone {
        zone_named(name).map_err(|e| format!("timezone : {e}"))?;
    }
    let mut seen = std::collections::BTreeSet::new();
    for (i, s) in schedules.iter().enumerate() {
        let at = |e: String| format!("schedules[{i}] « {} » : {e}", s.name);
        let name_ok = !s.name.is_empty() && s.name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.'));
        if !name_ok {
            return Err(at("un nom fait de lettres, de chiffres, de _, de - et de . est attendu".into()));
        }
        if !seen.insert(s.name.as_str()) {
            return Err(at("ce nom est déjà celui d'un autre rendez-vous".into()));
        }
        match (s.per.as_deref(), &s.accounts) {
            (None, None) => {}
            (None, Some(_)) => return Err(at("`accounts` va avec per: \"account\"".into())),
            (Some("account"), None) => return Err(at("per: \"account\" demande `accounts` (entity, id_field, timezone_field…)".into())),
            (Some("account"), Some(a)) => {
                if !declared_entity(&a.entity) {
                    return Err(at(format!("accounts.entity « {} » n'est pas une entité déclarée", a.entity)));
                }
                for f in a.fields() {
                    if !crate::filter::is_valid_identifier(f) {
                        return Err(at(format!("accounts : « {f} » n'est pas un nom de champ")));
                    }
                }
                if a.day_of_month_field.is_some() && s.at.is_none() {
                    return Err(at("accounts.day_of_month_field va avec `at`, pas avec `every`".into()));
                }
            }
            (Some(per), _) => return Err(at(format!("per « {per} » inconnu ; seul \"account\" est connu"))),
        }
        s.trigger().map_err(at)?;
        s.zone(backend_timezone).map_err(at)?;
        if !declared_tool(&s.graph) {
            return Err(at(format!("graph « {} » ne nomme aucun outil déclaré par ce backend", s.graph)));
        }
    }
    Ok(())
}

impl Trigger {
    fn matches(&self, date: Date) -> bool {
        match self {
            Trigger::At { days_of_week, days_of_month, month_end, .. } => {
                let last = *month_end && date.day() == date.days_in_month() && days_of_month.iter().any(|d| *d > date.day());
                (days_of_week.is_empty() || days_of_week.contains(&date.weekday())) && (days_of_month.is_empty() || days_of_month.contains(&date.day()) || last)
            }
            Trigger::Every { .. } => true,
        }
    }

    /// The instant of an `at` on `date` in `tz`, by the `compatible` rule (see the module).
    fn instant_on(time: Time, tz: &TimeZone, date: Date) -> Option<Timestamp> {
        tz.to_ambiguous_zoned(date.to_datetime(time)).compatible().ok().map(|z| z.timestamp())
    }
}

/// How many days back an `at` is looked for: enough for a Friday the 13th, or a 31st on a Monday.
const DAYS_BACK: usize = 3_000;

/// **The last occurrence due**: the most recent ≤ `now`, in `tz`. `None` when none falls in the days looked at.
pub fn latest_due(trigger: &Trigger, tz: &TimeZone, now: Timestamp) -> Option<Timestamp> {
    match trigger {
        Trigger::Every { seconds } => Timestamp::from_second(now.as_second().div_euclid(*seconds) * seconds).ok(),
        Trigger::At { time, .. } => {
            let mut date = now.to_zoned(tz.clone()).date();
            for _ in 0..DAYS_BACK {
                if trigger.matches(date) {
                    if let Some(t) = Trigger::instant_on(*time, tz, date).filter(|t| *t <= now) {
                        return Some(t);
                    }
                }
                date = date.yesterday().ok()?;
            }
            None
        }
    }
}

/// **How many occurrences fall in `(after, upto]`**, in `tz`.
pub fn occurrences_between(trigger: &Trigger, tz: &TimeZone, after: Timestamp, upto: Timestamp) -> u64 {
    if upto <= after {
        return 0;
    }
    match trigger {
        Trigger::Every { seconds } => (upto.as_second().div_euclid(*seconds) - after.as_second().div_euclid(*seconds)).max(0) as u64,
        Trigger::At { time, .. } => {
            let first = after.to_zoned(tz.clone()).date().yesterday().unwrap_or(Date::MIN);
            let mut date = upto.to_zoned(tz.clone()).date();
            let mut n = 0;
            for _ in 0..1_000_000 {
                if date < first {
                    break;
                }
                if trigger.matches(date) && Trigger::instant_on(*time, tz, date).is_some_and(|t| t > after && t <= upto) {
                    n += 1;
                }
                let Ok(d) = date.yesterday() else { break };
                date = d;
            }
            n
        }
    }
}

/// **The month an occurrence bills**: for an `at` with `days_of_month`, the first and last days of the month before
/// the occurrence's date in `tz`.
pub fn billed_period(trigger: &Trigger, tz: &TimeZone, occurrence: Timestamp) -> Option<(Date, Date)> {
    match trigger {
        Trigger::At { days_of_month, .. } if !days_of_month.is_empty() => {
            let end = occurrence.to_zoned(tz.clone()).date().first_of_month().yesterday().ok()?;
            Some((end.first_of_month(), end))
        }
        _ => None,
    }
}

/// **The arguments of an execution**: the declared `params`, then the account, `scheduled_for` and the billed period, each only
/// when the tool's input schema declares it or admits other keys.
pub fn arguments(schedule: &Schedule, trigger: &Trigger, zone: &Zone, scheduled_for: Timestamp, account: Option<&str>, input_schema: Option<&Value>) -> Value {
    let admits = |key: &str| match input_schema {
        None => true,
        Some(s) => s["properties"].get(key).is_some() || s.get("additionalProperties") != Some(&Value::Bool(false)),
    };
    let mut args = schedule.params.clone();
    if let Some(a) = account.filter(|_| admits("account")) {
        args.insert("account".into(), json!(a));
    }
    if admits("scheduled_for") {
        args.insert("scheduled_for".into(), json!(scheduled_for.to_string()));
    }
    if let Some((start, end)) = billed_period(trigger, &zone.tz, scheduled_for) {
        if admits("period_start") {
            args.insert("period_start".into(), json!(start.to_string()));
        }
        if admits("period_end") {
            args.insert("period_end".into(), json!(end.to_string()));
        }
    }
    Value::Object(args)
}

/// What a backend keeps of its schedules while it is open: the executions alive, the last ones finished, the
/// registry its runs go to, and the thread that ticks when it is mounted.
#[derive(Default)]
pub struct ScheduleState {
    pub(crate) running: Mutex<HashMap<String, Arc<AtomicBool>>>,
    pub(crate) history: Arc<Mutex<VecDeque<Value>>>,
    pub(crate) registry: Mutex<Option<Arc<crate::dataflow::background::Registry>>>,
    pub(crate) ticker: Mutex<Option<Ticker>>,
    /// How many reads of accounts the ticks made (one per schedule per account and per tick).
    pub(crate) account_reads: std::sync::atomic::AtomicU64,
    /// The pool its executions play in.
    pub(crate) pool: Arc<RunPool>,
    /// A gate the witnesses hold closed to keep an execution alive: every execution's, or one account's.
    #[cfg(all(test, feature = "rag3db-native"))]
    pub(crate) gate: Mutex<Option<(Arc<Gate>, Option<String>)>>,
    /// What the witnesses observe of the executions while they play.
    #[cfg(all(test, feature = "rag3db-native"))]
    pub(crate) probe: Arc<Probe>,
}

/// **What the witnesses observe**: how many executions play at once, the most seen, how many times each account
/// played, and how long each play is held (to make them overlap).
#[cfg(all(test, feature = "rag3db-native"))]
#[derive(Default)]
pub struct Probe {
    pub live: std::sync::atomic::AtomicUsize,
    pub most: std::sync::atomic::AtomicUsize,
    pub played: Mutex<HashMap<String, usize>>,
    pub hold_ms: std::sync::atomic::AtomicU64,
}

/// The thread of [`crate::backend::Backend::mount_schedules`].
pub struct Ticker {
    pub(crate) stop: Arc<AtomicBool>,
    pub(crate) thread: std::thread::JoinHandle<()>,
}

impl Ticker {
    /// Stops it, and waits for it unless this is its own thread (a backend whose last owner was the ticker drops
    /// there).
    pub(crate) fn stop(self) {
        self.stop.store(true, Ordering::SeqCst);
        if self.thread.thread().id() != std::thread::current().id() {
            let _ = self.thread.join();
        }
    }
}

/// A gate an execution waits at before it plays (the witnesses).
#[cfg(all(test, feature = "rag3db-native"))]
#[derive(Default)]
pub struct Gate {
    open: Mutex<bool>,
    cv: std::sync::Condvar,
}

#[cfg(all(test, feature = "rag3db-native"))]
impl Gate {
    pub fn open(&self) {
        *self.open.lock().unwrap_or_else(|p| p.into_inner()) = true;
        self.cv.notify_all();
    }
    fn wait(&self) {
        let mut open = self.open.lock().unwrap_or_else(|p| p.into_inner());
        while !*open {
            open = self.cv.wait(open).unwrap_or_else(|p| p.into_inner());
        }
    }
}

impl ScheduleState {
    /// The registry its runs go to: the one posed ([`crate::backend::Backend::set_schedule_registry`]), else the
    /// process's.
    pub(crate) fn registry(&self) -> Arc<crate::dataflow::background::Registry> {
        self.registry.lock().unwrap_or_else(|p| p.into_inner()).clone().unwrap_or_else(crate::dataflow::background::registry)
    }

    /// Whether the previous execution under `key` still runs.
    pub(crate) fn alive(&self, key: &str) -> bool {
        self.running.lock().unwrap_or_else(|p| p.into_inner()).get(key).is_some_and(|r| r.load(Ordering::SeqCst))
    }
}

/// **One execution of a schedule**, inscribed in the run registry when it is built; [`ScheduledRun::execute`] plays
/// it and writes its end.
pub struct ScheduledRun {
    pub name: String,
    /// The account of a declination per account.
    pub account: Option<String>,
    pub graph: String,
    pub args: Value,
    pub scheduled_for: Timestamp,
    pub timezone: String,
    /// The occurrences missed and folded into this one (0: on time).
    pub folded: u64,
    /// The backend, as the journal names it.
    pub backend: String,
    /// **Its caller**: `{kind: "schedule", client: "schedule:<name>", name}`, never `human` — a schedule runs with no
    /// one, and every guard reading `by.kind == "human"` treats it as an agent.
    pub by: Value,
    /// Its handle in the registry, without `#`.
    pub handle: String,
    running: Arc<AtomicBool>,
    cancelled: Arc<AtomicBool>,
    pub(crate) observed: Arc<Mutex<Vec<String>>>,
    registry: Arc<crate::dataflow::background::Registry>,
    history: Arc<Mutex<VecDeque<Value>>>,
    bus: crate::events::EventBus,
    #[cfg(all(test, feature = "rag3db-native"))]
    gate: Option<Arc<Gate>>,
    #[cfg(all(test, feature = "rag3db-native"))]
    probe: Arc<Probe>,
}

/// What the tick knows of an occurrence to launch.
pub(crate) struct Launch<'a> {
    pub schedule: &'a Schedule,
    pub account: Option<String>,
    pub key: String,
    pub args: Value,
    pub scheduled_for: Timestamp,
    pub zone: &'a Zone,
    pub folded: u64,
    pub backend: String,
    pub bus: crate::events::EventBus,
    pub runs_in_flight: crate::dataflow::RunsInFlight,
}

impl ScheduledRun {
    /// Inscribes the execution in the registry (alive from now on, stoppable) and marks its schedule as running.
    pub(crate) fn inscribe(state: &ScheduleState, l: Launch<'_>) -> Self {
        use crate::dataflow::background::{Entry, Kind};
        let registry = state.registry();
        let handle = registry.free_handle(&match &l.account {
            Some(a) => format!("schedule-{}-{a}", l.schedule.name),
            None => format!("schedule-{}", l.schedule.name),
        });
        let running = Arc::new(AtomicBool::new(true));
        let cancelled = Arc::new(AtomicBool::new(false));
        let observed: Arc<Mutex<Vec<String>>> = Default::default();
        state.running.lock().unwrap_or_else(|p| p.into_inner()).insert(l.key.clone(), running.clone());
        let message = format!(
            "rendez-vous « {} »{} · occurrence {} · fuseau {}{}",
            l.schedule.name,
            l.account.as_deref().map(|a| format!(" · compte {a}")).unwrap_or_default(),
            l.scheduled_for,
            l.zone.name,
            if l.folded > 0 { format!(" · {} occurrence(s) manquée(s) jouée(s) en une", l.folded) } else { String::new() }
        );
        let (alive, stop) = {
            let (r, c, o, flight) = (running.clone(), cancelled.clone(), observed.clone(), l.runs_in_flight.clone());
            (
                Box::new(move || r.load(Ordering::SeqCst)) as Box<dyn Fn() -> bool + Send + Sync>,
                Box::new(move || {
                    c.store(true, Ordering::SeqCst);
                    for run in o.lock().unwrap_or_else(|p| p.into_inner()).iter() {
                        let _ = flight.stop(run, "schedule");
                    }
                }) as Box<dyn Fn() + Send + Sync>,
            )
        };
        registry.insert(
            &handle,
            Entry::new(Kind::Graph, format!("#{handle}"), None, Some(format!("schedule:{}", l.schedule.name)), l.schedule.graph.clone(), message, alive, stop, None),
        );
        Self {
            name: l.schedule.name.clone(),
            account: l.account.clone(),
            graph: l.schedule.graph.clone(),
            args: l.args,
            scheduled_for: l.scheduled_for,
            timezone: l.zone.name.clone(),
            folded: l.folded,
            backend: l.backend,
            by: json!({ "kind": "schedule", "client": format!("schedule:{}", l.schedule.name), "name": l.schedule.name }),
            handle,
            running,
            cancelled,
            observed,
            registry,
            history: state.history.clone(),
            bus: l.bus,
            #[cfg(all(test, feature = "rag3db-native"))]
            gate: state
                .gate
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .clone()
                .filter(|(_, only)| only.is_none() || *only == l.account)
                .map(|(g, _)| g),
            #[cfg(all(test, feature = "rag3db-native"))]
            probe: state.probe.clone(),
        }
    }

    /// **Not played**: its turn will not come (`why`). Its end says so, in the registry, the history and the journal;
    /// nothing is published on the bus, nothing failed.
    pub(crate) fn abandon(self, why: &str) {
        let end = json!({
            "schedule": self.name,
            "account": self.account,
            "backend": self.backend,
            "by": self.by,
            "graph": self.graph,
            "handle": format!("#{}", self.handle),
            "scheduled_for": self.scheduled_for.to_string(),
            "timezone": self.timezone,
            "folded": self.folded,
            "outcome": "not_played",
            "error": format!("pas joué : {why}"),
        });
        eprintln!(
            "[rendez-vous] {} · « {} »{} · occurrence {} : pas jouée, {why}",
            self.backend,
            self.name,
            self.account.as_deref().map(|a| format!(" · compte {a}")).unwrap_or_default(),
            self.scheduled_for
        );
        {
            let mut h = self.history.lock().unwrap_or_else(|p| p.into_inner());
            h.push_back(end.clone());
            while h.len() > HISTORY_KEPT {
                h.pop_front();
            }
        }
        self.registry.keep_end(&self.handle, None, end);
        self.registry.remove(&self.handle);
        self.running.store(false, Ordering::SeqCst);
    }

    /// **Plays it** by `play` (the tool call on its backend), then writes its end: in the registry (kept, read by
    /// `end_of`), in the backend's history, in the journal; a failure is also published as `ScheduleFailed`.
    pub fn execute(self, play: impl FnOnce(&ScheduledRun) -> Result<Value, String>) {
        #[cfg(all(test, feature = "rag3db-native"))]
        if let Some(g) = &self.gate {
            g.wait();
        }
        let started = Timestamp::now();
        let t0 = std::time::Instant::now();
        let outcome = {
            let _who = crate::usage_ledger::attribute(crate::usage_ledger::Caller {
                agent: format!("schedule:{}", self.name),
                session: format!("schedule:{}", self.backend),
                run: self.handle.clone(),
                human: false,
            });
            if self.cancelled.load(Ordering::SeqCst) {
                Err("arrêté avant de partir".to_string())
            } else {
                #[cfg(all(test, feature = "rag3db-native"))]
                let _probed = {
                    struct Leave(Arc<Probe>);
                    impl Drop for Leave {
                        fn drop(&mut self) {
                            self.0.live.fetch_sub(1, Ordering::SeqCst);
                        }
                    }
                    let now = self.probe.live.fetch_add(1, Ordering::SeqCst) + 1;
                    self.probe.most.fetch_max(now, Ordering::SeqCst);
                    *self.probe.played.lock().unwrap_or_else(|p| p.into_inner()).entry(self.account.clone().unwrap_or_default()).or_default() += 1;
                    std::thread::sleep(std::time::Duration::from_millis(self.probe.hold_ms.load(Ordering::SeqCst)));
                    Leave(self.probe.clone())
                };
                play(&self)
            }
        };
        let ms = t0.elapsed().as_millis() as u64;
        let mut end = json!({
            "schedule": self.name,
            "account": self.account,
            "backend": self.backend,
            "by": self.by,
            "graph": self.graph,
            "handle": format!("#{}", self.handle),
            "scheduled_for": self.scheduled_for.to_string(),
            "timezone": self.timezone,
            "folded": self.folded,
            "started_at": started.to_string(),
            "ms": ms,
        });
        match &outcome {
            Ok(v) => {
                // The tool's result, and the run of its graph, out of the call's envelope.
                end["outcome"] = json!("ok");
                end["result"] = v.get("result").cloned().unwrap_or_else(|| v.clone());
                if let Some(run) = v.get("run") {
                    end["run"] = run.clone();
                }
            }
            Err(e) => {
                end["outcome"] = json!(if self.cancelled.load(Ordering::SeqCst) { "stopped" } else { "error" });
                end["error"] = json!(e);
            }
        }
        eprintln!(
            "[rendez-vous] {} · « {} »{} · occurrence {} (fuseau {}) · {} ms · {}",
            self.backend,
            self.name,
            self.account.as_deref().map(|a| format!(" · compte {a}")).unwrap_or_default(),
            self.scheduled_for,
            self.timezone,
            ms,
            match &outcome {
                Ok(_) => "joué".to_string(),
                Err(e) => format!("échec : {e}"),
            }
        );
        if let Err(error) = &outcome {
            self.bus.emit(crate::events::Event::ScheduleFailed {
                name: self.name.clone(),
                account: self.account.clone(),
                scheduled_for: self.scheduled_for.to_string(),
                error: error.clone(),
            });
        }
        {
            let mut h = self.history.lock().unwrap_or_else(|p| p.into_inner());
            h.push_back(end.clone());
            while h.len() > HISTORY_KEPT {
                h.pop_front();
            }
        }
        self.registry.keep_end(&self.handle, None, end);
        self.registry.remove(&self.handle);
        self.running.store(false, Ordering::SeqCst);
    }
}

/// The default bound of a backend's pool (`schedule_concurrency`).
pub const DEFAULT_CONCURRENCY: usize = 4;

/// What plays an execution once its turn comes.
type Play = Box<dyn FnOnce(&ScheduledRun) -> Result<Value, String> + Send>;

/// **The pool of a backend's executions** (3 December 2026): the executions due go into its queue, and at most
/// `schedule_concurrency` workers empty it, each playing one execution after the other. An execution queued is never
/// lost by a later tick: its declination stays « running » (never queued twice) until it has played. Closed when the
/// backend shuts down: what has not started is not played, and its end says so.
#[derive(Default)]
pub struct RunPool {
    inner: Mutex<PoolInner>,
}

#[derive(Default)]
struct PoolInner {
    queue: VecDeque<(ScheduledRun, Play)>,
    workers: usize,
    closed: bool,
}

impl RunPool {
    /// Queues `run`, and starts a worker when fewer than `bound` work.
    pub(crate) fn submit(self: &Arc<Self>, bound: usize, run: ScheduledRun, play: impl FnOnce(&ScheduledRun) -> Result<Value, String> + Send + 'static) {
        let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
        if inner.closed {
            drop(inner);
            run.abandon("le backend s'arrête");
            return;
        }
        inner.queue.push_back((run, Box::new(play)));
        if inner.workers >= bound.max(1) {
            return;
        }
        inner.workers += 1;
        drop(inner);
        let pool = self.clone();
        if let Err(e) = std::thread::Builder::new().name("rendez-vous".into()).spawn(move || pool.work()) {
            // The queue keeps the execution: the next worker started takes it.
            self.inner.lock().unwrap_or_else(|p| p.into_inner()).workers -= 1;
            eprintln!("[rendez-vous] un fil du pool ne démarre pas ({e}) : l'exécution attend en file");
        }
    }

    /// A worker: the queue's executions one after the other, until it is empty.
    fn work(&self) {
        loop {
            let job = {
                let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
                match inner.queue.pop_front() {
                    Some(job) => job,
                    None => {
                        inner.workers -= 1;
                        return;
                    }
                }
            };
            let (run, play) = job;
            run.execute(play);
        }
    }

    /// How many executions wait their turn.
    pub fn queued(&self) -> usize {
        self.inner.lock().unwrap_or_else(|p| p.into_inner()).queue.len()
    }

    /// **Closes the pool**: the executions not started are not played (their end says so, in the journal too); those
    /// playing end on their own. Returns how many were dropped.
    pub(crate) fn close(&self) -> usize {
        let dropped: Vec<(ScheduledRun, Play)> = {
            let mut inner = self.inner.lock().unwrap_or_else(|p| p.into_inner());
            inner.closed = true;
            inner.queue.drain(..).collect()
        };
        let n = dropped.len();
        for (run, _) in dropped {
            run.abandon("le backend s'arrête");
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(time: &str) -> Trigger {
        Trigger::At { time: parse_at(time).unwrap(), days_of_week: vec![], days_of_month: vec![], month_end: false }
    }

    #[test]
    fn a_period_reads_and_a_bad_one_is_refused() {
        assert_eq!(parse_every("30m"), Ok(1800));
        assert_eq!(parse_every("7d"), Ok(7 * 86_400));
        for bad in ["", "m", "0h", "-1h", "1y", "1.5h", "h1"] {
            assert!(parse_every(bad).is_err(), "{bad}");
        }
        assert!(parse_at("3:00").is_err() && parse_at("25:00").is_err() && parse_at("03:00").is_ok());
    }

    #[test]
    fn the_last_occurrence_due_is_the_most_recent_before_now_in_its_zone() {
        let paris = zone_named("Europe/Paris").unwrap();
        let now: Timestamp = "2026-11-16T01:59:00Z".parse().unwrap(); // 02:59 in Paris
        assert_eq!(latest_due(&at("03:00"), &paris, now).unwrap().to_string(), "2026-11-15T02:00:00Z");
        let now: Timestamp = "2026-11-16T02:01:00Z".parse().unwrap();
        assert_eq!(latest_due(&at("03:00"), &paris, now).unwrap().to_string(), "2026-11-16T02:00:00Z");
        let after: Timestamp = "2026-11-13T02:00:00Z".parse().unwrap();
        assert_eq!(occurrences_between(&at("03:00"), &paris, after, now), 3);
    }
}
