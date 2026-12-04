//! Proposed bounded contract over an already-authorized source.
//! No path, filesystem fallback, workbook parsing or contextual suggestion.
use std::io::{self, Read, Seek};
#[derive(Clone, Copy, Debug)]
pub struct ProbeLimits {
    pub max_read_bytes: usize,
    pub max_io_operations: usize,
    pub max_archive_entries: usize,
    pub max_xml_bytes: usize,
}
impl Default for ProbeLimits {
    fn default() -> Self {
        Self { max_read_bytes: 256 * 1024, max_io_operations: 128, max_archive_entries: 256, max_xml_bytes: 64 * 1024 }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownReason { NotRecognized, Incomplete, LimitReached }
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatProbe {
    /// Container metadata only; not a claim that every worksheet is valid.
    XlsxContainer { bytes_read: usize },
    Unknown { reason: UnknownReason, bytes_read: usize },
}
/// Contract stub published before implementation. Never recognizes a format yet.
pub fn probe_format<R: Read + Seek>(_source: &mut R, _limits: ProbeLimits) -> io::Result<FormatProbe> {
    Ok(FormatProbe::Unknown { reason: UnknownReason::NotRecognized, bytes_read: 0 })
}
