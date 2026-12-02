# Un lot retiré pendant son train atterrit avec son ancienne tête, et le pousseur note la nouvelle

- **État** : ouvert, le 2 décembre 2026
- **Famille** : produit
- **Gravité** : moyenne. `landed.tsv` affirme qu'une tête a atterri alors que master porte l'ancienne ; ici, une règle de
  sûreté corrigée (révoquer une clé passe sous carte) est restée fausse sur master sans que rien ne le dise
- **Atteignable en service** : oui, à chaque retrait suivi d'un redépôt pendant que la voie des docs a pris le lot
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`)
- **Pour** : optimiseur (le pousseur), copie c7
- **Signalé par** : t0w3r-main, le 2 décembre 2026, en relevant ses lots avant la pause

## Ce qui s'est passé (journal du pousseur, `pusher/log.tsv` à luciepc)

| Heure | Événement |
|---|---|
| 16:22:49 | `t0w3r-ensemble-precisions` déposé à la tête `5fa8bc5b2f` |
| 16:22:55 | **pris**, « par la voie des docs pendant un train » ; PR 1126 ouverte à 16:23:08 |
| 16:23:25 | **retiré** (`pusher.sh dequeue`), accepté sans rien dire du train en cours |
| 16:23:27 | redéposé à la tête corrigée `53e34a0b82` (« rang du premier dépôt ») |
| 16:23:36 | **poussé** `33cef819cf`, PR 1126 : le contenu de `5fa8bc5b2f` |

`landed.tsv` porte `t0w3r-ensemble-precisions 53e34a0b82… 33cef819cf…` : la tête corrigée est dite atterrie, mais
`git diff 53e34a0b82 origin/master -- docs/t0w3r/02-12-2026/06-l-ensemble-precisions.md` montre que la correction
manque sur master.

## Les deux défauts

1. **`dequeue` accepte de retirer un lot déjà pris** par un train ou par la voie des docs, et le train continue avec
   l'ancienne tête. Il faudrait refuser (« pris à HH:MM par le train … ; attends son verdict ») ou arrêter proprement le
   lot dans le train.
2. **L'atterrissage note la tête du dépôt courant, pas celle qui a été poussée.** La ligne de `landed.tsv` devrait
   porter la tête que la passe a reposée, et un redépôt survenu pendant la passe devrait rester en file.

## Témoins proposés (rouges d'abord, dans `tools/poste/test_pusher.sh`)

- `un_lot_pris_ne_se_retire_pas_sans_le_dire` ;
- `l_atterrissage_note_la_tete_poussee_pas_celle_du_redepot`.

## Contournement

Relire la file avant un retrait (une ligne « pris » = attendre le verdict) ; après un atterrissage, comparer la tête
déposée à master par `git diff <tête> origin/master -- <chemins du lot>`. La correction perdue de la page 06 est reposée
dans le lot du rapport de t0w3r-main du 2 décembre.
