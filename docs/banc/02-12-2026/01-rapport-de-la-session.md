# Rapport de session du banc, mercredi 2 décembre 2026

Écrit à la pause générale décidée par Lucie (2 déc., 18 h 52, jusqu'au vendredi 4 au soir). Rien ne reste en local :
toutes les branches citées sont poussées, aucune passe du banc ne tourne.

## Ce qui a atterri aujourd'hui

- **Démo de données 1, le magasin** (PR 1086) : l'export sale d'un magasin devient un catalogue qui répond
  « céréales sans gluten à moins de 3 € » et déjoue ses pièges ; tout par des graphes déclarés, sans modèle.
- **Démo 2, le concessionnaire** (PR 1099) : l'export d'un stock de véhicules d'occasion, relié à la base ADEME,
  répond « diesel à moins de 15 000 € » par le lien (un hybride diesel n'est pas un diesel).
- **Démo 3, le frigo** : les recettes qui marchent, classées par ce qui manque (PR 1101), puis le petit livret PDF
  d'Halloween des trois premières (PR 1107, `671c8319c8`).
- Le ménage de luciepc quand le disque était plein : treize targets du banc et trois worktrees de lots atterris
  effacés nommément, soit environ 60 Go rendus.

## Ce qui est en file au pousseur

| lot | branche | tête | ce qu'il fait |
|---|---|---|---|
| `film-2` | `banc/02-12-2026-film` | `9cc3b4f7c2` | le navigateur des témoins filme sa page (`Page.startScreencast`), ffmpeg en fait un webm à la vitesse réelle, rangé avec sa fiche ; `RAG3WEAVER_FILMER=<dossier>`, garde `RAG3WEAVER_FILM_GARDE_JOURS` (30). Passe verte : check 8/8, lib 3475, navigateur 113. |
| `declare-schema` | `banc/02-12-2026-declare-schema` | `be6cc9aace` | une entité déclarée par un graphe prend les champs de son schéma, à l'enregistrement et au rechargement, comme au chargement (« Cannot find property categories », puis « cannot remove field »). Passe verte : check 8/8, lib 3481, navigateur 112. |

## En cours, pas fini

### Le témoin 1 de l'équipe

Un équipier seul, sur un faux modèle scripté, reçoit l'export sale du magasin et la question, et bâtit le backend
lui-même, par ses outils : `create_backend` du gabarit `donnees` avec les pièces, `describe_document`, les
déclarations, les ingestions, la requête par le lien, la réponse. Oracle : celui de la démo du magasin (16 relevés
liés, les cinq vraies réponses, aucun piège).

- **Vert** sur la sonde `banc/02-12-2026-equipe-sonde` (tête `c641d1089e`), qui empile A1 (`template-donnees`,
  tty), A2 (`created-backend-param`, tty, posé sur `ed-create-backend-files` d'ED) et `declare-schema`.
- Depuis, le témoin joue le **chemin idéal déclaré** (ci-dessous), avec une phase de découverte ; cette version n'a
  pas encore été vue verte. Son premier essai a buté sur `list_files` (« unknown argument path » : son argument est
  `path_prefix`), corrigé sans être rejoué à cause de la pause.
- Il se dépose quand A1, A2 (et le lot d'ED) et `declare-schema` auront atterri : reposé sur master, sans parent.

### Le chemin idéal et l'outil d'alignement (la méthode de Lucie)

- `extension/rag3weaver/tests/agent-paths/a_teammate_builds_a_data_backend_from_a_dirty_export.json` : 12 pas
  (contexte, mise en œuvre, réponse), chacun avec son outil, ses arguments essentiels (les gros par référence aux
  fixtures), sa raison et son apport. Le faux modèle le joue.
- `extension/rag3weaver/scripts/agent_path_align.py ideal.json trace.json` : aligne la trace d'un vrai agent (liste
  d'appels, ou journaux des runs) sur le chemin ; rapport pas par pas (fait, en trop, manquant, autre outil, échoué,
  répété), comptes par outil, colonne du verdict (a) nos outils, (b) le modèle, (c) le chemin. Essayé sur une trace
  synthétique ; la clé d'un graphe porte le nom déclaré ou l'entité ingérée.
- **Le chemin minimal** : 12 pas, soit 11 appels d'outils et `step_done`, en 12 appels du modèle. Les tokens ne sont
  pas encore mesurés : la grille (`RAG3WEAVER_GRILLE`) est écrite, sa passe a été arrêtée par la pause.

### Pas commencés

- La vraie passe DeepSeek, filmée, sous le plafond de 10 $ par jour (accordé par Lucie), et sa comparaison au chemin
  idéal, avec la liste des améliorations des descriptions et des retours d'outils.
- Le témoin 2 (l'équipe), après le lot B d'archi (les rôles d'`agents.json` : orchestrateur, analyste, modeleur,
  ingesteur, relecteur).
- Proposer la méthode du chemin idéal aux autres sessions qui écrivent des tests d'agent.

### Premières améliorations d'outils relevées

| constat | pas qu'il aurait évité | verdict |
|---|---|---|
| `list_files` prend `path_prefix` quand `read_file` et les vues de document prennent `path` | le premier appel du témoin réaliste, refusé | (a) |
| un pas clos par `step_done` seul, sans texte, attend le superviseur 30 min (« fait sans le livrable demandé ») | une attente de 30 min du témoin | (a) à discuter : dire au modèle qu'une réponse en texte est attendue |
| `create_backend` lit les pièces sous la racine du workspace de la tâche, pas à la racine de son arbre | un refus « absent » | (a) : le refus pourrait nommer la racine où il cherche |

## Reprendre

### `banc/02-12-2026-equipe-temoin-1`, le témoin 1

- tablette : `~/git_workspaces/banc/02-12-2026-equipe-temoin-1`, branche `banc/02-12-2026-equipe-temoin-1`, tête
  `b5ebd1df49` (sur master ; rouge tant que A1, A2 et `declare-schema` n'ont pas atterri).
- Pour voir son vert avant leur atterrissage, la sonde : tablette
  `~/git_workspaces/banc/02-12-2026-equipe-sonde`, branche `banc/02-12-2026-equipe-sonde`, tête `ae129bb52b`.
- luciepc : le worktree `~/git_workspaces/banc/02-12-2026-equipe` et le target `target-banc/02-12-2026-equipe`
  servent au script `~/.cache/rag3weaver-build/temoin-equipe.sh` :

      ssh lucied@luciepc
      cd ~/.cache/rag3weaver-build
      BRANCHE=banc/02-12-2026-equipe-sonde REV=<tête> RAG3WEAVER_GRILLE=$HOME/.cache/rag3weaver-build/grille-temoin-1.json \
        POSTE_MEM_MAX=32G systemd-run --user --scope --quiet --unit=banc-equipe -- ./poste cpu -- bash temoin-equipe.sh

- Une fois A1, A2, le lot d'ED et `declare-schema` sur master : reposer les commits du témoin sur master par
  cherry-pick (ils n'ont pas de parent), passe complète, dépôt (`rust`, témoin
  `a_teammate_builds_a_data_backend_from_a_dirty_export_and_answers_by_tools_only`, suite `lib`).

### `banc/02-12-2026-film` et `banc/02-12-2026-declare-schema`

En file. Après leur atterrissage : retirer les worktrees de la tablette (`~/git_workspaces/banc/02-12-2026-film`,
`~/git_workspaces/banc/02-12-2026-declare-schema`) et de luciepc (mêmes chemins), et les targets
`target-banc/02-12-2026-film` et `02-12-2026-declare-schema` de luciepc. Rendus : les rejouer
(`passe-film.sh`, `passe-declare.sh` sous `~/.cache/rag3weaver-build`) et les redéposer.

### La vraie passe DeepSeek

À faire après le dépôt du témoin 1, sur l'hôte de démo, filmée (`RAG3WEAVER_FILMER`, page
`http://127.0.0.1:7991/ide/code/<backend>/taches/<tâche>`), la trace extraite des journaux des runs et passée à
`agent_path_align.py`.

## Décisions attendues de Lucie

- La licence des données de la démo du magasin (Open Food Facts, ODbL ; la fixture du dépôt est synthétique, la
  vraie est hors du dépôt) et celle des recettes (Wikilivres, CC BY-SA ; la fixture est inventée).
- `select_structured` avec un filtre pointé à travers une relation (voie 2), et un agent sur faux modèle dans les
  démos.
- Le worktree `22-11-2026-essai6` de luciepc : son lot a atterri, seul le pointeur du sous-module y a bougé ; son
  retrait forcé a été refusé par la garde de permissions, il reste (0,5 Go).

## Tickets ouverts

- `docs/rag3weaver-archi/tickets/2026-12-01-une-negation-relance-le-pas-et-efface-le-premier-du-fil.md`.
- Le mode rejeu de la page d'une tâche (filmer après coup) est dans la file d'ED, non un ticket du banc.
