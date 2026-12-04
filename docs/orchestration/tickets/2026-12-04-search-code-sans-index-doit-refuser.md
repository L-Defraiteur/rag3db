# Refuser search_code quand le dépôt n’a pas encore d’index

- **État** : ouvert
- **Famille** : produit
- **Gravité** : coût de lecture du disque et attente du tour
- **Atteignable en service** : oui, recherche de code depuis un dossier parent jamais indexé.
- **Touche rag3weaver** : oui, contrat du graphe de recherche du code.
- **Pour** : orchestration et recherche
- **Signalé par** : Lucie, essai du TTY personnel du 4 décembre.

L’appel a lu les fichiers du dossier parent pour chercher le nom d’un dépôt. Le contrat décidé le 4 décembre remplace le repli automatique du 18 novembre. Une cible jamais indexée doit rendre une erreur exploitable sans parcourir le workspace. Une cible indexée mais sans correspondance garde sa réponse normale. Un index partiel doit rester lisible. Le test doit aussi exercer les outils de lecture explicite.

Sur branche, le témoin natif refuse sans index en auto, indexed, scan et avec une vue explicite. La lecture par chemin reste disponible. Contrôles supplémentaires sur les lecteurs pendant une écriture et sur les vecteurs en rattrapage. Le témoin de portée attendait un balayage que la garde de projection refuse déjà ; il contrôle désormais le filtrage en auto et indexed, puis le refus justifié en scan. Les contrôles ciblés passent. Le routage vers un dépôt attaché depuis le parent a son propre ticket.
