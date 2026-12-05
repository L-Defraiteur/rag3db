# Renommer tools/poste/rangement.txt en anglais

- **État** : ouvert
- **Famille** : produit
- **Gravité** : planification ; aucun défaut, la règle des identifiants anglais appliquée à un fichier d'avant elle
- **Atteignable en service** : non ; c'est un fichier de réglage du pousseur
- **Touche rag3weaver** : non (tools/poste)
- **Pour** : codeparsers
- **Signalé par** : ca, le 5 décembre 2026, au renommage de la table des chemins lourds en `tools/poste/heavy-paths.txt`
- **Ouvert le** : 2026-12-05

## Ce que c'est

La table du ménage des lots atterris, `tools/poste/rangement.txt`, porte un nom français. Le pousseur avertit sur les
noms français des fichiers neufs, et la table neuve des chemins lourds est nommée en anglais, `heavy-paths.txt`.

## La demande

Renommer la table, par exemple en `tools/poste/tidy.txt`, avec tous ses lecteurs dans le même lot :
- `tools/poste/pusher.sh` (`tidy_table`, qui la lit dans `origin/master`) ;
- `tools/poste/test_pusher.sh` (la graine de l'origine jetable) ;
- `tools/poste/test_pusher_tidy_policy.py`.

Le pousseur lit la table dans master : le lot qui la renomme doit garder un repli sur l'ancien nom tant que master ne
porte pas le nouveau, ou atterrir en un seul commit qui renomme le fichier et change son lecteur.

## Le témoin

`tools/poste/test_pusher.sh`, cas 76 (le ménage d'un lot atterri), joué sous le nouveau nom.

## Pour le fermer

Le lot du renommage atterri, le cas 76 vert ; le ticket passé à « fait `<commit>` » et déplacé dans `docs/tickets/closed/`.
