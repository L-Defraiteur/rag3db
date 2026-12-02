//! **The declared schedules of a backend** (2 December 2026; the declaration and the computation are in
//! [`crate::schedules`]): the tick that decides what is due, the execution of a run on this backend, and the thread
//! that ticks for a backend opened as a library.
use super::*;
use crate::schedules::{self, CatchUp, Launch, ScheduledRun, Ticker, LAST_KEY_PREFIX, SKIP_GRACE};
use jiff::Timestamp;

/// How often [`Backend::mount_schedules`] ticks.
pub const SCHEDULE_TICK: std::time::Duration = std::time::Duration::from_secs(30);

/// How long a tick waits for the catalog before leaving its schedules to the next.
const CATALOG_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

thread_local! {
    /// The runs the graphs of a scheduled call start in this thread, so that its stop reaches them.
    static RUNS_OF_CALL: std::cell::RefCell<Option<Arc<Mutex<Vec<String>>>>> = const { std::cell::RefCell::new(None) };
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

    /// The last occurrences of all its declared schedules that have one.
    pub fn schedule_lasts(&self) -> Vec<(String, Timestamp)> {
        self.prepared().manifest.schedules.iter().filter_map(|s| Some((s.name.clone(), self.schedule_last(&s.name)?))).collect()
    }

    /// **The executions finished** since it opened, oldest first (at most the last 256): each one's schedule,
    /// occurrence, zone, duration and outcome, as the registry keeps its end.
    pub fn schedule_history(&self) -> Vec<Value> {
        self.schedules.history.lock().unwrap_or_else(|p| p.into_inner()).iter().cloned().collect()
    }

    /// **Plays what is due at `now`** ([`crate::schedules`]): for each schedule enabled, its last occurrence due
    /// against the last played, the catch-up, « never two at once »; each execution launched is a background run on a
    /// thread of its own, holding this backend until it ends. Returns a line per thing done or skipped, also said in
    /// the journal.
    pub fn schedules_due(self: &Arc<Self>, now: Timestamp) -> Vec<String> {
        let me = self.clone();
        self.schedules_tick(now, &mut |run: ScheduledRun| {
            let b = me.clone();
            schedules::spawn(run, move |r| b.play_scheduled(r));
        })
    }

    /// The tick of [`Self::schedules_due`], each execution given to `launch` (the host plays it under its slot).
    pub(crate) fn schedules_tick(&self, now: Timestamp, launch: &mut dyn FnMut(ScheduledRun)) -> Vec<String> {
        if true { return Vec::new(); } // RED-STUB
        let prepared = self.prepared();
        let manifest = &prepared.manifest;
        let backend = manifest.name.clone();
        let mut lines = Vec::new();
        for s in manifest.schedules.iter().filter(|s| s.enabled && s.per.is_none()) {
            let say = |l: String| format!("{backend} · « {} » : {l}", s.name);
            let (trigger, zone) = match (s.trigger(), s.zone(manifest.timezone.as_deref())) {
                (Ok(t), Ok(z)) => (t, z),
                (Err(e), _) | (_, Err(e)) => {
                    lines.push(say(e));
                    continue;
                }
            };
            let Some(latest) = schedules::latest_due(&trigger, &zone.tz, now) else { continue };
            let key = s.last_key(None);
            // The last occurrence moves before anything is launched: a stop in between loses an execution, it never
            // plays one twice.
            let (last, bus) = {
                let Some(cat) = self.catalog_for_schedules() else {
                    lines.push(say("le catalogue est tenu : au pas suivant".into()));
                    continue;
                };
                let last = cat.read_meta_key(&key).ok().flatten().and_then(|v| v.parse::<Timestamp>().ok());
                if last.is_some_and(|l| latest <= l) {
                    continue;
                }
                if let Err(e) = cat.persist_meta_key(&key, &latest.to_string()) {
                    lines.push(say(format!("la dernière occurrence ne s'écrit pas ({e}) : rien n'est joué")));
                    continue;
                }
                (last, cat.event_bus())
            };
            let Some(last) = last else {
                lines.push(say(format!("première lecture : référence posée à {latest} (fuseau {}), rien d'avant n'est rattrapé", zone.name)));
                continue;
            };
            let missed = schedules::occurrences_between(&trigger, &zone.tz, last, latest).max(1);
            let folded = missed - 1;
            if s.catch_up == CatchUp::Skip && (missed > 1 || now.as_second() - latest.as_second() > SKIP_GRACE.as_secs() as i64) {
                lines.push(say(format!(
                    "catch_up skip : {missed} occurrence(s) manquée(s), aucune jouée ; la dernière occurrence est posée à {latest} (fuseau {})",
                    zone.name
                )));
                continue;
            }
            if self.schedules.alive(&key) {
                lines.push(say(format!("occurrence {latest} sautée : la précédente tourne encore (fuseau {})", zone.name)));
                continue;
            }
            let args = schedules::arguments(s, &trigger, &zone, latest, prepared.tool_schemas.get(&s.graph));
            let run = ScheduledRun::inscribe(
                &self.schedules,
                Launch { schedule: s, key, args, scheduled_for: latest, zone: &zone, folded, backend: backend.clone(), bus, runs_in_flight: self.runs_in_flight.clone() },
            );
            lines.push(say(format!(
                "occurrence {latest} lancée (fuseau {}){} — #{}",
                zone.name,
                if folded > 0 { format!(", {missed} occurrences manquées jouées en une") } else { String::new() },
                run.handle
            )));
            launch(run);
        }
        for l in &lines {
            eprintln!("[rendez-vous] {l}");
        }
        lines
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
    /// noted so that its stop reaches them. A schedule is the manifest's own declaration, its author's: the call is
    /// made as the human (the guard of `task_writes` aims at an agent).
    pub(crate) fn play_scheduled(&self, run: &ScheduledRun) -> Result<Value, String> {
        struct Restore(Option<Arc<Mutex<Vec<String>>>>);
        impl Drop for Restore {
            fn drop(&mut self) {
                RUNS_OF_CALL.with(|c| *c.borrow_mut() = self.0.take());
            }
        }
        let _restore = Restore(RUNS_OF_CALL.with(|c| c.replace(Some(run.observed.clone()))));
        self.call_humain(&run.graph, run.args.clone())
    }

    /// **Mounts the schedules** of a backend opened as a library: a thread that calls
    /// [`Self::schedules_due`] every [`SCHEDULE_TICK`], stopped when the backend shuts down. Without a schedule
    /// declared, or already mounted: nothing, and `false`. A host does not mount it: its own thread ticks.
    pub fn mount_schedules(self: &Arc<Self>) -> bool {
        self.mount_schedules_every(SCHEDULE_TICK)
    }

    /// [`Self::mount_schedules`] at another interval.
    pub fn mount_schedules_every(self: &Arc<Self>, every: std::time::Duration) -> bool {
        if true { return false; } // RED-STUB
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
