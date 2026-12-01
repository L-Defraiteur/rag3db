//! **A HEIC photo is refused, with its remedy** (30 Nov 2026: an iPhone's photo is HEIC by default, and the host does
//! not read it): the request is refused, and the refusal says to export it in JPEG. By the host's own path. A module of
//! its own.

use crate::daemon_host::chat_qui_code::{depot_inscrit, hote};
use super::*;
use base64::Engine;

#[cfg(all(feature = "code", feature = "rag3db-native", target_os = "linux"))]
#[test]
fn a_heic_photo_is_refused_and_told_to_be_exported_in_jpeg() {
    let d = tempfile::tempdir().unwrap();
    let (_depot, manifeste) = depot_inscrit(d.path(), true);
    let model: ChatModel = Arc::new(|_b: &crate::backend::PreparedBackend| -> Result<Arc<dyn Llm>, String> { Err("no step is needed".into()) });
    let host = Arc::new(hote(d.path(), model).with_runs_root(d.path().join("runs")).with_gate_dir(d.path().join("gate")));
    host.se_connaitre();
    let h = host.hosted(&manifeste).unwrap();
    host.with_backend(&h, |_| ()).expect("the repository opens");
    // The head of a HEIC file: a box `ftyp` of brand `heic`.
    let mut heic = vec![0, 0, 0, 24];
    heic.extend_from_slice(b"ftypheic\0\0\0\0mif1heic");
    heic.resize(256, 0);
    let data = base64::engine::general_purpose::STANDARD.encode(&heic);
    for mime in ["image/heic", "application/octet-stream"] {
        let extra = json!({ "by": { "kind": "human", "client": "tty" }, "images": [{ "name": "IMG_0042.HEIC", "mime": mime, "data_base64": data }] });
        let refused = host.post_to_teammate(&h.id, "doc", "lucie", "request", None, "Regarde.", &extra);
        assert!(refused.as_ref().is_err_and(|e| e.contains("IMG_0042.HEIC") && e.contains("exporte-la en JPEG")), "refused with its remedy ({mime}): {refused:?}");
    }
}
