# Un xls de LibreOffice perd ses booléens et ses dates à la lecture

- **État** : ouvert (1er décembre 2026, écrit par G)
- **Pour** : G (optimiseur), avec la lecture des tableurs
- **Famille** : produit
- **Gravité** : moyenne. Une colonne de dates ou de booléens d'un `.xls` sort en entiers : un agent qui la lit, la décrit
  ou la filtre voit 45363 au lieu du 12 mars 2024, et 1 au lieu de vrai.
- **Atteignable en service** : oui, dès qu'un `.xls` est lu (`ReadDocumentNode`, les vues des documents)
- **Touche rag3weaver** : oui (`docparsers::read_values`, par calamine 0.38)

## Ce que c'est

La fixture `tests/fixtures/documents/types.xls` (faite par LibreOffice 26.8 depuis `types.fods`, le 1er décembre 2026)
porte un booléen et une date typés. calamine 0.38 (`open_workbook_auto`) les rend ainsi :

```
[String("Places"), String("Prix"), String("Neuf"), String("Livraison"), String("Mixte")]
[Int(5), Float(12500.5), Int(1), Int(45363), String("12 500 €")]
[Int(4), Int(9990), Int(0), Int(45383), Int(9900)]
```

Le booléen (`Neuf`) et la date (`Livraison`) sortent en `Int`. Leur nature vit dans le format de nombre de la cellule
(un enregistrement XF du xls), que calamine ne relie pas ici à un type. Le même fichier en `.ods` ou en `.xlsx` les
garde. Le `.xlsb` de calamine garde aussi ses dates.

## Ce qu'il faut

1. Lire le format de nombre des cellules d'un `.xls` (calamine expose-t-il les XF ou les formats en 0.38 ou en 0.39 ?), et
   rendre une date pour un format de date, un booléen pour un format booléen.
2. À défaut, le dire : `describe_document` signale qu'un `.xls` ne garde pas ses dates ni ses booléens, et propose de
   le convertir en `.xlsx` ou en `.ods`.

Témoin à durcir alors : `dataflow::document_nodes::tests::an_xls_is_read_by_its_values`, qui ne vérifie aujourd'hui
que l'entier, le nombre et la colonne mêlée.
