//! **Les bases par tenant de nect4r, mesurées avant de figer le lot 3** (2 décembre 2026, demande de ca pour Lucie ;
//! plan : `docs/nect4r/02-12-2026/01-le-plan.md`, « Les données : deux étages de bases »).
//!
//! nect4r donne à chaque tenant sa base, ouverte à la demande et refermée à l'inactivité, et garde en mémoire les soldes
//! et les clés de tous les clients. Cette sonde dit ce que cela coûte :
//! 1. la taille d'une base vide, et son ouverture à froid ;
//! 2. une base de `RAG3WEAVER_SONDE_COMPTES` comptes (1 000 par défaut) : sa taille, son ouverture à froid, la lecture
//!    de tous ses soldes ;
//! 3. la mémoire tenue par une base ouverte, et combien tiennent ouvertes ensemble : des copies de la base peuplée,
//!    ouvertes par paliers jusqu'à `RAG3WEAVER_SONDE_MAX_OUVERTES` (200) ou jusqu'à ce que la mémoire du processus
//!    passe `RAG3WEAVER_SONDE_RSS_MAX_GIO` (10 Gio, sous le plafond de 16 Gio du poste) ;
//! 4. le rattrapage d'un journal de 10 000 débits dans une base ;
//! 5. le cache des soldes et des clés, en mémoire, par paliers (10 k, 100 k, 1 M, 10 M clients finaux répartis sur
//!    1 000 tenants), arrêtés au même plafond ; et son chargement depuis un instantané sur disque.
//!
//! Tout se fait dans `RAG3WEAVER_SONDE_DOSSIER` (un dossier jetable), jamais sur une base en service. Une sonde mesure,
//! elle n'échoue pas. `RAG3WEAVER_MESURE=1 ./run_e2e.sh --test sonde_bases_par_tenant`.

use std::collections::{BTreeMap, HashMap};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::json;

use rag3weaver::backend::{Backend, PreparedBackend};
use rag3weaver::connection::{CypherValue, DbConnection};
use rag3weaver::Rag3dbConnection;

extern "C" {
    fn malloc_trim(pad: usize) -> i32;
}

/// Rendre au système ce que l'allocateur garde, pour que le palier suivant parte d'un RSS juste.
fn give_back() {
    unsafe { malloc_trim(0); }
}

fn rss_mib() -> f64 {
    let s = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    s.lines()
        .find(|l| l.starts_with("VmRSS:"))
        .and_then(|l| l.split_whitespace().nth(1))
        .and_then(|k| k.parse::<f64>().ok())
        .map(|k| k / 1024.0)
        .unwrap_or(f64::NAN)
}

fn size_mib(p: &Path) -> f64 {
    fn walk(p: &Path) -> u64 {
        match std::fs::metadata(p) {
            Ok(m) if m.is_dir() => std::fs::read_dir(p).map(|d| d.flatten().map(|e| walk(&e.path())).sum()).unwrap_or(0),
            Ok(m) => m.len(),
            Err(_) => 0,
        }
    }
    walk(p) as f64 / (1024.0 * 1024.0)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let (s, d) = (e.path(), to.join(e.file_name()));
        if s.is_dir() { copy_dir(&s, &d) } else { std::fs::copy(&s, &d).unwrap(); }
    }
}

fn env_usize(name: &str, default: usize) -> usize {
    std::env::var(name).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

/// Un tenant : `Account` (ses clients, leur solde) et `Debit` (ce que le journal local rattrape).
fn manifest(dir: &Path) -> PathBuf {
    std::fs::create_dir_all(dir).unwrap();
    let ext = rag3weaver::backend::vector_extension_of_this_process()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_default();
    let schema = |props: serde_json::Value| {
        let req: Vec<String> = props.as_object().unwrap().keys().cloned().collect();
        json!({"$schema": "https://json-schema.org/draft/2020-12/schema", "type": "object",
               "additionalProperties": false, "required": req, "properties": props})
    };
    let s = |v: serde_json::Value| serde_json::to_vec_pretty(&v).unwrap();
    std::fs::write(dir.join("account.json"), s(schema(json!({
        "account_id": {"type": "string", "minLength": 1}, "name": {"type": "string", "minLength": 1},
        "balance_micro": {"type": "integer"}, "currency": {"type": "string"}, "timezone": {"type": "string"},
        "state": {"type": "string"}
    })))).unwrap();
    std::fs::write(dir.join("debit.json"), s(schema(json!({
        "request_id": {"type": "string", "minLength": 1}, "account_id": {"type": "string", "minLength": 1},
        "cost_micro": {"type": "integer"}, "at": {"type": "integer"}
    })))).unwrap();
    let config = |title: &str, content: &str| json!({
        "fields": {title: {"type": "string", "isTitle": true}, content: {"type": "string", "isContent": true}},
        "hashsafe": [title], "signals": []
    });
    let m = json!({
        "version": 1, "name": "tenant", "database": "base.rag3db", "vector_extension": ext,
        // Required even when nothing is embedded (no signal declares one): an unreachable address, as the e2e do.
        "embeddings": {"address": "127.0.0.1:9", "model": "none", "dimensions": 8},
        "entities": {
            "Account": {"schema": "account.json", "config": config("account_id", "name")},
            "Debit": {"schema": "debit.json", "config": config("request_id", "account_id"), "writes": {"immutable": true}}
        },
        "tools": {}
    });
    let mut m = m;
    // `RAG3WEAVER_SONDE_BUFFER_POOL` (bytes): the engine's buffer pool of each base, else the product's rule.
    if let Some(n) = std::env::var("RAG3WEAVER_SONDE_BUFFER_POOL").ok().and_then(|v| v.parse::<u64>().ok()) {
        m["buffer_pool"] = json!(n);
    }
    let path = dir.join("backend.json");
    std::fs::write(&path, s(m)).unwrap();
    path
}

fn open(dir: &Path) -> Backend {
    let prepared = PreparedBackend::load(&dir.join("backend.json")).expect("le manifeste charge");
    assert!(!prepared.needs_embeddings(), "un tenant de nect4r n'embarque rien");
    let db = prepared.path(&prepared.manifest.database);
    prepared.open(Box::new(Rag3dbConnection::new(&db).expect("la base")), None).expect("l'ouverture")
}

fn close(mut b: Backend) {
    b.shutdown().expect("la fermeture");
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    v[v.len() / 2]
}

/// L'ouverture à froid d'une base bien fermée : médiane de `tours` ouvertures, chacune refermée.
fn cold_open_ms(dir: &Path, rounds: usize) -> f64 {
    median((0..rounds).map(|_| {
        let t = Instant::now();
        let b = open(dir);
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        close(b);
        ms
    }).collect())
}

fn accounts(n: usize) -> Vec<BTreeMap<String, CypherValue>> {
    (0..n).map(|i| {
        let mut r = BTreeMap::new();
        r.insert("account_id".into(), CypherValue::String(format!("acc_{i:07}")));
        r.insert("name".into(), CypherValue::String(format!("Customer {i}")));
        r.insert("balance_micro".into(), CypherValue::Int(50_000_000));
        r.insert("currency".into(), CypherValue::String("EUR".into()));
        r.insert("timezone".into(), CypherValue::String("Europe/Paris".into()));
        r.insert("state".into(), CypherValue::String("active".into()));
        r
    }).collect()
}

fn debits(n: usize, accounts: usize) -> Vec<BTreeMap<String, CypherValue>> {
    (0..n).map(|i| {
        let mut r = BTreeMap::new();
        r.insert("request_id".into(), CypherValue::String(format!("req_{i:09}")));
        r.insert("account_id".into(), CypherValue::String(format!("acc_{:07}", i % accounts.max(1))));
        r.insert("cost_micro".into(), CypherValue::Int(1_250 + (i as i64 % 7) * 100));
        r.insert("at".into(), CypherValue::Int(1_764_670_000_000 + i as i64));
        r
    }).collect()
}

/// Une entrée du cache d'une clé : à qui elle est, ce qu'elle peut faire.
#[allow(dead_code)]
struct KeyEntry { tenant: u32, account: u32, kind: u8 }

/// Un compte en mémoire : son solde et son plafond, en micro-unités.
#[allow(dead_code)]
#[derive(Clone, Copy)]
struct AccountEntry { balance: i64, monthly_cap: i64, month_spend: i64 }

#[test]
#[ignore]
fn nect4r_bases_per_tenant() {
    let Some(root) = std::env::var_os("RAG3WEAVER_SONDE_DOSSIER").map(PathBuf::from) else {
        eprintln!("SAUTÉ les_bases_par_tenant_de_nect4r : RAG3WEAVER_SONDE_DOSSIER manque (un dossier jetable)");
        return;
    };
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).unwrap();
    let n_accounts = env_usize("RAG3WEAVER_SONDE_COMPTES", 1_000);
    let max_open = env_usize("RAG3WEAVER_SONDE_MAX_OUVERTES", 200);
    let rss_max = env_usize("RAG3WEAVER_SONDE_RSS_MAX_GIO", 10) as f64 * 1024.0;
    let rounds = env_usize("RAG3WEAVER_SONDE_TOURS", 5);
    eprintln!("[sonde] RSS au départ {:.0} Mio ; comptes par base {n_accounts} ; plafond {rss_max:.0} Mio", rss_mib());

    // 1. La base vide.
    let empty = root.join("vide");
    manifest(&empty);
    let t = Instant::now();
    close(open(&empty));
    eprintln!("[sonde] 1 | création d'une base vide : {:.0} ms ; taille {:.2} Mio", t.elapsed().as_secs_f64() * 1000.0, size_mib(&empty));
    eprintln!("[sonde] 1 | ouverture à froid d'une base vide : {:.1} ms (médiane de {rounds})", cold_open_ms(&empty, rounds));

    // 2. Une base peuplée.
    let full = root.join("pleine");
    manifest(&full);
    {
        let b = open(&full);
        let t = Instant::now();
        let r = b.catalog.lock().unwrap().ingest_entities("Account", accounts(n_accounts)).expect("les comptes");
        eprintln!("[sonde] 2 | {} comptes écrits en {:.0} ms ({} en échec)", r.processed, t.elapsed().as_secs_f64() * 1000.0, r.failed);
        close(b);
    }
    eprintln!("[sonde] 2 | taille de la base à {n_accounts} comptes : {:.2} Mio", size_mib(&full));
    eprintln!("[sonde] 2 | ouverture à froid de la base à {n_accounts} comptes : {:.1} ms (médiane de {rounds})", cold_open_ms(&full, rounds));
    {
        let db = full.join("base.rag3db");
        let read_ms = median((0..rounds).map(|_| {
            let c = Rag3dbConnection::new(&db).expect("la base");
            let t = Instant::now();
            let r = c.execute("MATCH (a:Account) RETURN a.account_id, a.balance_micro").expect("la lecture");
            assert_eq!(r.rows.len(), n_accounts);
            t.elapsed().as_secs_f64() * 1000.0
        }).collect());
        eprintln!("[sonde] 2 | lecture des {n_accounts} soldes d'une base : {read_ms:.1} ms (médiane de {rounds})");
    }

    // 4. Le rattrapage d'un journal de 10 000 débits, par lots de 500.
    {
        let catch_up = root.join("rattrapage");
        copy_dir(&full, &catch_up);
        let b = open(&catch_up);
        let all = debits(10_000, n_accounts);
        let t = Instant::now();
        let mut written_count = 0;
        for batch in all.chunks(500) {
            written_count += b.catalog.lock().unwrap().ingest_entities("Debit", batch.to_vec()).expect("les débits").processed;
        }
        let ms = t.elapsed().as_secs_f64() * 1000.0;
        eprintln!("[sonde] 4 | rattrapage de {written_count} débits par lots de 500 : {ms:.0} ms ({:.0} débits/s)", written_count as f64 / (ms / 1000.0));
        close(b);
        eprintln!("[sonde] 4 | taille de la base après 10 000 débits : {:.2} Mio", size_mib(&catch_up));
    }

    // 3. Combien de bases ouvertes ensemble, et la mémoire de chacune.
    {
        let copies = root.join("copies");
        let rss0 = rss_mib();
        let mut open_bases: Vec<Backend> = Vec::new();
        let steps = [1usize, 10, 50, 100, 200, 500, 1000];
        let mut stop = String::from("palier maximal atteint");
        'steps: for &step in steps.iter().filter(|&&p| p <= max_open) {
            while open_bases.len() < step {
                let d = copies.join(format!("t{:05}", open_bases.len()));
                copy_dir(&full, &d);
                open_bases.push(open(&d));
                if rss_mib() > rss_max {
                    stop = format!("plafond de {rss_max:.0} Mio atteint à {} bases", open_bases.len());
                    break 'steps;
                }
            }
            let rss = rss_mib();
            eprintln!("[sonde] 3 | {step:>5} bases ouvertes : RSS {rss:.0} Mio, soit {:.1} Mio par base", (rss - rss0) / step as f64);
        }
        let n = open_bases.len();
        let rss = rss_mib();
        eprintln!("[sonde] 3 | arrêt : {stop} ; {n} bases, RSS {rss:.0} Mio ({:.1} Mio par base)", (rss - rss0) / n.max(1) as f64);
        let t = Instant::now();
        for b in open_bases { close(b); }
        give_back();
        eprintln!("[sonde] 3 | fermeture des {n} bases : {:.0} ms ; RSS après {:.0} Mio", t.elapsed().as_secs_f64() * 1000.0, rss_mib());
        let _ = std::fs::remove_dir_all(&copies);
    }

    // 5. Le cache des soldes et des clés, en mémoire, par paliers ; puis son instantané.
    {
        let tenants: u32 = 1_000;
        let mut stop = String::from("palier maximal atteint");
        for &n in &[10_000usize, 100_000, 1_000_000, 10_000_000] {
            give_back();
            let rss0 = rss_mib();
            let t = Instant::now();
            let mut keys: HashMap<[u8; 32], KeyEntry> = HashMap::with_capacity(n);
            let mut balances: Vec<Vec<AccountEntry>> = (0..tenants).map(|_| Vec::with_capacity(n / tenants as usize + 1)).collect();
            for i in 0..n {
                let tenant = (i as u32) % tenants;
                let account = balances[tenant as usize].len() as u32;
                balances[tenant as usize].push(AccountEntry { balance: 50_000_000, monthly_cap: 200_000_000, month_spend: 0 });
                let mut fingerprint = [0u8; 32];
                fingerprint[..8].copy_from_slice(&(i as u64).to_le_bytes());
                fingerprint[8..16].copy_from_slice(&(i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15).to_le_bytes());
                keys.insert(fingerprint, KeyEntry { tenant, account, kind: 2 });
            }
            let ms = t.elapsed().as_secs_f64() * 1000.0;
            let rss = rss_mib();
            eprintln!("[sonde] 5 | cache de {n:>9} clients sur {tenants} tenants : {:.1} Mio ({:.0} octets par client), bâti en {ms:.0} ms",
                rss - rss0, (rss - rss0) * 1024.0 * 1024.0 / n as f64);

            // L'instantané : les soldes, à plat, écrits puis relus.
            let snapshot = root.join("instantane.bin");
            let t = Instant::now();
            {
                let mut f = std::io::BufWriter::new(std::fs::File::create(&snapshot).unwrap());
                for (tenant, accounts) in balances.iter().enumerate() {
                    for c in accounts {
                        f.write_all(&(tenant as u32).to_le_bytes()).unwrap();
                        f.write_all(&c.balance.to_le_bytes()).unwrap();
                        f.write_all(&c.monthly_cap.to_le_bytes()).unwrap();
                        f.write_all(&c.month_spend.to_le_bytes()).unwrap();
                    }
                }
                f.flush().unwrap();
            }
            let written = t.elapsed().as_secs_f64() * 1000.0;
            let t = Instant::now();
            let mut bytes = Vec::new();
            std::fs::File::open(&snapshot).unwrap().read_to_end(&mut bytes).unwrap();
            let mut reread: Vec<Vec<AccountEntry>> = (0..tenants).map(|_| Vec::new()).collect();
            for r in bytes.chunks_exact(28) {
                let tenant = u32::from_le_bytes(r[0..4].try_into().unwrap()) as usize;
                let read_i64 = |a: usize| i64::from_le_bytes(r[a..a + 8].try_into().unwrap());
                reread[tenant].push(AccountEntry { balance: read_i64(4), monthly_cap: read_i64(12), month_spend: read_i64(20) });
            }
            let read_back = t.elapsed().as_secs_f64() * 1000.0;
            eprintln!("[sonde] 5 | instantané de {n:>9} soldes : {:.1} Mio, écrit en {written:.0} ms, relu en {read_back:.0} ms",
                size_mib(&snapshot));
            drop(reread);
            drop(bytes);
            give_back();
            let _ = std::fs::remove_file(&snapshot);
            if rss > rss_max / 2.0 {
                stop = format!("le palier suivant passerait le plafond ({rss:.0} Mio tenus à {n} clients)");
                drop(keys);
                drop(balances);
                break;
            }
            drop(keys);
            drop(balances);
        }
        eprintln!("[sonde] 5 | arrêt : {stop}");
    }

    eprintln!("[sonde] fin ; RSS {:.0} Mio", rss_mib());
    let _ = std::fs::remove_dir_all(&root);
}
