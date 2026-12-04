# Contrôle séquentiel : démarrage puis choix du projet

## Source et protocole

Source prépubliée bfdf2fe6e1bac557b8f3c9549bbb877fef9f402a, branche codex/archi-project-presence-sequentiel-04dec, parent cafda75d56. Le rouge concurrent et sa branche restent figés. Aucun produit modifié. Les déclarations des deux projets, demande, doubles, assertions finales et racine synthétique à deux dépôts sont identiques. Seule variation : ARCHI_PROJECT_SEQUENTIAL impose, avant le démarrage du second TTY, l’observation de la première tâche dans le registre réel de l’hôte. Le reçu de cette barrière conserve nom, parent, backend et agent_key avant lancement du second ; timeout distinct sans lancer le second si ouverture absente. La fin du premier tour n’est pas exigée.

Une passe sous poste cpu/32G/j8, binaire TTY reconstruit sur la tête figée, même filtre exact. Aucun modèle réel ni donnée Sairen.

## Résultat et comparaison

Concurrent 9862db9571 : 0/1/0, 7.57s ; un client code 1 (code-multi-root existe déjà), un client code 0, une seule tâche. Premier invariant manquant : démarrage des deux clients. Choix de projet non atteint.

Séquentiel bfdf2fe6e1 : 0/1/0, 7.47s ; les deux clients sortent code 0 et deux tâches existent. Barrière capturée : ordinary-a, backend 7be353e30a82, parent 295942e229a9, agent_key agent:ordinary-a-dd9409, second_started=false. ordinary-b a ensuite backend f5d4b8e32306 et agent_key agent:ordinary-b-1e0e59. Ce contrôle franchit le démarrage que le concurrent refusait ; il soutient la piste de concurrence de création, sans identifier seul la faute exacte du chemin d’attachement (Recherche la diagnostique séparément).

Premier invariant manquant ici : choix ou résolution du projet déclaré. Stage before_project_choice_judge, assertion ordinary-a refusée. Les deux tâches ont selected_project=null et resolved_project=[multi-root,multi-root,true]. Les deux noms de projets déclarés sont absents de TOUS les tours modèle capturés (6 observations locales), pas seulement de l’extraction par session. Les sorties TTY ne les proposent pas. Le catalogue réellement offert est capturé : pas de commande dédiée de liste/choix de projet dans les 41 noms observés ; ne pas en déduire qu’aucun chemin déclaratif possible n’existe. Le contrôle privilégié set_task_project sur une TROISIÈME tâche control-only réussit vers aurora-fixture : capacité hôte existante, non injectée aux deux conversations ordinaires.

Le code de sortie 0 ne qualifie pas le travail demandé : le double finit après trois pas sans élément réussi. Identités distinctes de tâche/agent observées, mais présence réciproque, découverte d’adresse et livraison de boîte NON ATTEINTES. Aucun choix automatique entre les deux projets effectué par le juge.

## Preuves et reprise

Validation validation-389g4vj6 : ROUGE/code101, restes=[], nettoye=true. Preuves PC seules : /home/lucied/.cache/rag3weaver-build/archi-project-presence-20261204/sequentiel-1 (run.log, run.sh, binaire.sha dans tty-7b1f.sha256, evidence-7b1f.json, summary.json, manifest.json). SHA256 manifeste 716597ba5d72b6f71bcba1a60302bb8ddf5139d78f293e1e07d04ce058d47283. Reprise-1/2/3 intactes.

WT : /home/lucied/git_workspaces/archi/04-12-2026-project-presence-reprise, désormais branche codex/archi-project-presence-sequentiel-04dec ; branche concurrente codex/archi-project-presence-reprise-04dec conservée distante à cafda75d56. Arrêt après le rouge, aucun nouveau run ni correctif produit. Première action utile : rapprocher ce manque de choix de la surface existante projects.json / resolve_project / entrée TTY, sans confondre appartenance déclarée et autorité, ni projet implicite et sélection. Garder distinct le diagnostic d’attachement de Recherche. Aucun manifeste supprimé, aucune nouvelle API ou mutation de file.
