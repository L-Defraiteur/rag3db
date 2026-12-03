# Reprise Recherche du 2 décembre au soir

Départ donné par Lucie : l'arrêt du 17 novembre et la pause décrite par les rapports
historiques ne valent plus arrêt de cette session. Lecture faite sur origin/master :
passation orchestration 02-12/03, rapport Recherche 02-12/01 section **Reprendre →
schedules-per-account**, procédures et tickets ouverts. Les gestes réservés à Lucie
(retrait du WT lucivy46, activation/PR LiteLLM par son identité) restent en attente.

## Premier travail pris

Ticket créé avant le correctif :
`docs/recherche/tickets/2026-12-02-le-temoin-des-comptes-avance-son-tick-avant-la-fin-des-executions.md`.
Branche `schedules-per-account`, WT sur les deux postes :
`~/git_workspaces/recherche/03-12-2026-schedules-per-account`.

- Base de reprise c51e566a914194c52ecb97c75683e315c701c7fc.
- Ticket 72a3a785c4 poussé avant correction.
- Correctif 7363dfc9f920a984214438b9f3aa8c1b85f26b05 poussé, propre sur les deux postes.
- Seul Rust changé : le témoin attend file ET registre vides, borne 20 s avec assertions,
  et attend cette fin entre les ticks 11h/12h. Aucun changement de moteur.

Les rouges précédents sont conservés sur PC dans `recherche/pool-green.log`
(21/1/0) et `pool-lib.log` (3501/1/143 ignorés). Ils montrent l'occurrence de midi
sautée parce que celle de 11h tourne encore, puis left1/right2. Le ciblé de reprise
sur c51e566 passe seul 1/0/0 (0,31s) : c'est une course de témoin, pas un rouge
à rejouer jusqu'à vert. Aucun rejeu supplémentaire de cette base.

## État initial : validation en attente de CPU (supersédé ci-dessous)

Sur luciepc, logs distincts conservés sans écrasement :
`~/.cache/rag3weaver-build/recherche/accounts-resume-02dec-{red,green}.log`.
Le premier contient le ciblé de base (malgré son suffixe red, RC0). Le second
contient TÊTE7363dfc9/ARBREpropre mais aucun résultat : la validation `schedul`
est EN FILE dans `poste cpu`, PID contrôleur3381750 au dernier relevé.
Commande bornée timeout15m, POSTE_MEM_MAX32G, CARGO_BUILD_JOBS8,
CARGO_INCREMENTAL0, unique target `~/.cache/rag3weaver-build/target-recherche`.
Lib épinglée actuelle du script de passe :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Aucun SDK ancien réactivé. Aucun service/GPU/PG ni ressource d'autrui modifié.

La commande attend déjà sa place, ne pas la doubler. Consulter son log et
`~/.cache/rag3weaver-build/poste --qui` ; après résultat rouge, diagnostiquer
AVANT toute relance. Après résultat vert : check_features sur le SHA exact
propre sous poste cpu + timeout50m, même target et plafond. Pas de lib entière
d'auteur : le pousseur la joue une fois. Le lot ne touche aucun chemin des
suites additionnelles de tools/poste/required_suites.txt.

## Dépendance et pousseur contrôlés sur luciepc

queue/log/landed.tsv lus : `recherche-declared-schedules`, branche
`declared-schedules-2`, tête f7b82dde42d01947a0e31ffe80b0f43915fadc19,
est encore EN QUEUE, aucune ligne landed. Ne pas déposer le lot enfant comme
indépendant. Après atterrissage : vérifier PR fusionnée et commit ancêtre de
origin/master, puis poser le lot enfant avec sa véritable attestation de features.
Le ticket reste ouvert jusqu'à validation et atterrissage, pas de clôture anticipée.

Les autres lots/sources en cours et les anciens logs sont préservés. Le travail
suivant est le second temps commit_tagged avant commit des fragments, ticket du
30 novembre ; non commencé dans cette reprise. Les autres tickets ont été lus,
aucun résultat ni fermeture inventé.

## Qualification terminée, sans dépôt enfant

Les deux journaux accounts-resume-02dec-{red,green} sont terminés RC0/RC0.
**Le témoin nommé red a PASSÉ cette fois** (1/0/0, 0,31s) sur c51e566 ;
les anciens pool-green/pool-lib restent les rouges qui attestent la course.
La suite schedul corrigée a passé 22/0/0 (2,40s) sur 7363dfc9.

Le premier check_features sur 7363dfc9 a refusé AVANT Cargo l'en-tête du ticket
créé à la reprise : Gravité/Touche manquants et famille témoin non admise.
Le rouge est conservé dans accounts-resume-02dec-features-7363.log. Le commit
1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9 ne change que cet en-tête et sa
chronologie de preuve ; Rust et les 22 juges sont identiques à 7363dfc9.

Qualification exacte **1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9** :
check_features **VERT8/8, rc0**, arbre propre avant/après, sous-module
82df8c08f833fb6fe4a1362dfba7c7288bc7c27f exact ; poste cpu/timeout50m,
j8/32G/target-recherche/lib2589 inchangés. Logs par jeu dans
`~/.cache/rag3weaver-build/recherche/accounts-resume-02dec-features-1b5c-raw/`.
Journal d'attestation (ne pas y ajouter de ligne) :
`~/.cache/rag3weaver-build/recherche/accounts-resume-02dec-features-1b5c.log`,
commence par TÊTE1b5c/ARBREpropre, finit CHECK_FEATURES VERT8/8.
Les refus de fixtures de nettoyage sont attendus, juge global ETAT_SUITE_E2E VERT.

Empreintes SHA256 lues directement sur PC après fermeture des commandes :

| Journal sous ~/.cache/rag3weaver-build/recherche/ | SHA256 |
|---|---|
| accounts-resume-02dec-red.log | c830d60dd13d1dfe8db53a6b13797591f0d2edb3cde89f9340fb0cd5a0ef1183 |
| accounts-resume-02dec-green.log | 9cb67eff203349233c27840130b0ee4db2951c00d6bace633610676ad4647c46 |
| accounts-resume-02dec-features-7363.log | 439074b2ffe5618b43a0db9b746b10df694b22a8ddebe1f2a36cfb3e62e62568 |
| accounts-resume-02dec-features-1b5c.log | 194ede1e7f750bc33164e87afaaa424c6e0e3ce288663d420667e4934b100fa1 |

Contrôle final queue/log/landed sur PC : parent recherche-declared-schedules
toujours en queue sur f7b82dde42d01947a0e31ffe80b0f43915fadc19, aucune ligne
landed. **Aucun enqueue enfant ni doublon effectué**. La source qualifiée
schedules-per-account reste figée à 1b5c ; la présente branche de rapport est
distincte, non déposée. Pas de lib entière auteur ni rejeu des 22 tests après
le changement exclusivement documentaire. Le contrôleur de qualification est
terminé, place CPU Recherche libérée ; autres passes et ressources préservées.

Avant dépôt futur : fetch frais et preuve de fusion effective du parent
(PR fusionnée ET commit ancêtre origin/master), vérification de la tête enfant
et de son attestation. Si repose nécessaire : branche neuve, aucun force-push ;
la nouvelle tête demandera sa propre attestation selon la procédure.

## Dépôt effectif du 3 décembre, 00 h 02

Parent recherche-declared-schedules vérifié après fetch frais : entrée landed
f7b82dde42d01947a0e31ffe80b0f43915fadc19 → d076b4f28040cb43281b79e712d0a7f8e148ba4a,
PR1188 MERGED (mergeCommit df46fa0996eb3459379b74b5c6b9642d3754bf1f).
Les deux commits d076/df46 sont ancêtres de origin/master. Les originaux du
parent f7b82 sont bien ancêtres de la tête enfant 1b5c : le pousseur sait les
exclure via le parent explicite, sans rebase ni changement de tête qualifiée.

Prévisualisation RO merge-tree, base f7b82, enfant 1b5c contre master fraîchement
fetché : aucun conflit de source ; seul docs/nouveautes.md est en conflit.
Le pousseur courant déclare ce chemin merge=union. Sa repose réelle et sa passe
restent les juges finaux, cette prévisualisation ne prétend pas les remplacer.
Arbres enfant propres local/PC, sous-module exact, HEAD==origin à 1b5c.

**Correction du rapport précédent** : le correctif de reprise ne touche que
le témoin, mais le lot enfant COMPLET par rapport à f7b82 touche catalog.rs
(rows_where), donc required_suites.txt exige e2e_code_sync. L'affirmation
initiale « aucune suite additionnelle » était incomplète. Aucun dépôt n'a été
fait sans cette preuve : suite jouée une fois sur 1b5c, sous poste cpu/timeout35m,
confineur délai1800, même target/j8/32G/lib2589 ; 27PASS/0FAIL/0ignored/rc0,
1suite sur1 demandée, 13,68s de tests ; validation-ztq24w_1 VERT.
Pas de rejeu des 22 tests ni de check_features, tête inchangée depuis qualification.

Dépôt accepté **recherche-schedules-per-account**, le 2026-12-03T00:02:26, RC0 :

- branche schedules-per-account, tête 1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9 ;
- rust ; témoin a_closed_account_does_not_play_and_an_account_added_is_taken_at_the_next_tick, suite lib ;
- extra_suites e2e_code_sync ; parent recherche-declared-schedules ; auteur recherche ;
- VUE luciepc:recherche/03-12-2026-schedules-per-account ; RANGER vide, preuves et ressources conservées.

Lecture après retour : une UNIQUE ligne queue.tsv exactement conforme, dernier
log « déposé », attestation copiée par le pousseur :
`pusher/attestations/recherche-schedules-per-account-20261203-000225.log`,
SHA194ede1e7f750bc33164e87afaaa424c6e0e3ce288663d420667e4934b100fa1, identique au journal source8/8.

Nouvelles preuves PC sous ~/.cache/rag3weaver-build/recherche/ :

| Journal | SHA256 |
|---|---|
| accounts-resume-02dec-code-sync-1b5c.log | 30926010fabcd6b3bc211b1af590d4e6cb45cf55d87bbbb7fecf19c18034ad11 |
| accounts-resume-03dec-enqueue-1b5c.log | bae0124b88511b09626b9dcaa37c9f98f8d38e24e1740b666aa5a5e94557d67a |

Les journaux suffixés red/green restent RC0/RC0 : **le ciblé appelé red a passé
cette fois**, jamais relabellisé comme un rouge acquis ; les anciens rouges
pool restent conservés. Le ticket de tick reste ouvert jusqu'à l'atterrissage.
Le dépôt n'est PAS une fusion : attendre le verdict du pousseur, diagnostiquer
un éventuel rouge avant toute relance, puis vérifier PR/landed/ascendance avant
clôture et tout rangement. Aucun master poussé directement, aucun force-push,
aucun retrait de ressources ni autre lot touché. Place de validation libérée.

## Refus navigateur du 3 décembre, 05 h 44 — suivi sans rejeu manuel

Verdict officiel première passe : recherche-schedules-per-account ROUGE
navigateur à05:44:53, rc1, 115PASS/2FAIL/0ignored (117,05s), tête reposée
e53c63c4eedd5309f1821fc8eb9fc44a8b4756a0 sur b5352c2e50.
05:46:37 : « reste en file instable(1/2) » selon le pousseur ;05:46:51 :
seconde passe AUTOMATIQUE avec tty-question-restart-status, tête
23e415fc539f479c877dc9c1a7fe4a3e2d7b3c96. Aucun rejeu/redépôt manuel R,
aucun changement de tête source qualifiée1b5c, de timeout, de file ou de service.
Au dernier relevé : deuxième passe encore à navigateur, pas de verdict final.
Lib3570PASS/148ignored et features9/9 intermédiaires ne qualifient pas cette étape.

### Bruts conservés avant rotation

PC ~/.cache/rag3weaver-build/recherche/proofs-schedules-browser-20261203-054453/.
Sources : pusher-20261203-052908-453-recherche-schedules-per-account/,
ses trois répertoires relance, validation-w8ih_ufz. Copie fichier par fichier,
source avant/après et destination comparées ; 25 fichiers manifestés,757838octets.
Manifeste SHA256 :5b9f9e73e45a126be3a3c248fa6c9329ff20d52d3f348fc5bffbff4d65e6cf8e.
Copie LOCALE sœur suffixée -pc-local,25/25 tailleSHA réempreintés sans écart.
Originaux/logs non modifiés. Les deux JSON archive/manifest sont en supplément
des25preuves ; aucun total de tests inféré de leur nombre.

Les trois relance.log survivants concernent UNIQUEMENT
hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction :
0/1/0 en25,28s puis1/0/0 en2,36s deux fois. Ils ne documentent PAS les isolés
de chat_contextuel. Le verdict officiel cite les deux noms et instable1/2 ;
ne pas reconstruire des bruts manquants ni transformer des isolés verts en
qualification du groupe. Outillage d'écrasement déjà signalé par ED/CP, distinct.

### Deux signatures et tickets existants, pas d'attribution par voisinage

1. Ancre : message humain0 présent, dataset.lit=true jamais observé20s.
   Rapprochement ED66efd990ed14e230e374a9b189070d57d445e54e,
   ticket [ancre ED](https://github.com/L-Defraiteur/rag3db/blob/1bfa139f5e/docs/everything-declarative/tickets/2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md).
   Le correctif et ses qualifications propres ne sont ni intégrés dans cette
   passe ni une preuve de sa chronologie exacte. Aucun vert transféré.
2. chat_contextuel::le_chat_attend_la_sortie_differee_d_une_commande_apres_accord :
   refus dans n.aller(...chat,PRETE) AVANT envoi du message, carte d'accord,
   commande et attente de sortie. Le scénario nommé n'est donc pas atteint.
   PRETE exige #send présent/non désactivé ET #lien.textContent===flux:ouvert
   (texte exact avec espaces : « flux : ouvert »). Le brut ne départage pas
   ces conjoints. PagePrêt, documentcomplete, ancienfalse, en_vol[],erreurs[],
   deux chatsHTTP200 à59/61ms ne suffisent pas à prouver le statut du worker.
   L'absence de SSE dans le journal page ne prouve pas l'absence de SSE worker.

Ticket COMMUN déjà mis à jour par CP, sans doublon :
[deux refus navigateur poignées/backend](https://github.com/L-Defraiteur/rag3db/blob/577d08d381/docs/codeparsers/tickets/2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md),
section « Rapprochement RO du lot recherche-schedules-per-account ».
TTY confirme la comparabilité du prérequis, pas une attente démontrée obsolète
ni une faute du worker ; source comparative1bd170faef. ED conserve ancre à part.
Reste à recevoir et vérifier le verdict officiel de23e415 avant toute conclusion
sur le lot. Cause fine/flake/culpabilité schedules ou TTY non établis.
Aucun nouveau ticket ni copie parallèle de code, correctif ou rejeu engagé.

## Verdict officiel final du lot — 3 décembre06:18:14

La seconde tentative automatique est terminée : le pousseur rend
recherche-schedules-per-account ROUGE navigateur, « second rouge de la même
tête, sans rejeu ». Absence du lot confirmée dans queue.tsv ; aucune entrée
landed pour l'enfant. La source déposée1b5c reste figée, propre et publiée.
Aucun redépôt identique. Attendre une base corrigée compatible puis une
qualification exacte fraîche avant toute nouvelle proposition.

Deux groupes STRICTEMENT séparés, archivés sur PC puis réempreintés localement :

| Passe | Tête composée | Verdict navigateur | Archive sous ~/.cache/rag3weaver-build/recherche/ | Fichiers / octets | SHA256 manifeste |
|---|---|---|---|---|---|
| train +1,06:02:35 | 23e415fc539f479c877dc9c1a7fe4a3e2d7b3c96 | 114/3/0,rc1,116,96s | proofs-schedules-browser-20261203-train-060235 | 16 / 699026 | c4212aa0973fb877666d8dea1c07c8d4c93b07d3bc2c538c1a0d9a9045a4eeb8 |
| isolé,06:18:14 | 378b2755aba758929442f4556abe633239066661 | 116/1/0,rc1,112,40s | proofs-schedules-browser-20261203-isolated-061814 | 16 / 698634 | baf8614a9d68705c97fd3ff7d4116d4943040de7f3a8d28f2e8d85994e0f3dfb |

Sources pusher-20261203-054647-356-recherche-schedules-per-account avec/sans
+1 ; validations respectives validation-z6qauwzk/validation-zk1132s7. Les16
fichiers de chaque manifeste sont comparés source avant/après/destination.
Copie locale de chacune suffixée -pc-local,16/16tailleSHA sans écart.
Extra archive.json/manifest.json/official-events.tsv : métadonnées séparées
du nombre de preuves. Première passe05:44, ses25preuves et ses isolés ancre
restent intacts, jamais fusionnés avec les nouveaux groupes.

### Attribution bornée, propriétaires coordonnés

Le train +1 a trois refus différents de l'isolé :

- chat::tests::resolved_links::the_chat_links_only_a_path_that_exists :
  n.aller(chat,ready) refuse20s AVANT le message « où est le code ? » ;
  aucune résolution/liens de chemin n'est exercée par cet échec.
- chat_contextuel::une_fenetre_qui_n_est_pas_le_chat_compte_les_accords_en_attente :
  n.aller(chat,PRETE) refuse20s AVANT message, seconde fenêtre ou carte.
  Ce n'est pas une carte qui manque ou un compteur d'accords éprouvé.
- open_folder_chat_tests::the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted :
  conversation inconnue67b90ef24e21, champ absent, attente de montage/activation
  non satisfaite ; l'assertion de focus n'est pas atteinte.

Les deux premiers ont même conjonction #send présent/non désactivé et #lien
texte exact « flux : ouvert », non départagée par les bruts. PagePrêt,
documentcomplete,ancienfalse,en_vol[],erreurs[],HTTP200 ne prouvent pas lequel
fait défaut, ni l'absence de SSE du worker. Source23e415 lue, pas seulement
le nom du test. Rapprochement transmis à CP/TTY pour le ticket navigation
existant cité plus haut ; aucune cause commune déduite avec l'ancre/focus.

Focus : ticket existant docs/rag3weaver-archi/tickets/2026-11-23-le-champ-de-saisie-n-a-parfois-pas-le-focus-a-l-ouverture.md,
porteur Recherche ; rapprochement avec l'occurrence Money b6454615fb
NON causal, HTTPchat57ms puis20041ms peut être ouverture/relecture tardive
avec k2 encore retenu dans JavaScript ; absence de ressource k2 ne démontre
pas absence d'appel k2. Diagnostic partagé, pas de polling/sleep ajouté.

L'isolé final ne refuse PLUS ces trois préconditions dans ce groupe, mais
uniquement hive_task_thread::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction
sur dataset.lit=true : message0présent, pagecomplète, calme20s. Ticket ancre ED
existant et source66efd cités, propriétaire informé du verdict exact. Ni ses
verts locaux ni une bissection ne démontrent la cause propre aux rendez-vous.
Le premier groupe et ses trois refus ne sont pas effacés par l'isolé.

TTY reste en queue avec Embar selon queue/log, aucun changement de leur lot
ou de la file. Aucune commande de build, navigateur, retry, redépôt, rebase
ou nettoyage engagée par Recherche dans ce suivi. Aucun GO d'intégration ni
clôture du ticket de tick. Suites d'auteur22/22 et F8 restent historiques sur
1b5c : elles ne qualifient ni la nouvelle base à préparer ni un navigateur vert.
