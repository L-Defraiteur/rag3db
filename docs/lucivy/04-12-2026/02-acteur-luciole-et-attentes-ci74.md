# CI74 : acteurs, producteurs et signaux — 4 décembre

## Verdict

Hypothèse acteur Luciole coincé non démontrée ; aucun cycle prouvé.
Premier signal discriminant éprouvé : Reply visible au WaitGraph, condition
DictionaryFold active invisible. Un graphe vide ne prouve pas la progression.
Témoin contrôlé1PASS/0FAIL/0IGNORED/0FILTERED en10,51s sous GDB ; ses deux
producteurs retenus puis libérés font terminer leurs attentes normalement.
Aucun correctif runtime, aucun rejeu identique ni nouvelle CI.

## Carte atteignable des deux tests

Toutes les références sont celles de la source lucivy
5df0273416b8a47dd8b9a5d55eddbc9868a12b5d. Les deux tests d’origine de
test_merge_drops_dead_ids font quatre commits100docs, wait_merges_quiet,
purge/maintenance compacte, construction du frais et comparaisons, close ;
le second compacte une seconde fois puis ferme/réouvre. Le nom libtest
ne localise pas leur phase lors du gel historique.

| Attente | Consommateur | Producteur et signal |
| --- | --- | --- |
| Drain | sharded_handle.rs:2135, reader/router/shard | ACK FIFO après messages précédents ; Reply nommées |
| Commit shard | sharded_handle.rs:986, Commit → IndexersDrained → FlushDone → CommitDone | drain_workers, flush_workers, collect_replies_to ; task_pipe_to finalise et émet CommitDone, qui répond au demandeur |
| Finalisation | indexer_actor.rs:380, submit_finalize_task ; flush remonte les receivers | acquire_build → finalize_segment → schedule_add_segment ; retour du résultat. pending_finalize:431 peut attendre les receivers, ne pas supposer que tout flush bloque inline |
| Commit updater | segment_updater.rs:392–408, SuCommitMsg puis wait(schedule_commit) | handler handle_commit:214, fold_new_texts puis DAG de commit ; send(SuOpsReply) au retour |
| Fin fusion | sharded_handle.rs:2951, writer.wait_pending_merges → segment_updater.rs:549 | polling sleep50ms sur pending_merge_tasks ; incrément par batch dans handle_start_merges:392 ; tâches run_merge, collect_replies_to, SuMergesDone ; handle_merges_done enregistre puis décrémente:435 |
| Cascade | handle_merges_done:429 | le batch suivant est incrémenté avant décrément de l’ancien : compteur non nul peut être progression normale, pas blocage |
| Compaction | IndexWriter::compact:505 attend les fusions puis SuCompactMsg/wait(compact) | acteur prépare les groupes et passe par le même circuit batch ; réponse après SuMergesDone. compact_dictionary utilise SuCompactDictionaryMsg, travail inline puis fold.finish |
| Fold | DictionaryFold::wait_settled:83, wait:96 avant certaines recherches | fold.begin réserve ; tâche run_fold fait fold_once, envoie SuDictionaryFoldedMsg si nécessaire puis finish:223 met in_flight=false et notify_all ; hors WaitGraph |
| Persistance fold | seconde boucle wait_settled:89 | SuDictionaryFoldedMsg écrit metas/nettoie et persisted:778 ; send échoué appelle aussi persisted. Cette seule seconde attente est bornée10s depuis entrée, in_flight reste sans borne interne |
| Fermeture | ShardedHandle::close:3185 drain/commit shards/shard.close/arrêt pools | LucivyHandle::close:371 prend writer, commit si nécessaire puis drain_merges ; Drop IndexWriter:907 envoie SuKillMsg et shutdown indexeurs. Pool::shutdown:194 attend ACK puis wait_stopped/destruction ; ACK seul ne prouve pas fin |

wait_merges_quiet limite ses tours60, compact12, mais leurs attentes imbriquées
peuvent durer sans borne. Un mutex writer tenu pendant l’attente donne une
possession à confronter aux piles du producteur, pas une inversion démontrée.

## DAG et threads réellement employés

handle_commit appelle build_commit_dag avec zéro merge : prepare → save → gc
→ reload (commit_dag.rs:476). Les commentaires « merges synchrones » de
l’ancienne API ne décrivent pas les fusions de politique actuelles.
Elles tournent en tâches submit_task dans le pool scheduler, pas en threads
OS dédiés dont cette API ferait join. Le compteur compte des batches.
Les résultats reviennent à segment_updater par SuMergesDone. Les erreurs
ordinaires run_merge sont collectées et le décrément est prévu même après erreur.

run_merge:169 construit le DAG physique (merge_dag.rs:612–642) :
init → postings/store/fast_fields → sfx → close ; sfx dépend des trois
producteurs. Ce close ferme le sérialiseur et produit l’entrée du segment,
ce n’est pas close du ShardedHandle. Puis enregistrement, metas, GC, cascade.
execute_dag, runtime.rs:303–313, exécute inline sur thread scheduler/handler ;
hors scheduler, les niveaux peuvent être parallèles. Les permis de fusion
font run_one_step en attendant ; native, limite par défaut illimitée sauf
LUCIVY_MERGE_CONCURRENCY. Le fold synchrone de fold_new_texts est conditionnel
(variable ou plus de64pending par défaut), pas prouvé atteint dans la CI.

## Diagnostics disponibles et limites

scheduler.wait/try_wait : thread externe bloquant avec dump toutes10s ;
thread scheduler coopératif. LUCIVY_WAIT_WARN_SECS règle seulement le seuil
coopératif ; seuil externe fixé10s. Dump : threads, ready_queue, activités,
acteurs non idle et WaitGraph. dump_state, dump_mermaid_global,
dump_wait_graph_text/mermaid et labels indexeur/commit sont disponibles.
TAKEN signifie acteur sorti du slot pour traitement, pas deadlock.
subscribe_events et subscribe_dag_events exposent événements scheduler et
NodeStarted/NodeCompleted ; LUCIVY_VERBOSE ajoute durées merge/fold et DAG.
Corréler identité shard/batch et ordre, pas seulement compteur ou durée.
WaitEdge contient waiter/label/since, sans identité du producteur attendu :
ce graphe seul ne prouve pas un cycle complet de ressources.

Reply::drop:157 avertit si producteur perdu avant send ; présence de
LUCIOLE_REPLY_TRACE produit une backtrace. collect_replies_to:501 n’invente
pas de résultat à la perte d’un producteur : agrégat potentiellement incomplet,
edge nettoyé à destruction. Perte de signal distincte d’un cycle ; non établie
historiquement. Ni polling pending_merge_tasks, ni conditions DictionaryFold,
ni mutex ordinaires ne sont couverts par les edges Reply. job.log historique
de143534137557 n’a aucune ligne [luciole] ni erreur de fold : constat de
journal uniquement, pas exclusion d’un acteur impliqué en amont.

## Témoin et preuves PC

Worktree /home/lucied/git_workspaces/lucivy-session/04-12-2026-ci74-observation.
Seul ajout à la base CI : lucivy_core/tests/test_ci74_wait_visibility.rs.
Branche codex/lucivy-ci74-wait-visibility-20261204, commit
ad5cf3b8a9a7da1c726b479f6d5861a490934698, distant vérifié.
Le test retient un fold actif et une Reply, observe le seul edge Reply,
dépasse10s, constate les deux attentes, libère Reply::send et fold.finish,
vérifie fins et disparition de l’edge. Aucun acteur produit modifié.
C’est une caractérisation de visibilité, pas une panne spontanée reproduite.

Compilation ciblée2,01s, Rust1.98.0, debug --offline --locked.
GDB dès lancement, borne30s, poste cpu,32G et4jobs, target existant.
Code GDB1 dû au kill après « Inferior exited normally » ; libtest établit
1PASS. Pas de timeout ni signal de panne. Cargo.lock PC hérité de593928a,
SHA25680fdc4d8eb055fa120bf86d392bcb96e272d776154c5daf27a7ea858ea7b4447 :
dépendances exactes CI non garanties ; GDB influe le timing.
Traces privées : /home/lucied/.cache/rag3weaver-build/lucivy-paresseux/ci74-luciole-20261204

| Fichier | Octets | SHA256 |
| --- | ---: | --- |
| build.log |191670|413d89b5ef1423e56a08a02ce81da9342656fe8dca4a6f31b3b5db763ab4c3a2|
| gdb.log |2509|9b3874206f6beb5a7daaf65b84fb28324897823a47b060111d55f8ca164a0662|
| result.json |646|b121bfef5af00a647a743bd454059bccec249300207c1076b0e835554c0df1ae|
| observe.py |2861|1c0531cfa9640d8f27475e1dab22ed0e14e4b3ea564cedcf212dac74d034a5ca|

Binaire SHA25684cce613663c7d2da702268555599d1a904a55c01d3ddb7d15b49acc8f83e116.
TMPDIR privé vide après exécution. Aucun processus du target au contrôle final,
poste libre0/4. Worktrees et preuves conservés uniquement PC, aucune copie tablette.

## Prochaine action

Ne pas répéter les tests inchangés. Préparer une sonde diagnostique relue aux
frontières commit/wait_merges_quiet/maintain/search/close, identité du handle,
états pending_merge_tasks et in_flight/persist_pending, réceptions SuMergesDone/
SuDictionaryFolded, événements début/fin et piles des producteurs. Snapshot
externe au scheduler si celui-ci ne progresse plus. LUCIOLE_REPLY_TRACE pour
une Reply abandonnée. Champs privés : sonde à relire, aucune API publique
ne prétend déjà les exposer. Aucun correctif runtime sans rouge causal.
Attente normale : producteurs progressent et signalent. Absence de progression :
états/piles inchangés sur intervalle borné, sans activité productrice constatée.
Cycle prouvé : chaîne fermée possession/attente avec identités et producteurs,
piles cohérentes. Aucune preuve de cycle disponible pour le2décembre.
Aucune relance CI, fusion ou publication de version.
