# Un témoin du crochet de session lit la configuration de l'utilisateur

- **État** : fermé le 1er décembre 2026 par le lot `hook-tests-own-templates`. Voir « Fermeture ».
- **Famille** : produit
- **Gravité** : témoin dépendant du poste. `claude_code_hook::tests::sans_fiche_le_bloc_demande_le_handle_ou_la_fiche_et_ne_cree_rien`
  rougit sous la lib entière à la tablette, deux fois sur deux, et vert ailleurs : il ne juge pas le code, il juge ce
  qui traîne dans `~/.config`. Et la passe épinglée ne lit pas les rouges connus pour la lib : un lot joué à la tablette
  est rendu pour lui.
- **Atteignable en service** : non pour ce témoin ; oui pour un utilisateur dont la surcharge est ancienne (voir plus bas).
- **Touche rag3weaver** : oui (`src/claude_code_hook.rs`, `Reglage::defaut` et ses témoins)
- **Pour** : à attribuer
- **Signalé par** : la lib entière jouée à la tablette le 1er décembre 2026 (tête 16f6d3e6f7, master 187ebc4aa7 pour ce fichier)

## Constat

Le témoin prend `Reglage::defaut()`, dont `templates_dir` est `~/.config/rag3weaver/hooks`
(`claude_code_hook.rs:170`) : les gabarits de l'utilisateur, qui remplacent ceux de la crate. À la tablette, ce dossier
tient un `SessionStart.md` du 7 novembre 2026, d'avant le texte du 21 novembre (« posé par l'hôte », sans
`author: <clé>`). Le témoin lit cette surcharge et rougit :

> M7: the session never passes author

Rejoué seul, dans un environnement nu (`env -i HOME PATH USER`) : toujours rouge, puisque `HOME` reste. Le fichier
de la crate (`templates/hooks/SessionStart.md`) et le témoin n'ont pas changé depuis le 21 novembre.

## Ce qu'il faut

- Un témoin du crochet prend un `templates_dir` à lui (un dossier temporaire vide, ou les gabarits de la crate), jamais
  `~/.config` : il juge le texte livré, pas celui d'un poste.
- **À dire à l'utilisateur, pas à corriger en silence** : une surcharge ancienne de `~/.config/rag3weaver/hooks`
  garde l'ancien texte (ici, l'agent est invité à mettre `author` dans le record, ce que la règle du 21 novembre a
  retiré). Le crochet pourrait signaler une surcharge plus vieille que le gabarit livré qu'elle remplace.
- Témoin : un `templates_dir` qui contient une surcharge à l'ancien texte ; le témoin du texte livré reste vert.

## Fermeture (1er décembre 2026)

Sous les témoins (`cfg(test)`), `Reglage::defaut()` prend un `templates_dir` à eux (un dossier du processus sous le
dossier temporaire, vide : les gabarits livrés), comme le journal le faisait déjà. Le dossier de la personne n'est
plus jamais lu par un témoin. Les témoins de la suite e2e réglaient déjà le leur.

- **Témoin** `claude_code_hook::isolation_tests::under_the_witnesses_the_default_settings_never_point_at_the_person_s_config` :
  rouge (`templates_dir` = `/home/lucied/.config/rag3weaver/hooks`), puis vert.
- **Le cas du poste**, rejoué sous un `HOME` de test qui porte le gabarit livré d'avant le 21 novembre
  (`6bc03c7abf^`) : `sans_fiche_le_bloc_demande_le_handle_ou_la_fiche_et_ne_cree_rien` rouge avant, et les 47 tests du
  crochet verts après.

**Reste à faire, hors de ce lot** : dire à la personne quand une surcharge de `~/.config/rag3weaver/hooks` est plus
vieille que le gabarit livré qu'elle remplace (la sienne, à la tablette, invite encore l'agent à mettre `author` dans
le record). C'est un comportement du produit, à décider ; le fichier de la personne n'a pas été touché.

