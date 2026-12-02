# Rapport de la session codeparsers, 2 décembre 2026

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir. Tout est commité et
poussé ; aucune passe ne tourne.

## Ce qui a atterri aujourd'hui

| Lot | PR | Ce qu'il fait |
|---|---|---|
| `ticket-mentions-lost-after-edit` | 1085 | ticket : une arête MENTIONS perdue après une édition, sous charge (non reproduite) |
| `pusher-parent-copies-by-patch` | 1087 | pousseur : les copies d'un parent atterri reconnues par patch, et la régression du cas 68 corrigée |
| `mentions-overlap-gate` | 1093 | gardes sans rouge : le chevauchement de la montre et d'un index explicite, provoqué à une porte de test |
| `browser-stacks` | 1094 | les témoins navigateur relèvent les piles de l'hôte quand une requête reste en vol plus de 30 s |
| `ticket-relecture-candidates` | 1098 | ticket d'ED : les deux suspects de la relecture d'une tâche qui ne répond pas |
| `list-files-depth` | 1103 | `list_files` comme `ls` : profondeur, `offset`, première ligne stable, `about` en JSON, repli de l'équipier au même contrat |
| `pusher-write-failure-pauses-2` | 1122 | pousseur : une écriture refusée met la file en pause ; « déjà sur master » seulement par ascendance ; `landed.tsv` après fetch ; `rebuild_generated` ne valide plus un cherry-pick qui n'a pas commencé |

Le pousseur installé à luciepc est celui de la PR 1122 (recopié par lui-même à 15 h 24, `pusher.sh` 6cab0167be738c85).

## Ce qui est en file au pousseur

- `pusher-tidies-landed-lots` (scripts, rang 15) : le ménage automatique d'un lot atterri (`RANGER=` au dépôt, table
  déclarée `tools/poste/rangement.txt`).
- `glob-contract` (rust, rang 16) : `glob` au sens d'un glob, paginé, comptes d'abord, lisible sous une vue.
- `browser-stacks-no-freeze` (rust, rang 23) : le témoin des piles navigateur ne fige plus sa suite (lecteur injectable).
- **À redéposer** : `tool-output-handles-2` (branche `codeparsers/tool-output-handles`, tête 8cc3d8d365, attestation
  `~/.cache/rag3weaver-build/attestations-codeparsers/tool-output-handles-2.log` à luciepc), dès que le correctif d'archi
  `witness-hosts-close-2` aura atterri. Il est vert seul (17 h 32) ; il ne rougissait en train qu'avec la fuite des
  hôtes des témoins d'équipier (« Too many open files »).

## En cours, pas fini

- `search_in_files` (validé par Lucie : l'hybride). Lot 1 commité, non déposé : le cœur, `ChunkTextNode`,
  `SparseRankNode`, le graphe `tools/search_in_files.mmd`, six témoins verts (rouges d'abord). Restent : la lib entière
  et `check_features` du lot 1, puis le lot 2 (une poignée `output:` comme source, l'option `search` dans
  `ToolOutputLimit`), puis l'échantillon de qualité élargi au banc.

## Reprendre

### `search_in_files`, lot 1

- Chemin : `~/git_workspaces/codeparsers/02-12-2026-search-in-files-1` (tablette).
- Branche : `codeparsers/search-in-files`, dernier commit poussé 076e85e69a.
- Continuer :

  ```
  cd ~/git_workspaces/codeparsers/02-12-2026-search-in-files-1/extension/rag3weaver
  export RAG3DB_LIB=$(ssh lucied@luciepc "grep -a lib-des-passes ~/.cache/rag3weaver-build/pusher/log.tsv | tail -1 | cut -f4")
  export CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/target-codeparsers-search-in-files POSTE_MEM_MAX=24G
  ~/.cache/rag3weaver-build/poste cpu scripts/check_features.sh
  ~/.cache/rag3weaver-build/poste cpu scripts/cargo_magasin.sh test --lib --features rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm
  ```

  puis déposer en `rust`, témoin `search_in_files_finds_the_passage_with_its_lines_and_says_its_counts_first`, suite `lib`.

### La mesure de `search_in_files`

- Chemin : `~/git_workspaces/codeparsers/02-12-2026-search-in-files` (tablette), branche
  `codeparsers/search-in-files-measure`, dernier commit 69b4da14f8. Un test ignoré, à ne pas déposer ; à effacer
  quand `search_in_files` aura atterri.

### Les lots en file

Leurs worktrees restent jusqu'à leur atterrissage, puis s'effacent avec leurs targets :
`02-12-2026-glob`, `02-12-2026-pousseur-menage`, `02-12-2026-piles-sans-gel`, `02-12-2026-poignees` (tablette).

## Mesures du jour, pour `search_in_files`

Service d'essai bge-m3 sur la card0 de luciepc (port 7889, unité transitoire, arrêtée et effacée), jamais le 7879 en place :
- `/embed_sparse` en lots de 32 : 19 ms par morceau de 10 lignes, 107 ms par morceau de 40 lignes (calcul, pas
  compilation) ; 100 Ko = 7 s, 1 Mo = 59 s en morceaux de 40 lignes ;
- une requête : 16 à 43 ms ; 1 Mo ≈ 1,1 Mo de poids en mémoire ;
- six questions floues sur `pusher.sh` : creux 3 sur 6, BM25 3 sur 6, grep 2 sur 6. D'où l'hybride.

## Décisions attendues de Lucie

- Aucune bloquante. La vitesse du service creux (1 Mo en environ une minute) est confiée à embarquement.

## Tickets ouverts

- `docs/tickets/2026-12-02-une-arete-mentions-perdue-apres-une-edition-sous-charge.md` (non reproduite, chasse arrêtée).
- `docs/tickets/2026-12-02-le-temoin-des-commandes-de-fond-rougit-sous-charge.md` (dans le lot `tool-output-handles`).
- `docs/tickets/2026-12-02-les-temoins-d-equipier-laissent-leurs-bases-ouvertes.md` (dans le lot `tool-output-handles` ;
  le correctif est celui d'archi, `witness-hosts-close-2`).
