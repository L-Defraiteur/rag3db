# `edit_plan` exige `status` sans le déclarer obligatoire

- **État** : ouvert le 5 décembre 2026.
- **Famille** : produit
- **Gravité** : un appel refusé et un pas perdu à chaque plan écrit sans `status`. Le modèle le corrige seul au second
  essai.
- **Atteignable en service** : oui, tout équipier qui écrit un plan.
- **Touche rag3weaver** : oui, le schéma d'`edit_plan` offert au modèle, et la lecture d'un plan par l'hôte.
- **Pour** : rag3weaver archi ; attribué par l'orchestration le 5 décembre.
- **Signalé par** : banc, passe réelle « catalogue » du témoin 1, 5 décembre 2026
  (`docs/banc/05-12-2026/03-passe-reelle-catalogue-du-temoin-1.md`, pas 2 de l'alignement).

## Le constat

Le premier `edit_plan` de l'agent (`gpt-6.2-sol`) est refusé : « plan.items : missing field `status` ». Le second, avec
`status` sur chaque élément, passe. Le schéma offert au modèle ne déclare pas `status` obligatoire dans un élément du
plan, alors que l'hôte le refuse s'il manque.

## Ce qu'il faut

L'un ou l'autre, et le dire :
- `status` dans les `required` de l'élément, dans le schéma offert au modèle ;
- ou `todo` par défaut, à la lecture d'un élément sans `status`.

## Comment le vérifier

Un témoin sur faux modèle : un `edit_plan` dont un élément n'a pas de `status` est soit refusé en le nommant comme
obligatoire dans le schéma offert, soit accepté avec `todo`. Dans une vraie passe, l'aligneur ne compte plus
d'`edit_plan` échoué.
