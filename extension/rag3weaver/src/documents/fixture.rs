//! **A small catalogue made in the test** (no binary file in the repository): an `.xlsx` whose XML parts are written
//! here and zipped. Two sheets; `Véhicules` holds a bold header, a price column written as text with a decimal comma,
//! a photo's address hidden behind a text by a hyperlink, a formula, a merged region; `Notes` a text and a number.

use std::io::Write;
use std::path::Path;

/// The address of the photo hidden behind « voir la photo ».
pub const PHOTO: &str = "https://exemple.test/photos/clio.jpg";

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml"/>
<Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/>
</Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/>
</Relationships>"#;

const WORKBOOK: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Véhicules" sheetId="1" r:id="rId1"/><sheet name="Notes" sheetId="2" r:id="rId2"/></sheets>
</workbook>"#;

const WORKBOOK_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/>
<Relationship Id="rId3" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
<Relationship Id="rId4" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/>
</Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<styleSheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<fonts count="2"><font><sz val="11"/><name val="Calibri"/></font><font><b/><sz val="11"/><name val="Calibri"/></font></fonts>
<fills count="1"><fill><patternFill patternType="none"/></fill></fills>
<borders count="1"><border><left/><right/><top/><bottom/><diagonal/></border></borders>
<cellStyleXfs count="1"><xf numFmtId="0" fontId="0" fillId="0" borderId="0"/></cellStyleXfs>
<cellXfs count="2"><xf numFmtId="0" fontId="0" fillId="0" borderId="0" xfId="0"/><xf numFmtId="0" fontId="1" fillId="0" borderId="0" xfId="0" applyFont="1"/></cellXfs>
</styleSheet>"#;

/// The shared strings, by index: 0 Modèle, 1 Prix, 2 Photo, 3 Clio, 4 12 500,50, 5 voir la photo, 6 Zoé, 7 9 990,
/// 8 Gamme électrique, 9 Quantité, 10 à relire.
const STRINGS: [&str; 11] = ["Modèle", "Prix", "Photo", "Clio", "12 500,50", "voir la photo", "Zoé", "9 990", "Gamme électrique", "Quantité", "à relire"];

const SHEET1: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheetData>
<row r="1"><c r="A1" s="1" t="s"><v>0</v></c><c r="B1" s="1" t="s"><v>1</v></c><c r="C1" s="1" t="s"><v>2</v></c><c r="D1" s="1" t="s"><v>9</v></c></row>
<row r="2"><c r="A2" t="s"><v>3</v></c><c r="B2" t="s"><v>4</v></c><c r="C2" t="s"><v>5</v></c><c r="D2"><f>1+2</f><v>3</v></c></row>
<row r="3"><c r="A3" t="s"><v>6</v></c><c r="B3" t="s"><v>7</v></c><c r="D3"><v>5</v></c></row>
<row r="4"><c r="A4" t="s"><v>8</v></c></row>
</sheetData>
<mergeCells count="1"><mergeCell ref="A4:B4"/></mergeCells>
<hyperlinks><hyperlink ref="C2" r:id="rId1"/></hyperlinks>
</worksheet>"#;

const SHEET1_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/hyperlink" Target="https://exemple.test/photos/clio.jpg" TargetMode="External"/>
</Relationships>"#;

const SHEET2: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
<sheetData><row r="1"><c r="A1" t="s"><v>10</v></c><c r="B1"><v>42</v></c></row></sheetData>
</worksheet>"#;

/// Writes the catalogue at `path`.
pub fn catalogue(path: &Path) {
    let strings: String = STRINGS.iter().map(|s| format!("<si><t>{s}</t></si>")).collect();
    let shared = format!(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="{n}" uniqueCount="{n}">{strings}</sst>"#,
        n = STRINGS.len()
    );
    let parts: [(&str, &str); 9] = [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", WORKBOOK),
        ("xl/_rels/workbook.xml.rels", WORKBOOK_RELS),
        ("xl/styles.xml", STYLES),
        ("xl/sharedStrings.xml", &shared),
        ("xl/worksheets/sheet1.xml", SHEET1),
        ("xl/worksheets/_rels/sheet1.xml.rels", SHEET1_RELS),
        ("xl/worksheets/sheet2.xml", SHEET2),
    ];
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts {
        zip.start_file(name, stored).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// **A sheet of `n` rows** (`Lignes`), for the witnesses of the bounded views: `Réf` (`R0000`…), `Marque` (one of
/// four), `Énergie` (`électrique` one row in four, from the third), `Prix` (a number, `1000 + 10 × i`). Inline strings.
pub fn rows(path: &Path, n: usize) {
    let brands = ["Renault", "Peugeot", "Kia", "Tesla"];
    let fuels = ["essence", "diesel", "électrique", "hybride"];
    let text = |r: usize, col: &str, s: &str| format!(r#"<c r="{col}{r}" t="inlineStr"><is><t>{s}</t></is></c>"#);
    let mut data = String::from("<row r=\"1\">");
    for (col, h) in ["A", "B", "C", "D"].iter().zip(["Réf", "Marque", "Énergie", "Prix"]) {
        data.push_str(&text(1, col, h));
    }
    data.push_str("</row>");
    for i in 0..n {
        let r = i + 2;
        data.push_str(&format!(
            "<row r=\"{r}\">{}{}{}<c r=\"D{r}\"><v>{}</v></c></row>",
            text(r, "A", &format!("R{i:04}")),
            text(r, "B", brands[i % 4]),
            text(r, "C", fuels[i % 4]),
            1000 + 10 * i
        ));
    }
    let sheet = format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{data}</sheetData></worksheet>"#);
    let types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;
    let workbook = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Lignes" sheetId="1" r:id="rId1"/></sheets>
</workbook>"#;
    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
</Relationships>"#;
    let parts: [(&str, &str); 5] = [
        ("[Content_Types].xml", types),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/worksheets/sheet1.xml", &sheet),
    ];
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts {
        zip.start_file(name, stored).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

/// Writes an ODS of `content` (the body of `office:spreadsheet`): a stored `mimetype` first, the manifest, the content.
fn ods_of(path: &Path, content: &str) {
    let manifest = r#"<?xml version="1.0" encoding="UTF-8"?>
<manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2">
<manifest:file-entry manifest:full-path="/" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/>
<manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/>
</manifest:manifest>"#;
    let body = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" office:version="1.2"><office:body><office:spreadsheet>{content}</office:spreadsheet></office:body></office:document-content>"#
    );
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in [("mimetype", "application/vnd.oasis.opendocument.spreadsheet"), ("META-INF/manifest.xml", manifest), ("content.xml", body.as_str())] {
        zip.start_file(name, stored).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}

fn ods_text(s: &str) -> String {
    format!(r#"<table:table-cell office:value-type="string"><text:p>{s}</text:p></table:table-cell>"#)
}

fn ods_number(n: f64) -> String {
    format!(r#"<table:table-cell office:value-type="float" office:value="{n}"><text:p>{n}</text:p></table:table-cell>"#)
}

fn ods_date(iso: &str) -> String {
    format!(r#"<table:table-cell office:value-type="date" office:date-value="{iso}"><text:p>{iso}</text:p></table:table-cell>"#)
}

/// **A small ODS** (`Véhicules`): `Modèle` and `Prix`, two rows, a text and a number each.
pub fn ods(path: &Path) {
    let row = |cells: Vec<String>| format!("<table:table-row>{}</table:table-row>", cells.concat());
    let content = format!(
        r#"<table:table table:name="Véhicules">{}{}{}</table:table>"#,
        row(vec![ods_text("Modèle"), ods_text("Prix")]),
        row(vec![ods_text("Clio"), ods_number(12500.0)]),
        row(vec![ods_text("Zoé"), ods_number(9990.5)])
    );
    ods_of(path, &content);
}

/// **An ODS of a heterogeneous column** (`Prix`: « 12 500 € », « sur demande », 9900) **and a date column**.
pub fn ods_mixed(path: &Path) {
    let row = |cells: Vec<String>| format!("<table:table-row>{}</table:table-row>", cells.concat());
    let content = format!(
        r#"<table:table table:name="Prix">{}{}{}{}</table:table>"#,
        row(vec![ods_text("Prix"), ods_text("Livraison")]),
        row(vec![ods_text("12 500 €"), ods_date("2024-03-12")]),
        row(vec![ods_text("sur demande"), ods_date("2024-04-01")]),
        row(vec![ods_number(9900.0), ods_date("2024-05-20")])
    );
    ods_of(path, &content);
}

/// **A dirty shop export** (the demo of banc, 2 December 2026, made here without its data): sheet `Rayons` holds a title,
/// an empty row, its header on row 3 (`EAN`, `Désignation`, `Prix TTC`, `Dernier relevé`), eight rows, an empty row and
/// a `TOTAL` row; sheet `salissures` its header on row 1. The rows carry every dirt at least once: a price as text with a
/// space before € (« 2,20 € ») or glued (« 2,62€ »), an EAN written as a number (an EAN-8 among them), dates in ISO, as
/// `DD/MM/YYYY` with a day above 12, `DD/MM/YY`, `D Mon YYYY`, and two that read both ways (`11/05/2026`,
/// `05/11/2026`), an empty name, a duplicate of the first row, and a price and a date that do not read.
pub fn dirty_shop(path: &Path) {
    #[derive(Clone)]
    enum C {
        S(&'static str),
        N(f64),
        E,
    }
    use C::*;
    let cell = |r: usize, col: usize, c: &C| -> String {
        let at = format!("{}{r}", ["A", "B", "C", "D"][col]);
        match c {
            S(s) => format!(r#"<c r="{at}" t="inlineStr"><is><t>{s}</t></is></c>"#),
            N(n) => format!(r#"<c r="{at}"><v>{n}</v></c>"#),
            E => String::new(),
        }
    };
    let row = |r: usize, cells: &[C]| format!("<row r=\"{r}\">{}</row>", cells.iter().enumerate().map(|(k, c)| cell(r, k, c)).collect::<String>());
    let first = [N(3017620422003.0), S("Pâte à tartiner"), S("2,20 €"), S("2026-11-05")];
    let data: Vec<Vec<C>> = vec![
        first.to_vec(),
        vec![N(80861263.0), S("Biscuits"), S("2,62€"), S("15/11/2026")],
        vec![S("3274080005003"), S("Eau minérale"), N(1.5), S("15/11/26")],
        vec![S("5410188031072"), S("Céréales"), S("3,44 €"), S("15 Nov 2026")],
        vec![S("4000400000001"), S("Lait"), N(0.99), S("11/05/2026")],
        vec![S("4000400000002"), E, S("1,10€"), S("05/11/2026")],
        first.to_vec(),
        vec![S("4000400000003"), S("Pain"), S("sur demande"), S("bientôt")],
    ];
    let mut rows = vec![row(1, &[S("Export Rayons Magasin — ne pas modifier les colonnes")]), row(3, &[S("EAN"), S("Désignation"), S("Prix TTC"), S("Dernier relevé")])];
    for (k, d) in data.iter().enumerate() {
        rows.push(row(4 + k, d));
    }
    rows.push(row(13, &[S("TOTAL"), E, E, S("8 lignes")]));
    let sheet = |data: String| format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData>{data}</sheetData></worksheet>"#);
    let salissures = [row(1, &[S("clé"), S("lignes")]), row(2, &[S("price_text"), N(3.0)]), row(3, &[S("duplicate"), N(1.0)])].concat();
    let types = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="xml" ContentType="application/xml"/>
<Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/>
<Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
<Override PartName="/xl/worksheets/sheet2.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/>
</Types>"#;
    let workbook = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
<sheets><sheet name="Rayons" sheetId="1" r:id="rId1"/><sheet name="salissures" sheetId="2" r:id="rId2"/></sheets>
</workbook>"#;
    let workbook_rels = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/>
<Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet2.xml"/>
</Relationships>"#;
    let (s1, s2) = (sheet(rows.concat()), sheet(salissures));
    let parts: [(&str, &str); 6] = [
        ("[Content_Types].xml", types),
        ("_rels/.rels", RELS),
        ("xl/workbook.xml", workbook),
        ("xl/_rels/workbook.xml.rels", workbook_rels),
        ("xl/worksheets/sheet1.xml", &s1),
        ("xl/worksheets/sheet2.xml", &s2),
    ];
    let mut zip = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in parts {
        zip.start_file(name, stored).unwrap();
        zip.write_all(text.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
}
