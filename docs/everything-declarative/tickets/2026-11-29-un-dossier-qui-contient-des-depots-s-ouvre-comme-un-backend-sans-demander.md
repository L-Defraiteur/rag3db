# Un dossier qui contient des dépôts s'ouvre comme un backend sans demander

- **État** : ouvert (29 novembre 2026), session everything declarative, signalé par Lucie par ca.
- **Gravité** : défaut de parcours. Un dossier parent de tous les dépôts (`~/git_workspaces`) ouvert d'un coup : un
  backend de trop, un index ou une copie démesurés (le 24 novembre, 106 Go copiés), et l'accueil qui le montre comme
  un projet.
- **Atteignable en service** : oui. Lancer l'IDE ou le terminal depuis ce dossier, ou l'ouvrir par « Ouvrir un dossier ».
- **Touche rag3weaver** : oui (le lanceur, `POST /ide/ouvrir`, l'attache d'un dossier).
- **Famille** : produit

## Ce que c'est

Un dossier qui n'est pas un dépôt git, et qui contient des dépôts, s'ouvre aujourd'hui comme un backend à lui seul,
sans rien demander. Le 24 novembre, Lucie a lancé l'IDE depuis `~/git_workspaces` par erreur : le ticket
`docs/orchestration/tickets/2026-11-24-l-hote-ne-repond-plus-pendant-un-travail-lourd.md` en porte la suite (l'hôte qui
ne répond plus). Celui-ci porte le parcours.

## Ce qu'il faudrait

À l'ouverture d'un dossier sans git (le lanceur, « Ouvrir un dossier » de l'IDE, l'attache par un outil), compter les
dépôts qu'il contient, à une profondeur bornée. S'il en contient, ne rien ouvrir, et proposer : « ce dossier contient
23 dépôts : en ouvrir un, ou les grouper en projet ? ». Grouper écrit un projet dans la table des projets de
l'utilisatrice (`projects.json`, celle de la colonne de gauche de l'accueil), et ouvre ses dépôts un par un. Ouvrir le
dossier tel quel reste possible, mais sur un choix explicite.

## Témoin attendu

Un dossier sans git qui contient deux petits dépôts : `POST /ide/ouvrir` rend la proposition (les deux dépôts nommés)
et n'ouvre aucun backend ; le choix « grouper » écrit le projet et ouvre les deux dépôts.
