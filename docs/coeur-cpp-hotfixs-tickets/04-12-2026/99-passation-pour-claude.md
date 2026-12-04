# Passation hotfixs C++ — pause du 4 décembre, reprise Claude le 5 au matin

## Consigne courante : PAUSE, LuciePC exclusivement

Pause demandée par Lucie pour le4décembre. Aucun nouveau travail produit, build,
essai, appel payant ou relance. Cette passation est une sauvegarde documentaire,
pas une admission. Aucun coupon/timeout ancien ne vaut une autorisation de
reprise ; attendre la reprise effective de Lucie/orchestration. Aucun travail
sur la tablette, aucune copie nouvelle de preuve vers elle. Aucune fusion,
file du pousseur, suppression ou modification du principal effectuée.

## Réalisé depuis la précédente passation

La passation du17novembre est historique : la reprise du2décembre est décrite
par docs/orchestration/02-12-2026/03-passation-a-codex.md et le rapport de session
hotfixs du2décembre. Le travail repris a été eviction-queue-untouched, pas le
chantier ancien ROWS/C1. Le présent rapport prime pour la reprise du5décembre.

Depuis le rapport du2décembre :

- Correctif de file d'éviction complété : stockage de candidats implicit-lifetime
  à vide zéro, accès concurrents par atomic_ref,8octets/alignement/lockfree
  contrôlés. Cela évite de traiter calloc comme constructeur de std::atomic.
  Un accès load oublié a donné un rouge de compilation conservé puis corrigé.
- Format clang-format18.1.8 appliqué par commit pur ; dernière source C++ testée
  a57fe60a6bdd280d72bce8bb47fe6e5192183a49.
- Contrôleurs de validation diagnostiqués : outils manuels sautés dans les
  transactions ; filtre initial omis du runner e2e (zéro cas) ; installation
  vector HTTP désactivée. Aucun de ces états n'est compté comme vert.
- Première failure native e2e documentée et archivée : DropNodeTableReclaim,
  comparaison de pages False au lieu deTrue après DROP/recreate/checkpoint,
  même symptôme que le ticket cœur du14novembre. Pas de causalité avec ce lot
  ni de corruption générale déduite.
- G informé des résultats et limites. Pas d'installation de lib ni intégration.
- Reprise documentaire après levée de pause : état et dépendance consignée en
  9b5586aa34836e690523432162302b19056b777e. Depuis ce constat, AUCUN nouveau
  test/build/code produit. Le4décembre : vérifications Git/processus/métadonnées
  et présente sauvegarde seulement.

## Tests réellement exécutés et limites

Tous les essais ci-dessous ont eu lieu sur LuciePC sous poste cpu, dossiers
neufs et sources figées. Il ne faut pas réécrire leurs verdicts après coup.

| Passage | Résultat observé | Limite |
| --- | --- | --- |
| Témoin initial efc017258f | 3rouges,65752Kio ajoutés pour plafond16384Kio | Rouge RSS acquis avant correctif |
| Reprise1757540d64, J01 | Bâti réussi,3exacts RSS réussis | Ancienne représentation, ne pas transférer ces verts à a57 |
| 0fba9119c7, J02 | Compilation refusée : deuxième _candidate.load oublié | Aucun cas joué ; corrigé5ba473 puis format a57 |
| Sourcea57, J03 | Bâti82étapes, témoinRSS1 et BM8verts ; transactions417réellementpassées | 2outils sautés/1mesure désactivée NONQUALIFIÉS ; contrôleurXML ROUGE préservé |
| Sourcea57, J04 | BUILD_ID complet en CSV ; classementknown-red ctest1/1 passé675.83s | Classement attendu, pas chaque cas sous-jacent vert ; vector0cas, contrôleurROUGE ; e2egénéral non démarré |
| Sourcea57, recette2538, J05 | Vector74réelsPASS/0failure/error/skipped,44.207s | small.DISABLED_InstallOfficialExtension NONQUALIFIÉ ; contrôleurdisabled0 ROUGE conservé |
| Sourcea57, recettea6a214, J06 | Inventaire préalable2126noms ;1552passés/1failure |315sautésparfail_fast après failure et258désactivés NONQUALIFIÉS ; processus1/ROUGE conservé |

Le premier FAILED de J06 est
transaction~ddl~ddl_empty.DropNodeTableReclaim. Assertion
num_pages <= s.numPages : False attenduTrue. Les nombres de pages eux-mêmes
n'ont pas été enregistrés : pas de quantité de fuite calculée. Les noms et
longueurs des trois films sont corrects à la vérification suivante ; cela ne
qualifie pas l'intégrité de toute la base. Tous les noms XML correspondent à
l'inventaire, sans manquant/ajout/doublon. Les315SKIPPED arrivent après l'échec.
Pas de rejeu417/74/1552, ni de nouvelle qualification depuis le diagnostic.

## Ticket, blocage et propriétaire

Ticket principal OUVERT :
`docs/coeur-cpp-hotfixs-tickets/tickets/2026-12-02-la-file-d-eviction-ecrit-8-octets-par-page-du-tampon-maximal-a-l-ouverture.md`.

Dépendance cœur OUVERT au dernier master vérifié :
`docs/coeur-cpp/tickets/2026-11-14-apres-un-drop-la-table-recreee-ne-reemploie-pas-les-pages-rendues.md`.
Le propriétaire est cœur C++, pas ce lot hotfixs. Le modèle de passe historique
avait une exception nominative admise le18novembre ; elle n'a PAS été appliquée
comme dérogation nouvelle. Les315cas non jugés ne deviennent pas verts par
cette histoire. Qualification moteur complète NON ACQUISE, correctif non intégré.
Ne pas relancer une passe identique pour tenter de faire disparaître le rouge.

Rapports détaillés :
`docs/coeur-cpp-hotfixs-tickets/03-12-2026/01-diagnostic-de-la-passe-file-d-eviction.md`
et `02-reprise-sur-luciepc-et-dependances.md` dans le même dossier.
Ils distinguent scripts refusés, vrais cas et limites de causalité.

Suite signalée par Embar, pas commencée ici :
`docs/embarquement/tickets/2026-12-02-les-index-de-cle-primaire-reservent-plusieurs-mio-par-table-vide.md`,
rapport/proof8c3a54f037. Sujet mémoire PK par table vide distinct de la file
(sonde privée27929, nativefc64) ; soupçon d'arithmétique DiskArray non qualifié
comme corruption. Triage RO seulement après résolution/arbitrage du lot actif,
pas de changement simultané des primitives. Rouge de fixture à buffer16Mio
également signalé par Embar, puis fixture128Mio : consulter leur rapport actuel,
ne pas attribuer depuis notre mémoire un résultat qui leur appartient.

## Chemins PC et pins de reprise

- Machine : LuciePC, connexion `ssh -T lucied@luciepc 'bash -s'`.
- Worktree : `/home/lucied/git_workspaces/hotfixs/02-12-2026-file-d-eviction`.
- Branche : `eviction-queue-untouched`.
- HEAD avant cette passation :9b5586aa34836e690523432162302b19056b777e, tête
  distante identique par git ls-remote, arbre propre vérifié le4décembre.
  Le SHA de ce rapport est communiqué dans le fil après commit-push ; ne pas
  chercher à inscrire son propre hash récursivement dans son contenu.
- Source moteur réellement qualifiée partiellement :
  a57fe60a6bdd280d72bce8bb47fe6e5192183a49 ; les commits ultérieurs sont docs/
  recettes, pas un nouveau moteur compilé.
- Bâti/target C++ privé : même worktree, `build/release`. Aucun target Cargo ou
  film créé par notre session. Ne pas publier ces répertoires.
- Dernier origin/master relu le3décembre :
  ae0c379e21f1895c1f58032ba5c178e8f959b489, lot non ancêtre. Ce n'est pas une
  prétendue vérification de fraîcheur du5décembre : relire avant décision.
- Dernière lib installée observée :
  rag3db-build-fc64aca6f33a64e40ac4ed1b296629ef2fa6e2c5-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
  Aucun lien ni binaire du magasin modifié par nous ; ne pas la remplacer sur la
  base des seuls ciblés verts. G reste propriétaire du déploiement.

## Preuves locales PC à conserver, sans nouvelle copie

Sous `/home/lucied/.cache/rag3weaver-build/mesures-hotfixs/` :

- `file-d-eviction/` : première recette, correctif.diff et trois rouges initiaux ;
- `file-d-eviction-reprise-02dec-01/` : ancien correctif/RSS3verts ;
- `file-d-eviction-reprise-02dec-02/` : compilation refusée et diagnosticformat ;
- `file-d-eviction-reprise-02dec-03/` : passe avec417transactions ;
- `file-d-eviction-reprise-02dec-04/` : identitéCSV/classement/zérovector ;
- `file-d-eviction-reprise-03dec-05/` :74vector+installationdésactivée ;
- `file-d-eviction-reprise-03dec-06/` : inventairee2e,XML etpremièrefailure.

Archive PC :
`/home/lucied/.cache/rag3weaver-build/archives/hotfixs-eviction-queue-03dec-diagnostic-j06`,
43fichiers184711910octets, manifeste
abbdd2d626b3b5a3d1fcb0211d327d3b255c865323a2ca921dcb137a77dd5e7a.
Elle contient J03–J06, quatre exécutables et source utile. Le manifeste et la
classification sont suivis sous docs/.../03-12-2026/proofs/eviction-queue-j06/.
Une copie tablette a été vérifiée AVANT l'ordre PCexclusif ; aucune nouvelle
copie ni archivage n'a eu lieu depuis cet ordre. Les mesures initiales/J01/J02
restent des copies privées uniques connues sur PC. Ne pas les effacer ; aucune
nouvelle réempreinte lourde ou copie n'a été exécutée pour cette passation.

## WIP non publiable, commandes, verrous, opérations réservées

Tout le code/doc publiable de ce worktree était poussé et propre avant le
présent rapport ; aucun changement non publié ni secret à déplacer. Les builds,
logs et données de tests privées restent sur PC hors Git. Aucun travail d'autrui
inclus. Aucun fichier personnel, target ou worktree supprimé.

Au contrôle du4décembre : aucun processus attribué aux exécutables du worktree
ou aux commandes de mesures file-d-eviction trouvé dans /proc. Les contrôleurs
J03–J06 sont terminés ; aucun poste/verrou détenu par cette session, aucun
équipier lancé, aucune relance automatique pendante connue. Ce constat est
limité à notre lot, pas une déclaration sur les processus des autres sessions.
Aucun service/GPU/PG/modèle réservé ou changé par nous.

Les champs STRUCT aux noms spéciaux et les autres gestes réservés à Lucie
restent en attente. Aucun master, fusion, file pousseur ou dépôt de lot déclenché
pour ce rapport ; push de branche personnelle seulement.

## Première action utile du 5 décembre — après reprise explicite

1. Lire ce rapport et le même ticket, vérifier les nouvelles décisions de G/
   cœur sur DropNodeTableReclaim et la tête de master. Ne pas repartir d'un
   ancien coupon, ni qualifier1868verts à partir de1552passés.
2. Si la dépendance persiste, consigner le blocage/propriétaire au lieu de rejouer
   la passe. Si un périmètre est explicitement admis, fixer la suite sur les315
   cas réellement non jugés avec preuves conservées, sans rejouer417/74/1552
   inutilement ni masquer la failure du réemploi des pages.
3. Après qualification recevable et coordination G seulement : décider fenêtre
   C++/intégration/épingle de lib. Rien de cela n'est autorisé par cette passation.

Exemples RO INACTIFS, à exécuter uniquement sur PC après réautorisation :
`git -C /home/lucied/git_workspaces/hotfixs/02-12-2026-file-d-eviction status --short`
et `git ls-remote --heads origin eviction-queue-untouched` depuis ce worktree.
Aucune nouvelle action après sauvegarde de cette page pendant la pause.
