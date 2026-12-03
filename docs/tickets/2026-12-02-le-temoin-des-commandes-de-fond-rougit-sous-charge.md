# Le témoin des commandes de fond rougit sous charge

- **État** : ouvert (2 décembre 2026)
- **Famille** : produit
- **Gravité** : un témoin instable sous charge ; vert seul.
- **Atteignable en service** : non vu.
- **Touche rag3weaver** : oui (le témoin `teammate_tests/background.rs`).
- **Pour** : codeparsers
- **Signalé par** : une passe de 535 tests de la lib en parallèle à la tablette, le 2 décembre 2026 vers 12 h, sur la
  branche des poignées de sortie d'outil (`codeparsers/tool-output-handles`).

## Le constat

`daemon_host::teammate_tests::background::background_commands_are_bounded_in_number_and_time` rougit à sa borne :

```
in 90 s, the bounds were not all said (launched: true)
```

Les résultats d'outil relevés montrent le modèle factice qui boucle. `sh dort.sh` est mis en attente, puis accordé et
lancé en fond deux fois (`#run_command-2`, `#run_command-2-1`). Les délais trop longs sont refusés
(« timeout_s: 120 dépasse le plafond de 60 s », « timeout_s: 0 (jamais) n'est permis qu'à un service »). En revanche,
**le refus sur le nombre de commandes de fond n'est pas dit dans les 90 s**, et `step_done` est refusé faute de texte.
Journal entier : `~/.cache/rag3weaver-build/journaux-codeparsers/20261202-background-sous-charge.log` à la tablette.

Le même témoin, rejoué seul sur la même branche juste après : vert ×2.

## Ce qu'il faudrait

Départager si la borne de 90 s mesure la vitesse de la machine (une attente de temps là où il faudrait attendre un
événement : le refus « au plus N à la fois » dit dans la boîte), ou si un des deux fils de fond, sous charge, a fini
avant la troisième demande, auquel cas la borne en nombre n'est jamais atteinte. Le témoin pourrait tenir ses commandes
de fond par une porte (un fichier attendu) plutôt que par un `sleep`, pour que la troisième arrive toujours pendant les
deux premières.
