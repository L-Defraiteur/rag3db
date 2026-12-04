# Signaler à l’agent les worktrees et les index sans usage récent

- **État** : ouvert
- **Famille** : produit
- **Gravité** : coût disque et coût d’attention
- **Atteignable en service** : oui, un atelier peut attacher plusieurs dépôts et ouvrir des worktrees frères.
- **Touche rag3weaver** : oui, suivi des ressources par l’hôte et information de l’agent dans le TTY et l’IDE.
- **Pour** : orchestration pour le suivi, porteur du raccord à attribuer
- **Signalé par** : Lucie le 4 décembre, après l’essai du TTY personnel sur deux dépôts.

## Demande

Au prochain tour utile, l’agent responsable reçoit une alerte groupée pour les ressources qu’il a créées ou ouvertes et dont l’hôte n’observe plus d’usage depuis un délai configurable. Si la tâche est terminée, présenter le bilan à l’orchestrateur du projet à sa reprise. Une alerte ne réveille pas un modèle et ne déclenche aucun nettoyage.

## Signaux à établir

Repartir de RepoAttached et des liens dépôt, branche et tâche. Conserver séparément la dernière consultation effective de l’index et le dernier usage connu du worktree. Un scan de maintenance, un observateur de fichiers ou le rappel lui-même ne comptent pas comme une consultation. Identifier le poste, le propriétaire et les consommateurs partagés. Une utilisation hors de la Ruche peut être inconnue. Ne pas prendre le mtime du dossier pour une preuve de lecture.

Présenter le chemin, la durée observée, la tâche liée et la place récupérable si elle peut être estimée sans double compte des couches communes. Signaler les modifications locales, commits non publiés ou dépendances avant toute suggestion de retrait. Aucun seuil par défaut décidé ici.

## Critères de fin

Avec une horloge contrôlée et deux tâches partageant un index, la lecture par la seconde maintient cet index actif même après la fin de la première. Un worktree délaissé est signalé une fois, même après réouverture de la session. Une nouvelle utilisation ou un report explicite réarme l’évaluation. Un historique absent reste inconnu. Vérifier la réception par l’agent et l’absence de suppression, d’appel payant additionnel ou de balayage de tous les dépôts.
