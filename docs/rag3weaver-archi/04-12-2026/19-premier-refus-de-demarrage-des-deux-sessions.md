# Deux sessions ordinaires : premier refus de démarrage

## Exercice unique du 4 décembre

Source prépubliée et distante vérifiée : 9862db9571b5ebba80e7b2ba1fffb1b9886bb890, branche codex/archi-project-presence-reprise-04dec. Les deux E0277 du harnais sont corrigés ensemble : capture explicite des champs name/description/parameters de ToolDef sans Serialize global ; concaténation via &str. Toutes les lignes d’assertion sont identiques. Aucun changement produit.

Reprise-3 unique sous poste cpu, 32G, j8, confineur ; même filtre exact, même binaire TTY reconstruit sur la tête figée, nouveaux journaux. Compilation réussie. Verdict natif : 0/1/0, 7.57s ; validation-lgn8wxax ROUGE.

## Premier invariant effectivement observé

Deux vrais clients TTY démarrent simultanément sur la même racine synthétique multi-dépôts. ordinary-a sort code 1 : « l’hôte n’ouvre pas …/multi-root : code-multi-root existe déjà (…) : code-tree remove code-multi-root d’abord ». ordinary-b sort code 0, ouvre une tâche et termine après trois pas sans élément réussi. Trois générations Callback locales sont observées, aucun fournisseur réel.

La preuve est persistée AVANT l’assertion de démarrage, stage two_ordinary_clients_finished. Une seule tâche ordinaire existe : ordinary-b, agent_key agent:ordinary-b-1c6e4b, selected_project=null, resolved_project=[multi-root,multi-root,true]. L’assertion qui exige la réussite des deux clients refuse : c’est le premier invariant manquant, avant le contrôle privilégié set_task_project et avant le juge de choix des projets.

La signature est compatible avec une concurrence de création du manifeste partagé. La cause exacte et l’atomicité du chemin résolution/création ne sont pas encore établies par un contrôle distinct. Aucun remove ni modification runtime effectués. Le code de sortie 0 du second client ne signifie pas que le travail demandé a réussi : sa conclusion est un arrêt pour absence de progrès. Choix de projet, identité des deux pairs, adresse de boîte et livraison restent NON ATTEINTS ; aucune conclusion de capacité absente tirée de ce démarrage partiel.

## Reprendre

Arrêt au premier nouveau rouge, sans rejeu ni correctif produit. Première action utile : diagnostic en lecture de la résolution/ouverture simultanée de cette racine, en coordination avec le propriétaire des chemins d’attachement. Ne pas supprimer le manifeste pour faire passer le test.

WT PC : /home/lucied/git_workspaces/archi/04-12-2026-project-presence-reprise. Preuves à conserver : /home/lucied/.cache/rag3weaver-build/archi-project-presence-20261204/reprise-3 ; evidence-7b1f.json contient observations réelles du catalogue et sorties des clients ; summary.json est une extraction sans réinterprétation. Manifeste SHA256 : 88216b153b6650267a05f47193ebd13db4442d7b343f8558e4057e49d8a41dd2. Reprise-1/2 et refus offline initial intacts. Aucun accès Sairen, UI, modèle réel, nouvelle API, file ou déploiement.
