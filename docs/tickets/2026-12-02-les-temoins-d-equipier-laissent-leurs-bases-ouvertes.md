# Les témoins d'équipier laissent leurs bases ouvertes

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : des témoins voisins rougissent sur « Too many open files » dans la lib ; un binaire de test peut rester
  bloqué.
- **Atteignable en service** : non (les hôtes des témoins seulement).
- **Touche rag3weaver** : oui (les témoins de `daemon_host::teammate_tests` et ceux qui partent de `depot_inscrit`).
- **Pour** : les auteurs des témoins d'équipier
- **Signalé par** : les passes du pousseur de `tool-output-handles-2`, le 2 décembre 2026 à 15 h 25 et à 16 h 01.

## Le constat

Dans les deux passes de la lib de `tool-output-handles-2`, des témoins rougissent sur « Too many open files » :
- `daemon_host::worktrees::tests::chunks_refused_by_the_service_are_caught_up_on_open` ;
- `owed_vectors_are_caught_up_on_open_when_the_manifest_declares_it` ;
- `a_worktree_whose_first_index_was_cut_resumes_it`.

Le moteur ne peut plus ouvrir ses CSV de COPY sous `/dev/shm`. Ces témoins sont verts seuls ×3. Sur les 40 dernières
passes du jour, l'erreur ne paraissait que dans celles de ce lot, qui ajoute un témoin d'équipier. Journaux :
`~/.cache/rag3weaver-build/journaux-tty/pusher-20261202-*-tool-output-handles-2*` à luciepc.

Mesure à la tablette, `worktrees::` et `teammate_tests` sous `ulimit -n 700` :
- **Sur la branche de ce lot**, le binaire de test reste bloqué. Il tient 478 descripteurs, dont **241 sur des fichiers
  déjà effacés** : des bases `code-petit.rag3db` de tests finis (22 fois), leurs `.wal` (11) et les
  `.lucivy-writer.lock` de leurs shards.
- **Sur une branche témoin sans ce lot**, la même limite donne aussi « Too many open files » (checkpoint, `_generations.json`).
  La fuite est antérieure ; ce lot la rendait visible en ajoutant un témoin d'équipier.

## La cause

Les témoins qui ouvrent un hôte par `chat_qui_code::hote` et `depot_inscrit` ne ferment jamais leurs backends
(`DaemonHost::shutdown` n'est pas appelé). Les fils de l'équipier tiennent l'hôte vivant après la fin du test : chaque
témoin laisse environ 20 descripteurs ouverts jusqu'à la fin du binaire.

## Ce qu'il faudrait

- Que chaque témoin qui ouvre un hôte le ferme (`host.shutdown()`), de préférence par une garde qui le fait au `Drop`,
  même sur une panique.
- Un témoin de la lib qui compte les descripteurs du processus avant et après un témoin d'équipier, et rougit s'il en reste.

Le témoin ajouté par `tool-output-handles-2` (`tool_output_handle.rs`) ferme déjà son hôte.
