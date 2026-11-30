# Le témoin de la question sans personne à qui la poser rougit une fois dans une passe

- **État** : fermé le 30 novembre 2026 par la session tty. La cause était dans le registre des lancements, pas dans le témoin : `Registry::close_question` retirait la question des vivants, relâchait le verrou, puis seulement gardait sa fin. Entre les deux, le `ListenNode` ne la voyait ni vivante ni gardée, la disait `lost`, et ne posait rien sur `l.q`. La clôture garde maintenant sa fin avant de quitter les vivants, sous le même verrou (`cx-question-closed-atomically`). Un témoin déterministe force la fenêtre, en tenant le verrou des fins pendant une clôture : `a_question_closed_is_never_neither_living_nor_kept`, rouge avant, vert après. Joué seul vingt fois sur master avant le correctif, le témoin d'origine était vert vingt fois sur vingt : la fenêtre est trop étroite pour une boucle.
- **Famille** : produit
- **Gravité** : basse : un témoin qui a rougi une fois sur sept passes complètes. Une passe rouge à tort fait perdre
  une passe et retarde un dépôt ; si le défaut est dans le nœud, un graphe sans personne à qui demander pourrait aussi
  ne pas prendre sa valeur par défaut.
- **Atteignable en service** : à départager (le témoin, ou `AskNode` sous charge)
- **Touche rag3weaver** : oui (`src/dataflow/ask_node/tests.rs`,
  `a_question_with_no_one_to_ask_takes_its_default_and_without_one_is_refused`)
- **Pour** : tty, auteur des lots `ask-node` et `ask-node-in-tasks`
- **Signalé par** : archi, passe complète du lot `probe-vertex-labels` à luciepc, le 30 novembre 2026 vers 4 h

## Ce qui s'est passé

Dans la lib entière, jouée en parallèle avec `TMPDIR` en mémoire (201 s, charge moyenne), le témoin a échoué sur sa
première ligne :

```
panicked at src/dataflow/ask_node/tests.rs:86:84:
no one to ask, a default: "aucune valeur sur le port de résultat 'l.q'"
```

Le graphe pose une question avec `timeout_s=1`, personne à qui la poser, et une valeur par défaut. Le nœud d'écoute
(`timeout_s=30`) aurait dû recevoir cette valeur sur `l.q`. Le graphe a fini sans valeur sur ce port.

Le lot `probe-vertex-labels` ne touche que `tests/e2e_sonde_vertex_labels.rs` et `tests/e2e/main.rs` : il n'est pas
en cause.

## Ce qui est vu ailleurs

Le même témoin est vert dans les cinq autres passes complètes de la nuit relevées à luciepc (`ledger-no-ghost-spending`,
`reservation-follows-observed-output`, `tool-args-markup-refused`, `ledger-totals-across-postes-2`,
`ledger-totals-across-machines`). Le journal rouge est à luciepc :
`~/.cache/rag3weaver-build/probe-vertex-labels-lib.log`.

## Ce qui reste à départager

Si la valeur par défaut peut se perdre quand le délai d'une seconde tombe en même temps que la fin du graphe, ou quand
le nœud d'écoute n'est pas encore abonné au moment où la valeur part, c'est une course dans `AskNode` ou dans
`ListenNode`, et un graphe réel pourrait la rencontrer. Le rejouer seul en boucle (une centaine de fois, sous charge)
dirait s'il tombe sans la lib autour.
