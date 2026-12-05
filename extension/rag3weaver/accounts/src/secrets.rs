//! Local credential injection until the shared HandleSource/coffre capability is available.
//! Only the host opens the explicitly supplied private file. The configuration carries references, never values.
use super::SecretSource;
#[cfg(unix)]
use std::io::Read;
use std::{collections::BTreeMap, path::Path};

pub const SECRET_FILE_ENV: &str = "RAG3WEAVER_AUTH_SECRET_FILE";
pub struct FileSecrets(BTreeMap<String, String>);
impl FileSecrets {
    pub fn load(path: &Path) -> Result<Self, &'static str> {
        #[cfg(not(unix))]
        {
            let _ = path;
            Err("a_platform_credential_source_is_required")
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
            let file = std::fs::OpenOptions::new()
                .read(true)
                .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
                .open(path)
                .map_err(|_| "auth_secret_file_unavailable")?;
            let m = file.metadata().map_err(|_| "auth_secret_file_unavailable")?;
            // SAFETY: geteuid has no preconditions or pointers.
            if !m.is_file() || m.uid() != unsafe { libc::geteuid() } || m.mode() & 0o077 != 0 || m.len() > 65_536 {
                return Err("auth_secret_file_must_be_private_and_owned_by_the_host");
            }
            let mut raw = Vec::new();
            file.take(65_537)
                .read_to_end(&mut raw)
                .map_err(|_| "auth_secret_file_unavailable")?;
            if raw.len() > 65_536 {
                return Err("auth_secret_file_too_large");
            }
            let values: BTreeMap<String, String> = serde_json::from_slice(&raw).map_err(|_| "invalid_auth_secret_file")?;
            if values.is_empty() || values.iter().any(|(k, v)| !k.starts_with("secret://") || v.is_empty()) {
                return Err("invalid_auth_secret_file");
            }
            Ok(Self(values))
        }
    }
}
impl SecretSource for FileSecrets {
    fn resolve(&self, reference: &str) -> Result<Vec<u8>, &'static str> {
        self.0
            .get(reference)
            .map(|s| s.as_bytes().to_vec())
            .ok_or("auth_secret_reference_unavailable")
    }
}

/// Secrets held in memory, given by the host (an embedded host that has its own vault, or a witness).
pub struct MemorySecrets(BTreeMap<String, Vec<u8>>);
impl MemorySecrets {
    pub fn new<K: Into<String>>(values: impl IntoIterator<Item = (K, Vec<u8>)>) -> Self {
        Self(values.into_iter().map(|(k, v)| (k.into(), v)).collect())
    }
}
impl SecretSource for MemorySecrets {
    fn resolve(&self, reference: &str) -> Result<Vec<u8>, &'static str> {
        self.0.get(reference).cloned().ok_or("secret_unavailable")
    }
}
