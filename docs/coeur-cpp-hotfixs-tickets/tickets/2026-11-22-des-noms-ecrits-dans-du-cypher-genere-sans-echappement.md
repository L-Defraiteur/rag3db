# Des noms écrits dans du Cypher généré, ou lus par l'analyseur, sans échappement

- **État** : ouvert (22 novembre 2026, hotfixs), reste du ticket de l'accent grave doublé, fermé le même jour
- **Famille** : moteur
- **Gravité** : confort. Un nom qui porte un caractère spécial (un accent grave, une apostrophe, un espace) casse une
  instruction générée ou se lit mal ; rien de tel dans les noms de rag3weaver.
- **Atteignable en service** : oui, avec de tels noms.
- **Touche rag3weaver** : non, par lecture (ses noms n'ont ni accent grave, ni apostrophe, ni espace).
- **Signalé par** : hotfixs, le relevé des sites du lot `escaped-backtick-in-names`
- **Pour** : à attribuer

## Ce qui reste

1. **Hors du bâti d'ici, non modifiés à l'aveugle** : l'extension neo4j (`neo4j_migrate.cpp:254`, `:257`, `:359`,
   `:369`, qui écrivent `CREATE NODE/REL TABLE` et `COPY` entre accents graves sans les doubler), et l'outil
   `tools/check_rel_directions/check_rel_directions.cpp:87`, `:98`, `:100`, `:109`. Le correctif est le même :
   `StringUtils::quoteIdentifier`.
2. **Un nom de paramètre entre accents graves** (`` $`p` ``) est pris brut par `transform_expression.cpp:471`
   (`ctx.oC_SymbolicName()->getText()`), sans passer par `transformSymbolicName` : ses accents graves restent.
3. **Des noms écrits sans accents graves dans du Cypher généré** :
   - ~~les tables de relations d'un index vectoriel (`create_hnsw_index.cpp:478`, `:480`, `drop_hnsw_index.cpp:78-81`)~~ :
     **réglé le 23 novembre 2026** (branche `vector-index-special-names`). Le `CREATE REL TABLE` et le `DROP TABLE`
     réécrits passent par `quoteIdentifier`. Témoin `VectorIndexSpecialNames` (une table « my ` docs », un index
     « idx-1 `b »), rouge sur 03e649c42c (« mismatched input '-' »), vert avec le correctif. Les appels
     `_CREATE_HNSW_NOTE('{}', …)` de la même réécriture relèvent du point 4 (les apostrophes) ;
   - ~~les noms des paramètres d'une macro (`scalar_macro_function.cpp:62-66`)~~ : **réglé le 1er décembre 2026**
     (branche `macro-param-special-names`). Le défaut était double. Une macro dont un paramètre s'écrit entre
     accents graves ne s'appelait même pas : `MacroParameterReplacer` comparait le paramètre au texte écrit de
     la variable, accents graves compris (« Variable a b is not in scope »). Il compare maintenant une variable
     par son nom. Et l'EXPORT écrivait les paramètres sans accents graves, si bien que l'IMPORT ne relisait pas
     la macro (« mismatched input ',' ») : ils passent par `quoteIdentifier`. Témoin `MacroSpecialNamesTest`
     (paramètres « a b » et « c`d »), rouge sur 620116b200 à l'appel, rouge à l'IMPORT avec le seul remplaceur,
     vert avec les deux ;
   - les champs de struct dans la chaîne de type
   (`property_definition_collection.cpp:100`, `transform_ddl.cpp:346`).
4. **Des noms écrits entre apostrophes**, qu'une apostrophe dans le nom casserait : `nextval('{}')`
   (`sequence_catalog_entry.cpp`), les options from et to de l'EXPORT de relations (`export_db.cpp:109-110`),
   `CREATE_VECTOR_INDEX('{}', …)` (`hnsw_index_catalog_entry.cpp:41`).
   **Réglé le 2 décembre 2026** (branche `apostrophe-names`) : `StringUtils::quoteStringLiteral` écrit un nom en
   littéral de chaîne, l'apostrophe et la barre oblique inverse échappées, comme `transformStringLiteral` les relit.
   Il sert à `nextval`, aux options from et to à l'EXPORT et à l'IMPORT, à l'EXPORT d'un index vectoriel, et aux
   appels internes de `CREATE_VECTOR_INDEX` et `DROP_VECTOR_INDEX` (`_CREATE_HNSW_NOTE`, `_WAIT_HNSW_WRITERS`,
   `_CACHE_ARRAY_COLUMN_LOCALLY`, `_CREATE_HNSW_INDEX`, `_DROP_HNSW_INDEX`, et le message « Index … has been
   created. »). Témoins `ApostropheNamesTest` (une séquence « s'q », des tables « a'b » et « c'd », une relation
   « l'm », relues après EXPORT et IMPORT, la séquence reprise à 2) et
   `VectorIndexSpecialNames.AnIndexOnATableWithAnApostropheIsCreatedQueriedAndDropped`, rouges sur a446ef7d37,
   verts avec le correctif. Reste hors de ce lot : le nom d'un fichier d'EXPORT est fait des noms des tables
   (`export_db.cpp:102`) et écrit entre guillemets (`FROM "<fichier>"`). Un guillemet ou une barre oblique dans
   un nom n'y est pas traité.

## Pour le fermer

Un témoin par famille (un nom à accent grave ou à apostrophe dans chaque instruction générée, relu après
EXPORT/IMPORT ou recréation de l'index), puis `quoteIdentifier`, ou un équivalent pour les littéraux entre
apostrophes.
