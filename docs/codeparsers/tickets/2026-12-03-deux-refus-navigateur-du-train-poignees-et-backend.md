# Deux refus navigateur du train poignées et backend

- **État** : ouvert, diagnostic sur preuves ; bissection automatique en cours, aucun rejeu manuel
- **Famille** : produit
- **Gravité** : blocage du train, ancre de fil et disponibilité du flux chat
- **Atteignable en service** : à déterminer ; attentes observées dans les témoins navigateur
- **Touche rag3weaver** : oui, navigateur, fil de tâche et reprise worker du chat
- **Pour** : codeparsers (suivi lot), tty sollicité pour le worker ; ED pour l'ancre
- **Signalé par** : Lucie, verdict du03/12/2026 à04:18:28

## Train et preuves préservées

Train tool-output-handles-2+ed-create-backend-files-2, tête1bd170faef,
base d4a3b27e25. Navigateur115PASS/2FAIL/0ignored,117.01s,rc1.
La lib du train est3559PASS/0FAIL/148ignored ; cela ne qualifie pas le navigateur.
Bissection automatique du pousseur sur les poignées seules67314e42a2,
lancée04:18:32 ; aucun verdict encore déclaré, aucun redépôt/rejeu manuel.
Bruts source : ~/.cache/rag3weaver-build/pusher-20261203-040120-885-tool-output-handles-2+1/.
Copie conservée PC : ~/.cache/codeparsers-notes/tool-output-handles-train-20261203-041828/
(navigateur.log,resume.log,preuve.log,lib.log,base,SHA256SUMS).

## Deux signatures distinctes, pas d'attribution par voisinage

1. hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction :
   attente20s de document.getElementById('msg-<task>:0').dataset.lit === 'true'.
   Le fil affiche le message humain ; réseau en vol[] et erreurs[]. Signature
   à rapprocher du ticket ED2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md,
   déjà référencé par mémoire ; demander sa branche, pas de copie parallèle.
2. chat::tests::passe_la_borne_du_worker_le_texte_repris_dit_ce_qui_lui_manque :
   attente PRETE avant le scénario : #send présent/actif et #lien.textContent
   égal à « flux : ouvert », avec !window.__temoin_ancien et document non loading.
   Borne20s de calme ; la page affiche Prêt et le message d'accueil, document
   complete, réseau en vol[], erreurs[]. La borne du worker n'est donc pas
   encore éprouvée par cet échec : ne pas le déclarer défaut de reprise du texte.
   Témoin issu de c8b247f235, contrat docs/tty/19-11-2026/10-l-ide-en-plusieurs-fenetres-conception.md.

## Suite autorisée

Coordonner le second avec son propriétaire sur ce ticket et attendre le résultat
automatique du lot seul. Garder les journaux complets et le premier contexte,
ne pas déclarer flake ni responsabilité exclusive sur ces seules signatures.
Aucun changement de code, timeout, file, pause ou limite de ressources ici.
Le lot recherche output: reste bloqué par l'atterrissage des poignées.

## Coordination ED et worker

ED confirme le ticket d'ancre sur sa branche non intégrée :
[preuve et correctif d'ancre](https://github.com/L-Defraiteur/rag3db/blob/3671655d7d/docs/everything-declarative/tickets/2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md),
branche cx-ed-anchor-arrival-r1, tête66efd990ed (diagnostic seul7922d6933e).
Son rouge déterministe et ses verts locaux ne valent ni atterrissage ni
résolution du présent train. Pas de mutation de file autorisée pour ce mandat.
Pour le second, le PRETE est une conjonction : #send.disabled, texte du lien
et état du flux sont à distinguer avant attribution. La page visible « Prêt »
ne suffit pas à identifier lequel manque ; aucun défaut TTY n'est établi.
TTY a reçu ce ticket et les bruts et confirme la prise de coordination du diagnostic :
distinguer le prérequis SSE du scénario, sans rejeu ni redépôt manuel.
Fil porteur : 01a1cb5e-981f-7903-877f-6412ccfcd2b2.

## Diagnostic en lecture seule confirmé par TTY

Sur le train1bd170faef, chat/tests.rs:2090-2093 attend PRETE avant
l'instruction tour-max et avant tout envoi : ni la borne ni la reprise du texte
ne sont exercées par cet échec. main.tsx:214-227 ouvre openFlux ; :253-254
conserve explicitement #lien et le texte exact « flux : ouvert ». L'attente
n'est donc pas démontrée obsolète. Le diff d4a3b27e25..1bd170faef ne modifie
ni cette UI ni ce témoin.

L'absence de requête flux dans le journal de page ne prouve pas l'absence de
SSE : le worker peut l'ouvrir hors de ce journal. Cause non établie, aucun
flake déclaré. Diagnostic TTY reçu sur le fil porteur et conservé ici sans
créer de doublon. A2 intact ; aucun changement de code, délai, file ni rejeu.
Attendre le verdict automatique67314e42a2 avant une conclusion sur le lot.


## Preuves finales auteur de l'ancre (ED)

Source66efd990ed14e230e374a9b189070d57d445e54e,
branche cx-ed-anchor-arrival-r1 ; preuves finales et ticket3671655d7d,
branche cx-ed-anchor-arrival-proofs-r1 (deux Markdown seulement).
ED rapporte cinq témoins navigateur verts (trois nouveaux, historique mailbox
exact et lien), features9/9, bundle vert,58 pièces avec empreintes sur deux
postes. Le lien blob ci-dessus pointe désormais ces preuves finales.
Aucun dépôt en file, rejeu du train, PR ou intégration annoncé par ED dans ce
mandat. Intégration puis parent compatible restent requis : ces verts ne
requalifient ni les poignées ni le prérequis worker, et aucun ancien vert CP
ne leur est réassigné.

## Rapprochement RO du lot recherche-schedules-per-account

Signal recherche transmis sur demande de Lucie, refus du03/12 à05:44:53.
Le témoin chat_contextuel::le_chat_attend_la_sortie_differee_d_une_commande_apres_accord
échoue dans n.aller(...chat, PRETE), avant message, accord ou commande : ces
étapes ne sont pas éprouvées par ce refus. Signature comparable au prérequis
worker ci-dessus : document complete, ancien=false, en_vol[], erreurs[], page
Prêt, deux réponses chat HTTP200 (59/61ms). Le brut ne départage pas #send
actif et #lien « flux : ouvert » ; aucune absence SSE ni cause commune déduite.

Preuves rapportées et conservées par recherche sur PC :
~/.cache/rag3weaver-build/recherche/proofs-schedules-browser-20261203-054453,
25 fichiers,757838 octets, manifeste SHA256
5b9f9e73e45a126be3a3c248fa6c9329ff20d52d3f348fc5bffbff4d65e6cf8e.
Nouvelle passe automatique23e415fc53 encore en cours au signal ; ce rapprochement
n'en annonce pas le verdict. L'autre signature dataset.lit est reliée au travail
ED66efd, sans attribution commune. Référence transmise à recherche et TTY,
aucun run, changement de code/délai, file ou redépôt mandaté ici.

## Limite des preuves de relance du lot schedules

Recherche confirme le suivi0bf10c984e sur recherche/reprise-02dec-2026,
rapport du02/12 section02 et ticket tick existant, avec référence au présent
ticket commun (pas de doublon). L'archive des25 fichiers est aussi copiée en
local :25/25, tailles et SHA identiques.

Les bruts de relance survivants1/2/3 concernent UNIQUEMENT l'ancre :
0PASS/1FAIL/0ignored en25.28s, puis1PASS/0FAIL/0ignored en2.36s deux fois.
Ils ne prouvent aucun rejeu isolé du chat PRETE. L'agrégat officiel1/2 est
conservé séparément ; aucun brut manquant n'est reconstitué.
Au dernier signal recherche,23e415fc53 automatique reste en cours,
source1b5c inchangée en file, aucun landed. Zéro rejeu/redépôt manuel et
aucun fichier de queue modifié ; aucun verdict final anticipé.

## Deux autres témoins arrêtés sur PRETE : train schedules23e415

Recherche rapporte le verdict officiel du03/12 à06:18:14 : seconde passe
isolée378b2755aba758929442f4556abe633239066661,116PASS/1FAIL/0ignored,
échec ancre ; lot sorti de file, aucun redépôt manuel.
Le train précédent23e415fc53 était114PASS/3FAIL/0ignored. Deux nouveaux noms
relèvent du présent diagnostic de prérequis, après lecture de leur source exacte :
- resolved_links::the_chat_links_only_a_path_that_exists ;
- chat_contextuel::une_fenetre_qui_n_est_pas_le_chat_compte_les_accords_en_attente.
Tous deux échouent à n.aller(...chat, PRETE), avant envoi, liens, seconde fenêtre
ou cartes d'accord. Ne pas déduire un défaut de chemin ou d'accords de ces refus.
#send et #lien restent indépartagés ; page Prêt ne prouve pas l'état SSE.
Aucune cause fine ni responsabilité TTY déduite.

Archives recherche PC distinctes sous ~/.cache/rag3weaver-build/recherche/ :
proofs-schedules-browser-20261203-train-060235 et
proofs-schedules-browser-20261203-isolated-061814,16 fichiers chacune,
copies locales tailles/SHA sans écart. Empreintes de manifestes communiquées
par recherche : c4212aa0…a4eeb8 et baf8614a…0f3dfb (abrégées, ne pas les
présenter comme empreintes complètes vérifiées ici).
La troisième signature open_folder/focus (conversation inconnue, champ non
monté) reste sur le ticket focus distinct porté par recherche. Aucun run
mandaté ; attendre une base corrigée compatible avant tout nouveau dépôt.

## Rapprochement EMB : entrée chat avant carte d'avancement

Signal EMB relayé par TTY : train du03/12 à06:34:05,
pusher-20261203-061821-143-emb-lexical-backend-02-12+1,
tête8d1bc3cc69, navigateur115PASS/2FAIL/0ignored.
Selon les bruts lus par EMB, worktrees::tests::la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement,
navigateur.log:568-569, refuse l'entrée chat / lien « flux : ouvert » après20s,
AVANT l'assertion de carte. L'URL vise /code/251a…/chat mais la vue relevée
est atelier/chat atelier ; trois requêtes /ide/chat finies, en_vol[], erreurs[].
À consigner comme prérequis non satisfait, sans attribuer ce décalage d'URL/vue
à une cause précise ni rouvrir l'ancien ticket carte du22novembre sur ce seul refus.

L'autre échec dataset.lit (log:541-542) reste distinct ; aucune cause commune
établie. EMB conserve l'archive PC complète et validation-qxat7h2x ; le nom exact
de cette archive reste à obtenir avant de prétendre une copie vérifiée par CP.
Isolé automatique6ce1aeae4a encore en cours au signal. Aucun run, rejeu,
redépôt ou changement de file ; A2 reste suspendu selon TTY.

Provenance EMB précisée, relayée par TTY : archive canonique PC
~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-063405,
complete-manifest.json (19 fichiers), SHA256
c344eea4e30f985c7773eb47af49fb120b3818a8d428beca2c53c241875ab502.
Pin train8d1bc3cc69/06:34:05, navigateur.log:568-569. Ces références sont
consignées selon le signal EMB, sans revendiquer une relecture intégrale TTY
ou CP. Elles précisent le paragraphe précédent ; le prérequis avant carte,
l'ancre distincte, la cause non établie et l'isolé6ce1 au signal restent inchangés.

Confirmation directe EMB : le manifeste couvre12 pièces du train/out/peak,
5 pièces de validation, le manifeste initial et le snapshot du log officiel ;
train initial600686 octets, validation-qxat7h2x entière. La copie tablette
~/.cache/embarquement-notes/browser-train-20261203-063405 est vérifiée par EMB
sur19 tailles/SHA. Navigateur relatif :
pusher-20261203-061821-143-emb-lexical-backend-02-12+1/navigateur.log,
541-542 ancre,568-569 entrée chat. Documentation EMB annoncée dans
cx-emb-browser-observations-20261203-r1, sans tête publiée fournie au signal ;
aucun verdict isolé6ce1 observé ni rejeu/redépôt.

Rapport EMB publié, documentation seule844cbf11ae sur
cx-emb-browser-observations-20261203-r1 :
[deux observations du train navigateur](https://github.com/L-Defraiteur/rag3db/blob/844cbf11ae/docs/embarquement/03-12-2026/04-deux-observations-du-train-navigateur.md).
Précision du prédicat du cas carte, selon EMB : __temoin_ancien=false et
document complete ; observation de #lien « flux : ouvert » manquante.
#send n'est PAS jugé par cette trace (ne pas lui transposer la conjonction
des autres cas PRETE). Toujours aucune cause fine, commune ou régression de
carte attribuée. Isolé6ce1 encore à l'étape lib à06:44:57 au signal EMB,
rapport non déposé en file avant son verdict, aucun rejeu manuel.

## Isolé EMB6ce1 : nouveau nom arrêté sur PRETE

Verdict automatique rapporté par EMB à06:48:43 :6ce1aeae4a ROUGE,
115PASS/2FAIL/0ignored. Ancre navigateur.log:557-558 et nouveau nom
atelier_fichiers::the_context_gauge_says_what_weighs_on_hover :508-509.
Ce dernier refuse n.aller(chat, PRETE) après20s AVANT le scénario de jauge :
#send présent/non-disabled ET #lien « flux : ouvert » ; ces deux conjoints
restent indépartagés pour CE cas, contrairement au précédent cas carte dont
la trace ne jugeait que le lien. Vue Chat rw/Prêt, en_vol[], erreurs[].
Ne pas ouvrir de bug de jauge/survol sur cette seule signature.

La carte d'avancement précédente est ok dans cet isolé (ligne480) ; cela ne
prouve ni cause commune ni responsabilité TTY. Archive immédiate PC selon EMB :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-064843/manifest.json,
18 pièces, SHA2565a1bd54f852488a1cc54501b75fbb676caf6ddda8c7262284a84b5504e727e08,
validation-xzfkgw39 entière. Aucun rejeu/redépôt manuel ; classification finale
du pousseur encore absente au signal, ne pas annoncer un retrait ou un landed.

Décision officielle EMB du03/12 à06:50:15 : le lot reste en file, instable(1/2),
seconde passe automatique. À06:50:30, nouveau train lexical+tty0ebdc5515d,
pusher-20261203-065026-061-emb-lexical-backend-02-12+1. Aucun rejeu/redépôt manuel.
Rapport EMB mis à jour21034cd499 sur cx-emb-browser-observations-20261203-r1,
avec les deux archives reliées ; les signatures jauge PRETE / carte ok / ancre
restent distinctes. L'agrégat instable1/2 n'est PAS une preuve par test :
conserver les bruts de relances communiqués tels quels, sans reconstruire ni
affecter un verdict individuel à partir de cet agrégat. Nouveau train sans
verdict annoncé dans ce signal.

## Train EMB07:05:52 : relais non atteint

Signal EMB : train0ebdc5515d navigateur115PASS/2FAIL/0ignored,
ancre navigateur.log:581-582 et nouveau nom
chat_contextuel::le_relais_du_chat_ouvre_la_cible_effective_et_la_garde_apres_rechargement,
532-533. Ce dernier refuse n.aller(chat, PRETE) après20s sur la conjonction
#send non-disabled ET #lien « flux : ouvert », AVANT relais/rechargement.
Aucun bug du relais ou du rechargement prouvé ; les conjoints restent
indépartagés. L'ancre demeure une signature distincte.

Archive PC selon EMB :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-train-20261203-070552/manifest.json,
18 pièces, SHA256e5de6d360417bf191a082171b68e2c03d0ac1f2bca14b32c5c01be4daada1c34,
validation-got1qa2j. Copie portable en préparation au signal, pas encore
présentée comme vérifiée. TTY informé par EMB ; source438 inchangée,
isolé automatique6c4090abde en cours. Aucun rejeu/redépôt manuel ou
changement de file ; aucun verdict de cet isolé anticipé.

## Verdict final EMB07:20:35 : prérequis d'arbre, paire différente

Selon EMB : isolé6c4090abde ROUGE115PASS/2FAIL/0ignored, lot rendu,
absent de queue et landed, second rouge de même tête sans rejeu manuel.
Les noms complets et le résumé sont relus par CP dans l'archive navigateur :
- daemon_host::navigateur::six_onglets_ouverts_laissent_une_septieme_vue_se_rendre ;
- daemon_host::open_folder_chat_tests::the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted.
Durée109.88s ; ancre et relais ne figurent pas dans cette liste d'échecs.

Seul le premier est rattaché ici : log507, entrée d'arbre refusée sur
'#vue li a'.length >0 ET __ide.flux.readyState ===1, vue arbre/fichier main.rs,
AVANT le scénario des sept vues. Conjonction non départagée ; ni la septième
vue ni une limite d'onglets ne sont éprouvées par ce refus de prérequis.
Le second (log531) refuse #message monté/actif avec vue « conversation inconnue »,
AVANT le focus ; il reste au diagnostic focus distinct de recherche, dont le
pointeur est demandé. Aucune cause commune, responsabilité lexical ou TTY
établie ; aucune réaffectation des anciens verts.

Archive PC :
~/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-072035/manifest.json,
18 pièces, SHA25647b820831d3823e70500ec9831e21d1818c3411d867af2ac0d22b940c7785341,
validation-20_5bis0 selon EMB. CP a lu uniquement les noms/résumé navigateur,
pas revendiqué la vérification intégrale du manifeste. Aucun run ou redépôt.

Pointeur focus canonique reçu de recherche :
[champ de saisie non monté avant focus](https://github.com/L-Defraiteur/rag3db/blob/59d33148e4/docs/rag3weaver-archi/tickets/2026-11-23-le-champ-de-saisie-n-a-parfois-pas-le-focus-a-l-ouverture.md),
porté par recherche, occurrence EMB consignée sur59d33148e4,
branche recherche/reprise-02dec-2026. Ses données d'archive sont une transmission
EMB, pas un réempreintage recherche. CP a effectivement listé et lu le résumé de
/home/lucied/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-072035/pusher-20261203-065026-061-emb-lexical-backend-02-12/navigateur.log ;
cela confirme ce préfixe absolu, sans vérifier le manifeste complet.

## Train TTY+Usage07:38:39 : trois entrées chat refusées

Signal TTY sur mandat Lucie : train592eddb2dcf6d081344d79538d1e41c0eb113366,
navigateur117PASS/3FAIL/0ignored. Trois signatures à rapprocher du prérequis :
- atelier_fichiers::the_context_gauge_says_what_weighs_on_hover, log724-725 ;
- worktrees::tests::la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement, log740-741 ;
- worktrees::tests::la_fin_de_l_index_se_dit_dans_le_chat_de_l_atelier_et_la_barre, log755-756.
Toutes refusent n.aller(chat, PRETE) AVANT leurs actions ; source exacte
vérifiée par TTY pour fin d'index:1160-1163 et carte:1253-1256. Document
complete, ancien=false, en_vol[], erreurs[], deux requêtes chat HTTP200 pour
chaque cas ; #send et #lien restent indépartagés. Ne pas attribuer défaut de
jauge, de carte ou de notification d'index à partir de ces prérequis manquants.

Archive PC selon TTY : ~/.cache/rag3weaver-build/archives/tty-question-restart-train-20261203-073839,
32 fichiers,2513423 octets, copie locale tailles/SHA sans écart, manifeste SHA256
728f4fda0d4aa9fe2d9d23fea17501e4d93bc59eb26766d6dd02c1e267cd7578.
[Rapport TTY](https://github.com/L-Defraiteur/rag3db/blob/46a337ecfa/docs/tty/03-12-2026/03-preuves-du-train-navigateur-question-usage.md),
branche tty-restart-browser-proof-03dec. Ces références sont une transmission
TTY, sans vérification intégrale CP revendiquée.
Après concertation TTY/nect4r, les trois tests Usage sont ok(log677-679),
preuve distincte ; pas de ticket navigateur supplémentaire. Isolé automatique
TTYd44ad82fb5 en cours au signal, aucun verdict anticipé, run ou redépôt manuel.
A2 reste distinct et suspendu selon TTY ; aucune cause commune déduite.

Suite TTY officielle du03/12 : isolé d44ad82fb5 à07:56:01,
navigateur116PASS/1FAIL/0ignored, ancre dataset.lit seule(log541-542).
Cette liste d'échecs est distincte des trois PRETE du train592ed ; ne pas
conclure que ceux-ci sont corrigés. ED sollicité par TTY pour rattacher
l'occurrence à son ticket d'ancre existant, sans doublon.
Archive séparée selon TTY :
~/.cache/rag3weaver-build/archives/tty-question-restart-isolated-20261203-075601,
27 fichiers,1982488 octets, copie locale tailles/SHA sans écart, manifeste SHA256
5512e7cd2c32d3bd055975e1c731e35f832c62a9059d10b3f34ed4d6edfed7ff.
Rapport TTY09a3ca8831 sur tty-restart-browser-proof-03dec ; provenance TTY,
pas réempreintage CP.
Classement officiel07:57:29 : maintien en file, instable(1/2), puis nouveau
train44d075984d avec Usage pris à07:57:51, en cours au signal. Agrégat distinct
d'une preuve par test ; aucune attribution TTY/Usage ou correction PRETE
inférée. Aucun run/redépôt manuel ; A2 inchangé selon TTY.

## Rendu final TTY08:30:12 : attachement non atteint

Disposition officielle transmise par TTY à08:30:12 : lot rendu au second
rouge de même tête sans rejeu manuel ; source35647 présente dans returned,
absente de queue/landed. Rapport3d61481c59, tty-restart-browser-proof-03dec.
Deux SHA conservés ensemble dans l'archive PC et sa copie locale :
~/.cache/rag3weaver-build/archives/tty-question-restart-round2-20261203-081345,
57 fichiers,5428373 octets, tailles/SHA sans écart selon TTY ; manifeste SHA256
14acb5f4cc20e77b04c85e877782562918b45012256724288180ab439b12d735.

Train44d075984d à08:13:45 :119PASS/1FAIL/0ignored, ancre20s ; renvoi au
ticket d'ancre ED existant, sans nouveau diagnostic causal ici.
Isolé4b066cee62d71ea41a75ac7a024244fe2ae1dc39 à08:30:12 :116PASS/1FAIL/0ignored,
nouveau nom worktrees::tests::un_worktree_attache_parait_sous_depots_sans_recharger_la_page,
navigateur.log:504-505. Selon source1074-1077 relue par TTY, refus PRETE à
l'entrée chat, AVANT vue, envoi, attachement et observation sans rechargement.
#send/#lien restent indépartagés : aucun défaut d'attachement/non-reload établi.
L'ancre ne figure pas dans les échecs de cet isolé ; cela ne prouve pas sa
correction. Aucun lien causal TTY/Usage inféré ; provenance et empreintes
rapportées par TTY, sans réempreintage CP. Aucun run/redépôt/L1/A2 demandé ici.

## Occurrence ED-2 du03/12 à11:52:29

Signal ED : tête13ef0690ef, navigateur115PASS/2FAIL/0ignored :
fin_index_chat_barre(log503) et worktree_attache(log518), deux signatures
déjà suivies ci-dessus. Les deux refusent PRETE après20s AVANT leurs scénarios,
#send non-disabled ET #lien « flux : ouvert » indépartagés ; pages Prêt,
en_vol[], erreurs[]. Aucune causalité ED/CP déduite.

Selon le pousseur cité par ED à11:53:42, isolés verts×3 ; les trois bruts de
relance disponibles ne conservent toutefois que le dernier test(attachement).
Ils ne prouvent PAS trois relectures indépendantes de la fin d'index ; pas de
bruts reconstruits. Archive ED23 fichiers, manifeste ddd541…f1f7f (empreinte
abrégée transmise, pas SHA complet vérifié par CP), sous PC journaux-ed/
delegated-tools-20261203-return-115354, copie locale tailles/SHA sans écart
selon ED. Rendu final11:53:54 pour conflit README après prise avec
search-in-files-2 sur10ef : distinct des refus navigateur, sans attribution.

Reprise ED839cd28d9578aba8d476f441d21ef5aab3ca031c,
branche cx-ed-delegated-tools-r5/base10ef : section README ED avant le bloc
search_in_files, nouveauté hors insertion d'en-tête CP. Fusion statique annoncée
acf153ab11+839 sans conflit, tree852996c703, chaque paragraphe et nouveauté
présent une fois. Ce constat n'est ni une intégration ni un vert runtime commun.
Qualification ED12+5+1/features en cours au signal, puis dépôt ordinaire par ED ;
aucun code CP importé selon ED et aucun rejeu de train ou changement de file CP.
