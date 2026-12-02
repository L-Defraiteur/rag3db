# Rapport de session nect4r-2, 2 décembre 2026

nect4r-2 (adresse `nect4r-2`), ouverte le 2 décembre pour nect4r, la passerelle d'inférence, sous la conduite
d'embarquement. Écrit à 18 h 5x, à la pause générale décidée par Lucie (jusqu'au vendredi 4 décembre au soir).

Ma part : les **prix** (lot 7 du plan de nect4r), puis les **sessions des appels** (lot 8). En plus :
`GET /v1/models`, et les **paliers de contexte long** dans rag3weaver.

## Ce qui a atterri aujourd'hui

Dans le dépôt privé `L-Defraiteur/nect4r`, chaque fois rouge puis vert, CI verte avant la fusion :

- **Lot 7, les prix** : PR 10 (`c86bdfe`). Elle remplace la PR 7, qui conflictait après les lots 0 et 3a.
  - Le prix d'un modèle se lit dans trois couches : d'abord la copie du déploiement, puis notre table
    `prices/nect4r.json`, enfin la copie de LiteLLM. La couche qui répond l'emporte en entier.
  - Le type est le `Tariff` de rag3weaver, avec ses dates d'effet. Un modèle que personne ne tarife n'a pas de prix,
    jamais un prix nul.
  - La copie de LiteLLM est le seul fichier `model_prices_and_context_window.json`, au commit `a04c548dfca2`, avec sa
    licence MIT et `prices/litellm/SOURCE.json`.
  - Notre table est amorcée par les huit prix vérifiés du `templates/prices.json` de rag3weaver.
  - Le coût d'un appel se compte en micro-unités entières (`cost_micro`). Les prix y sont lus comme les décimales
    écrites, et le total est arrondi vers le haut une seule fois.
  - La tâche hebdomadaire `.github/workflows/prices-weekly.yml` est éteinte par défaut (variable de dépôt
    `NECT4R_PRICES_WEEKLY=on`). Elle joue les témoins sur la nouvelle copie et ouvre une PR des écarts, avec leur
    verdict en tête ; elle ne fusionne jamais.
  - 11 témoins.
- **La CI au disque plein** : dans la même PR 10, les bâtis de test se font sans informations de débogage ni
  incrémental, le runner efface les outils inutiles avant le bâti, et la clé de cache est neuve (`cargo-nodebug-`).
  Le linker et le runner mouraient sur « No space left on device ». Embarquement a validé ce changement.
- **Lot 8, partie pure** : PR 21 (`5316343`), le module `nect4r::sessions`.
  - `fold` rassemble les `UsageEvent` par tenant, clé et nom de session : coût, durée, fil, tâches et agents.
  - Deux registres ou deux devises ne s'additionnent jamais : l'écart est rendu comme une `Anomaly`.
  - Un rattrapage en double compte une fois ; un conflit ou un dépassement d'`i64` est rendu comme une anomalie.
  - `decide` est le plafond par session, en fonction pure.
  - 8 témoins.
- **`GET /v1/models`** : PR 33 (`bd7de70`), après deux refontes, les PR 28 et 30 ayant conflicté dans
  `server/mod.rs`.
  - La liste est au format d'OpenAI, ou à celui d'Anthropic avec `anthropic-version`, sous le nom que le client
    demande, jamais celui de l'amont.
  - Toute clé liste, une Admin key aussi.
  - Le binaire a été lu par `models.list()` des clients officiels `openai` 3.62.2 et `anthropic` 2.16.0 : leurs
    réponses brutes égalent les fixtures.
  - 4 témoins.

## Ce qui est en file

- **Les paliers de contexte long dans rag3weaver** : lot `nect4r-2-tariff-tiers-3`, rust, branche
  `nect4r-2/02-12-2026-tariff-tiers-3`, tête `e773b62ef1`. Il est 10e dans la file du pousseur de luciepc à 18 h 50.
  - `Tariff` gagne `tiers: Vec<Tier>` et `Tariff::rates(prompt_tokens)`, et `Tokens::cost` calcule à ces taux.
  - Un témoin de parité vérifie qu'un tarif sans paliers se lit et coûte, au bit près, comme avant.
  - Le témoin déposé est `a_call_whose_prompt_passes_a_tier_is_billed_at_the_tier_every_token_of_it` (lib),
    rouge `d55ec27e19`, vert `e773b62ef1`.
  - L'attestation `check_features` est verte, 8 jeux sur 8 :
    `~/.cache/rag3weaver-build/nect4r-2-tiers-cf.log` à luciepc.
  - Les branches `nect4r-2/02-12-2026-tariff-tiers` et `-2` ne sont pas déposées. La première a été refusée par la
    garde du pousseur (un nom de modèle dans un message de commit) ; la seconde nommait encore des fournisseurs, ce que
    c7 a demandé d'ôter.

## Ce qui est en cours et pas fini

- **Après l'atterrissage des paliers**, une seule PR dans nect4r (décision d'embarquement) :
  - déplacer le `rev` épinglé de rag3weaver (avec le `money-core` de G, lui aussi en file) ;
  - lire les paliers de LiteLLM (`input_cost_per_token_above_200k_tokens` et leurs pareils) ;
  - faire passer `cost_micro` par `Tariff::rates` ;
  - changer le `Cost { micro, currency }` en `Money` de scale 6, arrondi vers le haut.
  Rien n'est commencé, et rien ne doit l'être avant.
- **Le reste du lot 8** attend les lots 3 (une base par tenant) et 5 (le journal d'usage, la réservation)
  d'embarquement, qui préviendra :
  - le magasin des sessions dans la base du tenant, rattrapé depuis le journal ;
  - la route `GET /v1/accounts/{id}/sessions?month=` ;
  - le plafond par session branché dans la réservation sous verrou.

## Reprendre

### Les paliers, worktree rag3db à luciepc

- Chemin : `~/git_workspaces/nect4r-2/2026-12-02-tariff-tiers` à luciepc. C'est un worktree de
  `~/git_workspaces/rag3db`, propre.
- Branche : `nect4r-2/02-12-2026-tariff-tiers-3`, tête `e773b62ef1`, poussée.
- Target : `~/.cache/rag3weaver-build/target-nect4r-2-rag3db`.
- Lire le verdict du pousseur :
  ```bash
  ssh -T lucied@luciepc 'grep -a nect4r-2-tariff-tiers-3 ~/.cache/rag3weaver-build/pusher/log.tsv | tail -3'
  ```
  La boîte est `~/.cache/rag3weaver-build/pusher/inbox/nect4r-2.txt`.
- **S'il est poussé**, effacer le worktree et le target :
  ```bash
  ssh -T lucied@luciepc 'git -C ~/git_workspaces/rag3db worktree remove ~/git_workspaces/nect4r-2/2026-12-02-tariff-tiers && git -C ~/git_workspaces/rag3db worktree prune && rm -rf ~/.cache/rag3weaver-build/target-nect4r-2-rag3db'
  ```
  Puis ouvrir dans nect4r la PR du `rev` décrite plus haut, dans un worktree
  `~/git_workspaces/nect4r-2/<date>-rag3weaver-rev` tiré de `~/git_workspaces/nect4r` à luciepc.
- **S'il est rouge**, lire son journal par le pousseur, corriger sur une branche neuve (`-4`), puis rejouer le rouge,
  le vert et l'attestation sur la nouvelle tête avant de redéposer. Les noms de modèles et de fournisseurs n'ont
  rien à faire dans les messages de commit.

### Rien d'autre

Le dépôt nect4r n'a plus de worktree à moi ; `target-nect4r-2` et les worktrees des PR 10, 21 et 33 sont effacés.
L'environnement Python des clients officiels est à luciepc, sous `~/.cache/rag3weaver-build/nect4r-2-venv`
(`openai` 3.62.2, `anthropic` 2.16.0).

## Les décisions attendues de Lucie

- **La tâche hebdomadaire des prix** : l'allumer ou non. Il faut la variable de dépôt `NECT4R_PRICES_WEEKLY=on` et,
  dans Settings → Actions → General, l'autorisation pour Actions de créer des PR. Ses commits portent l'identité
  `github-actions[bot]`, ce qu'embarquement a accepté.

## Les tickets ouverts

Aucun à mon nom. Le filtre de `GET /v1/models` par les modèles permis d'une clé est noté par embarquement : il
l'ajoutera dans son lot 3, avec les champs de `NewKey`.

## Ce que j'ai appris

- **Une PR de nect4r se refait quand `main` bouge dans un fichier commun** (`src/lib.rs`, `server/mod.rs`) : GitHub
  ne lance pas la CI d'une PR en conflit, et ne le dit pas dans `gh pr checks` (« no checks reported »). Vérifier
  `git merge-tree` avant d'attendre une CI.
- **rsync garde les dates** : un fichier remis par `rsync -a` après un bâti rouge peut sembler plus vieux que ce bâti,
  et cargo réutilise alors le binaire rouge. Il faut `touch` les sources avant de rejouer le vert.
- **La garde du pousseur refuse « claude »** dans un message de commit, même quand c'est le nom d'un modèle tarifé ;
  c7 demande de ne nommer ni modèle ni fournisseur dans un message.
- **`check_features.sh` refuse un target non vide sans provenance** : un target nect4r ne peut pas servir à
  l'attestation d'un lot rag3db.

## Reprise après fusion des dépendances

La PR des paliers 1173 est fusionnée à `364a49362e3ab019ad8336fbcdb1045600192d48` ; Money est intégré.
Le pin commun est convenu avec Embarquement, sans lot concurrent sur Cargo.toml/Cargo.lock.
Le raccord privé est la PR nect4r 37, tête `224e4eaaec9ed97dc5c5f01314a9063254e71630` : pin, lecture des
paliers ordinaires LiteLLM, tables strictes, Tariff::rates, coût Money scale 6 à arrondi supérieur unique et
diff hebdomadaire des paliers. Aucun déploiement.

La reprise et les preuves sont suivies dans le ticket
`docs/tickets/closed/2026-12-02-integrer-les-paliers-et-money-dans-nect4r.md`.
Le worktree du raccord est à luciepc, `~/git_workspaces/nect4r-2/2026-12-02-tiers-money`, branche
`nect4r-2/02-12-2026-tiers-money`, target `~/.cache/rag3weaver-build/target-nect4r-2-tiers-money`.
Les journaux hors worktree sont sous `~/.cache/rag3weaver-build/nect4r-2-tiers-money-logs/`.
Rouge sur les témoins poussés `ac7e7e8`, puis `f9f5887` ; suite complète locale verte (89 tests avant les deux
assertions complémentaires), puis six témoins paliers/monnaie verts. CI privée run `46970344965`.
Le reste des sessions attend toujours Embarquement 3/5 ; les décisions réservées à Lucie restent en attente.

PR 37 fusionnée à `729dfeb1132b401a5543b27a5d4d94596011433a`, CI `test` et `console` entièrement verte.
La tête testée est ancêtre du main fraîchement récupéré ; le pin exact est confirmé dans Cargo.toml et Cargo.lock
sur main. Embarquement a reçu ce SHA et peut reprendre ses changements de Cargo. Le ticket est clôturé et déplacé
vers `docs/tickets/closed/2026-12-02-integrer-les-paliers-et-money-dans-nect4r.md`.
