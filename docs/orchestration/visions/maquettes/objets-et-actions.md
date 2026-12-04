# Naviguer et agir sur les mêmes objets

Proposition de conception, 4 décembre 2026. Deux maquettes locales permettent d’essayer [le contact dans son contexte](navigation-des-objets.html) et [le projet, ses dossiers et ses index](explorateur-atlas.html).

## Le contrat commun

L’IDE, le terminal et l’agent interrogent le même modèle d’objets et d’actions. L’IDE peut représenter une relation comme un lien et une action comme un bouton. Le terminal peut présenter leur libellé et leur commande. L’agent reçoit des références et des actions structurées. Chacun doit pouvoir atteindre le même résultat à droits et contexte égaux, y compris sans écran graphique.

- Une référence identifie un objet. Un alias sert à l’écrire. Un rapprochement par nom, URL Git ou chemin ne suffit jamais à fusionner deux identités. En cas d’ambiguïté, proposer les candidats visibles avec leur provenance.
- `info(réf)` lit la fiche actuelle et ses relations visibles. Une action globale telle que `textContact(@nora)` conserve son sens partout dans le projet.
- `showMenu(réf)` consulte les actions proposées pour cet objet depuis la navigation de l’acteur. Dans le ticket 42, Nora peut mener à ses interventions dans ce fil. Le raccourci émis lie alors la personne et le fil. L’agent peut suivre une référence sans rechercher son identifiant à chaque étape.
- `call_shortcut(handle, paramètres)` invoque l’action liée. Sa déclaration décrit libellé, paramètres, cible, effet et préconditions. À l’exécution, le runtime revalide l’identité, l’état et les droits. Si l’affectation ou la cible attendue change, l’action échoue ou demande un nouveau choix. Une commande explicite de pause rejouée ne doit jamais provoquer une reprise.
- La navigation appartient à son acteur. Le même humain peut reprendre son parcours dans un autre client. L’agent a sa propre pile. Retour ou quitter modifie cette pile. Les actions métier modifient l’objet partagé. Les observations respectent les droits de chacun.

## Écriture proposée

| Forme | Résolution |
| --- | --- |
| `~atlas` | Projet dans le catalogue visible de l’acteur |
| `~atlas/server`, ou `./server` dans Atlas | Dépôt enregistré. Le second alias s’utilise en position de référence et ne consulte pas le système de fichiers |
| `~atlas/@nora`, `~atlas/#42` | Contact du projet et ticket. Le raccourci local suppose un contexte de projet et une résolution unique |
| `worktree:w2`, `index:i2` | Dossier de travail et vue indexée. Les références de l’exemple sont locales au projet, leurs libellés peuvent être identiques |
| `fil:…`, `équipe:…`, `graphe:…` | Forme typée proposée pour les autres objets nommables |

Un libellé comme « server(1) » aide à choisir dans une liste. L’objet garde sa référence quand l’ordre change. Un dossier non Git reste représentable sans branche ni remote inventé. Si la numérotation des tickets est propre à chaque board, qualifier par le board ou demander un choix. Le catalogue peut proposer une cible découvrable et une demande d’accès sans accorder de droit de lecture. Les objets dont l’existence est confidentielle restent invisibles.

## Passage au produit

Déclarer les actions près des types et relations qui les justifient. Une première intégration pourrait réutiliser le flux d’état de l’index et la commande de surveillance disponibles après vérification sur le runtime. Aucun raccourci ne doit simuler un clic DOM. Bouton, commande et appel d’agent doivent atteindre le même traitement autorisé. Le menu reste consultable à la demande et peut évoluer sans changer le schéma des outils génériques.

Le prototype utilise deux dossiers homonymes, une vue par dossier et un état en mémoire. Un contrôle Chromium a exercé la pause ciblée, le refus sur un autre objet, la visibilité de l’état entre vues, les deux piles de navigation, la résolution des alias et le retour. Le produit devra aussi prouver deux acteurs de droits différents, la révocation entre affichage et appel, le renommage, les collisions et la reprise après réouverture. Aucun droit réel ni processus de surveillance ne sont modifiés par la maquette.
