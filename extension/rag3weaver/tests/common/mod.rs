//! Embedders partagés par les suites E2E.
//!
//! Chemin produit = burn (wgpu). Les poids ne sont jamais dans git : ils se
//! chargent depuis `~/.cache/rag3weaver/{bge-m3,minilm,multilingual-minilm}/` ou
//! depuis les variables `RAG3WEAVER_BGE_M3_BPK` / `_TOKENIZER`, `RAG3WEAVER_MINILM_BPK` /
//! `_TOKENIZER`, `RAG3WEAVER_MULTILINGUAL_MINILM_BPK` / `_TOKENIZER` (voir
//! `generated/README.md` pour les récupérer depuis HF).
//!
//! candle n'apparaît plus dans les E2E : il reste l'oracle de parité, dans
//! `examples/*_reference.rs` et `examples/burn_*_vs_candle.rs`.
#![allow(dead_code)]

/// Le reçu de l'outil porte le chemin ; sa racine n'est pas un contrat.
/// Backend et hôte enveloppent le même résultat dans un ou deux `result`.
pub fn journal_de_l_index(recu: &serde_json::Value) -> std::path::PathBuf {
    let mut resultat = recu;
    while let Some(interieur) = resultat.get("result") {
        resultat = interieur;
    }
    let chemin = resultat.get("journal").and_then(serde_json::Value::as_str).or_else(|| {
        resultat.as_str()?.lines().find_map(|ligne| ligne.strip_prefix("journal : "))
    }).unwrap_or_else(|| panic!("le journal de l'index dans son reçu : {recu}"));
    let chemin = std::path::PathBuf::from(chemin);
    assert_eq!(chemin.extension().and_then(|s| s.to_str()), Some("out"), "le journal de l'index : {recu}");
    assert_eq!(chemin.parent().and_then(|p| p.file_name()).and_then(|s| s.to_str()), Some("index"), "le journal de l'index : {recu}");
    chemin
}


/// **The end of an index, waited for by its journal's last line** (1 December 2026, ticket
/// 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas: two indexes of 22 November stopped on « plein texte du code :
/// rendu en cours », and nothing told where they were). Waits for the contract line — « indexation terminée »,
/// « indexation arrêtée » or « indexation échouée » — and returns it; past `bound`, panics with the journal's end and the
/// stacks of every thread of this process, the host the witnesses run ([`host_stacks`]), also written to stderr, in the
/// pass's journals.
pub fn wait_for_the_index_end(journal: &std::path::Path, bound: std::time::Duration) -> String {
    wait_for_the_index_end_with(journal, bound, host_stacks)
}

/// The same, with the stacks read by `stacks` past the bound: the witness of this wait reads those of a child suspended
/// on purpose, never this process's own, which would freeze the suite's other witnesses (2 December 2026, 00:53).
pub fn wait_for_the_index_end_with(journal: &std::path::Path, bound: std::time::Duration, stacks: impl Fn() -> String) -> String {
    let start = std::time::Instant::now();
    loop {
        let read = std::fs::read_to_string(journal).unwrap_or_default();
        if let Some(last) = read.lines().rev().find(|l| !l.trim().is_empty()) {
            if ["indexation terminée", "indexation arrêtée", "indexation échouée"].iter().any(|f| last.starts_with(f)) {
                return last.to_string();
            }
        }
        if start.elapsed() > bound {
            let stacks = stacks();
            eprintln!("[index] pas fini en {bound:?} — fin du journal :\n{read}\n[index] piles de l'hôte :\n{stacks}");
            panic!("l'index n'a pas fini en {bound:?} : {read}\n— piles de l'hôte :\n{stacks}");
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// **The stacks of every thread of this process**, read by `gdb -batch -p <pid> -ex "thread apply all bt"`. Under
/// `kernel.yama.ptrace_scope = 1` a process is traced only by its ancestors: this process allows any tracer for the time
/// of the reading (`PR_SET_PTRACER`), then takes it back. When the stacks cannot be read, says why (« piles non
/// relevées : … »).
pub fn host_stacks() -> String {
    stacks_of(std::process::id())
}

/// The stacks of every thread of process `pid`, read by gdb. For this process, any tracer is allowed for the time of the
/// reading; another process (a child) allows its tracer itself. gdb stops every thread of `pid` while it reads.
pub fn stacks_of(pid: u32) -> String {
    #[cfg(target_os = "linux")]
    {
        let own = pid == std::process::id();
        // SAFETY: prctl with integer arguments only; it changes who may trace this process, and is taken back below.
        if own {
            unsafe { libc::prctl(libc::PR_SET_PTRACER, libc::PR_SET_PTRACER_ANY, 0, 0, 0) };
        }
        // Into files, never a pipe: gdb stops every thread of this process, the one that would read the pipe too, and a
        // full pipe (64 KiB, a suite's dozens of threads) would hold gdb forever (1 December 2026, seen in the suite).
        let dir = std::env::temp_dir();
        let (out_path, err_path) = (dir.join(format!("host-stacks-{}.txt", std::process::id())), dir.join(format!("host-stacks-{}.err", std::process::id())));
        let status = (|| -> std::io::Result<std::process::ExitStatus> {
            std::process::Command::new("gdb")
                .args(["-batch", "-nx", "-p", &pid.to_string(), "-ex", "thread apply all bt"])
                .stdin(std::process::Stdio::null())
                .stdout(std::fs::File::create(&out_path)?)
                .stderr(std::fs::File::create(&err_path)?)
                .status()
        })();
        // SAFETY: as above, back to no designated tracer.
        if own {
            unsafe { libc::prctl(libc::PR_SET_PTRACER, 0, 0, 0, 0) };
        }
        let text = std::fs::read_to_string(&out_path).unwrap_or_default();
        let err = std::fs::read_to_string(&err_path).unwrap_or_default();
        let _ = (std::fs::remove_file(&out_path), std::fs::remove_file(&err_path));
        match status {
            Err(e) => format!("piles non relevées : gdb ne se lance pas ({e})"),
            Ok(_) if text.contains("Thread ") => text,
            Ok(_) => format!(
                "piles non relevées : gdb n'a rien lu (ptrace_scope {}) — {}",
                std::fs::read_to_string("/proc/sys/kernel/yama/ptrace_scope").unwrap_or_default().trim(),
                err.lines().take(3).collect::<Vec<_>>().join(" | ")
            ),
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        "piles non relevées : hors Linux".to_string()
    }
}

/// Serveur SSE local (std pur) pour les suites `openai_llm_*` : aucun réseau,
/// aucun secret. Sous la feature qui l'utilise, pour ne rien compiler ailleurs.
#[cfg(feature = "openai-llm")]
pub mod fake_sse;
#[cfg(feature = "postgres")]
pub mod base_pg;

#[cfg(feature = "burn-embedder")]
pub mod burn {
    use std::path::PathBuf;
    use std::sync::{Arc, LazyLock};

    use rag3weaver::burn_bge_m3_embedder::{BurnBgeM3Embedder, BurnDevice};
    use rag3weaver::burn_minilm_embedder::BurnMiniLmEmbedder;
    use rag3weaver::burn_multilingual_minilm_embedder::BurnMultilingualMiniLmEmbedder;
    use rag3weaver::burn_reranker::BurnMiniLmReranker;
    use rag3weaver::burn_xlmr_reranker::{BurnBgeRerankerV2M3, BurnMMiniLmReranker};
    use rag3weaver::embedder::{DualEmbedder, EmbedError, Embedder, SparseEmbedder};
    use rag3weaver::sparse_index::SparseVector;
    #[cfg(feature = "daemon")]
    use rag3weaver::daemon::DaemonEmbedder;

    fn artifact(env_var: &str, model_dir: &str, default_name: &str) -> PathBuf {
        let path = std::env::var(env_var).map(PathBuf::from).unwrap_or_else(|_| {
            PathBuf::from(std::env::var("HOME").expect("HOME"))
                .join(".cache/rag3weaver")
                .join(model_dir)
                .join(default_name)
        });
        if !path.exists() {
            panic!(
                "artefact {model_dir} introuvable : {}\n\
                 Définir {env_var}, ou le récupérer une fois — voir generated/README.md.",
                path.display()
            );
        }
        path
    }

    /// all-MiniLM-L6-v2 sur burn (384 d, dense). Chargé une fois par binaire.
    pub static MINILM: LazyLock<Arc<dyn Embedder>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_MINILM_BPK", "minilm", "model.bpk");
        let tok = artifact("RAG3WEAVER_MINILM_TOKENIZER", "minilm", "tokenizer.json");
        eprintln!("▸ Loading all-MiniLM-L6-v2 on burn (wgpu) from {}...", bpk.display());
        let e = BurnMiniLmEmbedder::from_files(&bpk, &tok, BurnDevice::default())
            .expect("build BurnMiniLmEmbedder");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(e)
    });

    /// paraphrase-multilingual-MiniLM-L12-v2 sur burn (384 d, dense, multilingue —
    /// vocabulaire XLM-R sur un corps BERT 12 couches). 470 Mo ; chargé une fois par binaire.
    pub static MULTILINGUAL_MINILM: LazyLock<Arc<dyn Embedder>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_MULTILINGUAL_MINILM_BPK", "multilingual-minilm", "model.bpk");
        let tok = artifact("RAG3WEAVER_MULTILINGUAL_MINILM_TOKENIZER", "multilingual-minilm", "tokenizer.json");
        eprintln!("▸ Loading paraphrase-multilingual-MiniLM-L12-v2 on burn (wgpu) from {}...", bpk.display());
        let e = BurnMultilingualMiniLmEmbedder::from_files(&bpk, &tok, BurnDevice::default())
            .expect("build BurnMultilingualMiniLmEmbedder");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(e)
    });

    /// granite-embedding-107m-multilingual sur burn (384 d, 6 couches, texte et
    /// code, multilingue). 428 Mo ; chargé une fois par binaire.
    pub static GRANITE_107M: LazyLock<Arc<dyn Embedder>> = LazyLock::new(|| {
        #[cfg(feature = "daemon")]
        let ici = match ou_charger("granite-107m") {
            OuCharger::Service(service) => return Arc::new(service),
            OuCharger::Ici(peripherique) => peripherique,
        };
        #[cfg(not(feature = "daemon"))]
        let ici = BurnDevice::default();
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_GRANITE_107M_BPK", "granite-107m", "model.bpk");
        let tok = artifact("RAG3WEAVER_GRANITE_107M_TOKENIZER", "granite-107m", "tokenizer.json");
        eprintln!("▸ Loading granite-107m on burn from {}...", bpk.display());
        let e = rag3weaver::BurnGranite107m::from_files(&bpk, &tok, ici).expect("build BurnGranite107m");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(e)
    });

    /// granite-embedding-278m-multilingual sur burn (768 d, 12 couches). 1,1 Go.
    pub static GRANITE_278M: LazyLock<Arc<dyn Embedder>> = LazyLock::new(|| {
        #[cfg(feature = "daemon")]
        let ici = match ou_charger("granite-278m") {
            OuCharger::Service(service) => return Arc::new(service),
            OuCharger::Ici(peripherique) => peripherique,
        };
        #[cfg(not(feature = "daemon"))]
        let ici = BurnDevice::default();
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_GRANITE_278M_BPK", "granite-278m", "model.bpk");
        let tok = artifact("RAG3WEAVER_GRANITE_278M_TOKENIZER", "granite-278m", "tokenizer.json");
        eprintln!("▸ Loading granite-278m on burn from {}...", bpk.display());
        let e = rag3weaver::BurnGranite278m::from_files(&bpk, &tok, ici).expect("build BurnGranite278m");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(e)
    });

    /// **BGE-M3, ici ou ailleurs.**
    ///
    /// Le modèle fait 2,2 Go. Chaque binaire de test qui le charge paie
    /// quelques secondes seul — et beaucoup plus dès que plusieurs le font en
    /// même temps : une passe mesurée le 29 août 2026 rechargeait BGE-M3 sept
    /// fois, pour 2 047 s de chargement contre 1 111 s de tests. Sept processus
    /// tirant chacun 2,2 Go vers la même carte.
    ///
    /// D'où ce choix, invisible pour les sites d'appel : s'il y a un démon,
    /// on lui parle ; sinon on charge ici. Les deux formes implémentent les
    /// trois traits, donc `Arc<Bge>` se coerce en `Arc<dyn Embedder>`,
    /// `dyn DualEmbedder` ou `dyn SparseEmbedder` comme avant.
    pub enum Bge {
        /// Chargé dans ce processus.
        Local(BurnBgeM3Embedder),
        /// Servi par `rag3weaver-embeddings`.
        Distant(DaemonEmbedder),
    }

    impl Embedder for Bge {
        fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError> {
            match self {
                Self::Local(e) => e.embed(texts),
                Self::Distant(e) => e.embed(texts),
            }
        }
        fn dim(&self) -> usize {
            match self {
                Self::Local(e) => Embedder::dim(e),
                Self::Distant(e) => Embedder::dim(e),
            }
        }
        fn is_mock(&self) -> bool {
            match self {
                Self::Local(e) => e.is_mock(),
                Self::Distant(e) => e.is_mock(),
            }
        }
        fn name(&self) -> &str {
            match self {
                Self::Local(e) => e.name(),
                Self::Distant(e) => e.name(),
            }
        }
        /// **Relayés, les trois.** Ils ne l'étaient pas : un `Bge::Distant`
        /// passait pour un embarqueur local, et le client soufflait — puis
        /// cadençait ses rafales — pour une carte qui n'était pas la sienne.
        /// Mesuré le 3 octobre 2026 : `e2e_charge_ingestion` par un service
        /// distant, 1 019 s au lieu de quelques minutes.
        fn budget_conseille(&self) -> Option<(usize, usize)> {
            match self {
                Self::Local(e) => e.budget_conseille(),
                Self::Distant(e) => e.budget_conseille(),
            }
        }
        fn troncatures(&self) -> Option<(usize, usize)> {
            match self {
                Self::Local(e) => e.troncatures(),
                Self::Distant(e) => e.troncatures(),
            }
        }
        fn distant(&self) -> bool {
            match self {
                Self::Local(e) => Embedder::distant(e),
                Self::Distant(e) => Embedder::distant(e),
            }
        }
    }

    impl DualEmbedder for Bge {
        fn embed_dual(
            &self,
            texts: &[String],
        ) -> Result<(Vec<Vec<f32>>, Vec<SparseVector>), EmbedError> {
            match self {
                Self::Local(e) => e.embed_dual(texts),
                Self::Distant(e) => e.embed_dual(texts),
            }
        }
        fn dim(&self) -> usize {
            match self {
                Self::Local(e) => DualEmbedder::dim(e),
                Self::Distant(e) => DualEmbedder::dim(e),
            }
        }
        fn distant(&self) -> bool {
            match self {
                Self::Local(e) => DualEmbedder::distant(e),
                Self::Distant(e) => DualEmbedder::distant(e),
            }
        }
    }

    impl SparseEmbedder for Bge {
        fn embed_sparse(&self, texts: &[String]) -> Result<Vec<SparseVector>, EmbedError> {
            match self {
                Self::Local(e) => e.embed_sparse(texts),
                Self::Distant(e) => e.embed_sparse(texts),
            }
        }
        fn distant(&self) -> bool {
            match self {
                Self::Local(e) => SparseEmbedder::distant(e),
                Self::Distant(e) => SparseEmbedder::distant(e),
            }
        }
    }

    /// BGE-M3 (1024 d dense + creux appris, un seul forward, multilingue),
    /// partagé par toutes les suites. Voir [`Bge`] pour le local/distant.
    pub static BGE_M3: LazyLock<Arc<Bge>> = LazyLock::new(|| Arc::new(bge_m3()));

    /// La variable du **repli des tests** : le périphérique où charger sur place un
    /// modèle qu'aucun service listé ne sert — `gpu:N`, `igpu:N`, ou `cpu` là où un
    /// adaptateur Vulkan CPU existe. Absente, ou `non` : pas de repli, le test est
    /// rouge et nomme le modèle. Aucun défaut : le `Cpu` de burn passe par Vulkan, et
    /// aucun des deux postes n'a d'adaptateur CPU (lavapipe) au 15 novembre 2026.
    #[cfg(feature = "daemon")]
    pub const REPLI_VARIABLE: &str = "RAG3WEAVER_TESTS_REPLI_PERIPHERIQUE";

    /// Où charger un modèle d'essai : le service qui le sert, ou ici, sur ce périphérique.
    #[cfg(feature = "daemon")]
    pub enum OuCharger {
        Service(DaemonEmbedder),
        Ici(BurnDevice),
    }

    /// **Le service d'embarquement de `RAG3WEAVER_SERVICE_EMBED`** (ou de son
    /// alias), s'il est posé : on s'y attache, on ne lance rien ici et on ne
    /// l'arrête jamais. Sans variable, ou pour une suite locale, le modèle se
    /// charge ici comme toujours.
    ///
    /// **Posée sans qu'aucune adresse serve `modele`** : le modèle se charge sur
    /// place, sur le périphérique du repli, et l'aide le dit. Avant le 15 novembre
    /// 2026, c'était une panique : le commentaire disait « pas un repli sur la
    /// carte d'ici, que la variable existe justement pour épargner ». C'était
    /// juste sur la carte et faux sur la suite : à luciepc, le 7880 (granite-107m)
    /// est arrêté depuis le 12 novembre, et toute passe sous les services rougissait
    /// sur `e2e_estimate` sans défaut du code (ticket
    /// `2026-11-14-l-aide-des-tests-panique-quand-aucun-service-ne-sert-le-modele`).
    /// Décision de c7 (15 novembre) : le repli seulement sur un périphérique **nommé**,
    /// jamais sur une carte épargnée par défaut ni sur un défaut qui n'existe pas ; sans
    /// périphérique nommé, rouge et nommé, jamais sauté.
    #[cfg(feature = "daemon")]
    pub fn ou_charger(modele: &str) -> OuCharger {
        if suite_locale() {
            return OuCharger::Ici(BurnDevice::default());
        }
        match DaemonEmbedder::from_service(modele) {
            None => OuCharger::Ici(BurnDevice::default()),
            Some(Ok(d)) => {
                eprintln!("▸ {modele} par le service d'embarquement ({})", d.identite().executable);
                OuCharger::Service(d)
            }
            Some(Err(raison)) => match decider_le_repli(modele, &raison, std::env::var(REPLI_VARIABLE).ok().as_deref()) {
                Ok(peripherique) => {
                    eprintln!("▸ {modele} sur place ({peripherique:?}) : {raison}");
                    OuCharger::Ici(peripherique)
                }
                Err(e) => panic!("{e}"),
            },
        }
    }

    /// Le repli d'un modèle qu'aucun service listé ne sert : le périphérique que
    /// [`REPLI_VARIABLE`] nomme, ou le refus nommé si elle est absente ou dit `non`.
    #[cfg(feature = "daemon")]
    pub fn decider_le_repli(modele: &str, raison: &str, repli: Option<&str>) -> Result<BurnDevice, String> {
        match repli.map(str::trim).filter(|v| !v.is_empty()) {
            None => Err(format!("pas de service pour {modele} : {raison} ; aucun périphérique de repli nommé ({REPLI_VARIABLE}=gpu:N, igpu:N ou cpu)")),
            Some("non") => Err(format!("pas de service pour {modele} : {raison} ; le repli sur place est interdit ({REPLI_VARIABLE}=non)")),
            Some(v) => BurnDevice::parse(v).map_err(|e| format!("pas de service pour {modele} : {raison} ; {REPLI_VARIABLE}={v} ne nomme pas un périphérique ({e})")),
        }
    }

    /// **A test whose verdict depends on the vectors being right declares it** (20 November
    /// 2026, decision of c7 ; ticket `2026-11-20-sur-l-igpu-granite-rend-des-vecteurs-faux-en-lot`).
    /// On an integrated GPU, our embedders compute wrong vectors in a batch, with no
    /// error. The fallback of [`ou_charger`] stays as it is for the tests that only
    /// exercise paths (counts, dimension, bookkeeping) ; a test that compares values
    /// (a ranking, a cosine, a reference, a quality number) calls this first, and is red
    /// when `model` would be loaded here on an integrated GPU, unless
    /// `RAG3WEAVER_EMBEDDER_ALLOW_INTEGRATED_GPU=1`. A served model passes.
    #[cfg(feature = "daemon")]
    pub fn compares_values(model: &str) {
        if let OuCharger::Ici(device) = ou_charger(model) {
            let allow = std::env::var(rag3weaver::burn_device::ALLOW_INTEGRATED_GPU_VARIABLE).ok();
            if let Err(e) = device.check_embedder(allow.as_deref()) {
                panic!("{model} : ce test compare des valeurs ; {e}");
            }
        }
    }

    /// **Les suites qui restent sur la carte d'ici, variable posée ou non** :
    /// celles dont l'objet est l'embarqueur ou le démon lui-même, ou la
    /// vitesse de *ce* poste. Les envoyer au service, ce serait éprouver
    /// autre chose que ce qu'elles disent éprouver.
    ///
    /// - `e2e_burn_*` : le modèle sur burn, ses formes, sa précision ;
    /// - `e2e_demon_embeddings` : le démon, qu'elle lance et arrête elle-même ;
    /// - `e2e_mesure_ingestion_code`, `e2e_banc_bge_m3` : des débits mesurés
    ///   sur la carte locale.
    #[cfg(feature = "daemon")]
    const SUITES_LOCALES: &[&str] = &["e2e_burn_", "e2e_demon_embeddings", "e2e_mesure_ingestion_code", "e2e_banc_bge_m3"];

    /// **The suite is read from the test being run, not from the binary** (20 November
    /// 2026) : since the 11 October, every `tests/e2e_*.rs` is a module of the single
    /// binary `e2e`, whose name (`e2e-<hash>`) matched no prefix, and the local suites went
    /// through the service, then the fallback. Under libtest, the test's thread carries its
    /// path, `<suite>::<test>` ; `run_e2e.sh` runs one process per suite, so a model loaded
    /// once belongs to that suite.
    #[cfg(feature = "daemon")]
    pub fn suite_locale() -> bool {
        let test = std::thread::current().name().unwrap_or_default().to_string();
        SUITES_LOCALES.iter().any(|s| test.starts_with(s))
    }

    fn bge_m3() -> Bge {
        #[cfg(feature = "daemon")]
        let ici = match ou_charger("bge-m3") {
            OuCharger::Service(d) => {
                // Un service qui sert le modèle mais pas tout : une vraie panne, nommée.
                let id = d.identite();
                assert!(id.dual && id.sparse && id.dim == 1024, "le service bge-m3 ne sert pas dense et creux : {id:?}");
                return Bge::Distant(d);
            }
            OuCharger::Ici(peripherique) => peripherique,
        };
        #[cfg(not(feature = "daemon"))]
        let ici = BurnDevice::default();
        #[cfg(feature = "daemon")]
        if std::env::var_os("RAG3WEAVER_SANS_DEMON").is_none() {
            match bge_m3_par_le_demon() {
                Ok(d) => return Bge::Distant(d),
                // **Jamais bloquant.** Un démon absent, une carte prise, un
                // binaire pas construit : on charge ici et on le dit. Le démon
                // est une économie, pas une dépendance.
                Err(raison) => eprintln!("▸ démon d'embedding écarté : {raison}"),
            }
        }
        Bge::Local(bge_m3_ici(ici))
    }

    fn bge_m3_ici(peripherique: BurnDevice) -> BurnBgeM3Embedder {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_BGE_M3_BPK", "bge-m3", "model.bpk");
        let tok = artifact("RAG3WEAVER_BGE_M3_TOKENIZER", "bge-m3", "tokenizer.json");
        eprintln!("▸ Loading BGE-M3 on burn (wgpu) from {}...", bpk.display());
        let bytes = std::fs::read(&bpk).expect("read burnpack");
        let e = BurnBgeM3Embedder::from_bytes(&bytes, &tok, peripherique)
            .expect("build BurnBgeM3Embedder");
        eprintln!("  loaded in {:?}", t0.elapsed());
        e
    }

    /// S'attacher au démon, ou le lancer. L'adresse est fixe **exprès** : c'est
    /// ce qui fait que le binaire de test suivant retrouve celui d'avant.
    #[cfg(feature = "daemon")]
    fn bge_m3_par_le_demon() -> Result<DaemonEmbedder, String> {
        let adresse = std::env::var("RAG3WEAVER_EMBEDDINGS_ADDR")
            .unwrap_or_else(|_| "127.0.0.1:7878".to_string());
        let serveur = DaemonEmbedder::serveur(&adresse, env!("CARGO_BIN_EXE_rag3weaver-embeddings"))
            // **Le démon sert granite-278m par défaut** depuis le 7 septembre
            // 2026 ; ce static veut BGE-M3, il le dit. Un démon déjà en place
            // qui sert autre chose est refusé plus bas, et on charge ici.
            .env("RAG3WEAVER_EMBED_MODEL", "bge-m3")
            .journal_dans(std::env::var_os("RAG3WEAVER_E2E_JOURNAUX_DEMONS")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|| std::env::temp_dir().join("rag3weaver-demons")));

        let t0 = std::time::Instant::now();
        let d = DaemonEmbedder::assurer(&serveur).map_err(|e| e.to_string())?;
        // Le service préexistant reste à son propriétaire, même périmé.
        // Ticket recherche/tickets/2026-11-11-le-service-d-embarquement-laisse-son-journal-dans-le-tmpdir-d-e2e-search.md.
        let binaire = std::path::Path::new(env!("CARGO_BIN_EXE_rag3weaver-embeddings"));
        if !d.est_a_jour_avec(binaire) {
            return Err(format!("démon d'embedding périmé ({}) : refus de remplacer un service préexistant",
                d.identite().executable));
        }
        let id = d.identite().clone();

        // **On vérifie ce qu'on trouve.** Un démon d'une version précédente
        // peut répondre sur ce port sans servir tout ce qu'on attend, et ses
        // 404 arriveraient au milieu d'une suite plutôt qu'ici.
        if id.modele != "bge-m3" || id.dim != 1024 || !id.dual || !id.sparse || id.factice {
            return Err(format!("le démon de {adresse} ne sert pas ce qu'on attend : {id:?}"));
        }
        eprintln!("▸ BGE-M3 par le démon sur {adresse} (attaché en {:?})", t0.elapsed());
        Ok(d)
    }

    /// cross-encoder/ms-marco-MiniLM-L-6-v2 sur burn (un logit par paire
    /// requête/passage, anglais). 90 Mo ; chargé une fois par binaire.
    pub static MSMARCO_RERANKER: LazyLock<Arc<BurnMiniLmReranker>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_MSMARCO_BPK", "msmarco-minilm", "model.bpk");
        let tok = artifact("RAG3WEAVER_MSMARCO_TOKENIZER", "msmarco-minilm", "tokenizer.json");
        eprintln!("▸ Loading ms-marco-MiniLM-L-6-v2 on burn (wgpu) from {}...", bpk.display());
        let r = BurnMiniLmReranker::from_files(&bpk, &tok, BurnDevice::default())
            .expect("build BurnMiniLmReranker");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(r)
    });

    /// cross-encoder/mmarco-mMiniLMv2-L12-H384-v1 sur burn (XLM-RoBERTa, un logit
    /// par paire, multilingue — français inclus). 470 Mo ; chargé une fois par binaire.
    pub static MMARCO_RERANKER: LazyLock<Arc<BurnMMiniLmReranker>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_MMARCO_BPK", "mmarco-mminilm", "model.bpk");
        let tok = artifact("RAG3WEAVER_MMARCO_TOKENIZER", "mmarco-mminilm", "tokenizer.json");
        eprintln!("▸ Loading mmarco-mMiniLMv2-L12-H384-v1 on burn (wgpu) from {}...", bpk.display());
        let r = BurnMMiniLmReranker::from_files(&bpk, &tok, BurnDevice::default())
            .expect("build BurnMMiniLmReranker");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(r)
    });

    /// BAAI/bge-reranker-v2-m3 sur burn (XLM-RoBERTa 24 couches, multilingue).
    /// 2,2 Go, quelques secondes d'I/O ; chargé une fois par binaire.
    pub static BGE_RERANKER: LazyLock<Arc<BurnBgeRerankerV2M3>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let bpk = artifact("RAG3WEAVER_BGE_RERANKER_BPK", "bge-reranker-v2-m3", "model.bpk");
        let tok = artifact("RAG3WEAVER_BGE_RERANKER_TOKENIZER", "bge-reranker-v2-m3", "tokenizer.json");
        eprintln!("▸ Loading bge-reranker-v2-m3 on burn (wgpu) from {}...", bpk.display());
        let r = BurnBgeRerankerV2M3::from_files(&bpk, &tok, BurnDevice::default())
            .expect("build BurnBgeRerankerV2M3");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(r)
    });
}

#[cfg(feature = "burn-ocr")]
pub mod burn_ocr {
    use std::sync::{Arc, LazyLock};

    use rag3weaver::burn_device::BurnDevice;
    use rag3weaver::burn_ppocr::BurnPpOcr;

    /// PP-OCRv6 tiny (det + rec) sur burn. 6 Mo ; chargé une fois par binaire.
    /// Dossier : `RAG3WEAVER_PPOCR_DIR` ou `~/.cache/rag3weaver/ppocrv6-tiny`
    /// (`det.bpk`, `rec.bpk`, `dict.txt` — voir generated/README.md).
    pub static PPOCR: LazyLock<Arc<BurnPpOcr>> = LazyLock::new(|| {
        let t0 = std::time::Instant::now();
        let dir = BurnPpOcr::default_cache_dir();
        for name in ["det.bpk", "rec.bpk", "dict.txt"] {
            let path = dir.join(name);
            if !path.exists() {
                panic!(
                    "artefact PP-OCRv6 tiny introuvable : {}\n\
                     Définir RAG3WEAVER_PPOCR_DIR, ou le récupérer une fois — voir generated/README.md.",
                    path.display()
                );
            }
        }
        eprintln!("▸ Loading PP-OCRv6 tiny on burn (wgpu) from {}...", dir.display());
        let ocr = BurnPpOcr::from_cache_dir(&dir, BurnDevice::default()).expect("build BurnPpOcr");
        eprintln!("  loaded in {:?}", t0.elapsed());
        Arc::new(ocr)
    });
}

/// **Le nom complet d'un test de la suite qui appelle**, pour qu'un processus
/// fils se désigne par `--exact` (11 octobre 2026, relecture de rag3db-73).
///
/// Quatorze suites se relancent elles-mêmes par `current_exe()` et
/// `--exact <test>` (arrêts brutaux, deux processus, rôles d'enfant). Dans le
/// binaire unique des e2e, le test s'appelle `<suite>::<test>` : le nom court
/// ne désigne plus rien, le fils joue 0 test, sort avec 0 — et le parent
/// conclut sur un fils qui n'a rien fait, un vert vide sur les suites qui
/// éprouvent justement les arrêts. `module_path!()` est évalué au point
/// d'appel : `e2e::<suite>` dans le binaire unique, d'où `<suite>::<test>` ;
/// le nom court seul quand la suite est son propre binaire.
#[allow(unused_macros)] // inutilisée quand aucune suite qui se relance n'est compilée
macro_rules! test_de_cette_suite {
    ($nom:expr) => {{
        match module_path!().split_once("::") {
            Some((_, suite)) => format!("{}::{}", suite, $nom),
            None => ($nom).to_string(),
        }
    }};
}
#[allow(unused_imports)]
pub(crate) use test_de_cette_suite;

/// **Le dossier d'un cas, sur le vrai disque** (11 octobre 2026) : pour les
/// suites qui veulent un disque et pas la RAM de `/tmp` (arrêts brutaux,
/// transactions, plein texte en fichiers).
///
/// Sous `run_e2e.sh`, la base est `RAG3WEAVER_E2E_DOSSIER` — un dossier par
/// suite, sous un parent par passe, effacé derrière la suite (sauf
/// `RAG3WEAVER_GARDER=1`, qui garde tout pour l'examen). Lancée à la main, la
/// suite écrit où elle écrivait : `~/.cache/rag3weaver-build/<famille>`. Le
/// nom du cas porte le pid et l'heure : deux cas, ou un parent et son fils, ne
/// se marchent pas dessus.
///
/// **Ces suites se lancent par `run_e2e.sh`** (orchestration, 12 octobre
/// 2026) : il efface la base d'une suite verte et garde, nommée, celle d'une
/// rouge (`e2e-gardes/`, les cinq dernières). Lancée à la main, la suite le
/// dit une fois sur stderr : sa base reste, et rien ne l'effacera.
#[allow(dead_code)]
pub fn dossier_de_suite(famille: &str, cas: &str) -> std::path::PathBuf {
    let base = std::env::var_os("RAG3WEAVER_E2E_DOSSIER")
        .map(std::path::PathBuf::from)
        .filter(|p| p.is_absolute())
        .unwrap_or_else(|| {
            let base = std::path::PathBuf::from(std::env::var("HOME").expect("HOME"))
                .join(".cache/rag3weaver-build")
                .join(famille);
            static DIT: std::sync::Once = std::sync::Once::new();
            DIT.call_once(|| {
                eprintln!(
                    "▸ hors run_e2e.sh : les bases de « {famille} » restent sous {}, rien ne les effacera ; \
                     `run_e2e.sh {famille}` efface sur un vert et garde sur un rouge",
                    base.display()
                )
            });
            base
        });
    let d = base.join(format!(
        "{cas}-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .expect("horloge")
            .as_nanos()
    ));
    std::fs::create_dir_all(&d).expect("créer le dossier du cas");
    d
}

/// **L'extension vector des e2e** : celle de ce processus, par la règle de
/// la production (`rag3weaver::backend::vector_extension_of_this_process`,
/// lot 3f du magasin). D'abord à côté de la lib réellement chargée : sous le
/// magasin, le dossier de son identifiant porte la lib et l'extension du même
/// bâti, et un rebâti en place de l'arbre n'y touche pas. Introuvable, le
/// chemin d'avant sous `RAG3DB_ROOT` (le `LOAD` dira l'absence).
#[allow(dead_code)] // employée sous certaines features seulement
pub fn vector_extension() -> String {
    match rag3weaver::backend::vector_extension_of_this_process() {
        Ok(p) => p.to_string_lossy().into_owned(),
        Err(_) => {
            let racine = std::env::var("RAG3DB_ROOT")
                .unwrap_or_else(|_| format!("{}/../..", env!("CARGO_MANIFEST_DIR")));
            format!("{racine}/extension/vector/build/libvector.rag3db_extension")
        }
    }
}

/// **A test that cannot judge says so** (19 November 2026): `SAUTÉ <suite> — <reason>`, one line on stdout, which
/// `run_e2e.sh` takes out of the green and names. A test that returns early always goes through here
/// (`src/tests_hygiene.rs` reads the sources).
#[allow(dead_code)]
pub fn sauter(suite: &str, raison: &str) {
    println!("SAUTÉ {suite} — {raison}");
}

/// **An entry point, not a test** (19 November 2026, c7): a `role_*` function that a parent test respawns as a child
/// returns at once when played alone. It prints `ENFANT <suite>`, which `run_e2e.sh` counts apart, out of the green.
#[allow(dead_code)]
pub fn enfant(suite: &str) {
    println!("ENFANT {suite}");
}

/// **Un fournisseur indisponible saute le test, en le nommant** (18 octobre
/// 2026) : un quota Vertex épuisé ou une panne (`LlmError::Unavailable`) n'est
/// pas un rouge du code. Imprime `SAUTÉ <suite> — <raison> : <erreur>`, que
/// `run_e2e.sh` retire des verts et compte comme un saut ; rend vrai, et
/// l'appelant rend la main. Toute autre erreur : faux, l'appelant échoue.
#[cfg(feature = "openai-llm")]
#[allow(dead_code)]
pub fn sauter_si_indisponible(suite: &str, e: &rag3weaver::llm::LlmError) -> bool {
    if !e.is_unavailable() {
        return false;
    }
    let raison = if e.quota().is_some() { "quota Vertex" } else { "Vertex en panne" };
    let ligne = format!("SAUTÉ {suite} — {raison} : {e}");
    // Une seule ligne au journal (sous --nocapture, stdout et stderr y vont
    // tous deux) : run_e2e.sh compte une ligne par saut.
    println!("{ligne}");
    true
}

/// **Le dossier d'état des e2e** (9 novembre 2026 : 400 `livre.json` de témoins dans le
/// dossier d'état réel du poste de Lucie). La lib ne voit pas `cfg(test)` depuis un e2e :
/// le binaire e2e appelle cette fonction avant `main`, quand aucun fil n'existe encore
/// (`tests/e2e/generer.py`), et pose `RAG3WEAVER_STATE_DIR` sur un dossier temporaire
/// propre au processus, sauf si elle est déjà posée. Les hôtes et les binaires que les
/// suites lancent en héritent.
pub extern "C" fn poser_l_etat_des_temoins() {
    if std::env::var_os("RAG3WEAVER_STATE_DIR").is_none() {
        let d = std::env::temp_dir().join(format!("rag3weaver-etat-des-e2e-{}", std::process::id()));
        std::env::set_var("RAG3WEAVER_STATE_DIR", d);
    }
}


/// **Un embarqueur qui note la taille de chaque texte reçu**, en caractères
/// (lot du plafond de la requête, 15 novembre 2026 ; partagé avec la mémoire) :
/// des vecteurs constants de `dim`, et les tailles dans l'ordre d'arrivée.
#[allow(dead_code)]
pub fn embarqueur_qui_note(dim: usize) -> (rag3weaver::embedder::CallbackEmbedder, std::sync::Arc<std::sync::Mutex<Vec<usize>>>) {
    let tailles = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    let t = tailles.clone();
    let e = rag3weaver::embedder::CallbackEmbedder::new(dim, move |textes: &[String]| {
        t.lock().unwrap().extend(textes.iter().map(|x| x.chars().count()));
        Ok(textes.iter().map(|_| vec![0.5; dim]).collect())
    });
    (e, tailles)
}
