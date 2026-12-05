# Étude : le code mort et le découpage du crate en un workspace

*5 décembre 2026, archi. Étude sans code, demandée par Lucie (relayée par c7). Le relevé mécanique est d'un sous-agent
Sonnet, en lecture seule sur master `4e0e6c017c` ; ses scripts et ses tables sont rejouables. Trois de ses chiffres
sont recoupés à la main (voir « Ce qui est vérifié »).*

## Le point de départ

`extension/rag3weaver/src/` compte **317 012 lignes de Rust** (`find … | wc -l`), tests compris, auxquelles s'ajoutent
**41 482 lignes générées** (`generated/*_onnx.rs`, les modèles ONNX traduits pour burn, inclus par `#[path]`). Tout lot
applicatif recompile l'ensemble, parce que c'est une seule crate.

## Le découpage proposé par Lucie, mesuré

Classement des 234 modules de premier niveau de `src/` dans les crates proposées (lignes `.rs` tests compris) :

| Crate | Lignes | Dont tests | Remarque |
|---|---|---|---|
| `dataflow` | 80 412 | 9 714 | |
| `host` | 76 154 | 23 111 | |
| `core` | 56 079 | 1 526 | |
| `gpu` | 46 103 | 0 | dont 41 482 générées ; 4 621 écrites |
| `codeindex` | 22 259 | 870 | |
| `dialect` | 5 481 | 0 | |
| `ide` | 5 068 | 725 | plus `ui/` (TypeScript), hors de ce compte |
| `ingester` | 2 652 | 594 | |
| `postgres` | 1 351 | 0 | |
| `terminal` | 892 | 141 | le terminal est **déjà** une crate (`tty/`, `rag3weaver-tty`) : seul `chat` restait |
| **non classés** | **58 983** | | 41 modules (ci-dessous) |

## Les coupes qui me paraissent mal placées, et pourquoi

1. **Il manque une crate « agent et modèles ».** Le plus gros bloc non classé est l'agent et ses modèles :
   - `agent` (3 938 lignes) ;
   - `llm` (2 231) ;
   - `openai_llm` (3 942) et `anthropic_llm` (1 427) ;
   - `model_source` (3 945) ;
   - `usage_ledger` (1 980) ;
   - `meter`, `tools`, `session`.
   
   Ce bloc ne dépend pas de l'hôte. `dataflow` (les nœuds `LlmNode`, `AgentTurnNode`) et `host` le citent. Je propose une crate **`rag3weaver-agent`**.
2. **Il manque une crate pour le backend déclaratif.** `backend.rs` (14 304 lignes, avec `backend_code`, `backend_tools`, `declare`, `gabarits`, `template*`, `builtin_templates`, `script` et `commande`) n'est ni le cœur ni l'hôte : c'est la machine qui lit un manifeste et sert ses outils. Je propose **`rag3weaver-backend`**, entre `dataflow` et `host`.
3. **`dialect` est trop collée à `core` et à `dataflow`** : 85 citations de `core` vers `dialect`, 15 en retour ; 79 de `dataflow` vers `dialect`, 4 en retour. Avec 5 481 lignes, elle ne gagne pas à être seule tant que ces cycles tiennent. **Je la laisserais dans `core`.**
4. **`gpu` est presque une feuille, à un utilitaire près.** Ses modules ne citent que des interfaces :
   - `Embedder` et le vecteur creux, dans `core` ;
   - `Reranker` et `regime`, non classés ;
   - l'OCR, dans `ingester`.
   
   Le seul cycle vient de `lot_memory`, un utilitaire de mémoire mal rangé avec elle, que `embedder` et `daemon` appellent. En le remettant dans `core`, et en sortant les traits `Embedder`, `Reranker` et `Ocr` dans une petite crate d'interfaces, `gpu` devient une feuille. C'est **la première extraction**, comme le proposait c7.

## Les cycles à défaire (citations `crate::`, du plus lourd au plus léger)

1. **`dataflow` ↔ `core`** : 966 citations de `dataflow` vers `core` (`search` 179, `connection` 106, `config` 105), et 114 en retour, presque toutes de `catalog` vers `dataflow` (96). C'est **le nœud du découpage** : le catalogue appelle des nœuds. Il faut inverser cette dépendance par un trait que `dataflow` implémente, ou ranger ces appels dans `dataflow`.
2. **`codeindex` ↔ `core`** : 387 contre 9.
3. **`codeindex` ↔ `dataflow`** : 156 de `dataflow` vers `code` et `code_tools`, 19 en retour.
4. **`host` ↔ `core`** (164 contre 4), **`host` ↔ `codeindex`** (149 contre 11, surtout `daemon_host` vers `code_tree`) et **`host` ↔ `dataflow`** (143 contre 1). Chacun n'a qu'un ou deux retours, faciles à couper.
5. Les cycles légers : `ingester`/`codeindex`, `ingester`/`dataflow` et `host`/`ide` (15 contre 13).

## Le code mort

- **Les dépendances candidates inutilisées** : `async-trait`, `log` et `postgres-types` (feature `postgres`). Aucun fichier de `src/` ne les cite, ni par leur nom ni par leurs macros. Un usage par `build.rs` reste à exclure avant de les retirer.
- **Pas encore mesuré** : les fonctions et modules publics sans usage (à relever avec `usages` et `impact` de l'index du code, module par module), les features qu'aucune passe ne joue, et les chemins remplacés par les graphes déclarés. Cela demande un second relevé, plus long, que je propose de confier au même sous-agent avec les outils de l'index. **Aucune estimation de lignes retirables n'est donnée ici sans cette mesure.**

## Le gain attendu à la compilation

Il dépend des relevés `cargo build --timings` que prépare codeparsers, et **je ne le chiffre pas sans eux**. Qualitativement :
- un lot qui ne touche que `host` ou `ide` ne recompilerait plus `gpu` (46 k lignes dont 41 k générées, la plus lourde à compiler par ligne) ;
- il ne recompilerait pas non plus `codeindex`, `ingester` et `postgres` ;
- il recompilerait `dataflow` et `core` seulement s'il les touche.

Le premier gain mesurable viendra de l'extraction de `gpu`.

## L'ordre progressif proposé

1. **`rag3weaver-gpu`** : remettre `lot_memory` dans `core`, sortir les traits d'embarqueur, de reclasseur et d'OCR, puis extraire la pile. Mesurer le gain avec `--timings`, avant et après.
2. **`rag3weaver-postgres`** et **`rag3weaver-ingester`**, des feuilles légères.
3. **`rag3weaver-agent`**, une fois les appels de `agent` vers l'hôte relevés.
4. **Le nœud `core` ↔ `dataflow`** : inverser `catalog` vers `dataflow`. C'est le gros morceau, à concevoir à part.
5. Puis `codeindex`, `backend`, `host` et `ide`.

## Les décisions pour Lucie

1. Ajouter **`rag3weaver-agent`** et **`rag3weaver-backend`** à ton découpage ?
2. Laisser **`dialect`** dans `core` ?
3. Commencer par **`rag3weaver-gpu`**, avec la petite crate d'interfaces ?
4. Confier au sous-agent **le second relevé du code mort**, avec les outils de l'index, avant toute suppression ?

## Ce qui est vérifié, et ce qui ne l'est pas

Vérifié à la main :
- le total de `src/` (317 012 lignes ; le relevé en comptait 314 266, hors de quelques fichiers transverses) ;
- les 41 482 lignes générées ;
- l'absence de `async-trait` dans `src/` ;
- les arêtes de la pile GPU, module par module.

Approximatifs, d'après le relevé lui-même :
- la colonne des features (lue dans `lib.rs` sous des `cfg` multiples) ;
- le rattachement des fichiers `*_tests.rs` à leur module ;
- le compte du module `backend`, qui englobe sans doute les fichiers `backend_*`.

Les tables sont `modules.tsv`, `edges.tsv` et `deps.tsv` du relevé ; je ne les publie pas avec la note.
