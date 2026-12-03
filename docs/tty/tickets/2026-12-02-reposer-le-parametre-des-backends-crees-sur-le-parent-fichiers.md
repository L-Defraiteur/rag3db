# Reposer le paramètre des backends créés sur le parent fichiers

- **État** : en cours, A2 rendu pour conflit documentaire le3décembre ; reprise autorisée sur branche neuve, qualification composée à faire
- **Famille** : produit
- **Gravité** : blocage de livraison ; le fils a été rendu après le conflit de son parent
- **Atteignable en service** : non pour le conflit Git ; oui pour l'accès aux outils d'un backend créé par une tâche
- **Touche rag3weaver** : oui, daemon_host/created_backend_tools et teammate_tools
- **Pour** : tty, parent everything declarative
- **Signalé par** : pousseur23:10:51 et instruction de Lucie ; nouveau pin source transmis par ED

## Reprise et preuves préservées

`created-backend-param` c519284dccd221554d74df6d488d233b2d961daa a été rendu
uniquement parce que son parent `ed-create-backend-files` ce9940370e était en
conflit. Queue/log/landed relus à luciepc : aucune assertion rouge propre au fils.
Ni ancien parent ni fils redéposés. Les branches historiques, journaux de passe
et preuves rouges81c2cadb4c4f26148501edf1349c7eb99a1bc847 sont conservés.

Parent neuf SOURCE : `ed-create-backend-files-2`,
c5b2c5f86cd1be66be2632517a599f8f8d0c73a7 sur masterd3ccdd055bb8f5c5225cdbff2cbb95eebbca308b.
Son ticket :
`docs/everything-declarative/tickets/2026-12-02-reposer-les-fichiers-des-backends-et-les-pieces-jointes.md`.
ED autorise la préparation d'une branche neuve sur ce pin, mais n'a pas encore
fourni de qualification ni d'ID parent accepté au pousseur. Préparation sans CPU,
pas de dépôt avant son signal. Conserver les quatre contrats donnees/fichiers.

## Écart avec master à couvrir avant qualification du fils

Le parent actuel comporte une entrée `Etanche::call_with`. Le vrai agent y passe
ses appels (`agent.rs`, sites tools.call_with). L'ancien A2 raccorde
`call_on_created_backend` à `call` et `call_in`, mais pas à `call_with`. Reposer
le texte ancien ne prouve donc pas l'accès depuis le vrai chemin de l'agent.

Prépublier un témoin qui passe par cette entrée réelle, rouge sur SHA figé
avant correction ; vérifier l'aiguillage vers le seul backend créé par la tâche,
le refus d'un autre nom, le repli sans backend et la conservation du contexte
d'invocation. Le témoin historique du helper reste inchangé. Examiner aussi
le raccord des outils déclarés et le README, sans mélanger dailycap ni FD.

## Fin

Parent désormais qualifié par ED :4contrats4/0/0 et CHECK_FEATURES VERT9/9,
ID accepté `ed-create-backend-files-2`, SHA c5b2c5f86cd1be66be2632517a599f8f8d0c73a7,
ligne du pousseur vérifiée avant tout CPU du fils. L'ancien contrôle annexe ED
qui attendait8/8 est distingué de l'attestation9/9 réelle, sans rejeu emprunté.

Témoin nouveau prépublié def1ac46de31e61fef0cc7ddbb66b28f2bf213e6 :
`daemon_host::teammate_tools::created_backend_call_tests::a_teammates_invocation_reaches_only_the_backend_its_task_created`.
Rouge observé à luciepc0PASS/1FAIL/0ignored en0,43s : résultat null avec
`unexposed tool run_graph` sur le parent au lieu de4242 sur magasin. Le nouveau
témoin appelle ToolBox::call_with ; il n'appelle pas le helper directement.
Les assertions du témoin historique sont conservées. Fermeture de l'hôte de
fixture même en panique, sans changer l'arrêt des hôtes du produit.
Archives `journaux-tty/2026-12-02-created-backend-param2-red-def1/`, sous
`~/.cache/rag3weaver-build/`, et portée `validations/validation-dnj2asd7` ;
log complet/charge copiés avant le correctif. Qualification verte encore à faire.
SHA witness.log : f40876ecd758974dad38df7f0a7556fb5c6c30cbbd7b11e45d54978e061c3883.

Le correctif ne fait que raccorder call_with au même résolveur ; aucun nouveau
stockage ni second mécanisme d'autorisation de backend. L'absence de backend
garde le parcours parent et son invocation. Aucun appel de modèle dans ce témoin.

Sur le SHA parent qualifié et son ID accepté, figer puis jouer les témoins
nécessaires sous poste et le target tty existant, diagnostiquer tout rouge avant
rejeu, attestation F8 sur la tête propre, suite e2e_tty héritée du lot historique.
Déposer un nouvel ID fils avec le vrai parent accepté, jamais avec l'ancien nom.
PR fusionnée et contrôle d'ancêtre avant fermeture. Pas de service ou de donnée
réelle modifiés, aucune branche distante effacée ou forcée.

## Reprise du3décembre : A3

Lucie autorise la reprise après rendu officiel A2 à04:51:18 : absent de
queue.tsv, source3c8639b425 conservée dans returned.tsv. Parent ED acquis
en landed.tsv sur36ed0f29cc (PR1226). Le rouge du pousseur est un conflit
README, aucune assertion de test ; anciens rouges et verts restent archivés.

Branche neuve `cx-created-backend-param-4`, composée avec origin/master.
La préparation3 est conservée ; sa fusion Git n’est pas déposée : le pousseur
rejoue les commits sans fusion, donc le lot4 porte le diff composé en un commit.
Résolution additive du README (réponses périmées, expiration perdue, accès
aux backends créés) et des nouveautés (horaires, SHA, fermeture des bases, A2).
Aucun changement des assertions ni du correctif fonctionnel A2. Requalification
de la source composée sous poste CPU avant dépôt ; parent déjà atterri, donc
aucun ancien ID parent en attente à réutiliser. Banc sera averti au dépôt,
puis seulement après landed vérifié et ancêtre de master pour son magasin.
