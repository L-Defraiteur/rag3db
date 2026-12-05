# Le second relevé du code mort de rag3weaver

*5 décembre 2026. Relevé en lecture seule sur master `ed978f92b0`, fait par un sous-agent avec un comptage de mots par script, puis confirmé par `rg -w` sur tout `extension/rag3weaver` hors `docs/`. Rien n'a été compilé ni modifié. Recoupé à la main : `memory_image` (seule sa ligne `pub mod` le cite), `async-trait`, `log` et `bytes` (cités nulle part), `count_chunks` de `catalog.rs` (sa seule définition). Suite de [l'étude du découpage](02-etude-du-decoupage-du-crate.md).*

## Méthode et limites

- Candidats : tous les `pub` / `pub(crate)` de `src/` hors fichiers de tests (5 680 définitions). Pour chacun, nombre d'occurrences du nom (mot entier) : (a) dans le code de production de `src/` (commentaires `//` ôtés, modules `#[cfg(test)] mod x { … }` et fichiers `tests.rs`/`*_tests.rs` mis à part), (b) dans les tests de `src/`, (c) dans `tests/`, `examples/`, `tty/`, (d) dans tout le reste de l'arbre hors `docs/` (templates .json/.mmd, scripts, ui, wasm, bindings, build.rs…).
- « Mort » = (a)=0, (c)=0, (d)=0. Les `pub use` de `lib.rs` comptent comme usage : une API réexportée n'apparaît donc pas ici (sous-estimation voulue).
- Limites : un nom homonyme d'un autre élément masque un mort (faux négatifs, jamais l'inverse). Les chaînes de mort (A n'est appelé que par B mort) ne sont pas suivies. Les accolades dans des chaînes de caractères peuvent fausser la borne d'un module de tests (peu probable). Les lignes comptent doc + attributs + corps.
- Certitude : **sûr** = le nom n'apparaît nulle part ailleurs que sa définition (et au plus dans des doc-comments), ni dans les tests ; **probable** = seuls les tests du même fichier/module l'appellent (le retrait emporte ces tests) ; **douteux** = appelé par d'autres tests, cadre de test (`cfg(test)`, `set_*`, `inject_*`, `with_*` de constructeurs), ou suit une feature.

## Totaux « retirables »

| Catégorie | Lignes |
|---|---|
| Éléments `pub` sûrs (section 1, 47 éléments) | 334 |
| Module entier `src/memory_image.rs` (section 2, sûr) | 497 |
| Helpers de test morts dans `src/` (section 3, sûr) | 41 |
| **Total « sûr »** | **872** |
| Éléments `pub` probables (section 1, 81 éléments, tests propres non comptés) | 1178 |
| Module entier `src/template_plan.rs` (section 2, probable ; dont ~400 lignes de tests) | 914 |
| **Total « probable »** | **2092** |
| Pour mémoire, douteux (63 éléments, cadres de test et helpers partagés) | 659 |
| Dépendances Cargo.toml mortes (section 5) | 4 lignes de `[dependencies]` + 2 entrées de feature |

## 1. Éléments `pub` sans usage hors définition et tests propres

### 1a. Sûrs : aucun appel nulle part, tests compris (47 éléments, 334 lignes)

Preuve commune : `rg -n -w <nom> .` (hors target, docs, Cargo.lock) ne rend que la définition ; le comptage des tests de `src/`, `tests/`, `examples/` donne 0. Là où le nom apparaît ailleurs, c'est dans un doc-comment (indiqué).

| Chemin:ligne | Élément | Lignes | Preuve |
|---|---|---|---|
| `src/dataflow/migrations.rs:752` | fn `check_reversible` | 30 | 1 occurrence (la définition) |
| `src/daemon/embeddings.rs:1250` | fn `serveur_for_repository` | 28 | 1 occurrence (la définition) |
| `src/burn_multilingual_minilm_embedder.rs:144` | fn `with_max_length` | 22 | cité seulement par des doc-comments du même fichier |
| `src/template.rs:330` | fn `place_entity` | 16 | 1 occurrence ; `place_entity_with` (appelée par `PlaceTemplateNode`, outil `templates/tools/place.mmd`) a remplacé ce relais (voir section 6) |
| `src/bge_m3_embedder.rs:99` | fn `from_local_dir` | 12 | cité seulement par le doc de `from_local_dir_on` |
| `src/agent.rs:1390` | fn `with_resource` | 11 | 1 occurrence (la définition) |
| `src/schema.rs:290` | fn `generate_simple_chunk_table_ddl` | 11 | 1 occurrence (la définition) |
| `src/dataflow/runtime.rs:569` | fn `execute_with_checkpoint_async` | 10 | 1 occurrence (la définition) |
| `src/dataflow/migrations/publication/layers.rs:59` | fn `from_physical` | 9 | 1 occurrence (la définition) |
| `src/filter.rs:708` | fn `is_in` | 8 | 1 occurrence (la définition) |
| `src/filter.rs:753` | fn `contains_str` | 8 | 1 occurrence (la définition) |
| `src/schema.rs:407` | fn `generate_rel_table_ddl` | 8 | 1 occurrence (la définition) |
| `src/workspace_snapshot.rs:48` | fn `default_store` | 8 | 1 occurrence (la définition) |
| `src/dataflow/runtime.rs:435` | fn `subscribe_nodes` | 8 | 1 occurrence (la définition) |
| `src/catalog.rs:11870` | fn `set_fanout` | 7 | 4 occurrences, doc-comments seulement |
| `src/catalog/progress.rs:722` | fn `embedding_rate_for_wait` | 6 | cité seulement par des doc-comments |
| `src/anthropic_llm.rs:224` | fn `with_thinking_display` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:230` | fn `with_limit_side_len` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:235` | fn `with_max_side_limit` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:240` | fn `with_det_thresh` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:245` | fn `with_box_thresh` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:250` | fn `with_unclip_ratio` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:255` | fn `with_max_candidates` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:260` | fn `with_rec_batch` | 5 | 1 occurrence (la définition) |
| `src/burn_ppocr.rs:265` | fn `with_rec_max_ratio` | 5 | 1 occurrence (la définition) |
| `src/commande.rs:63` | fn `sous_tuyau` | 5 | 1 occurrence (la définition) |
| `src/commande.rs:607` | fn `avec_sentinelle` | 5 | 1 occurrence (la définition) |
| `src/decider.rs:240` | fn `with_n_probs` | 5 | 1 occurrence (la définition) |
| `src/gcp_auth.rs:162` | fn `with_scope` | 5 | 1 occurrence (la définition) |
| `src/queries_via.rs:152` | fn `keyword_count` | 5 | 1 occurrence (la définition) |
| `src/dataflow/catalog_read.rs:127` | fn `read_catalog` | 5 | cité seulement dans un doc-comment ; `read_catalog_in` est la voie vivante (section 6) |
| `src/dataflow/code_nodes.rs:377` | fn `with_depth` | 5 | 1 occurrence (la définition) |
| `src/dataflow/graph_tool.rs:1328` | fn `with_async` | 5 | 1 occurrence (la définition) |
| `src/dataflow/graph_tool.rs:1334` | fn `with_on` | 5 | 1 occurrence (la définition) |
| `src/dataflow/node.rs:325` | fn `input_is_open` | 5 | 1 occurrence (la définition) |
| `src/dataflow/node.rs:331` | fn `input_kind` | 5 | 1 occurrence (la définition) |
| `src/dataflow/record.rs:66` | fn `with_retention` | 5 | 1 occurrence (la définition) |
| `src/records.rs:584` | fn `into_relation_record` | 4 | 1 occurrence (la définition) |
| `src/schema.rs:363` | fn `generate_simple_chunk_rel_ddl` | 4 | 1 occurrence (la définition) |
| `src/schema.rs:526` | fn `entity_has_chunks` | 4 | 1 occurrence (la définition) |
| `src/daemon_host/gate.rs:519` | fn `gate_state` | 4 | 1 occurrence (la définition) |
| `src/catalog.rs:92` | fn `est_bon` | 3 | 1 occurrence (la définition) |
| `src/usage_ledger.rs:28` | const `DEFAULT_CURRENCY` | 2 | 1 occurrence (la définition) |
| `src/daemon_host/observed.rs:20` | const `OBSERVED_CONTENT_RULE` | 2 | cité seulement dans un doc-comment du module |
| `src/pont_navigateur/protocole.rs:11` | const `NOM_HOTE` | 2 | 1 occurrence (la définition) |
| `src/usage_ledger.rs:29` | const `DEFAULT_MONTHLY_CAP` | 1 | 1 occurrence (la définition) |
| `src/dataflow/generic_search_nodes.rs:2632` | const `DEFAULT_CANDIDATES` | 1 | 1 occurrence (la définition) |

### 1b. Probables : seuls les tests du même fichier/module l'appellent (81 éléments, 1178 lignes)

Preuve : `rg -n -w <nom>` ne rend que la définition et des lignes sous `#[cfg(test)]` du même fichier (ou son `tests.rs`) ; aucune occurrence en production, ni dans `tests/`, `examples/`, templates, scripts.

| Chemin:ligne | Élément | Lignes | Preuve |
|---|---|---|---|
| `src/llm.rs:1915` | fn `recover_tool_calls` | 141 | tests propres seulement (8 occ. en test) |
| `src/views.rs:305` | fn `cold_files_behind` | 86 | tests propres seulement (2 occ. en test) |
| `src/code.rs:4625` | fn `mentions_sans_definisseur_visible` | 77 | tests propres seulement (1 occ. en test) |
| `src/couches.rs:304` | fn `rapport_des_couches` | 50 | tests propres seulement (1 occ. en test) |
| `src/views.rs:443` | fn `view_state` | 45 | tests propres seulement (6 occ. en test) |
| `src/llm.rs:2068` | fn `repair_arguments_json` | 43 | tests propres seulement (5 occ. en test) |
| `src/fts_handle.rs:899` | fn `open_blob_snapshot` | 41 | tests propres seulement (1 occ. en test) |
| `src/backend.rs:6217` | fn `run_search_program` | 28 | tests propres seulement (1 occ. en test) |
| `src/config.rs:1399` | fn `cost_for` | 25 | tests propres seulement (5 occ. en test) |
| `src/dataflow/graph_tool.rs:943` | fn `new_avec_herites` | 25 | tests propres seulement (1 occ. en test) |
| `src/history_layers.rs:602` | fn `layer_duplicates` | 21 | tests propres seulement (1 occ. en test) |
| `src/search.rs:865` | fn `parent_to_chunk_match` | 21 | tests propres seulement (2 occ. en test) |
| `src/search.rs:887` | fn `chunk_to_parent_match` | 21 | tests propres seulement (2 occ. en test) |
| `src/dataflow/graph_node.rs:192` | fn `alias_input` | 21 | tests propres seulement (3 occ. en test) |
| `src/code.rs:4302` | fn `compter_les_aretes_ambigues` | 20 | tests propres seulement (1 occ. en test) |
| `src/model_source.rs:426` | fn `budget_de_reprise` | 19 | tests propres seulement (7 occ. en test) |
| `src/schema.rs:470` | fn `generate_fts_index_ddl` | 19 | tests propres seulement (4 occ. en test) |
| `src/openai_llm.rs:365` | fn `with_validated_tool_choice` | 18 | tests propres seulement (1 occ. en test) |
| `src/views.rs:414` | fn `with_cold_behind` | 16 | tests propres seulement (2 occ. en test) |
| `src/dataflow/invocation_nodes.rs:342` | fn `validate_declared_operations` | 16 | tests propres seulement (3 occ. en test) |
| `src/dataflow/graph_node.rs:214` | fn `alias_output` | 15 | tests propres seulement (2 occ. en test) |
| `src/code_tree.rs:788` | fn `racine_de_l_atelier` | 13 | tests propres seulement (8 occ. en test) |
| `src/couches.rs:238` | fn `ajouter_une_branche_suivie` | 13 | tests propres seulement (2 occ. en test) |
| `src/couches.rs:280` | fn `couches_du_depot` | 13 | tests propres seulement (6 occ. en test) |
| `src/schema.rs:516` | fn `generate_insert_cypher` | 13 | tests propres seulement (1 occ. en test) |
| `src/build_check.rs:208` | fn `extension_build_id` | 12 | tests propres seulement (5 occ. en test) |
| `src/catalog.rs:9954` | fn `drain_de` | 12 | tests propres seulement (2 occ. en test) |
| `src/suivies.rs:232` | fn `declaration_de_l_ancienne_cle` | 12 | tests propres seulement (1 occ. en test) |
| `src/fts_maintenance.rs:273` | fn `live_count_of` | 11 | tests propres seulement (2 occ. en test) |
| `src/agent.rs:1402` | fn `with_session` | 10 | tests propres seulement (2 occ. en test) |
| `src/anthropic_llm.rs:236` | fn `with_default_fallbacks` | 10 | tests propres seulement (1 occ. en test) |
| `src/events.rs:1034` | fn `subscribe_full` | 10 | tests propres seulement (2 occ. en test) |
| `src/schema.rs:255` | fn `generate_node_table_ddl` | 10 | tests propres seulement (6 occ. en test) |
| `src/schema.rs:458` | fn `generate_vector_index_ddl` | 10 | tests propres seulement (1 occ. en test) |
| `src/views.rs:431` | fn `with_vectors_due` | 10 | tests propres seulement (3 occ. en test) |
| `src/anthropic_llm.rs:246` | fn `with_thinking_binding_drop` | 9 | tests propres seulement (1 occ. en test) |
| `src/connection.rs:367` | type `DbExecuteFn` | 9 | tests propres seulement (2 occ. en test) |
| `src/couches.rs:252` | fn `fermer_une_branche_suivie` | 9 | tests propres seulement (1 occ. en test) |
| `src/cypher_blob_store.rs:106` | fn `ensure_table` | 9 | tests propres seulement (3 occ. en test) |
| `src/openai_llm.rs:375` | fn `with_streamed_tool_arguments` | 9 | tests propres seulement (2 occ. en test) |
| `src/regime.rs:130` | fn `budget_caracteres` | 9 | tests propres seulement (1 occ. en test) |
| `src/anthropic_llm.rs:220` | fn `without_thinking` | 8 | tests propres seulement (1 occ. en test) |
| `src/catalog.rs:6352` | fn `compile_filter_for_vector` | 8 | tests propres seulement (1 occ. en test) |
| `src/events.rs:1117` | fn `across_scopes` | 8 | tests propres seulement (1 occ. en test) |
| `src/regime.rs:166` | fn `carte_embedder` | 8 | tests propres seulement (4 occ. en test) |
| `src/schema.rs:502` | fn `generate_meta_table_ddl` | 8 | tests propres seulement (1 occ. en test) |
| `src/serveur/activation.rs:187` | fn `adresse_retenue` | 8 | tests propres seulement (3 occ. en test) |
| `src/catalog.rs:11462` | fn `resolutions_du_masque` | 7 | tests propres seulement (2 occ. en test) |
| `src/connection.rs:428` | struct `MockConnection` | 7 | tests propres seulement (34 occ. en test) |
| `src/daemon_host/navigateur.rs:375` | fn `end_the_film` | 7 | tests propres seulement (1 occ. en test) |
| `src/dataflow/trace_nodes.rs:747` | fn `iso8601_in` | 7 | tests propres seulement (1 occ. en test) |
| `src/llm.rs:662` | fn `without_reasoning` | 6 | tests propres seulement (1 occ. en test) |
| `src/views.rs:171` | fn `load_stack` | 6 | tests propres seulement (15 occ. en test) |
| `src/dataflow/graph_tool.rs:1488` | fn `validate_arguments` | 6 | tests propres seulement (12 occ. en test) |
| `src/agent.rs:1724` | fn `with_max_iterations` | 5 | tests propres seulement (6 occ. en test) |
| `src/agent.rs:1729` | fn `with_token_budget` | 5 | tests propres seulement (1 occ. en test) |
| `src/code_tree.rs:775` | const `MARQUE_DE_L_ATELIER` | 5 | tests propres seulement (2 occ. en test) |
| `src/openai_llm.rs:388` | fn `with_thoughts` | 5 | tests propres seulement (3 occ. en test) |
| `src/dataflow/checkpoint_store.rs:1250` | fn `mutate_all` | 5 | tests propres seulement (2 occ. en test) |
| `src/catalog.rs:1778` | fn `fts_rebuild_pending` | 4 | tests propres seulement (1 occ. en test) |
| `src/catalog.rs:4114` | fn `indexed_tree_of_layer` | 4 | tests propres seulement (2 occ. en test) |
| `src/chunker.rs:131` | fn `with_counter` | 4 | tests propres seulement (1 occ. en test) |
| `src/claude_code_hook.rs:819` | fn `cles_livrees` | 4 | tests propres seulement (3 occ. en test) |
| `src/code.rs:4320` | fn `note_aretes_ambigues` | 4 | tests propres seulement (1 occ. en test) |
| `src/code.rs:4325` | fn `aretes_ambigues_notees` | 4 | tests propres seulement (1 occ. en test) |
| `src/commande.rs:1117` | fn `avec_plafond_journal` | 4 | tests propres seulement (2 occ. en test) |
| `src/connection.rs:440` | fn `qui_echoue_sur` | 4 | tests propres seulement (3 occ. en test) |
| `src/llm.rs:1890` | const `MAX_RECOVERED_CALLS` | 4 | tests propres seulement (5 occ. en test) |
| `src/node_id_cache.rs:54` | fn `to_id_string` | 4 | tests propres seulement (2 occ. en test) |
| `src/tools.rs:159` | fn `tool_defs_openai` | 4 | tests propres seulement (2 occ. en test) |
| `src/daemon_host/navigateur.rs:294` | fn `launch_own` | 4 | tests propres seulement (2 occ. en test) |
| `src/dataflow/graph.rs:364` | fn `node_names` | 4 | tests propres seulement (7 occ. en test) |
| `src/dataflow/node_factories.rs:1821` | const `BUILTIN_NODE_COUNT` | 4 | tests propres seulement (8 occ. en test) |
| `src/dataflow/reactor.rs:260` | fn `topics_of` | 4 | tests propres seulement (1 occ. en test) |
| `src/dataflow/run_nodes.rs:528` | fn `fin_en_fond` | 4 | tests propres seulement (1 occ. en test) |
| `src/dataflow/trace_nodes.rs:742` | fn `local_day_range` | 4 | tests propres seulement (6 occ. en test) |
| `src/code.rs:4293` | const `AMBIGUOUS_EDGES_KEY` | 3 | tests propres seulement (3 occ. en test) |
| `src/connection.rs:69` | fn `num_rows` | 3 | tests propres seulement (7 occ. en test) |
| `src/ocr.rs:185` | fn `with_lines` | 3 | tests propres seulement (3 occ. en test) |
| `src/code.rs:4295` | const `MANIFESTS_KEY` | 2 | tests propres seulement (3 occ. en test) |
| `src/embedder.rs:1236` | const `AREA_DEFAUT` | 2 | tests propres seulement (3 occ. en test) |

### 1c. Douteux : appelés par d'autres tests, cadres de test ou features (63 éléments, 659 lignes)

Ce sont surtout des prises de test (`set_*`, `inject_*`, `hold_*`, `with_*` qui posent un faux), ou des helpers de test publics partagés (`documents/fixture.rs`). Ils ne sont pas du code mort au sens strict : les retirer casse des tests. À ne retirer qu'avec la suite qui les emploie.

| Chemin:ligne | Élément | Lignes | Preuve / raison du doute |
|---|---|---|---|
| `src/documents/fixture.rs:217` | fn `dirty_shop` | 75 | appelé par 1 autre(s) fichier(s) de test |
| `src/dataflow/migrations/physical_index.rs:918` | fn `prepare_initial_batch` | 63 | appelé par 1 autre(s) fichier(s) de test |
| `src/dataflow/migrations/physical_index.rs:1359` | fn `recover_initial_batch` | 43 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host/card.rs:53` | fn `close_card` | 27 | appelé par 3 autre(s) fichier(s) de test |
| `src/dataflow/foreach_node.rs:74` | fn `resoudre_les_sous_graphes` | 23 | appelé par 1 autre(s) fichier(s) de test |
| `src/dataflow/migrations/plan.rs:125` | fn `qualify_storage` | 19 | appelé par 1 autre(s) fichier(s) de test |
| `src/code_sync.rs:1900` | fn `preparer_par_generations` | 17 | gabarit `#[cfg(test)]` |
| `src/rag3db_connection.rs:1147` | fn `wait_writer_released` | 17 | gabarit `#[cfg(test)]`; appelé par 1 autre(s) fichier(s) de test |
| `src/code_tree.rs:878` | fn `data_roots_with` | 16 | appelé par 1 autre(s) fichier(s) de test |
| `src/code_tree.rs:866` | struct `DataRoots` | 15 | appelé par 1 autre(s) fichier(s) de test |
| `src/pdf.rs:92` | fn `page_fills` | 15 | gabarit `#[cfg(test)]`; appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1097` | fn `attendre_l_ecriture_des_vues` | 13 | appelé par 4 autre(s) fichier(s) de test |
| `src/dataflow/background.rs:637` | fn `for_another_thread` | 12 | appelé par 1 autre(s) fichier(s) de test |
| `src/dataflow/reactor.rs:444` | fn `wait_runs` | 12 | appelé par 1 autre(s) fichier(s) de test |
| `src/documents/fixture.rs:199` | fn `ods_mixed` | 12 | appelé par 1 autre(s) fichier(s) de test |
| `src/embedder.rs:297` | fn `dual_qui_note` | 11 | gabarit `#[cfg(all(test, feature = "rag3db-native"))]` |
| `src/embedder.rs:309` | fn `creux_qui_note` | 11 | gabarit `#[cfg(all(test, feature = "rag3db-native"))]` |
| `src/daemon_host/card.rs:37` | fn `card_state` | 10 | appelé par 2 autre(s) fichier(s) de test |
| `src/dataflow/run_nodes.rs:517` | fn `tuer_en_fond` | 10 | appelé par 1 autre(s) fichier(s) de test |
| `src/catalog.rs:10953` | fn `inject_release_fault` | 9 | prise de test nommée `inject_release_fault` |
| `src/infra/systemd_read.rs:184` | fn `parse_env_file` | 9 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1084` | fn `hold_view_watch_window` | 8 | gabarit `#[cfg(test)]`; appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1817` | fn `view_follower_rewrites` | 8 | gabarit `#[cfg(feature = "code")]`; appelé par 1 autre(s) fichier(s) de test |
| `src/catalog.rs:5884` | fn `fts_handles_in` | 7 | appelé par 1 autre(s) fichier(s) de test |
| `src/catalog.rs:11594` | fn `poser_la_regle_des_non_candidats` | 7 | gabarit `#[cfg(all(test, feature = "code"))]`; appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1075` | fn `hold_view_writes` | 7 | gabarit `#[cfg(test)]` |
| `src/ide.rs:350` | fn `taire_les_abonnes` | 7 | appelé par 1 autre(s) fichier(s) de test |
| `src/rag3db_connection.rs:1165` | fn `registered_writer` | 7 | gabarit `#[cfg(test)]`; appelé par 1 autre(s) fichier(s) de test |
| `src/read_pool.rs:208` | fn `rompre_sur_une_base_a_rouvrir` | 7 | gabarit `#[cfg(all(test, feature = "rag3db-native", feature` |
| `src/dataflow/runtime.rs:423` | fn `forcing_concurrent` | 7 | gabarit `#[cfg(test)]`; appelé par 2 autre(s) fichier(s) de test |
| `src/agent.rs:1182` | fn `with_ports` | 6 | appelé par 1 autre(s) fichier(s) de test |
| `src/backend_schedules.rs:164` | fn `mount_schedules` | 6 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:956` | fn `with_browser_socket` | 6 | appelé par 2 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1809` | fn `view_follower_turns` | 6 | gabarit `#[cfg(feature = "code")]`; appelé par 1 autre(s) fichier(s) de test |
| `src/propositions.rs:115` | fn `hold_for_a_test` | 6 | gabarit `#[cfg(all(test, feature = "daemon", feature = "rag`; appelé par 1 autre(s) fichier(s) de test |
| `src/read_pool.rs:200` | fn `rompre_les_prochaines` | 6 | gabarit `#[cfg(all(test, feature = "rag3db-native"))]` |
| `src/backend_schedules.rs:47` | fn `schedule_history` | 5 | appelé par 1 autre(s) fichier(s) de test |
| `src/catalog.rs:10959` | fn `inject_debt_read_fault` | 5 | prise de test nommée `inject_debt_read_fault` |
| `src/catalog.rs:10977` | fn `inject_alter_after_begin` | 5 | prise de test nommée `inject_alter_after_begin` |
| `src/catalog.rs:11602` | fn `fermer_les_poignees_du_plein_texte` | 5 | gabarit `#[cfg(all(test, feature = "code"))]` |
| `src/daemon_host.rs:943` | fn `with_pair_registry` | 5 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1092` | fn `set_views_target_root` | 5 | prise de test nommée `set_views_target_root` |
| `src/rag3db_connection.rs:634` | fn `refuse_next_for_a_changed_schema` | 5 | gabarit `#[cfg(test)]` |
| `src/daemon_host/chat.rs:451` | fn `with_rangeur` | 5 | appelé par 4 autre(s) fichier(s) de test |
| `src/daemon_host/chat.rs:457` | fn `with_modele_nomme` | 5 | appelé par 3 autre(s) fichier(s) de test |
| `src/daemon_host/gate.rs:335` | fn `with_gate_dir` | 5 | appelé par 70 autre(s) fichier(s) de test |
| `src/daemon_host/gate.rs:341` | fn `with_gate_judge` | 5 | appelé par 2 autre(s) fichier(s) de test |
| `src/daemon_host/root_grants.rs:174` | fn `root_grant_for` | 5 | appelé par 2 autre(s) fichier(s) de test |
| `src/daemon_host/teammate.rs:1249` | fn `prompt_for_witnesses` | 5 | gabarit `#[cfg(test)]`; appelé par 4 autre(s) fichier(s) de test |
| `src/daemon_host/thread_progress.rs:11` | fn `with_thread_table` | 5 | appelé par 1 autre(s) fichier(s) de test |
| `src/agent.rs:1734` | fn `gen_options` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/backend.rs:6347` | fn `automatic_reloads` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1069` | fn `set_vues_dir` | 4 | appelé par 7 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1111` | fn `set_espace` | 4 | appelé par 16 autre(s) fichier(s) de test |
| `src/daemon_host.rs:1370` | fn `set_atterrissages` | 4 | prise de test nommée `set_atterrissages` |
| `src/daemon_host.rs:4126` | fn `relacher` | 4 | gabarit `#[cfg(test)]`; appelé par 1 autre(s) fichier(s) de test |
| `src/ide.rs:344` | fn `regler_battement` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/money.rs:267` | fn `times_quantity` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/serve.rs:42` | fn `serve_on` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host/agent_prs.rs:28` | fn `set_gh_program` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/daemon_host/board.rs:70` | fn `set_board_copy` | 4 | appelé par 1 autre(s) fichier(s) de test |
| `src/dataflow/migrations/publication/layers.rs:53` | fn `from_publication` | 3 | appelé par 1 autre(s) fichier(s) de test |
| `src/documents/fixture.rs:9` | const `PHOTO` | 2 | appelé par 2 autre(s) fichier(s) de test |

## 2. Modules entiers que rien n'appelle hors de leurs tests

Méthode : pour chacun des 183 `mod` de `src/lib.rs`, fichiers de `src/` hors du module, de `tests/`, `examples/`, et reste de l'arbre qui citent le nom (commentaires ôtés).

| Chemin | Lignes | Preuve | Certitude |
|---|---|---|---|
| `src/memory_image.rs` (`pub mod memory_image;` lib.rs:27) | 497 (dont ~100 de tests, `#[cfg(test)]` dès la ligne 398) | `rg -n -w 'memory_image\|MemoryImage'` sur tout l'arbre (src, tests, examples, codeparsers, docparsers, ir, tty, wasm, bindings, ui, templates, scripts, ../../tools) : seule `lib.rs:27` et le fichier lui-même. Le doc dit « codeparsers le remplit » (lot « outils de référence avant l'index », 18 nov.) : rien ne l'appelle. | sûr |
| `src/template_plan.rs` (`pub mod template_plan;` lib.rs:28) | 914 (dont ~400 de tests dès la ligne 514) | Aucun appel dans `src/`, `tests/`, `examples/`, templates, scripts, UI. Seules mentions : `README.md:327` (« The Rust library exposes `template_plan::plan` ») et une phrase d'un jeu de test de parité. API publique documentée mais sans appelant : relève d'une décision produit. | probable |
| `src/bge_m3_embedder.rs` (feature `bge-m3`, lib.rs) | 641 | Seul appelant : `examples/bge_m3_reference.rs` (oracle de parité candle). La feature `bge-m3` n'est dans aucune combinaison de `check_features.sh` ni de `run_e2e.sh`. `from_local_dir` (l. 99) est mort même là (section 1). | douteux (feature + oracle d'exemples) |
| `src/candle_embedder.rs` (feature `candle-embedder`) | 474 | Seuls appelants : 3 `examples/*_reference.rs` / `candle_local.rs`. Feature jamais jouée par un script. `tests/common/mod.rs:5` dit « candle n'apparaît plus dans les E2E : il reste l'oracle de parité » dans les exemples. | douteux |
| `src/postgres_blob_store.rs`, `src/postgres_search_backend.rs` (feature `postgres`) | 176 + 574 | Seul appelant : `tests/e2e_postgres.rs` (suite jouée, `postgres` est dans le jeu de `run_e2e.sh`). Aucun appel de production. | douteux (API de PostgreSQL, suite e2e) |
| `src/relation_directions.rs` | 83 | Appelé par `examples/sens_des_relations.rs` et `tests/sonde_*.rs` seulement. | douteux (sondes) |
| `src/burn_multilingual_minilm_embedder.rs`, `burn_reranker.rs`, `burn_xlmr_reranker.rs`, `burn_ppocr.rs`, `burn_minilm_embedder.rs`, `burn_granite_embedder.rs` | 292 / 194 / 281 / 993 / 209 / 230 | Aucun appel direct de production par nom de module, mais réexportés par `lib.rs` (`pub use`) et construits par `model_source`/`tests/common` ; pas morts. Cités pour mémoire : leurs constructeurs `with_*` morts sont en section 1 (`burn_ppocr.rs` 8 méthodes, 40 lignes). | non mort |

Modules `mod x_tests` / `mod theme_labels_tests` etc. : tous sous `#[cfg(test)]`, hors sujet.

Chaîne probable à vérifier ensuite : si `memory_image` part, rien d'autre n'en dépend ; si `template_plan` part, `crate::lecteur` (importé par lui) garde-t-il d'autres appelants (non vérifié).

## 3. Éléments `#[allow(dead_code)]` et ce qu'ils couvrent

`src/` (11 occurrences hors `cfg_attr`) :

| Chemin:ligne | Couvre | Verdict |
|---|---|---|
| `src/catalog.rs:13997` | `fn count_chunks(body)` dans le module de tests, 6 lignes. `rg -w count_chunks src` : seule la définition (les `count_chunks` de `tests/e2e_drain_unified.rs` et `e2e_undo.rs` sont d'autres fonctions). | mort, sûr, 6 lignes |
| `src/dataflow/search_nodes.rs:489` | `fn make_aggregated_result(...)` dans le module de tests (l. 449+), 32 lignes. Seule occurrence : sa définition. | mort, sûr, 32 lignes |
| `src/dataflow/reactor.rs:537` | `fn _event_marker(_: &Event) {}` « pour la lisibilité des signatures futures » ; `Event` est de toute façon utilisé ailleurs dans le fichier (l. 113, 153, 300). | mort, sûr, 3 lignes |
| `src/backend.rs:9162` | `extension_vector_de_test()` : l'allow est inutile, la fonction a 10 appelants (l. 9146, 9862, 9967…). | allow à retirer, pas la fonction |
| `src/read_pool.rs:95` | champ `a_rouvrir: Arc<AtomicBool>` sous `#[cfg(test)]` (jamais lu). | douteux (prise de test) |
| `src/rag3db_connection.rs:1162` | `struct HeldWriter` sous `#[cfg(test)]` (champs jamais lus, tenus pour leur Drop). | non mort (garde RAII) |
| `src/usage_ledger.rs:542` | champ `File` de `MonthLock` tenu pour le `flock` (Drop). | non mort |
| `src/dataflow/node_registry.rs:504` | champ `value` d'un `FakeNode` de test. | négligeable |
| `src/fts_directory.rs:498` | `cfg_attr(not(rag3db-native), allow(dead_code))` sur `mod phases` (test, rag3db-native seulement). | non mort |
| `src/catalog.rs:426,436,8260,10982,10990,11012,12098`, `src/watch.rs:630`, `src/rag3db_connection.rs:1788`, `src/daemon_host.rs:342,346,447,451,4132`, `src/daemon_host/navigateur.rs:588`, `src/dataflow/…` | 15 `#[cfg_attr(not(feature = "code"), allow(dead_code))]` : éléments qui ne servent que sous la feature `code` ; couverts par le jeu « sans-feature » de `check_features.sh` (`warnings = deny`). | non mort (feature) |
| `src/decider.rs:338`, `src/daemon_host/teammate.rs:2436,2798,2875,3575` | `allow(unused_imports)` / `allow(unused_mut)` selon les features. | non mort |

`tests/` : `tests/common/mod.rs:11` (`#![allow(dead_code)]` sur toute la bibliothèque commune, parce qu'une suite n'emploie qu'une partie) ; `tests/common/fake_sse.rs:7` ; `tests/e2e/main.rs:17` (fichier généré) ; 6 `allow(dead_code)` dans `tests/common/mod.rs` et 4 dans `tests/e2e_lectures.rs` (l. 393, 398, 406, 1567 : `LateRelay`, `late_relay`, `delaying_relay`) ; ~35 `allow(unused_imports)` « employé sous certaines features » dans `tests/e2e_*.rs`. Je n'ai pas vérifié un à un les `allow(dead_code)` de `tests/` (le `#![allow]` global de `common` masque ce qu'aucune suite n'emploie : relevé à faire avec `-W dead_code` sur `tests/common`, hors périmètre sans compiler).

## 4. Features de Cargo.toml

`rg 'feature *= *"<f>"'` dans `src`, `tests`, `build.rs`, `examples`, plus lecture de `scripts/check_features.sh` (jeux : `""`, `daemon`, `rag3db-native,daemon`, `rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres`, ce même jeu + `openai-llm,anthropic-llm`, `rag3db-native,code,daemon,openai-llm`, `rag3db-native,code`, `rag3db-native`, `nect4r:openai-llm,anthropic-llm`) et de `FEATURES_PAR_DEFAUT` de `run_e2e.sh:413` (`rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm`).

| Feature | Usage `cfg(feature=…)` | Jouée par les scripts ? | Remarque |
|---|---|---|---|
| `default = []` | — | — | vide. |
| `wasm-nodes` | 9 (`src/script/wasm.rs`, `script/tests.rs`) | non : ni `check_features.sh`, ni `run_e2e.sh` (seul `scripts/build_wasm_nodes.sh` la cite, en commentaire) | ses tests (`script/tests.rs:366`) ne tournent jamais en passe. Compilation de `wasmi` jamais vérifiée par un jeu. |
| `navigateur` | 120 | `scripts/temoins_navigateur.sh` seulement (`cargo test --lib --features navigateur`) ; absente de `check_features.sh` | joue à la demande. |
| `token-count` | 9 | indirectement (`burn-embedder`) ; jamais seule hors de `candle-embedder`/`bge-m3` | le test `token_count_only_for_chunking` cible justement son absence : joué par le jeu `rag3db-native,code`. |
| `candle-embedder`, `bge-m3` | 15 / 15 | **non** : aucune combinaison de `check_features.sh`, aucune de `run_e2e.sh`. `scripts/*` ne citent `bge-m3` que par des variables d'environnement. | code compilé seulement par les exemples `--features`. Candidat à retrait avec leurs 2 modules (1 115 lignes) ou à ajouter à un jeu. |
| `cuda` | 2 (`candle_embedder.rs:27,39`) | non (`run_e2e.sh` : `--no-cuda` « sans effet ») | dépend de `candle-embedder`, lui-même non joué. |
| `burn-rocm` | 4 (`burn_device.rs`) | non | jamais compilée par un script. |
| `vulkan`, `burn-autotune`, `burn-fusion` | 2 / 1 / 1 (affichage et sélection de backend dans `burn_device.rs`) | oui, via `burn-embedder` qui les active | pas de cfg propre indispensable ; `burn-autotune`/`burn-fusion` ne pilotent qu'un `cfg!` de rapport. |
| `ocr`, `documents`, `pdf` | 4 / 19 / 8 | oui, via `burn-ocr` / `code` | jamais seules. |
| `rag3db-native`, `postgres`, `burn-embedder`, `burn-ocr`, `code`, `daemon`, `openai-llm`, `anthropic-llm` | nombreux | oui | `anthropic-llm` n'a que 4 `cfg` (elle implique `openai-llm`). |

Aucune feature n'est sans `cfg(feature = …)` dans le code : toutes sont référencées. Celles jamais jouées par un script de passe : `wasm-nodes`, `candle-embedder`, `bge-m3`, `cuda`, `burn-rocm`, et `navigateur` (hors `check_features`).

## 5. Dépendances de Cargo.toml qu'aucun fichier ne cite

Méthode : pour chaque dépendance (nom Rust, `-`→`_`), `rg` du chemin `nom::` / `use nom` / `extern crate` dans `src`, `tests`, `examples`, `build.rs`, `tty/src`, et recherche littérale du nom dans tout l'arbre hors `docs/`, `target/`, `Cargo.lock`. Macros (`log!`, `#[async_trait]`, `#[derive(ToSql)]`) cherchées à part.

| Dépendance | Ligne | Preuve | Certitude |
|---|---|---|---|
| `async-trait = "0.1"` | Cargo.toml:45 | `rg 'async_trait\|async-trait'` hors docs : seule la ligne de Cargo.toml. Aucun `#[async_trait]`. Deux documents de `docs/` la disent « utilisée nulle part » (`docs/issues/29-08-2026/03-…md:133`). | sûr |
| `log = "0.4"` | Cargo.toml:177 | Aucun `log::`, `use log`, `log!`/`info!`/`warn!`/`debug!`/`error!` dans `src`, `tests`, `examples`, `build.rs`, `tty`. Le commentaire (Cargo.toml:173) dit « un collecteur de `log` » mais ce collecteur est `env_logger`, lui-même cité (`src/bin/rag3weaver-embeddings.rs:32`, tests). `log` reste en dépendance transitive de `env_logger`. | sûr |
| `postgres-types` (optionnelle, feature `postgres`) | Cargo.toml:258 et 282 | Aucun `postgres_types::` ni `#[derive(ToSql/FromSql)]`. Mais `src/postgres_connection.rs:365` lit `try_get::<_, Option<serde_json::Value>>` : cela exige la feature `with-serde_json-1` de `postgres-types`, activée ici par unification (`tokio-postgres = "0.7"` est déclaré sans elle). Retirer la ligne exige donc de passer `features = ["with-serde_json-1"]` à `tokio-postgres` (les deux crates y gagnent). | douteux : non citée, mais sert par sa feature ; à remplacer par la feature de tokio-postgres, pas à supprimer sèchement |
| `bytes = "1"` (optionnelle, feature `postgres`) | Cargo.toml:259 et 282 | Aucun `bytes::`, `Bytes`, `BytesMut` dans `src/` hors `burn::tensor::Bytes` (autre type) et commentaires. Non listée dans les candidates connues. | sûr |

Autres dépendances examinées (toutes citées) : `async-broadcast` (3 fichiers), `blake3` (5), `text-splitter` (`chunker.rs`), `zstd` (`journal_des_runs.rs`), `serde_norway` (`fichiers_entite.rs`), `rmp-serde` (`dataflow/checkpoint.rs`), `swc_*` (`script/tsx.rs`, `dataflow/clic_tsx.rs`), `ring` (`gcp_auth.rs`), `getrandom`, `wasmi`, `notify`, `globset`, `ignore`, `unicode-normalization`, `strsim`, `rayon` (`record_nodes.rs:2096`), `lopdf` (dev-dependency, `src/pdf.rs:86` sous `cfg(test)`), `async-openai` (dev, `examples/tei_openai.rs` seulement), `reqwest` (dev, exemples et tests), `rag3weaver-tty` (dev, `tty/`, `tests/e2e_tty.rs`). `env_logger` est employé par le binaire `rag3weaver-embeddings` et des tests : à garder.

## 6. Chemins Rust remplacés par des graphes déclarés

Le relevé automatique ne trouve que peu de doubles : les graphes livrés (`templates/tools/*.mmd`, `backends/**/graphs`) sont presque tous implémentés par des nœuds Rust (`PlaceTemplateNode`, nœuds `atelier_*`, `code_nodes`, `search_nodes`…) qui appellent les fonctions de `code_tools.rs`, `glob_listing.rs`, etc. : celles-ci restent vivantes. Candidats trouvés (relevé partiel, à confirmer par lecture) :

| Chemin:ligne | Élément | Lignes | Preuve | Certitude |
|---|---|---|---|---|
| `src/template.rs:330` | `pub fn place_entity` (relais « le JSON devient un `register_entity` ») | 16 | `rg -w place_entity` : définition seule. `place_entity_with` (template.rs:414) est ce qu'appelle `PlaceTemplateNode`, nœud du graphe-outil `templates/tools/place.mmd` (`place["PlaceTemplateNode(template=$template, family=entity, as=$as, patterns=$patterns)"]`). | sûr |
| `src/dataflow/catalog_read.rs:127` | `pub fn read_catalog` (relais vers `read_catalog_in(.., None)`) | 5 | Définition + doc seulement ; les nœuds appellent `read_catalog_in`. | sûr |
| `src/schema.rs:290,363,407,526` | `generate_simple_chunk_table_ddl`, `generate_simple_chunk_rel_ddl`, `generate_rel_table_ddl`, `entity_has_chunks` (DDL d'un index KB « document-level, for BM25 ») | 11+4+8+4 = 27 | Définitions seules ; le chemin de DDL vivant passe par `generate_full_schema` (réexporté) et la dérivation `derived_kb.rs`. | sûr (code mort), lien avec un graphe non établi |
| `src/queries_via.rs:152` | `keyword_count` | 5 | « page des manques » : le nom n'apparaît nulle part ailleurs ; la page est servie par la table `templates/queries/` / nœuds d'`impact`. Lien non confirmé. | douteux (le tout est déjà compté en 1a) |
| `src/search.rs:865,887` `parent_to_chunk_match`, `chunk_to_parent_match` | 42 | Seuls des tests de `catalog.rs` les appellent ; les recherches vivantes sont les graphes `templates/simple_*_search.mmd` et `tools/search*.mmd`. Lien non démontré. | probable (déjà compté en 1b) |

Les doubles Rust/graphe plus gros (par ex. `search.rs resolve_and_enrich_chunked` 84 lignes) ont été trouvés vivants : appelés par la production, donc non retenus.

## Pistes non suivies

- Chaînes de mort (appelant mort → appelés devenant morts) : non calculées.
- `pub(crate)` dans des modules privés et méthodes de trait : non traités (le motif de définition ne couvre que `pub fn/struct/enum/const/static/type/trait`). Un relevé par `cargo` avec `unreachable_pub` ou `-W dead_code` après retrait, une fois la machine libre, ferait foi.
- `codeparsers/`, `docparsers/`, `ir/`, `tty/` : sous-crates, hors relevé.
