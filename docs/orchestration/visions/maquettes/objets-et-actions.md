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

## Routes navigables dans une application générée

Le client d’une boutique et son agent entrent dans le même catalogue. La boutique doit pouvoir leur indiquer comment atteindre une fiche, puis quelles opérations y sont disponibles. Le parcours doit fonctionner sans connaissance préalable des noms de graphes, des URL ou des préfixes de la Ruche. Ce principe de navigation par liens et actions fournis avec les données relève de l’hypermédia.

### Point de départ vérifié dans le dépôt

Le [manifeste de la boutique](../../../../extension/rag3weaver/templates/proto/boutique/backend.json) associe déjà la liste et la fiche produit à des routes, des outils et des vues. La route de création de commande invoque déjà le graphe de `put_order`. Le [contrat des routes](../../../../extension/rag3weaver/src/routes.rs) conserve le résultat du graphe et prévoit une vue facultative. Sa déclaration accepte `tool` et `view`. Cette lecture du code ne démontre ni découverte contextuelle ni parité des autorisations entre HTTP et appel agent.

### Extension proposée

Le gabarit pourrait déclarer, près de la ressource, les relations navigables, leur libellé et la façon de lier le résultat courant aux paramètres des routes. Le runtime vérifierait ces liaisons au chargement, en réutilisant les outils, leurs validateurs et les routes déjà déclarées. Si l’opération réclame une donnée supplémentaire, le formulaire et le schéma agent utiliseraient le même contrat d’entrée. Le navigateur pourrait recevoir des liens et formulaires, le terminal une liste de choix et l’agent une représentation structurée. Les handles sont locaux à l’application émettrice.

| Depuis | Choix offert | Destination ou effet |
| --- | --- | --- |
| Entrée de la boutique | Parcourir le catalogue | Route de liste |
| Ligne produit du résultat | Ouvrir cette fiche | Route de fiche avec la clé réellement rendue |
| Fiche, pour un acheteur autorisé | Commander ce produit | Produit déjà lié à la fiche, quantité à fournir, validation du record par le contrat métier |

Afficher le menu, demander les paramètres ou revenir en arrière ne crée aucune commande. La soumission doit distinguer l’acteur qui agit du compte pour lequel il agit, vérifier sa délégation et ses droits actuels pour la boutique et la cible, et conserver une trace attribuable. Une règle de confirmation ou de prévention de double soumission s’applique de la même façon aux trois clients. Le résultat renvoie une référence ou une destination effectivement accessible. Un endpoint interne ou une action d’administration ne devient pas un choix public par sa seule présence dans le backend.

### Premier témoin proposé, non joué

Générer une boutique jetable avec deux produits et deux rôles. Depuis sa seule entrée, faire suivre catalogue → deuxième produit → fiche par un navigateur et un agent scripté agissant pour un acheteur, puis soumettre une commande par parcours dans deux états initiaux identiques. Vérifier séparément le produit, la quantité, le nombre de commandes et l’attribution de chaque écriture. L’agent ne reçoit aucune URL métier ni nom d’outil propre à la boutique. Exécuter le parcours lecteur jusqu’à la fiche, vérifier l’absence de commande proposée, puis tenter l’ancien raccourci acheteur après révocation et vérifier zéro écriture. Changer ensuite la route de fiche dans le gabarit seul et rejouer les parcours avec les mêmes clients. Ce dernier contrôle distingue une navigation découverte d’un chemin codé dans le client.
