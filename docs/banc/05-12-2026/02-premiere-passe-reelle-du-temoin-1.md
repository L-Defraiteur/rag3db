# Première passe réelle du témoin 1 (magasin), sur le forfait ChatGPT

5 décembre 2026. Harnais : `src/daemon_host/real_shop_pass_tests.rs`, branche `banc/05-12-2026-passe-reelle`. Le modèle
est celui du forfait ChatGPT de Lucie, par le relais de luciepc : `gpt-6.2-sol`, déclaration privée hors du dépôt, relais
lancé pour la passe seulement. Hôte jetable sur un port libre, jamais 7991, et seulement des fixtures.

## Les trois preuves, dans l'ordre

1. **Un tour réel avec un outil** (`a_real_turn_with_one_tool_reaches_the_declared_model`, 3,35 s). Le modèle servi est
   le modèle déclaré. L'outil offert est appelé avec le bon argument, et la réponse donne son résultat. Usage : 104 + 22,
   puis 138 + 20 tokens.
2. **Jusqu'au bouton** (`a_real_pass_of_the_shop_is_ready_up_to_the_button`, 15,95 s). La page est filmée de l'accueil
   au lancement (6,3 s, 23 images). La demande arrive intacte au modèle, sans aucun mot de la solution. Le modèle-garde
   a refusé trois appels, sans qu'aucun fournisseur soit construit. Premier essai rouge : la feature `token-count`
   manquait à mon jeu, et l'index l'exige.
3. **La passe réelle** (`a_real_pass_of_the_shop_on_the_declared_model`, 74,2 s). Concluse, aucune garde déclenchée. Le
   film, la trace, le fil et le verdict sont dans `~/.cache/rag3weaver-build/banc-passe-reelle-magasin-20261205-1230/`
   à luciepc.

## Ce que le modèle a fait

La demande, telle qu'une personne l'écrit : « Voici l'export de mon magasin (pieces/magasin-export-sale.xlsx) et la
liste de nos produits (pieces/produits.json). Quelles céréales sans gluten avons-nous à moins de 3 € ? »

1. `search_code` sur les deux noms de pièces et les mots de la question : il trouve `produits.json` et son étiquette
   `en:no-gluten`.
2. `run_command` : un script Python lit `produits.json` et ouvre le XLSX en zip pour en lire le XML.
3. `run_command` : un second script rapproche les produits et les lignes par l'EAN.
4. La réponse, puis `step_done`.

**Réponse juste.** Les cinq vraies réponses, aux bons prix (Galettes soufflées 1,79 €, Muesli floconneux 2,20 €, Riz
soufflé au cacao 2,62 €, Porridge express 2,87 €, Flocons d'avoine 2,89 €). Aucun des sept pièges. Le doublon de
l'export est vu et compté une fois.

## La grille, pas par pas

| | chemin idéal (faux modèle) | passe réelle |
|---|---|---|
| appels du modèle | 12 | 5 |
| appels d'outils | 12 | 4 |
| tokens d'entrée | ~218 000 (estimés) | 90 601 |
| tokens de sortie | ~10 500 (estimés) | 1 109 |
| erreurs d'outil | 0 | 0 |
| durée | 2,5 s (faux modèle) | 74 s |
| réponse juste | oui | oui |

| # | pas idéal | appel réel | écart | verdict |
|---|---|---|---|---|
| 1 | `list_files` des pièces | `search_code` | autre outil | (c) l'index trouve les pièces et l'étiquette en un appel |
| 2 | `read_file` du début des produits | `run_command` Python | autre outil | (a) voir l'amélioration 1 |
| 3 | `create_backend` du gabarit `donnees` | `run_command` Python | autre outil | (c) pour cette question, pas besoin de backend |
| 4–5 | `describe_document`, `document_range` | — | manquant | (a) ces vues ne sont offertes qu'après la création d'un backend |
| 6–11 | déclarations, ingestions, requête par le lien | — | manquant | (c) inutiles à une question ponctuelle |
| 12 | `step_done` | `step_done` | fait | |

## Ce qu'on en tire

**Le chemin idéal ne répondait pas à la demande posée.** La demande est une question ponctuelle. Un agent capable y
répond en quatre appels, deux fois moins de tokens, et juste, sans bâtir de catalogue. Le chemin du témoin 1, qui bâtit
le backend, est le bon chemin pour une autre demande : celle d'un catalogue durable, que les clients interrogent. Deux
suites :

1. **Déclarer un second chemin idéal**, pour la question ponctuelle : la pièce trouvée, sa lecture ancrée, la réponse.
   Garder le chemin du backend pour une demande qui l'exige.
2. **Pour la démo de l'équipe, la demande doit dire le livrable** : un catalogue que d'autres interrogeront ensuite.
   Sinon, le meilleur agent a raison de ne rien bâtir.

## Améliorations d'outils, chacune avec le pas qu'elle aurait évité

1. **(a) Lire une feuille d'une pièce de la tâche sans créer de backend.** Faute d'outil, le modèle a écrit un parseur
   XML de XLSX dans un `run_command`. Ça a marché sur une fixture propre, mais c'est fragile : cellules partagées,
   dates, formats. C'est le lot `read_document` du workspace de tty (`d5072c1099`), lecture ancrée par feuille, ligne et
   colonne : il remplacerait les pas 2 et 3 par un ou deux appels sûrs.
2. **(a) Les vues de document n'apparaissent qu'après `create_backend`.** Rien ne dit au modèle qu'elles existent avant.
   Avec l'amélioration 1, ce point disparaît pour les pièces de la tâche.
3. **Dans le harnais, pas dans le produit** : le verdict cherchait les réponses par leur EAN, alors que le modèle les
   nomme par leur nom. Il les cherche désormais par code ou par nom de produit dans le fil. L'aligneur rangeait les
   journaux dans l'ordre du disque, et `step_done` sortait en premier ; il les trie désormais par l'heure que porte
   l'identifiant du run.

## Reprendre

Branche `banc/05-12-2026-passe-reelle`. Scripts à luciepc dans `~/.cache/rag3weaver-build/` : `tour-reel.sh` et
`passe-reelle.sh`. Chacun compile d'abord sans relais, lance `ruche-chatgpt servir-limite-du-forfait` dans l'unité
`banc-ruche` pour l'appel seulement, joue sous `ruche-chatgpt client`, puis arrête le relais :

    ssh lucied@luciepc
    cd ~/.cache/rag3weaver-build
    REV=<tête> POSTE_MEM_MAX=32G systemd-run --user --scope --quiet --unit=banc-passe-reelle -- ./poste cpu -- bash passe-reelle.sh

Le témoin du bouton se joue avec `FEATURES=rag3db-native,code,daemon,openai-llm,navigateur,token-count`.
