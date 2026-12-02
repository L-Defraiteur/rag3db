# La réouverture perd le budget et l’écrivain paresseux

- **État** : ouvert ; correctif88b6f40, 119tests locaux verts après rouge épinglé, PR75 attend sa CI complète avant fusion.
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

Rouge d03a99694b777edc139d479ebb11549b481fb4d0 :1PASS/2FAIL/0ignored.
Vert88b6f40f9d8c48e32082c0f5f1c0279c61b8a017 :3PASS/0FAIL/0ignored,rc0,
1.13s de tests ; src/query.rs seul correctif, trois clés ajoutées au filtre.
Bruts../02-12-2026/preuves/lazy-writer-resume. PR75 brouillon ouverte.
README seul ajouté ensuite593928a pour documenter les options non publiées ;
les sources Rust restent identiques. Régressions lib/générations/planchers/
verrou programmées sousposteCPU, CI du nouveauHEAD en cours. Aucun tag/version.

Régressions sur593928a97c66de45436036741c676784daf6ef7c : lib99PASS,
planchers6PASS, générations10PASS, verrou1PASS,0FAIL/0ignored/rc0.
Sans ABSENT_OK ni overrides budgets, posteCPU32G/4jobs/timeout1200.
Témoin de course terminé normalement dans cette passe, pas une preuve
d’absence générale de blocage. Total119tests locaux verts avec les3ciblés.
CI et fusion encore attendues, ticket maintenu ouvert jusqu’à intégration.

## Diagnostic de fin CI de la PR75

Tête593928a97c66de45436036741c676784daf6ef7c inchangée. Dernier run CI
46953994320 terminé success (core inclus, fin2026-12-02T20:00:38Z).
Run build pertinent46953994330, tentative1, terminé failure :10SUCCESS et
2CANCELLED, node darwin-x64/job143723039074 et node darwin-arm64/143723038848.
Tous deux runner_id0, runner_name vide, steps[], attente19:37:18→19:52:19Z.
Annotations GitHub : job non acquis par un runner hébergé malgré plusieurs
tentatives et capacité macOS arm64 insuffisante. Aucun code ni test exécuté
par ces deux jobs. Les anciens runs88b6f40 annulés au changement de tête
ne sont pas le verdict de593928a ; aucun run plus récent pour cette tête
au diagnostic. PR ouverte/mergeable mais UNSTABLE,20SUCCESS/2CANCELLED.

Suite autorisée : relancer uniquement les jobs non réussis de ce run après
ce diagnostic documenté, conserver les10succès build et le run CI vert.
Pas de changement de code ni de version ; contrôler tentative et résultats
réels des deux jobs avant fusion, jamais assimiler CANCELLED à SUCCESS.

Relance ciblée après diagnostic : gh run rerun46953994330 --failed ; tentative2
sur la même tête593928a. Seuls node darwin-arm64/143819589805 et node
darwin-x64/143819590432 sont réexécutés. Les10autres jobs de build restent
success avec started_at/completed_at identiques à tentative1 (IDs de
check renouvelés par GitHub). Arm64 runner alloué/étapes réelles ; x64 en
file au relevé initial. Aucun run CI/Linux ni test local relancé.
Métadonnées/annotations/demande préservées deuxhôtes, relevés sous
../02-12-2026/preuves/ci-finish-75/. Pas encore un feu vert de fusion.
