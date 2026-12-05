//! `read` et `grep` : les deux outils qu'un agent de code utilise le plus,
//! **sur une source de fichiers**, jamais sur un chemin de disque — un dépôt
//! distant n'a pas de disque, il a un instantané, un commit, une API.
//!
//! Le graphe **annote**, il ne cherche pas : un `grep` parcourt la source et
//! rapproche chaque `(fichier, ligne)` du scope le plus étroit qui la
//! contient ; un `read` compare le hash du contenu à celui que `File` porte,
//! et sait quand l'index est périmé.
//!
//! Formats retenus de l'ancienne version (docs de ragforge, relues le 25 août
//! 2026) : préfixe de ligne `00042| ` à largeur fixe, pied de page qui dit
//! l'appel suivant, tableau `| File | Line | Scope | Match |`, markdown par
//! défaut, plafonds côté serveur avec `total_found` **et** `returned`.

mod grep_symbols;

use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::catalog::Catalog;
use crate::code::{FILE, SCOPE, SKIPPED_DIRS};
use crate::connection::CypherValue;

/// Clé du service `Arc<dyn FileSource>`.
pub const FILE_SOURCE_SERVICE: &str = "file_source";

pub const DEFAULT_READ_LIMIT: usize = 200;
pub const MAX_READ_LIMIT: usize = 2000;
pub const MAX_LINE_CHARS: usize = 2000;
pub const DEFAULT_GREP_LIMIT: usize = 50;
pub const MAX_GREP_LIMIT: usize = 500;
/// **Above this many matching lines, `grep_files` refuses** (P2, Algareth's empirical runs of 16 November 2026:
/// `agent`, `manifest` and `/nom` matched 4 800 to 5 100 lines, 12 KiB of context, before the agent narrowed).
/// The grep node's default; twice [`MAX_GREP_LIMIT`]. `0` never refuses.
pub const DEFAULT_GREP_REFUSAL: usize = 1_000;
pub const MAX_CONTEXT_LINES: usize = 5;
/// Voisins rendus par scope quand `grep` suit une relation.
pub const DEFAULT_RELATION_LIMIT: usize = 5;
pub const MAX_RELATION_LIMIT: usize = 20;
pub const MAX_MATCH_CHARS: usize = 200;
/// Au-delà, un fichier n'est pas lu par `grep` (binaire ou généré).
pub const MAX_GREP_FILE_BYTES: usize = 2 * 1024 * 1024;

// ─── FileSource ──────────────────────────────────────────────────────────────

/// D'où viennent les fichiers, et comment on les lit. Les chemins sont
/// **relatifs et virtuels** partout : dans la base, dans les outils, dans les
/// réponses au modèle.
/// A byte stream belongs to the same authority as its FileSource. Consumers
/// must enforce finite read/seek budgets; it is not permission to open a path.
pub trait ByteStream: std::io::Read + std::io::Seek + Send {
    /// Refuse Changed when the source's occurrence/version no longer matches.
    fn check_current(&self) -> Result<(), String>;
}
/// An owned in-memory snapshot has no mutable external handle.
impl ByteStream for std::io::Cursor<Vec<u8>> {
    fn check_current(&self) -> Result<(), String> { Ok(()) }
}

struct WorkingTreeBytes {
    file: std::fs::File,
    path: PathBuf,
    version: std::fs::Metadata,
}
impl std::io::Read for WorkingTreeBytes {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        std::io::Read::read(&mut self.file, buf)
    }
}
impl std::io::Seek for WorkingTreeBytes {
    fn seek(&mut self, pos: std::io::SeekFrom) -> std::io::Result<u64> {
        std::io::Seek::seek(&mut self.file, pos)
    }
}
fn same_byte_version(a: &std::fs::Metadata, b: &std::fs::Metadata) -> bool {
    if a.len() != b.len() || a.modified().ok() != b.modified().ok() { return false; }
    #[cfg(unix)] {
        use std::os::unix::fs::MetadataExt;
        if a.dev() != b.dev() || a.ino() != b.ino() || a.ctime() != b.ctime() || a.ctime_nsec() != b.ctime_nsec() { return false; }
    }
    true
}
impl ByteStream for WorkingTreeBytes {
    fn check_current(&self) -> Result<(), String> {
        let changed = || format!("Changed: {} changed during authorized byte reading", self.path.display());
        let fd = self.file.metadata().map_err(|_| changed())?;
        let path = std::fs::metadata(&self.path).map_err(|_| changed())?;
        if !same_byte_version(&self.version, &fd) || !same_byte_version(&self.version, &path) {
            return Err(changed());
        }
        Ok(())
    }
}

/// Absence of capability is distinct from absence of a file. Text-only sources
/// must not reconstruct original bytes from a String or fall back to local disk.
pub enum ByteRead {
    Unavailable,
    Missing,
    Stream(Box<dyn ByteStream>),
}

pub trait FileSource: Send + Sync {
    /// Identité de la source : `worktree:<racine>`, `snapshot:<étiquette>`,
    /// demain `git:<sha>`. C'est ce que `File.cursor` porte.
    fn cursor(&self) -> String;
    /// Chemins relatifs, triés.
    fn list(&self) -> Result<Vec<String>, String>;
    /// `None` si le chemin n'existe pas dans la source.
    fn read(&self, path: &str) -> Result<Option<String>, String>;
    /// An already-authorized fresh stream positioned at zero. The optional
    /// capability is unavailable by default, including text snapshots/projections.
    fn open_bytes(&self, _path: &str) -> Result<ByteRead, String> {
        Ok(ByteRead::Unavailable)
    }

    /// Écrit (crée ou remplace). Une source en lecture seule rend `Err`.
    fn write(&self, _path: &str, _content: &str) -> Result<(), String> {
        Err(format!("{} is read-only", self.cursor()))
    }
    /// When the file was last modified, for a source on disk (`glob`'s `sort: mtime`, 2 December 2026); `None` for a
    /// source that has no such time (a snapshot, a commit).
    /// The size of a file in bytes, without reading it (5 December 2026: the masses of `list_files` and `grep_files`).
    /// `None`: unknown to this source.
    fn size(&self, _path: &str) -> Option<u64> {
        None
    }
    fn modified(&self, _path: &str) -> Option<std::time::SystemTime> {
        None
    }
}

fn check_relative(path: &str) -> Result<(), String> {
    // Les deux séparateurs : `..\x` ne doit pas passer le contrôle du texte.
    if path.is_empty() || Path::new(path).is_absolute() || path.split(['/', '\\']).any(|c| c == "..") {
        return Err(format!("path must be relative to the source and without '..': {path}"));
    }
    Ok(())
}

/// Le chemin complet d'un fichier du workspace, **réellement** sous la
/// racine : un lien symbolique dont la cible canonisée sort de la racine
/// n'est ni lu ni écrit à travers — le produit cloud charge des dépôts
/// inconnus, et un lien vers `/etc/…` sortirait par la lecture puis par
/// l'index. `check_relative` garde le texte (`..`, absolu) ; ici c'est le
/// disque qui décide : le maillon existant le plus profond, canonisé, doit
/// rester sous la racine canonisée — la canonisation résout toute la chaîne
/// de liens d'un coup. Un chemin dont rien n'existe ne détourne rien.
fn full_path_within(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let full = root.join(rel);
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    let mut link = full.as_path();
    while link != root {
        // `symlink_metadata` d'abord : un lien **mort** existe sans que sa
        // cible existe, et `canonicalize` ne sait rien en dire — mais une
        // écriture le suivrait et **créerait** la cible, hors du projet.
        // Strict : un agent n'a aucune raison d'écrire à travers un lien mort.
        if let Ok(meta) = link.symlink_metadata() {
            match link.canonicalize() {
                Ok(canon) if canon.starts_with(&root_canon) => break,
                Ok(_) => {
                    return Err(format!(
                        "'{rel}' traverse un lien symbolique qui sort du projet — hors de portée"
                    ));
                }
                Err(_) if meta.file_type().is_symlink() => {
                    return Err(format!(
                        "'{rel}' traverse un lien symbolique mort — hors de portée"
                    ));
                }
                Err(e) => return Err(format!("'{rel}' : {e}")),
            }
        }
        match link.parent() {
            Some(parent) => link = parent,
            None => break,
        }
    }
    Ok(full)
}

/// **La règle des secrets** : un chemin qui ressemble à un secret ne part ni
/// dans l'index ni dans une liste de fichiers. Rend la raison, nommée. Une
/// seule liste pour tout le crate — l'estimation d'une indexation la reprend.
/// Les gabarits (`.env.example`, `.env.sample`, `.env.template`) en sont
/// exclus : ils documentent, ils ne contiennent rien.
pub fn probable_secret(path: &str) -> Option<&'static str> {
    let nom = path.rsplit('/').next().unwrap_or(path);
    let bas = nom.to_ascii_lowercase();
    let gabarit = [".example", ".sample", ".template", ".dist"].iter().any(|s| bas.ends_with(s));
    if (bas == ".env" || bas.starts_with(".env.")) && !gabarit {
        return Some("fichier d'environnement (.env)");
    }
    if [".pem", ".key", ".p12", ".pfx", ".jks", ".keystore"].iter().any(|s| bas.ends_with(s)) {
        return Some("clé ou certificat privé");
    }
    if ["id_rsa", "id_dsa", "id_ecdsa", "id_ed25519"].iter().any(|k| bas == *k || (bas.starts_with(k) && !bas.ends_with(".pub"))) {
        return Some("clé SSH privée");
    }
    if [".netrc", ".npmrc", ".pypirc", "credentials.json", "service-account.json"].contains(&bas.as_str()) {
        return Some("fichier d'identifiants");
    }
    None
}

/// L'arbre de travail : le disque, sous une racine.
///
/// **Ce qu'il liste** (3 octobre 2026) : par défaut, les fichiers que les
/// règles d'exclusion du dossier ne retirent pas, comme ripgrep — `.gitignore`
/// (dans un dépôt git), `.ignore`, `.git/info/exclude`, l'exclusion globale de
/// git. Les fichiers cachés **en sont** (`.github/`, `.cargo/` : ce qu'un agent
/// de code vient chercher), `.git/` jamais ; les **secrets probables** sont
/// écartés par une règle nommée ([`probable_secret`]), pas par l'effet de bord
/// « caché », et [`WorkingTree::list_with_exclusions`] dit lesquels. Les
/// fichiers neufs pas encore ajoutés à git en sont : un agent qui vient d'en
/// créer un doit le retrouver. Mesuré sur ce dépôt : 278 759 fichiers retenus
/// sans les règles, contre 6 113 suivis par git — les builds, les cibles, les
/// données. Un dossier sans git ni `.ignore` prend tout, sauf les secrets
/// probables. [`WorkingTree::all_files`] reprend la marche sans règles.
pub struct WorkingTree {
    root: PathBuf,
    all_files: bool,
    /// Le nom de source d'une racine déclarée à côté d'une autre dans la même
    /// base ([`crate::workspace_path::worktree_name`]). `None` : la source
    /// locale, `file`.
    source_name: Option<String>,
}

impl WorkingTree {
    pub fn new(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into(), all_files: false, source_name: None }
    }
    /// **Une racine sous un nom de source** : une base n'a qu'une racine
    /// locale (`file`), et l'identité d'un fichier est relative à sa racine ;
    /// une seconde racine dans la même base se déclare donc sous un nom, qui
    /// devient son `source` (décision du 11 octobre 2026). Curseur :
    /// `worktree@<nom>:<racine>`.
    pub fn named(mut self, source_name: impl Into<String>) -> Self {
        let nom = source_name.into();
        self.source_name = (!nom.is_empty()).then_some(nom);
        self
    }
    /// Tout prendre, sans les règles d'exclusion ni le filtre du caché —
    /// seulement les dossiers de `SKIPPED_DIRS` et les dossiers cachés, comme
    /// avant le 3 octobre 2026.
    pub fn all_files(mut self) -> Self {
        self.all_files = true;
        self
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
}

impl WorkingTree {
    /// La marche avec les règles d'exclusion (crate `ignore`, celui de
    /// ripgrep), plus `SKIPPED_DIRS` et `.git/` ; rend aussi ce que la règle
    /// des secrets a écarté, avec sa raison — pour qu'une estimation dise
    /// « 3 écartés : secrets probables » plutôt que rien.
    /// La racine a disparu (un worktree effacé, un disque démonté) : le refus
    /// qui la nomme, au lieu d'une erreur d'entrée-sortie brute.
    fn missing_root(&self) -> Option<String> {
        (!self.root.is_dir()).then(|| {
            format!(
                "racine du workspace absente : {} — le dossier a été effacé ou déplacé ; rouvrez le backend sur une racine qui existe",
                self.root.display()
            )
        })
    }

    pub fn list_with_exclusions(&self) -> Result<(Vec<String>, Vec<(String, &'static str)>), String> {
        // Une racine disparue (un worktree effacé) se dit en la nommant,
        // pas en « IO error … No such file or directory ».
        if let Some(absente) = self.missing_root() {
            return Err(absente);
        }
        let mut out = Vec::new();
        let mut ecartes = Vec::new();
        let root_canon = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());
        let walker = ignore::WalkBuilder::new(&self.root)
            .hidden(false)
            .filter_entry(|e| {
                let nom = e.file_name().to_string_lossy();
                !(e.file_type().is_some_and(|t| t.is_dir()) && (nom == ".git" || SKIPPED_DIRS.contains(&nom.as_ref())))
            })
            .build();
        for entry in walker {
            let entry = entry.map_err(|e| format!("{}: {e}", self.root.display()))?;
            let path = entry.path();
            let rel = crate::workspace_path::relative_or_slash(&self.root, path);
            // La marche ne suit pas les liens : ils arrivent ici comme liens,
            // et c'est leur cible canonisée qui décide. Sous la racine, un
            // lien-fichier est un fichier du projet ; dehors, il est écarté
            // avec sa raison — l'estimation le comptera, comme un secret
            // probable. (Un lien-dossier interne n'est pas parcouru : le
            // chargement des sources ne le suit pas non plus.)
            if entry.path_is_symlink() {
                match path.canonicalize() {
                    Ok(canon) if canon.starts_with(&root_canon) => {
                        if canon.is_file() {
                            match probable_secret(&rel) {
                                Some(raison) => ecartes.push((rel, raison)),
                                None => out.push(rel),
                            }
                        }
                    }
                    Ok(_) => ecartes.push((rel, "lien symbolique hors du projet")),
                    // Un lien mort ne montre rien : rien à lister.
                    Err(_) => {}
                }
                continue;
            }
            if entry.file_type().is_some_and(|t| t.is_file()) {
                match probable_secret(&rel) {
                    Some(raison) => ecartes.push((rel, raison)),
                    None => out.push(rel),
                }
            }
        }
        out.sort();
        ecartes.sort();
        Ok((out, ecartes))
    }

    fn list_respecting_rules(&self) -> Result<Vec<String>, String> {
        Ok(self.list_with_exclusions()?.0)
    }
}

impl FileSource for WorkingTree {
    fn size(&self, path: &str) -> Option<u64> {
        full_path_within(&self.root, path).ok().and_then(|p| std::fs::metadata(p).ok()).filter(|m| m.is_file()).map(|m| m.len())
    }
    fn modified(&self, path: &str) -> Option<std::time::SystemTime> {
        full_path_within(&self.root, path).ok().and_then(|p| std::fs::metadata(p).and_then(|m| m.modified()).ok())
    }
    fn cursor(&self) -> String {
        match &self.source_name {
            Some(nom) => format!("worktree@{nom}:{}", self.root.display()),
            None => format!("worktree:{}", self.root.display()),
        }
    }
    fn list(&self) -> Result<Vec<String>, String> {
        if let Some(absente) = self.missing_root() {
            return Err(absente);
        }
        if !self.all_files {
            return self.list_respecting_rules();
        }
        fn walk(dir: &Path, root: &Path, root_canon: &Path, out: &mut Vec<String>) -> std::io::Result<()> {
            for entry in std::fs::read_dir(dir)? {
                let entry = entry?;
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_string();
                // `is_dir`/`is_file` suivent les liens : un lien sortant
                // serait listé. La cible canonisée décide, comme dans la
                // marche par défaut — et un lien-dossier n'est pas parcouru.
                if entry.file_type()?.is_symlink() {
                    if let Ok(canon) = path.canonicalize() {
                        if canon.starts_with(root_canon) && canon.is_file() {
                            out.push(crate::workspace_path::relative_or_slash(root, &path));
                        }
                    }
                    continue;
                }
                if path.is_dir() {
                    if SKIPPED_DIRS.contains(&name.as_str()) || name.starts_with('.') {
                        continue;
                    }
                    walk(&path, root, root_canon, out)?;
                } else if path.is_file() {
                    out.push(crate::workspace_path::relative_or_slash(root, &path));
                }
            }
            Ok(())
        }
        let mut out = Vec::new();
        let root_canon = self.root.canonicalize().unwrap_or_else(|_| self.root.clone());
        walk(&self.root, &self.root, &root_canon, &mut out).map_err(|e| format!("{}: {e}", self.root.display()))?;
        out.sort();
        Ok(out)
    }
    fn open_bytes(&self, path: &str) -> Result<ByteRead, String> {
        check_relative(path)?;
        let full = full_path_within(&self.root, path)?;
        if crate::commande::secret_file(path) {
            return Err(crate::commande::secret_refusal(path));
        }
        match std::fs::File::open(&full) {
            Ok(file) => {
                let version = file.metadata().map_err(|e| format!("{}: {e}", full.display()))?;
                if !version.is_file() { return Err(format!("{}: byte source must be a regular file", full.display())); }
                Ok(ByteRead::Stream(Box::new(WorkingTreeBytes { file, path: full, version })))
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(ByteRead::Missing),
            Err(e) => Err(format!("{}: {e}", full.display())),
        }
    }
    fn read(&self, path: &str) -> Result<Option<String>, String> {
        check_relative(path)?;
        let full = full_path_within(&self.root, path)?;
        match std::fs::read(&full) {
            Ok(bytes) => Ok(Some(String::from_utf8_lossy(&bytes).into_owned())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", full.display())),
        }
    }
    /// Écriture atomique : fichier temporaire à côté, puis renommage — un
    /// lecteur concurrent voit l'ancien ou le nouveau, jamais un mélange. Le
    /// temporaire a un nom unique (deux écritures du même fichier ne se marchent
    /// pas dessus), prend le mode de l'ancien fichier (un script `+x` le reste),
    /// est rendu durable (`fsync`) avant le renommage, et s'efface sur une erreur
    /// (ticket du 13 novembre 2026, une écriture de l'atelier perd le mode du fichier).
    fn write(&self, path: &str, content: &str) -> Result<(), String> {
        use std::io::Write;
        static SUIVANT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        check_relative(path)?;
        let full = full_path_within(&self.root, path)?;
        let parent = full.parent().map(Path::to_path_buf).unwrap_or_else(|| self.root.clone());
        std::fs::create_dir_all(&parent).map_err(|e| format!("{}: {e}", parent.display()))?;
        let nom = full.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let n = SUIVANT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let tmp = parent.join(format!(".{nom}.rag3weaver-{}-{n}.tmp", std::process::id()));
        let ecrire = || -> Result<(), String> {
            let mut f = std::fs::File::create(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
            f.write_all(content.as_bytes()).map_err(|e| format!("{}: {e}", tmp.display()))?;
            if let Ok(ancien) = std::fs::metadata(&full) {
                std::fs::set_permissions(&tmp, ancien.permissions()).map_err(|e| format!("{}: {e}", tmp.display()))?;
            }
            f.sync_all().map_err(|e| format!("{}: {e}", tmp.display()))?;
            std::fs::rename(&tmp, &full).map_err(|e| format!("{}: {e}", full.display()))?;
            if let Ok(d) = std::fs::File::open(&parent) {
                let _ = d.sync_all();
            }
            Ok(())
        };
        let r = ecrire();
        if r.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        r
    }
}

/// Des contenus déjà récupérés — un dépôt distant après téléchargement, une
/// fixture de test. Aucun disque.
pub struct Snapshot {
    label: String,
    files: std::sync::RwLock<BTreeMap<String, String>>,
}

impl Snapshot {
    pub fn new(label: impl Into<String>, files: impl IntoIterator<Item = (String, String)>) -> Self {
        Self { label: label.into(), files: std::sync::RwLock::new(files.into_iter().collect()) }
    }
    pub fn insert(&self, path: impl Into<String>, content: impl Into<String>) {
        self.files.write().unwrap().insert(path.into(), content.into());
    }
    /// Retire un fichier — sa suppression, pour un instantané.
    pub fn remove(&self, path: &str) {
        self.files.write().unwrap().remove(path);
    }
}

impl FileSource for Snapshot {
    fn cursor(&self) -> String {
        format!("snapshot:{}", self.label)
    }
    fn list(&self) -> Result<Vec<String>, String> {
        Ok(self.files.read().unwrap().keys().cloned().collect())
    }
    fn read(&self, path: &str) -> Result<Option<String>, String> {
        Ok(self.files.read().unwrap().get(path).cloned())
    }
    fn size(&self, path: &str) -> Option<u64> {
        self.files.read().unwrap().get(path).map(|t| t.len() as u64)
    }
    /// Un instantané s'édite en mémoire — c'est ce qu'un dépôt distant
    /// modifié localement avant d'être poussé est.
    fn write(&self, path: &str, content: &str) -> Result<(), String> {
        check_relative(path)?;
        self.files.write().unwrap().insert(path.to_string(), content.to_string());
        Ok(())
    }
}

// ─── Le graphe qui annote ────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ScopeRef {
    pub name: String,
    pub scope_type: String,
    pub start_line: usize,
    pub end_line: usize,
    /// L'identité du scope dans le graphe, quand il y est.
    ///
    /// `None` pour un scope analysé à la volée — un fichier lu hors index a
    /// des scopes réels, mais aucun voisin : on ne peut pas suivre une
    /// relation depuis quelque chose qui n'est pas dans le graphe, et le dire
    /// vaut mieux que de rendre vide.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uuid: Option<String>,
}

impl ScopeRef {
    pub fn lines(&self) -> String {
        format!("{}-{}", self.start_line, self.end_line)
    }
}

/// Une colonne d'une ligne rendue par le catalogue, sous ses trois formes :
/// `name`, `n.name` (projection), ou dans le nœud entier `{"n": {…}}` que
/// rend `Catalog::get`.
fn col<'a>(row: &'a BTreeMap<String, CypherValue>, name: &str) -> Option<&'a CypherValue> {
    if let Some(v) = row.get(name) {
        return Some(v);
    }
    if let Some((_, v)) = row.iter().find(|(k, _)| k.rsplit('.').next() == Some(name)) {
        return Some(v);
    }
    row.values().find_map(|v| match v {
        CypherValue::Map(m) => m.get(name),
        _ => None,
    })
}

/// L'identité d'un fichier que l'agent nomme relativement à sa source :
/// `(source, chemin relatif à la racine, en « / »)` — la même que la synchro
/// range (`code::analyze_in_project`), par la même normalisation
/// ([`crate::workspace_path::slash`]). Ce que l'agent tape (`src\a.rs`,
/// `./src/a.rs`) désigne donc la même ligne que ce que la marche a listé.
///
/// Avant le 11 octobre 2026, l'identité était `racine.join(chemin)` : sous
/// Windows, `C:\r\src/a.rs` ne retrouvait pas la ligne `C:\r\src\a.rs` de la
/// synchro (doublons, lignes périmées), et deux copies du dépôt ne
/// partageaient rien.
pub fn indexed_name(source: &dyn FileSource, path: &str) -> (String, String) {
    (crate::code::source_id(&source.cursor()), crate::workspace_path::slash(path))
}

/// **Une base sans le schéma du code** : le catalogue dit « unknown entity:
/// File », ce qui est vrai et inutilisable. La surface de code, qui sait d'où
/// vient `File`, dit le remède (ticket « unknown entity: File ne dit pas
/// d'indexer », 10 octobre 2026). Le catalogue garde son vocabulaire.
///
/// Le remède n'est pas « appelle `index` » : le backend déclare le schéma du
/// code à l'ouverture quand le manifeste porte `workspace.index: "code"`
/// (`backend.rs`), et une base déclarée mais vide n'a pas cette erreur — elle
/// n'a rien d'indexé, et le dit autrement. Sans la déclaration, `index` n'a
/// rien à remplir.
fn erreur_du_catalogue(e: crate::catalog::CatalogError) -> String {
    match &e {
        crate::catalog::CatalogError::UnknownEntity(entite)
            if [FILE, SCOPE, crate::code::SYMBOL, crate::code::LIBRARY].contains(&entite.as_str()) =>
        {
            format!(
                "cette base n'a pas le schéma du code (l'entité `{entite}` n'existe pas) : le manifeste du \
                 backend doit déclarer `workspace.index: \"code\"`, puis l'outil `index` remplit l'index \
                 (`estimate` dit ce que ça coûtera)."
            )
        }
        _ => e.to_string(),
    }
}

/// Les scopes d'un fichier, par ligne croissante. Vide sans catalogue.
fn scopes_of(catalog: Option<&dyn crate::read_view::ReadCatalog>, source: &str, path: &str) -> Result<Vec<ScopeRef>, String> {
    let Some(catalog) = catalog else { return Ok(vec![]) };
    let rows = catalog
        .find_by_field(SCOPE, "file_path", CypherValue::String(path.to_string()), &["name", "scope_type", "start_line", "end_line", "source", "_uuid"])
        .map_err(erreur_du_catalogue)?;
    let mut scopes: Vec<ScopeRef> = rows
        .iter()
        // Le même chemin peut exister dans deux sources : ce sont deux
        // fichiers différents, et on ne mélange pas leurs scopes.
        .filter(|r| col(r, "source").and_then(|v| v.as_str()).unwrap_or("") == source)
        .filter_map(|r| {
            Some(ScopeRef {
                name: col(r, "name")?.as_str()?.to_string(),
                scope_type: col(r, "scope_type")?.as_str()?.to_string(),
                start_line: col(r, "start_line")?.as_i64()? as usize,
                end_line: col(r, "end_line")?.as_i64()? as usize,
                uuid: col(r, "_uuid").and_then(|v| v.as_str()).map(str::to_string),
            })
        })
        .collect();
    scopes.sort_by_key(|s| (s.start_line, s.end_line));
    Ok(scopes)
}

/// Le scope le plus étroit qui contient la ligne.
fn narrowest<'a>(scopes: &'a [ScopeRef], line: usize) -> Option<&'a ScopeRef> {
    scopes
        .iter()
        .filter(|s| s.start_line <= line && line <= s.end_line)
        .min_by_key(|s| s.end_line - s.start_line)
}

/// `File.content_hash` tel qu'indexé, si le fichier est connu du catalogue.
fn indexed_hash(catalog: Option<&dyn crate::read_view::ReadCatalog>, source: &str, path: &str) -> Result<Option<String>, String> {
    let Some(catalog) = catalog else { return Ok(None) };
    // Par ses champs, pas par l'uuid de sa clé : sous les générations, une ligne née après la première a
    // un uuid qui porte sa couche et son rang (`uuid_for_in`), et la lecture garde la seule visible.
    let lignes = catalog
        .find_by_field(FILE, "path", CypherValue::String(path.to_string()), &["source", "content_hash"])
        .map_err(erreur_du_catalogue)?;
    Ok(lignes
        .iter()
        .find(|r| col(r, "source").and_then(|v| v.as_str()) == Some(source))
        .and_then(|r| col(r, "content_hash").and_then(|v| v.as_str().map(String::from))))
}

// ─── read ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadResult {
    pub path: String,
    /// Lu **hors de la source**, par la frontière d'accès : pas d'index,
    /// donc pas de péremption, et des scopes analysés à la volée.
    #[serde(default)]
    pub outside: bool,
    pub cursor: String,
    pub total_lines: usize,
    /// Première ligne rendue, 1-based.
    pub offset: usize,
    pub lines_read: usize,
    pub has_more: bool,
    /// `None` : le fichier n'est pas dans le catalogue (pas indexé).
    pub stale: Option<bool>,
    pub content_hash: String,
    pub indexed_hash: Option<String>,
    /// Les scopes qui intersectent la fenêtre rendue.
    pub scopes: Vec<ScopeRef>,
    /// Lignes préfixées `00042| `.
    pub text: String,
}

impl ReadResult {
    pub fn to_markdown(&self) -> String {
        let mut out = String::new();
        out.push_str(&format!("**{}** — lines {}-{} of {}", self.path, self.offset, self.offset + self.lines_read.saturating_sub(1), self.total_lines));
        if self.outside {
            out.push_str(" — **outside the index**: read straight from disk, scopes parsed on the fly, nothing recorded");
        }
        if let Some(true) = self.stale {
            out.push_str(" — **INDEX STALE**: the file changed since it was indexed; scope lines below may be off");
        }
        if !self.scopes.is_empty() {
            let names: Vec<String> = self.scopes.iter().map(|s| format!("{} `{}` ({})", s.scope_type, s.name, s.lines())).collect();
            out.push_str(&format!("\nScopes: {}", names.join(", ")));
        }
        out.push_str("\n```\n");
        out.push_str(&self.text);
        if !self.text.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("```\n");
        if self.has_more {
            out.push_str(&format!("(File has more lines. Use offset={} to continue. Total: {} lines)\n", self.offset + self.lines_read, self.total_lines));
        } else {
            out.push_str(&format!("(End of file - {} lines)\n", self.total_lines));
        }
        out
    }
}

/// Le service qui porte la frontière d'accès : `Arc<RootPolicy>`.
pub const FILE_ACCESS_SERVICE: &str = "file_access";

/// Ce qu'un agent a le droit de lire **hors de sa source**.
///
/// L'index est un service rendu, pas une porte ([doc 16](../../docs/25-aout-2026-18h58/16-le-monde-est-ouvert.md)) :
/// « va regarder à tel chemin » doit marcher, et ce qui borne l'agent n'est
/// pas ce qui est indexé mais ce que l'opérateur autorise — décidé une
/// fois, vérifiable, et qui dit non **avec la liste**.
///
/// `RootPolicy::anywhere()` (`*`) est une valeur de première classe : « touche
/// à tout » est une configuration légitime pour un agent local, pas un
/// contournement. Le défaut, lui, est fermé.
#[derive(Debug, Clone, Default)]
pub struct RootPolicy {
    roots: Vec<PathBuf>,
    anywhere: bool,
    /// Where a relative path is read (a backend's first root, 1 December 2026); absent, the process's folder.
    base: Option<PathBuf>,
    /// Said after every refusal: where the boundary is declared (a backend's `file_access`).
    hint: Option<String>,
}

impl RootPolicy {
    /// Aucune lecture hors de la source. Le défaut.
    pub fn closed() -> Self {
        Self::default()
    }

    /// Tout le système de fichiers — `*`.
    pub fn anywhere() -> Self {
        Self { roots: Vec::new(), anywhere: true, ..Self::default() }
    }

    /// Les racines autorisées, chacune avec ses descendants.
    pub fn under<P: Into<PathBuf>, I: IntoIterator<Item = P>>(roots: I) -> Self {
        Self { roots: roots.into_iter().map(Into::into).collect(), anywhere: false, ..Self::default() }
    }

    /// A relative path is read under `base` instead of the process's folder.
    pub fn with_base(mut self, base: PathBuf) -> Self {
        self.base = Some(base);
        self
    }

    /// `hint` is said after every refusal (where the boundary is declared).
    pub fn with_hint(mut self, hint: String) -> Self {
        self.hint = Some(hint);
        self
    }

    /// **A root is created when a node writes in it, never before** (1 December 2026): `dir` (relative: under the
    /// base; empty or `.`: the base itself) is created if it is one of the allowed roots and does not exist yet. Any
    /// other folder is left alone: its absence stays a refusal of `resolve`.
    pub fn create_root_if_missing(&self, dir: &Path) {
        let wanted = match (&self.base, dir.as_os_str().is_empty() || dir == Path::new(".")) {
            (Some(base), true) => base.clone(),
            (Some(base), false) if dir.is_relative() => base.join(dir),
            _ => dir.to_path_buf(),
        };
        if !wanted.exists() && self.roots.iter().any(|r| *r == wanted) {
            let _ = std::fs::create_dir_all(&wanted);
        }
    }

    /// The allowed roots, `None` for every file.
    pub fn allowed_roots(&self) -> Option<&[PathBuf]> {
        (!self.anywhere).then_some(self.roots.as_slice())
    }

    /// `*` ou une liste séparée par `:` — la forme d'une variable
    /// d'environnement.
    pub fn parse(spec: &str) -> Self {
        let spec = spec.trim();
        if spec == "*" {
            return Self::anywhere();
        }
        Self::under(spec.split(':').map(str::trim).filter(|s| !s.is_empty()).map(PathBuf::from))
    }

    pub fn is_closed(&self) -> bool {
        !self.anywhere && self.roots.is_empty()
    }

    /// Le chemin **canonique** s'il est permis, sinon le refus, qui dit ce
    /// qui est permis. Canonique d'abord : sans ça, `~/ok/../secret` passe.
    pub fn resolve(&self, path: &str) -> Result<PathBuf, String> {
        let hint = self.hint.as_deref().unwrap_or("");
        if self.is_closed() {
            return Err(format!(
                "'{path}' n'est pas dans la source, et la lecture hors source n'est pas autorisée \
                 (aucune racine permise ; voir RootPolicy){hint}"
            ));
        }
        let candidate = match &self.base {
            Some(base) if Path::new(path).is_relative() => base.join(path),
            _ => PathBuf::from(path),
        };
        let canonical = candidate
            .canonicalize()
            .map_err(|e| format!("'{path}' : {e}"))?;
        if self.anywhere {
            return Ok(canonical);
        }
        for root in &self.roots {
            let root = root.canonicalize().unwrap_or_else(|_| root.clone());
            if canonical.starts_with(&root) {
                return Ok(canonical);
            }
        }
        Err(format!(
            "'{path}' est hors des racines autorisées : {}{hint}",
            self.roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ")
        ))
    }
}

/// Les scopes d'un contenu **non indexé**, analysés à la volée.
///
/// Rien n'est écrit : c'est le deuxième niveau du doc 16 — la lecture
/// analysée, qui donne les mêmes repères qu'un fichier indexé sans rien
/// coûter à la base. `None` si la langue n'est pas gérée.
#[cfg(feature = "code")]
fn scopes_on_the_fly(path: &str, content: &str) -> Vec<ScopeRef> {
    let name = Path::new(path).file_name().and_then(|f| f.to_str()).unwrap_or(path).to_string();
    // Racine virtuelle **absolue** : le parseur travaille sur des chemins
    // absolus, même quand le contenu lui est fourni en mémoire.
    let analysis = crate::code::analyze("/hors-index", vec![(name, content.to_string())]);
    analysis
        .scopes
        .iter()
        .map(|s| ScopeRef {
            name: s.name.clone(),
            scope_type: s.scope_type.clone(),
            start_line: s.start_line,
            end_line: s.end_line,
            // Analysé à la volée, donc pas dans le graphe : pas d'identité,
            // et pas de voisins à suivre.
            uuid: None,
        })
        .collect()
}

/// Lit `path` dans la source à partir de la ligne `offset` (1-based), au plus
/// `limit` lignes, et annote depuis le catalogue s'il y en a un.
pub fn read_file(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    path: &str,
    offset: usize,
    limit: usize,
) -> Result<ReadResult, String> {
    read_file_with(source, catalog, &RootPolicy::closed(), path, offset, limit)
}

/// Recognition is metadata-only, from this source's authorized bytes. It makes
/// no catalogue recommendation and does not grant a structured reader.
#[cfg(feature = "documents")]
pub fn probe_source_format(
    source: &dyn FileSource,
    path: &str,
) -> Result<Option<docparsers::format_probe::FormatProbe>, String> {
    if crate::commande::secret_file(path) {
        return Err(crate::commande::secret_refusal(path));
    }
    match source.open_bytes(path)? {
        ByteRead::Unavailable | ByteRead::Missing => Ok(None),
        ByteRead::Stream(mut stream) => {
            use std::io::{Seek, SeekFrom};
            stream.seek(SeekFrom::Start(0)).map_err(|e| format!("format probe: {e}"))?;
            stream.check_current()?;
            let result = docparsers::format_probe::probe_format(&mut stream, Default::default())
                .map_err(|e| format!("format probe: {e}"))?;
            stream.check_current()?;
            Ok(Some(result))
        }
    }
}

/// Maximum complete text acquired from an authorized byte stream. This is
/// distinct from the metadata probe's 256 KiB read budget and from raw mode.
pub const BYTE_TEXT_MAX_BYTES: u64 = 8 * 1024 * 1024;

/// **A verified document, not read as text** (5 December 2026): the bytes are a verified structured container, so the
/// read answers with what it is and a reference to it, which the node gives as its result
/// `{ok: true, summary, format, ref}` — the step's facade adds the hint (`read_document`) from the agent's real
/// catalogue. `format` is only ever a verified container; an unknown or unverified format stays an error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedDocument {
    /// The verified format, `"xlsx"`.
    pub format: &'static str,
    /// One short line, the path first.
    pub summary: String,
    /// `file:<source>/<path>@<16 hex>`: the source the read used (the catalogue's name of it), the path in it, the
    /// first 16 hex digits of the SHA-256 of the authorized bytes. Opaque to the agent, resolved without a registry:
    /// the reader re-checks the source in the caller's rights and refuses a changed file. It grants no right.
    pub reference: String,
}

/// The reference of a verified document, see [`VerifiedDocument::reference`].
pub fn document_reference(source: &dyn FileSource, path: &str, sha256_hex: &str) -> String {
    let (source_id, path) = indexed_name(source, path);
    format!("file:{source_id}/{path}@{}", &sha256_hex[..16.min(sha256_hex.len())])
}

#[cfg(feature = "documents")]
enum SourceText {
    Text(Option<String>),
    Document(VerifiedDocument),
}

#[cfg(feature = "documents")]
fn read_source_text(source: &dyn FileSource, path: &str) -> Result<SourceText, String> {
    use docparsers::format_probe::{FormatProbe, UnknownReason};
    use std::io::{Read, Seek, SeekFrom};
    let mut stream = match source.open_bytes(path)? {
        ByteRead::Unavailable => return source.read(path).map(SourceText::Text),
        ByteRead::Missing => return Ok(SourceText::Text(None)),
        ByteRead::Stream(stream) => stream,
    };
    stream.check_current()?;
    stream.seek(SeekFrom::Start(0)).map_err(|e| format!("format probe: {e}"))?;
    let probe = docparsers::format_probe::probe_format(&mut stream, Default::default())
        .map_err(|e| format!("format probe: {e}"))?;
    stream.check_current()?;
    match probe {
        FormatProbe::XlsxContainer { .. } => {
            use sha2::Digest;
            stream.seek(SeekFrom::Start(0)).map_err(|e| format!("document digest: {e}"))?;
            let mut digest = sha2::Sha256::new();
            std::io::copy(&mut stream, &mut digest).map_err(|e| format!("document digest: {e}"))?;
            stream.check_current()?;
            let hex: String = digest.finalize().iter().map(|b| format!("{b:02x}")).collect();
            return Ok(SourceText::Document(VerifiedDocument {
                format: "xlsx",
                summary: format!("{path} : classeur XLSX, pas du texte"),
                reference: document_reference(source, path, &hex),
            }));
        }
        FormatProbe::Unknown { reason: UnknownReason::LimitReached, .. } => return Err(format!("{path}: reconnaissance de format hors budget ; format non vérifié, lecture texte refusée")),
        FormatProbe::Unknown { reason: UnknownReason::Incomplete, .. } => return Err(format!("{path}: paquet incomplet ; format non vérifié, lecture texte refusée")),
        FormatProbe::Unknown { reason: UnknownReason::NotRecognized, .. } => {}
    }
    stream.seek(SeekFrom::Start(0)).map_err(|e| format!("text stream: {e}"))?;
    let mut bytes = Vec::new();
    (&mut stream).take(BYTE_TEXT_MAX_BYTES + 1).read_to_end(&mut bytes)
        .map_err(|e| format!("text stream: {e}"))?;
    stream.check_current()?;
    if bytes.len() as u64 > BYTE_TEXT_MAX_BYTES {
        return Err(format!("{path}: text stream exceeds {BYTE_TEXT_MAX_BYTES} bytes; complete text refused"));
    }
    String::from_utf8(bytes).map(|text| SourceText::Text(Some(text)))
        .map_err(|_| format!("{path}: authorized source is not UTF-8 text; format not verified"))
}

/// La même, avec une frontière d'accès : un chemin absent de la source mais
/// permis par la politique est lu **directement sur le disque**, et annoté
/// par une analyse à la volée. Aucune écriture : lire n'est pas indexer.
pub fn read_file_with(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    access: &RootPolicy,
    path: &str,
    offset: usize,
    limit: usize,
) -> Result<ReadResult, String> {
    read_file_checked(source, catalog, access, path, offset, limit)?
        .map_err(|document| format!("{} ; référence {}", document.summary, document.reference))
}

/// [`read_file_with`], a verified document kept apart from the errors: `Ok(Err(document))` is the read's answer, which
/// `ReadFileNode` gives as its result with its format and reference.
pub fn read_file_checked(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    access: &RootPolicy,
    path: &str,
    offset: usize,
    limit: usize,
) -> Result<Result<ReadResult, VerifiedDocument>, String> {
    if crate::commande::secret_file(path) {
        return Err(crate::commande::secret_refusal(path));
    }
    #[cfg(feature = "documents")]
    let source_content = match read_source_text(source, path)? {
        SourceText::Text(text) => text,
        SourceText::Document(document) => return Ok(Err(document)),
    };
    #[cfg(not(feature = "documents"))]
    let source_content = source.read(path)?;
    let mut outside = false;
    let content = match source_content {
        Some(c) => c,
        // Un chemin **absolu** ne peut pas être une faute de frappe sur un
        // chemin de source : c'est la frontière d'accès qui répond, et son
        // refus dit ce qui est permis.
        None if Path::new(path).is_absolute() => {
            let resolved = access.resolve(path)?;
            outside = true;
            std::fs::read_to_string(&resolved).map_err(|e| format!("'{path}' : {e}"))?
        }
        None => {
            // « Vouliez-vous dire » : même nom de fichier ailleurs, ou un
            // chemin qui finit par ce qu'on a demandé — le cas classique d'un
            // préfixe de répertoire deviné (`src/dataflow/x.rs` pour `x.rs`).
            let wanted = crate::workspace_path::slash(path).rsplit('/').next().unwrap_or(path).to_string();
            let mut candidates: Vec<String> = source
                .list()?
                .into_iter()
                .filter(|p| {
                    let tape = crate::workspace_path::slash(path);
                    p.ends_with(&format!("/{wanted}")) || *p == wanted || tape.ends_with(&format!("/{p}"))
                })
                .take(5)
                .collect();
            candidates.sort();
            // Relatif et sans candidat : peut-être un chemin du disque, si
            // la frontière l'autorise.
            if candidates.is_empty() && !access.is_closed() {
                if let Ok(resolved) = access.resolve(path) {
                    let content = std::fs::read_to_string(&resolved).map_err(|e| format!("'{path}' : {e}"))?;
                    return read_window(source, catalog, path, offset, limit, content, true).map(Ok);
                }
            }
            return Err(if candidates.is_empty() {
                format!("no such file in {}: {path}", source.cursor())
            } else {
                format!("no such file in {}: {path} — did you mean: {}", source.cursor(), candidates.join(", "))
            });
        }
    };
    read_window(source, catalog, path, offset, limit, content, outside).map(Ok)
}

/// La fenêtre, une fois le contenu obtenu — quelle qu'en soit la provenance.
#[allow(clippy::too_many_arguments)]
fn read_window(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    path: &str,
    offset: usize,
    limit: usize,
    content: String,
    outside: bool,
) -> Result<ReadResult, String> {
    let limit = limit.clamp(1, MAX_READ_LIMIT);
    let offset = offset.max(1);
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();
    let start = (offset - 1).min(total_lines);
    let end = (start + limit).min(total_lines);
    let mut text = String::new();
    for (i, line) in lines[start..end].iter().enumerate() {
        let n = start + i + 1;
        let shown: String = if line.chars().count() > MAX_LINE_CHARS {
            let mut s: String = line.chars().take(MAX_LINE_CHARS).collect();
            s.push_str("...");
            s
        } else {
            (*line).to_string()
        };
        text.push_str(&format!("{n:05}| {shown}\n"));
    }
    let content_hash = crate::hash::content_hash(&content);
    // Le nom sous lequel le catalogue connaît ce fichier (doc 04).
    let (src_id, indexed_path) = indexed_name(source, path);
    let indexed = if outside { None } else { indexed_hash(catalog, &src_id, &indexed_path)? };
    let stale = indexed.as_ref().map(|h| *h != content_hash);
    // Hors index, les repères viennent d'une analyse à la volée : les mêmes
    // scopes, sans rien écrire.
    let all_scopes = if outside {
        #[cfg(feature = "code")]
        {
            scopes_on_the_fly(path, &content)
        }
        #[cfg(not(feature = "code"))]
        {
            Vec::new()
        }
    } else {
        scopes_of(catalog, &src_id, &indexed_path)?
    };
    let scopes: Vec<ScopeRef> = all_scopes
        .into_iter()
        .filter(|s| s.start_line <= end && s.end_line >= start + 1)
        .collect();
    Ok(ReadResult {
        path: path.to_string(),
        outside,
        cursor: if outside { "hors index".to_string() } else { source.cursor() },
        total_lines,
        offset,
        lines_read: end - start,
        has_more: end < total_lines,
        stale,
        content_hash,
        indexed_hash: indexed,
        scopes,
        text,
    })
}

// ─── grep ────────────────────────────────────────────────────────────────────

#[derive(Debug, Clone, Default)]
pub struct GrepOptions {
    /// Ne parcourir que les chemins qui commencent par ce préfixe.
    pub path_prefix: Option<String>,
    /// Ne parcourir que cette extension (sans le point).
    pub extension: Option<String>,
    pub case_insensitive: bool,
    pub max_results: usize,
    pub context_lines: usize,
    /// Refuse, returning no line, when more than this many lines match; `0` never refuses (the library
    /// default). The grep node sets [`DEFAULT_GREP_REFUSAL`].
    pub refuse_above: usize,
    /// **The mass of the scope** (5 December 2026, Lucie): refuse before searching when the files to read weigh more than
    /// this many bytes, saying where the mass is; `0` never refuses (the library default). The tool's template declares it.
    pub refuse_bytes_above: u64,
    /// Search a scope above `refuse_bytes_above` anyway.
    pub large: bool,
    /// **Suivre le graphe depuis les scopes trouvés.**
    ///
    /// Une relation déclarée dans le schéma (`CONSUMES`, `CONSUMED_BY`…).
    /// `None` : `grep` rend ses lignes et rien d'autre, comme avant.
    ///
    /// Pourquoi ici et pas dans un outil séparé : mesuré le 28 août 2026,
    /// trois agents, quarante appels — `grep` 10, l'outil de graphe **0**. Le
    /// graphe doit se greffer là où les agents vont, pas les attendre
    /// ailleurs. C'est ce que faisait déjà `grep_files({analyze})` dans la
    /// maquette d'origine (`ragforge-core/src/tools/fs-tools.ts`).
    pub relation: Option<String>,
    /// Voisins rendus par scope (0 = le défaut, 5).
    pub relation_limit: usize,
    /// 0 : inchangé ; positif : scope contenant + au plus ce nombre de parents.
    pub symbol_hierarchy_depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrepMatch {
    pub path: String,
    pub line: usize,
    pub text: String,
    pub scope: Option<ScopeRef>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_context: Option<serde_json::Value>,
    /// `Some(true)` : le fichier a changé depuis son indexation.
    pub stale: Option<bool>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_before: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub context_after: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrepResult {
    pub pattern: String,
    pub cursor: String,
    pub files_searched: usize,
    /// The bytes of the files searched (5 December 2026), said in the first line.
    #[serde(default)]
    pub bytes_read: u64,
    pub files_skipped: usize,
    pub total_found: usize,
    pub returned: usize,
    pub matches: Vec<GrepMatch>,
    /// Renseigné quand un préfixe ne rend aucun fichier — voir [`prefix_hint`].
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hint: Option<String>,
    /// Les voisins des scopes trouvés, quand `relation` était demandée.
    /// Un scope par entrée, dans l'ordre où `grep` l'a rencontré.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub related: Vec<RelatedScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_hierarchy: Option<serde_json::Value>,
}

/// Ce à quoi un scope trouvé par `grep` est relié.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RelatedScope {
    /// Le scope de départ, tel que `grep` l'a nommé.
    pub from: String,
    /// La relation suivie.
    pub relation: String,
    /// Les voisins : `(nom, type, fichier:lignes)`.
    pub to: Vec<(String, String, String)>,
}

fn escape_md(s: &str) -> String {
    s.replace('|', "\\|").replace('`', "\\`")
}

impl GrepResult {
    pub fn to_markdown(&self) -> String {
        let mut out = format!(
            "**Pattern:** `{}` | **Files:** {} searched, {} read{} | **Matches:** {}",
            escape_md(&self.pattern),
            self.files_searched,
            crate::listing::human_bytes(self.bytes_read),
            if self.files_skipped > 0 { format!(" ({} skipped: too large)", self.files_skipped) } else { String::new() },
            self.total_found
        );
        if self.returned < self.total_found {
            out.push_str(&format!(" — **showing {}**; narrow with path_prefix or extension", self.returned));
        }
        out.push('\n');
        if let Some(hint) = &self.hint {
            out.push_str(&format!("\n{hint}\n"));
            out.push_str(&grep_symbols::markdown(self));
            return out;
        }
        if self.matches.is_empty() {
            out.push_str("\n(no match)\n");
            out.push_str(&grep_symbols::markdown(self));
            return out;
        }
        out.push_str("\n| File | Line | Scope | Match |\n|------|------|-------|-------|\n");
        for m in &self.matches {
            let scope = m
                .scope
                .as_ref()
                .map(|s| format!("{} `{}` ({})", s.scope_type, escape_md(&s.name), s.lines()))
                .unwrap_or_else(|| "—".to_string());
            let stale = if m.stale == Some(true) { " ⚠stale" } else { "" };
            out.push_str(&format!("| {}{} | {} | {} | `{}` |\n", escape_md(&m.path), stale, m.line, scope, escape_md(m.text.trim())));
            for c in &m.context_before {
                out.push_str(&format!("|  | ↑ | | `{}` |\n", escape_md(c.trim())));
            }
            for c in &m.context_after {
                out.push_str(&format!("|  | ↓ | | `{}` |\n", escape_md(c.trim())));
            }
        }

        // **Ce à quoi mène ce qu'on vient de trouver.** Une section, après le
        // tableau : `grep` reste un grep, et le voisinage ne se paie que si on
        // l'a demandé.
        if !self.related.is_empty() {
            out.push_str("\n## Graphe\n\n```\n");
            for r in &self.related {
                let voisins: Vec<String> = r
                    .to
                    .iter()
                    .map(|(nom, genre, ou)| {
                        let genre = if genre.is_empty() { String::new() } else { format!(" ({genre})") };
                        let ou = if ou.is_empty() { String::new() } else { format!(" @ {ou}") };
                        format!("{nom}{genre}{ou}")
                    })
                    .collect();
                out.push_str(&crate::arbre::arbre(&r.from, &[(r.relation.clone(), voisins)]));
            }
            out.push_str("```\n");
        }
        out.push_str(&grep_symbols::markdown(self));
        out
    }
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() > max {
        let mut t: String = s.chars().take(max).collect();
        t.push_str("...");
        t
    } else {
        s.to_string()
    }
}

/// Regex sur chaque fichier de la source (filtré par préfixe / extension),
/// annoté depuis le catalogue. Tous les résultats sont **comptés**
/// (`total_found`), au plus `max_results` sont **rendus**.
/// **A scope too heavy is refused before the search** (5 December 2026, Lucie): its files' sizes without reading them
/// (`FileSource::size`), and, above `refuse_bytes_above`, the mass, the heaviest top-level folders of the scope, and how
/// to narrow. A file of unknown size counts for nothing: the mass said is then « at least ».
fn scope_mass_check(source: &dyn FileSource, scope: &[String], opts: &GrepOptions) -> Result<(), String> {
    let prefix = opts.path_prefix.as_deref().map(crate::workspace_path::slash_prefix).unwrap_or_default();
    let (mut total, mut unknown) = (0u64, 0usize);
    let mut per_folder: std::collections::BTreeMap<String, u64> = std::collections::BTreeMap::new();
    for path in scope {
        let Some(b) = source.size(path) else {
            unknown += 1;
            continue;
        };
        total += b;
        let rest = &path[prefix.len().min(path.len())..];
        let folder = match rest.split_once('/') {
            Some((head, _)) => format!("{prefix}{head}/"),
            None => format!("{prefix}(files here)"),
        };
        *per_folder.entry(folder).or_default() += b;
    }
    if total <= opts.refuse_bytes_above {
        return Ok(());
    }
    let mut heaviest: Vec<(String, u64)> = per_folder.into_iter().collect();
    heaviest.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let folders = heaviest.iter().take(8).map(|(f, b)| format!("`{f}` {}", crate::listing::human_bytes(*b))).collect::<Vec<_>>().join(", ");
    Err(format!(
        "the scope is {} files, {}{}, above the {} this tool searches at once: narrow with path_prefix or extension (heaviest: {folders}), or pass large: true to search it all",
        scope.len(),
        if unknown > 0 { "at least " } else { "" },
        crate::listing::human_bytes(total),
        crate::listing::human_bytes(opts.refuse_bytes_above),
    ))
}

pub fn grep_files(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    pattern: &str,
    opts: &GrepOptions,
) -> Result<GrepResult, String> {
    if opts.symbol_hierarchy_depth > crate::symbol_navigation::MAX_DEPTH {
        return Err(format!("symbol_hierarchy_depth: 0..{}",crate::symbol_navigation::MAX_DEPTH));
    }
    let enriched=opts.symbol_hierarchy_depth > 0;
    let mut budget=grep_symbols::Budget::default();
    let re = regex::RegexBuilder::new(pattern)
        .case_insensitive(opts.case_insensitive)
        .build()
        .map_err(|e| format!("invalid regex: {e}"))?;
    let max_results = if opts.max_results == 0 { DEFAULT_GREP_LIMIT } else { opts.max_results.min(MAX_GREP_LIMIT) };
    let context = opts.context_lines.min(MAX_CONTEXT_LINES);

    let mut files_searched = 0usize;
    let mut files_skipped = 0usize;
    let mut total_found = 0usize;
    let mut matches: Vec<GrepMatch> = Vec::new();
    let mut scope_cache: HashMap<String, Vec<ScopeRef>> = HashMap::new();
    let mut stale_cache: HashMap<String, Option<bool>> = HashMap::new();
    // Matches per top-level directory: where a refusal tells the agent to narrow.
    let mut per_directory: HashMap<String, usize> = HashMap::new();

    let mut bytes_read = 0u64;
    let in_scope = |path: &str| {
        opts.path_prefix.as_ref().is_none_or(|p| path.starts_with(crate::workspace_path::slash_prefix(p).as_str()))
            && opts.extension.as_ref().is_none_or(|ext| Path::new(path).extension().and_then(|e| e.to_str()) == Some(ext.trim_start_matches('.')))
    };
    let scope: Vec<String> = source.list()?.into_iter().filter(|p| in_scope(p)).collect();
    if opts.refuse_bytes_above > 0 && !opts.large {
        scope_mass_check(source, &scope, opts)?;
    }
    for path in scope {
        // A secret file is never searched: its lines would show its value.
        if crate::commande::secret_file(&path) {
            files_skipped += 1;
            continue;
        }
        let Some(content) = source.read(&path)? else { continue };
        if content.len() > MAX_GREP_FILE_BYTES {
            files_skipped += 1;
            continue;
        }
        files_searched += 1;
        bytes_read += content.len() as u64;
        let lines: Vec<&str> = content.lines().collect();
        let first=matches.len();
        let mut spans=Vec::new();
        let mut byte_start=0;
        for (i, line) in lines.iter().enumerate() {
            // split_inclusive tient compte de CRLF et du dernier fragment sans LF.
            let offset=byte_start;
            byte_start += content[offset..].find('\n').map(|n|n+1).unwrap_or(content.len()-offset);
            let Some(found)=re.find(line) else { continue };
            total_found += 1;
            if opts.refuse_above > 0 {
                let directory = path.split_once('/').map(|(d, _)| format!("{d}/")).unwrap_or_else(|| "./".to_string());
                *per_directory.entry(directory).or_default() += 1;
            }
            if matches.len() >= max_results {
                continue; // on compte, on ne rend plus
            }
            let (src_id, indexed_path) = indexed_name(source, &path);
            let scopes = match scope_cache.get(&path) {
                Some(s) => s,
                None => {
                    let s = if enriched { Vec::new() } else { scopes_of(catalog, &src_id, &indexed_path)? };
                    scope_cache.entry(path.clone()).or_insert(s)
                }
            };
            let stale = match stale_cache.get(&path) {
                Some(s) => *s,
                None => {
                    let s = if enriched { None } else { indexed_hash(catalog, &src_id, &indexed_path)?.map(|h| h != crate::hash::content_hash(&content)) };
                    stale_cache.insert(path.clone(), s);
                    s
                }
            };
            let line_no = i + 1;
            matches.push(GrepMatch {
                path: path.clone(),
                line: line_no,
                text: clip(line, MAX_MATCH_CHARS),
                scope: narrowest(scopes, line_no).cloned(),
                symbol_context: None,
                stale,
                context_before: (i.saturating_sub(context)..i).map(|j| clip(lines[j], MAX_MATCH_CHARS)).collect(),
                context_after: (i + 1..(i + 1 + context).min(lines.len())).map(|j| clip(lines[j], MAX_MATCH_CHARS)).collect(),
            });
            if enriched { spans.push((offset+found.start(),offset+found.end())); }
        }
        if enriched && matches.len()>first {
            grep_symbols::enrich_file(source,catalog,&path,&content,&mut matches[first..],&spans,opts.symbol_hierarchy_depth,&mut budget);
        }
    }
    // **Too many matches: refuse, return no line** (P2). Fifty lines of 5 000 are noise that costs the agent's
    // context; the count, the threshold and where most matches are let it narrow in one step.
    if opts.refuse_above > 0 && total_found > opts.refuse_above {
        let mut directories: Vec<(String, usize)> = per_directory.into_iter().collect();
        directories.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        let most: Vec<String> = directories.iter().take(3).map(|(d, n)| format!("{d} ({n})")).collect();
        return Err(format!(
            "pattern `{pattern}` matches {total_found} lines in {files_searched} files, above the refusal threshold of {} (refuse_above): \
             no line returned. Narrow with path_prefix (most matches are under {}) or with extension; for a question about meaning, \
             use search_code.",
            opts.refuse_above,
            most.join(", ")
        ));
    }
    // Aucun fichier regardé sous un préfixe : c'est le préfixe qui est faux,
    // pas le motif — et le dire vaut mieux qu'un « (no match) ».
    let hint = match opts.path_prefix.as_deref() {
        Some(prefix) if files_searched == 0 => Some(prefix_hint(source, prefix)?),
        _ => None,
    };
    // **Le graphe, depuis ce qu'on vient de trouver.** Après les lignes, pas
    // à leur place : `grep` reste un grep, et le voisinage est une section de
    // plus qu'on ne paie que si on la demande.
    let related = match opts.relation.as_deref() {
        Some(rel) if !rel.trim().is_empty() => voisins_des_scopes(catalog, &matches, rel, opts.relation_limit)?,
        _ => Vec::new(),
    };

    let mut result=GrepResult {
        pattern: pattern.to_string(),
        cursor: source.cursor(),
        files_searched,
        bytes_read,
        files_skipped,
        total_found,
        returned: matches.len(),
        matches,
        hint,
        related,
        symbol_hierarchy: enriched.then(||budget.summary(opts.symbol_hierarchy_depth)),
    };
    if enriched { grep_symbols::bound(&mut result); }
    Ok(result)
}

/// **La porte d'une relation demandée à `grep`** : un nom qui part dans une
/// requête doit être un identifiant (la garde contre l'injection, en plus de la
/// citation du dialecte) **et** une relation que le catalogue connaît — par sa
/// config, pas par la liste en dur du gabarit code : une relation déclarée par un
/// manifeste passe (changé le 11 octobre 2026, avec l'arbre principal ; la porte
/// d'avant n'admettait que `code::RELATIONS`).
pub fn admit_relation(catalog: &dyn crate::read_view::ReadCatalog, relation: &str) -> Result<(), String> {
    if !rag3weaver_ir::is_valid_identifier(relation) {
        return Err(format!("relation '{relation}' : ce n'est pas un identifiant"));
    }
    if catalog.get_relation_def(relation).is_none() {
        return Err(format!("relation '{relation}' inconnue ; déclarées : {}", catalog.relation_names().join(", ")));
    }
    Ok(())
}

/// **Le saut du voisinage** d'un scope par une relation : la table d'arrivée
/// est celle que la relation déclare au catalogue (`rel_info`, sa config), et chaque
/// colonne lue (`name`, `scope_type`, `file_path`, `start_line`, `end_line`)
/// est un champ de cette table s'il y est déclaré, une colonne vide sinon —
/// `DEFINES` arrive sur `Symbol`, qui n'a ni genre ni lignes. Le départ reste
/// libre : l'uuid suffit. Sans table d'arrivée, PostgreSQL refusait le saut
/// (ticket 2026-10-11-le-voisinage-de-grep-refuse-par-postgresql).
pub fn neighbor_hop(catalog: &dyn crate::read_view::ReadCatalog, relation: &str, limit: usize) -> Result<rag3weaver_ir::Hop, String> {
    let arrivee = crate::dataflow::usage_nodes::rel_info(catalog, relation)?.to;
    let declares = |f: &str| f == "_uuid" || catalog.entity_config(&arrivee).is_some_and(|c| c.fields.contains_key(f));
    let mut saut = rag3weaver_ir::Hop::untyped(relation, rag3weaver_ir::Direction::Outgoing);
    saut.end = Some(arrivee.clone());
    saut.returns = ["name", "scope_type", "file_path", "start_line", "end_line"]
        .map(|f| if declares(f) { rag3weaver_ir::Column::Node(f.into()) } else { rag3weaver_ir::Column::Null })
        .to_vec();
    saut.limit = Some(limit);
    Ok(saut)
}

/// Les voisins des scopes distincts qu'un `grep` a rencontrés.
///
/// **Distincts**, et dans l'ordre de la première rencontre : dix lignes dans
/// la même fonction ne demandent qu'une fois ses voisins. Un scope sans
/// identité — analysé à la volée, donc hors index — n'a pas de voisins et
/// n'est pas interrogé.
fn voisins_des_scopes(
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    matches: &[GrepMatch],
    relation: &str,
    limit: usize,
) -> Result<Vec<RelatedScope>, String> {
    let Some(catalog) = catalog else { return Ok(Vec::new()) };
    let limit = if limit == 0 { DEFAULT_RELATION_LIMIT } else { limit.min(MAX_RELATION_LIMIT) };

    admit_relation(catalog, relation)?;

    let mut vus: Vec<(String, String)> = Vec::new(); // (uuid, nom)
    for m in matches {
        let Some(scope) = &m.scope else { continue };
        let Some(uuid) = &scope.uuid else { continue };
        if !vus.iter().any(|(u, _)| u == uuid) {
            vus.push((uuid.clone(), scope.name.clone()));
        }
    }

    // Le saut ne dépend que de la relation et de la borne : bâti une fois.
    let saut = neighbor_hop(catalog, relation, limit)?;
    let cypher = catalog.traduire_hop(&saut).map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (uuid, nom) in vus {
        // Un saut depuis ce seul scope, de table quelconque, borné : la
        // première colonne est son uuid, les champs du voisin viennent après.
        let rows = catalog
            .execute_read_with_params(&cypher, &[crate::dataflow::graph_walk::uuid_param(&[uuid])])
            .map_err(|e| e.to_string())?;
        let to: Vec<(String, String, String)> = rows
            .rows
            .iter()
            .filter_map(|r| {
                let nom = r.get(1)?.as_str()?.to_string();
                let genre = r.get(2).and_then(|v| v.as_str()).unwrap_or("").to_string();
                let ou = match (r.get(3).and_then(|v| v.as_str()), r.get(4).and_then(|v| v.as_i64())) {
                    (Some(f), Some(l)) => format!("{f}:{l}"),
                    (Some(f), None) => f.to_string(),
                    _ => String::new(),
                };
                Some((nom, genre, ou))
            })
            .collect();
        if !to.is_empty() {
            out.push(RelatedScope { from: nom, relation: relation.to_string(), to });
        }
    }
    Ok(out)
}

// ─── list ────────────────────────────────────────────────────────────────────

// The listing's shape, its summary and its page, without the code feature: the teammate's fallback without an index
// lists by them too (`crate::listing`).
pub use crate::listing::{list_page_of, parse_list_depth, ListDir, ListEntry, ListPage, ListResult, DEFAULT_LIST_DEPTH, DEFAULT_LIST_LIMIT, MAX_LIST_LIMIT};

/// Les fichiers de la source sous un préfixe, à la profondeur et à la page
/// demandées. Avec `with_state`, chaque fichier de la page est lu pour compter
/// ses lignes et comparer son hash à l'index.
pub fn list_files(
    source: &dyn FileSource,
    catalog: Option<&dyn crate::read_view::ReadCatalog>,
    path_prefix: Option<&str>,
    page: ListPage,
    with_state: bool,
) -> Result<ListResult, String> {
    let paths = source.list()?;
    let mut r = list_page_of(paths.clone(), path_prefix, page, source.cursor());
    crate::listing::fill_dir_bytes(&mut r, &paths, &|p: &str| source.size(p), crate::listing::LIST_SIZES_BUDGET);
    if with_state {
        for e in &mut r.entries {
            let content = source.read(&e.path)?.unwrap_or_default();
            let (src_id, indexed_path) = indexed_name(source, &e.path);
            let indexed = indexed_hash(catalog, &src_id, &indexed_path)?;
            e.stale = indexed.as_ref().map(|h| *h != crate::hash::content_hash(&content));
            e.lines = Some(content.lines().count());
            e.indexed = catalog.map(|_| indexed.is_some());
        }
    }
    if let Some(prefix) = path_prefix.filter(|_| r.total == 0) {
        r.hint = Some(prefix_hint(source, prefix)?);
    }
    Ok(r)
}

/// « Vouliez-vous dire » pour un **préfixe** qui ne rend aucun fichier.
///
/// Le piège mesuré (doc 11) : un modèle demande `src/` parce que c'est ce
/// qu'il voit dans un dépôt, alors que les chemins sont relatifs à la
/// racine de la [`FileSource`] — qui peut être `src/dataflow`. Un résultat
/// vide ne le dit pas ; cette phrase le dit, avec ce qui existe vraiment.
pub fn prefix_hint(source: &dyn FileSource, prefix: &str) -> Result<String, String> {
    let all = source.list()?;
    if all.is_empty() {
        return Ok(format!("This source ({}) is empty.", source.cursor()));
    }
    // Les entrées de premier niveau : `dir/` pour un dossier, le nom pour un
    // fichier à la racine.
    let mut tops: Vec<String> = all
        .iter()
        .map(|p| match p.split_once('/') {
            Some((dir, _)) => format!("{dir}/"),
            None => p.clone(),
        })
        .collect();
    tops.sort();
    tops.dedup();

    // Le dernier segment demandé existe-t-il, plus haut ? `src/dataflow/`
    // quand la source *est* `src/dataflow` : la réponse est « sans préfixe ».
    let tail = prefix.trim_end_matches('/').rsplit('/').next().unwrap_or("");
    let exact: Vec<&String> = tops.iter().filter(|t| !tail.is_empty() && t.trim_end_matches('/') == tail).collect();

    let mut hint = format!(
        "No file matches `{prefix}`. Paths are relative to the root of this source ({}), not to the repository.",
        source.cursor()
    );
    if let Some(found) = exact.first() {
        hint.push_str(&format!(" Did you mean `{found}`?"));
    } else {
        let shown: Vec<String> = tops.iter().take(8).map(|t| format!("`{t}`")).collect();
        hint.push_str(&format!(
            " Top level ({} {}): {}{}.",
            tops.len(),
            if tops.len() == 1 { "entry" } else { "entries" },
            shown.join(", "),
            if tops.len() > shown.len() { ", …" } else { "" }
        ));
        hint.push_str(" Call again without path_prefix to see everything.");
    }
    Ok(hint)
}

// ─── edit ────────────────────────────────────────────────────────────────────

/// Ce qu'on fait au fichier.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EditOp {
    /// Remplace `old` (qui doit apparaître **exactement une fois**) par `new`.
    Replace { old: String, new: String },
    /// Remplace tout le contenu (crée le fichier s'il n'existe pas).
    Write { content: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EditResult {
    pub path: String,
    pub cursor: String,
    pub created: bool,
    pub lines_before: usize,
    pub lines_after: usize,
    /// Première ligne touchée (1-based), pour relire autour.
    pub first_changed_line: Option<usize>,
    pub content_hash: String,
    /// Ce que la ré-ingestion du fichier a fait, s'il y avait un catalogue.
    pub reingest: Option<ReingestReport>,
    /// **L'index n'a pas suivi** : la ré-ingestion a échoué, et l'édition ne
    /// l'est pas pour autant — le fichier est écrit. La cause, dite ; une
    /// synchronisation de la source le réindexera.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_pending: Option<String>,
    /// **Une indexation de la source était en cours** : l'édition n'a pas
    /// attendu le catalogue qu'elle tient — le fichier est écrit, et
    /// l'indexation le lira à son paquet, ou le reprendra à sa fin.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub during_indexing: Option<crate::code_sync::ChangeDuringIndexing>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ReingestReport {
    pub scopes_upserted: usize,
    pub scopes_deleted: usize,
    pub relations: usize,
    pub failed: usize,
    /// **The links dropped for lack of an end** by the ingestion (21 November 2026), beside `failed`.
    #[serde(default)]
    pub dangling_links: usize,
    /// Les scopes disparus du fichier ne sont pas retirés ici : une
    /// synchronisation de la source entière tient le périmètre, et c'est à sa
    /// fin qu'ils partent. Le refus qui le dit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deferred_to: Option<String>,
}

impl EditResult {
    pub fn to_markdown(&self) -> String {
        let mut out = format!(
            "**{}** {} — {} → {} lines, hash `{}`",
            self.path,
            if self.created { "created" } else { "edited" },
            self.lines_before,
            self.lines_after,
            &self.content_hash[..12]
        );
        if let Some(l) = self.first_changed_line {
            out.push_str(&format!(" — first change at line {l} (read with offset={} to check)", l.saturating_sub(3).max(1)));
        }
        match &self.reingest {
            Some(r) => {
                out.push_str(&format!(
                    "\nIndex updated: {} scopes upserted, {} removed, {} relations{}",
                    r.scopes_upserted,
                    r.scopes_deleted,
                    r.relations,
                    if r.failed > 0 { format!(", {} failed", r.failed) } else { String::new() }
                ));
                if r.deferred_to.is_some() {
                    out.push_str(" (removals left to the synchronisation of the whole source in progress)");
                }
            }
            None => match &self.index_pending {
                _ if self.during_indexing == Some(crate::code_sync::ChangeDuringIndexing::QueuedForResume) => {
                    out.push_str("\nFile written; the index will pick it up at the end of the indexing in progress")
                }
                _ if self.during_indexing == Some(crate::code_sync::ChangeDuringIndexing::ReadAtItsBatch) => {
                    out.push_str("\nFile written; the indexing in progress will read it when it reaches it")
                }
                Some(e) => out.push_str(&format!(
                    "\nFile written; the index did not follow ({e}) — a synchronisation of the source will reindex it"
                )),
                None => out.push_str("\n(no catalogue: index not updated)"),
            },
        }
        out.push('\n');
        out
    }
}

/// Le début du refus d'une édition dont l'empreinte attendue n'est plus celle
/// du fichier ([`write_edit`]).
pub const STALE_EDIT: &str = "fichier changé depuis la lecture";

/// La taille au-delà de laquelle une lecture brute refuse (un éditeur de page
/// n'a pas à charger un fichier de plusieurs mégaoctets).
pub const RAW_READ_MAX_BYTES: usize = 2 * 1024 * 1024;

/// **Une lecture brute** (`read` en `format: "brut"`, 18 octobre 2026) : le texte
/// exact du fichier entier, son empreinte et sa place — ce qu'un éditeur charge,
/// et l'empreinte qu'il rend à l'enregistrement (`expected_hash`).
#[derive(Debug, Clone, serde::Serialize)]
pub struct RawRead {
    pub path: String,
    /// Lu hors de la source, par la frontière d'accès : pas modifiable par `edit`.
    pub outside: bool,
    pub content_hash: String,
    pub bytes: usize,
    pub content: String,
}

/// Lit `path` en entier, sans numéros ni coupes, résolu comme [`read_file_with`] ;
/// refus nommé au-delà de [`RAW_READ_MAX_BYTES`].
pub fn read_file_raw(source: &dyn FileSource, access: &RootPolicy, path: &str) -> Result<RawRead, String> {
    if crate::commande::secret_file(path) {
        return Err(crate::commande::secret_refusal(path));
    }
    let (content, outside) = match source.read(path)? {
        Some(c) => (c, false),
        None if Path::new(path).is_absolute() => {
            let resolved = access.resolve(path)?;
            (std::fs::read_to_string(&resolved).map_err(|e| format!("'{path}' : {e}"))?, true)
        }
        None => return Err(format!("no such file in {}: {path}", source.cursor())),
    };
    if content.len() > RAW_READ_MAX_BYTES {
        return Err(format!(
            "{path} : {} octets, au-delà de la lecture brute ({} octets) — lisez-le par tranches (format json)",
            content.len(),
            RAW_READ_MAX_BYTES
        ));
    }
    Ok(RawRead { path: path.to_string(), outside, content_hash: crate::hash::content_hash(&content), bytes: content.len(), content })
}

/// Retire les préfixes `00042| ` d'un texte recopié depuis `read` — le
/// détail d'ergonomie le plus payant de l'ancienne version : le modèle peut
/// coller ce qu'il a lu.
pub fn strip_line_prefixes(text: &str) -> String {
    let re = regex::Regex::new(r"(?m)^\d{5}\| ").unwrap();
    // Seulement si TOUTES les lignes non vides portent le préfixe : sinon un
    // code qui contiendrait la forme `00001| ` serait abîmé.
    let all = text.lines().filter(|l| !l.trim().is_empty()).all(|l| re.is_match(l));
    if all && text.lines().any(|l| !l.trim().is_empty()) {
        re.replace_all(text, "").into_owned()
    } else {
        text.to_string()
    }
}

/// Applique `op` à `path` dans la source, puis ré-ingère le fichier si un
/// catalogue est là : ses scopes sont réécrits (identités `hashsafe` stables),
/// ceux qui ont disparu sont supprimés. Les relations inter-fichiers vers ce
/// fichier ne sont pas recalculées — dette nommée.
pub fn edit_file(source: &dyn FileSource, catalog: Option<&mut Catalog>, path: &str, op: &EditOp) -> Result<EditResult, String> {
    edit_file_with_hash(source, catalog, path, op, None)
}

/// [`edit_file`], sur une empreinte lue : un fichier changé depuis refuse, et rien
/// n'est écrit ([`write_edit`]).
pub fn edit_file_with_hash(
    source: &dyn FileSource,
    catalog: Option<&mut Catalog>,
    path: &str,
    op: &EditOp,
    expected_hash: Option<&str>,
) -> Result<EditResult, String> {
    let (mut result, after_text) = write_edit(source, path, op, expected_hash)?;
    // **Une édition n'échoue pas parce que l'index ne suit pas** : le
    // fichier est écrit, c'est ce qui a été demandé ; la ré-ingestion qui
    // échoue se dit dans le rendu, et l'index suivra.
    if let Some(catalog) = catalog {
        match reingest_file(catalog, source, path, &after_text) {
            Ok(r) => result.reingest = Some(r),
            Err(e) => result.index_pending = Some(e),
        }
    }
    Ok(result)
}

/// Applique `op` et écrit, sans toucher l'index : le résultat, et le contenu
/// écrit.
///
/// **`expected_hash`** (l'édition humaine de l'IDE, 18 octobre 2026) : le
/// `content_hash` lu avant d'éditer. Si le fichier a changé depuis (ou n'existe
/// plus), rien n'est écrit : le refus commence par [`STALE_EDIT`] et porte
/// l'empreinte actuelle, pour que l'appelant relise et montre la différence au
/// lieu d'écraser. Le contenu est alors écrit **tel quel** (les préfixes de
/// `read` ne sont retirés que pour un modèle qui recopie une lecture).
pub(crate) fn write_edit(
    source: &dyn FileSource,
    path: &str,
    op: &EditOp,
    expected_hash: Option<&str>,
) -> Result<(EditResult, String), String> {
    let before = source.read(path)?;
    let created = before.is_none();
    if let Some(attendu) = expected_hash {
        let actuel = before.as_deref().map(crate::hash::content_hash);
        if actuel.as_deref() != Some(attendu) {
            return Err(format!(
                "{STALE_EDIT} : {path} a changé depuis la lecture (empreinte attendue {attendu}, actuelle {}) — \
                 relisez-le et réappliquez la modification ; rien n'est écrit",
                actuel.as_deref().unwrap_or("absente : le fichier n'existe plus")
            ));
        }
    }
    let brut = expected_hash.is_some();
    let before_text = before.unwrap_or_default();
    let after_text = match op {
        EditOp::Replace { old, new } => {
            if created {
                return Err(format!("no such file in {}: {path} (use a full write to create it)", source.cursor()));
            }
            let (old, new) = if brut { (old.clone(), new.clone()) } else { (strip_line_prefixes(old), strip_line_prefixes(new)) };
            let n = before_text.matches(old.as_str()).count();
            if n == 0 {
                return Err(format!("old text not found in {path} (copy it exactly from read; line-number prefixes are stripped)"));
            }
            if n > 1 {
                return Err(format!("old text appears {n} times in {path}; include more context to make it unique"));
            }
            before_text.replacen(old.as_str(), &new, 1)
        }
        EditOp::Write { content } if brut => content.clone(),
        EditOp::Write { content } => strip_line_prefixes(content),
    };
    let first_changed_line = before_text
        .lines()
        .zip(after_text.lines())
        .position(|(a, b)| a != b)
        .map(|i| i + 1)
        .or_else(|| if before_text != after_text { Some(before_text.lines().count().min(after_text.lines().count()) + 1) } else { None });
    source.write(path, &after_text)?;
    let content_hash = crate::hash::content_hash(&after_text);
    let result = EditResult {
        path: path.to_string(),
        cursor: source.cursor(),
        created,
        lines_before: before_text.lines().count(),
        lines_after: after_text.lines().count(),
        first_changed_line,
        content_hash,
        reingest: None,
        index_pending: None,
        during_indexing: None,
    };
    Ok((result, after_text))
}

/// Ré-ingère un seul fichier, par la synchronisation déclarée de l'entité
/// `Scope` : voir [`crate::code_sync::reingest_file`].
pub fn reingest_file(catalog: &mut Catalog, source: &dyn FileSource, path: &str, content: &str) -> Result<ReingestReport, String> {
    crate::code_sync::reingest_file(catalog, source, path, content, crate::disponibilite::Disponibilites::TOUT)
}

/// Ce que les nœuds mettent sur leur port : JSON structuré, ou markdown
/// (rendu tel quel au modèle — `render_port_value` rend une chaîne JSON nue).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToolFormat {
    #[default]
    Markdown,
    Json,
}

impl ToolFormat {
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "markdown" => Ok(Self::Markdown),
            "json" => Ok(Self::Json),
            other => Err(format!("format '{other}': expected markdown | json")),
        }
    }
}

/// `Arc<dyn FileSource>` depuis le registre de services.
pub fn source_service(ctx: &crate::dataflow::NodeContext) -> Option<Arc<dyn FileSource>> {
    ctx.service::<Arc<dyn FileSource>>(FILE_SOURCE_SERVICE).cloned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Une base sans le schéma du code dit comment l'avoir**, au lieu de
    /// « unknown entity: File ». Et une base qui a le schéma, même vide, ne
    /// rend pas cette erreur : c'est la déclaration qui manque, pas
    /// l'indexation. On vérifie les mots, pas le texte entier.
    #[cfg(feature = "rag3db-native")]
    #[test]
    fn une_base_non_indexee_dit_d_appeler_index() {
        let racine = tempfile::tempdir().unwrap();
        std::fs::write(racine.path().join("a.rs"), "pub fn a() {}\n").unwrap();
        let arbre = WorkingTree::new(racine.path());
        let conn = crate::Rag3dbConnection::in_memory().expect("base en mémoire");
        let config = crate::CatalogConfig { name: Some("non-indexee".into()), embedding_dim: 4, ..Default::default() };
        let mut catalog = Catalog::new(Box::new(conn), Box::new(crate::embedder::MockEmbedder::new(4)), config);
        catalog.initialize().unwrap();
        let e = read_file(&arbre, Some(&catalog), "a.rs", 0, 10).unwrap_err();
        assert!(e.contains("workspace.index") && e.contains("`index`"), "{e}");
        assert!(!e.contains("unknown entity"), "le vocabulaire du catalogue ne remonte plus : {e}");
        // Le schéma déclaré, base toujours vide : plus d'erreur, la lecture passe.
        crate::code::register_code_schema(&mut catalog, crate::code::default_scope_chunking()).unwrap();
        let lu = read_file(&arbre, Some(&catalog), "a.rs", 0, 10).expect("le schéma déclaré, la lecture passe");
        assert!(lu.total_lines >= 1, "{lu:?}");
        // Une autre erreur du catalogue garde la sienne.
        assert_eq!(
            erreur_du_catalogue(crate::catalog::CatalogError::UnknownEntity("Ailleurs".into())),
            "unknown entity: Ailleurs"
        );
    }

    #[test]
    fn tool_format_has_no_alias() {
        assert!(ToolFormat::parse("markdown").is_ok() && ToolFormat::parse("json").is_ok());
        assert!(ToolFormat::parse("md").is_err(), "l'enum de la fiche dit markdown | json, le parseur aussi");
    }


    /// **Un lien dont la cible sort de la racine n'est ni listé, ni lu, ni
    /// écrit à travers.** Le produit cloud téléchargera des dépôts inconnus :
    /// un lien vers `/etc/…` entrerait dans l'index et sortirait par la
    /// recherche. Il figure dans les écartés, avec sa raison — comme un
    /// secret probable.
    #[cfg(unix)]
    #[test]
    fn un_lien_qui_sort_ne_se_lit_ni_ne_s_ecrit_ni_ne_se_liste() {
        let racine = tempfile::tempdir().unwrap();
        let dehors = tempfile::tempdir().unwrap();
        std::fs::write(dehors.path().join("secret.txt"), "dehors").unwrap();
        std::os::unix::fs::symlink(dehors.path().join("secret.txt"), racine.path().join("lien.txt"))
            .unwrap();
        std::os::unix::fs::symlink(dehors.path(), racine.path().join("sortie")).unwrap();
        let arbre = WorkingTree::new(racine.path());

        let e = arbre.read("lien.txt").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");
        // Le lien peut être un dossier au milieu du chemin : même refus.
        let e = arbre.read("sortie/secret.txt").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");

        let e = arbre.write("lien.txt", "écrasé").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");
        assert_eq!(
            std::fs::read_to_string(dehors.path().join("secret.txt")).unwrap(),
            "dehors",
            "rien n'a traversé"
        );

        let (fichiers, ecartes) = arbre.list_with_exclusions().unwrap();
        assert!(!fichiers.iter().any(|f| f.contains("lien") || f.contains("sortie")), "{fichiers:?}");
        assert!(
            ecartes.iter().any(|(f, r)| f == "lien.txt" && r.contains("lien symbolique")),
            "{ecartes:?}"
        );

        let tout = WorkingTree::new(racine.path()).all_files().list().unwrap();
        assert!(!tout.iter().any(|f| f.contains("lien") || f.contains("sortie")), "{tout:?}");
    }

    /// **Un lien mort se refuse strictement.** Sa cible n'existe pas encore,
    /// donc la canonisation ne dit rien — mais `std::fs::write` le suivrait
    /// et **créerait** la cible, hors du projet. Un agent n'a aucune raison
    /// d'écrire à travers un lien mort.
    #[cfg(unix)]
    #[test]
    fn un_lien_mort_ne_se_traverse_pas() {
        let racine = tempfile::tempdir().unwrap();
        let dehors = tempfile::tempdir().unwrap();
        let cible = dehors.path().join("nouveau.txt");
        std::os::unix::fs::symlink(&cible, racine.path().join("piege.txt")).unwrap();
        std::os::unix::fs::symlink(dehors.path().join("inexistant"), racine.path().join("sortie-morte"))
            .unwrap();
        let arbre = WorkingTree::new(racine.path());

        let e = arbre.write("piege.txt", "créé dehors").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");
        assert!(!cible.exists(), "rien n'a été créé hors du projet");

        // Le lien-dossier mort à mi-chemin : même refus, rien de créé.
        let e = arbre.write("sortie-morte/x.txt", "créé dehors").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");
        assert!(!dehors.path().join("inexistant").exists(), "{e}");

        let e = arbre.read("piege.txt").unwrap_err();
        assert!(e.contains("lien symbolique"), "{e}");
    }

    /// Un lien **interne** — cible sous la racine — continue de marcher : il
    /// se lit et il est listé. C'est l'état du dépôt de l'utilisateur.
    #[cfg(unix)]
    #[test]
    fn un_lien_interne_continue_de_marcher() {
        let racine = tempfile::tempdir().unwrap();
        std::fs::write(racine.path().join("vrai.txt"), "dedans").unwrap();
        std::os::unix::fs::symlink(racine.path().join("vrai.txt"), racine.path().join("alias.txt"))
            .unwrap();
        let arbre = WorkingTree::new(racine.path());
        assert_eq!(arbre.read("alias.txt").unwrap().as_deref(), Some("dedans"));
        let (fichiers, ecartes) = arbre.list_with_exclusions().unwrap();
        assert!(fichiers.contains(&"alias.txt".to_string()), "{fichiers:?}");
        assert!(ecartes.is_empty(), "{ecartes:?}");
    }

    fn snapshot() -> Snapshot {
        Snapshot::new(
            "t",
            [
                ("src/a.rs".to_string(), "fn alpha() {\n    beta();\n}\n\nfn beta() {}\n".to_string()),
                ("src/b.rs".to_string(), (0..300).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n")),
                ("README.md".to_string(), "# Alpha\nbeta is called by alpha\n".to_string()),
            ],
        )
    }

    #[test]
    fn a_closed_policy_refuses_and_an_open_one_reads_outside_the_source() {
        let s = snapshot();
        let outside = std::env::current_dir().unwrap().join("Cargo.toml");
        let outside = outside.to_str().unwrap();

        // Fermée par défaut : « pas dans la source », et on le dit.
        let e = read_file(&s, None, outside, 1, 5).unwrap_err();
        assert!(e.contains("n'est pas autorisée"), "{e}");

        // `*` : « touche à tout » est une configuration légitime.
        let r = read_file_with(&s, None, &RootPolicy::anywhere(), outside, 1, 5).unwrap();
        assert!(r.outside && r.stale.is_none() && r.indexed_hash.is_none());
        assert!(r.to_markdown().contains("outside the index"), "{}", r.to_markdown());
        assert!(r.text.contains("00001| "), "{}", r.text);

        // Une racine permise laisse passer ses descendants, et rien d'autre.
        let policy = RootPolicy::under([std::env::current_dir().unwrap()]);
        assert!(read_file_with(&s, None, &policy, outside, 1, 5).is_ok());
        let e = read_file_with(&s, None, &policy, "/etc/hostname", 1, 5).unwrap_err();
        assert!(e.contains("hors des racines autorisées"), "{e}");

        // Un chemin qui remonte hors de la racine est refusé : on canonise
        // avant de comparer.
        let escaping = format!("{}/../..", std::env::current_dir().unwrap().display());
        assert!(read_file_with(&s, None, &policy, &escaping, 1, 5).is_err());

        // La source garde la priorité : un chemin qu'elle connaît n'est
        // jamais lu sur le disque.
        let r = read_file_with(&s, None, &RootPolicy::anywhere(), "src/a.rs", 1, 5).unwrap();
        assert!(!r.outside);
    }

    #[test]
    fn a_spec_reads_like_an_environment_variable() {
        assert!(RootPolicy::parse("*").resolve(".").is_ok());
        assert!(RootPolicy::closed().is_closed());
        assert!(!RootPolicy::parse("/tmp:/home").is_closed());
        assert!(RootPolicy::parse("").is_closed());
    }

    /// Hors index, les repères viennent d'une analyse à la volée — les mêmes
    /// scopes qu'un fichier indexé, sans rien écrire.
    #[test]
    fn scopes_are_parsed_on_the_fly_outside_the_index() {
        let s = snapshot();
        let dir = std::env::temp_dir().join(format!("rag3weaver-hors-index-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("libre.rs");
        std::fs::write(&file, "fn alpha() {\n    let x = 1;\n}\n\nstruct Beta;\n").unwrap();

        let r = read_file_with(&s, None, &RootPolicy::under([&dir]), file.to_str().unwrap(), 1, 10).unwrap();
        let names: Vec<&str> = r.scopes.iter().map(|s| s.name.as_str()).collect();
        assert!(names.contains(&"alpha"), "{names:?}");
        assert!(r.to_markdown().contains("Scopes:"), "{}", r.to_markdown());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_prefix_that_matches_nothing_says_why() {
        let s = snapshot();
        // Le piège mesuré : la source est enracinée quelque part, le modèle
        // donne le chemin du dépôt.
        let r = list_files(&s, None, Some("extension/rag3weaver/src/"), ListPage::all(50), false).unwrap();
        assert_eq!(r.total, 0);
        let md = r.to_markdown();
        assert!(md.contains("Paths are relative to the root of this source (snapshot:t)"), "{md}");
        assert!(md.contains("Did you mean `src/`?"), "{md}");

        // Sans segment reconnaissable : ce qui existe, et l'appel qui marche.
        let r = list_files(&s, None, Some("lib/"), ListPage::all(50), false).unwrap();
        let md = r.to_markdown();
        assert!(md.contains("`README.md`") && md.contains("`src/`"), "{md}");
        assert!(md.contains("without path_prefix"), "{md}");

        // Un préfixe juste ne dit rien de plus.
        let r = list_files(&s, None, Some("src/"), ListPage::all(50), false).unwrap();
        assert_eq!(r.total, 2);
        assert!(r.hint.is_none());
        assert!(!r.to_markdown().contains("Paths are relative"));
    }

    #[test]
    fn grep_under_a_wrong_prefix_blames_the_prefix_not_the_pattern() {
        let s = snapshot();
        let opts = GrepOptions { path_prefix: Some("extension/src/".into()), ..Default::default() };
        let r = grep_files(&s, None, "alpha", &opts).unwrap();
        assert_eq!(r.files_searched, 0);
        let md = r.to_markdown();
        assert!(md.contains("Did you mean `src/`?"), "{md}");
        assert!(!md.contains("(no match)"), "le motif n'est pas en cause : {md}");
    }

    #[test]
    fn read_numbers_lines_and_paginates() {
        let s = snapshot();
        let r = read_file(&s, None, "src/b.rs", 1, 10).unwrap();
        assert_eq!(r.total_lines, 300);
        assert_eq!(r.lines_read, 10);
        assert!(r.has_more);
        assert!(r.text.starts_with("00001| line 0\n"));
        assert!(r.stale.is_none(), "no catalogue → no staleness verdict");
        let md = r.to_markdown();
        assert!(md.contains("Use offset=11 to continue. Total: 300 lines"), "{md}");
        let last = read_file(&s, None, "src/b.rs", 295, 50).unwrap();
        assert_eq!(last.lines_read, 6);
        assert!(!last.has_more);
        assert!(last.to_markdown().contains("(End of file - 300 lines)"));
        assert!(read_file(&s, None, "nope.rs", 1, 10).is_err());
        let err = read_file(&s, None, "src/dataflow/b.rs", 1, 10).unwrap_err();
        assert!(err.contains("did you mean: src/b.rs"), "{err}");
        let err = read_file(&s, None, "b.rs", 1, 10).unwrap_err();
        assert!(err.contains("did you mean: src/b.rs"), "{err}");
    }

    #[test]
    fn grep_counts_everything_returns_bounded() {
        let s = snapshot();
        let r = grep_files(&s, None, "beta", &GrepOptions::default()).unwrap();
        assert_eq!(r.files_searched, 3);
        assert_eq!(r.total_found, 3, "{:?}", r.matches);
        assert_eq!(r.returned, 3);
        assert_eq!(r.matches[0].path, "README.md");
        assert!(r.matches.iter().all(|m| m.scope.is_none() && m.stale.is_none()));

        let limited = grep_files(&s, None, "line", &GrepOptions { max_results: 5, ..Default::default() }).unwrap();
        assert_eq!(limited.total_found, 300);
        assert_eq!(limited.returned, 5);
        assert!(limited.to_markdown().contains("**showing 5**"));

        let only_rs = grep_files(&s, None, "beta", &GrepOptions { extension: Some("rs".into()), ..Default::default() }).unwrap();
        assert_eq!(only_rs.files_searched, 2);
        assert_eq!(only_rs.total_found, 2);
        let prefixed = grep_files(&s, None, "alpha", &GrepOptions { path_prefix: Some("src/".into()), case_insensitive: true, ..Default::default() }).unwrap();
        assert_eq!(prefixed.total_found, 1);
        assert!(grep_files(&s, None, "(", &GrepOptions::default()).is_err(), "invalid regex is an error, not a silent empty");
    }

    /// **A pattern that matches too much is refused** (P2): no line is returned, the refusal names the
    /// count and the threshold, and says where to narrow with `path_prefix`.
    #[test]
    fn grep_refuses_above_its_threshold_and_names_where_to_narrow() {
        let s = snapshot();
        let err = grep_files(&s, None, "line", &GrepOptions { refuse_above: 100, ..Default::default() }).expect_err("300 matches above 100");
        assert!(err.contains("300") && err.contains("100"), "the count and the threshold: {err}");
        assert!(err.contains("path_prefix") && err.contains("src/"), "where to narrow: {err}");
        assert_eq!(grep_files(&s, None, "line", &GrepOptions { refuse_above: 300, ..Default::default() }).unwrap().total_found, 300, "at the threshold, no refusal");
        assert_eq!(grep_files(&s, None, "line", &GrepOptions::default()).unwrap().total_found, 300, "0 never refuses");
    }

    #[test]
    fn grep_context_is_capped_and_markdown_escapes_pipes() {
        let s = snapshot();
        s.insert("c.txt", "a|b\nneedle `x`\nafter\n");
        let r = grep_files(&s, None, "needle", &GrepOptions { context_lines: 99, ..Default::default() }).unwrap();
        let m = &r.matches[0];
        assert_eq!(m.context_before, vec!["a|b"]);
        assert_eq!(m.context_after, vec!["after"]);
        let md = r.to_markdown();
        assert!(md.contains("a\\|b"), "{md}");
        assert!(md.contains("\\`x\\`"), "{md}");
    }

    #[test]
    fn list_counts_and_filters() {
        let s = snapshot();
        let r = list_files(&s, None, Some("src/"), ListPage::all(0), true).unwrap();
        assert_eq!(r.total, 2);
        assert_eq!(r.entries[0].path, "src/a.rs");
        assert_eq!(r.entries[1].lines, Some(300));
        assert!(r.entries.iter().all(|e| e.indexed.is_none()), "no catalogue → no verdict");
        let bounded = list_files(&s, None, None, ListPage::all(1), false).unwrap();
        assert_eq!((bounded.total, bounded.returned, bounded.next_offset), (3, 1, Some(1)));
        assert!(bounded.to_markdown().starts_with("3 files in 1 folder in the workspace · depth all: 3 files · showing 1–1 of 3 · truncated — next: offset=1\n"), "{}", bounded.to_markdown());
    }

    /// **What grep read, and a scope too heavy refused before the search** (5 December 2026, Lucie: two minutes lost on a
    /// large search): the first line says the bytes read; above `refuse_bytes_above`, the refusal says the mass, the
    /// heaviest folders, and how to narrow; `large: true` or a narrower prefix searches.
    #[test]
    fn grep_says_what_it_read_and_refuses_a_scope_above_its_mass() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("big")).unwrap();
        std::fs::create_dir_all(dir.path().join("small")).unwrap();
        for i in 0..3 {
            std::fs::write(dir.path().join(format!("big/f{i}.txt")), format!("needle {}\n", "x".repeat(2040))).unwrap();
        }
        std::fs::write(dir.path().join("small/s.txt"), "needle\n").unwrap();
        let tree = WorkingTree::new(dir.path());
        let narrow = grep_files(&tree, None, "needle", &GrepOptions { path_prefix: Some("small/".into()), refuse_bytes_above: 1024, ..Default::default() }).unwrap();
        assert_eq!(narrow.bytes_read, 7);
        assert!(narrow.to_markdown().lines().next().unwrap().contains("**Files:** 1 searched, 7 B read |"), "{}", narrow.to_markdown());
        let err = grep_files(&tree, None, "needle", &GrepOptions { refuse_bytes_above: 1024, ..Default::default() }).expect_err("6 KiB above 1 KiB");
        assert!(err.contains("4 files, 6.0 KiB") && err.contains("`big/` 6.0 KiB") && err.contains("path_prefix") && err.contains("large: true"), "{err}");
        let large = grep_files(&tree, None, "needle", &GrepOptions { refuse_bytes_above: 1024, large: true, ..Default::default() }).unwrap();
        assert_eq!((large.files_searched, large.total_found), (4, 4));
    }

    /// The tool's template declares the threshold and `large` (Lucie's rule: what may change its mind lives in a template).
    #[test]
    fn the_grep_template_declares_its_mass_threshold_and_large() {
        let mmd = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("templates/tools/grep.mmd")).unwrap();
        assert!(mmd.contains("%% param: large bool = false"), "{mmd}");
        assert!(mmd.contains("refuse_bytes_above=268435456") && mmd.contains("large=$large"), "{mmd}");
        use crate::dataflow::node_registry::NodeFactory;
        let node = crate::dataflow::code_nodes::GrepNodeFactory.create("g", &serde_json::json!({"pattern": "x", "refuse_bytes_above": 268435456, "large": true}));
        assert!(node.is_ok());
        assert_eq!(crate::dataflow::code_nodes::grep_options_of(&serde_json::json!({"pattern": "x", "refuse_bytes_above": 268435456, "large": true})).map(|o| (o.refuse_bytes_above, o.large)), Ok((268435456, true)));
    }

    /// The size of each folder, from the working tree's metadata without reading the files (5 December 2026).
    #[test]
    fn list_files_says_each_folder_size_from_the_working_tree() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("docs/big")).unwrap();
        std::fs::write(dir.path().join("docs/big/a.md"), vec![b'x'; 2048]).unwrap();
        std::fs::write(dir.path().join("docs/big/b.md"), vec![b'y'; 1024]).unwrap();
        std::fs::write(dir.path().join("notes.md"), "n").unwrap();
        let tree = WorkingTree::new(dir.path());
        assert_eq!(tree.size("docs/big/a.md"), Some(2048));
        let r = list_files(&tree, None, None, ListPage::default(), false).unwrap();
        assert_eq!(r.dirs.iter().map(|d| (d.path.as_str(), d.bytes)).collect::<Vec<_>>(), vec![("docs/", Some(3072))]);
        assert!(r.to_markdown().contains("- `docs/` — 2 files, 3.0 KiB\n"), "{}", r.to_markdown());
    }

    #[test]
    fn edit_replace_is_unique_and_strips_read_prefixes() {
        let s = snapshot();
        // Texte recopié depuis `read`, préfixes compris.
        let op = EditOp::Replace { old: "00002|     beta();".into(), new: "00002|     beta(); // twice\n00003|     beta();".into() };
        let r = edit_file(&s, None, "src/a.rs", &op).unwrap();
        assert!(!r.created);
        assert_eq!((r.lines_before, r.lines_after), (5, 6));
        assert_eq!(r.first_changed_line, Some(2));
        assert!(r.reingest.is_none());
        let after = s.read("src/a.rs").unwrap().unwrap();
        assert!(after.contains("    beta(); // twice\n    beta();\n"), "{after}");
        // Ambigu : `beta();` apparaît maintenant deux fois.
        let err = edit_file(&s, None, "src/a.rs", &EditOp::Replace { old: "beta();".into(), new: "x".into() }).unwrap_err();
        assert!(err.contains("appears 2 times"), "{err}");
        let err = edit_file(&s, None, "src/a.rs", &EditOp::Replace { old: "gamma();".into(), new: "x".into() }).unwrap_err();
        assert!(err.contains("not found"), "{err}");
        let err = edit_file(&s, None, "new.rs", &EditOp::Replace { old: "a".into(), new: "b".into() }).unwrap_err();
        assert!(err.contains("full write"), "{err}");
        let w = edit_file(&s, None, "new.rs", &EditOp::Write { content: "fn fresh() {}\n".into() }).unwrap();
        assert!(w.created && w.lines_after == 1);
        assert_eq!(s.read("new.rs").unwrap().unwrap(), "fn fresh() {}\n");
    }

    #[test]
    fn prefixes_are_stripped_only_when_every_line_has_one() {
        assert_eq!(strip_line_prefixes("00001| a\n00002| b\n"), "a\nb\n");
        assert_eq!(strip_line_prefixes("00001| a\nb\n"), "00001| a\nb\n");
        assert_eq!(strip_line_prefixes("plain"), "plain");
    }

    /// **L'édition humaine de l'IDE** (B1, 18 octobre 2026) : sur une empreinte
    /// périmée rien n'est écrit, et le refus porte l'empreinte actuelle ; sur la
    /// bonne, le contenu est écrit tel quel (pas de retrait des préfixes de `read`).
    #[test]
    fn une_edition_sur_une_empreinte_perimee_n_ecrit_rien() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("a.rs"), "fn a() {}\n").unwrap();
        let wt = WorkingTree::new(d.path());
        let lue = read_file_raw(&wt, &RootPolicy::closed(), "a.rs").unwrap();
        // Un autre éditeur passe entre la lecture et l'enregistrement.
        std::fs::write(d.path().join("a.rs"), "fn a() { autre(); }\n").unwrap();
        let err = edit_file_with_hash(&wt, None, "a.rs", &EditOp::Write { content: "fn a() { moi(); }\n".into() }, Some(&lue.content_hash))
            .unwrap_err();
        assert!(err.starts_with(STALE_EDIT), "{err}");
        let actuel = crate::hash::content_hash("fn a() { autre(); }\n");
        assert!(err.contains(&actuel), "le refus porte l'empreinte actuelle : {err}");
        assert_eq!(std::fs::read_to_string(d.path().join("a.rs")).unwrap(), "fn a() { autre(); }\n", "rien n'est écrit");
        // Relue, la même édition passe — telle quelle, même ce qui ressemble à un préfixe.
        let relue = read_file_raw(&wt, &RootPolicy::closed(), "a.rs").unwrap();
        let tel_quel = "00001| garde ce texte\n";
        let r = edit_file_with_hash(&wt, None, "a.rs", &EditOp::Write { content: tel_quel.into() }, Some(&relue.content_hash)).unwrap();
        assert_eq!(std::fs::read_to_string(d.path().join("a.rs")).unwrap(), tel_quel);
        assert_eq!(r.content_hash, crate::hash::content_hash(tel_quel));
        // Un fichier disparu depuis la lecture refuse aussi.
        std::fs::remove_file(d.path().join("a.rs")).unwrap();
        let err = edit_file_with_hash(&wt, None, "a.rs", &EditOp::Write { content: "x".into() }, Some(&r.content_hash)).unwrap_err();
        assert!(err.starts_with(STALE_EDIT) && err.contains("n'existe plus"), "{err}");
        assert!(!d.path().join("a.rs").exists());
    }

    /// **La lecture brute rend le fichier exact** : fins de ligne `\r\n`, pas de
    /// saut final, une ligne de plus de 2000 caractères — et l'empreinte du tout.
    #[test]
    fn la_lecture_brute_rend_le_fichier_exact() {
        let d = tempfile::tempdir().unwrap();
        let texte = format!("une\r\ndeux {}\r\ntrois sans saut final", "x".repeat(3000));
        std::fs::write(d.path().join("b.txt"), &texte).unwrap();
        let wt = WorkingTree::new(d.path());
        let r = read_file_raw(&wt, &RootPolicy::closed(), "b.txt").unwrap();
        assert_eq!(r.content, texte);
        assert_eq!(r.content_hash, crate::hash::content_hash(&texte));
        assert!(!r.outside);
        assert_eq!(r.bytes, texte.len());
    }

    /// **Hors du worktree, ni lecture brute ni écriture**, même avec une empreinte.
    #[test]
    fn hors_du_worktree_l_edition_humaine_refuse() {
        let d = tempfile::tempdir().unwrap();
        let wt = WorkingTree::new(d.path().join("arbre"));
        std::fs::create_dir_all(d.path().join("arbre")).unwrap();
        std::fs::write(d.path().join("dehors.rs"), "secret").unwrap();
        let h = crate::hash::content_hash("secret");
        for chemin in ["../dehors.rs", d.path().join("dehors.rs").to_str().unwrap()] {
            assert!(read_file_raw(&wt, &RootPolicy::closed(), chemin).is_err(), "{chemin}");
            assert!(edit_file_with_hash(&wt, None, chemin, &EditOp::Write { content: "écrasé".into() }, Some(&h)).is_err(), "{chemin}");
        }
        assert_eq!(std::fs::read_to_string(d.path().join("dehors.rs")).unwrap(), "secret");
    }

    #[test]
    fn working_tree_refuses_escaping_paths() {
        let wt = WorkingTree::new(env!("CARGO_MANIFEST_DIR"));
        assert!(wt.read("../Cargo.toml").is_err());
        assert!(wt.read("/etc/passwd").is_err());
        assert!(wt.read("Cargo.toml").unwrap().is_some());
        assert!(wt.read("does-not-exist.rs").unwrap().is_none());
        assert!(wt.cursor().starts_with("worktree:"));
    }
}

// ─── Le répertoire courant ───────────────────────────────────────────────────

/// Le service qui porte le répertoire courant : `Arc<Cwd>`.
pub const CWD_SERVICE: &str = "cwd";

/// **Où l'agent se tient.** Un chemin absolu, comme dans un vrai terminal.
///
/// C'est la quatrième notion qu'on appelait « racine », et la seule qui bouge
/// pendant un tour (`render_nodes::PathLens` documente les trois autres). Elle
/// ne restreint rien : c'est [`RootPolicy`] qui dit ce qu'on peut toucher et
/// `WorkDomain` ce qu'on voit dans l'index. Elle dit seulement **par rapport à
/// quoi un chemin s'écrit et se lit**.
///
/// **Absolu, et jamais réécrit.** Une première version gardait un chemin
/// relatif à la source et faisait de sa racine « le monde » : `cd ~` y
/// ramenait à la racine de la source, et `cd ..` depuis la racine était refusé
/// au motif qu'« il n'y a rien au-dessus ». Les deux étaient des **mensonges**.
/// Un agent à qui on ment sur sa position ne peut pas raisonner sur ce qu'il
/// voit. `cd ~` doit aller à `$HOME` et, si `$HOME` n'est pas autorisé, dire
/// *« vous n'y avez pas accès »* — pas prétendre y être allé. Et `~/x/y/src`
/// qui retombe dans une racine permise doit marcher : c'est ce que
/// [`RootPolicy::resolve`] fait déjà, en canonisant **avant** d'autoriser.
///
/// Ce que ça répare, mesuré : `read`, `grep`, `list` et `edit` parlent en
/// chemins relatifs à la source, tandis que `search` rendait l'absolu du
/// catalogue (le stockage est absolu depuis le doc 04 v3). Chaque ligne de
/// résultat portait soixante caractères de préfixe payés en jetons, et
/// l'agent devait traduire de tête (`fil-search-repare.md`, 28 août 2026).
#[derive(Debug)]
pub struct Cwd {
    ou: std::sync::Mutex<PathBuf>,
}

impl Cwd {
    /// Au départ, quelque part. En pratique : la racine de la source.
    pub fn at(depart: impl Into<PathBuf>) -> Self {
        Self { ou: std::sync::Mutex::new(depart.into()) }
    }

    pub fn get(&self) -> PathBuf {
        self.ou.lock().map(|g| g.clone()).unwrap_or_default()
    }

    /// **Se déplacer, si c'est permis.**
    ///
    /// `~` est `$HOME`, un chemin absolu est absolu, un relatif part d'ici.
    /// La permission est celle de `permis` — la source **plus** les racines
    /// que l'opérateur a ouvertes. Le refus porte la liste : on n'apprend pas
    /// sa frontière en s'y cognant.
    pub fn cd(&self, ou: &str, permis: &RootPolicy) -> Result<PathBuf, String> {
        let vise = self.expand(ou.trim());
        let cible = permis.resolve(&vise.to_string_lossy())?;
        if !cible.is_dir() {
            return Err(format!("'{ou}' n'est pas un répertoire"));
        }
        if let Ok(mut g) = self.ou.lock() {
            *g = cible.clone();
        }
        Ok(cible)
    }

    /// Ce que l'utilisateur a tapé, en chemin de système de fichiers — sans
    /// encore rien autoriser. La canonisation et la permission sont l'affaire
    /// de [`RootPolicy::resolve`], et dans cet ordre.
    fn expand(&self, ou: &str) -> PathBuf {
        let maison = || std::env::var("HOME").map(PathBuf::from).unwrap_or_default();
        if ou.is_empty() || ou == "~" {
            return maison();
        }
        if let Some(reste) = ou.strip_prefix("~/") {
            return maison().join(reste);
        }
        let p = Path::new(ou);
        if p.is_absolute() { p.to_path_buf() } else { self.get().join(p) }
    }

    /// La ligne que l'agent lit dans son invite.
    ///
    /// Relative à la source quand on est dedans — c'est le cas courant et
    /// c'est plus court — absolue sinon, parce qu'alors le dire est
    /// justement l'information.
    pub fn describe(&self, racine: &Path) -> String {
        let ou = self.get();
        match ou.strip_prefix(racine) {
            Ok(reste) if reste.as_os_str().is_empty() => format!("répertoire courant : {} (racine)", racine.display()),
            Ok(reste) => format!("répertoire courant : {}/", reste.display()),
            Err(_) => format!("répertoire courant : {} (hors de la source)", ou.display()),
        }
    }
}

impl RootPolicy {
    /// Les racines permises, telles qu'on les montre à un agent.
    ///
    /// Un agent doit pouvoir **demander** sa frontière, pas seulement la
    /// découvrir en s'y cognant. `*` et « rien » sont des réponses, pas des
    /// cas d'erreur.
    pub fn describe(&self) -> String {
        if self.anywhere {
            return "tout le système de fichiers (`*`)".to_string();
        }
        if self.roots.is_empty() {
            return "rien hors de la source".to_string();
        }
        self.roots.iter().map(|r| r.display().to_string()).collect::<Vec<_>>().join(", ")
    }

    /// Les racines, telles quelles.
    pub fn roots(&self) -> &[PathBuf] {
        &self.roots
    }
}

#[cfg(test)]
mod cwd_tests {
    use super::*;

    fn ici() -> PathBuf {
        PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap())
    }

    /// **On se déplace où on a le droit, et on s'entend dire non ailleurs.**
    ///
    /// Le point de la manche : `cd ~` ne doit pas mentir. Il ne ramène pas à
    /// la racine de la source en faisant semblant ; il dit qu'on n'y a pas
    /// accès, **et ce à quoi on en a**.
    #[test]
    fn cd_ne_ment_pas_sur_ou_on_est() {
        let racine = ici();
        let permis = RootPolicy::under([racine.clone()]);
        let c = Cwd::at(&racine);

        // Descendre : relatif à là où on est.
        let dans = c.cd("src/dataflow", &permis).unwrap();
        assert!(dans.ends_with("src/dataflow"), "{dans:?}");
        assert_eq!(c.describe(&racine), "répertoire courant : src/dataflow/");

        // Remonter : autorisé tant qu'on reste dans une racine permise.
        c.cd("..", &permis).unwrap();
        assert_eq!(c.describe(&racine), "répertoire courant : src/");

        // `~` va vraiment à la maison — et se fait refuser, **avec la liste**.
        let e = c.cd("~", &permis).unwrap_err();
        assert!(e.contains("hors des racines autorisées"), "{e}");
        assert!(e.contains(&racine.display().to_string()), "le refus porte la liste : {e}");
        assert!(c.get().ends_with("src"), "un refus ne déplace pas : {:?}", c.get());

        // Un détour par la maison qui **retombe** dans le permis est permis :
        // c'est la canonisation qui décide, pas la forme écrite.
        let par_la_maison = format!("{}/..{}", racine.display(), "/rag3weaver/src");
        c.cd(&par_la_maison, &permis).unwrap();
        assert!(c.get().ends_with("src"), "{:?}", c.get());

        // Et sortir par le haut se fait refuser comme le reste — pas
        // « il n'y a rien au-dessus », qui serait faux.
        let e = c.cd("/etc", &permis).unwrap_err();
        assert!(e.contains("hors des racines autorisées"), "{e}");
    }

    /// Un agent peut demander sa frontière au lieu de la deviner.
    #[test]
    fn les_racines_permises_se_disent() {
        assert_eq!(RootPolicy::anywhere().describe(), "tout le système de fichiers (`*`)");
        assert_eq!(RootPolicy::closed().describe(), "rien hors de la source");
        let p = RootPolicy::under([PathBuf::from("/a"), PathBuf::from("/b")]);
        assert_eq!(p.describe(), "/a, /b");
        assert_eq!(p.roots().len(), 2);
    }
}

/// Witnesses: the read tools never show a secret file (22 Nov 2026, the dry run of the auto mode).
#[cfg(test)]
#[path = "code_tools_secret_reads_tests.rs"]
mod secret_reads_tests;
