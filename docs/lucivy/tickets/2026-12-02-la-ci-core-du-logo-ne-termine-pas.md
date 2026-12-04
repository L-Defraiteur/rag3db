# La CI core de la PR du logo reste en cours plus de cinq heures

- **État** : ouvert ; annulation au plafond de six heures établie, blocage localisé, cause interne non établie, aucun rejeu.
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

## Reprendre — 3 décembre, luciepc exclusivement

Le journal du run 46902081514, tentative 1 sur
5df0273416b8a47dd8b9a5d55eddbc9868a12b5d, est désormais disponible.
Le job 143534137557 est terminé CANCELLED le 2 décembre à 20:24:06 UTC.
Annotation : dépassement du maximum de six heures. Un runner était alloué
(GitHub Actions 1000029785) : aucune attente de runner ici.

L’étape lucivy-core est annulée ; lucivy-cpp est SKIPPED, donc non validée.
Le dernier exécutable commencé est test_merge_drops_dead_ids, à 14:32:48 UTC.
À 14:33:48 UTC, deux tests dépassent 60 secondes sans résultat ultérieur :
- a_merge_drops_the_ids_of_deleted_documents ;
- maintain_gives_back_the_dictionary_of_deleted_documents.

Cela localise le gel sans établir le verrou ou la cause interne. Ce ne sont
pas les noms du témoin de course test_tagged_generations déjà en ticket.
Le fichier de ces deux tests ne diffère pas entre la tête CI et la tête
593928a97c66de45436036741c676784daf6ef7c qualifiée pour PR75.
PR75 fusionnée et verte ne ferme donc pas ce défaut intermittent.

Preuves privées sur luciepc :
/home/lucied/.cache/rag3weaver-build/lucivy-paresseux/ci74-finish-20261203/
(job.json, run.json, annotations.json, job.log).
Journal brut : 112363 octets ; SHA256
 d656ee4534ae284c336a3bfb5a1039daa4fda0d0917c433afc67e64c7f8dd98a.
Aucun journal copié vers la tablette, aucune relance de CI ni fusion74.

Porteur : lucivy. Suite autorisée : lire le parcours purge/maintenance et
préparer une observation bornée des deux tests sur le SHA CI, sous poste cpu,
avec GDB dès le lancement pour recueillir les piles si le gel revient.
Les anciens scripts ciblent un autre test et bouclent : ne pas les rejouer
à l’identique. Ne modifier ni ptrace_scope ni processus d’autrui.
La fusion du logo reste subordonnée à 22 contrôles effectivement SUCCESS ;
aucune publication de version. Pin documentaire : branche personnelle
codex/lucivy-ci74-diagnostic-20261203 sur luciepc.

## Observation prise le 4 décembre par lucivy

Pause levée pour cette observation uniquement. Dernier verdict relu : PR74
toujours5df0273416b8a47dd8b9a5d55eddbc9868a12b5d,21SUCCESS et1CANCELLED,
run46902081514. Aucun diagnostic concurrent consigné dans ce ticket.
File pousseur vide ; poste CPU disponible (2/4 places prises).
Une seule observation prévue : compilation du seul binaire
test_merge_drops_dead_ids sur la tête CI, puis ses deux tests en parallèle
sous GDB dès le lancement. Délai d’observation180secondes ; à expiration,
interruption, piles de tous les fils puis arrêt de l’inférieur.
Compilation bornée15minutes, mémoire32G,4jobs au maximum, target de session
existant plafonné32Go. Aucun changement de code, ptrace_scope ou CI.
Preuves locales : /home/lucied/.cache/rag3weaver-build/lucivy-paresseux/ci74-observation-20261204.
