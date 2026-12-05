# Un témoin exige un binaire du terminal bâti par une recette de fixture

- **État** : ouvert, le 5 décembre 2026
- **Famille** : produit
- **Gravité** : basse. Le témoin ne joue jamais dans une passe de la lib : il est marqué `#[ignore]` avec sa raison.
- **Atteignable en service** : non (un témoin)
- **Touche rag3weaver** : oui (`src/daemon_host/projects_tests/ordinary_sessions.rs`)
- **Pour** : archi
- **Signalé par** : banc, départage de la composition du juge de contenu, le 5 décembre 2026 (base 3110240f4f)

## Ce qui se passe

`ordinary_sessions_offer_the_declared_projects_before_implicit_assignment` lit `ARCHI_TTY_BIN`, un binaire du terminal
« source-pinned » bâti par une recette de fixture privée, et panique sans lui (`NotPresent`) : il rougit dans toute
passe de la lib. Trois autres témoins de la même base n'exigeaient qu'une destination de preuves privées ; ils
l'écrivent désormais seulement quand elle est donnée.

## Ce qu'on attend

Que le témoin bâtisse lui-même le binaire dont il a besoin (comme les e2e du terminal), ou qu'il passe en e2e avec sa
garde de capacité ; puis retirer le `#[ignore]`.
