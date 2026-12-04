# Deux TTY démarrés sur le bootstrap Recherche — 5 décembre

## Passe exacte, sans composition implicite

Pin distant vérifié : 7671cbc89e38acb475f8d1d652bb45eee2357a00, codex/recherche-atelier-bootstrap-05dec, descendant de a19cb91956. Témoin concurrent9862 inchangé, SHA256 d29544aaf95d510cd2662f9eee65214f33b2e6ee855e0ba137dc2d751de694b0. Sous-module codeparsers matérialisé au gitlink82df8c08f833fb6fe4a1362dfba7c7288bc7c27f. Aucune modification du témoin ni du runtime ; contexte projet e4ec NON importé.

WT PC neuf /home/lucied/git_workspaces/archi/05-12-2026-tty-bootstrap-qualification, branche codex/archi-tty-bootstrap-qualification-05dec, tête distante vérifiée avant lancement. Une seule passe du même exact natif sous poste cpu/32G/j8/confineur, configuration initiale vierge générée par le tempfile du témoin, deux vrais TTY simultanés (ARCHI_PROJECT_SEQUENTIAL explicitement absent). TTY reconstruit de cette tête : SHA256 6d974eba96c3a50d714c937b7abf7184454caf297e61e150cba3ceb99d94fc41. Target Archi existant archi-witness-close-02dec-target ; aucun deuxième lancement.

## Invariant franchi puis premier invariant manquant

Les deux clients sortent code0 et deux tâches distinctes existent, même parent 7bc6fede6a59 : ordinary-a backend827ed6fd4d23 / agent:ordinary-a-7f9c40 ; ordinary-b backend6614f1e2d8ed / agent:ordinary-b-d4b20b. Les assertions de démarrage et de deux conversations distinctes sont franchies. La collision de copie initiale atelier observée sur a19cb ne se reproduit pas DANS CETTE passe ; ce n’est ni une qualification statistique de toutes les concurrences ni un succès aval.

Premier rouge : assertion project resolution or choice, ordinary-a, ligne111 du témoin inchangé. Résultat natif 0/1/0, 7.25s. Preuve stage before_project_choice_judge : six observations Callback locales, aucun ID aurora-fixture/borealis-fixture dans l’ensemble des tours capturés ; selected_project=null pour les deux tâches et resolved_project=[multi-root,multi-root,true]. Le contrôle hôte privilégié affecte une TROISIÈME tâche à aurora-fixture et réussit, sans sélectionner un projet pour les deux clients. Les clients finissent sur trois pas sans élément réussi ; leur code0 ne signifie pas accomplissement métier.

Ce rouge est le manque de contexte/choix déjà isolé par le contrôle séquentiel du rapport20. La base7671 ne contient pas le correctif contexte e4ec qualifié sur sa base propre : pas de régression de ce correctif déduite, ni transfert de son vert ici. Choix interactif utilisateur, présence réciproque, découverte d’adresse et livraison de boîte NON ATTEINTS. L’observation de deux agent_key distincts ne suffit pas à prouver leur visibilité mutuelle.

## Preuves et reprise

Validation-ggx6yix9 ROUGE/code101, restes=[], nettoye=true. Preuves PC seules à conserver : /home/lucied/.cache/rag3weaver-build/archi-tty-bootstrap-20261205 ; source.json, run.sh/log, build-tty-7b1f.log, tty-7b1f.sha256, evidence-7b1f.json, summary.json, manifest.json. Noms7b1f historiques de recette, source effective7671. SHA256 manifeste b12fdbc13df9dce6b79c56f66b9c2f8816819f70ba2bacd8424c1b91a7917a91 ; preuve 069b4a57c53e52a3e24d6533676a2233c19ddf5586f350e77a7b2846876ecf08. Anciens refus9862/a19cb intacts. Aucun job de cet exercice actif, WT et sous-module conservés.

Arrêt au premier rouge ; aucune modification produit ou client, aucun rejeu, modèle réel, donnée Sairen, UI, F9, file ou déploiement. Suite à arbitrer : composition explicite du contexte e4ec avec cette base et témoin propre, sans lui prêter les verts d’une autre tête. Le parcours TTY de choix utilisateur reste propriété TTY, coordonnée séparément.
