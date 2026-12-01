# Le témoin du scan au repos relit la liste sous la lib entière

- **État** : fermé le 1er décembre 2026 par le lot `quiet-scan-own-tree`. Voir « Fermeture ».
- **Famille** : produit
- **Gravité** : témoin instable — il rend des lots rouges à tort sous la lib entière, et parfois même joué seul.
- **Atteignable en service** : non : c'est la mesure du témoin, pas la montre en service, qui est en cause.
- **Touche rag3weaver** : oui (`src/watch/tests.rs`, `a_quiet_scan_of_the_engine_tree_costs_less_than_a_listing`).
- **Pour** : à attribuer par l'orchestration.

## Ce que c'est

Le témoin ouvre une montre (`Scanner`) sur un vrai arbre, `../../src` puis **`../..`, l'arbre entier du dépôt** depuis
`extension/rag3weaver`, puis exige que cinq scans au repos ne relisent jamais la liste (`assert_eq!(s.lists(), 0)`,
`src/watch/tests.rs:376`). Joué seul, il est vert. Sous la lib entière, d'autres témoins écrivent dans ce même arbre
pendant ses cinq scans, et la montre, qui voit l'arbre bouger, relit la liste, comme elle le doit.

## Les occurrences (lib entière, à luciepc, journaux sous `~/.cache/rag3weaver-build/journaux-ed/`)

| quand (30 nov. 2026) | journal | tête | `lists()` |
| --- | --- | --- | --- |
| 13 h 59 | `lib-d0.out` | 43f89966b5 | 2 |
| 14 h 13 | `lib-d1.out` | 13a0fb986d | 1 |
| 18 h 00 | `lib-themes4.out` | 2b1865fcc1 | 5 |
| 18 h 13 | `lib-d0r.out` | 4aadca423e | 5 |

| 1er déc., ~01 h | `lib-d0-3.out` | 6691b8faac | rouge |
| 1er déc., ~01 h 20 | **joué seul** sur 6691b8faac | 6691b8faac | rouge 1 fois sur 3 |

Seul, il est vert ×3 sur 381275c725 (même journée), mais **rouge 1 fois sur 3, joué seul**, sur 6691b8faac le
1er décembre : quelque chose d'autre écrit dans l'arbre du dépôt pendant sa mesure, même sans lib voisine. Selon
l'orchestration (ca), il rougit sur master pour d'autres sessions la même nuit.

**Sur la déclaration en rouge connu** : la passe épinglée ne juge les rouges connus (`tools/poste/known_red_e2e.txt`) que
pour les suites e2e ; son étape `lib` rougit sur tout code non nul (`passe_epinglee.sh`, « == lib »). Une ligne `lib`
dans ce fichier serait sans effet. La session banc l'a vu rouge le même jour avec un `node_modules`
laissé dans l'arbre par son `npm ci`, et vert une fois l'arbre propre. À 18 h, deux libs entières tournaient en même
temps à luciepc dans deux worktrees : le poste ne les a pas sérialisées.

## Ce qui est attendu

Un témoin qui mesure « un tour au repos ne relit pas la liste » sur un arbre que rien d'autre n'écrit pendant sa mesure :
une copie de l'arbre dans un dossier à lui, ou l'arbre des sources seulement (`../../src`) si rien n'y écrit sous la
lib entière. Sa garantie reste la même ; seule la mesure cesse de dépendre des témoins voisins.

## Le témoin

Le témoin lui-même, vert sous la lib entière à plusieurs reprises, avec un témoin voisin qui écrit dans l'arbre du dépôt
pendant sa mesure.

## Fermeture (1er décembre 2026)

**Deux causes, toutes deux dans la mesure, aucune dans la montre.**

1. **L'arbre surveillé bougeait.** Le témoin ouvrait sa montre sur `../..`, la racine du dépôt où la passe tourne.
   `run_e2e.sh` y réécrit `extension/rag3weaver/target/charge-last.tsv` toutes les 5 s (son traceur de charge), et les
   témoins voisins y écrivent sous la lib entière. La montre relit sa liste quand un dossier bouge : c'est son contrat.
   Rouge vu d'abord : sous une boucle qui crée et efface un fichier à la racine du worktree toutes les 50 ms, 5 passes
   sur 5 rouges, `lists() = 5` (une relecture à chaque tour).
2. **Une copie fraîche porte des dates de l'instant.** Mesurer sur une copie ne suffisait pas : la montre tient pour
   douteuse une date de dossier qui n'a pas `DATE_DOUTEUSE` (2 s) de plus que sa liste (le « racy git »), et relisait
   la liste, à raison. 10 passes sur 10 rouges, seul, avant de garder les dates.

**Le correctif, côté témoin** : il copie les sources de la crate (`CARGO_MANIFEST_DIR/src`, 626 fichiers) dans un
dossier temporaire qu'il est seul à toucher, **dates d'origine comprises** (chaque fichier, puis chaque dossier une
fois ses enfants posés, comme `cp -a`), et mesure là. La garantie est la même : sur un vrai arbre, un tour au repos ne
relit pas la liste. L'arbre existe toujours, même quand la crate vivra hors de son dépôt d'origine (le témoin
sautait `../../src` sans rien mesurer hors de rag3db).

**Vert** : 10 sur 10 seul, 10 sur 10 sous l'écriture concurrente, et sous la lib entière (voir le message du lot).

