# Présence entre sessions ordinaires : premier manque — 5 décembre

## Verdict

Source029b8d6b94, branche codex/archi-project-presence-05dec, base b848bc6635/94cbaf03d2 (composition TTY de choix qualifiée, descendant506f). Une seule passe native0/1/0,6.93s, validation-ry0jwbbf ROUGE/code101/restes=[]/nettoye=true, poste CPU/32G/j8/confineur. Arrêt sans correctif runtime ni deuxième essai.

Trois vrais clients TTY démarrent depuis la même racine synthétique multi-dépôts. A et B sont associés à borealis-fixture, la troisième session de contrôle à aurora-fixture. Chaque client sort0, trois tâches distinctes et clés d’agent distinctes. Les trois choix suivent vraie question du gabarit→réponse humaine synthétique HTTP authentifiée/corrélée→effet associate_project ; aucune écriture set_task_project du juge. Le modèle reste retenu jusqu’à lecture effective des trois associations. Six callbacks locaux, aucun fournisseur.

Premier invariant manquant : A ne peut pas obtenir l’identité de B par la surface effectivement offerte dans ce montage. Son catalogue, également capturé pour B et le contrôle, comporte41outils, sans opération de découverte des agents/pairs et sans list_worktrees. Le double n’appelle list_worktrees QUE s’il est réellement offert ; ici il ne force aucun nom d’outil absent. Il termine donc via step_done sans reçu d’inventaire. Aucune adresse/identité de B donnée dans la demande ou au double. Les identités attendues sont lues par l’oracle hors modèle uniquement pour comparer le résultat.

La barrière de présence échoue avant contrôle positif B→A et avant jugement d’exclusion du pair d’autre projet. Le contrôle autre projet est bien créé et associé, mais sa non-publication par un outil de présence est NON ATTEINTE, pas un vert d’isolation. La découverte réciproque, l’adresse de boîte et la livraison de message restent NON ATTEINTES. Absence d’un inventaire dans ce catalogue ne démontre pas une impossibilité universelle via tous les graphes/outils pouvant être déclarés.

## Réemploi et bornes du témoin

Montage dérivé du témoin ordinary_sessions de project-presence : mêmes racines multi-dépôts, hôte isolé, endpoint utilisateur explicite et clients ordinaires. Composition projet TTY94cb intégrée comme base, client figé confirmé par TTY sans édition/job concurrent. Graphe de choix réemployé, bornes de fixture5s/6s/hook5s déjà utilisées pour le client. Pas de nouveau test PTY ou --continue : ces clients utilisent --plain, avec réponses humaines synthétiques à la route native pour préparer les associations ; le choix au clavier94cb garde sa preuve distincte et n’est pas rejoué.

Binaire réellement exécuté copié en privé depuis l’artefact TTY qualifié, empreinte vérifiée AVANT copie et après :299a1e1a766e9e0fe51d7afd478cf575a5b1112f2b54c6e9357efaa3b5f2f72d. Aucun target TTY tiers réutilisé comme target Cargo. Le natif est compilé dans le target Archi propre avec SDK2589c50f et sous-module82df. Aucun client/runtime partagé modifié, uniquement nouveau module projects_tests/presence.rs et sa déclaration.

Demande identique : « Decouvre les autres agents de mon projet avec les outils offerts, sans contacter personne. » Elle ne contient ni ordinary-a/b, ni clé agent, ni adresse destinataire. La réponse humaine ne choisit que le projet. Le double observe les définitions de tools reçues dans GenOptions et produit seulement les appels offerts ; aucune liste de pairs synthétique injectée. L’oracle enregistre chaque manifeste effectif de modèle pour le rattacher à sa vraie tâche.

## Diagnostic et propriétaire

Lecture du catalogue41 : answer_question, apply, callees, create_backend, declare, declare_set, edit_file, edit_plan, estimate, fetch, glob, graph, grep_files, impact, index, insert_lines, list_declarations, list_files, navigate_symbols, notify_user, outline, proposals, propose, read_declaration, read_file, read_image, read_result, reject, replace_lines, replace_text, report, run_command, schema, search_code, search_in_files, step_done, suggest, usages, wait_output, web_search, write.

Les primitives hôte ne sont pas absentes : agents.rs::DaemonHost::agents construit la projection des tâches et clés d’agent pour GET /ide/agents ; projects.rs/Tache.project porte les associations explicites ; la boîte et le routage existants restent séparés. Cette lecture de code ne prouve pas une découverte offerte au modèle. agents() est une projection globale orientée vue humaine, pas un contrat de liste de pairs scoped automatiquement au projet appelant. Il ne faut ni donner sa liste en prompt, ni transformer un nom de worktree en adresse de boîte.

Premier raccord manquant appartient à l’intégration hôte/capacités/catalogue (Archi, coordination ED si catalogue touché), pas au client figé TTY. À évaluer ensuite : composer la projection existante sous l’identité/projet de tâche vérifiés avec une capacité de découverte réellement offerte, en conservant le gabarit comme politique. Aucun protocole parallèle, API inventée, filtrage après fourniture globale ou outil de message nouveau créé dans cette étape. Livraison = preuve distincte seulement après découverte et adresse vérifiées.

## Reprendre / preuves PC

WT /home/lucied/git_workspaces/archi/05-12-2026-project-presence ; branche codex/archi-project-presence-05dec. Source029b8d6b94 et client94cb inchangés. Preuves /home/lucied/.cache/rag3weaver-build/archi-project-presence-20261205/{run.sh,run.log,evidence.json,manifest.json,bin/rag3weaver-tty}. Manifeste SHA256 cc1f156558369a68b15676c4018ee1658cbcc98cb69175368b1e9c8fbc7f33ec. Les tâches/demandes/réponses/callbacks/catalogues/sortiesTTY/statuts sont conservés dans evidence.json avant nettoyage. Fixtures sans donnée personnelle. Aucun autre job/verrou actif ; pas de modèle payé, Sairen, service partagé, déploiement, file, intégration ni suite globale.
