# Le témoin du parcours au repos de l'arbre rougit quand l'arbre bouge pendant sa mesure

- **État** : ouvert, le 29 novembre 2026
- **Famille** : outillage
- **Gravité** : basse : un témoin qui rougit parfois. Rien de faux dans le produit ; une passe rouge à tort fait perdre
  une passe complète (25 minutes) et retarde un dépôt.
- **Atteignable en service** : non (un témoin)
- **Touche rag3weaver** : oui (`src/watch/tests.rs`, `a_quiet_scan_of_the_engine_tree_costs_less_than_a_listing`)
- **Pour** : archi
- **Signalé par** : archi, deux passes complètes à luciepc, le 29 novembre 2026

## Ce qui s'est passé

`watch::tests::a_quiet_scan_of_the_engine_tree_costs_less_than_a_listing` parcourt l'arbre du worktree entier
(`../../src`, puis `../..`), puis exige que cinq tours au repos ne relisent pas la liste (`assert_eq!(s.lists(), 0)`).
Il a rendu `left: 5, right: 0` deux fois le 29 novembre :
- sur l'essai d'une première branche du lot `view-in-a-folder-without-views` (`passes-v1`) ;
- sur la passe complète de `view-in-a-folder-without-views-2`, tête e56e98f718 (`passes-3`), journal
  `~/.cache/rag3weaver-build/view-in-a-folder-without-views-lib.log` à luciepc.

La même tête l'avait passé à son essai, et la passe rejouée sans rien changer l'a passé aussi. Le lot ne touche ni la
montre ni l'arbre : cinq relectures disent que l'arbre a bougé pendant la mesure. Un autre témoin de la même lib, qui
écrit dans le worktree, le fait sans doute bouger, ou bien l'écrit un bâti voisin.

## À faire

- Relever, à la prochaine occurrence, quel chemin a changé (le témoin peut imprimer les changements vus par le tour qui
  relit, au lieu du seul compte).
- Mesurer sur un arbre que rien d'autre n'écrit : une copie figée du `src/` du moteur dans un dossier temporaire, ou le
  `src/` seul si c'est lui qui reste calme.
