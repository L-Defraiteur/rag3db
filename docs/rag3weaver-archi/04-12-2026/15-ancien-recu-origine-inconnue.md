# Ancien reçu : origine explicitement inconnue après réouverture

## Périmètre et source

Contrôle indépendant demandé après le [rapport14](14-origine-index-capturee-et-relue.md).
Branche `codex/archi-index-origin-legacy-04dec`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-index-origin-legacy`.
Source exécutée **e33731809875a80d30b355dc30ce0a421f7b7fbe**,
parent7991d92d40505a329ce8693272dcc69bfa3e19cc, produit
**081015af755722403c50ae5291f8ce839624f11e** strictement inchangé.
Seuls le témoin et le ticket ont changé ; aucun correctif produit ou UI.
Témoin prépublié6471e8447a, homogénéisation des types &str prépubliéee337
avant toute compilation/exécution. Aucun rouge intermédiaire ni rejeu.

## Reçu et parcours effectivement exercés

Le graphe index existant produit un vrai reçu accepté sans index_origin ;
ce chemin inchangé ne fabrique pas la capsule hôte. Le témoin utilise ce
format compatible ancien, pas un ancien binaire et pas une nouvelle attache
dont il retirerait un champ. Journal réel terminé sur15petits.rs, aucun
LLM autorisé ; embedder local uniquement. Aucune capsule effacée par le juge.

Le reçu original reste dans evidence-e337.json et dans la variable initiale,
comparé octet pour octet après le parcours. BLAKE3 du reçu sérialisé initial :
`55261d7b405c49c14d9507062b1fe245244d95b0ba7d007fe478a28aadd5f0e9`.
Sa validation accepted=true/errors[]/warnings[] est contrôlée.

Après fin de l'index sous legacy-a : changement réel de branche legacy-b et
commit vide (mêmesoctets), fermeture du backend, destruction du premier hôte,
nouvel hôte sur mêmes données, réouverture puis vrai show_progress.

Assertions atteintes et vertes :

- index_origin est **explicitement null** dans le payload de carte ;
- texte « identité de lancement non conservée » présent ;
- aucun HEADA/HEADB ni nom de brancheA/B substitué dans le texte ;
- aucune capsule index-origin.json avant/après la relecture ;
- reçu initial sérialisé strictement inchangé.

Sortie réelle : « branche non renseignée », identité:null, contexte de cible
connu conservé ; l'état réel plein texte/vecteurs reste lisible. L'absence
d'origine n'efface donc ni l'état ni la cible, et ne devient pas un HEAD
choisi depuis Git courant ou depuis la métadonnée de publication.

## Résultat et preuves

Un seul exact sous posteCPU32G/j8, SDK2589c50f, targetArchi unique,
timeout1200/confineur1100 : **1/0/0,rc0,3,61s**.
Filtre `daemon_host::worktrees::tests::index_origin_tests::a_legacy_index_receipt_stays_unknown_after_branch_change_and_host_reopen`.
`validation-d50qhh6a` : **VERT0,restes[],nettoyé=true**. Aucun job restant.

Preuves locales exclusives PC :
`/home/lucied/.cache/rag3weaver-build/archi-index-origin-legacy-20261204/`.

- run-e337.sh, source-e337.json et reçus privés du confineur ;
- run-e337.log SHA256
 `100d22b842852003a15afcf3d79ded95d850464fe740dd02294e9759676ef807` ;
- evidence-e337.json SHA256
 `6ae8ceddc79d21d8b36ad5559013a254544885e62ed5ce425128acd55e3f8381` ;
- manifeste8pièces manifest-e337.json SHA256
 `5bf22bcdd3e0c1f2e3bf81eb8ba9e40caa29c110b703db85f530ef65963abd93`.

Ce contrôle lève la réserve native « ancien reçu valide sans origine » du
rapport14 dans ce périmètre. Il ne rejoue pas le parcours nouveau reçu, ne
qualifie pas l'UI ED, les pannes de stockage/crash ou toutes les variantes
de sources. Pas d'union réveil99aed, F9, dépôt, modèle réel ou déploiement.
Le ticket reste ouvert pour composition/qualification d'ensemble explicites.
