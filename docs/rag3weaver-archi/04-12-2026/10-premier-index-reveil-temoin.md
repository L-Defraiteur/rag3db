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
