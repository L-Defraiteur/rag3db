# Continuer une page d'usage Customer au-delà du relais initial

- **État** : ouvert, extension du contrat de lecture à qualifier séparément
- **Famille** : produit
- **Gravité** : détail incomplet quand l'API renvoie un curseur
- **Atteignable en service** : oui, si /v1/me/usage répond next_cursor non nul
- **Touche rag3weaver** : oui, relais et page d'usage
- **Pour** : nect4r-main
- **Signalé par** : lecture du contrat de la page Ruche, 3 décembre

L'OpenAPI nect4r autorise Cursor/Limit sur GET /v1/me/usage. Le contrat du relais
qualifié et demandé pour le lot B ne transmet que month et group_by. La page
initiale ne peut donc pas lire la suite d'un détail paginé sans changer cette
frontière. Elle ne doit pas se dire complète : affiche un avis explicite si
next_cursor est non nul, tout en séparant les totaux mensuels fournis des lignes.

Définir l'extension bornée du relais, sans paramètre account/tenant/ledger ni
route supplémentaire, puis témoins rouges/verts de continuation, curseur refusé,
contexte stable et refus de mélange de mois/groupes. La clé reste chez l'hôte.
Aucun contournement dans le lot initial, aucun total calculé depuis la seule page.

Fin : suite des lignes accessible et qualifiée depuis le navigateur, contrat de
relais mis à jour explicitement, CI/pousseur verts et livraison vérifiée.
