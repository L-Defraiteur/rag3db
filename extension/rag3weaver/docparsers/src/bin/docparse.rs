//! Pipe-only worker for a host-owned resource-limited process. Never accepts a file path.
use docparsers::document::{read_document, Error, Kind, Limits};
use std::io::{Read, Write};
fn main() {
    let limits = Limits::default();
    let result = (|| {
        let kind = Kind::try_from(std::env::args().nth(1).as_deref().unwrap_or(""))?;
        let mut bytes = Vec::new();
        std::io::stdin()
            .take(limits.input_bytes as u64 + 1)
            .read_to_end(&mut bytes)
            .map_err(|e| Error::Invalid(e.to_string()))?;
        read_document(kind, &bytes, limits)
    })();
    let (ok, value) = match result {
        Ok(d) => (
            true,
            serde_json::json!({"status":if d.warnings.is_empty(){"extracted"}else{"partial"},"document":d}),
        ),
        Err(e) => (
            false,
            serde_json::json!({"status":"refused","error":e.to_string().chars().take(1024).collect::<String>()}),
        ),
    };
    if serde_json::to_writer(std::io::stdout().lock(), &value).is_err() {
        std::process::exit(2);
    }
    let _ = std::io::stdout().write_all(b"\n");
    if !ok {
        std::process::exit(1);
    }
}
