# Map of `src/`

`rag3weaver` is a RAG pipeline orchestrator built on the rag3db graph database. A catalogue stores entities and relations, chunks and embeds text, and searches it with vectors, BM25 and sparse signals. A dataflow engine runs declared graphs of nodes. On top of that sit declared backends (a manifest, schemas, graph tools), a host process that serves many backends, agents, and an IDE.

`src/` holds about 234 top-level entries: one `.rs` file or one folder per module, declared in `lib.rs`. This map groups them by the part of the system they belong to, not by file name. The parts match the crates the code is planned to be split into: core, dataflow, host, ide, terminal, ingester, codeindex, postgres, gpu, agent and backend.

How to read each entry: `name (N lines)` is the module, with its tests when they sit in the same file or in a folder of the same name. A folder is named when the module has one. Most modules sit behind a Cargo feature declared in `lib.rs` (`rag3db-native`, `code`, `daemon`, `burn-embedder`, `postgres`, `documents`, and so on); the features are not repeated here except where they define a part. The doc comments are mostly in French, with some in English; the sentences below follow them.

Contents: [core](#core) · [dataflow](#dataflow) · [backend](#backend) · [agent](#agent) · [host](#host) · [ide](#ide) · [terminal](#terminal) · [ingester](#ingester) · [codeindex](#codeindex) · [postgres](#postgres) · [gpu](#gpu) · [binaries](#binaries-srcbin) · [tests](#where-the-tests-are) · [outside `src/`](#not-in-src)

## core

The catalogue and its storage. A `Catalog` assembles the database connection, the embedder, the write queue and the event bus. Around it are the configuration types, schema generation, chunking, hybrid search, the full-text layer (lucivy), the layered generations that give a branch or a worktree its own view of the rows, and the SQL/Cypher dialect abstraction (`dialect`, listed here).

- `catalog/` (20011 lines, with `catalog.rs`): the CRUD facade that assembles all pipeline components and is the main entry point. Sub-files: `aside`, `metadata`, `progress`, `retard`, `synchronisation`, and tests for shared text, one sync per write and orphan sessions.
- `catalog_threads` (90 lines): the background threads of a catalogue (background indexing, full-text rebuild) registered with one stop registry, read between two batches.
- `config` (2410 lines): catalogue configuration structures (`CatalogConfig`, `EntityConfig`), accepting camelCase and snake_case keys.
- `schema` (1242 lines): pure functions that turn a catalogue configuration into Cypher DDL.
- `validator` (508 lines): validates a `CatalogConfig` before schema creation.
- `json_schema` (684 lines): explicit JSON Schema to native rag3db payload types; a storage mapping, not a full validator.
- `entity_evolution` (177 lines): the rule that an entity may evolve without loss; removing, renaming or retyping a field that has records is refused with its reason.
- `dialect` (5481 lines): the `SchemaDialect` trait that generates DDL and DML for a database backend, with implementations for rag3db (Cypher) and PostgreSQL (SQL).
- `connection` (851 lines): the `DbConnection` trait and value types, so the pipeline runs Cypher without depending on a driver; `connection/lifecycle.rs` is a sub-file.
- `rag3db_connection` (1794 lines): the native connection, embedding the rag3db C++ engine in-process.
- `rag3db_search_backend` (481 lines): the `SearchBackend` implementation for rag3db (Cypher, vector index calls).
- `search_backend` (310 lines): the `SearchBackend` trait over database-specific search operations (vector similarity, offset resolution, enrichment).
- `search` (4134 lines): hybrid search, vector similarity plus BM25 plus sparse vectors with fusion; the free functions the search graph nodes call.
- `search_strategy` (83 lines): `SearchStrategy` config and expansion rules, used to build the strategy graph.
- `filter` (1661 lines): the filter parser that generates parameterised WHERE clauses from filter maps, independent of the backend through `SchemaDialect`.
- `fusion` (188 lines): a three-way merge with no I/O, where an absence stays distinct from a null value.
- `reranker` (128 lines): the reranking trait, one score per (query, passage) pair, after fusion and before pagination, with callback and mock rerankers.
- `jaro` (262 lines): Jaro and Jaro-Winkler, to order a vertex list that an index returned wide.
- `sparse_index` (64 lines): the sparse vector type used by sparse embedders.
- `embedder` (1433 lines): the `Embedder` trait and error types; the library has no ML dependency of its own.
- `embedder_check` (353 lines): the embedder checks itself at start against a reference, after an iGPU computed wrong vectors without error.
- `embedding_choice` (291 lines): which model to start with, the first-index heuristic (granite-278m by default, granite-107m under two triggers).
- `embedding_storage` (239 lines): where a model's vectors live, the column, the freshness marker and the index.
- `shared_text` (218 lines): the vector of a text shared by its chunks, in a `<E>_Text` table keyed by text hash.
- `chunker` (954 lines): text chunking with overlap and line-number tracking.
- `tokens` (169 lines): the token bound of a chunk, set by the smallest embedder of the base.
- `hash` (42 lines): blake3 content hashing for deduplication.
- `uuid` (143 lines): deterministic UUID generation (HASHSAFE) from content.
- `node_id_cache` (196 lines): a cache from entity UUIDs to rag3db internal node ids.
- `records` (941 lines): the record types that flow through the ingestion graph.
- `refs` (603 lines): awaitable references for entities and relations (a consumer and a producer side).
- `events` (1421 lines): the typed event bus (`Event` enum, several topics on one bus).
- `ecritures` (123 lines): the write journal of a drain.
- `plan` (877 lines): runs a graph of shapes (`rag3weaver_ir::Plan`) handed whole to the dialect.
- `template_plan` (914 lines): template plans on given snapshots; no acquisition, no application; a success validates the declarations only.
- `couches` (755 lines): the link from branch to layer, a declared set of tracked branches per repository.
- `suivies` (1941 lines): the tracked sources, what a repository indexes in layers, declared by one generic object (git selector: branch, ref pattern, worktree, commit, tasks).
- `generations` (490 lines): row visibility by generation; a layered table carries `_couche` and `_depuis`.
- `views` (806 lines): a view is named `(layer, rank)` and the loader reads its chain of generations into a read stack.
- `read_view` (1010 lines): what a tool read asks of the catalogue, taken without its mutex.
- `read_pool` (663 lines): one snapshot per tool call, on a pool of read connections.
- `fts_handle` (1040 lines): full-text search through lucivy's `ShardedHandle`, with the index on a `BlobStore`.
- `fts_directory` (565 lines): the full text in files beside the database, with one `fsync` per generation.
- `fts_maintenance` (443 lines): the host's maintenance of a table's full text, a census with a token, then purge and compaction.
- `fts_tampon` (125 lines): the full text of a batch, buffered until COMMIT.
- `buffered_blob_store` (440 lines): a write-back buffer in front of a `BlobStore`, flushed at explicit boundaries.
- `cypher_blob_store` (619 lines): a `BlobStore` backed by rag3db through Cypher on the `_index_blobs` table.
- `marque_d_ecrivain` (188 lines): the mark of a database's writer (`<base>.ecrivain`), since a rag3db base has one writer.
- `memory_image` (497 lines): the rows an ingestion would write, built without the database.
- `derived_kb` (219 lines): a knowledge base as a derived entity.
- `fichiers_entite` (972 lines): the file mirror of an entity that declares `files` in the manifest.
- `en_tete` (464 lines): the YAML header of an entity file.
- `fautes_de_test` (56 lines): the faults injected by test witnesses, carried by the test's catalogue.
- `disponibilite` (340 lines): what must be ready, the shared vocabulary of writing and reading.
- `scope` (128 lines): native multi-tenancy, `org` times `project`.
- `origin` (526 lines): the origin of a file, what it is named relative to.
- `workspace_path` (184 lines): workspace paths, relative to the root and written with `/`.
- `relation_directions` (82 lines): the two directions of a relation, forward and inverse, as the engine stores them.
- `arbre` (60 lines): a tree of relations as text, the shape of the dependency graph in rendered results.
- `storage_inspection` (670 lines): metadata-only storage admission, with no catalogue initialisation or model access; `observed_metadata.rs` is a sub-file.
- `allocateur` (105 lines): gives back to the system the memory that the glibc allocator keeps after heavy work.

## dataflow

The typed DAG engine. A graph is nodes with typed input and output ports, connected by edges, parsed from Mermaid `.mmd` files. It replaces the round-based search queue. The same engine runs ingestion, search, agent turns, migrations and declared tools.

- `dataflow/` (79115 lines, 123 entries): the engine and its node library. Main sub-parts:
  - the engine: `graph`, `node`, `port`, `node_registry`, `node_factories`, `services`, `runtime/`, `concurrent/` (the concurrent executor), `stream/`, `reactor` (the loop for event-driven graphs), `wiring`, `kinds/`, `lock_order`;
  - graph files and edits: `mermaid` (parser and exporter), `mermaid_edit/`, `graph_node`, `graph_tool` (a whole graph exposed as a tool to an LLM), `scripted_node/`, `rhai_node`, `value_node/`, `table_node/`;
  - persistence and observation: `checkpoint`, `checkpoint_store`, `record`, `report`, `observe`, `trace_nodes`, `turn_trace_node/`, `migrations/`, `migration_nodes`;
  - ingestion nodes: `record_nodes/` (5762 lines), `ingest_node`, `index_nodes`, `reindex_nodes`, `ocr_nodes`, `code_nodes`, `document_nodes/`, `derive_nodes`, `declare_nodes`, `template_nodes`;
  - search and navigation nodes: `search_nodes`, `generic_search_nodes` (4817 lines), `search_chain`, `neighborhood_nodes`, `callers_hop_node`, `usage_nodes`, `links_nodes`, `highlight_nodes`, `render_nodes` (rendering results for a model), `filter_results_node`, `field_weight`, `scan_nodes`, `symbol_navigation_node`, `schema_nodes`;
  - control flow: `foreach_node/`, `repeat_node`, `decide_nodes/` (`Decide` and `Route`), `guard_nodes/`, `step_conditions/`, `collect_node`, `ask_node/`, `listen_node/`, `would_node` (dry-run stand-in), `spawn_nodes/`, `background/`, `run_nodes`, `runs_in_flight`;
  - agent and model nodes: `agent_turn_node`, `llm_nodes`, `call_tool_node/`, `invocation_nodes`, `token_nodes`, `quote_nodes`;
  - editor and files: `clic`, `clic_tsx` (click graphs of declared components), `fichier_nodes`, `worktree_nodes`.
- `backend_nodes` (1297 lines): domain-neutral record operations available to backend graph templates.

## backend

The declarative backend. A backend is a manifest, payload schemas and explicitly exposed graph tools; no domain vocabulary lives in it. This part also holds the templates, the scripting engine, command execution, and declared infrastructure.

- `backend` (18972 lines, with `backend.rs` of 14304 lines and `backend/tests/`): the `Backend` type. It loads a manifest, mounts its graphs and tools, applies declarations, runs reactions and schedules. `backend_schema.rs` orders schema mounting by dependency, and `backend_schedules.rs` holds the tick and the thread of a backend's schedules. Many `backend_*_tests.rs` files sit beside it.
- `backend_tools` (186 lines): the tools of a declared backend given to an agent in the same process, with definitions from `describe()` and execution through `Backend::call`.
- `declare` (614 lines): the agent writes a backend's declarations, a host gesture and never a graph node.
- `lecteur` (475 lines): the reader of declarations, from disk or from an in-memory overlay (to validate without writing).
- `propositions` (335 lines): proposed sets of declarations, validated without writing, kept, then applied or rejected.
- `routes` (367 lines): the routes of a declared backend, one address leads to a controller that is a declared tool.
- `schedules` (660 lines): declared schedules, graphs a backend plays on a timetable.
- `mcp` (550 lines): one MCP server per manifest, exposing the declared tools on stdio.
- `harness` (191 lines): transport-independent validation reports and bounded JSON-to-JSON Rhai (the Rhai branch of `script`).
- `script` (2477 lines): the generic script engine; a script is prepared, then called with a JSON value and returns one. Languages: `rhai`, `typescript` (with `quickjs`, `tsx`, `wasm` sub-files), and helper functions (`fuzzy_functions`, `parse_functions`, `text_functions`, `secrets`).
- `commande` (3143 lines): runs a command without giving away the machine: the door, the facts, the verdict and what the session acquired.
- `template` (897 lines): the template catalogue, what an agent puts down instead of writing it (entities, graphs, components, patterns).
- `builtin_templates` (896 lines): shipped templates designated by name, so installed backends follow the binary.
- `gabarits` (254 lines, test-only): the safety net that checks every shipped template loads, with `gabarits/memoire_decrite.rs`.
- `infra` (1059 lines): infrastructure read, planned and applied by declared nodes; the first piece reads systemd `--user` units (`systemd_read`, `systemd_node`).
- `theme_derivation` (150 lines): derives IDE themes from the `ruche` theme by the same deviations of hue, saturation and value.

## agent

The agent loop and what it needs: model clients, tool definitions, the session, cost metering.

- `agent` (3938 lines): the agent loop; generate, run the requested tools, feed the results back, repeat until the model answers or a bound bites.
- `agent_ports` (864 lines): the loop seen as a graph, with a sub-graph plugged on any of its ports.
- `directory` (677 lines): the session's directory, who is there, under which run, and who reads which thread.
- `session` (533 lines): what is kept from one turn to the next and what we stop paying for (compaction, absorption).
- `postures` (258 lines): the postures of a session, who went quiet, toward whom, and why.
- `work_domain` (574 lines): the work domain, what an agent has in its sight (several repositories, a sub-folder, loose notes).
- `tools` (339 lines): tool definitions for an LLM, generated from the node schemas.
- `bounded_results` (197 lines): a large result never returns whole to an agent; it is replaced by a bounded form and a handle that `read_result` reads.
- `tool_outputs` (181 lines): an output past the bound is kept whole on disk under a handle, which `read_result` reads by line ranges.
- `change_checks` (534 lines): the checks that run on a task's changed files before the change is kept, from a declared table.
- `workspace_snapshot` (395 lines): the snapshot of a task's files and what changed since, so no modification escapes judgement.
- `decider` (536 lines): the decision capability, a text and a closed list of options in, one probability per option out.
- `llm` (2231 lines): the `Llm` trait, streaming text generation, with sinks and test implementations.
- `openai_llm` (3942 lines): a remote `Llm` behind an OpenAI-compatible endpoint (OpenAI, Vertex AI and others); `vertex_refresh_tests.rs` sits inside.
- `anthropic_llm` (1427 lines): a remote `Llm` behind Anthropic's Messages API, with no OpenAI compatibility layer.
- `gcp_auth` (456 lines): Google Cloud OAuth2 tokens for Vertex AI, with no extra crate.
- `model_source` (3945 lines): a model, served or local, the declaration common to every capability and its resolution to a client; `activation.rs` is a sub-file.
- `meter` (314 lines): the counter, what was consumed, in units that are not all tokens.
- `usage_ledger` (1980 lines): the spending ledger and the monthly cap; every declared model call goes through `MeteredLlm`. Tests cover daily caps, tariff tiers and shipped prices.
- `money` (481 lines): exact money, integer minor units of an ISO 4217 currency, never a float.

## host

The daemon host: one process that holds several backends, sessions and the database, with thin clients on the local loop. It also holds the bridges to Claude Code, Codex and the browser.

- `daemon_host/` (59808 lines, 145 entries; `daemon_host.rs` declares 128 sub-modules): the host itself. Main sub-parts:
  - the teammate (the code agent): `teammate/` (4431 lines), `teammate_tools`, `agent_adapters`, `agent_prs`, `agents`, `step_graphs`, `context_rewrite`, `keep_thinking`, `thread_view`, `thread_progress`, `juge` (the session judge), `pair` (pair mode), `model_roles`, `modele_de_tache`;
  - tasks and chat: `taches/`, `chat/` and the `chat_*` files, `turn_start`, `call_questions`, `request_images`, `symboles_cites`, `chemins_cites`, `command_impasse`;
  - approvals and safety: `gate`, `card`, `root_grants/`, `prices`, `trial`, `observed`, `human_entry`, `human_routes`, `user_title`;
  - workspace and files: `worktrees` (2467 lines), `atelier_fichiers` (2410 lines), `land`, `empreintes`, `rangement`, `ide_sur_un_depot`, `ide_par_le_flux`, `invocation/`;
  - journals and views: `journal`, `journal_des_runs`, `run_tree`, `board`, `projects`, `rendez_vous` (declared schedules played by the host), `preferences`;
  - the browser: `navigateur` (the browser witness of the IDE page, 2127 lines), `browser_tools`, `browser_film`, `apercu_a_chaud`, `captures_du_readme`;
  - web tools: `web_fetch`, `web_search`; and `livraison_codex`, `mes_recherches`, `prompts`, `imported_tools`, `created_backend_tools`.
- `daemon` (4159 lines): processes that hold a scarce resource and serve it; `daemon/embeddings.rs` holds a model loaded once, `daemon/db.rs` the database one process may open.
- `daemon_client` (1665 lines): the thin client, an MCP server that owns nothing and talks to the host.
- `daemon_lifecycle` (980 lines): the host's life cycle, `daemon.json`, the local token, and launch by the first client.
- `acces` (185 lines): how a reader reaches the database, by itself or through the relay; it exists only when both the native core and the daemon are built.
- `serveur` (966 lines): start a server and know whether it is already there (embedding daemon, multi-user terminal).
- `serve` (292 lines): a local HTTP server that leads each request to `Backend::route`.
- `public_entry` (537 lines): the host's public entry, `/public/...` for visitors of a public site, without the local token.
- `host_log` (478 lines): the host's journal gives the time and the author of each line.
- `host_stacks` (56 lines, test-only): reads the stacks of a process with gdb for the witnesses.
- `opening_clock` (39 lines): the clock of a backend opening, whose steps are marked on the same thread.
- `login_path` (111 lines): reads the `PATH` of the user's login shell once, so the host's commands find what the terminal finds.
- `canal` (314 lines): the channel, an MCP server on stdio that Claude Code loads as a channel to push the mailbox into a session.
- `claude_code_hook` (3242 lines): the thin command of Claude Code's hooks, which reads the event, talks to the host, and stays quiet without it.
- `claude_code_transcript` (299 lines): the adapter for Claude Code's `.jsonl` transcript, read for what the hooks need.
- `rappel_du_prompt` (347 lines): the recall query of the hooks, drawn from the prompt without a model.
- `mail` (700 lines): the host's mailbox as an agent sees it, `mail send|reply|pending|seen`.
- `codex_threads` (349 lines): Codex threads, read-only discovery, name to UUID, delivery through `codex queue`.
- `pont_navigateur` (1401 lines): the browser bridge, the Rust host of a Chrome extension through Native Messaging; sub-files `pont`, `protocole`, `relai`, `hote_natif`, `ecoute`, `baux`, `cadrage`.
- `http_embedder` (226 lines): dense embeddings over an OpenAI-compatible HTTP contract.
- `tickets` (184 lines): a repository's open tickets for the board, read by a declared table.

## ide

The IDE the host serves: a page that only calls tools the host already serves, the workshop page where one talks to an agent while the backend changes, and the declared UI components.

- `ide` (2414 lines): the IDE served by the host, the page, the token entry, `/ide/call` and the bus stream (`/ide/flux`); `nect4r_relay.rs`, `page.html`, `page.js` and `apercu.html` sit in its folder.
- `atelier` (456 lines): the live page, served by `serve --atelier` under `/_atelier`: chat on the left, the produced page, the touched graph and the journal on the right (`page.html`, `page.js`).
- `components` (2198 lines): interface components declared as nodes (`components/`) and their libraries stored by content (`libs.json`, `.libs/`); sub-files `modules`, `semver`, `a_chaud`.

## terminal

The chat services behind terminal and browser frontends. The terminal client itself is the separate crate in `tty/`.

- `chat` (892 lines): domain-independent chat application services; frontends do not own the agent loop. `chat/output_search_tests.rs` sits inside.

## ingester

Reading documents and turning them into things the catalogue can ingest.

- `documents` (323 lines): documents read for the graphs, where `docparsers` reads a spreadsheet into a typed representation.
- `document_views` (575 lines): bounded views of a document for an agent, so a spreadsheet is navigated without being ingested.
- `readers` (248 lines): how a cell's value reads as a type, from the declared table `documents/readers.json`.
- `spreadsheet` (596 lines): a spreadsheet to write in the intermediate format, written as `.xlsx` or `.csv`.
- `pdf` (483 lines): a PDF from a Typst template and JSON data, in a world of its own with no package and no network.
- `ocr` (280 lines): the `Ocr` trait, an image in and lines of text (with box and confidence) out.
- `ingest_profile` (147 lines): cumulated stopwatches of the ingestion (`RAG3WEAVER_INGEST_PROFILE`).
- `estimate` (658 lines): says what indexing will cost before it starts, the counts, the model, the duration, the confirmation.

## codeindex

Code as a graph (`File`, `Scope`, `Library` and their relations, extracted by `codeparsers`), the tools an agent uses on it, and keeping the index in step with edits and git history. Behind the `code` feature.

- `code` (7012 lines): the code as a graph, persisted by the catalogue's ordinary ingestion path.
- `code_sync` (3096 lines): code on declared synchronisation; the `Scope` entity declares its source and a fine grain (the file).
- `code_tree` (897 lines): `code-tree`, an indexed code tree built by snapshot that follows its edits.
- `code_tools` (2613 lines): `read` and `grep` on a file source, annotated by the graph; `grep_symbols.rs` is a sub-file.
- `code_gabarits` (300 lines): templates (graphs, backends, components, scripted nodes) indexed as code.
- `backend_code` (1466 lines): the code surface of the declarative backend, the manifest's `workspace` key and its per-tool policy.
- `symbol_navigation` (1191 lines): bounded navigation in the index's facts; ranges are line-grained.
- `search_in_files` (714 lines): a full-text search built on the fly over the files an agent names (BM25 fused with a sparse signal).
- `glob_listing` (211 lines): `glob` with the shell's sense of `*` and `**`, paged, counts first.
- `listing` (214 lines): a listing like `ls`, its summary and its page by depth and offset.
- `watch` (1258 lines): the file watch, so the index follows edits made elsewhere.
- `history_layers` (1089 lines): one generation per commit of a tracked branch, written from git objects without a checkout.
- `migration_des_versions` (408 lines): migration 1b, from the old shape of a code base to the versioned shape (`ScopeContent`).
- `manifestes` (968 lines): a repository's manifests, for the provenance of imports (declared dependencies, workspace packages).
- `exclusion` (221 lines): what the code index does not index, declared in the manifest (`workspace.index_exclude`).
- `generated` (189 lines): generated files kept out of indexing, with the reason.
- `queries_via` (220 lines): tests reached by a query (a Cypher string, a `.test` case file) that the call graph does not see.
- `empreinte_de_l_analyse` (144 lines, test-only): the guard that the analysis rules version moves when a batch changes the text, chunking or edges of a scope.
- `source_docs` (48 lines, test-only): checks that each doc comment sits on the item it describes.

## postgres

The PostgreSQL implementation of the storage traits, behind the `postgres` feature.

- `postgres_connection` (603 lines): `PostgresConnection`, implementing `DbConnection` over `tokio-postgres` with `deadpool-postgres` pooling.
- `postgres_blob_store` (175 lines): a `BlobStore` in the `rag3weaver._index_blobs` table.
- `postgres_search_backend` (573 lines): a `SearchBackend` on PostgreSQL and pgvector (`embedding <=> $1`).

## gpu

Local embedders, rerankers and OCR on the burn (wgpu) and candle backends.

- `burn_device` (632 lines): the burn (wgpu) device choice, shared by embedders, rerankers and OCR.
- `bge_m3_embedder` (640 lines): the BGE-M3 dense and sparse embedder on candle.
- `burn_bge_m3_embedder` (504 lines): the same model on burn, with Vulkan or Metal through wgpu.
- `candle_embedder` (473 lines): a local embedder on candle for sentence-transformer models.
- `burn_minilm_embedder` (208 lines): the all-MiniLM-L6-v2 embedder on burn.
- `burn_multilingual_minilm_embedder` (291 lines): the paraphrase-multilingual-MiniLM-L12-v2 embedder on burn.
- `burn_granite_embedder` (229 lines): the Granite 107m and 278m multilingual embedders on burn.
- `burn_reranker` (193 lines): the ms-marco-MiniLM-L-6-v2 cross-encoder reranker on burn.
- `burn_xlmr_reranker` (280 lines): the multilingual XLM-RoBERTa cross-encoder rerankers (mmarco and bge-reranker-v2-m3) on burn.
- `burn_ppocr` (992 lines): PP-OCRv6 tiny on burn, DBNet detection and CTC recognition.
- `lot_memory` (179 lines): bounds the memory of a batch before the call, after a request exceeded a Vulkan single-allocation limit.
- `regime` (838 lines): the work regime, one name for the choices of card, duty cycle and burst length that keep the machine usable.
- `burst` (644 lines): the burst set by duration, not by characters, for a card that the display shares.
- Generated model graphs, `*_onnx` (compiled from `generated/`, not edited): `bge_m3_onnx` (9217 lines), `bge_reranker_v2_m3_onnx` (8144), `granite_107m_onnx` (2420), `granite_278m_onnx` (4408), `minilm_onnx` (2464), `mmarco_mminilm_onnx` (4766), `msmarco_minilm_onnx` (2484), `multilingual_minilm_onnx` (4630), `ppocrv6_tiny_det_onnx` (1401), `ppocrv6_tiny_rec_onnx` (1548). Each is a model translated by `burn-onnx`.

## Other top-level modules

- `build_check` (302 lines): checks that the binary and the engine library come from the same build, through ELF sections; the small `rag3db-check-lib` binary uses it.
- `tests_hygiene` (125 lines, test-only): the rule that no test passes by returning; a skipped e2e must say so through `common::sauter`.
- `lot_judge_tests` (96 lines, test-only): the witness that the lot judge is a declared graph that gives findings.
- `lot_judge_rules_tests` (53 lines, test-only): the witness that a tunable behaviour is not written in Rust where a table or a declared graph would do.
- `theme_labels_tests` (40 lines, test-only): the witness that the words of the dress live in the theme, with `neutral.json` as fallback.
- `declarations_not_project_tests` (25 lines, test-only): the witness that `list_declarations` says it lists the backend's declarations, not the project's files.

## Binaries (`src/bin/`)

- `rag3daemon` (92 lines): the process that holds the database and serves it.
- `rag3weaver-backend` (1374 lines): the persistent backend host; the transport adapters, `hook`, `canal` and `code-tree` run through it.
- `rag3weaver-chat` (494 lines): one agent and session host for terminal, browser and other transports, in JSONL on stdio.
- `rag3weaver-embeddings` (267 lines): the embedding daemon, which loads BGE-M3 once and serves it.
- `rag3weaver-pont-navigateur` (20 lines): the browser bridge relay that Chrome launches through Native Messaging.
- `rag3db-check-lib` (21 lines): checks, from the ELF sections, that a binary and a lib come from the same build.

## Where the tests are

- Unit tests: `#[cfg(test)]` blocks inside a module, or a `*_tests.rs` file beside it, declared in `lib.rs` or in the parent module by `#[path]`. About 39 such files sit at the top of `src/` (for example `money_tests.rs`, `pdf_tests.rs`, `spreadsheet_tests.rs`, `public_entry_tests.rs`, `backend_*_tests.rs`, `openai_llm_*_tests.rs`, `search_*_tests.rs`). Folders also keep `tests.rs` or `tests/` (`backend/tests/`, `agent_ports/tests.rs`, `watch/tests.rs`, `directory/tests.rs`, `components/tests.rs`, `usage_ledger/`, `change_checks/`, `workspace_snapshot/`, `catalog/`). The `lib.rs` file also holds a test that `Cargo.lock` pulls neither `openssl` nor `native-tls`. Run them with `cargo test --lib --features "rag3db-native"`.
- Witnesses under `daemon_host/`: 77 `*_tests` files and folders (`board_tests`, `ide_*_tests`, `hive_*_tests`, `agent_turn_tests`, `chat/tests`, `invocation/tests`, and others) check the host's routes, the IDE and the hive board. They are part of the lib tests with the `daemon` and `rag3db-native` features. `daemon_host/navigateur.rs` plays the IDE page in a real browser.
- Browser witnesses: the tests marked `#[cfg_attr(not(feature = "navigateur"), ignore = ...)]` in `src/`. They never run inside `cargo test --lib`; run them with `scripts/temoins_navigateur.sh [features]`, which needs Chrome and fails rather than skips when it is missing.
- End-to-end suites: 158 `tests/e2e_*.rs` files (`e2e_code`, `e2e_search`, `e2e_demon_hote`, `e2e_equipier`, `e2e_tty`, `e2e_postgres`, `e2e_burn_*`, `e2e_banc_*`, `e2e_generations_*`, `e2e_tx_*`, `e2e_mcp_*`, and others), with `tests/e2e/main.rs` mounting them as modules of one binary. Each is `#[ignore]` and played with `--ignored`. Run them with `./run_e2e.sh` (all), `./run_e2e.sh <filter>` or `./run_e2e.sh --test e2e_code` (one suite); `--summary` prints only the per-suite summary. Shared helpers are in `tests/common/` (`fake_sse.rs`, `base_pg.rs`).
- Other integration tests under `tests/`: `money_field.rs`, `openai_llm_retry.rs`, `openai_llm_sse.rs`, `owned_names.rs`, `structured_payloads.rs`, `impact_rendu.rs`, `usages_rendu.rs`, and about 20 `sonde_*.rs` probes. Run one with `cargo test --test <name>`.
- Test data: `tests/agent-paths/` (agent paths played by a fake model), `tests/activation/`, `tests/data/`, `tests/donnees/`, `tests/fixtures/`.
- Python and shell tests of the scripts: `scripts/test_*.py` and `scripts/test_*.sh`.
- Test-only modules in `src/lib.rs`: `tests_hygiene`, `lot_judge_tests`, `lot_judge_rules_tests`, `theme_labels_tests`, `declarations_not_project_tests`, `plan_declare_tests`, `host_stacks`, `empreinte_de_l_analyse`, `source_docs` and `gabarits`.

## Not in `src/`

- `templates/`: the shipped templates (agents, backends, entities, graphs `.mmd`, themes, ide, hooks, mcp, render, tickets, prices).
- `ui/`: the web front ends, `ui/ide` (the IDE, built by `scripts/ide_bundle.sh`) and `ui/chat`.
- `generated/`: model graphs translated by `burn-onnx` (included by path from `src/`), the BGE-M3 sparse head, and reference scripts; its README gives the provenance.
- `tty/`: `rag3weaver-tty`, a separate crate, the terminal client of the host; it is a plain HTTP client and does not link the engine.
- `scripts/`: helper scripts, the machine lock `poste`, cargo guards, `temoins_navigateur.sh`, `check_tickets.py`, `ide_bundle.sh`.
- `ir/`, `codeparsers/`, `docparsers/`: the shape IR crate, and the code and document parsers used by the `code` and `documents` features.
- `tests/`: integration suites, probes and test data (see above); `run_e2e.sh` at the crate root plays them.
- `docs/`: session notes, one folder per working session.
- `examples/`: benches and reference comparisons between burn and candle models.
- `bindings/nodejs`, `wasm/`, `docker/`, `migrations/`, `data/`, `demo-data/`, `fonts/`, `visions/`: bindings, container files, internal migrations, word lists, demo data, fonts, and vision notes.
