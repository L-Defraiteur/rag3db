# Le tour silencieux d'un équipier dépasse ses soixante secondes sous la lib entière

- **État** : ouvert, le 2 décembre 2026
- **Gravité** : témoin instable ; rien en service n'en dépend (le délai est celui du témoin)
- **Atteignable en service** : non
- **Touche rag3weaver** : oui (le témoin `daemon_host::teammate_tests::silent_turn`)
- **Famille** : produit
- **Pour** : recherche
- **Signalé par** : recherche, passe de lib entière du lot `declared-schedules` (tête 8d8cfec858), le 2 décembre 2026

## Le pas exact

`daemon_host::teammate_tests::silent_turn::a_turn_that_wrote_nothing_to_its_user_is_relaunched_once` a rougi une fois
dans la lib entière (`3486 passed; 1 failed; 143 ignored`, 1 041 s), ligne 38 : « the turn ends », la boîte de la tâche
sans ligne `ended` après les 60 s que le témoin attend. La boîte ne montrait que la demande de l'utilisatrice.

Joué seul sur la même tête (filtre `silent_turn`, `--test-threads=1`), il passe : `3 passed; 0 failed`, en 20,9 s.

## Ce qui reste à faire

Mesurer combien dure ce tour sous la charge de la lib entière. Puis dire si c'est le délai de 60 s qui est trop court,
ou si un tour peut attendre sans fin sous charge (par exemple derrière le slot du backend ou le verrou d'un équipier).
Le lot `declared-schedules` ne touche ni les équipiers ni leurs tours. Ses rendez-vous ne tournent que pour un
manifeste qui en déclare, et le dépôt de ce témoin n'en déclare pas.
