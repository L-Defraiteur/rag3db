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

### Résultat de l’unique observation du 4 décembre

Compilation ciblée --offline --locked --no-run réussie en14,11s, profil debug
comme la CI. Puis GDB dès le lancement : deux tests en parallèle,
2PASS /0FAIL /0IGNORED /0FILTERED, durée libtest3,42s.
Les deux noms indiqués plus haut ont chacun une ligne ok. L’inférieur sort
normalement, sans signal ni dépassement du délai180s. Aucun gel reproduit ;
aucune pile de blocage disponible. Aucun second essai, boucle ou rejeu CI.

Le code1 du lanceur GDB n’est pas un échec des tests : après la sortie normale,
la commande finale kill répond « The program is not being run. ». Le journal
montre explicitement « Inferior 1 ... exited normally » et le résultat2PASS.
Ne pas utiliser ce code comme verdict moteur, ni masquer cette limite du
lanceur. L’observation demandée est effectuée, le défaut reste ouvert.

Source PC détachée et inchangée :
/home/lucied/git_workspaces/lucivy-session/04-12-2026-ci74-observation
à5df0273416b8a47dd8b9a5d55eddbc9868a12b5d.
Binaire : /home/lucied/.cache/rag3weaver-build/target-lucivy-session/debug/deps/test_merge_drops_dead_ids-531aa667d7b6ab2a
SHA256 c8fb590d554ab1581bede8dcf20212d6288518efec85b621fc7d271459c94bd8.
Rustc1.98.0 (88d9e12ae2026-08-18). Mémoire32G,4jobs,2fils libtest,
sous poste cpu. Target existant27Go avant/après, aucune purge.
TMPDIR privé vide après exécution ; aucun processus résiduel dont l’exécutable
est sous ce target au contrôle final ; poste libre0/4. Worktrees conservés.

Limites : Cargo.lock n’est pas suivi dans la tête CI. Le verrou utilisé est
celui du worktree PC593928a, copié uniquement sur PC, SHA256
80fdc4d8eb055fa120bf86d392bcb96e272d776154c5daf27a7ea858ea7b4447.
Les dépendances exactes du runner CI ne sont donc pas reproduites à l’identique.
GDB, ordonnanceur et machine diffèrent aussi ; une réussite unique sous GDB
ne prouve pas l’absence du défaut intermittent ni une cause dans la CI.
Aucun changement ptrace_scope, aucun processus d’autrui arrêté.

Preuves brutes conservées uniquement dans le dossier annoncé :
- build.log,193112octets, SHA256285e26f94cd3116bf3c5c6da4abeedf60b51a9569cb4478bbce592122eb73ae8 ;
- gdb.log,14187octets, SHA25651fc69ffccb696f099175d60d1e3d26d64948432cec6e32c74380283043d362d ;
- result.json,646octets, SHA2566e3f36b90b4710186db55c02a7753adfe221e225273376892d8c6f84bd717586 ;
- observe.py,2863octets, SHA2569e441ce68d28cfb1fb878b4e26c7d4965a4fb0cbb0ec7902db19d80f30f7c78f.

Suite : l’observation unique autorisée est consommée. Ne pas répéter une passe
identique ; avant toute nouvelle expérimentation, définir un signal discriminant
ou une instrumentation des attentes à relire. Aucun correctif démontré,
aucune fusion74, aucune publication. La CI reste au dernier verdict annulé.

## Piste Luciole prise le 4 décembre

Lecture des implémentations de la tête5df0273416 : distinguer réponse
d’acteur tracée, compteur de batches de fusion attendu par polling, et fold
attendu sur condition hors WaitGraph. Témoin diagnostique prévu, sans runtime
modifié : retenir puis libérer deux producteurs (Reply Luciole et
DictionaryFold::finish), vérifier que seule l’attente Reply est visible.
Un graphe vide ou un acteur TAKEN ne prouve ni absence de blocage ni cycle.
Témoin borné30s, sous poste cpu, target existant, mémoire32G,4jobs ;
preuves sur luciepc dans lucivy-paresseux/ci74-luciole-20261204.

### Verdict piste Luciole

Carte consommateurs/producteurs, DAG, tâches et fermeture :
../04-12-2026/02-acteur-luciole-et-attentes-ci74.md. Signal éprouvé : Reply
visible avec warning10s, fold actif invisible au WaitGraph. Témoin contrôlé
1PASS/0FAIL/0IGNORED en10,51s sur commit lucivy
ad5cf3b8a9a7da1c726b479f6d5861a490934698, branche
codex/lucivy-ci74-wait-visibility-20261204, distant vérifié.
Aucun gel historique reproduit, aucun cycle prouvé, aucun runtime modifié.
Perte de Reply : autre mécanisme possible (collect incomplet), diagnostic
LUCIOLE_REPLY_TRACE existant, non observé historiquement.
Prochaine action : sonde diagnostique relue des phases et états privés
(compteur batch, fold, messages de fin) corrélée aux piles producteurs ;
pas de répétition identique. Ticket toujours ouvert. Traces privées PC :
/home/lucied/.cache/rag3weaver-build/lucivy-paresseux/ci74-luciole-20261204.
Aucune relance CI/fusion/publication ; aucun processus du target restant.
