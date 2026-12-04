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
        Self {
            max_read_bytes: 256 * 1024,
            max_io_operations: 128,
            max_archive_entries: 256,
            max_xml_bytes: 64 * 1024,
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnknownReason {
    NotRecognized,
    Incomplete,
    LimitReached,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FormatProbe {
    /// Container metadata only; not a claim that every worksheet is valid.
    XlsxContainer { bytes_read: usize },
    Unknown {
        reason: UnknownReason,
        bytes_read: usize,
    },
}
struct Budget<'a, R> {
    source: &'a mut R,
    limits: ProbeLimits,
    bytes: usize,
    operations: usize,
    exhausted: bool,
}
impl<R> Budget<'_, R> {
    fn op(&mut self) -> io::Result<()> {
        if self.operations >= self.limits.max_io_operations {
            self.exhausted = true;
            return Err(io::Error::other("probe operation budget"));
        }
        self.operations += 1;
        Ok(())
    }
}
impl<R: Read> Read for Budget<'_, R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.op()?;
        let left = self.limits.max_read_bytes.saturating_sub(self.bytes);
        if left == 0 {
            self.exhausted = true;
            return Err(io::Error::other("probe byte budget"));
        }
        let size = buf.len().min(left);
        let n = self.source.read(&mut buf[..size])?;
        self.bytes += n;
        Ok(n)
    }
}
impl<R: Seek> Seek for Budget<'_, R> {
    fn seek(&mut self, pos: std::io::SeekFrom) -> io::Result<u64> {
        self.op()?;
        self.source.seek(pos)
    }
}
/// Recognize OOXML package metadata only, through the caller-authorized stream.
pub fn probe_format<R: Read + Seek>(
    source: &mut R,
    limits: ProbeLimits,
) -> io::Result<FormatProbe> {
    use crate::archive::Error;
    let unknown = |reason, bytes_read| FormatProbe::Unknown { reason, bytes_read };
    if [
        limits.max_read_bytes,
        limits.max_io_operations,
        limits.max_archive_entries,
        limits.max_xml_bytes,
    ]
    .contains(&0)
    {
        return Ok(unknown(UnknownReason::LimitReached, 0));
    }
    let mut r = Budget {
        source,
        limits,
        bytes: 0,
        operations: 0,
        exhausted: false,
    };
    let result = (|| -> crate::archive::Result<bool> {
        let mut signature = [0; 4];
        match r.read_exact(&mut signature) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(false),
            Err(e) => return Err(e.into()),
        };
        if signature != *b"PK\x03\x04" && signature != *b"PK\x05\x06" {
            return Ok(false);
        }
        let entries =
            crate::archive::directory(&mut r, limits.max_archive_entries, limits.max_read_bytes)?;
        let mut xml_left = limits.max_xml_bytes;
        let mut metadata = |name: &str| -> crate::archive::Result<Vec<crate::xml::Element>> {
            let e = entries
                .iter()
                .find(|e| e.name == name)
                .ok_or(Error::Unsupported)?;
            let bytes = crate::archive::part(&mut r, e, limits.max_read_bytes, xml_left)?;
            xml_left -= bytes.len();
            crate::xml::elements(&bytes)
        };
        let types = metadata("[Content_Types].xml")?;
        if types.first().is_none_or(|e| {
            e.name != "Types"
                || e.ns != "http://schemas.openxmlformats.org/package/2006/content-types"
        }) {
            return Ok(false);
        }
        let candidates:Vec<_>=types.iter().filter(|e|e.ns==types[0].ns&&e.name=="Override"&&e.attrs.get("ContentType").is_some_and(|s|s=="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml")).collect();
        if candidates.len() != 1 {
            return Ok(false);
        }
        let target = candidates[0]
            .attrs
            .get("PartName")
            .ok_or(Error::Invalid)?
            .trim_start_matches('/');
        if !crate::archive::safe_part(target) {
            return Err(Error::Invalid);
        }
        let rels = metadata("_rels/.rels")?;
        if rels.first().is_none_or(|e| {
            e.name != "Relationships"
                || e.ns != "http://schemas.openxmlformats.org/package/2006/relationships"
        }) {
            return Ok(false);
        }
        let links:Vec<_>=rels.iter().filter(|e|e.ns==rels[0].ns&&e.name=="Relationship"&&e.attrs.get("Type").is_some_and(|s|s=="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument")).collect();
        if links.len() != 1
            || links[0]
                .attrs
                .get("TargetMode")
                .is_some_and(|s| s != "Internal")
            || links[0]
                .attrs
                .get("Target")
                .is_none_or(|s| s.trim_start_matches('/') != target)
        {
            return Ok(false);
        }
        let book = metadata(target)?;
        Ok(book.first().is_some_and(|e| {
            e.name == "workbook"
                && e.ns == "http://schemas.openxmlformats.org/spreadsheetml/2006/main"
        }))
    })();
    Ok(match result {
        Ok(true) => FormatProbe::XlsxContainer {
            bytes_read: r.bytes,
        },
        Ok(false) => unknown(UnknownReason::NotRecognized, r.bytes),
        Err(_) if r.exhausted => unknown(UnknownReason::LimitReached, r.bytes),
        Err(Error::Limit) => unknown(UnknownReason::LimitReached, r.bytes),
        Err(Error::Io(e)) if e.kind() != io::ErrorKind::UnexpectedEof => return Err(e),
        Err(Error::Invalid) | Err(Error::Io(_)) => unknown(UnknownReason::Incomplete, r.bytes),
        Err(Error::Unsupported) => unknown(UnknownReason::NotRecognized, r.bytes),
    })
}
