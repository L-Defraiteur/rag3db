# Le rôle « large » livré est vide, et le rapport n'a pas de modèle

- **État** : ouvert (1er décembre 2026), session everything declarative, trouvé en jouant le parcours de démo.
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
