# La réouverture perd le budget et l’écrivain paresseux

- **État** : ouvert ; diagnostic du rouge54a7cf4, témoin ciblé publié avant correction.
- **Famille** : moteur
- **Gravité** : moyenne ; l’index rouvert prend un verrou et un budget non demandés.
- **Pour** : lucivy
- **Atteignable en service** : oui, avec lazy_writer/writer_threads/writer_heap déclarés.
- **Touche rag3weaver** : oui, gestion du budget par base.

Reprise du rapport du2décembre, section Reprendre, premier lot autorisé
lazy-writer-and-budget. Journal luciepc lucivy-paresseux/t.out : trois échecs
sur54a7cf4, assertion « reopened: still lazy, no lock » ; budget création vert.
Cause : SchemaConfig::from_stored_json filtre les trois nouveaux champs,
qui redeviennent None à la réouverture. Aucun rejeu avant ce diagnostic.

Travail isolé branche cx-lucivy-lazy-writer-resume-20261202, worktree
lucivy-session/02-12-2026-lazy-writer-resume ; lot historique préservé.
Témoin stored_config_preserves_lazy_writer_and_its_budget à acquérir rouge
sur SHA poussé, puis correction du whitelist et mêmes témoins verts.
Fin : trois paramètres préservés, options utilisateur inconnues toujours
refusées, suite lazy writer et contrôles core/clippy verts, CI avant fusion.
Aucun tag/version/publish sans le mot de Lucie.
