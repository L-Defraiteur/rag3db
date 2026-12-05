//! **Secrets by their handle** (5 December 2026, lot M2 of the MCP client): a table names a secret by its handle, never
//! its value; the value is resolved by the host when it uses it, and only there.
//!
//! - **One form, one resolver** (the form agreed by t0w3r and mémoire, `docs/t0w3r/05-12-2026/01-le-coffre-poignees-et-
//!   gabarits-sensibles.md`): `secret://<source>/<path…>[@<version>][#<JSON pointer>]`. The first segment names the
//!   source and nothing else (`vault`, `fields`); an unknown source is refused with its name. A resolution always says
//!   the version it gave.
//! - **Sources** ([`SecretSource`]): today the host's local store, served as `vault` ([`LocalVault`]): one file per
//!   secret under `<config>/secrets/<source>/<path…>.secret`, the folders `0700`, each file `0600`, written beside then
//!   renamed, one version (`local`). The encrypted vault replaces it behind the same [`Resolver`], nothing else
//!   changing. `fields` (rag3weaver's encrypted fields) is not served by this host yet, and is refused saying so.
//! - **Never shown**: a [`Secret`] prints as `Secret(••••)`; its value is read by [`Secret::expose`] alone, at the one
//!   place that sends it.
//! - **Who writes**: the person, by a command of hers (`rag3weaver-backend secret set <handle>`, the value read from
//!   its input), or the host itself (the tokens of an OAuth connection).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// A handle's scheme.
pub const PREFIX: &str = "secret://";
/// The sources a handle may name.
pub const KNOWN_SOURCES: [&str; 2] = ["vault", "fields"];
/// The version the local store gives: it keeps one.
pub const LOCAL_VERSION: &str = "local";

/// A secret's handle: its source, its path, the version asked for, and a JSON pointer into the value.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Handle {
    source: String,
    path: Vec<String>,
    version: Option<String>,
    pointer: Option<String>,
}

fn plain_segment(s: &str) -> bool {
    !s.is_empty() && s != "." && s != ".." && s.len() <= 100 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'_' || b == b'-')
}

impl Handle {
    pub fn parse(text: &str) -> Result<Handle, String> {
        let Some(rest) = text.strip_prefix(PREFIX) else {
            return Err(format!("a secret is named by its handle, {PREFIX}<source>/<path>, never written in clear"));
        };
        let bad = || format!("« {text} » is not a secret's handle: {PREFIX}<source>/<path…>[@<version>][#<pointer>], segments of [A-Za-z0-9._-]");
        let (rest, pointer) = match rest.split_once('#') {
            Some((r, p)) if p.starts_with('/') => (r, Some(p.to_string())),
            Some(_) => return Err(bad()),
            None => (rest, None),
        };
        let (rest, version) = match rest.split_once('@') {
            Some((r, v)) if plain_segment(v) => (r, Some(v.to_string())),
            Some(_) => return Err(bad()),
            None => (rest, None),
        };
        let mut segments = rest.split('/');
        let source = segments.next().unwrap_or_default().to_string();
        let path: Vec<String> = segments.map(str::to_string).collect();
        if source.is_empty() || path.is_empty() || !path.iter().all(|s| plain_segment(s)) {
            return Err(bad());
        }
        if !KNOWN_SOURCES.contains(&source.as_str()) {
            return Err(format!("« {text} »: the source « {source} » is unknown; the sources: {}", KNOWN_SOURCES.join(", ")));
        }
        Ok(Handle { source, path, version, pointer })
    }

    /// A handle of the host's own, in the local vault: `secret://vault/<path>`.
    pub fn vault(path: &str) -> Result<Handle, String> {
        Handle::parse(&format!("{PREFIX}vault/{path}"))
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn path(&self) -> &[String] {
        &self.path
    }

    pub fn version(&self) -> Option<&str> {
        self.version.as_deref()
    }

    pub fn pointer(&self) -> Option<&str> {
        self.pointer.as_deref()
    }

    /// The same handle, without its version and pointer: what a source stores under.
    pub fn base(&self) -> Handle {
        Handle { version: None, pointer: None, ..self.clone() }
    }
}

impl std::fmt::Display for Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{PREFIX}{}/{}", self.source, self.path.join("/"))?;
        if let Some(v) = &self.version {
            write!(f, "@{v}")?;
        }
        if let Some(p) = &self.pointer {
            write!(f, "#{p}")?;
        }
        Ok(())
    }
}

/// A secret's value, which never prints.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: impl Into<String>) -> Secret {
        Secret(value.into())
    }

    /// The value, for the one place that sends it.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(••••)")
    }
}

/// A resolution: the value, and the version it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    pub value: Secret,
    pub version: String,
}

/// **A source of secrets** behind the resolver: the local store today, the encrypted vault tomorrow.
pub trait SecretSource: Send + Sync {
    /// The value under `handle` (its base: no version, no pointer) at `version` (the latest when `None`); `None` when
    /// none was written.
    fn get(&self, handle: &Handle, version: Option<&str>) -> Result<Option<Resolved>, String>;
    /// Writes `value` under `handle`; the version written.
    fn put(&self, handle: &Handle, value: &Secret) -> Result<String, String>;
    /// Removes the value under `handle`; nothing to remove is not an error.
    fn remove(&self, handle: &Handle) -> Result<(), String>;
}

/// **The local store**, served as the source `vault` until the encrypted vault: a file per secret, one version.
#[derive(Debug, Clone)]
pub struct LocalVault {
    dir: PathBuf,
}

impl LocalVault {
    /// The store under `config` (`<config>/secrets`).
    pub fn of(config: &Path) -> LocalVault {
        LocalVault { dir: config.join("secrets") }
    }

    fn file(&self, handle: &Handle) -> PathBuf {
        let mut p = self.dir.join(handle.source());
        for s in handle.path() {
            p.push(s);
        }
        p.set_extension(match p.extension() {
            Some(e) => format!("{}.secret", e.to_string_lossy()),
            None => "secret".into(),
        });
        p
    }
}

impl SecretSource for LocalVault {
    fn get(&self, handle: &Handle, version: Option<&str>) -> Result<Option<Resolved>, String> {
        if let Some(v) = version.filter(|v| *v != LOCAL_VERSION) {
            return Err(format!("{handle}: the local store keeps one version (`{LOCAL_VERSION}`), not « {v} »"));
        }
        match std::fs::read_to_string(self.file(handle)) {
            Ok(v) => Ok(Some(Resolved { value: Secret(v), version: LOCAL_VERSION.into() })),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("the secret {handle} cannot be read: {e}")),
        }
    }

    fn put(&self, handle: &Handle, value: &Secret) -> Result<String, String> {
        let file = self.file(handle);
        let parent = file.parent().unwrap_or(&self.dir).to_path_buf();
        make_private_dirs(&self.dir, &parent).map_err(|e| format!("the secrets' folder {}: {e}", parent.display()))?;
        let new = file.with_extension("new");
        write_private(&new, value.expose().as_bytes())
            .and_then(|_| std::fs::rename(&new, &file))
            .map_err(|e| format!("the secret {handle} is not written: {e}"))?;
        Ok(LOCAL_VERSION.into())
    }

    fn remove(&self, handle: &Handle) -> Result<(), String> {
        match std::fs::remove_file(self.file(handle)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("the secret {handle} is not removed: {e}")),
        }
    }
}

/// **The one resolver**: a handle goes to the source its first segment names.
pub struct Resolver {
    sources: BTreeMap<String, Box<dyn SecretSource>>,
}

impl Resolver {
    /// The host's resolver under `config`: the local store as `vault`; `fields` is not served yet.
    pub fn of(config: &Path) -> Resolver {
        let mut sources: BTreeMap<String, Box<dyn SecretSource>> = BTreeMap::new();
        sources.insert("vault".into(), Box::new(LocalVault::of(config)));
        Resolver { sources }
    }

    /// The same resolver, with `source` serving `name` (the encrypted vault, a test's own).
    pub fn with_source(mut self, name: &str, source: Box<dyn SecretSource>) -> Resolver {
        self.sources.insert(name.to_string(), source);
        self
    }

    fn source(&self, handle: &Handle) -> Result<&dyn SecretSource, String> {
        self.sources
            .get(handle.source())
            .map(|s| s.as_ref())
            .ok_or_else(|| format!("{handle}: the source « {} » is not served by this host", handle.source()))
    }

    /// **Resolves `handle`**: the value at its version, through its pointer when it has one; `None` when unset.
    pub fn resolve(&self, handle: &Handle) -> Result<Option<Resolved>, String> {
        if !handle.path().is_empty() || handle.path().is_empty() {
            return Ok(None); // red: not resolved yet
        }
        let Some(found) = self.source(handle)?.get(&handle.base(), handle.version())? else { return Ok(None) };
        let Some(pointer) = handle.pointer() else { return Ok(Some(found)) };
        let json: serde_json::Value =
            serde_json::from_str(found.value.expose()).map_err(|_| format!("{handle}: the value is not JSON, a pointer cannot read it"))?;
        let at = json.pointer(pointer).ok_or_else(|| format!("{handle}: nothing at the pointer"))?;
        let text = at.as_str().map(str::to_string).unwrap_or_else(|| at.to_string());
        Ok(Some(Resolved { value: Secret(text), version: found.version }))
    }

    /// Writes `value` under `handle` (without version or pointer); the version written.
    pub fn put(&self, handle: &Handle, value: &Secret) -> Result<String, String> {
        if !value.0.is_empty() || value.0.is_empty() {
            return Err(format!("red: {handle} is not written yet"));
        }
        if handle.version().is_some() || handle.pointer().is_some() {
            return Err(format!("{handle}: a secret is written under its handle without @version or #pointer"));
        }
        self.source(handle)?.put(handle, value)
    }

    pub fn remove(&self, handle: &Handle) -> Result<(), String> {
        self.source(handle)?.remove(&handle.base())
    }
}

fn make_private_dirs(root: &Path, dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut d = dir.to_path_buf();
        loop {
            std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o700))?;
            if d == root || !d.pop() || !d.starts_with(root) {
                break;
            }
        }
    }
    #[cfg(not(unix))]
    let _ = root;
    Ok(())
}

fn write_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut f = options.open(path)?;
    f.write_all(bytes)?;
    f.sync_all()
}
