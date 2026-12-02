# Session mémoire : rapport du 2 décembre 2026 (pause générale)

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir. Ce rapport dit où en
est la session mémoire, et comment reprendre chaque chantier inachevé.

## Ce qui a atterri depuis le 23 novembre

- **Le rappel automatique d'un tour**, `recall_for_request` en mode direct, avec ses quatre étages :
  - les tours des fenêtres résumées du fil ;
  - les tours de l'agent dans ses autres conversations (`memoire-own-turns`, PR 746) ;
  - les apports L1 ;
  - les fiches.

  Le seuil est la similarité dense, `min_similarity` à 0,5. Ce n'est mesuré que sur une base : le banc doit le régler.
  archi le branche par `at_turn_start.mmd` (PR 737).
- `memoire-turn-dense` : `Turn` est dense par défaut, et `put_turn` garde `line_id`.
- `memoire-node-timings` (PR 712) : la réponse de tout outil porte `metadata.timings_ms`, hors du texte du modèle.
- `memoire-caller` (PR 716) : un script qui déclare `caller` reçoit la clé de l'agent de l'appel, et `search_turns`
  filtre par `author` et `swarm`.
- `memoire-cards-author` (PR 719) : la recherche structurée livrée prend `author` et `swarm`.
- `memoire-cited-graphs` : un graphe cité et son Plan se lisent près de leur gabarit.
- `memoire-busy-slot-transient` : un backend occupé se dit transitoire.
- `memoire-fts-unbuffered` (PR 650) : une mise à jour défaite après redémarrage rend son plein texte.
- **Aujourd'hui**, `memoire-fts-after-restart` (PR 1129) : le garde-témoin `put_fiche` après redémarrage. À sa repose,
  il a fallu corriger mon commit d'origine du 23 novembre, qui ôtait la déclaration de `tool_answers` dans
  `e2e_archiviste.rs`. Ce commit n'a jamais atteint master.

## En file au pousseur

Rien.

## En cours, pas fini

- **Le ticket « un tour écrit avant le signal dense n'a pas de vecteur »**, corrigé sur la branche
  `cx-memoire-turn-backfill-r2` (d6990b6ec5), non déposé.
  - **La cause, établie par une sonde de la base** : le chunk de l'ancien tour existe, mais la colonne du modèle courant
    y est vide. Le compte de la dette d'embarquement (`noter_la_dette_du_modele_courant`) ne court qu'à l'ouverture,
    avant l'enregistrement des entités, donc la porte du rattrapage ne s'ouvrait jamais.
  - **Le correctif** : `note_the_debt_of_the_entity`, le même compte à l'enregistrement d'une entité à signal
    vectoriel. Le ticket est fermé dans le lot.
  - **Les passes** :
    - suites e2e_archiviste 76 et e2e_memoire_modele vertes, `CHECK_FEATURES VERT 8/8` sur la tête exacte ;
    - la lib entière a eu 8 rouges sous charge (des tests de l'équipier et des worktrees à 120 s) ;
    - ces 8 tests, rejoués seuls, sont verts sur la branche **et** sur master (8/8, 32 s) ;
    - la seconde lib entière, rejouée sur la même tête et finie à 19 h 04, est **verte : 3481, 0 échec**.
  - **Le lot est donc vert partout.** Il n'a pas été déposé, parce que la pause interdit tout dépôt neuf.
- **Les champs `Secret` chiffrés** (M1 à M5) : la forme est accordée avec t0w3r-main, mais rien n'est codé ni branché.
  Le plan de t0w3r cite ces lots : `docs/t0w3r/02-12-2026/04-l-admin-et-le-coffre.md`. La forme convenue :
  - le chiffrement : XChaCha20-Poly1305 par la crate `chacha20poly1305` (pas `ring`) ;
  - `Envelope::seal/open` sous une clé de données fournie par l'appelant ;
  - un trait `KeyWrapper` : d'abord un fichier en mode 0600 lu par `RAG3WEAVER_MASTER_KEY_FILE`, plus tard
    systemd-creds ;
  - le type de champ `{"type": "secret"}`, qui garde une enveloppe `{v, key_id, nonce, dek_wrapped, ciphertext}` ;
  - les poignées `secret://…` avec last4, et un trait `HandleSource` par préfixe, que le coffre utilise aussi ;
  - la relecture des retours par fenêtres de k = min(12, longueur/2) caractères ;
  - le HMAC exposé, sous une clé dérivée ;
  - un audit commun, avec `scope` et `purpose`.

## Reprendre

### Le ticket du tour sans vecteur

- **Où** : la tablette, `~/git_workspaces/memoire/01-12-2026-turn-backfill`, branche `cx-memoire-turn-backfill-r2`.
- **Dernier commit poussé** : d6990b6ec593f6257126b3fbcb753571222b6ba2.
- **Les passes à luciepc** : l'arbre `~/git_workspaces/rag3db-p1r-96`, et les scripts `lot-96.sh`, `suites-96.sh`,
  `lib-96.sh` et `attester-96.sh` dans `~/.cache/rag3weaver-build/`.
- **La lib** : celle que `poste` nomme, pas `courant`, qui retarde. Épinglée le 2 décembre : 2589c50f6b.
- **Pour continuer** :
  1. la lib est verte sur d6990b6ec5 (`~/.cache/rag3weaver-build/backfill-lib2-lib96.log`), et l'attestation de cette tête
     est `~/.cache/rag3weaver-build/attest-backfill-r2.log` (`CHECK_FEATURES VERT 8/8`) ;
  2. si master a bougé, reposer la branche par cherry-pick sous un nouveau nom, puis rejouer
     `lot-96.sh <nom> <branche> <lib> e2e_archiviste e2e_memoire_modele` et l'attestation ;
  3. contrôler les messages (aucun nom de session ni d'IA), l'absence d'identifiant français neuf et l'absence de
     conflit (`git merge-tree`) ;
  4. déposer : `pusher.sh enqueue memoire-turn-backfill <branche> <tête> rust
     a_turn_written_before_the_vector_signal_is_found_by_it_under_strict_consistency e2e_archiviste
     e2e_memoire_modele,e2e_lectures,e2e_demon_hote - mémoire`, avec `CHECK_FEATURES_LOG` pointant l'attestation de la
     tête.

### Les champs Secret (M1)

- Pas de worktree.
- **Pour commencer** : une branche `cx-memoire-secret-fields` depuis master. Le témoin rouge d'abord : un champ secret
  écrit puis relu rend une poignée et jamais la valeur, et sans clé maîtresse l'écriture est refusée. Ensuite
  `Envelope`, puis `KeyWrapper` par fichier.
- Prévenir t0w3r-main au dépôt de M1.

## Décisions attendues de Lucie

Aucune décision bloquante. À savoir :
- le seuil du rappel automatique (`min_similarity`) attend le banc d'archi ;
- `prepare_recall` (le petit modèle qui prépare la recherche) attend la mesure du mode direct.

## Tickets

- **Fermé dans le lot en cours, non atterri** : `2026-11-23-un-tour-ecrit-avant-le-signal-dense-n-a-pas-de-vecteur`
  (`cx-memoire-turn-backfill-r2`). Sur master, il reste ouvert jusqu'à l'atterrissage de ce lot.
- Aucun autre ticket ouvert de la session.

## Ce qui reste ensuite, dans l'ordre convenu avec c7

1. Déposer le ticket du tour sans vecteur.
2. Les champs Secret, de M1 à M5.
3. `prepare_recall`.
4. `weights.own`, seulement si le banc le demande.
5. Le reste de la file : le filtre de secrets à deux étages, `record_fork`, les noms lisibles et les liens des
   miroirs, la garde de `put_fiche`, la clé de session MCP, puis Authorization.
