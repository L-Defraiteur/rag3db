# Découvrir les pairs de son projet — 5 décembre

## Résultat ciblé

Source qualifiée f56651be2a5a957fd47d08a844816b7837369f71, branche codex/archi-project-peer-read-05dec ; produit b5c846d504 et correction de gabarit seule f566. Base1a51947898/029b sur composition TTY94cb/b848 figée. WT /home/lucied/git_workspaces/archi/05-12-2026-project-peer-read. ED a confirmé les blocs libres, puis relu b5c sans incompatibilité concrète : origine step.files conservée, contexte des anciens call_in/call_with transmis, catalogue et dispatch sur le même graphe. Step::tool_defs/browser/OutilsDuChat/adapter non modifiés.

Le témoin des trois sessions reste celui du rapport16, seul choix d’outil adapté AVANT correctif dans f3d526c326 : appeler list_project_peers si réellement offert, sinon ancien inventaire list_worktrees si offert, sinon ne forcer aucun appel absent. Assertions de découverte/isolation inchangées. Nouveau résultat1/0/0,7.16s, validation-2v8r_ui8 VERT/code0/restes=[]/nettoye=true, poste CPU/32G/j8/confineur. Les trois clients sortent0 ; A et B ont le projet explicite Borealis, le contrôle Aurora, par question/réponse humaine synthétique/effet existants. Modèle retenu jusqu’aux trois associations. Neuf générations Callback locales, zéro fournisseur.

Les vrais reçus list_project_peers montrent A→B et B→A avec référence et state=running ; aucun des deux ne contient la clé du contrôle Aurora. La demande ne donne aucun nom, clé ou adresse de pair. Les clés attendues sont lues par l’oracle hors modèle après démarrage pour juger les retours. Binaire TTY inchangé299a1e1a766e9e0fe51d7afd478cf575a5b1112f2b54c6e9357efaa3b5f2f72d, copie privée déjà vérifiée au rapport16 ; pas de nouvelle compilation TTY ni PTY/--continue.

## Composition déclarée, filtre avant fourniture

Gabarit livré teammate/tools/project_peers.mmd : nom list_project_peers, description/contrat de lecture, paramètres vides, Rhai construit la carte vide, CallTool(project_peers,on=task_read) rend le résultat. Surcharge utilisateur au même chemin de config réemployée ; catalogue GraphTool.tool_def et dispatch utilisent le même objet GraphTool chargé pour le tour, pas deux implémentations de description et d’appel. Une collision avec un outil existant est refusée.

TaskReadTools entoure Etanche au seul point de composition de run_teammate_turn ; l’origine vient exclusivement de step.files.key. Les anciens outils retrouvent le même call/call_in/call_with et leur invocation, aucun nouveau backend de routage. Le caller de lecture résout parent/tâche depuis cette origine, relit Tache et task_project_context, exige un projet explicitement choisi et encore déclaré. Aucun argument de projet ou de racine accepté, pas de repli implicite au projet du dépôt ou à l’inventaire global.

L’hôte filtre ses Tache ouvertes sur ce seul project avant de construire les données fournies au graphe, exclut la tâche et l’identité propres de l’appelant et ne fabrique pas d’agent_key pour les inconnus. Identités persistées existantes, nom d’agent/de tâche et état running/idle seulement ; aucun chemin hôte, backend arbitraire, conversation ou adresse de boîte transmis. Le graphe peut composer/présenter les données déjà scoped, pas élargir le périmètre. Il ne reçoit que le caller task_read, sans connexion, fichiers, modèle ni capacité d’écriture ; whitelist de nœuds CallTool/RhaiNode. Le primitive garantit portée/identité, le gabarit contrôle nom, description et composition de l’outil.

Le modèle de projet demeure le modèle courant projects.json/Tache.project, pas un modèle universel natif nouveau ni une migration déclarative complète des entités projet. Ce lot réutilise le registre et les identités qui existent ; il ne substitue pas la vue globale humaine agents() au contrat scoped.

## Références et limite de livraison

Forme obtenue : reference={kind:"agent",id:"agent:ordinary-b-d09709"} (exemple synthétique de ce run), accompagnée du nom ordinary-b et state=running. Réponse complète : project.id, self.reference, peers[], coverage="known_agents_with_open_tasks_on_this_host". Lire ne crée aucune identité ni entrée de pair et ne donne aucun droit d’envoi.

C’est une référence d’agent hôte existante, PAS une adresse de boîte ni la clé d’un transport de session. Le catalogue capturé contient list_project_peers mais aucun send_to_session. La capacité send_to_session préexistante reste réservée au mode teammate.pair ; ce montage ordinaire n’active ni cette politique ni une inscription de Pair. Il ne faut donc pas passer cet agent ID à un transport supposé identique ni déduire une livraison du fait que les deux modèles voient leurs références.

Prochain essai de livraison : relier la référence obtenue à une tâche/boîte effectivement autorisée par le mécanisme existant, puis prouver son reçu et son isolation. Aucun tel raccord ni message n’a été tenté ici. Découverte ≠ livraison ; aucune mutation/réponse/pouvoir nouveau sur le pair. Le client TTY reste figé et n’a pas à connaître un protocole parallèle.

## Rouges et limites

Rouge original029b/rapport16 conservé : catalogue41 sans découverte ; pas rejoué pour principe. Après b5c, nouvelle passe0/1/0,7.14s, validation-o1wnyjdd : catalogue et appels list_project_peers atteints, mais graphe arrêté sur « RhaiNode requires JSON value », avant lecture hôte. Correction autonome du seul montage gabarit (value={} au nœud Rhai), aucun contrôle de portée/assertion assoupli ; même témoin vert f566 ci-dessus. Premiers reçus/logs intacts.

Qualification limitée au même hôte, tâches ouvertes et clés d’agents connues, projets explicites. Ce n’est ni la présence globale de la ruche multi-machine, ni une preuve de transport connecté : idle veut seulement dire aucun tour en cours côté hôte. Fermeture/réouverture, changement simultané de projet et perte du registre ne sont pas exercés par ce ciblé. Pas de nouvelle garantie transactionnelle entre un changement concurrent de projet et une lecture. Les gardes d’arguments/portée inconnue et la restriction du graphe sont implémentées, pas une matrice de tests additionnelle dans ce lot. Enfant/AgentTurnNode/backend créé ne reçoivent pas cette façade par déduction ; leur origine reste une qualification distincte, conformément à la RO ED.

Aucun envoi, fournisseur, Sairen, changement de droit, route publique, client, vue IDE, file, intégration master, déploiement, F9 ou répétition de routine.

## Reprendre / preuves PC

Branche codex/archi-project-peer-read-05dec ; source qualifiée f56651be2a. Preuves /home/lucied/.cache/rag3weaver-build/archi-project-peer-read-20261205/{run.sh,run.log,evidence.json,entree-corrigee/{run.sh,run.log,evidence.json},manifest.json}. Manifeste SHA256 ffc59e3a7071e78ab650035c07a92485fc1bb9e6e1aec39a9e0b39be2635ad06. Rouge original et copie client restent dans archi-project-presence-20261205, sans déplacement. Tous clients/processus de qualification fermés, aucune commande ni verrou actif. Ticket multi-dépôts reste ouvert sur livraison et autres suites ; transmettre source/forme de référence à TTY/C7.
