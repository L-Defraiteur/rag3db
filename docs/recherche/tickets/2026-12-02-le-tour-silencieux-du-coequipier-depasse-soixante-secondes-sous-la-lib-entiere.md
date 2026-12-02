# Le tour silencieux d'un équipier dépasse ses soixante secondes sous la lib entière

- **État** : ouvert, le 2 décembre 2026
- **Gravité** : témoin instable ; rien en service n'en dépend (le délai est celui du témoin)
- **Atteignable en service** : non
- **Touche rag3weaver** : oui (les témoins `daemon_host::teammate_tests::silent_turn`, `gate_level`, `in_place_writes`, `stop_stops`)
- **Famille** : produit
- **Pour** : recherche
- **Signalé par** : recherche, passe de lib entière du lot `declared-schedules` (tête 8d8cfec858), le 2 décembre 2026

## Le pas exact

`daemon_host::teammate_tests::silent_turn::a_turn_that_wrote_nothing_to_its_user_is_relaunched_once` a rougi une fois
dans la lib entière (`3486 passed; 1 failed; 143 ignored`, 1 041 s), ligne 38 : « the turn ends », la boîte de la tâche
sans ligne `ended` après les 60 s que le témoin attend. La boîte ne montrait que la demande de l'utilisatrice.

Joué seul sur la même tête (filtre `silent_turn`, `--test-threads=1`), il passe : `3 passed; 0 failed`, en 20,9 s.

## Une seconde passe, trois autres témoins d'équipier

Seconde passe de lib entière, sur la tête 49e2ed72a4 du même lot : `3485 passed; 3 failed; 143 ignored`, en 1 448 s.
Cette fois `silent_turn` passe, et trois autres témoins d'équipier à délai fixe rougissent :

- `gate_level::under_cards_the_code_tools_write_and_edit_without_a_card_and_a_command_asks`, ligne 51 (« in 120 s ») ;
- `in_place_writes::a_turn_that_changed_the_users_branch_says_so`, ligne 85 ;
- `stop_stops::a_stop_cuts_the_call_in_flight_lands_the_work_and_lets_the_next_message_through`, ligne 43 (« the first
  calls »).

Joués seuls sur la même tête, ils passent tous les trois : `3 passed; 0 failed`, en 19,9 s. C'est la même famille que
`silent_turn` : un tour d'équipier qui n'arrive pas dans son délai quand la lib entière charge la machine.

## Ce qui reste à faire

Mesurer combien dure ce tour sous la charge de la lib entière. Puis dire si c'est le délai de 60 s qui est trop court,
ou si un tour peut attendre sans fin sous charge (par exemple derrière le slot du backend ou le verrou d'un équipier).
Le lot `declared-schedules` ne touche ni les équipiers ni leurs tours. Ses rendez-vous ne tournent que pour un
manifeste qui en déclare, et le dépôt de ce témoin n'en déclare pas.
