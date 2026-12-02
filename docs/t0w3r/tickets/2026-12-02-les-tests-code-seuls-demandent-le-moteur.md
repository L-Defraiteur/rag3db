# Les tests de la lib sous code seul demandent le moteur natif

- **État** : ouvert, constaté le 2 décembre 2026 pendant la reprise P0
- **Famille** : outillage
- **Gravité** : faible, empêche une validation des tests sous `code` seul
- **Atteignable en service** : non, compilation des tests
- **Touche rag3weaver** : oui (`extension/rag3weaver/src/code.rs`, tests)
- **Pour** : arbre principal
- **Signalé par** : t0w3r-main

## Constat et preuve

Sur `8b9794cd45`, à luciepc, `cargo test -j8 --lib --features code infra::systemd_node::tests`
échoue à compiler : cinq appels à `crate::Rag3dbConnection` dans les tests de `src/code.rs`
ne sont pas sous `cfg(feature = "rag3db-native")`. Ce type est exporté seulement sous cette feature.
Journal : `~/.cache/rag3weaver-build/journaux-t0w3r/node-red-8b9794cd45-pinned.log`.
Ce rouge de compilation n'est pas le rouge fonctionnel de SystemdReadNode.

## Suite et critère de fin

Vérifier le contrat des tests sous `code` seul ; borner les tests qui requièrent le moteur ou
expliquer et contrôler explicitement le jeu de features requis. Voir le rouge sur un SHA figé,
puis une compilation et une exécution sans saut trompeur.
La reprise P0 utilise le jeu `rag3db-native,code` ; aucun correctif de ce défaut n'entre dans le lot P0.
