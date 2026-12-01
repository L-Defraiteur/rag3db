# Le pousseur accepte au dépôt un témoin qui n'est pas un test, et ne le dit qu'après une heure de passe

- **État** : fermé le 1er décembre 2026 par le lot `pusher-witness-check`. Voir « Fermeture ».
- **Gravité** : une heure de passe perdue par erreur de déclaration, et les lots enfants rendus « parent rouge ».
- **Atteignable en service** : non (le poste de travail seulement).
- **Touche rag3weaver** : non (le pousseur, `tools/poste/pusher.sh`).
- **Famille** : moteur
- **Pour** : à attribuer par l'orchestration (le pousseur).
- **Signalé par** : c7.

## Le constat

Deux fois dans la nuit du 30 novembre au 1er décembre, un lot tout vert a été rendu pour sa seule déclaration :

- `ed-reseau-des-temoins` (00 h 25) : le témoin `a_pages_script_is_answered_while_the_workers_are_held` déclaré en suite
  `navigateur`, alors qu'il vit dans la lib (`daemon_host::tests`) ;
- `ed-hive-d0-3` (01 h 50) : le témoin déclaré était `hive_layout_tests`, un module, pas une fonction de test.

Le pousseur prend le lot, le repose, joue toute la passe (environ une heure), puis rend « pas vu « ok » à l'étape des
témoins navigateur » ; ses enfants sont rendus « parent rouge ». Rien de faux dans le code, tout est vert.

## Ce qui est attendu

Au dépôt (`enqueue`), avant de prendre le lot : le témoin déclaré est le nom d'une fonction de test présente dans la
tête du lot (`#[test]` ou équivalent, nom exact ou chemin `module::fonction` qui se termine par une fonction), et sa
suite est celle où il se joue (un témoin marqué `#[ignore]` avec la raison « témoin navigateur » ou déclaré sous la
feature `navigateur` va en suite `navigateur`, sinon en `lib`). Sinon le dépôt est refusé aussitôt, en le disant
(« `hive_layout_tests` est un module ; ses tests : … » ; « ce témoin se joue dans la lib, pas dans la suite
navigateur »).

## Le témoin à écrire, rouge d'abord

Dans `tools/poste/test_pusher.sh` : un dépôt dont le témoin est un nom de module est refusé avec la liste de ses tests ;
un dépôt dont le témoin est un test de lib déclaré en suite `navigateur` est refusé ; un dépôt correct passe.

## Fermeture (1er décembre 2026)

`enqueue` lit le témoin dans la tête du lot avant de prendre le lot (`witness_check`, `tools/poste/pusher.sh`). Le
témoin est le dernier segment du nom déclaré (`module::fonction`), qui doit être une fonction de test (`#[test]`, sur sa
ligne ou au-dessus), et sa suite celle où il se joue :

- `lib` : un test de `extension/rag3weaver/src` qui n'est pas marqué navigateur ;
- `navigateur` : un test marqué « témoin navigateur » ou sous la feature `navigateur` ;
- `tty` : un test de la crate du terminal ;
- une suite e2e : un test de `tests/<suite>.rs`, ou d'un fichier que celui-ci déclare par `#[path]`.

Sinon, le dépôt est refusé aussitôt, en le disant : « « hive_layout_tests » est un module, pas une fonction de test ;
ses tests : … », « « … » se joue dans la lib (…), pas dans la suite navigateur : sa suite est lib », « … est une
fonction de la tête du lot, mais pas un test ».

**Témoins** (`tools/poste/test_pusher.sh`, cas 60) : un module refusé avec ses tests nommés, un test de lib déclaré en
suite navigateur refusé, une fonction qui n'est pas un test refusée, une déclaration juste acceptée. Rouges (3) puis
verts ; le banc entier vert, 137 cas. Son arbre de base porte désormais les témoins que ses lots déclarent.

**Rejeu sur les 38 derniers lots atterris** (`landed.tsv`) : 37 acceptés ; le seul refusé, `render-pdf-node-3`, avait
déclaré `render_pdf`, un nom de module, que le filtre de cargo avait pris comme sous-chaîne.

La copie installée du pousseur, à luciepc, est à mettre à jour une fois le lot sur master.

