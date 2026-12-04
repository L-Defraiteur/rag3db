//! The origin of one accepted index, separate from current Git facts and mutable progress.
use super::*;

fn path(manifest: &Path) -> PathBuf {
    crate::builtin_templates::state_dir_of(manifest).join("index-origin.json")
}

fn execution_id(manifest: &Path, journal: &Path) -> String {
    let material = format!("{}\n{}", manifest.display(), journal.display());
    format!("index-{}", blake3::hash(material.as_bytes()).to_hex())
}

/// The host's normal index entry uses this backend's source. No source root, no invented origin.
/// The identity producer owns all Git interpretation; these are observations, not indexed bytes.
pub(super) fn capture(b: &crate::backend::Backend, manifest: &Path, hosted: &super::super::Hosted) -> Option<Value> {
    let cursor = b.file_source()?.cursor();
    let root = Path::new(crate::workspace_path::worktree_root(&cursor)?).canonicalize().ok()?;
    let registered = super::super::espace_du_manifeste(manifest)?.canonicalize().ok()?;
    if root != registered { return None; }
    let target = super::target_identity(manifest, &root, &hosted.id).ok()?;
    Some(json!({"version":1,"observed_at_ms":crate::events::maintenant_ms(),"target":target}))
}

/// Replace only the latest execution's capsule, atomically. Legacy first-index markers stay plaintext.
pub(super) fn accepted(hosted: &super::super::Hosted, journal: &Path, candidate: Option<Value>) -> Value {
    let manifest = &hosted.manifest;
    let journal = journal.canonicalize().unwrap_or_else(|_| journal.to_path_buf());
    let id = execution_id(manifest, &journal);
    let origin = candidate.map(|mut v| { v["execution_id"] = json!(id); v }).unwrap_or(Value::Null);
    let record = json!({"version":1,"manifest":manifest,"backend":hosted.id,"journal":journal,
        "execution_id":id,"index_origin":origin});
    *hosted.index_origin_record.lock().unwrap_or_else(|p| p.into_inner()) = Some(record.clone());
    let file = path(manifest);
    let write = || -> std::io::Result<()> {
        use std::io::Write;
        let parent = file.parent().ok_or_else(|| std::io::Error::other("origin has no directory"))?;
        std::fs::create_dir_all(parent)?;
        let temp = parent.join(format!("{}.new", id));
        let mut out = std::fs::OpenOptions::new().create_new(true).write(true).open(&temp)?;
        out.write_all(&serde_json::to_vec(&record).map_err(std::io::Error::other)?)?;
        out.sync_all()?;
        drop(out);
        std::fs::rename(&temp, &file)?;
        std::fs::File::open(parent)?.sync_all()
    };
    if let Err(e) = write() {
        // Never project an older origin as the origin of this newly accepted execution.
        let mut unknown = record;
        unknown["index_origin"] = Value::Null;
        *hosted.index_origin_record.lock().unwrap_or_else(|p| p.into_inner()) = Some(unknown);
        let _ = std::fs::remove_file(&file);
        eprintln!("[index] {} : origine non conservée : {e}", manifest.display());
        return Value::Null;
    }
    origin
}

/// Read-only: no directory creation, backend opening, Git or state migration.
pub(super) fn read(hosted: &super::super::Hosted) -> Option<Value> {
    let manifest = &hosted.manifest;
    let cached = hosted.index_origin_record.lock().unwrap_or_else(|p| p.into_inner()).clone();
    let record = match cached {
        Some(v) => v,
        None => {
            let file = path(manifest);
            let meta = std::fs::symlink_metadata(&file).ok()?;
            if !meta.is_file() || meta.file_type().is_symlink() || meta.len() > 1024 * 1024 { return None; }
            serde_json::from_slice::<Value>(&std::fs::read(file).ok()?).ok()?
        }
    };
    if record["version"] != 1 || record["manifest"] != json!(manifest) || record["backend"] != hosted.id { return None; }
    let journal = PathBuf::from(record["journal"].as_str()?);
    let meta = std::fs::symlink_metadata(&journal).ok()?;
    if !meta.is_file() || meta.file_type().is_symlink() { return None; }
    let id = execution_id(manifest, &journal);
    if record["execution_id"] != id { return None; }
    // While a first index has a marker, it must name this same execution.
    if let Ok(current) = std::fs::read_to_string(super::marque_du_premier_index(manifest)) {
        let current = PathBuf::from(current.trim());
        if current.canonicalize().ok()? != journal { return None; }
    }
    let origin = &record["index_origin"];
    if origin["version"] != 1 || origin["execution_id"] != id || !origin["observed_at_ms"].is_u64()
        || origin["target"]["context"]["target"]["kind"] != "backend"
        || origin["target"]["context"]["target"]["id"] != hosted.id { return None; }
    let root = super::super::espace_du_manifeste(manifest)?.canonicalize().ok()?;
    if origin["target"]["root"] != json!(root) { return None; }
    Some(origin.clone())
}

pub(super) fn card(hosted: &super::super::Hosted, origin: Option<Value>) -> Value {
    let title = origin.as_ref().and_then(|v| {
        let root = Path::new(v["target"]["root"].as_str()?);
        let name = root.file_name()?.to_str()?;
        Some(match v["target"]["git"]["branch"].as_str() { Some(b) => format!("{name} · {b}"), None => name.to_string() })
    });
    json!({"kind":"index_progress","sujets":["repos"],"repo":hosted.id,"manifest":hosted.manifest,
        "titre":title,"index_origin":origin})
}
