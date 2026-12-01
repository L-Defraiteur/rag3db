# L'attente sur un master rouge aux tickets met un enfant devant son parent

- **État** : fermé le 1er décembre 2026 par le lot `pusher-wait-keeps-lineage`. Voir « Fermeture ».
- **Gravité** : défaut — trois lots verts rendus rouges par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : les trois lots rendus du 29 novembre 2026, 12 h 11.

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

## Fermeture (1er décembre 2026)

Encore vrai sur master le 1er décembre : `tickets_wait` déplaçait les lots retenus derrière le premier lot dont le parent
n'était pas retenu, sans leur descendance. Sur la file du 29 novembre, cela donnait any-each, async, in-tools, ask.

`tickets_wait` (`tools/poste/pusher.sh`) calcule maintenant la descendance des lots retenus dans la file (jusqu'au point
fixe, par la colonne du parent). Le groupe garde son ordre et passe derrière le premier lot qui n'en est pas. Ce lot n'a
jamais son parent dans le groupe. Essai sur la file du 29 novembre, in-tools retenu : autre, in-tools, any-each, async, ask.

**Témoin** (`tools/poste/test_pusher.sh`, cas 62) : master rouge aux tickets, la chaîne ln-1 → ln-2 → ln-3.
- Rouge d'abord : l'attente rendait « ln-1 ln-3 ln-2 », et ln-3 était rendu sur un conflit.
- Puis vert : la chaîne reste dans l'ordre et atterrit entière après le lot de docs qui répare master. Le banc est vert, 141 cas.

