# Un navigateur par suite (N1), 1er décembre 2026

Suite de l'étude [`30-11-2026/01-les-navigateurs-des-temoins.md`](../30-11-2026/01-les-navigateurs-des-temoins.md),
option B, lot N1.

## Ce qui change

Le pilote des témoins (`extension/rag3weaver/src/daemon_host/navigateur.rs`) lançait **un navigateur par témoin**.
Il en lance désormais **un par binaire de test**, au premier témoin qui le demande, et chaque témoin y travaille dans un
**contexte à lui** (`Target.createBrowserContext`) : cookies, stockage et cache propres, comme le profil neuf d'avant.

- Un seul fil lit le tube du navigateur. Il rend chaque réponse au témoin qui l'a demandée (par l'id de la commande),
  et chaque événement au témoin dont la page l'a émis (par la session). Les `erreurs` et le `reseau` d'un témoin ne
  reçoivent rien d'un voisin.
- Un témoin qui finit ferme son contexte (`Target.disposeBrowserContext`) ; le navigateur reste pour le suivant.
- `nouvel_onglet`, `onglet(i)` et `rejoindre` gardent leur sens, dans le contexte du témoin.
- Un navigateur qui tombe : chaque témoin encore dedans reçoit une erreur qui dit l'heure, le binaire et la raison
  de son choix (la ligne `[navigateur]` de N0), le pid, les témoins en vol et la fin du stderr du navigateur. Le témoin
  suivant en relance un. Le rejeu des seuls témoins en vol reste au script de passe.
- Le navigateur meurt avec le binaire de test : il est lancé depuis un fil qui vit autant que lui
  (`PR_SET_PDEATHSIG`), jamais depuis le fil du témoin qui l'a demandé le premier.
- Une page détachée ou plantée est relevée à part des erreurs de la page, et une commande refusée la cite.

## Témoins

Rouges d'abord (`e728403631`), verts ensuite :

- `two_witnesses_of_a_suite_share_neither_cookies_nor_errors` : vert dès avant (chaque témoin avait son navigateur) ;
  il garde l'isolement une fois le navigateur partagé ;
- `a_dropped_witness_leaves_neither_page_nor_context` ;
- `the_witnesses_of_a_suite_share_one_browser_process` ;
- `a_browser_that_falls_says_so_with_its_binary_and_the_next_witness_starts_again` ;
- `a_witness_that_ends_leaves_its_neighbours_pages_attached` (ajouté en chemin, vert du premier coup : l'hypothèse
  qu'il testait n'était pas la cause, voir plus bas).

## Le rouge trouvé en chemin

Sous N1, la suite entière a d'abord rendu quatre rouges, chacun vert seul : « Session with given id not found », la
page du témoin détachée en plein travail. La cause n'était pas le pilote : à sa fin, le témoin
`six_onglets_ouverts_laissent_une_septieme_vue_se_rendre` fermait **toutes** les pages du navigateur
(`Target.getTargets` puis `Target.closeTarget`). Avec un navigateur par témoin, c'étaient les siennes ; avec un
navigateur partagé, c'étaient aussi celles des voisins. Il ne ferme plus que les pages de son contexte.

## Mesure

luciepc, `poste cpu` (5 cœurs), `chrome-headless-shell` de Playwright (1217), même binaire de test (`4d7f76358b`),
suite `scripts/temoins_navigateur.sh` entière. « Avant » est le même binaire avec le repli d'un navigateur par témoin
(retiré ensuite). Échantillon toutes les 0,1 s des navigateurs de la mesure et de tout leur arbre de processus.

| | Avant (un navigateur par témoin) | Après (un par suite) |
|---|---|---|
| Suite | 99 verts, 1 rouge (le témoin « un navigateur par suite », qui ne peut passer avant) | **100 verts, 0 rouge** |
| Navigateurs lancés | 112 | 2 (dont celui du témoin de chute, à part) |
| Navigateurs en même temps, au plus | 8 | 2 |
| Processus Chromium, au plus | 63 | 21 |
| Mémoire résidente, au plus | 4,6 Gio | 1,9 Gio |
| Mémoire résidente, médiane | 2,2 Gio | 1,0 Gio |
| Durée de la suite | 107 s | 101 s |

La mémoire résidente additionne celle de chaque processus : les pages partagées entre processus sont comptées
plusieurs fois, ce qui gonfle surtout le « avant ».

## Correction de l'outil de mesure de l'étude

Chromium réécrit le titre de ses processus : `/proc/<pid>/cmdline` y devient une seule chaîne séparée par des espaces.
L'échantillonneur du 30 novembre la découpait sur les NUL ; il ne lisait donc ni le binaire ni `--type`, comptait tout
processus Chromium comme navigateur, et ratait les rendus de `chrome-headless-shell`, qui ne portent pas le dossier du
profil. Il découpe maintenant sur les deux, et suit l'arbre de chaque navigateur. Le nombre de navigateurs de l'étude
(106, jusqu'à 7 à la fois) reste du même ordre que la mesure juste ci-dessus (112, jusqu'à 8) ; ses chiffres de
mémoire par page, pris avec le Chromium complet, ne sont pas à reprendre tels quels.

## Suite

**N2 est en attente, comme suite possible si la charge revient.** N2 serait un service de navigateur pour la machine,
partagé par toutes les suites et toutes les passes, derrière un jeton, avec une file bornée, un journal des chutes et le
rejeu des seuls témoins en vol. Avec 1,9 Gio au plus pour la suite entière, rien ne presse. Il se rouvre si des
calages sous charge reviennent du côté des navigateurs (plusieurs suites à la fois, ou une suite qui repasse au-dessus
de quelques Gio), mesurés avec l'échantillonneur de cette page. N3 suit N2.
