//! **A spreadsheet to write, in the intermediate format** (the study of the office formats, 1 December 2026).
//!
//! An agent writes it from nothing, `TabulateNode` will make it from the base, `WriteSpreadsheetNode` writes it as an
//! `.xlsx` or a `.csv`. Its JSON Schema is shipped (`templates/documents/spreadsheet.schema.json`); [`parse`] checks a
//! value against it and says each error by its sheet, its row and its column:
//!
//! ```json
//! {"sheets": [{"name": "Véhicules",
//!   "columns": [{"key": "brand", "label": "Marque", "type": "text"},
//!               {"key": "price", "label": "Prix", "type": "number", "format": "0.00"},
//!               {"key": "registered", "label": "Mise en circulation", "type": "date", "format": "month"},
//!               {"key": "power", "label": "Puissance", "type": "range"},
//!               {"key": "page", "label": "Fiche", "type": "link"}],
//!   "rows": [{"brand": "Renault", "price": 12500, "registered": "2019-04", "power": {"min": 90, "max": 110}, "page": "https://…"}]}]}
//! ```
//!
//! A date is written by its ISO text at its precision (`2024`, `2024-03`, `2024-03-12`), never by its filter bounds; a
//! range in **one** column, as it was written (`raw`), else `min-max`, or `min` alone; a link as a hyperlink.

use serde_json::{json, Map, Value};

/// The kinds of a column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Number,
    Integer,
    Boolean,
    Date,
    DateTime,
    Link,
    Enum,
    Range,
    /// **A heterogeneous column** (Lucie, 1 December 2026: « une colonne hétéroclite, qu'on ne peut pas normaliser,
    /// doit le rester explicitement, en texte intégral »): every value kept as text, exactly as written, never converted.
    Mixed,
}

const KINDS: [(&str, Kind); 10] = [
    ("text", Kind::Text),
    ("number", Kind::Number),
    ("integer", Kind::Integer),
    ("boolean", Kind::Boolean),
    ("date", Kind::Date),
    ("datetime", Kind::DateTime),
    ("link", Kind::Link),
    ("enum", Kind::Enum),
    ("range", Kind::Range),
    ("mixed", Kind::Mixed),
];

/// The note a heterogeneous column carries on its header, in an .xlsx.
pub const MIXED_NOTE: &str = "Colonne hétéroclite : valeurs gardées telles qu'écrites, sans type.";

/// The precisions of a date column.
const DATE_PRECISIONS: [&str; 3] = ["year", "month", "day"];

/// The rows a sheet of an `.xlsx` holds at most, its header included (a limit of the format, not a setting).
const XLSX_MAX_ROWS: usize = 1_048_576;

#[derive(Clone, Debug)]
pub struct Column {
    pub key: String,
    pub label: String,
    pub kind: Kind,
    pub format: Option<String>,
    pub values: Vec<String>,
}

/// A cell, checked and ready to write.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Empty,
    Text(String),
    Number(f64),
    Boolean(bool),
    Link(String),
}

impl Cell {
    /// The text a CSV, a preview or a range shows.
    pub fn text(&self) -> String {
        match self {
            Cell::Empty => String::new(),
            Cell::Text(s) | Cell::Link(s) => s.clone(),
            Cell::Number(n) => number_text(*n),
            Cell::Boolean(b) => b.to_string(),
        }
    }
}

fn number_text(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { n.to_string() }
}

#[derive(Clone, Debug)]
pub struct Sheet {
    pub name: String,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
}

fn kind_names() -> String {
    KINDS.iter().map(|(n, _)| *n).collect::<Vec<_>>().join(", ")
}

fn column(sheet: &str, i: usize, v: &Value) -> Result<Column, String> {
    let at = format!("feuille « {sheet} », colonne {}", i + 1);
    let o = v.as_object().ok_or_else(|| format!("{at} : un objet {{key, label, type}} attendu"))?;
    if let Some(k) = o.keys().find(|k| !["key", "label", "type", "format", "values"].contains(&k.as_str())) {
        return Err(format!("{at} : clé « {k} » inconnue (clés : key, label, type, format, values)"));
    }
    let key = o.get("key").and_then(Value::as_str).filter(|k| !k.is_empty()).ok_or_else(|| format!("{at} : `key` manque"))?.to_string();
    let at = format!("feuille « {sheet} », colonne « {key} »");
    let kind_name = o.get("type").map_or(Some("text"), Value::as_str).ok_or_else(|| format!("{at} : `type` est un nom ({})", kind_names()))?;
    let kind = KINDS.iter().find(|(n, _)| *n == kind_name).map(|(_, k)| *k).ok_or_else(|| format!("{at} : type « {kind_name} » inconnu ({})", kind_names()))?;
    let format = o.get("format").and_then(Value::as_str).map(String::from);
    if kind == Kind::Date {
        if let Some(f) = format.as_deref().filter(|f| !DATE_PRECISIONS.contains(f)) {
            return Err(format!("{at} : une date a pour format sa précision ({}), pas « {f} »", DATE_PRECISIONS.join(", ")));
        }
    }
    let values: Vec<String> = o.get("values").and_then(Value::as_array).map(|a| a.iter().filter_map(|v| v.as_str().map(String::from)).collect()).unwrap_or_default();
    if kind == Kind::Enum && values.is_empty() {
        return Err(format!("{at} : une colonne `enum` déclare ses `values`"));
    }
    Ok(Column { label: o.get("label").and_then(Value::as_str).map_or_else(|| key.clone(), String::from), key, kind, format, values })
}

fn is_date(s: &str, precision: &str) -> bool {
    let digits = |p: &str, n: usize| p.len() == n && p.bytes().all(|b| b.is_ascii_digit());
    let parts: Vec<&str> = s.split('-').collect();
    match (precision, parts.as_slice()) {
        ("year", [y]) => digits(y, 4),
        ("month", [y, m]) => digits(y, 4) && digits(m, 2) && (1..=12).contains(&m.parse::<u32>().unwrap_or(0)),
        ("day", [y, m, d]) => digits(y, 4) && digits(m, 2) && digits(d, 2) && (1..=12).contains(&m.parse::<u32>().unwrap_or(0)) && (1..=31).contains(&d.parse::<u32>().unwrap_or(0)),
        _ => false,
    }
}

fn cell(c: &Column, v: &Value, at: &str) -> Result<Cell, String> {
    if v.is_null() {
        return Ok(Cell::Empty);
    }
    let wanted = |what: &str| format!("{at} : {what} attendu, reçu {v}");
    Ok(match c.kind {
        Kind::Text | Kind::DateTime => match v {
            Value::String(s) => Cell::Text(s.clone()),
            Value::Number(n) => Cell::Text(n.to_string()),
            Value::Bool(b) => Cell::Text(b.to_string()),
            _ => return Err(wanted("un texte")),
        },
        // As written: a text as it is, a number by its JSON text (9900, 12.5), never a number cell.
        Kind::Mixed => match v {
            Value::String(s) => Cell::Text(s.clone()),
            other => Cell::Text(other.to_string()),
        },
        Kind::Number => Cell::Number(v.as_f64().ok_or_else(|| wanted("un nombre"))?),
        Kind::Integer => Cell::Number(v.as_i64().ok_or_else(|| wanted("un entier"))? as f64),
        Kind::Boolean => Cell::Boolean(v.as_bool().ok_or_else(|| wanted("un booléen (true ou false)"))?),
        Kind::Date => {
            // A date of the base is {iso, precision, min, max}: its iso is what was written.
            let iso = v.as_str().or_else(|| v.get("iso").and_then(Value::as_str)).ok_or_else(|| wanted("une date ISO (2024, 2024-03 ou 2024-03-12)"))?;
            let precision = c.format.as_deref().unwrap_or("day");
            if !is_date(iso, precision) {
                return Err(format!("{at} : une date à la précision « {precision} » attendue, reçu « {iso} »"));
            }
            Cell::Text(iso.to_string())
        }
        Kind::Link => {
            let s = v.as_str().ok_or_else(|| wanted("une adresse"))?;
            if !(s.starts_with("http://") || s.starts_with("https://") || s.starts_with("mailto:")) {
                return Err(format!("{at} : une adresse http://, https:// ou mailto: attendue, reçu « {s} »"));
            }
            Cell::Link(s.to_string())
        }
        Kind::Enum => {
            let s = v.as_str().ok_or_else(|| wanted("une des valeurs"))?;
            if !c.values.iter().any(|x| x == s) {
                return Err(format!("{at} : « {s} » n'est pas une des valeurs ({})", c.values.join(", ")));
            }
            Cell::Text(s.to_string())
        }
        Kind::Range => match v {
            Value::String(s) => Cell::Text(s.clone()),
            Value::Object(o) => {
                if let Some(raw) = o.get("raw").and_then(Value::as_str) {
                    Cell::Text(raw.to_string())
                } else {
                    let bound = |k: &str| o.get(k).filter(|x| !x.is_null()).map(|x| x.as_f64().ok_or_else(|| wanted("un intervalle {min, max} de nombres")));
                    match (bound("min").transpose()?, bound("max").transpose()?) {
                        (Some(a), Some(b)) => Cell::Text(format!("{}-{}", number_text(a), number_text(b))),
                        (Some(a), None) => Cell::Text(number_text(a)),
                        (None, Some(b)) => Cell::Text(format!("-{}", number_text(b))),
                        (None, None) => Cell::Empty,
                    }
                }
            }
            _ => return Err(wanted("un intervalle {min, max}, ou son texte")),
        },
    })
}

/// **Reads and checks a spreadsheet in the intermediate format.** Each error is said by its sheet, its row (1, the first
/// after the header) and its column.
pub fn parse(v: &Value) -> Result<Vec<Sheet>, String> {
    let sheets = v.get("sheets").and_then(Value::as_array).filter(|s| !s.is_empty()).ok_or("un tableur est {\"sheets\": [{name, columns, rows}]}, avec au moins une feuille")?;
    let mut out: Vec<Sheet> = Vec::new();
    for (i, s) in sheets.iter().enumerate() {
        let name = s.get("name").and_then(Value::as_str).filter(|n| !n.is_empty()).ok_or_else(|| format!("feuille {} : `name` manque", i + 1))?.to_string();
        if name.chars().count() > 31 || name.contains(['[', ']', ':', '*', '?', '/', '\\']) {
            return Err(format!("feuille « {name} » : un nom de feuille a 31 caractères au plus, sans [ ] : * ? / \\"));
        }
        if out.iter().any(|o| o.name == name) {
            return Err(format!("feuille « {name} » : deux feuilles ont ce nom"));
        }
        let columns: Vec<Column> = s.get("columns").and_then(Value::as_array).filter(|c| !c.is_empty()).ok_or_else(|| format!("feuille « {name} » : `columns` manque (au moins une colonne)"))?
            .iter().enumerate().map(|(j, c)| column(&name, j, c)).collect::<Result<_, _>>()?;
        let declared = columns.iter().map(|c| c.key.as_str()).collect::<Vec<_>>().join(", ");
        let rows = s.get("rows").and_then(Value::as_array).ok_or_else(|| format!("feuille « {name} » : `rows` manque (une liste d'objets)"))?;
        if rows.len() + 1 > XLSX_MAX_ROWS {
            return Err(format!("feuille « {name} » : {} lignes, un tableur en tient {} au plus", rows.len(), XLSX_MAX_ROWS - 1));
        }
        let mut cells = Vec::with_capacity(rows.len());
        for (r, row) in rows.iter().enumerate() {
            let o: &Map<String, Value> = row.as_object().ok_or_else(|| format!("feuille « {name} », ligne {} : un objet {{clé: valeur}} attendu", r + 1))?;
            if let Some(k) = o.keys().find(|k| !columns.iter().any(|c| &c.key == *k)) {
                return Err(format!("feuille « {name} », ligne {} : la colonne « {k} » n'est pas déclarée (colonnes : {declared})", r + 1));
            }
            cells.push(columns.iter().map(|c| cell(c, o.get(&c.key).unwrap_or(&Value::Null), &format!("feuille « {name} », ligne {}, colonne « {} »", r + 1, c.key))).collect::<Result<Vec<_>, _>>()?);
        }
        out.push(Sheet { name, columns, rows: cells });
    }
    Ok(out)
}

/// A spreadsheet's day count (from 30 December 1899) as an ISO date, and its time of day when it has one.
pub(crate) fn serial_iso(serial: f64) -> (String, bool) {
    let days = serial.floor() as i64 - 25569; // days from 1970-01-01
    let (z, secs) = (days + 719468, ((serial - serial.floor()) * 86400.0).round() as i64);
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    let date = format!("{y:04}-{m:02}-{d:02}");
    if secs == 0 { (date, false) } else { (format!("{date}T{:02}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60), true) }
}

/// **A sheet as read (`{name, header, rows}`) in the intermediate format** (1 December 2026, `shape: table`): one column
/// per header, keyed by it; its type deduced from its values, never guessed beyond: `integer` when every value is a
/// whole number, `number`, `boolean`, `date` when every value is a date at one precision (a spreadsheet's date, or an
/// ISO text of a day or a month), `datetime`, `text`; `mixed` when they are of several kinds, kept as written.
pub fn from_read_sheet(sheet: &Value) -> Value {
    let header: Vec<String> = sheet["header"].as_array().into_iter().flatten().filter_map(|h| h.as_str().map(String::from)).collect();
    let rows: Vec<Map<String, Value>> = sheet["rows"].as_array().into_iter().flatten().filter_map(|r| r.as_object().cloned()).collect();
    let serial = |v: &Value| v.get("datetime").and_then(Value::as_f64).map(serial_iso);
    let kinds: Vec<(Kind, Option<&'static str>)> = header
        .iter()
        .map(|h| {
            let values: Vec<&Value> = rows.iter().filter_map(|r| r.get(h)).filter(|v| !v.is_null()).collect();
            let all = |f: &dyn Fn(&Value) -> bool| !values.is_empty() && values.iter().all(|v| f(v));
            let iso = |p: &'static str| move |v: &Value| v.as_str().is_some_and(|s| is_date(s, p)) || (p == "day" && serial(v).is_some_and(|(_, t)| !t));
            if all(&|v| v.as_f64().is_some_and(|n| n.fract() == 0.0 && n.abs() < 9e15)) {
                (Kind::Integer, None)
            } else if all(&Value::is_number) {
                (Kind::Number, None)
            } else if all(&Value::is_boolean) {
                (Kind::Boolean, None)
            } else if all(&iso("day")) {
                (Kind::Date, Some("day"))
            } else if all(&iso("month")) {
                (Kind::Date, Some("month"))
            } else if all(&|v| serial(v).is_some()) {
                (Kind::DateTime, None)
            } else if values.is_empty() || all(&Value::is_string) {
                (Kind::Text, None)
            } else {
                (Kind::Mixed, None)
            }
        })
        .collect();
    let name_of = |k: Kind| KINDS.iter().find(|(_, x)| *x == k).map_or("text", |(n, _)| *n);
    let columns: Vec<Value> = header
        .iter()
        .zip(&kinds)
        .map(|(h, (k, f))| {
            let mut c = json!({"key": h, "label": h, "type": name_of(*k)});
            if let Some(f) = f {
                c["format"] = json!(f);
            }
            c
        })
        .collect();
    let out_rows: Vec<Value> = rows
        .iter()
        .map(|r| {
            Value::Object(
                header
                    .iter()
                    .zip(&kinds)
                    .filter_map(|(h, (k, _))| r.get(h).filter(|v| !v.is_null()).map(|v| (h, k, v)))
                    .map(|(h, k, v)| {
                        let out = match (k, serial(v)) {
                            (_, Some((iso, _))) => json!(iso),
                            (Kind::Integer, _) => json!(v.as_f64().unwrap_or_default() as i64),
                            (Kind::Mixed, _) => json!(match v {
                                Value::String(s) => s.clone(),
                                Value::Number(n) => number_text(n.as_f64().unwrap_or_default()),
                                other => other.to_string(),
                            }),
                            (_, None) if v.is_object() => json!(v.to_string()),
                            _ => v.clone(),
                        };
                        (h.clone(), out)
                    })
                    .collect(),
            )
        })
        .collect();
    json!({"name": sheet["name"], "columns": columns, "rows": out_rows})
}

/// **Writes the sheets as an `.xlsx`**: a bold header of the labels, then the rows; numbers as numbers (with the
/// column's number format), booleans as booleans, links as hyperlinks, the rest as text.
pub fn to_xlsx(sheets: &[Sheet]) -> Result<Vec<u8>, String> {
    use rust_xlsxwriter::{Format, Note, Url, Workbook};
    let mut book = Workbook::new();
    let bold = Format::new().set_bold();
    for s in sheets {
        let ws = book.add_worksheet();
        ws.set_name(&s.name).map_err(|e| format!("feuille « {} » : {e}", s.name))?;
        for (c, col) in s.columns.iter().enumerate() {
            ws.write_string_with_format(0, c as u16, &col.label, &bold).map_err(|e| e.to_string())?;
            if col.kind == Kind::Mixed {
                ws.insert_note(0, c as u16, &Note::new(MIXED_NOTE).add_author_prefix(false)).map_err(|e| e.to_string())?;
            }
        }
        let formats: Vec<Option<Format>> = s.columns.iter().map(|c| match (c.kind, &c.format) {
            (Kind::Number | Kind::Integer, Some(f)) => Some(Format::new().set_num_format(f)),
            _ => None,
        }).collect();
        for (r, row) in s.rows.iter().enumerate() {
            let r = (r + 1) as u32;
            for (c, value) in row.iter().enumerate() {
                let c16 = c as u16;
                let written = match (value, &formats[c]) {
                    (Cell::Empty, _) => Ok(()),
                    (Cell::Text(t), _) => ws.write_string(r, c16, t).map(|_| ()),
                    (Cell::Number(n), Some(f)) => ws.write_number_with_format(r, c16, *n, f).map(|_| ()),
                    (Cell::Number(n), None) => ws.write_number(r, c16, *n).map(|_| ()),
                    (Cell::Boolean(b), _) => ws.write_boolean(r, c16, *b).map(|_| ()),
                    (Cell::Link(u), _) => ws.write_url(r, c16, Url::new(u.as_str())).map(|_| ()),
                };
                written.map_err(|e| format!("feuille « {} », ligne {r}, colonne « {} » : {e}", s.name, s.columns[c].key))?;
            }
        }
    }
    book.save_to_buffer().map_err(|e| e.to_string())
}

/// Escaped for a text node or a double-quoted attribute (an apostrophe stays as written).
fn xml_escaped(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// **Writes the sheets as an `.ods`**, in ODF written by hand (2 December 2026): its `mimetype` first and stored, its
/// manifest, its content. Numbers as numbers, booleans as booleans, links as `text:a`, the rest as text; a mixed column's
/// header carries its note as an annotation. No style: no bold header, no number format (an .xlsx has them).
pub fn to_ods(sheets: &[Sheet]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let text_cell = |s: &str| format!(r#"<table:table-cell office:value-type="string"><text:p>{}</text:p></table:table-cell>"#, xml_escaped(s));
    let mut body = String::new();
    for s in sheets {
        body.push_str(&format!(r#"<table:table table:name="{}"><table:table-row>"#, xml_escaped(&s.name)));
        for c in &s.columns {
            if c.kind == Kind::Mixed {
                body.push_str(&format!(
                    r#"<table:table-cell office:value-type="string"><office:annotation><text:p>{}</text:p></office:annotation><text:p>{}</text:p></table:table-cell>"#,
                    xml_escaped(MIXED_NOTE),
                    xml_escaped(&c.label)
                ));
            } else {
                body.push_str(&text_cell(&c.label));
            }
        }
        body.push_str("</table:table-row>");
        for row in &s.rows {
            body.push_str("<table:table-row>");
            for cell in row {
                body.push_str(&match cell {
                    Cell::Empty => "<table:table-cell/>".to_string(),
                    Cell::Text(t) => text_cell(t),
                    Cell::Number(n) => format!(r#"<table:table-cell office:value-type="float" office:value="{n}"><text:p>{}</text:p></table:table-cell>"#, number_text(*n)),
                    Cell::Boolean(b) => format!(r#"<table:table-cell office:value-type="boolean" office:boolean-value="{b}"><text:p>{b}</text:p></table:table-cell>"#),
                    Cell::Link(u) => format!(
                        r#"<table:table-cell office:value-type="string"><text:p><text:a xlink:href="{}">{}</text:a></text:p></table:table-cell>"#,
                        xml_escaped(u),
                        xml_escaped(u)
                    ),
                });
            }
            body.push_str("</table:table-row>");
        }
        body.push_str("</table:table>");
    }
    let content = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document-content xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:xlink="http://www.w3.org/1999/xlink" office:version="1.2"><office:body><office:spreadsheet>{body}</office:spreadsheet></office:body></office:document-content>"#
    );
    let manifest = r#"<?xml version="1.0" encoding="UTF-8"?><manifest:manifest xmlns:manifest="urn:oasis:names:tc:opendocument:xmlns:manifest:1.0" manifest:version="1.2"><manifest:file-entry manifest:full-path="/" manifest:version="1.2" manifest:media-type="application/vnd.oasis.opendocument.spreadsheet"/><manifest:file-entry manifest:full-path="content.xml" manifest:media-type="text/xml"/></manifest:manifest>"#;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, text) in [("mimetype", "application/vnd.oasis.opendocument.spreadsheet"), ("META-INF/manifest.xml", manifest), ("content.xml", content.as_str())] {
        zip.start_file(name, stored).map_err(|e| e.to_string())?;
        zip.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
    }
    Ok(zip.finish().map_err(|e| e.to_string())?.into_inner())
}

/// **Writes one sheet as a `.csv`** (comma-separated, UTF-8): the labels, then each cell's text.
pub fn to_csv(sheet: &Sheet) -> Result<Vec<u8>, String> {
    let mut w = csv::Writer::from_writer(Vec::new());
    w.write_record(sheet.columns.iter().map(|c| c.label.as_str())).map_err(|e| e.to_string())?;
    for row in &sheet.rows {
        w.write_record(row.iter().map(Cell::text)).map_err(|e| e.to_string())?;
    }
    w.into_inner().map_err(|e| e.to_string())
}

#[cfg(test)]
#[path = "spreadsheet_tests.rs"]
mod tests;
