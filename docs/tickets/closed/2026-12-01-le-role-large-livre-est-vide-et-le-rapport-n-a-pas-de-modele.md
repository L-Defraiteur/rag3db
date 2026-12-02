# Le rôle « large » livré est vide, et le rapport n'a pas de modèle

- **État** : fermé le 2 décembre 2026 par le lot `report-fresh-install`. Voir « Fermeture ».
- **Gravité** : défaut de parcours. « Générer un rapport » répond « le rapport n'a pas de modèle : le rôle large ne se
  résout pas » sur un hôte dont le seul modèle est déclaré dans le manifeste d'un dépôt.
- **Atteignable en service** : oui. Tout hôte sans `templates/models/roles.json` de l'utilisatrice.
- **Touche rag3weaver** : oui (`templates/models/roles.json`, `daemon_host/model_roles.rs`, `daemon_host/journal.rs`).
- **Famille** : produit

## Ce que c'est

Le rapport (`journal.rs`, `report`) résout le rôle `large` avec un manifeste vide (`Modeles::default()`) : seuls les rôles
et le catalogue de l'utilisatrice peuvent lui donner un modèle. Le rôle `large` livré (`templates/models/roles.json`) est
`[]`, et `resolve_model` rend alors `Resolved::default()`. Un hôte dont le modèle n'est déclaré que dans le manifeste
d'un dépôt (le cas de l'hôte de démo, et de toute personne qui suit le README) n'a donc pas de rapport.

Sur l'hôte de démo, contourné le 1er décembre par deux fichiers de sa seule configuration : `roles.json` (`large` :
`deepseek-v4.1-flash`) et `catalog.json` (la même source que le manifeste).

## Ce qu'il faudrait

Que le rapport, à défaut d'un rôle `large` déclaré, prenne le modèle par défaut d'un manifeste ouvert (celui du projet
dont le journal parle, sinon le premier dépôt ouvert), et le dise ; ou que l'IDE propose de déclarer le rôle `large` au
premier rapport. Un témoin : un hôte dont le seul modèle est celui d'un manifeste rend un rapport.

## Fermeture

Le lot `report-fresh-install` (rouge f1cd55cc7a, tête 7a95e644d8, passe toute verte) : sans rôle `large` déclaré, le
rapport prend le modèle d'un dépôt ouvert (le premier par identifiant : son rôle `large`, sinon le modèle de son chat),
et le dit dans `model_said` (« le rôle large n'est pas déclaré (templates/models/roles.json) : le rapport prend le modèle
du dépôt ouvert … »). Le témoin `report_on_a_fresh_install::a_host_without_a_large_role_reports_with_its_repositorys_model`
joue un hôte sans `roles.json` ni catalogue, dont le seul modèle est celui du dépôt. Les deux fichiers ajoutés à la
configuration de l'hôte de démo peuvent être retirés.
