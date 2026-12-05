# Même racine, deux attaches : contrôle discriminant isolé

Suite autorisée du diagnostic ca62f98380 et des rapports Archi19cafda75d56 /
20bb8f198379. Luciepc exclusivement ; Archi garde le témoin natif TTY.
Aucun accès Sairen, modèle réel, changement de verrou produit ou indexation.

## Deux bases, un même fichier de témoin

- Historique : parent9862db9571 sans verrou Recherche ; source prépubliée
  **a35184023d66da270b2b958d71a7175f770d7da3**, branche
  `codex/recherche-concurrent-attach-historical-04dec`, WT PC
  `/home/lucied/git_workspaces/recherche/04-12-2026-concurrent-attach-historical`.
  Résultat diagnostiqué/poussé ensuite724e5f096f AVANT la seconde base.
- Recherche : parentca62f98380, descendant du mécanisme b5b19ed340 ; source
  prépubliée **e85a2b9f3dd43c5a6e4bf18f42d898bd045772b4**, branche
  `recherche/attached-repository-routing-04dec-r1`, WT PC
  `/home/lucied/git_workspaces/recherche/04-12-2026-attached-repository-routing`.

Le fichier concurrent_registration_tests.rs est BYTEIDENTIQUE aux deux pins :
SHA256 `29530bd26d67e6accbed0617433c9aedb651944b0f092a240793779de1fe2658`.
Même appel HoteDesWorktrees::attach_with(false), même oracle, racine non Git
TempDir non vide, même profil/config/hôte À L'INTÉRIEUR de chaque exercice.
Les TempDir/profils des deux exercices diffèrent : on ne compare pas leurs
identifiants opaques entre bases. Ni TTY ni choix de projet/pairs/boîte ici.

## Publication retenue, sans nouveau verrou de produit

Sonde cfg(test) immédiatement APRÈS création du dossier d'inscription et
AVANT copie des templates/manifeste. Elle retient uniquement le premier
créateur sur cette racine et signale l'étape au contrôleur. Aucune sonde
n'entre dans un build sans tests. Le Mutex de réception du harnais ne
sérialise pas les inscriptions ; aucun verrou ajouté au code de production.
Le verrou de résolution/inscription de b5b19 reste inchangé sur Recherche.

Le second acteur signale sa tentative depuis l'extérieur puis appelle la
même API. Le contrôleur attend au plus2s un retour anticipé et libère le
premier, sans exiger que le second soit entré dans une section verrouillée.
Pas de barrière à deux à l'intérieur du verrou. Nettoyage des fils via guard,
timeout de secours au point retenu ; aucune suppression d'inscription ni
code-tree remove pour modifier le résultat. Nettoyage normal des gabarits
et fixtures de l'API conservé.

Étape tenue observée sur les DEUX bases : dossier=true, manifeste=false,
inscriptions correspondant à la racine=0. Retours, résolutions finales,
comptage des bases et indexings sauvegardés AVANT les assertions.

## Premier passage historique : résultat conservé puis diagnostiqué

**0/1/0,0.42s,rc101**, un passage. Le second revient en13ms AVANT libération,
refus code-multi-root existe déjà, aucune résolution encore publiée. Après
libération le premier réussit ; une inscription finale, une base, indexings0.
Premier juge rouge : deux acceptations pour une même cible.

La fenêtre identifiée au rapport03 est reproduite : le second voit un
manifeste absent puis refuse le dossier déjà réservé. Ni deux racines
homonymes, ni course de deux index. Les logs et ELF ont été archivés et le
diagnostic écrit avant préparation/exécution de la seconde base. Aucun
rejeu historique. Le manifeste historique est daté avant le pin source du
second exercice dans les preuves, en plus de l'ordre des publications.

## Second passage Recherche : une identité résolue deux fois

**1/0/0,2.53s,rc0**, un passage, aucun juge modifié. Le second ne revient pas
pendant la retenue prépublication. Durées d'appel observées2354/2369ms : elles
incluent l'attente de harnais, pas un benchmark de performance.

Deux acceptations ; mêmes racine canonique, manifeste, database, label et
id backend pour les deux résolutions. Une inscription finale, une base,
indexings0, marque sans-index vérifiée. Le second réutilise la cible après
publication sans créer de suffixe ni renvoyer existe-déjà. Le résultat
qualifie le chemin isolé avec le verrou EXISTANT, pas un nouveau correctif.

## Recette et ressources

Chaque source poussée avant essai ; poste CPU32G/j8, SDK2589c50f du magasin,
no-default-features rag3db-native/code/daemon/token-count, offline/locked,
cap900s par base. Même target-recherche unique ; garde réelle avec reprise
explicite dans les deux sens, ancien WT propre/sous-module exact82df.
Ancien ELF qualifié4979...9785 archivé avant premier transfert ; ELF historique
archivé avant retour du target au WT Recherche. Aucun contournement de garde.
Le contrôle est une lib native avec vrai hôte/base jetable, PAS un client TTY
ni une construction d'index. Deux compilations et deux exacts en tout.

Fin : poste rendu, aucune commande du contrôle active, target conservé dans
le WT Recherche ; taille observée10182688Kio, environ9.71Gio (<32Gio). Les deux
worktrees et sous-modules sont conservés, aucune ressource d'autrui nettoyée.
Source historique et docs sur sa branche personnelle, distante vérifiée ;
source Recherche et rapport sur la sienne. Aucun F9/file/fusion/déploiement.

## Preuves et portée

PC exclusivement :
`/home/lucied/.cache/rag3weaver-build/recherche/concurrent-attach-comparison-12`.
30f/1214490583B, manifeste SHA256
`a3c54820a090fa7292b742c663c0f735123203691ab6f0c231bb1cfe99bd6187`,
réempreinté30/30. Bruts par base, observation avant assertions, compilation,
pins, contrôle commun, comparaison et trois ELF conservés (précédent,
historique, Recherche). Manifeste historique séparé13f/405045326B SHA256
`52329fe31dbfbc36bc12a60ef5735b2f43efbd9039672cee12a9d1a0cce5cee4`.
ELF Recherche SHA256
`774980f1f9e166b8e19b2dc5a4f50931cf57051ce927c8032cf2f16b08165072`.

**Non bloquant pour le contrôle isolé :** la différence historique/Recherche
est établie sur une même racine, avec une seule inscription sur les deux
bases et deux acceptations seulement sur Recherche. Deux racines homonymes
restent l'autre oracle déjà documenté, sans transfert de droits.

**Bloquant pour annoncer le parcours à deux agents réussi :** ce vert ne
couvre ni deux hôtes indépendants/cross-process flock, ni la route HTTP et
le TTY ordinaires, ni projet/pairs/messages. Archi garde ses témoins natifs ;
son contrôle séquentiel20 a franchi le démarrage puis buté sur le choix du
projet. Aucune résolution de ce second défaut ni compatibilité d'une base
composée n'est déduite ici. Première suite : base explicite avec ce mécanisme
pour le témoin natif Archi, puis poursuivre ses invariants sans redéposer une
ancienne tête ni supprimer un manifeste.
