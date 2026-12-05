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
