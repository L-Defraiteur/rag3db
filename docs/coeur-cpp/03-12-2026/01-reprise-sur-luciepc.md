# Reprise cœur C++ sur luciepc exclusivement

Lecture de la passation origin/master du2décembre et du rapport cœur `02-12-2026/02-rapport-de-la-session.md`, section Reprendre, confirmée. Ticket repris : `docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes.md`, volet moteur/cache d'états de balayage. Le prototype multibases et la lecture vectorielle de ses propres lignes restent séparés de cette reprise et des arbitrages de Lucie.

## État constaté, sans reprise aveugle

Queue/log/landed du pousseur relus sur PC : étude PR1131 et rapport PR1141 atterris, aucun lot cœur en queue. Source cache d443eade59ebb37e96837f7b5efddf5e026c383c bien poussée sur embedding-scan-state-cache-2. Les preuves existantes donnent témoins rouges459f81 trois fois, témoins tête verts trois fois,419transactions vertes et concurrence known_red verte. Pause18h54 : vector.log est vide, e2e.log absent, aucun processus de cette passe encore actif. Aucun rouge vectoriel inventé ou rejoué.

L'ancien arbre de mesure a326commits de retard : il est préservé, pas supprimé. Nouveau worktree personnel depuis master cd81c9d6ed20662db246222d0d93bdf60ab28fe8 : `/home/lucied/git_workspaces/coeur/03-12-2026-replay-pc`, branche `cx-core-replay-pc-20261203`. Fusion personnelle12b9ddd482314d2089d693c0d3b14eaab89046a7, sans réécriture de l'historique rouge/vert. L'arbre C++ src/test/vector/cmake/rust_api reste identique octet pour octet àd443 ; dernier commit moteur générant le BUILD_ID reste4fa6173db71ad5c002ca6418505c497b2f63accf. Aucun Rust rejoué par ce lot moteur.

## Préservation et preuves sur PC

L'arbre détaché `/home/lucied/git_workspaces/coeur/01-12-2026-rejeu` reste figé surd443. Son build/release et ses binaires/extension déjà construits sont conservés sans rebuild. Les trois fichiers non suivis follows.csv/user.csv/user.parquet sont aussi copiés en privé avec tailles/empreintes dans `~/.cache/rag3db-moteur-notes/rejeu/reprise-pc-20261203-preservation/`, sans modifier les originaux. Les anciens journaux de pause restent intacts.

Les commandes de projet, worktrees, targets et preuves de cette reprise sont exclusivement sur luciepc. Aucun inventaire ni copie nouvelle depuis/vers la tablette n'a été exécuté ; les anciens fichiers restés sur tablette n'ont pas été relus et aucune exhaustivité de leur sauvegarde n'est affirmée. Aucun worktree/fichier personnel supprimé. Aucun modèle, service, base réelle ou prototype multibases touché.

## Qualification restante, autorisée par la reprise

Le runner publié `replay_remaining.py` consomme les binaires conservés aud443 exact ; il vérifie SHA source, propreté des fichiers suivis, header/ELF/extension4fa puis leurs empreintes. Il ne fait aucun build ni checkout. Le chemin compilé des fixtures reste l'arbre PC d'origine figé. Les nouvelles sources personnelles possèdent exactement les mêmes arbres C++, sans prétendre qu'un vieux BUILD_ID a été réémis par un build neuf.

Il ne joue que les deux phases manquantes : `.test`vector3600s puis e2e7200s, première erreur/timeout/skip/absence de cas arrête la suite. Budget global10800s après vrai poste cpu32G/swap0 : watchdog10790+10, échéance worker10730 avec réserve locale15s et min(cap,temps restant). Aucun rejeu des rouges/témoins/419transactions/concurrence déjà verts. Les journaux frais sont sous `~/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc/`, jamais par-dessus ceux du2décembre. Sorties XML/log/code/empreintes/métriques conservées ; les fichiers temporaires restent sur PC. Une fin verte de ces seules phases ne fabrique pas un journal global ni une attestation native manquante.

Aucune pose de lib ni fusion master automatique : lire les résultats et tout rouge d'abord, puis suivre la voie moteur transférable/coordination. Le lot2 rel-offsets-acces-direct dépend toujours de la livraison du cache ; sa branche21855345fb2d92017abff8e5b6877c2b7b23e57e est poussée, son témoin n'est pas encore compilé ni rouge. Le plan multibases reste réservé à Lucie pour la livraison.

## Première portée terminée : vector74verts, installateur non jugé

Le runner et la branche étaient poussés/vérifiés au départ. Acquisition32G/swap0/cpu500000/100000, source d443 et empreintes4fa vérifiées. Code natif0 :74tests passés,0échec,1cas DISABLED_InstallOfficialExtension non joué. Qualification refusée honnêtement ; e2e non lancée. Poste rendu43,109649s, attente/reap/0résidu, mémoire unité211853312octets/swap0/oom0. Preuves sur PC et empreintes dans vector-result.json. Aucun journal d'avant pause écrasé.

Diagnostic : -SKIP historique depuis2025, cas d'installation à serveur HTTP local. Ticket `docs/coeur-cpp/tickets/2026-12-03-vector-qualification-includes-disabled-official-installer.md` créé avant poursuite. Pas de modification des tests/désactivations, pas de relance vectorielle ; état global reste incomplet.

Poursuite de la seule phase e2e jamais jouée : runner --e2e-only, répertoire neuf resume-20261203-pc-e2e, plafond7320s incluant arrêt (phase7200s/MINEND),32G/swap0 sous poste cpu. Le reçu garde explicitement le résultat vectoriel non vert ; même un e2e vert ne le transforme pas en qualification globale. Aucun build ni reprise des témoins antérieurs.

## Fin de la portée e2e : rouge connu, aucune relance

Source d443/engine4fa conservés,32G/swap0/cpu500000/100000 effectifs. Binaire code1 sans timeout en510,687577s, portée fin510,719140s :2126cas XML,1552passés/1échec/258désactivés/315sautés après fail_fast. Le seul échec exécuté est transaction~ddl~ddl_empty.DropNodeTableReclaim, test_runner.cpp198 : False attendu True, sur `call file_info() with num_pages match (s:stats) where s.id = 0 return num_pages <= s.numPages`. Le ticket existant du14novembre porte exactement cette signature et ses rouges de master ; fixture et comparateur inchangés entre la base8320445baf et d443. Aucun nouveau ticket de moteur ni attribution au cache, aucune assertion/filtre modifié pour verdir.

Preuves complètes exclusivement PC : `~/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc-e2e/` ; empreintes/XML/comptes dans e2e-result.json. Les trois artefacts natifs ont leurs empreintes inchangées après arrêt, source suivie toujours propre. Attente/reap0résidu ; mémoire unité1332850688octets/swap0/oom0. La place CPU propre à cette reprise est rendue. D'autres places peuvent appartenir à d'autres sessions : aucune interruption d'un processus tiers.

**Lot cache non déposé, non prêt à livraison.** Décisions/dépendances : ticket DROP existant (cause/correctif ou portée de qualification arbitrée par orchestration), ticket périmètre installateur désactivé créé dans ce lot,315e2e non joués et258désactivés jamais qualifiés verts. Les témoins anciens/419transactions/concurrence restent les preuves historiques positives ; aucun red-then-green ou tour complet rejoué. Les travaux lot2 et livraison du prototype restent dans leur périmètre/dépendances, pas repris par substitution.

### Pin de reprise PC

- Branche personnelle `cx-core-replay-pc-20261203`, worktree `/home/lucied/git_workspaces/coeur/03-12-2026-replay-pc` ; HEAD final à lire sur cette branche (ce bilan est poussé avec elle).
- Source qualifiée/artefacts figés : d443eade59ebb37e96837f7b5efddf5e026c383c dans `/home/lucied/git_workspaces/coeur/01-12-2026-rejeu`, build/release ; moteur4fa6173db71ad5c002ca6418505c497b2f63accf.
- Preuves nouvelles : les deux répertoires resume-20261203-pc et resume-20261203-pc-e2e ci-dessus ; préservation des3fichiers non suivis sous reprise-pc-20261203-preservation.
- Les copies PC inspectées sont préservées, aucun fichier/worktree supprimé. Les éventuels fichiers uniques restés sur tablette n'ont pas été inventoriés : aucun accès de projet à la tablette n'est entrepris pour lever cette incertitude.
- Avant reprise native : diagnostiquer/arbitrer les tickets et définir le périmètre restant ; aucune commande de relance automatique ne découle de ce rapport. Aucun service/base Lucie/lib posée/master modifié.
