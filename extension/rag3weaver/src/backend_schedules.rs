//! **The declared schedules of a backend** (2 December 2026; the declaration and the computation are in
//! [`crate::schedules`]): the tick that decides what is due, the execution of a run on this backend, and the thread
//! that ticks for a backend opened as a library.
use super::*;
use crate::schedules::{self, CatchUp, Launch, ScheduledRun, Ticker, LAST_KEY_PREFIX, SKIP_GRACE};
use crate::connection::CypherValue;
use jiff::Timestamp;

/// How often [`Backend::mount_schedules`] ticks.
pub const SCHEDULE_TICK: std::time::Duration = std::time::Duration::from_secs(30);

/// How long a tick waits for the catalog before leaving its schedules to the next.
const CATALOG_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

thread_local! {
    /// The runs the graphs of a scheduled call start in this thread, so that its stop reaches them.
    static RUNS_OF_CALL: std::cell::RefCell<Option<Arc<Mutex<Vec<String>>>>> = const { std::cell::RefCell::new(None) };
}

/// One declination of a schedule: the schedule itself, or one of its accounts, with its trigger and its zone.
struct Declination {
    account: Option<String>,
    trigger: schedules::Trigger,
    zone: schedules::Zone,
}

/// The account a line speaks of, if any.
fn who(d: &Declination) -> String {
    d.account.as_deref().map(|a| format!("compte {a} : ")).unwrap_or_default()
}

/// Notes `run` for the scheduled call of this thread, if there is one.
pub(super) fn note_run(run: &str) {
    RUNS_OF_CALL.with(|c| {
        if let Some(o) = c.borrow().as_ref() {
            o.lock().unwrap_or_else(|p| p.into_inner()).push(run.to_string());
        }
    });
}

impl Backend {
    /// **The run registry its scheduled runs go to**: the host poses its own; without it, the process's.
    pub fn set_schedule_registry(&self, registry: Arc<crate::dataflow::background::Registry>) {
        *self.schedules.registry.lock().unwrap_or_else(|p| p.into_inner()) = Some(registry);
    }

    /// The last occurrence of the schedule `name` taken into account (played, skipped or folded), kept in the catalog.
    pub fn schedule_last(&self, name: &str) -> Option<Timestamp> {
        let cat = self.catalog.lock().unwrap_or_else(|p| p.into_inner());
        cat.read_meta_key(&format!("{LAST_KEY_PREFIX}{name}")).ok().flatten()?.parse().ok()
    }

    /// The last occurrence of the schedule `name` for the account `account` (a schedule `per: "account"`).
    pub fn schedule_last_of(&self, name: &str, account: &str) -> Option<Timestamp> {
        let cat = self.catalog.lock().unwrap_or_else(|p| p.into_inner());
        cat.read_meta_key(&format!("{LAST_KEY_PREFIX}{name}:{account}")).ok().flatten()?.parse().ok()
    }

    /// The last occurrences of all its declared schedules that have one (not those per account: one per account).
    pub fn schedule_lasts(&self) -> Vec<(String, Timestamp)> {
        self.prepared().manifest.schedules.iter().filter(|s| s.accounts.is_none()).filter_map(|s| Some((s.name.clone(), self.schedule_last(&s.name)?))).collect()
    }

    /// **The executions finished** since it opened, oldest first (at most the last 256): each one's schedule,
    /// occurrence, zone, duration and outcome, as the registry keeps its end.
    pub fn schedule_history(&self) -> Vec<Value> {
        self.schedules.history.lock().unwrap_or_else(|p| p.into_inner()).iter().cloned().collect()
    }

    /// **Plays what is due at `now`** ([`crate::schedules`]): for each schedule enabled, its last occurrence due
    /// against the last played, the catch-up, « never two at once »; each execution launched is a background run, put
    /// in the backend's bounded pool ([`Self::submit_scheduled`]). Returns a line per thing done or skipped, also said in
    /// the journal.
    pub fn schedules_due(self: &Arc<Self>, now: Timestamp) -> Vec<String> {
        // The queue holds the backend weakly: a backend dropped closes its pool, and its queue is not played.
        let me = Arc::downgrade(self);
        self.schedules_tick(now, &mut |run: ScheduledRun| {
            let b = me.clone();
            self.submit_scheduled(run, move |r| match b.upgrade() {
                Some(b) => b.play_scheduled(r),
                None => Err("le backend est fermé".to_string()),
            });
        })
    }

    /// **Puts an execution in the backend's pool** (bounded by `schedule_concurrency`, 4 by default); `play` plays it
    /// when its turn comes.
    pub(crate) fn submit_scheduled(&self, run: ScheduledRun, play: impl FnOnce(&ScheduledRun) -> Result<Value, String> + Send + 'static) {
        let bound = self.prepared().manifest.schedule_concurrency.unwrap_or(schedules::DEFAULT_CONCURRENCY);
        self.schedules.pool.submit(bound, run, play);
    }

    /// How many executions wait their turn in its pool.
    pub fn schedules_queued(&self) -> usize {
        self.schedules.pool.queued()
    }

    /// **Closes its pool** (the backend shuts down): the executions queued and not started are not played, and the
    /// journal says how many.
    pub(crate) fn close_schedules(&self) {
        let dropped = self.schedules.pool.close();
        if dropped > 0 {
            eprintln!("[rendez-vous] {} : {dropped} exécution(s) en file non jouée(s), le backend s'arrête", self.prepared().manifest.name);
        }
    }

    /// The tick of [`Self::schedules_due`], each execution given to `launch` (the host plays it under its slot).
    pub(crate) fn schedules_tick(&self, now: Timestamp, launch: &mut dyn FnMut(ScheduledRun)) -> Vec<String> {
        let prepared = self.prepared();
        let manifest = &prepared.manifest;
        let mut lines = Vec::new();
        for s in manifest.schedules.iter().filter(|s| s.enabled) {
            let say = |l: String| format!("{} · « {} » : {l}", manifest.name, s.name);
            let declinations = match &s.accounts {
                None => match (s.trigger(), s.zone(manifest.timezone.as_deref())) {
                    (Ok(trigger), Ok(zone)) => vec![Declination { account: None, trigger, zone }],
                    (Err(e), _) | (_, Err(e)) => {
                        lines.push(say(e));
                        continue;
                    }
                },
                Some(accounts) => match self.declinations_per_account(s, accounts, manifest.timezone.as_deref()) {
                    Ok((d, said)) => {
                        lines.extend(said.into_iter().map(&say));
                        d
                    }
                    Err(e) => {
                        lines.push(say(e));
                        continue;
                    }
                },
            };
            self.tick_declinations(&prepared, s, declinations, now, &mut lines, launch);
        }
        for l in &lines {
            eprintln!("[rendez-vous] {l}");
        }
        lines
    }

    /// **The declinations of a schedule per account**, from **one** read of its accounts (the filter applied by the
    /// read): each account with its trigger (its own day of the month) and its zone (its own, else the general order).
    /// Returns them with what is to be said of the accounts left aside.
    fn declinations_per_account(
        &self,
        s: &crate::schedules::Schedule,
        accounts: &crate::schedules::Accounts,
        backend_timezone: Option<&str>,
    ) -> Result<(Vec<Declination>, Vec<String>), String> {
        let rows = {
            let cat = self.catalog_for_schedules().ok_or("le catalogue est tenu : les comptes au pas suivant")?;
            self.schedules.account_reads.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            cat.rows_where(&accounts.entity, accounts.filter.as_ref(), &accounts.fields()).map_err(|e| format!("les comptes ne se lisent pas : {e}"))?
        };
        let text = |v: Option<&CypherValue>| -> Option<String> {
            match v? {
                CypherValue::String(s) => Some(s.clone()),
                CypherValue::Int(i) => Some(i.to_string()),
                _ => None,
            }
        };
        let (mut declinations, mut said, mut without_id) = (Vec::new(), Vec::new(), 0usize);
        for row in rows {
            let Some(id) = text(row.get(&accounts.id_field)).filter(|i| !i.is_empty()) else {
                without_id += 1;
                continue;
            };
            let day = accounts.day_of_month_field.as_ref().and_then(|f| match row.get(f) {
                Some(CypherValue::Int(d)) => Some(*d),
                Some(CypherValue::Float(d)) if d.fract() == 0.0 => Some(*d as i64),
                Some(CypherValue::String(d)) => d.trim().parse().ok(),
                _ => None,
            });
            let account = crate::schedules::Account { id, timezone: accounts.timezone_field.as_ref().and_then(|f| text(row.get(f))), day_of_month: day };
            match (s.trigger_for(account.day_of_month), s.zone_of_account(&account, backend_timezone)) {
                (Ok(trigger), Ok(zone)) => declinations.push(Declination { account: Some(account.id), trigger, zone }),
                (Err(e), _) | (_, Err(e)) => said.push(format!("compte {} laissé : {e}", account.id)),
            }
        }
        if without_id > 0 {
            said.push(format!("{without_id} compte(s) sans `{}` lisible, laissé(s)", accounts.id_field));
        }
        Ok((declinations, said))
    }

    /// **What is due among `declinations`** at `now`: their last occurrences read in one pass (one key, or every key
    /// of the schedule's accounts by its prefix), moved to the latest due before anything is launched — a stop in
    /// between loses an execution, it never plays one twice —, then the catch-up and « never two at once » for each.
    fn tick_declinations(
        &self,
        prepared: &PreparedBackend,
        s: &crate::schedules::Schedule,
        declinations: Vec<Declination>,
        now: Timestamp,
        lines: &mut Vec<String>,
        launch: &mut dyn FnMut(ScheduledRun),
    ) {
        let backend = prepared.manifest.name.clone();
        let say = |l: String| format!("{backend} · « {} » : {l}", s.name);
        let due: Vec<(Declination, Timestamp)> =
            declinations.into_iter().filter_map(|d| schedules::latest_due(&d.trigger, &d.zone.tz, now).map(|t| (d, t))).collect();
        if due.is_empty() {
            return;
        }
        let per_account = s.accounts.is_some();
        let mut to_launch: Vec<(Declination, Timestamp, Timestamp, String, crate::events::EventBus)> = Vec::new();
        let mut first_seen = 0usize;
        {
            let Some(cat) = self.catalog_for_schedules() else {
                lines.push(say("le catalogue est tenu : au pas suivant".into()));
                return;
            };
            let lasts: HashMap<String, Timestamp> = if per_account {
                cat.meta_par_prefixe(&format!("{LAST_KEY_PREFIX}{}:", s.name)).unwrap_or_default().into_iter().filter_map(|(k, v)| Some((k, v.parse().ok()?))).collect()
            } else {
                let key = s.last_key(None);
                cat.read_meta_key(&key).ok().flatten().and_then(|v| v.parse().ok()).map(|t| (key, t)).into_iter().collect()
            };
            for (d, latest) in due {
                let key = s.last_key(d.account.as_deref());
                let last = lasts.get(&key).copied();
                if last.is_some_and(|l| latest <= l) {
                    continue;
                }
                if let Err(e) = cat.persist_meta_key(&key, &latest.to_string()) {
                    lines.push(say(format!("{}la dernière occurrence ne s'écrit pas ({e}) : rien n'est joué", who(&d))));
                    continue;
                }
                match last {
                    None if per_account => first_seen += 1,
                    None => lines.push(say(format!("première lecture : référence posée à {latest} (fuseau {}), rien d'avant n'est rattrapé", d.zone.name))),
                    Some(last) => to_launch.push((d, latest, last, key, cat.event_bus())),
                }
            }
        }
        if first_seen > 0 {
            lines.push(say(format!("{first_seen} compte(s) vu(s) pour la première fois : leur référence est posée, rien d'avant n'est rattrapé")));
        }
        for (d, latest, last, key, bus) in to_launch {
            let missed = schedules::occurrences_between(&d.trigger, &d.zone.tz, last, latest).max(1);
            let folded = missed - 1;
            if s.catch_up == CatchUp::Skip && (missed > 1 || now.as_second() - latest.as_second() > SKIP_GRACE.as_secs() as i64) {
                lines.push(say(format!(
                    "{}catch_up skip : {missed} occurrence(s) manquée(s), aucune jouée ; la dernière occurrence est posée à {latest} (fuseau {})",
                    who(&d),
                    d.zone.name
                )));
                continue;
            }
            if self.schedules.alive(&key) {
                lines.push(say(format!("{}occurrence {latest} sautée : la précédente tourne encore (fuseau {})", who(&d), d.zone.name)));
                continue;
            }
            let args = schedules::arguments(s, &d.trigger, &d.zone, latest, d.account.as_deref(), prepared.tool_schemas.get(&s.graph));
            let run = ScheduledRun::inscribe(
                &self.schedules,
                Launch {
                    schedule: s,
                    account: d.account.clone(),
                    key,
                    args,
                    scheduled_for: latest,
                    zone: &d.zone,
                    folded,
                    backend: backend.clone(),
                    bus,
                    runs_in_flight: self.runs_in_flight.clone(),
                },
            );
            lines.push(say(format!(
                "{}occurrence {latest} lancée (fuseau {}){} — #{}",
                who(&d),
                d.zone.name,
                if folded > 0 { format!(", {missed} occurrences manquées jouées en une") } else { String::new() },
                run.handle
            )));
            launch(run);
        }
    }

    /// The catalog, waited for at most [`CATALOG_WAIT`].
    fn catalog_for_schedules(&self) -> Option<std::sync::MutexGuard<'_, Catalog>> {
        let t0 = std::time::Instant::now();
        loop {
            match self.catalog.try_lock() {
                Ok(c) => return Some(c),
                Err(std::sync::TryLockError::Poisoned(p)) => return Some(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) if t0.elapsed() >= CATALOG_WAIT => return None,
                Err(std::sync::TryLockError::WouldBlock) => std::thread::sleep(std::time::Duration::from_millis(10)),
            }
        }
    }

    /// **Plays one execution on this backend**: its tool called by name with its arguments, the runs its graphs start
    /// noted so that its stop reaches them. **A schedule runs with no one**: the call is never a human's, and every
    /// guard treats it as an agent's (`task_writes` refuses its writing tool on the main tree; the declaration of the
    /// backend, not the caller, is what allows a write).
    pub(crate) fn play_scheduled(&self, run: &ScheduledRun) -> Result<Value, String> {
        struct Restore(Option<Arc<Mutex<Vec<String>>>>);
        impl Drop for Restore {
            fn drop(&mut self) {
                RUNS_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
            }
        }
        let _restore = Restore(RUNS_OF_CALL.with(|c| c.replace(Some(run.observed.clone()))));
        self.call(&run.graph, run.args.clone())
    }

    /// **Mounts the schedules** of a backend opened as a library: a thread that calls
    /// [`Self::schedules_due`] every [`SCHEDULE_TICK`], stopped when the backend shuts down. Without a schedule
    /// declared, or already mounted: nothing, and `false`. A host does not mount it: its own thread ticks.
    pub fn mount_schedules(self: &Arc<Self>) -> bool {
        self.mount_schedules_every(SCHEDULE_TICK)
    }

    /// [`Self::mount_schedules`] at another interval.
    pub fn mount_schedules_every(self: &Arc<Self>, every: std::time::Duration) -> bool {
        if self.prepared().manifest.schedules.is_empty() {
            return false;
        }
        let mut slot = self.schedules.ticker.lock().unwrap_or_else(|p| p.into_inner());
        if slot.is_some() {
            return false;
        }
        let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
        let (weak, stopping) = (Arc::downgrade(self), stop.clone());
        let thread = std::thread::Builder::new().name("rendez-vous".into()).spawn(move || {
            let step = std::time::Duration::from_millis(50).min(every);
            let mut waited = every;
            while !stopping.load(std::sync::atomic::Ordering::SeqCst) {
                if waited >= every {
                    waited = std::time::Duration::ZERO;
                    let Some(b) = weak.upgrade() else { break };
                    b.schedules_due(Timestamp::now());
                }
                std::thread::sleep(step);
                waited += step;
            }
        });
        match thread {
            Ok(thread) => {
                *slot = Some(Ticker { stop, thread });
                true
            }
            Err(e) => {
                eprintln!("[rendez-vous] le fil ne démarre pas : {e}");
                false
            }
        }
    }

    /// Stops the thread of [`Self::mount_schedules`], if it runs; the executions under way end on their own.
    pub fn stop_schedules(&self) {
        let ticker = self.schedules.ticker.lock().unwrap_or_else(|p| p.into_inner()).take();
        if let Some(t) = ticker {
            t.stop();
        }
    }
}
