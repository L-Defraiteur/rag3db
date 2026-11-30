//! **A death between the synchronisation of the full text and its marks** (30 November 2026, one synchronisation
//! per write). A flush commits the tagged generation of every index written, syncs all their files in one phase,
//! then marks them, the folder and the base. A writer, in transaction by packet (two packets per commit), dies by
//! SIGKILL right after the synchronisation of packet 2, the first of its second transaction: the files of the new
//! generation are durable, neither the folders nor the base name it, and the base has validated packets 0 and 1.
//!
//! At the reopening, every index must be where its rows are, all together: the same rows and the same documents, index
//! by index, as a writer killed at packet 2 before its validation (`RAG3WEAVER_TEST_KILL_IN_BATCH`), whose folders are
//! ahead of the base and come back to it. No rebuild, and the resume ends at the counts of a pass without a death.
#![cfg(all(feature = "rag3db-native", feature = "code"))]

use crate::e2e_generations_common as g;

/// The flush that dies: the fourth that syncs something — the schema's, packets 0 and 1 (first transaction,
/// validated), then packet 2.
const KILLED_SYNC: &str = "4";
/// The packet of the reference's death, the same transaction.
const REFERENCE_PACKET: &str = "2";

#[test]
#[ignore]
fn a_kill_between_the_sync_and_the_marks_leaves_every_index_with_its_rows() {
    use std::os::unix::process::ExitStatusExt;
    // The reference: a death at packet 2 before its validation, reopened.
    let r = g::case_dir("arret-entre-synchronisation-et-marques-reference");
    let base_r = r.join("base.rag3db");
    let (statut, sortie) = g::launch("ecrivain", &base_r, &[("RAG3WEAVER_TEST_KILL_IN_BATCH", REFERENCE_PACKET)]);
    assert_eq!(statut.signal(), Some(9), "la référence meurt au paquet {REFERENCE_PACKET} :\n{sortie}");
    let (statut, sortie) = g::launch("verificateur", &base_r, &[]);
    assert!(statut.success(), "la référence rouvre :\n{sortie}");
    assert!(!sortie.contains(g::REBUILT), "la référence ne rebâtit rien :\n{sortie}");
    let reference = g::full_text(&sortie);
    assert!(reference.len() >= 2 && reference.values().any(|(lignes, _)| *lignes > 0), "plusieurs index, des lignes validées : {reference:?}");
    let _ = std::fs::remove_dir_all(&r);

    let d = g::case_dir("arret-entre-synchronisation-et-marques");
    let base = d.join("base.rag3db");
    let (statut, sortie) = g::launch("ecrivain", &base, &[("RAG3WEAVER_TEST_KILL_AFTER_FTS_SYNC", KILLED_SYNC)]);
    assert_eq!(statut.signal(), Some(9), "mort par SIGKILL après la synchronisation {KILLED_SYNC} :\n{sortie}");
    let avant = g::generations(&base);
    println!("▸ générations après la mort : {avant:?}");
    assert!(
        avant.len() >= 2 && avant.iter().all(|(_, en_base, disque)| en_base == disque && *en_base >= 2),
        "plusieurs index, la première transaction validée, aucune marque de la deuxième : {avant:?}"
    );

    // The reopening alone: every index with its rows, as the reference, without a rebuild.
    let (statut, sortie) = g::launch("verificateur", &base, &[]);
    assert!(statut.success(), "la base rouvre :\n{sortie}");
    assert!(!sortie.contains(g::REBUILT), "aucun dossier jeté ni rebâti :\n{sortie}");
    let plein_texte = g::full_text(&sortie);
    println!("▸ (lignes, documents) à la réouverture : {plein_texte:?} ; référence : {reference:?}");
    assert_eq!(plein_texte, reference, "chaque index au plein texte avec ses lignes validées, tous ensemble");

    let (statut, sortie) = g::launch("repreneur", &base, &[]);
    assert!(statut.success(), "la reprise va au bout :\n{sortie}");
    assert!(!sortie.contains(g::REBUILT), "la reprise ne rebâtit rien :\n{sortie}");
    let apres = g::generations(&base);
    assert!(apres.iter().all(|(_, en_base, disque)| en_base == disque), "les dossiers et la base d'accord après la reprise : {apres:?}");
    let repris = g::counts("repreneur", &sortie);
    assert_eq!(repris, g::control_counts("arret-entre-synchronisation-et-marques-temoin"), "les counts d'une passe sans arrêt, plein texte compris");
    let _ = std::fs::remove_dir_all(&d);
}
