//! Private native candidate only: no route, parser, copy tool, user quota or purge policy.
use super::teammate::TeammateFiles;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Reference {
    handle: String,
    path: String,
    name: String,
    scope: String,
    bytes: usize,
    sha256: String,
}
struct Store {
    root: PathBuf,
    scope: String,
    max_bytes: usize,
}
fn hash(b: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(b))
}
impl Store {
    fn open(
        files: &TeammateFiles,
        workspace: &std::path::Path,
        max_bytes: usize,
    ) -> Result<Self, String> {
        std::fs::create_dir_all(workspace).map_err(|e| e.to_string())?;
        let root = workspace
            .canonicalize()
            .map_err(|e| e.to_string())?
            .join("pieces");
        std::fs::create_dir_all(&root).map_err(|e| e.to_string())?;
        Ok(Self {
            root,
            scope: files.key.clone(),
            max_bytes,
        })
    }
    fn put(&self, name: &str, bytes: &[u8]) -> Result<Reference, String> {
        self.put_before_publish(name, bytes, |_| Ok(()))
    }
    fn put_before_publish(
        &self,
        name: &str,
        bytes: &[u8],
        before: impl FnOnce(&str) -> Result<(), String>,
    ) -> Result<Reference, String> {
        if bytes.len() > self.max_bytes
            || name.is_empty()
            || name.contains('/')
            || name.contains('\\')
        {
            return Err("fixture bounds or invalid name".into());
        }
        let id = hash(bytes);
        let r = Reference {
            handle: format!("attachment:{id}"),
            path: format!("pieces/{id}/file-{name}"),
            name: name.into(),
            scope: self.scope.clone(),
            bytes: bytes.len(),
            sha256: hash(bytes),
        };
        let dir = self.root.join(&id);
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        std::fs::write(dir.join(format!("file-{name}")), bytes).map_err(|e| e.to_string())?;
        let tmp = dir.join("record.neuf");
        std::fs::write(&tmp, serde_json::to_vec(&r).unwrap()).map_err(|e| e.to_string())?;
        std::fs::rename(tmp, dir.join("record.json")).map_err(|e| e.to_string())?;
        before(&r.handle)?;
        Ok(r)
    }
    fn load(&self, handle: &str) -> Result<Vec<u8>, String> {
        let id = handle
            .strip_prefix("attachment:")
            .filter(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or("invalid handle")?;
        let dir = self.root.join(id);
        let record: Reference = serde_json::from_slice(
            &std::fs::read(dir.join("record.json")).map_err(|e| e.to_string())?,
        )
        .map_err(|e| e.to_string())?;
        std::fs::read(dir.join(format!("file-{}", record.name))).map_err(|e| e.to_string())
    }
}
#[cfg(test)]
#[path = "attachment_private_store_tests.rs"]
mod tests;
