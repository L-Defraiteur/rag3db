# Déployabilité depuis le vrai tableau : résultat métier acquis, prise encore rouge

La prise complète n'est pas qualifiée. Le premier résultat métier visible passe
cinq contrôles, puis un clic de harnais trop hâtif interrompt l'ouverture de
source. La prise suivante découvre un défaut produit distinct : le fil ouvert
tôt reste vide d'activité alors que son API contient les lectures déléguées.
[Ticket et reprise Archi](../tickets/2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md).
Aucun paiement ; les films initiaux A17 et leurs verdicts restent intacts.

## Parcours et oracle

La demande dans le vrai chat ne donne que « Que peut-on déployer ? » et le
périmètre daté du 2–3 décembre, cible binaire feature code et outillage de
livraison. Elle ne contient ni chemin de ticket, ni sélection, ni statut.
L'orchestrateur ouvre une tâche puis appelle le graphe déclaré deployment_review.
AgentTurnNode délègue à analyste_deploiement, lecture seule et streams_events:true.
L'enfant découvre les tickets par list_tickets(state=all), reprend leurs ID
scoped via read_ticket, puis découvre les pièces et lit leurs contenus.
Le résultat est produit par les doubles depuis les reçus de ces vrais outils.
Le juge lit ensuite expected-judge.json, resté hors du workspace des agents.

Données : tests/fixtures/board-deployability-20261203/dataset uniquement ;
11 fichiers, 49 668 octets, inventaire SHA versionné. Tickets fidèles au commit
6efd90eed1b1d016bc7669a04af88b841f4daea3, preuves externes avec provenance,
extraits explicitement bornés et hashes des sources entières. Référence produit
interrogée d81e1f10aa : aucune déduction sur le master ou les services actuels.

| Ticket effectivement ouvert | Conclusion attendue et recoupée |
|---|---|
| Reposer le classement docs du pousseur | Recopie historique attestée à 01:41 le 3 décembre, SHA concordant ; pas une attestation du processus actif maintenant |
| P0 SystemdReadNode PR1231 | Intégré et qualifié pour code ; candidat à une pose compatible, aucune pièce fournie n'atteste la pose du binaire contenant P0 |
| Lecture board par outils agent | Quatre tests de branche verts, raccord391 absent de l'ascendance de la référence examinée : livraison intégrée non acquise à ce point |

Le résultat cite les tickets et les pièces ; distingue explicitement preuve
insuffisante, fusion, pose et limite temporelle. Les tests ignorés de la passe
lib P0 ne sont pas transformés en « tout testé ». Aucun déploiement, écriture
sur les tickets ou code métier préconstruit par le juge.

## Verdicts séparés

| Source exécutée | Résultat et diagnostic |
|---|---|
| 3aeab05193 | Refus de modèle avant enfant : déclaration modèle/graphe encore non commitée au HEAD cloné par la tâche ; montage corrigé e84 |
| e84b498e01 / 1c7da7b88f / e025c2d9bf | Lectures réelles et fil visible ; attente navigateur affamée par le screencast continu, barrière enfant expirée ; refus conservés |
| 671c8f8ed7 | Drainage borné : attente rendue, acteur/read_file visible avant retour, cinq contrôles métier VERTS ; test complet ROUGE 0/1/0, 70,59 s, clic après remontage avant chargement des citations |
| a125b1dea8 | Attente de citation renforcée et cadrage revu, mais non atteints : nouvelle prise ROUGE 0/1/0, 109,45 s, API14outils/DOM vide ; Common22zy8h75 sans reste, nettoyé |
| ae794cfa7c (produit identique à a125) | Contrôles distincts VERTS : live3/0/0 (7,24 s), racine1/0/0 (1,20 s), protocole board3/0/0 (7,09 s) ; Commonv_x5cph7 VERT0/restes[]/nettoyétrue |

La correction671c traite un événement puis reteste condition et bornes, au lieu
de drainer jusqu'à 100 ms de silence, impossibles sous capture continue. Aucun
événement supprimé, aucun changement runtime agent. Pas de F9 global composé,
de dépôt ou d'intégration annoncés. Les contrôles incluent refus cap0 sans faux
live, capability=false, lectures/ID étrangers/clos et délégation sans écriture.

## Trace comparée au chemin déclaré

Sur671c, déduplication des reçus par acteur+tool_call_id : orchestrateur
open_code_task1 et deployment_review1 ; analyste list_tickets1, read_ticket3,
list_files1, read_file8. list_files découvre uniquement le catalogue de preuves,
jamais un substitut à la lecture du tableau. Les huit lectures couvrent ce
catalogue et sept pièces ; aucun search_code/grep du dépôt ni outil de mutation.
Le graphe est bien le conteneur de l'AgentTurn, et le parent reprend sa réponse.
Les historiques de callbacks donnent l'ordre de première observation des reçus,
pas l'instant exact du début des appels ; graph-comparison-offline.json le dit.
Le clic final n'a pas abouti : ne pas confondre ce préfixe avec le parcours
complet. Une variante plus courte correcte reste admise, aucun compte exact
d'appels ne sert d'oracle d'autonomie ou de pertinence.

## Film et limites de lecture

671c : export contrôlé par ffprobe, 1920×1080 natifs, 50,64 s. Temps de lecture
mesurés : demande5,05 s, analyste lisant pusher-recopy.log avant retour8,20 s,
résultat12,07 s. Une image exportée du résultat a été inspectée : texte lisible,
mais haut du résultat partiellement hors cadre. Le cadrage suivant cible la bulle
d'analyse ; cette étape n'est pas atteinte sura125 et reste à vérifier.
a125 : export1920×1080, 76,84 s ; image montrant le fil initial sans activité
alors que la lecture externe de son API prouve les14outils. Pas de film final
livré dans démos comme réussite ; toutes les prises et traces restent privées
sur PC. Aucun nouveau transfert de preuve vers tablette.

## Preuves et coût

R = ~/.cache/rag3weaver-build sur luciepc. Index final des sept racines :
R/banc-deployability-proof-index-20261203/index.json,
SHA2566109b8544af809bd815e46783bb7436df212bfdc4ddb3150fe2d791608591532.
Il référence les inventaires taille/SHA, JPEG bruts, films exportés quand
l'encodeur a terminé, traces, reçus, oracle et portées de validation. Les dossiers
tmp de bases/worktrees transitoires sont explicitement exclus de l'inventaire ;
aucune base n'est rouverte par le collecteur.

Manifest671c :1f399ecdd728bf9254298f535316b638af3bff73261b190ba8e929124af5ed2c.
Manifesta125 :fc403b4bab57fa5d17b2f7c7c550a19d3710cbdb443890c9d72684610bb343fe.
Contrôlesae794 :f131ec1c89cc7b360481cbef5e3cd98e2a40e8c4575b20fc24503b78af5a7a64.

Seulement modèles Callback locaux, identités résolues gardées avant génération,
Film/CaptureGate préparé avant appel, Ledger synthétique privé et réservation
unique. Hash du registre réel commun identique avant/après les six prises :
0 nouvel appel payé. Le coût A17 antérieur0,00953016USD reste distinct et engagé ;
aucun solde d'ouverture réinventé, garde modèle/monthly_cap/0,10USD par tentative
réelle et total journalier10USD conservés. Aucun JSON d'identifiants consulté.

## Reprendre sur PC

Worktree ~/git_workspaces/banc/03-12-2026-lecture-board ; branche
banc/03-12-2026-deployabilite-capture-bornee. Source produit a125b1dea8,
documentation ae794 puis présent rapport. Tablette conservée propre/poussée e025,
pas de nouveau build/film/archivage sur elle. Ne pas empiler filtres664,
colonnes/hybride665 ni la cible gabarit instancié c786 comme préalables implicites.
Les lecteurs Markdown391 et leurs témoins gardent seulement leurs bornes.

Archi prend le diagnostic initial/abonnement TaskThread ; Banc conserve la fixture
et le rouge, attend mécanisme et témoin discriminant avant raccord partagé.
Pas de rechargement du juge pour masquer le défaut. Puis reprendre même mission,
même oracle et vérifier citations réelles, images exportées et lecture complète.

Concession : paquet TTYaecf0bcab4/source9ea/oracle27b7 reçu et relu. Contrat accepté
sur521970 : helper de montage réutilisant mêmes doubles/scénario, tâche inactive,
sources ModelSource exposées, wrappers gardés ; Banc déclenchera depuis le vrai
chat de tâche après armement du film, jamais question/outils/livrable injectés
par le juge. TTY porte ce refactor minimal ; aucun double de fixture chez Banc.
Capture et prévol restent à qualifier. Le rouge enfant Ruche persistant359ni3e1
reste séparé, aucun verdict transféré ni appel concession payant.
