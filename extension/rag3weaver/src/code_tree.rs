//! **`code-tree` : un arbre de code indexé, qui suit ses éditions** (page
//! `docs/10-octobre-2026-18h20/codeparsers/06-code-tree-l-arbre-du-coeur.md`).
//!
//! `rag3weaver-backend code-tree add <arbre> [--from code-lourd] [--as code-coeur]`
//! pose le manifeste de l'arbre (le gabarit de `--from`, la racine posée,
//! lecture seule), fait naître sa base d'un **instantané reflink** de celle de
//! `--from` — quelques secondes au lieu d'un premier index —, et l'enregistre
//! à l'hôte. La réconciliation à l'ouverture (session proto) réindexe ensuite
//! les seuls fichiers où l'arbre diffère, et la montre suit les éditions.
//! `code-tree remove` ferme le backend par la route de l'hôte et met la base
//! et le manifeste de côté — rien n'est effacé.
//!
//! La part fichiers est ici, sans hôte, et se teste seule ; la part hôte
//! ([`register`], [`unregister`]) passe par les routes `POST /backend/open` et
//! `POST /backend/close`.

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::Value;

/// Où vivent les manifestes et les bases.
#[derive(Debug, Clone)]
pub struct Roots {
    /// `~/.config/rag3weaver` : un dossier `code-<nom>/templates/` par arbre.
    pub config: PathBuf,
    /// `~/.local/share/rag3weaver` : `code-<nom>.rag3db` et ses compagnons.
    pub data: PathBuf,
}

impl Roots {
    /// Les dossiers du poste : `RAG3WEAVER_CONFIG_DIR` et
    /// `RAG3WEAVER_DATA_DIR` s'ils sont posés, sinon ceux de l'utilisateur.
    pub fn of_user() -> Result<Self, String> {
        let home = std::env::var_os("HOME").map(PathBuf::from).ok_or("HOME n'est pas posé")?;
        let config = std::env::var_os("RAG3WEAVER_CONFIG_DIR").map(PathBuf::from).unwrap_or_else(|| home.join(".config/rag3weaver"));
        let data = data_roots().data;
        Ok(Self { config, data })
    }

    /// **Les manifestes des arbres inscrits** : les `.json` de
    /// `<config>/*/templates/backends/code/` qui déclarent `database` et `tools` et
    /// portent le nom de leur arbre — sinon, dans un arbre où aucun ne le porte, tous
    /// sauf `snapshot.json`, l'instantané que le gabarit livre à côté —, triés.
    pub fn registered_manifests(&self) -> Vec<PathBuf> {
        let mut chemins = Vec::new();
        let Ok(arbres) = std::fs::read_dir(&self.config) else { return chemins };
        for arbre in arbres.flatten() {
            let Ok(it) = std::fs::read_dir(arbre.path().join("templates/backends/code")) else { continue };
            let mut candidats: Vec<(PathBuf, bool)> = Vec::new();
            for f in it.flatten() {
                let p = f.path();
                let v = p
                    .extension()
                    .is_some_and(|e| e == "json")
                    .then(|| std::fs::read_to_string(&p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()))
                    .flatten();
                // Un arbre inscrit a sa racine absolue (`add_files` la pose) ; le gabarit
                // copié avec un autre backend (l'atelier) garde `workspace` relatif, et n'en
                // est pas un (vu le 8 novembre 2026 sur le poste de Lucie).
                let inscrit = |v: &Value| v["workspace"]["root"].as_str().is_some_and(|r| Path::new(r).is_absolute());
                if let Some(v) = v.filter(|v| v.get("database").is_some() && v.get("tools").is_some() && inscrit(v)) {
                    let du_nom = v["name"].as_str() == arbre.file_name().to_str();
                    candidats.push((p, du_nom));
                }
            }
            // Le manifeste qui porte le nom de l'arbre ; sinon les autres, sauf
            // l'instantané que le gabarit livre à côté.
            if candidats.iter().any(|(_, n)| *n) {
                chemins.extend(candidats.into_iter().filter(|(_, n)| *n).map(|(p, _)| p));
            } else {
                chemins.extend(candidats.into_iter().map(|(p, _)| p).filter(|p| p.file_name().is_none_or(|n| n != "snapshot.json")));
            }
        }
        chemins.sort();
        chemins
    }

    /// Le manifeste du backend `nom`.
    pub fn manifest(&self, nom: &str) -> PathBuf {
        self.config.join(nom).join("templates/backends/code/backend.json")
    }

    /// **Le manifeste de `--from`** : un chemin de manifeste s'il en est un ;
    /// sinon le nom d'un arbre, parmi les `.json` de `templates/backends/code/`
    /// qui déclarent `database` et `tools` (celui de Lucie s'appelle
    /// `rag3db.json` ; le gabarit livré porte aussi `snapshot.json`) : celui dont
    /// le `name` est ce nom, sinon le seul, sinon `backend.json`. L'erreur dit
    /// ce qui a été essayé (ticket « code-tree add --from suppose un manifeste
    /// nommé backend.json ») ; avec un hôte, [`add_with_host`] prend d'abord le
    /// manifeste que l'hôte a enregistré.
    pub fn source_manifest(&self, from: &str) -> Result<PathBuf, String> {
        let chemin = PathBuf::from(from);
        if chemin.extension().is_some_and(|e| e == "json") && chemin.is_file() {
            return std::fs::canonicalize(&chemin).map_err(|e| format!("--from {from} : {e}"));
        }
        let dossier = self.config.join(from).join("templates/backends/code");
        let manifestes: Vec<PathBuf> = std::fs::read_dir(&dossier)
            .into_iter()
            .flatten()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.extension().is_some_and(|e| e == "json"))
            .filter(|p| {
                std::fs::read_to_string(p)
                    .ok()
                    .and_then(|t| serde_json::from_str::<Value>(&t).ok())
                    .is_some_and(|m| m.get("database").is_some() && m.get("tools").is_some())
            })
            .collect();
        let nomme = |p: &PathBuf| {
            std::fs::read_to_string(p).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()).is_some_and(|m| m["name"] == from)
        };
        if let Some(p) = manifestes.iter().find(|p| nomme(p)) {
            return Ok(p.clone());
        }
        match manifestes.as_slice() {
            [un] => Ok(un.clone()),
            [] => Err(format!(
                "--from {from} : ni un chemin de manifeste, ni un arbre dont {} contienne un manifeste (un .json qui déclare database et tools)",
                dossier.display()
            )),
            plusieurs => {
                let defaut = dossier.join("backend.json");
                if plusieurs.contains(&defaut) {
                    Ok(defaut)
                } else {
                    let noms: Vec<String> = plusieurs.iter().filter_map(|p| p.file_name().map(|n| n.to_string_lossy().into_owned())).collect();
                    Err(format!("--from {from} : plusieurs manifestes dans {} ({}) : donnez le chemin de l'un d'eux", dossier.display(), noms.join(", ")))
                }
            }
        }
    }
}

/// Ce que `add` a posé.
#[derive(Debug, Clone, PartialEq)]
pub struct Added {
    pub name: String,
    pub manifest: PathBuf,
    pub database: PathBuf,
    /// Les fichiers de la base copiés de `--from` (base, journal, plein texte,
    /// points de reprise) ; vide quand la base de départ n'existe pas encore.
    pub copied: Vec<PathBuf>,
    /// La copie s'est faite par reflink (sinon une copie pleine : un système
    /// de fichiers sans reflink, `/tmp` en mémoire par exemple).
    pub reflink: bool,
    /// **Les copies de gabarits de `--from` qui différaient du livré** : remplacées par le livré et sauvées à côté
    /// `(valeur, livré, copie sauvée)` ; vide avec `--keep-copies`.
    pub copies_replaced: Vec<(String, String, PathBuf)>,
}

/// Le nom d'un backend d'arbre : `code-<dernier segment>`, réduit aux lettres,
/// chiffres, `-` et `_`.
pub fn name_of_tree(tree: &Path) -> Result<String, String> {
    let segment = tree.file_name().and_then(|s| s.to_str()).ok_or_else(|| format!("arbre {} : pas de nom de dossier", tree.display()))?;
    let propre: String = segment.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '-' }).collect();
    let propre = propre.trim_matches('-').to_string();
    if propre.is_empty() {
        return Err(format!("arbre {} : nom vide une fois nettoyé", tree.display()));
    }
    Ok(if propre.starts_with("code-") { propre } else { format!("code-{propre}") })
}

/// Les fichiers d'une base rag3db + rag3weaver, à côté de `db` : la base, son
/// journal, ses extensions, son plein texte (`.fts/`) et ses points de reprise
/// (`.checkpoints/`, sans le `.rag3db`). `.readers` (un verrou) ne se copie pas.
pub fn database_files(db: &Path) -> Vec<PathBuf> {
    let mut v = vec![db.to_path_buf()];
    for suffixe in [".wal", ".extensions", ".fts"] {
        let mut p = db.as_os_str().to_owned();
        p.push(suffixe);
        v.push(PathBuf::from(p));
    }
    v.push(db.with_extension("checkpoints"));
    v
}

/// **Les déclarations de l'arbre dans un dépôt git** (`<config>/<nom>`) :
/// une tâche de l'agent est une branche, et une déclaration un commit. Le
/// dépôt est à la racine de l'arbre inscrit, pas au dossier du manifeste :
/// ses gabarits copiés (`templates/`) sont dedans. L'identité est celle du
/// dépôt de code (sa configuration locale), sinon l'identité git de
/// l'utilisateur (sa configuration globale) ; aucune : refusé en le disant,
/// jamais une identité inventée.
fn git(dir: &Path, args: &[&str]) -> Result<String, String> {
    let o = std::process::Command::new("git").arg("-C").arg(dir).args(args).output().map_err(|e| format!("git : {e}"))?;
    if o.status.success() {
        Ok(String::from_utf8_lossy(&o.stdout).trim().to_string())
    } else {
        Err(format!("git {} : {}", args.join(" "), String::from_utf8_lossy(&o.stderr).trim()))
    }
}

/// L'identité du dépôt des déclarations (voir [`depot_des_declarations`]),
/// cherchée avant que rien ne soit posé : un refus ne laisse rien derrière.
fn identite_des_declarations(tree: &Path, name: &str) -> Result<Vec<(&'static str, String)>, String> {
    let mut identite = Vec::new();
    for cle in ["user.name", "user.email"] {
        let valeur = git(tree, &["config", "--local", "--get", cle])
            .ok()
            .filter(|v| !v.is_empty())
            .or_else(|| git(tree, &["config", "--global", "--get", cle]).ok().filter(|v| !v.is_empty()))
            .ok_or_else(|| {
                format!(
                    "{name} : aucune identité git pour le dépôt de ses déclarations ({cle} absent du dépôt {} et de la \
                     configuration globale) — posez-la (`git -C {} config {cle} …`), puis recommencez",
                    tree.display(),
                    tree.display()
                )
            })?;
        identite.push((cle, valeur));
    }
    Ok(identite)
}

fn depot_des_declarations(dossier: &Path, identite: &[(&'static str, String)], tree: &Path, name: &str) -> Result<(), String> {
    git(dossier, &["init", "-q"])?;
    for (cle, valeur) in identite {
        git(dossier, &["config", cle, valeur])?;
    }
    git(dossier, &["add", "-A"])?;
    git(dossier, &["commit", "-q", "-m", &format!("code-tree add {name} : {}", tree.display())])?;
    Ok(())
}

/// **Poser l'arbre, sans hôte** : le gabarit de `from` copié sous
/// `code-<nom>`, le manifeste réécrit (nom, base, racine), la base copiée de
/// celle de `from` par reflink. `name` : `--as`, sinon le nom de l'arbre.
/// Refuse d'écraser un manifeste ou une base qui existent.
pub fn add_files(roots: &Roots, tree: &Path, from: &str, name: Option<&str>) -> Result<Added, String> {
    add_files_with(roots, tree, from, name, false)
}

/// [`add_files`], et `keep_copies` (`--keep-copies`) : les copies de gabarits de `--from` qui diffèrent du livré sont
/// gardées telles quelles au lieu d'être remplacées par le livré.
pub fn add_files_with(roots: &Roots, tree: &Path, from: &str, name: Option<&str>, keep_copies: bool) -> Result<Added, String> {
    let tree = std::fs::canonicalize(tree).map_err(|e| format!("arbre {} : {e}", tree.display()))?;
    if !tree.is_dir() {
        return Err(format!("arbre {} : pas un dossier", tree.display()));
    }
    let name = match name {
        Some(n) => n.to_string(),
        None => name_of_tree(&tree)?,
    };
    let source = roots.source_manifest(from)?;
    let texte = std::fs::read_to_string(&source).map_err(|e| format!("--from {from} : manifeste {} illisible : {e}", source.display()))?;
    let mut m: Value = serde_json::from_str(&texte).map_err(|e| format!("--from {from} : manifeste illisible : {e}"))?;
    let base_de_depart = m["database"].as_str().map(PathBuf::from).ok_or_else(|| format!("--from {from} : le manifeste n'a pas de `database`"))?;

    let identite = identite_des_declarations(&tree, &name)?;
    let dossier = roots.config.join(&name);
    if dossier.exists() {
        return Err(format!("{name} existe déjà ({}) : `code-tree remove {name}` d'abord", dossier.display()));
    }
    let database = roots.data.join(format!("{name}.rag3db"));
    if let Some(p) = database_files(&database).into_iter().find(|p| p.exists()) {
        return Err(format!("{name} : {} existe déjà — une base ne s'écrase pas", p.display()));
    }

    // Le gabarit : tout `templates/` de `from` (outils, graphes, rendus).
    // Le premier ancêtre nommé `templates` (le manifeste peut porter un autre
    // nom que backend.json, ou venir d'un chemin donné).
    let gabarit = source.ancestors().find(|a| a.file_name().is_some_and(|n| n == "templates")).ok_or("le manifeste de --from n'est pas sous un dossier templates/")?;
    std::fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    copy(gabarit, &dossier.join("templates"), false)?;

    m["name"] = Value::String(name.clone());
    m["database"] = Value::String(database.display().to_string());
    let w = m.get_mut("workspace").and_then(Value::as_object_mut).ok_or_else(|| format!("--from {from} : le manifeste n'a pas de `workspace`"))?;
    w.insert("root".into(), Value::String(tree.display().to_string()));
    // L'arbre de l'utilisateur n'est jamais écrit par l'agent hors d'une
    // fusion : l'agent édite dans une tâche (sa branche, relue puis
    // fusionnée — `task_writes`) ; l'humain, lui, édite le principal dans
    // l'IDE.
    w.insert("read_only".into(), Value::Bool(false));
    w.insert("task_writes".into(), Value::Bool(true));
    // Les commandes : la porte du gabarit (`auto` dans le livré depuis le 22 novembre
    // 2026 : tout ce que le bac lance passe ; `approval` seulement si le gabarit ne dit
    // rien), et `run_command` gardé.
    // Hors d'une tâche le chat ne lance aucune commande ; dans une tâche, elles
    // passent par cette porte, dans le worktree (c7, premier essai réel de
    // l'équipier, 7 novembre 2026 : sans elles, aucune tâche de code réelle).
    if !w.contains_key("commands") {
        w.insert("commands".into(), Value::String("approval".into()));
    }
    // Le manifeste de l'arbre neuf : au même chemin sous `templates/` que celui
    // de `from` (son nom compris, `rag3db.json` ou `backend.json`), qui remplace la
    // copie du manifeste de `from` venue avec le gabarit.
    let sous_templates = source.strip_prefix(gabarit).map_err(|_| format!("--from {from} : le manifeste n'est pas sous {}", gabarit.display()))?;
    let manifest = dossier.join("templates").join(sous_templates);
    // **Chaque outil dont le binaire livre un gabarit pointe le livré** (`builtin:`) et suit donc chaque bâti, que la
    // copie de `from` en diffère ou non : une copie périmée de `from` ne se propage plus (le banc, 20 novembre 2026).
    // Une copie qui différait est sauvée à côté et dite ; `--keep-copies` la garde.
    let copies_replaced = match manifest.parent() {
        Some(dir) => crate::builtin_templates::link_all(dir, &mut m, keep_copies)?.replaced,
        None => Vec::new(),
    };
    std::fs::write(&manifest, serde_json::to_string_pretty(&m).map_err(|e| e.to_string())? + "\n").map_err(|e| format!("{} : {e}", manifest.display()))?;
    // Posé d'après un gabarit livré : il suivra les bâtis (`builtin_templates::refresh`).
    if let Some(nom) = source.canonicalize().ok().and_then(|s| crate::builtin_templates::builtin_name_of(&s)) {
        crate::builtin_templates::record(&manifest, nom)?;
    }
    depot_des_declarations(&dossier, &identite, &tree, &name)?;

    // La base : un instantané de celle de `from`, fichier par fichier.
    std::fs::create_dir_all(&roots.data).map_err(|e| format!("{} : {e}", roots.data.display()))?;
    let mut copied = Vec::new();
    let mut reflink = true;
    for (de, vers) in database_files(&base_de_depart).into_iter().zip(database_files(&database)) {
        if de.exists() {
            reflink &= copy(&de, &vers, true)?;
            copied.push(vers);
        }
    }
    let reflink = reflink && !copied.is_empty();
    Ok(Added { name, manifest, database, copied, reflink, copies_replaced
    })
}

/// Ce que `remove` a mis de côté.
#[derive(Debug, Clone, PartialEq)]
pub struct Removed {
    pub name: String,
    /// Le dossier où manifeste et base sont rangés.
    pub aside: PathBuf,
}

/// **Retirer l'arbre, sans hôte** : le dossier du manifeste et les fichiers
/// de la base déplacés sous `<data>/<nom>.retire-<instant>/`. Rien n'est
/// effacé. Le backend doit être fermé avant ([`unregister`]).
pub fn remove_files(roots: &Roots, name: &str) -> Result<Removed, String> {
    let dossier = roots.config.join(name);
    let manifest = roots.source_manifest(name).unwrap_or_else(|_| roots.manifest(name));
    let database = std::fs::read_to_string(&manifest)
        .ok()
        .and_then(|t| serde_json::from_str::<Value>(&t).ok())
        .and_then(|m| m["database"].as_str().map(PathBuf::from));
    if !dossier.exists() {
        return Err(format!("{name} : pas de manifeste sous {}", dossier.display()));
    }
    let instant = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let aside = roots.data.join(format!("{name}.retire-{instant}"));
    std::fs::create_dir_all(&aside).map_err(|e| format!("{} : {e}", aside.display()))?;
    std::fs::rename(&dossier, aside.join("config")).map_err(|e| format!("{} : {e}", dossier.display()))?;
    for f in database.iter().flat_map(|d| database_files(d)) {
        if f.exists() {
            let cible = aside.join(f.file_name().unwrap_or_default());
            std::fs::rename(&f, &cible).map_err(|e| format!("{} : {e}", f.display()))?;
        }
    }
    Ok(Removed { name: name.to_string(), aside })
}

/// Copier `de` vers `vers` avec `cp -a` ; `reflink` : `--reflink=auto` (le
/// partage de blocs quand le système de fichiers le sait). Rend `true` si la
/// copie a pu se faire par reflink, d'après un essai `--reflink=always`.
pub(crate) fn copy(de: &Path, vers: &Path, reflink: bool) -> Result<bool, String> {
    if reflink {
        let toujours = Command::new("cp").args(["-a", "--reflink=always"]).arg(de).arg(vers).output().map_err(|e| format!("cp : {e}"))?;
        if toujours.status.success() {
            return Ok(true);
        }
        // Pas de reflink ici (tmpfs, ext4…) : une copie pleine, dite.
        let _ = std::fs::remove_dir_all(vers);
        let _ = std::fs::remove_file(vers);
    }
    let o = Command::new("cp").arg("-a").arg(de).arg(vers).output().map_err(|e| format!("cp : {e}"))?;
    if !o.status.success() {
        return Err(format!("copie de {} vers {} : {}", de.display(), vers.display(), String::from_utf8_lossy(&o.stderr).trim()));
    }
    Ok(false)
}

/// Ce que [`add_with_host`] a fait de `--from` autour de la copie.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
#[derive(Debug, Clone, PartialEq)]
pub enum FromAroundCopy {
    /// Aucun hôte ne répond : la base de `--from` n'est ouverte par personne,
    /// la copie est sûre telle quelle.
    NoHost,
    /// L'hôte répond, `--from` n'y était pas ouvert.
    NotOpen,
    /// `--from` était ouvert : fermé avant la copie, rouvert après (quelques
    /// secondes d'indisponibilité).
    ClosedAndReopened,
}

/// L'état de l'hôte (`GET /etat`, le jeton de `daemon.json` s'il décrit
/// cette adresse), ou `None` s'il ne répond pas.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn host_state(address: &str) -> Option<Value> {
    host_state_avec(address, crate::daemon::Delais::lus().sonde)
}

/// [`host_state`], la sonde bornée à `delai`.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub(crate) fn host_state_avec(address: &str, delai: std::time::Duration) -> Option<Value> {
    let endpoint = crate::daemon_client::Endpoint::forced(address);
    let mut requete = crate::daemon::agent_borne(delai).get(format!("{}/etat", crate::daemon::base_url(address)));
    if let Some(t) = endpoint.token {
        requete = requete.header("Authorization", &format!("Bearer {t}"));
    }
    let mut r = requete.call().ok()?;
    serde_json::from_str(&r.body_mut().read_to_string().ok()?).ok()
}

/// `manifest` est-il ouvert dans cet état de l'hôte ?
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
fn is_open(state: &Value, manifest: &Path) -> bool {
    let canon = std::fs::canonicalize(manifest).unwrap_or_else(|_| manifest.to_path_buf());
    state["backends"].as_array().into_iter().flatten().any(|b| {
        b["open"] == Value::Bool(true) && b["manifest"].as_str().is_some_and(|m| Path::new(m) == canon.as_path())
    })
}

/// **`add` avec l'hôte** (relecture de l'arbre principal) : une base ne se
/// copie que **fermée**. Un reflink du `.rag3db` et du `.wal` pris pendant
/// une écriture (la montre réindexe à chaque édition) donne un journal qui
/// ne se rejoue pas. Si l'hôte tient `--from` ouvert : `POST /backend/close`
/// (réactions et montre arrêtées, point de reprise, base lâchée ; le refus
/// « backend tenu par une indexation » se rend tel quel), la copie, puis
/// `POST /backend/open` pour le rouvrir — même si la copie a échoué. Enfin
/// l'arbre neuf est enregistré.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn add_with_host(roots: &Roots, tree: &Path, from: &str, name: Option<&str>, address: &str, keep_copies: bool) -> Result<(Added, FromAroundCopy), String> {
    let etat = host_state(address);
    // Par nom, le manifeste que l'hôte a enregistré sous le dossier de cet arbre
    // fait foi : il ne se devine pas.
    let dossier = std::fs::canonicalize(roots.config.join(from)).ok();
    let enregistre = etat.as_ref().and_then(|e| {
        e["backends"].as_array().into_iter().flatten().filter_map(|b| b["manifest"].as_str().map(PathBuf::from)).find(|m| dossier.as_ref().is_some_and(|d| m.starts_with(d)))
    });
    let source = match &enregistre {
        Some(m) => m.clone(),
        None => roots.source_manifest(from)?,
    };
    let from_resolu = source.display().to_string();
    let from = if enregistre.is_some() { from_resolu.as_str() } else { from };
    let autour = match etat {
        None => FromAroundCopy::NoHost,
        Some(etat) if is_open(&etat, &source) => {
            unregister(address, &source).map_err(|e| format!("--from {from} : l'hôte ne le ferme pas avant la copie : {e} — réessayez après l'index"))?;
            FromAroundCopy::ClosedAndReopened
        }
        Some(_) => FromAroundCopy::NotOpen,
    };
    let copie = add_files_with(roots, tree, from, name, keep_copies);
    if autour == FromAroundCopy::ClosedAndReopened {
        register(address, &source).map_err(|e| format!("--from {from} : fermé pour la copie, pas rouvert : {e}"))?;
    }
    let a = copie?;
    if autour != FromAroundCopy::NoHost {
        register(address, &a.manifest)?;
    }
    Ok((a, autour))
}

/// **Enregistrer l'arbre à l'hôte** : ouvrir son backend (`POST
/// /backend/open`, qui relit un manifeste modifié — le repointage de
/// `code-coeur`). La réconciliation et la montre partent de là.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn register(address: &str, manifest: &Path) -> Result<Value, String> {
    let client = crate::daemon_client::DaemonClient::connect(address, manifest, "code-tree", vec!["dev".into()])?;
    let r = client
        .op("/backend/open", serde_json::json!({ "manifest": std::fs::canonicalize(manifest).map_err(|e| e.to_string())? }))
        .map_err(|e| e.error);
    client.close();
    r
}

/// **Retirer le dépôt de l'hôte** (`POST /depots/retirer`, `code-tree remove`) : refusé tant qu'une tâche du dépôt est
/// ouverte (nommée), sauf `close_tasks`, qui les rejette d'abord ; puis la base lâchée et le dépôt hors de l'état de
/// l'hôte, avant [`remove_files`]. Le manifeste est canonisé : il doit encore exister — `remove` retire d'abord, déplace
/// ensuite ; garder cet ordre.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn retirer(address: &str, manifest: &Path, close_tasks: bool) -> Result<Value, String> {
    let client = crate::daemon_client::DaemonClient::connect(address, manifest, "code-tree", vec!["dev".into()])?;
    let r = client
        .op(
            "/depots/retirer",
            serde_json::json!({ "manifest": std::fs::canonicalize(manifest).map_err(|e| e.to_string())?, "close_tasks": close_tasks }),
        )
        .map_err(|e| e.error);
    client.close();
    r
}

/// **Open a folder by the host** (`rag3weaver-backend open [folder]`, Lucie, 21 November 2026: « atelier » means
/// nothing to a user): the same gesture as the IDE's, `POST /dossiers/ouvrir` — the folder created or found, attached,
/// what is needed posed first. Gives the host's answer.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn open_folder(endpoint: &crate::daemon_client::Endpoint, dossier: &Path) -> Result<Value, String> {
    // `~` is left to the host, which unfolds it towards the user's home; any other relative path is the caller's.
    let chemin = if dossier.starts_with("~") { dossier.to_path_buf() } else { std::path::absolute(dossier).map_err(|e| format!("{} : {e}", dossier.display()))? };
    let r = crate::daemon_client::session_call(endpoint, "rag3weaver-backend open", "/dossiers/ouvrir", serde_json::json!({ "path": chemin }))?;
    if r["ok"] != serde_json::json!(true) {
        return Err(r["error"].as_str().map(str::to_string).unwrap_or_else(|| r.to_string()));
    }
    Ok(if r["result"].is_object() { r["result"].clone() } else { r })
}

/// What the command says of an opening, in the user's words (« dossier ouvert », « dépôt attaché »), never « atelier ».
pub fn describe_opening(r: &Value) -> String {
    let chemin = r["path"].as_str().unwrap_or_default();
    let cree = if r["created"] == serde_json::json!(true) { " (créé, avec un dépôt git neuf, sans distant)" } else { "" };
    let nom = Path::new(chemin).canonicalize().ok().and_then(|p| name_of_tree(&p).ok()).unwrap_or_else(|| chemin.to_string());
    format!("dossier ouvert : {chemin}{cree}\ndépôt attaché : {nom} — l'IDE et les agents de code le voient")
}

/// **Fermer le backend de l'arbre à l'hôte** (`POST /backend/close`) : la
/// base lâchée, avant [`remove_files`]. Le manifeste est canonisé : il doit
/// encore exister — `remove` ferme d'abord, déplace ensuite ; garder cet ordre.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub fn unregister(address: &str, manifest: &Path) -> Result<Value, String> {
    let client = crate::daemon_client::DaemonClient::connect(address, manifest, "code-tree", vec!["dev".into()])?;
    let r = client
        .op("/backend/close", serde_json::json!({ "manifest": std::fs::canonicalize(manifest).map_err(|e| e.to_string())? }))
        .map_err(|e| e.error);
    client.close();
    r
}

/// **A backend created from a shipped template** (the catalogue's brick 10d, 30 November 2026): `template` is one of
/// `templates/backends/<template>`; the backend is posed under `<config>/backends/<name>/templates` (the delivered tree
/// copied, as the atelier is), its base under `<data>/backends/<name>.rag3db`, its manifest's `name` set to `name`.
/// A name already taken is refused, never overwritten; an unknown template is refused with the list. Gives the
/// manifest's path.
pub fn create_backend(roots: &Roots, template: &str, name: &str) -> Result<PathBuf, String> {
    use serde_json::{json, Value};
    let identifier = !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && !name.starts_with(['-', '_']);
    if !identifier {
        return Err(format!("create_backend: « {name} » is not a backend name — lower case letters, digits, - and _, 64 at most"));
    }
    let gabarits = crate::builtin_templates::root()?;
    let templates = backend_template_names(&gabarits)?;
    if !templates.iter().any(|t| t == template) {
        return Err(format!("create_backend: no template « {template} »; the templates are {}", templates.join(", ")));
    }
    let parent = roots.config.join("backends");
    std::fs::create_dir_all(&parent).map_err(|e| format!("{} : {e}", parent.display()))?;
    let dossier = parent.join(name);
    // Never over another: the folder is made here or not at all, even with two creations at once.
    if let Err(e) = std::fs::create_dir(&dossier) {
        return Err(match e.kind() {
            std::io::ErrorKind::AlreadyExists => format!("create_backend: a backend « {name} » already exists at {} — it is never overwritten; choose another name", dossier.display()),
            _ => format!("{} : {e}", dossier.display()),
        });
    }
    let statut = std::process::Command::new("cp")
        .arg("-r")
        .arg(&gabarits)
        .arg(dossier.join("templates"))
        .status()
        .map_err(|e| format!("cp : {e}"))?;
    if !statut.success() {
        return Err(format!("the copy of the delivered templates to {} failed", dossier.display()));
    }
    let manifeste = dossier.join("templates/backends").join(template).join("backend.json");
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).map_err(|e| format!("{} : {e}", manifeste.display()))?)
        .map_err(|e| e.to_string())?;
    let bases = roots.data.join("backends");
    std::fs::create_dir_all(&bases).map_err(|e| format!("{} : {e}", bases.display()))?;
    m["name"] = json!(name);
    m["database"] = json!(bases.join(format!("{name}.rag3db")).display().to_string());
    if let Some(dir) = manifeste.parent() {
        crate::builtin_templates::link(dir, &mut m);
    }
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).map_err(|e| e.to_string())? + "\n")
        .map_err(|e| format!("{} : {e}", manifeste.display()))?;
    crate::builtin_templates::record(&manifeste, &format!("backends/{template}/backend.json"))?;
    Ok(manifeste)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **A backend is created from a shipped template, never over another** (brick 10d1, 30 November 2026): the
    /// template is copied under `<config>/backends/<name>`, its manifest names it and points to its own base under
    /// `<data>/backends`, and it loads; the same name again is refused and the first one left as it was; an unknown
    /// template is refused with the list of those that exist; a name that is not an identifier is refused.
    #[test]
    fn a_backend_is_created_from_a_template_never_over_another() {
        let cible = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
        let racine = cible.join("code-tree-tests").join("create-backend");
        let _ = std::fs::remove_dir_all(&racine);
        let roots = Roots { config: racine.join("config"), data: racine.join("data") };
        let manifest = create_backend(&roots, "notebook", "catalogue-vo").unwrap_or_else(|e| panic!("a backend is created: {e}"));
        assert!(manifest.starts_with(roots.config.join("backends/catalogue-vo")), "{}", manifest.display());
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
        assert_eq!(m["name"], Value::String("catalogue-vo".into()));
        assert_eq!(m["database"], Value::String(roots.data.join("backends/catalogue-vo.rag3db").display().to_string()));
        crate::backend::PreparedBackend::load(&manifest).unwrap_or_else(|e| panic!("the created backend loads: {e}"));
        std::fs::write(manifest.with_file_name("mark"), "first").unwrap();
        let e = create_backend(&roots, "notebook", "catalogue-vo").expect_err("a name already taken");
        assert!(e.contains("catalogue-vo") && e.contains("exist"), "{e}");
        assert_eq!(std::fs::read_to_string(manifest.with_file_name("mark")).unwrap(), "first", "never overwritten");
        let e = create_backend(&roots, "nothing-such", "other").expect_err("an unknown template");
        assert!(e.contains("nothing-such") && e.contains("notebook") && e.contains("memory"), "the list of templates: {e}");
        let e = create_backend(&roots, "notebook", "../escape").expect_err("a name that is not an identifier");
        assert!(e.contains("../escape"), "{e}");
    }

    /// Un poste jouet : un `--from` avec son gabarit (celui du dépôt) et une
    /// base factice (des fichiers, pas une vraie base), sous le target (un
    /// système de fichiers qui sait le reflink, pas `/tmp`).
    fn poste(nom: &str) -> (Roots, PathBuf) {
        let cible = std::env::var_os("CARGO_TARGET_DIR").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"));
        let racine = cible.join("code-tree-tests").join(nom);
        let _ = std::fs::remove_dir_all(&racine);
        let roots = Roots { config: racine.join("config"), data: racine.join("data") };
        let gabarit = roots.config.join("code-lourd/templates");
        std::fs::create_dir_all(gabarit.parent().unwrap()).unwrap();
        copy(&PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("templates"), &gabarit, false).unwrap();
        std::fs::create_dir_all(&roots.data).unwrap();
        let base = roots.data.join("code-lourd.rag3db");
        let manifest = roots.manifest("code-lourd");
        let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifest).unwrap()).unwrap();
        m["database"] = Value::String(base.display().to_string());
        // Comme un arbre que `add` a posé : son `name` est son nom.
        m["name"] = Value::String("code-lourd".into());
        std::fs::write(&manifest, serde_json::to_string_pretty(&m).unwrap()).unwrap();
        std::fs::write(&base, b"base").unwrap();
        std::fs::write(PathBuf::from(format!("{}.wal", base.display())), b"journal").unwrap();
        std::fs::create_dir_all(PathBuf::from(format!("{}.fts", base.display()))).unwrap();
        std::fs::write(PathBuf::from(format!("{}.fts/segment", base.display())), b"plein texte").unwrap();
        let arbre = racine.join("arbres").join("rag3db-pk");
        std::fs::create_dir_all(&arbre).unwrap();
        // Un dépôt avec son identité : celle que prend le dépôt des déclarations.
        for args in [&["init", "-q"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"]] {
            git(&arbre, args).unwrap();
        }
        (roots, arbre)
    }

    /// **Une base posée depuis une base aux copies périmées sert les gabarits du binaire** (le banc, 20 novembre 2026 :
    /// les hôtes de Lucie servaient la fusion du 11 octobre, `search_workspace.mmd` copié sans `exact_name`, et les bases
    /// posées depuis elles héritaient de ces copies). La copie de `--from` diffère du livré : la base neuve pointe quand
    /// même le livré, et la copie est gardée à côté, dite.
    #[test]
    fn add_points_the_builtin_template_even_when_from_holds_a_stale_copy() {
        let (roots, arbre) = poste("perimee");
        let copie = roots.config.join("code-lourd/templates/tools/search_workspace.mmd");
        let ancienne = std::fs::read_to_string(&copie).unwrap().replace(", exact_name='name'", "").replace(", exact_name_leaf='folds'", "");
        std::fs::write(&copie, &ancienne).unwrap();
        let a = add_files(&roots, &arbre, "code-lourd", None).unwrap();
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&a.manifest).unwrap()).unwrap();
        assert_eq!(
            m["tools"]["search_code"]["graph"], "builtin:tools/search_workspace.mmd",
            "the stale copy is not served: {}", m["tools"]["search_code"]
        );
        // The copy that differed is saved aside and named: nothing is lost.
        let remplacee = a.copies_replaced.iter().find(|(_, livre, _)| livre == "tools/search_workspace.mmd").expect("named in the report");
        assert!(remplacee.2.is_file(), "saved aside: {}", remplacee.2.display());
        assert!(std::fs::read_to_string(&remplacee.2).unwrap() == ancienne, "the saved copy is the stale one");
        // `--keep-copies`: a base that modified its copy on purpose keeps it.
        let arbre2 = arbre.parent().unwrap().join("rag3db-garde");
        std::fs::create_dir_all(&arbre2).unwrap();
        for args in [&["init", "-q"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"]] {
            git(&arbre2, args).unwrap();
        }
        let b = add_files_with(&roots, &arbre2, "code-lourd", Some("code-garde"), true).unwrap();
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&b.manifest).unwrap()).unwrap();
        assert_ne!(m["tools"]["search_code"]["graph"], "builtin:tools/search_workspace.mmd", "kept: {}", m["tools"]["search_code"]);
        assert!(b.copies_replaced.is_empty());
    }

    #[test]
    fn add_pose_le_manifeste_et_copie_la_base_de_from() {
        let (roots, arbre) = poste("add");
        let a = add_files(&roots, &arbre, "code-lourd", None).unwrap();
        assert_eq!(a.name, "code-rag3db-pk");
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&a.manifest).unwrap()).unwrap();
        assert_eq!(m["name"], "code-rag3db-pk");
        assert_eq!(m["database"], a.database.display().to_string());
        assert_eq!(m["workspace"]["root"], std::fs::canonicalize(&arbre).unwrap().display().to_string());
        assert_eq!(m["workspace"]["read_only"], false);
        // L'agent édite dans une tâche, jamais l'arbre principal ; l'humain
        // édite le principal dans l'IDE ; les commandes passent par la porte
        // du gabarit, dans une tâche seulement.
        assert_eq!(m["workspace"]["task_writes"], true);
        assert!(m["tools"].get("edit_file").is_some() && m["tools"].get("run_command").is_some(), "{}", m["tools"]);
        // La posture d'un projet neuf est auto depuis le 22 novembre 2026 (tout ce que le bac lance passe).
        assert_eq!(m["workspace"]["commands"], "auto");
        // Les déclarations dans un dépôt, à la racine de l'arbre inscrit.
        let racine = roots.config.join(&a.name);
        let log = std::process::Command::new("git").arg("-C").arg(&racine).args(["log", "--format=%s"]).output().unwrap();
        assert!(String::from_utf8_lossy(&log.stdout).starts_with("code-tree add code-rag3db-pk"), "{log:?}");
        let top = std::process::Command::new("git").arg("-C").arg(&racine).args(["rev-parse", "--show-toplevel"]).output().unwrap();
        assert_eq!(PathBuf::from(String::from_utf8_lossy(&top.stdout).trim()), racine.canonicalize().unwrap());
        assert_eq!(git(&racine, &["config", "--local", "user.email"]).unwrap(), "personne@example.org", "l'identité du dépôt de code");
        // Les gabarits identiques au livré sont désignés par leur nom : ils suivront le binaire.
        assert_eq!(m["tools"]["read_file"]["graph"], "builtin:tools/read.mmd", "{}", m["tools"]);
        assert_eq!(m["tools"]["list_files"]["graph"], "builtin:tools/list.mmd");
        assert_eq!(std::fs::read(&a.database).unwrap(), b"base");
        assert_eq!(std::fs::read(format!("{}.wal", a.database.display())).unwrap(), b"journal");
        assert_eq!(std::fs::read(format!("{}.fts/segment", a.database.display())).unwrap(), b"plein texte");
        assert_eq!(a.copied.len(), 3, "base, journal, plein texte : {:?}", a.copied);
        // Une seconde fois : refusé en le nommant, rien d'écrasé.
        let e = add_files(&roots, &arbre, "code-lourd", None).unwrap_err();
        assert!(e.contains("existe déjà") && e.contains("code-tree remove"), "{e}");
    }

    /// **`--from` d'un arbre dont le manifeste ne s'appelle pas backend.json** (ticket du 7
    /// novembre : celui de Lucie s'appelle `rag3db.json`) : par son nom comme par son chemin,
    /// l'arbre neuf s'inscrit, avec son manifeste au même nom.
    #[test]
    fn from_accepts_a_manifest_not_named_backend_json() {
        let (roots, arbre) = poste("from-rag3db-json");
        let ancien = roots.manifest("code-lourd");
        let renomme = ancien.with_file_name("rag3db.json");
        std::fs::rename(&ancien, &renomme).unwrap();
        let a = add_files(&roots, &arbre, "code-lourd", Some("code-par-nom")).expect("--from par le nom de l'arbre");
        assert!(a.manifest.ends_with("templates/backends/code/rag3db.json"), "{}", a.manifest.display());
        assert!(!a.manifest.with_file_name("backend.json").exists(), "aucun second manifeste");
        let m: Value = serde_json::from_str(&std::fs::read_to_string(&a.manifest).unwrap()).unwrap();
        assert_eq!(m["name"], "code-par-nom");
        assert_eq!(roots.source_manifest("code-par-nom").unwrap(), a.manifest, "l'arbre neuf se retrouve par son nom");
        let arbre2 = arbre.with_file_name("rag3db-pk-2");
        std::fs::create_dir_all(&arbre2).unwrap();
        for args in [&["init", "-q"][..], &["config", "user.name", "Personne Test"], &["config", "user.email", "personne@example.org"]] {
            git(&arbre2, args).unwrap();
        }
        let b = add_files(&roots, &arbre2, &renomme.display().to_string(), Some("code-par-chemin")).expect("--from par le chemin du manifeste");
        assert!(b.manifest.ends_with("rag3db.json"), "{}", b.manifest.display());
        let e = add_files(&roots, &arbre2, "code-absent", Some("x")).unwrap_err();
        assert!(e.contains("code-absent") && e.contains("database et tools"), "{e}");
    }

    #[test]
    fn as_donne_un_nom_stable() {
        let (roots, arbre) = poste("as");
        let a = add_files(&roots, &arbre, "code-lourd", Some("code-coeur")).unwrap();
        assert_eq!(a.name, "code-coeur");
        assert!(roots.manifest("code-coeur").exists());
        assert_eq!(a.database, roots.data.join("code-coeur.rag3db"));
    }

    #[test]
    fn remove_met_de_cote_sans_rien_effacer() {
        let (roots, arbre) = poste("remove");
        let a = add_files(&roots, &arbre, "code-lourd", None).unwrap();
        let r = remove_files(&roots, &a.name).unwrap();
        assert!(!roots.config.join(&a.name).exists() && !a.database.exists());
        assert!(r.aside.join("config/templates/backends/code/backend.json").exists());
        assert_eq!(std::fs::read(r.aside.join("code-rag3db-pk.rag3db")).unwrap(), b"base");
        assert!(r.aside.join("code-rag3db-pk.rag3db.fts/segment").exists());
        // La base de `from` est intacte.
        assert_eq!(std::fs::read(roots.data.join("code-lourd.rag3db")).unwrap(), b"base");
        assert!(remove_files(&roots, &a.name).unwrap_err().contains("pas de manifeste"));
    }

    #[test]
    fn le_nom_d_un_arbre() {
        assert_eq!(name_of_tree(Path::new("/x/rag3db-verrous-b2")).unwrap(), "code-rag3db-verrous-b2");
        assert_eq!(name_of_tree(Path::new("/x/code-lourd")).unwrap(), "code-lourd");
        assert_eq!(name_of_tree(Path::new("/x/a b")).unwrap(), "code-a-b");
    }
}

/// **La marque d'un worktree né de l'atelier** (open_branch l'a créé) : un fichier à côté
/// du manifeste de l'arbre inscrit, que rien ne relit au fil de l'eau (écrire le manifeste
/// d'un dépôt ouvert le ferait relire, et couper son index). L'atelier écrit un tel arbre
/// au nom de l'utilisatrice, sans question (décision de c7, 9 novembre 2026).
pub const MARQUE_DE_L_ATELIER: &str = "ouvert-par-l-atelier";

impl Roots {
    /// Le fichier qui marque l'arbre `name` comme né de l'atelier.
    pub fn marque_de_l_atelier(&self, name: &str) -> PathBuf {
        self.config.join(name).join(MARQUE_DE_L_ATELIER)
    }
}

/// **La racine d'un atelier posé neuf** (Lucie, 8 novembre 2026 au soir ; c7, 9 novembre) :
/// le dossier où l'atelier est lancé ; mais lancé « sans y avoir réfléchi », depuis le
/// dossier de l'utilisateur ou `/`, c'est `~/rw-code`, créé s'il manque. Un atelier déjà
/// posé garde la sienne (celle de Lucie est `$HOME` : « domaine tout mon home »).
pub fn racine_de_l_atelier(lance_depuis: &Path, home: &Path) -> PathBuf {
    let sans_fin = |p: &Path| PathBuf::from(p.to_string_lossy().trim_end_matches('/'));
    let (ici, maison) = (sans_fin(lance_depuis), sans_fin(home));
    if ici.as_os_str().is_empty() || ici == maison {
        home.join("rw-code")
    } else {
        lance_depuis.to_path_buf()
    }
}

/// **Pose the atelier** in `roots` if it is not there (`<config>/atelier/templates`, copied from the delivered template,
/// its base under `<data>/atelier.rag3db`), its root [`racine_de_l_atelier`] of `lance_depuis` — noted in the manifest
/// with the folder it was launched from. Shared by `rag3weaver-backend atelier` and the host, which poses it when a
/// folder is opened without one (21 November 2026). Gives the manifest's path, whether it was posed now (an atelier
/// already posed is left as it is), and the root posed (none without a home folder).
pub fn poser_l_atelier(roots: &Roots, lance_depuis: &Path, home: Option<&Path>) -> Result<(PathBuf, bool, Option<PathBuf>), String> {
    use serde_json::{json, Value};
    let dossier = roots.config.join("atelier");
    let manifeste = dossier.join("templates/backends/atelier/backend.json");
    if manifeste.is_file() {
        return Ok((manifeste, false, None));
    }
    std::fs::create_dir_all(&dossier).map_err(|e| format!("{} : {e}", dossier.display()))?;
    let gabarits = crate::builtin_templates::root()?;
    let statut = std::process::Command::new("cp")
        .arg("-r")
        .arg(&gabarits)
        .arg(dossier.join("templates"))
        .status()
        .map_err(|e| format!("cp : {e}"))?;
    if !statut.success() {
        return Err(format!("la copie du gabarit livré vers {} a échoué", dossier.display()));
    }
    let mut m: Value = serde_json::from_str(&std::fs::read_to_string(&manifeste).map_err(|e| format!("{} : {e}", manifeste.display()))?)
        .map_err(|e| e.to_string())?;
    std::fs::create_dir_all(&roots.data).map_err(|e| format!("{} : {e}", roots.data.display()))?;
    m["database"] = json!(roots.data.join("atelier.rag3db").display().to_string());
    // **La racine** (Lucie, 8 novembre 2026 au soir ; c7, 9 novembre) : le dossier où l'atelier est lancé ; depuis le
    // dossier de l'utilisateur ou `/`, `~/rw-code`, créé s'il manque. Le dossier de lancement est noté au manifeste.
    let mut racine_posee = None;
    if let Some(home) = home.filter(|h| !h.as_os_str().is_empty()) {
        let racine = racine_de_l_atelier(lance_depuis, home);
        std::fs::create_dir_all(&racine).map_err(|e| format!("{} : {e}", racine.display()))?;
        m["workspace"]["root"] = json!(racine.display().to_string());
        m["workspace"]["launched_from"] = json!(lance_depuis.display().to_string());
        racine_posee = Some(racine);
    }
    // Les copies identiques au livré le désignent par son nom (`builtin:`) : elles suivent chaque bâti ; le manifeste,
    // noté, suit à chaque ouverture par l'hôte.
    if let Some(dir) = manifeste.parent() {
        crate::builtin_templates::link(dir, &mut m);
    }
    std::fs::write(&manifeste, serde_json::to_string_pretty(&m).map_err(|e| e.to_string())? + "\n")
        .map_err(|e| format!("{} : {e}", manifeste.display()))?;
    crate::builtin_templates::record(&manifeste, "backends/atelier/backend.json")?;
    Ok((manifeste, true, racine_posee))
}

#[cfg(test)]
mod racine_de_l_atelier_tests {
    use super::racine_de_l_atelier;
    use std::path::Path;

    #[test]
    fn a_new_workshop_takes_the_folder_it_is_started_from_unless_home_or_root() {
        let home = Path::new("/home/lucie");
        assert_eq!(racine_de_l_atelier(Path::new("/home/lucie/projets/carte"), home), Path::new("/home/lucie/projets/carte"));
        assert_eq!(racine_de_l_atelier(home, home), Path::new("/home/lucie/rw-code"));
        assert_eq!(racine_de_l_atelier(Path::new("/home/lucie/"), home), Path::new("/home/lucie/rw-code"));
        assert_eq!(racine_de_l_atelier(Path::new("/"), home), Path::new("/home/lucie/rw-code"));
    }
}

/// **Where the host's data lives, folder by folder** (22 Nov 2026: e2e hosts opened the tasks of the real data
/// folder, and one wrote five tasks there). One source for every root: a root's own variable, else the data
/// folder, whose order is `RAG3WEAVER_DATA_DIR`, `RAG3WEAVER_DAEMON_DIR` (the witnesses' host folder), then the
/// user's (`$XDG_DATA_HOME/rag3weaver`, `~/.local/share/rag3weaver`). In service none is set: nothing moves.
#[derive(Debug, Clone, PartialEq)]
pub struct DataRoots {
    /// The code trees' bases, the register of granted roots, the user's title.
    pub data: PathBuf,
    /// The teammates' tasks (`RAG3WEAVER_TACHES_DIR`).
    pub tasks: PathBuf,
    /// The chat sessions (`RAG3WEAVER_CHATS_DIR`).
    pub chats: PathBuf,
    /// The runs' journal (`RAG3WEAVER_RUNS_DIR`).
    pub runs: PathBuf,
}

/// [`DataRoots`] read from `get` (the environment, or a witness's table).
pub fn data_roots_with(get: &dyn Fn(&str) -> Option<std::ffi::OsString>) -> DataRoots {
    let var = |k: &str| get(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    let home = var("HOME").unwrap_or_else(std::env::temp_dir);
    let data = var("RAG3WEAVER_DATA_DIR")
        .or_else(|| var("RAG3WEAVER_DAEMON_DIR"))
        .unwrap_or_else(|| var("XDG_DATA_HOME").unwrap_or_else(|| home.join(".local/share")).join("rag3weaver"));
    let tasks = var("RAG3WEAVER_TACHES_DIR").unwrap_or_else(|| data.join("taches"));
    // Beside a tasks folder given on its own, as before; else in the data folder.
    let chats = var("RAG3WEAVER_CHATS_DIR").unwrap_or_else(|| match var("RAG3WEAVER_TACHES_DIR") {
        Some(t) => t.parent().map(|p| p.join("chats")).unwrap_or_else(|| data.join("chats")),
        None => data.join("chats"),
    });
    let runs = var("RAG3WEAVER_RUNS_DIR").unwrap_or_else(|| data.join("runs"));
    DataRoots { data, tasks, chats, runs }
}

/// [`DataRoots`] of this process's environment.
pub fn data_roots() -> DataRoots {
    data_roots_with(&|k| std::env::var_os(k))
}


/// The same inventory drives creation and its read-only discovery surface.
fn backend_template_names(root: &Path) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = std::fs::read_dir(root.join("backends"))
        .map_err(|e| format!("{} : {e}", root.display()))?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().join("backend.json").is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    names.sort();
    Ok(names)
}

/// No source path supplied by the caller: creation's delivered source only.
#[cfg(all(feature = "daemon", feature = "rag3db-native"))]
pub(crate) fn backend_templates(query: Option<&str>, template: Option<&str>, path: Option<&str>) -> Result<serde_json::Value, String> {
    backend_templates_at(&crate::builtin_templates::root()?, query, template, path)
}

#[cfg(any(test, all(feature = "daemon", feature = "rag3db-native")))]
fn template_contract(root: &Path, template: &str, path: &str) -> Result<String, String> {
    use std::io::Read;
    if path.is_empty() || !Path::new(path).components().all(|c| matches!(c, std::path::Component::Normal(_))) {
        return Err("template contract: path must be relative, without parent components".into());
    }
    let source = root.canonicalize().map_err(|e| e.to_string())?;
    let file = root.join("backends").join(template).join(path).canonicalize().map_err(|e| format!("template {template}/{path}: {e}"))?;
    if !file.starts_with(&source) || !file.is_file() {
        return Err("template contract: file outside the delivered source or not a regular file".into());
    }
    let mut bytes = Vec::new();
    std::fs::File::open(&file).map_err(|e| e.to_string())?.take(262_145).read_to_end(&mut bytes).map_err(|e| e.to_string())?;
    if bytes.len() > 262_144 { return Err("template contract: file exceeds 262144 bytes; not truncated".into()); }
    String::from_utf8(bytes).map_err(|e| format!("template contract is not UTF-8: {e}"))
}

#[cfg(any(test, all(feature = "daemon", feature = "rag3db-native")))]
fn backend_templates_at(root: &Path, query: Option<&str>, template: Option<&str>, path: Option<&str>) -> Result<serde_json::Value, String> {
    use serde_json::json;
    let names = backend_template_names(root)?;
    if let Some(template) = template {
        if query.is_some() { return Err("template contract: use query for discovery OR template for reading".into()); }
        if !names.iter().any(|name| name == template) { return Err(format!("unknown template {template}; available: {}", names.join(", "))); }
        let path = path.unwrap_or("backend.json");
        return Ok(json!({"template":template, "path":path, "content":template_contract(root, template, path)?, "source":"create_backend"}));
    }
    if path.is_some() { return Err("template contract: path requires a template returned by discovery".into()); }
    let mut matches = Vec::new();
    for name in names {
        let found = match query {
            None => true,
            Some(query) => {
                let manifest = template_contract(root, &name, "backend.json")?;
                let readme_path = root.join("backends").join(&name).join("README.md");
                let readme = if readme_path.try_exists().map_err(|e| e.to_string())? { template_contract(root, &name, "README.md")? } else { String::new() };
                format!("{name}\n{manifest}\n{readme}").to_lowercase().contains(&query.to_lowercase())
            }
        };
        if found { matches.push(name); }
    }
    Ok(json!({"templates":matches, "source":"create_backend"}))
}

#[cfg(test)]
mod template_discovery_tests {
    use super::*;

    #[test]
    fn a_new_template_is_discovered_from_data_without_updating_examples() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path();
        std::fs::create_dir(root.join("backends")).unwrap();
        assert_eq!(backend_templates_at(root, None, None, None).unwrap()["templates"], serde_json::json!([]));
        let name = format!("new-{}", blake3::hash(root.as_os_str().as_encoded_bytes()).to_hex());
        let folder = root.join("backends").join(&name);
        std::fs::create_dir(&folder).unwrap();
        let manifest = serde_json::json!({"name":name,"tools":{"custom_reader":{"graph":"reader.mmd"}}});
        std::fs::write(folder.join("backend.json"), manifest.to_string()).unwrap();
        std::fs::write(folder.join("README.md"), "an otherwise unknown capability: amber-orchard").unwrap();
        assert_eq!(backend_templates_at(root, None, None, None).unwrap()["templates"], serde_json::json!([name]));
        assert_eq!(backend_template_names(root).unwrap(), vec![name.clone()]);
        assert_eq!(backend_templates_at(root, Some("AMBER-ORCHARD"), None, None).unwrap()["templates"], serde_json::json!([name]));
        let read = backend_templates_at(root, None, Some(&name), None).unwrap();
        assert_eq!(serde_json::from_str::<serde_json::Value>(read["content"].as_str().unwrap()).unwrap(), manifest);
        std::fs::write(folder.join("README.md"), "now a different capability: indigo-bridge").unwrap();
        assert_eq!(backend_templates_at(root, Some("amber-orchard"), None, None).unwrap()["templates"], serde_json::json!([]));
        assert_eq!(backend_templates_at(root, Some("indigo-bridge"), None, None).unwrap()["templates"], serde_json::json!([name]));
    }

    #[test]
    fn shipped_local_routes_example_is_discovered_and_read_with_its_contract() {
        let root = crate::builtin_templates::root().unwrap();
        let found = backend_templates_at(&root, Some("routes"), None, None).unwrap();
        assert!(found["templates"].as_array().unwrap().iter().any(|n| n == "notebook"), "{found}");
        let read = |path| backend_templates_at(&root, None, Some("notebook"), Some(path)).unwrap()["content"].as_str().unwrap().to_string();
        let doc = read("README.md");
        assert!(doc.contains("examples/local-read.routes.json"));
        assert!(doc.contains("examples/note.html"));
        assert!(doc.contains("boucle locale"));
        let fragment: serde_json::Value = serde_json::from_str(&read("examples/local-read.routes.json")).unwrap();
        let routes: std::collections::BTreeMap<String, crate::routes::RouteDecl> = serde_json::from_value(fragment["routes"].clone()).unwrap();
        assert_eq!(routes.len(), 2);
        assert_eq!(routes["GET /note"].tool, "get_note");
        assert_eq!(routes["GET /note"].view.as_deref(), Some("note.html"));
        assert_eq!(routes["GET /note.json"].tool, "get_note");
        assert!(routes["GET /note.json"].view.is_none());
        let manifest: serde_json::Value = serde_json::from_str(&read("backend.json")).unwrap();
        assert_eq!(manifest["tools"]["get_note"]["bindings"]["entity"], "Note");
        let graph = read("graphs/get.mmd");
        assert!(graph.contains("action='get'"));
        assert!(graph.contains("%% result: read.record"));
        let temp = tempfile::tempdir().unwrap();
        std::fs::create_dir(temp.path().join("views")).unwrap();
        std::fs::write(temp.path().join("views/note.html"), read("examples/note.html")).unwrap();
        let routes = crate::routes::Routes::load(&routes, temp.path(), &|name| name == "get_note").unwrap();
        let (_, _, path) = routes.find("GET", "/note").unwrap();
        let request = crate::routes::RouteRequest { method:"GET".into(), path:"/note".into(), query:vec![("record".into(), r#"{"key":"one"}"#.into())], ..Default::default() };
        let schema = serde_json::json!({"properties":{"record":{"type":"object"}}});
        let args = crate::routes::arguments(&request, path, Some(&schema)).unwrap();
        assert_eq!(args["record"], serde_json::json!({"key":"one"}));
        let rendered = routes.render("note.html", &serde_json::json!({"result":{"key":"one","text":"A < B"}, "arguments":args})).unwrap();
        assert!(rendered.contains("<h1>one</h1>"), "{rendered}");
        assert!(rendered.contains("A &lt; B"), "{rendered}");
        assert!(routes.find("GET", "/unpublished").is_err());
    }

    #[test]
    fn template_reads_refuse_unknown_paths_escapes_and_unbounded_content() {
        let d = tempfile::tempdir().unwrap();
        let root = d.path().join("source");
        let folder = root.join("backends/plain");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("backend.json"), "{}").unwrap();
        for (template,path) in [("missing","backend.json"),("plain","../backend.json"),("plain","/etc/passwd"),("plain","missing"),("plain","")] {
            assert!(backend_templates_at(&root,None,Some(template),Some(path)).is_err());
        }
        assert!(backend_templates_at(&root,None,None,Some("backend.json")).is_err());
        assert!(backend_templates_at(&root,Some("x"),Some("plain"),None).is_err());
        std::fs::write(folder.join("large"), vec![b'x';262_145]).unwrap();
        assert!(backend_templates_at(&root,None,Some("plain"),Some("large")).unwrap_err().contains("not truncated"));
        std::fs::write(folder.join("invalid"), [255]).unwrap();
        assert!(backend_templates_at(&root,None,Some("plain"),Some("invalid")).is_err());
        #[cfg(unix)] {
            std::fs::write(d.path().join("outside"), "not public").unwrap();
            std::os::unix::fs::symlink(d.path().join("outside"), folder.join("link")).unwrap();
            assert!(backend_templates_at(&root,None,Some("plain"),Some("link")).is_err());
        }
    }
}
