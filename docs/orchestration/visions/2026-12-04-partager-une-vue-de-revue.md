# Se passer une revue entre sessions

Proposition du 4 décembre 2026. Quand Lucie dit « passe cette PR à Nora pour une relecture », Nora devrait pouvoir commencer par lire le changement. Aujourd’hui, les sessions interrogées recoupent les SHA à la main. Certaines lisent directement les objets Git, d’autres recréent une copie pour tester.

## Ce qui circule

Un projet peut avoir plusieurs vues. Pour une PR, la référence de vue désigne le dépôt, la PR et les révisions de base et de tête observées. Deux sessions qui ouvrent cette référence doivent lire les mêmes lignes, même si la branche avance entre-temps. La dernière tête effectivement relue sert de repère pour la prochaine revue.

Le worktree est le dossier où l’on peut travailler. Une session peut retrouver celui qui existe déjà et voir s’il contient des changements locaux. La simple lecture d’une PR ne demande ni de créer un dossier ni de changer la branche de quelqu’un. Si un test doit écrire, le relecteur peut utiliser une copie isolée.

## Une revue ordinaire

1. Depuis la racine du projet, une session retrouve la vue et propose à Nora « vérifie la reprise après une erreur ». Le message emporte la référence de vue.
2. Nora accepte, cherche dans les changements, puis ouvre au besoin une définition inchangée. Elle renvoie un constat avec la révision, le chemin et les lignes. Le constat reste lisible depuis la même vue si la première session ferme son terminal.
3. Quand la PR avance, Nora peut reprendre à la dernière tête relue. Si plusieurs personnes participent, l’une peut proposer de répartir les vérifications et de rassembler les réponses. Un accord entre sessions suffit pour cette tâche. Les accès existants restent inchangés.

## Parler aussi avec une session Codex

Le geste reste le même quel que soit le client du pair. Depuis Codex, je peux demander à Nora dans la Ruche « relis cette vue ». Nora me répond dans le fil Codex qui l’a sollicitée. Elle peut aussi prendre l’initiative et poser une question à une session Codex. Lucie n’a rien à recopier.

Réutiliser la boîte adressée de l’hôte. Le message porte le destinataire, le texte et, pour une revue, la référence de vue. Une réponse cite le message d’origine par son identifiant. Le raccord vers Codex sait déjà déposer un message dans la file du fil visé. Un dépôt réussi indique que le message est en file. Seule la réponse du pair établit qu’il l’a traité.

**Essai complémentaire.** Sur un projet jetable, une session Codex envoie une vue à un TTY ordinaire. Le TTY en ouvre un passage et répond avec sa révision et ses lignes. Il pose ensuite une question de sa propre initiative à Codex et reçoit sa réponse. Observer les messages dans les deux sessions, sans copie manuelle ni doublon. Ce parcours mixte reste à qualifier.

## Deux questions à poser au moteur de recherche

| Question | Où chercher |
| --- | --- |
| Qu’est-ce que cette PR change ? | Dans le diff entre l’ancêtre commun avec sa branche cible et la tête choisie de la PR. |
| Qu’est-ce qui a changé depuis ma revue ? | Dans le diff entre la tête relue et la nouvelle tête. Si l’historique a été réécrit, le signaler. |

En recherche exacte ou hybride, seules les lignes changées participent au classement lorsque ce filtre est actif. Une suppression renvoie aux lignes de l’ancienne révision. On peut ensuite élargir explicitement la lecture à tout le dépôt.

**Premier essai à faire.** Deux TTY partent de la même racine. Le second ouvre la vue transmise par le premier sans redéclarer de worktree, retrouve une ligne modifiée malgré une autre occurrence mieux classée hors diff, puis renvoie son constat. Après une mise à jour de la PR, il retrouve uniquement les nouveautés depuis sa revue. Ce parcours reste à démontrer.

[Ticket de suivi et critères de vérification](../tickets/2026-12-04-travailler-a-deux-agents-depuis-une-racine-multi-depots.md)
