# Deux agents : premier maillon mémoire —4décembre

## Résultat borné

Source49968245e86a1631ed6fc657d602f9cb759843c5, témoin publié avant essai
8e96ead0fb sur cx-memoire-deux-agents-diagnostic-04dec-r1. Une seule exécution
Python du double : sortie1, assertion get_fiche absent ; arrêt immédiat.
Pas de Cargo, fournisseur, indexation, TTY réel ou hôte installé lancé ; aucun
contenu professionnel, profil personnel ou mémoire réelle lu. Le projet jetable
et les états A/B/C sont des doubles, pas trois sessions natives. On n'a donc
pas atteint l'oracle complet demandé ; ce résultat identifie une condition
nécessaire manquante dans le gabarit standard, pas toutes les capacités d'un
manifeste utilisateur, des imports dynamiques ou du binaire installé.

Preuve PC : /home/lucied/.cache/rag3weaver-build/cx-memoire-deux-agents-04dec-r1/
(premier-rouge.log, rc.txt, source.txt). SHA256 du journal :
e9c9b5990fc23e4cc6a970c9cd34396d88c545ca8ea2531e11581bcb6db1316f.
L'association explicite A/B=p et C=q est relue depuis disque par le double.
La fiche sourcée est SEEDÉE par le harnais : aucun put_fiche de A n'est prouvé.
B est rouvert dans le double ; son catalogue extrait du vrai backend.json
code contient17outils, pas get_fiche, imports[]. Le gabarit memory contient
get_fiche. Aucun accès au contenu seedé après ce refus. Pas de preuve de
lecture mémoire, livraison mailbox ou isolation du tiers C.

## Chemins existants et frontière de responsabilité

- projects.rs : projects.json est une déclaration de projets/dépôts/backends ; set_task_project résout un projet connu et persiste l'association. Ce n'est pas une résolution automatique du cwd ni une autorisation de lecture mémoire.
- teammate_tools.rs, run_teammate_turn : OutilsDuChat reçoit imported_tools ; le repli hors ligne fournit des outils fichiers. Un inventaire de manifeste n'est pas la capture runtime de cette liste finale.
- chat/tests/imported_tools.rs contient an_imported_memory_tool_reaches_the_memory_the_manifest_names : preuve source existante du raccord déclaré get_fiche/recall_fiches, NON REJOUÉE ici. Réutiliser ce raccord ; ne pas inventer une autre base mémoire.
- teammate.rs, tool_defs : send_to_session est ajouté si step.pair.is_some(). Sa destination est le registre de sessions (nom/adresse uds), pas une liste de membres autorisés du projet. post_to_teammate et mailbox_frontier sont les mécanismes distincts de dépôt/réception et livraison au modèle.

Signaler un pair signifie rendre son identité/disponibilité visible dans un
projet autorisé. Ce n'est ni envoyer un message, ni lire sa boîte, ni lui
accorder l'accès à une fiche. Un message doit porter destination/identité et
projet résolus, puis produire un accusé de dépôt et une réception observable
à la frontière du modèle. La preuve de livraison ne prouve pas persistance
de la connaissance. Aucun envoi réel effectué dans cette étude.

## Contrat avant diff partagé

TTY/orchestration : résoudre ou faire choisir le projet depuis la racine
canonique, conserver l'association par session et refuser l'ambiguïté ; montrer
les pairs visibles dans ce projet, sans diffusion machine entière. Fournir
le manifeste préparé et les outils runtime réellement proposés à chaque session.

Mémoire/architecture : lier explicitement un backend memory autorisé au projet
et importer les outils de lecture/écriture nécessaires dans A/B. Un backend
listé dans projects.json ne vaut pas import ni ACL. L'attribution agent reste
conservée ; le partage projet doit être explicite. Le ticket ancien prévoit
un rappel privé du même agent : il ne suffit pas pour autoriser B à lire A.
Ne pas remplacer ce refus par un appel direct hôte privilégié.

Oracle suivant après accord sur ces dépendances : A écrit une vraie fiche et
ses sources (cible, révision, chemin/plage), B rouvert lit via ses propres outils
et vérifie la source selon ses droits ; C ne découvre ni pair, ni message, ni
fiche sans partage explicite. Révocation/refus de source doivent être visibles.
Présence, livraison de message et persistance/lecture sont trois verdicts
séparés. Le premier rouge actuel reste rouge : aucune correction produit ni
relance exécutée. Ticket mémoire existant reste ouvert ; reprise de M1 inchangée.
