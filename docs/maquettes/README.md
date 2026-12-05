# Les maquettes des produits

## Ce que c'est

Ce sont les **maquettes de design** des trois produits de Luciform Research, faites avec Lucie et publiées comme
artefacts « Design » sur claude.ai. Elles fixent **à quoi les produits doivent ressembler et ce qu'ils montrent**.
Ce ne sont pas des fronts servis : les vrais fronts sont décrits dans
`docs/orchestration/02-12-2026/04-les-fronts-et-les-maquettes.md`.

Les sessions s'en servent comme **référence** : quand elles bâtissent un écran, elles reprennent la mise en page, les
textes, les couleurs et le vocabulaire de la maquette, et disent ce qui diffère. Une décision de Lucie qui change un
écran se reporte dans la maquette (et dans le dépôt quand elle a été copiée).

## Le format des fichiers

- **`*.dc.html`** : une page de la maquette. C'est du HTML avec du JSX et du CSS dans un même fichier ; les
  `{{…}}` sont des valeurs de données d'exemple. Ils ne s'ouvrent pas tels quels dans un navigateur : ils se lisent
  comme une spécification visuelle (structure, textes, styles).
- **`canvas.json`** : l'ordre et la disposition des pages sur la toile de l'artefact.
- Les URL **`/_blob/<id>`** sont des fichiers rangés dans l'artefact (polices Fontsource 5.3.0 sous OFL, logos) ;
  hors de claude.ai elles ne se chargent pas. Les logos sont dans `extension/rag3weaver/visions/logos/`.
- Copiés le 2 décembre 2026, depuis les sources de la dernière publication de chaque artefact.

## La ruche (`ruche/`) : l'IDE de rag3weaver

Artefact « La ruche rag3weaver » (ancien compte de Lucie, partagé). En français. Le leitmotiv : devenir l'esprit de
la ruche, commander des essaims d'agents et tout comprendre.

| Page | Ce qu'elle montre |
|---|---|
| `Accueil` | le tableau des tâches de l'équipe (À faire, En cours, À relire, Prêt à merger), « Attend ton oui » (ce qui attend l'humain), les équipes, le fil |
| `Fil` | une tâche : son ticket, ce que le lot touche, les tickets liés, la conversation avec l'agent (exemple : ingérer un catalogue xlsx) |
| `Workflows` | comment travaillent tes agents : les graphes déclarés qui mènent le travail |
| `Agent` | un tour de l'agent, nœud par nœud ; ajouter une étape, choisir un modèle par nœud |
| `Revue` | la boucle revue, correctifs, re-revue, puis l'agent de merge, qui tourne seule ; le graphe et sa déclaration |
| `Merge` | une PR prête à merger, avec l'agent de merge |
| `Matin` | « tes agents ont travaillé toute la nuit » : le rapport du matin, ce qui attend ton oui, ce que l'équipe a appris |
| `Archiviste` | l'archiviste qui range chaque conversation en fiches de mémoire, et propose de modifier son propre graphe |
| `Dispatch` | chaque ticket trouve son agent : dépendances, priorité, affinité, capacité |
| `Mails` | les mails des clients deviennent des tickets, avec une réponse proposée |

Ce qui est bâti : l'IDE (`extension/rag3weaver/ui/ide/`), d'abord l'accueil, le fil et la revue ; le reste suit.

## nect4r (`nect4r/`) : passerelle d'inférence et facturation

Artefact https://claude.ai/artifact/64Ptb1PiQJaazYLXNhBJK2 (version 8). En anglais (le produit est anglais par
défaut, français en second ; sélecteur de langue dans la maquette). Aussi dans le dépôt nect4r, `design/console/`.

| Page | Ce qu'elle montre |
|---|---|
| `Overview` | l'accueil de la console (ajouté le 5 déc., depuis `design/console/` du dépôt nect4r, désormais la référence) : les deux compteurs jamais additionnés, ce qui demande une action (clients en pause ou bas, clés qui expirent sous 7 jours, services à plus de 80 %), trois chiffres |
| `Main` | la page d'accueil du produit : « A nectar for you to retrieve », inférence simple avec des bonus jamais imposés, chaque appel d'outil chronométré, les prix |
| `Access` | les clés : trois sortes (**Admin**, **Service**, **Customer**), la politique d'une clé, qui peut faire quoi, créer une clé |
| `Usage` | l'usage et la facturation : **deux compteurs jamais additionnés** (« Your usage » et « Your customers' usage »), par groupe, le coût de chaque tâche, les factures |
| `Customers` | **les clients de nos clients** : la liste, le détail d'un client, ses crédits, la **recharge automatique**, le catalogue du client, comment ses clients paient (Stripe Connect, son propre système par l'API, virement), notre commission |
| `Trace` | les sessions et leur trace, appel par appel |
| `Tools` | les outils MCP (marqués « soon ») : serveurs, outils déclarés comme graphes, appels longs en tâches, webhooks |

Décisions reportées : bandeau de consentement (événements produit éteints par défaut), navigation avec « Members &
roles · soon », « Audit log · soon », polices servies par le site (jamais Google Fonts), aucune adresse privée.

## t0w3r (`t0w3r/`) : l'infrastructure tenue par des agents

Artefact https://claude.ai/artifact/BqRmGojuV5igGmu8EFev7F (version 4). En anglais.

| Page | Ce qu'elle montre |
|---|---|
| `Main` | la page d'accueil : « Tell the tower what you need. It builds, and it keeps watch. », d'une idée à un environnement qui tourne sans écrire de YAML, chaque brique dans une seule déclaration, les prix |
| `Console` | la console : les environnements, « Ask the tower » (on demande en langage naturel), **le plan joué à blanc** avant tout changement (ce qui sera ajouté, modifié, laissé intact), le bouton d'accord, l'historique des déploiements avec **le retour en arrière** |

Pas encore de front : les plans sont dans `docs/t0w3r/02-12-2026/`.
