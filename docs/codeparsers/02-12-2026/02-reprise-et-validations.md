# Reprise codeparsers — 2 décembre 2026

Le départ de Lucie remplace les anciennes pauses. Lu sur origin/master :
passation orchestration03 et rapport codeparsers01, sections Reprendre/Tickets ;
docs/README, procédure de push actuelle et knowledge dump relus.
Master relevé5985fe9e57. Ticket de reprise :
docs/codeparsers/tickets/2026-12-02-terminer-search-in-files-hybride.md.

## Travail et preuves

Lot1 initial076e85e69a, témoins rouges annoncés sur0f549edd2e ; journaux bruts
initiaux non retrouvés ici. Régularisation du ticket puis validation effective :
**check_features VERT8/8 sur8a41523818**, arbre propre, à luciepc, poste cpu,
timeout50m,32G et8jobs ; sortie0. Pas de passe complète d'auteur : selon la
procédure actuelle, elle appartient au pousseur.

Archives luciepc :
~/.cache/rag3weaver-build/archives/codeparsers-search-in-files-resume-20261202/,
check-features.log, features/*.log et source-head.txt.
Lib épinglée (dernière entrée lib-des-passes du pousseur) :
rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
Ce vert n'atteste aucune tête suivante.

Deux contre-exemples publiés sur4542cd0be0, aucun correctif : appel creux bloqué
à une porte contre échéance lexicale ; modèle remplacé à la même adresse contre
cache du précédent. Au relevé20h35 : commande encore en attente poste CPU,
pid3836941, cinq demandes devant ; aucun verdict. Archives counterexamples.log,
counterexamples.rc après fin, counterexamples-head.txt (SHA complet).
Commande soumise depuis extension/rag3weaver :
`poste cpu timeout 20m bash scripts/cargo_magasin.sh test --lib --no-default-features --features rag3db-native,code search_in_files::lifetime_and_deadline_tests -- --nocapture --test-threads=1`.
32G,8jobs ; aucun rejeu automatique. Ne pas modifier le worktree distant pendant
la passe. La documentation locale ultérieure ne change pas le SHA distant joué.

## Worktrees

Édition tablette :
/home/lucied/git_workspaces/codeparsers/02-12-2026-search-in-files-1,
branche codeparsers/search-in-files, commits poussés immédiatement.
Validation luciepc :
/home/lucied/git_workspaces/codeparsers/02-12-2026-search-in-files-resume,
branche locale cx-codeparsers-search-in-files-resume, avance rapide seulement
depuis la source ; sous-module82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
Target dédié luciepc : ~/.cache/rag3weaver-build/target-codeparsers-search-in-files.
Aucun autre target emprunté/effacé ; arbre de Lucie intact.

## Dépendances et reprise

Queue/log/landed et inbox/codeparsers.txt relus à luciepc. glob-contract,
pusher-tidies-landed-lots et browser-stacks-no-freeze toujours en file,
préservés sans double dépôt. PR1122 a58a7b209f et PR1142 5ca60e2573 vérifiées
ancêtres d'origin/master. witness-hosts-close-2 absent des trois tables au relevé :
redépôt tool-output-handles-2 retenu. Aucun ordre/pause de file modifié.

1. Lire counterexamples.rc et counterexamples.log ; absence de rc signifie passe
   non terminée. Suivre poste --qui, sans nouvelle commande de test. Session SSH
   de suivi80033. Aucun kill d'autrui.
2. Diagnostiquer les verdicts précis avant correctif/rejeu ; risques du délai et
   de l'identité inscrits au ticket avant les nouveaux témoins. Borner les travaux
   laissés en vol, conserver cache/reprise, ne pas annoncer un rouge non joué.
3. Vérifier manifestes réels et README avant dépôt : le graphe n'est actuellement
   déclaré que par les fixtures. Puis témoins et attestation sur tête exacte,
   pousseur pour passe complète. Lot2 et mesure élargie restent au ticket ouvert.
   Les opérations réservées à Lucie restent en attente.
