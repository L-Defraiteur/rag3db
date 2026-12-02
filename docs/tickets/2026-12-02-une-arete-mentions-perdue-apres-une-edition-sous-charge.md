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

## La piste restante

Un **chevauchement** de l'index explicite et de la réaction de la montre sur le même fichier : la réaction qui commence
pendant l'index (ou l'inverse), l'une déliant les arêtes de `b.rs` pendant que l'autre les repose. `ReindexFileNode`
renvoie un fichier à l'index quand une indexation entière tient la source (`note_change`), mais ne couvre pas une
réaction déjà commencée. À provoquer par une porte de test qui tient la réaction au milieu de son lot pendant que
l'index arrive (la porte de `ReindexFileNode` du 1er décembre, gardée à part, s'y prête).

Lié : un écart de 4 MENTIONS observé un jour entre deux passes identiques, jamais vérifié.
