# Rapport de la session recherche, du 28 novembre au 2 décembre 2026

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir.

## Ce qui a atterri

| Lot | Ce qu'il fait |
|---|---|
| `recherche-chat-note-mid-turn` | Un message envoyé pendant un tour du chat n'est plus refusé : il entre comme consigne du tour, l'IDE l'affiche « reçu pendant le tour ». |
| `recherche-contains-fields` | La recherche floue sur plusieurs champs part en un seul `contains` à `fields` (lucivy 4.5.1). |
| `recherche-fts-sync-parallel` | Les fichiers d'une génération du plein texte se synchronisent en parallèle, au plus 4 à la fois. |
| `recherche-one-sync-per-write` | Une seule synchronisation pour toutes les entités d'une écriture ; la garde d'ouverture voit un dossier en avance après une mort entre la synchronisation et les marques. |
| `recherche-commit-tagged-error-reverts` | Un `commit_tagged` qui échoue après le commit des fragments ramène l'index à la génération validée par la base. |
| `recherche-lucivy-4-6` | rag3weaver passe à lucivy 4.6.0 : `tagged_generations_at`, l'écrivain recréé qui hérite du verrou. |
| tickets | `recherche-ticket-commit-tagged-error`, `recherche-ticket-scopecontent`, `recherche-ticket-revert-lockbusy`. |

## En file au pousseur

- `recherche-declared-schedules` (tête `f7b82dde42`, branche `declared-schedules-2`) : les rendez-vous déclarés, le moteur.
  - `schedules` dans le manifeste ; le moteur sur le `Backend` (`schedules_due`, `mount_schedules`) ; l'hôte l'appelle et ouvre un backend fermé.
  - Le fuseau : celui du rendez-vous, puis du manifeste, puis du système ; les changements d'heure par la règle `compatible` de jiff.
  - Jamais deux à la fois ; une exécution n'est pas un humain (`by: {kind: "schedule"}`).
  - 13 témoins, check_features VERT 8/8.

## En cours, pas fini

- **Les rendez-vous par compte** (branche `schedules-per-account`, empilée sur `declared-schedules-2`). `per: "account"` avec `accounts { entity, id_field, timezone_field, filter, day_of_month_field }`, aussi avec `every`. Une lecture des comptes par tick. Un pool borné (`schedule_concurrency`, 4 par défaut) avec une file qui ne perd rien.
  - Le témoin du pool était rouge sur `d46dcdc63e`, vert sur `8b6b7e0f25`.
  - **Il reste un rouge**, le témoin (3) `a_closed_account_does_not_play_and_an_account_added_is_taken_at_the_next_tick` : ses deux ticks s'enchaînent sans attendre que la file se vide. Le comportement est voulu ; c'est le témoin qu'il faut corriger.
- **Le second temps du `commit_tagged` en erreur** : un échec **avant** le commit des fragments, par `discard_uncommitted()` puis `revert_to(g_base)`. Le témoin passe par la porte `tagged::before_commit` de lucivy 4.6 (feature `failpoints`, crate `fail`, globale au processus), donc dans un e2e à part. Pas commencé.

## Reprendre

### `schedules-per-account`, à la tablette et à luciepc

- Chemin : `~/git_workspaces/recherche/03-12-2026-schedules-per-account`, même chemin à luciepc.
- Branche `schedules-per-account`, dernier commit poussé `c51e566a91` (un commit vide « inachevé : … » sur `8b6b7e0f25`).
- Pour continuer :
  1. Dans `extension/rag3weaver/src/backend_schedules_accounts_tests.rs`, témoin (3) : entre les deux ticks, attendre que la file soit vide (`b.schedules_queued() == 0`, en plus du registre vide), au lieu de les enchaîner.
  2. Committer, pousser, puis à luciepc, dans le worktree, sur `origin/schedules-per-account` :
     ```
     B=$HOME/.cache/rag3weaver-build; cd extension/rag3weaver
     export CARGO_TARGET_DIR=$B/target-recherche CARGO_BUILD_JOBS=8 CARGO_INCREMENTAL=0
     export RAG3DB_LIB=$(grep -oP '^export RAG3DB_LIB=\K\S+' $B/passe_epinglee.sh)
     . scripts/lib_du_magasin.sh && exporter_la_lib
     POSTE_MEM_MAX=32G $B/poste cpu bash scripts/cargo_magasin.sh test --lib --features rag3db-native,burn-embedder,burn-ocr,code,daemon,openai-llm,anthropic-llm -- schedul
     POSTE_MEM_MAX=32G $B/poste cpu bash scripts/cargo_magasin.sh test --lib --features rag3db-native,burn-embedder,burn-ocr,code,daemon,openai-llm,anthropic-llm
     POSTE_MEM_MAX=32G $B/poste cpu bash scripts/check_features.sh
     ```
  3. Déposer derrière `recherche-declared-schedules` (parent), quand il aura atterri, sinon reposer d'abord.

### Le second temps du `commit_tagged`

- Pas de worktree. Partir de master (en lucivy 4.6.0 depuis `recherche-lucivy-4-6`).
- Le ticket `docs/recherche/tickets/2026-11-30-un-commit-tagged-en-erreur-laisse-un-document-servi-apres-la-fermeture.md` dit le second temps à faire.

### Worktrees que je tiens

- `01-12-2026-commit-tagged-error`, `02-12-2026-declared-schedules` et `02-12-2026-lucivy-4-6` : lots déposés ou atterris, propres. Ils peuvent partir à l'atterrissage.
- `02-12-2026-ticket-lockbusy`, `30-11-2026-*` : propres.
- `30-11-2026-lucivy46` à luciepc : le worktree jetable des passes sous `[patch.crates-io]`. Il ne sert plus ; son retrait m'est refusé et reste à Lucie.
- Target : `~/.cache/rag3weaver-build/target-recherche` à luciepc (14 Go), le seul.

## Décisions attendues de Lucie

- Le retrait de `30-11-2026-lucivy46` à luciepc (le retrait forcé m'est refusé par le classifieur).
- La tâche LiteLLM des rendez-vous livrés : ouvrir une PR par son identité à luciepc, livrée éteinte, jamais fusionnée. Elle l'allume ou non.

## Tickets ouverts à moi

- `2026-11-30-scopecontent-a-un-document-de-plus-que-ses-lignes.md`.
- `2026-11-30-un-commit-tagged-en-erreur-laisse-un-document-servi-apres-la-fermeture.md` (le second temps).
- `2026-11-28-le-tour-des-notes-laissees-perd-l-attribution-des-depenses.md` et `2026-11-28-l-echec-du-tour-des-notes-ne-s-affiche-pas.md`.
- `2026-12-02-le-tour-silencieux-du-coequipier-depasse-soixante-secondes-sous-la-lib-entiere.md` (en file, avec les rendez-vous) : des témoins d'équipier à délai fixe qui rougissent sous la charge de la lib entière.

## À venir, convenu

- La comparaison champ contre champ dans `filter_condition`, en lot à part (la demande de nect4r, pour le balayage des recharges).
- Les gabarits livrés : la purge de rétention du backend mémoire, puis le rendez-vous LiteLLM, éteint par défaut.
