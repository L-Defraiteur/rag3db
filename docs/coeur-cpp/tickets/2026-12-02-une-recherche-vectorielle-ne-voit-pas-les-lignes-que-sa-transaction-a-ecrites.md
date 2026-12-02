# Une recherche vectorielle ne voit pas les lignes que sa transaction a écrites

- **État** : ouvert (2 décembre 2026, cœur c++)
- **Pour** : cœur c++
- **Famille** : moteur
- **Gravité** : moyenne. Une lecture fausse dans une transaction d'écriture : une ligne écrite puis cherchée par son
  vecteur, avant le COMMIT, n'est pas rendue. Après le COMMIT, elle l'est. Aucune donnée perdue.
- **Atteignable en service** : oui, pour un paquet qui écrit des morceaux puis cherche par le sens dans la même
  transaction ; rien ne dit aujourd'hui qu'un paquet de rag3weaver le fasse.
- **Touche rag3weaver** : à vérifier (un paquet qui écrit puis cherche avant de valider)

## Ce que c'est

Vu en écrivant le témoin du rejeu à l'ouverture (branche `embedding-scan-state-cache`, sur master `3b0c945ffd`).
Une table `Doc(id INT64 PRIMARY KEY, vec FLOAT[8])` de 8 192 lignes, son index vectoriel, puis un point de reprise.
Dans une transaction :

```
BEGIN TRANSACTION;
UNWIND range(8192, 8192) AS i CREATE (:Doc {id: i, vec: <vecteur de i>});
CALL QUERY_VECTOR_INDEX('Doc', 'doc_index', <vecteur de 8192>, 1) RETURN node.id;   -- rend 8191, pas 8192
COMMIT;
CALL QUERY_VECTOR_INDEX('Doc', 'doc_index', <vecteur de 8192>, 1) RETURN node.id;   -- rend 8192
```

Les recherches de l'index ne parcourent que les lignes validées : le graphe, puis les lignes hors du graphe jusqu'au
nombre de lignes de la table à l'instantané. Les lignes locales de la transaction n'y sont pas. C'est le comportement
hérité ; aucun test ne le fixait.

## Pour le fermer

Décider d'abord avec c7 : une recherche dans une transaction d'écriture doit-elle voir ses propres lignes (comme tout
`MATCH`), en parcourant aussi les lignes locales une à une ? Si oui : un témoin rouge (la recherche ci-dessus rend
8191), puis le parcours des lignes locales dans la recherche, puis vert.
