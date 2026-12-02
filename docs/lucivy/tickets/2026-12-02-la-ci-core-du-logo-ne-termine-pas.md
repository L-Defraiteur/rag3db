# La CI core de la PR du logo reste en cours plus de cinq heures

- **État** : ouvert ; durée anormale observée, cause non établie, aucun rejeu.
- **Famille** : moteur
- **Gravité** : moyenne ; empêche la fusion du logo et peut bloquer la qualification du moteur.
- **Pour** : lucivy
- **Atteignable en service** : non établi, observation de CI uniquement.
- **Touche rag3weaver** : à établir ; aucun incident hôte déduit.

PR74 readme-logo5df0273416b8a47dd8b9a5d55eddbc9868a12b5d :21contrôlesSUCCESS,
lucivy-core and lucivy-cpp IN_PROGRESS depuis2026-12-02T14:23:51Z,
toujours en cours au relevé après19:40UTC. Ce contrôle est Ubuntu,
étape lucivy-core en cours ; ce n’est pas un job macOS sans runner.
Job143534137557, run46902081514. Métadonnées dans
../02-12-2026/preuves/lazy-writer-resume/logo-core-job.json.md.
Téléchargement de son journal par API essayé une fois : HTTP404, codeCLI1,
aucun journal exploitable. Aucun cancel/rerun ni fusion.

La PR75 de l’écrivain paresseux a également ce contrôle en cours, durée plus
courte ; pas de même cause prétendue. Le ticket2026-12-01 de blocage rare du
témoin de fusions est un contexte, pas l’identification du test ici bloqué.

Suite : récupérer le journal dès disponibilité/fin ; identifier compilation
ou test précis et cause avant toute relance. Si répétition d’un gel identifié,
préparer une observation bornée avec piles, sans changer ptrace_scope ni tuer
un processus d’autrui. Fusion74 seulement au22/22 ; aucune publication.
Fin : cause documentée et contrôle terminé avec résultat réel, sans compter
une attente, annulation ou absence de test comme un vert.

Précision lors de la fin dePR75 : son run CI46953994320 est terminé success
(core inclus à20:00:38UTC). Ses deux dernières annulations étaient des jobs
build Node macOS sans runner, résolus par relance ciblée/tentative2 avant
fusion75. Cela ne démontre ni la cause ni la résolution du contrôle74 ;
ce ticket74 reste ouvert et n’est pas clos par l’intégration75.
