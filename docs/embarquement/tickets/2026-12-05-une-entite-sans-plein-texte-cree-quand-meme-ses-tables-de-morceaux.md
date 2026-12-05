# Une entité sans plein texte crée quand même ses tables de morceaux

- **État** : ouvert (5 décembre 2026, embarquement ; relevé par la sonde des bases par tenant de nect4r)
- **Pour** : qui tient le chargement d'un manifeste et le schéma des entités (`backend.rs`, le catalogue) ; embarquement peut le prendre
- **Famille** : produit
- **Gravité** : moyenne. Chaque entité paie une table de nœuds `<Entité>_Chunk` et une relation `<Entité>_CHUNKED_FROM`, même quand rien d'elle n'a à être cherché par le texte (un compte, un débit, une clé). Avec les index de clé primaire d'avant leur correctif, une table de nœuds vide coûtait ~5,25 Mio en mémoire résidente ; après lui, moins de 1 Mio, mais la table et ses fichiers restent.
- **Atteignable en service** : oui, pour tout backend dont des entités ne servent pas à la recherche (les bases de tenant de nect4r).
- **Touche rag3weaver** : oui, `src/backend.rs` (la règle « au moins un champ `isContent` ») et la création des tables de morceaux.

## Ce que c'est

Sonde `sonde_memoire_d_une_base` (branche rag3db `emb-sonde-bases-tenant`), backend de deux entités `Account` et `Debit`, aucun signal : `CALL show_tables()` après l'ouverture rend **13 tables**, 11 de nœuds (`_catalog_meta`, `_DataflowExecution`, `_DataflowNodeState`, `_index_blobs`, `_snapshot_aside`, `_Org`, `_Project`, `Account`, `Account_Chunk`, `Debit`, `Debit_Chunk`) et 2 de relations (`Account_CHUNKED_FROM`, `Debit_CHUNKED_FROM`). Une entité sans champ `isContent` est refusée au chargement : « aucun champ de contenu — marquez au moins un champ `isContent: true` ». Il faut donc déclarer un champ de contenu factice, et l'entité reçoit ses tables de morceaux.

## Ce qui reste à faire

1. Un témoin rouge : un manifeste dont une entité ne déclare aucun champ de contenu se charge, s'ouvre, et ne crée ni `<Entité>_Chunk` ni `<Entité>_CHUNKED_FROM` ; ses records s'écrivent, se lisent et se filtrent par leurs champs.
2. Ne créer les tables de morceaux que pour une entité qui a du contenu à découper ; une entité sans contenu n'est ni cherchable par le texte ni découpée, et le dit.
3. Ticket voisin : `2026-12-02-un-backend-qui-n-embarque-rien-doit-declarer-un-service-d-embarquement.md`.
