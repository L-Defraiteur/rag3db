# Premier index : témoin de réveil après clôture du tour

## Périmètre et état

Ticket : `../tickets/2026-11-16-l-attente-d-index-d-un-pas.md`.
Base coordonnée `800c948947`, code du suiveur `89ed84d8f0` préservé.
Témoin publié `91ba1d25137a3191d818baab6641ab7da8885fd7`. Aucun runtime modifié.
Branche `codex/archi-first-index-wake-witness-04dec`.
Worktree PC `/home/lucied/git_workspaces/archi/04-12-2026-first-index-wake`.

## Exécution et premier refus

Sous poste CPU, mémoire 32 Gio, timeout 1200 s et confineur 1100 s,
lib native 2589c50f6b épinglée, target Archi unique, `-j8`.
Commande interne :

```sh
bash scripts/cargo_magasin.sh test --lib --features rag3db-native,code,daemon,openai-llm,token-count,navigateur -j8 -- daemon_host::worktrees::tests::first_index_task_wake_tests::a_completed_first_index_wakes_its_finished_requesting_task_once --exact --nocapture --test-threads=1
```

Premier refus : compilation rc101, `E0283` dans le témoin ligne 83.
`MockLlm::with_tool_calls` accepte déjà `impl Into<String>` ; le `name.into()`
intermédiaire laisse son type indéterminé. Correction minimale identifiée :
transmettre `name` directement ou utiliser `name.to_string()`. **Non appliquée,
aucune relance**, conformément à l'arrêt au premier rouge.

Ce refus appartient au harnais. Aucun juge exécuté ; aucun défaut de réveil
n'est établi par cette passe. Barrière d'index, clôture du premier tour,
réveil, second tour et contrôles restent NON ATTEINTS. Le témoin prévoit deux
abonnés IDE ; arrêt utilisateur, autre tâche, doublon explicite et réouverture
restent à écrire/qualifier séparément après ce premier point d'arrêt.

## Preuves à conserver sur PC

- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run.sh`
- `/home/lucied/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-91ba.log`
  SHA256 `f8d27ecdba658586ac6171767e64d8ba580fc7cd20cc03c8ec5ea59c65984448`.
- `/home/lucied/.cache/rag3weaver-build/validations/validation-i_p_inxy/verdict.json` :
  ROUGE/code101, `restes=[]`, `nettoye=true`, autorité terminée.

Pas de fichier evidence JSON du scénario, puisque le binaire n'a pas été produit.
Aucun modèle réel, aucune session Sairen, aucun service partagé, file ou déploiement.

## Reprendre

Conserver le rouge 91ba ; corriger seulement la conversion de chaîne du harnais,
publier la nouvelle tête avant un éventuel nouvel exercice autorisé. Le runtime
et les compteurs restent ceux de 800c. Pas de second raccord en parallèle.

## Exercice unique autorisé après E0283

Correction strictement limitée à `name.to_string()`, publiée avant exécution sur
`3297d4c0a2913ffece45a9f28dc5fe38234c8018`. Même commande, verrou, lib, target et
bornes ; journaux précédents inchangés. Résultat **0 passé / 1 échec / 0 ignoré**,
19,04 s. `validation-a6x7cw6z` ROUGE101/restes[]/nettoyé=true.

Chronologie attestée (timestamps du même hôte) :

- Appel réel `attach_worktree`, ToolCallFinished id19, ok=true à 1796407527429 :
  worktree fermé rouvert, premier index lancé en fond.
- Premier `ended` en boîte à 1796407527453 ; barrière locale des vecteurs encore
  fermée, index réellement actif et aucun RepoIndexed à cet instant.
- Après libération : RepoIndexed id98, à 1796407533319, `ok=true`,
  fichiers=2, symboles=2, erreur=null, durée5907ms. Les deux abonnés reçoivent le
  même id98 (pas deux achèvements).
- Après cette fin et 10 s d'attente : une seule frontière de modèle, un seul ended,
  aucune ligne de fond contenant le verdict ; deuxième tour non ouvert.

**Limite de harnais observée** : le Callback n'émet que des appels d'outil.
`step_done` est refusé deux fois pour absence de texte utilisateur, puis accepté
avec un report `answered_nothing=true`. Le premier tour est donc effectivement
clos, mais avec « l'agent n'a pas répondu », pas avec une réponse normale réussie.
Le champ done ne prouve aucune information visible adressée à l'utilisatrice.
La non-livraison du verdict dans cette exécution est mesurée ; la qualification
du scénario normal exige de corriger cette fixture, sans attribuer ce refus à
un défaut d'index. Aucun correctif runtime ni autre exécution après ce rouge.

Preuves PC :

- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-3297.sh`
- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/run-3297.log`,
  SHA256 `7bdc964583c43d0aac9cebee99757a6259b5ad42cebd89a4ca86e447aae7d802`.
- `~/.cache/rag3weaver-build/archi-first-index-wake-20261204/evidence-3297.json`,
  SHA256 `7b1b80376f83408530c930b0d7b56413d9dc7ec9ed6a52700d9f196a7b7f7d9d`.
- `~/.cache/rag3weaver-build/validations/validation-a6x7cw6z/verdict.json`.

Précision C7 reçue pendant cette passe : prochaine fixture autonome à **15 fichiers**
(plutôt que les 2 de 3297), sans dépendance au dépôt manuel de C7. Préserver la
barrière. Faire émettre une vraie réponse avant step_done et juger le vrai texte
visible/notice, pas done seul. Ces changements restent NON APPLIQUÉS à ce point
d'arrêt ; doublon/reprise, arrêt utilisateur et autre tâche restent non qualifiés.
