# Actions déléguées dans le vrai fil — qualification

## Source et résultat

Source figée **`1dbbf644b13777652015a98ed331171a2dc20809`**, branche
`cx-archi-delegation-live-03dec-r1`. Base composée `592759dd86` : Banc8bf/B2e80c/ownershipf8b,
puis fusion du combiné ancre/carteedab sans conflit. Documentation de preuve sur une branche distincte,
`cx-archi-delegation-live-preuves-03dec-r1` ; la tête de code et son attestation restent immobiles.

Suite du [diagnostic04 et de ses rouges](04-analyste-et-lecture-dans-le-fil.md), liée au
[ticket équipe existant](../../banc/tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md)
porté par Banc. Aucun ticket équipe parallèle, aucun dépôt en file ni intégration revendiqués.

**14/0/0 navigateur,110.73s**, puis **72/0/0 CPU,12.74s**, puis
**check_features9/9 sur cette tête exacte et arbre propre**. Portée commune
`validation-5efeigh3` : **VERT/code0/restes[]/nettoyétrue**. Tous les appels de modèle de nos passes
sont Callback/Mock ou faux SSE local ; aucun modèle réel, aucune dépense chez Archi.

## Ce qui est désormais relié

L'adaptateur teammate qui déclare `streams_events:true` branche l'Agent sur le bus effectif du backend.
Il garde son nom déclaré et son run B2 ; son `RunStarted.parent` désigne le graphe exécutant
l'AgentTurnNode. `BackendTools::call_in` et les services du Backend transmettent le parent d'exécution,
également pour les appels depuis l'enfant. Ni les ports `session` ni les arguments du modèle ne créent
cette identité ou ce parent. Les événements natifs sont publiés pendant le run ; `TurnOutput.events`
en restitue une collecte bornée au retour, sans être le transport du direct. Un débordement de cette
collecte est signalé dans `missing.events`.

Le journal et le fil réutilisent ces événements. La projection part du `StepRef` de la tâche et suit
les parents, pas la seule appartenance au backend. Elle rapproche début/fin par `(run,call_id)`.
Elle lit en-cours et fichiers sous la frontière d'écriture du journal et déduplique les racines.
L'heure ajoutée `observed_at_ms` est une heure de réception du journal, pas une heure d'émission
reconstituée. L'historique lu est limité à64 fichiers récents et les appels projetés à512 ; une limite
est explicitement indiquée par `activity_limited` dans la réponse et dans la page.

Le fil rend acteur, outil et chemin. Son ancien panneau Activity filtré au backend seul est retiré ;
les appels vivants sont maintenant composés par l'hôte pour cette tâche. `TaskReview` partagé n'est
pas modifié. Les événements déjà reçus avant le début du graphe parent sont rapatriés lors de son
rattachement, restent dans le journal racine écrit, et l'arbre suit la profondeur réelle en conservant
l'ordre des frères. Les rouges de ces deux contrôles restent archivés.

## Témoin discriminant exécuté

Nouveau module indépendant `src/daemon_host/delegation_live_tests.rs`, primitives communes seulement.
Vrai hôte, vraie tâche, vrai outil déclaré `ask_delivery_analyst`, vrai AgentTurnNode et vrai `read_file`.
Seul le modèle est doublé ; aucun événement de lecture ni contenu UI n'est fabriqué par le juge.

Le second appel du modèle enfant reçoit déjà le résultat réel du CSV, contenant A17/B04/C21, puis
reste retenu par condition variable. Avant libération, le parent n'a pas de step_done et le modèle
enfant n'a pas rendu son rapport. Le DOM réel contient alors :

```text
analyste
read_file
notes/deliveries.csv
✓ 16 ms
```

L'élément a une boîte de rendu non vide ; son texte et ses attributs correspondent au même run/call
que la vraie API du fil et les événements du bus. Dans le reçu final :
`agent-1a23b464b46-1` (StepRef live/1) → `graph-1a23b464b4a-2`
(ask_delivery_analyst) → `analyste-1a23b464b4a-3`.
Le vrai read_file s'exécute lui-même sous un graphe enfant. Après libération : fin réelle du pas,
relecture après démontage/remontage et une seule lecture représentée.

Contrôles exécutés :

- budget enfant0 : aucune génération ni ligne de facturation enfant, aucun read_file inventé dans le
  fil, refus explicite conservé dans la conclusion du parent ;
- capacité explicitement false : vraie lecture et retour possibles, mais aucun RunStarted enfant
  publié, aucun faux direct, `missing.events` dit au retour ;
- projection CPU : tâche B exclue même backend/call_id, cycles sans racine exclus, nom d'acteur issu
  du début de run plutôt que d'une étiquette de toolcall ; deux runs avec call_id identique restent
  deux actions, fin de l'un ne termine pas l'autre ; limite512 déclarée ;
- réception enfant avant parent graphe : lecture conservée dans le fichier racine et dans l'arbre,
  sans doublon au transfert ; ordre des frères conservé.

La barrière est libérée et navigateur/serveur/hôte arrêtés même en cas d'échec. Le témoin reste un
jugement DOM/API/bus de visibilité ; aucune nouvelle prise HD complète n'est revendiquée par Archi.
Banc garde le film et le scénario lisible.

## Gardes et régressions

Les14 navigateur incluent les trois nouveaux, les trois ancres ED, les trois ACK carte, l'ancien
mailbox retardé, le fil historique de tâche, son parcours complet accord/équipier, et les deux parcours
Banc gardés réussite/refus. Les72 CPU couvrent Agent, BackendTools, adaptateurs, ownership, journal,
arbre et composition du fil, avec les nouveaux contrôles. Ce n'est pas une lib entière ni une passe
navigateur entière ; aucune qualification de train ou de provider réel n'est déduite.

Banc autorise le delta `cfg` sur ses deux méthodes de capture : `set_capture_viewport` et
`film_checkpoint`, alignées sur leurs consommateurs code/native/openai/Linux. Leurs corps sont
strictement identiques à8bf ; aucun allow ni faux usage. Le premier F9 qui a découvert cette limite
reste rouge dans l'archive. Les fixtures Banc, fabriques, registre de campagne et B2/usage_ledger
restent identiques à8bf. `Thread.tsx/useAnchor` reste identique à66efd ; CSS et flux-worker restent
identiques à la base592759. Les routes ED139 Design/Usage HOLD ne sont pas composées ni qualifiées
par ce lot. Le futur assemblage devra préserver les deux apports et rebâtir depuis ses sources.

Bundle rebâti canoniquement et `node build.mjs --check` vert. SHA app.js
`ece67f2edfcb66d0ecd605dc20573a1fd8d0633be86f0a6209ace660b4d57ca3` ; CSS
`981c7362d77ab91ab9bcd5017a582758b5a4319654b38748d1a1936f882a9ed9` ; worker
`c2c3411364be64e42f5d6480ff79a7af6238289550fd79aec68de3a3fc6391ac`.

Lib épinglée à `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Recette CPU sous vrai poste32G, j8, délai commun2600s incluant arrêt/nettoyage, bus privé.
Les premiers refus de préparation, le rouge causal, les premiers raccords rouges, l'erreur de recette
sans token-count, le premier F9 et les rouges d'ordre restent distincts et conservés dans le rapport04.

## Preuves et transmission

Même racine sur PC et tablette : `~/.cache/rag3weaver-build/archi-delegation-live-proofs-v1`.
**163 pièces/5 213 469 octets, plus manifeste**, copies réhashées sans écart. Manifeste SHA256 :
`ed48b4829b9555ef00849c2d29a7ca9d5a030b1ba0352541a13b1d23dd8df856`.
Sources figées, recettes, journaux, instantanés bus/API/DOM/Ledger, neuf détails F9 et portées inclus.

- F9 `archi-live-release-features.log` :
  `dda5c6119f627fd1ff7ca9ac6df88dba36a8443917e26f6b237170c8b1614e6a`.
- Navigateur `archi-live-release-browser-regression.log` :
  `4401be7c3f3229d6f39236cc331b7708705c3653044c5c5bb9f808ffaf2c756f`.
- CPU `archi-live-release-cpu-regression.log` :
  `2cb5c13a4ab42d6f688c8212668ec2b4a9be51e1a091d86dbf69e5cfc50d385c`.

Banc reçoit source/interface/preuves. Pour son rôle privé `analyste`, passer explicitement
`streams_events` de false à true sur la composition retenue ; le booléen ne remplace ni le raccord
ni son témoin. Aucune édition concurrente des fichiers de prévol. Le prévol réel que Lucie lui a
confié reste indépendant ; Archi ne lance aucun appel payé et ne requalifie pas ses reçus.

ED reçoit les zones AgentAdapters/AgentTurnNode libres après ce gel pour son mandat de politique
omission/vide/intersection des outils. Préserver publication native, parentage et B2 ; aucun deuxième
routage en parallèle par Archi.

## Limite concession et reprise

Le [ticket concession TTY](https://github.com/L-Defraiteur/rag3db/blob/436746f84eedcc40d6a63f85d0827d366e06f146/docs/tty/tickets/2026-12-03-prouver-la-concession-a-deux-agents-par-les-outils.md)
reste porteur du rouge document_range1750, puis de l'audit strictacceb/18831. Lecture source :
Step.agents capture l'adaptateur sur t.id ; le Backend reprend cette fabrique TLS ; l'adaptateur relit
son backend_id capturé même si le graphe a été aiguillé vers le backend de données créé. De plus,
Offered ne classe comme erreur que Error ou ok:false ; son JSON error seul échappe à ce classement.
Ce sont des points de diagnostic transmis, **aucun correctif ni qualification de ce cas dans1dbbf**.
finished dit que la boucle s'est terminée, pas que document_range était accessible. La délégation
persistante, reply/wait, affectation et clôture de tickets ne sont pas livrées par le flux live.

Worktree Archi `~/git_workspaces/archi/03-12-2026-delegation-live` : branche documentaire de preuve
localement, source1dbbf détachée et propre à luciepc. Target de session
`~/.cache/rag3weaver-build/archi-witness-close-02dec-target`, aucune purge manuelle.
Pas de qualification encore active. Ticket équipe ouvert ; dépendances B2/Banc et combiné
ancre/carte à intégrer selon leurs arbitrages, pas de dépôt supplémentaire inféré de ces verts.
