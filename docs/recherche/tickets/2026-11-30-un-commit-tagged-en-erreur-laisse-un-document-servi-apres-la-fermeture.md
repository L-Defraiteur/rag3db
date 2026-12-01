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

**Une limite** (lucivy, même jour) : `revert_to` refuse tant qu'il reste des documents non commités
(`ensure_writable_for_tagged`). Si `commit_tagged` échoue **avant** le commit des fragments (par exemple une erreur
d'écriture de `generations.json`), il faut d'abord jeter ces écritures. lucivy ajoute pour cela un
`discard_uncommitted()` public sur `ShardedHandle`, et une porte de faute `tagged::before_commit`. Le témoin injecte
l'échec aux deux endroits : avant le commit des fragments (`discard_uncommitted()`, puis `revert_to(g_base)`) et après
(`tagged::before_root`, `revert_to(g_base)` seul). Le correctif attend la version de lucivy qui porte les deux.

## Premier temps : un échec après le commit des fragments (1er décembre 2026, lucivy 4.5.1)

Fait par la branche `commit-tagged-error-reverts`. Sur une erreur de `commit_tagged(g)`, `flush_blob_store` appelle
`revert_after_failed_tagged_commit` avant de rendre l'erreur : elle lit la génération que la base a validée là où la lit
la garde d'ouverture (`fts_generation:<dossier>`), et ramène l'index à elle (`revert_to`). L'erreur rendue dit
« index revenu à la génération … », ou pourquoi le retour n'a pas eu lieu. Si le retour échoue, ou si la base n'a
validé aucune génération que l'index garde, l'entité est marquée à rebâtir : l'ouverture suivante jette le dossier et le
rebâtit depuis les lignes, au lieu de servir ce que le commit raté a laissé. La règle des générations ne change pas.

Témoin : `catalog::failed_tagged_commit_tests::a_failed_tagged_commit_does_not_serve_its_document_after_a_normal_close`
(test de lib, catalogue en fichiers sur une base sur disque). Un crochet de test sous `#[cfg(test)]`
(`FAIL_AFTER_TAGGED_COMMIT`, armé par dossier) fait échouer l'étape juste après que l'appel lucivy a réussi ; puis
`shutdown()` et réouverture. Rouge sur master (le document du commit raté servi : 1 au lieu de 0), vert avec le
correctif ; le dossier est à la génération que la base a validée.

## Second temps : un échec avant le commit des fragments (attend lucivy 4.6)

Pas fait. Tant que des documents ne sont pas commités, `revert_to` refuse (`ensure_writable_for_tagged`) : en 4.5.1, ce
cas tombe aujourd'hui dans la branche « retour impossible », l'entité est marquée à rebâtir et l'ouverture suivante
rebâtit depuis les lignes. Le geste juste attend lucivy 4.6 : `discard_uncommitted()` puis `revert_to(g_base)`, avec un
témoin par la porte de faute `tagged::before_commit`. Le ticket reste ouvert pour ce temps-là.
