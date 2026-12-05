# Brancher un flux de messages par gabarit

- **État** : ouvert
- **Famille** : produit
- **Gravité** : le raccord entre une source de messages et une boîte de run doit être réutilisable.
- **Atteignable en service** : dans un hôte qui fournit les capacités de lecture et de publication du bus.
- **Touche rag3weaver** : oui
- **Pour** : orchestration

Composer les nœuds existants. Sur le même bus jetable, changer le destinataire dans la déclaration et observer le contenu exact dans les deux boîtes. Vérifier l’ordre du lot, l’absence de renvoi sur un second drain et l’absence de livraison à une boîte non sélectionnée. L’envoi à une session externe et la livraison durable restent d’autres contrats.
