//! Workspace document service: authorized FileSource bytes, existing parser worker,
//! bounded page of anchored results. No path fallback, backend import or model.
use crate::code_tools::{ByteRead, FileSource};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const MAX_TRANSPORT: u64 = 32 * 1024 * 1024;
fn executable(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.metadata()
        .is_ok_and(|m| m.is_file() && m.permissions().mode() & 0o111 != 0)
}
/// A trusted installed sibling, never selected by a tool argument or the workspace.
fn worker() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let parent = exe.parent()?;
    let parent = if parent.file_name().is_some_and(|s| s == "deps") {
        parent.parent()?
    } else {
        parent
    };
    let worker = parent.join("docparse");
    (executable(&worker)
        && executable(Path::new("/usr/bin/timeout"))
        && executable(Path::new("/usr/bin/prlimit")))
    .then_some(worker)
}
pub fn available() -> bool {
    worker().is_some()
}
pub fn definition() -> Value {
    json!({"name":"read_document","description":"Read an authorized workspace document as bounded text/cached values with source anchors. No data-backend import needed. TXT, MD, CSV, PDF text (no OCR), DOCX main body, ODT, PPTX slide text, XLSX/XLSM/XLS/XLSB/ODS cached cells. No macros, formulas or external links are executed. offset/limit page the segments; use returned sha256 to pin later pages. Unsupported byte sources and technical limits are explicit refusals.","inputSchema":{"type":"object","additionalProperties":false,"oneOf":[{"required":["path"]},{"required":["ref"]}],"properties":{
    "path":{"type":"string","minLength":1,"description":"Relative virtual path in the current authorized workspace/source."},
    "ref":{"type":"string","pattern":"^file:[^@]+@[0-9a-f]{16}$","description":"The reference read_file gave for this document (file:<source>/<path>@<16 hex>), in place of path; refused if it names another source or if the file changed since."},
    "sheet":{"type":"string","minLength":1,"description":"A spreadsheet: only this sheet's cells."},
    "range":{"type":"string","pattern":"^[A-Za-z]{1,3}[0-9]{1,7}(:[A-Za-z]{1,3}[0-9]{1,7})?$","description":"A spreadsheet: only the cells of this range of `sheet`, in A1 notation (A1:D20)."},
    "format":{"type":"string","enum":["txt","md","csv","pdf","docx","odt","pptx","xlsx","xlsm","xls","xlsb","ods"],"description":"Reader family; default is filename extension. The parser verifies the bytes; an extension alone does not prove a format."},
    "offset":{"type":"integer","minimum":0,"maximum":100000},"limit":{"type":"integer","minimum":1,"maximum":64},
    "sha256":{"type":"string","pattern":"^[a-f0-9]{64}$","description":"Refuse Changed if the source differs from the earlier page."}
    }}})
}

/// The caller supplies the same selected source as its other file tools.
pub fn read(source: &dyn FileSource, args: Value) -> Result<Value, String> {
    jsonschema::validator_for(&definition()["inputSchema"])
        .map_err(|e| e.to_string())?
        .validate(&args)
        .map_err(|e| e.to_string())?;
    // The path, given or taken from the reference, whose source must be this call's own.
    let reference = args["ref"].as_str();
    let path: String = match reference {
        Some(r) => {
            let (named, _hex) = r.strip_prefix("file:").and_then(|x| x.rsplit_once('@')).ok_or_else(|| format!("read_document: « {r} » is not a file reference"))?;
            let (source_id, relative) = named.split_once('/').ok_or_else(|| format!("read_document: « {r} » names no path"))?;
            let ours = crate::code::source_id(&source.cursor());
            if source_id != ours {
                return Err(format!("read_document: « {r} » belongs to the source « {source_id} », not to this call's « {ours} »"));
            }
            relative.to_string()
        }
        None => args["path"].as_str().ok_or("read_document: path or ref required")?.to_string(),
    };
    let path = path.as_str();
    let mut stream=match source.open_bytes(path)? {
        ByteRead::Stream(stream)=>stream,ByteRead::Unavailable=>return Err("Unavailable: this source provides no authorized byte stream; no local-disk or lossy-text fallback".into()),
        ByteRead::Missing=>return Err(format!("Missing: {path}")),
    };
    stream.check_current()?;
    let format = args["format"]
        .as_str()
        .or_else(|| Path::new(path).extension().and_then(|s| s.to_str()))
        .ok_or("Unsupported: document format must be specified")?
        .trim_start_matches('.')
        .to_ascii_lowercase();
    docparsers::document::Kind::try_from(format.as_str()).map_err(|e| e.to_string())?;
    let max_input = docparsers::document::Limits::default().input_bytes;
    let mut bytes = Vec::new();
    stream
        .by_ref()
        .take(max_input as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| format!("read_document: source I/O: {e}"))?;
    stream.check_current()?;
    if bytes.len() > max_input {
        return Err("Limit: document source exceeds 8 MiB".into());
    }
    let sha256 = format!("{:x}", Sha256::digest(&bytes));
    if let Some(r) = reference {
        if crate::code_tools::document_reference(source, path, &sha256) != r {
            return Err(format!("Changed: {path} has changed since the reference {r}; read it again with read_file"));
        }
    }
    if args["sha256"]
        .as_str()
        .is_some_and(|wanted| wanted != sha256)
    {
        return Err("Changed: document fingerprint differs from the requested page".into());
    }
    let worker =
        worker().ok_or("Unavailable: trusted resource-limited document worker is not installed")?;
    let response = run_worker(&worker, &format, &bytes)?;
    stream.check_current()?;
    let doc = &response["document"];
    let segments = doc["segments"]
        .as_array()
        .ok_or("Technical refusal: document worker returned no segments")?;
    let scope = doc["scope"]
        .as_str()
        .ok_or("Technical refusal: document worker returned no coverage")?;
    let warnings = doc["warnings"]
        .as_array()
        .ok_or("Technical refusal: document worker returned no warning status")?;
    let segments = &cells_of(segments, args["sheet"].as_str(), args["range"].as_str())?;
    let offset = (args["offset"].as_u64().unwrap_or(0) as usize).min(segments.len());
    let limit = args["limit"].as_u64().unwrap_or(32) as usize;
    let end = (offset + limit).min(segments.len());
    Ok(
        json!({"result":{"source":{"path":path,"sha256":sha256},"scope":scope,"status":response["status"],
        "segments":&segments[offset..end],"offset":offset,"total_segments":segments.len(),"remaining":segments.len()-end,
        "next_offset":if end<segments.len(){Some(end)}else{None},"warnings":warnings.iter().take(16).collect::<Vec<_>>(),"warnings_total":warnings.len(),"warnings_remaining":warnings.len().saturating_sub(16)}}),
    )
}
/// A spreadsheet's segments kept to a sheet (`sheet`) or to a range of it (`range`, A1 notation); all of them otherwise.
/// An unknown sheet is refused with the sheets there are; a range needs its sheet.
fn cells_of(segments: &[Value], sheet: Option<&str>, range: Option<&str>) -> Result<Vec<Value>, String> {
    let Some(sheet) = sheet else {
        return match range {
            Some(_) => Err("read_document: a range needs its sheet".into()),
            None => Ok(segments.to_vec()),
        };
    };
    let cell = |s: &Value| s["source"]["Cell"].clone();
    let sheets: Vec<String> = segments.iter().filter_map(|s| cell(s)["sheet"].as_str().map(str::to_string)).fold(Vec::new(), |mut v, n| {
        if !v.contains(&n) {
            v.push(n);
        }
        v
    });
    if !sheets.iter().any(|n| n == sheet) {
        return Err(format!("read_document: no sheet « {sheet} »; the sheets are {}", sheets.join(", ")));
    }
    let bounds = match range {
        None => None,
        Some(r) => {
            let (a, b) = r.split_once(':').unwrap_or((r, r));
            let (r0, c0) = a1(a)?;
            let (r1, c1) = a1(b)?;
            Some((r0.min(r1), c0.min(c1), r0.max(r1), c0.max(c1)))
        }
    };
    Ok(segments
        .iter()
        .filter(|s| {
            let c = cell(s);
            c["sheet"] == sheet
                && bounds.is_none_or(|(r0, c0, r1, c1)| {
                    let (row, col) = (c["row"].as_u64().unwrap_or(u64::MAX), c["col"].as_u64().unwrap_or(u64::MAX));
                    (r0..=r1).contains(&row) && (c0..=c1).contains(&col)
                })
        })
        .cloned()
        .collect())
}

/// `B4` → (row 3, column 1), counted from 0 as the anchors are.
fn a1(at: &str) -> Result<(u64, u64), String> {
    let letters: String = at.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    let digits = &at[letters.len()..];
    let row: u64 = digits.parse().ok().filter(|r| *r > 0).ok_or_else(|| format!("read_document: « {at} » is not a cell (A1 notation)"))?;
    let col = letters.to_ascii_uppercase().bytes().fold(0u64, |n, b| n * 26 + u64::from(b - b'A' + 1));
    Ok((row - 1, col - 1))
}

fn run_worker(worker: &Path, format: &str, bytes: &[u8]) -> Result<Value, String> {
    let mut child = Command::new("/usr/bin/timeout")
        .args([
            "--kill-after=1s",
            "8s",
            "/usr/bin/prlimit",
            "--as=536870912",
            "--cpu=5",
            "--fsize=0",
            "--core=0",
            "--nofile=32",
            "--",
        ])
        .arg(worker)
        .arg(format)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Technical refusal: cannot start document worker: {e}"))?;
    let mut input = child
        .stdin
        .take()
        .ok_or("Technical refusal: worker stdin unavailable")?;
    let output = child
        .stdout
        .take()
        .ok_or("Technical refusal: worker stdout unavailable")?;
    let errors = child
        .stderr
        .take()
        .ok_or("Technical refusal: worker stderr unavailable")?;
    let (status, out, err, write) = std::thread::scope(|s| {
        let writer = s.spawn(move || input.write_all(bytes));
        let stdout = s.spawn(move || {
            let mut b = Vec::new();
            output
                .take(MAX_TRANSPORT + 1)
                .read_to_end(&mut b)
                .map(|_| b)
        });
        let stderr = s.spawn(move || {
            let mut b = Vec::new();
            errors.take(4097).read_to_end(&mut b).map(|_| b)
        });
        (child.wait(), stdout.join(), stderr.join(), writer.join())
    });
    let status = status.map_err(|e| format!("Technical refusal: worker wait: {e}"))?;
    let out = out
        .map_err(|_| "Technical refusal: worker stdout thread")?
        .map_err(|e| e.to_string())?;
    let err = err
        .map_err(|_| "Technical refusal: worker stderr thread")?
        .map_err(|e| e.to_string())?;
    if out.len() as u64 > MAX_TRANSPORT || err.len() > 4096 {
        return Err("Limit: document worker transport".into());
    }
    let response: Value = serde_json::from_slice(&out).map_err(|_| {
        format!("Technical refusal: worker status {status}, invalid or missing JSON protocol")
    })?;
    if !status.success() {
        return Err(format!(
            "Document refused: {}",
            response["error"].as_str().unwrap_or("worker error")
        ));
    }
    write
        .map_err(|_| "Technical refusal: worker stdin thread")?
        .map_err(|e| format!("Technical refusal: worker input: {e}"))?;
    if !["extracted", "partial"].contains(&response["status"].as_str().unwrap_or("")) {
        return Err("Technical refusal: unexpected document worker status".into());
    }
    Ok(response)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::code_tools::{Snapshot, WorkingTree};
    /// **A reference, a sheet, a range** (5 December 2026, the menu of a file): `read_document` takes the reference
    /// `read_file` gives (`file:<source>/<path>@<16 hex>`), re-checked against the call's source and the bytes — another
    /// source or a changed file is refused, saying so —; `sheet` keeps that sheet's cells, `range` (A1) those of a range;
    /// exactly one of `path` and `ref`.
    #[test]
    fn a_reference_a_sheet_and_a_range_are_read_and_checked() {
        assert!(available(), "the trusted parser sidecar must be built before this explicit integration witness");
        let root = tempfile::tempdir().unwrap();
        let bytes = include_bytes!("../docparsers/tests/fixtures/stock.xlsx");
        std::fs::write(root.path().join("stock.xlsx"), bytes).unwrap();
        let source = WorkingTree::new(root.path());
        let sha = format!("{:x}", Sha256::digest(bytes));
        let reference = crate::code_tools::document_reference(&source, "stock.xlsx", &sha);

        let by_ref = read(&source, json!({"ref": reference, "limit": 8})).unwrap_or_else(|e| panic!("a reference is read: {e}"));
        assert_eq!(by_ref["result"]["source"]["path"], "stock.xlsx", "{by_ref}");

        let foreign = format!("file:another-source/stock.xlsx@{}", &sha[..16]);
        let e = read(&source, json!({"ref": foreign})).expect_err("another source");
        assert!(e.contains("another-source"), "the source is named: {e}");

        let sheet = read(&source, json!({"path": "stock.xlsx", "sheet": "Stock VO", "limit": 64})).unwrap_or_else(|e| panic!("a sheet: {e}"));
        let cells = sheet["result"]["segments"].as_array().cloned().unwrap_or_default();
        assert!(!cells.is_empty() && cells.iter().all(|c| c["source"]["Cell"]["sheet"] == "Stock VO"), "only its sheet: {sheet}");

        let range = read(&source, json!({"path": "stock.xlsx", "sheet": "Stock VO", "range": "A1:B4", "limit": 64})).unwrap_or_else(|e| panic!("a range: {e}"));
        let cells = range["result"]["segments"].as_array().cloned().unwrap_or_default();
        assert!(
            !cells.is_empty() && cells.iter().all(|c| c["source"]["Cell"]["row"].as_u64().is_some_and(|r| r < 4) && c["source"]["Cell"]["col"].as_u64().is_some_and(|k| k < 2)),
            "only its range: {range}"
        );

        assert!(read(&source, json!({"path": "stock.xlsx", "ref": reference})).is_err(), "not both");
        assert!(read(&source, json!({})).is_err(), "not neither");

        std::fs::write(root.path().join("stock.xlsx"), b"changed").unwrap();
        let e = read(&source, json!({"ref": reference})).expect_err("a changed file");
        assert!(e.contains("changed") || e.contains("changé"), "said: {e}");
    }

    #[test]
    fn source_only_reader_keeps_real_xlsx_anchors_pagination_and_scope() {
        assert!(
            available(),
            "the trusted parser sidecar must be built before this explicit integration witness"
        );
        let root = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let bytes = include_bytes!("../docparsers/tests/fixtures/stock.xlsx");
        std::fs::write(root.path().join("stock.xlsx"), bytes).unwrap();
        std::fs::write(outside.path().join("stock.xlsx"), bytes).unwrap();
        let source = WorkingTree::new(root.path());
        let answer = read(&source, json!({"path":"stock.xlsx","limit":32})).unwrap();
        let data = &answer["result"];
        assert_eq!(data["source"]["path"], "stock.xlsx");
        assert!(
            data["segments"]
                .as_array()
                .unwrap()
                .iter()
                .any(|s| s["text"] == "VO-00018"
                    && s["source"]["Cell"]["sheet"] == "Stock VO"
                    && s["source"]["Cell"]["row"] == 3
                    && s["source"]["Cell"]["col"] == 0),
            "real discriminant and exact cell: {answer}"
        );
        assert!(data["remaining"].as_u64().unwrap() > 0);
        let next = read(
            &source,
            json!({"path":"stock.xlsx","offset":32,"limit":2,"sha256":data["source"]["sha256"]}),
        )
        .unwrap();
        assert_eq!(next["result"]["segments"].as_array().unwrap().len(), 2);
        let refused = read(&source, json!({"path":outside.path().join("stock.xlsx")})).unwrap_err();
        assert!(
            refused.contains("relative") || refused.contains("outside"),
            "scope, not parse refusal: {refused}"
        );
        let stale = read(
            &source,
            json!({"path":"stock.xlsx","sha256":"0".repeat(64)}),
        )
        .unwrap_err();
        assert!(stale.contains("Changed"));
        assert_eq!(
            std::fs::read(root.path().join("stock.xlsx")).unwrap(),
            bytes
        );
        eprintln!(
            "[workspace-document-service] {}",
            json!({"inside":answer,"next":next,"outside_refusal":refused,"stale_refusal":stale})
        );
    }
    #[test]
    fn text_only_source_has_no_byte_or_disk_fallback() {
        let source = Snapshot::new(
            "text-only",
            [(
                "stock.xlsx".into(),
                "This String is not the original workbook bytes".into(),
            )],
        );
        let error = read(&source, json!({"path":"stock.xlsx"})).unwrap_err();
        assert!(error.contains("Unavailable"));
    }
}
