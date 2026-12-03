# Reposer le parent fichiers de backend et ses descendants compatibles

- **État** : en cours le 3 décembre ; parent intégré PR1226, descendants suivis séparément.
- **Famille** : produit
- **Gravité** : suivi de livraison des descendants ; le blocage de repose du parent est levé.
- **Atteignable en service** : non pour ce conflit Git ; fonctions de création et pièces jointes destinées au service.
- **Touche rag3weaver** : oui, daemon_host/create_backend_tests.rs et parcours create_backend/Lancer.
- **Pour** : everything declarative ; coordination TTY pour created-backend-param.
- **Signalé par** : pousseur23:10:51 et demande Lucie du 2 décembre.

Refus indépendant du rouge FD : ed-create-backend-files ce9940370e ne se repose
pas sur masterd3ccdd055bb8f5c5225cdbff2cbb95eebbca308b dans create_backend_tests.rs.
Le nouveau contrat master vérifie que donnees déclare/joue ses propres graphes ;
le contrat ED vérifie la copie des fichiers de l'arbre et les refus avant création.
Les deux doivent rester présents, avec les anciens tests de création/limite.

Branches distantes historiques intactes. Reprise parent sous nom neuf
ed-create-backend-files-2 depuis master frais, puis qualification des contrats
et F8 exact avant dépôt. Rouges fonctionnels historiques a1cfed7c96 et82cdda5107
conservés, pas de rouge de test inventé à partir d'un conflit Git.

Ordre : parent fichiers qualifié/déposé, puis ed-launch-pieces sur ce parent ;
TTY reçoit son SHA compatible pour reprendre created-backend-param sur sa propre
branche neuve. Deux descendants rendus par propagation, pas condamnés par une
assertion propre. ed-daily-cap suit sa bissection/passe indépendamment : aucune
modification de sa ligne de file, aucun rejeu manuel lié au FD ici.

Fin : témoins copie/refus et donnees verts sans skip ; attestation F8 sur chaque
tête déposée, pièces jointes et suite requise de leur diff ; dépôts parents explicites,
PR fusionnées et contrôle d'ancêtre avant fermeture. Pas de pose de service ni
modification des budgets, clés ou données de l'hôte vivant.

## Parent reposé et qualification

Branche neuve ed-create-backend-files-2/c5b2c5f86cd1be66be2632517a599f8f8d0c73a7,
base d3ccdd055bb8f5c5225cdbff2cbb95eebbca308b. Les trois tests du master sont
conservés octet pour octet, puis le quatrième ED est ajouté ; aucun contrat
`donnees` supprimé pour résoudre le conflit. Ancienne branche ce994 intacte.
Quatre tests VERT4/0/0 (1.24s), CHECK_FEATURES VERT9/9 sur tête exacte/arbrepropre,
lib2589 du pousseur épinglée et empreintes finales inchangées. Logs neufs
journaux-ed/create-backend-files-r2-20261202 ; target existant marqué conservé.

Le lanceur annexe attendait8/8 : rc1 après attestation réellement verte9/9.
Ce retour historique n'est pas réécrit. classification-parent.json vérifie
séparément les neuf entrées du sourceJEUX (alias nect4r compris), rc0 des
phases et pins. Aucun test rejoué pour ce défaut de lecture. L'ancien contrôle
d'attente de l'enfant est arrêté sans invocation native ; nouveau contrôle
lit le nombre déclaré via check_features.sh --jeux. Pas de faux résultat original.

Enfant ed-launch-pieces-2/3d881ab0febae04de7fb360f3bb62fe0260f8b7a surceparent :
deux modules de témoins conservés, Home et bundle reconstruits ensemble àluciepc,
source PC exactement égale au commit publié. Qualification six tests ciblés
(cinq création/fichiers+un navigateur) puis attestation, après vertparent.
En cours, pas de vert anticipé. TTY prépare cx-created-backend-param-2/b494d852c8
surc5b2 ; il a identifié sa réserve call_with et garde sa qualification distincte.

## Dépôt parent accepté et enfant qualifié

Parent ed-create-backend-files-2/c5b2c5f86c accepté à23:27:21 ; lignequeue relue.
TTY a reçu tête qualifiée et nouvel ID. Il porte sa propre reprise A2 : vrai
rouge call_with def1 puis correctif en qualification, pas de vert transféré.

Enfant3d881ab0fe : six tests verts6/0/0 (6.99s), incluant les cinq contrats de
création/fichiers et le vrai navigateur pour Lancer. Bundle --check VERT,
CHECK_FEATURES VERT9/9, rc0, scope validation-3_tby56z VERT0/nettoyé/restes[],
busprivéabsent, lecturefinaleowned[], pinslibinchangés et sourcepropre.
Logs journaux-ed/launch-pieces-r2-20261202 ; qualification.json séparé.
Demande de dépôt ed-launch-pieces-2 surparentIDed-create-backend-files-2,
témoin primaire fichierattaché/suitelib ; acceptation à constater séparément.
Aucun libentière auteur ni modèle/provider partagé ajouté, aucun nettoyage.

Enfant dépôt ACCEPTÉ23:35:55 : ed-launch-pieces-2/3d881ab0fe,
parentIDed-create-backend-files-2 confirmé dans queue.tsv. Deux lignes et
événements du pousseur relus. TTY et orchestration prévenus des deux dépôts
acceptés ; pas d'atterrissage ou de qualification A2 anticipés. Le ticket reste
ouvert jusqu'aux vrais atterrissages et à la disposition des descendants.

## État relu le 3 décembre à05:01:39 (luciepc, UTC+01)

Parent ed-create-backend-files-2/sourcec5b2c5f86cd1be66be2632517a599f8f8d0c73a7
intégré PR1226, landed36ed0f29ccce2079d9eb98d6cb44509393a1c2b9 ancêtre
du master fraîchement relu. Cela ne démontre ni redéploiement de l'hôte vivant
ni sécurité du cas de répertoire lié, resté dans son ticket dédié ouvert.

Enfant ED ed-launch-pieces-2/source3d881ab0febae04de7fb360f3bb62fe0260f8b7a
toujours en file ; pris04:51:12 puis reposé04:51:26 sur parent36ed, tête
c2e05319ee. Aucun landed ni verdict final observé lors de cette lecture.
Frère TTY created-backend-param-2/source3c8639b425 : rendu04:51:18 pour
conflit README distinct, pas pour défaut des quatre contrats du parent.
Le suivi global reste ouvert ; les anciens verts auteur ne fusionnent pas
les descendants et ne sont pas réassignés à leur prochaine repose.

Les quatre commits documentaires demandés sont portés sur branche neuve de
master cx-ed-backend-reprise-docs-03dec-r2 : quatre range-diff « = », diff
limité à trois MD. Aucun Rust/bundle/fixture/target ou lot en cours modifié.
Aucun doublon de ces patches dans master ni dépôt docs correspondant en file
au contrôle initial. Provenance et mapping au rapport04.
