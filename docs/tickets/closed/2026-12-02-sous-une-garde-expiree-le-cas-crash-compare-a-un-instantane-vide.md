# Sous une garde expirée, le cas Crash compare la base rejouée à un instantané vide

- **État** : corrigé (5 décembre 2026, branche `bench-guard-exit-not-lost-answers`)
- **Famille** : moteur (son banc de concurrence)
- **Gravité** : faux rouge d'intégrité ; il cache le vrai constat, une garde expirée sous la charge
- **Atteignable en service** : non (le banc seul)
- **Touche rag3weaver** : non
- **Signalé par** : le juge known_red de la passe du lot `apostrophe-names` (2 décembre 2026, 04 h 50)
- **Pour** : le banc de concurrence

## Le constat

`Launchers/ConcurrencyBench.C7_RandomMix/Thread_Crash` rougit 10 fois sur 10 à luciepc le 2 décembre entre 04 h 58
et 05 h 09, puis 3 fois sur 3 sans le correctif du lot. Il était vert au juge précédent vers 01 h, sur le même moteur.
La machine était alors chargée : pression d'E/S `full avg300` à 15,7 %, kswapd0 actif, charge de 6 à 8. Chaque tour
donne :

- `[bench] GUARD: writers still blocked after interruption; stopping the test process` ;
- `[check: killed] the writer process was expected to die by SIGKILL — exit code 3` ;
- `-- integrity after kill and replay: no violation` (aux 10 tours) ;
- `VIOLATION same-answers: <n> lines only after the replay`, n allant de 14 à 33 ;
- `[check: guard] the engine blocked a writer past the guard`.

Journaux des tours : `~/.cache/rag3weaver-build/mesures-hotfixs/noms-apostrophe/rejeu-Launchers_ConcurrencyBench_C7_RandomMix_Thread_Crash-<tour>.log`
à luciepc.

## La lecture du code

Le processus fils ouvre son instantané (`std::ofstream out(hotDumpPath)`), lance les écrivains par
`launch(LaunchMode::Thread, …)`, puis écrit `integrity::canonicalDump` et se tue par SIGKILL
(`concurrency_bench_test.cpp:400-418`). Quand la garde expire et que les écrivains ne rendent pas la main après
l'interruption, `launch` sort du processus par `std::_Exit(3)` (`bench_harness.h:626-629`). L'instantané reste
alors vide. Le parent compare ce vide à la base rejouée (`compareDumps(before, …)`), et chaque ligne de la base y
paraît « only after the replay ».

**Les violations same-answers sont donc un artefact de la garde**, pas une perte ni un ajout de données :
l'intégrité structurelle après le rejeu est intacte à chaque tour. Le seul constat réel est la garde expirée : un
écrivain bloqué au-delà de la durée du cas. C'est la question à poser machine calme.

## Pour le fermer

- **Le banc** : quand le fils n'est pas mort par SIGKILL, ou que son instantané est vide, ne pas comparer les
  réponses, et dire « pas d'instantané : le fils est sorti par la garde ». Le rouge `[check: guard]` reste, et
  `[check: same-answers]` ne s'ajoute plus à tort.
- **La garde** : rejouer le cas machine calme. S'il est vert, la garde expirée tenait à la charge. S'il rougit
  encore, départager sur master, puis chercher où l'écrivain est bloqué.

## Le correctif (5 décembre 2026)

**Le banc.** Dans `runThenCrash`, quand le fils sort par le code de la garde (`GUARD_EXIT_CODE`, nommé dans
`bench_harness.h`) et que la garde a expiré, le père ne réclame plus sa mort par SIGKILL ni un journal à rejouer. Il
ne compare plus non plus la base rejouée à un instantané que le fils n'a jamais écrit : il dit « not compared, the
writer process left by its guard before writing its snapshot ». La vérification structurelle après le rejeu reste,
et le rouge `[check: guard]` de `runCase` reste le constat.

**Le témoin.** `BenchGuardExit.AWriterLeftByItsGuardIsNotReadAsLostAnswers` : un écrivain dort au-delà de la garde
(200 ms) et du délai de grâce, sans toucher la base ; ses échecs gtest sont captés, et le témoin vérifie qu'aucun
`[check: killed]` ni aucune violation `same-answers` n'est rapporté. Il est rouge sur db42859b5f
(`[check: guard-exit-not-killed]`, `[check: guard-exit-not-lost-answers]`) et vert avec le correctif.

**La garde.** Rejouée machine calme le 2 décembre (passe de 05 h 40), `C7_RandomMix/Thread_Crash` était verte : la
garde expirée tenait à la charge (pression d'E/S à 15,7 %).
