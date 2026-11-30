//! **A death between the synchronisation of the full text and its marks** (30 November 2026, one synchronisation
//! per write). A flush commits the tagged generation of every index written, syncs all their files in one phase,
//! then marks them, the folder and the base. A writer, in transaction by packet, dies by SIGKILL right after that
//! synchronisation: the files of the new generation are durable, neither the folders nor the base name it. At the
//! reopening, every index must be where its rows are — all at the content the base validated, none ahead — without a
//! rebuild, and the resume ends at the counts of a pass without a death.
#![cfg(all(feature = "rag3db-native", feature = "code"))]

use crate::e2e_generations_common as g;

/// The flush that dies: the third that syncs something, in the second transaction of the writer.
const KILLED_SYNC: &str = "3";

#[test]
#[ignore]
fn a_kill_between_the_sync_and_the_marks_leaves_every_index_with_its_rows() {
    // The control: a pass without a death, its counts, and how its full text stands against its rows.
    let t = g::case_dir("arret-entre-synchronisation-et-marques-temoin");
    let base_t = t.join("base.rag3db");
    let (statut, sortie) = g::launch("temoin", &base_t, &[]);
    assert!(statut.success(), "le témoin va au bout :\n{sortie}");
    let comptes_temoin = g::counts("temoin", &sortie);
    let (statut, sortie) = g::launch("verificateur", &base_t, &[]);
    assert!(statut.success(), "{sortie}");
    let ecart = |m: &std::collections::BTreeMap<String, (i64, i64)>| -> std::collections::BTreeMap<String, i64> {
        m.iter().map(|(t, (lignes, docs))| (t.clone(), docs - lignes)).collect()
    };
    let plein_texte_temoin = g::full_text(&sortie);
    assert!(plein_texte_temoin.len() >= 2, "plusieurs index au plein texte : {plein_texte_temoin:?}");
    let _ = std::fs::remove_dir_all(&t);

    let d = g::case_dir("arret-entre-synchronisation-et-marques");
    let base = d.join("base.rag3db");
    let (statut, sortie) = g::launch("ecrivain", &base, &[("RAG3WEAVER_TEST_KILL_AFTER_FTS_SYNC", KILLED_SYNC)]);
    use std::os::unix::process::ExitStatusExt;
    assert_eq!(statut.signal(), Some(9), "mort par SIGKILL à la synchronisation {KILLED_SYNC} :\n{sortie}");
    let avant = g::generations(&base);
    println!("▸ générations après la mort : {avant:?}");
    assert!(avant.len() >= 2 && avant.iter().all(|(_, en_base, _)| *en_base >= 1), "plusieurs index, chacun une génération validée : {avant:?}");

    // The reopening alone: every index where its rows are, as in the control, without a rebuild.
    let (statut, sortie) = g::launch("verificateur", &base, &[]);
    assert!(statut.success(), "la base rouvre :\n{sortie}");
    assert!(!sortie.contains(g::REBUILT), "aucun dossier jeté ni rebâti :\n{sortie}");
    let plein_texte = g::full_text(&sortie);
    println!("▸ plein texte à la réouverture : {plein_texte:?} ; témoin : {plein_texte_temoin:?}");
    assert_eq!(
        plein_texte.keys().collect::<Vec<_>>(),
        plein_texte_temoin.keys().collect::<Vec<_>>(),
        "les mêmes index que le témoin"
    );
    assert_eq!(ecart(&plein_texte), ecart(&plein_texte_temoin), "chaque index au plein texte avec ses lignes, tous ensemble : {plein_texte:?}");

    let (statut, sortie) = g::launch("repreneur", &base, &[]);
    assert!(statut.success(), "la reprise va au bout :\n{sortie}");
    assert!(!sortie.contains(g::REBUILT), "la reprise ne rebâtit rien :\n{sortie}");
    let apres = g::generations(&base);
    assert!(apres.iter().all(|(_, en_base, disque)| en_base == disque), "les dossiers et la base d'accord après la reprise : {apres:?}");
    assert_eq!(g::counts("repreneur", &sortie), comptes_temoin, "les counts d'une passe sans arrêt, plein texte compris");
    let _ = std::fs::remove_dir_all(&d);
}
