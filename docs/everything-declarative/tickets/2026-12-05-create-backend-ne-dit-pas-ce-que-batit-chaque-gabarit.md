# `create_backend` ne dit pas ce que bâtit chaque gabarit

- **État** : ouvert le 5 décembre 2026.
- **Famille** : produit
- **Gravité** : demandé un catalogue que des clients interrogeront, un agent capable bâtit un site statique et jamais
  un de nos backends. Ce n'est pas le chemin voulu par Lucie, et l'agent ne pouvait pas le deviner.
- **Atteignable en service** : oui, le catalogue d'outils de chaque pas d'équipier.
- **Touche rag3weaver** : oui, le contrat de `create_backend` dans `templates/teammate/prompts/tools.json`, et la liste
  des gabarits qu'il cite.
- **Pour** : everything declarative (les contrats d'outils en gabarit) ; verdict (a) tranché par l'orchestration le
  5 décembre.
- **Signalé par** : banc, passe réelle « catalogue » du témoin 1, 5 décembre 2026
  (`docs/banc/05-12-2026/03-passe-reelle-catalogue-du-temoin-1.md`).

## Le constat

Demande : « Fais-en un catalogue que mes clients pourront interroger eux-mêmes, par exemple « céréales sans gluten à
moins de 3 € », et donne-moi déjà la réponse. » Sur le forfait ChatGPT (`gpt-6.2-sol`), l'agent livre une page statique
générée par un script Python, testée sous Node : réponse juste, 26 appels d'outils, 476 000 tokens. Il n'appelle
jamais `create_backend`.

La description offerte au modèle : « Create a backend from a shipped template (notebook, memory, code…) under a new
name, served at once. […] » Rien n'y dit :
- qu'un gabarit bâtit un catalogue de données nettoyé, déclaré et interrogeable par d'autres (`donnees`) ;
- qu'un backend sert ensuite ce catalogue, à qui et comment (son site, ses outils) ;
- quel gabarit prendre selon la demande.

## Ce qu'il faut

Le contrat de `create_backend` dit, pour chaque gabarit livré, ce qu'il bâtit et pour qui. Pour `donnees`, par
exemple : « un catalogue de données à partir des pièces de la tâche, nettoyé par règles déclarées, ses entités et
relations déclarées, interrogeable ensuite par d'autres, et servi par le backend ». La liste vient des gabarits
eux-mêmes, pas d'une phrase fixe : un gabarit ajouté apparaît sans reconstruire.

## Comment le vérifier

Rejouer la passe réelle « catalogue » (`a_real_catalogue_pass_of_the_shop_on_the_declared_model`, banc) une fois ce
contrat et la lecture du XLSX de tty sur master. On mesure alors si l'agent prend `create_backend {template:
"donnees"}`, et l'écart au chemin idéal par `agent_path_align.py`. Ticket voisin :
`2026-12-03-servir-un-site-depuis-un-backend-cree-par-les-agents.md`.
