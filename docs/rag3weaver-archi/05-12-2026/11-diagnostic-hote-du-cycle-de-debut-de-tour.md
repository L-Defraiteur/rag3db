# Diagnostic hôte du cycle de début de tour — 5 décembre

## Résultat depuis les interfaces ordinaires

Source qualifiée 0c804e004871b448e8dc135ed1e0a3c1b2af702b, branche codex/archi-turn-hook-diagnostic-05dec, basee8ffaf2361/b861. Un seul témoin couvre sur le même hôte et la même tâche deux demandes : sans graphe déclaré/mémoire/scout (saut), puis graphe utilisateur pur qui retourne une chaîne vide (exécution sans bloc). Critère du ticket flux c7fa43e6a6.

Le client de diagnostic retrouve les reçus hôte par GET /ide/teammate?backend=<parent>&task=<nom>, puis chaque dossier par GET /ide/run?backend=<backend-tâche>&run=<execution_id>. Aucune route nouvelle. La boîte donne deux identifiants distincts ; la lecture de run les présente comme host_observation, pas comme un faux événement moteur.

Qualification finale1/0/0,1.41s, validation-gp6hl_ob VERT/code0/restes=[]/nettoye=true, sous poste cpu/32G/j8/confineur. Les deux tours ordinaires se terminent ; trois callbacks locaux, zéro fournisseur. Le diagnostic sauté porte lifecycle=[skipped], reason=no_declared_graph_or_optional_services, graphe livré choisi mais non démarré. L’autre porte lifecycle=[started,finished], outcome=no_output, graphe déclaré avec résultat empty.result. Identités respectives turn-start-1a243f7884b-0 et turn-start-1a243f78888-3, même référence de tâche. Le témoin teste aussi l’absence du marqueur de conversation privé dans les nouvelles réponses de diagnostic.

## Mécanisme réemployé, observation seulement

Réservations TTY recoupées avant diff ; il garde son graphe métier, son module privé et le client. Observation privée turn_start/observation.rs côté hôte : référence de tâche, interaction_id (pas son texte), execution_id issu de events::new_run_id, graphe choisi (nom/source/résultat et hash de définition ou source livrée), cycle et issue. Le même ID est passé à execute_definition_as lorsqu’une exécution a réellement lieu ; un saut reste une tentative identifiée SANS exécution.

Persistance par JournalDesRuns::deposer existant : bornes/lecture de journaux réutilisées, pas de nouveau magasin. Reçu de boîte de type turn_start émis seulement par l’hôte en attente ; un worker détaché ne recrée pas de boîte après nettoyage. Les états du journal sont protégés par le même verrou privé d’observation pour préserver l’ordre entre attente hôte et retour du worker. Les fichiers de run restent des observations typées/versionnées ; fin=null tant que l’exécution n’est pas constatée finie, aucun RunStarted/RunFinished moteur inventé pour un saut.

Le lecteur run_tree accepte cette forme uniquement si version=1, execution_id égale le run demandé et task.backend égale le backend demandé. Il expose kind=host_observation et garde les détails dans added.turn_start. Ses gardes de lecture des journaux événementiels ordinaires restent inchangées.

Aucun event_bus, recorder, journal ou capacité de publication ajouté aux services du graphe. Le graphe peut toujours ne rien rendre : l’hôte observe l’appel et son retour, sans attendre un marqueur rédigé par le graphe. Pas d’entrée du port turn, request/recent, de conversation ou de sortie brute recopiée dans cette observation. Les journaux de chat préexistants et leur comportement ne sont PAS modifiés par ce lot ; la garantie vérifiée concerne les nouvelles observations de hook.

## Rouge conservé et cause

Témoin prépublié12cf3d0827 :0/1/0,1.32s, validation-1hsx_18q. Les deux tours finissent, aucun reçu/cycle identifiable. Cause : saut retourné sans observation, exécution vide retournée sans trace ; pas de service event_bus prêté au moteur qui aurait émis un cycle. Le témoin collecte les deux cas AVANT de juger les diagnostics, donc ne confond pas absence de marqueur et absence de tour.

Première instrumentation800ebaba35, même témoin : nouveaux reçus corrects, mais0/1/0,1.28s, validation-kbzfgpev. /ide/run refuse les journaux sans événement moteur. Ce second rouge et sa cause sont conservés. Lecture corrigée d0d4d4843d : même témoin1/0/0,1.21s, validation-y8bzr6jw. L’oracle est ensuite resserré sans changement produit pour découvrir les IDs via l’API de tâche, plutôt que son objet de boîte privé ; parcours HTTP final0c804 ci-dessus. Aucun autre scénario, matrice ou F9.

## Bornes et limites

L’attente expirée a un état wait_status=expired distinct de execution_status ; elle ne se transforme pas en arrêt confirmé. Une demande de stop conserve stop_requested et une confirmation inconnue, pas un « stopped » inventé. Un retour ultérieur du worker peut établir finished tout en conservant l’expiration/demande observée ; aucune conversation n’est nécessaire à ces états. Les branches timeout/stop/échec et la visibilité pendant une longue exécution ne sont PAS exercées par ce témoin, aucune annulation physique affirmée. Le diagnostic courant qualifie le saut et la fin vide seulement. Pas d’attestation complète de fermeture de dépendances d’un graphe au-delà du hash enregistré.

Le journal et le reçu restent soumis à leur rétention existante ; aucun historique illimité ou nouvel affichage UI/TTY n’est promis. Les libellés historiques scout des autres traces ne sont pas renommés ici. L’observation hôte est indépendante du choix métier projet, de QUESTION_SERVICE et de la composition de gabarit confiée à TTY.

## Reprendre / preuves PC

WT /home/lucied/git_workspaces/archi/05-12-2026-turn-hook-diagnostic ; branche codex/archi-turn-hook-diagnostic-05dec. Pin produit d0d4d4843d, tête qualifiée avec oracle HTTP0c804e0048. Preuves privées /home/lucied/.cache/rag3weaver-build/archi-turn-hook-diagnostic-20261205/{rouge,vert,lecture-corrigee,parcours-http}. Premier rouge intact. Manifeste final9b5d56c8166d7f965323c5a9d358eedb936fa8b8d13d8a957038f5f1fa8a0ca1 ; preuve finale c8ee4e5c27c8225d5525920b67c9f4632bbb57c4bd59b101c06cab47eddff4b8. Manifestes antérieurs dans chaque dossier, aucun job de ce lot actif.

Pas de publication confiée au graphe, appel réel, Sairen, service partagé, client, droit nouveau, intégration master, file ou déploiement. Ticket flux conservé ouvert ; la livraison en boîte du gabarit C7 et la composition projet TTY gardent leurs propres preuves et limites.
