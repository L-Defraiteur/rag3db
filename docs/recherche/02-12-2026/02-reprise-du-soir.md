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
