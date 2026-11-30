# Le pousseur joue avec bash un fichier Rust dont le nom commence par test_

- **État** : ouvert (30 novembre 2026, orchestration).
- **Gravité** : défaut — un lot vert rendu par le pousseur lui-même.
- **Atteignable en service** : oui.
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : c7.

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
