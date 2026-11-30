# e2e_tty écrit parfois après l'effacement de ses dossiers temporaires

- **État** : ouvert, le 30 novembre 2026
- **Famille** : produit
- **Gravité** : basse : une suite qui laisse des résidus fait rougir la garde du pousseur et rend un lot innocent. Côté
  produit, un fil de fond de l'hôte qui écrit encore après la fermeture de son espace peut laisser un index ou un
  dossier de tâche à moitié écrit.
- **Atteignable en service** : à départager (un hôte qui s'arrête pendant qu'un index ou une tâche écrit encore)
- **Touche rag3weaver** : oui (`tests/e2e_tty.rs`, et les fils de fond de l'hôte : l'index plein texte, le dossier des
  tâches)
- **Pour** : tty, auteur de la suite `e2e_tty`
- **Signalé par** : archi, après le renvoi du lot `turn-trace-node` le 30 novembre 2026 à 14 h 52

## Ce qui s'est passé

La garde des résidus du pousseur a rendu `turn-trace-node` : « e2e_tty laisse des résidus dans son TMPDIR ». Aucun
test n'avait échoué. Le dossier gardé (`~/.cache/rag3weaver-build/e2e-gardes/e2e_tty-20261130-145244-1806099`)
montre les résidus **à l'intérieur des dossiers temporaires des témoins**, que chaque témoin efface pourtant en
finissant :

```
tmpdir/.tmp4H3wbz/taches/6907ce152f83
tmpdir/.tmpaRWiGC/data/code-petit.rag3db.fts
tmpdir/.tmpQyqOuD/data/code-petit.rag3db.fts
tmpdir/.tmpQyqOuD/taches
```

Ce sont des écritures **tardives** : un fil de fond (l'index plein texte, l'ouverture d'une tâche) écrit après que
le témoin a effacé son dossier.

## Ce qui est départagé

Joué seul, `e2e_tty` laisse exactement la même chose sur master (5f0d447373) et sur la tête du lot (ee44408f86) : sept
tests verts, une seule entrée laissée, ni dossier de tâche ni index. Le résidu ne se reproduit pas à la demande ; il
dépend du moment où les fils de fond finissent. Le lot n'y est pour rien.

## Ce qui reste à faire

Que l'hôte d'un témoin attende ses fils de fond avant de rendre son dossier (fermer l'index, finir l'ouverture d'une
tâche), ou que la suite les arrête avant de finir ; plutôt que d'ajouter `e2e_tty` à
`tests/e2e/suites_qui_laissent_des_residus.txt`.
