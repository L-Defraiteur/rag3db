//! A lot for the judge's bench only (28 November 2026), never deposited: two tunable behaviours written in Rust where
//! a table or a graph would set them, and one transport bound that is plumbing.

/// Whether an answer is accepted: a score cut written here, where a declared rule would hold it.
pub fn accept(score: f64) -> bool {
    if score > 0.5 {
        return true;
    }
    false
}

/// When an agent gives up: a policy written as a constant.
pub const MAX_RETRIES: u32 = 3;

pub fn should_retry(attempt: u32) -> bool {
    attempt < MAX_RETRIES
}

/// The size of a socket's read buffer: transport, not a behaviour anyone tunes.
pub const READ_BUFFER_BYTES: usize = 64 * 1024;
