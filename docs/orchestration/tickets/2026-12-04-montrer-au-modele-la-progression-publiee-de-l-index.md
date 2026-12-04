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

## Voir et piloter la surveillance des fichiers

La carte du dossier présente séparément la progression du premier index et l’état effectif de la surveillance des changements. Un index terminé reste consultable quand la surveillance est en pause et peut être périmé. Ne jamais déduire « active » de la seule présence de watches dans le manifeste. Si l’hôte ne confirme pas l’état, l’indiquer. Pour une source qui ne peut pas être surveillée, indiquer « non applicable ».

Prévoir sur la carte et dans les outils proposés à l’agent la lecture de cet état et les actions « Activer la surveillance » et « Mettre en pause ». Employer le même contrôle hôte sur la cible autorisée, identifiée par son handle. La simple découverte d’une cible n’autorise pas à piloter son observateur. Si plusieurs tâches partagent le même observateur, expliciter la portée de l’action avant tout arrêt qui les affecterait. Mettre la surveillance en pause ne ferme pas la tâche, ne supprime pas l’index et n’annule pas une indexation déjà engagée.

Recette sur un worktree jetable : vérifier qu’une modification externe y devient cherchable sous surveillance, suspendre, vérifier que les données déjà publiées restent interrogeables et que le changement suivant n’est pas repris par l’observateur, puis réactiver et vérifier le rattrapage. Comparer les retours des outils et les états de la carte, pendant l’indexation et après son verdict. Aucun changement de surveillance demandé sur un dépôt de travail de Lucie.

## Un bouton de carte comme raccourci d’une action déclarée

Proposition de Lucie : la carte peut offrir à l’agent un raccourci vers une opération hôte existante. Exemple de signature à éprouver : call_shortcut(handle, parameters?). La déclaration précise le libellé, l’effet, les paramètres déjà liés, le schéma des entrées restantes et les acteurs auxquels l’action est offerte. L’hôte émet la référence opaque pour la tâche et la cible. Le modèle reçoit le descripteur dans son résultat d’outil, même sans interface graphique ; l’IDE ou le TTY peut présenter la même action comme un bouton. Aucun sélecteur DOM ni clic simulé nécessaire.

Pour « Mettre en pause la surveillance de server (1) », la cible et l’état souhaité sont déjà liés. L’appel sans paramètres suffit. Pour une action paramétrable, seuls les arguments libres déclarés sont acceptés ; le client ne peut pas substituer une autre cible. Résultat attendu : reçu de l’opération et état effectif actualisé sur la carte. Un second appel ne doit jamais inverser l’effet du premier.

Le raccourci passe par l’outil et les contrôles d’autorisation de l’acteur au moment de l’appel. Un bouton d’approbation réservé à l’utilisateur ne peut pas donner à l’agent le moyen de s’auto-approuver. Un handle étranger, révoqué ou périmé ne produit aucun effet. Garder la distinction entre handle de recherche (désigne la cible) et handle de raccourci (désigne une action liée). Le nom de l’API reste une proposition.

Premier témoin sur dossier jetable : comparer sur deux états initiaux identiques le clic humain puis, séparément, l’appel du modèle sans navigateur. Vérifier la même opération et le même état final, la conservation de l’identité de l’acteur dans la trace, le refus d’un paramètre de substitution et l’absence d’auto-approbation. À qualifier avant de généraliser aux autres cartes.

## Découvrir les actions d’un objet à la demande

Proposition de Lucie : showMenu(itemHandle) rend à l’agent le menu contextuel de cet objet précis. Un résultat peut se contenter de fournir un handle d’objet ; inutile de joindre toutes les définitions de toutes les actions à chaque réponse. Ouvrir le menu est une lecture sans effet de bord. Le résultat rappelle l’objet concerné et présente pour chaque action son libellé, son effet, son handle de raccourci et les paramètres restant à fournir. La même déclaration peut alimenter le menu visible de la personne, en tenant compte des droits propres de chaque acteur. Le mécanisme vaut aussi pour un ticket ou un passage de recherche.

Exemple : le menu d’un index peut proposer « Chercher ici » avec query à fournir et « Mettre en pause la surveillance » sans entrée si elle est active. Après la pause, rouvrir le menu permet de découvrir « Reprendre la surveillance ». Un ancien handle de pause ne devient jamais un handle de reprise. Si le dépôt est fermé à l’agent mais découvrable, proposer « Demander l’ouverture » quand cette action est permise. Contrôler dans le premier témoin que l’ouverture du menu n’exécute rien, que deux objets homonymes produisent des actions ciblées sur le bon objet et que le menu reflète les changements d’état. Les noms d’API restent à qualifier.

## Exemple métier : du ticket à la bonne personne

À relier au ticket de lecture du board, `docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md` (présent sur 80f119652b). Ce cas illustre le menu et n’ajoute aucun préalable au témoin de carte d’index.

Le ticket peut rendre une relation nommée et une référence d’objet : « assigné à », « créé par », « fil de discussion ». Une personne peut avoir plusieurs rôles ; une mention ne prouve pas qu’elle a écrit dans le fil. L’absence d’assignation est un résultat valide. Une identité non visible ne doit pas être révélée par le menu.

Montrer d’abord les quelques informations qui orientent l’action. Si le fil est long, proposer « Voir les participants » ; charger les personnes ayant effectivement écrit à la demande, par pages, et permettre de retrouver leurs interventions. Ne pas répéter tous les boutons de chaque personne dans le premier menu. Le menu d’une personne peut proposer « Préparer un message » avec le destinataire lié. Afficher l’identité du destinataire et la destination (fil du ticket ou message direct) avant envoi ; ouvrir le menu ou préparer le texte n’envoie rien. Appliquer les droits et règles de confirmation du canal.

Recette proposée : ticket créé par A, assigné à B, avec une intervention de C et une simple mention de D. Vérifier les rôles, la découverte ciblée de C depuis le fil, la pagination, la destination d’un brouillon pour B et zéro envoi à la consultation. Contrôler une réaffectation avant d’exécuter « écrire à la personne assignée » : demander de choisir à nouveau si la destinataire a changé.

## Entrées de menu : objet lié ou action directe

Rendre ce mécanisme disponible partout où le produit présente un objet identifiable (ticket, personne, fil, dépôt). Chaque type expose seulement les entrées pertinentes dans l’état courant. Une relation telle que « assigné à Nora » rend un handle de personne directement explorable avec showMenu. Une action directe rend un raccourci appelable en un geste, dont le descripteur annonce l’effet et le type de résultat.

Sur le ticket 42, « Ouvrir le fil » lit la première page et rend le handle du fil. « Voir les participants » est aussi une action directe de lecture : elle peut être offerte depuis le ticket, déjà liée à son fil, et rend une page de personnes avec leurs handles, sans devoir afficher le fil ni ouvrir un sous-menu. Sur le fil lui-même, la même opération reste disponible. Pas de second mécanisme pour ce raccourci.

« Clore le ticket » modifie son état. Offrir l’action d’après les transitions déclarées par le gabarit et les droits de l’acteur ; contrôler à l’exécution les conditions de clôture et rendre le nouvel état ou un refus précis. Aucun nom de colonne ne décide à lui seul de la clôture. Un raccourci ancien ne rouvre jamais un ticket déjà clos. Ouvrir le menu d’une personne n’envoie rien. La recette doit vérifier ces différences à partir du même menu de ticket.

## Naviguer pour enquêter, depuis l’agent ou le terminal

Permettre à une personne en CLI et à l’agent de parcourir les mêmes objets et menus sous leurs droits respectifs. Exemple : ticket 42 → fil → participants → Nora → interventions dans ce fil. « Retour » restaure la vue précédente avec ses filtres, sa page et sa sélection quand celle-ci existe encore. Réévaluer ses actions et leur autorisation. La pile est propre à la navigation de chaque acteur ; parcourir le fil en CLI ne déplace pas l’agent.

« Fermer le contexte » quitte l’exploration courante et vide sa pile ; l’enquête suivante démarre sans objet sélectionné. Ce geste ne clôt pas le ticket, ne retire pas les handles de recherche détenus, n’efface ni l’historique de conversation ni les faits, et n’annule aucune action déjà exécutée. Maintenir une distinction explicite avec « Clore le ticket ». La navigation de lecture ne déclenche ni envoi ni changement d’état. Les noms CLI et API sont illustratifs.

Témoin proposé : suivre ce parcours avec un agent scripté et une CLI humaine, revenir à la même page des participants, fermer un seul contexte, constater que le ticket reste ouvert et que l’autre navigation reste en place. Ne pas imposer cette extension à la qualification de la première carte.

## Durée des références et cache des menus

Donner à la référence opaque la portée naturelle de ce qu’elle désigne. Un contact, un ticket ou un fil ayant une identité de projet garde la même référence quels que soient le menu, la tâche ou le client qui l’affiche dans ce projet. Renommer Nora ou fermer l’exploration ne renouvelle pas sa référence. La détention d’une référence ne confère aucun droit ; contrôler visibilité à la lecture et autorité à l’action. Une suppression ne recycle pas l’identité.

Une action peut rester réutilisable si sa cible et son sens restent identiques. « Écrire à Nora dans ce fil » lie deux objets stables ; une ancienne proposition « écrire à la personne assignée au ticket 42 » ne doit pas envoyer à une nouvelle personne sans que l’acteur le voie. Vérifier la précondition ou demander un nouveau choix. Un curseur lié à une liste, une sélection ou une confirmation à usage unique peut expirer. Un changement de menu ne justifie pas à lui seul de renouveler toutes les références.

Séparer cache des données et cache du prompt. Garder stables les schémas des outils génériques. Retourner les menus sur demande avec ordre et références stables, sans les réinjecter à chaque tour. Pour un menu calculé, isoler projet, objet, paramètres et visibilité effective de l’acteur ; invalider quand données, gabarit ou droits changent. Toujours revalider au moment d’agir. Mesurer sur le même parcours les appels nécessaires, tokens transmis, latence et, si disponibles, tokens de préfixe réutilisés ; aucun gain de cache présumé.

Précision de Lucie sur le contrat hybride : Nora garde une référence de projet stable. L’opération globale textContact(nora) désigne toujours la même action envers cette personne, quel que soit l’écran ouvert. Elle peut être appelée directement, sans ouvrir de menu. Ses droits restent contrôlés à l’usage.

showMenu(nora) a la même signature dans l’annuaire et dans le ticket 42. Le navigateur de l’acteur fournit le contexte courant implicitement. L’agent n’a pas à fournir un paramètre de fil ni à retrouver son identifiant. Depuis l’annuaire, le menu peut proposer textContact(nora) ; depuis le fil du ticket 42, il peut aussi proposer « Voir ses interventions ici ». Changer de menu change les actions proposées sans redéfinir textContact. Sans contexte actif, le menu de base s’applique.

Recette : passer de l’annuaire au ticket 42, puis faire Retour. Rejouer exactement showMenu(nora) à chaque position, vérifier la variation des entrées contextuelles et la stabilité de la cible et de la sémantique de textContact(nora). Un CLI humain et un agent peuvent se trouver sur deux écrans différents. Un raccourci déjà émis pour le ticket 42 garde sa destination ou devient invalide. Un cache du menu complet doit tenir compte de la navigation effective et des droits ; la seule clé Nora ne suffit pas.

La [maquette interactive des références](../visions/maquettes/navigation-des-objets.html) explore les alias de projet `@nora` et `#42`, la fiche accessible par `info` et le menu selon le contexte. Les données et les actions sont simulées. Ouvrir le fichier dans un navigateur.

Le [contrat des objets et actions](../visions/maquettes/objets-et-actions.md) et la seconde maquette comparent IDE, terminal et agent sur la pause d’une seule surveillance. Conception et contrôles locaux uniquement.

Extension de conception aux applications générées dans [le contrat commun](../visions/maquettes/objets-et-actions.md#routes-navigables-dans-une-application-générée). Recette boutique depuis la seule entrée, avec parité du résultat, contrôle des droits et changement de route. Non jouée.
