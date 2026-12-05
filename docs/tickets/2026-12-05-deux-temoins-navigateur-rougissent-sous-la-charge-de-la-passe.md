# Deux témoins navigateur rougissent sous la charge de la passe, et passent seuls

- **État** : ouvert (5 décembre 2026, arbre principal).
- **Famille** : produit
- **Gravité** : coût. Une passe complète rougit sans défaut du lot ; il faut la départager à la main.
- **Atteignable en service** : non. Ce sont des témoins sous la feature `navigateur`.
- **Touche rag3weaver** : oui (deux témoins de l'hôte).
- **Signalé par** : arbre principal, passe du lot `arbre-search-code-dedup` (tête 9a7cfb8592, lib 2589c50f6).

## Constat

À l'étape des témoins navigateur de `passe_epinglee.sh`, deux témoins sont rouges (115 passés, 2 rouges). Tous deux
échouent sur l'attente de 20 s de `navigateur.rs:655` :

- `daemon_host::chat::tests::le_graphe_detache_suit_les_outils_du_tour` : la page du chat n'atteint pas
  « flux : ouvert » avec le bouton d'envoi actif ;
- `daemon_host::ide_card_tests::late_mailbox_reply::a_late_mailbox_reply_never_reopens_a_closed_approval` :
  `window.__heldMailboxes.length === window.__mailboxStarted` n'est jamais vraie.

Rejoués seuls sur la même tête, sous `poste cpu`, la feature `navigateur` exigée, trois fois chacun : 6 sur 6 verts. Le
lot ne touche ni le chat, ni la boîte aux lettres, ni le flux. Journaux à luciepc :
`~/.cache/rag3weaver-build/arbre-search-code-dedup-passe2/navigateur.log` et `arbre-nav-branche.*.log`.

## Pour le fermer

Trouver ce que ces deux attentes attendent sous charge (une ressource lente, un flux ouvert tard), et le rendre
déterministe, ou dire dans l'attente ce qui manque. Un rouge reproduit sur master seul sous la même charge le confirme
hors de tout lot.
