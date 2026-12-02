# Une arête MENTIONS perdue après une édition, sous charge

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : un graphe de code qui perd une arête après une édition donne des usages incomplets ; rare, non
  reproduit à volonté.
- **Atteignable en service** : peut-être (l'indexation incrémentale d'un fichier édité, avec la montre active).
- **Touche rag3weaver** : oui (l'indexation incrémentale, `code_sync`, `ReindexFileNode`).
- **Pour** : codeparsers
- **Signalé par** : la passe du pousseur `ed-progress-waiting` du 2 décembre 2026, 05 h 54.

## Le constat

`daemon_host::worktrees::batch_independence_tests::a_same_tree_gives_a_same_graph_in_one_batch_one_file_per_batch_and_after_an_edit`
(`worktrees_batch_independence_tests.rs:105`) a rougi une fois, seul dans son train, puis a été vert seul ×3 :

```
the full index and the index after an edit differ:
only in the first: [ "MENTIONS\tfile#src/b.rs#work:function\tis_ok" ]
only in the second: []
```

Le témoin indexe un petit dépôt, modifie `src/b.rs` (un commentaire ajouté), lance `index` et attend qu'aucune
indexation ne tourne, puis compare le graphe à celui de l'index complet. Après l'édition, l'arête `work → is_ok` (l'appel
`d.is_ok()` sur le résultat de `tempfile::tempdir()`) manquait. Journal : `~/.cache/rag3weaver-build/
pusher-20261202-055409-708-ed-progress-waiting/lib.log` à luciepc.

Le backend de l'hôte du témoin monte sa montre et sa réaction à l'ouverture (`mount_reactions` puis `mount_watches`) :
après l'édition, la réaction de la montre (`ReindexFileNode`, disponibilité « recherche texte ») et l'index explicite
réindexent tous deux `b.rs`.

## Ce qui a été essayé (2 décembre 2026, à la tablette)

- Le témoin, 20 passes sous 28 boucles de calcul à `nice 15` : 20 vertes.
- La montre d'abord, puis l'index explicite (le compteur de la réaction attendu avant l'index) : vert ×3.
- La montre seule (la réaction attendue, le graphe lu aussitôt puis 3 s après) : vert ×3.

## Le chevauchement provoqué, sans rouge (2 décembre 2026, 07 h 45)

Une porte de test dans `ReindexFileNode` (`reindex_nodes::reindex_gate`, sous `cfg(test)` seulement) retient la
réaction de la montre, soit après son regard sur `indexing_in_progress` et avant le verrou du catalogue, soit en tenant
le catalogue, son premier lot sur le point d'être écrit. Le décor du rouge (index complet, `src/b.rs` édité, montre
retenue, index explicite, relâche, graphe comparé) est joué dans quatre ordres :

- la montre relâchée après la fin de l'index explicite ;
- relâchée au début de l'index ;
- relâchée 150 ms après l'index demandé ;
- tenant le catalogue pendant que l'index est demandé (relâchée à 300 ms).

Chaque passe vérifie que la montre a réindexé `src/b.rs` elle-même, sans reprise : le chevauchement a eu lieu. Vert
5 fois sur 5 pour chacun des quatre ordres (20 sur 20) ; le graphe reste celui de l'index complet. Ces quatre ordres
sont gardés comme **gardes sans rouge** (`worktrees_batch_independence_tests.rs`, `the_watch_released_*`), pas comme
témoins d'un correctif.

## Les pistes restantes

- **L'écrivain des générations** : deux écrivains de `src/b.rs` (l'index et la réaction) au même rang en attente, le
  second retirant ce que le premier vient de poser (`write_batch_by_generations`, `code_sync.rs`). Non essayé.
- **La charge seule, sans la montre** : un rouge de l'index explicite lui-même sous charge, la montre n'y étant pour
  rien. Non essayé.

La chasse s'arrête ici : la prochaine occurrence sera lisible par le relevé de l'ouverture et les piles d'une attente
d'index au-delà de sa borne.

Lié : un écart de 4 MENTIONS observé un jour entre deux passes identiques, jamais vérifié.
