# Hook de tour fermé sans services optionnels — 5 décembre

## Témoin autorisé et source

Suite ciblée du rapport07/fe7a0397d8. ED et TTY recoupés avant diff : aucun verrou sur turn_start.rs, son appel dans teammate.rs ni contrat at_turn_start.mmd. Nouveau WT PC /home/lucied/git_workspaces/archi/05-12-2026-turn-interaction-witness, branche codex/archi-turn-interaction-witness-05dec. Témoin prépublié8840f5fd14eb4ff8f90cb50cd5e6a12c4791e127, correction de montage seule a7d99436c2fafa6199ba17b7358a6a0b9dcb1621. Aucun code runtime changé : un module test privé et sa déclaration dans tests uniquement. Sous-module82df au pin exact. Pas d’intégration/appel de /project ni changement du setter (leur héritage de basefe7a reste hors exercice).

Fixture : dépôt Git synthétique, vrai hôte natif jetable, serveur127.0.0.1:port0. Aucun backend mémoire déclaré, scout explicitement off dans la table privée. Aucun service ajouté pour faire tourner le hook. Graphe utilisateur at_turn_start.mmd à un RhaiNode, sans dépendance de service, paramètre turn JSON existant ; résultat observe.result doit donner une trace d’entrée et une classification libre/corrélée. La classification prévue compare reply_to à une référence de question, mais n’est pas encore exercée.

La précondition charge le graphe PAR LE CHARGEUR DE L’HÔTE, vérifie son résultat observe.result (pas un repli) et lie le port turn JSON. Ce contrôle statique n’exécute pas le graphe à la place du hook. La demande HTTP humaine réelle utilise le titre privé X-Rag3weaver-User, body backend/task/kind=request/text libre. L’observateur Callback local rend un texte et step_done ; la boîte et les tours sont conservés avant le juge d’accessibilité.

## Rouge de montage conservé

Première passe8840 :0/1/0,0.92s, validation-l89_vq86. Métadonnée description omise du graphe témoin : le chargeur le refuse et charge le graphe livré. Le champ initial graph_loaded_and_instantiated=true décrivait donc le REPLI, pas le graphe personnalisé ; aucune conclusion de réception DAG tirée de ce champ. Journal avec message explicite « outil at_turn_start sans description » conservé. Réparation autonome de montage : ajouter description et assertion du résultat nommé observe.result. Aucun runtime, assertion d’accessibilité ou service changé pour verdir le montage.

## Premier obstacle effectif après réparation

Source a7d99436c2, même chemin natif et mêmes données :0/1/0,0.90s, validation-159crcps ROUGE/code101/restes=[]/nettoye=true. Aucun message de repli du chargeur ; préconditions graphe personnalisé chargé et argument JSON lié franchies. Demande reçue HTTPok=true, tâche ouverte, ligne0f4e0afd5bbb/interaction:0 avec by.kind=human/client=tty et texte « Je choisis le projet Borealis fixture. », sans reply_to. Une génération Callback locale, un ended. Aucun fournisseur réel.

Premier invariant manquant : DAG déclaré effectivement atteint par le hook. Pas de trace du graphe, pas de marqueur INTERACTION-DAG dans les tours. La réception humaine et le tour ordinaire existent, mais le graphe de produit n’a pas tourné.

Cause owning source sur ce pin, turn_start.rs:219–220 : `if memory.is_none() && !scout { return None; }`, AVANT la sélection du graphe (:222), la construction de facts et son instanciation (:223–226). La fixture atteste memory=null et scout_mode=off. Déclarer un graphe utilisateur ne suffit donc pas à rendre cette voie accessible quand mémoire/scout sont absents. Ce n’est ni un refus du port JSON ni un défaut établi du RhaiNode ; son exécution n’est pas atteinte. Le port existant a déjà été lié statiquement, sans nouveau type.

Conformément au mandat, arrêt ici. Aucun scout ou mémoire artificiel, aucun appel direct d’exécution du graphe à la place de l’hôte, aucun changement de garde. Référence de tâche et faits id/by/reply_to DANS LE DAG : NON ATTEINTS. Réponse à une vraie question et distinction libre/corrélée : NON ATTEINTES, aucun événement de réponse fabriqué pour les simuler. Ni sélection/persistance projet, droits ou livraison ne sont qualifiés par ce rouge.

## Suite minimale et preuve à garder

Premier obstacle à traiter avant la liaison de données du rapport07 : contrat d’invocation du hook produit déclaré, indépendant de la disponibilité de ses parties mémoire/scout. La petite question de conception est où une déclaration de graphe utilisateur décide qu’elle doit être exécutée ; ne pas créer un service factice pour satisfaire une condition écrite pour le graphe mémoire/scout livré. Aucun choix d’implémentation ni nouvelle primitive imposés par ce rapport. Après seulement, transmettre l’enveloppe existante via turn JSON et réemployer les questions/corrélations disponibles. Résultat envoyé à TTY : aucun pin fonctionnel de cette liaison à lui prêter, ses tests/client restent libres de ce lot.

Preuves PC /home/lucied/.cache/rag3weaver-build/archi-turn-interaction-20261205 (montage initial) et sous-dossier graphe-corrige (obstacle effectif). run.sh, run.log, evidence-7b1f.json (nom historique, sourcea7d), summary.json, manifest.json. Manifeste initial83083c7ef9b285cd6e77ccddf66bd968fc4f3007da1e009e09afa9e8064eb34f ; final8aa410276ee5457fad35bddc47225282431784158de220694a87646f43bfd45c ; preuve finale4f5c694d3726826d7a59892bf02ac2789a572f5037a9a9f9db8bcfaaa995dd12. Ancien rouge intact, aucun job de cet exercice actif. Aucun clientTTY, Sairen, modèle réel, suite globale, API publique, droit, service, file ou déploiement.
