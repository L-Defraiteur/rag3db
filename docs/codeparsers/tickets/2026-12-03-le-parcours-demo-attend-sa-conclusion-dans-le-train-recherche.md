# Le parcours démo attend sa conclusion dans le train recherche

- **État** : ouvert, diagnostic sur preuves ; aucun rejeu manuel
- **Famille** : produit
- **Gravité** : refus navigateur du train ; cause non établie
- **Atteignable en service** : à déterminer, observé avec le modèle factice du témoin
- **Touche rag3weaver** : oui, parcours de démo et fil de tâche
- **Pour** : codeparsers pour le suivi du lot, concertation Banc
- **Signalé par** : Lucie, verdict du03/12/2026 à12:09:45

## Verdict et assertion réellement atteinte

Train CP seul fd0ae15f21, source recherche acf153ab11 : navigateur
116 passés, 1 échec, 0 ignoré, 111.16s. Échec unique :
`daemon_host::hive_demo_path_tests::the_demo_path_works_end_to_end_on_a_fake_model`.
Le pousseur conserve le lot instable (1/2), puis prend CP+ED à12:11:46.
Ce classement agrégé ne fournit pas une preuve isolée par assertion.

Dans navigateur.log:537-538, le refus est l’attente « the task's thread and
its conclusion », prédicat `location.pathname.includes('/taches/') &&
!!document.querySelector('[data-task-thread] [data-conclusion]')`, jamais vrai
pendant20s. Source exacte fd0ae15f21, hive_demo_path_tests.rs:128.
Le projet, le dépôt, le lancement, la carte En cours et son raccourci ont déjà
passé leurs attentes (lignes108-127). Le refus précède l’assertion structurée
phrase/outils repliés/rendu Markdown (143), puis À relire, Depuis et rapport.
Ce ne sont donc pas des échecs démontrés de ces étapes ultérieures.

La vue conservée montre la tâche, « l'équipier travaille »,
« en attente du modèle faux-modele depuis0s » et « Relecture : fichiers et détails ».
Document complete, ancien=false, en vol=[], erreurs=[], requêtes de fil terminées200.
Le log535 indique aussi un crochet at_turn_start sans réponse après20000ms
(scout.max_ms). La coexistence de ces indices ne démontre ni sa causalité,
ni un défaut de recherche, ni une panne de flux.

## Archive avant rotation

Sur luciepc et tablette :
`~/.cache/codeparsers-notes/output-search-browser-20261203-120945/`.
30 pièces, tailles et SHA256 vérifiés sans écart sur les deux postes : répertoire
pusher-20261203-115353-706-search-in-files-2, sorties/sœurs de relance disponibles,
validation-m9kueqdz et source exacte du témoin. Manifest SHA256 :
`950ea29d024dcb39bda84171b4764f4114dd5ed06cda0823e93956ad74ba9002`.
Les relances sont conservées telles quelles ; aucun résultat manquant reconstruit.

## Concertation et condition de suite

Banc a confirmé le contrat du parcours et distingué son témoin A17/deux agents.
Son pointeur historique est
[la négation relançant le pas](../../rag3weaver-archi/tickets/2026-12-01-une-negation-relance-le-pas-et-efface-le-premier-du-fil.md) :
ce mécanisme n’est pas établi ici. Aucun ticket historique rouvert sur ce seul nom.
Ce refus diffère également de PRETE chat et de dataset.lit (ancre).

Le [ticket recherche hybride](2026-12-02-terminer-search-in-files-hybride.md)
reste ouvert : ses témoins ciblés verts ne qualifient pas le verdict global.
Attendre le verdict automatique et déterminer le mécanisme de cette attente
avant toute correction ou reprise autorisée ; aucun rejeu manuel, redépôt
identique ou changement de file engagé dans ce diagnostic.
