# Intégrer les paliers de tarif et `Money` dans nect4r

- **État** : ouvert, dépend de deux atterrissages
- **Famille** : produit
- **Gravité** : réponse de facturation incomplète — nect4r n'applique pas encore les paliers de contexte long
- **Atteignable en service** : oui, le calcul du coût d'un appel utilise encore son contrat actuel
- **Touche rag3weaver** : oui (`Tariff::rates`, `Money` et leur intégration dans le dépôt nect4r)
- **Pour** : nect4r-2
- **Signalé par** : rapport `docs/nect4r-2/02-12-2026/01-rapport-de-la-session.md`, suite du lot des prix

## Prérequis impératifs

Ne commencer aucune intégration avant que les deux têtes soient réellement atterries et vérifiées sur le master courant :

- `nect4r-2-tariff-tiers-3`, branche `nect4r-2/02-12-2026-tariff-tiers-3`, tête observée
  `e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8` ;
- `money-core`, branche `money-core`, tête observée
  `5d6ca00fab0c9e0f3a67aa5d275f5f5e995fc395`.

Ces SHA sont un instantané du 2 décembre, pas une preuve d'atterrissage. Lire `queue.tsv`, le journal et les branches
fraîches à la reprise ; ne pas dupliquer ni supposer un lot « poussé » avant la fusion effective.

## Demande

Dans un worktree neuf du dépôt nect4r, mettre à jour le `rev` de rag3weaver, lire les champs de paliers LiteLLM
(`input_cost_per_token_above_200k_tokens` et équivalents), appliquer `Tariff::rates(prompt_tokens)` au coût complet de
l'appel et faire passer `Cost` en `Money` de scale 6, avec arrondi vers le haut conforme aux contrats existants.

## Pour fermer

Les témoins rouge puis vert couvrent la lecture des paliers, la parité des tarifs sans palier, les bornes de chaque
tier et l'arrondi monétaire ; CI nect4r verte et preuve du `rev` réellement utilisé.
