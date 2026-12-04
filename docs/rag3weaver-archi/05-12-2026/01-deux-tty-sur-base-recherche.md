# Deux TTY simultanés sur la base Recherche — 5 décembre

## Base et témoin exacts

Source a19cb9195624d0ae0d9c2545efc76553ead9f073, reçue de codex/recherche-tty-concurrent-base-04dec et de son handoff privé préparation13. Autorisation C7 de l’unique passe après contrôle de choix de projet du rapport22. WT personnel PC neuf /home/lucied/git_workspaces/archi/05-12-2026-tty-concurrent-recherche, branche codex/archi-tty-concurrent-recherche-05dec, distante vérifiée avant lancement. Aucune modification du témoin ni du runtime.

ordinary_sessions.rs a exactement le SHA256 du témoin concurrent 9862 : d29544aaf95d510cd2662f9eee65214f33b2e6ee855e0ba137dc2d751de694b0. Sous-module codeparsers matérialisé et vérifié au gitlink 82df8c08f833fb6fe4a1362dfba7c7288bc7c27f ; WT propre. Aucun contrôle séquentiel ni champ project importé dans le témoin concurrent.

Un seul exercice sous poste cpu/32G/j8/confineur, source figée : construction TTY puis filtre natif exact ordinary_sessions_offer_the_declared_projects_before_implicit_assignment. TTY neuf de cette tête : SHA256 586991e8aa24fb6e36782022845b8e42a27febf24242c751203c4a5f50fe6bd9. Target Archi existant archi-witness-close-02dec-target ; aucune réattribution à Recherche. Les noms historiques build-tty-7b1f.log/evidence-7b1f.json dans la recette ne désignent PAS l’ancienne source : source effective a19cb.

## Premier rouge et diagnostic

Natif : 0/1/0, 6.71s ; validation-d33rbsab ROUGE/code101, restes=[], nettoye=true. Le témoin atteint l’assertion ordinary startup, avant tout juge de choix de projet. ordinary-a sort code0 et ouvre une tâche ; ordinary-b sort code1, sans tâche correspondante. Preuve sauvegardée avant assertion, stage two_ordinary_clients_finished.

Erreur du second TTY : « ouvrir un dossier : l’hôte n’a pas pu poser de quoi attacher des dépôts : la copie du gabarit livré vers …/config/atelier a échoué ». Brut natif immédiatement avant ouverture du premier atelier : `cp: impossible de créer le répertoire '/tmp/.tmpbmUt5y/config/atelier/templates': Le fichier existe`.

Lecture owning source : daemon_host.rs:1745–1760 cherche un atelier déjà ouvert ou son manifeste ; absent, appelle code_tree::poser_l_atelier. code_tree.rs:906–922 teste manifeste.is_file(), crée le dossier et lance cp -r du gabarit livré vers dossier/templates, sans publication intermédiaire ni sérialisation dans ce bloc. Le refus observé est la collision de création de cette destination privée partagée. Les deux requêtes simultanées convergent sur l’installation initiale de l’atelier ; ce nouveau rouge précède la création/résolution du dépôt que Recherche a corrigée. Il est distinct du précédent « code-multi-root existe déjà » : ne pas assimiler les deux erreurs ni déclarer le correctif Recherche invalidé ou qualifié en aval. Pas de suppression du manifeste, de préinstallation par le juge ou de rejeu pour contourner ce premier invariant.

Une seule tâche : ordinary-a, backend c3f151a927cd, parent 368b33447cd2, agent_key agent:ordinary-a-746eae. selected_project=null, resolved_project=[multi-root,multi-root,true]. Trois générations Callback locales, zéro fournisseur réel. Le client code0 termine sur trois pas sans élément réussi ; sa sortie réussie ne qualifie pas le travail demandé. Le contrôle privilégié de troisième tâche set_task_project n’a pas été atteint.

## Portée et reprise

Ouverture de DEUX tâches NON qualifiée. Choix de projet NON ATTEINT (les déclarations existent et les tours capturés n’en citent pas les IDs, mais ce juge n’a pas été exercé). Présence réciproque, découverte d’adresse et livraison de boîte NON ATTEINTES. Les preuves du séquentiel et du HTTP explicite précédents restent attachées à leurs propres pins, sans transfert à a19cb.

Arrêt au premier nouveau rouge, aucune deuxième passe, aucun correctif produit/client, aucun modèle réel, donnée Sairen, UI, F9, file ou déploiement. Première action utile : communiquer à Recherche/C7 cette signature de concurrence de poser_l_atelier pour attribution du correctif minimal, sans changer l’oracle. Aucun choix de projet ni politique de droits à introduire pour masquer l’échec d’ouverture.

Preuves PC à conserver : /home/lucied/.cache/rag3weaver-build/archi-tty-concurrent-recherche-20261205 ; source.json, run.sh/log, build-tty-7b1f.log, tty-7b1f.sha256, evidence-7b1f.json, summary.json, manifest.json. SHA256 manifeste 7ade861b2db0899d429db06aaca99575c10c2ea6538dc097fac50b4c775c9815 ; preuve 6b513dcf2223a827400ed2dd2ca52c23dd65d0a7c855e0f9b88253e378c89436. Aucun job de cet exercice encore actif ; worktree et sous-module conservés.
