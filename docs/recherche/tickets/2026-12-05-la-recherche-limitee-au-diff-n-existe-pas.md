# La recherche limitée au diff n'existe pas

- **État** : ouvert
- **Famille** : produit
- **Gravité** : bloquant pour relire une PR par ses seules lignes changées ; la lecture par la vue et la recherche sur la vue entière marchent.
- **Atteignable en service** : oui, un agent qui relit le worktree de PR d'un autre agent.
- **Touche rag3weaver** : oui (vues, recherche du code, filtres avant le top-k).
- **Pour** : recherche.
- **Signalé par** : Lucie, reprise du 5 décembre 2026 relayée par c7 ; né du ticket fermé `closed/2026-12-05-reutiliser-une-vue-de-pr-depuis-le-parent-et-restreindre-au-diff.md`.

## Ce qui manque

Un agent B qui relit la PR d'un agent A trouve sa vue (`views {}`) et lit ses fichiers par elle (`read_file` sous
`view`). Il ne peut pas limiter une recherche aux lignes changées entre deux révisions explicites : aucun outil offert
(`search_code`, `grep_files`, `search_in_files`, `list_files`) ne prend une base et une tête.

- Les couches (`history_layers.rs`) tiennent les fichiers changés depuis la fourche, au grain du fichier, pas de la
  ligne.
- `GET /views/diff` rend le non-poussé d'une vue, pas un diff base/tête, et n'est pas un outil du modèle.

## La forme convenue (c7, 5 décembre 2026)

- La restriction vit dans **l'objet vue de l'appel**, pas dans la poignée d'index : `view: {layer, rank?, base?, head?}`.
  La poignée reste un pointeur stable ; base et tête sont propres à la question.
- **L'hôte résout** `{base, head}` en plages `(chemin, lignes)` de la tête.
- Les plages sont posées en **condition de filtre avant le top-k** (`filter_condition` des SearchOptions), jamais en
  filtre après : une occurrence du même terme hors du diff ne doit ni sortir ni prendre la place d'un résultat du diff.
- Pour `search_code` et `grep_files` d'abord.

La note de conception, sans code, reste à écrire.

## Le rouge de départ

Le témoin `a_parent_agent_restricts_a_search_to_the_lines_changed_between_base_and_head` est sorti du lot de la lecture
par la vue (master n'a pas de témoin rouge, ni de `#[ignore]`). Il vit à la tête `7f2e62fd13` de la branche
`codex/recherche-view-source-05dec`, dans `extension/rag3weaver/src/daemon_host/shared_pr_view_tests.rs` : une fonction
de trois lignes qui appelle `shared_pr_review(true)`. Le harnais `shared_pr_review` et ses aides (`takes_revisions`,
`changed_head_lines`) sont restés sur master avec le témoin de lecture. Le lot qui fera la recherche limitée au diff le
remet tel quel et part de son rouge.

Rouge observé à luciepc le 5 décembre 2026, source `7f2e62fd13`, preuves
`~/.cache/rag3weaver-build/recherche/p5-route2-20261205-143407/` : « no tool offered to B restricts a search to the
lines changed between two explicit revisions (base …, head …); the term is on head lines [7, 8] (changed) and [2, 3]
(outside the diff) ».

Le chemin idéal de l'agent range ce pas sous `awaits` :
`extension/rag3weaver/tests/agent-paths/a_parent_agent_discovers_an_existing_authorized_pr_view_before_diff_search.json`.
