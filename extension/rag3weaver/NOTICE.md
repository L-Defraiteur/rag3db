# NOTICE

rag3weaver is distributed under the terms of its `LICENSE`. It ships, or links when built with some features, the
third-party works below, each under its own licence.

## Fonts (feature `pdf`)

The PDF brick embeds these fonts, from `fonts/pdf/`, and sets text in them when a render declares no font folder of its
own. They are under the **SIL Open Font License, Version 1.1** (`fonts/pdf/OFL.txt`), Copyright 2022 The Noto Project
Authors (https://github.com/notofonts/latin-greek-cyrillic). Their names are kept: the OFL forbids no reserved name for
Noto, and the files are shipped unmodified.

| File | Family | Version |
|---|---|---|
| `NotoSerif-Regular.ttf` | Noto Serif | 2.015 |
| `NotoSerif-Bold.ttf` | Noto Serif | 2.015 |
| `NotoSerif-Italic.ttf` | Noto Serif | 2.015 |
| `NotoSans-Regular.ttf` | Noto Sans | 2.015 |
| `NotoSans-Bold.ttf` | Noto Sans | 2.015 |
| `NotoSansMono-Regular.ttf` | Noto Sans Mono | 2.014 |

The fonts embedded by Typst itself (feature `embedded-fonts` of `typst-assets`) are **not** used: among them is New
Computer Modern, partly under the GPL with a font exception.

## Typst (feature `pdf`)

`typst`, `typst-layout` and `typst-pdf` 0.15.1, under the Apache License 2.0 (https://github.com/typst/typst). Through
them:

- the data of `typst-assets` (HTML and MathML tables): CC0-1.0, BSD-3-Clause and the W3C Software and Document
  License;
- the ICU4X crates (`icu_*`, `zerovec`, `yoke`, `tinystr`, `litemap`, `writeable`, `zerotrie`, `potential_utf`), for
  hyphenation and collation: Unicode License v3 (Unicode-3.0);
- `foldhash`, `slotmap`, `zlib-rs`: the zlib License.

Every other dependency is under the Apache License 2.0, the MIT License or a BSD licence; `cargo tree` and each
crate's own licence file give them one by one.

## Test fixtures

`tests/fixtures/documents/issues.xlsb` and `date.xlsb` come from the tests of calamine (https://github.com/tafia/calamine),
under the MIT License (`tests/fixtures/documents/LICENSE-calamine-MIT.md`). They are read by the witnesses only.
