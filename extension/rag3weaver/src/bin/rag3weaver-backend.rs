//! Persistent backend host. Transport adapters use the same manifest-generated tools.
use rag3weaver::backend::PreparedBackend;
use serde_json::{json, Value};
use std::{
    io::{self, BufRead, Write},
    path::Path,
};
/// **Le serveur MCP** : les outils du manifeste, exposés à un client MCP sur
/// stdio. Le protocole est dans [`rag3weaver::mcp`] ; ici on ne fait qu'ouvrir
/// un backend et le lui donner.
///
/// ```text
/// rag3weaver-backend mcp --manifest <backend.json> [--keys dev,admin] [--daemon <adresse> | --standalone]
/// ```
///
/// **Par défaut, un client mince de l'hôte du démon** (forme C, marches 3 et
/// 4) : une base rag3db ne s'ouvre que par un processus, et Claude Code lance
/// un processus MCP par session — l'hôte (`rag3weaver-backend daemon`) tient
/// les bases, N sessions lui parlent. Le client trouve l'hôte par
/// `daemon.json` et le lance s'il manque ; `--daemon <adresse>` force une
/// adresse. Sans hôte joignable, le serveur démarre quand même et l'outil
/// `daemon_status` dit pourquoi.
///
/// `--standalone` : la forme d'avant, le serveur **possède** sa base — une
/// session à la fois.
/// **L'entrée du serveur MCP, qui finit sur EOF ou sur SIGTERM** (11 octobre
/// 2026, marche à part de la page C, §4).
///
/// Le cycle de vie MCP sur stdio prévoit que le client ferme l'entrée, attend la
/// sortie, **puis envoie SIGTERM** s'il juge l'attente trop longue, puis SIGKILL.
/// Depuis l'arrêt propre des indexations (marche 0), fermer le tube les arrête
/// au prochain paquet validé et les attend : quelques secondes, davantage sur
/// un paquet de blobs. Un SIGTERM par défaut tuait le serveur au milieu, et
/// laissait la session de synchronisation ouverte.
///
/// Ici, SIGTERM **vaut la fermeture du tube** : la boucle MCP voit une fin
/// d'entrée ordinaire, finit l'appel en cours s'il y en a un, et l'arrêt reste
/// celui de toujours — réactions, indexations au prochain paquet, catalogue,
/// puis la base détruite proprement à la sortie de la portée. `mcp.rs` n'en sait
/// rien. Un second SIGTERM ne fait plus rien : seul SIGKILL laisse alors la
/// session en plan, et c'est le contrat.
///
/// La lecture de stdin vit dans son propre fil, parce qu'une lecture bloquée ne
/// s'interrompt pas proprement ; les lignes passent par un canal où le fil du
/// signal peut glisser la fin.
struct EntreeInterruptible {
    lignes: std::sync::mpsc::Receiver<Option<Vec<u8>>>,
    /// Pour glisser une ligne interne dans la boucle (la liste d'outils
    /// changée, annoncée par le client mince).
    envoyeur: std::sync::mpsc::Sender<Option<Vec<u8>>>,
    tampon: Vec<u8>,
    position: usize,
    finie: bool,
}

impl EntreeInterruptible {
    fn sur_stdin() -> Self {
        let (envoi, lignes) = std::sync::mpsc::channel::<Option<Vec<u8>>>();
        let lecteur = envoi.clone();
        let envoyeur = envoi.clone();
        std::thread::spawn(move || {
            let mut stdin = io::stdin().lock();
            loop {
                let mut ligne = Vec::new();
                match stdin.read_until(b'\n', &mut ligne) {
                    Ok(0) | Err(_) => {
                        let _ = lecteur.send(None);
                        return;
                    }
                    Ok(_) => {
                        if lecteur.send(Some(ligne)).is_err() {
                            return;
                        }
                    }
                }
            }
        });
        #[cfg(unix)]
        std::thread::spawn(move || {
            let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_io().build() else {
                eprintln!("[mcp] SIGTERM ne sera pas intercepté : runtime du signal indisponible");
                return;
            };
            rt.block_on(async {
                use tokio::signal::unix::{signal, SignalKind};
                let Ok(mut terme) = signal(SignalKind::terminate()) else {
                    eprintln!("[mcp] SIGTERM ne sera pas intercepté : gestionnaire refusé");
                    return;
                };
                if terme.recv().await.is_some() {
                    eprintln!(
                        "[mcp] SIGTERM : arrêt propre, comme une fermeture du tube — l'appel en \
                         cours finit, les indexations s'arrêtent au prochain paquet"
                    );
                    let _ = envoi.send(None);
                }
                // Le gestionnaire reste en place : un second SIGTERM ne tue
                // pas un arrêt propre en cours ; SIGKILL, si.
                std::future::pending::<()>().await;
            });
        });
        Self { lignes, envoyeur, tampon: Vec::new(), position: 0, finie: false }
    }
}

impl io::Read for EntreeInterruptible {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let disponible = io::BufRead::fill_buf(self)?;
        let n = disponible.len().min(buf.len());
        buf[..n].copy_from_slice(&disponible[..n]);
        io::BufRead::consume(self, n);
        Ok(n)
    }
}

impl io::BufRead for EntreeInterruptible {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        if self.position >= self.tampon.len() && !self.finie {
            match self.lignes.recv() {
                Ok(Some(ligne)) => {
                    self.tampon = ligne;
                    self.position = 0;
                }
                Ok(None) | Err(_) => self.finie = true,
            }
        }
        if self.finie && self.position >= self.tampon.len() {
            return Ok(&[]);
        }
        Ok(&self.tampon[self.position..])
    }

    fn consume(&mut self, n: usize) {
        self.position = (self.position + n).min(self.tampon.len());
    }
}

fn servir_mcp(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend mcp --manifest <backend.json> \
                         [--keys dev,admin] [--daemon <adresse>] \
                         [--daemon-json <chemin> | --daemon-json-command <commande>] [--standalone]";
    let mut manifeste: Option<String> = None;
    let mut cles: Vec<String> = Vec::new();
    let mut hote: Option<String> = None;
    let mut seul = false;
    let mut source: Option<rag3weaver::daemon_client::DaemonSource> = None;
    let mut i = 0;
    while i < args.len() {
        let valeur = |i: usize| -> Result<String, String> {
            args.get(i + 1).cloned().ok_or_else(|| format!("{} attend une valeur\n{USAGE}", args[i]))
        };
        match args[i].as_str() {
            "--manifest" => { manifeste = Some(valeur(i)?); i += 2; }
            "--daemon" => { hote = Some(valeur(i)?); i += 2; }
            // **La forme d'avant la forme C** : ce processus possède sa base.
            // Une session à la fois ; gardée pour les témoins et les usages à
            // une seule session, jusqu'à son retrait (page C, en dernier).
            "--standalone" => { seul = true; i += 1; }
            // **Un hôte désigné** (marche 5) : son daemon.json, en fichier ou
            // par une commande ; le jeton n'est jamais un argument.
            "--daemon-json" => {
                source = Some(rag3weaver::daemon_client::DaemonSource::File(std::path::PathBuf::from(valeur(i)?)));
                i += 2;
            }
            "--daemon-json-command" => {
                source = Some(rag3weaver::daemon_client::DaemonSource::Command(valeur(i)?));
                i += 2;
            }
            // **L'ancien sens, refusé en le disant** (page C, §3) : `--demon`
            // ne déportait que la connexion, et N sessions y faisaient N
            // réacteurs. Pas un synonyme silencieux de `--daemon`, qui veut
            // dire l'inverse : tout passe à l'hôte.
            "--demon" => {
                return Err(format!(
                    "--demon est retiré : il ne déportait que la connexion à la base, et chaque \
                     session gardait son catalogue et son réacteur. Sous la forme C, le serveur \
                     MCP est un client mince de l'hôte : --daemon <adresse> (l'hôte se lance par \
                     `rag3weaver-backend daemon`)\n{USAGE}"
                ))
            }
            "--keys" => {
                cles = valeur(i)?
                    .split(',')
                    .map(str::trim)
                    .filter(|k| !k.is_empty())
                    .map(str::to_string)
                    .collect();
                i += 2;
            }
            autre => return Err(format!("option inconnue : {autre}\n{USAGE}")),
        }
    }
    let manifeste = manifeste.ok_or_else(|| format!("--manifest est obligatoire\n{USAGE}"))?;
    if seul && source.is_some() {
        return Err(format!("--standalone et --daemon-json s'excluent\n{USAGE}"));
    }
    if seul && hote.is_some() {
        return Err(format!("--standalone et --daemon s'excluent : l'un possède la base, l'autre la laisse à l'hôte\n{USAGE}"));
    }
    // **Le client mince, par défaut** (marches 3 et 4 de la forme C) : rien ne
    // s'ouvre ici, ni base ni modèle ; tout passe à l'hôte, et ce processus ne
    // garde que le protocole MCP. L'hôte se trouve par `daemon.json` et se
    // lance s'il manque ; `--daemon <adresse>` force une adresse. S'il ne peut
    // pas être joint, le serveur démarre quand même et le dit par l'outil
    // `daemon_status`.
    if !seul {
        use rag3weaver::daemon_client::{Attach, McpClient};
        let attach = match (&hote, source) {
            (adresse, Some(source)) => Attach::Designated(rag3weaver::daemon_client::Designated {
                source,
                address: adresse.clone(),
            }),
            (Some(adresse), None) => Attach::Forced(adresse.clone()),
            (None, None) => Attach::Discover(std::env::current_exe().map_err(|e| format!("l'exécutable courant : {e}"))?),
        };
        let client = McpClient::start(attach, Path::new(&manifeste), &format!("mcp (pid {})", std::process::id()), cles.clone());
        eprintln!(
            "[mcp] {} — {} outils, clés présentées : {} — client mince de l'hôte{}",
            rag3weaver::mcp::Hote::nom(&client),
            rag3weaver::mcp::Hote::outils(&client).len(),
            if cles.is_empty() { "aucune".to_string() } else { cles.join(",") },
            match client.session() {
                Some(s) => format!(", session {s}"),
                None => " — absent pour l'instant".to_string(),
            }
        );
        let reactions = client.reactions();
        if !reactions.is_empty() {
            eprintln!("[mcp] {} réaction(s) montée(s) par l'hôte : {}", reactions.len(), reactions.join(", "));
        }
        let mut entree = EntreeInterruptible::sur_stdin();
        // **Les outils revenus s'annoncent** : quand le client se rebranche à
        // son hôte (revenu, ou lent à répondre au démarrage), il glisse un
        // message interne dans l'entrée, que la boucle traduit en
        // `notifications/tools/list_changed` — Claude Code relit la liste sans
        // `/mcp`.
        {
            let envoyeur = std::sync::Mutex::new(entree.envoyeur.clone());
            client.set_notifier(Box::new(move || {
                let ligne = format!("{{\"jsonrpc\":\"2.0\",\"method\":\"{}\"}}\n", rag3weaver::mcp::OUTILS_CHANGES);
                let _ = envoyeur.lock().unwrap_or_else(|p| p.into_inner()).send(Some(ligne.into_bytes()));
            }));
        }
        // **The index of a view is ready** (one notice after a « not ready »): the watch of the client slips an
        // internal notice into the input, that the loop writes as `notifications/message`.
        {
            let envoyeur = std::sync::Mutex::new(entree.envoyeur.clone());
            client.set_notice(Box::new(move |texte| {
                let avis = serde_json::json!({"jsonrpc": "2.0", "method": rag3weaver::mcp::INTERNAL_NOTICE, "params": {"level": "info", "data": texte}});
                let _ = envoyeur.lock().unwrap_or_else(|p| p.into_inner()).send(Some(format!("{avis}\n").into_bytes()));
            }));
        }
        let mut sortie = io::stdout();
        let suite = rag3weaver::mcp::servir(&client, &cles, &mut entree, &mut sortie);
        client.close();
        // `doit_rouvrir` n'existe pas pour un client mince : c'est l'hôte qui
        // rouvre, et l'appel concerné l'a dit (erreur transitoire).
        return suite.map(|_| ());
    }
    let prepared = PreparedBackend::load(Path::new(&manifeste))?;
    // **Les clés présentées sont dites, pas supposées.** L'exposition par clés
    // (vision §7) écartera au chargement ce que les clés ne rendent pas vrai ;
    // aucun gabarit livré n'en porte encore, donc rien n'est écarté
    // aujourd'hui — et c'est dit, parce qu'une liste d'outils vide sans
    // explication serait un défaut et non une sécurité.
    let outils = prepared.describe()["tools"].as_array().map(Vec::len).unwrap_or(0);
    eprintln!(
        "[mcp] {} — {outils} outils, clés présentées : {}",
        prepared.manifest.name,
        if cles.is_empty() { "aucune".to_string() } else { cles.join(",") }
    );
    let mut backend = prepared.open_on_disk()?;
    // **Les réactions montées sont dites, elles aussi.** `Backend::open` les
    // monte depuis le manifeste ; sans cette ligne, rien en service ne dit
    // qu'un graphe tourne derrière les outils, et un opérateur ne peut pas
    // distinguer « la réaction est montée » de « la section a été ignorée ».
    let reactions = backend.prepared().reaction_graphs().keys().cloned().collect::<Vec<_>>();
    if reactions.is_empty() {
        eprintln!("[mcp] aucune réaction déclarée");
    } else {
        eprintln!(
            "[mcp] {} réaction(s) montée(s) : {}",
            reactions.len(),
            reactions.join(", ")
        );
    }
    let mut entree = EntreeInterruptible::sur_stdin();
    let mut sortie = io::stdout();
    match rag3weaver::mcp::servir(&backend, &cles, &mut entree, &mut sortie)? {
        rag3weaver::mcp::Suite::Fini => backend.shutdown(),
        // **Le client a été prévenu avant qu'on parte** (décision du
        // 10 octobre). Rouvrir sous le même processus demande de lâcher le
        // catalogue et de tout remonter ; on s'arrête en le disant, et le
        // client relance — ce qui est le comportement qu'un client MCP sait
        // déjà traiter, contrairement à une disparition muette.
        rag3weaver::mcp::Suite::DoitRouvrir(raison) => {
            drop(backend);
            eprintln!("[mcp] la base doit être rouverte ({raison}) — arrêt pour relance");
            std::process::exit(rag3weaver::connection::EXIT_MUST_REOPEN);
        }
    }
}

/// **Le serveur HTTP** : les routes du manifeste (`"routes"`), sur la boucle
/// locale ([`rag3weaver::serve`]).
///
/// ```text
/// rag3weaver-backend serve --manifest <backend.json> [--address 127.0.0.1:7777] [--threads 4] [--atelier]
/// ```
///
/// `--atelier` ajoute la page vivante sous `/_atelier` ([`rag3weaver::atelier`]) :
/// son chat prend le modèle déclaré par `models.llm` (binaire bâti avec la
/// feature `openai-llm`) ; sans modèle, la page dit pourquoi le chat est éteint.
///
/// `POST /arret` ferme l'écoute ; la base est alors fermée proprement ici.
/// Le modèle du chat de l'atelier : `models.llm` du manifeste, ou pourquoi
/// il n'y en a pas.
fn modele_du_chat(
    prepared: &PreparedBackend,
) -> Result<std::sync::Arc<dyn rag3weaver::llm::Llm>, String> {
    let Some(source) = prepared
        .manifest
        .models
        .get(&rag3weaver::model_source::Capability::Llm)
    else {
        return Err("le manifeste ne déclare pas de modèle de langage (`models.llm`, \
                    provider « compatible ») — déclarez-en un pour allumer le chat"
            .into());
    };
    #[cfg(feature = "openai-llm")]
    {
        rag3weaver::model_source::connect_llm(source).map(|(llm, _)| llm)
    }
    #[cfg(not(feature = "openai-llm"))]
    {
        let _ = source;
        Err("ce binaire est bâti sans la feature `openai-llm` : rebâtir avec elle pour \
             allumer le chat"
            .into())
    }
}

/// **Le démon de la forme C** (marche 1) : plusieurs backends, des sessions,
/// des clients minces sur la boucle locale ([`rag3weaver::daemon_host`]).
///
/// ```text
/// rag3weaver-backend daemon [--address 127.0.0.1:7970] [--threads 8]
/// ```
///
/// `POST /arret` ferme l'écoute, puis chaque backend proprement.
/// **Ranger une bibliothèque** : `libs add <backend.json> <paquet déballé>`.
/// La seule écriture du magasin `.libs/` ; rien ne télécharge en silence (un
/// paquet npm se déballe d'abord : `npm pack react@19.2.0 && tar xzf …`).
///
/// `libs prune <backend.json> [spécifier…]` réduit le magasin à ce que le graphe
/// de modules atteint depuis les spécifiers donnés (sinon chaque composant du
/// backend), plus les licences, et dit la taille avant et après.
fn ranger_une_lib(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend libs add <backend.json> <dossier du paquet déballé>\n       rag3weaver-backend libs prune <backend.json> [spécifier…]";
    match args {
        [verbe, manifeste, paquet] if verbe == "add" => {
            let dossier = Path::new(manifeste).parent().ok_or("le manifeste n'a pas de dossier")?;
            println!("{}", rag3weaver::components::add_lib(dossier, Path::new(paquet))?);
            Ok(())
        }
        [verbe, manifeste, entrees @ ..] if verbe == "prune" => {
            let dossier = Path::new(manifeste).parent().ok_or("le manifeste n'a pas de dossier")?;
            let libs = rag3weaver::components::Components::load(dossier).map_err(|e| e.join(" ; "))?;
            let entrees: Vec<&str> = entrees.iter().map(String::as_str).collect();
            let r = libs.prune_store(dossier, &entrees)?;
            let mo = |o: u64| o as f64 / 1_048_576.0;
            println!(
                "magasin réduit : {} fichiers ({:.2} Mio) → {} fichiers ({:.2} Mio), {} objet(s) effacé(s)",
                r.files_before, mo(r.bytes_before), r.files_after, mo(r.bytes_after), r.objects_removed
            );
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// **The spending ledger, for a script** (22 November 2026): a script that calls a paid model itself (the bench's
/// measures) writes to the same ledger as the host, by the same form.
/// - `usage check --slug S --provider P [--output N] [--input N]`: exit 0 if a call of that bound passes the monthly
///   cap, 1 with the refusal otherwise. To ask before a paid call.
/// - `usage record --slug S --provider P --input N --output N [--cache-write N] [--cache-read N] [--agent A]
///   [--run R] [--batch]`: a call made, at the tokens the provider reported (`usage`), never an estimate.
/// - `usage report [YYYY-MM]`: the month's report, as JSON.
/// `--provider` is the address that served (`vertex`, `anthropic`, `http://127.0.0.1:8096/v1`): a private address is
/// free when `prices.json` says so.
fn usage_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend usage check|record --slug S --provider P [--input N] [--output N] [--cache-write N] [--cache-read N] [--agent A] [--run R] [--batch]\n       rag3weaver-backend usage report [YYYY-MM]";
    use rag3weaver::usage_ledger::{is_private_address, user_ledger, utc_day, Caller, Tokens};
    let Some((verbe, reste)) = args.split_first() else { return Err(USAGE.into()) };
    // **Every machine's ledger, summed by day and by model** (29 Nov 2026): `usage totals [YYYY-MM] [--ledger
    // <machine>=<usage dir>]…`, this machine's own ledger when none is named; one price table, the user's.
    if verbe == "totals" {
        let today = utc_day(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0));
        let mut month = today[..7].to_string();
        let mut ledgers: Vec<(String, std::path::PathBuf)> = Vec::new();
        let mut i = 0;
        while i < reste.len() {
            match reste[i].as_str() {
                "--ledger" if i + 1 < reste.len() => {
                    let (machine, dir) = reste[i + 1].split_once('=').ok_or("--ledger <machine>=<usage dir>")?;
                    ledgers.push((machine.to_string(), std::path::PathBuf::from(dir)));
                    i += 1;
                }
                m if m.len() == 7 && m.as_bytes()[4] == b'-' => month = m.to_string(),
                o => return Err(format!("{o}: unknown\nusage: rag3weaver-backend usage totals [YYYY-MM] [--ledger <machine>=<usage dir>]…")),
            }
            i += 1;
        }
        if ledgers.is_empty() {
            ledgers.push(("here".into(), user_ledger().dir.clone()));
        }
        let t = rag3weaver::usage_ledger::totals_across(&ledgers, &user_ledger().prices_path, &month)?;
        println!("{}", serde_json::to_string_pretty(&t).unwrap_or_default());
        return Ok(());
    }
    if verbe == "report" {
        let today = utc_day(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0));
        let month = reste.first().cloned().unwrap_or_else(|| today[..7].to_string());
        println!("{}", serde_json::to_string_pretty(&user_ledger().report(&month, &today)).unwrap_or_default());
        return Ok(());
    }
    let mut opts: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    let mut batch = false;
    let mut i = 0;
    while i < reste.len() {
        match reste[i].as_str() {
            "--batch" => batch = true,
            o if o.starts_with("--") && i + 1 < reste.len() => {
                opts.insert(o.trim_start_matches("--").to_string(), reste[i + 1].clone());
                i += 1;
            }
            o => return Err(format!("{o}: unknown or without its value\n{USAGE}")),
        }
        i += 1;
    }
    let n = |k: &str| -> Result<u64, String> { opts.get(k).map(|v| v.parse::<u64>().map_err(|e| format!("--{k} {v}: {e}"))).unwrap_or(Ok(0)) };
    let slug = opts.get("slug").ok_or(USAGE)?.clone();
    let provider = opts.get("provider").ok_or(USAGE)?.clone();
    let tokens = Tokens { input: n("input")?, cache_write: n("cache-write")?, cache_read: n("cache-read")?, output: n("output")? };
    let caller = Caller {
        agent: opts.get("agent").cloned().unwrap_or_else(|| "script".into()),
        run: opts.get("run").cloned().unwrap_or_default(),
        ..Default::default()
    };
    let private = is_private_address(&provider);
    match verbe.as_str() {
        "check" => match user_ledger().check(&slug, private, tokens, &caller, batch) {
            Ok(free) => {
                println!("passes{}", if free { " (free)" } else { "" });
                Ok(())
            }
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        },
        "record" => {
            if let Some(w) = user_ledger().record(&slug, &provider, private, tokens, &caller, batch)? {
                eprintln!("{w}");
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// **Les gabarits livrés d'un manifeste** (`rag3weaver::builtin_templates`) :
/// `templates drift <backend.json>` dit les copies locales qui diffèrent du
/// gabarit livré du même nom ; `templates link <backend.json>` remplace par
/// `builtin:<nom>` les chemins dont la copie est identique au livré (le
/// manifeste d'avant gardé en `<backend.json>.avant-link`), et ne garde en copie
/// que ce qui a été modifié.
fn gabarits_livres(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend templates drift|link <backend.json>";
    let [verbe, manifeste] = args else { return Err(USAGE.into()) };
    let chemin = Path::new(manifeste);
    let dossier = chemin.parent().ok_or("le manifeste n'a pas de dossier")?;
    let brut = std::fs::read(chemin).map_err(|e| format!("{manifeste} : {e}"))?;
    let mut v: serde_json::Value = serde_json::from_slice(&brut).map_err(|e| format!("{manifeste} : {e}"))?;
    match verbe.as_str() {
        "drift" => {
            let copies = rag3weaver::builtin_templates::local_copies(dossier, &v);
            for (valeur, _, nom, pareil) in &copies {
                println!("{} {valeur} ({nom})", if *pareil { "identique" } else { "DIFFÈRE  " });
            }
            let n = copies.iter().filter(|c| !c.3).count();
            println!("{n} copie(s) locale(s) différente(s) du livré sur {} gabarit(s) désigné(s) par un chemin", copies.len());
        }
        "link" => {
            let (reliees, gardees) = rag3weaver::builtin_templates::link(dossier, &mut v);
            for (de, vers) in &reliees {
                println!("relié   {de} → {vers}");
            }
            for d in &gardees {
                println!("gardé   {} (diffère de {})", d.path, d.builtin);
            }
            if !reliees.is_empty() {
                let garde = format!("{manifeste}.avant-link");
                std::fs::write(&garde, &brut).map_err(|e| format!("{garde} : {e}"))?;
                let texte = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())? + "\n";
                std::fs::write(chemin, texte).map_err(|e| format!("{manifeste} : {e}"))?;
                // Le manifeste relié doit se charger : sinon, l'ancien revient.
                if let Err(e) = rag3weaver::backend::PreparedBackend::load(chemin) {
                    std::fs::write(chemin, &brut).map_err(|e| format!("{manifeste} : {e}"))?;
                    return Err(format!("le manifeste relié ne se charge pas ({e}) : l'ancien est remis"));
                }
                println!("{} chemin(s) relié(s) ; l'ancien manifeste : {garde}", reliees.len());
            } else {
                println!("rien à relier");
            }
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

/// **L'URL d'entrée de l'IDE** : celle de l'hôte qui tourne, avec son jeton
/// local, que l'entrée pose en cookie (page 05 §2). À ouvrir dans le
/// navigateur ; les fenêtres suivantes n'ont plus besoin du jeton.
/// **The desktop entry** (`$XDG_DATA_HOME/applications/rag3weaver.desktop`, else `~/.local/share/applications/`):
/// one click opens the IDE already titled.
fn poser_le_lanceur() -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| format!("le chemin du binaire : {e}"))?;
    let dossier = std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| std::path::PathBuf::from(h).join(".local/share")))
        .ok_or("ni XDG_DATA_HOME ni HOME : où poser le lanceur ?")?
        .join("applications");
    std::fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    let chemin = dossier.join("rag3weaver.desktop");
    std::fs::write(&chemin, rag3weaver::daemon_lifecycle::desktop_entry(&exe)).map_err(|e| format!("{} : {e}", chemin.display()))?;
    println!("lanceur posé : {}", chemin.display());
    Ok(())
}

fn entrer_dans_l_ide(ouvrir: bool) -> Result<(), String> {
    let hote = rag3weaver::daemon_lifecycle::read()
        .ok_or("aucun hôte ne tourne (daemon.json absent) : lancer `rag3weaver-backend daemon`, ou ouvrir un client MCP qui le lance")?;
    // A one-use code, asked with the user's token: the URL never carries a lasting secret.
    let utilisateur = rag3weaver::daemon_lifecycle::user_token()?;
    let reponse = ureq::post(format!("http://{}/ide/entry-code", hote.address))
        .header("Authorization", format!("Bearer {}", hote.token))
        .header("X-Rag3weaver-User", utilisateur)
        .send_empty()
        .map_err(|e| format!("le code d'entrée de l'IDE : {e}"))?;
    let texte = reponse.into_body().read_to_string().map_err(|e| format!("le code d'entrée de l'IDE : {e}"))?;
    let v: serde_json::Value = serde_json::from_str(&texte).map_err(|e| format!("le code d'entrée de l'IDE : {e}"))?;
    let code = v["code"].as_str().ok_or_else(|| format!("le code d'entrée de l'IDE : {v}"))?;
    let url = format!("http://{}/ide/entrer?code={code}", hote.address);
    if ouvrir {
        // The browser opens already titled; the title then lasts in it (a durable cookie).
        std::process::Command::new("xdg-open").arg(&url).spawn().map_err(|e| format!("ouvrir le navigateur (xdg-open) : {e} ; l'adresse : {url}"))?;
        return Ok(());
    }
    println!("{url}");
    eprintln!("(valable {} s, une seule fois)", v["expires_in_s"]);
    Ok(())
}

fn servir_le_demon(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend daemon [--address 127.0.0.1:7970] [--threads 8]";
    // L'heure en tête de chaque ligne du journal de l'hôte, la lib du moteur
    // comprise (ticket « ni heure ni auteur ») : avant toute ligne.
    if let Err(e) = rag3weaver::host_log::install_timestamps() {
        eprintln!("[démon] journal sans heure : {e}");
    }
    // L'hôte se dit hôte dans la marque des bases qu'il ouvre : un client
    // s'attache à lui, il ne le prend pas pour un écrivain autonome.
    rag3weaver::marque_d_ecrivain::declare_role(rag3weaver::marque_d_ecrivain::ROLE_HOTE);
    // L'adresse par défaut : `RAG3WEAVER_DAEMON_ADDRESS`, sinon 127.0.0.1:7970
    // (c'est ainsi qu'un client lance l'hôte) ; `--address` la donne à la main.
    let mut adresse = rag3weaver::daemon_lifecycle::launch_address();
    let mut explicite = false;
    let mut fils = 8usize;
    let mut i = 0;
    while i < args.len() {
        let valeur = args.get(i + 1).cloned().ok_or_else(|| format!("{} attend une valeur\n{USAGE}", args[i]))?;
        match args[i].as_str() {
            "--address" => {
                adresse = valeur;
                explicite = true;
            }
            "--threads" => fils = valeur.parse().map_err(|_| format!("--threads attend un nombre\n{USAGE}"))?,
            autre => return Err(format!("option inconnue : {autre}\n{USAGE}")),
        }
        i += 2;
    }
    if !rag3weaver::daemon::est_local(&adresse) {
        return Err(format!("le démon n'écoute que sur la boucle locale : {adresse}"));
    }
    use rag3weaver::daemon_lifecycle as cycle;
    // **Un démon** : un hôte vivant qui répond déjà refuse ce démarrage, en
    // le nommant — deux hôtes pourraient ouvrir les mêmes bases. Seul un
    // `--address` explicite (un hôte à la main, pour un témoin) passe outre,
    // en le disant, et sans toucher au fichier de l'autre.
    let autre = cycle::read().filter(|f| f.pid != std::process::id() && cycle::answers(f));
    if let (Some(autre), false) = (&autre, explicite) {
        return Err(format!(
            "un hôte répond déjà à {} (pid {}, {}) : un seul démon. L'arrêter : kill -TERM {} ; ou \
             --address pour un second hôte à la main, qui n'écrira pas {}",
            autre.address,
            autre.pid,
            autre.build,
            autre.pid,
            cycle::file_path().display()
        ));
    }
    // **Le port d'abord, `daemon.json` ensuite** (marche 4, page C §5) : le
    // fichier dit l'adresse réellement servie, un port 0 résolu.
    // **La socket de l'unité systemd, si elle nous est passée** (18 octobre 2026) :
    // `rag3weaver-daemon.socket` écoute, et le service hérite du fd 3. Sinon, le
    // port se prend ici.
    let ecoute = match ecoute_de_systemd() {
        Some(ecoute) => {
            eprintln!("[démon] la socket de systemd (LISTEN_FDS), pas de bind");
            ecoute
        }
        None => std::net::TcpListener::bind(&adresse).map_err(|e| format!("{adresse} : {e}"))?,
    };
    let servie = ecoute.local_addr().map_err(|e| e.to_string())?.to_string();
    let server = tiny_http::Server::from_listener(ecoute, None).map_err(|e| format!("{servie} : {e}"))?;
    // Le jeton, stable d'un démarrage à l'autre (daemon.token) : l'IDE garde son
    // entrée quand l'hôte se rendort et se réveille.
    let jeton = cycle::stable_token()?;
    let pid = std::process::id();
    // Les délais des clients (`reponse_s`, `sonde_s`) : réglés à la main dans daemon.json, gardés
    // d'un démarrage à l'autre.
    let regles = cycle::read();
    let fiche = cycle::DaemonFile {
        reponse_s: regles.as_ref().and_then(|f| f.reponse_s),
        sonde_s: regles.as_ref().and_then(|f| f.sonde_s),
        address: servie.clone(),
        pid,
        token: jeton.clone(),
        build: cycle::build_id(),
        started_at: std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis() as u64)
            .unwrap_or(0),
    };
    if let Some(autre) = &autre {
        eprintln!(
            "[démon] un autre hôte répond déjà ({}, pid {}) : hôte à la main par --address, {} n'est \
             pas réécrit, les clients continueront d'aller à lui",
            autre.address,
            autre.pid,
            cycle::file_path().display()
        );
    } else {
        cycle::write(&fiche)?;
    }
    eprintln!(
        "[démon] {} — http://{servie}/ ; POST /session, puis /open, /describe, /call ; POST /arret pour \
         arrêter ; {} (jeton local exigé)",
        rag3weaver::daemon_host::SERVICE,
        cycle::file_path().display()
    );
    // **SIGTERM vaut `POST /arret`** : la même poignée d'arrêt, les bases
    // fermées proprement, puis `daemon.json` retiré.
    // L'arrêt après inactivité (RAG3WEAVER_DAEMON_IDLE_MIN, 30 min par défaut, 0 :
    // jamais) : sous l'unité à socket, l'appel suivant le relance.
    let inactivite = rag3weaver::daemon_host::idle_from_env();
    if let Some(d) = inactivite {
        eprintln!("[démon] s'arrête seul après {} min sans appel ni travail en cours", d.as_secs() / 60);
    }
    // **The public entry** (2 December 2026): only when its table is named; refused at start if the table is wrong,
    // rather than a public door half open.
    let public = match std::env::var_os(rag3weaver::public_entry::TABLE_ENV) {
        Some(chemin) => {
            let entree = rag3weaver::public_entry::PublicEntry::load(std::path::Path::new(&chemin))?;
            eprintln!(
                "[démon] entrée publique : /public/… sans jeton, {} requêtes par minute et par adresse, origines {:?} ({})",
                entree.table().rate_per_minute,
                entree.table().cors_origins,
                std::path::Path::new(&chemin).display()
            );
            Some(std::sync::Arc::new(entree))
        }
        None => None,
    };
    let serveur = rag3weaver::daemon_host::DaemonServer::new(server, fils).with_idle(inactivite).with_public(public);
    let arret = serveur.stopper();
    std::thread::spawn(move || {
        let Ok(rt) = tokio::runtime::Builder::new_current_thread().enable_all().build() else { return };
        rt.block_on(async {
            #[cfg(unix)]
            {
                use tokio::signal::unix::{signal, SignalKind};
                let Ok(mut terme) = signal(SignalKind::terminate()) else { return };
                if terme.recv().await.is_some() {
                    eprintln!("[démon] SIGTERM : arrêt propre, comme POST /arret");
                    arret.stop();
                }
            }
            // Sous Windows (lot C, 12 octobre 2026) : Ctrl-C, Ctrl-Break et la
            // fermeture de la console valent l'arrêt propre. Un hôte lancé par
            // un client est détaché (sans console) : il s'arrête par
            // `POST /arret` et le jeton, comme d'ici. À la fermeture de la
            // console, Windows ne laisse que quelques secondes après ce
            // gestionnaire : un arrêt propre plus long est coupé, et le rejeu
            // du journal du moteur fait le reste à l'ouverture suivante (seul
            // l'hôte lancé à la main, dans une console, est concerné).
            #[cfg(windows)]
            {
                use tokio::signal::windows::{ctrl_break, ctrl_c, ctrl_close};
                let (Ok(mut c), Ok(mut b), Ok(mut f)) = (ctrl_c(), ctrl_break(), ctrl_close()) else { return };
                tokio::select! {
                    _ = c.recv() => {}
                    _ = b.recv() => {}
                    _ = f.recv() => {}
                }
                eprintln!("[démon] Ctrl-C, Ctrl-Break ou fermeture : arrêt propre, comme POST /arret");
                arret.stop();
            }
        });
    });
    // Les tâches de l'agent et les sessions de chat survivent à l'hôte : relues.
    // **A guest host** (the night of 20 Nov 2026): started by hand in the root of a live host, it
    // rereads none of its tasks or chats, and resumes none of its teammates.
    let hote = rag3weaver::daemon_host::DaemonHost::new();
    // The title of a human (21 Nov 2026): made once, under the data folder that the sandbox masks.
    let hote = match rag3weaver::daemon_lifecycle::user_token() {
        Ok(t) => hote.with_user_token(t),
        Err(e) => {
            eprintln!("[démon] pas de jeton d'utilisateur ({e}) : aucune ligne ne sera dite humaine");
            hote
        }
    };
    let hote = match &autre {
        Some(a) => {
            eprintln!(
                "[démon] hôte invité de {} (pid {}) : ses tâches, ses chats et ses équipiers ne sont ni relus ni repris ici",
                a.address, a.pid
            );
            hote.en_invite(format!("{} (pid {})", a.address, a.pid))
        }
        None => hote.avec_les_taches_relues().with_chats_reread(),
    };
    serveur.serve(std::sync::Arc::new(hote), Some(jeton));
    let retire = cycle::remove_if_mine(pid);
    eprintln!(
        "[démon] arrêté ; {} {}",
        cycle::file_path().display(),
        if retire { "retiré" } else { "laissé : ce n'est pas celui de cet hôte" }
    );
    rag3weaver::host_log::stop_timestamps();
    Ok(())
}

/// **L'écoute passée par systemd** (activation par socket) : `LISTEN_PID` est ce
/// processus et `LISTEN_FDS` vaut au moins 1, alors le fd 3 est la socket de
/// `rag3weaver-daemon.socket`. Elle est dupliquée (std ouvre le double en
/// close-on-exec) et l'original fermé : une commande lancée par l'hôte n'en hérite
/// pas. Hors Unix, ou sans ces variables : `None`, l'hôte prend son port.
fn ecoute_de_systemd() -> Option<std::net::TcpListener> {
    #[cfg(unix)]
    {
        let pid: u32 = std::env::var("LISTEN_PID").ok()?.trim().parse().ok()?;
        let n: u32 = std::env::var("LISTEN_FDS").ok()?.trim().parse().ok()?;
        if pid != std::process::id() || n < 1 {
            return None;
        }
        // SAFETY : systemd passe le fd 3, ouvert et à ce seul processus (LISTEN_PID).
        let herite = unsafe { <std::net::TcpListener as std::os::fd::FromRawFd>::from_raw_fd(3) };
        let double = herite.try_clone().ok()?;
        drop(herite);
        Some(double)
    }
    #[cfg(not(unix))]
    {
        None
    }
}

fn servir_http(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend serve --manifest <backend.json> \
                         [--address 127.0.0.1:7777] [--threads 4] [--atelier]";
    let mut manifeste: Option<String> = None;
    let mut adresse = "127.0.0.1:7777".to_string();
    let mut fils = 4usize;
    let mut atelier = false;
    let mut i = 0;
    while i < args.len() {
        if args[i] == "--atelier" {
            atelier = true;
            i += 1;
            continue;
        }
        let valeur = args
            .get(i + 1)
            .cloned()
            .ok_or_else(|| format!("{} attend une valeur\n{USAGE}", args[i]))?;
        match args[i].as_str() {
            "--manifest" => manifeste = Some(valeur),
            "--address" => adresse = valeur,
            "--threads" => {
                fils = valeur
                    .parse()
                    .map_err(|_| format!("--threads attend un nombre\n{USAGE}"))?
            }
            autre => return Err(format!("option inconnue : {autre}\n{USAGE}")),
        }
        i += 2;
    }
    let manifeste = manifeste.ok_or_else(|| format!("--manifest est obligatoire\n{USAGE}"))?;
    let prepared = PreparedBackend::load(Path::new(&manifeste))?;
    let nom = prepared.manifest.name.clone();
    let backend = std::sync::Arc::new(prepared.open_on_disk()?);
    let modele = modele_du_chat(&backend.prepared());
    let atelier = if atelier {
        let page = rag3weaver::atelier::Atelier::new(backend.clone(), modele)?;
        let montre = page.watch(std::time::Duration::from_millis(500));
        eprintln!("[serve] atelier : http://{adresse}/_atelier");
        Some((page, montre))
    } else {
        None
    };
    eprintln!("[serve] {nom} — http://{adresse}/ ; POST /arret pour arrêter");
    rag3weaver::serve::serve(
        backend.clone(),
        &adresse,
        fils,
        atelier.as_ref().map(|(page, _)| page.clone()),
    )?;
    if let Some((page, montre)) = atelier {
        page.stop();
        let _ = montre.join();
    }
    let mut backend = std::sync::Arc::try_unwrap(backend)
        .map_err(|_| "un fil tient encore le backend après l'arrêt".to_string())?;
    backend.shutdown()
}

/// **`code-tree`** : poser ou retirer un arbre de code indexé (voir
/// `rag3weaver::code_tree`).
/// **`rag3weaver-backend open [folder] [--daemon <adresse>]`** (Lucie, 21 November 2026): opens a folder — the
/// current one by default — as the IDE does, by the host: created or found, attached, what is needed posed first.
fn open_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend open [folder] [--daemon <adresse>]";
    let (mut hote, mut dossier, mut i) = (None, None, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--daemon" => {
                hote = Some(args.get(i + 1).cloned().ok_or(USAGE)?);
                i += 2;
            }
            x if dossier.is_none() && !x.starts_with("--") => {
                dossier = Some(std::path::PathBuf::from(x));
                i += 1;
            }
            _ => return Err(USAGE.into()),
        }
    }
    let dossier = match dossier {
        Some(d) => d,
        None => std::env::current_dir().map_err(|e| format!("le dossier courant : {e}"))?,
    };
    let endpoint = match hote {
        Some(a) => rag3weaver::daemon_client::Endpoint::forced(&a),
        None => rag3weaver::daemon_lifecycle::read()
            .map(rag3weaver::daemon_client::Endpoint::from)
            .unwrap_or_else(|| rag3weaver::daemon_client::Endpoint::forced(rag3weaver::daemon_lifecycle::DEFAULT_ADDRESS)),
    };
    let r = rag3weaver::code_tree::open_folder(&endpoint, &dossier)?;
    println!("{}", rag3weaver::code_tree::describe_opening(&r));
    Ok(())
}

/// **`rag3weaver-backend atelier [--daemon <adresse>] [--sans-hote]`** : pose l'atelier
/// chez l'utilisatrice (`<config>/atelier/templates`, copié du gabarit livré, sa base
/// sous `<data>/atelier.rag3db`) s'il n'y est pas, puis le fait ouvrir par l'hôte, qui lui
/// donne ses outils de worktrees. Rend le chemin du manifeste.
fn atelier_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend open [folder] [--daemon <adresse>]";
    let (mut hote, mut sans_hote, mut i) = (None, false, 0);
    while i < args.len() {
        match args[i].as_str() {
            "--daemon" => {
                hote = Some(args.get(i + 1).cloned().ok_or(USAGE)?);
                i += 2;
            }
            "--sans-hote" => {
                sans_hote = true;
                i += 1;
            }
            _ => return Err(USAGE.into()),
        }
    }
    let roots = rag3weaver::code_tree::Roots::of_user()?;
    let ici = std::env::current_dir().map_err(|e| format!("le dossier courant : {e}"))?;
    let home = std::env::var_os("HOME").map(std::path::PathBuf::from);
    let (manifeste, posee, racine) = rag3weaver::code_tree::poser_l_atelier(&roots, &ici, home.as_deref())?;
    if posee {
        if let Some(racine) = racine {
            println!("racine : {}", racine.display());
        }
        println!("posé : {}", manifeste.display());
    } else {
        println!("déjà posé : {}", manifeste.display());
        // Sans hôte pour l'ouvrir, la remise au gabarit du binaire se fait ici.
        println!("{}", rag3weaver::builtin_templates::suivi_d_une_pose(&manifeste, sans_hote)?);
        // La racine d'un atelier posé reste la sienne (celle de Lucie : son dossier).
        let racine = std::fs::read_to_string(&manifeste).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).and_then(|m| m["workspace"]["root"].as_str().map(str::to_string));
        if let Some(r) = racine {
            println!("racine {r} gardée ; pour la changer : éditer workspace.root de {}, ou retirer ce manifeste et relancer `ouvrir` depuis le dossier voulu", manifeste.display());
        }
    }
    if !sans_hote {
        let adresse = hote.unwrap_or_else(|| rag3weaver::daemon_lifecycle::read().map(|f| f.address).unwrap_or_else(|| rag3weaver::daemon_lifecycle::DEFAULT_ADDRESS.to_string()));
        rag3weaver::code_tree::register(&adresse, &manifeste)?;
        println!("ouvert par l'hôte {adresse} : les dépôts s'y attachent (attach_worktree, list_worktrees)");
    }
    Ok(())
}

/// **`rag3weaver-backend check-manifests [<manifeste>…]`** (8 novembre 2026, la règle
/// d'un repli d'hôte) : lit chaque manifeste par ce binaire, sans ouvrir de base, et dit
/// ceux qu'il refuserait. Sans argument, les manifestes des arbres inscrits
/// (`<config>/*/templates/backends/code/*.json` qui déclarent `database` et `tools`).
/// Code 1 si l'un est refusé : avant de rendre un hôte à un binaire d'avant, le jouer
/// avec ce binaire-là dit quels arbres ne s'ouvriront plus.
fn check_manifests(args: &[String]) -> Result<(), String> {
    let mut chemins: Vec<std::path::PathBuf> = args.iter().map(std::path::PathBuf::from).collect();
    if chemins.is_empty() {
        chemins = rag3weaver::code_tree::Roots::of_user()?.registered_manifests();
    }
    let mut refuses = 0;
    for p in &chemins {
        match rag3weaver::backend::PreparedBackend::load(p) {
            Ok(_) => println!("ok       {}", p.display()),
            Err(e) => {
                refuses += 1;
                println!("REFUSÉ   {} : {e}", p.display());
            }
        }
    }
    println!("{} manifeste(s) lu(s) par le commit {}, {refuses} refusé(s)", chemins.len(), option_env!("RAG3WEAVER_GIT_HASH").unwrap_or("?"));
    if refuses > 0 {
        return Err(format!("{refuses} manifeste(s) ne s'ouvriraient pas avec ce binaire"));
    }
    Ok(())
}

/// `rag3weaver-backend taches purge [<dépôt>]` : vide les targets partagés des
/// tâches (`taches-<dépôt>` sous RAG3WEAVER_TARGETS_DIR, défaut
/// ~/.cache/rag3weaver-build), chacun sous son verrou.
fn taches_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend taches purge [<dépôt>]";
    match args.split_first() {
        Some((action, reste)) if action == "purge" && reste.len() <= 1 => {
            let lignes = rag3weaver::commande::purger_les_cibles(reste.first().map(String::as_str));
            if lignes.is_empty() {
                println!("aucun target partagé sous {}", rag3weaver::commande::dossier_des_cibles().display());
            }
            for l in lignes {
                println!("{l}");
            }
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

fn code_tree(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend code-tree add <arbre> [--from code-lourd] [--as <nom>] [--daemon <adresse>] [--sans-hote] [--keep-copies]\n       \
                         rag3weaver-backend code-tree remove <nom | arbre> [--daemon <adresse>] [--sans-hote] [--close-tasks]";
    use rag3weaver::code_tree::{add_files_with, add_with_host, name_of_tree, remove_files, retirer, FromAroundCopy, Roots};
    let (action, reste) = args.split_first().ok_or(USAGE)?;
    let mut cible = None;
    let mut from = "code-lourd".to_string();
    let mut nom = None;
    let mut hote = None;
    let mut sans_hote = false;
    // Garder telles quelles les copies de gabarits de `--from` qui diffèrent du livré (sinon : le livré, la copie
    // sauvée à côté).
    let mut keep_copies = false;
    // `remove` : rejeter d'abord les tâches ouvertes du dépôt, au lieu de refuser en les nommant.
    let mut close_tasks = false;
    let mut i = 0;
    while i < reste.len() {
        let valeur = |i: usize| reste.get(i + 1).cloned().ok_or_else(|| format!("{} demande une valeur\n{USAGE}", reste[i]));
        match reste[i].as_str() {
            "--from" => { from = valeur(i)?; i += 2; }
            "--as" => { nom = Some(valeur(i)?); i += 2; }
            "--daemon" => { hote = Some(valeur(i)?); i += 2; }
            "--sans-hote" => { sans_hote = true; i += 1; }
            "--keep-copies" => { keep_copies = true; i += 1; }
            "--close-tasks" => { close_tasks = true; i += 1; }
            x if cible.is_none() && !x.starts_with("--") => { cible = Some(x.to_string()); i += 1; }
            x => return Err(format!("argument inconnu « {x} »\n{USAGE}")),
        }
    }
    let cible = cible.ok_or(USAGE)?;
    let roots = Roots::of_user()?;
    let adresse = || hote.clone().unwrap_or_else(|| rag3weaver::daemon_lifecycle::read().map(|f| f.address).unwrap_or_else(|| rag3weaver::daemon_lifecycle::DEFAULT_ADDRESS.to_string()));
    match action.as_str() {
        "add" => {
            let (a, autour) = if sans_hote {
                (add_files_with(&roots, Path::new(&cible), &from, nom.as_deref(), keep_copies)?, FromAroundCopy::NoHost)
            } else {
                add_with_host(&roots, Path::new(&cible), &from, nom.as_deref(), &adresse(), keep_copies)?
            };
            println!("{} : manifeste {}", a.name, a.manifest.display());
            // One name for a repository, everywhere (21 November 2026): both forms are accepted.
            if let Some(court) = Path::new(&cible).canonicalize().ok().as_deref().and_then(std::path::Path::file_name).map(|n| n.to_string_lossy().to_string()) {
                println!("les outils, le terminal et l'IDE l'acceptent sous « {court} » ou « {} »", a.name);
            }
            // Les copies de `--from` qui différaient du livré : le livré est servi, la copie gardée à côté.
            if !a.copies_replaced.is_empty() {
                println!(
                    "{} gabarit(s) de {from} différaient du livré : remplacés par le livré (builtin:), copies gardées à côté \
                     (--keep-copies pour les garder telles quelles) :",
                    a.copies_replaced.len()
                );
                for (_, livre, sauvee) in &a.copies_replaced {
                    println!("  {livre} — copie gardée sous {}", sauvee.display());
                }
            }
            println!("base {} — {} fichier(s) de {from}, {}", a.database.display(), a.copied.len(), if a.reflink { "par reflink" } else { "copie pleine (pas de reflink ici)" });
            match autour {
                FromAroundCopy::NoHost => println!("aucun hôte ne répond : la base de {from} n'est ouverte par personne, copiée telle quelle"),
                FromAroundCopy::NotOpen => println!("{from} n'était pas ouvert dans l'hôte ; {} enregistré à l'hôte {}", a.name, adresse()),
                FromAroundCopy::ClosedAndReopened => println!("{from} fermé le temps de la copie puis rouvert (quelques secondes) ; {} enregistré à l'hôte {}", a.name, adresse()),
            }
            Ok(())
        }
        "remove" => {
            // Un nom de backend, ou le chemin de l'arbre.
            let nom = if roots.source_manifest(&cible).is_ok() { cible.clone() } else { name_of_tree(Path::new(&cible))? };
            // Fermer d'abord (le manifeste doit exister pour être canonisé),
            // déplacer ensuite.
            if !sans_hote {
                let r = retirer(&adresse(), &roots.source_manifest(&nom).unwrap_or_else(|_| roots.manifest(&nom)), close_tasks)?;
                if let Some(t) = r["closed_tasks"].as_array().filter(|t| !t.is_empty()) {
                    println!("{nom} : tâches rejetées d'abord : {}", t.iter().filter_map(|n| n.as_str()).collect::<Vec<_>>().join(", "));
                }
                println!("{nom} : retiré de l'hôte {}", adresse());
            }
            let r = remove_files(&roots, &nom)?;
            println!("{nom} : manifeste et base mis de côté sous {}", r.aside.display());
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// **`files`** : le dossier des fiches face à la base, hors de l'hôte (la base
/// ne doit être ouverte par personne). `verify` reconstruit une base jetable
/// depuis une copie du dossier et la compare, ligne à ligne et champ à champ,
/// à la base vivante (sortie 1 si elles diffèrent) ; `rebuild` reconstruit la
/// base depuis le dossier — refusé si la base n'est ni vide ni perdue.
fn fichiers_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend files verify <backend.json>\n       \
                         rag3weaver-backend files rebuild <backend.json>";
    let [action, chemin] = args else { return Err(USAGE.into()) };
    let prepared = PreparedBackend::load(Path::new(chemin))?;
    let mut backend = prepared.open_on_disk()?;
    let rendu = match action.as_str() {
        "verify" => backend.verify_files(),
        "rebuild" => backend.rebuild_from_files(),
        _ => Err(USAGE.into()),
    };
    let fin = backend.shutdown();
    let rendu = rendu?;
    println!("{}", serde_json::to_string_pretty(&rendu).map_err(|e| e.to_string())?);
    fin?;
    if action == "verify" && rendu["ok"] != json!(true) {
        std::process::exit(1);
    }
    Ok(())
}

fn run() -> Result<(), String> {
    // La sous-commande se reconnaît au premier mot ; la forme positionnelle
    // d'avant (`rag3weaver-backend backend.json [--describe]`) reste intacte.
    let tous: Vec<String> = std::env::args().skip(1).collect();
    if tous.first().map(String::as_str) == Some("migration") {
        return inspecter_migration(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("mcp") {
        return servir_mcp(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("serve") {
        return servir_http(&tous[1..]);
    }
    #[cfg(all(feature = "daemon", feature = "rag3db-native"))]
    if tous.first().map(String::as_str) == Some("trace") {
        // **What the model returned, call by call** (23 Nov 2026): one JSON line per model call of a conversation.
        let Some(conversation) = tous.get(1) else {
            return Err("trace : la conversation manque (rag3weaver-backend trace <conversation>, le nom du dossier sous runs/)".into());
        };
        let racine = rag3weaver::daemon_host::journal_des_runs::racine_par_defaut();
        let appels = rag3weaver::daemon_host::journal_des_runs::model_calls(&racine, conversation);
        if appels.is_empty() {
            return Err(format!("trace : aucun appel au modèle sous {}", racine.join(conversation).display()).into());
        }
        for a in appels {
            println!("{a}");
        }
        return Ok(());
    }
    if tous.first().map(String::as_str) == Some("daemon") {
        // The commands of its tasks find what the user's terminal finds (23 Nov 2026), set before any thread.
        rag3weaver::login_path::adopt_the_login_path();
        return servir_le_demon(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("daemon-nouveau-jeton") {
        let _ = rag3weaver::daemon_lifecycle::renew_token()?;
        eprintln!(
            "un jeton neuf est rangé dans {} : un hôte en service garde l'ancien jusqu'à son \
             redémarrage ; l'IDE se rouvre ensuite par `rag3weaver-backend ide`",
            rag3weaver::daemon_lifecycle::file_path().with_file_name("daemon.token").display()
        );
        return Ok(());
    }
    if tous.first().map(String::as_str) == Some("libs") {
        return ranger_une_lib(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("ide") {
        // `--install-launcher`: the desktop entry « rag3weaver », which runs `ide --open`.
        if tous[1..].iter().any(|a| a == "--install-launcher") {
            return poser_le_lanceur();
        }
        return entrer_dans_l_ide(tous[1..].iter().any(|a| a == "--open"));
    }
    // **`mail`** : la boîte de l'hôte depuis le shell d'un agent (lot 5, le pont).
    // **`canal`** : le serveur MCP que Claude Code charge comme canal (page 07 § 4).
    #[cfg(feature = "daemon")]
    if tous.first().map(String::as_str) == Some("canal") {
        let boite = match rag3weaver::mail::BoiteHttp::depuis_daemon_json(std::time::Duration::from_secs(5)) {
            Ok(b) => b,
            Err(e) => {
                eprintln!("[rag3weaver-canal] {e}");
                std::process::exit(1);
            }
        };
        std::process::exit(rag3weaver::canal::servir(Box::new(boite), std::time::Duration::from_secs(2)));
    }
    #[cfg(feature = "daemon")]
    if tous.first().map(String::as_str) == Some("mail") {
        std::process::exit(rag3weaver::mail::commande(&tous[1..], &mut std::io::stdout()));
    }
    // **Le hook de Claude Code** : le JSON de l'événement sur l'entrée, le
    // bloc sur la sortie, toujours 0 — une session ne s'arrête jamais sur nous.
    if tous.first().map(String::as_str) == Some("hook") {
        #[cfg(not(all(feature = "daemon", feature = "rag3db-native")))]
        return Err("ce binaire est bâti sans les features `daemon` et `rag3db-native` : le hook ne peut pas joindre l'hôte".into());
        #[cfg(all(feature = "daemon", feature = "rag3db-native"))]
        let mut entree = String::new();
        #[cfg(all(feature = "daemon", feature = "rag3db-native"))]
        {
            // L'entrée n'est lue que pour un vrai événement : `--help`, `--rejouer`
            // et `--poser-les-gabarits` n'en ont pas besoin, et une entrée qui est
            // un terminal ne se lit pas (elle attendrait sans rien dire — G, 7 novembre).
            let sans_entree = tous[1..].iter().any(|a| matches!(a.as_str(), "--help" | "-h" | "--rejouer" | "--poser-les-gabarits" | "--rappel-differe"));
            if !sans_entree && !std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                let _ = std::io::Read::read_to_string(&mut std::io::stdin(), &mut entree);
            }
            let code = rag3weaver::claude_code_hook::commande(&tous[1..], &entree, &mut std::io::stdout());
            std::process::exit(code);
        }
    }
    if tous.first().map(String::as_str) == Some("mcp") {
        return mcp_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("secret") {
        return secret_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("templates") {
        return gabarits_livres(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("usage") {
        return usage_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("code-tree") {
        return code_tree(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("files") {
        return fichiers_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("taches") {
        return taches_cli(&tous[1..]);
    }
    // **`ouvrir [dossier]`** (Lucie, 21 November 2026: « atelier » means nothing to a user); `atelier` stays accepted,
    // silently, as its former name — with `--sans-hote`, it poses without opening, as before.
    if tous.first().map(String::as_str) == Some("open") || tous.first().map(String::as_str) == Some("ouvrir") {
        return open_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("atelier") {
        if tous[1..].iter().any(|a| a == "--sans-hote") {
            return atelier_cli(&tous[1..]);
        }
        return open_cli(&tous[1..]);
    }
    if tous.first().map(String::as_str) == Some("check-manifests") {
        return check_manifests(&tous[1..]);
    }
    let mut args = std::env::args().skip(1);
    let path = args
        .next()
        .ok_or("usage: rag3weaver-backend backend.json [--describe]")?;
    let option = args.next();
    if option.as_deref().is_some_and(|v| v != "--describe") || args.next().is_some() {
        return Err("usage: rag3weaver-backend backend.json [--describe]".into());
    }
    let prepared = PreparedBackend::load(Path::new(&path))?;
    if option.as_deref() == Some("--describe") {
        println!("{}", prepared.describe());
        return Ok(());
    }
    // Un backend en mots seuls n'exige pas de service d'embarquement ; un
    // backend qui déclare du vecteur démarre sans lui en le disant (plein
    // texte seul, vecteurs en dette — `PreparedBackend::open` redit la phrase
    // dans le reçu). Une identité de modèle différente reste un refus.
    let conn = prepared.connect_admitted_storage()?;
    let (embedder, raison) = prepared.embedder_or_absent();
    let tampon = rag3weaver::rag3db_connection::buffer_pool_choice(prepared.manifest.buffer_pool);
    eprintln!("[rag3weaver] tampon du moteur : {}", rag3weaver::rag3db_connection::describe_buffer_pool(tampon));
    // Crochet de test (`scripts/test_backend_must_reopen.py`) : le k-ième
    // appel d'outil rencontre la base comme après un point de reprise échoué.
    let hook = conn.failed_checkpoint_hook();
    let fail_at_call: Option<usize> = std::env::var("RAG3WEAVER_TEST_FAILED_CHECKPOINT_AT_CALL")
        .ok()
        .and_then(|v| v.parse().ok());
    let mut calls = 0usize;
    let mut backend = prepared.open_with_reason(Box::new(conn), embedder, raison)?;
    for line in io::stdin().lock().lines() {
        // **Le service d'embarquement manquant à l'ouverture répond de
        // nouveau** : le backend est fermé proprement et rouvert avant cette
        // requête, pour la servir avec l'embarqueur (comme l'hôte du démon).
        if backend.embarqueur_revenu() {
            eprintln!("[rag3weaver] le service d'embarquement répond — le backend est rouvert pour le prendre");
            backend.shutdown()?;
            drop(backend);
            let prepared = PreparedBackend::load(Path::new(&path))?;
            let conn = prepared.connect_admitted_storage()?;
            let (embedder, raison) = prepared.embedder_or_absent();
            backend = prepared.open_with_reason(Box::new(conn), embedder, raison)?;
        }
        let request: Result<Value, String> = line.map_err(|e| e.to_string())
            .and_then(|line| serde_json::from_str(&line).map_err(|e| e.to_string()));
        if request.as_ref().ok().is_some_and(|v| v["op"] == "shutdown") {
            if let Some(reason) = backend.must_reopen() {
                println!("{}", json!({"ok":false,"error":format!("la base doit être rouverte : {reason}"),"mustReopen":true}));
                io::stdout().flush().map_err(|e| e.to_string())?;
                drop(backend);
                std::process::exit(rag3weaver::connection::EXIT_MUST_REOPEN);
            }
            backend.shutdown()?;
            drop(backend); // Database checkpoint/destruction must finish before acknowledgement.
            println!("{}", json!({"ok":true,"result":{"closed":true}}));
            io::stdout().flush().map_err(|e| e.to_string())?;
            return Ok(());
        }
        let result = request.and_then(|v| -> Result<Value, String> {
            match v["op"].as_str() {
                Some("describe") => Ok(backend.describe()),
                Some("call") => {
                    calls += 1;
                    if fail_at_call == Some(calls) {
                        hook.after(0);
                    }
                    backend.call(
                        v["name"].as_str().ok_or("tool name missing")?,
                        v.get("arguments").cloned().unwrap_or(json!({})),
                    )
                }
                // Réservées à l'hôte : jamais exposées comme outils.
                Some("journal") => backend.journal(v["events"].as_array().ok_or("events missing")?),
                Some("index_state") => backend.index_states(),
                Some("verify_files") => backend.verify_files(),
                Some("journal_read") => backend.journal_read(
                    v["conversation"].as_str().ok_or("conversation missing")?,
                    v["since_ms"].as_i64().unwrap_or(0),
                ),
                _ => Err("op must be describe, call, journal, journal_read, index_state or verify_files".into()),
            }
        });
        // **Un point de reprise a échoué** : la réponse le dit, puis l'hôte
        // s'arrête avec `EXIT_MUST_REOPEN` pour être relancé sur une base
        // rouverte. Pas de `shutdown` : il demanderait un point de reprise
        // que le moteur refuse.
        let must_reopen = backend.must_reopen();
        let response = match (result, &must_reopen) {
            (_, Some(reason)) => json!({"ok":false,"error":format!("la base doit être rouverte : {reason}"),"mustReopen":true}),
            (Ok(v), None) => json!({"ok":true,"result":v}),
            (Err(e), None) => json!({"ok":false,"error":e}),
        };
        println!("{response}");
        io::stdout().flush().map_err(|e| e.to_string())?;
        if let Some(reason) = must_reopen {
            eprintln!("rag3weaver-backend : la base doit être rouverte — arrêt pour relance ({reason})");
            drop(backend);
            std::process::exit(rag3weaver::connection::EXIT_MUST_REOPEN);
        }
    }
    backend.shutdown()
}
fn main() {
    // **The enclosing helper of a heavy command under `poste lourd`** (19 Nov 2026): it sets the
    // command's sandbox on itself, then becomes the command; it never returns on success.
    #[cfg(all(feature = "code", target_os = "linux"))]
    {
        let args: Vec<String> = std::env::args().skip(1).collect();
        if args.first().map(String::as_str) == Some("sandbox-exec") {
            let Err(e) = rag3weaver::commande::sandbox_exec(&args[1..]);
            eprintln!("{e}");
            std::process::exit(126);
        }
    }
    if let Err(e) = run() {
        eprintln!("{e}");
        // Le refus d'un hôte (un autre répond déjà…) s'écrit dans son journal
        // avant la sortie : le fil de la marque d'heure finit d'abord.
        rag3weaver::host_log::stop_timestamps();
        std::process::exit(1);
    }
}

/// Explicit migration entry points. `inspect` and `plan` read metadata only, with no write
/// connection or model; `versions` (1b) migrates a base by its path, on a copy, under an embedder
/// that refuses every call.
fn inspecter_migration(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend migration inspect --manifest <backend.json>\n       rag3weaver-backend migration plan --manifest <backend.json> --dir <migrations> [--var key=value]\n       rag3weaver-backend migration versions --base <chemin.rag3db>\n       rag3weaver-backend migration generations --base <chemin.rag3db>";
    let Some(action) = args.first() else { return Err(USAGE.into()) };
    // **La migration 1b**, sur une base par son chemin : à jouer sur une copie, sans autre ouvreur.
    if action == "versions" {
        let [_, option, base] = args else { return Err(USAGE.into()) };
        if option != "--base" { return Err(USAGE.into()); }
        let bilan = rag3weaver::migration_des_versions::migrer_la_base(Path::new(base))?;
        println!("{bilan:#?}");
        return Ok(());
    }
    // **La montée aux générations**, après 1b, sur la même base par son chemin : la bascule.
    if action == "generations" {
        let [_, option, base] = args else { return Err(USAGE.into()) };
        if option != "--base" { return Err(USAGE.into()); }
        let bilan = rag3weaver::migration_des_versions::migrate_base_to_generations(Path::new(base))?;
        println!("{bilan:#?}");
        return Ok(());
    }
    if action == "apply" { return Err("migration transfer and publication are not available".into()); }
    if action != "inspect" && action != "plan" { return Err(USAGE.into()); }
    let mut manifest = None;
    let mut directory = None;
    let mut variables = std::collections::BTreeMap::new();
    let mut options = args[1..].chunks_exact(2);
    for pair in &mut options {
        match pair[0].as_str() {
            "--manifest" if manifest.is_none() => manifest = Some(pair[1].clone()),
            "--dir" if directory.is_none() && action == "plan" => directory = Some(pair[1].clone()),
            "--var" if action == "plan" => {
                let (name, value) = pair[1].split_once('=').ok_or(USAGE)?;
                if name.is_empty() || variables.insert(name.to_owned(), value.to_owned()).is_some() {
                    return Err("empty or duplicate migration variable".into());
                }
            }
            _ => return Err(USAGE.into()),
        }
    }
    if !options.remainder().is_empty() { return Err(USAGE.into()); }
    let manifest = manifest.ok_or(USAGE)?;
    let prepared = PreparedBackend::load(Path::new(&manifest))?;
    let output = if action == "inspect" {
        serde_json::to_value(prepared.inspect_storage()?).map_err(|e| e.to_string())?
    } else {
        let directory = directory.ok_or(USAGE)?;
        let mut runner = rag3weaver::dataflow::migrations::MigrationRunner::new(std::sync::Arc::new(
            rag3weaver::dataflow::node_registry::NodeRegistry::new()));
        runner.add_dir(prepared.path(Path::new(&directory)));
        serde_json::to_value(prepared.migration_plan(&runner, variables)?).map_err(|e| e.to_string())?
    };
    println!("{}", serde_json::to_string_pretty(&output).map_err(|e| e.to_string())?);
    Ok(())
}

/// **`mcp login|logout <server>`** (lot M2 of the MCP client, 5 December 2026): connects a server declared with
/// `auth: {"oauth": …}` in your copy of `mcp/servers.json`, you approving in your browser; the tokens are kept under
/// `secret://vault/mcp/<server>/oauth`, never shown.
fn mcp_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend mcp login <server>\n       rag3weaver-backend mcp logout <server>";
    let (Some(verb), Some(server)) = (args.first(), args.get(1)) else { return Err(USAGE.into()) };
    let config = rag3weaver::code_tree::Roots::of_user()?.config;
    match verb.as_str() {
        "login" => {
            let servers = rag3weaver::mcp_client::servers(Some(&config))?;
            let decl = servers.get(server).ok_or_else(|| format!("no MCP server « {server} » in {}", rag3weaver::mcp_client::SERVERS_TABLE))?;
            let report = rag3weaver::mcp_http::login(&config, server, decl, &mut |address: &str| {
                eprintln!("To connect « {server} », open this address and approve:\n{address}");
                let _ = std::process::Command::new("xdg-open").arg(address).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
            })?;
            println!("{report}");
            Ok(())
        }
        "logout" => {
            rag3weaver::mcp_http::logout(&config, server)?;
            println!("{}", serde_json::json!({ "server": server, "connected": false }));
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}

/// **`secret set|remove <handle>`** (lot M2, 5 December 2026): a secret under its handle (`secret://vault/mcp/board/token`),
/// its value read from the input, never from the arguments; never printed.
fn secret_cli(args: &[String]) -> Result<(), String> {
    const USAGE: &str = "usage: rag3weaver-backend secret set <secret://…>   (the value on the input)\n       rag3weaver-backend secret remove <secret://…>";
    let (Some(verb), Some(handle)) = (args.first(), args.get(1)) else { return Err(USAGE.into()) };
    let handle = rag3weaver::secret_handles::Handle::parse(handle)?;
    let store = rag3weaver::secret_handles::Resolver::of(&rag3weaver::code_tree::Roots::of_user()?.config);
    match verb.as_str() {
        "set" => {
            if std::io::IsTerminal::is_terminal(&std::io::stdin()) {
                eprintln!("The value of {handle}, then Enter (it is not echoed back):");
            }
            let mut value = String::new();
            std::io::BufRead::read_line(&mut std::io::stdin().lock(), &mut value).map_err(|e| e.to_string())?;
            let value = value.trim_end_matches(['\n', '\r']);
            if value.is_empty() {
                return Err(format!("no value read for {handle}: nothing is written"));
            }
            let version = store.put(&handle, &rag3weaver::secret_handles::Secret::new(value))?;
            println!("{}", serde_json::json!({ "set": handle.to_string(), "version": version }));
            Ok(())
        }
        "remove" => {
            store.remove(&handle)?;
            println!("{}", serde_json::json!({ "removed": handle.to_string() }));
            Ok(())
        }
        _ => Err(USAGE.into()),
    }
}
