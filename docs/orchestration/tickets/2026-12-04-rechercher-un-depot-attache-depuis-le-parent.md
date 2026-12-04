# Chercher dans l’index d’un dépôt attaché depuis la tâche du dossier parent

- **État** : ouvert
- **Famille** : produit
- **Gravité** : bloquant pour travailler sur plusieurs dépôts depuis un même terminal
- **Atteignable en service** : oui, TTY personnel sur la tablette
- **Touche rag3weaver** : oui, catalogue d’outils présenté à la tâche et routage des recherches
- **Pour** : atelier, recherche et TTY
- **Signalé par** : Lucie, essai du 4 décembre

La tâche du dossier parent voit le dépôt attaché sur release. L’hôte a publié le succès du premier index. Le modèle rapporte une recherche infructueuse depuis le parent puis conseille de changer de dossier. Le manifeste privé du backend parent expose search_code via search_workspace.mmd, ainsi que list_worktrees et show_progress. Le gabarit atelier possède déjà une recherche avec context.target de type backend. Un identifiant de backend et un nom de vue ont des sens différents. Vérifier la définition effectivement offerte au modèle et le résultat de l’appel avant d’attribuer tous les refus au routage.

**Témoin à écrire.** Lancer une vraie tâche dans un parent non indexé. Attacher deux dépôts autorisés, chacun avec un identifiant unique dans le code. Lister les cibles, interroger explicitement la première avec les outils proposés et ouvrir le passage trouvé. Vérifier le dépôt, le chemin, la ligne et l’absence du témoin de l’autre dépôt. Refuser une cible étrangère. Aucun balayage du parent, aucune réindexation, aucun changement de dossier ou de session. Réutiliser le contrat de cible déjà disponible.
