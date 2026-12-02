# Rapport de la session « cœur c++ » (2 décembre 2026, mis en pause à 18 h 54)

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir. Rien ne reste en
local : chaque branche ci-dessous est poussée, et chaque arbre est propre (sous-module `codeparsers` mis à part).

## Ce qui a atterri aujourd'hui

- **L'étude « un moteur pour beaucoup de bases »**, `docs/coeur-cpp/02-12-2026/01-etude-un-moteur-pour-beaucoup-de-bases.md`
  (lot `coeur-etude-multibases`). Elle contient :
  - le coût d'une base, d'après la mesure de hotfixs : la file d'éviction et 24 fils par base ;
  - le modèle retenu, celui de DuckDB : un `Engine` porte le tampon et l'ordonnanceur, et chaque base garde ses
    fichiers, son WAL, son catalogue et ses transactions ;
  - les emplacements de fichiers stables, les risques et les cinq témoins ;
  - les lots M0 à M5.
- **Le ticket** `docs/coeur-cpp/tickets/2026-12-02-une-recherche-vectorielle-ne-voit-pas-les-lignes-que-sa-transaction-a-ecrites.md`.
- **La mesure du rejeu**, écrite dans le ticket de G
  (`docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes.md`).

## Ce qui est en file au pousseur

Rien de moi, hormis ce rapport.

## En cours, pas fini

### 1. Le rejeu à l'ouverture : les états de balayage gardés (branche `embedding-scan-state-cache-2`)

Les mesures :

- rejeu d'un WAL de 12,9 Mo : de **1 514–1 599 s à 403 s** ;
- résultats identiques au bit près sur le rejeu, qui est déterministe (md5 des réponses des requêtes) ;
- garde de rappel ≥ 95 % ;
- dispersion du rappel sur 10 tours : la tête est à 97–100 %, master à 96–100 % ;
- la sonde de comparaison octet à octet donne 0 écart.

La passe Release finale (luciepc, `~/.cache/rag3db-moteur-notes/rejeu/passe-release-d443eade59/passe.out`) est
**arrêtée par la pause** à 18 h 54, pendant les `.test` du vector. Ses verdicts jusque-là :

- témoin sur 459f81a529, sans le correctif : **rouge** 3 fois, avec 3 138, 4 186 et 6 240 états de balayage construits
  par un commit de 500 lignes ;
- témoins sur la tête d443eade59 : **verts** 3 fois, avec 2 états construits ;
- `transaction_test` entier : 419 verts ;
- `concurrence_test.known_red` : vert ;
- **pas encore joués** : les `.test` du vector et l'`e2e_test` entier.

Le lot n'est donc **pas prêt** : il n'est pas déposé.

### 2. Lot 2 du rejeu : retrouver une ligne locale de relation sans parcourir les blocs (branche `rel-offsets-acces-direct`)

Le coût qui reste dans le rejeu : 61 % du temps dans `RelTable::updateRelOffsets` →
`LocalRelTable::getChunkedGroupAndRow`. Pour chaque ligne, la fonction parcourt les blocs depuis le premier : c'est
quadratique, et chaque pas prend un verrou.

Les blocs d'un groupe local sont remplis à capacité (`NodeGroup::append`). Le correctif prévu est donc un accès par
quotient et reste, comme `NodeGroup::findChunkedGroupIdx`.

Le témoin est écrit : `test/transaction/rel_commit_row_lookup_test.cpp`, avec le compteur
`TestHooks::numChunkedGroupsSkippedToFindARow`. Il n'est **ni bâti ni vu rouge** ; le correctif n'est pas écrit. La
branche est empilée sur la tête du lot 1 (d443eade59), parce que les deux compteurs se suivent dans `test_hooks`.

### 3. Le prototype multibases (branche `multibase-proto`, jamais vers master)

Le contenu :

- `main::Engine` porte le `BufferManager` et le `QueryProcessor` ;
- le constructeur `Database(path, config, engine)` ;
- les emplacements de fichiers stables du tampon, avec `releaseFileHandle` ;
- la fermeture d'une base rend ses fichiers, y compris le fichier d'ombre : sans cela, le fichier d'ombre restait dans
  le tampon à chaque point de reprise, une fuite qui existait déjà ;
- le témoin `test/transaction/multibase_proto_test.cpp` :
  - trois bases partagent un tampon de 32 Mio, et chacune ne voit que ses lignes, y compris après fermeture et
    réouverture ;
  - la pente du RSS et du nombre de fils de 1 à 200 bases, avec et sans Engine.

Le premier bâti a échoué : le commit d2b78dc061 n'avait pas pris les fichiers modifiés. Le commit 281a10fec6 les
porte. Son bâti à luciepc a été **arrêté par la pause**. Il n'y a **aucun chiffre** encore.

## Reprendre

| Worktree | Machine | Branche | Dernier commit poussé |
|---|---|---|---|
| `~/git_workspaces/coeur/02-12-2026-embeddings-cache` | tablette | `embedding-scan-state-cache-2` | d443eade59 |
| `~/git_workspaces/coeur/01-12-2026-rejeu` (build/release, base `etat-wal-3000` dans `~/.cache/rag3db-moteur-notes/rejeu/`) | luciepc | arbre de mesure | — |
| `~/git_workspaces/coeur/02-12-2026-rel-offsets` | tablette | `rel-offsets-acces-direct` | 21855345fb |
| `~/git_workspaces/coeur/02-12-2026-multibase-proto` | tablette | `multibase-proto` | 281a10fec6 |
| `~/git_workspaces/coeur/02-12-2026-multibase` (build/release, BUILD_TESTS) | luciepc | `multibase-proto` | 281a10fec6 |
| `~/git_workspaces/coeur/02-12-2026-etude-multibases` | tablette | `etude-moteur-multibases` (atterrie, à retirer) | 86d3ff2e77 |

**Lot 1 (rejeu).**

1. Relancer la passe à luciepc :
   `nohup bash ~/.cache/rag3db-moteur-notes/rejeu/passe-release.sh 459f81a529 d443eade59 > ~/.cache/rag3db-moteur-notes/rejeu/passe-release-d443eade59/passe.out 2>&1 &`.
   Elle rejoue tout, rouge compris ; on peut aussi ne jouer que les `.test` du vector et l'`e2e_test`, d'après les
   lignes 27 à 31 du script.
2. Si elle est verte :
   - écrire le journal `~/.cache/rag3weaver-build/<nom>/` : `resume.log` qui commence par `testé d443eade59…` et finit
     par `VERT`, `base` à 8320445baf, `temoins.log` avec la clause du BUILD_ID ;
   - revérifier que master n'a rien changé sous src/, test/, extension/vector, tools/rust_api ni cmake ;
   - prévenir G pour l'épinglage de la lib ;
   - pousser par `poste push "coeur c++" -- bash ~/.cache/rag3weaver-build/push_garde.sh coeur/02-12-2026-embeddings-cache <nom>`
     au « à toi » de c7.

**Lot 2.**

1. Bâtir `transaction_test` (ou la seule cible `rel_commit_row_lookup_test`) dans un arbre de luciepc sur 21855345fb.
2. Voir le témoin rouge.
3. Remplacer la boucle de `LocalRelTable::getChunkedGroupAndRow` par `NodeGroup::findChunkedGroupIdx` sous un seul
   verrou.
4. Voir le témoin vert.
5. Mesurer le rejeu sur `etat-wal-3000`.

À rebaser sur master une fois le lot 1 atterri, sous un nom neuf.

**Prototype.** `nohup bash ~/.cache/rag3db-moteur-notes/multibase/proto.sh 281a10fec6 &` à luciepc. Il écrit :

- `proto-281a10fec6.out`, qui finit par `FIN` ou `ARRÊT` ;
- `proto-test-281a10fec6.log`, avec les lignes RSS et fils par nombre de bases.

Puis reporter les chiffres dans la section 8 de l'étude, par un lot `docs`.

## Décisions attendues de Lucie

- **Le plan multibases** : le modèle d'`Engine` et le découpage M0–M5 de l'étude. M0, la file d'éviction paresseuse,
  est le lot de hotfixs. Rien du prototype ne part vers master avant cette validation.

## Tickets ouverts de la session

- `docs/coeur-cpp/tickets/2026-12-02-une-recherche-vectorielle-ne-voit-pas-les-lignes-que-sa-transaction-a-ecrites.md`.
- Le ticket du rejeu de G reste ouvert jusqu'aux lots 1 et 2.
