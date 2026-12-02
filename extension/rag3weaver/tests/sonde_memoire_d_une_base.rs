//! **What an open base holds in memory, component by component** (2 December 2026, for nect4r's base per tenant: a
//! base of 1 000 accounts open holds ~87 MiB, whatever its buffer pool; ticket
//! `docs/embarquement/tickets/2026-12-02-une-base-ouverte-tient-environ-87-mio-quel-que-soit-son-tampon.md`).
//!
//! Each stage opens ten bases in one process and keeps them open, then says what each base added: resident memory
//! (`VmRSS`), threads, and resident memory per mapping (`/proc/self/smaps`, the largest growths):
//! - A: the engine alone (`Rag3dbConnection::new` on an empty directory);
//! - B: A, then `LOAD EXTENSION` of the vector extension;
//! - C: a rag3weaver backend without any full-text field (no `isContent`), empty;
//! - D: nect4r's tenant backend (two entities with a full-text field), empty;
//! - E: D on copies of a base of 1 000 accounts;
//! - F: E, then one write in each base.
//! Between stages everything is closed and the allocator gives back what it keeps. A probe measures, it does not fail.
//! `RAG3WEAVER_SONDE_DOSSIER=<a throwaway directory> ./run_e2e.sh --test sonde_memoire_d_une_base`; try it again with
//! `LUCIVY_WRITER_THREADS=1` to see the full-text writer's share.

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};

use serde_json::json;

use rag3weaver::backend::{Backend, PreparedBackend};
use rag3weaver::connection::{CypherValue, DbConnection};
use rag3weaver::Rag3dbConnection;

extern "C" {
    fn malloc_trim(pad: usize) -> i32;
}

fn give_back() {
    unsafe { malloc_trim(0); }
}

fn status(field: &str) -> f64 {
    std::fs::read_to_string("/proc/self/status").unwrap_or_default().lines()
        .find(|l| l.starts_with(field))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|v| v.parse().ok())
        .unwrap_or(f64::NAN)
}

fn rss_mib() -> f64 {
    status("VmRSS:") / 1024.0
}

/// Resident memory per mapping, in KiB: the file's path, or `[heap]`, `[stack…]`, `[anon]`.
fn smaps() -> HashMap<String, u64> {
    let mut out: HashMap<String, u64> = HashMap::new();
    let mut current = String::from("[anon]");
    for line in std::fs::read_to_string("/proc/self/smaps").unwrap_or_default().lines() {
        let first = line.split_whitespace().next().unwrap_or("");
        if first.contains('-') && first.chars().next().is_some_and(|c| c.is_ascii_hexdigit()) {
            let fields: Vec<&str> = line.split_whitespace().collect();
            current = fields.get(5).map(|s| s.to_string()).unwrap_or_else(|| "[anon]".into());
            if current.starts_with('/') {
                current = Path::new(&current).file_name().map(|f| f.to_string_lossy().into_owned()).unwrap_or(current);
            }
        } else if first == "Rss:" {
            let kb: u64 = line.split_whitespace().nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
            *out.entry(current.clone()).or_default() += kb;
        }
    }
    out
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (s, d) = (e.path(), to.join(e.file_name()));
        if s.is_dir() { copy_dir(&s, &d) } else { std::fs::copy(&s, &d).unwrap(); }
    }
}

fn extension() -> String {
    rag3weaver::backend::vector_extension_of_this_process().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default()
}

/// A tenant's manifest; `full_text: false` declares no `isContent` field.
fn manifest(dir: &Path, full_text: bool) {
    std::fs::create_dir_all(dir).unwrap();
    let schema = |props: serde_json::Value| {
        let req: Vec<String> = props.as_object().unwrap().keys().cloned().collect();
        json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object",
               "additionalProperties": false, "required": req, "properties": props})
    };
    let write = |name: &str, v: serde_json::Value| std::fs::write(dir.join(name), serde_json::to_vec_pretty(&v).unwrap()).unwrap();
    write("account.json", schema(json!({"account_id": {"type": "string", "minLength": 1}, "name": {"type": "string", "minLength": 1},
        "balance_micro": {"type": "integer"}})));
    write("debit.json", schema(json!({"request_id": {"type": "string", "minLength": 1}, "account_id": {"type": "string", "minLength": 1},
        "cost_micro": {"type": "integer"}})));
    let config = |title: &str, content: &str| {
        let mut fields = serde_json::Map::new();
        fields.insert(title.into(), json!({"type": "string", "isTitle": true}));
        fields.insert(content.into(), if full_text { json!({"type": "string", "isContent": true}) } else { json!({"type": "string"}) });
        json!({"fields": fields, "hashsafe": [title], "signals": []})
    };
    write("backend.json", json!({
        "version": 1, "name": "tenant", "database": "base.rag3db", "vector_extension": extension(),
        "embeddings": {"address": "127.0.0.1:9", "model": "none", "dimensions": 8},
        "entities": {
            "Account": {"schema": "account.json", "config": config("account_id", "name")},
            "Debit": {"schema": "debit.json", "config": config("request_id", "account_id"), "writes": {"immutable": true}}
        },
        "tools": {}
    }));
}

fn open(dir: &Path) -> Result<Backend, String> {
    let prepared = PreparedBackend::load(&dir.join("backend.json"))?;
    let db = prepared.path(&prepared.manifest.database);
    prepared.open(Box::new(Rag3dbConnection::new(&db).map_err(|e| e.to_string())?), None)
}

fn record(name: &str, value: &str, extra: (&str, CypherValue)) -> BTreeMap<String, CypherValue> {
    let mut r = BTreeMap::new();
    r.insert(name.into(), CypherValue::String(value.into()));
    r.insert(extra.0.into(), extra.1);
    r
}

fn account(i: usize) -> BTreeMap<String, CypherValue> {
    let mut r = record("account_id", &format!("acc_{i:07}"), ("balance_micro", CypherValue::Int(50_000_000)));
    r.insert("name".into(), CypherValue::String(format!("Customer {i}")));
    r
}

/// Says what one stage added, per base: resident memory, threads, and the largest growths by mapping.
fn report(stage: &str, n: usize, before: (f64, f64, HashMap<String, u64>)) {
    let (rss0, threads0, maps0) = before;
    let maps1 = smaps();
    let mut growth: Vec<(String, i64)> = maps1.iter()
        .map(|(k, v)| (k.clone(), *v as i64 - *maps0.get(k).unwrap_or(&0) as i64))
        .filter(|(_, d)| *d > 512)
        .collect();
    growth.sort_by(|a, b| b.1.cmp(&a.1));
    let top: Vec<String> = growth.iter().take(6).map(|(k, d)| format!("{k} {:.1}", *d as f64 / 1024.0 / n as f64)).collect();
    eprintln!("[sonde] {stage} | {n} bases : {:.1} Mio et {:.1} fils par base ; par mapping (Mio par base) : {}",
        (rss_mib() - rss0) / n as f64, (status("Threads:") - threads0) / n as f64, top.join(", "));
}

fn snapshot() -> (f64, f64, HashMap<String, u64>) {
    give_back();
    (rss_mib(), status("Threads:"), smaps())
}

#[test]
#[ignore]
fn what_an_open_base_holds() {
    let Some(root) = std::env::var_os("RAG3WEAVER_SONDE_DOSSIER").map(PathBuf::from) else {
        eprintln!("SAUTÉ what_an_open_base_holds : RAG3WEAVER_SONDE_DOSSIER manque (un dossier jetable)");
        return;
    };
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let n = 10;
    eprintln!("[sonde] départ : RSS {:.0} Mio, {} fils ; LUCIVY_WRITER_THREADS={:?}", rss_mib(), status("Threads:"),
        std::env::var("LUCIVY_WRITER_THREADS").ok());

    // A and B: the engine alone, then with the vector extension.
    for (stage, load) in [("A moteur seul", false), ("B moteur + extension", true)] {
        let before = snapshot();
        let conns: Vec<Rag3dbConnection> = (0..n).map(|i| {
            let d = root.join(format!("{}-{i}", &stage[..1]));
            std::fs::create_dir_all(&d).unwrap();
            let c = Rag3dbConnection::new(&d.join("base.rag3db")).expect("the engine opens");
            if load {
                c.execute(&format!("LOAD EXTENSION '{}'", extension())).expect("the extension loads");
            }
            c
        }).collect();
        report(stage, n, before);
        drop(conns);
    }

    // C and D: a backend without, then with, full-text fields; empty.
    for (stage, full_text) in [("C backend sans plein texte", false), ("D backend nect4r, vide", true)] {
        let before = snapshot();
        let mut bases = Vec::new();
        for i in 0..n {
            let d = root.join(format!("{}-{i}", &stage[..1]));
            manifest(&d, full_text);
            match open(&d) {
                Ok(b) => bases.push(b),
                Err(e) => { eprintln!("[sonde] {stage} | ne s'ouvre pas : {e}"); break; }
            }
        }
        if !bases.is_empty() {
            report(stage, bases.len(), before);
        }
        for mut b in bases { let _ = b.shutdown(); }
    }

    // E and F: copies of a base of 1 000 accounts, then one write in each.
    let model = root.join("model");
    manifest(&model, true);
    {
        let b = open(&model).expect("the model base opens");
        b.catalog.lock().unwrap().ingest_entities("Account", (0..1_000).map(account).collect()).expect("the accounts");
        let mut b = b;
        b.shutdown().unwrap();
    }
    let before = snapshot();
    let mut bases: Vec<Backend> = (0..n).map(|i| {
        let d = root.join(format!("E-{i}"));
        copy_dir(&model, &d);
        open(&d).expect("a copy opens")
    }).collect();
    report("E backend nect4r, 1 000 comptes", n, before);
    let before = snapshot();
    for (i, b) in bases.iter_mut().enumerate() {
        let r = record("request_id", &format!("req_{i}"), ("cost_micro", CypherValue::Int(1_250)));
        let mut r = r;
        r.insert("account_id".into(), CypherValue::String("acc_0000001".into()));
        b.catalog.lock().unwrap().ingest_entities("Debit", vec![r]).expect("one debit");
    }
    report("F après une écriture", n, before);
    for mut b in bases { let _ = b.shutdown(); }
    give_back();
    eprintln!("[sonde] fin : RSS {:.0} Mio, {} fils", rss_mib(), status("Threads:"));
    let _ = std::fs::remove_dir_all(&root);
}
