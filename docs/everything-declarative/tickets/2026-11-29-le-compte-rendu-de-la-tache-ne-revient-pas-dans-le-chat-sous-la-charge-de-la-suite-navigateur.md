# Le compte rendu de la tâche ne revient pas dans le chat sous la charge de la suite navigateur

- **État** : ouvert (29 novembre 2026), session everything declarative.
- **Gravité** : témoin instable. Un rouge au pousseur qui ne dit rien du lot qu'il juge, et le fait rejouer.
- **Atteignable en service** : à départager. Le faux équipier s'arrête après trois pas ratés ; un vrai équipier, sous une
  machine chargée, pourrait faire de même.
- **Touche rag3weaver** : oui (`src/daemon_host/chat_moves_to_task_tests.rs`, l'équipier et ses pas).
- **Famille** : produit

## Ce que c'est

`daemon_host::chat_moves_to_task_tests::the_report_of_the_task_comes_back_in_the_chat` a rougi au pousseur le
29 novembre à 10 h 14, dans la suite navigateur (86 témoins) du lot `board-tickets`. Le faux équipier de la tâche
« fais-moi une page avec des particules » s'est arrêté sur « 3 pas, 3 pas de suite sans élément réussi : je m'arrête »,
et le compte rendu attendu dans le chat (`python3 -m http.server 8000`) n'est jamais venu en 20 s (`navigateur.rs:441`).

Journal : `~/.cache/rag3weaver-build/pusher-20261129-095842-706-board-tickets/navigateur.log` à luciepc.

## Départagé

- Le même témoin était vert dans les 7 passes du pousseur du matin (06 h 36 à 09 h 41).
- Joué seul, il est **vert trois fois sur la tête du lot** (d31c94c939) **et trois fois sur sa base** (49a7aa6fe2).
- Le lot n'est branché nulle part dans l'hôte (un module de lecture des tickets, une table, `check_tickets.py`), et le
  faux équipier travaille dans un petit dépôt de témoin, pas dans celui-ci.

Ce n'est donc pas le lot, mais le témoin sous la charge de la suite : ses pas échouent quand la machine est prise.

## Ce qu'il faudrait

Lire, dans le journal de l'équipier du témoin, pourquoi chacun des trois pas a échoué (une attente d'outil dépassée ? le
faux modèle qui ne répond pas à temps ?). Puis faire que le témoin attende le pas, pas l'horloge, ou que l'équipier
dise la cause d'un pas raté dans son arrêt. Sans relâcher le seuil des trois pas, qui est le comportement voulu.
