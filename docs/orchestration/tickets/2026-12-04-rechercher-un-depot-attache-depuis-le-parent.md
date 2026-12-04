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

## Handles de recherche détenus par la tâche

Lucie veut que l’agent puisse demander depuis le dossier parent « indexe server », puis chercher dans server au tour suivant avec les outils de la même conversation. L’identité de la cible renvoyée par l’hôte doit suffire, même si plusieurs dépôts portent le même nom. Le modèle ne devrait avoir à reconstruire ni un chemin de manifeste, ni un nom de vue.

- **Acquisition automatique.** Dès que l’hôte accepte une demande d’indexation de cette tâche, il lui rattache un handle de la cible et le rend dans le reçu. La répétition de la demande retrouve le même handle pour la même cible et la même vue. Le handle permet de suivre le travail pendant l’indexation. Une recherche indique ce qui est effectivement disponible pour cette cible. Un échec du premier index reste visible.
- **Inventaire.** Un outil agent liste les handles détenus par la tâche avec le dépôt, le worktree ou la branche, la vue et l’état connu. Au tour suivant, y compris après réouverture de la même tâche, une recherche peut recevoir ce handle explicitement. Les passages rendus conservent leur provenance.
- **Découverte puis acquisition.** Un outil agent recherche dans le catalogue des cibles découvrables par cette tâche et peut limiter les résultats à celles qu’elle ne détient pas. Il recherche leurs métadonnées. Consulter les résultats ne lit pas le code des dépôts, n’ajoute aucun handle et ne lance aucune indexation. L’agent choisit un résultat et demande à le tenir. L’hôte vérifie les droits à l’acquisition et à l’usage, y compris après révocation.
- **Composition.** Examiner le routage existant context.target de l’atelier et les vues déjà associées aux tâches avant d’introduire un registre. Le handle doit désigner une cible vérifiée, sans dupliquer l’index ni confondre deux worktrees. Le nom des outils reste libre.

**Recette.** Depuis un parent sans index, la tâche demande l’index de A. Vérifier le handle dans le reçu et dans son inventaire, puis une recherche réelle et l’ouverture du passage à la bonne ligne après publication. B est déjà indexé, autorisé et absent de l’inventaire. Le découvrir sans changer l’inventaire, l’acquérir et y retrouver son marqueur sans réindexation. Rejouer l’acquisition et rouvrir la tâche sans doublon. Une cible non découvrable ne doit pas apparaître. Un handle copié depuis une autre tâche ou révoqué ne doit donner aucun accès indu. Tester avec deux cibles homonymes. Ce contrat reste à implémenter et à qualifier.
