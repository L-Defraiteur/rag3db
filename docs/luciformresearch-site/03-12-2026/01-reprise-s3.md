# Reprise S3 après conflit de composition

Le diagnostic et la résolution sont portés par le ticket
`docs/luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md`.
Le rouge navigateur du train précédent et ses trois rejeux verts restent distincts du conflit Cargo du 3 décembre à 03:13:14.

## Reprendre

Branche neuve `t0w3r-2/03-12-2026-accounts-r3`, WT tablette et luciepc
`~/git_workspaces/t0w3r/03-12-2026-accounts-r3`, base figée `ad59a585774f1b4b41bc5733c9b6a0387922db21`
(composition M1 sur master `554dfab1a0`). Target unique à reprendre par la garde :
`~/.cache/rag3weaver-build/target-t0w3r-2`. Nouveaux journaux dans
`~/.cache/rag3weaver-build/t0w3r-2/03-12-2026/` ; les anciens ne sont ni effacés ni remplacés.

Les dépendances et la liste des tests du manifeste sont comparées à la base M1 ; le seul ajout de feature
est `dep:ring` dans `daemon`. Le code accounts et ses schémas sont repris à l'identique de `309d514db4`.
La qualification et le redépôt ne sont pas acquis par cette page : lire les journaux du SHA courant,
puis queue/log/landed avant toute action. M1 est un parent explicite tant que sa fusion n'est pas confirmée.

L'essai diagnostique tablette `03-12-2026-accounts-r2`, sur master seul, n'est pas un lot à déposer ; il a
permis de distinguer le conflit avec M1 d'un conflit sur master seul. Les originaux et leurs preuves sont conservés.
S4 attend la fusion S3. Les secrets et la mise en ligne restent à Lucie.
