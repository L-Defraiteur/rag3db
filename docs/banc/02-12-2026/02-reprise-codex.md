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
