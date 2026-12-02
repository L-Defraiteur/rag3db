# La relecture d'une tâche ne répond pas sous la charge d'un train

- **État** : ouvert (2 décembre 2026), session everything declarative, relevé par ca et codeparsers sur le train
  `index-wait-dumps-stacks+1` du 1er décembre à 23 h 43.
- **Gravité** : défaut de parcours, et un témoin instable. La page d'une tâche reste sur « Chargement… » : sa relecture
  (les fichiers changés et leur diff) ne vient pas.
- **Atteignable en service** : à départager. Vu sous la charge d'un train (lib et navigateur en parallèle) ; jamais seul
  (vert ×3).
- **Touche rag3weaver** : oui (`GET /ide/taches`, la relecture de la tâche, et ce qu'elle attend côté hôte).
- **Famille** : produit

## Ce que c'est

Le témoin `daemon_host::chat_qui_code::le_chat_d_une_tache_mene_a_sa_relecture_dans_la_page` rougit à sa dernière
attente, « la relecture de la tâche, ouverte depuis la bulle », après 120 s. Le relevé de la page
(`pusher-20261201-231005-197-index-wait-dumps-stacks+1/navigateur.log` à luciepc) dit :

- la page est la bonne (`/ide/code/<dépôt>/taches/salut`), le fil est là (`edit_file src/lib.rs ✓`, « Fait. ») ;
- **une seule requête est restée en vol, sans réponse en 120 s : `GET /ide/taches?backend=…&nom=salut`** ; toutes les
  autres (`/ide/etat`, `/ide/teammate/thread`, `/ide/teammate`) ont répondu en moins d'une demi-seconde ;
- la relecture affiche « Chargement… ».

Ce n'est donc pas un délai du témoin : l'hôte n'a jamais répondu à cette route pendant deux minutes. Une attente
d'événement côté témoin n'y changerait rien.

## Ce qu'il faudrait

1. Départager ce que `GET /ide/taches` attend sous charge (un verrou tenu par l'index, une commande git sur l'arbre de
   la tâche, le pool de l'hôte) : le traçage des requêtes de l'hôte (`RAG3WEAVER_TRACE_REQUETES`) sur une passe chargée.
2. Que la route réponde, ou dise qu'elle attend, dans un temps borné ; et que la page dise ce qu'elle attend au lieu
   de « Chargement… ».
3. **Relever les piles de l'hôte quand une requête d'un témoin navigateur reste en vol plus de 30 s**, avec l'aide que
   codeparsers a posée sur master le 1er décembre (PR 1050, le relevé des piles de l'hôte au dépassement). La prochaine
   occurrence dira alors qui tient quoi. Ce ticket rejoint la même famille que celui de `app.js` jamais demandé et les
   index figés : un hôte qui cesse de répondre sous la charge d'un train.
4. Le témoin, alors, rouge d'abord sous une charge reproduite (une requête lente injectée sur cette route), puis vert.

## Le relevé des piles de l'hôte (2 décembre 2026, point 3)

Fait : `Navigateur::attendre` (`daemon_host/navigateur.rs`) relève les piles de l'hôte quand une requête de la page reste
en vol au-delà de `STACKS_BOUND` (30 s). La page note l'heure de départ de chaque `fetch`. Au-delà de ce seuil, les piles
de chaque thread du processus des témoins, qui est aussi celui de l'hôte, sont lues une fois par requête, avec gdb
(`src/host_stacks.rs`). Elles vont au journal de la passe, sur la sortie d'erreur, hors de la capture du test : une
attente qui finit verte les y laisse aussi. Elles portent la requête en cause et le temps d'arrêt que la lecture a coûté.
Le panic de l'attente dit combien de relevés ont été faits. La prochaine occurrence dira donc qui tient quoi.

- Témoin : `daemon_host::navigateur::a_request_in_flight_past_its_bound_leaves_the_host_stacks_in_the_journal`. La route
  de test `GET /ide/temoin/bloquee` (sous `cfg(test)`) se bloque exprès. Avec un seuil de 2 s, ses piles relevées montrent
  `rag3weaver::ide::blocked_route::a_route_blocked_on_purpose`. Rouge sans le relevé (60 s en vol, aucune pile), puis
  vert ×3. La lecture arrête le processus environ 1 s (973, 933 et 958 ms mesurés par un compteur du témoin) : une pause,
  pas une suite figée.
- À noter pour départager : l'hôte des témoins (`hote_garde_avec`) sert avec **deux** fils (`DaemonServer::new(server,
  2)`). Une requête bloquée en tient un sur deux. Le 1er décembre, les autres requêtes répondaient, donc un seul fil
  était pris.

## Ce que la relecture attend (2 décembre 2026)

**Écarté** : un hôte affamé par ses flux. Chaque requête `/ide/*` est servie sur un fil à elle (« ide-requete »,
depuis le 29 novembre) ; les deux fils de `hote_garde_avec` ne font que recevoir, et ne traitent que les routes hors
IDE. La page n'ouvre qu'un flux par contexte de navigateur (l'`EventSource` du `SharedWorker` « rag3weaver-flux »), et
chaque témoin a son hôte sur un port à lui : la limite de connexions par hôte de Chrome ne joue pas.

`DaemonHost::relecture` (`daemon_host/taches.rs`) fait, dans l'ordre :
- `self.hosted(&tache.manifest)`, qui ouvre ou retrouve le backend de la tâche ;
- deux `with_backend`, sur le principal puis sur la tâche ;
- `apres.recharger(&Disque)` ;
- un `git rev-parse HEAD` par volet.

Deux candidats sous la charge d'un train :

- **l'ouverture du backend de la tâche**, de la même famille que les ouvertures lentes de `code-principal` (ticket
  `docs/optimiseur/tickets/2026-11-21-un-arret-laisse-le-catalogue-ouvert-et-l-ouverture-rejoue-seize-minutes.md`) ;
- **un `with_backend` qui attend le créneau d'un backend tenu en écriture** (un index, une réaction de la montre).

Les piles relevées à la prochaine occurrence diront lequel.

Restent ouverts les points 1, 2 et 4 : la cause, une route qui réponde ou dise qu'elle attend, et un témoin sous une
charge reproduite.

