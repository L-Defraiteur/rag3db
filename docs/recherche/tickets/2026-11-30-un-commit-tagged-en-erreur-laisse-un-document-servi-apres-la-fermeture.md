# Un `commit_tagged` en erreur laisse un document servi après la fermeture

- **État** : ouvert, le 30 novembre 2026
- **Gravité** : index plein texte en désaccord avec la base : un document servi par la recherche alors que ses lignes ont été annulées
- **Atteignable en service** : oui, rare (un `commit_tagged` qui échoue : disque plein, droits, erreur d'E/S), suivi d'une fermeture normale de l'hôte
- **Touche rag3weaver** : oui (`src/catalog.rs`, `flush_blob_store` et `close_fts_handles`)
- **Famille** : produit
- **Pour** : recherche
- **Signalé par** : lucivy, en livrant la 4.6.0 (comportement antérieur de lucivy, non changé)

## Le pas exact

`Catalog::flush_blob_store` (`src/catalog.rs`, vers la ligne 10239) appelle `commit_tagged(g)` pour chaque entité au
plein texte qui a des écritures en attente. Si l'appel échoue, la fonction rend l'erreur et sort, **sans ramener
l'index** (`revert_to`). Le `revert_to` n'a lieu qu'à l'ouverture, quand le dossier est au-dessus de la génération que
la base a validée (vers la ligne 2021).

Si l'hôte se ferme ensuite normalement (`close_fts_handles`, vers la ligne 1286), le `close()` de lucivy re-committe
tous les fragments sous la génération courante, y compris celui qui porte déjà le document du commit raté. À la
réouverture, le dossier et la base sont à la même génération : rien n'est ramené, et le document reste servi, alors que
ses lignes ont pu être annulées (ROLLBACK du paquet).

## Pour le fermer

Sur une erreur de `commit_tagged(g)` dans `flush_blob_store`, ramener l'index à la génération que la base a validée
(`revert_to(g_base)`) avant de rendre l'erreur, et le dire dans l'erreur. Témoin rouge d'abord : un `commit_tagged`
mis en échec par une faute injectée, puis une fermeture normale et une réouverture ; le document du commit raté ne
doit pas être servi.
