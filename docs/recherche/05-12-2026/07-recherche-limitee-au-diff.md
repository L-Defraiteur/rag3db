# La recherche limitée au diff : note de conception

5 décembre 2026. Une note, sans code. Elle répond au ticket
`recherche/tickets/2026-12-05-la-recherche-limitee-au-diff-n-existe-pas.md`, dont le témoin rouge est le point de départ
du lot qui la fera.

## Le besoin

Un agent B relit la PR d'un agent A. Il trouve sa vue (`views {}`) et lit ses fichiers par elle (`read_file` sous `view`).
Il veut ensuite chercher **dans les seules lignes que la PR change** : « où la PR touche-t-elle à `common_review_marker` ? ».
Une occurrence du même terme hors du diff ne doit pas sortir, et ne doit pas non plus prendre la place d'un résultat du
diff.

## Ce qui existe (relevé du 5 décembre 2026)

- **Le filtre avant le top-k existe.** `SearchOptions.filter_condition` (`src/search.rs`) est composé par
  `SearchSourceNode` (`src/dataflow/generic_search_nodes.rs`) avant tout signal. Le plein texte le résout en ids
  admis, le vectoriel en Cypher sur l'entité, et chaque signal coupe ensuite à son budget. La coupe finale est
  `PaginateNode`, après la fusion. C'est la place voulue.
- **Les champs sont là.** `Scope` déclare `file_path`, `start_line` et `end_line` (`src/code.rs`, `scope_config`).
  `FilterOp` a `In`, `Lte`, `Gte`, `Between`, et `FilterCondition` a `Must`, `Should` et `MustNot`. Les générations
  composent déjà un masque de visibilité par plages et ensembles (`src/generations.rs`) : le précédent existe.
- **Le diff en plages n'existe pas.** `history_layers.rs` connaît les fichiers changés (`--name-only`), et
  `GET /views/diff` rend un numstat et un patch brut du non-poussé. Rien ne lit les en-têtes `@@`.
- **`grep_files` ne passe pas par l'index.** Il parcourt `source.list()`, lit chaque fichier et compte ses lignes
  trouvées avant de couper à `max_results` (`src/code_tools.rs`, `grep_files`). Seuls `path_prefix` et `extension`
  restreignent avant la coupe.
- **Deux trous à fermer en même temps.**
  - Le mode balayage (`ScanFilesNode`) n'applique que `portee`, pas `filter_condition`.
  - Sur une cible non projetée, un filtre qui ne se compile pas ne fait qu'un avertissement (« résultats NON
    restreints ») : la recherche s'élargit en silence.

## La forme

### L'appel

La restriction vit dans **l'objet vue de l'appel** : `view: {layer, rank?, base?, head?}`. `base` et `head` vont
ensemble, l'un sans l'autre est refusé en le nommant. La poignée d'index (`index:<source>@<couche>[#<rang>]`, l'étude de
tty) ne les porte pas : elle reste un pointeur stable, et base et tête sont propres à la question.

`parse_view` accepte les deux clés ; `ViewRequest` gagne `diff: Option<(String, String)>`.

### La résolution, par l'hôte

L'hôte résout `{base, head}` dans le dépôt de la couche (le worktree de `worktree:<chemin>`, sinon la racine du
backend) :

1. `git rev-parse --verify <base>^{commit}` et `<head>^{commit}` : un nom inconnu est refusé en le nommant.
2. **La tête doit être ce que l'index lit.** Sous `worktree:`, la tête du worktree doit valoir `head`, sinon refus :
   « la vue lit `<sha court>`, pas `<head>` ». Chercher dans le diff d'une tête que l'index ne tient pas rendrait des
   lignes d'un autre texte.
3. `git diff -U0 --no-color -M <base> <head>`, en lecture seule. Les en-têtes `@@ -a,b +c,d @@` donnent, côté tête, les
   plages `(chemin, c, c+d-1)` des lignes ajoutées ou changées. Un fichier renommé prend son chemin de tête. Un fichier
   supprimé n'a pas de plage.
4. **Les lignes retirées** (`d = 0`) n'existent pas dans la tête. Elles ne sont pas cherchables, et la réponse les
   compte : « 3 passages retirés, hors de la recherche ».

La fonction est pure sur le texte du diff : `diff_ranges(patch: &str) -> Vec<(String, u32, u32)>`, testée à part. Le
lot l'expose aussi à `GET /views/diff`, qui aujourd'hui rend le patch brut.

### Dans `search_code`

Les plages deviennent une condition **avant** le top-k, composée en `Must` avec le reste, comme `portee` :

```
Must[ Should[ Must[ file_path = p,
                    Should[ Must[start_line <= fin, end_line >= début] ... ] ] ... ] ]
```

Un scope est retenu s'il **chevauche** une plage du diff. Le grain est le scope, pas la ligne : un scope de cent
lignes qui contient une ligne changée sort entier. Le rendu marque alors, dans la fenêtre du résultat, les lignes qui
sont dans le diff, pour que l'agent voie où est le changement.

Trois exigences :

- **Un filtre de diff qui ne se compile pas abandonne l'appel**, sur toute cible, projetée ou non. L'avertissement
  « résultats NON restreints » est exclu ici : une restriction qui s'élargit en silence ment.
- **Le balayage applique les plages**, ou il est refusé sous une vue à diff. Une recherche avant tout index ne doit
  pas rendre des fichiers hors du diff.
- **Une borne sur le nombre de plages** (par exemple 2 000), au-delà refusée en le disant : « le diff a 5 400 passages ;
  restreignez par `scope` ou par chemin ». Jamais une troncature des plages, qui ferait un diff partiel.

### Dans `grep_files`

`GrepOptions` gagne les plages, triées par chemin. La boucle saute un fichier sans plage avant de le lire. Une ligne
trouvée hors de toute plage n'est pas comptée : le test se fait avant `total_found += 1`, donc avant la coupe à
`max_results`. Ici le grain est la ligne.

### La réponse

Chaque réponse sous une vue à diff porte, en plus de `view` :
`"diff": {"base": "<sha>", "head": "<sha>", "files": n, "ranges": m, "removed": k}`. L'agent sait ce qui a été cherché.

## Les témoins

1. **Le rouge de départ** : `a_parent_agent_restricts_a_search_to_the_lines_changed_between_base_and_head`, gardé par le
   ticket (`codex/recherche-view-source-05dec` @ `7f2e62fd13`). Le terme est en lignes 7-8 de la tête (changées) et en
   lignes 2-3 (hors du diff) ; seules 7-8 doivent sortir.
2. `diff_ranges` sur des patchs écrits à la main :
   - un ajout pur ;
   - une modification ;
   - une suppression pure ;
   - un renommage avec changement ;
   - un fichier supprimé ;
   - un fichier binaire.
3. Le contrôle du top-k. Le corpus porte beaucoup d'occurrences du terme hors du diff et une seule dedans, avec
   `limit: 1`. La seule du diff doit sortir : un filtre après la coupe la perdrait.
4. Un filtre de diff incompilable abandonne l'appel, sur une cible non projetée.
5. Une tête de vue différente de `head` est refusée en nommant les deux.
6. `grep_files` sous diff : une ligne trouvée hors de toute plage n'est ni rendue ni comptée.

## Questions ouvertes

- **La tête hors du worktree.** Si `head` n'est la tête d'aucun worktree indexé, faut-il ouvrir une vue sur `head`
  (`open_view` avec `base`, le point 5 de l'étude de tty) ? Je propose : refuser, et dire de l'ouvrir. Une recherche
  ne crée pas de worktree.
- **Le grain du scope.** Un scope qui chevauche le diff sort entier. Si les relectures montrent que c'est trop large, le
  lot suivant peut filtrer au grain du fragment (chunk), dont les lignes sont connues. Ce lot garde le scope.
