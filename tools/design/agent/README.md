# Créer un design depuis un agent de la Ruche

Dans un projet qui contient le dossier `tools/design`, utilise le manifeste
`tools/design/agent/backend.json` pour la tâche. Ses deux entrées `tools` associent
les noms proposés à l’agent aux graphes Mermaid du même dossier. Le chat d’un
équipier obtient leurs définitions par `BackendTools` et leurs appels passent par
`Backend::call`. Ce manifeste réserve les écritures et les commandes du chat aux tâches.

**1. Appelle `save_design_draft`** avec les arguments suivants. L’ordre de
`pages` devient celui du canvas. Les positions et les dimensions sont en pixels.

```json
{
  "draft": {
    "name": "accueil",
    "title": "Accueil de la Ruche",
    "pages": [
      {
        "name": "Equipe.dc.html", "x": 0, "y": 0, "w": 800, "h": 600,
        "template": "<article><h1>{{titre}}</h1><a href='Votes.dc.html'>Voir les votes</a></article>",
        "renderVals": "return {titre: 'Équipe du matin'};"
      },
      {
        "name": "Votes.dc.html", "x": 840, "y": 0, "w": 480, "h": 600,
        "jsx": "class Component extends DCLogic { state = {n: 0}; render() { return <button onClick={() => this.setState({n: this.state.n + 1})}>Votes · {this.state.n}</button>; } }"
      }
    ]
  }
}
```

Le nom du dossier commence par une lettre minuscule ASCII ou un chiffre et
accepte aussi les tirets et les underscores, jusqu’à 64 caractères. Chaque
planche porte un nom local unique terminé par `.dc.html`. Pour une planche
`template`, `renderVals` est le corps de la méthode et vaut `return {};` par
défaut. Pour une planche `jsx`, donne la classe entière. Le lecteur compile le
JSX à l’export avec l’esbuild de l’IDE ou celui du PATH. Python et Node sont
nécessaires sur le poste de création.

**2. Appelle `create_design` avec `{}`.** L’outil lit la version courante de
`design.draft.json` à la racine du worktree. Il valide toutes les planches et
rend l’aperçu avant de publier le dossier. Un dossier déjà présent entraîne
un refus. Le résultat de l’exemple est le suivant.

```json
{"canvas":"accueil/canvas.json","preview":"accueil/design.html","pages":2}
```

Ouvre le fichier indiqué par `preview`, ou transmets ce seul HTML à un collègue.
Les chemins du reçu sont relatifs au worktree du backend. Celui-ci a un brouillon
courant partagé entre ses appels. Pour deux créations indépendantes en parallèle,
utilise un worktree par tâche. Les images en URL de données peuvent être placées
directement dans les planches.

## Connexion d’un client MCP local

Un client d’agent peut utiliser la même déclaration par MCP sur stdio. Configure
le programme `rag3weaver-backend` et les arguments suivants, avec le chemin
absolu de ton manifeste.

```text
mcp --standalone --manifest /chemin/du/projet/tools/design/agent/backend.json
```

Le client découvre les deux noms par `tools/list` et les invoque par `tools/call`.
La base locale du backend vit dans `data/` à côté du manifeste. La commande de
publication est déclarée en argv fixe dans `workspace.scripts`. Le nom et le
contenu des planches passent par le fichier JSON. Le schéma de `save_design_draft`
est vérifié à l’appel avant l’écriture du fichier.

Depuis la racine du projet, le témoin exerce cette entrée MCP avec une base
temporaire, puis compare le fichier annoncé au rendu du CLI.

```sh
python3 -B tools/design/test_create_design.py
```

Le témoin utilise `rag3weaver-backend` du PATH ou l’exécutable désigné par
`RAG3WEAVER_BACKEND`. Les commandes de validation et de rendu manuel et le
format des planches figurent dans le [guide du lecteur](../README.md).
