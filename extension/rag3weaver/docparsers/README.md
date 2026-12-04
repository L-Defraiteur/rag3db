# docparsers

Reads a document into a typed representation of what it holds, and interprets nothing. Spreadsheets come first:
`read_xlsx(path)` gives a `Workbook`, whose sheets are listed in the file's order. Each sheet holds:

- its non-empty cells, each at its zero-based row and column, with:
  - its value and its type of origin;
  - its formula and the formula's cached value;
  - bold;
  - its number format;
  - its hyperlink;
- its merged regions.

What a column means, and what a value is worth, is left to the reader of this representation.

## Dependencies and their licenses

All of them are permissive: Apache, MIT, BSD, or equivalent. This list was read on 29 November 2026 in each crate's
`Cargo.toml`, at its exact version.

| Crate | Version | License | Pulled by |
|---|---|---|---|
| calamine | 0.38.0 | MIT | docparsers |
| serde | (already in use) | MIT OR Apache-2.0 | docparsers |
| zip | 9.9.0 | MIT | calamine |
| quick-xml | 0.42.0 | MIT | calamine |
| atoi_simd | 0.18.1 | MIT OR Apache-2.0 | calamine |
| codepage | 0.1.3 | Apache-2.0 OR MIT | calamine |
| fast-float2 | 0.2.4 | MIT OR Apache-2.0 | calamine |
| debug_unsafe | 0.1.4 | MIT OR Apache-2.0 | atoi_simd |
| constant_time_eq | 0.6.2 | CC0-1.0 OR MIT-0 OR Apache-2.0 | zip |
| nix | 0.32.0 | MIT | zip |
| typed-path | 0.13.0 | MIT OR Apache-2.0 | zip |
| zeroize | 1.9.2 (from 1.8.2) | Apache-2.0 OR MIT | zip 9.9 requires it |
| zeroize_derive | 1.5.0 | Apache-2.0 OR MIT | zeroize |

## Bounded recognition on an authorized stream

`format_probe::probe_format(&mut source, ProbeLimits::default())` accepts
`Read + Seek`, never a pathname. The caller must enforce source access before
supplying it; an unavailable remote byte source must not fall back to local disk.
It recognizes XLSX **container metadata**, not worksheet validity: ZIP directory,
content type, root office-document relationship and workbook XML. It never parses
worksheet cells, calls a model or recommends a tool. XLSM and other formats are
not classified as XLSX by this probe.

Default bounds: 256 KiB actually read, 128 read/seek operations, 256 ZIP entries,
64 KiB total decompressed metadata XML. `Unknown` distinguishes unrecognized,
incomplete and exhausted budgets; source I/O errors propagate. ZIP64, encrypted
or unsupported compression are not accepted. No DTD/external entity resolution.

## Content readers from bytes

`document::read_document(Kind, &[u8], Limits)` extracts actual content for TXT,
MD, CSV, PDF, DOCX, ODT, PPTX, XLSX, XLSM, XLS, XLSB and ODS. It never opens a
source path. Existing path-based workbook APIs remain compatibility APIs; they
are not advertised as having these new limits.

Returned `segments` contain text plus a source anchor:

| Family | Coverage | Anchor |
|---|---|---|
| TXT / MD | literal strict UTF-8; no rendering or followed links | line, 1-based |
| CSV | literal fields, comma/semicolon/tab dialect | cell, 0-based |
| spreadsheets | cached values, no formula or macro execution | named sheet and absolute cell, 0-based |
| PDF | text layer only, no OCR or rendered image interpretation | page, 1-based |
| DOCX | main-body paragraphs including text in tables | part and paragraph, 1-based |
| ODT | content paragraphs | part and paragraph, 1-based |
| PPTX | slide text in presentation/relationship order, not file-name order | slide and paragraph, 1-based, plus part |

`scope` declares coverage. Images, layout, DOCX headers/footnotes and PPTX speaker
notes are not silently advertised as extracted. A PDF without text is explicitly
`NonExtractible`; mixed PDFs return text and warnings for nontext pages. Nothing
starts OCR. Unknown formats, malformed/wrong packages and exceeded limits are
errors, never empty success. No partial result is returned on a limit error.

Defaults: 8 MiB input, 32 MiB expanded ZIP/PDF page content, 256 archive entries,
100,000 segments, 4 MiB text/anchor accounting and 512 pages/sheets/slides. XML
metadata validation additionally caps each part at 4,096 elements and namespace
and attribute sizes. ZIP parts are checked before allocation/decompression;
worksheet cell ranges and ODS repetition counts are checked before their reader.
These are finite acceptance envelopes, not support for every size/feature variant.

### Process isolation is a host responsibility

The library does not install process-wide memory/CPU limits. For hostile inputs,
use the pipe-only `docparse <format>` worker under host-owned process limits;
never call complex readers in a privileged, unbounded host and assume the library
limits bound every third-party allocation. Legacy binary and PDF parsing make
this distinction particularly important.

Qualification on Linux uses:

```
timeout 8s prlimit --as=536870912 --cpu=5 --fsize=0 --core=0 --nofile=32 -- docparse pdf
```

Only stdin bytes are accepted, capped before parsing. Stdout is JSON with status
`extracted`, `partial` or `refused`; refusal exits 1. Host integrations must also
handle timeout, signal, failed protocol and bounded transport as technical refusal.
The worker has no source-file, macro, URL-following or provider interface. This
recipe proves CPU/address-space bounds; it does not claim an OS filesystem/network
namespace sandbox. A product host must apply its own access/sandbox policy.

Library/worker qualification does **not** make a reader an authorized agent tool.
Attachment arrival, `read_file`, catalogue filtering and product-tool proofs remain
with their respective owners; no integration is enabled by this crate.

Additional direct dependencies reuse versions already in rag3weaver: quick-xml
0.42, flate2 (the existing zlib-rs backend), crc32fast, lopdf 0.47 and serde_json.
The consumer lockfile/features must be composed and checked when integrating;
standalone qualification keeps its resolved lockfile in the private evidence.
