# ScopeContent a un document de plein texte de plus que ses lignes, sans arrêt

- **État** : ouvert, le 30 novembre 2026
- **Gravité** : à voir : un document de plein texte sans ligne peut sortir d'une recherche et ne mener à rien
- **Atteignable en service** : à voir (relevé sur un écrivain de témoin qui n'a pas été arrêté)
- **Touche rag3weaver** : oui (le plein texte de l'entité ScopeContent, l'écrivain par générations)
- **Famille** : produit
- **Pour** : recherche
- **Signalé par** : recherche, pendant le lot `one-sync-per-write` (l'e2e `e2e_generations_kill_between_sync_and_marks`)

## Le pas exact

Pour comparer une réouverture après une mort à un état connu, l'e2e du lot a relevé, index par index, le nombre de
lignes et de documents du plein texte d'un écrivain qui passe **sans arrêt**, au même paquet. ScopeContent y avait
**301 documents pour 300 lignes**. Les autres entités étaient à égalité. La comparaison a donc été faite avec un
écrivain tué au même paquet (`KILL_IN_BATCH=2`), et non avec celui sans arrêt.

## Pour le fermer

Rejouer l'écrivain sans arrêt, lister l'uuid du document en trop (dans le plein texte de ScopeContent, absent des
lignes), et trouver qui l'écrit : un retrait de ligne sans retrait de son document, un morceau dédoublé, ou un
document repris d'une génération relâchée. Témoin : à la fin d'une passe sans arrêt, chaque entité a autant de
documents que de lignes.
