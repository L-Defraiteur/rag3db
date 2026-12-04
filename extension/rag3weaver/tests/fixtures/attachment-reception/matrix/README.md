# Synthetic reception fixtures

No user data, no executed active content. Files are independent reception cases,
not parser-availability claims. Original PNG/XLSX witness stays on its frozen branch.

- txt/md/csv: written UTF-8 test data.
- synthetic.fodt/fodp: authored flat OpenDocument XML with one paragraph/slide.
- docx/odt/pdf: LibreOffice export of synthetic.fodt; pptx export of synthetic.fodp.
- types.ods: LibreOffice conversion of the project's synthetic documents/types.fods.
- synthetic.xlsm: generated OOXML package from the synthetic XLSX; workbook content
  type explicitly macroEnabled, **no VBA part or macro**, no extension-only rename.
  The existing workbook parser checks the actual package before the reception case.
- XLS: reuse ../documents/types.xls (project-authored FODS converted by LibreOffice).
- XLSB: reuse ../documents/date.xlsb (three dates, calamine MIT test fixture; see its
  existing provenance and LICENSE-calamine-MIT.md). Read by the existing workbook parser.

Creation command/log retained on PC under archi-attachment-matrix-fixtures.*.
LibreOffice writes metadata and timestamps; hashes identify THESE fixtures, with
no claim of deterministic LibreOffice exports. No fixture is opened by a model.
