# Rapport de la session, 1er et 2 décembre 2026

Session du cœur C++, hotfixs et tickets. Rapport de la pause générale du 2 décembre, 18 h 52, jusqu'au
vendredi 4 décembre au soir.

## Ce qui a atterri

| lot | sur master | ce qu'il fait |
|---|---|---|
| `macro-param-special-names` | a446ef7d37 (correctif 7c08a82e56), 2 déc. | une macro dont un paramètre s'écrit entre accents graves s'appelle (le remplaceur compare une variable par son nom) et se réimporte (`toCypher` cite les paramètres) ; `show_macros()` cite les paramètres |
| `apostrophe-names` | 5badab1d0d (correctif 2589c50f6b), 2 déc. 07 h 51 | `StringUtils::quoteStringLiteral` : une apostrophe dans le nom d'une table, d'une séquence ou d'un index vectoriel ne casse plus l'EXPORT, l'IMPORT ni l'index |
| ticket de la garde du cas Crash | docs, 2 déc. | sous une garde expirée, `C7_RandomMix/Thread_Crash` compare la base rejouée à un instantané vide : faux rouge d'intégrité |
| ticket de la file d'éviction | a38a6b0dc4, 2 déc. | la mesure des 87 Mio par base |

**La mesure des 87 Mio** : une base vide ouverte seule prend 1/512 de son tampon maximal en mémoire résidente.
C'est la file d'éviction, écrite entièrement à l'ouverture. Cela fait 150,6 Mio par base au défaut du moteur à
luciepc, et 16,9 Mio sous la règle de rag3weaver (8 Gio). Les fils (24 par base) et la réservation de 8 Tio ne
coûtent pas de mémoire résidente. Embarquement retrouve 18,4 à 18,9 Mio par base pour le moteur seul ; les
quelque 60 Mio restants viennent de rag3weaver (des allocations vivantes sur le tas, que sa mesure massif nomme).

**Le ménage** :

- la copie jetable `code-lourd-points-isoles-20261120` (2,9 Gio), effacée à l'accord de Lucie ;
- treize dossiers datés de cette session dans `~/.cache/rag3db-locks` à luciepc (70 Gio) ;
- tous les worktrees de cette session, aux deux postes.

## Ce qui est en file

Rien de cette session, hormis ce rapport.

## Ce qui est en cours

**`eviction-queue-untouched`** : la file d'éviction ne touche plus ses pages à l'ouverture.

- **Le témoin** `EvictionQueueResidentTest.AnEmptyDatabaseDoesNotTouchItsEvictionQueue`
  (`test/transaction/eviction_queue_resident_test.cpp`, efc017258f) ouvre une base vide à 32 Gio de tampon, sous
  un plafond de 16 Mio de mémoire résidente ajoutée. Il est **rouge sur efc017258f**, 3 fois sur 3 : 64 Mio
  ajoutés.
- **Le correctif** (1757540d64), poussé **inachevé** : il n'est ni bâti ni vu vert. Les deux indices d'un
  candidat y sont rangés complémentés, si bien que la case vide vaut zéro, et le tableau vient de `calloc`, sans
  être écrit, libéré par `free`. Des static_assert vérifient 8 octets, sans verrou, et EMPTY nul. Les accès aux
  champs passent par `fileIdx()` et `pageIdx()`.
- **Cœur c++ a validé** ce codage pour son tampon partagé : un seul indice de fichier de 32 bits, et la même
  capacité. Son jalon M1 partira de ce lot.

## Reprendre

### `eviction-queue-untouched`

- **Machine et chemin** : luciepc, `~/git_workspaces/hotfixs/02-12-2026-file-d-eviction`
- **Branche** : `eviction-queue-untouched`, dernier commit poussé **1757540d64**. Le témoin est efc017258f, sur
  master a38a6b0dc4.
- **Bâti** : `build/release` existe, bâti au témoin.
- **Continuer** :

```bash
ssh -T lucied@luciepc 'bash -s' <<'X'
W=$HOME/git_workspaces/hotfixs/02-12-2026-file-d-eviction; D=$HOME/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction
cd $W && git fetch -q origin && git status --short   # propre, HEAD = origin/eviction-queue-untouched
# le témoin avec le correctif : le script applique correctif.diff si E=avec ; le correctif est déjà commité,
# donc E=sans suffit (il bâtit HEAD et joue le témoin trois fois)
POSTE_MEM_MAX=32G ~/.cache/rag3weaver-build/poste cpu timeout 120m env E=sans $D/temoin.sh
X
```

- **Puis** :
  1. une passe de tête complète, sur le modèle de `~/.cache/rag3db-locks/noms-apostrophe-pass.sh`, avec le
     témoin `EvictionQueueResidentTest.*` ;
  2. la nouveauté et le ticket fermé (`git mv` vers `docs/tickets/closed/`), dans le même lot ;
  3. la fenêtre C++ à G, qui épingle ensuite. Le lot change la lib.

### Le rapport de la session

- **Machine et chemin** : luciepc, `~/git_workspaces/hotfixs/02-12-2026-ticket-file-d-eviction`
- **Branche** : `hotfixs-report-02-12`, en file au pousseur.
- **Continuer** : à retirer par la garde quand il a atterri.

## Les décisions attendues de Lucie

- **Les champs de STRUCT aux noms spéciaux** (famille 3 du ticket des noms sans échappement) : (a) les accents
  graves dans la grammaire des chaînes de type, ou (b) un refus clair au parseur. Recommandation : (a), que c7
  partage. Aujourd'hui, un tel nom est refusé à la création, et rien ne s'écrit faux.

## Les tickets ouverts de cette session

- `2026-11-22-des-noms-ecrits-dans-du-cypher-genere-sans-echappement` : les tables d'un index vectoriel, les
  paramètres de macro et les noms entre apostrophes sont réglés. Restent les champs de STRUCT (la décision
  ci-dessus), le nom d'un fichier d'EXPORT (guillemet, barre oblique), et les familles 1 et 2 (neo4j et l'outil,
  le paramètre lu brut).
- `2026-12-02-la-file-d-eviction-ecrit-8-octets-par-page-du-tampon-maximal-a-l-ouverture` : correctif en cours
  ci-dessus.
- `2026-12-02-sous-une-garde-expiree-le-cas-crash-compare-a-un-instantane-vide` : le correctif du banc (ne pas
  comparer quand le fils n'est pas mort par SIGKILL) reste à faire, témoin d'abord. La garde, rejouée machine
  calme, est verte.
- `2026-11-22-un-create-vector-index-a-efc-50-va-deux-fois-plus-vite-au-meme-rappel-sur-du-code` : attend banc.
- `2026-11-22-l-insertion-hnsw-cherche-avec-l-efs-par-defaut-et-non-l-efc-de-l-index` : en attente, branche
  `hnsw-insert-uses-efc` (b82423516b).
- Plus anciens, inchangés : `2026-10-10-ouverture-sans-une-extension-dont-une-table-depend`,
  `2026-11-14-des-morceaux-de-scope-portent-plusieurs-aretes-vers-le-meme-scope`,
  `2026-11-14-les-traces-de-run-e2e-font-rougir-la-garde-de-retrait`,
  `2026-11-18-le-mode-pile-de-la-garde-n-a-pas-l-exception-cpp`.

## Une note

Le chemin filtré de la recherche dense (`vector_search_filtered`, un graphe projeté puis HNSW) peut perdre du
rappel avec un filtre sélectif. C'est une question ouverte, à mesurer le jour où un symptôme la montre.
