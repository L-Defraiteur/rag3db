# Lecture par la vue découverte et recherche limitée au diff : deux rouges produit

## Verdict borné

Suite du rapport05 (découverte qualifiée, source `d8dacab0fe`). Deux maillons
joués sur luciepc, sous poste CPU/32G/j8, lib épinglée
`rag3db-build-2589c50f…` ; modèle scripté, aucun fournisseur.

- **Maillon 1, lecture par la vue : ROUGE produit, un correctif posé, un
  second défaut arrêté.** B appelle `views {}`, puis `read_file` avec
  `view: {"layer": <le nom rendu par views>}`, sur `src/lib.rs` ligne 7, ligne
  que A a modifiée (`    let common_review_marker = 2;`, base `    0`).
  - Premier défaut (corrigé, `3e8c80d858`) : la porte des vues d'un enfant
    (`daemon_host/chat.rs`, `juger_la_vue`) ne lisait que `view` en chaîne ;
    la forme objet des outils était remplacée par le nom de l'active en chaîne,
    que `parse_view` refuse : « `view` doit être un objet …, pas "backend" ».
  - Second défaut (non corrigé, arrêt) : le `read_file` offert à B est celui
    de l'atelier (`templates/tools/atelier_read_file.mmd`, `LireFichierNode`
    action `read`, servi par l'hôte). Son schéma offert porte `view`, mais le
    backend le refuse avant exécution, le nœud n'étant pas sûr sous instantané
    (`backend.rs`, `snapshot_safe`) : « `view` : l'outil read_file ne lit pas
    sous une vue (il écrit, ou lit hors d'un instantané de lecture) ; appelez-le
    sans `view` ». Le catalogue promet donc ce que l'outil refuse.
- **Maillon 2, recherche limitée au diff : ROUGE, rien n'existe.** Aucun outil
  offert à B ne prend deux révisions ni une restriction de diff. Arrêt après le
  rouge, sans API inventée ni filtre après top-k.

Le témoin de la découverte, vert au rapport05, est désormais rouge parce qu'il
exige aussi la lecture : la découverte et sa garde (views, référence A, portée,
active, worktrees) passent toujours avant l'assertion de lecture.

## Commits (branche `codex/recherche-view-source-05dec`)

| hash | contenu | effet observé |
|---|---|---|
| `5bd450dfdb` | témoin : B lit par la vue découverte (chemin idéal en JSON joué par le faux modèle) | rouge, porte des vues |
| `bc815bcc36` | témoin unitaire : la porte garde une vue objet de l'ensemble, refuse dehors | rouge |
| `3e8c80d858` | correctif de `juger_la_vue` (forme objet, `worktree:` au chemin réel) | témoin unitaire vert |
| `453a460e5c` | témoin : recherche de B limitée aux lignes changées base→tête | — |
| `2f7187773e` | harnais : verdict du diff avant la lecture ; message de l'assertion de lecture | rouge diff sur son assertion |

## Lignes `test result`

Filtres : `shared_pr_view` (+ `a_call_outside_a_childs_views`, + `child`).

- avant correctif, source `5bd450dfdb` (arbre modifié du seul témoin, puis
  commité tel quel) : `test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3755 filtered out; finished in 49.50s`
- rouge A, source `bc815bcc36` : `test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 3754 filtered out; finished in 8.93s`
  (porte : « an object view within the set is kept as asked », left `"refs/heads/master"` ;
  lecture : « pas "backend" »)
- après correctif, source `453a460e5c`, filtre élargi à `child` : `test result: FAILED. 16 passed; 2 failed; 0 ignored; 0 measured; 3739 filtered out; finished in 95.72s`
  (témoin unitaire et autres tests d'enfants verts ; lecture : « ne lit pas sous une vue »)
- passe C, source `2f7187773e` : `test result: FAILED. 1 passed; 2 failed; 0 ignored; 0 measured; 3754 filtered out; finished in 8.06s`
  - porte : ok ;
  - découverte + lecture : rouge, « ne lit pas sous une vue » ;
  - diff : rouge sur son assertion, « no tool offered to B restricts a search
    to the lines changed between two explicit revisions (base 622aef8b…,
    head cf64cc7a…); the term is on head lines [7, 8] (changed) and [2, 3]
    (outside the diff) ».

Observé à la passe C : arguments de B
`{"path":"src/lib.rs","offset":7,"length":1,"view":{"layer":"worktree:…/05-12-2026-pr-review"}}`,
sélection active de B inchangée (`backend`, ensemble backend + couche A),
worktrees identiques avant/après.

## Chemin idéal

`extension/rag3weaver/tests/agent-paths/a_parent_agent_discovers_an_existing_authorized_pr_view_before_diff_search.json`,
joué par le faux modèle (`ideal()`, `the_path()`, `bind()` du témoin). Pas :
`views {}` puis `read_file` sous la vue découverte (`{"$discovered": "views"}`),
puis la réponse. Le pas de recherche limitée au diff est décrit sous `missing`,
pas déclaré tant que le produit ne l'offre pas.

## Ce qui manque, et où cela devrait vivre (non inventé ici)

1. **Lecture sous une vue par le `read_file` de l'atelier.** `LireFichierNode`
   (`src/dataflow/fichier_nodes.rs`) lit par `WorktreeHost::read`, sans vue.
   Il faudrait que la vue de l'appel (`CALL_VIEW`) aille jusqu'au `read_file`
   du backend de code du worktree (`templates/tools/read.mmd`), qui sait lire
   une couche, et que le nœud soit déclaré sûr sous instantané pour l'action
   `read`. Ou bien retirer `view` du schéma de ce `read_file`. C'est un choix
   de conception (quelle source sert un chemin relatif sous une vue d'un autre
   backend) : à décider avec Lucie, comme pour `glob` le 2 décembre.
2. **Restriction aux lignes changées entre deux révisions.** Rien dans
   `search_code`, `grep_files`, `search_in_files`, `list_files` ; les couches
   (`history_layers.rs`) tiennent les fichiers changés depuis la fourche, au
   grain du fichier, pas de la ligne ; `GET /views/diff` rend le non-poussé
   d'une vue, pas un diff base/tête, et n'est pas un outil du modèle. Place
   naturelle : un paramètre de vue `{base, head}` résolu par l'hôte en plages
   (chemin, lignes) et posé comme condition de filtre AVANT le top-k dans la
   recherche (`filter_condition` des SearchOptions), pour `search_code` et
   `grep_files`. À concevoir ; pas de schéma posé ici.

## Reste et à vérifier

- `juger_la_vue` insère toujours l'active en **chaîne** quand l'appel ne nomme
  pas de vue ; `parse_view` refuse une chaîne. Un appel sans vue d'un enfant à
  vues pourrait donc être refusé. Non joué ici ; à vérifier avant d'en faire un
  ticket.
- `check_features.sh` sur la tête de cette note : voir le ticket parent.

## Preuves (luciepc)

`/home/lucied/.cache/rag3weaver-build/recherche/` :
`pr-view-read-step1-20261205-111118`, `pr-view-read-redA-20261205-113425`,
`pr-view-read-fixB-20261205-120328`, `pr-view-read-passC-20261205-123221`
(chacun : `source.txt`, `status.txt`, `lib.txt`, `test.log`, `observed.json`,
`observed.json.diff.json` quand le témoin du diff a tourné). Rien n'a été
purgé ; les preuves du rapport05 restent intactes.
