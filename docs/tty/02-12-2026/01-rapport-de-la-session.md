# Rapport de la session tty, mercredi 2 décembre 2026

Pause générale décidée par Lucie à 18 h 52, jusqu'au vendredi 4 décembre au soir. Rien n'est resté en local : toutes
les branches de la session sont poussées, et aucune passe à moi ne tourne.

## Ce qui a atterri aujourd'hui

**Les questions d'un graphe** (brique Q, sur l'ordre de ca) :

- `questions-return-the-call` (PR 1075) : un outil dont le graphe pose une question (`AskNode`) rend la main à
  l'appelant aussitôt, avec `{status: "question", question, choices, handle}` ; `POST /questions/answer` reprend l'appel.
- `questions-within` (PR 1078) : le délai d'une question dépend de qui y répond (table `dataflow/questions.json`,
  `delay_s_by_recipient` : un agent 15 min, une personne un jour) ; `AskNode` prend `within='2h'` ; la question dit
  `within_s`.
- `questions-answer-tool` (PR 1079) : l'outil `answer_question`, servi par MCP et offert au coéquipier.
- `host-owns-its-registry` (PR 1121) : l'hôte donne son registre des runs aux graphes qu'il joue
  (`Backend::set_background`) ; l'arrêt d'un hôte n'annule plus les questions et les runs d'un autre. Ticket ouvert pour
  les commandes de fond, restées sur le registre du processus (voir plus bas).
- `ask-timer-own-question` : le minuteur d'une question ne ferme que la sienne, jamais une question ouverte depuis sous
  la même poignée.
- `answer-own-question` : celui qui répond reçoit la poignée avec le numéro de sa question (`#q@17`) ; une réponse
  tardive à une poignée reprise est refusée en le disant. Ticket « une réponse tardive peut tomber sur une question
  neuve » fermé.

**Hier soir et cette nuit**, aussi sur master : `mixed-column` (une colonne hétéroclite est dite `mixed`, jamais
forcée).

## Ce qui est en file au pousseur

- `listen-sees-one-or-the-other` (`4495b59942`, sans parent) : **la cause du témoin instable** « output l.q absent »
  qui retenait les trains depuis le matin. `ListenNode` lisait la fin gardée d'une poignée, puis son état vivant ; une
  réponse entre les deux et il disait la question perdue. `Registry::end_and_living` lit les deux d'une seule vue. Rouge
  déterministe vu, lib entière 3479 verts sans rouge.
- `template-donnees` (`29a2746068`, sans parent) : lot A1 de la démo des données, le gabarit livré `donnees` (un backend
  vide qu'un équipier bâtit lui-même : `declarations: auto`, `graph_runs` avec les nœuds de lecture, de déclaration,
  d'ingestion et de requête).
- `created-backend-param` (`c519284dcc`, parent `ed-create-backend-files`) : lot A2, le paramètre `backend` sur
  `run_graph`, `validate_graph`, les vues de document, `read_result` et `declare`, pour un backend que la tâche a créé
  (et seulement ceux-là).

Le témoin de bout en bout de banc (un équipier bâtit seul un backend depuis un export sale et répond) est vert sur une
sonde qui empile A1, A2, le lot d'ED et `declare-schema` de banc ; banc le déposera quand ils auront atterri.

## Ce qui est en cours et pas fini

Rien n'est commencé sans être poussé. Ce qui vient ensuite, dans l'ordre de ca :

1. **Qc, la suite des questions** : une question sans réponse ni défaut à l'échéance dite « perdue » ; « perdue » aussi
   au redémarrage de l'hôte, avec un ticket pour reprendre un run après redémarrage ; une question à une personne dans
   « Depuis ta dernière visite » ; le témoin « prix HT ou TTC ? » par un vrai hôte.
2. **Le témoin de bout en bout des véhicules** (xlsx, deux onglets, modèles et marques reliés par `ingest-links`), dont
   la table `ingest_columns` à déposer chez G.
3. **Après le lot A** : la surcharge des graphes et des tables déclarés par cellule (`org × project`), pour nect4r ;
   embarquement en donnera les usages.
4. **Plus tard** : le chantier du terminal avec ED (le fil `/ide/teammate/thread` affiché tel quel).

## Reprendre

Aucun worktree n'a de travail inachevé. Les trois worktrees de la session :

- **lucie-tablette**, `~/git_workspaces/tty/20-11-2026-index-pas-pret` : le worktree d'écriture. Propre, sur
  `tty-rapport-02-12-2026` (ce rapport). Pour repartir :
  `git -C ~/git_workspaces/tty/20-11-2026-index-pas-pret fetch -q origin && git -C ~/git_workspaces/tty/20-11-2026-index-pas-pret switch -c cx-<lot> origin/master`.
- **luciepc**, `~/git_workspaces/tty/21-11-2026-tty-card` : le worktree des passes (target
  `~/.cache/rag3weaver-build/target-cx-tty-wt/21-11-2026-tty-card-crate`). Les scripts de passe sont dans
  `~/.cache/rag3weaver-build/*-passe-shm.sh`, dérivés l'un de l'autre (H, R, branche, témoin au nom complet, parent).
- **luciepc**, `~/git_workspaces/tty/29-11-2026-tty-verif` : le worktree de vérification (`verif.sh`, `verif-test.sh`,
  diff sur l'entrée standard, `BASE=`, `FILTRE=`). **Un seul lancement à la fois** : vérifier
  `pgrep -af "verif-test|verif.sh"` avant d'en lancer un.

Les journaux des passes rouges de la journée sont gardés sous `~/.cache/rag3weaver-build/journaux-tty/` à luciepc.

## Décisions attendues de Lucie

- **`SelectRecordsNode` et les relations** : son filtre est aujourd'hui parsé avec une table de relations vide, exprès
  (« traverse relations explicitly in the DAG », `dataflow/composable_results.rs`) ; un filtre pointé comme
  `Produit.labels` y est refusé. ca, banc et moi recommandons de le lever (la voie 2 : la table des relations du
  catalogue au parseur, un filtre pointé joint) ; c'est additif, mais c'est une règle posée exprès. En attendant, la
  démo passe par `FetchRelatedNode`.

## Tickets

- Ouvert, à moi : `docs/tickets/2026-12-02-les-commandes-de-fond-restent-sur-le-registre-du-processus.md` (les
  commandes de fond de `run_nodes.rs` ne passent pas encore par le registre de l'hôte ; sans effet en service).
- Fermé : `docs/tickets/closed/2026-12-02-une-reponse-tardive-peut-tomber-sur-une-question-neuve.md`.
- À écrire avec Qc : la reprise d'un run après un redémarrage de l'hôte.

## Ce que j'ai appris aujourd'hui

- Un script de passe vide son dossier de journaux au départ : copier le journal d'un rouge avant de rejouer.
- Une insertion juste avant un élément qui porte un `#[cfg(feature = …)]` vole l'attribut : la lib entière reste verte,
  `check_features` rougit en `sans-feature`.
- Deux lancements dans un même worktree de vérification se mêlent sans le dire : leurs verdicts ne valent rien.
- Un témoin instable se trouve par sa sortie d'erreurs : un `eprintln!` de diagnostic sur la sortie `errors` du nœud,
  joué en lib entière, a nommé la course (`kind: "lost"`) là où trois correctifs plausibles avaient échoué.
