# Lecteur documentaire workspace vu par l'agent : témoin avant raccord

## Reprendre

PC : /home/lucied/git_workspaces/tty/21-11-2026-tty-card, branche
codex/tty-workspace-reader-witness-04dec, basef6104a2f27. Le worktree et la branche
format-probe sont conservés sans changement. Target propre déjà utilisé par ce
worktree : ~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate.

Ticket existant : docs/tty/tickets/2026-12-04-lire-les-familles-documentaires-sur-octets.md.
Bibliothèque/worker22cc qualifiés ne prouvent pas l'offre d'un outil produit.

## Coordination et témoin

ED garde catalogue/indice d'arrivée, CP réserve tests/read_file_attachment_contract.rs
pour ReadFileNode et ne modifie aucun runtime partagé. TTY ne modifie ni code_tools,
code_nodes, agent_adapters, teammate_tools ou agent.rs : seul nouveau témoin
teammate_tests/workspace_document_reader.rs et sa déclaration de module.

Le vrai hôte ouvre une tâche jetable ; XLSX dans son workspace, aucune création
ou import de backend de données. Le double ne fournit que la génération :
list_files réel, observation du catalogue final, sélection parmi les définitions
réellement présentes, appel du lecteur si offert, puis contrôle hors workspace.
L'absence de lecteur est un blocage observable, jamais un prétexte pour forger
un appel non offert ou imposer create_backend. Contrat candidat limité aux noms
existants document_range/read_document s'ils sont réellement offerts avec path ;
tout autre schéma nécessitera coordination, pas une adaptation silencieuse.

À qualifier dans l'ordre : XLSX/repères, hors périmètre, puis autres formats selon
scope/warnings documentés. Arrêt au premier rouge ; si offre absente, les contrôles
de contenu, refus et matrice restent non joués. Aucun Vertex/déploiement.

## Verdict conservé avant tout raccord

Source fonctionnelle e6d4b603cc465c44db25d2fd93fd8af094d62d77 : **0/1/0 en2,40s**,
validation-ehur7bdk ROUGE, rcCargo101. Aucun ignoré. Une première compilation sur
637aacfc9a avait refusé Turn.name ; corrigé dans le témoin en tool_name/call_id,
aucun résultat produit déduit de cette compilation refusée.

Le vrai list_files répond : 1 fichier sous pieces/, pieces/stock.xlsx, non indexé.
Six cadres d'offre finaux de41outils sont conservés avec leurs schémas. Aucun
candidate document_range/read_document, donc aucune sélection de lecteur structuré.
read_file existe en lecture texte standard, sans promesse de document structuré.
Aucun create_backend/import_backend proposé ou exécuté. La source est inchangée.
Bibliothèque et worker22cc ne sont pas invoqués par ce parcours.

Le runtime effectue **trois pas automatiques** dans cette unique passe, chacun
list_files puis step_done(succeeded=false), puis s'arrête pour trois pas sans
élément réussi. Pas de rejeu manuel. Le reçu garde six propositions du double et
le dernier historique de résultats visible ; il ne prétend pas conserver séparément
les trois retours list_files. Le dernier vrai call_id observé est
call_local_ab4c8f5b91f5cc8c. Aucun appel de lecteur non offert n'est fabriqué.

Lecture XLSX, repères, refus du lecteur hors workspace et autres formats côté
agent sont **NON JOUÉS/NON QUALIFIÉS**. Les verts de bibliothèque, et les verts CP
texte/hors-source, ne sont pas transférés à ce contrat.

Bruts privés PC :
/home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-04-workspace-reader,
first.{source,remote,log,rc} (compilation), observable.{source,remote,log,rc},
observable-full.log, observed.json, diagnostic.json et copie du verdict Common.
La résolution consommateur est revue : Cargo.lock n'ajoute que cinq liens vers les
dépendances docparsers existantes, sans nouvelle version ni entrée Cargo.toml CP.

## Suite autorisée après conservation

ED sollicité pour l'interface d'offre et de dispatch, Archi pour le service de
source/capacité de processus ; aucun verrou ne leur est attribué par déduction.
CP porte FileSource/ByteRead, source49917e7f41 qualifiée13contrats+31texte/raw,
rapports et check minimal/sansdocuments distincts ; aucune offre lecteur ajoutée
par ce lot. Ce contrat optionnel n'est pas un droit aux octets d'une autre source.

Raccord candidat : un lecteur workspace fondé sur la même FileSource autorisée,
CP ByteRead et les lecteurs/worker22cc ; source/version gardées avant et après,
processus complexe borné, résultat source/anchors/warnings réel. Pas d'import data,
aucun graph_runs activé artificiellement, pas de File::open de secours ni conversion
de String lossy vers octets. Catalogue et rôle doivent annoncer seulement la vraie
capacité offerte. BackendTools délègue à Backend::describe/call ; OutilsDuChat et
StepTools portent la présentation/imports/filtrage de l'agent. Le getter direct
Backend::file_source n'a pas à remplacer la sélection de source de vue faite par
build_services : conserver CALL_VIEW et l'autorité du workspace.

Aucune correction partagée ni relance native après le premier rouge à ce stade.
Les propriétaires sont consultés avant diff de raccord ; les autres formats restent
suivis dans le ticket de familles, après le même XLSX et son refus hors périmètre.

## Préparation du raccord après nouvelle consigne

Composition0814c0fb7d : CP49917 exact, sondes22cc exactes, bibliothèque complète
et entrée read_file_attachment_contract conservées. Conflits de composition
réduits aux dépendances et déclaration de module docparsers ; aucun vert transféré.
Module workspace_documents.rs préparé seul : aucun enregistrement/runtime activé
à ce pin. Source fournie par l'appelant, ByteRead CP, check_current avant/après,
lecture8MiB, SHA et pagination32(64max), worker22cc réel voisin de l'exécutable hôte
s'il est installé/exécutable, prlimit512MiB/CPU5s/deadline8s/FD32/écriture0/core0,
transport32MiB. Aucun PATH de workspace ni fallback disque/inprocess. Les erreurs
worker/timeout/protocole ne sont jamais des documents vides réussis.
Le point d'offre intrinsèque PreparedBackend::describe et le dispatch restent à
accorder avec ED ; agent.rs/chat/teammate_tools non touchés. Archi confirme absence
de verrou source/services et demande de factoriser le sélecteur déjà existant
avant toute utilisation. Le module préparatoire n'est pas encore compilé ni qualifié.

## Service qualifié, offre agent encore en attente

Source 46a1e9f34f86a722442455376170dd72fa6b00c4, branche
codex/tty-workspace-reader-witness-04dec, worktree PC
/home/lucied/git_workspaces/tty/21-11-2026-tty-card.
Le module est déclaré sous code/documents/Linux ; aucune inscription au catalogue.
Deux contrôles natifs passent, 2/0/0, rc0, validation-rjde2niz : vrai worker XLSX,
cellule Stock VO ligne3 colonne0 contenant VO-00018 (indices zéro), pagination
épinglée par SHA, refus hors source et refus Changed sur SHA différent. Une source
texte seule refuse Unavailable sans accès disque de secours. Octets source intacts.
Worker construit sur ce même poste et ce même target ; aucune génération modèle.
Bruts service.{source,log,rc} et worker-build.{log,rc} dans le répertoire privé PC
précédemment indiqué. Cargo.lock docparsers non suivi conservé sur PC.

La factorisation b046625838 est relue par Archi : même priorité CALL_VIEW puis
WRITABLE_VIEW et source backend, mêmes read_only/index_gate. Le .ok() puis repli
sur self.file_source existants sont conservés : aucune nouvelle garantie fail-closed
pour une vue non résolue. Capturer la source sur le thread d'appel sous sa garde de
vue avant de lancer le worker ; consulter le TLS après changement de thread serait
incorrect. Aucun déplacement de LLM/Scope/READ_VIEW.

Reprendre : ED garde les deux points d'exposition PreparedBackend::describe et
Backend::call_tool_on, demande de portage ou délégation explicite transmise avec le
pin qualifié. Aucun de ces points n'est modifié ici. Le rouge agent e6d4b603cc reste
valable : ces deux verts de service ne prouvent pas une offre ni un appel agent.
Après raccord : même XLSX via offre réelle, repères exacts et refus hors périmètre,
puis autres formats ; arrêter au premier nouveau rouge. Aucun Vertex ni dépôt.

## Raccord délégué par ED : premier vert agent

Après confirmation de délégation des trois points par C7, source d5072c1099
sur la même branche/worktree PC : déclaration du module conservée, offre dans
PreparedBackend::describe si workspace et worker disponible, dispatch intrinsèque
read_document dans call_tool_on. Collision de nom refusée à la préparation d'un
manifeste workspace selon la règle des outils intrinsèques. La source est capturée
par file_source_for_call sur le thread d'appel avant tout travail du worker.
Aucun hook agent supplémentaire ni modification de FileSource/CP.

Même témoin précédemment rouge : **1/0/0, 2,49 s**, rc0,
validation-2brkmb7r VERT. Quatre appels modèle doublés, quatre offres réelles ;
les résultats d'outils ne sont pas simulés. Le vrai list_files répond, l'agent
sélectionne read_document effectivement offert, la réponse contient VO-00018 avec
source.Cell {sheet:"Stock VO",row:3,col:0} (indices zéro). Le deuxième appel réel
read_document refuse ../outside/sentinel.xlsx : path must be relative to the source
and without '..'. Aucun import/create_backend, octets d'entrée inchangés.
Appels lecteur : call_local_ce23197ad24b99a2 (lecture),
call_local_6477aae93935765e (refus). Le contenu retourné inclut les métadonnées
réelles d'outil ; aucun résultat injecté par le modèle ou le juge.

Bruts privés PC : connected.{source,log,rc}, connected-full.log,
connected-observed.json et connected-sha256.txt dans le répertoire indiqué plus haut.
Le sidecar docparse construit reste dans le target propre de ce worktree ; son
installation est nécessaire à l'offre. Aucun binaire ni preuve copié vers tablette.

Ce vert qualifie XLSX dans l'offre agent de cette composition. La matrice des autres
formats via agent et les comparaisons de vues à contenus divergents restent à
qualifier séparément ; le comportement historique de repli d'une vue non résolue
n'est pas transformé en garantie fail-closed. Pas de F9/global, intégration ou
isolation réseau/FS revendiquée. Aucun Vertex/déploiement/dépôt de lot.
Pin transmis à ED par ce ticket lié, sans patch catalogue parallèle.
