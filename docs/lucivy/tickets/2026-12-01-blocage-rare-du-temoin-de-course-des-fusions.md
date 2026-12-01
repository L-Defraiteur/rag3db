# Blocage rare du témoin de course des fusions étiquetées

- **État** : ouvert (1er décembre 2026).
- **Gravité** : un test qui reste bloqué ; la cause, et si un appelant peut la rencontrer, restent à établir.
- **Atteignable en service** : à établir.
- **Touche rag3weaver** : à établir (le chemin est `commit_keeping_generation`, `commit_tagged`, `wait_merges_quiet`).
- **Famille** : moteur
- **Pour** : lucivy
- **Signalé par** : lucivy, en chassant la course de `generations.json` avant la 4.6.0 (1er décembre 2026)

## Ce qu'on a vu

`lucivy_core/tests/test_tagged_generations.rs`, `a_merge_finished_after_a_tagged_commit_keeps_its_generation` (30
générations de 8 × 12 documents, un `commit_keeping_generation` par paquet, `commit_tagged(g)` puis
`wait_merges_quiet()`), joué par son binaire release à luciepc (charge 10 à 14 sur 24 cœurs), un passage à la fois :

| version | passages | bloqués au-delà de 400 s | durée des autres |
|---|---|---|---|
| 4.5.1 (e5a5329) | 25 | 4 (les passages 4 à 7, consécutifs) | ~100 s |
| 4.6 corrigée (1518d86) | 25 | 0 | 96 à 108 s |
| 4.6 corrigée, une autre passe | 20 | 1 (le passage 11) | 96 à 104 s |

Aucune assertion n'échoue : le test ne rend pas la main. Antérieur à la 4.6. Les blocages viennent en séries
consécutives, ce qui fait penser à un pic de charge de la machine autant qu'à un interblocage ; rien ne le départage
encore. En CI (GitHub), le test passe en une dizaine de secondes et n'a jamais été vu bloqué.

Les piles n'ont pas pu être relevées : `eu-stack -p` rend « Opération non permise » (luciepc interdit `ptrace` sur un
processus qu'on n'a pas lancé, `kernel.yama.ptrace_scope`) ; ce réglage n'a pas été touché.

## À faire

1. Relever les piles d'un passage bloqué : lancer le binaire **sous** `eu-stack` ou `gdb -batch -ex 'thread apply all
   bt'` (un processus enfant de l'outil n'a pas besoin de `ptrace_scope`), ou demander à Lucie d'ouvrir `ptrace`.
2. Départager charge et interblocage : rejouer sur une machine calme (seul sous `poste cpu`), et si un blocage reste,
   lire les piles : `wait_merges_quiet`, les permis de fusion (`merge_permits`), le planificateur de luciole.
3. Si c'est un interblocage, témoin rouge d'abord, puis correctif.

Scripts de la chasse : `~/.cache/rag3weaver-build/lucivy-gc/hang.sh` et `stack.sh` à luciepc.

## Suite du 1er décembre au soir

Le binaire 4.5.1, avec ses tables de lignes, lancé **sous** `gdb -batch` (pas de `ptrace_scope` à franchir), sous
`poste cpu`, pour relever les piles au premier dépassement de 400 s : **40 passages sur 40 verts**, de 91 à 136 s,
aucun blocage (`lucivy-gc/gdb.sh`). Les blocages vus jusque-là sont toujours venus en **séries consécutives** (4 à 7,
24 à 30, puis 11), jamais isolés : cela penche vers un état passager de la machine plutôt que vers un interblocage, sans
le prouver, `gdb` changeant aussi le minutage. Pas de piles à ce jour. À la prochaine série, relever les piles tout de
suite (la commande est prête), et noter ce que la machine faisait (`poste --qui`, charge, disque).

**À comparer** : codeparsers a vu deux gels de deux minutes de rag3weaver en 4.5.1 sur « plein texte du code : rendu
en cours » (22 novembre), même allure ; il relève les piles de l'hôte au prochain.
