#![cfg(feature = "rag3db-native")]
//! **Des lectures qui n'attendent pas l'écrivain** (page
//! 12-octobre-2026-arbre-principal/02). Lot L1 : la connexion de lecture.
//! Une lecture d'outil voit l'état validé pendant qu'une transaction
//! d'écriture est ouverte sur la connexion principale, sans l'attendre et
//! sans y entrer.

use rag3weaver::embedder::HashEmbedder;
use rag3weaver::{Catalog, CatalogConfig, Rag3dbConnection};

use crate::common::journal_de_l_index;

fn compte(cat: &Catalog, lecture: bool) -> i64 {
    let q = "MATCH (n:Essai) RETURN count(n)";
    let r = if lecture { cat.execute_read_with_params(q, &[]) } else { cat.execute_raw(q) };
    r.unwrap().rows[0][0].as_i64().unwrap()
}

/// **L'état d'avant, sans attendre** : une ligne validée, une seconde écrite
/// dans une transaction ouverte. La lecture la voit absente, et rend la main
/// tout de suite (dans le même fil : si elle attendait l'écrivain, le test ne
/// finirait pas). L'écrivain, lui, voit sa propre écriture. Après le COMMIT,
/// la lecture voit les deux.
#[test]
#[ignore]
fn une_lecture_voit_l_etat_valide_pendant_une_transaction_d_ecriture() {
    let conn = Rag3dbConnection::in_memory().expect("in-memory DB");
    let cat = Catalog::new(Box::new(conn), Box::new(HashEmbedder::new(8)), CatalogConfig::default());
    cat.execute_raw("CREATE NODE TABLE Essai(id INT64 PRIMARY KEY)").unwrap();
    cat.execute_raw("CREATE (:Essai {id: 1})").unwrap();
    assert_eq!(compte(&cat, true), 1);

    let ecrivain = cat.conn_arc();
    ecrivain.begin().unwrap();
    cat.execute_raw("CREATE (:Essai {id: 2})").unwrap();
    assert_eq!(compte(&cat, false), 2, "l'écrivain voit sa propre écriture");
    let t = std::time::Instant::now();
    assert_eq!(compte(&cat, true), 1, "la lecture voit l'état validé, pas la transaction ouverte");
    let ms = t.elapsed().as_millis();
    eprintln!("[lecture] pendant la transaction : {ms} ms");
    assert!(ms < 100, "la lecture n'attend pas l'écrivain : {ms} ms");
    ecrivain.commit().unwrap();
    assert_eq!(compte(&cat, true), 2, "après le COMMIT, la lecture voit les deux");
}

/// **Une lecture qui échoue ne défait pas l'écrivain** : une lecture fautive
/// sur la connexion de lecture, pendant la transaction, laisse la transaction
/// de l'écrivain entière (avant L1, une lecture sur la même connexion tournait
/// dans la transaction, et son échec la défaisait).
#[test]
#[ignore]
fn une_lecture_fautive_ne_defait_pas_la_transaction_de_l_ecrivain() {
    let conn = Rag3dbConnection::in_memory().expect("in-memory DB");
    let cat = Catalog::new(Box::new(conn), Box::new(HashEmbedder::new(8)), CatalogConfig::default());
    cat.execute_raw("CREATE NODE TABLE Essai(id INT64 PRIMARY KEY)").unwrap();
    let ecrivain = cat.conn_arc();
    ecrivain.begin().unwrap();
    cat.execute_raw("CREATE (:Essai {id: 7})").unwrap();
    assert!(cat.execute_read_with_params("MATCH (n:Absente) RETURN n", &[]).is_err(), "la lecture fautive échoue");
    ecrivain.commit().expect("la transaction de l'écrivain tient");
    assert_eq!(compte(&cat, true), 1);
}

/// **Le témoin de bout en bout** (lot L2) : un écrivain tient le mutex du
/// catalogue 2 s, avec une transaction ouverte qui retire la définition de
/// `update`. Pendant ce temps, l'outil `usages` (son gabarit réel, avec la
/// vue de lecture parmi ses services) répond sans l'attendre, avec l'état
/// d'avant (la définition est là), et dit qu'une écriture est en cours.
///
/// **Les deux bornes** (ticket recherche du 15 novembre 2026 : 107 ms pour
/// 100 sous une charge moyenne de 5, vert seul juste après). Attendre
/// l'écrivain coûte au moins le délai d'occupation du catalogue : sans la vue
/// de lecture, `usages` rend « Catalogue occupé » au bout de 1 001 ms (vu le
/// 15 novembre). La garde absolue est donc de 500 ms. La vitesse se juge contre `usages` sans
/// écrivain, mesuré dans ce même témoin et sous la même charge : au plus
/// 4 fois cette référence, jamais moins que les 100 ms d'avant. Sur une
/// machine au repos, la borne reste donc 100 ms.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn usages_repond_pendant_qu_un_ecrivain_tient_le_catalogue() {
    use rag3weaver::code::{analyze, default_scope_chunking, register_code_schema};
    use rag3weaver::dataflow::graph_tool::GraphTool;
    use rag3weaver::dataflow::node_factories::register_builtins;
    use rag3weaver::dataflow::node_registry::NodeRegistry;
    use rag3weaver::dataflow::ServiceRegistry;
    use std::sync::{Arc, Mutex};

    let conn = Rag3dbConnection::in_memory().expect("in-memory DB");
    let boxed: Box<dyn rag3weaver::connection::DbConnection> = Box::new(conn);
    boxed.execute(&format!("LOAD EXTENSION '{}'", crate::common::vector_extension())).unwrap();
    let mut cat = Catalog::new(boxed, Box::new(HashEmbedder::new(64)), CatalogConfig { name: Some("lectures-e2e".into()), embedding_dim: 64, ..Default::default() });
    cat.initialize().unwrap();
    register_code_schema(&mut cat, default_scope_chunking()).unwrap();
    let fichiers = vec![
        ("table.rs".to_string(), "pub fn update(x: u32) -> u32 {\n    x + 1\n}\n".to_string()),
        ("appel.rs".to_string(), "use crate::table::update;\n\npub fn appel() -> u32 {\n    update(1)\n}\n".to_string()),
    ];
    cat.ingest_code(&analyze("/projet", fichiers)).unwrap();
    let vue = cat.read_view_cell();
    let catalog = Arc::new(Mutex::new(cat));

    let mut registry = NodeRegistry::new();
    register_builtins(&mut registry);
    let tool = GraphTool::from_mermaid(include_str!("../templates/tools/usages.mmd")).unwrap().bind(&registry).unwrap();
    let mut services = ServiceRegistry::new();
    services.register("catalog", catalog.clone());
    services.register(rag3weaver::read_view::READ_VIEW_SERVICE, vue);
    let services = Arc::new(services);
    let usages = || tool.execute(&registry, services.clone(), &serde_json::json!({"name": "update"})).unwrap().to_string();
    // La référence : `usages` sans écrivain, après un premier appel qui chauffe.
    usages();
    let t = std::time::Instant::now();
    usages();
    let reference = t.elapsed().as_millis();

    // L'écrivain : le mutex, une transaction qui retire `update`, 2 s.
    let (pret, attendre) = std::sync::mpsc::channel();
    let ecrivain = {
        let catalog = catalog.clone();
        std::thread::spawn(move || {
            let cat = catalog.lock().unwrap();
            let conn = cat.conn_arc();
            conn.begin().unwrap();
            cat.execute_raw("MATCH (s:Scope) WHERE s.name = 'update' DETACH DELETE s").unwrap();
            pret.send(()).unwrap();
            std::thread::sleep(std::time::Duration::from_secs(2));
            conn.rollback().unwrap();
        })
    };
    attendre.recv().unwrap();

    let t = std::time::Instant::now();
    let out = usages();
    let ms = t.elapsed().as_millis();
    let borne = (reference * 4).max(100);
    eprintln!("[lecture] usages pendant l'écriture : {ms} ms (sans écrivain : {reference} ms, borne {borne} ms)\n{out}");
    ecrivain.join().unwrap();
    assert!(ms < 500, "usages n'attend pas l'écrivain (l'attendre coûte le délai d'occupation, 1 s) : {ms} ms");
    assert!(ms <= borne, "usages pendant l'écrivain, au plus 4 fois usages sans lui ({reference} ms) : {ms} ms");
    assert!(out.contains("table.rs"), "l'état d'avant : la définition est là : {out}");
    assert!(out.contains("écriture de l'index est en cours"), "la réponse le dit : {out}");
}

/// Le gabarit de code livré, copié sous `dir` sur un petit dépôt (`ws/src/a.rs`),
/// sans commandes : le manifeste prêt à ouvrir.
#[cfg(feature = "code")]
fn manifeste_code(dir: &std::path::Path, nom: &str) -> std::path::PathBuf {
    manifeste_code_sur(dir, nom, None)
}

/// Le même, sur une copie de `depot` (un vrai dossier de code) au lieu du petit
/// dépôt.
#[cfg(feature = "code")]
fn manifeste_code_sur(dir: &std::path::Path, nom: &str, depot: Option<&std::path::Path>) -> std::path::PathBuf {
    use serde_json::{json, Value};
    use std::path::Path;
    fn copier(src: &Path, dst: &Path) {
        std::fs::create_dir_all(dst).unwrap();
        for e in std::fs::read_dir(src).unwrap() {
            let e = e.unwrap();
            let cible = dst.join(e.file_name());
            if e.file_type().unwrap().is_dir() {
                copier(&e.path(), &cible);
            } else {
                std::fs::copy(e.path(), &cible).unwrap();
            }
        }
    }
    let gabarits = Path::new(env!("CARGO_MANIFEST_DIR")).join("templates");
    let t = dir.join("templates");
    copier(&gabarits.join("tools"), &t.join("tools"));
    copier(&gabarits.join("backends/code"), &t.join("backends/code"));
    let ws = dir.join("ws");
    match depot {
        Some(depot) => copier(depot, &ws.join("src")),
        None => {
            std::fs::create_dir_all(ws.join("src")).unwrap();
            std::fs::write(ws.join("src/a.rs"), "pub fn alpha() -> u32 {\n    beta() + 1\n}\n\npub fn beta() -> u32 {\n    41\n}\n").unwrap();
        }
    }
    let chemin = t.join("backends/code/backend.json");
    let mut m: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
    m["name"] = json!(nom);
    m["database"] = json!(dir.join("code.rag3db").to_string_lossy());
    m["vector_extension"] = json!(crate::common::vector_extension());
    m["workspace"]["root"] = json!(ws.to_string_lossy());
    m["workspace"]["commands"] = json!("off");
    m["tools"].as_object_mut().unwrap().remove("run_command");
    m["tools"].as_object_mut().unwrap().remove("wait_output");
    std::fs::write(&chemin, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    chemin
}

/// **Les outils de lecture du code n'attendent pas l'écrivain** (lot L4,
/// 18 octobre 2026). Le septième rejeu de codeparsers : un `search_code`
/// tombé pendant la réaction de la montre attendait le mutex du catalogue
/// (`SearchSourceNode`, la cible de la recherche), et l'hôte, qui sérialise
/// les appels d'un backend, faisait attendre les autres derrière lui. Ici le
/// gabarit de code livré sur un petit dépôt, indexé ; puis un fil tient le
/// mutex 2 s, et chaque outil de lecture, par `call_in` comme une session de
/// l'hôte, répond sous 100 ms avec l'état d'avant.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn les_outils_de_lecture_du_code_n_attendent_pas_l_ecrivain() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::{json, Value};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let chemin = manifeste_code(dir, "lectures-l4");

    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared.open(Box::new(Rag3dbConnection::new(&base).expect("la base")), None).expect("l'ouverture");

    // L'index, jusqu'à sa ligne de fin dans son journal.
    let texte = |r: &Value| r.to_string();
    let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    loop {
        let lu = std::fs::read_to_string(&journal).unwrap_or_default();
        if lu.contains("indexation terminée") {
            break;
        }
        assert!(!lu.contains("indexation échouée"), "{lu}");
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
        std::thread::sleep(Duration::from_millis(100));
    }
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let avant = texte(&backend.call_in(&cellule, "usages", json!({"name": "beta"})).expect("usages avant"));
    assert!(avant.contains("a.rs"), "l'état d'avant connaît beta : {avant}");

    // L'écrivain : le mutex, tenu jusqu'à ce que le témoin le rende (1er décembre 2026, ticket
    // 2026-12-01-le-temoin-des-lecteurs-sans-ecrivain-mesure-la-machine) : la preuve est un événement — chaque outil
    // répond pendant que l'écrivain tient encore le mutex —, pas une horloge. Sous une charge de 28 cœurs, « < 100 ms »
    // rougissait sur 103 ms d'un search_code qui n'attendait personne.
    let (pret, attendre) = std::sync::mpsc::channel();
    let (rendre, rendu_attendu) = std::sync::mpsc::channel::<()>();
    let ecrivain = {
        let catalog = backend.catalog.clone();
        std::thread::spawn(move || {
            let _tenu = catalog.lock().unwrap();
            pret.send(()).unwrap();
            let _ = rendu_attendu.recv();
        })
    };
    attendre.recv().unwrap();

    let appels = [
        ("search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"}), "a.rs"),
        ("read_file", json!({"path": "src/a.rs"}), "alpha"),
        ("grep_files", json!({"pattern": "beta"}), "a.rs"),
        ("list_files", json!({}), "a.rs"),
        ("schema", json!({}), "Scope"),
        ("usages", json!({"name": "beta"}), "a.rs"),
        ("outline", json!({"path": "src/a.rs"}), "alpha"),
    ];
    // Chaque appel dans un fil : un appel qui attendrait l'écrivain ne revient pas tant qu'il tient le mutex. Les
    // 30 s ne bornent que la panne (un appel bloqué), jamais la vitesse de la machine.
    let backend = std::sync::Arc::new(backend);
    let mut mesures = Vec::new();
    let mut bloques = Vec::new();
    for (outil, args, attendu) in appels {
        let (envoi, reponse) = std::sync::mpsc::channel();
        let (b, c) = (backend.clone(), cellule.clone());
        let t = Instant::now();
        std::thread::spawn(move || {
            let _ = envoi.send(b.call_in(&c, outil, args));
        });
        match reponse.recv_timeout(Duration::from_secs(30)) {
            Ok(r) => {
                let rendu = texte(&r.unwrap_or_else(|e| panic!("{outil} : {e}")));
                eprintln!("[lecture L4] {outil} : {} ms, l'écrivain tenant le mutex", t.elapsed().as_millis());
                mesures.push((outil, rendu.contains(attendu), rendu));
            }
            Err(_) => bloques.push(outil),
        }
    }
    rendre.send(()).unwrap();
    ecrivain.join().unwrap();
    assert!(bloques.is_empty(), "ces outils attendent l'écrivain (aucune réponse tant qu'il tient le mutex) : {bloques:?}");
    for (outil, vu, rendu) in &mesures {
        assert!(*vu, "{outil} rend l'état d'avant : {rendu}");
    }
}

/// **`outline`, le plan d'un fichier, est un Plan déclaré** (25 octobre 2026) : le premier
/// (`templates/backends/code/plans/outline.json`), sur la table `Scope` du schéma nommé du
/// workspace, que le manifeste ne déclare pas. Il rend les scopes du fichier dans l'ordre, avec
/// leur genre et leurs lignes, et dit sa marque : lus par l'analyseur, pas par un compilateur.
/// Un chemin sans scope le dit ; un appel sans `path` est refusé en le nommant.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn outline_rend_le_plan_d_un_fichier_par_un_plan_declare() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::json;
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code(tmp.path(), "outline");
    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge, son Plan sur Scope compris");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared.open(Box::new(Rag3dbConnection::new(&base).expect("la base")), None).expect("l'ouverture");
    let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    while !std::fs::read_to_string(&journal).unwrap_or_default().contains("indexation terminée") {
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini");
        std::thread::sleep(Duration::from_millis(100));
    }

    let rendu = backend.call("outline", json!({"path": "src/a.rs"})).expect("outline").to_string();
    eprintln!("{rendu}");
    let (a, b) = (rendu.find("`alpha`").expect("alpha"), rendu.find("`beta`").expect("beta"));
    assert!(a < b, "dans l'ordre du fichier : {rendu}");
    assert!(rendu.contains("src/a.rs:1-3") && rendu.contains("src/a.rs:5-7"), "les lignes de chaque scope : {rendu}");
    assert!(rendu.contains("pas par un compilateur"), "la marque est dite : {rendu}");
    assert!(rendu.contains("scopes**"), "le compte : {rendu}");

    let vide = backend.call("outline", json!({"path": "src/absent.rs"})).expect("outline d'un chemin absent").to_string();
    assert!(vide.contains("Aucun scope"), "un chemin sans scope le dit : {vide}");
    let refus = backend.call("outline", json!({})).map(|v| v.to_string()).unwrap_or_else(|e| e.to_string());
    assert!(refus.contains("path"), "un appel sans path nomme le paramètre : {refus}");
}

/// **`outline` en json, pour une interface** (la vue outline de l'IDE) : le rendu d'un Plan
/// déclaré rend ses lignes, son total et sa provenance, toujours ces trois clés. Les lignes sont
/// celles du Plan (`returns`), dans l'ordre du fichier ; la provenance est celle que l'outil dit
/// en markdown, mot pour mot. Un chemin sans scope rend des lignes vides et un total nul.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn outline_en_json_rend_les_lignes_du_plan_son_total_et_sa_provenance() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::{json, Value};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code(tmp.path(), "outline-json");
    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared.open(Box::new(Rag3dbConnection::new(&base).expect("la base")), None).expect("l'ouverture");
    let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    while !std::fs::read_to_string(&journal).unwrap_or_default().contains("indexation terminée") {
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini");
        std::thread::sleep(Duration::from_millis(100));
    }

    // Le texte rendu par l'outil, où qu'il soit dans la réponse.
    let texte = |v: Value| -> String {
        match v {
            Value::String(s) => s,
            autre => autre["result"].as_str().map(str::to_string).unwrap_or_else(|| autre.to_string()),
        }
    };
    // En json, le résultat est un objet (pas un texte) : la ligne de fraîcheur de l'index va dans
    // `freshness`, elle ne le préfixe pas.
    let json_de = |args: Value| -> Value {
        let r = backend.call("outline", args).expect("outline en json");
        assert!(r["result"].is_object(), "un objet, pas un texte : {r}");
        r["result"].clone()
    };
    let v = json_de(json!({"path": "src/a.rs", "format": "json"}));
    eprintln!("{v}");
    let mut cles: Vec<&String> = v.as_object().expect("un objet").keys().collect();
    cles.sort();
    assert_eq!(cles, ["provenance", "rows", "total"], "les trois clés, toujours : {v}");
    let noms: Vec<&str> = v["rows"].as_array().unwrap().iter().filter_map(|r| r["name"].as_str()).collect();
    assert_eq!(noms, ["alpha", "beta"], "dans l'ordre du fichier : {v}");
    let alpha = &v["rows"][0];
    assert_eq!((alpha["start_line"].clone(), alpha["end_line"].clone()), (json!(1), json!(3)), "les lignes : {alpha}");
    for champ in ["_uuid", "scope_type", "parent_name", "signature", "file_path", "language"] {
        assert!(alpha.get(champ).is_some(), "la colonne {champ} du Plan : {alpha}");
    }
    assert_eq!(v["total"], json!(2), "{v}");
    let markdown = texte(backend.call("outline", json!({"path": "src/a.rs"})).expect("outline"));
    // La marque d'avant, octet pour octet (apostrophe droite comprise) : le markdown ne change
    // pas, il la lit maintenant dans l'outil au lieu de l'avoir en dur.
    const MARQUE: &str = "Lu par l'analyseur (tree-sitter), pas par un compilateur : une macro peut cacher un scope.";
    assert_eq!(v["provenance"], json!(MARQUE), "{v}");
    // Le markdown entier, octet pour octet, tel que master le rendait avant ce lot (capturé le
    // 25 octobre 2026 sur bc0215cdc), hors la ligne d'état de l'index, qui porte un chemin
    // temporaire.
    let avant = "**2 scopes**, dans l'ordre du fichier :\n\n- function `alpha` — src/a.rs:1-3\n  `fn alpha() -> u32`\n- function `beta` — src/a.rs:5-7\n  `fn beta() -> u32`\n\n_Lu par l'analyseur (tree-sitter), pas par un compilateur : une macro peut cacher un scope._";
    let corps = markdown.split_once("\n\n").filter(|(etat, _)| etat.starts_with("> index")).map_or(markdown.as_str(), |(_, reste)| reste);
    assert_eq!(corps, avant, "le markdown d'outline ne change pas");

    // Le plafond de limit vaut aussi en json, et le total reste compté au-delà : une vue sait
    // qu'il en manque.
    let borne = json_de(json!({"path": "src/a.rs", "format": "json", "limit": 1}));
    assert_eq!((borne["rows"].as_array().unwrap().len(), borne["total"].clone()), (1, json!(2)), "rows < total : {borne}");

    let vide = json_de(json!({"path": "src/absent.rs", "format": "json"}));
    assert_eq!((vide["rows"].clone(), vide["total"].clone()), (json!([]), json!(0)), "{vide}");
}

/// **A relay that starts listening late**: its address is reserved at once (a port bound then released, nothing
/// listening), and [`LateRelay::start`] makes it relay to the pass's embedding services (`RAG3WEAVER_SERVICE_EMBED`,
/// or `RAG3WEAVER_EMBED_SERVICE`). A service that comes back, reproducibly.
#[allow(dead_code)]
struct LateRelay {
    address: String,
}

#[allow(dead_code)]
fn late_relay() -> LateRelay {
    let reserved = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = reserved.local_addr().unwrap().to_string();
    drop(reserved);
    LateRelay { address }
}

#[allow(dead_code)]
impl LateRelay {
    fn start(&self) {
        use std::io::{Read, Write};
        use std::net::{TcpListener, TcpStream};
        let upstream = ["RAG3WEAVER_SERVICE_EMBED", "RAG3WEAVER_EMBED_SERVICE"]
            .iter()
            .find_map(|v| std::env::var(v).ok().filter(|s| !s.trim().is_empty()))
            .expect("the pass's embedding service (RAG3WEAVER_SERVICE_EMBED)");
        let upstream = upstream.split(',').next().unwrap().trim().to_string();
        let listener = TcpListener::bind(&self.address).expect("the reserved address is free again");
        std::thread::spawn(move || {
            for client in listener.incoming().flatten() {
                let Ok(server) = TcpStream::connect(&upstream) else { continue };
                for (mut from, mut to) in [(client.try_clone().unwrap(), server.try_clone().unwrap()), (server, client)] {
                    std::thread::spawn(move || {
                        let mut b = [0u8; 65536];
                        while let Ok(n) = from.read(&mut b) {
                            if n == 0 || to.write_all(&b[..n]).is_err() {
                                break;
                            }
                        }
                        let _ = to.shutdown(std::net::Shutdown::Write);
                    });
                }
            }
        });
    }
}

/// **Aucune prise bloquante du mutex du catalogue sur le chemin d'une lecture**
/// (19 octobre 2026). La garde des nœuds de lecture (`lecture_sans_mutex_tests`)
/// n'avait pas vu `Backend::run`, qui prenait le mutex à chaque appel pour le
/// bus du run (5f9cf0983) : `search_code` y attendait l'écrivain 2 s. Ici le
/// chemin entier, depuis `DaemonHost::call` : le témoin tient le mutex **sans
/// borne**, et chaque outil de lecture doit répondre pendant qu'il le tient.
/// Une seule prise bloquante, où qu'elle soit (hôte, backend, services,
/// nœuds), et l'appel ne revient pas : c'est un compteur de prises qui doit
/// valoir zéro, sans instrumenter chaque prise.
#[cfg(all(feature = "code", feature = "daemon"))]
#[test]
#[ignore]
fn un_outil_de_lecture_ne_prend_jamais_le_mutex_du_catalogue() {
    use rag3weaver::backend::PreparedBackend;
    use rag3weaver::daemon_host::DaemonHost;
    use serde_json::{json, Value};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let m = manifeste_code(dir, "lectures-sans-mutex");
    // **The embedding service comes back after the opening** (1 December 2026, ticket
    // 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas: « 6 référence(s) à l'instance précédente tenue(s) après
    // 10s »). Under load the pass's service may not answer at the opening; when it answers again, the host reopens the
    // backend at the next call. Here, reproducibly: the manifest names an address where nothing listens yet, and a relay
    // to the pass's service starts listening there once the index has ended. The witness must judge the reads across
    // that reopening, so it keeps only weak references to the catalogs it sees: a strong one would hold the previous
    // instance's base, and the reopening would wait 10 s for it, then fail.
    let late_service = late_relay();
    let mut manifest: Value = serde_json::from_slice(&std::fs::read(&m).unwrap()).unwrap();
    manifest["embeddings"]["address"] = json!(late_service.address);
    std::fs::write(&m, serde_json::to_vec_pretty(&manifest).unwrap()).unwrap();
    let catalogues: Arc<Mutex<Vec<std::sync::Weak<Mutex<rag3weaver::Catalog>>>>> = Arc::default();
    let pour_l_ouvreur = catalogues.clone();
    let host = Arc::new(DaemonHost::with_opener(Box::new(move |prepared: PreparedBackend| {
        let base = prepared.path(&prepared.manifest.database);
        let conn = Rag3dbConnection::new(&base).map_err(|e| e.to_string())?;
        // As the host opens: the embedding service if it answers, else none and the reason (a reopening then takes the
        // service that came back, instead of opening without it again).
        let (embedder, raison) = prepared.embedder_or_absent();
        let backend = prepared.open_with_reason(Box::new(conn), embedder, raison)?;
        backend.set_intervalle_de_retente_embarqueur(Duration::from_millis(100));
        pour_l_ouvreur.lock().unwrap().push(Arc::downgrade(&backend.catalog));
        Ok(backend)
    })));
    let s = host.open_session("garde-du-mutex", None, vec![], None);
    let ok = |r: Value| -> Value {
        assert_eq!(r["ok"], json!(true), "{r}");
        r
    };
    ok(host.open(Some(&s), &m));

    // L'index, jusqu'à sa ligne de fin dans son journal.
    let lance = ok(host.call(Some(&s), &m, "index", json!({"confirm": true})));
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    loop {
        let lu = std::fs::read_to_string(&journal).unwrap_or_default();
        if lu.contains("indexation terminée") {
            break;
        }
        assert!(!lu.contains("indexation échouée"), "{lu}");
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
        std::thread::sleep(Duration::from_millis(100));
    }
    // The service answers from now on: the first call below reopens the backend.
    late_service.start();
    std::thread::sleep(Duration::from_millis(200));
    // Un premier passage, mutex libre : chaque outil répond, et rend ce qu'il faut.
    let appels = [
        ("search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"}), "a.rs"),
        ("read_file", json!({"path": "src/a.rs"}), "alpha"),
        ("grep_files", json!({"pattern": "beta"}), "a.rs"),
        ("list_files", json!({}), "a.rs"),
        ("schema", json!({}), "Scope"),
        ("usages", json!({"name": "beta"}), "a.rs"),
        ("outline", json!({"path": "src/a.rs"}), "alpha"),
    ];
    for (outil, args, attendu) in &appels {
        let r = ok(host.call(Some(&s), &m, outil, args.clone())).to_string();
        assert!(r.contains(attendu), "{outil}, mutex libre : {r}");
    }

    // Le mutex tenu sans borne, pendant que chaque outil est appelé.
    let catalogue = catalogues.lock().unwrap().last().unwrap().upgrade().expect("the catalog of the open instance");
    assert!(catalogues.lock().unwrap().len() >= 2, "the returning service reopened the backend");
    let tenu = catalogue.lock().unwrap();
    let mut sans_reponse = Vec::new();
    for (outil, args, attendu) in appels {
        let (envoi, reponse) = std::sync::mpsc::channel();
        let (host, s, m) = (host.clone(), s.clone(), m.clone());
        std::thread::spawn(move || {
            let _ = envoi.send(host.call(Some(&s), &m, outil, args));
        });
        match reponse.recv_timeout(Duration::from_secs(30)) {
            Ok(r) => {
                let r = ok(r).to_string();
                assert!(r.contains(attendu), "{outil}, mutex tenu : {r}");
            }
            Err(_) => sans_reponse.push(outil),
        }
        // Un appel resté bloqué reprend à la libération ; les suivants se
        // jouent quand même. Tant que le slot d'un backend est un Mutex (avant
        // L5), un appel bloqué le retient, et les suivants sont nommés avec lui.
    }
    drop(tenu);
    assert!(sans_reponse.is_empty(), "ces outils de lecture prennent le mutex du catalogue : {sans_reponse:?}");
    host.shutdown();
}

/// **La mesure de L6** (19 octobre 2026), sur un vrai dossier de code
/// (`RAG3WEAVER_MESURE_ARBRE`, copié) : la durée des appels de lecture au repos
/// (`search_code`, `usages`), puis sous l'écrivain de production — la montre,
/// qui réindexe en lot (transaction, COPY) chaque fichier touché — avec quatre
/// lecteurs en boucle. Elle dit le p50, le p99 et le maximum, ce que l'hôte
/// compte (`reads` : instantanés écourtés, appels sans instantané) ; le
/// journal dit si un COMMIT de l'écrivain a attendu un lecteur jusqu'à
/// l'échec (« Timeout waiting for active transactions »). Sans la variable,
/// rien n'est mesuré, et le test le dit.
#[cfg(all(feature = "code", feature = "daemon"))]
#[test]
#[ignore]
fn mesure_des_instantanes_sur_un_vrai_depot() {
    use rag3weaver::backend::PreparedBackend;
    use rag3weaver::daemon_host::DaemonHost;
    use serde_json::{json, Value};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    let Some(depot) = std::env::var_os("RAG3WEAVER_MESURE_ARBRE").map(std::path::PathBuf::from) else {
        eprintln!("[mesure L6] RAG3WEAVER_MESURE_ARBRE absent : rien n'est mesuré");
        return;
    };
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path();
    let m = manifeste_code_sur(dir, "mesure-l6", Some(&depot));
    let host = Arc::new(DaemonHost::with_opener(Box::new(move |prepared: PreparedBackend| {
        let base = prepared.path(&prepared.manifest.database);
        let conn = Rag3dbConnection::new(&base).map_err(|e| e.to_string())?;
        prepared.open(Box::new(conn), None)
    })));
    let s = host.open_session("mesure-l6", None, vec![], None);
    let ok = |r: Value| -> Value {
        assert_eq!(r["ok"], json!(true), "{r}");
        r
    };
    ok(host.open(Some(&s), &m));
    let t = Instant::now();
    let lance = ok(host.call(Some(&s), &m, "index", json!({"confirm": true})));
    let journal = journal_de_l_index(&lance);
    loop {
        let lu = std::fs::read_to_string(&journal).unwrap_or_default();
        if lu.contains("indexation terminée") {
            break;
        }
        assert!(!lu.contains("indexation échouée"), "{lu}");
        assert!(t.elapsed() < Duration::from_secs(1800), "l'index n'a pas fini : {lu}");
        std::thread::sleep(Duration::from_millis(500));
    }
    eprintln!("[mesure L6] index : {:.1} s", t.elapsed().as_secs_f64());

    let requetes = ["catalog", "read view", "snapshot", "transaction", "checkpoint", "lock", "search", "embedding", "index", "reaction"];
    let appel = |host: &DaemonHost, outil: &str, args: Value| -> (Duration, bool) {
        let t = Instant::now();
        let r = host.call(Some(&s), &m, outil, args);
        (t.elapsed(), r["ok"] == json!(true))
    };
    let resume = |nom: &str, mut d: Vec<Duration>| {
        d.sort();
        let q = |p: f64| d[((d.len() as f64 * p).ceil() as usize).saturating_sub(1).min(d.len() - 1)].as_millis();
        eprintln!("[mesure L6] {nom} : n={} p50={} ms p99={} ms max={} ms", d.len(), q(0.5), q(0.99), d.last().unwrap().as_millis());
    };
    let mut repos_search = Vec::new();
    let mut repos_usages = Vec::new();
    let appels: usize = std::env::var("RAG3WEAVER_MESURE_APPELS").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    for i in 0..appels {
        let (d, bon) = appel(&host, "search_code", json!({"query": requetes[i % requetes.len()], "options": {}, "mode": "indexed"}));
        assert!(bon, "search_code au repos");
        repos_search.push(d);
        let (d, bon) = appel(&host, "usages", json!({"name": "new"}));
        assert!(bon, "usages au repos");
        repos_usages.push(d);
    }
    resume("search_code au repos", repos_search);
    resume("usages au repos", repos_usages);
    // `RAG3WEAVER_MESURE_REPOS_SEUL` : la mesure au repos seulement (l'écart
    // d'usages, à binaire égal avec `RAG3WEAVER_READ_POOL=0`).
    if std::env::var_os("RAG3WEAVER_MESURE_REPOS_SEUL").is_some() {
        host.shutdown();
        return;
    }

    // Sous l'écrivain : trois tours, chacun touche tous les fichiers ; quatre
    // lecteurs en boucle pendant ce temps.
    let fin = Arc::new(AtomicBool::new(false));
    let lecteurs: Vec<_> = (0..4)
        .map(|k| {
            let (host, s, m, fin) = (host.clone(), s.clone(), m.clone(), fin.clone());
            std::thread::spawn(move || {
                let mut d = Vec::new();
                let mut refus = 0usize;
                let mut i = k;
                while !fin.load(Ordering::Relaxed) {
                    let t = Instant::now();
                    let q = ["catalog", "lock", "index"][i % 3];
                    let r = if i % 2 == 0 {
                        host.call(Some(&s), &m, "search_code", json!({"query": q, "options": {}, "mode": "indexed"}))
                    } else {
                        host.call(Some(&s), &m, "usages", json!({"name": "new"}))
                    };
                    d.push(t.elapsed());
                    if r["ok"] != json!(true) {
                        refus += 1;
                    }
                    i += 1;
                }
                (d, refus)
            })
        })
        .collect();
    let fichiers: Vec<std::path::PathBuf> = {
        fn tous(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    tous(&p, out);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    out.push(p);
                }
            }
        }
        let mut v = Vec::new();
        tous(&dir.join("ws/src"), &mut v);
        v
    };
    for tour in 0..3 {
        let marque = format!("marque_mesure_l6_{tour}");
        for (j, f) in fichiers.iter().enumerate() {
            let mut texte = std::fs::read_to_string(f).unwrap();
            if j == 0 {
                texte.push_str(&format!("\npub fn {marque}() {{}}\n"));
            } else {
                texte.push_str(&format!("\n// {marque}\n"));
            }
            std::fs::write(f, texte).unwrap();
        }
        let t = Instant::now();
        loop {
            let r = host.call(Some(&s), &m, "usages", json!({"name": marque}));
            if r.to_string().contains(&marque) && r.to_string().contains(".rs") {
                break;
            }
            assert!(t.elapsed() < Duration::from_secs(600), "le tour {tour} n'est pas réindexé : {r}");
            std::thread::sleep(Duration::from_millis(500));
        }
        eprintln!("[mesure L6] tour {tour} : {} fichiers réindexés en {:.1} s", fichiers.len(), t.elapsed().as_secs_f64());
    }
    fin.store(true, Ordering::Relaxed);
    let mut sous = Vec::new();
    let mut refus = 0;
    for l in lecteurs {
        let (d, r) = l.join().unwrap();
        sous.extend(d);
        refus += r;
    }
    resume("lectures sous l'écrivain", sous);
    eprintln!("[mesure L6] lectures refusées sous l'écrivain : {refus}");
    eprintln!("[mesure L6] état : {}", host.state());
    eprintln!("[mesure L6] describe : {}", host.describe(Some(&s), &m));
    host.shutdown();
}

/// L'embarqueur du gabarit de code, sans service : le nom et la dimension de
/// `granite-278m`, des vecteurs de hachage. Il n'est pas un factice (l'ouverture
/// refuse un factice), donc la branche dense lit vraiment son index.
#[cfg(feature = "code")]
struct GraniteDeHachage(HashEmbedder);

#[cfg(feature = "code")]
impl rag3weaver::embedder::Embedder for GraniteDeHachage {
    fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, rag3weaver::embedder::EmbedError> {
        self.0.embed(texts)
    }
    fn dim(&self) -> usize {
        768
    }
    fn name(&self) -> &str {
        "granite-278m"
    }
}

/// Le gabarit de code ouvert sur le petit dépôt, avec la branche dense
/// (`GraniteDeHachage`), indexé jusqu'à la ligne de fin de son journal.
#[cfg(feature = "code")]
fn code_indexe_avec_vecteurs(dir: &std::path::Path, nom: &str) -> rag3weaver::backend::Backend {
    code_indexe_avec_vecteurs_sur(dir, nom, None)
}

/// Le même, sur une copie de `depot` au lieu du petit dépôt.
#[cfg(feature = "code")]
fn code_indexe_avec_vecteurs_sur(dir: &std::path::Path, nom: &str, depot: Option<&std::path::Path>) -> rag3weaver::backend::Backend {
    indexed_code_from_manifest(&manifeste_code_sur(dir, nom, depot))
}

/// Le backend de ce manifeste, ouvert avec le granit de hachage et indexé jusqu'à la ligne de fin de son journal.
#[cfg(feature = "code")]
fn indexed_code_from_manifest(chemin: &std::path::Path) -> rag3weaver::backend::Backend {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::json;
    use std::time::{Duration, Instant};

    let prepared = PreparedBackend::load(chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared
        .open(Box::new(Rag3dbConnection::new(&base).expect("la base")), Some(Box::new(GraniteDeHachage(HashEmbedder::new(768)))))
        .expect("l'ouverture");
    let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    loop {
        let lu = std::fs::read_to_string(&journal).unwrap_or_default();
        if lu.contains("indexation terminée") {
            break;
        }
        assert!(!lu.contains("indexation échouée"), "{lu}");
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
        std::thread::sleep(Duration::from_millis(100));
    }
    backend
}

/// **Un index vectoriel retiré ne fait plus tomber la recherche hybride**
/// (ticket 2026-10-25-un-signal-en-panne-fait-tomber-la-recherche-hybride-entiere).
/// Le rattrapage d'une grosse dette de vecteurs retire l'index le temps de
/// payer, en posant son drapeau. Avant : la branche dense lisait l'index
/// absent, l'échec au binder condamnait la transaction en lecture que tous
/// les signaux de l'appel partagent (L6), et `search_code` rendait « every
/// signal branch is down ». Après : les mots répondent, et la réponse dit que
/// le dense manque, et pourquoi. `drapeau` : retiré comme par le rattrapage
/// (le drapeau posé), ou absent sans raison connue.
#[cfg(feature = "code")]
fn la_recherche_se_replie_sans_l_index_vectoriel(nom: &str, drapeau: bool, raison: &str) {
    use serde_json::json;

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), nom);
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = || backend.call_in(&cellule, "search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"}));
    // La fin de l'index ne dit pas que les vecteurs sont posés : sous charge,
    // l'embarquement suit encore (« modèle non disponible sur cet index »). On
    // attend que le dense réponde avant de retirer son index.
    let debut = std::time::Instant::now();
    let avant = loop {
        let r = cherche().expect("la recherche avant le retrait").to_string();
        if !r.contains("dense signal") || debut.elapsed() > std::time::Duration::from_secs(120) {
            break r;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    assert!(avant.contains("a.rs"), "avant le retrait : {avant}");
    assert!(!avant.contains("dense signal"), "avant le retrait, le dense répond : {avant}");

    // **Le coût de la question** que pose désormais la branche dense, à côté
    // d'une recherche entière : cent de chaque, la médiane.
    {
        use std::time::Instant;
        let mediane = |mut v: Vec<u128>| {
            v.sort();
            v[v.len() / 2]
        };
        let question = "CALL SHOW_INDEXES() RETURN *";
        let questions: Vec<u128> = (0..100)
            .map(|_| {
                let t = Instant::now();
                backend.catalog.lock().unwrap().execute_read_with_params(question, &[]).expect("la question");
                t.elapsed().as_micros()
            })
            .collect();
        let recherches: Vec<u128> = (0..100)
            .map(|_| {
                let t = Instant::now();
                cherche().expect("la recherche");
                t.elapsed().as_micros()
            })
            .collect();
        eprintln!(
            "[mesure repli dense] SHOW_INDEXES : {} µs ; search_code entier : {} µs (médianes sur 100)",
            mediane(questions),
            mediane(recherches)
        );
    }

    {
        let cat = backend.catalog.lock().unwrap();
        // La table des morceaux de la forme de la base (version de scope).
        let t = rag3weaver::code::scope_chunks(&cat).expect("la table des morceaux du code").table;
        let index = cat.vector_storage(&t).expect("le stockage du modèle").index;
        if drapeau {
            cat.execute_raw(&format!(
                "MERGE (m:_catalog_meta {{_key: 'vector_index_dropped:{t}:{index}'}}) SET m._value = 'embedding'"
            ))
            .expect("le drapeau");
        }
        cat.execute_raw(&format!("CALL DROP_VECTOR_INDEX('{t}', '{index}')")).expect("le retrait");
    }

    let apres = cherche().unwrap_or_else(|e| panic!("la recherche tombe en entier sans l'index vectoriel : {e}"));
    let apres = apres.to_string();
    assert!(apres.contains("a.rs"), "les mots répondent seuls : {apres}");
    assert!(apres.contains("dense signal is not available"), "la réponse dit que le dense manque : {apres}");
    assert!(apres.contains(raison), "et pourquoi ({raison}) : {apres}");
}

/// **`search_code` avant tout index balaie les fichiers** (Lucie, 18 novembre 2026, ticket
/// `docs/recherche/tickets/2026-11-14-search-code-avant-l-index-ne-balaie-plus-les-fichiers.md`).
/// Sur une base neuve, rien n'est indexé et aucun masque d'admission n'existe encore : sans `view`,
/// la seule vue est le worktree du backend, et ses fichiers sont ce que le balayage lit. La recherche
/// balaie et le dit. Sous une `view` explicite, la règle de c67ca39c6 reste : pas de repli sur des
/// fichiers non masqués.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn search_code_before_any_index_scans_the_files_unless_a_view_is_asked() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::json;
    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code(tmp.path(), "scan-before-index");
    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared.open(Box::new(Rag3dbConnection::new(&base).expect("la base")), None).expect("l'ouverture");

    let answer = backend.call("search_code", json!({"query": "alpha", "options": {}})).expect("search_code avant l'index").to_string();
    assert!(answer.contains("a.rs"), "no index and no view: the scan finds the file: {answer}");
    assert!(answer.contains("balayage"), "and says it scanned: {answer}");

    // Under an explicit view, no fallback on unmasked files: a refusal, or an answer without the scan.
    match backend.call("search_code", json!({"query": "alpha", "options": {}, "view": {"layer": "backend"}})) {
        Err(e) => eprintln!("[scan-before-index] under a view: refused: {e}"),
        Ok(v) => {
            let under = v.to_string();
            assert!(!under.contains("balayage") && !under.contains("a.rs"), "under a view, no scan of unmasked files: {under}");
        }
    }
}

#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_recherche_rend_les_mots_pendant_le_rattrapage_des_vecteurs() {
    la_recherche_se_replie_sans_l_index_vectoriel("repli-rattrapage", true, "catch up");
}

#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_recherche_rend_les_mots_quand_l_index_vectoriel_manque() {
    la_recherche_se_replie_sans_l_index_vectoriel("repli-absent", false, "is missing");
}

/// **Le second cas, par le langage** (l'arbre principal, 25 octobre 2026) : `language` compose
/// son filtre par un autre chemin du gabarit que `scope`. La recherche dense bornée à un langage
/// répond elle aussi, sans que la projection soit refusée sous l'instantané.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_branche_dense_filtree_par_langage_repond_dans_l_instantane_de_l_appel() {
    use serde_json::json;
    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "dense-filtre-langage");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = |args: serde_json::Value| backend.call_in(&cellule, "search_code", args).map(|r| r.to_string());
    let debut = std::time::Instant::now();
    loop {
        let r = cherche(json!({"query": "alpha", "options": {}, "mode": "indexed"})).expect("la recherche sans filtre");
        if !r.contains("dense signal") {
            break;
        }
        assert!(debut.elapsed() < std::time::Duration::from_secs(120), "le dense ne répond pas, même sans filtre : {r}");
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    let filtree = cherche(json!({"query": "alpha", "options": {}, "mode": "indexed", "language": "rust"}))
        .unwrap_or_else(|e| panic!("la recherche filtrée tombe : {e}"));
    assert!(!filtree.contains("read-only transaction"), "la projection du dense filtré est refusée dans l'instantané : {filtree}");
    assert!(!filtree.contains("dense signal"), "le dense filtré répond : {filtree}");
    assert!(filtree.contains("a.rs"), "et la réponse a ses lignes : {filtree}");
}

/// **Une recherche pendant un CREATE de l'index vectoriel ne fait pas tomber
/// la recherche hybride** ((A), le CREATE concurrent du moteur, page 07 de
/// coeur-cpp-tickets). Le CREATE pose d'abord l'entrée et un index NOTED,
/// visible, puis attend les écrivains plus anciens avant de bâtir. Avant la
/// parade : `SHOW_INDEXES` disait l'index lisible, la branche dense le
/// lisait, le moteur la refusait (« is under construction ») et le refus
/// condamnait la transaction que partagent les signaux de l'appel. Après : les
/// mots répondent, et la réponse dit que le dense est en construction. Le
/// CREATE est retenu par un écrivain ouvert avant lui, sur une autre
/// connexion, que le témoin valide ensuite : le dense revient.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_recherche_rend_les_mots_pendant_un_create_de_l_index_vectoriel() {
    use serde_json::json;
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "repli-construction");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = || backend.call_in(&cellule, "search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"}));
    let debut = Instant::now();
    loop {
        let r = cherche().expect("la recherche avant le CREATE").to_string();
        if !r.contains("dense signal") || debut.elapsed() > Duration::from_secs(120) {
            assert!(!r.contains("dense signal"), "avant le CREATE, le dense répond : {r}");
            break;
        }
        std::thread::sleep(Duration::from_millis(200));
    }

    // **La capacité de la lib liée** : l'état d'un index (NOTED, la colonne `state` de
    // SHOW_INDEXES) n'existe qu'au format 43. Sous une lib d'avant, ce témoin n'a rien à juger :
    // il le dit et rend la main, comme un plancher ; il se juge de lui-même après la bascule.
    // La porte est la sonde de la lib liée, et seulement elle : `RAG3WEAVER_MOTEUR_ANCIEN` dit que le
    // C++ des sources est plus neuf que la lib, pas que la lib manque la colonne (sous 59ac, elle l'a,
    // et le témoin se joue, drapeau ou non ; c7, 18 novembre 2026).
    let a_l_etat = {
        let cat = backend.catalog.lock().unwrap();
        let t = rag3weaver::code::scope_chunks(&cat).expect("la table des morceaux du code").table;
        let stockage = cat.vector_storage(&t).expect("le stockage du modèle");
        let lignes = cat.execute_raw("CALL SHOW_INDEXES() RETURN *").expect("SHOW_INDEXES").rows;
        let ligne = lignes.iter().find(|l| l.get(1).and_then(|v| v.as_str()) == Some(stockage.index.as_str()));
        ligne.expect("l'index vectoriel dans SHOW_INDEXES avant le CREATE").len() > 6
    };
    if !a_l_etat {
        // La ligne que la passe compte (contrat « not-judged-is-not-passed ») : son nom et sa raison.
        eprintln!("non jugé : la_recherche_rend_les_mots_pendant_un_create_de_l_index_vectoriel — la lib liée n'a pas la colonne state de SHOW_INDEXES (format 43 requis)");
        return;
    }

    let (index, colonne, conn, table) = {
        let cat = backend.catalog.lock().unwrap();
        let t = rag3weaver::code::scope_chunks(&cat).expect("la table des morceaux du code").table;
        let stockage = cat.vector_storage(&t).expect("le stockage du modèle");
        cat.execute_raw(&format!("CALL DROP_VECTOR_INDEX('{t}', '{}')", stockage.index)).expect("le retrait");
        (stockage.index, stockage.column, cat.conn_arc(), t)
    };
    // L'écrivain ouvert avant le CREATE : le CREATE l'attend entre T_A et T_B.
    let ecrivain = conn.read_connection(2).expect("une connexion pour l'écrivain");
    ecrivain.begin().expect("le BEGIN de l'écrivain");
    ecrivain
        .execute("MERGE (m:_catalog_meta {_key: 'temoin_create_retenu'}) SET m._value = 'x'")
        .expect("l'écriture de l'écrivain");
    let createur = conn.read_connection(4).expect("une connexion pour le CREATE");
    let (index_c, colonne_c, table_c) = (index.clone(), colonne.clone(), table.clone());
    let fil = std::thread::spawn(move || {
        createur
            .execute(&format!("CALL CREATE_VECTOR_INDEX('{table_c}', '{index_c}', '{colonne_c}', metric := 'cosine')"))
            .map(|_| ())
            .map_err(|e| e.to_string())
    });

    // L'index NOTED, vu par SHOW_INDEXES (la colonne `state`, format 43).
    let lecteur = conn.read_connection(1).expect("une connexion pour regarder");
    let debut = Instant::now();
    loop {
        let lignes = lecteur.execute("CALL SHOW_INDEXES() RETURN *").expect("SHOW_INDEXES").rows;
        let ligne = lignes.iter().find(|l| l.get(1).and_then(|v| v.as_str()) == Some(index.as_str()));
        if let Some(l) = ligne {
            assert!(l.len() > 6, "la lib liée n'a pas l'état d'index (format 43 du moteur) : ce témoin ne se joue pas dessus ({l:?})");
            if l.get(6).and_then(|v| v.as_str()) == Some("NOTED") {
                break;
            }
        }
        assert!(debut.elapsed() < Duration::from_secs(30), "l'index n'a jamais été vu NOTED : {lignes:?}");
        std::thread::sleep(Duration::from_millis(20));
    }

    let pendant = cherche().unwrap_or_else(|e| panic!("la recherche tombe en entier pendant le CREATE : {e}")).to_string();
    assert!(pendant.contains("a.rs"), "les mots répondent pendant le CREATE : {pendant}");
    assert!(pendant.contains("dense signal is not available"), "la réponse dit que le dense manque : {pendant}");
    assert!(pendant.contains("under construction"), "et pourquoi (under construction) : {pendant}");

    ecrivain.execute("COMMIT").expect("le COMMIT de l'écrivain");
    fil.join().expect("le fil du CREATE").expect("le CREATE");
    let debut = Instant::now();
    loop {
        let r = cherche().expect("la recherche après le CREATE").to_string();
        if !r.contains("dense signal") {
            break;
        }
        assert!(debut.elapsed() < Duration::from_secs(60), "le dense ne revient pas après le CREATE : {r}");
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// **La recherche dit ce que chaque signal a dit** (pièce 1 de la recherche de
/// l'IDE, docs/12-octobre-2026-recherche/06). Avant : la fusion ne gardait
/// qu'un score par résultat, et `search_code` ne rendait sa méta que réécrite
/// dans le markdown ; une page ne pouvait montrer ni les scores par signal ni
/// un repli sans relire du texte. Après : chaque résultat fusionné porte le
/// score brut et le rang de chaque signal qui l'a trouvé, et la réponse porte
/// la méta en JSON (`metadata["render.meta"]`), repli compris.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_recherche_rend_chaque_signal_et_sa_meta() {
    use serde_json::{json, Value};

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "signaux-un-a-un");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = || backend.call_in(&cellule, "search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"})).expect("la recherche");
    // Les vecteurs suivent l'index : on attend que le dense réponde.
    let debut = std::time::Instant::now();
    let r = loop {
        let r = cherche();
        if !r.to_string().contains("dense signal") || debut.elapsed() > std::time::Duration::from_secs(120) {
            break r;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };

    let alpha = r["result"]
        .as_array()
        .and_then(|rs| rs.iter().find(|x| x["data"]["name"] == "alpha"))
        .unwrap_or_else(|| panic!("alpha est trouvé : {r}"));
    let signaux: Vec<&Value> = alpha["signals"].as_array().map(|v| v.iter().collect()).unwrap_or_default();
    let de = |nom: &str| signaux.iter().find(|s| s["label"] == nom).copied();
    for nom in ["bm25", "vector"] {
        let s = de(nom).unwrap_or_else(|| panic!("le signal {nom} est dit sur alpha : {alpha}"));
        assert!(s["score"].as_f64().is_some_and(f64::is_finite), "{nom} : son score brut : {s}");
        assert!(s["rank"].as_u64().is_some_and(|r| r >= 1), "{nom} : son rang : {s}");
    }
    let meta = &r["metadata"]["render.meta"];
    // `warnings` est omis quand il est vide : ici, rien à dire.
    assert!(meta.is_object() && !meta.to_string().contains("dense signal"), "la méta en JSON : {}", r["metadata"]);
    assert!(meta["bm25Count"].as_u64().is_some_and(|n| n >= 1), "les compteurs : {meta}");

    // Le repli se lit dans la méta, sans relire le markdown.
    {
        let cat = backend.catalog.lock().unwrap();
        let t = rag3weaver::code::scope_chunks(&cat).expect("la table des morceaux du code").table;
        let index = cat.vector_storage(&t).expect("le stockage du modèle").index;
        cat.execute_raw(&format!("CALL DROP_VECTOR_INDEX('{t}', '{index}')")).expect("le retrait");
    }
    let apres = cherche();
    let avertis = apres["metadata"]["render.meta"]["warnings"].to_string();
    assert!(avertis.contains("dense signal is not available"), "le repli dans la méta : {}", apres["metadata"]);
}

/// **search_code reclasse à la demande, et dit quand il ne le peut pas**
/// (pièce 2 de la recherche de l'IDE, docs/12-octobre-2026-recherche/06).
/// Avant : son graphe n'avait pas de relecteur ; `options.rerank` grossissait
/// seulement le sur-fetch, sans rien reclasser ni rien dire. Après : sans
/// relecteur configuré, la méta le dit ; avec un relecteur, l'ordre suit ses
/// scores et sa ligne s'ajoute à ce que chaque signal a dit. Sans demande,
/// rien ne change.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn search_code_reclasse_a_la_demande_et_dit_quand_il_ne_peut_pas() {
    use serde_json::{json, Value};

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "reclasse");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = |options: Value| backend.call_in(&cellule, "search_code", json!({"query": "alpha", "options": options, "mode": "indexed"})).expect("la recherche");
    let noms = |r: &Value| -> Vec<String> {
        r["result"].as_array().map(|v| v.iter().filter_map(|x| x["data"]["name"].as_str().map(str::to_string)).collect()).unwrap_or_default()
    };
    // Les vecteurs suivent l'index : on attend que le dense réponde, et que
    // beta soit dans les réponses (par le sens) pour que l'ordre puisse changer.
    let debut = std::time::Instant::now();
    let sans = loop {
        let r = cherche(json!({}));
        if (!r.to_string().contains("dense signal") && noms(&r).iter().any(|n| n == "beta")) || debut.elapsed() > std::time::Duration::from_secs(120) {
            break r;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    };
    assert_eq!(noms(&sans).first().map(String::as_str), Some("alpha"), "sans relecture, les mots mettent alpha devant : {sans}");
    assert!(noms(&sans).iter().any(|n| n == "beta"), "beta est trouvé : {sans}");

    // Demandé sans relecteur : la méta le dit, l'ordre ne change pas.
    let demande = cherche(json!({"rerank": {"candidates": 20}}));
    let avertis = demande["metadata"]["render.meta"]["warnings"].to_string();
    assert!(avertis.contains("aucun reranker configuré"), "la demande sans relecteur se dit : {}", demande["metadata"]);
    assert_eq!(noms(&demande), noms(&sans), "et l'ordre de fusion reste");

    // Avec un relecteur qui préfère le corps de beta (« 41 ») : beta passe devant.
    backend.catalog.lock().unwrap().set_reranker(std::sync::Arc::new(rag3weaver::CallbackReranker::new("préfère-41", |_q, passages| {
        Ok(passages.iter().map(|p| if p.contains("41") { 1.0 } else { 0.0 }).collect())
    })));
    let relu = cherche(json!({"rerank": {"candidates": 20}}));
    assert_eq!(noms(&relu).first().map(String::as_str), Some("beta"), "le relecteur décide de l'ordre : {relu}");
    let premier = &relu["result"][0];
    assert!(
        premier["signals"].as_array().is_some_and(|s| s.iter().any(|x| x["label"] == "rerank" && x["rank"] == 1)),
        "sa ligne s'ajoute à ce que chaque signal a dit : {premier}"
    );
    assert!(relu["metadata"]["render.meta"]["rerankedCount"].as_u64().is_some_and(|n| n >= 2), "{}", relu["metadata"]);

    // Sans demande, le relecteur configuré ne fait rien.
    assert_eq!(noms(&cherche(json!({}))), noms(&sans), "à la demande seulement");
}

/// **Une recherche dense bornée à un chemin tient sous l'instantané** (25 octobre 2026,
/// le soir : `search_code « cpu_count », scope benchmark/` tombait sur l'hôte de Lucie).
/// Un `scope` filtre la branche dense par une projection de graphe
/// (`PROJECT_GRAPH_CYPHER`), une écriture pour le moteur : sous la transaction en
/// lecture seule que partagent les signaux d'un appel (L6), elle était refusée
/// (« Can not execute a write query inside a read-only transaction »), et la recherche
/// entière avec. Ici, par `call_in` comme une session de l'hôte, sur un vrai index
/// vectoriel : la recherche bornée répond par ses deux signaux, sans erreur.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn une_recherche_dense_bornee_a_un_chemin_tient_sous_l_instantane() {
    use serde_json::{json, Value};

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "dense-borne");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let cherche = |scope: &str| backend.call_in(&cellule, "search_code", json!({"query": "alpha", "options": {}, "mode": "indexed", "scope": scope}));
    // Les vecteurs suivent l'index : on attend que le dense réponde sans borne.
    let debut = std::time::Instant::now();
    loop {
        let r = cherche("").expect("la recherche sans borne").to_string();
        if !r.contains("dense signal") || debut.elapsed() > std::time::Duration::from_secs(120) {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(200));
    }

    let borne = cherche("src/").unwrap_or_else(|e| panic!("la recherche bornée à src/ tombe : {e}"));
    let texte = borne.to_string();
    assert!(!texte.contains("read-only transaction"), "la projection passe sous l'instantané : {texte}");
    assert!(!texte.contains("dense signal"), "le dense répond, borné : {texte}");
    let alpha: Option<&Value> = borne["result"].as_array().and_then(|rs| rs.iter().find(|x| x["data"]["name"] == "alpha"));
    let alpha = alpha.unwrap_or_else(|| panic!("alpha est trouvé dans src/ : {texte}"));
    assert!(
        alpha["signals"].as_array().is_some_and(|s| s.iter().any(|x| x["label"] == "vector")),
        "le signal dense a trouvé alpha : {alpha}"
    );
}

/// **An index wait past its bound says where the host is** (1 December 2026, ticket
/// 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas). A journal left on « plein texte du code : rendu en cours », and
/// a thread of this process, named, deliberately suspended: the wait's panic carries the journal's end and the stacks of
/// every thread of the host (gdb), where the suspended thread is seen — or says why they could not be read.
#[test]
#[ignore]
fn an_index_wait_past_its_bound_says_the_journal_end_and_the_stacks() {
    let dir = tempfile::tempdir().unwrap();
    let journal = dir.path().join("index.out");
    std::fs::write(&journal, "indexation lancée : 5 fichiers, granite-278m\nplein texte du code : rendu en cours\n").unwrap();
    let (stop, stopped) = std::sync::mpsc::channel::<()>();
    let suspended = std::thread::Builder::new()
        .name("suspended-host".into())
        .spawn(move || {
            let _ = stopped.recv_timeout(std::time::Duration::from_secs(300));
        })
        .unwrap();
    let message = std::panic::catch_unwind(|| crate::common::wait_for_the_index_end(&journal, std::time::Duration::from_secs(1)))
        .err()
        .and_then(|e| e.downcast_ref::<String>().cloned())
        .expect("the wait panics past its bound");
    stop.send(()).unwrap();
    suspended.join().unwrap();
    assert!(message.contains("plein texte du code : rendu en cours"), "the journal's end : {message}");
    assert!(
        message.contains("suspended-host") || message.contains("piles non relevées"),
        "the host's stacks, where the suspended thread is seen, or why they are not : {message}"
    );
    assert!(!message.contains("piles non relevées"), "gdb and ptrace are available at both postes : {message}");
}

/// **La requête entière passe devant les mots** (Lucie, 25 octobre 2026 : « je prends un bout
/// d'une recherche précédente, je recherche, et je retrouve des trucs moins relevants que le truc
/// que j'avais exactement visu »). Un document contient « Vue d'ensemble » ; des morceaux courts
/// ne contiennent que « vue » ou « ensemble ». Avant : le plein texte cherchait les mots un à un
/// (un OU de sous-chaînes), et le morceau le plus court gagnait. Après : lucivy reçoit la requête
/// entière, comme la démo WASM, et ce qu'elle trouve (`bm25_exact`) domine la fusion. Avec
/// l'apostrophe droite comme avec la typographique.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_requete_entiere_passe_devant_les_mots() {
    use serde_json::json;

    let depot = tempfile::tempdir().unwrap();
    let ecrire = |chemin: &str, texte: &str| {
        let p = depot.path().join(chemin);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, texte).unwrap();
    };
    ecrire("doc/architecture.md", "# Architecture\n\n## Vue d'ensemble\n\nLe moteur range les documents et les relie entre eux.\n");
    ecrire("vues.rs", "pub fn vues() -> Vec<u8> {\n    let vues = vec![];\n    vues\n}\n");
    ecrire("vue.rs", "pub fn vue() -> u32 {\n    1\n}\n");
    ecrire("ensemble.rs", "pub fn ensemble() -> u32 {\n    7\n}\n");
    ecrire("revue.rs", "pub fn revue_de_vue() -> u32 {\n    vue_large() + 2\n}\n");

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs_sur(tmp.path(), "requete-entiere", Some(depot.path()));
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    for requete in ["Vue d'ensemble", "Vue d’ensemble"] {
        let r = backend
            .call_in(&cellule, "search_code", json!({"query": requete, "options": {"limit": 10}, "mode": "indexed"}))
            .unwrap_or_else(|e| panic!("« {requete} » : {e}"));
        let premier = &r["result"][0];
        assert_eq!(
            premier["data"]["file_path"].as_str(),
            Some("src/doc/architecture.md"),
            "« {requete} » : le document qui contient la phrase passe premier : {r}"
        );
        assert!(
            premier["signals"].as_array().is_some_and(|s| s.iter().any(|x| x["label"] == "bm25_exact" && x["rank"] == 1)),
            "« {requete} » : trouvé par la requête entière, au rang 1 : {premier}"
        );
        // La phrase exacte est trouvée : la réponse ne dit pas que le plein texte n'a « rien de
        // probant » (G, 25 octobre 2026, sur la base de Lucie : 0,51 mesuré sur le premier de la
        // recherche par mots, pas sur ce que la requête entière a trouvé).
        let avertissements = r["metadata"]["render.meta"]["warnings"].to_string();
        assert!(
            !avertissements.contains("rien de probant"),
            "« {requete} » : la phrase est trouvée, rien ne dit le contraire : {avertissements}"
        );
    }
}

/// **La première recherche après l'ouverture ne perd pas le plein texte en silence** (Lucie,
/// 25 octobre 2026 : à l'ouverture de l'IDE, « rag3weaver » ne rendait que le dense). Le plein
/// texte s'ouvre sous le verrou du catalogue ; une recherche tombée pendant que la montre le
/// tient trouvait une vue sans poignée, et sa branche disait « l'entité n'a pas été enregistrée ».
/// Ici une base indexée, rouverte ; un fil tient le catalogue. Tenu brièvement, la recherche
/// attend la poignée et le plein texte répond ; tenu longtemps, elle répond sans attendre au-delà
/// de sa borne, et dit que le plein texte est absent parce qu'une indexation tient l'index.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn la_premiere_recherche_apres_l_ouverture_dit_ou_est_le_plein_texte() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::{json, Value};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code(tmp.path(), "premiere-recherche");
    let ouvrir = || {
        let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
        let base = prepared.path(&prepared.manifest.database);
        prepared
            .open(Box::new(Rag3dbConnection::new(&base).expect("la base")), Some(Box::new(GraniteDeHachage(HashEmbedder::new(768)))))
            .expect("l'ouverture")
    };
    {
        let mut backend = ouvrir();
        let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
        let journal = journal_de_l_index(&lance);
        let debut = Instant::now();
        loop {
            let lu = std::fs::read_to_string(&journal).unwrap_or_default();
            if lu.contains("indexation terminée") {
                break;
            }
            assert!(!lu.contains("indexation échouée"), "{lu}");
            assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
            std::thread::sleep(Duration::from_millis(100));
        }
        backend.shutdown().expect("l'arrêt");
    }

    // Rouvre, un fil tient le catalogue `tenu`, cherche aussitôt.
    let chercher_tenu = |tenu: Duration| -> (Value, u128) {
        let mut backend = ouvrir();
        let cellule = backend.catalog.lock().unwrap().scope().clone();
        let (pret, attendre) = std::sync::mpsc::channel();
        let montre = {
            let catalog = backend.catalog.clone();
            std::thread::spawn(move || {
                let _tenu = catalog.lock().unwrap();
                pret.send(()).unwrap();
                std::thread::sleep(tenu);
            })
        };
        attendre.recv().unwrap();
        let t = Instant::now();
        let r = backend
            .call_in(&cellule, "search_code", json!({"query": "alpha", "options": {}, "mode": "indexed"}))
            .expect("search_code");
        let ms = t.elapsed().as_millis();
        montre.join().unwrap();
        backend.shutdown().expect("l'arrêt");
        (r, ms)
    };

    let (bref, ms) = chercher_tenu(Duration::from_millis(300));
    eprintln!("[première recherche] tenu 300 ms : {ms} ms");
    let signaux = |r: &Value| -> Vec<String> {
        r["result"].as_array().into_iter().flatten()
            .flat_map(|x| x["signals"].as_array().cloned().unwrap_or_default())
            .filter_map(|s| s["label"].as_str().map(str::to_string))
            .collect()
    };
    assert!(
        signaux(&bref).iter().any(|l| l.starts_with("bm25")),
        "tenu brièvement, la recherche attend sa poignée et le plein texte répond : {bref}"
    );

    let (long, ms) = chercher_tenu(Duration::from_secs(6));
    eprintln!("[première recherche] tenu 6 s : {ms} ms");
    assert!(ms < 4000, "tenu longtemps, la recherche n'attend pas au-delà de sa borne : {ms} ms");
    let meta = &long["metadata"]["render.meta"];
    let avert = meta["warnings"].to_string();
    assert!(
        avert.contains("plein texte absent : indexation en cours"),
        "la réponse dit pourquoi le plein texte manque : {long}"
    );
    assert!(!avert.contains("n'a pas été enregistrée"), "et ne l'accuse pas d'un autre défaut : {long}");
    assert_eq!(meta["partial"], json!(true), "le résultat est marqué partiel : {long}");
}

/// **Chaque résultat dit quoi surligner** (25 octobre 2026, la vue de recherche de l'IDE) : le
/// morceau rendu porte `highlights`, des passages `[start, end)` en unités UTF-16 de
/// `chunk.text`, trouvés par lucivy. Le fichier commence par des blancs (le découpeur les rogne
/// sans déplacer le début du morceau) et la phrase suit un accent et un emoji (des octets qui ne
/// sont pas des unités UTF-16) : chaque passage, découpé tel que la page le fera, est un bout de
/// la requête.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn chaque_resultat_dit_quoi_surligner() {
    use serde_json::json;

    let depot = tempfile::tempdir().unwrap();
    let p = depot.path().join("doc/architecture.md");
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, "\n\n   # Été 🙂 architecture\n\n## Vue d'ensemble\n\nLe moteur range les documents.\n").unwrap();
    std::fs::write(depot.path().join("vue.rs"), "pub fn vue() -> u32 {\n    1\n}\n").unwrap();

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs_sur(tmp.path(), "surlignages", Some(depot.path()));
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let r = backend
        .call_in(&cellule, "search_code", json!({"query": "Vue d'ensemble", "options": {"limit": 5}, "mode": "indexed"}))
        .expect("search_code");
    let premier = &r["result"][0];
    assert_eq!(premier["data"]["file_path"].as_str(), Some("src/doc/architecture.md"), "{r}");
    let texte = premier["chunk"]["text"].as_str().unwrap_or_else(|| panic!("le morceau : {premier}"));
    let surlignes = premier["chunk"]["highlights"].as_array().unwrap_or_else(|| panic!("des surlignages : {premier}"));
    assert!(!surlignes.is_empty(), "{premier}");
    let unites: Vec<u16> = texte.encode_utf16().collect();
    let mut vus = Vec::new();
    for h in surlignes {
        let (a, b) = (h["start"].as_u64().unwrap() as usize, h["end"].as_u64().unwrap() as usize);
        assert!(a < b && b <= unites.len(), "{h} dans {texte:?}");
        let passage = String::from_utf16(&unites[a..b]).unwrap().to_lowercase();
        assert_eq!(h["source"], "lucivy", "{h}");
        assert!("vue d'ensemble".contains(&passage), "« {passage} » est un bout de la requête : {premier}");
        vus.push(passage);
    }
    assert!(vus.iter().any(|p| p.contains("ensemble")), "le passage de la phrase est surligné : {vus:?}");
}

/// **Les morceaux que lucivy n'a pas surlignés le sont à l'affichage** (26 octobre 2026, décision
/// de Lucie : « calculé à l'affichage sur les chunks trouvés uniquement par dense »). Une recherche
/// par le seul vecteur rend des morceaux sans spans ; avec `highlights: "sparse"`, chacun porte des
/// passages qui sont des mots de la requête : le creux de bge-m3 quand un service creux répond,
/// sinon les mots de la requête, et la méta dit le repli. Sans l'option, rien : un agent qui
/// n'affiche pas ne paie pas.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn les_morceaux_du_seul_dense_se_surlignent_a_l_affichage() {
    use serde_json::{json, Value};

    let depot = tempfile::tempdir().unwrap();
    std::fs::write(depot.path().join("fusion.rs"), "/// La fusion des rangs réciproques.\npub fn fusion_des_rangs() -> u32 {\n    61\n}\n").unwrap();
    std::fs::write(depot.path().join("autre.rs"), "pub fn autre() -> u32 {\n    2\n}\n").unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs_sur(tmp.path(), "surlignage-creux", Some(depot.path()));
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let chercher = |options: Value| {
        backend
            .call_in(&cellule, "search_code", json!({"query": "fusion des rangs", "options": options, "mode": "indexed"}))
            .expect("search_code")
    };

    let r = chercher(json!({"signals": ["vector"], "limit": 5, "highlights": "sparse"}));
    let resultats = r["result"].as_array().cloned().unwrap_or_default();
    let morceau = resultats
        .iter()
        .find(|x| x["chunk"]["text"].as_str().is_some_and(|t| t.contains("fusion")))
        .unwrap_or_else(|| panic!("le dense rend le morceau de fusion.rs : {r}"));
    let texte = morceau["chunk"]["text"].as_str().unwrap();
    let surlignes = morceau["chunk"]["highlights"].as_array().cloned().unwrap_or_default();
    assert!(!surlignes.is_empty(), "un morceau du seul dense porte ses surlignages : {morceau}");
    let unites: Vec<u16> = texte.encode_utf16().collect();
    let termes = ["fusion", "des", "rangs"];
    for h in &surlignes {
        let (a, b) = (h["start"].as_u64().unwrap() as usize, h["end"].as_u64().unwrap() as usize);
        let passage = String::from_utf16(&unites[a..b]).unwrap().to_lowercase();
        assert!(
            termes.iter().any(|t| passage.contains(t) || t.contains(passage.as_str())),
            "« {passage} » vient de la requête : {morceau}"
        );
        assert!(h["source"] == "sparse" || h["source"] == "query_words", "{h}");
        assert_ne!(h["source"], "lucivy", "le plein texte n'a pas cherché : {h}");
    }
    let avertissements = r["metadata"]["render.meta"]["warnings"].to_string();
    if surlignes.iter().any(|h| h["source"] == "query_words") {
        assert!(
            avertissements.contains("surlignage creux indisponible") || resultats.iter().any(|x| x["chunk"]["highlights"].as_array().is_some_and(|v| v.iter().any(|h| h["source"] == "sparse"))),
            "un repli sur les mots de la requête se dit : {avertissements}"
        );
    }

    let sans = chercher(json!({"signals": ["vector"], "limit": 5}));
    assert!(
        sans["result"].as_array().into_iter().flatten().all(|x| x["chunk"]["highlights"].is_null()),
        "sans l'option, rien n'est surligné : {sans}"
    );
}

/// **Le creux se surligne par le chemin de l'hôte** (7 novembre 2026, décision de c7 : option 1).
/// Le témoin précédent ne voyait que le repli : l'ouverture d'un backend ne servait `models.sparse`
/// qu'aux signaux creux de la recherche, et le gabarit de code n'en déclarait pas — sur les hôtes,
/// `HighlightNode` n'avait jamais de service. Ici le gabarit de code livré, ouvert depuis son
/// manifeste comme le fait l'hôte, avec le service bge-m3 de la passe (`RAG3WEAVER_EMBED_SERVICE`) :
/// par `call_in`, le morceau trouvé par le seul dense porte des passages `source: "sparse"`, et la
/// réponse ne dit aucun repli. Sans service bge-m3 joignable, ce témoin rougit : il n'a rien à juger.
/// Le service doit rendre les positions (`spans`) : c'est lui qui tokenise, pas l'hôte.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn le_creux_se_surligne_par_le_chemin_de_l_hote() {
    use serde_json::json;

    // Le service de la passe derrière un relais qui retarde chacune de ses réponses de 1,5 s : la charge de la
    // machine, rendue reproductible ; le budget déclaré au manifeste (30 s) la couvre (1er décembre 2026).
    let relayed = sparse_behind_a_delaying_relay("creux-par-l-hote", Some(30_000));
    let backend = &relayed.backend;
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let r = backend
        .call_in(&cellule, "search_code", json!({"query": "fusion des rangs", "options": {"signals": ["vector"], "limit": 5, "highlights": "sparse"}, "mode": "indexed"}))
        .expect("search_code");
    let resultats = r["result"].as_array().cloned().unwrap_or_default();
    let morceau = resultats
        .iter()
        .find(|x| x["chunk"]["text"].as_str().is_some_and(|t| t.contains("fusion")))
        .unwrap_or_else(|| panic!("le dense rend le morceau de fusion.rs : {r}"));
    let avertissements = r["metadata"]["render.meta"]["warnings"].to_string();
    assert!(
        !avertissements.contains("surlignage creux indisponible"),
        "le service creux du manifeste sert le surlignage, sans repli : {avertissements} — avertissements du backend : {:?}",
        backend.avertissements()
    );
    let surlignes = morceau["chunk"]["highlights"].as_array().cloned().unwrap_or_default();
    assert!(
        !surlignes.is_empty() && surlignes.iter().all(|h| h["source"] == "sparse"),
        "les passages viennent du creux de bge-m3 : {morceau}"
    );
}

/// **Sans budget déclaré, un service creux lent se replie et le dit** (1er décembre 2026, ticket
/// 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas). Le budget du surlignage est un réglage du manifeste
/// (`highlights.sparse_timeout_ms`, 1000 ms par défaut) : derrière le relais qui retarde chaque réponse de 1,5 s, le
/// défaut ne l'attend pas, et la réponse dit le repli avec le budget dépassé. C'est le produit sous la charge : le
/// surlignage ne fait jamais attendre la page.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn without_a_declared_budget_a_slow_sparse_service_falls_back_and_says_so() {
    use serde_json::json;

    let relayed = sparse_behind_a_delaying_relay("creux-lent", None);
    let backend = &relayed.backend;
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let r = backend
        .call_in(&cellule, "search_code", json!({"query": "fusion des rangs", "options": {"signals": ["vector"], "limit": 5, "highlights": "sparse"}, "mode": "indexed"}))
        .expect("search_code");
    let avertissements = r["metadata"]["render.meta"]["warnings"].to_string();
    assert!(
        avertissements.contains("surlignage creux indisponible") && avertissements.contains("n'a pas répondu en 1000 ms"),
        "le budget par défaut ne couvre pas 1,5 s, et le repli se dit : {avertissements} — avertissements du backend : {:?}",
        backend.avertissements()
    );
}

/// Le petit dépôt de la fusion, indexé, ses services d'embarquement (les variables du creux) joints chacun par un
/// relais qui retarde chaque réponse de 1,5 s ; `budget` : `highlights.sparse_timeout_ms` au manifeste, ou rien (le défaut).
#[cfg(feature = "code")]
fn sparse_behind_a_delaying_relay(name: &str, budget: Option<u64>) -> SparseBehindRelay {
    use serde_json::{json, Value};

    // Les variables du creux, dans l'ordre où le backend les lit (`Capability::Sparse.variables()`).
    let service = ["RAG3WEAVER_SERVICE_SPARSE", "RAG3WEAVER_SERVICE_EMBED", "RAG3WEAVER_EMBED_SERVICE"]
        .iter()
        .find_map(|v| std::env::var(v).ok().filter(|s| !s.trim().is_empty()))
        .expect("le service bge-m3 de la passe (RAG3WEAVER_SERVICE_EMBED)");
    // Chaque address de la liste derrière son relais : le backend y cherche celle qui sert bge-m3.
    let relays: Vec<String> = service
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .map(|a| delaying_relay(a, std::time::Duration::from_millis(1500)))
        .collect();
    let repo = tempfile::tempdir().unwrap();
    std::fs::write(repo.path().join("fusion.rs"), "/// La fusion des rangs réciproques.\npub fn fusion_des_rangs() -> u32 {\n    61\n}\n").unwrap();
    std::fs::write(repo.path().join("autre.rs"), "pub fn autre() -> u32 {\n    2\n}\n").unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let manifest_path = manifeste_code_sur(tmp.path(), name, Some(repo.path()));
    let mut m: Value = serde_json::from_slice(&std::fs::read(&manifest_path).unwrap()).unwrap();
    m["models"]["sparse"]["address"] = json!(relays);
    if let Some(ms) = budget {
        m["highlights"] = json!({"sparse_timeout_ms": ms});
    }
    std::fs::write(&manifest_path, serde_json::to_vec_pretty(&m).unwrap()).unwrap();
    SparseBehindRelay { backend: indexed_code_from_manifest(&manifest_path), _repo: repo, _dir: tmp }
}

/// Le backend d'abord, puis ses dossiers : les champs tombent dans cet ordre.
#[cfg(feature = "code")]
struct SparseBehindRelay {
    backend: rag3weaver::backend::Backend,
    _repo: tempfile::TempDir,
    _dir: tempfile::TempDir,
}

/// **Un relays TCP qui retarde les réponses** : chaque connexion est relayée vers `upstream` ; la première réponse
/// qui suit un envoi du client awaiting `delay` avant de lui revenir. La charge d'une machine, rendue reproductible.
#[allow(dead_code)]
fn delaying_relay(upstream: &str, delay: std::time::Duration) -> String {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let upstream = upstream.to_string();
    std::thread::spawn(move || {
        for client in listener.incoming().flatten() {
            let Ok(server) = TcpStream::connect(&upstream) else { continue };
            let awaiting = Arc::new(AtomicBool::new(false));
            let (mut client_in, mut server_out) = (client.try_clone().unwrap(), server.try_clone().unwrap());
            let sent = awaiting.clone();
            std::thread::spawn(move || {
                let mut b = [0u8; 65536];
                while let Ok(n) = client_in.read(&mut b) {
                    if n == 0 || server_out.write_all(&b[..n]).is_err() {
                        break;
                    }
                    sent.store(true, Ordering::SeqCst);
                }
                let _ = server_out.shutdown(std::net::Shutdown::Write);
            });
            let (mut server_in, mut client_out) = (server, client);
            std::thread::spawn(move || {
                let mut b = [0u8; 65536];
                while let Ok(n) = server_in.read(&mut b) {
                    if n == 0 {
                        break;
                    }
                    if awaiting.swap(false, Ordering::SeqCst) {
                        std::thread::sleep(delay);
                    }
                    if client_out.write_all(&b[..n]).is_err() {
                        break;
                    }
                }
                let _ = client_out.shutdown(std::net::Shutdown::Write);
            });
        }
    });
    address
}

/// **Le creux ne s'embarque qu'au surlignage** (Lucie, 7 novembre 2026 : « faut pas que ça embed
/// tout h24, juste le moment du surlignage »). Le gabarit de code déclare `models.sparse` ; son
/// service est ici un vrai serveur d'embarquement du dépôt, dont l'embarqueur creux compte ses
/// appels (adresse explicite dans le manifeste : une variable d'environnement toucherait les autres
/// tests du processus). L'indexation entière, puis une recherche sans surlignage : zéro appel ; une
/// recherche qui demande le surlignage : un appel. Une réindexation après une modification : toujours
/// zéro (la veille passe par le même nœud d'embarquement, gardé par le signal creux de l'entité).
/// Le surlignage passe par les spans du service : l'hôte n'a pas de tokenizer à lui.
#[cfg(all(feature = "code", feature = "daemon"))]
#[test]
#[ignore]
fn le_creux_ne_s_embarque_qu_au_surlignage() {
    use rag3weaver::backend::PreparedBackend;
    use serde_json::{json, Value};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    struct BgeFactice;
    impl rag3weaver::Embedder for BgeFactice {
        fn embed(&self, textes: &[String]) -> Result<Vec<Vec<f32>>, rag3weaver::EmbedError> {
            Ok(textes.iter().map(|_| vec![1.0f32; 8]).collect())
        }
        fn dim(&self) -> usize {
            8
        }
        fn name(&self) -> &str {
            "bge-m3"
        }
    }
    // Le premier compte : tout appel au creux ; le second : ceux qui demandent les spans (le
    // chemin de l'hôte, qui n'a pas de tokenizer à lui).
    struct CreuxQuiCompte(Arc<AtomicUsize>, Arc<AtomicUsize>);
    impl rag3weaver::SparseEmbedder for CreuxQuiCompte {
        fn embed_sparse(&self, textes: &[String]) -> Result<Vec<rag3weaver::sparse_index::SparseVector>, rag3weaver::EmbedError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Ok(textes.iter().map(|_| rag3weaver::sparse_index::SparseVector { indices: vec![5], values: vec![0.5] }).collect())
        }
        fn embed_sparse_spans(
            &self,
            textes: &[String],
        ) -> Result<Vec<(rag3weaver::sparse_index::SparseVector, Vec<rag3weaver::sparse_index::SparseSpan>)>, rag3weaver::EmbedError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            self.1.fetch_add(1, Ordering::SeqCst);
            Ok(textes
                .iter()
                .map(|t| {
                    let spans = t
                        .split_whitespace()
                        .map(|mot| {
                            let start = mot.as_ptr() as usize - t.as_ptr() as usize;
                            rag3weaver::sparse_index::SparseSpan { start, end: start + mot.len(), weight: 0.5 }
                        })
                        .collect();
                    (rag3weaver::sparse_index::SparseVector { indices: vec![5], values: vec![0.5] }, spans)
                })
                .collect())
        }
    }

    let appels = Arc::new(AtomicUsize::new(0));
    let appels_spans = Arc::new(AtomicUsize::new(0));
    let ecoute = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let adresse = ecoute.local_addr().unwrap().to_string();
    {
        let (appels, appels_spans) = (appels.clone(), appels_spans.clone());
        std::thread::spawn(move || {
            let _ = rag3weaver::daemon::EmbedDaemon::new(Arc::new(BgeFactice))
                .avec_sparse(Arc::new(CreuxQuiCompte(appels, appels_spans)))
                .servir_lie(ecoute);
        });
    }
    let debut = Instant::now();
    while rag3weaver::daemon::DaemonEmbedder::joindre(&adresse).is_err() {
        assert!(debut.elapsed() < Duration::from_secs(10), "le service factice ne répond pas");
        std::thread::sleep(Duration::from_millis(20));
    }

    let depot = tempfile::tempdir().unwrap();
    std::fs::write(depot.path().join("fusion.rs"), "/// La fusion des rangs réciproques.\npub fn fusion_des_rangs() -> u32 {\n    61\n}\n").unwrap();
    std::fs::write(depot.path().join("autre.rs"), "pub fn autre() -> u32 {\n    2\n}\n").unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code_sur(tmp.path(), "creux-a-la-demande", Some(depot.path()));
    let mut v: Value = serde_json::from_slice(&std::fs::read(&chemin).unwrap()).unwrap();
    assert_eq!(v["models"]["sparse"]["model"], "bge-m3", "le gabarit de code déclare le creux : {}", v["models"]);
    v["models"]["sparse"]["address"] = json!(adresse);
    std::fs::write(&chemin, serde_json::to_vec_pretty(&v).unwrap()).unwrap();

    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let backend = prepared
        .open(Box::new(Rag3dbConnection::new(&base).expect("la base")), Some(Box::new(GraniteDeHachage(HashEmbedder::new(768)))))
        .expect("l'ouverture");
    assert!(backend.avertissements().is_empty(), "le service creux est joint : {:?}", backend.avertissements());
    let lance = backend.call("index", json!({"confirm": true})).expect("index lancé");
    let journal = journal_de_l_index(&lance);
    let debut = Instant::now();
    loop {
        let lu = std::fs::read_to_string(&journal).unwrap_or_default();
        if lu.contains("indexation terminée") {
            break;
        }
        assert!(!lu.contains("indexation échouée"), "{lu}");
        assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
        std::thread::sleep(Duration::from_millis(100));
    }
    eprintln!("[creux à la demande] après l'indexation : {} appel(s)", appels.load(Ordering::SeqCst));
    assert_eq!(appels.load(Ordering::SeqCst), 0, "l'indexation n'appelle jamais le creux");

    // La réindexation d'un fichier modifié : le même nœud d'embarquement, toujours sans creux.
    let attendre_l_index = |lance: serde_json::Value| {
        let journal = journal_de_l_index(&lance);
        let debut = Instant::now();
        loop {
            let lu = std::fs::read_to_string(&journal).unwrap_or_default();
            if lu.contains("indexation terminée") {
                break;
            }
            assert!(!lu.contains("indexation échouée"), "{lu}");
            assert!(debut.elapsed() < Duration::from_secs(120), "l'index n'a pas fini : {lu}");
            std::thread::sleep(Duration::from_millis(100));
        }
    };
    // Le dépôt indexé est la copie sous la racine du workspace (`manifeste_code_sur`).
    let racine = std::path::PathBuf::from(v["workspace"]["root"].as_str().expect("la racine du workspace"));
    std::fs::write(racine.join("src/fusion.rs"), "/// La fusion des rangs réciproques, k = 60.\npub fn fusion_des_rangs() -> u32 {\n    60\n}\n").unwrap();
    attendre_l_index(backend.call("index", json!({"confirm": true})).expect("réindex lancé"));
    eprintln!("[creux à la demande] après une réindexation : {} appel(s)", appels.load(Ordering::SeqCst));
    assert_eq!(appels.load(Ordering::SeqCst), 0, "la réindexation n'appelle jamais le creux");

    let cellule = backend.catalog.lock().unwrap().scope().clone();
    // La réindexation a travaillé : le texte neuf se trouve (un zéro ne prouve rien d'un travail
    // qui n'a pas eu lieu).
    let neuf = backend
        .call_in(&cellule, "search_code", json!({"query": "k = 60", "options": {"signals": ["bm25"], "limit": 5}, "mode": "indexed"}))
        .expect("search_code");
    assert!(
        neuf["result"].as_array().into_iter().flatten().any(|x| x["chunk"]["text"].as_str().is_some_and(|t| t.contains("k = 60"))),
        "la réindexation a porté le texte neuf de fusion.rs : {neuf}"
    );
    let chercher = |options: Value| {
        backend
            .call_in(&cellule, "search_code", json!({"query": "fusion des rangs", "options": options, "mode": "indexed"}))
            .expect("search_code")
    };
    chercher(json!({"limit": 5}));
    eprintln!("[creux à la demande] après une recherche sans surlignage : {} appel(s)", appels.load(Ordering::SeqCst));
    assert_eq!(appels.load(Ordering::SeqCst), 0, "une recherche sans surlignage n'appelle pas le creux");
    let r = chercher(json!({"signals": ["vector"], "limit": 5, "highlights": "sparse"}));
    eprintln!("[creux à la demande] après une recherche qui surligne : {} appel(s)", appels.load(Ordering::SeqCst));
    assert_eq!(appels.load(Ordering::SeqCst), 1, "le surlignage appelle le creux une fois, pour toute la page : {r}");
    eprintln!("[creux à la demande] dont par les spans du service : {}", appels_spans.load(Ordering::SeqCst));
    assert_eq!(
        appels_spans.load(Ordering::SeqCst),
        1,
        "le surlignage de l'hôte lit les spans du service, sans tokenizer à lui : {r}"
    );
}

/// **Une requête longue répond vite et dit ses coupes** (ticket « Le plein texte explose sur une
/// requête longue », 7 novembre 2026). Un prompt collé de 200 termes distincts : avant, la requête
/// entière se cherchait en flou et le nœud plein texte y passait des dizaines de secondes (29 s
/// sur deux fiches, mesuré) ; après, elle perd son flou au-delà de 900 caractères (100 sur lucivy 4.3.1) et la recherche
/// par mots garde 64 termes, en moins que l'attente bornée de la poignée (1,5 s), et la méta dit
/// les deux coupes. Une requête courte ne dit rien.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn une_requete_longue_repond_vite_et_dit_ses_coupes() {
    use serde_json::json;
    use std::time::Instant;

    let prose = include_str!("../docs/06-novembre-2026-orchestration/01-plan-du-week-end.md");
    let mut vus = std::collections::HashSet::new();
    let termes: Vec<String> = prose
        .split(|c: char| !c.is_alphanumeric())
        .filter(|m| m.chars().count() >= 3)
        .map(str::to_lowercase)
        .filter(|m| vus.insert(m.clone()))
        .take(200)
        .collect();
    assert_eq!(termes.len(), 200);
    let longue = termes.join(" ");

    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs(tmp.path(), "requete-longue");
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let t = Instant::now();
    let r = backend
        .call_in(&cellule, "search_code", json!({"query": longue, "options": {"limit": 10}, "mode": "indexed"}))
        .expect("search_code");
    let ms = t.elapsed().as_millis();
    eprintln!("[requête longue] 200 termes, {} caractères : {ms} ms", longue.chars().count());
    let avert = r["metadata"]["render.meta"]["warnings"].to_string();
    assert!(ms < 1500, "une requête longue répond sous l'attente bornée de la poignée : {ms} ms");
    assert!(avert.contains("la requête entière") && avert.contains("sans flou"), "la coupe du flou se dit : {avert}");
    assert!(avert.contains("termes sur 200 gardés"), "la coupe des termes se dit : {avert}");

    let courte = backend
        .call_in(&cellule, "search_code", json!({"query": "alpha beta", "options": {"limit": 10}, "mode": "indexed"}))
        .expect("search_code");
    assert!(
        !courte["metadata"]["render.meta"]["warnings"].to_string().contains("requête longue"),
        "une requête courte ne dit rien : {courte}"
    );
}

/// **Un second processus qui veut écrire la même base est refusé, et sait par qui** (7 novembre
/// 2026, à la demande de c7 : un COPY de relations dans la transaction qui a créé ses nœuds relie
/// ceux d'un autre écrivain validé entre-temps — un défaut grave du moteur que l'hôte n'atteint
/// pas par construction, sauf à deux processus sur une même base). Par le chemin réel : ce test
/// tient la base en écriture (le gabarit de code ouvert depuis son manifeste), puis le vrai binaire
/// `rag3weaver-backend <manifeste>` tente de l'ouvrir pour écrire : il doit sortir en erreur en
/// nommant l'écrivain en place (son pid, son rôle, depuis quand). Un troisième processus, lecteur
/// (`Rag3dbConnection::read_only`), doit passer et lire.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn un_second_ecrivain_est_refuse_en_nommant_le_premier() {
    use rag3weaver::backend::PreparedBackend;
    use std::io::Write;
    use std::time::Duration;

    const LECTEUR: &str = "RAG3WEAVER_TEMOIN_LECTEUR_BASE";
    // Rôle lecteur : ouvrir en lecture seule pendant que l'écrivain tient la base, et lire.
    if let Ok(base) = std::env::var(LECTEUR) {
        let conn = Rag3dbConnection::read_only(&base).unwrap_or_else(|e| {
            eprintln!("[lecteur] refusé : {e}");
            std::process::exit(3)
        });
        use rag3weaver::connection::DbConnection;
        match conn.execute("MATCH (s:Scope) RETURN count(s)") {
            Ok(r) => {
                eprintln!("[lecteur] {} scope(s) lus", r.rows.first().and_then(|l| l.first()).and_then(|v| v.as_i64()).unwrap_or(-1));
                std::process::exit(0)
            }
            Err(e) => {
                eprintln!("[lecteur] lecture échouée : {e}");
                std::process::exit(4)
            }
        }
    }

    let tmp = tempfile::tempdir().unwrap();
    let chemin = manifeste_code(tmp.path(), "second-ecrivain");
    let prepared = PreparedBackend::load(&chemin).expect("le manifeste charge");
    let base = prepared.path(&prepared.manifest.database);
    let mut backend = prepared.open(Box::new(Rag3dbConnection::new(&base).expect("la base")), None).expect("l'ouverture");
    backend.call("index", serde_json::json!({"confirm": true})).expect("index lancé");
    std::thread::sleep(Duration::from_millis(500));

    // Le second écrivain : le binaire, sa forme positionnelle (il ouvre en écriture).
    let mut second = std::process::Command::new(env!("CARGO_BIN_EXE_rag3weaver-backend"))
        .arg(&chemin)
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("lancer le second écrivain");
    let _ = writeln!(second.stdin.take().unwrap(), "{}", serde_json::json!({"op": "call", "name": "index", "arguments": {"confirm": true}}));
    let sortie = second.wait_with_output().expect("le second écrivain finit");
    let erreur = format!("{}{}", String::from_utf8_lossy(&sortie.stderr), String::from_utf8_lossy(&sortie.stdout));
    eprintln!("[second écrivain] code {:?} : {}", sortie.status.code(), erreur.trim().lines().last().unwrap_or(""));
    assert!(!sortie.status.success(), "le second écrivain ne doit pas ouvrir la base : {erreur}");
    assert!(
        erreur.contains(&format!("pid {}", std::process::id())),
        "le refus nomme l'écrivain en place (pid {}) : {erreur}",
        std::process::id()
    );

    // Le lecteur, dans un troisième processus : il passe.
    let lecteur = std::process::Command::new(std::env::current_exe().expect("current_exe"))
        .args(["--exact", &crate::common::test_de_cette_suite!("un_second_ecrivain_est_refuse_en_nommant_le_premier"), "--ignored", "--nocapture"])
        .env(LECTEUR, &base)
        .output()
        .expect("lancer le lecteur");
    let dit = String::from_utf8_lossy(&lecteur.stderr);
    eprintln!("[lecteur] code {:?} : {}", lecteur.status.code(), dit.lines().filter(|l| l.contains("[lecteur]")).collect::<Vec<_>>().join(" ; "));
    assert_eq!(lecteur.status.code(), Some(0), "un lecteur passe pendant que l'écrivain tient la base : {dit}");
    backend.shutdown().expect("l'arrêt");
}

/// **Une ligne collée retrouve son fichier** (7 novembre 2026, relevé par lucivy : un passage exact
/// d'un document n'est plus trouvé au-delà de 48 octets en strict et 64 en relâché — ticket
/// lucivy « un passage exact long n'est plus trouvé », branche tickets-2026-11-07). Une phrase de
/// plus de 100 caractères collée dans l'IDE doit ramener son fichier premier, par le signal exact
/// (la requête entière). Rouge sur lucivy 4.3.1 (le 7 novembre, la borne d'alors l'envoyait en
/// strict), vert depuis la montée à 4.3.2.
#[cfg(feature = "code")]
#[test]
#[ignore]
fn une_ligne_collee_de_120_caracteres_retrouve_son_fichier() {
    use serde_json::json;

    let ligne = "La réconciliation des sources rend chaque scope à sa version, puis relie les dépendances que l'index avait perdues.";
    assert!(ligne.chars().count() > 100 && ligne.chars().count() <= 120, "{}", ligne.chars().count());
    let depot = tempfile::tempdir().unwrap();
    std::fs::write(depot.path().join("reconciliation.md"), format!("# Réconciliation\n\n{ligne}\n\nLe reste de la page parle d'autre chose.\n")).unwrap();
    std::fs::write(depot.path().join("sources.md"), "# Sources\n\nLes sources se lisent une à une, et chaque scope garde sa version.\n").unwrap();
    std::fs::write(depot.path().join("index.rs"), "pub fn relier_les_dependances() -> u32 {\n    7\n}\n").unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let backend = code_indexe_avec_vecteurs_sur(tmp.path(), "ligne-collee", Some(depot.path()));
    let cellule = backend.catalog.lock().unwrap().scope().clone();
    let r = backend
        .call_in(&cellule, "search_code", json!({"query": ligne, "options": {"limit": 5}, "mode": "indexed"}))
        .expect("search_code");
    let premier = &r["result"][0];
    eprintln!(
        "[ligne collée] {} caractères : premier {} ({:?})",
        ligne.chars().count(),
        premier["data"]["file_path"],
        premier["signals"].as_array().map(|s| s.iter().filter_map(|x| x["label"].as_str()).collect::<Vec<_>>())
    );
    assert_eq!(premier["data"]["file_path"].as_str(), Some("src/reconciliation.md"), "la ligne collée ramène son fichier premier : {r}");
    assert!(
        premier["signals"].as_array().is_some_and(|s| s.iter().any(|x| x["label"] == "bm25_exact")),
        "par le signal exact (la requête entière) : {premier}"
    );
}

#[cfg(test)]
mod recu_index {
    use super::journal_de_l_index;
    use serde_json::json;

    #[test]
    fn le_chemin_du_recu_garde_espaces_et_echappements_sans_racine_imposee() {
        let chemin = "/prive/racine arbitraire-é/index/un \"journal\"\\.out";
        for resultat in [json!({"journal": chemin}), json!(format!("indexation lancée en fond.\njournal : {chemin}\nSuivre : wait(journal)"))] {
            for recu in [resultat.clone(), json!({"result": resultat.clone()}), json!({"ok": true, "result": {"result": resultat.clone()}})] {
                // Aller-retour réel du transport JSON : aucun découpage des échappements.
                let recu = serde_json::from_str(&recu.to_string()).unwrap();
                assert_eq!(journal_de_l_index(&recu), std::path::PathBuf::from(chemin));
            }
        }
    }

    #[test]
    #[should_panic(expected = "le journal de l'index dans son reçu")]
    fn une_autre_mention_de_chemin_ne_remplace_pas_le_recu() {
        journal_de_l_index(&json!({"result": "échec : /prive/index/ancien.out"}));
    }

    #[test]
    #[should_panic(expected = "le journal de l'index")]
    fn le_recu_d_un_autre_journal_ne_passe_pas_pour_l_index() {
        journal_de_l_index(&json!({"journal": "/prive/autre/tache.out"}));
    }
}
