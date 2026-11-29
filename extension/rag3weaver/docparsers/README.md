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
