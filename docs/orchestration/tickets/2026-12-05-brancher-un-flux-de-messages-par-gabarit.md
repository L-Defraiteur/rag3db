# Brancher un flux de messages par gabarit

- **État** : ouvert
- **Famille** : produit
- **Gravité** : le raccord entre une source de messages et une boîte de run doit être réutilisable.
- **Atteignable en service** : dans un hôte qui fournit les capacités de lecture et de publication du bus.
- **Touche rag3weaver** : oui
- **Pour** : orchestration

Composer les nœuds existants. Sur le même bus jetable, changer le destinataire dans la déclaration et observer le contenu exact dans les deux boîtes. Vérifier l’ordre du lot, l’absence de renvoi sur un second drain et l’absence de livraison à une boîte non sélectionnée. L’envoi à une session externe et la livraison durable restent d’autres contrats.

## Résultat sur luciepc

Source `add4691152e9234f8d3b972752c395c89d08347c`. Deux graphes dans `templates/patterns/run_messages/` composent EventSourceNode, ForEachNode et SendMessageNode. Aucun code de production Rust ajouté. Le témoin échouait en l’absence du gabarit. Sur le même bus, deux textes dont un multiligne arrivent dans l’ordre chez reviewer. Après changement du seul destinataire dans la déclaration, le réacteur envoie automatiquement le message suivant chez editor. On observe les boîtes réelles en mémoire, une boîte tierce restée vide malgré le champ to du message source et un drain ultérieur vide.

Test ciblé 1 passé, 0 échec, 0 ignoré. Journaux sur luciepc dans `~/.cache/rag3weaver-build/orchestration-flux-messages-05dec`. Aucun modèle ni dépôt au pousseur. La réaction est montée par un hôte de test doté du bus. Les boîtes persistantes de tâches, les sessions Codex et les canaux externes ne sont pas raccordés par cette passe. Ticket ouvert jusqu’à intégration.

## Diagnostic depuis une session ordinaire

Le témoin du flux atteste la livraison en boîte. Il ne prouve pas que le graphe du début de tour a traité le message. Sur le candidat Archi `6fa97474d7`, un nœud Rhai émet un marqueur retrouvé dans le tour, étiqueté `scout` alors que le scout est désactivé. L’hôte de ce graphe ne fournit pas le service `event_bus` qui déclenche les événements de cycle de vie du moteur. Une absence de marqueur reste donc ambiguë.

Critère pour la reprise avec Archi : depuis le diagnostic ordinaire, retrouver par tâche et exécution le graphe choisi, un saut et son motif ou un démarrage et son issue (y compris une fin sans sortie). Distinguer une attente expirée d’un arrêt confirmé. Réutiliser la journalisation existante, sans recopier les messages ni accorder au graphe un nouveau droit de publication. Comparer un saut et une exécution sans sortie dans un témoin ciblé. Critère consigné, non joué.

## Archi — diagnostic du hook depuis les interfaces ordinaires, 5 décembre

Source finale0c804e0048 (produit d0d4d4843d), témoin unique saut puis exécution vide sur même tâche. Rouge initial absence de reçus/cycles conservé ; second rouge /ide/run refusait les observations sans événements moteur. Journal existant réemployé côté hôte, IDs corrélés task/execution, reçu de boîte puis lecture HTTP ordinaire ; pas de faux RunStarted ni bus donné au graphe, aucune conversation recopiée. Parcours final1/0/0,1.41s : skipped+motif, puis started→finished/no_output, IDs distincts, canari de conversation absent. Expiration/demande d’arrêt séparées de l’état d’exécution, branches non exercées ici et aucune annulation physique affirmée. Voir [rapport Archi11](../../rag3weaver-archi/05-12-2026/11-diagnostic-hote-du-cycle-de-debut-de-tour.md). Qualification distincte du fluxC7 et choixTTY, ticket ouvert.
