# PR1175 : cause et correction qualifiée du refus de recopie

Ticket :
`docs/codeparsers/tickets/2026-12-02-la-recopie-du-pousseur-perd-la-table-de-rangement-du-decor.md`.
Branche : `cx-codeparsers-pusher-recopy-table-02dec`.
Worktree tablette :
`/home/lucied/git_workspaces/codeparsers/02-12-2026-pusher-recopy-table`.
Validation PC au même chemin ; branche locale de qualification suffixée `-qual`.

## Cause établie sur les preuves conservées

PR1175 a atterri sur93c2de439c2ca57b664385e6535957d5763bbb3d.
Sa table existe dans le WT réel ET dans son origin/master (SHA25629702525…).
L'origine miniature du témoin omettait cette table. Le script source utilisait
alors un fichier adjacent à BASH_SOURCE ; copié dans le cache sans ce fichier,
il ne trouvait plus aucune racine. Le refus du premier dépôt du cas74 provoquait
les trois échecs suivants : ils ne prouvent pas des défauts de rangement distincts.
Le vert source175/175 masquait la dépendance ambiante du décor.

Pas d'élargissement de racines, de relâchement du refus ou de table ajoutée à la
main au cache. Le décor fournit la table par Git, comme la production. Le script
lit la politique Git seule et signale son absence ; un dépôt sans RANGER n'exige
pas cette politique. Le rangement planifié reste retenu si fetch/table échoue.

## Qualification

Source rouge ciblée8aba6a48df93e0ff5fe1fe8f3029ad39b2ebd87f :4PASS/2FAIL précis,
absence de table Git masquée par un sidecar, source ET copie. Après correction
c54666c877d589522245d1c57bf0486820527a01 :6PASS, aucun ignoré.
Ces tests n'appellent qu'enqueue sur leurs origines privées, jamais step/run.

Qualification intégrale PC sous poste cpu, plafond32G et timeout600, contre
`~/.cache/codeparsers-notes/pusher-recopy-1175-20261202/qualification-c546/cache-copy/pusher.sh`
SANS rangement.txt adjacent : **175VERT,0ROUGE,rc0**,521.1950992299244s poste compris.
Le cas74 est vert, assertions intactes. Pas de rejeu supplémentaire.
Les step/rangements de cette suite agissent exclusivement sur ses décors privés.

SHA256 des octets qualifiés :

- pusher.sh : e3e0c3aa70d54ab682e37e3e9a520d126499ae857e93e3f123f5dd8cce2c5b26 ;
- table source : fbb1db11f13cd6b01ab8b0a7f4b6a7680cedd9aa75d68094358f8d2a725c5834
  (seuls les commentaires changent, racines et délai inchangés) ;
- test_pusher.sh :39027c1632af77cb5a69ba2cbc95c80a8aab5fdb151ad8b83755d8c2259bffa5.

## Chemin réellement déployé, pas seulement la branche

Unité rag3weaver-pusher.service active, MainPID2234721, ExecStart :
`/bin/bash /home/lucied/.cache/rag3weaver-build/pusher.sh run`.
Fichier restauré ET script ouvert par le descripteur255 du shell :
6cab0167be738c85f061dc42c00390cccb8b164c1faf6511a7f762e5ec4b7717.
Le FD tient l'ancien inode supprimé par l'installation atomique ; sa lecture
par pread n'a pas modifié sa position. La copie qualifiée n'est PAS déployée.

Pause conservée, SHA256 :
f4c409470cbf37a1b71d38868483ad7192cba965a2d4bf003208324c7a4e13eb.
Last-recopy.log conservé, SHA256 :
1bfd34046b48348bd8224fd825d4c02f465f3d4c499a5db54ea8b8ebf9839325.
Pas de tidy.tsv ni tidy-decl de production au relevé. Aucun retrait opérationnel,
step/run de production, recopie active, levée de pause ou déplacement de lot.

## Archives et reprise réservée à orchestration

PC : ~/.cache/codeparsers-notes/pusher-recopy-1175-20261202/ :
initial/ (8payloads+manifest : source atterrie, script actif, table, pause, refus,
queue/log/landed), deployment-check.json, process-script-check.json ;
qualification-c546/ (head.txt, source-hashes.txt, targeted.log, full.log,
result.json et copie isolée). Ciblés rouge/vert conservés aussi sur tablette
sous le même préfixe, répertoires targeted-red-8aba et targeted-green-c546.
Aucun de ces dossiers n'est déclaré au retrait.

Le correctif se dépose en scripts ; aucun push direct sur master ni modification
locale du WT partagé pour contourner la pause. Orchestration reçoit la tête
finale et choisit le créneau de réparation contrôlé ; la file continue d'accepter
les dépôts mais ne doit pas prendre de lot avant ce choix. Le message de pause
prescrit « appeler c7 ».
Après atterrissage/recopie réellement vérifiés : contrôler HEAD/PR/ascendance,
SHA du fichier ET du processus, ressources Git, verdict de recopie et état de
la file avant de considérer l'incident clos. Cette qualification ne vaut pas
audit global des autres actions destructives du rangement.

Les lots search-in-files-1 et witness-hosts-close-2 restent préservés en file.
Le lot2 output: reste derrière l'intégration vérifiée d'archi puis des poignées.
