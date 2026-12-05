# Après le rejeu du journal à l'ouverture, les anciennes lignes d'un index vectoriel sont parfois moins bien retrouvées (82 %)

- **État** : ouvert (5 décembre 2026, cœur c++), cause à départager
- **Pour** : cœur c++
- **Famille** : moteur
- **Gravité** : moyenne. C'est une recherche approchée, moins juste : des lignes validées ne sortent plus premières
  par leur propre vecteur. Aucune donnée n'est perdue. L'écart est rare.
- **Atteignable en service** : oui, à l'ouverture d'une base dont le journal porte des écritures sous un index
  vectoriel.
- **Touche rag3weaver** : oui (les morceaux embarqués d'une base rouverte après un arrêt brutal)

## Ce que c'est

Le témoin `HnswCommitScanState.RowsReplayedFromTheWalAreFoundAfterReopening`
(`test/transaction/hnsw_commit_scan_state_test.cpp`, arrivé avec le lot du rejeu, master 3f447dd046) suit ce
scénario :

1. Il écrit 140 000 lignes sous un index HNSW et fait un point de reprise.
2. Trois transactions ajoutent 300 lignes, restées dans le journal.
3. Il rouvre la base, ce qui rejoue le journal.
4. Il cherche chaque ligne par son propre vecteur, à deux endroits :
   - les 300 lignes rejouées : toujours 100 % ;
   - un échantillon de 101 anciennes lignes : 96 à 100 % d'habitude.

À deux reprises, l'échantillon des anciennes lignes est tombé vers 82 % :

- 2 décembre : 81 %, sur la tête du lot du rejeu (d443eade59) ;
- 5 décembre : 82 % (83/101), sur la tête du lot 2 du rejeu (579f453bb1, posé sur master a40c05111d+, M0 et M0b compris).

Le 2 décembre, dix tours de chaque côté (avec et sans le correctif) et cinq tours de la sonde d'octets étaient tous
à 98 % ou plus. L'écart est donc rare, et deux occurrences ne disent pas qui le cause.

## À départager

- **Le correctif du rejeu.** Une insertion rejouée, en lisant un embarquement par un état de balayage gardé
  (`OnDiskEmbeddingScanState::moveTo`) qui ne serait plus juste, décide mal des voisins à garder, et abîme les listes
  de voisins des anciennes lignes. La sonde d'octets n'a vu aucun écart en cinq tours.
- **La construction de l'index.** `CREATE_VECTOR_INDEX` est parallèle et non déterministe. Un graphe moins bon, de
  temps en temps, se verrait après n'importe quel rejeu.

Mesure en cours (5 décembre, 23 h 34, luciepc, `~/.cache/rag3db-moteur-notes/rejeu/dispersion-3/`) : 30 tours de ce
seul cas avec le correctif (d443eade59), puis 30 sans (ce54df529e).

## Ce qui est attendu

- **Si l'écart ne vient qu'avec le correctif** : le corriger, avec un témoin qui le force. Par exemple, la sonde
  d'octets sur chaque embarquement lu pendant le rejeu, sur un graphe plus grand.
- **S'il vient des deux côtés** : il appartient à la construction de l'index. Le témoin mesure alors l'écart du rejeu
  sur le même graphe, avant et après la réouverture, au lieu d'un seuil absolu sur un graphe tiré au hasard.
