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
