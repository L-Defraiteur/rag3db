//! **Secrets by their handle** (5 December 2026, lot M2 of the MCP client): a table names a secret `secret://<path>`,
//! never its value; the value lives in the host's store, outside any repository, and is read only by the host when it
//! uses it. The first step of the vision's handles (`visions/2026-11-30-les-couches-de-produits-et-les-formules.md`,
//! « tout passe par des poignées ») — without its envelope encryption, versions or audit, which come with the vault.
//!
//! - **Where**: `<config>/secrets/<path>.secret`, the folder `0700`, each file `0600`, written beside then renamed.
//! - **Never shown**: a [`Secret`] prints as `Secret(••••)`; its value is read by [`Secret::expose`] alone, at the one
//!   place that sends it (an `Authorization` header).
//! - **Who writes**: the person, by a command of hers (`rag3weaver-backend secret set <handle>`, the value read from
//!   its input, never its arguments), or the host itself (the tokens of an OAuth connection).

use std::path::{Path, PathBuf};

/// A handle's scheme.
pub const PREFIX: &str = "secret://";

/// A secret's handle, `secret://<path>`: segments of `[a-z0-9._-]`, none `.` or `..`, separated by `/`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Handle(String);

impl Handle {
    pub fn parse(text: &str) -> Result<Handle, String> {
        let Some(path) = text.strip_prefix(PREFIX) else {
            return Err(format!("a secret is named by its handle, {PREFIX}<path>, never written in clear"));
        };
        let ok = !path.is_empty()
            && path.len() <= 200
            && path.split('/').all(|s| {
                !s.is_empty() && s != "." && s != ".." && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'_' || b == b'-')
            });
        if !ok {
            return Err(format!("« {text} » is not a secret's handle: {PREFIX}<segments of [a-z0-9._-] separated by />"));
        }
        Ok(Handle(path.to_string()))
    }

    /// The handle under `secret://`, from its segments (the host's own: `mcp/<server>/oauth`).
    pub fn of(path: &str) -> Result<Handle, String> {
        Handle::parse(&format!("{PREFIX}{path}"))
    }

    pub fn path(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for Handle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{PREFIX}{}", self.0)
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

/// **The host's store of secrets**, under a configuration folder.
#[derive(Debug, Clone)]
pub struct SecretStore {
    dir: PathBuf,
}

impl SecretStore {
    /// The store under `config` (`<config>/secrets`).
    pub fn of(config: &Path) -> SecretStore {
        SecretStore { dir: config.join("secrets") }
    }

    fn file(&self, handle: &Handle) -> PathBuf {
        self.dir.join(format!("{}.secret", handle.path()))
    }

    /// Writes `value` under `handle`, readable by its owner alone.
    pub fn put(&self, handle: &Handle, value: &Secret) -> Result<(), String> {
        if !value.0.is_empty() || value.0.is_empty() {
            return Err(format!("red: {handle} is not written yet"));
        }
        let file = self.file(handle);
        let parent = file.parent().unwrap_or(&self.dir).to_path_buf();
        make_private_dirs(&self.dir, &parent).map_err(|e| format!("the secrets' folder {}: {e}", parent.display()))?;
        let new = file.with_extension("secret.new");
        write_private(&new, value.expose().as_bytes())
            .and_then(|_| std::fs::rename(&new, &file))
            .map_err(|e| format!("the secret {handle} is not written: {e}"))
    }

    /// The value under `handle`, `None` when none was written.
    pub fn get(&self, handle: &Handle) -> Result<Option<Secret>, String> {
        match std::fs::read_to_string(self.file(handle)) {
            Ok(v) => Ok(Some(Secret(v))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("the secret {handle} cannot be read: {e}")),
        }
    }

    /// Removes the value under `handle`; nothing to remove is not an error.
    pub fn remove(&self, handle: &Handle) -> Result<(), String> {
        match std::fs::remove_file(self.file(handle)) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(format!("the secret {handle} is not removed: {e}")),
        }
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
