# Passe réelle « catalogue » du témoin 1, sur le forfait ChatGPT

5 décembre 2026, 13 h 13. Même harnais que la passe du compte rendu 02
(`a_real_catalogue_pass_of_the_shop_on_the_declared_model`, tête `f1951c70c6`), même modèle (`gpt-6.2-sol`, par le
relais de luciepc, lancé pour la passe seulement). Seule la demande change. Elle dit maintenant le livrable :

> Voici l'export de mon magasin (pieces/magasin-export-sale.xlsx) et la liste de nos produits (pieces/produits.json).
> Fais-en un catalogue que mes clients pourront interroger eux-mêmes, par exemple « céréales sans gluten à moins de
> 3 € », et donne-moi déjà la réponse à cette question.

Preuves à luciepc : `~/.cache/rag3weaver-build/banc-passe-reelle-magasin-catalogue-20261205-1313/` (film, trace, fil,
verdict, alignement).

## Ce que l'agent a livré

**Un catalogue, mais sous la forme d'un site statique, sans aucun de nos backends.** Dans le dépôt du magasin :

- un script `generer_catalogue.py`, qui lit les deux pièces : le XLSX ouvert en zip, et le JSON ;
- une page `public/index.html` de 16 produits, avec une recherche par nom ou par marque et des filtres « céréales »,
  « sans gluten » et budget ;
- un test de la recherche sous Node, qu'il a écrit lui-même et qui passe. Cinq vérifications : les prix attendus,
  « moins de » qui exclut le prix exact, « max » qui l'inclut, la recherche sans accents ;
- le README mis à jour : publier `public/` seulement, jamais l'export de caisse, et comment régénérer la page.

**La réponse est juste.** Les cinq vraies réponses aux bons prix, aucun des sept pièges. Le verdict n'en comptait que
quatre : « Flocons d’avoine » est écrit avec une apostrophe typographique. Le harnais la lit désormais comme celle de la
fixture (`9b1c393028`).

Deux avis à la personne par `notify_user`, un plan ouvert et clos. 300 s en tout.

## La grille

| | chemin idéal (backend `donnees`) | passe « question » (02) | passe « catalogue » |
|---|---|---|---|
| appels du modèle | 12 | 5 | 20 |
| appels d'outils | 12 | 4 | 26 |
| tokens (entrée + sortie) | ~228 000 (estimés) | 91 710 | 476 252 |
| erreurs d'outil | 0 | 0 | 1 (`edit_plan`) |
| appel répété | 0 | 0 | 1 (`read_file README.md`) |
| backend créé | oui | non | non |
| livrable durable | catalogue en base, interrogeable par graphe | aucun | site statique avec recherche |
| réponse juste | oui | oui | oui |

## Les écarts et leur verdict

| écart | verdict | pourquoi |
|---|---|---|
| un site statique plutôt que `create_backend` du gabarit `donnees` | **(a)** | La description de `create_backend` dit « Create a backend from a shipped template (notebook, memory, code…) ». Rien n'y dit qu'un gabarit sert à bâtir un catalogue de données interrogeable, ni qu'un backend peut servir une page à des clients. L'agent ne pouvait pas savoir que c'était le chemin prévu. |
| le XLSX lu par `run_command` (zip et XML), deux fois | **(a)** | Comme dans la passe 02 : rien ne lit une feuille d'une pièce de la tâche. C'est le lot de tty, sous la forme des poignées. |
| `edit_plan` refusé (« plan.items : missing field `status` »), réussi au second essai | **(a)** | Le schéma offert ne dit pas que `status` est obligatoire, alors que le refus l'exige. Il faudrait le rendre obligatoire dans le schéma, ou lui donner `todo` par défaut. |
| le premier test sous Node n'a pas démarré, puis `/usr/bin/node` a marché | **(a)**, notre configuration | Lu dans la trace : `node` se résout par le PATH vers le shim fnm de la machine (`~/.local/state/fnm_multishells/…/bin/node`), et le bac en refuse l'exécution (code 126, « Permission non accordée »). Le message ne dit pas que c'est le bac qui refuse. |
| `read_file README.md` relu une seconde fois | (b) | L'information était là. Pas de correctif. |
| plan, deux avis, vérification de la page | (c) pour le chemin idéal | Un agent qui livre à une personne vérifie et prévient. Le chemin idéal du catalogue devra garder ces pas. |

## Ce qu'on en tire

1. **Le chemin idéal du backend n'est pas celui qu'un agent trouve seul.** Tant que nos outils ne disent pas à quoi
   sert un backend de données, un agent capable fait un site statique, qui est un livrable juste et vérifié. Si nous
   voulons qu'il prenne notre chemin, c'est à la description de `create_backend`, et au catalogue des gabarits qu'elle
   cite, de le dire : par exemple, « `donnees` : un catalogue de données nettoyé, déclaré et interrogeable par
   d'autres ». **Tranché par l'orchestration le 5 décembre : verdict (a).** Le cap de Lucie est que nos agents bâtissent
   avec nos backends ; le site statique reste une réponse juste, mais pas notre chemin. Tickets :
   `docs/everything-declarative/tickets/2026-12-05-create-backend-ne-dit-pas-ce-que-batit-chaque-gabarit.md` et
   `docs/rag3weaver-archi/tickets/2026-12-05-edit-plan-exige-status-sans-le-declarer-obligatoire.md`.
2. **Le coût double les tokens pour un livrable vérifié** : 476 000 tokens, soit 5 fois la question seule. L'essentiel
   vient du contexte qui grossit à chaque pas (20 appels), pas de la sortie, et le forfait n'a pas de coût par appel.
3. Les deux défauts (a) qui reviennent, la lecture d'un XLSX et le schéma d'`edit_plan`, coûtent chacun un ou deux pas
   à chaque passe.

## Améliorations, chacune avec le pas qu'elle aurait évité

1. La description de `create_backend` et la liste des gabarits, avec ce que chacun bâtit et pour qui : elle aurait
   ouvert le chemin du backend, aux pas 6 à 16.
2. La lecture d'une feuille par une référence et les poignées (tty, b1 et b2) : elle aurait évité les pas 6 et 8.
3. `status` obligatoire dans le schéma d'`edit_plan`, ou `todo` par défaut : il aurait évité le pas 2.
4. Le Node de la commande déclarée, à vérifier : il aurait évité le premier test raté.
