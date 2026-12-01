# La requête courte attend 900 ms sous la charge d'une passe

- **État** : ouvert, le 1er décembre 2026
- **Famille** : produit
- **Gravité** : basse. Le témoin rend un lot innocent ; rien ne montre un défaut du service d'embarquement.
- **Atteignable en service** : non démontré
- **Touche rag3weaver** : oui (`src/daemon/embeddings.rs`, témoin `a_short_request_passes_before_the_next_long_batch`)
- **Pour** : embarquement, autrice de la voie courte (`docs/embarquement/19-11-2026/01-voie-courte-des-requetes.md`)
- **Signalé par** : archi, passe du lot `image-reduce-2` à luciepc, le 1er décembre 2026

## Ce qui s'est passé

Dans la passe complète du lot `image-reduce-2` (tête 0a5f004c1d, qui ne touche ni l'embarquement ni le démon), la
lib a rougi sur ce seul témoin : « a short request waits at most the batch in course : 900.53762ms »
(`src/daemon/embeddings.rs:2112`). La passe joue la lib entière en parallèle, sous `poste cpu`, sur une machine qui
porte d'autres lourds.

## Ce qui est départagé

Joué seul, sur la même tête, avec `TMPDIR` en mémoire : **vert trois fois sur trois** (17,7 s chacun). Le témoin borne
une durée murale ; sous la charge d'une passe, l'ordonnanceur suffit à la dépasser.

## Ce qui reste à faire

Mesurer ce que le témoin veut prouver sans durée murale : par exemple l'ordre de service (la requête courte servie avant
le lot long suivant, lu dans un journal du service), ou une borne relative au lot en cours mesurée dans le même run.
Sinon, le marquer comme témoin de durée et le jouer à part, hors de la lib parallèle.
