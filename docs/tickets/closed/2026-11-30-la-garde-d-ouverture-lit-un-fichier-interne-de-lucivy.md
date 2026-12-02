# La garde d'ouverture du plein texte lit un fichier interne de lucivy

- **État** : fermé le 2 décembre 2026 par la session recherche (lot `lucivy-4-6` : la garde d'ouverture lit la génération commise par l'appel public `lucivy_core::tagged::tagged_generations_at` de lucivy 4.6.0, plus par le fichier).
- **Gravité** : fragilité : un changement du format interne de lucivy casserait la garde d'ouverture sans que la compilation le dise
- **Atteignable en service** : non tant que le format ne change pas
- **Touche rag3weaver** : oui (`src/fts_directory.rs`, `tagged_generation`)
- **Famille** : produit
- **Pour** : recherche
- **Signalé par** : recherche, lot `one-sync-per-write`

## Le pas exact

Pour voir un dossier en avance de la base après une mort entre la synchronisation et les marques, la garde d'ouverture
lit la génération que lucivy a commise en dernier : le champ `current` de son `_generations.json` de racine, lu
directement par `fts_directory::tagged_generation`. C'est un fichier interne de lucivy.

## Pour le fermer

lucivy a ajouté l'appel public `lucivy_core::tagged::tagged_generations_at(path)` (PR #70, tête 4878360), qui lit la
même chose sans ouvrir l'index. Dès qu'une lucivy publiée le porte : passer `Cargo.toml` à cette version, remplacer la
lecture du fichier par cet appel, et rejouer `e2e_generations_kill_between_sync_and_marks`.
