# Rapport de session d'orchestration, 29 et 30 novembre 2026

c7, session d'orchestration (nom d'adresse `rag3db-c5` depuis la réouverture du 30 au matin). Écrit le 30 novembre vers
13 h, contexte presque plein. Il prolonge `docs/orchestration/28-11-2026/01-rapport-de-la-journee.md`.

## En un coup d'œil

- **Environ 80 lots posés** par le pousseur entre le 29 au matin et le 30 à 13 h (PR 826 à 908).
- **Le pousseur a été bloqué deux fois par ses propres défauts**, corrigés le jour même : la vérification des tickets de
  master (29, 10 h 47 → 12 h 10) et la lenteur du disque de luciepc (29, ~21 h → 30, 03 h 15).
- **Quatre sessions de code actives** : tty (le catalogue xlsx), archi (le filet et `look`), everything declarative
  (l'IDE à la maquette), banc (les mesures, en attente du budget de Lucie).
- **Lucie a décidé** : Tiptap pour l'éditeur, les rendez-vous déclarés, la priorité machine, le contact par « @ », les
  fils à sujets, un salon natif ouvert par Matrix.

## Ce qui est posé

**Le catalogue xlsx (tty)**, partie 2 du ticket `docs/orchestration/tickets/2026-11-24-ingerer-un-catalogue-xlsx-en-composant-un-dag.md` :
- briques 1 à 4 : `docparsers` (calamine, MIT), `ReadDocumentNode`, `ProfileColumnsNode`, les fonctions de texte, de
  rapprochement et de lecture des scripts Rhai, `ReadTableNode` ;
- le nœud d'attente : `ListenNode` (`all`, `any`, `each`), sa garde dans les outils, `%% async_nodes`, l'annulation des
  perdants, la poignée réservée sous verrou ;
- la question d'un graphe : `AskNode`, sa pose dans la boîte d'une tâche (trois garde-fous), la clôture atomique ;
- brique 6 : les tables du backend, `WriteTableNode` (capacité déclarée, écriture en fin d'appel par `declare_set`) ;
- brique 9 : l'identité d'une valeur non textuelle (un défaut de perte silencieuse ; aucune base réelle touchée), le
  refus des doublons d'identifiant ;
- brique 8 : l'intervalle et `overlaps`, la date avec sa précision et l'heure ramenée au jour, le vocabulaire fermé à
  l'ingestion, le lien et la valeur d'origine, l'`enum` d'un schéma JSON comme vocabulaire ;
- brique 10a : `validate_graph`.

**Le filet et le pas (archi)**, vision `extension/rag3weaver/visions/2026-11-28-11h00-un-gros-modele-qui-decide-un-petit-qui-ecrit.md` :
- le ticket du pas clos : `view` ignoré dans un dossier sans vues, l'erreur répétée dite au pas suivant, plus de
  dépenses fantômes, la réservation au plus haut observé, le balisage DSML refusé ;
- le registre : `ledger-totals-across-machines` (les registres de toutes les machines additionnés) ;
- les sondes gardées : `probe-vertex-labels`, `probe-cache` (DeepSeek par Vertex), le champ de cache de DeepSeek ;
- le filet : l'instantané privé (D1), les vérifications par type de fichier (D2), le juge des modifications non
  annoncées (D3, éteint par défaut, `teammate.watch_changes`), la réapplication au « oui » (D3b), l'annonce
  `code_edit` (D4) ;
- L1 : `AgentTurnNode`, à la forme du ticket ACP, adaptateur `teammate` sur le rôle `small`.

**L'IDE (ED)** : l'index et l'enregistrement des instances, la route du board, le lecteur des tickets, l'état qui ne
fige plus (`state-never-hangs`), le témoin instable du chat corrigé (`chat-report-waits-the-step`, déposé, pas encore
posé à l'heure du rapport). Le reste est sur la branche de design `ed-hive-design` (voir plus bas).

**L'outillage (c7)** : `c7-pousseur-table-des-tickets` (PR 860), `c7-passes-en-memoire` (PR 874, `TMPDIR` sous
`/dev/shm` quand la mémoire le permet : la lib entière passe de 2 634 s à ~200 s).

## Les incidents, et ce qu'on en garde

1. **Le pousseur croyait master rouge** (29, 10 h 47) : sa vérification de master n'extrayait que `docs/` et le script,
   pas la table `templates/tickets/tickets.json`. Corrigé et installé à la main avec l'accord explicite de Lucie (le
   contrôle automatique avait d'abord refusé), puis posé.
2. **Le réordonnement de la file a mis un enfant devant son parent** (trois lots rendus) : ticket
   `2026-11-29-l-attente-sur-un-master-rouge-aux-tickets-met-un-enfant-devant-son-parent.md`.
3. **Le démon `sccache` pris pour un descendant laissé** : ticket du 29 ; un `sccache` durable tourne à luciepc
   (`SCCACHE_IDLE_TIMEOUT=0`, lancé par c7).
4. **Un rejeu sur un arbre identique échoue à la preuve de compilation** : ticket du 29.
5. **Le disque de luciepc** : un téléchargement Steam, puis les `fsync` de nos tests. Le TRIM était déjà bon
   (`nodiscard` et `fstrim` hebdomadaire ; Lucie en a relancé un). Contournement : les passes en mémoire.
6. **La bissection accuse le dernier lot sur un rouge instable** : plusieurs lots redéposés tels quels.
7. **Un fichier Rust `test_*.rs` joué avec bash** par le pousseur : ticket du 30.
8. **Un lot qui effaçait le travail des autres** (archi, `agent-turn-node-2`, recopie de dossiers depuis une vieille
   tête) : arrêté par chance au conflit ; ticket `2026-11-30-un-lot-peut-effacer-en-silence-ce-que-d-autres-lots-ont-pose.md`.

## Les mesures de modèles

| Modèle (rôle `large`) | 4 tâches de référence | Coût |
|---|---|---|
| Gemini 3.8 Flash | 2 corrigées, 1 juste, 1 voisine | 2,71 $ |
| DeepSeek V4.1 Flash (Vertex, réflexion `medium`) | 2 corrigées au bit près, 1 voisine, 1 édition destructrice | 0,90 $ |
| Gemini Flash-Lite | 0 exacte, 3 éditions fausses | 0,42 $ |

Dépensé sur les 3 € de Lucie pour DeepSeek : ~1,30 $. Premier appel DeepSeek le 29 à 08 h 49 : Lucie regardera sur sa
facture si le crédit Google for Startups le couvre. Les deux éditions destructrices de DeepSeek sont les cas du filet
(`~/.cache/rag3db-banc-notes/cas/`).

## Les visions et tickets écrits

- `visions/2026-11-28-11h00-…` : précisions du 29 (le gros sans outils bruts, le rapport en trois couches, reprendre
  d'avant le diff par le cache de préfixe ; citations vérifiées et filet ; l'instantané de fichiers est neuf).
- `visions/2026-11-30-le-travail-en-flux-les-rendez-vous-declares.md` : le travail en flux, les rendez-vous déclarés
  (cadences, échéances, urgence), « Depuis ta dernière visite » (le brut) et « Générer un rapport » (un rapport de
  réunion), la replanification du lundi (priorité humaine / priorité machine), le contact par « @ » de tête (auteur
  visible, « initié par », deux liens ancrés), les fils à sujets (le ticket comme sujet, « # » de tête, `#courant`,
  « Nouveau ticket »), un salon natif ouvert par Matrix.
- `tickets/2026-11-28-un-protocole-d-agent-et-ses-adaptateurs.md` : les règles de l'éditeur de l'agent relues, les
  formules d'usage, le nœud « un tour d'agent », le fil de conversation.

## L'IDE à la maquette (ED, branche `ed-hive-design`, pas encore déposée)

Visible sur le serveur à chaud d'ED (port 7992), devant un hôte jetable à luciepc (port 7991,
`RAG3WEAVER_DAEMON_IDLE_MIN=0`). Fait, en spécimens là où les données manquent :
- les composants partagés et la page `/ide/composants`, le thème `ruche` par défaut, le logo ;
- l'accueil pleine largeur (Projets à gauche, quatre colonnes, rang machine, épingles, pastilles de coin dans le flux,
  densités identiques au pixel près, aucune carte écrasée) ;
- Mémoire, Paramètres (rendez-vous réglables, replanification, capacités par équipe), « Depuis ta dernière visite »
  (journal brut) et « Générer un rapport », le fil d'un ticket, le contact par « @ » et « Pour toi » ;
- Tiptap 3.34.0 (MIT, cœur seulement) dans `Composer`, mode conversation et mode complet, trombone, collage, mentions.

Reste à faire : les fils à sujets, le « # » de tête et `#courant`, les planches de graphes (Agent, Archiviste, Dispatch,
Mails, Revue), Merge ; puis un seul lot avec ses témoins quand Lucie dira « c'est bon ». Règle de Lucie (mémoire
`design-d-abord-bientot-et-specimen`) : la maquette au plus près ; « spécimen » pour un contenu d'exemple, « bientôt »
seulement pour une action absente.

## En cours à la fin du rapport

- **tty** : 10b′ (l'ingestion par un port `records`), puis 10b (le jeu à vide, `dry_run` par fabrique avec un témoin
  d'inventaire), 10c, 10d (`create_backend`, rattaché au projet, jamais de suppression par un agent), puis le témoin de
  bout en bout du catalogue.
- **archi** : L2 `TurnTraceNode`, puis L3 (le rapport à schéma), L4 (`VerifyCitationsNode`), L5 (`look`), M0c, L6, L7.
- **ED** : les spécimens restants (ci-dessus), puis la fermeture du ticket du chat instable.
- **banc** : config isolée prête (DeepSeek, variantes avec et sans `watch_changes`), rien d'appelé.

## Ce qui attend Lucie

1. **Le budget des mesures de banc** (moins de 2 $) : les sondes du cache (M0a, M0b) et le coût du filet sur les quatre
   tâches.
2. **Le chemin MCP des questions d'un graphe** : la voie 1 (l'appel rend la main à la question), l'élicitation par-dessus.
3. **La brique 7** : une entité déclarée par un graphe dans `entities/<nom>.json`, évolution sans perte seulement.
4. **Le petit modèle de `look`** par défaut (DeepSeek, Flash-Lite ou local).
5. **Le plafond par tâche** (`task-spend-cap-4` d'archi) et **la réduction d'image** (la crate `image`), toujours en attente.
6. **L'export CSV d'une journée de facturation Google**, pour le rapprochement d'archi.
7. **Les démarches de Lucie hors du code** : suivies dans ses documents privés, hors du dépôt.
8. **luciepc** : le disque reste lent sous nos écritures, et la carte `card0` était occupée à 100 % sans processus ; un
   redémarrage quand ça l'arrange.

## Pour reprendre

- La veille du pousseur : `bash /tmp/claude-1000/-home-lucied-git-workspaces-rag3db/99bc8451-5a80-4913-b04c-3a03949a3931/scratchpad/veille/poste2.sh`
  (verdicts et files bloquées), relancée toutes les 30 minutes par Monitor.
- Le pousseur : `ssh -T lucied@luciepc 'bash -s'` (luciepc parle fish), journal
  `~/.cache/rag3weaver-build/pusher/log.tsv`, file `queue.tsv`, pause par le fichier `pusher/paused`.
- Les worktrees de docs de c7 : `~/git_workspaces/c7/29-11-2026-docs-3` (branches `c7/30-11-2026-docs-*`), un
  nouveau nom de branche par dépôt.
