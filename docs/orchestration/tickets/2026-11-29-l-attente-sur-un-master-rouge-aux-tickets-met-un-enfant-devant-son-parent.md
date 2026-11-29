# L'attente sur un master rouge aux tickets met un enfant devant son parent

- **État** : ouvert (29 novembre 2026, orchestration).
- **Gravité** : défaut — trois lots verts rendus rouges par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : c7.

## Le constat

Le 29 novembre, de 10 h 47 à 12 h 10, le pousseur a cru master rouge à `check_tickets` : sa vérification de master
(`master_tickets_red`) n'extrayait que `docs/` et le script, et le script, qui lit depuis le matin
`extension/rag3weaver/templates/tickets/tickets.json`, mourait faute de sa table. C'est corrigé (lot
`c7-pousseur-table-des-tickets`).

Mais pendant cette attente, `tickets_wait` a réordonné la file à chaque lot attendu. À la reprise, la file était :

```
listen-node-any-each   parent listen-node-in-tools
listen-async-nodes     parent listen-node-any-each
listen-node-in-tools   parent listen-node-all (posé)
ask-node               parent listen-async-nodes
```

L'enfant `listen-node-any-each` était **devant** son parent `listen-node-in-tools`. Il a été reposé sans lui sur master :
conflit dans `extension/rag3weaver/src/dataflow/listen_node/tests.rs`, puis `listen-async-nodes` et `ask-node` rendus
« parent rouge » en cascade (12 h 11 min 11 s). Trois lots verts, rendus par le pousseur.

## Ce qui est attendu

Un réordonnement de la file ne place jamais un lot devant un de ses ancêtres encore dans la file : un lot retenu emmène
sa descendance avec lui, et un lot n'est reposé que derrière tous ses ancêtres en file. Plus largement, un train ne
prend jamais un lot dont le parent est encore en file sans le parent.

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : master rouge aux tickets, une chaîne parent → enfant → petit-enfant de lots Rust et
un lot de docs qui répare master ; après la réparation, les trois lots de la chaîne atterrissent dans l'ordre, aucun
n'est rendu.
