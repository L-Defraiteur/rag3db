# Reprise de coordination sur LuciePC — 3 décembre 2026

Relevé initial à 13 h 55–13 h 59 CET, complété après fin du second passage vers 14 h 01. Périmètre : démos Ruche/nect4r,
agents et tickets existants. PC exclusivement ; aucun accès ou transfert vers
la tablette, aucune opération sur clés, console, 7991 ou timer.

## Sources et espace de travail

AGENTS.md, docs/README.md, passation03 du 2 décembre, knowledge dump du
11 novembre et procédure de push consultés. Référence05 retrouvée et lue
dans une archive **déjà sur PC** :
`~/.cache/rag3weaver-build/archi-sauvegarde-tablette-20261203/modifications-personnelles/docs/orchestration/02-12-2026/05-la-demo-d-equipe-pour-codex.md`.
SHA256 : `7ad7f56527edfa7a8523548dcc96a882a031366863bc2678b6d1bb2c1a33aa26`.
Les chemins et consignes de transfert historiques ne sont pas exécutés.

Hostname : `LuciePC`. 201 worktrees inscrits. Worktree de coordination
`~/git_workspaces/orchestration/03-12-2026-reprise-pc`, propre au départ,
HEAD détachée `9783e30b58bcab845598750e38f7150f39723036`.
L'arbre principal n'a reçu aucune modification.

## Pins et propriétaires

| Périmètre | État observé sur PC |
| --- | --- |
| Pousseur réel | `~/.cache/rag3weaver-build/pusher` ; queue vide au relevé. `taken.tsv` garde la clôture ED, déjà atterrie selon log/landed ; ce résidu ne prouve pas une commande active. Aucune mutation de file. |
| Recherche et outils délégués | Les deux lignes landed désignent `d81e1f10aa6226a7dc5efdf0be03823046301a62`, PR1238/1239 ; ascendance vérifiée contre la référence locale origin/master `9783e30b58`. Aucun contrôle réseau nouveau. |
| Board enfant | Rapport11 `6efd90eed1` : composition `41a026b6c9`, 4/0/0 et validation propre ; qualification ciblée, pas intégration master. |
| Colonnes/recherche et architecture | Pins disponibles `66543032df` / `ee96b0b023`, architecture `c786254df7`. Conception du modèle déclaré distincte des preuves de lecture ; aucun nouveau préalable ajouté à la démo. |
| Banc | Seul porteur de `~/git_workspaces/banc/03-12-2026-lecture-board`. Branche active `banc/03-12-2026-deployabilite-capture-bornee`, passée de `671c8f8ed7` à `a125b1dea8` pendant le relevé ; branche et référence distante locale concordent. L'ancienne référence `origin/banc/03-12-2026-deployabilite-ide` reste à `e025c2d9bf`. |
| TTY | WT `~/git_workspaces/tty/21-11-2026-tty-card`, branche `cx-tty-concession-pc-reprise-03dec`, propre, tête `521970dd8a`. Code qualifié `9eaaf77557`, rapport `aecf0bcab4`. Capture à prendre par Banc après son travail board ; aucun doublon. |
| Usage / L1 | Usage reste rendu ; L1 attend, conformément au rapport ED08 et à la consigne de reprise. Aucun redépôt. |

Les pins board/architecture/TTY ne sont pas ancêtres de la référence locale
origin/master : ne pas les annoncer intégrés. Les verts TTY restent ciblés :
le parcours complet est 1/0/0 en 25,35 s, mais l'ancien témoin de persistance
enfant est 0/1/0, séparé et conservé au ticket. Aucun F9 global annoncé.
Les deux manifestes TTY ont été retrouvés sous `~/.cache/rag3weaver-build/archives/`
et leurs SHA256 relus : `47719385…` et `6603bb66…`, identiques au rapport521.
Les fichiers de leurs archives n'ont pas fait l'objet d'un nouvel audit complet.

## Commandes et verrous

La vue `ps` de cette session ne montre que son namespace isolé. Elle ne
prouve pas l'absence de processus hôte. Lecture directe des fiches et des
preuves des propriétaires ; **pas de `poste --qui`**, dont l'implémentation
supprime les fiches des PID invisibles et pourrait les croire morts ici.
Paramètres lus sans changement : 4 places CPU, 2 cœurs libres, GPU card2,
réserve services 19 Gio.

Pin des passes et du banc :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
Son répertoire existe. Le lien `courant` désigne `fc64aca6f3…`, différent ;
aucune substitution à la lib épinglée.

La commande exacte déjà lancée sur `671c8f8ed7` a été suivie jusqu'à sa fin :
`daemon_host::board_deployability_ide_tests::two_agents_answer_deployability_from_real_board_tickets_in_the_ide`,
mode scripté, vrais outils, `--exact`, `-j4`. Résultat **0/1/0 en 70,59 s**.
`validation-p5tp2_if/verdict.json` : **ROUGE, code101, restes[], nettoye:true**.
Cause visible : clic sur citation avant présence du lien ; un message d'arrêt
du backend figure également au journal, sans nouveau diagnostic attribué ici.
Preuves conservées dans `~/.cache/rag3weaver-build/banc-deployability-ide-20261203-671c8f8ed7`.
SHA256 run.log : `e52e34b413ee4e049a67a4a5327f6e8ee74909fd06dd1128144b7fdf3b5a8dc7`.
SHA256 verdict : `1535bd6162f7873ab089f7d2ff15f4cb93e025737a57705c6dd00d95a2a7c4e0`.

Le propriétaire a ensuite lancé `a125b1dea8` à 13:58:40, sous fiche CPU
356488, `timeout 600`, validation à délai480 `validation-22zy8h75`, PID356560.
Ce nouveau passage a également été attendu jusqu'à sa fin : **0/1/0 en
109,45 s**, validation **ROUGE, code101, restes[], nettoye:true**. Le journal
nomme d'abord `scripted child hold was not released`, puis `PoisonError`.
Ces symptômes restent à diagnostiquer par Banc ; aucun vert du film annoncé.
Preuves : `~/.cache/rag3weaver-build/banc-deployability-ide-20261203-a125b1dea8/`.
Aucune relance par la coordination. Le propriétaire avait déjà ajouté le
constat du clic précédent et sa correction au ticket existant du film continu.

## Suite et tickets conservés

Le suivi reste porté par les tickets existants, dans les worktrees de leurs
propriétaires :

- Banc : `docs/banc/tickets/2026-12-03-lire-les-tickets-du-tableau-par-les-outils-agent.md`
  et `2026-12-03-le-film-continu-affame-l-attente-du-navigateur.md`.
- TTY : `docs/tty/tickets/2026-12-03-prouver-la-concession-a-deux-agents-par-les-outils.md`.
- Architecture : `docs/rag3weaver-archi/tickets/2026-12-03-filtrer-les-tickets-par-acteur-et-occurrence-datee.md`.

Ordre maintenu : graphe, faux modèles avec vrais outils, film HD qualifié,
puis seulement tentative réelle avec vérification outils/oracle/film/marge.
Plafond fourni par Lucie : 10 USD/j, déjà dépensé 0.00953016 USD ; marge
arithmétique 9.99046984 USD, **pas un nouvel audit du registre**. Première
borne 0.10 USD. Cette coordination n'a lancé aucun appel payé, build ou test.

## Refus et limite de publication

À 13:57:45, tentative de création de branche propre :
`git switch -c coordination/03-12-2026-suivi-pc`.
Refus code128 : `cannot lock ref … unable to create directory for
/home/lucied/git_workspaces/rag3db/.git/refs/heads/coordination/03-12-2026-suivi-pc`.
Les métadonnées communes sont hors écriture dans ce sandbox. Aucun
contournement, aucun commit ni push. Ce rapport reste un fichier local PC
non suivi, dans le worktree de coordination ; il ne constitue pas un lot publié.

## Suivi du 3 décembre, 14 h 19–14 h 22 CET

Le rapport initial a depuis été publié par la reprise extérieure à ce sandbox :
commit `7fadf344ce`, branche `cx-orchestration-reprise-luciepc-03dec-r1`,
désormais à `8a97cf4105`, identique à sa référence distante locale. La référence05
est aussi présente localement, non suivie ; elle est laissée intacte. Le refus
historique ci-dessus est conservé. Le présent complément reste local non commité.

- **File** : aucun lot en queue, aucun nouvel atterrissage depuis ED1240.
  Usage reste rendu et L1 attend. Aucun enqueue ni reprise de lot propriétaire.
- **Banc** : tête publiée locale `586157f0e2`, WT propre. Le drainage affamant
  est clos séparément (`80f119652b`) ; la prise complète reste rouge.
  Le ticket `2026-12-03-le-fil-ouvert-tot-ne-montre-pas-la-lecture-deleguee.md`
  reste ouvert chez Banc, diagnostic/raccord attribué à Archi. Rapport Archi13
  `c793df41fd` : hypothèse manifest/abonnement, première réponse non capturée,
  donc aucune causalité backend=null prouvée. Pas de rejeu identique ni reload
  correctif du juge. Les deux WT restent propres au relevé.
- **Preuves** : index des sept racines Banc relu, SHA256
  `6109b8544af809bd815e46783bb7436df212bfdc4ddb3150fe2d791608591532`
  conforme au rapport12 ; pas de nouvel audit intégral des films.
- **Concession, prérequis nouvellement levé** : helper TTY `a6d44d5e0d`
  qualifié sur sa source exacte : **2/0/0 en 8,21 s**, rc0,
  `validation-apa0z63b` **VERT/code0/restes[]/nettoye:true**. Journaux
  `journaux-tty/2026-12-03-concession/capture-helper-contracts.*`.
  Cela prouve préparation inactive et relance native avec identités exactes ;
  ni film HD ni CaptureGate qualifiés. Le raccord de capture reste réservé à
  Banc selon son rapport12 ; aucun second porteur ni duplication de fixture.
  Le ticket concession TTY garde la suite et le rouge persistance séparé.
- **Activité** : les fiches CPU/GPU sont vides au relevé, et la dernière
  commande TTY a rendu son verdict final. Cela ne prouve pas l'absence de
  sessions propriétaires actives : `ps` reste isolé. Aucun signal, build,
  test, appel payé, accès tablette ou changement du timer par ce suivi.

La suite de capture concession peut désormais consommer le pin helper qualifié
chez son propriétaire. La reprise du film board attend encore le raccord Archi
et son témoin discriminant. Aucun passage réel n'est déverrouillé par ces seuls
résultats ; budget et prévol restent ceux de la passation.

## Suivi du 3 décembre, 14 h 41–14 h 43 CET

La suite concession déverrouillée a bien été reprise par son propriétaire :
WT neuf `~/git_workspaces/banc/03-12-2026-concession-ide`, branche homonyme,
tête `96fd9a098c`, propre et concordante avec la référence distante locale.
Ticket porteur Banc : `2026-12-03-filmer-la-concession-dans-le-fil-ide.md`.

Le hook d'hôte TTY `8a4c8fc0ba` permet maintenant le même Arc de registre
privé avant l'enregistrement de l'hôte. Preuve brute relue : **3/0/0 en
21,05 s**, `capture-host-contracts.source` exact, rc0,
`validation-dmbp1xbf` VERT/code0/restes[]/nettoye:true. Rapport publié
`1acd90aaf7`, déjà composé par Banc ; aucun vert de film déduit de ces contrats.

Deux refus Banc sont terminés et tracés dans ce ticket : `5bc22fe0cb`,
sous-module absent, code2 ; `12634d2ea1`, import navigateur E0432, code101.
Leurs validations sont rouges sans résidu et nettoyées. Le propriétaire a
corrigé ces prérequis, sans génération ni film lors de ces refus.

La commande exacte de capture `the_shared_dealer_scenario_finishes_from_the_real_task_composer_under_capture`
était active sur `96fd9a098c`, modèle scripté uniquement, `-j4`, même target Banc
séquentiel. Fiche CPU446779 depuis14:40:49, validation PID446853,
timeout900/délai780. Fin exacte constatée avant clôture de ce suivi : **0/1/0
en 29,37 s**, `validation-w98ojtgg` ROUGE/code101/restes[]/nettoye:true.
Attente du composeur non satisfaite après22s : sélecteurs
`[data-task-thread] textarea` et `[data-thread-send]` ; la vue rendue présente
pourtant le fil et « Envoyer ». Cause DOM précise à diagnostiquer par Banc,
pas de réussite métier ou film qualifié annoncé. Refus relié au ticket de
capture existant ci-dessus. Preuves sous
`~/.cache/rag3weaver-build/banc-concession-ide-20261203-96fd9a098c/`.
Pas de commande concurrente, signal ou relance par la coordination.

File toujours vide ; board et Archi restent aux mêmes pins et en attente du
témoin/raccord du fil initial. Usage/L1 inchangés. Aucun passage réel débloqué,
aucun accès tablette ni changement du timer. Complément local non commité,
limite Git inchangée ; une seule notification de cette reprise effective.

## Suivi du 3 décembre, 15 h 03–15 h 05 CET

La capture concession `5279599f28` est maintenant **1/0/0 en97,96s**,
`validation-cs_h6t1s` VERT/code0/restes[]/nettoye:true. Correction du pilote
vers le vrai Composer Tiptap, sans changement produit. Le contrôle ffprobe
rejoué en lecture confirme **1920×1080,63,48s**. Empreinte du manifeste relue
et conforme : `0650eafb43a6de2fcffe7bc149e5512a514a7e7ede4a4e33d28e674f699b0129`.
Le juge scripté est vert ; la revue du propriétaire ne prouve ni activité
enfant live ni interface catalogue complète. Registre réel inchangé selon
la preuve avant/après, zéro appel payé nouveau pour cette prise.

Le vert comporte deux refus auxiliaires **avant fabrique** pour small hors
profil, tracés dans `2026-12-03-borner-les-roles-auxiliaires-du-profil-concession.md`.
La correction TTY `5c25548a5a` vient de finir : source exacte relue,
**4/0/0 en24,25s**, rc0, `validation-a34r4xn9` VERT/code0/restes[]/nettoye:true.
Elle déclare un scout inerte et le route strictement ; son raccord aux gardes
et au film Banc n'hérite pas de ce vert CPU. Fiche CPU490042 observée active
au début du relevé puis rendue à la fin ; aucune commande de coordination.

Avant le réel reste aussi le ticket Banc
`2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md`, publié
`1bcffc9f36` : conserver l'oracle des données, accepter un parcours correct
plus court, ne pas imposer les positions et l'erreur volontaire du scénario.
Banc garde ces suites, TTY son helper ; aucun doublon. File vide, board/Archi
inchangés, Usage rendu et L1 attend. Aucun paiement, accès tablette ou changement
de timer. Complément local non commité sous la restriction Git déjà tracée.

## Suivi du 3 décembre, 15 h 25 CET

Banc a repris le profil trois rôles : prise `fe8d2ad503` **1/0/0 en104,33s**,
`validation-zooevljq` VERT/code0/restes[]/nettoye:true. Relecture directe :
87 événements de fabrique, **aucun refus**, `actual-evidence.scout_calls=1`.
Le témoin exige désormais explicitement le scout réellement exécuté et toutes
les identités admises. ffprobe confirme **1920×1080,64,28s** ; aucune nouvelle
inspection visuelle complète par la coordination. Les anciens refus restent
conservés, et le ticket auxiliaire reste ouvert à cet instant chez son porteur.

TTY a aussi qualifié le profil déclaratif injectable `3bdbd11ad6` : source/rc
relus, **5/0/0 en25,91s**, `validation-tclaox0j` VERT/code0/restes[]/nettoye:true.
Le contrat vérifie des sources alternatives inertes, résolues avant clonage,
et le refus des fabriques scriptées sur un profil différent. Cela ne qualifie
aucun fournisseur réel. Banc conserve le raccord et le juge métier indépendant
du script, encore requis avant un passage réel.

Les trois WT propriétaires relus sont propres ; aucune fiche CPU/GPU au
relevé, sans en déduire l'arrêt des sessions. File vide, pas d'atterrissage
nouveau ; Archi/board et Usage/L1 inchangés. Aucun doublon, appel payé, accès
tablette ou changement de timer. Rapport complété localement, sans commit.

## Suivi du 3 décembre, 15 h 46 CET

Banc poursuit le prévol réel sur `e7e903e22d`, WT propre. Son ticket du juge
consigne maintenant le besoin de recherche naturelle dans le catalogue, avec
verdicts distincts filtre/fiche, recherche naturelle et délégation. Un filtre
traduit par le juge ou une recherche de fichiers ne prouve pas cette capacité.
Le message original conservé côté prévol fait84octets ; empreinte relue conforme
`041ac5350e395f8d68f33abd9651608c74365dbb3191b99014dd768355bff6aa`.

Refus nouveau conservé : `6261fdd08b`, **0/1/0 en1,86s**,
`validation-9wo26gws` ROUGE/code101/restes[]/nettoye:true. list_files trouve
les deux pièces, puis la porte refuse l'exécution Python classée en écriture
sans accord Auto. Le propriétaire a consigné ce refus dans le ticket existant
et préparé `e7e903e22d` avec la commande de lecture `file` ; aucun accord forcé,
aucun vert de cette correction encore observé. Pas de modèle lancé par ce prévol.

TTY a publié le rapport du profil injectable à `8ad9d5d752` ; ses limites
restent explicites : les compteurs des callbacks scriptés ne peuvent pas servir
de preuves de générations réelles. Le juge doit lire les reçus persistés réels.
Banc garde la qualification de ce prévol et du juge, aucune reprise concurrente.
File vide, fiches CPU/GPU vides au relevé, Archi/board et Usage/L1 inchangés.
Aucun paiement, accès tablette, modification de clé/console/7991 ou timer.
Complément local non commité ; refus Git historique non contourné.

## Suivi du 3 décembre, 16 h 08 CET

Prévol des pièces débloqué chez Banc : `59b251abe8`, **1/0/0 en2,15s**,
`validation-u4au2ht8` VERT/code0/restes[]/nettoye:true. Les deux pièces sont
ouvrables par les outils. Provenance et empreinte du message effectif relues :
303octets, SHA256 `b544e46a17a99bb886f29fbc5fcc97d0b385cf60cfcc9098a02ee7d7c41b0ba9`.
Original84octets préservé, besoin de recherche ajouté mot pour mot et seuls
chemins vérifiés ; zéro tentative de fabrique, aucun backend métier créé.
Le refus Python précédent reste conservé, sans accord forcé.

Banc a préparé le juge indépendant et ses tests (`6e22f8ab45`) puis composé
le profil injectable. Tête courante `707f24acc0` : conservation des messages
système et outils réellement rendus, sans modifier le guidage de référence.
Aucune qualification neuve de ce juge ou de cette composition n'est déduite
du seul commit ; Banc garde la suite et le prévol réel complet.

Pousseur : lot documentaire `vision-site-backend-03dec` atterri `7eecb04cf7`,
PR1241 selon log/landed ; ascendance vérifiée sur origin/master local.
Ticket canonique ED `2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md` :
jalon ultérieur, aucun préalable ajouté à la tentative concession actuelle,
aucune publication externe reprise ici. File maintenant vide.

WT Banc/TTY/Archi propres, aucune fiche CPU/GPU au relevé ; board et L1 restent
en attente. Aucun doublon, modèle payé, accès tablette ni changement de timer
par la coordination. Complément local non commité, limite Git inchangée.

## Suivi du 3 décembre, 16 h 29 CET

Seul changement vérifié : les précisions documentaires du jalon site sont
atterries dans `ae0c379e21`, PR1242/1243, concordance log/landed et ascendance
origin/master locale vérifiées. Routes rag3weaver, serveur applicatif composé
ou serveur Rust consommant la bibliothèque sont des options à éprouver ; aucun
serveur ni API consommatrice qualifiés par ces commits. Le backend créé pendant
la mission reste la source du stock/recherche/fiches, avec preuve visiteur.
Ce jalon ne modifie pas les prérequis de l'essai concession actuel.

Banc reste propre à `707f24acc0`, TTY à `8ad9d5d752`, Archi à `c793df41fd`.
Pas de nouvelle preuve de juge ou de tentative réelle observée ; prévol réel
toujours limité aux fichiers de prompt/provenance. File et fiches CPU/GPU vides,
sans conclure à l'arrêt des sessions. Aucune suite d'exécution supplémentaire
déverrouillée pour la coordination, aucun doublon lancé. Timer et périmètre PC
inchangés ; complément local non commité.

## Suivi du 3 décembre, 17 h 12 CET

Banc a avancé à `ce35caa96d`, WT propre. Preuves locales relues dans
`~/.cache/rag3weaver-build/banc-concession-reprise-20261203-1651/` : huit
contrôles du juge verts et cinq contrôles d'appariement verts après rouge
fonctionnel (codes retour 0). Ces contrôles viennent des propriétaires et de
l'autre coordination ; aucun test relancé ici. Le collecteur apparie vingt
appels/réponses du transcript produit persisté de `fe8d2ad503`, sans réponse
orpheline ni appel sans réponse. C'est une preuve d'appariement, pas un verdict
métier ni une preuve de modèle réel.

Le prévol reste explicitement BLOCKED, propriétaire Banc : résoudre les vrais
identifiants des backends nommés et d'origine sur l'hôte vivant, exécuter les
sondes client indépendantes sur le catalogue (recherche naturelle inchangée
comprise), puis relier profil réel et fabriques à la capture UI. Aucun nom de
backend substitué à son identifiant ; aucun retour au callback scripté.
Le ticket existant du juge conserve cette suite, sans reprise concurrente.

Aucune tentative réelle démarrée, aucun nouvel appel payé selon le prévol ;
ce constat ne vaut pas audit du budget. File pousseur et fiches CPU/GPU vides
au relevé, sans conclure à l'arrêt des propriétaires. TTY/Archi, board et L1
inchangés ; aucun travail supplémentaire déverrouillé pour la coordination.
Traces conservées sur LuciePC, timer intact. Complément local non commité,
refus Git historique inchangé et non contourné.

## Suivi du 3 décembre, 18 h 15 CET

Banc propre à `92d5301a61` : identités vivantes et trois sondes client
indépendantes acquises. Nouveau point de reprise relu :
`~/.cache/rag3weaver-build/banc-concession-customer-probes-20261203-1801/preflight-verdict.json`.
Le prévol précédent de 16 h 53 est dépassé. Le témoin natif `b8b84c9502`
est terminé, 1/0/0 en 83,98 s, code 0. Les backends origine et créé sont
ouverts par leurs vrais IDs sur le même hôte ; filtre, fiche connue, fiche
inconnue et identité du backend sont validés par les sondes séparées.

Le juge a rencontré une exception sur `natural_search:null`, conservée dans
`judge.log`. Régression `65c1168937` : neuf contrôles, une erreur attendue ;
correction `1030add9a4` : neuf contrôles verts, logs et codes relus. Son verdict
produit reste NONQUALIFIÉ (code 2), car la recherche naturelle manque.
Le refus de compilation antérieur `47c9248cb8` reste tracé par Banc et n'est
pas un rouge fonctionnel. La délégation NONOBSERVÉE dans ces sondes seules
ne réfute pas le témoin équipe.

Export déclaré 1920×1080, 49,84 s, relevé ffprobe conservé ; aucune nouvelle
qualification visuelle du travail enfant déduite ici. Aucun appel payé ajouté.
Banc rapporte six appels A17 réglés, aucun engagement ouvert et 0,00953016 USD
du jour ; son plafond campagne 0,10 USD limite la marge à 0,09046984 USD et
ne doit pas être relevé. Ce relevé est attribué au propriétaire, pas à un
nouvel audit financier de cette coordination.

Suite toujours attribuée à Banc : brancher les fabriques réelles qualifiées
sans repli scripté et sonder l'interface naturelle effectivement livrée.
Aucun autre propriétaire bloquant déclaré ; aucun doublon lancé ici. File
et fiches CPU/GPU vides au relevé, pins/TTY/Archi/board inchangés. Rapport
local non commité, traces exclusivement PC, timer intact.

## Suivi du 3 décembre, 18 h 56 CET

Banc propre à `c1dec112c2`. Précision directe de Lucie à 18 h 43 consignée
dans son ticket : la recherche naturelle absente du catalogue scripté est un
résultat à mesurer sur le futur catalogue réel, pas une condition métier avant
dépense. Le suivi précédent ne doit donc pas être lu comme imposant cette
réussite préalable. Aucun audit extérieur ni GO supplémentaire ajouté.

Raccord Vertex `359d311056` compilé, puis refus natif terminé : 0/1/0 en
0,16 s, code 101. Preuves relues dans
`~/.cache/rag3weaver-build/banc-concession-vertex-preflight-20261203-1843/`
(`run.log`, `rc`, `preflight-verdict.json`). À l'ouverture du backend,
`models.llm` passe par `connect_llm` avant les fabriques protégées par la garde
de capture. Ce défaut est distinct des sondes métier ; fournir des identifiants
à ce chemin brut ne le corrigerait pas.

Ticket existant conservé :
`2026-12-03-le-profil-vertex-se-connecte-a-l-ouverture-avant-la-garde-capture.md`.
Archi porte la frontière runtime, TTY le helper/profil, Banc l'essai réel.
La fin attendue conserve les identités réelles et une seule autorité de
capture/campagne/Scope, sans réservation supplémentaire ni repli scripté.
Aucune reprise concurrente ni manipulation de clés par cette coordination.

Prévol courant BLOCKED, marqueur première tentative absent, zéro nouvel appel
payé. Budget préalable relu : 0,00953016 USD comptés, plafond journalier 10 USD ;
cela ne relève pas la borne du premier essai. File et fiches CPU/GPU vides,
pins/TTY/Archi/board inchangés. Rapport local non commité, timer intact.

## Suivi du 3 décembre, 19 h 18 CET

Prise runtime confirmée par les rapports publiés : Archi `b8f4d5c16c`, WT
propre `~/git_workspaces/archi/03-12-2026-backend-model-binding`, branche
`cx-archi-backend-model-binding-ro-03dec-r1` ; TTY `3a969e157a`, WT propre.
Le rapport Archi 15 et le rapport TTY confirment deux portes à couvrir :
connexion brute à l'ouverture du backend et construction via `chat_state`
pour lire nom/contexte avant génération. La garde doit précéder les deux.

Ces publications sont des diagnostics source, sans primitive livrée ni témoin
supplémentaire joué. Les cinq contrôles TTY antérieurs ne couvraient pas la
connexion brute du backend. Le rouge Banc `359d311056` reste donc ouvert.
Archi conserve la primitive et ses témoins hermétiques, TTY le helper, Banc
le lancement ; une seule autorité capture/campagne, un seul comptage et Scope
de chaque invocation restent requis. Aucun doublon ni relance ici.

File et fiches CPU/GPU vides au relevé ; aucun nouveau résultat de prévol ni
appel payé observé. Pins lib et board inchangés. Complément local non commité,
traces PC uniquement, timer intact.

## Suivi du 3 décembre, 21 h 36 CET

Archi implémente dans son nouveau WT PC
`~/git_workspaces/archi/03-12-2026-backend-model-binding-impl`, branche
`cx-archi-backend-model-binding-03dec-r1`, tête propre `f6d0021287`.
Le témoin `707d33366c` a d'abord rencontré deux refus de montage conservés :
compilation sans navigateur (`validation-bi2kd1_4`, code 101), puis schéma
de réponse LlmNode absent (`validation-0ky__xo8`). Le rouge causal `423c8d273b`
est ensuite obtenu : 0/1/0 en 1,12 s, fabrique appelée pour les métadonnées.
Le témoin complémentaire donne 0/2/0 avant correction.

Preuves relues dans `~/.cache/rag3weaver-build/archi-model-binding-*.log` :
correction `84290e77fa`, 2/0/0 en 2,55 s ; contrôle renforcé Ledger `211d0e7940`,
2/0/0 en 2,41 s. Verdicts VERT/code 0, sans restes et nettoyés. Les régressions
élargies rencontrent ensuite 58/1/0 : constructeur Vertex dupliqué, corrigé
par réemploi du constructeur canonique `e2881c7381`, puis nouveau montage de
réouverture sans session (58/1/0). Ces deux rouges et leurs validations restent
conservés ; aucune qualification globale déduite des verts partiels.

`f6d0021287` ouvre une vraie session pour ce contrôle. Sa commande de
qualification puis matrice de features est encore en cours au relevé, fiche
CPU `1122011`. Les 59 contrôles de `archi-model-binding-qualification.log`
viennent de terminer verts en 45,91 s ; la matrice de features et le verdict
final de la commande restent attendus.
Une autre fiche CPU `1095197` appartient au cœur C++ hors périmètre : aucun
nettoyage ni doublon. Attendre la fin exacte et le pin qualifié avant composition.

Banc `4c4303b9ea` et TTY `986cbe60cf` ont confirmé leur reprise, WTs propres :
TTY vérifiera la compatibilité, Banc conserve seul composition, prévol et
tentative filmée si vert, sans nouveau GO humain. Aucun essai payé lancé par
cette coordination. File pousseur vide ; des lots documentaires extérieurs
ont atterri, sans déverrouiller cette dépendance. Tickets conservés, traces PC
uniquement, rapport local non commité et timer intact.

## Suivi du 3 décembre, 21 h 59 CET

Fin exacte Archi vérifiée : `f6d0021287`, 59/0/0 en 45,91 s et matrice
F9 9/9 ; `validation-2vlsghb3` VERT/code 0/restes[]/nettoyé. Rapport publié
`525b4d914a` dans le WT séparé backend-model-binding-proofs. Pin transmis,
pas d'intégration master déduite. Banc a déjà composé ce pin (`768274a16a`) :
prévol 1/0/0 en 2,21 s, constructeur fournisseur nul avant capture.

Banc a poursuivi les suites déverrouillées, sans doublon ici. Contrôle du
premier message via le vrai Composer : `13f2fdd137` donne 1/1/0 (six sauts de
ligne de sérialisation supplémentaires, aucun mot ni chemin changé), puis
`01fc9e5dbd` donne 2/0/0 en 11,73 s. Brouillon 303 octets et message réellement
envoyé 309 octets restent distingués ; pas de POST du juge ni modification
produit pour contourner ce refus.

Tête Banc propre `699c0be587` : prévol d'isolation terminé 3/0/0 en 8,76 s,
code 0. Preuves relues dans
`~/.cache/rag3weaver-build/banc-concession-isolation-preflight-20261203/` :
lecture absolue du canari refusée, commande hors domaine refusée par open_root,
recherche sur les cinq fichiers du domaine sans référence du juge. Refus de
capture attendu conservé, zéro constructeur fournisseur et nouvel appel payé
dans ces contrôles. Ces sondes établissent leur périmètre, pas une preuve
universelle d'isolement ni une tentative réelle.

Nouveau volet demandé par Lucie et consigné par les propriétaires : distinguer
catalogue, délégation, règles déclarées/persistées et généralisation sur données
inédites. Le juge de normalisation Banc a sept contrôles unitaires verts après
rouges conservés. TTY `94fa87fa70` prépare l'exécuteur natif sur copie, ticket
`2026-12-03-rejouer-la-normalisation-declaree-sur-copie.md` ouvert ; le rejeu
nommé n'est pas encore implémenté dans cette tête. Ne pas prêter au modèle réel
les règles du scénario historique ni une normalisation persistée non livrée.

File et fiches CPU/GPU vides au relevé, pins lib/board inchangés. Banc conserve
le lancement réel et ses gardes, TTY son exécuteur ; aucune reprise concurrente.
Tickets et refus conservés, complément local non commité, PC seul, timer intact.

## Suivi du 3 décembre, 22 h 20 CET

Premier essai réel concession terminé chez Banc sur `699c0be587` : source,
verdict, coût et fin du log relus dans
`~/.cache/rag3weaver-build/banc-concession-deepseek-first-20261203-shorttmp/`.
Le harnais est vert (1/0/0, 514,32 s, code 0), mais la tâche historique est
ROUGE : catalogue NONQUALIFIÉ, délégation NONOBSERVÉE, normalisation et rejeu
NONQUALIFIÉS. Dix appels DeepSeek/Vertex ont coûté 0,03420102 USD ; dépense
journalière attestée 0,04373118 USD, reste quotidien 9,95626882 USD, marge
mensuelle sous plafond 0,10 USD : 0,05626882 USD, aucune réservation ouverte.
Aucun second essai lancé selon le verdict du propriétaire.

Film conservé : export 1920×1080, 308,72 s selon ffprobe archivé ; Banc a
inspecté trois instants, sans catalogue livré ni enfant visible. Cette
coordination n'annonce pas une nouvelle inspection visuelle. Le premier
montage avait refusé avant capture (socket Unix Chromium trop long), zéro
appel payé ; seul TMPDIR privé raccourci pour l'essai suivant, refus conservé.

Dix-sept appels outils observés, aucun create_backend ni lecteur documentaire
appelé. L'écriture reçoit un JSON inachevé ; le dernier appel atteint
8192/8192 jetons, finish MaxTokens/length, puis le Scope racine expiré refuse
les admissions suivantes. Pas de délégation enfant déduite du mot timeout.
Archi `2f9e0af197`, WT propre concession-first-offline, a relié son diagnostic
au ticket juge existant : octets identiques depuis Finish assemblé jusqu'au
chat, mais trames SSE historiques absentes. Ses contrôles gratuits proposés
(assemblage, sortie tronquée, arrêt terminal du Scope) ne sont pas encore
joués ; aucun relèvement de seuil ni réparation du JSON autorisé par ce constat.
Le warning tokenizer du HOME privé reste dans les preuves Banc, sans faute
de découverte attribuée automatiquement au modèle.

TTY a qualifié l'exécuteur synthétique `f18e19c865` : 4/0/0, validation
`0u44kkl0` VERT/code 0/restes[]/nettoyé ; rapport et ticket à `de3de0f022`.
Rejeu nommé sur copie, données inédites et mémo négatif sont éprouvés sans
modèle. Aucun livrable agent réel n'est disponible pour lui transférer ce vert.

File et fiches CPU/GPU vides au relevé, pins lib/board inchangés. Banc conserve
film/oracle/coût et la suite de l'essai, Archi son diagnostic, TTY le rejeu ;
aucun doublon ni nouvelle dépense ici. Rapport local non commité, traces
exclusivement PC, timer intact.

## Suivi du 3 décembre, 22 h 41 CET

Archi a qualifié les contrôles gratuits SSE/Scope `90de893bdf`, rapport
`23f0cb35fe` : 35/0/0 en 3,60 s et F9 9/9. Logs et confinement
`validation-1iu354k_` relus, VERT/code 0/restes[]/nettoyé ; WTs propres.
Le refus initial (Backend nu, 4/1/0) reste conservé ; le montage corrigé
utilise le vrai hôte/session et l'outil d'écriture. Ces tests ne changent pas
la logique runtime ni le verdict du premier essai réel.

Résultats à conserver pour la suite : fragments synthétiques complets assemblés
sans perte ; payload incomplet refusé sans écriture ; JSON complet avec finish
length reste valide. Les trames historiques manquent toujours. Scope refuse
une nouvelle admission après expiration, mais n'annule pas automatiquement
l'appel déjà engagé. Classification explicite de sortie tronquée et arrêt
terminal de boucle restent à traiter dans le ticket existant, sans seuil relevé
ni relance payante.

Banc propre à `8c7143da36` : contrôle public du nœud TS désormais vert,
1/0/0 en 2,13 s, code 0, résultat 42, zéro constructeur fournisseur.
Preuves `~/.cache/rag3weaver-build/banc-concession-public-node-20261203/`
relues : catalogue → exemples lus → déclaration → rechargement → appel par
nom offert. Refus compilation E0597 et mauvais argument entier conservés ;
correction du seul montage objet. Ce parcours guidé prouve une capacité de la
plateforme, pas sa découverte spontanée par l'agent du premier essai.

Les pistes produit consignées par Lucie (aide de signature, recherche FTS du
catalogue autorisé, hint adressé à l'agent, composition GraphNode selon politique)
restent des cibles, sans les annoncer livrées ni les ajouter au prompt réel.
TTY et board inchangés. Aucun second payé observé ; solde final conservé,
marge mensuelle 0,05626882 USD. File et fiches CPU/GPU vides au relevé.
Aucun doublon lancé ; rapport local non commité, traces PC, timer intact.

## Suivi du 3 décembre, 23 h 02 CET

TTY a étendu les contrôles au schéma documentaire du XLSX et au mémo des
quatorze annonces : pin `e275ef81db`, 5/0/0 en 0,28 s, validation-awmyu2da
VERT/code 0/restes[]/nettoyé, journal et SHA relus. Rapport publié `4d808c499a`,
WT propre. Trois clones aux mêmes colonnes, avec seules Réf/Prix changées,
éprouvent HT/TTC/inconnu ; le mémo réussit l'ancien stock puis échoue sur
l'inédit. Les refus intermédiaires (quinze sorties, comparaison entier/décimal,
liaison résiduelle du mémo) restent conservés. Runner et référence historique
inchangés ; aucune attribution agent ni normalisation du vrai livrable acquise.

Banc propre `1db8d8e1db` : contrôle public TS rejoué dans le HOME privé du
premier réel, mêmes trois sources déclarées, 1/0/0 en 2,12 s, résultat 42,
zéro constructeur fournisseur, confinement VERT/nettoyé. Preuve relue :
`~/.cache/rag3weaver-build/banc-concession-public-node-private-home-20261203/verdict.json`.
Le propriétaire constate que l'aide générique de déclaration était déjà reçue
dans le système rendu : ne pas ajouter de doublon ni en déduire la cause du
choix Python. Aucune découverte spontanée démontrée par ce contrôle guidé.

Ticket tokenizer désormais explicite chez Banc :
`2026-12-03-le-home-prive-du-banc-oublie-le-tokenizer-granite.md`, ouvert.
Sa suite gratuite est la résolution préalable des assets publics et leur
prévol sous HOME privé, sans copie de HOME/identifiants ni nouvel essai payé.
Propriétaire conservé ; aucune reprise concurrente ici. Archi et board
inchangés ; file et fiches CPU/GPU vides. Aucun nouvel appel payé observé,
rapport local non commité, traces PC uniquement, timer intact.

## Suivi du 3 décembre, 23 h 23 CET

Banc propre `f429171a61` : témoin local de livraison différée terminé rouge,
0/1/0 en 9,53 s, code 101. Preuves relues dans
`~/.cache/rag3weaver-build/banc-concession-observation-delayed-20261203-red/`.
Le défaut reproduit est précis : l'observation d'un fil encore actif est
marquée final au lieu de provisional. Le témoin utilise une barrière locale,
le vrai run_teammate et une écriture tardive ; aucun fournisseur payé.
Ticket `2026-12-03-le-banc-snapshotte-un-essai-avant-la-fin-du-modele.md`
conserve la correction attribuée à Banc, sans doublon ici. Aucun vert encore
observé ; ne pas confondre cette correction de collecte avec une amélioration
du parcours agent justifiant à elle seule une seconde dépense.

Rapprochement normalisation `326b5c0861` également vérifié : sept contrôles
du comparateur commun verts ; appliqué aux vrais reçus natifs synthétiques
TTY `e275ef81db`, historique et positif inédit verts, mémo vert sur ancien
stock puis rouge sur inédit. Artefact `documentary-native-judgements.json`
conserve les runID/SHA et zéro appel modèle. Auteur/livrable agent toujours
NONQUALIFIÉS ; aucune règle reconstruite au rejeu.

TTY/Archi/board et pin lib inchangés ; file et fiches CPU/GPU vides au relevé.
Aucun second essai payé observé. Suites conservées chez leurs propriétaires,
rapport local non commité, traces exclusivement PC, timer intact.

## Suivi du 3 décembre, 23 h 44 CET

Banc propre `b8c301346e` : correction d'observation `6129476518`, puis raccord
`f552a1a272` qualifié 1/0/0 en 9,97 s, code 0. Preuves relues dans
`~/.cache/rag3weaver-build/banc-concession-observation-delayed-20261203-integrated/`,
confinement `validation-29cft3kl` VERT. Le rouge `f429171a61` reste conservé.
Le rapport17 confirme une observation initiale provisional/running/pending,
puis une fin attestée par ended et running=false, conservant late-write et le
rapport réellement relu. La fenêtre de collecte existante est réutilisée,
sans délai supplémentaire, nouveau Scope ni changement de modèle/prompt/caps.

Refus de recette `poste cpu 8` avant compilation conservé par Banc ; commande
corrigée en `poste cpu --`, sans le présenter comme rouge fonctionnel.
Ticket d'observation corrigé/qualifié sur branche, intégration encore à suivre.
Ce vert porte sur la collecte, pas le parcours agent, et ne justifie pas seul
un second payé. Le tokenizer reste ouvert, sans correctif déclaré ici.

TTY/Archi/board et pin lib inchangés ; file et fiches CPU/GPU vides au relevé.
Aucun deuxième essai réel observé ni doublon lancé. Rapport local non commité,
traces exclusivement PC, timer intact.

## Suivi du 4 décembre, 00 h 05 CET

Banc propre `6b81467621` : recette des assets publics sous HOME privé qualifiée
sur `bf9eb81839`, 1/0/0 en 5,30 s, code 0, validation-v2g_ueyj VERT/nettoyé.
Preuves relues dans
`~/.cache/rag3weaver-build/banc-concession-private-assets-20261203/green-fixed/`.
Tokenizer et navigateur sont résolus avant HOME puis transmis par chemins
explicites, sans copie de HOME ni identifiants. Le navigateur headless ouvre
réellement about:blank ; index File/Scope et read_file de 132 lignes sont
vérifiés sans avertissement d'index indisponible, zéro fournisseur construit.

Refus causal tokenizer absent `82c7e06a8c` et refus intermédiaire de requête
sur contenu partagé conservés ; correction du contrôle vers Scope uniquement.
Le ticket existant conserve le suivi de la recette à appliquer à toute future
prise. C'est une correction d'infrastructure qualifiée, distincte de la collecte
finale ; ni film modèle nouveau, ni succès métier, ni changement de seuil ou
de budget déduit. Recherche dense toujours indisponible.

Suite réelle toujours portée par Banc, aucune composition ou tentative
concurrente lancée ici. TTY/Archi/board et pin lib inchangés ; file et fiches
CPU/GPU vides au relevé. Aucun deuxième payé observé. Rapport local non commité,
traces PC uniquement, timer intact.

## Suivi du 4 décembre, 00 h 27 CET

Banc a poursuivi seul le deuxième essai, après prévol explicite `4077ea7c51` :
index/BM25 réel de la pièce, lecteur et capture HD prête, assets transmis avant
HOME, mêmes demande/modèle/8192/120 s et plafonds. Le budget restait au
3 décembre UTC : aucune remise à zéro à minuit Paris. Tête documentaire propre
`a08d42339f`, borne effective avant essai 0,05626882 USD.

Fin exacte relue dans
`~/.cache/rag3weaver-build/banc-concession-deepseek-second-20261203-utc/` :
harnais 1/0/0 en 382,47 s, code 0, validation-j1n6si2i VERT, mais catalogue
et normalisation NONQUALIFIÉS. Dix appels outils observés, aucun reçu d'écriture
de déclaration ou de livraison. Sept appels modèle réglés coûtent
0,01385112 USD ; total jour UTC/mois 0,05758230 USD, marge mensuelle
0,04241770 USD, aucune réservation ouverte selon budget-final.json.
Le refus terminal est l'admission du prochain appel sous le plafond mensuel.
Correction au relevé de 00 h 48 : sa borne dépassait la marge au moment du
refus, avec une réserve scout encore ouverte, pas la marge finale ci-dessus.
Ne pas relever les caps ni assimiler le vert du harnais à une réussite métier.

Film conservé et ffprobe archivé dans inspection ; le premier essai reste
intact. L'observation finale et la preuve d'absence de normalisation sont
conservées par Banc ; aucune nouvelle inspection visuelle revendiquée ici.
Le warning scout sans réponse sous 20 s et le refus de plafond restent au log.
Suite d'analyse chez Banc, aucun troisième essai ni doublon lancé ici.

TTY/Archi/board et pin lib inchangés ; file et fiches CPU/GPU vides au relevé.
Tickets existants conservés, rapport local non commité, traces PC, timer intact.

## Suivi du 4 décembre, 00 h 48 CET

Banc propre `d452660df4` : analyse hors ligne `5cf497947a` qualifiée 1/0/0 en
0,02 s ; les cinq réservations orchestrateur historiques sont recalculées
exactement. Journaux et chronologie relus dans
`~/.cache/rag3weaver-build/banc-concession-second-offline-review-20261204/`.
Correction explicite de notre relevé précédent : au refus, 0,05541870 USD
réglés + 0,00561090 USD encore réservés au scout + 0,04050750 USD demandés
projetaient 0,10153710 USD, au-delà de 0,10. Après règlement du scout, cette
même réservation aurait tenu arithmétiquement (0,09808980 USD). Cela n'autorise
ni restitution anticipée, ni reprise du Scope terminé, ni nouvel appel.
Coût final et marge 0,04241770 USD restent inchangés.

Le poids fixe initial représente 74,01 % de la borne d'entrée ; il s'agit
d'octets Debug utilisés comme borne, pas d'un décompte de tokens réels.
Les variantes mesurées gardent les 41 outils et ne sont pas des parcours
modèle qualifiés. Le catalogue racine n'offrait pas directement les lecteurs
documentaires natifs ni run_graph : ne pas leur prêter cette découvrabilité
à partir des seuls contrôles TTY. Suites gratuites consignées au ticket,
sans réduction de capacités ni instruction métier ajoutée.

Aucune troisième tentative ; aucune écriture Ledger ou modification de garde
par cette analyse. TTY/Archi/board et pin lib inchangés, file et fiches CPU/GPU
vides au relevé. Pas de doublon lancé ; rapport local non commité, PC seul,
timer intact.

## Suivi du 4 décembre, 01 h 10 CET

Banc propre `067999047d` : nouveau rouge de découverte `b4303eb781` terminé,
0/1/0 en 6,42 s, code Cargo 101, validation-vumcpg3n nettoyée/restes[].
Preuve relue `~/.cache/rag3weaver-build/banc-public-template-discovery-20261204/verdict.json`.
Le conducteur local part des 41 schémas exacts du réel, découvre notebook dans
l'aide et crée réellement le backend avec le XLSX. Au même pas, le catalogue
reste inchangé et read_declaration refuse le manifeste créé faute de sélecteur
backend offert. Aucun échantillon atteint. Ticket fils existant
`2026-12-04-le-catalogue-du-pas-ne-revele-pas-le-backend-qu-il-vient-de-creer.md` :
Banc garde le rouge, raccord de façade à coordonner avec ED. Ne pas généraliser
ce refus à un pas suivant non testé ni contourner le schéma par argument caché.

Archi a repris le ticket UI d'arrêt quota dans son WT propre
`~/git_workspaces/archi/04-12-2026-task-terminal-quota`, branche
`cx-archi-task-terminal-quota-04dec-r1`, tête `b4e4d50127`. ED a confirmé
l'absence de verrou sur ce périmètre selon le ticket ; Banc garde Nav/film.
Rouge causal local afba2 : 0/1/0, 8,62 s ; projection 9d997 : 1/3/0.
Première correction publiée : 9/2/0, 4,43 s, validation-_i1c5a0_ ROUGE,
sans restes/nettoyée. Les deux régressions concernent la ligne terminale et
la lecture détaillée ; aucun vert global ou correctif final déduit du nom
first-green du log. Reçus et refus conservés, suite chez Archi.

Aucun fournisseur réel dans ces contrôles ; aucun troisième essai lancé ici.
TTY/board et pin lib inchangés, file et fiches CPU/GPU vides au relevé.
Pas de doublon, rapport local non commité, traces exclusivement PC, timer intact.

## Suivi du 4 décembre, 01 h 30 CET

Archi a qualifié la fin de tour visible sur `7631cc46d0`, rapport `e37fa3d097`,
WTs propres : 18/0/0 en 32,72 s et F9 9/9. Logs et confinement
validation-w4he26_4 relus, VERT/code 0/restes[]/nettoyé. Le reçu host ended
et son motif sont conservés dans les deux verbosités ; témoin navigateur sans
reload, mots du refus réellement dans le viewport, autre tâche isolée,
ACK/ancre préservés. « Tour terminé » n'est pas une réussite métier.

Les deux anciens oracles exigeaient une fin cachée ; leurs attentes ont été
adaptées au contrat visible avec ordre/conclusion/absence de doublon conservés.
Le contrôle détaillé attend maintenant la vraie projection verbose. Rouges
historiques intacts, aucun fournisseur réel dans cette qualification.
Pin prêt pour composition par Banc, sans refaire les preuves ; ticket ouvert
jusqu'à intégration et ascendance. Aucune composition concurrente lancée ici.

Banc reste `067999047d` : défaut de catalogue au même pas toujours ouvert,
coordination façade ED conservée. TTY/board et pin lib inchangés, file et
fiches CPU/GPU vides. Aucun troisième payé observé ; rapport local non commité,
traces PC uniquement, timer intact.

## Suivi du 4 décembre, 02 h 12 CET

Banc a composé le raccord ED d5f6cf1392 dans le WT propre
`~/git_workspaces/banc/04-12-2026-public-discovery-ed`, branche
`codex/banc-public-discovery-ed-04dec`, tête a3e964f803. Source exécutée
f2bb4befa2 : le sélecteur réellement offert permet maintenant de lire manifeste
et README du backend créé dans le même pas. Ce blocage précis est levé dans
la composition, sans intégration master annoncée.

Le parcours reste rouge 0/1/0, 6,43 s, Cargo101/enveloppe1 : le carnet notebook
découvert par l'aide ne propose pas de lecteur documentaire direct. Échantillon
NONQUALIFIÉ, autres gabarits non joués ; ne pas généraliser cette absence.
Validation-13axydgk nettoyée/restes[]. Refus initial ERR_MODULE_NOT_FOUND
de la recette UI conservé séparément, avant le contrôle natif sans UI.
Preuves relues dans `~/.cache/rag3weaver-build/banc-public-discovery-ed-20261204/`,
manifeste SHA256 5f13d042186538a238e73dad7dbd099c3d994267d0efd6e4dfb67fbc60175556.

ED porte déjà la découverte publique des gabarits dans son WT
`~/git_workspaces/ed/04-12-2026-template-discovery`, pin 9589ee081c.
Fiche CPU 1617001 observée à 02 h 11, puis fin exacte du contrôle relue :
0/1/0 en 0,13 s, absence de surface publique de découverte avant création.
Validation-oz8_wy_q ROUGE/code101/restes[]/nettoyétrue ; journaux
`journaux-ed/template-discovery-20261204-red-v1/`. Le verrou CPU a été libéré
après ce résultat ; cela ne libère pas la propriété du travail ED. Aucun
second adaptateur ni rejeu lancé ici, Banc garde le parcours public/échantillon.

Archi UI, TTY, board et pin lib inchangés. File du pousseur vide, tickets
conservés, aucune nouvelle tentative payante observée. Rapport local non
commité (restriction Git déjà tracée), traces PC uniquement, timer intact.

## Suivi du 4 décembre, 02 h 34 CET

ED a qualifié la découverte des gabarits avant création sur 9050af69c0,
rapport 367a7a21b3, WTs propres. backend_templates inventorie, recherche et
lit les contrats depuis la même source que create_backend ; aucun nom de
solution injecté. Arguments, chemins, liens hors source, UTF-8 et taille
bornés ; aucune configuration utilisateur lue ni création par cette lecture.

Rouge 9589 conservé ; premier fix aa735 : 29 tests verts mais F9 rouge
sans-feature (-Ddead-code), validation-eqc11es_ nettoyée. Correction de la
frontière de compilation 9050 : 29/0/0 et F9 9/9 exacts, validation-whtbpo_z
VERT/code0/restes[]/nettoyétrue. Les 60 pièces du manifeste du rapport ED
ont été vérifiées ici : aucune différence de taille ou SHA256. Manifeste
3349c82ffd577e61c9fc66a38ba20896325e582279544df4a855fda5475f3afc.
Aucun fournisseur dans cette qualification ; aucun vert prêté à l'union Banc.

Banc a déjà repris les trois commits produit dans le nouveau WT propre
`~/git_workspaces/banc/04-12-2026-template-capacity`, branche
`codex/banc-template-capacity-04dec`, tête 11c1f2da58. Le parcours public et
l'échantillon restent sa propriété et ne sont pas encore qualifiés sur cette
composition au relevé. Pas de second raccord ni rejeu lancé ici.

File du pousseur et fiches CPU/GPU vides au relevé ; propriétaires conservés.
Archi UI, TTY, board, pin lib et tickets inchangés. Aucun troisième payé
observé. Rapport local non commité, traces PC uniquement, timer intact.

## Suivi du 4 décembre, 02 h 56 CET

Banc a atteint les lecteurs publics dans sa composition 8f33d6fc89,
rapport 184c55bd5a, WT template-capacity propre. Recherche par capacité,
contrats lus, choix selon le format XLSX de la pièce : aucun nom de gabarit
ou lecteur injecté. Catalogue initial 42 (outil ajouté et aide de création
changée, 40 autres définitions inchangées), puis 47 après création.
Métadonnées et deux rangées brutes de 12 colonnes portent la bonne empreinte
XLSX b883ce6314e7cb49bce54e29b9bf25a4b281f4edb5c00277f87866d3dcfbe52e.

Les deux rouges du conducteur restent conservés : 2350668, 0/1/0 en 2,25 s,
sélection erronée d'un outil de documentation et argument backend refusé ;
8f33, 0/1/0 en 2,32 s, assertion cherchant columns dans la plage plutôt que
la description. Ce second rouge ne signifie pas absence de données. Le bandeau
reste pris pour entête par défaut : vrais libellés visibles dans row1 et donnée
dans row2, sans reconnaissance métier ou normalisation qualifiée.
Les 26 pièces du manifeste combiné ont été vérifiées ici sans différence,
SHA256 6f42a5793d84c91e1e82e39f92ae74b5a5688c28590329c05f50b02afb7ad662.

Banc poursuit déjà dans son WT propre `~/git_workspaces/banc/04-12-2026-raw-sample-verifier`,
branche `codex/banc-raw-sample-check-04dec`, pin 8878e1f386. Vérificateur de
TEST séparé : rouge 83ff88c57b, 0/8/0 en 0,05 s, validation-xzicw6y5 nettoyée.
Commande verte observée sous fiche CPU 1700406 puis attendue jusqu'à son verdict
final : 8/0/0 en 0,05 s, validation-5906ghwl VERT/code0/restes[]/nettoyétrue.
Identité document/feuille/requête, colonnes et positions recoupées sur les reçus ;
négatifs document, feuille et décalages vérifiés avec baseline positive.
Preuves dans `banc-raw-sample-verifier-{red,green}-20261204/` du cache PC.
Ce vert du critère ne transforme pas les anciens parcours rouges en verts.
Le nouveau parcours natif autorisé reste porté par Banc, aucun doublon lancé ici.

File du pousseur vide, verrou de cette commande libéré après résultat. ED,
Archi UI, TTY, board et pin lib inchangés. Tickets conservés, aucun nouvel
appel payé lancé ici ; rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 03 h 17 CET

Banc a qualifié l'unique nouveau parcours brut sur 23415bd678 : 1/0/0 en
4,92 s, validation-i6s86b8i VERT/code0/restes[]/nettoyétrue, rapport 25601f7f2e.
Les 12 colonnes et deux rangées sont reliées à la pièce par empreinte, chemin,
feuille et positions ; pas de reconnaissance d'entête métier ou normalisation
prétendue. Les 32 pièces du manifeste du paquet banc-raw-sample-native-20261204
ont été vérifiées ici sans différence, SHA256 du manifeste
6e399746978d4c3b348090eb74f723d09e39f9ce42cb95a843fac60327d9e9a1.
Les anciens rouges restent distincts ; aucun fournisseur dans ce témoin.

La suite Banc est déjà reprise dans le WT propre
`~/git_workspaces/banc/04-12-2026-persisted-normalization`, branche
`codex/banc-persisted-normalization-04dec`, pin 2a2f60e5e5. Le double local
scripté écrit puis relit graphe et manifeste via les vrais outils, termine
son tour, puis présente la déclaration persistée à l'exécuteur TTY inchangé.
Ce contrôle ne prouve pas une découverte autonome par modèle réel.

Fin exacte relue : 0/1/0 en 5,62 s, validation-n0bq_nak ROUGE/code101,
restes[]/nettoyétrue. Déclaration détectée sans ouvrir de base, relectures égales,
ended attesté/running=false, mais exécuteur pur refusant le bundle livré.
Le verdict relève declarations/vector_extension hors de son admission et une
frontière graph_runs non pure encore non qualifiée. Lignes inédites non exécutées,
généralisation métier NONQUALIFIÉE. Ne pas supprimer des clés ou élargir
l'exécuteur pour fabriquer un vert ; Banc conserve cette suite au ticket parent.
Premier lancement sans WorkingDirectory : aucun test ni validation, refus de
recette conservé séparément. Preuves banc-persisted-normalization-20261204 sur PC.

File du pousseur et fiches CPU/GPU vides au relevé, propriété des travaux
conservée. ED, Archi UI, TTY, board et pin lib inchangés. Aucun doublon, nouveau
paiement ou rejeu lancé ici. Rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 03 h 38 CET

Banc a publié le refus de persistance/rejeu dans 9828563a2b, WT propre.
Les 16 pièces du paquet banc-persisted-normalization-20261204 sont vérifiées
sans différence ; manifeste SHA256
755836bb47681779c50a62d3a5c02ace166d8f4e23010d19d7a071b8b9f7da53.
Le refus générique ne prouve pas qu'un service modèle interdit était présent ;
les clés identifiées sont declarations=auto et vector_extension=vector.

TTY a pris la suite au ticket existant, cadrage edc577783e puis témoin
5997668454, branche cx-tty-concession-capture-helper-03dec propre. Le périmètre
est la compatibilité des métadonnées identifiées, sans modifier le livrable ni
admettre de capacité exécutée supplémentaire. Chemin d'extension, mode/catalogue
inconnu et graphe actif non pur doivent rester refusés avant ouverture.
Banc garde le parcours et ses reçus ; aucun rejeu agent demandé ici.

Commande déjà lancée sous fiche CPU 1765396 attendue jusqu'à son terme exact :
0/1/0 en 0,08 s, même refus de bundle sur le positif de métadonnées livrées.
Validation-gt2dyy_2 ROUGE/code101/restes[]/nettoyétrue ; journal PC
journaux-tty/2026-12-03-concession/normalization-delivered-metadata-before.log.
Les négatifs du témoin ne sont pas déclarés verts après cet arrêt du positif.
Pas de correctif qualifié à ce relevé, suite conservée chez TTY, aucun doublon.

File du pousseur vide, fiche de cette commande libérée après résultat ; ED,
Archi UI, board et pin lib inchangés. Aucun paiement lancé. Rapport local non
commité, traces exclusivement PC, timer intact.

## Suivi du 4 décembre, 04 h 00 CET

TTY a qualifié e43487cf4e, rapport 1092ad4bba : 7/0/0 en 0,30 s,
validation-rr1ogmpy VERT/code0/restes[]/nettoyétrue. Les valeurs publiques
identifiées sont admises sans réécriture du livrable ; les nœuds actifs restent
strictement ValueNode/RhaiNode. Modes/extensions/catalogues inconnus et nœuds
actifs non purs refusés avant ouverture. Le rouge 5997668454 reste conservé.
Le rejeu privé des octets relus par Banc a réellement été exécuté : trois lignes,
zéro génération modèle, run graph-1a23ef1d451-4, SHA source/copie inchangés.
Les neuf fichiers de l'index TTY ont été vérifiés ici sans différence.

Banc a déjà rapproché ce reçu avec les vrais declare/read et la fin attestée
originale, rapport 4b54c70b60, sans relancer acteur ou runner : 55 contrôles
de provenance/intégrité et quatre contrôles métier verts (ensemble des références
et trois lignes). HT 12345 vers TTC 14814, TTC 23456 inchangé, inconnu absent/null
et jamais zéro. Ces lignes et règles sont celles du double scripté : aucun
succès de conception DeepSeek, catalogue complet, recherche naturelle ou
nouveau parcours IDE n'est déduit de ce rapprochement.
Les six fichiers du manifeste banc-normalization-joined-20261204 ont été vérifiés,
aucun écart, manifeste SHA256
0337a9ce57ab282645c710dc9477368c214e08e3e402ee998fb85efe1e4b28d7.

Le maillon persistance/relecture/arrêt/rejeu sur trois inédits est acquis dans
ce périmètre. Ticket parent maintenu ouvert pour la concession réelle, ancien
rouge 2a2f60e5e5 et films conservés. Aucun nouveau parcours ou essai payant lancé
ici ; aucune suite supplémentaire explicitement déverrouillée pour coordination.
WTs propriétaires propres, file du pousseur et fiches CPU/GPU vides au relevé.
ED, Archi UI, board et pin lib inchangés. Rapport local non commité, PC seul,
timer intact.

## Suivi du 4 décembre, 04 h 21 CET

Banc a prolongé le scénario complet existant vers la recherche catalogue dans
son WT propre `~/git_workspaces/banc/04-12-2026-catalogue-search`, branche
`codex/banc-catalogue-search-04dec`, rapport 7c686d4ded, source fcd69a7bfd.
Fin exacte : 0/1/0 en 10,06 s, code101, validation ROUGE/restes[]/nettoyétrue.
Le double déclare et relit search_vo depuis le gabarit commun ; la requête neuve
« Je cherche une 430d xDrive Coupe » est conservée sans conversion en filtre.
La sonde run_graph refuse SearchSourceNode sous la politique de graphe libre.
BM25 est demandé mais non exécuté ; aucune recherche naturelle qualifiée.

Filtre et fiches restent verts dans ce témoin, fiche VO-00072 recoupée aux
pièces, mais aucun hit/fiche issu de la recherche. Catalogue agent après
création sans search_vo ; façade actuelle limitée aux neuf outils communs.
Le prochain raccord est à coordonner C7/ED/Archi : voie d'appel autorisée d'un
outil déclaré sous l'autorité de la tâche. Banc garde le témoin. Aucun ajout
à l'allowlist, appel direct alternatif ou rejeu du rouge lancé ici.
Les répétitions step_done du wrapper et sa fin « l'agent n'a pas répondu »
sont conservées séparément du refus de recherche ; aucun vert global déduit.

Les 17 pièces du manifeste banc-catalogue-search-20261204 ont été vérifiées
sans différence, SHA256 du manifeste
2d934e60244794b623384722e069c1e19f2f9eec0a71d6b1369113cc0084ad54.
Ticket parent existant actualisé par Banc, films et anciens verdicts conservés.
Ce contrôle API natif ne qualifie ni frontend visiteur, ni conception DeepSeek.
File du pousseur et fiches CPU/GPU vides au relevé ; autres pins inchangés.
Aucun doublon ou paiement lancé. Rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 04 h 42 CET

ED a repris le raccord des lectures déclarées dans son WT propre
`~/git_workspaces/ed/04-12-2026-created-declared-reads`, branche
`cx-ed-created-declared-reads-04dec-r1`, pin publié 15767b486c.
Le ticket parent trace l'attribution C7 : ED garde la façade, Banc conserve
sonde/parcours ; aucun diff parallèle Archi mandaté. Backend::invoke_read est
la piste existante, distincte de run_graph libre. Contrats et autorité doivent
rester ceux du pas et de ses créations ; aucune extension des droits du graphe
libre ou des capacités écriture/fichiers/commandes/modèles n'est engagée ici.

Premier rouge 53740047e8 : 0/1/0 en 0,75 s, fixture mal typée string au lieu de
json pour ValueNode.value. Validation-sys57pne ROUGE/code101/restes[]/nettoyétrue ;
refus correct du validateur avant la frontière recherchée, pas un rouge causal.
Fixture corrigée dans 15767b486c puis commande déjà lancée sous fiche CPU 1868282
attendue jusqu'à sa fin exacte : 0/1/0 en 0,30 s, absence d'invocation publique
autorisée de l'opération déclarée. Validation-37i4yq7q ROUGE/code101/restes[]/
nettoyétrue. Les deux journaux restent dans journaux-ed/created-declared-reads-
20261204-red-v1 et red-v2. Aucun correctif qualifié à ce relevé ; suite chez ED.

Banc/TTY/Archi/board et pin lib inchangés, file du pousseur vide, fiche de la
commande libérée après verdict. Tickets conservés. Aucun doublon, nouveau rejeu
Banc ou paiement lancé ici ; rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 05 h 03 CET

ED a publié le premier raccord invoke_created_tool dans 10cce87bda, puis
79efdff7e3, WT propre cx-ed-created-declared-reads-04dec-r1. Premier refus :
compilation E0616 sur PreparedBackend.manifest_path privé, aucun test joué,
validation-gd3f1g9b ROUGE/nettoyée. Accesseur public repris dans 79efdff7e3.

Qualification suivante terminée : 0/4/0 en 1,04 s, validation-qtq63bsw
ROUGE/code101/restes[]/nettoyétrue. L'invocation publique reste absente pour
le témoin positif ; collision avec outil origine renvoie Null au lieu de 93 ;
le contrôle de capacité échoue sur None ; le négatif graphe libre est arrêté
plus tôt sur une description manquante. Ce dernier ne qualifie donc pas encore
le refus attendu par politique. Aucun vert de capacité, collision ou recherche
n'est déduit de ces erreurs. Logs green-v1 et green-v2 conservés sous
journaux-ed/created-declared-reads-20261204-* ; leur nom ne vaut pas résultat.

Suite et fichiers restent chez ED, aucun correctif concurrent ou rejeu Banc
lancé ici. Banc, TTY, Archi UI, board et pin lib inchangés. File du pousseur
et fiches CPU/GPU vides au relevé ; tickets conservés, aucune nouvelle tentative
payante. Rapport local non commité, traces PC uniquement, timer intact.

## Suivi du 4 décembre, 05 h 24 CET

ED progresse sur son WT propre, pin 14d651d25d. Diagnostic complémentaire :
ValueNode n'est pas snapshot_safe, refus conservateur légitime ; les témoins
ont été repris avec SchemaNode sans assouplir la garde. Le reçu de recherche
commune était déjà atteint, mais ses contrôles ultérieurs échouaient dans
la fixture. Aucun résultat métier catalogue n'en est déduit.

Rouge causal supplémentaire f51871596a : collision d'un nom déclaré tardivement
dans un pas ouvert, 0/1/0 en 0,73 s, validation-vrwjlnng nettoyée. Correctif
4646bb7634 consulte le catalogue courant de l'origine : 1/3/0 en 1,33 s,
validation-yp8x23q8 rouge nettoyée. Fixes de témoins suivants conservent le reçu
Metadata et corrigent la préparation de cible : c1de5a9543, 3/1/0 en 1,01 s,
validation-csh0tw_0 rouge nettoyée, JSON de fixture encore invalide.

Dernière commande 14d651d25d terminée : 3/1/0 en 1,43 s,
validation-gsgh9ycu ROUGE/code101/restes[]/nettoyétrue. Invocation, collision,
autorité/révocation passent ; dernier arrêt avant la politique visée car
la fixture de préparation demande d.report, absent des sorties du graphe.
Pas de qualification globale ni F9 atteint sur cette série, suite chez ED.
Tous journaux red-v3/green-v3/v4/v5 conservés ; aucun rejeu Banc lancé ici.

File du pousseur et fiches CPU/GPU vides au relevé, autres WTs/pins inchangés.
Tickets conservés, aucun doublon ni paiement lancé. Rapport local non commité,
traces exclusivement PC, timer intact.

## Suivi du 4 décembre, 05 h 46 CET

ED a corrigé la préparation du juge dans 5aa9ec5419 : 33/0/0 ciblés,
avec invocation de la recherche déclarée et refus du même gabarit sous la
politique de graphe libre. F9 s'est ensuite arrêté sur une famille de ticket
invalide : validation-c51xnhy1 ROUGE/code1/restes[]/nettoyétrue. Le ticket
2026-12-04-un-temoin-de-creation-peut-accepter-une-validation-invalide.md
reste ouvert pour durcir séparément l'ancien juge ; aucun vert emprunté.
En-tête corrigé seul dans a7975e784d, WT propre, produit/assertions inchangés.

Commande déjà active sous fiche CPU 1966182 attendue jusqu'à son terme exact.
Sur a7975e784d, 33/0/0 ciblés, puis F9 interrompu après cinq combinaisons vertes :
validation-v2sd1_ou ROUGE/code1, signal15, pic10,5Gio/plafond32Gio, aucun oom_kill.
Restes[] et nettoyage confirmé ; fiche libérée après verdict. Origine du signal
non établie ici, aucune interruption émise par cette coordination. Ce n'est
ni F9 9/9 ni une qualification finale. Paquets green-v6/v7 conservés sous
journaux-ed/created-declared-reads-20261204-*, aucune relance concurrente.

ED conserve la suite de qualification ; Banc reste sur son rouge historique.
File du pousseur vide, autres WTs/pins et tickets inchangés. Aucun doublon,
paiement ou rejeu Banc lancé ici. Rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 06 h 08 CET

ED a qualifié le pin a7975e784db7b3d93fc1d229d3e762ae08255859, rapport
50cf7e579c, WTs propres : 33/0/0 et F9 9/9. Validation-qd6w0uhh VERT/code0/
restes[]/nettoyétrue. Les 167 pièces du manifeste ont été vérifiées ici sans
écart ; SHA256 8a6801b6e3157ac112016df83c48be6ce376e2b272227d50e18857e60d682dd5.
La passe green-v7 reste rouge : selon le rapport ED, SIGTERM volontaire après
constat de target disque au-delà de 32Gio (37006417920octets), pas OOM. Après
quiescence/ménage commun, green-v8 distinct, incrémental désactivé et target
final 5032857600octets. Aucune intervention sur ces ressources par ce suivi.

Contrat à reprendre par Banc : invoke_created_tool expose backend, operation,
arguments ; search_vo doit apparaître dans ce sélecteur si admissible, pas
comme alias plat. Backend::invoke_read garde propriété de la tâche, domaine,
lecture prouvée, schémas courants et révocation ; noms/arguments homonymes de
l'origine préservés, aucune permission nouvelle de graphe libre. Recherche
commune réellement invoquée et même gabarit refusé en graphe libre, sans
qualification du classement métier Banc, du frontend ou de DeepSeek.

La composition neuve et la sonde sont désormais déverrouillées pour Banc,
qui conserve ses fichiers et témoins ; pas de copie entière ni de composition
concurrente lancée ici. Son WT reste 7c686d4ded au relevé. Ticket parent et
dette du vieux juge maintenus, tous rouges conservés. File du pousseur et
fiches CPU/GPU vides, autres pins inchangés. Aucun paiement lancé ; rapport
local non commité, traces PC uniquement, timer intact.

## Suivi du 4 décembre, 06 h 29 CET

Banc a composé le pin ED dans son WT propre
`~/git_workspaces/banc/04-12-2026-catalogue-invocation`, branche
`codex/banc-catalogue-invocation-04dec`, rapport a982cc3068. Source exécutée
9e19a3336e : 0/1/0 en 21,27 s, validation-km0xz1e3 ROUGE/code101/restes[]/
nettoyétrue. Refus de compilation E0283 initial conservé séparément, corrigé
par typage du témoin sans changement produit. Le delta ED a été composé sur
cinq fichiers, run_graph et les gardes Banc préservés.

invoke_created_tool est réellement offert et joué : requête « Je cherche une
430d xDrive Coupe » inchangée, recherche BM25 exécutée, 430d devant 420d.
Métadonnées cible/parent/run et avertissement lexical 0,59 sous seuil 0,88
conservés. Ni recherche dense ni compréhension sémantique n'est qualifiée.
Le nouveau rouge vient du double, qui tente de parser comme JSON la réponse
Markdown réellement reçue. Le contrat fiche est offert mais aucune fiche issue
de cette recherche n'est appelée ; la référence complète est absente du rendu,
les rapprochements VO-00001/VO-00022 restent juge-only. Aucun défaut ED déduit.

Banc garde le harnais : lire le résultat effectivement rendu sans fournir de
référence oracle, puis vérifier recherche→fiche. Pas de rejeu après ce rouge
ni de réparation concurrente ici. Filtre/fiches historiques du même parcours
restent verts, catalogue complet et frontend visiteur NONQUALIFIÉS.
Les 22 pièces du manifeste ont été vérifiées sans différence, SHA256
 d021cc5ae13437a4a9004f500caf94dfde914b65c350c83878d8db42067337db.
Tickets, anciens rouges et films conservés. File du pousseur et fiches CPU/GPU
vides au relevé, autres pins inchangés. Aucun paiement lancé ; rapport local
non commité, PC seul, timer intact.

## Suivi du 4 décembre, 06 h 50 CET

Banc a précisé hors ligne le blocage recherche→fiche, rapport e34cc6ee0b,
WT catalogue-invocation propre. Le résultat réel offre seulement un identifiant
court de huit caractères et la version, sans référence métier/UUID complet
ni règle publique de résolution du préfixe. target.id est celui du backend,
pas de l'annonce. Le filtre version est offert mais aucune unicité n'est garantie
par son contrat ; aucune duplication effective n'est pour autant prétendue.
Corriger seulement le parseur Markdown du double ne suffirait donc pas à établir
l'identité ouvrable du résultat classé. Aucun identifiant oracle, lookup secondaire,
modification du harnais ou nouvelle invocation n'a été ajouté par cette analyse.

Constat rc0, pas ouverture réussie : recherche→fiche NONQUALIFIÉE. Le prochain
contrat manquant est une identité ouvrable rendue, ou une règle publique offerte
qui résolve exactement l'identifiant affiché. Ticket parent conservé ; aucune
extension produit/droits ni interface parallèle engagée ici.
Les quatre pièces du paquet banc-markdown-opening-reference-20261204 ont été
vérifiées sans différence, manifeste SHA256
82494bcad0f1d9732c482b7699130524bf09b5c13429c4274f316a1adbf21073.
BM25 et avertissements historiques inchangés ; pas de nouveau parcours à relancer
sur la seule correction de format. Autres pins inchangés, file du pousseur et
fiches CPU/GPU vides au relevé. Aucun doublon ni paiement lancé ; rapport local
non commité, traces PC uniquement, timer intact.

## Suivi du 4 décembre, 07 h 32 CET

Banc a repris le contrat public existant config.returnFields, distinct de
hashsafe, dans le WT propre catalogue-projection, rapport 81da3b6a02,
source 3ddfdb400c. Le double lit l'exemple via backend_templates, projette
l'identité déjà déclarée sans la modifier, recherche puis ouvre UNE fiche par
la référence exacte du premier résultat. Aucun identifiant oracle ou filtre
version de secours : VO-00001 est réellement rendue, fiche hybride 11300TTC.
Six contrôles métier et 41 vérifications de rapprochement passent sur les reçus ;
les cinq contrôles du lecteur Markdown sont conservés. BM25 lexical et ses
avertissements restent distincts d'une compréhension sémantique ou preuve UI.

Le contrôle natif reste ROUGE 0/1/0 en 25,15 s, validation-d55hrkam nettoyée :
le MockLlm final refuse 6241tokens/max4096 avant step_done, malgré le contrat
32768 du wrapper. Aucun vert de clôture déduit de l'API métier acquise.
Les 17 pièces du manifeste banc-catalogue-projection-20261204 sont vérifiées
sans écart, SHA256 d6b4284323026b742545b7ee2815db80aba7274443fb17e730a0ff71c5d5ddb6.

Banc porte déjà le correctif limité du double dans son WT propre
`~/git_workspaces/banc/04-12-2026-scripted-termination`, branche
`codex/banc-scripted-termination-04dec`, pin f5d324108f. Mandat tracé au ticket :
témoin isolé puis alignement du mock sur son contrat annoncé, sans supprimer
l'historique ni émettre step_done depuis le juge ; un seul parcours après preuve.
Commande observée sous fiche CPU 2144991 attendue jusqu'au résultat exact :
0/1/0 en 0,01 s, ContextOverflow4115/max4096, validation-0f480bfg ROUGE/code101/
restes[]/nettoyétrue. Ce contrôle isolé est distinct du reçu original6241/4096,
conservé. Aucun correctif qualifié à ce relevé ; suite chez Banc, pas de doublon.

File du pousseur vide, fiche de commande libérée après verdict, autres pins
inchangés. Tickets, anciens rouges et films conservés ; aucun paiement lancé.
Rapport local non commité, traces exclusivement PC, timer intact.

## Suivi du 4 décembre, 07 h 55 CET

Banc a qualifié la clôture du double sur 231286a942, rapport 98b71517f4,
WT scripted-termination propre. Témoin isolé : même historique, rouge0/1/0
puis vert1/0/0 en0,01s, validation-8hsjk2p7 VERT0/nettoyé/restes[]. Le mock
terminal est aligné sur32768 déjà annoncés par son wrapper ; aucun historique
supprimé ni changement produit/budget/délai. L'isolé4115 n'est pas présenté
comme reproduction exacte du prompt complet6241, conservé dans l'ancien rouge.

Unique parcours complet : 1/0/0 en10,24s, validation-imucte43 VERT/code0/
restes[]/nettoyétrue. Les6241tokens et62tours sont conservés ; après la fiche,
le double émet step_done, réponse ok/succeeded puis acceptation hôte attestées.
30→31appels racine : seule la clôture est ajoutée. Six contrôles métier et
44rapprochements verts, recherche BM25 et fiche exacte sans secours oracle.
Clôture API scriptée acquise ; frontend/visiteur, DeepSeek et équipier persistant
restent NONQUALIFIÉS. Aucun vert de délégation déduit des callbacks enfant.

Les39pièces du manifeste commun ont été vérifiées ici sans différence,
SHA256 f290616494c5dac8e9e1877e71d32f018770dce64c3ab4d75f727fa80f692977.
Première lecture du manifeste avec une base relative erronée : FileNotFoundError,
aucune mutation ; reprise sur la racine cache commune correcte. Anciens rouges,
films et coûts conservés. Ticket parent maintenu pour les jalons réels distincts.
File du pousseur et fiches CPU/GPU vides au relevé, autres pins inchangés.
Aucun doublon ou paiement lancé ; rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 08 h 16 CET

Banc a publié le prévol gratuit079e05036d puis précision8032354582 : nouveau
payé toujours BLOQUÉ. Le juge métier est compatible mais le collecteur réel
concession_attempt reste run_graph-only ; il doit passer par la vraie boîte
invoke_created_tool. Capture HD historique vérifiée, aucune capture fraîche
armée ni admission future démontrée. Les5pièces du prévol sont vérifiées sans
écart, manifeste4d4036f4330b5458bd38fd1722c1d7f2c4562f01989fa2cdae3d6f8c41a73d29.

Relevé Banc du registre commun :46lignes,23appels réglés0,05758230USD,
aucune réserve ouverte. Jour UTC4 sans événement propre observé, mais le
plafond mensuel0,10 ne se réinitialise pas : marge0,04241770USD. La borne
0,10/essai n'est pas un nouveau crédit. Aucun gain de réserve déduit des
capacités nouvelles, qui ajoutent aussi du poids au catalogue ; scout concurrent
à inclure dans la future mesure sans libérer sa réserve avant règlement.

Banc a déjà repris la suite gratuite dans son WT propre
`~/git_workspaces/banc/04-12-2026-collector-day4`, branche
`codex/banc-collector-day4-04dec`, pin c2293f55c8. Ouverture UTC4 distincte
préparée pour nos seules voies Banc/PC selon mandat C7 tracé au ticket, SHA
b6148c5c358c02418a528bbe09af157da916cba8919269d0fbf88c4dc1aa2f04 vérifié.
Les pièces UTC3, charges mensuelles, registre/prix et marqueurs restent conservés.
Ce document ne constitue pas un GO payé : raccord collecteur, négatif autre
tâche, admission mesurée et capture fraîche restent à qualifier chez Banc.
Aucun doublon lancé ici. File du pousseur et fiches CPU/GPU vides au relevé,
autres pins inchangés. Rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 08 h 37 CET

Banc a qualifié ouverture UTC4 et collecteur sur22bc2faed7, rapport cd493ee9af,
WT collector-day4 propre. Refus de compilation E0597 conservé, puis rouge causal
8ac14188c9 :0/1/0 en23,79s ; vert1/0/0 en16,53s, validation-nt6qo04y
VERT/code0/restes[]/nettoyétrue. Collecteur concession_attempt par vraie boîte
de tâche invoke_created_tool, six contrôles métier verts, backend réellement
créé par autre tâche refusé explicitement, branche legacy run_graph éprouvée.
Aucun contournement de cible ni modification de politique produit.

Ouverture UTC4 acceptée par Campaign/state, couverture limitée aux voies Banc,
charges mensuelles conservées. Mesures contrefactuelles natives Ledger.check,
sans réservation ni fournisseur : premier input réel + catalogue actuel +
scout historique projettent0,09603060USD sur le mois (admis) ; ancien historique
gonflé + catalogue livré + scout projettent0,10960980 (refus). Ni admission
future effective ni coût de mission complète garantis. Marge mensuelle réelle
inchangée0,04241770USD ; réserves concurrentes à relire avant chaque appel.

Les59pièces du manifeste commun ont été vérifiées sans différence, SHA256
0614d27b738893e3ec5d5cac1529ce6fbbcce9040c6b0fb4e34e0277f7ddee21.
Capture fraîche toujours NOT_ARMED, aucune nouvelle entrée payée lancée,
anciens lanceurs/marqueurs conservés. Aucun GO payé global déduit de ces verts.
Tickets, anciens refus et films conservés. File du pousseur et fiches CPU/GPU
vides au relevé, autres pins inchangés. Aucun doublon ou paiement lancé ici ;
rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 08 h 57 CET

Banc a pris le prévol capture fraîche dans son WT propre
`~/git_workspaces/banc/04-12-2026-real-capture-barrier`, branche
`codex/banc-real-capture-barrier-04dec`, cadrage b0be0707bd puis code ee54f38b79.
Mandat gratuit C7 consigné au ticket parent : vrai profil/Sources, ouvertureUTC4,
hôte jetable port0 hors7991, première image IDE nativeHD persistée et encodeur
validé avant clic, arrêt offline avant constructeurSDK. Aucun ADC/clé, réponse
modèle ou rejeu métier prévu ; registre inchangé à prouver.

Aucun paquet d'exécution ou verdict frais encore observé à ce relevé ; code
publié ne vaut ni capture qualifiée ni autorisation de paiement. La future
tentative devra armer sa propre capture. Suite déjà portée Banc, aucun doublon
ni lancement de prévol ici. File du pousseur et fiches CPU/GPU vides ; autres
pins/tickets inchangés. Rapport local non commité, PC seul, timer intact.

## Suivi du 4 décembre, 09 h 20 CET

LuciePC confirmé. Banc a qualifié le prévol HD gratuit du vrai profil : source
fa3068e3e7, rapport17 cfcc453983, WT real-capture-barrier propre et publié.
Rouge fb91a9f756 conservé : mauvaise assertion du harnais sur le catalogue du
collecteur, sans lacune produit démontrée. Vert 1/0/0 en 17,68 s,
validation-77kx5fne VERT/code0/restes[]/nettoyétrue. Les 42 outils du vrai tour
racine, dont create_backend, sont observés sans injection.

Hôte jetable 41873 ; première image IDE durable et reçu encodeur valides avant
clic/génération. Film 1920×1080, 25 images/s, 9 s ; Banc a inspecté première JPEG
et exports 0/6 s (but et pièces, puis refus SDK lisibles). Scout et racine
atteignent la barrière offline avant SDK/auth/fournisseur ; constructeur zéro.
Ce prévol ne prouve ni scénario métier, ni visiteur, ni terminaison complète.
Gate désormais fermée : chaque future tentative doit refaire sa propre capture
et contrôler jour, réserves, Sources, outils et marge. Aucun troisième payé
n'est autorisé par cette preuve ; aucune suite supplémentaire déverrouillée
n'apparaît dans le ticket parent à ce relevé.

Les 231 pièces de proof-sha256.txt ont été vérifiées sans différence, SHA256
6d01f1f74ec07ceb3c3e7df866f9293dff727426445b94daa817175c39980e6f.
Registre toujours 46 lignes, SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 ;
23 appels réglés, 0,05758230 USD, marge mensuelle 0,04241770 USD inchangée.
Files du pousseur et CPU/GPU vides au relevé ; propriétaires et tickets conservés.
Aucun doublon ou paiement lancé ici. Rapport local non commité (restriction Git
partagée déjà tracée), PC exclusivement, timer intact.

## Suivi du 4 décembre, 09 h 43 CET

LuciePC confirmé. Nouveau constat visiteur Banc f892e496f5, rapport18, WT
visitor-bindings propre et publié ; contrat documentaire ED 3262d2d1b5 également
propre et publié. Sur les reçus du parcours 22bc2faed7, atelier-vo/b73f8b8b17b1
est bien créé par la tâche ; declare et read_declaration concordent, les outils
catalogue_vo/fiche_vo/search_vo existent, mais le manifeste livré ne contient
aucune routes. Verdict ROUGE_DECLARATION_VISITEUR_ABSENTE conservé au ticket
existant servir-un-site-depuis-un-backend-cree-par-les-agents : arrêt avant
serveur, navigateur et film. Le rc0 du contrôle classe ce manque ; il ne vaut
ni vert visiteur ni démonstration de défaut runtime.

Trois pièces de contrôle et cinq pièces sources vérifiées sans différence ;
SHA256 du manifeste proof-sha256.txt :
1a3ec62ec707489b43a941ce8ff997da1ad4a8fe34d6800172ea20d4ca236eeb.
La livraison des liaisons et de l'interface reste portée par les agents du
scénario ; le juge ne les invente pas. Le prototype local décrit par ED ne
qualifie pas une porte publique générale. Parcours navigateur toujours bloqué
par cette livraison ; aucun doublon, service ou essai payé lancé ici.

Files pousseur/CPU/GPU et fiches vides ; pins TTY, Archi, ED créé, Banc capture
et board inchangés, WT vérifiés propres. Visibilité des processus limitée au
namespace de cette session : aucune absence de propriétaire déduite. Registre
46 lignes, SHA256 1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01
inchangé ; marge mensuelle 0,04241770 USD. lib-des-passes inchangé. Traces et
tickets conservés sur PC ; rapport local non commité, timer intact.

## Suivi du 4 décembre, 10 h 04 CET

LuciePC confirmé. Banc a prolongé le scénario visiteur scripté dans son WT
visitor-bindings : cadrage 33c2056ed0, source f4543b9db5, rapport19 87a2f739ca,
WT propre et publié. Premier contrôle natif terminé en rouge : 0/1/0, 110,77 s ;
validation-a8g3rcoq ROUGE/code101/restes[]/nettoyétrue vérifiés. Compilation
réussie ; timeout de teammate_running avant sauvegarde état/tours. La réponse
à la recherche publique backend_templates query=routes n'est pas observée :
aucune conclusion produit sur sa disponibilité n'est justifiée.

La piste stage61 non terminal après step_done(false) reste une hypothèse source.
Le ticket visiteur existant conserve le refus et attribue à Banc la suite :
rendre l'état et les tours durables avant timeout/nettoyage, puis établir la
réponse à la clôture, sans relever le délai ni rejouer à l'aveugle. Aucun second
run lancé ici, aucun doublon de cette suite propriétaire. Rouge18 conservé,
aucun serveur/navigateur/film visiteur ni nouvelle preuve publique.

Preuves privées banc-visitor-contract-discovery-20261204 relues ; SHA256 du
verdict : d78cbb0fd296c5f3a4371f60be2e9ea29f98d1ecf84e1c020ff6275b8ce1dad2 ;
launch.log : 7f545bc1d5d3d4d713f5b8538b8ce8a95e4ad37396f621b4e8315a7dab7e6a08.
Registre toujours 46 lignes et SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 ; aucun paiement.
Files pousseur/CPU/GPU et fiches vides au relevé, autres pins suivis et lib des
passes inchangés. Rapport local non commité, PC exclusivement, timer intact.

## Suivi du 4 décembre, 10 h 25 CET

LuciePC confirmé. Banc a qualifié la collecte durable avant nettoyage : rouge
isolé 3eb68ddba7 puis vert bac9f99b20, 1/0/0 en 0,01 s. Validation-f65xj3_i
VERT/code0/restes[]/nettoyétrue ; le contrôle synthétique couvre arrêt et timeout.
Une seule sonde native courte 4149f1a0cd a ensuite terminé en rouge vérificateur :
0/1/0 en 22,53 s, validation-jkw5z6zj ROUGE/code101/restes[]/nettoyétrue.
Rapport20 138e4beda8 publié, WT visiteur propre ; aucun scénario entier rejoué.

Cette fois le transcript est conservé avant nettoyage : backend_templates
query=routes retourne réellement ok:true, source:create_backend, templates:[] ;
aucun candidat sur ce chemin précis, sans conclusion sur toute documentation.
Le retour step_done est aussi présent dans le transcript : ok:true et
succeeded:false. Le vérificateur le cherchait dans la mauvaise portée, les
entrées modèle suivantes. Snapshot running:true à la borne réduite de20s,
pas de ended terminal démontré ni de réussite de mission. La collecte isolée
verte ne transforme pas la sonde rouge en vert global.

Les 11 pièces du manifeste ont été vérifiées sans différence, SHA256
98090655dbe47ddff06b69401df18addaef032429d1421ba703785e24d3609c8.
Refus et limites conservés dans le ticket visiteur existant. Suite propriétaire
Banc : corriger la lecture du vérificateur depuis le transcript ; autre voie de
contrat public à examiner seulement selon mandat, sans répétition aveugle.
Aucun doublon lancé ici, aucune route/interface ou preuve navigateur produite.

Files pousseur/CPU/GPU et fiches vides ; autres pins et lib-des-passes inchangés.
Registre 46 lignes, SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, service ou déploiement. Rapport local non commité, PC seul,
timer intact.

## Suivi du 4 décembre, 10 h 46 CET

LuciePC confirmé. Lecteur de reçus Banc corrigé hors ligne sur 21a2947302,
rapport21 8541289edf, WT visiteur propre et publié. Rouge9d78dc9893 (7OK/1erreur),
refus intermédiaire NameError950eb9a43c (3OK/5erreurs), puis 8/8 contrôles Python
verts et lecture réelle rc0 ; sources/logs/refus conservés. Corrélation par
transcript/manifeste, pas, occurrence assistant, outil et tool_call_id/réponse ;
mauvais appel/pas/outil, absence, ambiguïté et désaccord refusés.

Le vrai short-failed-closure du pas1 est retrouvé : appel accepté, succeeded:false,
successful_closure:false ; ended non inféré. Le rouge natif du rapport20 reste
rouge, sans nouvelle sonde ni scénario relancé. Onze pièces vérifiées sans
différence ; SHA256 du manifeste :
2824e54f1ca9a475d452ee2a5892f22a67fe391df2e2dfd349d8b88243c73eaa.

Le ticket visiteur attend désormais le constat documentaire ED avant nouvelle
sonde. Pin ED documentaire toujours3262d2d1b5 ; aucun nouveau constat libérant
cette suite observé. Recherche routes vide et absence de livraison visiteur
inchangées. Aucun doublon lancé ici. Files pousseur/CPU/GPU et fiches vides,
autres pins et lib-des-passes inchangés. Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, service ou déploiement ; rapport local non commité, PC seul,
timer intact.

## Suivi du 4 décembre, 11 h 08 CET

LuciePC confirmé. Le préalable documentaire ED est livré : source bad60a46b5,
preuves146413a780, deux WT propres et publiés. Le carnet livré comporte désormais
un exemple générique routes→outil de lecture→vue : README découvrable par query
routes, chemins examples/local-read.routes.json et examples/note.html fournis
par ce README. Opt-in, aucune route activée dans le manifeste, aucun moteur ou
droit changé. Le contenu ne contient pas de recette concession.

Rouge causal78e3cedda8 :0/1/0 avant contenu ; vert même sourcebad60a46b5 :3/0/0.
Refus sous-module absent red-v1 et filtre inexistant/0test green-v1 conservés.
Validation finale-rf8of8xb VERT/code0/restes[]/nettoyétrue. Le superviseur vert
du red-v2 atteste son rouge attendu et ne transforme pas le test en réussite.
48 pièces vérifiées sans différence ; SHA256 du manifeste :
8a89a0b40907258ed212fe21c4458304adf6a795173798705069377efc8bc89d.
Preuve CPU sans base ni HTTP, record de rendu synthétique : ni vrai tour agent
Banc ni navigateur/publication publique qualifiés.

La dépendance documentaire de la prochaine découverte Banc est donc levée.
Le ticket existant garde à Banc la réception sur son profil : découvrir routes,
lire le README candidat puis ses chemins fournis. Son WT reste propre au pin
8541289edf ; aucune réception nouvelle observée. Suite propriétaire identifiée,
aucun doublon de sonde lancé par cette coordination, aucune intégration supposée
ni chemin technique injecté dans un prompt métier.

Files pousseur/CPU/GPU et fiches vides ; autres pins et lib-des-passes inchangés.
Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, service ou déploiement. Tickets et refus conservés sur PC ;
rapport local non commité, timer intact.

## Suivi du 4 décembre, 11 h 29 CET

LuciePC confirmé. Banc a reçu le contenu EDbad60a46b5 et qualifié sa découverte
dans un vrai tour scripté, source38aafdd281 :1/0/0 en1,83s,
validation-tudoob0p VERT/code0/restes[]/nettoyétrue. Quatre appels effectifs :
query routes→notebook retourné→README→deux chemins extraits de ce texte, chacun
lu via backend_templates. Aucun chemin exemple injecté dans le prompt métier.
Clôture réussie de l'inspection seulement, explicitement sans site livré.

La livraison préparée sur9be047eabb est arrêtée avant exécution : compilation
rc101/E0596, shutdown mutable demandé à travers Arc<Backend> dans le harnais.
Ni test de livraison joué, ni serveur, navigateur, film ou première image.
Rapport22 38e6140058 publié, WT visiteur propre ; refus et ticket existant gardés.
Suite portée Banc : retrouver la propriété unique du Backend après jonction du
serveur avant shutdown, sans réouverture/copie de base ni changement de droits,
puis qualifier la livraison en s'arrêtant au premier rouge. Aucun doublon ici.

15 pièces de découverte et6 pièces du refus vérifiées sans différence.
SHA256 manifestes :
29cbe06fc04f0be884ebbe9fe57142d26912222405c830c17c80f188a522e343 (découverte),
f74a5e1cf96c63238ecbb89f8a433613f4abdf25c63253cc0fa292c8324668b7 (livraison).
La découverte acquise ne qualifie ni livraison métier ni visiteur public.
Files pousseur/CPU/GPU et fiches vides ; autres pins et lib-des-passes inchangés.
Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, déploiement ou service lancé ici ; rapport local non commité,
PC exclusivement, timer intact.

## Suivi du 4 décembre, 11 h 50 CET

LuciePC confirmé. Banc a corrigé la possession du Backend dans le harnais sur
c4ae714b7f : compilation acquise en54,51s, ancien E0596 conservé. Le chemin
shutdown après jonction est compilé mais non exercé. Rapport23 c3391ab476,
WT visiteur propre et publié. Nouveau témoin natif0/1/0 en112,02s,
validation-f6y4sxur ROUGE/code101/restes[]/nettoyétrue ; borne110s inchangée.

La collecte durable établit le premier refus : dealer-inspector ne peut commiter
la déclaration tools/catalogue_vo.mmd, identité Git absente sous HOME privé,
rien écrit pour ce fichier. Préparation du harnais en cause, sans lacune de
contrat routes démontrée. Filtre invalide ensuite, question bloquante et
step_done ok:true/succeeded:false ; attente du superviseur, pas succès.
Stage0 : aucune route/vue tentée, aucun navigateur/film/première image.

Dix-huit pièces vérifiées sans différence ; SHA256 du manifeste :
b7eccca0bd5d0e9001ed4c7299723da70195f49bf8473f65349c5f8faa455946.
Le ticket existant garde à Banc la suite : identité auteur/committer Lucie
explicite au seul sous-processus jetable, sans configuration globale ni levée
d'isolation HOME/droits. Pas de nouveau run ou doublon lancé ici.
Files pousseur/CPU/GPU et fiches vides ; autres pins et lib-des-passes inchangés.
Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, déploiement ou service lancé ici ; rapport local non commité,
PC exclusivement, timer intact.

## Suivi du 4 décembre, 12 h 11 CET

LuciePC confirmé. Identité Git isolée qualifiée par Banc, recette1e923b2c52,
rapport24 db6602ef37 : contrôle sans identité rc128 puis quatre variables
auteur/committer personnelles seules rc0, aucune configuration copiée/modifiée.
La reprise native a passé les commits de déclaration, puis refusé le script
qui présumait backend dans declare_set, propriété non offerte. Rouge0/1/0,
5,76s, validation-_a8do9au ROUGE/code101/restes[]/nettoyétrue ; ticket conservé.
Les4+18pièces de ces deux preuves ont été vérifiées sans différence ; manifestes
cc70c8479e673483440f152f1a16d026e51351755869e6b0c9eec510cb30f61b et
ab695fbfe775279304a9339043e0b0f0dd15f06a28be3fd36866e7cb165451a3.

La suite Banc6f0d90cd49 était déjà sous verrou CPU2570484 à notre arrivée.
Aucun doublon : attente de sa fin exacte, validation-aw89myms désormais
ROUGE/code101/restes[]/nettoyétrue, 0/1/0 en28,74s ; fiche libérée. Compilation
et étapes suivantes ont donc été jouées. Constats bruts avant rapport propriétaire :
les six contrôles métier API sont verts ; visitor-film.json conserve un WebM et
l'instance77aa2ce8b745 servie en boucle locale40561, sans token fourni. Ce fichier
ne vaut pas qualification visuelle du film par cette coordination.

Le navigateur reçoit200 et un tableau JSON de recherche, mais sa vue affiche
« Rendu recherche inattendu », refs/rows vides et card:null. Les captures d'état
suivantes gardent cette erreur ; ni filtre/fiche ni prix rechargé qualifiés.
Le test finit sur un unwrap de décodage JSON « expected value » dans le harnais.
Diagnostic final et manifeste propriétaire encore absents au relevé ; ne pas
confondre premier échec UI observé et panic final. Suite laissée à Banc, aucune
relance ou modification de ses fichiers. SHA256 visitor-after-search.json :
37def5088fd070d8c2f341645a8c8d1ed42e57c9901777f3d8b09f3206857c0d ;
visitor-film.json : ea86358fe4f62c5db0c42f42968f2619223689a4894e43833719acf9396d8cdd.

Files pousseur/CPU/GPU vides après fin, autres pins et lib-des-passes inchangés.
Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé au relevé.
Aucun paiement ni lancement ici ; tickets/traces gardés sur PC, rapport local
non commité, timer intact.

## Suivi du 4 décembre, 12 h 33 CET

LuciePC confirmé. Rapport25 Banc d3d085b488 précise le rouge précédent : livraison
vue puis routes par declare ciblé et relectures exactes acquise sur77aa2ce8b745,
commits86e4a6e04c/4f29b46d1e ; six contrôles métier API verts. Navigateur rouge
sur tableau JSON traité comme Markdown. Filtre/fiche/mutation stock non exercés.
Film natif1920×1080/25fps/5,84s conservé ; Banc a inspecté l'image finale, erreur
lisible. Le second refus est le parsing JSON de la réponse texte POST/arret.
Selon le rapport le port40561 est fermé, mais join/shutdown unique non atteints ;
le nettoyage Scope constaté ne qualifie pas ce chemin explicite de fermeture.

88 pièces du manifeste final vérifiées sans différence, SHA256
f56d19c30a377a5fd3f5b5bf14f0883c1d712b5d24d5989038ba41fe9600acbb.
Banc a déjà repris le contrôle isolé du décodeur sur reçu réel :2be4eb8f81,
json-red.rc1 et « Rendu recherche inattendu » conservés sous
banc-visitor-format-controls-20261204. Aucun vert/correctif suivant observé au
relevé, aucun rejeu navigateur lancé ici. Son WT est propre et publié ; suite
vueJSON/arrêtHTTPtexte portée par Banc, sans doublon ni résultat de secours.

Nouvelle préparation ED dca5a00a0d, WT format-hints-contract propre/publié :
mandat borné au format joint vérifié et au refus contextuel de read_file texte.
Contrat et cas seulement, non joués ; aucun runtime ou accès ajouté. Accord de
propriété CP/documents et raccord pièces Archi/runtime encore à recouper par C7
avant édition, sans dépendance créée pour le visiteur. Cas JSON valides, SHA256
41c48c1b6507924a8fffd905653a82b37fe22e3546fc238d63da4f8112c9d4d9.
Aucun doublon de cette coordination de propriétaires.

Files pousseur/CPU/GPU et fiches vides au relevé ; lib-des-passes inchangé.
Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement ni lancement ici ; tickets et refus gardés sur PC, rapport local
non commité, timer intact.

## Suivi du 4 décembre, 12 h 56 CET

LuciePC confirmé. Banc236b1414d6/rapport26 da3e1c04f8 : décodeurJSON8/8 et
arrêt texte1/0/0 acquis ; parcours natif0/1/0 en26,19s, comparaison de
Number11300 et11300.0 refusée. Recherche, filtre backend et fiche atteints,
9références filtre recoupées au CSV indépendant ; seuil12000 ne retire aucun
des2hits visibles. Film1920×1080/14,76s inspecté par Banc ; fiche encore JSON
brut, limite UI conservée. Arrêt texte/join/shutdown unique même en panique attestés.
6+13+235pièces vérifiées ; manifeste parcours
8300dbbba1bd8fe08bdb95f1bbc120e9bb90c27411a16e0f21483c37f59ac748.

Contrôle numérique2002d1909f rouge puis d5c73ab2e2 vert1/0/0 en0,04s,
validation-4q2yp7am VERT/nettoyé. Banc a repris sousCPU2683708, sans doublon ici.
Attente de fin exacte : validation-wo3yl08f ROUGE/code101/restes[]/nettoyétrue,
0/1/0 en63,72s. Trace brute : prix toujours11300 après rechargement, attendu12345.
Mais visitor-stock-mutation.json atteste AVANT cela une mutation REFUSÉE :
valid:false, erreur spec, param 'rows list!' sans séparateur ' -- '. Ne pas
attribuer ce rouge à une propagation défectueuse du stock : mutation non acquise.
Arrêt texte/join/shutdown unique attestés, film exporté ; diagnostic final encore
à Banc, aucune relance ici. SHA launch.log
0a1aaf807863d26388bcd7c47379b556577c6d3f7c6e2307ca2715efb40e6ac4.

ED5af16616b4/preuves8f3c946118 : premier rouge local0/1/0 sur couture hint=None,
format et catalogue fixtures ; cinq autres témoins non joués. Pas détection,
réception ou injection produit qualifiée.15pièces vérifiées, manifeste
 de195af967cf4f003775c95bc3b8222fec9255ac979b51578f28cf3878e6fbfa.
Propriétés désormais réparties explicitement : Archi réception/occurrence,
TTY détection, CP lecture, ED conseil depuis autorité et catalogue final.

Archi6e132cc1c5/preuves1ab83f7a05 : vrai sélecteur PNG accepté, XLSX refus MIME ;
matrice53ef9d1234 confirme11autres refus documentaires (verts de refus attendu,
pas réception verte).57pièces vérifiées, manifeste
9aa28518e4978eb63b8cd9e33cbfb6c82d94ea1583159d78ca4605aa5b5b44b0.
Le témoin opaque291e27cd64 déjà lancé est terminé :0/1/0 en2,84s,
validation-dx77asc5 ROUGE/code101/restes[]/nettoyétrue. HTTP200/oktrue accepte
request mais ne retourne aucune référence attachments ; rouvrir/copier/importer
NON ATTEINTS. Contrat candidat seulement, activation/limites non décidées par
cette coordination. SHA preuve first-response.json
 d4f261254ecf4c4f1079571f69319c675fb1e8aec2644ba88acf80bb388a4ba8.
La ficheCPU2674692 avait disparu avant sa lecture (fichier absent), cohérent
avec verdict final ; aucun verrou effacé par nous. Nouvelles suites laissées
aux propriétaires, tickets existants conservés, aucune implémentation parallèle.

Files pousseur/CPU/GPU et fiches vides après fins observées ; registre46lignes
SHA1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé
au relevé initial, lib-des-passes inchangé. Aucun paiement/lancement ici ;
rapport local non commité, toutes traces PC, timer intact.

## Suivi du 4 décembre, 13 h 19 CET

LuciePC confirmé. Banc rapport27 fefb63f78b confirme le refus de mutation déjà
relevé. Rapport28 f3c374e98a : garde isolée rouge9732854a6d puis correctif80418b4e31
(en-tête rows, refus sémantique et relecture métier avant clic). Nouveau contrôle
0/1/0,0,00s, validation-6_gyjhu3 ROUGE/nettoyé : fixture BackendEntity.schema
fournie comme objet au lieu du chemin de fichier attendu. Négatifs franchis,
mais aucune mutation native positive prouvée ; reprise navigateur toujours
conditionnée à ce positif. Banc garde la correction de fixture, aucun doublon.
236+13+14pièces des trois dossiers vérifiées sans différence ; manifestes
5e41ef0f42f8de3b0a4bbf8ddbb5ae83f1b4e21020db7b03ea0d7303c7bb177b,
6bc0ee9ecc03f74b8c660594fe5bd49cae0abd5f10fea4e7b5045568da2da754,
7f74f428e3dffbc17c0e34e819951a314d4f617c5ac0116bd6f1831bddc9942c.

Archi be2488a7b7/preuves3c9fd2be3e : candidat privé cfg(test) stockage DIRECT
workspace qualifié7/0/0,2,41s, validation-at70ziog VERT/nettoyé/restes[].
Consigne Lucie conservée : fichier reçu déjà dans le workspace, aucune copie
préalable/backend requis ; import ultérieur facultatif. Octets exacts après
close/open réel, lecture UTF8 par read_file gardé ; occurrences distinctes,
refus inter-tâche/corruption/interruption/symlink. Pas de raccord HTTP/Composer
ni quota produit activé.28pièces vérifiées, manifeste
cf576a36e70a1fe4820c3288e8527b913b9754b641857a324a76e6b06b894547.
WT product-dev créé par propriétaire depuis3c9, aucun relais d'édition ici.

ED3bf6acd988 : passe déjà sousCPU2726651 à notre arrivée, fin exacte observée.
validation-71_pumz0 VERT/code0/restes[]/nettoyétrue, resultQUALIFIED :11contrôles
indice local +12outils délégués +3découverte, aucun ignoré. Fonction locale sur
format/référence validés et catalogue final, aucun hook réception/read_file acquis.
Mesures réelles230–294caractères/236–302octets selon cas, tokensUNKNOWN ; pas
conversion octets/4. Raccords produit et vrai usage agent restent distincts.

TTY poursuit docparsers dans WT format-probe pinf66495ca76, ticket documentaire
en cours ; lecteur par familles/paquets trompeurs/processus borné à qualifier.
Cargo.lock non suivi observé, laissé au propriétaire ; aucun vert global déduit
du code publié. Aucun fichier CP/Archi/ED repris par cette coordination.
Files pousseur/CPU/GPU et fiches vides après finED ; registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé au relevé.
Pas de paiement ni lancement ici ; tickets et refus gardés, rapport local non
commité, PC exclusivement, timer intact.

## Suivi du 4 décembre, 13 h 40 CET

LuciePC confirmé. Banc f822969c6c/rapport29 abf2fd75e3 : fixture schema désormais
fichier, mais nouveau rouge0/1/0 avant ouverture native : aucun champ de contenu
Vehicule. Aucun positif mutation ni reprise navigateur. Suite propriétaire limitée
au champ de contenu du contrôle ;14pièces vérifiées, manifeste
278ac08d0bb90f5e1085e707883d4781b7c6eb047f03a5c80aecf129aa2cfb19.

Archi7efb068cd5/preuves42fc1cb2fc : réception produit de DÉVELOPPEMENT, défaut
public toujours désactivé. Opt-in hôte explicite4096/unePJ/mixte refusé. Vrai
sélecteur IDE PNG/XLSX/UTF8, route et stockage workspace, contexte réel pas2 et
read_file gardé après close/open : discriminant1/0/0,7,99s. Complément9/1/0
conservé : oracle opaque cherchait dans état de tâche et non workspace ; F9 global
non acquis. Reprise oracle seule3aa5b508aa/preuvese9b86e863e :1/0/0,1,51s,
validation-iwa_aij2 VERT/nettoyé/restes[],34octets identiques avant/après close/open.
Runtime inchangé, audit7772entrées protégées rapporté sans différence ; pas de vert
rétrospectif sur ancien rouge.22+11pièces vérifiées ; manifestes
66ff7db0bf55c0d5f6754b2b6d9b4c0a97f75cdf67bd768b1660713a20c32456 et
00cd133c238ed708431098372b19d2464e72cb96ac625115bad9300d7f92576d.
Activation/defaults/quotas/mixte/durée restent décisions réservées, aucune ici.

TTY a figé22cc3a4795, rapportf6104a2f27 :11tests contenu+1sonde verts ; lecture
réelle12formats dans worker borné,17réponses finales (12nominales,PDFmixtepartiel,
4refus). Sonde de reconnaissance toujours XLSX seulement ; extraction n'est pas
outil offert ni OCR/macro/formule.57pièces vérifiées, manifeste
1e0ef6e5462ef20a74a951c3d6ce86ea966d89295ca584b23337357c6788d1b7.
Cargo.lock autonome non suivi laissé au propriétaire ; consommateur doit qualifier
ses dépendances/profils, aucun vert F9 transféré.

ED preuves locales6c1895ef40 :36pièces vérifiées, manifeste
584bc25cf5446e807cab62c3db2ba4d227256e42fac3236168d6e7b6685af627.
Préparation vrai contexte de3f843616 reste documentaire : composition complète
récepteur7ef+producteurED+pinTTY, accord de propriété du point d'injection encore
nécessaire (catalogue final de la même génération, révocation). Le pin TTY qualifié
est maintenant disponible localement ; ne pas déduire de cela un accord sur les
fichiers partagés. Ni build ni nouveau raccord lancé ici, pas de doublon ED/Archi.

WT suivis propres/publiés sauf lock autonomeTTY déjà signalé. Files pousseur/CPU/GPU
et fiches vides ; lib-des-passes inchangé. Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Tickets/refus conservés, aucune dépense ni lancement ici ; rapport local non commité,
PC exclusivement, timer intact.

## Suivi du 4 décembre, 14 h 05 CET

LuciePC confirmé. Banc rapport31/103e2476f1, runtimefaef9ee965 : contrôle natif
mutation1/0/0 puis visiteur scripté1/0/0,33,57s, validation-qhrsxwyr VERT/code0,
restes[]/nettoyétrue. Même backend atelier-vo/7c10a93e0124 : recherche, filtre,
fiche VO-00001 à11300€, mutation du stock jetable PAR LE TEST à12345€, relecture
métier indépendante puis clic Recharger la fiche et affichage12345€. Quatre fetch200,
19 contrôles hors ligne verts ; film1920x1080/25fps/18,12s conservé par Banc.
La liste reste à11300€ et le filtre n'est pas réévalué : ticket visiteur existant
conservé, correction au propriétaire. Ni agent réel payant, ni stock réel, ni F9.
Refus intermédiaire e46a6d3edb (en-tête %%tool absent) et refus relatif CSV du
contrôle hors ligne conservés ; aucune relance ici.14+289+15pièces vérifiées ;
manifestes96577d5c82e8fee9d11a0a4e75646e67fdfa54d0d08d6285ea92c20c62dcacb2,
d3d1672a90baf2e890b0a7260fce5f77444b90dad0dc254e5d72cc33c836b184 et
dd620a634ecf53ad81bdc84b9bd769eacc9ac2b2f57334f83ddd46a6df3817b8.

Accord Archi94b4a03588 : ED possède l'injection juste avant generate, après outils
et ToolChoice finaux, y compris retry ; aucun nouveau point de politique produit.
ED a composé récepteur7ef/oracle3aa/producteur3bf/TTY22cc. Premier harnais ae73 :
compilation E0277 ToolDef non Serialize, aucun tour joué ;15pièces vérifiées,
manifesteb57e7ce06f190dd139e20d74b2c65c9f9dfb5222e6cba7a2bc9a812524a2fac7.
Correction snapshot08b4f13b9a : commande red-v2 déjà lancée, fin exacte observée,
0/1/0 en0,11s, validation-ie1sann9 ROUGE101/restes[]/nettoyétrue. Payload du témoin
avec data au lieu de data_base64 : « octets base64 de pièce absents ». Réception,
sonde et génération non atteintes ; pas de rouge produit indice acquis. Diagnostic
c8860b7406, correction ciblée identifiée par ED, aucun doublon.16pièces vérifiées,
manifeste5d4c8940acafdf1f03a92b2a7532ad8fd79e05121c070971e8e39b4fcf4724bc.

TTY témoin workspace e6d4b603cc : six offres réelles de41outils, aucun lecteur
documentaire autorisé sélectionnable ; list_files réel voit pieces/stock.xlsx.
Arrêt au premier rouge fonctionnel, validation-ehur7bdk ROUGE101/nettoyé/restes[].
Contenu classeur, repères, hors-workspace et matrice NON QUALIFIÉS ; les verts
bibliothèque ne sont pas transférés. Ticket documentaire existant maintenu.
14pièces vérifiées, manifeste5369683b26ef8e213874b40a43d1ba0c3e73ecd2f8b5d5e40030e454b48d2849.

FichesCPU2829032/2833086/2833899 observées puis disparues ; aucune intervention
sur les verrous. Le verdict ED est attribué ci-dessus ; pas de verdict inventé
pour les deux autres fiches à partir de leur seule disparition. Files pousseur,
CPU/GPU et fiches vides au relevé final. Registre46lignes/SHA256
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé :
0,05758230USD engagés consommés, aucun nouvel appel ici. Suites propriétaires
respectées, aucun paiement/merge/build lancé par la coordination ; traces PC,
rapport local non commité (restriction Git déjà tracée), timer intact.

## Suivi du 4 décembre, 14 h 27 CET

LuciePC confirmé. Banc c457a71d94/rapport32 : défaut liste/filtre du rapport31
corrigé dans la vue scriptée b636a597cc. Juge offline ae4f7d2d4c rouge sur reçus31
conservés avant fix ; nouveau natif1/0/0,47,86s, validation-tws_dmkm VERT/code0,
restes[]/nettoyétrue. Après mutation TEST11300→12345, relecture fiche puis vrai
filtre du même backend9624db8b1392 : fiche12345, liste seulement VO-00022/9400.
Juge5/5, cinqGET200, ensemble filtre backend8refs rapproché du CSV. Branche sans
filtre non qualifiée ; présentation JSON, droits publics et F9 restent ouverts.
Film corrigé HD1920x1080/25fps/18,84s, inspection finale rapportée par Banc ;
films historiques11 et corrigé12 copiés par propriétaire dans démos PC, sans
écrasement. Aucun transfert/tablette ni copie par cette coordination.
6+292pièces vérifiées sans différence ; manifestes
3a4cda65d997fe8b4d2e6116a1dd5611923d85f7f4e65076e869fed02ff58539 et
60879d651328b6bf458c5427a9d594f7a62237ebd7e09fca1030dddecb2bc76c.

ED f2751b54ee/preuves9beaf1441e : premier rouge FONCTIONNEL après correction
payload,0/1/0,1,68s, validation-_1uu1e88 ROUGE101/restes[]/nettoyé. Réception
native réelle1387octets, Store/scope/version/octet exacts, sonde du juge XlsxContainer ;
vraie génération contexte12355octets/42outils/ToolChoiceAuto, chemin reçu présent,
backend_templates/read_file offerts, aucun indice de format. Pas de lecteur
inventé ; sonde du juge distincte d'un appel runtime. Texte/révocation/collision/
Function/None non joués.21pièces vérifiées, manifeste
809a63c3ddf42b8a0d242e60334577590c42eef981bc44970b2aeed01728b32c.
Proposition Store readonly unique0ce49d1f4d NON APPLIQUÉE/NON TESTÉE, attente revue
Archi explicite ; hook ED déjà réservé, aucune reprise parallèle ici.

TTY b046625838 compose CP49917 et TTY22cc (0814c0fb7d), prépare module lecteur
0d5d104c69 sans activation, puis factorise sélecteur FileSource d'appel sans changer
sa priorité. ByteRead/version/worker borné proposés, catalogue/dispatch encore à
accorder avec ED ; aucun vert runtime déduit de ces commits. Ticket familles et
rouge agent conservés. Propriétaires déjà engagés, aucun doublon lancé.

WT suivis propres et HEAD/upstream alignés au relevé ; fiches et files CPU/GPU
vides, pousseur en-tête seul. Registre46lignes/SHA
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01 inchangé.
Aucun paiement, build, merge ou dépôt en file ici ; tickets conservés, traces PC,
rapport local non commité, timer intact.

## Suivi du 4 décembre, 14 h 45 CET

LuciePC confirmé. Accord Archi4b82d2c8e2 désormais publié : delta Store readonly
unique autorisé à ED sur sa composition isolée, sans création au READ ni nouveau
droit ; vérification Source/RootPolicy/rôle exigée avant sonde. ED a repris ce
raccord dans WT arrival-hint-hook :77e3f68218 puis gardes f6bfca16a1. Aucun relais
par cette coordination, aucun changement de réception publique/quotas.

Qualification ED c020bcef27 terminée : Store10/0/0, vrai XLSX1/0/0, texte trompeur
1/0/0, options1/0/0, absence état1/0/0, racines refusées1/0/0. Indice réellement
capturé pour XLSX :758caractères/765octets,42outils/Auto, backend_templates conforme
au schéma offert ; texte sans indice. Tokens non mesurés. Ancien refus de montage
options conservé (racine tâche fixture absente, correction trois fixtures seulement).
Puis NOUVEAU ROUGE fonctionnel révocation0/1/0,0,02s : deux générations annoncent
encore backend_templates/read_file et un conseil, alors que le catalogue de garde
est vide et l'appel refuse « not offered after revocation ». Aucun accès révoqué
réussi déduit ; offre/conseil périmés effectivement observés. Scope final
validation-3pobzg2n ROUGE101/restes[]/nettoyétrue ; suite pure non atteinte.
Le ticket parent et réserve ajoutes/révocation restent ouverts, arrêt respecté.
Bruts PC journaux-ed/arrival-hint-hook-20261204-qual-v2 : SHA trace révocation
cb6f5f9e61df642473d3ba91a4e093fda984574b8d1368470d3562f195152ebd,
log76220e55dd86f9dfb477412cf8a0298516bd4bf180bef2975ae7e6b547db2e86,
contrôle captures a66850446b9c248eff143350d3070eb407df0c78ed16ec426e6a5253c2ed62ea.

TTY46a1e9f34f/rapport18e8ab4c2a : service natif2/0/0, vrai worker XLSX, repère
Stock VO ligne3/colonne0 VO-00018 (indices zéro), pagination SHA, refus hors source,
Changed et source texte seule Unavailable. validation-rjde2niz VERT0/nettoyé/restes[].
Offre/dispatch agent toujours à raccorder par ED ; rouge agent conservé, aucun vert
transféré. SHA service.log acad297c585bc40543f7fb975bb3a2c4cdbee1ee9b8eb51ef51ea1494f0b0eee ;
worker-build.log1969b3a9d104d0fd71532335cc53a2e6d1f7c9505b64d6dbb664b52d3373aa9c.
15pièces de l'ancien rouge revérifiées sans différence, manifeste enrichi du verdict
a2f81309540ccf1dfff9a28fcc30485485399570229d5a6e5e463df057a5ef16.
Cargo.lock autonome non suivi laissé au propriétaire ; aucun nettoyage parallèle.

Banc pin c457a71d94 inchangé. Fiches et files CPU/GPU vides aux relevés ; pousseur
vide. Registre46lignes/SHA1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01
inchangé. Aucun lancement, paiement, merge ni transfert ici ; suites aux propriétaires,
tickets conservés, rapport PC local non commité, timer intact.

## Suivi du 4 décembre, 15 h 07 CET

LuciePC confirmé. TTY d5072c1099/rapportad1b6fba6b : raccord module/offre/dispatch
explicitement délégué par ED, confirmé C7. Même témoin agent auparavant rouge,
maintenant1/0/0,2,49s, validation-2brkmb7r VERT/code0/restes[]/nettoyétrue.
Quatre générations doublées, offres et outils réels : list_files puis read_document
réellement offert, valeur VO-00018 / Stock VO / cellule ligne3colonne0 (indices zéro),
puis refus ../outside/sentinel.xlsx. Aucun import/backend de données créé, octets
intacts. Source capturée sous vue d'appel avant worker ; collisions intrinsèques
refusées à la préparation. Sidecar local nécessaire à l'offre. Aucun vert prêté aux
autres familles, aux vues divergentes ou à l'isolation réseau/FS ; ticket reste ouvert.
5pièces connected vérifiées sans différence, manifeste
5b6187e8adb7fad5a3c177c86762e05794e12a3f5cf3b5515ab6f1410295b736.

ED preuves9999525d29/clarificationccbc330b4b : lot c020 reste ROUGE révocation,
aucun correctif Agent ni dépôt. Cause ajoutes documentée : anciens opts.tools
réintroduits comme ajouts manuels après catalogue frais vide. Le témoin utilise la
vraie boucle Agent avec ToolBox révocable et Store de fixture ; mailbox montée par
le juge, PAS un deuxième témoin de réception réelle. L'appel gardé est refusé.
Arrivée XLSX et texte restent les témoins natifs distincts déjà relevés. Reprise
catalogue attend diagnostic/mandat, sans filtre de droits caché dans le hint ; aucun
rejeu ou correctif concurrent ici.71pièces des deux qualifications vérifiées,
manifeste f27e7442cbe48f06de3674056f397d9d3b19bbf8bd476f857bce54f4a9bc3690.

Banc c457a71d94 inchangé. HEAD/upstream EDpreuves/TTY/Banc alignés ; lockfile
TTY non suivi laissé au propriétaire. Fiches et files CPU/GPU vides, pousseur vide.
Registre46lignes/SHA1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01
inchangé. Suites réservées aux propriétaires, aucun doublon/paiement/build/transfert
ici ; tickets conservés, rapport PC local non commité, timer intact.
