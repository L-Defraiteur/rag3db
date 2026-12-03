# Le champ de saisie n'a parfois pas le focus à l'ouverture d'un dossier

- **État** : ouvert, le 23 novembre 2026
- **Famille** : produit
- **Gravité** : basse : un témoin navigateur qui rougit parfois ; à l'ouverture d'un dossier, le focus reste sur la page au lieu du champ de saisie, et l'utilisatrice doit cliquer avant d'écrire
- **Atteignable en service** : à voir (le même ordre d'événements qu'au témoin)
- **Touche rag3weaver** : oui (`src/daemon_host/open_folder_chat_tests.rs`, la page du chat de l'IDE)
- **Pour** : recherche (l'IDE)
- **Signalé par** : archi, passe du lot `voice` à luciepc, le 23 novembre 2026

## Ce qui s'est passé

`daemon_host::open_folder_chat_tests::opening_a_folder_lands_on_its_chat_with_a_welcome` a rougi une fois, à
`src/daemon_host/open_folder_chat_tests.rs:40` :

> the agent is ready: the input has the focus — left: "BODY", right: "TEXTAREA"

Passe sur la tête 974dc04698 (lot `voice`, qui ne change que des textes d'invite de l'agent) : 72 témoins navigateur
verts, celui-là rouge.

## Les rejeux

La série entière des 73 témoins navigateur (`scripts/temoins_navigateur.sh`), à luciepc, juste après :

| tête | essai 1 | essai 2 |
|---|---|---|
| 974dc04698 | 73/73 | 73/73 |
| master 643fca10e8 | 73/73 | 73/73 |

Aucun rouge reproduit en quatre passages.

## À faire

Lire si le focus est donné avant que le champ existe (rendu différé) ou repris par un autre élément ; et si le témoin
attend l'événement (le champ posé et focalisé) plutôt qu'un instant.

## Une cause lue, écartée par la mesure (23 novembre 2026, soir)

La cause lue dans `ui/ide/src/views/Chat.tsx` (l'effet `if (chat?.on) input.current?.focus()` sur `[chat?.on]` ne se
rejoue pas quand le chat est prêt avant que le champ soit monté) a été forcée par un témoin,
`the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted` (même fichier). Le premier `/ide/etat` y est
rendu sans le dépôt, et le second arrive une seconde plus tard. Le témoin relève les instants dans la page :

| essai | chat prêt (ms) | champ inséré (ms) | désactivé à l'insertion | focus |
|---|---|---|---|---|
| 1 | 90 | 1 096 | non | `#message` |
| 2 | 130 | 1 096 | non | `#message` |
| 3 | 88 | 1 088 | non | `#message` |

Un champ inséré pendant que le chat est prêt n'est pas désactivé, et `autoFocus` le focalise. Cet ordre ne perd donc pas
le focus. La cause est ailleurs : un remontage désactivé (`chat.on` qui repasse à faux pendant une relecture), ou un
autre élément qui prend le focus. Les deux témoins du focus disent maintenant, quand ils rougissent, les requêtes avec
leurs instants, l'élément focalisé avec son chemin et l'état du champ. Le prochain rouge départagera.

## Occurrence distincte du train rendez-vous — 3 décembre06:02:35

Le train automatique23e415fc539f479c877dc9c1a7fe4a3e2d7b3c96,
pusher-20261203-054647-356-recherche-schedules-per-account+1, refuse
114/3/0. Le témoin the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted
refuse AVANT assertion de focus : attente montage+activation20s, vue
conversation inconnue67b90ef24e21, champ non monté, documentcomplete,
ancienfalse/en_vol[]/erreurs[]. Un étatHTTP200 puis chats à57ms et20041ms.

À rapprocher du diagnostic Money b6454615fb sur ce même ticket, sans causalité
Money ou schedules : la deuxième lecture d'état peut être invoquée puis encore
retenue1s en JS, donc absente du journal HTTP. Statuts du flux et compteur
interception préawait manquent ; la source ne permet pas de trancher la cause
fine du nonmontage. Aucun focus perdu d'un champ présent n'est prouvé ici.

Archive PC recherche/proofs-schedules-browser-20261203-train-060235,
16fichiers699026B, manifeste c4212aa0973fb877666d8dea1c07c8d4c93b07d3bc2c538c1a0d9a9045a4eeb8 ;
copie locale -pc-local16/16sizeSHA0écart. Les deux autres refus sont des
entrées PRETE des témoins liens/accords, rattachées au ticket navigation CP
2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md ; pas fusionnées
avec le présent problème. Isolé378b2755ab116/1/0 refuse ensuite l'ancre seule,
sans effacer ce groupe rouge. Lot rendu06:18:14/sorti de file. Aucun rejeu
manuel, redépôt ou correction produit ; porteur Recherche/ED en appui UI.

## Occurrence Embar transmise — 3 décembre07:20:35

Embar rapporte le verdict isolé AUTOMATIQUE6c4090abde :115PASS/2FAIL/0ignored,
lot rendu, queue[]/landed[]. Son source438 reste figé ; aucun run, rejeu,
redépôt ou changement SDK rapporté. La présente note rattache le signal,
sans constituer un réempreintage indépendant Recherche de ces nouvelles preuves.

Même témoin the_input_takes_the_focus_when_the_chat_is_ready_before_it_is_mounted :
navigateur.log530-531 attend #message présent ET non désactivé pendant20s ;
vue conversation inconnue17b47ff80c81, en_vol[]/erreurs[]. L'assertion de focus
n'est pas atteinte. Signature comparable au nonmontage Money/schedules ;
ni cause fine commune ni causalité du lot lexical ne sont établies.

Archive annoncée par Embar sur PC : archives/emb-lexical-browser-isolated-20261203-072035/,
18preuves, manifest.json SHA25647b820831d3823e70500ec9831e21d1818c3411d867af2ac0d22b940c7785341,
validation-20_5bis0 entière conservée. Préfixe absolu de cette archive non
vérifié ici ; conserver le pointeur du porteur, pas de chemin absolu inventé.
L'autre refus arbrePRETE de six_onglets, log507, est distinct et transmis à CP.
Aucun doublon de ticket ni transfert de qualification entre ces deux refus.
