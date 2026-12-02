//! **The declared schedules, played by the host** (2 December 2026; the contract is in [`crate::schedules`]): each
//! tick of the host's upkeep thread plays what is due on every backend it knows. A closed backend is opened for a
//! schedule due — its declaration read in its manifest on disk, its last occurrence as the host last saw it — then the
//! usual closing for inactivity applies. A backend held closed (`POST /backend/close` with a reason) stays closed.
use super::*;
use crate::schedules::{self, Schedule};
use jiff::Timestamp;

/// The key of a schedule in the host's memory of the last occurrences.
fn seen_key(manifest: &Path, name: &str) -> String {
    format!("{}\u{0}{name}", manifest.display())
}

/// Whether an occurrence of the schedule per account `s` may have fallen in `(since, now]` in some zone: every offset
/// from UTC−12 to UTC+14 by quarters of an hour, any day of the month when the accounts have their own.
fn may_be_due_in_some_zone(s: &Schedule, now: Timestamp, since: Timestamp) -> bool {
    let Ok(trigger) = s.trigger() else { return false };
    let trigger = match trigger {
        schedules::Trigger::At { time, days_of_week, .. } if s.accounts.as_ref().is_some_and(|a| a.day_of_month_field.is_some()) => {
            schedules::Trigger::At { time, days_of_week, days_of_month: Vec::new(), month_end: false }
        }
        t => t,
    };
    (-48..=56).any(|quarter: i32| {
        let Ok(offset) = jiff::tz::Offset::from_seconds(quarter * 15 * 60) else { return false };
        schedules::latest_due(&trigger, &jiff::tz::TimeZone::fixed(offset), now).is_some_and(|t| t > since)
    })
}

impl DaemonHost {
    /// **Plays the schedules due at `now`** on every backend the host knows ([`crate::backend::Backend::schedules_due`],
    /// its runs in the host's run registry, each one under the backend's slot while it plays). Called by the upkeep
    /// thread with the clock; a witness gives it its own. Returns a line per thing done or skipped.
    pub fn scheduled_rendezvous_due(&self, now: Timestamp) -> Vec<String> {
        let mut lines = Vec::new();
        let hosted: Vec<Arc<Hosted>> = self.backends.lock().unwrap_or_else(|p| p.into_inner()).values().cloned().collect();
        for h in hosted {
            // An opening or a closing holds the slot: at the next tick.
            let open = match h.backend.try_read() {
                Ok(slot) => slot.is_some(),
                Err(_) => continue,
            };
            if !open {
                if h.held_closed.lock().unwrap_or_else(|p| p.into_inner()).is_some() || !self.due_while_closed(&h.manifest, now) {
                    continue;
                }
                lines.push(format!("{} : fermé, ouvert pour un rendez-vous dû", h.manifest.display()));
            }
            let registry = self.background.clone();
            let played = self.with_backend(&h, |b| {
                b.set_schedule_registry(registry);
                let said = b.schedules_tick(now, &mut |run: crate::schedules::ScheduledRun| {
                    let h = h.clone();
                    b.submit_scheduled(run, move |r| {
                        let slot = h.backend.read().unwrap_or_else(|p| p.into_inner());
                        match slot.as_ref() {
                            Some(b) => b.play_scheduled(r),
                            None => Err(format!("{} : fermé avant l'exécution", h.manifest.display())),
                        }
                    });
                });
                // A schedule per account is remembered by this tick: its accounts are read only when it is open.
                let ticked: Vec<(String, Timestamp)> =
                    b.prepared().manifest.schedules.iter().filter(|s| s.accounts.is_some()).map(|s| (s.name.clone(), now)).collect();
                (said, b.schedule_lasts().into_iter().chain(ticked).collect::<Vec<_>>())
            });
            match played {
                Ok((said, lasts)) => {
                    lines.extend(said);
                    let mut seen = self.schedules_seen.lock().unwrap_or_else(|p| p.into_inner());
                    for (name, last) in lasts {
                        seen.insert(seen_key(&h.manifest, &name), last);
                    }
                }
                Err(e) => {
                    let line = format!("{} : rendez-vous non joués ({e})", h.manifest.display());
                    eprintln!("[rendez-vous] {line}");
                    lines.push(line);
                }
            }
        }
        lines
    }

    /// Whether a closed backend has a schedule due: one the host never saw, or whose last occurrence due is past the
    /// last it saw.
    fn due_while_closed(&self, manifest: &Path, now: Timestamp) -> bool {
        #[derive(serde::Deserialize)]
        struct OnDisk {
            #[serde(default)]
            timezone: Option<String>,
            #[serde(default)]
            schedules: Vec<Schedule>,
        }
        let Some(declared) = std::fs::read(manifest).ok().and_then(|b| serde_json::from_slice::<OnDisk>(&b).ok()) else { return false };
        let seen = self.schedules_seen.lock().unwrap_or_else(|p| p.into_inner());
        declared.schedules.iter().filter(|s| s.enabled).any(|s| {
            let last = seen.get(&seen_key(manifest, &s.name));
            if s.accounts.is_some() {
                // Its accounts' zones and days are unknown while it is closed: due as soon as an occurrence may have
                // fallen, in some zone and on some day, since the host last ticked it.
                return last.is_none_or(|last| may_be_due_in_some_zone(s, now, *last));
            }
            let (Ok(trigger), Ok(zone)) = (s.trigger(), s.zone(declared.timezone.as_deref())) else { return false };
            let Some(latest) = schedules::latest_due(&trigger, &zone.tz, now) else { return false };
            last.is_none_or(|last| latest > *last)
        })
    }
}
