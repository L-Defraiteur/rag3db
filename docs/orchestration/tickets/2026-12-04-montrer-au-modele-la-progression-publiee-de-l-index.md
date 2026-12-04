# Rendre au modèle la phase et les compteurs déjà publiés par le suivi de l’index

- **État** : ouvert
- **Famille** : produit
- **Gravité** : réponse incomplète et relances inutiles
- **Atteignable en service** : oui, par show_progress dans le terminal pendant une première indexation.
- **Touche rag3weaver** : oui, hôte de l’atelier et résultat texte.
- **Pour** : orchestration et architecture
- **Signalé par** : Lucie pendant la première indexation sur la tablette le 4 décembre.

L’extrait de l’agent répète que les compteurs ne sont pas disponibles. Le flux du même backend publie une phase vecteurs à 41816 sur 118974 tandis que le texte consulte l’état occupé du catalogue. Ce signal n’établit ni la disponibilité ni l’absence d’une génération de recherche. Le dernier compteur doit correspondre au suivi en cours du dépôt demandé et ne pas survivre à sa fin. Le test doit confronter le résultat de l’outil à la trame du flux.

Le témoin ciblé lit le même échantillon de la phase vecteurs dans le flux et dans le texte de l’outil (600/1000). Après le verdict, l’ancien compteur disparaît. Contrôle réussi sur branche. La notification qui ouvre un tour est suivie séparément au ticket Archi du 16 novembre.

## Identifier la source sur la carte d’index

La carte doit répondre à « quel dossier est indexé ? » dès son affichage et garder la même réponse après succès, fin partielle ou échec, y compris si on la rouvre. Afficher le chemin du dossier source effectivement indexé sur l’hôte, même pour une cible hors Git. Pour un worktree, montrer sa propre racine. Le chemin du manifeste, de la base et le dossier courant de l’agent ne remplacent pas cette information.

Si applicable, afficher le dépôt distant GitHub sous forme hôte/propriétaire/dépôt et la branche observée au lancement. Si HEAD est détachée, afficher le commit court connu. Pour un Git local sans distant, la branche reste utile ; pour un dossier non Git, le chemin suffit. Utiliser uniquement des métadonnées visibles dans la tâche, sans URL brute ni identifiant de connexion. Réemployer l’identité du catalogue et le libellé désambiguïsé du reçu. Conserver cette identité pour l’exécution affichée même si le worktree change ensuite de branche. La progression et le verdict évoluent indépendamment de cet en-tête.

À la lecture du code, carte_si_avance compose actuellement un titre dépôt/branche ; le chemin racine et l’identité distante ne sont pas des champs du reçu de carte. Témoin demandé dans l’interface effective : depuis un dossier parent, distinguer deux worktrees homonymes, lire la racine source et les informations Git au démarrage puis après verdict et réouverture ; couvrir un dossier hors Git, un distant absent, HEAD détachée et l’absence de secrets. Vérifier la parité IDE/TTY là où la carte est rendue. Qualification visuelle à faire.
