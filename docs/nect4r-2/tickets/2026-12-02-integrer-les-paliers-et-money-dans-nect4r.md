# Intégrer les paliers de tarif et `Money` dans nect4r

- **État** : ouvert, Money intégré ; attend l’atterrissage des paliers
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

## Reprise du 2 décembre, après le départ de Lucie

Lectures : passation `03-passation-a-codex.md`, amorce « nect4r-2 » de
`04-amorces-quatre-sessions-neuves.md`, rapport du jour, section « Reprendre ».

Vérifications directes sur luciepc, journal disponible jusqu’à 20:21:18 :

- `money-core` figure dans `landed.tsv` ; PR 1159 réellement `MERGED`, commit
  `a021b3b0a0d39674aba845ccb9e466327bb3666e`, ancêtre du `origin/master` fraîchement récupéré.
  Le SHA d’origine a été reposé par le pousseur : la preuve porte sur le commit fusionné.
- `nect4r-2-tariff-tiers-3` reste dans `queue.tsv`, tête exacte
  `e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8`, absent des atterrissages, non ancêtre de master.
  Son worktree à luciepc est propre et à cette tête. Aucun second dépôt ni rejeu lancé.
- La boîte `pusher/inbox/nect4r-2.txt` contient seulement l’avertissement lexical sur
  « passes » (verbe anglais dans le témoin) et l’atterrissage du rapport PR 1139 ; aucun verdict
  rouge du lot des paliers.
- Diff relu : seuil strict, plus haut palier dépassé, cache absent au prix d’entrée du palier,
  multiplicateur batch conservé. Les témoins couvrent seuil exact, cache dans le prompt,
  plusieurs paliers, refus des paliers invalides et parité bit à bit sans paliers.
  Le journal existant `nect4r-2-tiers-cf.log` finit sur `CHECK_FEATURES VERT 8/8` ;
  cela ne remplace pas le verdict d’atterrissage du pousseur.
- Le rouge du train `film-2+1` est attribué dans le journal au témoin
  `daemon_host::worktrees::tests::the_end_of_the_first_index_of_an_attached_worktree_is_published`,
  signalé vert seul trois fois. Il concerne le train précédent, pas un échec observé des paliers.
  Le pousseur poursuit `check-features-nect4r+1` sous verrou CPU ; aucun processus ni lot d’autrui touché.

Premier travail réalisé : audit du lot disponible et consignation des dépendances.
Prochain geste : relire queue/log/landed et la boîte ; si les paliers deviennent rouges, lire le
journal précis avant tout rejeu. Si leur fusion est confirmée, ouvrir le worktree neuf nect4r
prescrit, puis témoins rouge/vert du raccord privé. Jusque-là, aucune modification du dépôt privé.
La tâche hebdomadaire des prix reste une décision de Lucie ; les sessions attendent Embarquement 3/5.
