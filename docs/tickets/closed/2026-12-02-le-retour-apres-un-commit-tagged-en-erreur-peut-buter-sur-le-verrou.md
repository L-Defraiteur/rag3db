# Le retour après un `commit_tagged` en erreur peut buter sur le verrou de l'écrivain, sous charge

- **État** : fermé le 2 décembre 2026 par la session recherche (lot `lucivy-4-6` : rag3weaver passe à lucivy 4.6.0, dont l'écrivain recréé par `revert_to` hérite du verrou de l'ancien, sans seconde acquisition).
- **Gravité** : témoin instable ; en service, un retour manqué fait rebâtir l'entité (sûr, mais lent)
- **Atteignable en service** : oui, rare (un `commit_tagged` en erreur pendant qu'un autre fil de l'hôte lance un sous-processus)
- **Touche rag3weaver** : oui (`src/catalog.rs`, `revert_after_failed_tagged_commit` ; le témoin `catalog::failed_tagged_commit_tests`)
- **Famille** : produit
- **Pour** : lucivy (le correctif), recherche (le passage de rag3weaver)
- **Signalé par** : tty, passe de lib entière du lot `ask-timer-own-question` (tête 302a6badae), le 2 décembre 2026 vers 06 h

## Le pas exact

`catalog::failed_tagged_commit_tests::a_failed_tagged_commit_does_not_serve_its_document_after_a_normal_close` a
rougi une fois, ligne 69 :

> retour à la génération 1 validée par la base impossible (shard_3: cannot create writer: Failed to acquire Lockfile:
> LockBusy …)

Le retour (`revert_to`) a échoué, et l'entité a été marquée à rebâtir, ce qui est sûr ; le témoin exige un retour sans
rebâti. Joué seul, il ne se reproduit pas (0 sur 60 sous charge, à six de front).

## La cause (session lucivy, lue dans `lucivy_core/src/handle.rs`, `reopen_writer_after`)

`revert_to` prend l'écrivain de chaque fragment ramené, le ferme (`drop`, ce qui libère le verrou), puis en crée un
neuf (`create_writer`), qui reprend `.lucivy-writer.lock`. Ce verrou est un `flock` : il suit la description de fichier
ouverte. Un sous-processus lancé par un autre fil de l'hôte pendant que l'écrivain vit en hérite une copie jusqu'à son
`exec`. Si le `drop` tombe dans cette fenêtre, le verrou survit dans l'enfant, et `create_writer` rend `LockBusy`. Une
lib entière chargée, qui lance beaucoup de sous-processus, élargit la fenêtre.

## Pour le fermer

Le correctif est chez lucivy, sans réessai ni délai : l'écrivain recréé hérite du verrou de l'ancien, comme
`IndexWriter::rollback`. Il est prévu en 4.6.1, avec un témoin déterministe (un descripteur du fichier de verrou
dupliqué, puis `revert_to`). Quand rag3weaver passe à cette version, rejouer le témoin du `commit_tagged` en erreur
dans la lib entière, puis fermer ce ticket. D'ici là, un rouge de ce témoin sous charge n'est pas le fait du lot joué.
