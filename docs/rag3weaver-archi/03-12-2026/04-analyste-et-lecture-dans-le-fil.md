# Analyste et lecture visibles pendant la délégation

## Mandat, source et frontières

Suite Archi du [ticket équipe existant](../../banc/tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md), à partir du [film et rapport06](../../banc/03-12-2026/06-prise-equipe-hd-native.md).
Source produit observée `8bf1d42caa`, documentation `3cce1fb4e4` ; branche de ce diagnostic
`cx-archi-delegation-live-diagnostic-03dec-r1`, worktree privé
`~/git_workspaces/archi/03-12-2026-delegation-live-diagnostic`.
Lecture de cette composition B2 + ownership + Banc, sans assimiler son runtime au master.
Aucun code, configuration, bundle ou témoin exécutable modifié ; aucune qualification lancée ici.
Les faits du film sont ceux de Banc : 25/0/0, HD native, analyste et lecture seulement dans la trace retournée.
Ce rapport donne un mécanisme source et une recette discriminante **non écrite et non jouée**.

## Les coupures établies par lecture

1. `src/daemon_host/agent_adapters.rs::TeammateAdapter::turn` construit l'Agent enfant avec
   `with_name(&self.name)` et, sous B2, `with_run_id(&scope.caller().run)`. Mais il ne lui donne jamais
   `with_events`. Son `StringSink` ne remonte pas un flux à l'IDE ; `Offered.trace` est rendu après
   `agent.run`. Le nom et le run fiables existent déjà, mais ils ne publient pas leurs actions.
2. `src/agent.rs::Agent::run` sait publier `RunStarted`, `ToolCallStarted`, `ToolCallFinished`,
   `RunFinished`, par `with_events`. Son `RunStarted.parent` vaut toutefois toujours `None`.
   Brancher seulement un bus créerait donc un run sans lien d'exécution avec le parent.
3. `templates/dataflow/agents.json` et la déclaration privée `analyste` du témoin Banc disent
   `streams_events:false`. `AgentTurnNode::execute` vide `TurnOutput.events` et renseigne
   `missing.events` si cette capacité manque. Ce port de sortie est rendu **après** `adapter.turn` :
   un tableau non vide au retour ne prouve aucun flux direct. Le booléen ne crée pas de transport.
4. `src/ide.rs`, route `GET /ide/teammate/thread`, passe à `thread_view::compose` uniquement
   `mailbox` et les tours du chat de la tâche. Les tours locaux de l'Agent enfant n'y sont pas.
   Une nouvelle notification peut provoquer une relecture, sans ajouter pour autant ces actions au contenu.
5. `TaskThread.tsx` affiche le fil composé et l'`Activity` de `TaskReview.tsx`. Cette dernière filtre
   par manifeste de backend, ignore `RunStarted` et les champs d'acteur, puis indexe ses appels par
   `call_id` seul. Elle ne constitue ni une attribution enfant lisible, ni une isolation entre deux tâches
   du même backend. Le `ToolLine` du fil composé affiche outil/cible, mais pas un acteur distinct.

Ces points expliquent le constat sur le montage lu ; aucune absence d'événements historiques n'est
requalifiée en panne du réseau ou en défaut d'ownership. Le dernier est intégré et distinct.

## Primitives disponibles et raccord minimal proposé

La primitive commune est **un run enfant attribué et relié**, suivi par les mécanismes déjà présents.
Pas de message inventé dans la boîte du parent, pas de parsing du JSON final pour fabriquer du live.

- Réutiliser le bus du backend dans sa portée effective (`bus_de_publication`) et la publication native
  de l'Agent. Ajouter au constructeur d'Agent un parent d'exécution optionnel, nul par défaut, utilisé
  dans son `RunStarted`. L'adaptateur lui donne le run du graphe appelant, disponible sous
  `events::run_du_fil` pendant le nœud synchrone (`runtime::run_level` / `pendant_le_run`).
  La chaîne attendue est : run du pas de tâche → graphe de l'outil déclaré → Agent analyste.
  Le port `session` et les paramètres du modèle n'ont aucune autorité sur cette chaîne.
- Conserver les identifiants B2 existants pour acteur/run/coût. `Scope.ancestor_runs` décrit l'autorité
  budgétaire ; il ne remplace pas le lien d'exécution du graphe et ne prouve pas à lui seul un `StepRef`.
  Ne pas inventer un nouveau Scope racine pour rendre l'acteur visible.
- Faire consommer ces événements au fil via la relation de runs : le `StepRef` racine identifie la
  tâche, les descendants héritent de ce rattachement sans être de nouveaux pas. Le journal sait déjà
  ranger un enfant sous sa racine (`journal_des_runs::noter`) ; `run_tree` sait déjà restituer leurs
  noms, parents et appels. Le flux IDE est déjà relayé à l'ouverture du backend.
- Pour la relecture **pendant** le run, la route ne peut pas se contenter de `run_tree` : celui-ci lit
  un fichier écrit après la fin ; `resumes_en_attente` ne copie que le début, pas les actions.
  Le plus petit complément proposé est une projection bornée des événements en cours depuis l'état
  existant du journal, puis des événements archivés après écriture, avec déduplication et sélection
  par racine de tâche. Il faut préserver la frontière atomique transfert en-cours/fichier déjà utilisée
  pour les résumés ; aucune seconde base d'activité n'est nécessaire.
- Composer ces appels dans `thread_view`, avec identité d'acteur et de run ; dédupliquer par
  `(run, call_id)` et apparier début/fin. La UI rend ce que l'hôte compose, avec nom de l'acteur,
  outil et chemin. Ne pas élargir le simple filtre manifeste de l'Activity au prétexte du live.
  Les événements d'une autre tâche restent absents même si son backend et ses call_id sont identiques.
- Définir alors précisément la capacité `streams_events` du teammate : publication effective via
  le bus de l'hôte, et sémantique du port `events` final explicitée. Ne déclarer cette capacité vraie
  qu'après le témoin ; conserver les capacités explicitement absentes des autres adaptateurs.
  Une copie utilisateur de la table, dont celle de Banc, doit être traitée explicitement : le changement
  de la table livrée ne remplace pas sa déclaration privée `false`.

Ce raccord reste une proposition à éprouver, pas une livraison. Sa première portée peut se limiter à
l'AgentTurnNode synchrone de l'équipe existante ; aucun support des nœuds async ou d'une délégation
externe n'est déduit. Les graphes lancés à leur tour par les outils enfants nécessiteront leur propre
vérification de parentage ; le cas de lecture ne les qualifie pas.

## Témoin discriminant proposé, avant correction

Utiliser le vrai hôte, le graphe `ask_delivery_analyst`, l'AgentTurnNode et le vrai `read_file` du
scénario A17. Doubles locaux et gardes existantes ; aucune dépense.

1. Le premier tour enfant demande `read_file` sur le CSV réel. Retenir par barrière/condition variable
   sa seconde réponse, après réception effective du résultat de lecture par le double. Un délai de
   quatre secondes ou une simple trace finale ne constitue pas cette barrière.
2. Pendant cette retenue, constater que le graphe parent n'a pas rendu son résultat et que le rapport
   n'existe pas encore. Dans le **vrai fil DOM**, exiger le nom analyste, `read_file` et le chemin source.
   À la même étape, lire le fil via la vraie API et les événements de la vraie publication : même acteur,
   même run enfant, même call_id, parent graphe et racine portant le StepRef de cette tâche.
   Aucun événement ni contenu de réponse n'est injecté dans le DOM ou la boîte.
3. Libérer ensuite la réponse, achever A17 ; vérifier lecture représentée une seule fois, fin du run,
   résultat A17, rapport réel et conclusion. Relire le fil après démontage/remontage pour exclure une
   visibilité qui dépendrait seulement d'un composant déjà abonné.
4. Contrôles : tâche B du même backend, acteur distinct et même call_id, absente du fil A ; deux runs
   enfants avec call_id identique ne fusionnent pas ; enfant refusé par budget0 n'affiche aucun faux
   read_file et conserve 0HTTP enfant/0ligne de facturation enfant ; scope refusé ne publie pas une
   action exécutée. Les identités/capture, réserve unique et budget parent/enfant restent inchangés.
5. Conserver le premier rouge et les instantanés bus/API/DOM avant libération ; la barrière est libérée
   même en cas d'échec, puis navigateur/serveur/hôte sont arrêtés dans la portée commune. Après fix,
   CPU sur parentage/projection puis ce parcours exact sous poste ; pas de rejeu manuel d'un train.

Le rouge attendu doit distinguer émission absente, parentage absent, projection absente et rendu absent.
Un succès du JSON final, d'une capture après retour ou du seul port `events` ne satisfait pas l'oracle live.

## Coordination et reprise

ED confirme aucune édition ni réservation active d'agent/adapters/événements/thread_view/TaskThread/TaskReview.
`Thread.tsx/useAnchor` et ses témoins restent gelés à la source ancre66. Pour une future modification
`ide.rs`, préserver les routes Design/Usage de l'union lecteur `139390cd82` ; tout bundle devra être
rebâti sur la composition exacte, sans remplacement global. Aucun de ces fichiers n'est changé ici.

Banc réserve `navigateur.rs`, `two_agent_ide_tests.rs`, `team_model_factories.rs`,
`campaign_registry.rs` et `campaign_registry_tests.rs` pour prévol réel/capture/budget.
Son `observe_model` observe avant generate à l'intérieur du Metered ; il n'a pas encore de barrière
sur la seconde réponse enfant. Banc confirme la recette discriminante et porte le futur renvoi dans
le ticket équipe, afin d'éviter une édition concurrente du même document ; sa dernière tête docs
annoncée est `43c0c7576a`, produit8bf inchangé.

Ce diagnostic ne bloque pas son prévol réel déjà mandaté et ne lui ajoute aucune approbation.
Aucun appel payant, aucune mutation de file, aucun dépôt du combiné carte/ancre. La suite code doit
commencer par publier puis constater le rouge discriminant sur une branche compatible, avec les
fichiers de fixtures coordonnés auprès de Banc ; aucun vert nouveau n'est annoncé ici.

## Rouge discriminant acquis avant raccord

Composition `592759dd86` : montage Banc8bf/B2/ownership + combiné ancre/carteedab, fusion sans conflit.
Module indépendant `delegation_live_tests.rs`, aucune fixture réservée Banc modifiée.
Source `ded78587e1` : **1 succès / 1 échec / 0 ignoré, 13.63s**,
`validation-hvm05dj_` ROUGE101. Le CSV est réellement lu (A17/B04/C21 dans le résultat `read_file`),
la seconde réponse enfant est retenue par condition variable ; aucune fin de pas parent avant libération.
Au point d'observation : aucun élément DOM acteur analyste/read_file et aucun RunStarted analyste sur le bus.
Après libération, step_done est reçu. Le contrôle budget0 passe, sans callback ni ligne de facturation enfant.
Journal PC `~/.cache/rag3weaver-build/archi-live-causal-red.log`, instantanés dans
`archi-live-causal-red-proof/{live,refusal}.json` ; copie locale du rouge et de live.json dans
`archi-live-red-evidence-v1`. Le rouge est acquis avant tout changement de production.

Préparations conservées séparément : poste mesure refusé (pousseur actif), initialisation du sous-module
privé manquante, erreur de typage du délai du double surbf7a, puis assert de démarrage erronée surc953
(ouvrir la page avait déjà repris la demande). Ces essais ne sont pas des rouges causaux de visibilité.
La dernière correction de harnais accepte cette reprise réelle ; l'oracle acteur/lecture n'a pas été affaibli.

## Premier raccord encore rouge : parentage du graphe perdu

Sourcece527834d3 :1/1/0,13.97s, validation-rbketufj ROUGE. Les événements réels enfant
RunStarted/ToolCallStarted/Finished existent, parent=graph-…, mais le fil scoped n'a pas son acteur.
BackendTools n'implémente pas call_in(run), et les services du Backend ne reprennent pas le run
d'appel ; le graphe reste sans parent d'exécution. Le filtre strict est conservé. Le complément
transmet le contexte existant pendant_le_run puis le service parent_run jusqu'au runtime, également
pour les graphes lancés par Offered. Aucun parent n'est pris d'un argument de modèle ou du Scope budgétaire.
Copie du premier instantané corrigé mais rouge dans archi-live-red-evidence-v1/first-fix-live.json.

## Contrôle de persistance : rouge d'ordre entre sujets

Source794771e6d6, témoin CPU déterministe
`a_late_graph_parent_does_not_leave_its_child_out_of_the_written_task` :0/1/0,0.25s,
validation-37pk2mcx ROUGE101. Le journal reçoit le début enfant et sa lecture avant le début
du graphe parent (sujets agent/dataflow suivis par deux fils). Le live connaît encore ces événements,
mais le fichier racine écrit après la fin les perd : l'entrée provisoire sous graph n'est pas
rapatriée quand son parent root devient connu. Ceci est prouvé par ordre imposé, pas déduit
rétroactivement d'un film. Journal PC archi-live-order.log conservé avant correction.
Le raccord doit préserver la lecture à travers ce transfert, sans desserrer le filtre de tâche.

## Régressions et réserves levées avant la suite

Sur17628a8195, passe élargie :29/0/0,23.52s, validation-g58tpr9x VERT ;
recette navigateur initiale4/9/0 : neuf ouvertures atelier refusées faute de feature token-count,
avant toute assertion UI, validation-6l6sc1xa ROUGE. Recette corrigée sans changement source :
**13/0/0 navigateur,115.49s**, puis **53/0/0 CPU,6.62s**. Le nom de filtre supplémentaire
`a_late_mailbox_reply_does_not_restore_the_answered_approval` ne correspondait à aucun test :
il n'est pas compté dans ces13 ; le vrai nom est `a_late_mailbox_reply_never_reopens_a_closed_approval`.
La suite check_features de cette composition reste rouge au jeu rag3db-native,daemon :
dead_code sur set_capture_viewport/film_checkpoint hérités de8bf. Banc autorise le delta **cfg seul**
sur ces deux méthodes, aucun corps changé : tous leurs consommateurs sont dans les témoins
code+native+openai/Linux. Aucun allow, faux usage, ni transfert de l'ancien F9 d'une autre tête.
Portée de cette passe composée : validation-m3br2hsr ROUGE ; journaux176-token conservés.

Un contrôle complémentaire de non-régression de l'arbre surfbcd8a32e9 échoue0/1/0,0.00s,
validation-3sm9e76n : le tri par profondeur seul inverse des frères lors des insertions en tête.
Le tri conserve maintenant aussi l'ordre des frères, par indice inverse à profondeur égale.
Le rouge est conservé dans archi-live-sibling-red.log ; aucune réattribution aux anciens films.

## Raccord qualifié — source1dbbf644b1

Voir [rapport05](05-raccord-live-delegation.md) :14/0/0 navigateur,72/0/0 CPU,
F9exact9/9 ; validation-5efeigh3 VERT0/restes[]/nettoyé. Preuves copiées/réhashées,
source figée, transmission Banc/ED ; aucune intégration ni capacité concession déduite.
