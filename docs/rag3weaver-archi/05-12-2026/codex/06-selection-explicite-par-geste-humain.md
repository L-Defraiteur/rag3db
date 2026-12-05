# Sélection explicite du projet par geste humain — 5 décembre

## Capacité manquante et partage

Point de départ : ticket multi-dépôts et rouge PTY TTY9f0a4864e5, projets proposés puis réponse libre au clavier reçue sans affectation. Aucun setter appelé dans ce rouge : il ne qualifie pas un rejet du choix. TTY et ED consultés : pas de verrou sur projets/route, TTY conserve commandes.rs, tui.rs et preuve PTY. Surface structurée /project ID convenue avec TTY ; elle est DISTINCTE de l’interprétation d’une phrase libre. Aucun parseur automatique de prose, ni outil de choix offert au modèle.

Capacité bornée : exposer un geste humain typé visant une tâche déjà ouverte et un projet déjà déclaré vers resolve_project/set_task_project EXISTANTS. Le setter écrit déjà Tache.project dans le registre ; aucun modèle, lien ou journal de projet supplémentaire n’est créé. Route parallèle aux actions existantes de tâche, non nouvelle hiérarchie universelle. La règle de présentation reste context.project dans le gabarit livré/surchargeable ; le transport du geste et la preuve d’identité restent hôte.

Source qualifiée 80615a1f3ef15e4ddce9017fdc229457956f4c86, branche codex/archi-human-project-choice-05dec ; base3110240f4f (contexte déclaratif sur union bootstrap). Produit : ide.rs seulement, route dédiée20lignes et garde du champ historique6lignes. projects.rs, gabarits, TTY, catalogue, index et moteurs inchangés.

## Contrat utilisable par TTY

POST /ide/teammate/project, JSON {backend,task,project}. L’identifiant parent et la tâche doivent exister ; project est validé par resolve_project (ID ou nom déclaré), puis set_task_project fournit le reçu canonique. Succès HTTP200 : {ok:true,result:{project,project_name}}. Corps/choix invalide ou tâche absente : HTTP400/ok:false. Sans titre humain réel : HTTP403/ok:false AVANT lecture opérante du corps. Le titre vient du mécanisme existant : Cookie utilisateur ou X-Rag3weaver-User après touche ; Authorization hôte seul ou by.kind=human dans le corps ne suffisent pas.

La route ne poste aucune demande, ne crée aucune tâche, n’appelle aucun modèle et ne réveille pas la boucle. TTY peut utiliser post_typed existant après /project ID, afficher le reçu, puis envoyer une demande ordinaire de reprise séparée. Aucun nouveau client HTTP requis. Pas de nouvel accès fichier/outils ; l’appartenance n’est pas transformée en ACL. La primitive interne privilégiée set_task_project reste une opération de l’hôte, pas une capacité du modèle.

Un contournement réel par l’ancien champ project de POST /ide/teammate/mailbox a été vu rouge : un appel agent déguisé par le corps changeait B en A et lançait un tour. Même titre humain désormais exigé AVANT écriture/lancement si ce champ contient un choix. Les requêtes ordinaires sans project restent inchangées. Conséquence de compatibilité explicite : un lanceur qui utilisait project sans titre utilisateur est désormais refusé ; ce n’est plus un chemin de sélection autorisé au modèle. L’ordre historique setter/après-lancement du champ initial project n’est pas corrigé ici ; la nouvelle action sélectionne une tâche ouverte sans tour concurrent et le prochain tour relit son contexte.

## Preuve ciblée et contrôles de permission

Témoin prépublié fdf13aeb82 : première exécution0/1/0,1.84s, validation-_ifej9vf. Elle enregistre déjà404 route inconnue, mais le juge s’arrête trop tôt en cherchant du JSON non échappé dans une re-sérialisation des tours. Erreur de montage comprise et réparée seule : source0bf2b55c8d lit les vrais textes content. Rouge produit suivant0/1/0,1.73s, validation-avoo6645 : première tâche et candidats reçus, aucun choix, puis action humaine404. Preuves initiales conservées.

Route ajoutée69ce1751e8, même témoin vert1/0/0,1.83s, validation-f6z1zlao. Un contrôle supplémentaire justifié par un RISQUE DISTINCT de permission est ajouté673d7ee3e1 : tentative agent par le champ mailbox historique. Rouge0/1/0,0.90s, validation-nxmzi6g5 : HTTP200/ok:true, by.kind=agent, started=true et projet devenu A. Ce défaut est corrigé par la garde80615a1f3e ; pas de suite/matrice supplémentaire.

Même témoin final byte-identique à673d :1/0/0,0.90s, validation-o40el5nt VERT/code0/restes=[]/nettoye=true, sous poste cpu/32G/j8/confineur. Demande HTTP humaine initiale : deux projets dans le premier contexte, project=None. Geste de sélection B accepté, reçu canonique ; compteur local inchangé pendant sélection et refus. Appel agent avec faux by humain403, projet inconnu400, tâche absente400 sans création ; contournement mailbox403, B conservé. Reprise ordinaire séparée : vrai contexte selected=B. Nouvel hôte natif relit B ; registre identique octet pour octet après relecture. Le compteur passe de1 à3 seulement après la reprise ordinaire ; zéro fournisseur réel, aucune conclusion de dépense/essai métier. Aucun appel privilégié set_task_project du juge.

## Ce que le gabarit contrôle réellement

Présentation, proposition des candidats et consigne de ne pas choisir automatiquement : gabarit de tour context.project, toujours surchargeable. Faits root/candidates/selected : projection hôte depuis le registre et projects.json. Les entités, liens d’appartenance et règles métier de validation sont ENCORE le modèle existant projects.json/resolve_project/set_task_project ; ils ne sont pas devenus un gabarit métier instancié et portable. Le présent raccord est une compatibilité bornée avec ce modèle, pas la réalisation d’un modèle universel de projet ni une migration implicite. La cible multiproduit f375ce8498 reste à évaluer avec ses capacités déclarées ; pas de schéma/graphes parallèles inventés dans ce lot.

TTY garde la preuve de la commande structurée /project et de sa reprise. La phrase libre9f0a reste rouge pour son ancien contrat ; ne pas lui attribuer le vert HTTP. Présence des pairs, adresse de boîte et livraison restent indépendantes. Pas de modèle réel, UI, F9, Sairen, service, file ou déploiement.

## Reprendre / preuves PC

WT /home/lucied/git_workspaces/archi/05-12-2026-human-project-choice ; branche codex/archi-human-project-choice-05dec. Pin utilisable80615a1f3ef15e4ddce9017fdc229457956f4c86 transmis à TTY avec contrat ; pas de client concurrent chez Archi. Aucun choix de politique utilisateur supplémentaire requis pour cette action explicite ; élargir à la compréhension de phrase libre ou à un modèle projet par produit n’est pas fait.

Preuves privées /home/lucied/.cache/rag3weaver-build/archi-human-project-choice-20261205/{rouge,rouge-oracle-corrige,vert,rouge-contournement,vert-final}. Tous les premiers rouges conservés. Manifeste final4e2dd6516998b73d36c5edc454462167954686fa538ac9b14dce35f2dd322d91 ; preuve finale83b7de7c9cac5929577a9175e2fa786cb34a836cf9a9d390ab9e2dd685ea06f6. Manifeste contournementac730d9a0010d264835a7f79bb76ad7aff20af394143c5bc5ca3c081491f2573. Aucun job de ce lot restant, WT conservé. Ticket parent ouvert jusqu’aux maillons et intégrations réellement acquis.
