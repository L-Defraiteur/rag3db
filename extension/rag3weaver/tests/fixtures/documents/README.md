# Spreadsheet fixtures

Read by the witnesses of `ReadDocumentNode` (`src/dataflow/document_nodes/tests.rs`), for the formats that a test
cannot write itself.

| File | Origin | Licence |
|---|---|---|
| `types.fods` | written by hand: one sheet `Types` with an integer, a number, a boolean, a date and a heterogeneous column | the crate's |
| `types.xls` | `types.fods` converted by LibreOffice 26.8 (`soffice --headless --convert-to xls`), 1 December 2026 | the crate's |
| `issues.xlsb` | the tests of calamine (https://github.com/tafia/calamine, `tests/issues.xlsb`) | MIT, `LICENSE-calamine-MIT.md` |
| `date.xlsb` | the tests of calamine (`tests/date.xlsb`) | MIT, `LICENSE-calamine-MIT.md` |

To remake `types.xls`: `soffice --headless --convert-to xls types.fods` (LibreOffice has no `.xlsb` writer).
