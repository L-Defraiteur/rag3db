# Verdict search_in_files — 2 décembre, après les deux rouges

Ce rapport prime les états « en attente de poste » des rapports02/03.
Ticket suivi sur la branche du lot :
`docs/codeparsers/tickets/2026-12-02-terminer-search-in-files-hybride.md`.

## Lot1 qualifié et déposé, pas encore atterri

Branche `codeparsers/search-in-files`, tête poussée et qualifiée :
`cad9e51568aa4dedd1e01a37612cf234584e825e`.
Worktree édition :
`/home/lucied/git_workspaces/codeparsers/02-12-2026-search-in-files-1` (tablette).
Worktree validation :
`/home/lucied/git_workspaces/codeparsers/02-12-2026-search-in-files-resume` (luciepc),
branche locale `cx-codeparsers-search-in-files-resume` au même SHA.
Target luciepc unique `~/.cache/rag3weaver-build/target-codeparsers-search-in-files`.
Pas de passe de validation encore active ; aucune ressource d'autrui arrêtée.

Deux défauts reproduits sur4542cd0be0db0f0da30e63d4355321d34dd104f8 :
rc101,2FAIL précis,0ignored. Le fournisseur synchrone retient le lexical pendant
la porte ; l'adresse de modèle recyclée retrouve les vecteurs du précédent.
Correctif : Arc possédé pendant le travail, identité de durée de vie via Weak
et compteur monotone, attente par échéance monotone, lexical conservé et motif
dit. Un appel en vol par modèle, huit globalement ; callback non coopératif
encore compté jusqu'au vrai retour, résultats tardifs réutilisés. Aucun faux
arrêt du fournisseur ni nouveau thread à chaque timeout.

Le témoin d'identité suit l'API possédée : la réservation Weak interdit désormais
le remplacement à même adresse (Arc::get_mut refusé), ne maintient pas les poids
vivants, et une nouvelle instance calcule ses propres vecteurs. Le témoin à porte
garde son assertion de réponse lexicale pendant la suspension.

## Preuves lues

Sur e681508c1a :8PASS, seul rouge attendu du manifeste absent. Garde des catalogues
sur6b1bb66184 :3FAIL pour absence d'entrée, puis3PASS après raccordement520c91a5e2.

Sur la tête finale cad9e51568, poste CPU,32G,8jobs et timeout :

- 10PASS filtre search_in_files : les deux invariants, six témoins existants,
  appel depuis le vrai manifeste code copié (outils/graphes inchangés, racines
  de stockage isolées), appel en vol unique et reprise de ses vecteurs tardifs ;
- 49PASS graph_tool ;15PASS node_factories ;0ignored pour les74 tests Rust ;
- 3PASS garde des manifestes code/snapshot/atelier ;
- check_features VERT8/8, overall.rc=0, attestation sur CE SHA propre.

Le moteur, la recherche sémantique réelle bge-m3, le chat IDE de bout en bout et
le lot2 ne sont pas qualifiés par ces témoins. Le témoin de manifeste appelle le
backend code ; le catalogue et le graphe du relais atelier sont vérifiés, pas
une nouvelle conversation réseau avec modèle réel. La passe complète appartient
au pousseur, une fois sur sa tête reposée.

Archives brutes luciepc sous ~/.cache/rag3weaver-build/archives/ :

- codeparsers-search-in-files-resume-20261202/ : deux rouges initiaux, SHA et rc ;
- codeparsers-search-in-files-core-fix-20261202/ :8verts et rouge manifeste ;
- codeparsers-search-in-files-final-cad9-20261202/ : head.txt, run.sh,
  search_in_files.log, dataflow-graph_tool-tests.log,
  dataflow-node_factories-tests.log, manifest.log, check-features.log,
  features/*.log, runner.log, overall.rc.

Lib épinglée :
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
Aucun ancien vert n'est promu sur une autre tête. Aucun rouge rejoué aveuglément.

Dépôt effectivement accepté à21h47 : `search-in-files-1`, train rust,
témoin `search_in_files_finds_the_passage_with_its_lines_and_says_its_counts_first`,
suite lib, sans parent ;19lots dans la file à cet instant. Ni master modifié
ni ordre de file changé. Un dépôt n'est pas un atterrissage. Les sources et
preuves restent conservées ; aucune suppression RANGER demandée.

## Lot2 : blocage de dépendance confirmé

Archi confirme que witness-hosts-close-2 n'est pas déposé/atterri : correction
cfg et rouge distinct de carte d'accord navigateur en qualification. Ticket :
`docs/rag3weaver-archi/tickets/2026-12-02-reprendre-les-deux-refus-de-witness-hosts-close.md`,
branche `cx-archi-witness-close-diagnostic-02dec-r1`.
Queue et landed relus avant dépôt : ni witness-hosts-close ni tool-output-handles-2.
La branche des poignées existe mais son lot a été retiré du train ; son vert
isolé historique ne débloque pas son dépôt. Pas de rejeu de ces rouges par CP.

ToolOutputLimit sur la base de lot1 ne possède pas encore OutputKeep : lot2
ne peut pas exploiter output: en service sans son parent réel. Aucun stockage
parallèle ni copie du correctif d'archi ajouté pour contourner cette dépendance.

## Reprendre sans rejouer les passes déjà acquises

1. Lire queue/log/landed et inbox/codeparsers à luciepc pour search-in-files-1.
   Si rouge, lire le journal et diagnostiquer ; pas de nouveau dépôt de la même
   tête pour espérer un vert. Confirmer tout atterrissage par PR et ascendance.
2. Après atterrissage effectif du correctif archi, redéposer tool-output-handles-2
   avec les preuves exigées et sa tête exacte ; attendre son atterrissage confirmé.
3. Alors lot2 dans un nouveau worktree/branche : réutiliser OutputKeep et ses
   contrôles de scope/expiration, search_in_files sur output:, option search sur
   ToolOutputLimit, témoins rouges puis verts pour accès autorisé, refus d'autre
   scope/poignée expirée, source intégrale malgré coupure, repli lexical et reprise.
   Puis échantillon élargi avec banc, comme prévu au ticket ouvert.
