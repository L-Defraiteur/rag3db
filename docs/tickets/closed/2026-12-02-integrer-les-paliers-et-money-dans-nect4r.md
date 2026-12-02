# Intégrer les paliers de tarif et `Money` dans nect4r

- **État** : fait, nect4r 729dfeb1132b401a5543b27a5d4d94596011433a (PR 37, CI verte)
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

## Raccord privé après levée de dépendance

La PR des paliers 1173 est réellement MERGED à `364a49362e3ab019ad8336fbcdb1045600192d48`,
ancêtre du master relu sur luciepc. Ce pin comprend Money ; Embarquement l’a confirmé et réserve les
fichiers Cargo à ce lot (pas de changement concurrent de pin/lock).

PR unique : https://github.com/L-Defraiteur/nect4r/pull/37 ; tête initiale du correctif
`224e4eaaec9ed97dc5c5f01314a9063254e71630`. Le worktree neuf est à luciepc,
`~/git_workspaces/nect4r-2/2026-12-02-tiers-money`, branche `nect4r-2/02-12-2026-tiers-money`,
base nect4r `e6516ee`. Target propre : `~/.cache/rag3weaver-build/target-nect4r-2-tiers-money`.

- Rouge constaté après push : `ac7e7e8` (trois témoins), puis `f9f5887` (quatre, dont le diff de paliers).
- Correctif : pin Cargo et lock (seuls rag3weaver et rag3weaver-ir changent), paliers ordinaires LiteLLM,
  tables strictes, Tariff::rates sur le prompt complet, Money scale 6, un arrondi supérieur du total,
  refus des débordements. Le diff hebdomadaire montre les changements de paliers.
- Suite complète `cargo test --locked` verte sous poste cpu ; six témoins paliers/monnaie verts,
  aucun ignoré, dont devise, bornes, cache, batch, décimales et débordements.
- Journaux hors worktree : `~/.cache/rag3weaver-build/nect4r-2-tiers-money-logs/`
  (`red.log`, `red-diff.log`, `pin.log`, `green.log`, `money.log`).
- CI privée en cours : run `46970344965`, jobs `test` et `console` (ce dernier joue aussi Rust avec console).
  Le ticket reste ouvert jusqu’au verdict et à la preuve finale du pin.

Le contrat autonome est décrit dans nect4r, `docs/02-12-2026-tiered-prices-and-money.md` et `prices/README.md`.
Aucun déploiement, secret, appel fournisseur ou activation de tâche hebdomadaire. Le raccord des sessions et du
journal reste chez Embarquement (lots 3/5).

## Clôture et preuve finale

PR nect4r 37 réellement MERGED à `729dfeb1132b401a5543b27a5d4d94596011433a`.
La tête testée `224e4eaaec9ed97dc5c5f01314a9063254e71630` est ancêtre de `origin/main` fraîchement
récupéré. Cargo.toml et Cargo.lock lus sur main épinglent tous deux exactement
`364a49362e3ab019ad8336fbcdb1045600192d48`.

CI privée https://github.com/L-Defraiteur/nect4r/actions/runs/46970344965 entièrement verte :
`test` (3 min 33 s) et `console` (2 min 56 s), dont les tests Rust avec console embarquée.
Journal complet conservé dans `nect4r-2-tiers-money-logs/ci.log` à luciepc.
Le SHA fusionné et la libération des fichiers Cargo ont été transmis à Embarquement pour ses futurs lots.
Aucun déploiement effectué. Les décisions de Lucie et les sessions Embarquement 3/5 restent hors de ce ticket clos.
