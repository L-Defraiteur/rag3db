# Reprise du banc — 2 décembre 2026

Lecture de la passation orchestration03 sur origin/master et du rapport banc01, sections Reprendre/Tickets, confirmée. Premier travail : [qualifier le chemin idéal du premier équipier](../tickets/2026-12-02-qualifier-le-chemin-ideal-du-premier-equipier.md).

Worktree docs dédié : ~/git_workspaces/banc/02-12-2026-reprise, branche banc/02-12-2026-reprise, base5985fe9e577cdfab56912eeca3bb048629c84c37. Aucun changement de l'arbre principal ni des lots en file. Relevé queue/log/landed à luciepc : template-donnees et film-2 atterris, les trois autres dépendances restent en file ; pousseur non pausé. Rouge de la sonde précédente diagnostiqué avant rejeu : unknown argument path ; correctif path_prefix déjà poussé sur ae129bb52bb25d625f922feb4ac73597b770ed13.

Validation ciblée de cette sonde autorisée par la reprise, à distinguer du futur dépôt sans parents. Aucun ancien coupon du17nov réutilisé. Poste cpu/32G, target banc existant, worktree de validation dédié et journaux neufs ; pas de modèle réel, de service ou de donnée de Lucie à toucher.

Le lanceur historique masque le rc Cargo en finissant par echo FIN et contient un checkout forcé sans garde dirty : [défaut conservé en ticket](../tickets/2026-12-02-le-lanceur-du-temoin-equipe-perd-le-code-de-la-passe.md). Il n'est pas réutilisé. Rejeu ae129 dans le worktree PC neuf 02-12-2026-equipe-reprise-sonde, target session existant, preuves ~/.cache/rag3weaver-build/banc-reprise-20261202-ae129bb52b ; systemd scope banc-equipe-reprise-20261202, poste cpu puis timeout1200/validation1000s. Au dernier relevé le poste attendait sa place : aucun test encore joué, aucun vert acquis.
