# Train questions et Usage : trois refus avant le scénario navigateur

## Mandat et état borné

Lucie demande de sauver les bruts du verdict07:38:39, puis de rattacher les
signatures avec nect4r-main. Aucun rejeu/redépôt manuel ; aucune conclusion
sur Usage ou TTY avant la bissection. A2 est distinct et reste suspendu.

Train `tty-question-restart-status+1` :
592eddb2dcf6d081344d79538d1e41c0eb113366 sur
b5352c2e50ea7752ed1f968028500274dc45b043.
Navigateur **117PASS/3FAIL/0ignored**,113,32s ; code1, peak12796268544.
Le pousseur a lancé son isolé TTY à07:38:42 :
d44ad82fb5d38ce70510b1b662932459574449bb. Verdict pas encore observé ici.
Source TTY35647c87d53b674936b12d3eccfa4bb234383640 conservée ;
source Usage confirmée par nect4r-main55e25c72cd7be6c82fe270a014617c92be7cf5c9.

## Archive avant rotation

PC et copie locale tablette vérifiée :
`~/.cache/rag3weaver-build/archives/tty-question-restart-train-20261203-073839/`.
32fichiers,2513423octets, hors manifest.json ; zéro écart taille/SHA entre
le manifeste PC et la copie locale. SHA256 du manifeste :
`728f4fda0d4aa9fe2d9d23fea17501e4d93bc59eb26766d6dd02c1e267cd7578`.

Contenu : train complet (base,preuve,resume,temoins,lib,features,e2e_code,
e2e_lectures,bundle,navigateur), sortie et peak du train, instantanés
queue/log/landed/returned/step-lots/step-prs/last-red/last-repose, validation
complète `validation-buzu4b1g`, pins, commit train, sources exactes worktrees,
atelier_fichiers,navigateur, et commit/tests natifs Usage à sa source.
La lib épinglée, commandes et conditions restent dans les journaux bruts ;
aucune sortie reconstituée ni requalification de l'ancien vert auteur.
Les instantanés de file sont historiques, pas un état courant promis.

## Rattachement des trois signatures

Ticket commun pertinent pour les trois :
`docs/codeparsers/tickets/2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md`,
branche `cx-codeparsers-handles-browser-diagnostic-03dec`, suivi CP/TTY.
Pas de nouveau ticket carte ni réouverture de celui du22novembre sur ce seul refus.

| Témoin dans daemon_host | Bruts navigateur.log | Source exacte train | Portée réellement atteinte |
|---|---|---|---|
| atelier_fichiers::tests::the_context_gauge_says_what_weighs_on_hover |724-725|atelier_fichiers.rs:2202-2204|entrée chat avant message, lectures, jauge et survol|
| worktrees::tests::la_carte_de_l_avancement_glisse_sous_l_appel_et_reparait_au_rechargement |740-741|worktrees.rs:1253-1256|entrée chat avant attachement, carte et rechargement|
| worktrees::tests::la_fin_de_l_index_se_dit_dans_le_chat_de_l_atelier_et_la_barre |755-756|worktrees.rs:1160-1163|entrée chat avant attachement et attente de fin d'index|

Les trois panic viennent de navigateur.rs:655. Même expression d'attente :
`!window.__temoin_ancien && document.readyState !== 'loading' && (#send présent et non disabled && #lien.textContent === 'flux : ouvert')`.
20s de calme ; documentcomplete,ancienfalse,en_vol[],erreurs[],pagePrêt.
Deux lectures /ide/chat HTTP200 pour chacun :56/58ms(jauge),50/52ms(carte),
58/60ms(finindex). Les bruts ne départagent pas send/lien ; Prêt ne prouve
pas l'ouverture du flux. Le journal de page ne prouve pas l'absence de SSE
ouvert par le worker. Aucune cause commune n'est établie.

## Concertation et suites

nect4r-main demande de préserver source Usage,pin train et contexte finindex :
inclus dans l'archive. Il n'a pas de ticket navigation/finindex connu.
Ses tickets Usage pagination et garde des attributs sont distincts :
`docs/nect4r-main/tickets/2026-12-03-usage-pagination-beyond-relay.md`,
`docs/orchestration/tickets/2026-12-03-pusher-rejects-multiline-test-attributes.md`.
Ils ne reçoivent pas ces refus comme défauts démontrés d'Usage.
nect4r-main relève ses trois témoins natifs verts dans navigateur.log:677-679 ;
ces trois lignes sont relues aussi dans la copie TTY. Ce vert ciblé ne
requalifie pas les trois scénarios navigateur arrêtés avant leur entrée.

Demander à CP le rattachement au ticket commun, avec cette archive et les noms
exacts. Attendre le verdict automatique d44ad82fb5, préserver ses bruts avant
rotation, puis distinguer train et isolé sans attribuer par voisinage.
Aucun changement de code,délai,ressource,file,pause ni action A2 dans ce mandat.


## Isolé officiel07:56:01 : ancre seule, archive séparée

Sur d44ad82fb5d38ce70510b1b662932459574449bb, navigateur116PASS/1FAIL/0ignored,
112,70s, code1, peak12706021376. Unique échec :
`daemon_host::hive_task_thread_tests::a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction`,
navigateur.log:541-542. Predicate dataset.lit du message ancré jamais vrai en
22s (20s de calme). Message humain visible, documentcomplete,ancienfalse,
en_vol[],erreurs[]. Cette signature est distincte des trois PRETE du train.

Ticket d'ancre existant relu sur cx-ed-anchor-arrival-proofs-r1 :
`docs/everything-declarative/tickets/2026-12-03-une-ancre-de-fil-peut-manquer-un-message-monte-apres-sa-tentative-unique.md`.
Rattacher cette occurrence à ED sur ce ticket ; ne pas créer un doublon ni
confondre les verts auteur du correctif avec son intégration sur cette base.

Archive PC et copie locale tablette distinctes :
`~/.cache/rag3weaver-build/archives/tty-question-restart-isolated-20261203-075601/`,
27fichiers,1982488octets hors manifeste, copie taille/SHA vérifiée sans écart.
Manifeste SHA256 :
`5512e7cd2c32d3bd055975e1c731e35f832c62a9059d10b3f34ed4d6edfed7ff`.
Isolé complet,sortie/peak,conditions queue/log/landed/returned/unstable,
validation-2gygrbdr entière et pins sauvés. L'archive train073839 reste intacte.

Classement officiel relu log.tsv :07:57:29 **reste en file, instable(1/2)** ;
ni retrait ni landed déduits. Nouvelle tête composée avec Usage à07:57:51 :
44d075984d8b9f5f19c135afd63f5189fbce549e. Aucun verdict anticipé de cette passe.
Pas d'attribution TTY/Usage, pas de rejeu/redépôt manuel ; A2 inchangé.


## Seconde passe groupée08:13:45 : ancre seule, isolé en cours

Train44d075984d8b9f5f19c135afd63f5189fbce549e :119PASS/1FAIL/0ignored,
113,43s, peak15462060032. Unique signature hive_task_thread/ancre dataset.lit,
navigateur.log:544-545, jamais vrai20s. Trois nect4r_usage_tests verts aux
lignes460-462. Ces observations ne démontrent ni correction PRETE ni
causalité Usage/TTY. Ticket d'ancre existant et ticket commun PRETE restent
les seuls rattachements, sans nouveau ticket produit.

Conservation groupée de cette seconde passe et de son isolé, sous SHA distincts :
`~/.cache/rag3weaver-build/archives/tty-question-restart-round2-20261203-081345/`.
Sous-dossier `train-44d075984d`,24fichiers1981872octets hors manifeste,
copie PC/local vérifiée sans écart taille/SHA. Manifeste :
`ecc3fbd7520e4c6ff041b8b356f2f3cbc58155ca84f36bbe572cc7e2fbe9fb8e`.
Train brut complet, sortie/peak,conditions officielles,validation complète
et pins archivés avant rotation. Les deux archives antérieures restent intactes.

Isolé automatique lancé08:13:49 :4b066cee62d71ea41a75ac7a024244fe2ae1dc39,
verdict non observé à cette écriture. Un observateur borné45min attend
uniquement la ligne officielle de ce run et copie ses fichiers+validation
sans lancer de passe ni agir sur le pousseur. Sous-dossier distinct prévu :
`isolated-4b066cee62`. À réception, joindre le verdict puis la disposition
réelle de la file ; un seul retour à Lucie au changement de disposition.
Aucun rejeu manuel, redépôt, relance L1 ou mutation A2.


## Isolé08:30:12 et disposition finale de cette seconde passe

SHA isolé4b066cee62d71ea41a75ac7a024244fe2ae1dc39 :116PASS/1FAIL/0ignored,
109,33s, peak13266731008. Le seul échec est **différent de celui du train** :
`daemon_host::worktrees::tests::un_worktree_attache_parait_sous_depots_sans_recharger_la_page`,
navigateur.log:504-505, entrée chat PRETE20s AVANT changement de vue,
envoi,attachement et assertion de non-rechargement. Source exacte4b066
worktrees.rs:1074-1077 relue et archivée. Doccomplete,ancienfalse,
Prêt,en_vol[],erreurs[],deux chat HTTP20052/53ms. Conjoints send/lien non
départagés ; aucune causalité fine ni absence SSE établie.

L'ancre n'est pas dans les échecs de cet isolé : aucune correction déduite.
Rattachements distincts sur les tickets existants : ancre du train44d075
au ticket ED ; nouveau nom PRETE de l'isolé4b066 au ticket commun CP.
Aucune attribution du refus à TTY/Usage ; Usage poursuit sa propre passe.

Sous-dossier `isolated-4b066cee62`,24fichiers1972502octets hors manifeste,
validation-tye9bsaq entière. Manifeste :
`5cc4e65f135948b58642840a65f028ebfa4bd72b0c0c95d1f597e618e00c1690`.
Sous-dossier `disposition-083012` : nouvelles copies log/queue/landed/returned/
unstable et source exacte du témoin. Il ne remplace pas les conditions prises
à réception du verdict. Manifeste racine couvrant les deux SHA et les conditions
finales :57fichiers5428373octets hors manifeste racine, copie PC/local
vérifiée sans écart taille/SHA, empreinte
`14acb5f4cc20e77b04c85e877782562918b45012256724288180ab439b12d735`.

**Disposition officielle08:30:12 : rendu, second rouge de la même tête, sans
rejeu.** La source35647c87d53b674936b12d3eccfa4bb234383640 figure dans
returned.tsv, absente de queue.tsv et de landed.tsv. Le classement précédent
instable1/2 n'est donc plus l'état courant. Usage est pris à08:30:22 puis
reposé6fcb59d8da à08:30:40 : cela ne constitue pas un verdict Usage.
Aucun rejeu manuel, redépôt, relance L1 ou changement A2. Seule la documentation
est complétée et poussée ; aucun nouveau lot n'est déposé dans la file.
