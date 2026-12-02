# Terminer search_in_files hybride

- **État** : en cours, lot 1 repris le 2 décembre après le départ donné par Lucie
- **Famille** : produit
- **Gravité** : planification, recherche de passages dans les fichiers et sorties volumineuses
- **Atteignable en service** : non pour ce lot non déposé ; outil prévu dans le catalogue
- **Touche rag3weaver** : oui, recherche hybride et nœuds de graphe
- **Pour** : codeparsers
- **Signalé par** : Lucie ; docs/codeparsers/02-12-2026/01-rapport-de-la-session.md, sections En cours et Reprendre

## Reprise

Le lot 1 est poussé sur codeparsers/search-in-files : témoins rouges sur
0f549edd2e, six témoins verts et suites graph_tool/node_factories annoncés sur
076e85e69abba2ab6ab21c51b545611362370429. Les journaux bruts restent à localiser.
Le rapport ne reliait pas cette action à un ticket ; ce ticket régularise la reprise.

Valider check_features sur la tête exacte à déposer à luciepc, sous poste cpu
et timeout, avec target propre à la session et lib épinglée. Diagnostiquer tout
rouge avant rejeu. La procédure actuelle confie la passe complète au pousseur ;
le lot ne touche aucun chemin exigeant une suite additionnelle dans
required_suites.txt. Préserver les lots déjà en file. Ne pas redéposer les
poignées avant atterrissage vérifié de witness-hosts-close-2.

## Suites et clôture

Déposer le lot 1 avec son attestation et son témoin nommé. Réaliser ensuite le
lot 2 (source output:, option search de ToolOutputLimit) avec rouge puis vert,
puis élargir la mesure de qualité avec banc. Mettre à jour README et preuves
visibles avant dépôt. Fermer quand les lots autorisés sont atterris et leurs
limites documentées ; un dépôt ne suffit pas.
