# Le pousseur joue avec bash un fichier Rust dont le nom commence par test_

- **État** : fermé le 1er décembre 2026 par le lot `pusher-scripts-only-as-witness`. Voir « Fermeture ».
- **Gravité** : défaut — un lot vert rendu par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : le rendu de `detect-changes-node` du 30 novembre 2026, 05 h 25.

## Le constat

Le 30 novembre à 05 h 25, le lot `detect-changes-node` est rendu « code : extension/rag3weaver/src/workspace_snapshot/test_support.rs ».
Le pousseur a pris ce module Rust pour un témoin de script, parce que son nom commence par `test_`, et l'a joué avec bash :
« ligne 3: use: commande introuvable », « erreur de syntaxe près du symbole inattendu « ( » ».

## Ce qui est attendu

Seul un script de témoin est joué comme tel : un `test_*.sh` ou un `test_*.py` déclaré (la table des copies du cache, ou à
côté d'un script qu'il juge). Un fichier `.rs`, `.ts` ou tout autre source n'est jamais exécuté par le pousseur ; ses
tests passent par la passe Rust.

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un lot Rust qui ajoute `src/x/test_support.rs` atterrit sans qu'aucun témoin de script
ne soit joué ; un lot de scripts qui casse `tools/poste/test_foo.sh` est toujours rendu.

## Fermeture (1er décembre 2026)

Encore vrai sur master le 1er décembre : `replay_scripts` jouait tout fichier changé dont le nom commence par `test_`,
avec bash sauf un `.py`. Il ne joue maintenant que `test_*.sh` et `test_*.py` (`tools/poste/pusher.sh`) ; tout autre
source est jugé par la passe Rust.

**Témoin** (`tools/poste/test_pusher.sh`, cas 63) : un lot Rust qui ajoute `src/x/test_support.rs` atterrit sans qu'aucun
témoin de script ne soit joué (rouge d'abord : « témoin …/test_support.rs rouge », le lot rendu) ; un lot qui casse
`tools/poste/test_foo.sh` est toujours rendu. Banc vert, 143 cas.

