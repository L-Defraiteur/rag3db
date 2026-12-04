# Compatibilité du rejeu isolé avec les relectures Banc

## Reprendre

PC exclusivement : `/home/lucied/git_workspaces/tty/21-11-2026-tty-card`, branche
`cx-tty-concession-capture-helper-03dec`. Pin produit qualifié : `e43487cf4e`
(SHA complet dans normalization-delivered-metadata-after.source).
7/0/0 natifs, 0,30s, aucun ignoré, validation-rr1ogmpy VERT.
Aucun parcours agent relancé, fournisseur, dépôt ou hausse de plafond.
Banc garde le parcours et le verdict métier ; orchestration relaie ce pin.

Ticket existant :
`docs/tty/tickets/2026-12-03-rejouer-la-normalisation-declaree-sur-copie.md`.
API inchangée : `inspect_declared_entry` et `replay_rows`, module TTY
`extension/rag3weaver/src/daemon_host/teammate_tests/concession_normalization.rs`.
Aucun nouveau runner, aucun changement des modèles ou du helper de préparation.

## Diagnostic et admission

Banc a effectivement écrit et relu le graphe et son rattachement, puis attesté
l'arrêt du double sur 2a2f60e5e57f1cc8a9d588d75dd42dd5642cd5b3 ; rapport9828563a2b.
Les clés refusées étaient declarations=auto et vector_extension=vector, héritées
du gabarit public. Le catalogue graph_runs contient aussi ses quinze nœuds.
Il ne fallait ni retirer ces clés ni confondre ce refus avec un service modèle.

L'admission reconnaît seulement les valeurs explicitement observées :

- declarations : auto. Les modes inconnus et valeurs non textuelles sont refusés.
- vector_extension : le nom canonique vector, déjà utilisé par défaut lorsque
  la clé est absente. Aucun chemin, nom de fichier ou autre extension n'est admis.
  Le runtime conserve sa résolution habituelle vers le bâti sous RAG3DB_LIB fixé
  par la recette de qualification ; pas de nouvelle résolution vers le livrable.
- graph_runs : le précédent catalogue purement ValueNode/RhaiNode, ou le catalogue
  exact compilé du gabarit public donnees. Un catalogue différent est refusé.

**Un catalogue reconnu ne donne pas de nouvelles capacités exécutées.** Chaque
nœud du graphe nommé doit toujours être ValueNode ou RhaiNode, avant copie,
ouverture ou instanciation. AgentTurnNode, DeclareEntityNode et WriteTableNode
restent refusés en position active, même déclarés par le gabarit. Les services,
imports et autres clés auparavant refusés restent refusés. Aucun agent n'est
monté ni outil offert pendant ce rejeu ; un seul run_graph nommé est appelé.

Les octets du manifeste et du graphe sont copiés tels quels. La base neuve en
mémoire et les chemins de base/fichiers/tâche restent sous la copie par Surcharges ;
sans réactions et sans embarqueur connecté. Auto ne peut pas déclencher une écriture
par un nœud de déclaration : ces nœuds sont refusés avant ouverture. Aucun mode ni
champ du livrable n'est effacé ou corrigé pour obtenir le vert.

## Rouge, négatifs et observation native privée

Source5997668454 : nouveau témoin positif 0/1/0, 0,08s,
validation-gt2dyy_2 ROUGE, refus générique initial reproduit avant ouverture.
Journal normalization-delivered-metadata-before.log conservé.

Sourcee43487cf4e : 7/0/0, 0,30s, validation-rr1ogmpy VERT, cinq contrôles
antérieurs conservés plus admission du profil livré et négatifs ciblés :
mode inconnu, mode non textuel/null, chemin absolu/relatif d'extension, nom de
fichier/extension inconnue/null, catalogue avec LlmNode, et trois types actifs non
purs. Les négatifs exigent le refus explicite de la garde ; un échec ultérieur de
chargement de bibliothèque ou d'ouverture du backend ne suffit pas au test.

Un branchement de test facultatif consomme seulement une copie privée figée,
via TTY_REPLAY_DELIVERED_BUNDLE. Le positif public s'exécute toujours même sans
cette entrée ; aucun test sauté. Pour cette qualification l'entrée privée a bien
été exécutée, attestée par normalization-delivered-compatibility dans le log.
Ce branchement appelle le même replay_rows, sans modèle ni scénario agent.

Les deux corps proviennent des read_declaration Banc et sont égaux aux declare,
avec SHA rapprochés du verdict original, sans re-sérialiser le manifeste :
public-capacity-7-0/9-0 pour tools/normalize.mmd, 8-0/10-0 pour backend.json.
Le verdict original atteste running=false et terminal_attested=true. Les trois
lignes viennent du reçu documentaire TTY précédent, pas d'une règle du juge.

Résultat observé : trois lignes, models.calls=0, runID graph-1a23ef1d451-4.
Les octets/SHA source et copie sont inchangés. Le reçu indique le catalogue public
reconnu et les seuls types réellement exécutables ValueNode/RhaiNode. Le verdict
Banc original est inchangé après cette observation. Le reçu du runner conserve son
étiquette de contrôle : il ne fabrique pas d'attribution agent, les vrais call_id
restent dans la provenance séparée. Cette passe qualifie la compatibilité isolée,
pas le parcours IDE ni le catalogue ou la généralisation d'un modèle réel.

## Preuves privées et chemins

Racine PC :
`/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-03-concession`.
Sous-dossier `delivered-compatibility-20261204` :

- source/backend.json et source/tools/normalize.mmd : copies exactes des relectures ;
- source/heldout.json : lignes seulement, aucun script/alias/taux ajouté au run ;
- source-provenance.json : SHA, vrais call_id, arrêt attesté et origine Banc ;
- native-replay.receipt.json : vrai appel nommé, réponse, runID et SHA avant/après ;
- proof-sha256.txt : index de neuf fichiers, SHA256
  8cb76e6d693fbbf2b0eef55c76ea8c307c3b2714e9079510c1bf239c5ac10891.

Journal normalization-delivered-metadata-after.log, SHA256
9802b5b52a292a0c47ed1e7b6ca1da39a64b9e5d20fe0f7a9a3b50f283e1d8ad.
.source/.remote/.rc conservés au même préfixe. Originaux Banc sous
`/home/lucied/.cache/rag3weaver-build/banc-persisted-normalization-20261204`,
aucune modification. Copies et reçus privés uniquement sur PC, rien ajouté aux
pièces d'agent, rien copié vers tablette. Worktree et fichiers personnels conservés.
