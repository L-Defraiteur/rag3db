# Projet explicite au premier tour HTTP — 4 décembre

## Témoin prépublié et limites du montage

Source 31b5d0dec5de0a28d654528f9bf78772e908d08a, branche codex/archi-project-choice-first-turn-04dec, parent 9a68ab4395. Un module test neuf et sa déclaration seulement ; aucun runtime ni client TTY modifiés. Composition concurrente/résolution Recherche non importée. Deux projets déclarés pour la même racine synthétique Git (aurora-fixture et borealis-fixture), avec IDs et libellés différents. Dépôt inscrit par la primitive de fixture existante ; aucun projet professionnel.

Vraie demande HTTP POST /ide/teammate/mailbox sur serveur natif 127.0.0.1:port0, project=borealis-fixture, texte neutre sans nom ni ID de projet. Pas d’appel set_task_project du juge, avant ou après demande. Le seul geste de choix est le champ explicite de la requête ; les déclarations seules n’affectent pas la tâche. Le double local observe tous les tours et le registre disque AU MOMENT de generate ; il ne choisit aucun projet et ne fournit aucun nom inventé.

Après réception du ended, photographie mémoire/disque, fermeture de l’hôte serveur et nouvel hôte natif avec relire_les_taches. Aucune génération au rechargement. Un seul filtre exact exécuté sous poste cpu/32G/j8/confineur. Les preuves sont écrites AVANT les assertions ; elles permettent de distinguer les étapes sans rejouer.

## Résultat réellement observé

0/1/0, 1.02s. HTTP 200, body.ok=true, started=true ; le premier tour est atteint. À la PREMIÈRE génération, registre ouvert : project-choice.project=borealis-fixture. Les deux autres générations montrent également B. Mémoire finale et nouvel hôte : même task backend 06b739e2e559 et agent_key agent:project-choice-0a8cee, project=B. Le registre original est identique octet pour octet après relecture. Assertions acceptation, premier callback B persisté et B après réouverture franchies.

Premier invariant manquant, assertion finale : contexte déclaré réellement fourni au modèle. Ni aurora-fixture ni borealis-fixture dans les trois tours capturés ; les libellés sont vérifiés en lecture de la même preuve. Le contexte de choix et même l’ID explicitement retenu ne sont pas transmis comme tels. La tâche finit sur trois pas sans élément réussi : la présence d’un ended ne prouve pas une tâche métier accomplie.

L’affectation explicite arrive avant generate DANS CE CAS, malgré l’ordre du code décrit au rapport21 (start_teammate précède set_task_project dans la route). Aucun ralentissement ou barrière n’a forcé la course entre ces opérations. Ce passage ne prouve pas que toutes les exécutions respectent cet ordre ; le risque structurel lu demeure, sans le transformer en rouge de cette passe. Le rouge causal ici porte sur l’absence de contexte dans les tours, pas sur une perte de persistance ni sur un échec d’index.

Le choix est fourni par un client HTTP de test, pas par un utilisateur TTY interactif. Ni liste interactive TTY, ni réponse de choix, ni contrôle négatif projet inconnu, ni absence de sélection automatique dans le parcours sans project ne sont qualifiés par ce test. Ces critères restent au ticket. Présence des pairs, adresse et livraison de boîte distinctes/non atteintes. Pas d’ACL nouvelle, pas de hiérarchie projet déduite.

## Preuves et prochaine action

Validation-eq_qdk4r : ROUGE/code101, restes=[], nettoye=true. Preuves PC seules : /home/lucied/.cache/rag3weaver-build/archi-project-choice-20261204 ; evidence-7b1f.json contient requête/réponse, observations au generate, boîte, registres et relecture. Nom conservé du fichier dans la recette, SOURCE effective 31b5d0dec5 (pas 7b1f). SHA256 preuve 56b2b7dd8f7185628c738a15468bd91dfa37949f05a000db1929656a41021a7c ; manifeste 635425cdf46e6a2ddc582bf5288543cd45dcbc6f0de63a2670ce4dae6c44bfba.

WT PC : /home/lucied/git_workspaces/archi/04-12-2026-project-presence-reprise, branche codex/archi-project-choice-first-turn-04dec. Arrêt après le premier rouge, aucun correctif ni deuxième passe. Prochaine action utile : raccord hôte du contexte projet depuis les déclarations et l’origine de tâche, sans sélectionner automatiquement, avec projection du choix explicite. L’ordonnancement de la sélection doit rester un contrôle distinct. TTY doit être coordonné avant toute modification client. Aucun modèle réel, accès Sairen, UI, file, déploiement ou modification produit.
