//! Protocol witness: retain actual initial HTTP bodies, never fabricate a missing backend.
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn old_empty_reads_cannot_erase_a_live_delegated_read() {
    super::delegation_live_tests::fixture_with_initial_reads(false, true, true);
}
