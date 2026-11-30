# Un document lu revient entier à l'agent : aucune vue bornée d'un tableur

- **État** : ouvert (30 novembre 2026, écrit par G)
- **Pour** : G (optimiseur), avec l'étude des formats bureautiques
- **Famille** : produit (rag3weaver : les nœuds de documents, `run_graph`)
- **Gravité** : moyenne, latente. Pas en service : aucun manifeste livré n'ouvre `graph_runs`. Dès qu'un manifeste y met
  `ReadDocumentNode`, un agent peut recevoir un tableur entier dans sa sortie, ce que la règle de Lucie interdit (« jamais
  un agent ne lit un xlsx en recevant tout dans sa sortie, ça fait exploser les coûts »).
- **Atteignable en service** : non aujourd'hui ; oui dès qu'un manifeste déclare `graph_runs` avec ce nœud
- **Touche rag3weaver** : oui (`src/dataflow/document_nodes.rs`, `src/backend.rs` `run_graph`)

## Ce que c'est

`ReadDocumentNode` rend le document en une seule valeur, sur son port `document` : toutes les feuilles, leurs cellules
typées, leurs lignes et leurs régions fusionnées. C'est juste dans un graphe, où la valeur passe de nœud en nœud sans
passer par le modèle. Mais un agent qui compose un graphe libre et le joue par `run_graph` peut prendre ce port pour
résultat : `run_graph` rend alors le résultat tel quel (`"result": …`). La seule borne est celle de la conversation
(`max_tool_output_bytes`, dans `chat.rs`), qui **tronque** la sortie au lieu d'offrir une vue : l'agent paie la sortie
jusqu'au plafond, et ce qu'il lit est coupé au hasard.

Aucun outil d'agent n'enveloppe aujourd'hui `ReadDocumentNode`, et aucun manifeste livré ne déclare `graph_runs`.

## Ce qu'il faut

Des **vues bornées** d'un document pour l'agent, à la manière de l'API de Google Sheets, sans ingestion :

1. `describe` : les feuilles, leurs dimensions, l'en-tête et le type deviné de chaque colonne, quelques lignes d'exemple
   (le profil de `ProfileColumnsNode`) ;
2. **une plage** (`A1:F20`, ou des lignes `[début, fin)` et des colonnes choisies), plafonnée par une table déclarée
   (par exemple 200 cellules ou 50 lignes par appel), avec « il en reste N » ;
3. **une recherche dans le fichier** : les lignes dont une colonne vaut ou contient X, paginées ;
4. pour un document texte : le plan (titres, sections, tableaux, pages), puis une section ou une page à la fois.

Et une garde : le résultat d'un graphe joué par un agent qui contient un document entier est refusé au profit de ces vues.
Les lots sont dans l'étude des formats bureautiques (`docs/optimiseur/30-11-2026/`).
