//! Internal receiver: bytes live directly in the task WORKSPACE, never a hidden copy depot.
//! The host must opt in with explicit bounds. No parser, copy tool or purge policy.
use super::teammate::TeammateFiles;
use serde::{Deserialize, Serialize};
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::{
    io::{Read, Write},
    path::{Path, PathBuf},
};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub(crate) struct Reference {
    pub(crate) handle: String,
    pub(crate) path: String,
    pub(crate) name: String,
    pub(crate) scope: String,
    pub(crate) bytes: usize,
    pub(crate) sha256: String,
}
pub(crate) struct Store {
    root: PathBuf,
    records: PathBuf,
    scope: String,
    max_bytes: usize,
}
fn hash(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(b))
}
fn directory(p: &Path) -> Result<(), String> {
    match std::fs::DirBuilder::new().mode(0o700).create(p) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(e.to_string()),
    }
    let m = std::fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if !m.is_dir() || m.file_type().is_symlink() {
        return Err("storage directory is not an owned regular directory".into());
    }
    Ok(())
}
fn existing_directory(p: &Path) -> Result<(), String> {
    let m = std::fs::symlink_metadata(p).map_err(|e| e.to_string())?;
    if m.is_dir() && !m.file_type().is_symlink() {
        Ok(())
    } else {
        Err("storage directory replaced or symlinked".into())
    }
}
fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 250
        && !matches!(name, "." | "..")
        && !name
            .chars()
            .any(|c| c.is_control() || matches!(c, '/' | '\\'))
}
fn new_file(path: &Path) -> Result<std::fs::File, String> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(|e| e.to_string())
}
fn bounded_read(path: &Path, max: usize) -> Result<Vec<u8>, String> {
    let f = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW)
        .open(path)
        .map_err(|e| e.to_string())?;
    if !f.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("not a regular file".into());
    }
    let mut b = Vec::new();
    f.take(max.saturating_add(1) as u64)
        .read_to_end(&mut b)
        .map_err(|e| e.to_string())?;
    if b.len() > max {
        return Err("stored version exceeds fixture bound".into());
    }
    Ok(b)
}
// Cleanup touches ONLY the newly reserved occurrence. No sweep of user work or retention policy.
struct Pending {
    dir: PathBuf,
    record: PathBuf,
    record_owned: bool,
    committed: bool,
}
impl Drop for Pending {
    fn drop(&mut self) {
        if !self.committed {
            let _ = std::fs::remove_dir_all(&self.dir);
            if self.record_owned {
                let _ = std::fs::remove_file(&self.record);
            }
        }
    }
}
impl Store {
    pub(crate) fn open(
        files: &TeammateFiles,
        workspace: &Path,
        max_bytes: usize,
    ) -> Result<Self, String> {
        let store = Self::locate(files, workspace, max_bytes)?;
        directory(&store.root)?;
        directory(&store.records)?;
        Ok(store)
    }
    // Resolve only the host-owned locations, without creating any state.
    fn locate(files: &TeammateFiles, workspace: &Path, max_bytes: usize) -> Result<Self, String> {
        let workspace = workspace.canonicalize().map_err(|e| e.to_string())?;
        let task = files.dir.canonicalize().map_err(|e| e.to_string())?;
        Ok(Self { root:workspace.join("pieces"), records:task.join("attachment-records-private"), scope:files.key.clone(), max_bytes })
    }
    pub(crate) fn open_readonly(files: &TeammateFiles, workspace: &Path, max_bytes: usize) -> Result<ReadOnlyStore, String> {
        let store = Self::locate(files, workspace, max_bytes)?;
        existing_directory(&store.root)?;
        existing_directory(&store.records)?;
        Ok(ReadOnlyStore(store))
    }
    pub(crate) fn put(&self, name: &str, bytes: &[u8]) -> Result<Reference, String> {
        self.put_before_publish(name, bytes, |_| Ok(()))
    }
    fn put_before_publish(
        &self,
        name: &str,
        bytes: &[u8],
        before: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<Reference, String> {
        if !valid_name(name) || bytes.len() > self.max_bytes {
            return Err("fixture bounds or invalid name".into());
        }
        existing_directory(&self.root)?;
        existing_directory(&self.records)?;
        let mut id = String::new();
        let mut dir = PathBuf::new();
        for _ in 0..8 {
            let mut random = [0u8; 16];
            getrandom::fill(&mut random)
                .map_err(|e| format!("occurrence entropy unavailable: {e}"))?;
            id = random.iter().map(|b| format!("{b:02x}")).collect();
            dir = self.root.join(&id);
            match std::fs::DirBuilder::new().mode(0o700).create(&dir) {
                Ok(()) => break,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    dir = PathBuf::new();
                    continue;
                }
                Err(e) => return Err(e.to_string()),
            }
        }
        if dir.as_os_str().is_empty() {
            return Err("cannot reserve a fresh occurrence".into());
        }
        let record_path = self.records.join(format!("{id}.json"));
        let mut pending = Pending {
            dir: dir.clone(),
            record: record_path.clone(),
            record_owned: false,
            committed: false,
        };
        let r = Reference {
            handle: format!("attachment:{id}"),
            path: format!("pieces/{id}/file-{name}"),
            name: name.into(),
            scope: self.scope.clone(),
            bytes: bytes.len(),
            sha256: hash(bytes),
        };
        let staged = dir.join(".content.pending");
        let mut f = new_file(&staged)?;
        f.write_all(bytes)
            .and_then(|_| f.sync_all())
            .map_err(|e| e.to_string())?;
        drop(f);
        // This trusted index is not another copy of the payload. Before the final rename, it cannot resolve.
        let mut meta = new_file(&record_path)?;
        pending.record_owned = true;
        meta.write_all(&serde_json::to_vec(&r).map_err(|e| e.to_string())?)
            .and_then(|_| meta.sync_all())
            .map_err(|e| e.to_string())?;
        drop(meta);
        before(&r.handle)?;
        // Fresh occurrence directory + create_new files: no existing user's file is replaced.
        std::fs::rename(staged, dir.join(format!("file-{name}"))).map_err(|e| e.to_string())?;
        pending.committed = true;
        Ok(r)
    }
    pub(crate) fn load(&self, handle: &str) -> Result<Vec<u8>, String> {
        self.resolve(handle).map(|(_, bytes)| bytes)
    }
    fn resolve(&self, handle: &str) -> Result<(Reference, Vec<u8>), String> {
        let id = handle
            .strip_prefix("attachment:")
            .filter(|s| {
                s.len() == 32
                    && s.bytes()
                        .all(|c| c.is_ascii_digit() || matches!(c, b'a'..=b'f'))
            })
            .ok_or("invalid handle")?;
        existing_directory(&self.records)?;
        let r: Reference = serde_json::from_slice(&bounded_read(
            &self.records.join(format!("{id}.json")),
            16384,
        )?)
        .map_err(|e| e.to_string())?;
        // Verify authority BEFORE touching payload bytes. The handle is not an authorization token.
        if r.scope != self.scope || r.handle != handle {
            return Err("reference belongs to another task".into());
        }
        if !valid_name(&r.name)
            || r.path != format!("pieces/{id}/file-{}", r.name)
            || r.bytes > self.max_bytes
        {
            return Err("invalid stored reference".into());
        }
        existing_directory(&self.root)?;
        let dir = self.root.join(id);
        existing_directory(&dir)?;
        let bytes = bounded_read(&dir.join(format!("file-{}", r.name)), self.max_bytes)?;
        if bytes.len() != r.bytes || hash(&bytes) != r.sha256 {
            return Err("received version is absent or changed".into());
        }
        Ok((r, bytes))
    }
    /// Roll back only a newly received occurrence, and only while its exact version still belongs to this task.
    pub(crate) fn rollback(&self, reference: &Reference) -> Result<(), String> {
        let bytes = self.load(&reference.handle)?;
        if reference.scope != self.scope || hash(&bytes) != reference.sha256 {
            return Err("rollback reference changed".into());
        }
        let id = reference
            .handle
            .strip_prefix("attachment:")
            .ok_or("invalid handle")?;
        std::fs::remove_dir_all(self.root.join(id)).map_err(|e| e.to_string())?;
        std::fs::remove_file(self.records.join(format!("{id}.json"))).map_err(|e| e.to_string())
    }
}
#[cfg(all(test, feature = "rag3db-native", feature = "openai-llm"))]
#[path = "attachment_private_store_tests.rs"]
mod tests;

pub(crate) struct Incoming {
    pub name: String,
    pub mime: String,
    pub bytes: Vec<u8>,
}
/// Validate the explicit host policy before opening a task, writing controls or decoding bytes.
pub(crate) fn incoming(
    extra: &serde_json::Value,
    kind: &str,
    max: Option<usize>,
) -> Result<Option<Incoming>, String> {
    use base64::Engine;
    let Some(value) = extra.get("attachments").filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let list = value.as_array().ok_or("attachments doit être une liste")?;
    if list.is_empty() {
        return Ok(None);
    }
    let max = max.ok_or("réception de fichiers joints non activée sur cet hôte")?;
    if !matches!(kind, "request" | "instruction") {
        return Err("une pièce accompagne request ou instruction seulement".into());
    }
    if list.len() != 1 {
        return Err("cet hôte de développement reçoit une pièce par demande".into());
    }
    if extra["images"].as_array().is_some_and(|a| !a.is_empty()) {
        return Err("demande mixte image/fichier non activée sur cet hôte".into());
    }
    let item = &list[0];
    let name = item["name"]
        .as_str()
        .filter(|n| valid_name(n))
        .ok_or("nom de pièce invalide")?;
    let encoded = item["data_base64"]
        .as_str()
        .ok_or("octets base64 de pièce absents")?;
    let bound = max
        .checked_add(2)
        .and_then(|n| n.checked_div(3))
        .and_then(|n| n.checked_mul(4))
        .ok_or("borne de réception invalide")?;
    if encoded.len() > bound {
        return Err("pièce au-delà de la borne explicite de cet hôte".into());
    }
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| "base64 de pièce invalide")?;
    if bytes.len() > max {
        return Err("pièce au-delà de la borne explicite de cet hôte".into());
    }
    Ok(Some(Incoming {
        name: name.into(),
        mime: item["mime"]
            .as_str()
            .unwrap_or("application/octet-stream")
            .into(),
        bytes,
    }))
}

/// Same store and resolution checks; exposes no mutating operation to the advice adapter.
pub(crate) struct ReadOnlyStore(Store);
impl ReadOnlyStore {
    pub(crate) fn resolve(&self, handle: &str) -> Result<(Reference, Vec<u8>), String> {
        self.0.resolve(handle)
    }
}
