# Rapport de la session lucivy — 2 décembre 2026, avant la pause

Pause générale décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 décembre au soir. Rien ne reste en
local : tout est commité et poussé, les worktrees non propres sur des branches `wip-…`.

## Ce qui a atterri

- **lucivy 4.6.0 publiée** (au mot de Lucie, tag `v4.6.0` le 2 décembre à 12 h 11 sur `main` d14215e ; crates.io, npm,
  npm wasm et PyPI). Contenu :
  - moins d'écritures par petit commit : un fragment sans document n'écrit rien (son état à `g` est son méta de
    **plancher**), `.managed.json` rendu durable une fois par commit. Mesuré en A/B alterné sur une copie de l'index de
    rag3db : commit −48 %, fsync −47 à −67 %, fichiers à rendre durables −20 à −23 % ;
  - `ShardedHandle::discard_uncommitted()`, `lucivy_core::tagged::tagged_generations_at(path)`, la porte de test
    `tagged::before_commit` (demandés par recherche pour ses reprises) ;
  - quatre défauts trouvés avant la sortie et corrigés, chacun avec son témoin rouge puis vert : l'index rouvert vide
    après `revert_to` (un commit hors génération effaçait le drapeau `written`, PR #71) ; la course du ramasse-miettes
    sur `generations.json` (8 rouges sur 20 avant, 0 après, PR #72) ; `min_lucivy` non relevé au retour arrière ;
    l'écrivain recréé qui reprenait son verrou, `LockBusy` sous un enfant forké, présent en 4.5.1 (PR #73) ;
  - aller simple : un index étiqueté touché par la 4.6 dit `min_lucivy` 4.6.0, une lucivy 4.5 le refuse.
  - recherche a validé chaque rev sur sa lib entière, ses deux e2e de mort et le contrat des transactions ; elle passe
    rag3weaver en 4.6.0 de son côté.
- **Tickets déposés et atterris** : `lucivy-ticket-close-apres-echec`, `lucivy-ticket-blocage-temoin-course` (et sa
  suite), `lucivy-ticket-verrou-ecrivain`.
- **Ménage** (demande de Lucie) : 11 worktrees et `target-lucivy-session` (61 Gio) retirés à luciepc (65 → 118 Gio
  libres), 17 worktrees retirés sur la tablette.
- **Mesures rendues** : la mémoire d'une base par tenant — lucivy n'explique qu'environ 4,4 Mio des ~87 Mio par base
  (2,9 avec un seul fil d'écriture ; vingt index vides : 3,7 Mio en tout), le reste est hors de lucivy (embarquement
  découpe) ; la page de lucivy sur le site (sharding, fédéré, distribué) relue juste contre le code de v4.6.0.

## En file au pousseur

- **`red-then-green`** (kind scripts, ec3feb4055, branche `rouge-puis-vert`) : `tools/poste/red-then-green.sh` et son
  banc `tools/poste/test_red_then_green.sh` (9 cas verts, rouge contre un script vide), la règle dans
  `docs/procedures/push-d-un-lot.md` (une passe se fige sur un SHA ; témoins poussés, rouge sur leur SHA, correctif
  poussé aussitôt ; rien ne dort en local) et la ligne de nouveautés. c7 l'annoncera à l'atterrissage. Que le pousseur
  exige l'attestation pour un lot de correctif est une seconde étape, à la décision de c7.

## En cours, pas fini

- **L'écrivain paresseux et le budget déclaré** (lot validé par c7 ; pas de version pour lui seul). Branche lucivy
  `lazy-writer-and-budget` : témoins 999010e (rouges sur leur SHA : champ inconnu), correctif 54a7cf4 (`lazy_writer`,
  `writer_threads`, `writer_heap` dans `SchemaConfig`, `LucivyHandle::ensure_writer()` aux endroits qui écrivent).
  **Verdict à la tête : rouge.** `a_writer_budget_declared_per_index_is_used` passe ;
  `a_lazy_writer_is_born_at_the_first_write` échoue à la réouverture : « reopened: still lazy, no lock » — après
  `ShardedHandle::open`, un fragment tient encore `.lucivy-writer.lock`. À chercher : quel chemin de l'ouverture d'un
  `ShardedHandle` (ou de `open_shard_handle`) fait naître un écrivain, ou lit une config sans `lazy_writer`. La suite
  complète de lucivy-core n'a pas été jouée (passe arrêtée par `pstree` pour la pause).
- **Le logo dans le README** (choix de Lucie) : PR lucivy #74, branche `readme-logo` 5df0273, `assets/logo.png`
  (512 px, 155 Kio) et `assets/logo-1254.png`, `assets/` hors du paquet crates.io. CI : 21 verts sur 22, le dernier en
  cours à la pause (les runners macOS de GitHub manquent souvent ; relancer les jobs `cancelled` à 0 étape). Fusion
  dès le 22/22, pas de version pour lui seul.
- **Les commits lents signalés par G** (`etude-bureautique`) : pas commencé. À isoler machine calme, 4.5.1 contre 4.6.0,
  avec les chronos de la branche `wip-commit-timing-instrumentation`.

## Reprendre

**Tablette** (`~/git_workspaces/lucivy-session/`) :
- `02-12-2026-lucivy-ecrivain-paresseux` — dépôt lucivy, branche `lazy-writer-and-budget`, poussée à 54a7cf4.
  `git -C ~/git_workspaces/lucivy-session/02-12-2026-lucivy-ecrivain-paresseux pull` ; jouer
  `cargo test -p lucivy-core --test test_lazy_writer` (à luciepc, sous `poste cpu`) ; chercher la naissance de
  l'écrivain à l'ouverture ; puis la suite de lucivy-core, clippy, une PR, `main` vert.
- `02-12-2026-lucivy-logo` — dépôt lucivy, branche `readme-logo`, 5df0273, PR #74 : `gh pr checks 74 -R
  L-Defraiteur/lucivy` (depuis luciepc, avec la garde `gh api user` = L-Defraiteur), relancer les jobs sans machine,
  fusionner au 22/22.
- `02-12-2026-rouge-puis-vert` — dépôt rag3db, branche `rouge-puis-vert`, ec3feb4055, en file : à retirer quand le lot
  `red-then-green` aura atterri.
- `19-11-2026-docs` — dépôt rag3db, mon worktree de tickets (branche du dernier dépôt de docs) ; à garder.
- `21-11-2026-generations-avant` — dépôt rag3db, branche `wip-generations-avant-tablette`, c036e60866 : la variante
  « avant » des e2e de génération, d'une mesure close ; à retirer si personne n'en veut.

**luciepc** (`~/git_workspaces/lucivy-session/`) :
- `02-12-2026-lucivy-ecrivain-paresseux` — détaché sur 54a7cf4 ; scripts et journaux dans
  `~/.cache/rag3weaver-build/lucivy-paresseux/`.
- `19-11-2026-mesures` — dépôt lucivy, branche `wip-dictionary-composition`, 119a5a70 : `test_dictionary_composition.rs`,
  jamais commité auparavant, non joué ; à lire avant de décider.
- `21-11-2026-generations-avant` — dépôt rag3db, branche `wip-generations-avant-luciepc`, cda9266df2.
- `30-11-2026-mesure-commit` — dépôt lucivy, branche `wip-commit-timing-instrumentation`, 7b68be48 : lucivy 4.5.1 et
  les chronos `LUCIVY_COMMIT_TIMING` ; sert à isoler les commits lents de G.
- Sondes : `~/.cache/rag3weaver-build/lucivy-memoire/` (mémoire par base), `lucivy-mesure-commit/` (commit d'un
  document), `lucivy-compat/` (index de 4.5.1), `lucivy-gc/` (course et blocage, `gdb.sh`).

## Décisions attendues

- De **c7** : que le pousseur exige l'attestation `red-then-green` pour un lot de correctif (seconde étape) ; à qui
  appartiennent `lucivy-bm25-migration`, `lucivy-corpus`, `lucivy-flou`, `lucivy-index-rouge-pour-hotfixs` dans
  `~/.cache/rag3weaver-build/` à luciepc (G les classe).
- De **Lucie** : rien en attente ; la prochaine version de lucivy (le logo, l'écrivain paresseux) se publiera à son mot.

## Tickets ouverts

- `docs/lucivy/tickets/2026-12-02-lockbusy-au-revert-par-un-enfant-forke.md` — corrigé en 4.6.0 ; à fermer quand
  rag3weaver aura atterri en 4.6.0.
- `docs/lucivy/tickets/2026-12-01-blocage-rare-du-temoin-de-course-des-fusions.md` — ouvert ; 40 sur 40 verts sous `gdb`
  en 4.5.1, les blocages venus en séries ; relever les piles à la prochaine série.
- `docs/lucivy/tickets/2026-11-30-close-apres-un-commit-etiquete-en-echec.md` — ouvert côté lucivy ; recherche a corrigé
  le chemin de l'hôte (`discard_uncommitted` puis `revert_to`) ; le correctif lucivy (`close()` qui ne re-committe pas
  un fragment en avance de la racine) reste à faire.
- `docs/lucivy/tickets/2026-11-22-le-temoin-de-close-ne-rougit-pas-sur-l-ancien-code.md` — ouvert.
- Le ticket « la fermeture d'un index étiqueté perd sa génération » est corrigé depuis 4.4.1 et reste à fermer.
- À corriger aussi : la page 03 « le sens du score négatif » (sur v3, le palier compte des fautes vérifiées).
