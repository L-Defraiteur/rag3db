# Décision métier du juge de contenu — 5 décembre 2026

## Livré et qualifié

Source figée `ede453fed072e703a2f1baa88524d1c35800377d`, branche `codex/banc-content-decision-05dec`, base orchestration `f6c9460d7cee740ea6b61a008ad9ad37928935f3`. Nouveau témoin discriminant 1/0/0 (0,77 s), puis quatre contrôles existants 4/0/0 ; tous sous confinement VERT. Aucun modèle fournisseur, paiement, matrice ou dépôt en file. Pas de F9/global/intégration déduits.

Ticket porteur : `docs/orchestration/tickets/2026-12-05-les-contrats-des-outils-de-l-equipier-sont-en-rust.md`.

## Contrat et composition

L'éligibilité métier est dans `templates/teammate/graphs/content_judge.mmd`. Le graphe reçoit les faits observés par l'hôte : texte déjà présent, request présente, expects déclaré, longueurs des reports du pas en caractères Unicode. Le livré demande le juge uniquement sans texte, avec request sans expects et au moins un report, chacun strictement inférieur à300 caractères. Il conserve ainsi le comportement précédent, sans déplacer l'extraction/identité des événements.

La question jusque-là portée par CONTENT_QUESTION et le format Rust est dans `templates/teammate/prompts/content_judge.md`, avec variables request/reports. Le loader existant `user_prompt` et `prompts::fill` sont réutilisés. Même convention personnelle `<config>/templates/teammate/{graphs,prompts}` et relecture à chaque décision, pas au seul démarrage.

Aucun graphe équivalent de contenu trouvé dans les gabarits relus. Composition sur GraphTool, RhaiNode, le registre existant step_graphs et execute_definition ; aucun deuxième moteur. Le module `content_judge.rs` charge/lie/exécute la déclaration. Graphe volontairement pur : seuls RhaiNode/ValueNode permis, aucun service de modèle, d'outil, de stockage ou de réseau donné. Le graphe ne peut pas choisir le modèle ni lancer lui-même la génération. Une déclaration présente invalide, illisible ou sans verdict ask/skip retourne Failed avant sélection du client ; elle ne se remplace pas silencieusement par le livré. Une absence de fichier conserve le livré. Le chargement du prompt garde sa convention existante (absence/vide/illisible : texte livré).

Le modèle de tâche, llm_du_chat, les droits et la facturation existants, les options512tokens/température0/raisonnementMinimal, l'inscription content-judge au run, le parsing du premier mot et le traitement Failed restent dans judge_the_content. Le traitement existant de l'incertitude dit « à vérifier » ; aucune nouvelle garantie de blocage global ou d'annulation n'est inventée. Une politique demandant un jugement sans request exploitable échoue explicitement.

## Preuves ciblées

Témoin `daemon_host::teammate_tests::content_decision_template::content_policy_and_question_are_read_again_without_rebuilding` :
- défaut livré : question et éligibilité précédentes ; texte déjà répondu, expects déclaré et report de300 caractères Unicode évitent l'appel ;
- édition du prompt personnel dans le même hôte : texte CUSTOM-CONTENT et données réellement reçus par CallbackLlm ;
- édition du graphe personnel vers skip dans le même hôte/binaire : aucun appel de plus ;
- déclaration invalide ensuite : Failed, toujours deux générations au total.

Les options effectives et l'absence d'outils du juge sont affirmées à chaque génération du double. Le reçu observé conserve les deux questions réelles. Ceci prouve le raccord direct du vrai juge avec double local, pas un nouveau parcours navigateur.

Rouge causal `4332b39b88` : 0/1/0,0,69s, validation-_xx_3jsc, question personnelle ignorée. Premier raccord d5e2f67da0 : la question passe, puis rouge de préparation du graphe de test. Diagnostic06b892414b (0/1/0,0,65s, validation-vspegz55) : fiche sans directive description. Correction ede453fed0 limitée au témoin et à sa preuve ; aucun parseur ni règle assouplis. Rouge initial et deux traces intermédiaires préservés.

Final : 1/0/0,0,77s, validation-nh5bwugv. Régressions sur ce même binaire : a_report_judged_an_action_lets_the_task_end (0,94s), the_verdict_is_the_judge_s_first_word (0,96s), the_judge_thinks_little_and_counts_in_the_run_s_usage (0,87s), a_judge_that_fails_says_the_end_is_to_be_checked (0,96s). Chaque test1/0/0 et confinement VERT. Jeu de compilation native/code/daemon/openai-llm/navigateur/token-count ; pas de fournisseur ni navigateur lancé pour ces tests.

## Preuves PC et reprise

Dossiers sous `/home/lucied/.cache/rag3weaver-build/` : `banc-content-decision-{red,green,diagnostic,final}-20261205`. Le nom prospectif green désigne la première passe restée rouge, pas un verdict. Logs/source/binaires référencés/confinements et observed.json final conservés ; index agrégé `banc-content-decision-proofs-20261205/proof-sha256.txt`.

WT `/home/lucied/git_workspaces/banc/05-12-2026-content-decision`, branche ci-dessus, target Banc existant inchangé de chemin. Poste CPU/MemoryMax32G, cargo-j4, lib magasin épinglée. Aucun fichier du principal ni travail d'autrui publié. Blocs tool_defs (orchestration), contexte projet (Archi) et système (ED) laissés intacts ; points communs de composition seulement : deux déclarations de modules et ce bloc local de teammate.rs. Aucune commande active après les cinq témoins. Ticket demeure ouvert pour la migration coordonnée et la qualification de la composition globale ; ce pin ne dépose rien dans la file.

## Passation à Claude — arrêt du samedi 5 décembre, reprise à 11 h

Arrêt explicite demandé par Lucie : aucun nouveau travail, test, relance ni file. Dernière tête de livraison avant cette note : `4d2596715cda38b945c75fb81f8b56622cf44966`, distante vérifiée identique ; code qualifié ede453fed0. Worktree propre avant ajout de cette seule note. Pas de WIP privé dans ce worktree, aucune commande liée au lot et aucune unité banc-content-decision chargée lors du contrôle d'arrêt ; aucun verrou de poste conservé par le lot. Branches et preuves laissées intactes sur luciepc.

Depuis la passation du4décembre/rapport34 : réception XLSX et indice dans le vrai parcours HD (rapport35), puis titre utilisateur et clôture en un pas effectivement observés (rapport36). Le film14 reste historiquement ROUGE pour l'assertion du nom technique step_done dans le DOM ; aucun succès natif réécrit. Rapport37 : correction du seul oracle de conclusion, huit contrôles Python hors ligne rc0, Rust non recompilé/non rejoué. Tête distante vérifiée propre `4484787e1c566fee73bf40e94b846eb597733e0f`, branche `codex/banc-arrival-reader-hd-04dec`, WT `/home/lucied/git_workspaces/banc/04-12-2026-arrival-reader-hd`. Rapports35–37 dans son `docs/banc/04-12-2026/`. Films13/14 conservés dans le dossier démos ignoré du principal PC ; pas de copie vers tablette.

Travail du5 : décision métier du juge de contenu migrée dans les gabarits, nouveau contrôle de variation dans le même hôte/binaire et quatre régressions ciblées verts, détaillés ci-dessus. Rouge causal et refus de préparation conservés ; aucune passe globale/F9/intégration, aucun paiement. Blocs tool_defs/orchestration, projet/Archi et système/ED non importés et non qualifiés ensemble.

Première action utile après reprise explicite : relire ce rapport et le ticket orchestration, relever les pins des trois autres porteurs auprès de la coordination avant de composer ; préserver le bloc judge_the_content et le nouveau module content_judge sans prêter les cinq verts à l'union. Aucune matrice ou mise en file déduite. Pour le lot XLSX, le vérificateur hors ligne est terminé ; ne pas relancer son métier pour refaire la même preuve.

Preuves à conserver : les quatre répertoires `banc-content-decision-*-20261205` et leur index `banc-content-decision-proofs-20261205/proof-sha256.txt` (77 fichiers, SHA aedb5febcbacc3c6fe98829ccada3ef3d019e114b5fb5ed43505709c2afa4c11), ainsi que `banc-arrival-reader-{hd,terminal-red,terminal-green,conclusion-offline}-20261204`. Les deux tentatives DeepSeek historiques demeurent intactes et aucune troisième n'est autorisée par cette passation.
