# Questions du graphe de début de tour — 5 décembre

## Résultat ciblé

Source 4dae6b6b71fd31464664796a1a8198deaf68ced8, branche codex/archi-turn-question-box-05dec ; parent bce5837f5c (diagnostics hôte), lui-même descendant de la liaison turn b861. TTY a confirmé l’absence de verrou sur turn_start.rs, le contexte et les capacités de question ; son client, PTY et graphe restent sous son contrôle.

Rouge canonique conservé côté TTY : 65ac68f43aaf4662d152d539d284b24d869e861a, rapport 1e058baf74, recette r3, 0/1/0 et « no one to ask », aucune question en boîte. Le graphe déclaré AskNode→ListenNode était statiquement lié et réellement atteint, sans mémoire/scout ni service factice. Cette preuve est réutilisée sans la rejouer.

Son témoin est importé puis étendu AVANT correction dans 48a8180d7b : assertions initiales conservées, autre tâche vide, vraie réponse humaine HTTP après la question, observation du résultat Listen dans le tour, absence de seconde question. Le graphe et ses délais restent identiques. Une seule passe du raccord : 1 passé / 0 échec / 0 ignoré, 1.57s ; validation-evgq3nnc VERT/code0/restes=[]/nettoye=true, sous poste CPU/32G/j8/confineur, hôte jetable et callbacks locaux uniquement.

Question de graph at_turn_start reçue dans la tâche project-graph ; réponse à son ID par POST /ide/teammate/mailbox avec titre humain réel, reply_to conservé. Le reçu existant indique started=false/why=not_addressed : c’est bien la réponse au handle du graphe actif, pas une nouvelle demande d’agent. ListenNode rend Borealis fixture en bloc au tour appelant ; un seul événement question, clôture normale du tour et autre tâche sans aucune ligne. project reste null : choix/persistance métier NON qualifiés ici.

## Petit raccord et garanties

Après sélection effective du graphe et avant son exécution, l’hôte retrouve task_background depuis t.parent/t.nom issus de la tâche connue. Il prête BusQuestionBox de cette tâche au service question_box et son registre background existant, celui que la route de réponse utilise déjà. Le registre est nécessaire pour que Ask/Listen et la réponse HTTP partagent le même handle ; aucun second registre ou protocole de réponse créé.

Aucun bus générique de publication prêté au graphe. La boîte choisie ne vient pas du port JSON ou d’un argument de graphe ; le service de question n’accorde aucun droit ni oui d’approbation. Déclaration de question, choix et règle métier restent dans le gabarit. Les gardes du hook (déclaration, défaut, attente bornée et stop) restent inchangées. Aucun ProjectNode, setter, /project, changement client ou réponse par défaut ajouté.

La preuve qualifie la question puis une réponse synthétique immédiate dans les bornes déclarées de ce graphe. Elle ne prouve ni attente humaine durable après redémarrage, ni réponse tardive/expiration, ni annulation physique du worker. La rétention et les handles suivent le mécanisme existant. Le prochain travail TTY est sa composition de choix puis écriture ; aucun succès aval transféré. Pas de modèle réel, PTY, Sairen, UI, F9, file, intégration ou déploiement.

## Reprendre / preuves PC

WT /home/lucied/git_workspaces/archi/05-12-2026-turn-question-box ; branche codex/archi-turn-question-box-05dec. Source qualifiée 4dae6b6b71fd31464664796a1a8198deaf68ced8.

Preuves /home/lucied/.cache/rag3weaver-build/archi-turn-question-box-20261205 : run.sh, run.log, receipt/proof.json (avant réponse), receipt/cycle-proof.json (après réponse), manifest.json. Empreinte du manifeste : f56aea4d3a9340b466755a752a6e8b22485e356e8d895611de02cdcee14acc75. Rouge original TTY : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-template-choice/{run-r3.log,receipt-r3/proof.json}, validation-kzlj43wa ; aucune pièce écrasée ou déplacée. Aucun job de ce lot actif.
