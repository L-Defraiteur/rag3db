# Le pré-rangement des gros fichiers : l'outil d'agent, les arêtes hors du fichier, et la relecture d'archi

- **État** : ouvert
- **Famille** : produit
- **Gravité** : planification ; aucun défaut, la suite d'un outil dont l'essai à blanc a atterri
- **Atteignable en service** : non, pas encore d'outil d'agent ; la fonction et ses témoins sont sur la branche `codeparsers/propose-split`
- **Touche rag3weaver** : oui (`src/community.rs`, `src/split_proposal.rs`, un gabarit d'outil à venir)
- **Pour** : codeparsers
- **Signalé par** : Lucie, par l'orchestration, le 5 décembre 2026 ; relecture d'archi le même jour
- **Ouvert le** : 2026-12-05

## Ce que c'est

Un outil qui propose de découper un gros fichier en sous-modules : éléments de premier niveau, liens entre eux,
groupes par la méthode de Louvain, tests à part. L'essai à blanc sur `catalog.rs` est
`docs/codeparsers/05-12-2026/01-pre-rangement-de-catalog-rs.md` : 11 sous-modules, modularité 0,51.

## Ce qui est fait (branche `codeparsers/propose-split`)

- `src/community.rs` : Louvain, éprouvé sur deux cliques reliées et le club de karaté de Zachary.
- `src/split_proposal.rs` : la proposition depuis l'analyse du fichier seul (`code::analyze`, toutes les langues de
  codeparsers) ; un type de plus de 800 lignes groupé membre par membre ; les éléments sans lien laissés au module
  parent ; quatre témoins.

## La demande, avec la relecture d'archi

1. **Les arêtes hors du fichier** (le manque principal) : pour chaque groupe, ses usages hors du fichier, comptés par
   crate cible (`dataflow`, `host`, `codeindex`, `gpu`…), lus dans l'index ; un poids dans Louvain et une colonne du
   rapport ; un groupe qui mêle `dataflow` et du `core` pur signalé à couper. C'est ce qui sert le découpage en crates
   (`catalog` est le nœud du cycle `core`↔`dataflow`, 96 citations).
2. **Des affinités déclarées** qui pèsent dans le graphe (dans le gabarit de l'outil, pas en dur) : l'embarquement
   (`preparer_l_embarquement`, `initialize_storage` pour `with_embedding_capability`/`set_reranker`/`ocr`,
   `warn_mock_query_embedder`) en un seul `embedding.rs`.
3. **Les petits groupes** rattachés à leur voisin : `lifecycle_verdict` à l'enregistrement d'entité,
   `ecrire_un_lot_atomique` au drainage.
4. **Le plein texte** en `fts.rs` et `reindex.rs`.
5. **Les noms** en anglais, qui disent ce que fait le groupe (la table d'archi pour `catalog.rs` : `embedding`,
   `entity_registration`, `ingest`, `storage`, `drain`, `fts`), au lieu du plus gros membre.
6. **Les tests** : un `<groupe>_tests.rs` par groupe, chaque test rattaché au groupe qu'il appelle le plus.
1 bis. **Fait en premier jet** (branche `codeparsers/propose-split`, essai `docs/codeparsers/05-12-2026/02-…`) : les
   usages hors du fichier par module, pesant dans Louvain ; mais résolus par le nom court, donc bruités. **Reste** : les
   arêtes résolues de l'index ; la carte module → crate que la relecture déposera (`modules.tsv` mis à jour avec les
   décisions de Lucie, sous `docs/rag3weaver-archi/05-12-2026/`), pour dire des crates et non des modules ; et, si la
   dépendance vers `dataflow` reste diffuse, **la liste des symboles de chaque crate cible cités par le fichier, avec
   leurs comptes** : c'est elle qui servira l'inversion par un trait, type par type.
7. **L'outil d'agent** : `templates/tools/propose_split.mmd` et son nœud, générique (« range ce fichier »).
8. **Le mode jouer** : les déplacements seuls, `mod`, `use` et visibilités, sans changer la logique ; vérifié par une
   compilation et la passe complète.

## Le témoin

Les quatre témoins de `split_proposal::tests` et les trois de `community::tests` ; chaque point ci-dessus ajoute le sien,
rouge d'abord.

## Pour le fermer

Les points 1 à 7 atterris, la proposition de `catalog.rs` rejouée et relue par archi ; le mode jouer peut avoir son
propre ticket.
