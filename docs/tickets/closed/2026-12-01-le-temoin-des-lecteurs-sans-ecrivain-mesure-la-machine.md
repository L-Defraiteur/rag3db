# Le témoin des lecteurs sans écrivain mesure la machine

- **État** : fermé le 1er décembre 2026 par le lot `readers-witness-without-clock`. Voir « Fermeture ».
- **Famille** : produit
- **Gravité** : un témoin rouge sous la charge sans défaut du code ; il masque un vrai rouge et coûte des rejeux.
- **Atteignable en service** : non, le témoin seulement.
- **Touche rag3weaver** : oui (`tests/e2e_lectures.rs`).
- **Pour** : codeparsers
- **Signalé par** : la suite `e2e_lectures` jouée sous charge contrôlée à la tablette, le 1er décembre 2026.

## Constat

`les_outils_de_lecture_du_code_n_attendent_pas_l_ecrivain` tient le mutex du catalogue 2 s dans un fil, et exige de
chaque outil de lecture une réponse en moins de 100 ms. La suite entière, jouée deux fois sous 28 boucles de calcul à
`nice 15` (la priorité des passes), a rougi les deux fois : « search_code n'attend pas l'écrivain : 103 ms ». L'appel
n'attendait personne : il était juste lent sur une machine pleine. Le seuil mesurait la machine, pas le code.

## Fermeture (1er décembre 2026)

La preuve est un événement : l'écrivain tient le mutex jusqu'à ce que le témoin le rende, et chaque outil doit répondre
pendant qu'il le tient encore (un appel qui attendrait l'écrivain ne reviendrait pas). Chaque appel se joue dans un fil ;
30 s ne bornent que la panne (un appel bloqué), jamais la vitesse. La durée reste dite au journal, pour l'information.

Vert seul (22 ms au plus) et deux fois sous la même charge (89 ms au plus, l'écrivain tenant le mutex).
