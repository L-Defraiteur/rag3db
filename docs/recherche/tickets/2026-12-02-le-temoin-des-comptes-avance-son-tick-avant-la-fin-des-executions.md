# Le témoin des comptes avance son tick avant la fin des exécutions

- **État** : ouvert, repris le 2 décembre 2026
- **Pour** : recherche
- **Famille** : produit
- **Gravité** : témoin intermittent, occurrence attendue sautée par chevauchement
- **Touche rag3weaver** : oui (`src/backend_schedules_accounts_tests.rs`, témoin uniquement)
- **Atteignable en service** : non ; le produit refuse volontairement deux occurrences simultanées du même compte.
- **Signalé par** : passation Recherche du 2 décembre, section Reprendre, branche schedules-per-account.

## Constat et rouge conservé

Sur 8b6b7e0f25 puis c51e566a914194c52ecb97c75683e315c701c7fc (commit documentaire vide),
le témoin `a_closed_account_does_not_play_and_an_account_added_is_taken_at_the_next_tick`
enchaîne les ticks 11h et 12h sans attendre la première exécution de `open`.
Le moteur saute donc légitimement la deuxième occurrence : 1 exécution au lieu des 2 attendues.
Les journaux PC `~/.cache/rag3weaver-build/recherche/pool-green.log` et `pool-lib.log`
conservent ce rouge, avec la ligne « la précédente tourne encore » et le contrôle
`[check: the-open-account-plays]` (left 1, right 2).
Le journal de reprise distinct `accounts-resume-02dec-red.log` vise le SHA c51e566 exact,
sous poste cpu/timeout15m, sans écrasement des anciens logs.

## Correction attendue

Faire de `settled` une attente bornée explicite de la file vide ET du registre vide,
avec échec explicite à expiration. Attendre cette fin entre les deux ticks du témoin.
Ne pas changer le moteur, ses dates, la règle de non-chevauchement ni les assertions
comptes ouvert/fermé/nouveau. Vérifier le témoin puis les suites schedul et check_features
sur un SHA poussé propre. Le parent declared-schedules-2 est encore en queue : aucun dépôt
indépendant du lot avant son atterrissage. Aucun retrait de worktree ni tâche LiteLLM.

## Reprise du soir

Le ciblé sur c51e566 passe seul (1/0/0, 0,31 s), après compilation 1m13s :
la première exécution finit cette fois avant le tick. Ce résultat ne remplace
pas les deux rouges conservés ; il confirme une course dans le témoin. Aucun
rejeu aveugle. Correctif du témoin seul : attente file+registre et assertions
de fin dans settled, appel entre 11h et 12h. Validation du SHA corrigé à faire.

## Qualification de la reprise

Les journaux PC accounts-resume-02dec-{red,green}.log sont terminés RC0/RC0 :
le ciblé suffixé red a PASSÉ cette fois (1/0/0), le corrigé schedul passe
22/0/0 sur 7363dfc9f920a984214438b9f3aa8c1b85f26b05. Les anciens rouges
pool-green/pool-lib restent les preuves de la course, jamais remplacés par ce rc0.

check_features sur cette tête propre a refusé AVANT Cargo l'en-tête du présent
ticket : Gravité/Touche manquants et famille témoin non admise. Journal distinct
accounts-resume-02dec-features-7363.log conservé (RC1/CHECK_FEATURES ROUGE tickets).
Correction bornée aux trois champs ; famille produit selon la nomenclature du
contrôle, sans changement Rust. Qualification à reprendre sur la nouvelle tête
exacte propre, sans doublon. Le dépôt enfant attend toujours la fusion effective
du parent recherche-declared-schedules.

## Suivi du pousseur, 3 décembre05:44

Le lot est déposé, pas intégré : première passe ROUGE navigateur,115/2/0,
préconditions ancre et entrée chat distinctes du témoin de tick corrigé.
Bruts archivés25fichiers757838B (manifeste5b9f9e73e45a126be3a3c248fa6c9329ff20d52d3f348fc5bffbff4d65e6cf8e),
PC+copie locale vérifiée. Suivi partagé sur le ticket existant CP
2026-12-03-deux-refus-navigateur-du-train-poignees-et-backend.md, commit577d08d381,
ancre sur ticket ED cité dans le rapport Recherche02-12/02.
Seconde passe AUTO23e415fc53 encore en cours au relevé ; aucun verdict final
anticipé, aucun rejeu/redépôt manuel et aucune attribution au changement de tick.
Le présent suivi est sur la branche documentaire, source1b5c inchangée en file.

## Retour officiel définitif du dépôt, 3 décembre06:18:14

Le lot est RENDU ROUGE navigateur, sorti de file, non atterri. Train23e415
114/3/0 (deux entrées PRETE avant scénarios et champ focus non monté) ; isolé
378b2755ab116/1/0 (dataset.lit de l'ancre). Archives distinctes16fichiers
chacune PC+local sans écart, hashes et tickets propriétaires dans rapport
Recherche02-12/02. Aucun de ces refus n'établit une cause du changement de tick.
Aucun redépôt identique ; attendre correction/base compatible et qualification
exacte avant nouvelle proposition. TTY poursuit sa file, non touchée ici.
