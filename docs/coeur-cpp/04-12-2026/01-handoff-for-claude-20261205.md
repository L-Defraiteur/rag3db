# Passation cœur C++ — pause du 4 décembre, reprise Claude du 5 au matin

**En pause sur ordre de Lucie.** Cette intervention ne fait que vérifier, sauvegarder et écrire la passation sur luciepc. Aucun nouveau travail produit, build, essai, appel payant, relance, fusion master ou dépôt en file. Aucun changement de code depuis le bilan du3décembre dc74bb4bd55e917994dae6792c5f6a42072fd4d8. Le lot n'est pas prêt à livrer.

## Réalisé depuis le rapport du 2 décembre

La passation orchestration `02-12-2026/03-passation-a-codex.md` et le rapport cœur `02-12-2026/02-rapport-de-la-session.md`, section Reprendre, ont été lus sur origin/master. Étude PR1131 et rapport PR1141 vérifiés dans queue/log/landed puis comme ancêtres de master. Aucun lot cœur encore en file lors de cette vérification du3décembre.

Ancien arbre de mesure préservé malgré326commits de retard. Nouveau worktree personnel créé sur master cd81c9d6ed20662db246222d0d93bdf60ab28fe8 ; fusion personnelle12b9ddd482314d2089d693c0d3b14eaab89046a7 conserve les SHA du lot/cache et ses témoins rouges. Les arbres C++ src/test/vector/cmake/rust_api sont identiques à d443eade59 ; le dernier commit moteur reste4fa6173db71ad5c002ca6418505c497b2f63accf. Aucun rebuild ni modification de moteur à la reprise. Tous les commits de préparation et de bilan sont poussés sur la branche personnelle.

Les trois fichiers PC non suivis follows.csv/user.csv/user.parquet de l'arbre de mesure ont été copiés en privé avec empreintes, sans effacer les originaux. Les nouveaux journaux restent sur PC. Aucun accès de projet à la tablette ni transfert de preuves vers elle.

Depuis le bilan final du3décembre : **aucun nouveau travail ni test**. Le4décembre, HEAD et SHA distant concordent au départ, arbre personnel propre, aucun runner/e2e de cette session actif ; les trois copies privées sont encore conformes à leur manifeste.

## Tests réellement exécutés et limites

Les preuves historiques du2décembre restent distinctes : témoins rouges459f81a529 trois fois, témoins tête d443 trois fois verts,419transactions vertes, known_red vert. Ces étapes n'ont pas été rejouées.

Le3décembre, quatre contrôles légers de parsing XML/absence de cas/échec/saut et syntaxe AST du runner ont été joués ; aucun rouge/vert de produit supplémentaire ne leur est attribué.

| Nouvelle portée PC | Résultat exact | Limite |
|---|---|---|
| `.test`vector |74passés,0échec,1désactivé ; code natif0 ;43,109649s | small.DISABLED_InstallOfficialExtension non jugé ; runner strict refuse une qualification entièrement verte |
| e2e seule, jamais jouée avant la pause |1552passés,1échec,258désactivés,315sautés après fail_fast ; code1 ;510,719140s | DropNodeTableReclaim rend False au lieu deTrue ; aucune suite sautée qualifiée verte |

Profil effectif32Gio/swap0/cpu500000/100000, source d443 et binaires conservés. Header et marqueurs ELF/extension4fa vérifiés, empreintes inchangées après arrêt. Aucun BUILD_ID neuf inventé ni rebuild déclaré. Attente/reap0résidu ; memory.events oom0 dans les deux portées. Pics unité211853312octets et1332850688octets, swap0. Les portées sont terminées ; aucun nouveau run après diagnostic.

Le cas vectoriel porte -SKIP depuis2025, vise un dépôt d'extensions HTTP local : aucun serveur démarré, aucune désactivation retirée. Le rouge e2e correspond exactement au ticket ouvert du14novembre, signature test_runner.cpp198/num_pages<=s.numPages/False attendu True ; fixture et comparateur inchangés par le lot. Cette antériorité ne transforme pas le rouge en vert ni ne prouve de causalité du cache.

## WIP, tickets et dépendances

1. **Lot cache de balayage/rejeu : non déposé, non livrable.** Ticket principal : `docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes.md`. Bilan détaillé : `docs/coeur-cpp/03-12-2026/01-reprise-sur-luciepc.md`.
2. **Rouge connu** : `docs/coeur-cpp/tickets/2026-11-14-apres-un-drop-la-table-recreee-ne-reemploie-pas-les-pages-rendues.md`, complété avec le résultat et les preuves du3décembre. Cause/correctif ou périmètre de qualification à arbitrer ; pas d'exception inventée par le runner.
3. **Cas désactivé** : `docs/coeur-cpp/tickets/2026-12-03-vector-qualification-includes-disabled-official-installer.md`, créé avant la phase suivante. Définir le périmètre recevable ou une fixture locale isolée, sans qualifier un saut vert.
4. **Lot2 rel-offsets-acces-direct**,21855345fb2d92017abff8e5b6877c2b7b23e57e : dépend de la livraison du cache. Témoin non bâti/non vu rouge selon la passation ; aucun travail ajouté ici.
5. **Prototype multibase-proto**,281a10fec6b1596e7bbad17ab0b87f16a5540a15 : privé, jamais vers master. Aucun build/mesure repris ici ; livraison et plan réservés à Lucie. Son arbre PC reste préservé.
6. **Recherche dans ses écritures locales** : `docs/coeur-cpp/tickets/2026-12-02-une-recherche-vectorielle-ne-voit-pas-les-lignes-que-sa-transaction-a-ecrites.md` attend la décision de sémantique décrite au ticket ; aucun correctif de substitution.

## Reprendre uniquement sur luciepc

- Worktree personnel : **/home/lucied/git_workspaces/coeur/03-12-2026-replay-pc**.
- Branche : **cx-core-replay-pc-20261203**. Pin avant cette passation : **dc74bb4bd55e917994dae6792c5f6a42072fd4d8**. La tête finale inclut ce rapport ; son SHA complet distant est donné dans l'accusé de sauvegarde. Relire git rev-parse HEAD et git ls-remote origin refs/heads/cx-core-replay-pc-20261203 avant toute reprise.
- Source et build conservés : **/home/lucied/git_workspaces/coeur/01-12-2026-rejeu**, détaché **d443eade59ebb37e96837f7b5efddf5e026c383c**, target **build/release**. Branche source poussée embedding-scan-state-cache-2 au même SHA.
- Prototype PC conservé : **/home/lucied/git_workspaces/coeur/02-12-2026-multibase**, pin281a10fec6b1596e7bbad17ab0b87f16a5540a15. Ne pas modifier par défaut.
- Script de qualification publié : **docs/coeur-cpp/03-12-2026/replay_remaining.py**. Ses répertoires existants refusent un rejeu à l'identique ; ne pas les vider/renommer pour contourner ce refus.

## Preuves locales à conserver, non publiées comme données

Tout reste sur luciepc ; ne pas copier les données, cibles ou journaux complets vers la tablette ou Git :

- **/home/lucied/.cache/rag3db-moteur-notes/rejeu/passe-release-d443eade59/** : preuves historiques avant pause, dont vector.log vide ; ne pas confondre avec les portées du3décembre.
- **/home/lucied/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc/** : portée vectorielle, XML/log/argv/env/admission/artefacts/fin.
- **/home/lucied/.cache/rag3db-moteur-notes/rejeu/resume-20261203-pc-e2e/** : e2e, mêmes reçus et premier rouge.
- **/home/lucied/.cache/rag3db-moteur-notes/rejeu/reprise-pc-20261203-preservation/** : copies privées de follows.csv/user.csv/user.parquet et manifest.json, revérifiées le4décembre. Ce sont les restes non publiables volontairement conservés sur PC ; leurs originaux ne sont pas supprimés.
- **/home/lucied/.cache/rag3db-moteur-notes/rejeu/** : copies de mesure et bases de test préexistantes, dont etat-wal-3000. Ne pas les rejouer ou effacer par habitude.

Seules les empreintes/synthèses vector-result.json et e2e-result.json, le runner, le code du lot et les documents sont suivis sur la branche. Aucun secret, donnée privée, target, vidéo ou travail d'autrui ajouté. Des copies uniques éventuelles restées sur tablette n'ont pas été inventoriées ; aucune exhaustivité de sauvegarde tablette n'est affirmée.

## Commandes, verrous, pause

Aucun runner replay_remaining.py ou e2e_test de cette session trouvé le4décembre. Les deux portées CPU étaient déjà terminées et leurs places rendues ; aucune allocation nouvelle n'est prise. Les éventuels verrous d'autres sessions ne sont ni manipulés ni déclarés libres à leur place. Aucun travail produit, build, essai, appel payant, dépôt en file ou relance après l'ordre de pause ; cette sauvegarde est la seule activité.

## Première action utile le 5 décembre

Lire ce rapport et les trois tickets du lot, vérifier tête distante/source/capacité/queue-log-landed actuels en lecture seule. **Arbitrer d'abord le rouge DropNodeTableReclaim et le statut du cas d'installation désactivé** avant de décider une qualification recevable et les315cas e2e non joués. Ne pas relancer les témoins, transactions ou phases entières identiques ; ne pas livrer sur la seule foi d'un code natif0 masquant un désactivé. Les opérations réservées à Lucie restent en attente. Aucun ancien budget/verrou/ordre de run n'est réactivé par cette passation.
