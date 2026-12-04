use docparsers::format_probe::{probe_format, FormatProbe, ProbeLimits, UnknownReason};
use std::io::{self, Cursor, Read, Seek, SeekFrom};
const XLSX: &[u8] = include_bytes!("fixtures/stock.xlsx");
struct AuthorizedSource {
    input: Cursor<Vec<u8>>,
    limits: ProbeLimits,
    read: usize,
    operations: usize,
}
impl AuthorizedSource {
    fn new(bytes: &[u8], limits: ProbeLimits) -> Self {
        Self {
            input: Cursor::new(bytes.to_vec()),
            limits,
            read: 0,
            operations: 0,
        }
    }
    fn operation(&mut self) {
        assert!(
            self.operations < self.limits.max_io_operations,
            "source I/O operation budget exceeded"
        );
        self.operations += 1;
    }
}
impl Read for AuthorizedSource {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.operation();
        assert!(
            buf.len() <= self.limits.max_read_bytes - self.read,
            "read request exceeds remaining authorized byte budget"
        );
        let count = self.input.read(buf)?;
        self.read += count;
        Ok(count)
    }
}
impl Seek for AuthorizedSource {
    fn seek(&mut self, position: SeekFrom) -> io::Result<u64> {
        self.operation();
        self.input.seek(position)
    }
}
fn unknown(bytes: &[u8], limits: ProbeLimits, reason: UnknownReason) {
    let mut source = AuthorizedSource::new(bytes, limits);
    let result = probe_format(&mut source, limits).unwrap();
    assert_eq!(
        result,
        FormatProbe::Unknown {
            reason,
            bytes_read: source.read
        }
    );
}
#[test]
fn authorized_bytes_distinguish_xlsx_from_zip_names_truncation_and_limits() {
    let limits = ProbeLimits::default();
    // Genuine workbook. No filename enters the API: renaming it to .txt cannot
    // change recognition, and a .xlsx label cannot prove arbitrary text is XLSX.
    let mut source = AuthorizedSource::new(XLSX, limits);
    let found = probe_format(&mut source, limits).unwrap();
    eprintln!(
        "[format-probe-before] genuine XLSX: {found:?}; source_bytes={}; io={}",
        source.read, source.operations
    );
    assert!(
        matches!(found, FormatProbe::XlsxContainer { bytes_read } if bytes_read == source.read && bytes_read > 0),
        "real OOXML workbook must be recognized from authorized bytes, regardless of its name"
    );
    // Valid empty ZIP: EOCD with zero entries, no workbook.
    let mut empty_zip = [0u8; 22];
    empty_zip[..4].copy_from_slice(b"PK\x05\x06");
    unknown(&empty_zip, limits, UnknownReason::NotRecognized);
    unknown(
        b"ordinary text pretending to be invoice.xlsx",
        limits,
        UnknownReason::NotRecognized,
    );
    unknown(&XLSX[..XLSX.len() / 2], limits, UnknownReason::Incomplete);
    unknown(
        XLSX,
        ProbeLimits {
            max_read_bytes: 16,
            ..limits
        },
        UnknownReason::LimitReached,
    );
    unknown(
        XLSX,
        ProbeLimits {
            max_read_bytes: 0,
            max_io_operations: 0,
            ..limits
        },
        UnknownReason::LimitReached,
    );
    unknown(
        XLSX,
        ProbeLimits {
            max_archive_entries: 0,
            ..limits
        },
        UnknownReason::LimitReached,
    );
    unknown(
        XLSX,
        ProbeLimits {
            max_xml_bytes: 0,
            ..limits
        },
        UnknownReason::LimitReached,
    );
    struct Denied;
    impl Read for Denied {
        fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
    impl Seek for Denied {
        fn seek(&mut self, _: SeekFrom) -> io::Result<u64> {
            Err(io::ErrorKind::PermissionDenied.into())
        }
    }
    assert_eq!(
        probe_format(&mut Denied, limits).unwrap_err().kind(),
        io::ErrorKind::PermissionDenied,
        "no path fallback behind unavailable source"
    );
}
