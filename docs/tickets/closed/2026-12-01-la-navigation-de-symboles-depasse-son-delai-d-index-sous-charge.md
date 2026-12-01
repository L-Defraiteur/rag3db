# La navigation de symboles dépasse son délai d'index sous charge

- **État** : fermé le 1er décembre 2026 par le lot `symbol-navigation-without-embedder`. Voir « Fermeture ».
- **Pour** : codeparsers
- **Famille** : moteur
- **Gravité** : un rouge de charge, qui rendra un jour le lot de quelqu'un. Aucun défaut de code constaté.
- **Atteignable en service** : non (un délai de témoin)
- **Touche rag3weaver** : oui (`src/symbol_navigation.rs`, ses témoins d'intégration)

## Ce qui s'est passé

Les deux témoins `symbol_navigation::integration::actual_chat_and_contextual_relay_navigate_the_index_without_bodies`
et `…::the_chat_and_workspace_grep_qualify_positions_without_reindexing_stale_matches` ouvrent un vrai hôte, indexent
un espace de travail d'un fichier (`ws/a.py`) et attendent « indexation terminée » dans le journal d'index pendant au
plus **45 s** (`symbol_navigation.rs:973` et `:1122`, « index fixture trop long »).

À luciepc, le 1er décembre 2026 vers 11 h 50, sur la tête du lot `document-views-2` (7a3ce12c38) :

- **dans la lib entière** (1 153 s au lieu d'environ 650) : les deux rouges, « index fixture trop long » ;
- **joués seuls, deux fois de suite** : les deux rouges, chacun en 66 s, avec une charge de 10 à 13 sur 24 cœurs (trois
  lourds du poste tenus, dont une suite navigateur et `lucivy-gc/hang.sh`) ;
- **vingt minutes plus tard, même tête, même target** : verts, seul (9 s) puis ensemble deux fois (10 s), avec une
  charge de 11 à 13 ;
- **sur master** (c5f7f3f574 et 2ffc0fcb18) : verts.

L'index de ce fichier unique prend donc une dizaine de secondes au calme, et dépasse 45 s par moments sous charge. Les
journaux montrent un contexte Vulkan ouvert (« radv is not a conformant Vulkan implementation ») et un ordonnanceur de
24 fils : le GPU partagé avec d'autres passes est un suspect, non prouvé.

**Le même dépassement, ailleurs** (1er décembre 2026 vers 22 h, sur la tête du lot `document-fixtures-xls-xlsb`,
80fe327ec2, une charge de 15 à 18) : `daemon_host::symboles_cites::tests::un_symbole_cite_se_resout_par_l_index_sans_ouvrir_de_depot`
et `…::un_rendu_n_ecrit_aucun_run_au_journal` attendent qu'un petit dépôt soit indexé au plus 60 s
(`symboles_cites.rs:232`, « double n'est pas indexé en 60 s ») et rougissent dans la lib entière (839 s) ; seuls, deux
fois de suite juste après, ils passent en 7 s. Ce sont des témoins de la même famille : un vrai index attendu sous un
délai fixe.

## Ce qu'il faut

1. Savoir où passe le temps de cet index quand il dépasse (la file de l'index, l'embarqueur sur le GPU, un verrou).
2. Un délai qui dit sa cause : au dépassement, le témoin affiche la fin du journal d'index au lieu de « trop long ».
3. Si l'index d'un fichier peut attendre une ressource partagée (le GPU), que le témoin la prenne par `poste gpu`, ou
   qu'il indexe sans elle.

## Fermeture (1er décembre 2026)

**Où passait le temps** : dans l'embarqueur. Les deux témoins attendaient « indexation terminée », donc les vecteurs de
leur fichier, calculés par l'embarqueur de la passe : à luciepc, le GPU partagé avec d'autres passes (les journaux
disaient Vulkan). Reproduit sans charge : un relais devant le service de la passe, qui retarde de 60 s chaque réponse à
une requête d'embarquement (la sonde d'identité de l'ouverture passe à l'heure) ; les deux témoins rougissent, « index
fixture trop long ».

**Le témoin prouve la navigation, pas l'embarquement** : le backend de code de la fixture indexe sans embarqueur
(`embeddings.address` à 127.0.0.1:1, refusé à l'instant) ; son index est le plein texte et les symboles, ses vecteurs en
dette, quelle que soit la machine. Verts en 3 s à la tablette (3,8 s avant, avec le service). Au dépassement, le message
dit la fin du journal d'index au lieu de « trop long » seul. Le délai de 45 s n'est pas touché.

