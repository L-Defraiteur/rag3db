# Rapport de session d'orchestration, 30 novembre (soir) et 1er décembre 2026

c7 (adresse `rag3db-c5`). Écrit le 1er décembre vers 20 h 45, contexte presque plein. Prolonge
`docs/orchestration/30-11-2026/01-rapport-de-la-session.md`.

## En un coup d'œil

- **~100 lots posés** (PR 910 à 1032). Le parcours de démo de l'IDE est presque entier sur master.
- **Le pousseur a gagné six gardes**, toutes de codeparsers : témoin déclaré vérifié au dépôt, effacement silencieux
  refusé, lignée gardée, pas unique, rejeux ×3 avant d'accuser (train et lot seul), contrôle du bundle de l'IDE.
- **Lucie a lancé** : la boucle de l'équipier en graphe (archi, G0 à G9), les produits nect4r et t0w3r (visions et
  maquettes), la brique PDF et les formats bureautiques (optimiseur).

## Sur master

- **IDE (ED)** : D0 (socle ruche), D1 « Lancer », D2 board en direct, D3 fil unique (markdown, noms, appels groupés,
  détails cachés sauf `?verbosite=tout`, défilement aimanté, progression), « Depuis ta dernière visite » réelle,
  instrumentation réseau des témoins et correctif des fils de l'hôte. Page Workflows sur les vrais graphes (banc).
- **Hôte et agent (archi)** : journal `GET /ide/journal` filtré par `thread.json`, rapport `POST /ide/rapport`, dépense
  par tâche, plafond d'essai (`templates/billing/trial.json`, éteint par défaut), réduction des images, règle de fin de
  tour (résumé, réponse courte, détail si utile ; filet (b) sans relance), `claim-relaunch` (compte rendu qui ment),
  correctif du filet (contrôle rouge d'avance, non conclu n'annule jamais), G0 (`LoopState`), G1 (`RepeatNode`).
- **Catalogue (tty)** : validate / dry-run / run graph, compte des modèles à vide, types `list`/`any`, résultats bornés
  (`agent_results.json`, poignée et `read_result`), `create_backend` (route et outil), `projects.json` et projet d'une
  tâche, `run_graph {graph}` (exécution unique), entités (7a fichiers, 7b évolution) et fichiers de relation (7d).
- **Documents (optimiseur)** : brique PDF complète (Typst, nœud, polices OFL, gabarit livre), frontière `file_access`,
  vues bornées des documents, format tableur et `WriteSpreadsheetNode`, type `mixed`.
- **Plein texte (recherche, lucivy)** : fsync parallèles, une synchronisation par écriture ; lucivy 4.5.1 publiée.
- **Témoins instables corrigés (codeparsers)** : scan au repos, hooks sans `~/.config`, budget du creux déclaré
  (`highlights.sparse_timeout_ms`), lecteurs sans horloge, mutex sans base gardée, `symbol_navigation` sans embarqueur.

## En file ou en cours au moment du rapport

- File : `ed-since-robust-witness`, `describe-highlights-budget`, `claim-negation` (négation dans les affirmations),
  `symbol-navigation-without-embedder`, `ticket-index-race-notes`.
- **ED** : thèmes (`ed-theme-derivation-5`), projets (`ed-hive-projets-10`), fil qui garde les pas en vol
  (`ed-thread-keeps-steps`), puis rebâtir l'hôte de démo sur master, jouer le parcours, écrire la page pas à pas, D4.
- **banc** : témoin de bout en bout de la démo (`banc/01-12-2026-temoin-demo-8`), derrière les projets.
- **archi** : G2 (`MailboxWaitNode`, `TurnGuardsNode`), puis registre par hôte (ticket), G3 à G9.
- **tty** : 7e `declare-nodes` (assouplissement validé : la règle d'évolution s'applique aussi aux fichiers édités à la
  main), 7f `ingest-links`, Qa/Qb/Qc (voie 1 des questions), témoin de bout en bout du catalogue ; puis `mixed` au profil.
- **optimiseur** : `read-more-formats`, `document-find-filters` (filtres typés, `readers.json`, sauts par colonne,
  `not_readable_as`, `empty`), `ods-writer`, puis format document, `tabulate-export`.
- **codeparsers** : les deux points du ticket de la garde (train qui bute : ne rendre que les lots en conflit ; voie des
  docs qui attend un train touchant le même fichier), cas restant d'`e2e_lectures`.
- **recherche** : correctif du `commit_tagged` en erreur (après commit, sur 4.5.1), puis passage à la 4.6.
- **lucivy** : 4.6.0 non publiée — course corrigée (PR #72), chasse d'un blocage rare (4.6 contre 4.5.1) ; l'aller
  simple `min_lucivy` 4.6.0 à rappeler à Lucie avant son mot.
- **embarquement** : étude des jeux de démo (Open Food Facts + Open Prices, Inside Airbnb sans photos, voitures ADEME,
  recettes), 2 000 produits diversifiés, sous `~/Documents/rag3weaver-demo-data/`.

## Décisions de Lucie (1er décembre)

- La boucle en graphe tout de suite (« sinon on ne peut pas prouver que nos workflows sont stylés »).
- Petites mains en réserve ; démo en agent direct. Deux modes déclarés (`engine`), sans « auto ».
- Réception : `Decide` sur `small` (genre, complexité, rapport demandé) ; rapport seulement si demandé ou travail non
  trivial ; un rapport explicitement demandé l'emporte.
- Un nœud de déclaration de relations, en plus des entités.
- Exécution unique d'un graphe déclaré par son nom.
- Formats : jamais un fichier entier pour un agent ; vues navigables ; colonne hétéroclite gardée en texte, filtrable
  en sautant ce qui ne se lit pas, sauts dits par colonne ; filtres `not_readable_as`, `empty` ; jamais de modèle pour
  normaliser un fichier non ingéré.
- Petites mesures dans un budget accordé : sans redemander (mémoire `petites-mesures-dans-le-budget-sans-demander`).
- Mesures : budget de banc 2 $, 1,91 $ dépensés (sondes du cache, filet) ; le filet ne coûte aucun appel quand le
  contrôle passe.
- Produits : **nect4r** (passerelle d'inférence, « A nectar for you to retrieve. »), **t0w3r** (infrastructure par
  agents) ; ordre des revenus nect4r → ruche → t0w3r ; tout est dans
  `extension/rag3weaver/visions/2026-11-30-les-couches-de-produits-et-les-formules.md` (logos, maquettes privées,
  IAM, sessions, trace, MCP sans édition de graphe, asynchrone et webhooks, prix à jour en CI, Stripe et Stripe
  Connect, catalogue de vente, état partagé façon redis, flux, intentions, secrets et règle de fuite par fenêtres).

## Leçons

- Empiler des ajouts sur un même fichier de docs : partir du lot précédent, ou de master au moment du dépôt (deux
  conflits de c7 ce jour, dont un qui a fait rendre un lot de codeparsers).
- Un témoin qui exige « rien depuis » sur un registre partagé est fragile (ticket du registre par hôte).
- Un lot qui recopie des dossiers depuis une vieille tête efface le travail des autres : la garde le refuse désormais.

## Pour reprendre

- Veille : `bash <scratchpad>/veille/poste2.sh` par Monitor toutes les 30 min.
- Pousseur : `ssh -T lucied@luciepc 'bash -s'`, `~/.cache/rag3weaver-build/pusher/{log,queue}.tsv`,
  `pusher.sh summary` (file, pas en cours, instables).
- Worktree de docs de c7 : `~/git_workspaces/c7/29-11-2026-docs-3`, une branche neuve par dépôt, partie de master.
