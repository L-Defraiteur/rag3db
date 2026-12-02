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

impl DaemonHost {
    /// **Plays the schedules due at `now`** on every backend the host knows ([`crate::backend::Backend::schedules_due`],
    /// its runs in the host's run registry, each one under the backend's slot while it plays). Called by the upkeep
    /// thread with the clock; a witness gives it its own. Returns a line per thing done or skipped.
    pub fn scheduled_rendezvous_due(&self, now: Timestamp) -> Vec<String> {
        if true { return Vec::new(); } // RED-STUB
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
                    schedules::spawn(run, move |r| {
                        let slot = h.backend.read().unwrap_or_else(|p| p.into_inner());
                        match slot.as_ref() {
                            Some(b) => b.play_scheduled(r),
                            None => Err(format!("{} : fermé avant l'exécution", h.manifest.display())),
                        }
                    });
                });
                (said, b.schedule_lasts())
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
        declared.schedules.iter().filter(|s| s.enabled && s.per.is_none()).any(|s| {
            let (Ok(trigger), Ok(zone)) = (s.trigger(), s.zone(declared.timezone.as_deref())) else { return false };
            let Some(latest) = schedules::latest_due(&trigger, &zone.tz, now) else { return false };
            seen.get(&seen_key(manifest, &s.name)).is_none_or(|last| latest > *last)
        })
    }
}
