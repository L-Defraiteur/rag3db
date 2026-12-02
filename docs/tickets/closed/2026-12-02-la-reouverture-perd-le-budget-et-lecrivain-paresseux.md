# La réouverture perd le budget et l’écrivain paresseux

- **État** : corrigé en main75ab32e6d61a6657e2110d44ac9f076f4787e9a1, PR75 fusionnée le2décembre22:10:09UTC après22contrôles CI SUCCESS ;119tests locaux verts. Aucune version publiée.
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
Bruts docs/lucivy/02-12-2026/preuves/lazy-writer-resume. PR75 brouillon ouverte.
README seul ajouté ensuite593928a pour documenter les options non publiées ;
les sources Rust restent identiques. Régressions lib/générations/planchers/
verrou programmées sousposteCPU, CI du nouveauHEAD en cours. Aucun tag/version.

Régressions sur593928a97c66de45436036741c676784daf6ef7c : lib99PASS,
planchers6PASS, générations10PASS, verrou1PASS,0FAIL/0ignored/rc0.
Sans ABSENT_OK ni overrides budgets, posteCPU32G/4jobs/timeout1200.
Témoin de course terminé normalement dans cette passe, pas une preuve
d’absence générale de blocage. Total119tests locaux verts avec les3ciblés.
CI et fusion encore attendues, ticket maintenu ouvert jusqu’à intégration.

## Clôture et fin CI

Les jobs node darwin-x64/143723039074 et darwin-arm64/143723038848 étaient
annulés sans runner ni étape, faute de capacité hébergée. Diagnostic avant
relance ciblée : build46953994330 tentative2 SUCCESS,10anciens succès conservés ;
CI46953994320 SUCCESS,22/22contrôles avant fusion sur la tête593928a.
Smokearm64 exécuté/vert ; x64 compilation croisée, smoke exclu par workflow,
pas compté comme exécuté. Arbre fusionné identique, source ancêtre de main,
branche conservée ; aucun tag ni version publiés. Détails et pièces :
docs/lucivy/02-12-2026/03-fin-ci-et-integration-pr75.md. L’incident d’identité
du merge est suivi séparément, ticket2026-12-02-la-fusion-github-utilise-ladresse-professionnelle.md.
