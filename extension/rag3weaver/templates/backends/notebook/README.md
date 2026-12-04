# Backend déclaratif : carnet

Exemple générique de persistance rag3db, recherche lucivy + dense par service et outils MCP. Les états et dates sont déclarés dans `backend.json` ; aucun vocabulaire métier n'est intégré au runtime.

- `schemas/` : contrats des données stockées (JSON Schema).
- `config.fields` : annotations de rôles ; les autres types viennent du schéma.
- `writes` : dates serveur en millisecondes UTC, révisions attendues et immutabilité.
- `graphs/` : opérations Mermaid réutilisables, avec entité liée par le manifeste.
- `tools` : seule surface exposée. Les bindings ne peuvent pas être remplacés par un appelant. `input_payloads` dérive une vue d'identité ou de champs éditables du schéma.

Le gabarit conserve le modèle `bge-m3` et 1024 dimensions, sans imposer de port.
Définis `RAG3WEAVER_SERVICE_EMBED` avec l'adresse du service BGE de ton poste ou de son
tunnel ; plusieurs adresses séparées par des virgules sont possibles, sélectionnées par
identité annoncée. L'alias `RAG3WEAVER_EMBED_SERVICE` est lu si la variable commune est vide.
Une adresse explicitement ajoutée au manifeste reste prioritaire sur ces variables.
Le service doit annoncer le modèle attendu ; un service granite n'est pas un BGE de remplacement.
La résolution nomme l'absence ou l'incompatibilité du fournisseur et ne déclenche aucun repli
local implicite. L'ouverture peut rester en plein texte avec vecteurs indisponibles et raison
visible, selon le contrat du backend ; cela ne signifie pas que le dense est prêt.

Le service d'embeddings choisi doit être démarré et annoncer le modèle/dimension attendus. Le chemin de la bibliothèque vectorielle et celui de la base sont relatifs au manifeste. `data/` est ignoré par git.

Depuis la racine du dépôt, compilation adaptée à l'environnement de validation :

```bash
RAG3DB_SHARED=1 \
RAG3DB_LIBRARY_DIR="$PWD/build/lecteurs-csv/src" \
RAG3DB_INCLUDE_DIR="$PWD/build/lecteurs-csv/src" \
cargo build --offline --manifest-path extension/rag3weaver/Cargo.toml \
  --features daemon,rag3db-native --bin rag3weaver-backend -j 2
```

Décrire le contrat sans ouvrir la base ni contacter les embeddings :

```bash
LD_LIBRARY_PATH="$PWD/build/lecteurs-csv/src" \
extension/rag3weaver/target/debug/rag3weaver-backend \
  extension/rag3weaver/templates/backends/notebook/backend.json --describe
```

Exposer le MCP stdio (Python avec `scripts/requirements-mcp.txt` installé ; le venv expérimental existant convient) :

```bash
LD_LIBRARY_PATH="$PWD/build/lecteurs-csv/src" \
RAG3DB_BUFFER_POOL_SIZE=268435456 RAG3DB_MAX_DB_SIZE=2147483648 \
experiments/mtga/.venv/bin/python extension/rag3weaver/scripts/serve_backend_mcp.py \
  extension/rag3weaver/templates/backends/notebook/backend.json
```

Exemple d'arguments pour `put_note` :

```json
{"record":{"key":"one","text":"Flying creature","labels":["Blue"],"stage":"working"}}
```

Pour modifier : fournir le payload éditable complet et `expected_revision: 1` à côté de `record`. Pour lire : `get_note` avec `{"record":{"key":"one"}}`. Les dates et la révision stockée sont produites par le serveur.

Les snapshots sont immuables ; leur rejeu identique est accepté. Leur création n'est pas une transaction couplée à la modification d'une note. Voir le [rapport de périmètre et validation](../../../docs/19-09-2026/03-backends-declaratifs-et-persistance.md).

## Routes HTTP locales : outil de lecture et vue

Le runtime accepte des **routes** déclarées : méthode et chemin → outil → vue HTML
facultative. Cet exemple de carnet est générique, local et opt-in. Il ne publie rien
sur Internet et ne crée aucune permission visiteur. Il est découvrable avec
`backend_templates({"query":"routes"})`, puis lisible avec
`backend_templates({"template":"notebook","path":"README.md"})`.

Les deux fichiers d'exemple sont consultables par le même outil :

- `backend_templates({"template":"notebook","path":"examples/local-read.routes.json"})` ;
- `backend_templates({"template":"notebook","path":"examples/note.html"})`.

Dans une **copie** du carnet, fusionner la clé `routes` du fragment
`examples/local-read.routes.json` dans `backend.json`, sans remplacer les autres clés
ni les outils existants. Copier `examples/note.html` vers `views/note.html` dans cette
copie. Le fragment ne constitue pas un manifeste complet. Aucune route n'est activée
par la simple présence des fichiers sous `examples/`.

```json
{
  "routes": {
    "GET /note": { "tool": "get_note", "view": "note.html" },
    "GET /note.json": { "tool": "get_note" }
  }
}
```

Les deux adresses appellent **le même** outil `get_note`, déjà lié à l'entité `Note`.
Son paramètre public `record` contient l'identité, par exemple `{"key":"one"}` ; le
binding `entity` reste imposé par le manifeste, pas choisi par le visiteur. La route
convertit le paramètre de requête `record` depuis JSON selon ce schéma :

```text
GET /note?record=%7B%22key%22%3A%22one%22%7D
GET /note.json?record=%7B%22key%22%3A%22one%22%7D
```

La note doit avoir été enregistrée auparavant par `put_note` (voir l'exemple ci-dessus).
Le graphe `graphs/get.mmd` effectue `EntityRecordNode(action='get')` et rend `read.record`.
Pour une note contenant `key="one"` et `text="Flying creature"`, le résultat est le
record stocké, avec aussi ses labels, état, révision et dates serveur. `/note.json`
rend ce résultat en JSON ; `/note` le passe à la vue sous `result`. La vue reçoit
également `arguments` et la réponse complète sous `response`. Les expressions
`{{ result.key }}` et `{{ result.text }}` rendent respectivement `one` et
`Flying creature`, avec échappement HTML. Ne pas présumer des dates ou révisions à
partir de cet exemple. Une absence n'est pas une note fabriquée : la vue prévoit un
résultat vide. Une route non déclarée est refusée ; les arguments restent soumis au
contrat de l'outil. Un nom donné plusieurs fois entre chemin, requête et corps est refusé.

Le serveur `rag3weaver-backend serve --manifest <copie/backend.json>` peut servir ces
routes **sur la boucle locale seulement**. Cette commande est une indication de
composition, pas une demande de lancement. Ce prototype n'a pas d'authentification
et possède aussi `POST /arret` ; ne pas l'exposer tel quel par un tunnel. Une route
locale, la façade autorisée d'une tâche et une publication publique sont trois
frontières distinctes. Cet exemple n'ajoute ni serveur, ni droit, ni CRUD, ni contrat
de publication publique.
