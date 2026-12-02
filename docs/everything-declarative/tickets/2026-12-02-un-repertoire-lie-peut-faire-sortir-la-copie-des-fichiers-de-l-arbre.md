# Un répertoire lié peut faire sortir la copie de fichiers de l'arbre

- **État** : ouvert, constat statique lors de la reprise du parent fichiers ; contre-exemple Rust à écrire/jouer.
- **Famille** : produit
- **Gravité** : perte d'isolement des chemins copiés ; limite préexistante à corriger séparément.
- **Atteignable en service** : oui, create_backend avec files relatif sous un répertoire symbolique de la racine autorisée.
- **Touche rag3weaver** : oui, daemon_host.rs, pieces_of_the_tree et son évolution pièces jointes.
- **Pour** : everything declarative
- **Signalé par** : lecture ED de ce994/c5b2 pendant la reprise du 2 décembre.

Le contrôle refuse absolus/.. et les liens sur le dernier composant, mais joint
root/p puis symlink_metadata sur le fichier final sans vérifier que les parents
résolus restent sous root. Un répertoire root/linked pointant sur un dossier
extérieur, puis files=["linked/outside.csv"], atteint ainsi un fichier régulier
extérieur. Constat par lecture, pas encore rouge observé du vrai helper.
Les quatre témoins existants couvrent le lien final, pas ce répertoire lié.

Écrire d'abord un témoin réel create_backend sur deux dossiers temporaires
sans donnée utilisateur, le voir rouge avant correction ; ensuite refuser la
sortie par résolution des parents avant toute création/copie, sur les deux
origines arbre et pièces de tâche. Garder les refus existants, bornes et
provenance des fichiers. Les courses avec mutations concurrentes des liens
restent un contrat distinct à expliciter, pas une non-forgeabilité sameUID inventée.
Ce suivi ne modifie pas les lots reposés ni ne prétend qu'ils ont jugé ce cas.
