# L'IDE montre la ligne `notice` de l'équipier

- **État** : ouvert le 29 novembre 2026 par la session tty, après `teammate-notify-user` et `tty-notice-lines`.
- **Famille** : produit
- **Gravité** : affichage manquant — ce dont l'agent prévient l'utilisatrice (un lien de serveur) se perd dans l'IDE.
- **Atteignable en service** : oui, dès que l'agent appelle `notify_user`.
- **Touche rag3weaver** : oui (`ui/ide/src/views/TaskReview.tsx`, `ui/ide/src/views/Chat.tsx`).
- **Pour** : everything declarative (l'IDE).

## Ce que c'est

Depuis `teammate-notify-user`, l'équipier pose en plein tour une ligne `{from: teammate, kind: notice, text, link}` pour
dire à l'utilisatrice qu'une action est faite (un serveur lancé et son adresse, un fichier écrit) ; l'hôte en posera une
aussi, `{from: host, kind: notice}`, quand une commande de fond imprime une adresse servie. Le terminal l'écrit
aussitôt, marquée ★, avec son lien. Dans l'IDE :

- la revue de la tâche (`TaskReview.tsx`) la liste comme une ligne quelconque : le texte, mais **pas le lien** ;
- le chat (`Chat.tsx`, `TaskProgress`) ne lit que le dernier `report` : la ligne **n'y paraît pas**.

## Ce qui est attendu

La ligne `notice` en évidence, à part de la réponse, dans le chat et dans la revue de la tâche, son `link` cliquable
(une adresse s'ouvre dans un onglet ; un chemin se montre tel quel).

## Le témoin

Le témoin du navigateur : une ligne `notice` avec `link` dans la boîte d'une tâche ; la page du chat et celle de la
tâche la montrent, le lien cliquable.
