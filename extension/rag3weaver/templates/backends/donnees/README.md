# Backend déclaratif : données

Un backend vide, qu'un agent bâtit lui-même à partir d'un export (classeur, CSV) : il le lit, en profile les colonnes,
déclare ses entités et ses relations, écrit ses tables de règles, joue l'ingestion et répond aux questions, par ses
propres graphes Mermaid (`run_graph`, `validate_graph`).

- `graph_runs` : les nœuds permis aux graphes de l'agent — lecture et profil des documents, tables, déclarations
  (`DeclareEntityNode`, `DeclareRelationNode`), ingestion, sélection et traversée des relations, tour d'agent.
- `declarations: auto` : l'agent applique ses déclarations lui-même ; une entité ou une relation déclarée par graphe
  s'écrit sous `entities/` ou `relations/` et suit la règle d'évolution (rien de peuplé ne se perd).
- `files/` : la frontière des fichiers par défaut ; l'export y est copié à la création du backend.

Créé par `create_backend {template: "donnees", name: "…"}`. Le modèle d'embarquement est celui du carnet (`bge-m3`,
1024 dimensions), servi par `RAG3WEAVER_SERVICE_EMBED`.
