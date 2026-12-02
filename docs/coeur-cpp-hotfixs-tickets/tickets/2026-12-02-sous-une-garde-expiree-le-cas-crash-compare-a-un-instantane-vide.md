# Sous une garde expirée, le cas Crash compare la base rejouée à un instantané vide

- **État** : ouvert (2 décembre 2026)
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
