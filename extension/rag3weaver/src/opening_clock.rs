//! **The clock of an opening** (2 December 2026, ticket
//! 2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes: a reopening of 15 s said nothing
//! of where it went). The host starts it on its thread before it opens a backend; the opening marks its steps on the
//! same thread; the host reads them back. A mark with no clock started does nothing.

use std::cell::RefCell;
use std::time::Instant;

struct Clock {
    start: Instant,
    last: Instant,
    steps: Vec<(String, u64)>,
}

thread_local! {
    static CLOCK: RefCell<Option<Clock>> = const { RefCell::new(None) };
}

/// Starts the clock of an opening on this thread.
pub fn start() {
    let now = Instant::now();
    CLOCK.with(|c| *c.borrow_mut() = Some(Clock { start: now, last: now, steps: Vec::new() }));
}

/// The step that ends now, with the time since the previous mark.
pub fn mark(step: &str) {
    CLOCK.with(|c| {
        if let Some(clock) = c.borrow_mut().as_mut() {
            let now = Instant::now();
            clock.steps.push((step.to_string(), now.duration_since(clock.last).as_millis() as u64));
            clock.last = now;
        }
    });
}

/// The steps and the total since [`start`], the clock stopped; `None` without a clock.
pub fn finish() -> Option<(Vec<(String, u64)>, u64)> {
    CLOCK.with(|c| c.borrow_mut().take()).map(|clock| (clock.steps, clock.start.elapsed().as_millis() as u64))
}
