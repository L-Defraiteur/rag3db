# Fin de CI et intégration de la PR75

Le défaut de configuration est corrigé dans lucivy main
**75ab32e6d61a6657e2110d44ac9f076f4787e9a1**, PR75 fusionnée
le2décembre2026 à22:10:09UTC. [Ticket clos](../../tickets/closed/2026-12-02-la-reouverture-perd-le-budget-et-lecrivain-paresseux.md).
Aucune nouvelle version, aucun tag ni publication. Le tagv4.6.0 reste
sur d14215e096cca46f9aa11f2201fac1c06ae7dc88.

## Diagnostic avant toute relance

Tête pertinente593928a97c66de45436036741c676784daf6ef7c. Les anciens runs
88b6f40 annulés au changement de tête ne déterminent pas son verdict.
Le run CI46953994320 est terminé success (core inclus à20:00:38UTC).
Le run build46953994330, tentative1, était terminé failure :10succès et
2annulations, pas deux tests ayant échoué.

| Job annulé | ID tentative1 | Preuve de cause |
|---|---|---|
| node darwin-x64 | 143723039074 | runner_id0, aucune étape, annotation job non acquis par runner hébergé |
| node darwin-arm64 | 143723038848 | runner_id0, aucune étape, même annotation et contrainte capacité macOS arm64 |

Attente19:37:18→19:52:19UTC, aucun build ni test de ces deux jobs exécuté.
Ces éléments ont été consignés/poussés5db3a63cd0 AVANT action.

## Relance justifiée et résultat réel

Une demande gh run rerun46953994330 --failed, même source et même run,
tentative2. Les10succès sont conservés avec started_at/completed_at identiques ;
les IDs de check renouvelés par GitHub ne sont pas dix nouvelles exécutions.
Aucun rejeu local ni du run CI complet.

| Job réellement relancé | ID tentative2 | Résultat |
|---|---|---|
| node darwin-arm64 | 143819589805 | build, smoke natif et artefact SUCCESS |
| node darwin-x64 | 143819590432 | compilation croisée et artefact SUCCESS |

Le smoke x64 est explicitement exclu par matrix.cross dans le workflow :
hôte Mac ARM, cible Intel. Il n’est PAS compté comme test exécuté ou vert.
Les22contrôles sont les jobs prévus par le contrat CI, pas22smokes natifs.
Le smoke ARM est réellement exécuté et vert. Run build tentative2 terminé
success, run CI success, tête593928a inchangée,22/22SUCCESS terminés.

[Pièces avant/après et annotations](preuves/ci-finish-75/pr-before-merge.json.md),
[run final](preuves/ci-finish-75/build-final.json.md),
[jobs finaux](preuves/ci-finish-75/jobs-final.json.md),
[fusion](preuves/ci-finish-75/pr-merged.json.md).
Originaux API et empreintes préservés surluciepc et tablette sous
~/.cache/rag3weaver-build/lucivy-paresseux/ci-finish-20261202 ; les Markdown
copient les octets collectés, SHA et longueur, sans fabriquer un journal.

## Gardes d’intégration

Avant fusion : PR ouverte/nonbrouillon, MERGEABLE/CLEAN, base d14215e, tête
593928a, tous22contrôlesSUCCESS, identité compte L-Defraiteur vérifiée.
Fusion merge avec match-head-commit, sans admin, sans force ni suppression.
Le réglage delete_branch_on_merge est false et delete-branch=false explicite.

Après fetch :593928a ancêtre de origin/main75ab32e, aucun diff d’arbre entre
la tête testée et le merge, worktree source propre ; branche distante
cx-lucivy-lazy-writer-resume-20261202 toujours593928a. Source locale reste sur
cette branche, aucun switch ni commit dans l’arbre de Lucie. Les119tests
locaux antérieurs ne sont pas rejoués sans cause. La CI automatique sur main
après fusion constitue une autre exécution ; son résultat n’est pas anticipé.

## Incident d’identité, distinct du défaut moteur clos

La commande de fusion n’avait pas forcé author-email. Malgré les commits
locaux gmail et le bon compte, GitHub a choisi l’adresse professionnelle
pour l’auteur du merge75ab32e. Omission de cette session, constatée par lecture
du commit après fetch. Aucun réglage de compte modifié, aucun amend/force,
aucune réécriture ou mailmap pour masquer l’incident.

[Ticket ouvert](../tickets/2026-12-02-la-fusion-github-utilise-ladresse-professionnelle.md).
Option author-email confirmée dans l’aide CLI ; procédure de push complétée
avec l’adresse personnelle explicite et contrôle après fusion. Vérification
réelle de la prochaine fusion autorisée encore attendue, pas de fusion factice.

## Reprendre

Le présent document prime les attentes CI75 du rapport02, conservées comme
historique. Le ticket configuration est déplacé vers docs/tickets/closed.
CI74/logo reste son ticket distinct : aucun diagnostic de sa cause ni fusion
74 déduit de75. Les opérations de version restent au mot de Lucie.

Docs dans le worktree /home/lucied/git_workspaces/cx-lucivy-resume-docs-20261202,
branche cx-lucivy-ci-finish-20261202, pour atterrissage par le pousseur.
Aucun nouveau calcul/target/service, aucun nettoyage ou branche supprimée.

Dépôt documentaire : premier refus du garde anti-retrait (37lignes du lot
lucivy-resume-20261202) dû à un déplacement dont la similarité était descendue
à41% après ajout du diagnostic. Le ticket clos est condensé et son diagnostic
complet conservé dans preuves/ci-finish-75/ticket-diagnostic-complet.md ;
le déplacement redevient un renommage reconnu. Aucun contenu tiers retiré,
aucun RETIRE ni affaiblissement du garde partagé. Vérifier la file/landed
avant de dire ce lot documentaire atterri.
