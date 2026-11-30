# Un lot peut effacer en silence ce que d'autres lots ont posé

- **État** : ouvert (30 novembre 2026, orchestration).
- **Gravité** : perte possible de travail posé, sans aucun rouge quand la repose ne heurte rien.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : c7, sur l'aveu d'archi.

## Le constat

Le 30 novembre, `agent-turn-node-2` a été refait par `git checkout <ancienne tête> -- extension/rag3weaver docs` sur un
master plus récent. Le lot effaçait ce qui avait été posé entre-temps : `ir/src/filter.rs` (−9), `src/filter.rs`,
`src/json_schema.rs` (−73, les lots du catalogue de tty), une vision (−36) et des lignes de `nouveautes.md`. Le pousseur
l'a arrêté à 12 h 27, mais seulement parce que la repose a heurté ces fichiers ; sans conflit (un fichier que personne
n'aurait touché depuis), l'effacement serait passé, vert, puisque les témoins de ce qui disparaît disparaissent avec.

## Ce qui est attendu

Avant de prendre un lot, le pousseur compare ce que le lot retire avec ce qu'ont posé les lots atterris depuis la base
du lot : un lot qui retire des lignes ajoutées par un autre lot atterri après sa base est rendu, en nommant les fichiers,
le nombre de lignes et les lots dont elles venaient, sauf mention explicite dans son dépôt (`retire: <lot>`, pour un
retour en arrière voulu).

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un lot A atterrit en ajoutant des lignes à un fichier ; un lot B, parti d'avant A,
recopie l'ancienne version de ce fichier sans conflit de repose ; B est rendu, nommant A et le fichier. Un lot qui
déclare `retire: A` passe.
