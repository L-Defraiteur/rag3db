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
