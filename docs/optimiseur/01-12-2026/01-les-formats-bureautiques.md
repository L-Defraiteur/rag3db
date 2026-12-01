# Les formats bureautiques : lire en vues bornées, écrire de rien, exporter la base

1er décembre 2026, à luciepc. Demande de Lucie, relayée par c7 : profiter de la brique PDF pour gérer aussi l'entrée et
la sortie xlsx, docx et leurs équivalents ouverts (ODS, ODT, CSV). Les mesures viennent d'un projet jetable hors du dépôt
(`~/.cache/rag3weaver-build/etude-bureautique`, son propre target), sans appel de modèle. Aucun code n'est écrit dans le
dépôt avant l'accord sur cette étude.

## 1. La règle d'abord : un agent ne reçoit jamais un document entier

« Jamais un agent ne lit un xlsx en recevant tout dans sa sortie, ça fait exploser les coûts » (Lucie). Les fichiers
sont **navigables sans ingestion**, à la manière de l'API de Google Sheets. Le format intermédiaire (partie 3) sert à
écrire et aux graphes, où les données passent de nœud en nœud sans être montrées au modèle. **L'agent ne voit que des
vues bornées.**

**Le défaut d'aujourd'hui** (ticket `docs/optimiseur/tickets/2026-11-30-un-document-lu-revient-entier-a-l-agent.md`) :
`ReadDocumentNode` rend tout le document en une valeur. Aucun outil ne l'enveloppe et aucun manifeste livré n'ouvre
`graph_runs` : c'est donc latent. Mais un graphe libre qui prendrait ce port pour résultat le rendrait entier, borné
seulement par la troncature de la conversation.

**La garde générale est livrée par tty** (`cx-bounded-results`, `crate::bounded_results`) : une valeur de plus de
`max_value_bytes` (8 Kio) dans un résultat d'agent devient une forme bornée. Elle comprend un résumé, les premiers
éléments et une poignée `result:<run>/<pointeur>`, plus `source: {path, sha256}` pour un document. Ses limites vivent
dans une table déclarée (`templates/dataflow/agent_results.json`). Mes vues s'y branchent :

| Vue | Ce qu'elle rend | Borne |
|---|---|---|
| `describe_document` | les feuilles, leurs dimensions, l'en-tête et le type deviné de chaque colonne (le profil de `ProfileColumnsNode`), 5 lignes d'exemple ; pour un texte, le plan (titres, sections, tableaux, pages) | `head` de la table |
| `document_range` | une plage (`A1:F20`), ou des lignes `[début, fin)` et des colonnes choisies ; pour un texte, une section | `read_max_items` (50 lignes), et « il en reste N » |
| `document_find` | les lignes dont une colonne vaut, contient, ou tombe dans un intervalle ; paginées | idem |

Chaque vue prend **une source** (un chemin sous la frontière `file_access`) **ou une poignée**. Avec une source, la vue
relit le fichier et vérifie son empreinte : un fichier qui a changé depuis le résultat est dit changé, jamais lu à la
place de l'ancien. `ReadDocumentNode` ajoutera `path` et `sha256` à sa sortie, pour que la garde de tty les porte sans
les deviner.

**Ce que coûte une vue sans index**, mesuré sur un catalogue de 12 colonnes (texte, nombres, dates, liens) :

| Lignes | Lire le xlsx (calamine) | Chercher un mot dans toutes les cellules | Lire puis filtrer, de bout en bout |
|---|---|---|---|
| 2 000 | 7,8 ms | 1,1 ms | **8,4 ms** |
| 50 000 | 144 ms | 20 ms | **150 ms** |

Une vue relit donc le fichier à chaque appel, sans cache ni index, jusqu'à quelques centaines de milliers de lignes.

## 2. Ce qui existe en lecture, et ce qui manque

- **`docparsers`** (MIT, dans la crate) ne lit que le **xlsx** : `read_xlsx` par `calamine` 0.38, avec cellules
  typées, lignes et régions fusionnées, sans rien interpréter. `ReadDocumentNode` l'appelle sous la frontière
  `file_access` et refuse un fichier secret.
- **Gratuit, avec la même dépendance** : `calamine` lit aussi **xls, xlsb et ODS** (`open_workbook_auto`). Il suffit
  d'ouvrir par extension au lieu de `Xlsx` seul.
- **CSV** : la crate `csv` 1.4 (Unlicense ou MIT), 3 crates de plus.
- **docx** : `docx-rs` lit aussi (`read_docx`) ; voir la partie suivante pour son poids.
- **ODT** : aucune crate de lecture tenue à jour à notre connaissance. ODF est du XML zippé, et `zip` comme
  `quick-xml` sont déjà tirées par `calamine` : un lecteur des titres, paragraphes, listes et tableaux tient en
  quelques centaines de lignes.
- **pptx** : hors du périmètre demandé.

## 3. L'écriture : les crates, leurs licences, leur poids

Les licences sont relevées par `cargo metadata` sur l'arbre normal de chaque crate. On compte les crates qu'elle
ajoute à ce que la crate tire déjà (`calamine`, `serde_json`, lucivy).

| Format | Crate | Licence | Crates en plus | 50 000 lignes | Fichier |
|---|---|---|---|---|---|
| xlsx | `rust_xlsxwriter` 0.105 | MIT ou Apache-2.0 | **1** | 0,32 s | 3,2 Mo |
| CSV | `csv` 1.4 | Unlicense ou MIT | **3** | 22 ms | 13,5 Mo |
| ODS | `spreadsheet-ods` 1.0.4 | MIT ou Apache-2.0 | **70** | 0,31 s | 2,2 Mo |
| docx | `docx-rs` 0.4.22 | MIT | **23** (dont des codecs d'image : `zune-jpeg`, `moxcms`) | un rapport et un tableau de 50 lignes en 1 ms | 60 Ko |
| ODT | aucune crate tenue à jour | — | 0, écrit à la main (`zip` déjà là) | — | — |

**Toutes les licences tiennent dans la règle**, Apache, MIT ou BSD. Quelques cas apparaissent au relevé, tous
permissifs :

- **avec une option permissive** : `r-efi` (MIT au choix, à côté de la LGPL), `wit-bindgen` (Apache ou MIT),
  `constant_time_eq` (Apache au choix) ;
- **sans licence déclarée dans son manifeste** : `color-rs2`, tirée par `spreadsheet-ods`. Elle est sous Apache-2.0
  par son fichier `LICENSE`.

**Ce que je recommande** :

- **xlsx** par `rust_xlsxwriter` : une seule crate, l'API la plus complète (formats de nombre et de date, largeurs,
  plusieurs onglets) ;
- **CSV** par `csv` ;
- **docx** par `docx-rs` : 23 crates pour la lecture et l'écriture, mais ses codecs d'image servent justement aux
  images d'un rapport ;
- **ODS et ODT écrits à la main**, en ODF : un `mimetype` non compressé en tête, `content.xml`, `styles.xml` et
  `META-INF/manifest.xml`, dans le `zip` déjà présent. C'est environ 300 lignes au lieu des 70 crates de
  `spreadsheet-ods`. **Le témoin de l'ODS est gratuit** : `calamine` relit l'ODS écrit, et l'aller-retour se compare
  cellule à cellule. Le témoin de l'ODT relit par le lecteur de la partie 2.

**Le bâti** : le projet d'étude, avec lucivy, `calamine` et les quatre écrivains, bâtit en release en 37 s (`-j 8`).
Le surcoût pour rag3weaver se limite aux crates nouvelles : 1, 3 et 23.

## 4. Le format intermédiaire, au centre

C'est lui qui rend la brique utilisable par un agent. Il en écrit un **de rien**, à la main, sans partir d'une requête ;
`TabulateNode` le produit à partir de la base (partie 5) ; les nœuds d'écriture le lisent ; et la lecture le rend, pour
que l'aller-retour se teste. **Un schéma JSON est publié pour chacun** (`templates/documents/spreadsheet.schema.json`,
`templates/documents/document.schema.json`), comme les gabarits, avec la copie de la personne à sa place.
`validate_graph` le vérifie sur une valeur constante d'un graphe, et le nœud d'écriture le revérifie à l'exécution.

### Le tableur

```json
{"sheets": [{
  "name": "Véhicules",
  "columns": [
    {"key": "brand", "label": "Marque", "type": "text"},
    {"key": "price", "label": "Prix", "type": "number", "format": "0.00 €"},
    {"key": "registered", "label": "Mise en circulation", "type": "date", "format": "month"},
    {"key": "power", "label": "Puissance", "type": "range"},
    {"key": "page", "label": "Fiche", "type": "link"}
  ],
  "rows": [{"brand": "Renault", "price": 12500, "registered": "2019-04", "power": {"min": 90, "max": 110}, "page": "https://…"}]
}]}
```

- **Types** : `text`, `number`, `integer`, `boolean`, `date` (`format` : `year`, `month` ou `day`, la précision des
  dates de la base), `datetime`, `link` (une URL, écrite en lien), `enum` (des valeurs fermées : une liste de
  validation dans le xlsx), `range` (un intervalle `{min, max}` de la base, écrit **en une seule colonne**, comme il
  était écrit : `raw` s'il existe, sinon `min-max`, ou `min` seul pour un intervalle « à partir de »). Une `date` s'écrit
  par son `iso`, qui garde la précision écrite (`2024`, `2024-03`, `2024-03-12`), jamais par ses bornes `min` et `max`,
  qui ne servent qu'au filtre.
- **Les erreurs se lisent** : « feuille `Véhicules`, ligne 12 : la colonne `prix` n'est pas déclarée (colonnes :
  brand, price, …) », « ligne 3, colonne `price` : un nombre attendu, reçu "douze mille" ». Ce sont les erreurs du
  validateur de schéma, traduites par chemin, comme celles des gabarits Typst le sont par ligne.
- **Les bornes** : un nombre de lignes et de feuilles plafonné par une table déclarée. Un graphe qui passe 50 000
  lignes de nœud en nœud le peut ; un agent qui écrit à la main n'en écrit pas autant.

### Le document

Une suite de blocs, **la même pour docx, ODT et le PDF** :

```json
{"title": "Rapport du catalogue", "author": "…", "language": "fr",
 "blocks": [
   {"type": "heading", "level": 1, "text": "Synthèse"},
   {"type": "paragraph", "text": "Dix véhicules, dont trois électriques."},
   {"type": "list", "numbered": false, "items": ["…", "…"]},
   {"type": "table", "columns": [{"key": "brand", "label": "Marque"}], "rows": [{"brand": "Renault"}]},
   {"type": "image", "path": "img/graphique.png", "caption": "…", "width": "80%"},
   {"type": "page_break"}
 ]}
```

Un `table` reprend les colonnes du tableur, ce qui permet de passer de l'un à l'autre. Pour le PDF, **un gabarit livré
`builtin:pdf/document.typ`** lit ces blocs, à côté du gabarit livre. Un agent rend ainsi le même rapport en docx, en
ODT et en PDF.

### La lecture rend le même format

`ReadDocumentNode` gagne `shape` : `cells` (par défaut, la forme d'aujourd'hui, que `ProfileColumnsNode` consomme) ou
`table`. Avec `table`, l'en-tête donne le `label`, une clé est tirée du label, et le type vient du profil. **Le témoin
de l'aller-retour** : un tableur écrit, puis relu en `table`, redonne ses colonnes, ses types et ses valeurs, en xlsx,
en ODS et en CSV (pour le CSV, aux types près).

## 5. Exporter la base : la table d'export, inverse de `ingest_columns`

La difficulté : on part d'une base de graphe. **Ce que tty a établi** (30 novembre) :

- il n'existe **aucune table colonne → champ**. Le classement des colonnes vit dans le graphe que l'agent compose ;
- **l'aller-retour perd**, sans table : le libellé d'origine de la colonne, une colonne éclatée en deux champs
  (`min` et `max`), une valeur normalisée (seule `rawOf`, quand elle est déclarée, garde la valeur écrite) ;
- **aucune ingestion ne crée de relation**.

**Ce qui est convenu avec tty** : elle livre la table déclarée **`ingest_columns`**
(`templates/dataflow/declared_tables.json`), avec une ligne par colonne d'origine : `sheet`, `header`, `field` (ou
`field.min` / `field.max`), `raw` (le `rawOf`), `format` (`date:<précision>`, `range`, `link`, `number`, `text`,
`enum`) et `entity`. La consigne d'ingestion d'un tableur la fait écrire, et son témoin du catalogue (dix véhicules sur
deux onglets) vérifie que chaque colonne d'origine y a sa ligne.

**La table d'export est son inverse**, sans rien deviner :

- **une feuille par entité, ou par requête ; une colonne par champ**, avec le libellé d'origine (`header`), le type et
  le format (`format` de `ingest_columns`) ;
- **`raw` de préférence** : quand `rawOf` existe, l'export écrit la valeur telle qu'elle était écrite, et l'aller-retour
  redonne le fichier ;
- **un intervalle redevient une colonne** (précision de tty, 1er décembre) : `ingest_columns` en a une ligne par
  sous-champ (`price.min`, `price.max`), avec le même `sheet`, le même `header` et `format: range`. L'export les
  regroupe en une colonne : `raw`, sinon `min-max`, ou `min` seul. Deux colonnes ne redonneraient pas le fichier ;
- **une date** s'exporte par son `iso` ou par `raw`, jamais par `min` et `max` ;
- **les relations, aplaties par chemin**, quand elles existent dans la base :
  - un chemin en une colonne (`vehicule.modele.marque.nom`) ;
  - une relation multiple jointe (« a, b, c ») ;
  - ou une feuille à part, avec la clé.

  **Ce n'est pas un aller-retour**, puisqu'aucune ingestion ne crée de lien, et l'étude le dit ;
- **une table d'export écrite à la main** reste possible (une requête que personne n'a ingérée), dans la même forme.

**Les nœuds** :

- **la requête** (`run_search`, ou un Cypher en lecture seule) rend des fiches ;
- **`TabulateNode`** en fait le format intermédiaire du tableur, selon la table d'export ;
- **`WriteSpreadsheetNode`** l'écrit, sous la frontière `file_access` (un dossier résolu, le fichier nommé dedans,
  comme `RenderPdfNode`). Sa nature à vide est `Effect("write")` : à vide, il montre les colonnes et les cinq
  premières lignes, sans rien écrire.

**L'agent** écrit la table d'export (ou la déduit de `ingest_columns`), la fait valider par `validate_graph`, joue le
graphe à vide, puis pour de bon. **Le témoin de l'aller-retour** : le catalogue de tty, ingéré puis exporté, redonne ses
deux onglets, ses en-têtes et ses valeurs écrites.

## 6. Le mini-index lucivy par document : mesuré, et pas pour le premier lot

L'idée de Lucie : une ligne = un document lucivy, une colonne = un champ, dans un cache clé par l'empreinte du fichier,
borné, effaçable. Mesuré avec lucivy 4.5.1 (comme la crate : `sfx_version` 4, positions, un shard), index sur disque, à
luciepc. **La machine était chargée** (charge 10 à 14 sur 24 cœurs, dont deux essais lucivy d'une autre session) : les
chiffres varient, l'ordre de grandeur tient.

| | 2 000 lignes | 50 000 lignes |
|---|---|---|
| Index, la description seule | 1,2 à 2,1 s | 1,8 s |
| Index, les 9 colonnes de texte | 10 à 12 s | 11 à 12 s |
| Disque, 9 colonnes | 2,9 Mo | 57 Mo (18 fois le xlsx) |
| Première recherche « contient » sur un champ court | 0,66 à 1,2 s | 0,7 s |
| Recherche suivante | 2 à 9 ms | 8 à 12 ms |

**Ce que j'en conclus** :

- **Pour `document_find` (vaut, contient, intervalle), un index ne paie pas** : relire et filtrer 50 000 lignes prend
  150 ms, contre 11 s pour bâtir l'index et 57 Mo de disque. Le premier lot fait donc **un parcours borné, sans
  index**.
- **L'index a sa place pour une recherche classée** (BM25, floue) dans les longs textes d'un document (les
  descriptions d'un catalogue, les paragraphes d'un rapport), demandée plusieurs fois. Alors :
  - **un seul champ texte** qui réunit les colonnes de texte, et des champs de filtre pour les nombres. Le coût
    observé suit le nombre de champs, environ 1,1 s chacun au commit, presque pas le nombre de lignes ;
  - **bâti à la demande, hors du tour de l'agent**, à la première recherche classée ;
  - **dans un cache par empreinte**, borné en taille avec éviction des plus anciens, d'après une table déclarée ;
    effaçable sans perte.
- **Deux observations pour la session lucivy**, à départager avant tout lot qui s'en sert :
  - le coût du commit semble suivre le nombre de champs plus que le nombre de documents ;
  - **des blocages intermittents de `commit_shard`** : des alertes « blocked 10 s » répétées jusqu'à plus de 80 s
    sur 2 000 lignes. Sur le même binaire, rejoué cinq fois juste après, ils ne se reproduisaient pas.

  Le banc est rejouable (`etude-bureautique <lignes> <dossier>`, avec `FIELDS=` pour choisir les champs). Je ne les
  attribue pas au moteur sans que la session lucivy l'ait isolé.

## 7. La feature, et le découpage en lots

**La feature** : tout reste sous `documents`, qui tire déjà `docparsers` et `pdf`. On y ajoute `rust_xlsxwriter`,
`csv` et `docx-rs`. L'ODF est écrit à la main. Il n'y a pas de feature de plus, et le surcoût est de 27 crates.

**Les lots**, chacun rouge d'abord, la lib entière jouée avant le dépôt :

1. **`document-views`** : `ReadDocumentNode` rend `path` et `sha256`, et les trois vues bornées (`describe_document`,
   `document_range`, `document_find`) sont posées sur une source ou une poignée de la garde de tty. Les bornes sont
   lues dans `agent_results.json`.
   - Témoins, sur un xlsx de 2 000 lignes :
     - une plage rend 50 lignes et dit « il en reste » ;
     - une recherche se pagine ;
     - un fichier changé est dit changé ;
     - un fichier hors de la frontière est refusé.
   - Le ticket du document lu entier se ferme avec ce lot.
2. **`spreadsheet-format`** : le schéma du tableur, sa validation dans `validate_graph`, et `WriteSpreadsheetNode` en
   xlsx et CSV, avec sa nature à vide.
   - Témoins :
     - l'aller-retour par `calamine` ;
     - une erreur dite à sa ligne et à sa colonne ;
     - une sortie hors de la frontière refusée.
3. **`read-more-formats`** : la lecture de xls, xlsb, ODS et CSV, et `shape: table`. Témoin : l'aller-retour du lot 2,
   relu en `table`.
4. **`ods-writer`** : l'ODS écrit à la main. Témoin : relu par `calamine`, cellule à cellule.
5. **`document-format`** :
   - le schéma des blocs ;
   - `WriteDocumentNode` en docx (`docx-rs`) et en ODT (écrit à la main) ;
   - le gabarit `builtin:pdf/document.typ`.

   Témoins :
   - le même document rendu dans les trois formats ;
   - l'aller-retour docx et ODT, par leurs lecteurs.
6. **`tabulate-export`** : `TabulateNode`, et la table d'export déduite de `ingest_columns`. Témoin : le catalogue de
   tty, ingéré puis exporté, redonne ses colonnes. Ce lot attend son témoin de bout en bout.
7. **Plus tard, si une recherche classée le demande** : le mini-index lucivy, après réponse de la session lucivy sur le
   commit.

Aucun appel de modèle payant n'a servi à cette étude.
