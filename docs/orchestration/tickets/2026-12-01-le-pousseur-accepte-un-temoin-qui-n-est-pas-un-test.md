# Le pousseur accepte au dépôt un témoin qui n'est pas un test, et ne le dit qu'après une heure de passe

- **État** : ouvert (1er décembre 2026, orchestration).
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
