# Reprise du banc — 2 décembre 2026

Lecture de la passation orchestration03 sur origin/master et du rapport banc01, sections Reprendre/Tickets, confirmée. Premier travail : [qualifier le chemin idéal du premier équipier](../tickets/2026-12-02-qualifier-le-chemin-ideal-du-premier-equipier.md).

Worktree docs dédié : ~/git_workspaces/banc/02-12-2026-reprise, branche banc/02-12-2026-reprise, base5985fe9e577cdfab56912eeca3bb048629c84c37. Aucun changement de l'arbre principal ni des lots en file. Relevé queue/log/landed à luciepc : template-donnees et film-2 atterris, les trois autres dépendances restent en file ; pousseur non pausé. Rouge de la sonde précédente diagnostiqué avant rejeu : unknown argument path ; correctif path_prefix déjà poussé sur ae129bb52bb25d625f922feb4ac73597b770ed13.

Validation ciblée de cette sonde autorisée par la reprise, à distinguer du futur dépôt sans parents. Aucun ancien coupon du17nov réutilisé. Poste cpu/32G, target banc existant, worktree de validation dédié et journaux neufs ; pas de modèle réel, de service ou de donnée de Lucie à toucher.

Le lanceur historique masque le rc Cargo en finissant par echo FIN et contient un checkout forcé sans garde dirty : [défaut conservé en ticket](../tickets/2026-12-02-le-lanceur-du-temoin-equipe-perd-le-code-de-la-passe.md). Il n'est pas réutilisé. Rejeu ae129 dans le worktree PC neuf 02-12-2026-equipe-reprise-sonde, target session existant, preuves ~/.cache/rag3weaver-build/banc-reprise-20261202-ae129bb52b ; systemd scope banc-equipe-reprise-20261202, poste cpu puis timeout1200/validation1000s. Au dernier relevé le poste attendait sa place : aucun test encore joué, aucun vert acquis.

Rejeu acquis : sondeae129,1témoin réellement joué,1FAIL/0ignored/3440filtered en1.98s. Nouveau rouge causal list_files : path_prefix valide mais profondeur1 ne rend que pieces/ ; le chemin doit demander explicitement tous les fichiers du préfixe de dossierpieces/. Le contrat d'outil l'annonce, donc verdict(c) sur le chemin, pas modification du produit. Le superviseur a rendu ROUGE et rcappelant1, ses preuves et la première cause sont conservées. Correction préparée sur branche neuve banc/02-12-2026-equipe-sonde-depth, sans toucher les branches historiques ni les parents en file.

## Comptage des jetons des journaux

Pendant l'attente de CPU, [le comptage des jetons réels a été corrigé](../tickets/2026-12-02-l-aligneur-ignore-les-jetons-du-journal-reel.md) : le contrat Event::LlmCall est prompt_tokens/completion_tokens, pas input/output. Vrai rouge CLI sur878b91083d, puis deuxverts sur91203956ee ; compatibilitéusage/input/output maintenue. Archives red.log/green.log/manifest.json identiques deuxpostes, manifestSHAda89cba4862ea196f91c9e509fdb9c0031c125b8f2e425961fee31b698a71c5f. Pas d'appel modèle.

Correctif de découverte du chemin : e961863b835df957ee5d0800661544ae85a2bfd7 sur branche neuve banc/02-12-2026-equipe-sonde-depth ; seul le premier args du JSON passe à path_prefix=pieces/ et depth=all, oracle/assertions inchangés. Le rejeu natif est figé sur ceSHA (sans les deuxcommitsPython ultérieurs) et ses preuves auront pour racine PC ~/.cache/rag3weaver-build/banc-reprise-20261202-e961863b83. Aucun résultat avant retour réel.

Premier lot documentaire atterri, et pas seulement déposé : PR1164 MERGED, commit954a02f82cda51df6e4a25867854f0c1d8a28c24 vérifié ancêtre deorigin/master ; son log/landed sont concordants. FilmPR1160 MERGED/5985fe9e57 également confirmé. Les trois autres dépendances restent enfile au relevé ; aucun ménage de leurs ressources.

## Résultat courant — sonde corrigée verte

Le rejeu exact e961863b835df957ee5d0800661544ae85a2bfd7 a terminé :1test réellement joué/1PASS/0FAIL/0ignored/3440filtered,7.27s,features rag3db-native,code,daemon. Retour appelant0, superviseurVERT0/erreurnull/restes[]/nettoyétrue, scopevalidation-ef61peg9 ; aucun processus de validation Banc encore actif. Le verdict rouge précédent ae129 est conservé séparément, nettoyé sans reste également. Pas de test sauté ni code masqué par le lanceur historique.

Grille12appels de fauxmodèle et12outils : list_files1/read_file1/create_backend1/describe_document1/document_range1/run_graph6/step_done1. Les16relevés reliés, cinq vraies réponses et exclusion des pièges sont les assertions du témoin, inchangées. Estimations parcaractères :205926jetonsentrée/10457sortie ; aucun usage facturé/provider ni coût DeepSeek mesuré. Les avertissements d'indexation sansfeaturetoken-count de ce jeu restreint ne sont pas une qualification de l'indexeur ou de la recherche dense.

[Manifeste des preuves](03-preuves-reprise-temoin-1.md) : les quatre fichiers du rouge et les cinq du vert (commande/journal/rc/verdict, plus grilleverte) ont été copiés exclusivement sur tablette et leurSHA correspond aux fichiersPC. Racines sur les deux postes : ~/.cache/rag3weaver-build/banc-reprise-20261202-{ae129bb52b,e961863b83}. Lescapabilités autorite.json ne sont pas copiées ; les fichiers de verdict publics le sont.

### Blocage suivant et reprise

Dernier relevé queue/landed : ed-create-backend-files ce9940370ef4348a37d816e4ab8a678627bbfb00, created-backend-param c519284dccd221554d74df6d488d233b2d961daa, declare-schema be6cc9aace54884d16a6fa60ff867ae8f23e913a restent enfile, aucun de ces trois danslanded. Le vert précédent porte sur la SONDE qui les intègre, pas surmaster. Aucun redépôt ni mutation de leursworktrees/targets.

Après atterrissage vérifié (PRfusionnée etcommitancêtre deorigin/master), préparer unnouveauworktree/branche depuismaster, cherry-pick les8commits témoins de banc/02-12-2026-equipe-temoin-1 (da5343e9^..b5ebd1df, premier commit inclus), puis e961863b835df957ee5d0800661544ae85a2bfd7,878b91083df22451d5d62c207eeb9c2f3ea77bfa,91203956eee3e4873c2b0d08e89bab4fad437da8. Lire les éventuels conflits sans prendre les parents de la sonde ; garder le seultarget session du banc. Rejouer le témoin et les deux testsPython, puis les suites exigées/check_features sur la tête à déposer au pousseur. Aucune passe complète d'auteur redondante : le pousseur la joue. La passe réelle DeepSeek filmée reste après le dépôt du témoin1 et la vérification du plafond10$/jour autorisé ; aucun modèle réel contacté dans cette reprise.

Branchespropres/poussées : banc/02-12-2026-equipe-sonde-depth à91203956eee3e4873c2b0d08e89bab4fad437da8 (preuve native sur son ancêtre e961, Python sur912), et banc/02-12-2026-reprise pour rapport/tickets. Les anciensworktrees, archives et ressources du porteur sont conservés ; pas de ménage. Les gestes de coffre, licences et autres décisions réservées àLucie restent enattente.
