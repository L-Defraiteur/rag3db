# La passe ne contrôle pas le bundle de l'IDE

- **État** : fermé le 1er décembre 2026 par le lot `pass-ide-bundle-check`. Voir « Fermeture ».
- **Famille** : moteur
- **Gravité** : master rouge sans que personne le voie. Un lot change un fichier que l'IDE importe sans rebâtir le
  bundle commité (`extension/rag3weaver/templates/ide/app/app.js`) : l'hôte sert alors un IDE qui n'est pas celui du
  code, et le lot suivant qui rebâtit le bundle porte le changement d'un autre.
- **Atteignable en service** : oui. L'hôte sert le bundle commité ; un bundle en retard sert l'IDE d'avant.
- **Touche rag3weaver** : oui (son bundle) ; la cause est la passe (`tools/poste/passe_epinglee.sh`).
- **Pour** : à attribuer
- **Signalé par** : le contrôle `scripts/ide_bundle.sh --check` joué sur master le 1er décembre 2026

## Constat

`image-reduce-2` (13257b550e, 1er décembre, 09 h 30) a changé `extension/rag3weaver/templates/teammate/images.json`,
que l'IDE importe, sans rebâtir `templates/ide/app/app.js`. La passe épinglée joue `check_features`, la preuve, la lib et
les suites, mais pas `scripts/ide_bundle.sh --check` : le lot a atterri, et master est resté rouge à ce contrôle.
Rejoué le 1er décembre sur master 2d83e148ee : « ROUGE : le bundle servi n'est pas celui du code (app.js) ».

## Ce qu'il faut

- La passe joue `scripts/ide_bundle.sh --check` sur chaque lot (node 22 et npm sont aux deux postes ; quelques dizaines
  de secondes, contre l'heure d'une passe).
- Un bundle en retard est rouge, avec la commande à jouer (`cd extension/rag3weaver && scripts/ide_bundle.sh`, puis
  commiter `templates/ide/app/`).
- Un contrôle qui n'a pas pu se jouer (node ou npm absents) est rouge aussi : un contrôle non joué n'est pas vert.
- Témoin dans `tools/poste/test_passe_epinglee.sh` : une passe dont le contrôle du bundle rend « ROUGE » est rouge et dit
  la commande.

## Fermeture (1er décembre 2026)

`tools/poste/passe_epinglee.sh` joue `scripts/ide_bundle.sh --check` après `check_features`, sur chaque lot :

- « VERT : le bundle commité est celui du code » : la passe continue ;
- « ROUGE … » : la passe est rouge, « bundle de l'IDE : le bundle commité n'est pas celui du code — rebâtir (cd
  extension/rag3weaver && scripts/ide_bundle.sh) et commiter templates/ide/app/ avec le lot » ;
- tout autre fin (node ou npm absents, une erreur) : rouge, « contrôle non joué », avec la dernière ligne du contrôle.

**Témoins** (`tools/poste/test_passe_epinglee.sh`) : un bundle en retard est rouge, le résumé dit la commande, un
contrôle qui n'a pas pu se jouer est rouge. Rouges (3), puis le banc vert, 91 cas.

