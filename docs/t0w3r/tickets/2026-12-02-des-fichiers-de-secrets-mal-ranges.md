# Des fichiers de secrets mal rangés à la tablette et à luciepc

- **État** : ouvert, le 2 décembre 2026
- **Famille** : produit
- **Gravité** : moyenne. Un secret lisible par tous les utilisateurs d'une machine, et un dossier de secrets qu'une
  commande git courante peut effacer
- **Atteignable en service** : oui, aujourd'hui
- **Touche rag3weaver** : non (nos postes) ; le coffre de `docs/t0w3r/02-12-2026/04-l-admin-et-le-coffre.md` le réglera
- **Pour** : Lucie (les deux gestes sont à elle : aucun agent ne touche à ces fichiers)
- **Signalé par** : t0w3r-main, le 2 décembre 2026, en relevant les noms et les droits des fichiers (jamais leur contenu)

## Ce qui est vu

1. À luciepc, `~/git_workspaces/rag3db/.vault/hf.env` est en mode **644** : tout utilisateur de la machine peut le
   lire. Les autres fichiers de secrets relevés sont en 600.
2. À la tablette, `.vault/` est **dans l'arbre de Lucie**, `~/git_workspaces/rag3db/.vault/`, ignoré par git : un
   `git clean -fdx` dans cet arbre l'effacerait sans retour.

## Ce qui le règle

- tout de suite, par Lucie : `chmod 600 ~/git_workspaces/rag3db/.vault/hf.env` à luciepc ;
- ensuite, la migration dans le coffre (`04-l-admin-et-le-coffre.md`, section 3), qui sort les secrets des arbres git ;
  d'ici là, ne jamais lancer `git clean -x` dans l'arbre de Lucie.
