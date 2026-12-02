# Rapport de la session archi — 1er et 2 décembre 2026

*Écrit le 2 décembre 2026 au soir, à la pause générale décidée par Lucie (jusqu'au vendredi 4 au soir).*

## Ce qui a atterri

Tous rouge d'abord, passe toute verte (lib, navigateur, quatre suites e2e, `check_features` 8/8) :

- **D6, le rapport depuis la dernière visite** (`ide-report-5`) et **la dépense par tâche** (`task-spending-2`) : les
  appels d'une tâche signés de sa session, sa fin dit sa dépense, le journal la range sous sa tâche.
- **Le plafond d'essai** (`trial-cap-2`) : `templates/billing/trial.json`, éteint par défaut ; un appel à une adresse
  privée compte à son tarif (c'est notre GPU) ; documenté dans `templates/billing/README.md`.
- **La réduction des images** (`image-reduce-2`) : au-delà des bornes d'`images.json`, réduite (lanczos3) et dite au
  modèle ; HEIC refusé avec son remède.
- **Le compte rendu démenti** (`claim-relaunch`) et **sa négation** (`claim-negation`) : « j'ai modifié X » sans
  fichier changé relance une fois ; « rien n'a été modifié » ne relance pas (`teammate/claims.json`).
- **Le filet sur un contrôle déjà rouge** (`net-red-before-2`) : seules les erreurs ajoutées comptent ; un contrôle
  non conclu n'annule jamais ; un défaut ancien corrigé (deux contrôles partageaient leur fichier de sortie).
- **Le journal filtré** (`journal-conversation-5`, enfant de D3 d'ED) et **la lecture de `thread.json` clé par clé**
  (`thread-table-per-key-6`).
- **Le registre par hôte** (`ledger-per-host-4`) et **le rapport sur une installation neuve** (`report-fresh-install`).
- **La boucle de l'équipier en graphe, G0 à G2** : `LoopState` (G0), `RepeatNode` (G1), la frontière, l'attente et
  les gardes sorties de la boucle (G2). G0 à G2 déposés avec `RETIRE=report-once` (une ligne de report-once devenue un
  champ du `LoopState`).
- **Des docs** : la conception de la boucle en graphe (`docs/rag3weaver-archi/01-12-2026/01-…`) ; les tickets des
  trois bornes de l'entrée publique, du registre partagé, de l'édition qui retire des lignes hors de sa cible ; les
  fermetures prouvées (un pas neuf qui oubliait, le filet, les deux tickets du rapport d'ED).

## Ce qui est en file

- **`b1-team-roles`** (B1 de l'équipe, tête d0c7ceba12, passe toute verte) : un rôle d'équipe est un agent de
  `dataflow/agents.json` (adaptateur, rôle de modèle, `instruction`, `tools`, `graph_nodes`) ; l'adaptateur porte ses
  capacités, lues dans la configuration de l'hôte.
- **`witness-hosts-close-2`** (la fuite des descripteurs des témoins d'équipier, priorité de c7) : rouge vu, 586
  témoins de `daemon_host::` verts sur la tête 8deb1083db ; **sa passe complète tournait à la pause** (worktree
  `01-12-2026-g0` de luciepc) ; son script la dépose seul si elle est verte. À vérifier à la reprise :
  `tail ~/.cache/rag3weaver-build/archi-whcp-run.out` à luciepc, et `grep witness-hosts-close-2
  ~/.cache/rag3weaver-build/pusher/{queue,landed,returned}.tsv`.

## Ce qui est en cours, pas fini

- **B2 de l'équipe** (bornes appliquées) : conçu, rien d'écrit. La profondeur (`max_depth` 1 : l'orchestrateur
  délègue, un membre non, un refus lisible) ; `max_usd` par la somme des appels signés du run du sous-tour (la même
  mécanique que les seuils de l'entrée publique) ; `timeout_s` ; un arrêt lisible pour l'orchestrateur (« l'analyste
  s'est arrêté à 0,05 $ »). Puis **B3** (le backend épinglé, après le lot A de tty) et **B4** (les cinq rôles livrés :
  `orchestrateur`, `analyste`, `modeleur`, `ingesteur`, `relecteur` — leurs outils et `graph_nodes` d'après banc sont
  dans la conversation avec banc du 2 décembre, et à reprendre de B4). Ne rien fermer qui empêche C (de vraies sessions
  qui se parlent).
- **G3 à G9** de la boucle en graphe, après B.

## Reprendre

- **Tablette, `~/git_workspaces/archi/23-11-2026-sync-session`** : branche `report-archi-02-12` (ce rapport) ; les
  branches de travail sont toutes poussées. Pour B2 : `git fetch && git switch -c b2-team-bounds origin/b1-team-roles`
  (ou `origin/master` une fois B1 posé), le fichier de l'adaptateur est `extension/rag3weaver/src/daemon_host/agent_adapters.rs`,
  les témoins `extension/rag3weaver/src/daemon_host/agent_turn_tests/` (l'aide `turn_with` de
  `a_role_gives_its_tools_and_instruction.rs` sert de modèle).
- **luciepc, `~/git_workspaces/archi/01-12-2026-g0`** (cible `delais-g0c`, script `archi-lot-g0.sh`) : la passe de
  `witness-hosts-close-2`, voir plus haut.
- **luciepc, `~/git_workspaces/archi/22-11-2026-passes-3`** (cible `delais-3-nav`, script `archi-lot.sh`) et
  **`~/git_workspaces/archi/21-11-2026-passes-v1`** (cible `delais-v1-2`, script `archi-lot-v1.sh`) : libres.
- Mes scripts de passe lisent désormais la lib épinglée (`head -1 ~/.cache/rag3weaver-build/lib-des-passes`) ; un
  script neuf qui prend `courant` est refusé par le verrou du poste.

## Décisions attendues

- **La cible `delais-c`** (7,3 Go, luciepc) : une quarantaine de scripts la nomment ; je l'ai gardée, faute de savoir
  si d'autres sessions s'en servent.
- **`~/git_workspaces/archi/21-11-2026-compteur-de-banc`** (tablette) : un petit dépôt (`main`), non poussé ; gardé.

## Tickets

- **À fermer à la reprise** (corrigés aujourd'hui, pas encore fermés) : le registre partagé par les témoins
  (`ledger-per-host-4`) ; « relancer l'agent quand son compte rendu ment » (`claim-relaunch`) ; la première moitié de
  « une négation relance le pas » (`claim-negation` ; la seconde, le fil qui efface son début, est à ED) ; les bases
  ouvertes des témoins d'équipier (`witness-hosts-close-2`, une fois posé).
- **Ouverts, pour archi** : l'entrée publique et ses trois bornes ; l'édition qui retire des lignes hors de sa cible ;
  les images au-delà de la réduction ; et la liste des tickets plus anciens de `docs/rag3weaver-archi/tickets/`.
