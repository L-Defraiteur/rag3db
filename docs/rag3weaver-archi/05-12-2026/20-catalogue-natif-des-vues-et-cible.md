# Catalogue natif de vues : appel atteint, référence partagée absente — 5 décembre

## Premier verdict, arrêt

Source ccc77fc01f20fb357c217bbc4837a0e9cd847b63, branche codex/archi-native-views-05dec, base Recherche a2b1186916/a033435bec uniquement. Aucun vert des anciens lots Archi transféré ni composition implicite. WT existante /home/lucied/git_workspaces/archi/05-12-2026-task-exchange réutilisée proprement sous une nouvelle branche ; ancien lot7c1aac3b37 poussé et conservé, aucun nouveau worktree de développement créé. Recherche confirme aucun diff actif sur façade et conserve son témoin ; ED confirme catalogue/dispatch libres, Step::tool_defs/browser réservés et inchangés.

Une passe ciblée0/1/0,5.24s, validation-cth4wmn0 ROUGE/code101/restes=[]/nettoye=true, poste CPU/32G/j8/confineur. Arrêt sans second raccord/rejeu. L’ancien invariant a033 est franchi : views apparaît au catalogue réel B (34outils au lieu33), seul outil de la famille vues ajouté ; B l’appelle réellement avec {} et reçoit {ok:true,views:[{name:"backend"}],active:{name:"backend",source:"task"}}. Aucune liste fournie dans son prompt.

NOUVEAU premier invariant manquant : la référence A attendue n’est pas dans ce retour. Le contrôle canonique host.views(sessionB,manifestDuDépôtA) liste backend, la couche worktree de A et une fourche. L’ensemble de B attribué par l’hôte contient backend + la couche A, active backend. Le natif consulte les noms du Backend déjà tenu par le tour B (son backend de tâche/atelier), dont la cible n’est pas celle du contrôle sur le dépôt enregistré de A ; le résultat après filtrage de B reste backend seul.

C’est un décalage de cible/source de catalogue désormais atteint, pas une preuve de perte de vue, d’absence de droit ou d’échec de recherche. Le reçu A reste ok, son HEAD synthétique et l’attente d’écriture ont passé les contrôles originaux. Liste Git de worktrees avant/après B identique, assertion passée : aucune vue/worktree recréé par B. B_scope_after montre l’ensemble et active inchangés ; les assertions aval de référence/scope/sélection s’arrêtent sur la référence absente. Réutilisation, lecture/recherche de contenu et masque exact base/tête NON ATTEINTS.

## Petit raccord produit actuellement rouge

Définition views seule reprise de daemon_client::outils_des_vues ; aucun open_view/use_view/close_view offert. ImportedTools.and compose une capacité hôte avec les imports existants, sans écraser un homonyme explicite ; les anciens appels conservent leurs chemins. Points de composition : chat natif et catalogue/dispatch Etanche. AgentAdapters non étendu par déduction.

Le caller est fixé par la tâche enregistrée du backend du tour : parent_session et ensemble vues obligatoires. Aucun argument session/manifeste/vue/portée n’est accepté. À l’appel, tâche/session/ensemble sont relus ; task manifest doit correspondre au Backend tenu. views_from_names factorise exactement le check_session, noms de session et résultat canonique de host.views ; le MCP continue d’utiliser ce chemin avec son manifeste explicite. Le natif fournit b.view_names sans réouvrir le même Backend sous verrou et filtre les noms sur l’ensemble de la tâche AVANT sérialisation. Active rendue = active de tâche existante, source task, sans setter.

Ce mécanisme ne devine PAS un autre dépôt à partir d’un premier backend ou d’un chemin de vue, ni ne remplace la liste par l’ensemble autorisé non validé. La preuve montre que l’offre et la session sont atteintes mais que ce seul catalogue cible ne suffit pas à rendre la vue partagée. Les gardes hors session/arguments et ensembles restent dans le code ; aucun test supplémentaire hors session n’est revendiqué par cette passe.

## Prochaine petite liaison à établir

Retrouver explicitement le dépôt/manifeste source canonique de la référence déjà autorisée dans le contexte B, puis réutiliser sa primitive views avec les contrôles de session et l’intersection de tâche. Ne pas prendre le premier dépôt, ne pas injecter la liste hôte dans le prompt, ne pas annoncer une référence arbitraire donnée par un parent comme nécessairement vivante. Un rattachement explicite de contexte peut manquer ; cette passe ne le crée pas et ne démontre pas qu’un nouveau droit soit nécessaire.

Recherche doit recevoir ce pin rouge et ses reçus pour recouper la cible, pas lancer son oracle de réutilisation/diff comme si le catalogue était qualifié. Leur contrat de masque de lignes et nos vues autorisées restent deux objets distincts. Aucune sélection active, politique d’accès, masque, projet ou création de worktree B modifié. Pas de service partagé, Sairen, fournisseur, file, intégration ou déploiement.

## Fermeture séparée

Après le panic de référence, quatre fermetures FTS ScopeContent/Library/Symbol/File échouent sur save_metas No such file or directory ; arrêt au Drop annonce une persistance d’index incomplète, puis relance après carte d’accord refusée sur manifeste temporaire disparu. Même famille de signaux déjà annoncée par Recherche, sans causalité fine attribuée au catalogue. Bruts intacts et extraction closing-errors.log séparée. Le processus et le confineur ont terminé sans reste de processus ; cela ne qualifie PAS la fermeture FTS ni une quiescence instrumentée du moteur. Aucun correctif/relance pour masquer ces erreurs.

## Reprendre / preuves PC

Branche codex/archi-native-views-05dec, sourceccc77fc01f ; oracle751f421c46 prépublié avant raccord, red a033 conservé côté Recherche. WT absolue /home/lucied/git_workspaces/archi/05-12-2026-task-exchange (nom historique, branche différente). Preuves /home/lucied/.cache/rag3weaver-build/archi-native-views-20261205/{run.sh,run.log,observed.json,closing-errors.log,manifest.json}, manifeste SHA256 04adfa26efba90e119182fb202c8ec9802af8769e6ed3c65dad3563e1e9864cf. observed.json contient contrôles A/hôteB, catalogue et vrais ToolCall/ToolResult B, ensemble après et listes Git avant/après. Tous anciens journaux Recherche intacts, aucun job/verrou actif de ce lot. Aucun nouveau run tant que ce premier manque n’est pas repris.

## Passation d’arrêt — samedi 5 décembre, reprise Claude prévue à 11 h

Arrêt explicite demandé par Lucie : aucun nouveau travail produit, test, build, relance, fournisseur ou mouvement de file. Seules vérification de fin et sauvegarde de cette passation effectuées. PC exclusivement, aucun fichier/worktree supprimé ou déplacé vers tablette.

Depuis le rapport20 ci-dessus : aucune modification produit et aucun nouvel essai. Lecture de la proposition Recherche9826a50b81, puis vérification en lecture seule des réservations Tache/attribution dans taches.rs, accès au reçu dans daemon_host.rs et résolution native_views.rs. Réponse à C7 : Recherche peut prendre ces trois blocs sur sa branche personnelle ; aucun diff ni verrou Archi retenu. Préserver refus sans source vérifiée pour les anciens reçus, vues locales et contrôles de session ; aucun changement de droits/sélection/masque. C7 centralise le relais, aucun message envoyé à Recherche pour ce recoupement.

État du lot courant : source produitccc77fc01f20fb357c217bbc4837a0e9cd847b63 et oracle751f421c46, documentation5f7a8227c0 avant cet append. Tout est déjà poussé sur codex/archi-native-views-05dec. Témoin natif0/1/0,5.24s, validation-cth4wmn0 : catalogue offert et appel réel views atteints, mais référenceA absente (backendB de tâche versus dépôt sourceA). Aucun vert d’accès partagé, réutilisation ou masque diff. Fermetures FTS/Drop/relance après accord conservées dans closing-errors.log, pas qualifiées par la seule absence de processus restants.

Lots précédents sauvegardés, sans transfert de leurs verts à cette composition Recherche :
- Échange volontaire : codex/archi-task-exchange-05dec, source45672ba9c18202c6652e97a542f3946d6029bf6e, tête documentaire7c1aac3b37496d9242e7e488aabce9ac14d14fe2. Rapport19 à lire sur cette BRANCHE via git show, car la même WT a été réutilisée sur native-views à la demande de ne pas créer de nouveau WT. Nominal synthétique1/0/0,7.13s ; une entréeB, lecturetourB, un retourA, tiers hors échange. Déclaration locale explicite seulement ; refus9889/Pair conservés. Révocation/ambiguïté/concurrence, utilisateur réel et reprise durable non qualifiés.
- Découverte : /home/lucied/git_workspaces/archi/05-12-2026-project-peer-read, branche codex/archi-project-peer-read-05dec, sourcef56651be2a5a957fd47d08a844816b7837369f71, docs507ec710638b9216b7f924db12b44b44cf20c6de, rapport17. A↔B/tiers exclu, lecture seule ; aucun droit d’envoi inféré.
- Refus de livraison par défaut : /home/lucied/git_workspaces/archi/05-12-2026-project-delivery, branche codex/archi-project-delivery-05dec, source9889c35f2e11fb0b4e32b5cd46bab80c2a327235, docs5c71a15ff56fb3977d1d84e516962258cc4207c7, rapport18. Rouge guard teammate.pair, pas une livraison réussie.

Chemin PC courant absolu : /home/lucied/git_workspaces/archi/05-12-2026-task-exchange ; branche ACTUELLE codex/archi-native-views-05dec. Avant cet append, HEAD local5f7a8227c02d276d2aa9de07cec2bb0452f3ed74 égal au HEAD distant. Le nouveau commit de passation sera poussé et son SHA vérifié/communiqué dans le fil. Aucun commit dans le principal ni force push.

Preuves privées à conserver sur PC, non destinées à Git :
- /home/lucied/.cache/rag3weaver-build/archi-native-views-20261205, manifeste04adfa26efba90e119182fb202c8ec9802af8769e6ed3c65dad3563e1e9864cf ; observed.json, run.log, run.sh et closing-errors.log.
- /home/lucied/.cache/rag3weaver-build/archi-task-exchange-20261205, manifeste b9f004577f9da565585c11577a51c4df8500d3e04f597afb5959dfeb9bb810e9 ; première passe avec double émettant2retours distincts et passe retour-unique conservées.
- /home/lucied/.cache/rag3weaver-build/archi-project-peer-read-20261205 et archi-project-delivery-20261205 : reçus/tests précédents, sans repeindre leurs rouges. Artefact TTY privé figé dans archi-project-presence-20261205/bin, hash299a…f72d ; aucun nouveau build client.
- Target natif Archi propre /home/lucied/.cache/rag3weaver-build/archi-witness-close-02dec-target ; ne pas le prêter à une autre WT/provenance sans la garde. Aucun target/preuve/vidéo privé publié.

Vérifications d’arrêt : les65worktrees Archi répertoriés sont sans modification non commitée, aucun index.lock constaté. Aucun WIP privé produit non publié identifié. Les preuves/targets privés ci-dessus restent volontairement hors Git. Aucune commande de projet Archi active constatée ; aucun équipier délégué ni verrou de coordination conservé. La commande de qualification est terminée ; rien n’est à stabiliser ou relancer. Cette vérification n’est pas un nouveau contrôle de fermeture du moteur.

Première suite utile après reprise explicite : lire le ticket Recherche à9826a50b81 et le relais C7, puis laisser Recherche porter l’association de source vérifiée/sa persistance dans les trois blocs libérés. Ne pas monter un raccord concurrent Archi ni rejouer le rougeccc77 identique. Quand un pin compatible est publié, recouper l’accès au reçu, l’absence explicite pour anciens ensembles, puis l’oracle natif de référence ; réutilisation/contenu/diff restent à Recherche. Step::tool_defs/browser restent réservés C7. Aucun Sairen, fournisseur, service partagé, déploiement, union master ou dépôt au pousseur autorisé par cette passation.
