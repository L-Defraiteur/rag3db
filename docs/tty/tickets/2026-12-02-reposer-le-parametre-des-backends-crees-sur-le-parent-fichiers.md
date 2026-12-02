# Reposer le paramètre des backends créés sur le parent fichiers

- **État** : en cours, préparation source ; qualification et dépôt suspendus au parent ED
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

Attendre le SHA parent qualifié et son nouvel ID ; figer puis jouer les témoins
nécessaires sous poste et le target tty existant, diagnostiquer tout rouge avant
rejeu, attestation F8 sur la tête propre, suite e2e_tty héritée du lot historique.
Déposer un nouvel ID fils avec le vrai parent accepté, jamais avec l'ancien nom.
PR fusionnée et contrôle d'ancêtre avant fermeture. Pas de service ou de donnée
réelle modifiés, aucune branche distante effacée ou forcée.
