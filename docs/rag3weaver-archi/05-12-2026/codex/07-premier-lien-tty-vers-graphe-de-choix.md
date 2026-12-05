# Premier lien TTY → graphe du choix — correction de cadrage

## Lecture seule du 5 décembre

Correction C7/Lucie 27a0227e017f00cfb567ccdbc1582e634274c5ce reçue : décrire la valeur produite et l’entrée attendue avant de choisir une primitive. Lecture sur d0527ef368, preuves TTY9f0a4864e5 et natives déjà acquises réutilisées. Aucun runtime, client, graphe ou test modifié/rejoué ; aucun nouveau lot parallèle.

La route80615 et son vert restent une OPTION DE COMPATIBILITÉ vérifiée vers un setter existant, PAS une preuve qu’un parcours déclaratif nécessiterait une nouvelle primitive native. L’absence d’outil dont le nom contient project dans le catalogue TTY ne prouve pas l’impossibilité de composer un DAG. Ce constat corrige explicitement l’inférence trop rapide « opération manquante donc route Rust » du rapport06.

## Valeur réellement produite

TTY9f0a/rapport04 (source7846b2a69a67cf21393cef9f1073246ca969a242) : proposition des deux projets rendue dans le terminal, puis saisie libre « Je choisis le projet Borealis fixture. ». La boîte reçoit une instruction, by.kind=human/client=tty ; le deuxième appel scripté reçoit ce texte. Pas de question structurée pending dans ce parcours, donc pas de reply_to, pas d’ID projet dans le corps. Le double n’appelle aucun outil de sélection ; absence d’attribution observée, pas refus d’une écriture déjà raccordée.

Chemin source : tty/boite.rs::message (:220) produit {backend,task,kind,text}. Si une attente question EXISTE, boite::reponse (:230) produit déjà {backend,task,kind:answer,text,reply_to}. tui.rs:465/475 utilise post_typed dans les deux cas. Le titre humain n’est pas auto-déclaré dans le JSON : ide.rs appelle by_of à partir de X-Rag3weaver-User ou du cookie utilisateur ; la ligne persistée reçoit id/at/by. Ces références/provenances existent donc côté hôte et sont réutilisables, sans reconstruire une identité depuis le texte.

## Première arête bloquée dans le chemin existant

Amont : ligne de boîte {id,kind,text,by,reply_to?} et contexte de tâche parent/task/backend déjà connus de l’hôte ; candidats et selected sont disponibles dans task_project_context.

Aval visé : un graphe de produit reçoit la même interaction et la référence de tâche, puis peut décider, poser une question et écrire selon sa déclaration. Son entrée doit distinguer une instruction libre d’une réponse à une question, et les faits humains attestés des chaînes qu’un modèle pourrait inventer.

Aujourd’hui teammate.rs appelle at_turn_start avec t/files mais seulement request:&str et recent:&str comme données de tour. turn_start.rs:197–223 construit facts={request,recent,recall,scout,threshold}. Il ne transmet ni ligne id/by/reply_to, ni référence de tâche ni candidats structurés dans ce port. L’interface de templates/teammate/graphs/at_turn_start.mmd est pourtant déjà un paramètre turn JSON ; RhaiNode(value=$turn) reçoit ce JSON. Une simple liaison ajoutée DANS LE DAG ne peut recréer les champs déjà retirés par l’appelant ni certifier leur provenance humaine à partir du texte.

La première petite brique à raccorder est donc UNE LIAISON D’ENTRÉE, pas un nouveau type de projet : projeter l’interaction hôte existante dans l’argument JSON du hook, par exemple turn.interaction={id,kind,text,by,reply_to?} et turn.task={parent,task,backend}, avec contexte de produit fourni comme données. Noms proposés, NON IMPLÉMENTÉS/NON FIGÉS. Le port JSON et les transformations Rhai existants peuvent porter ces valeurs ; aucune nécessité établie d’un nouveau port ou nœud natif. L’hôte doit conserver la source de ces faits : le graphe ne fabrique pas by.kind=human depuis un argument modèle.

Borne d’accessibilité à ne pas masquer : ce hook retourne aujourd’hui None avant exécution si memory absente ET scout désactivé (turn_start.rs:219). Même un bon graphe n’est alors pas appelé. Adapter la liaison/invocation d’un hook produit déclaré est à étudier avant de prétendre le parcours accessible ; pas un besoin démontré d’un moteur nouveau. Aucun changement de cette condition dans cette passe.

## Capacités à composer, sans présupposer l’écriture

AskNode → ListenNode existe, avec poignée de question numérotée, choices et refus de réponse hors choix ; teammate_tests/graph_question.rs en est le témoin natif existant. TTY sait déjà répondre à une attente par reply_to. On peut donc étudier un parcours déclaré qui pose une VRAIE question à choix identifiables, plutôt que parser arbitrairement la phrase libre du rouge9f0a. Ce témoin n’établit pas à lui seul que le hook at_turn_start possède la question box : AskNode demande QUESTION_SERVICE, et la voie du hook ne l’enregistre pas aujourd’hui. Il faut vérifier/réemployer la liaison de contexte de la voie graphe appelée par un outil, pas inventer une seconde boîte. De plus background::Registry::answer garde actuellement le résultat de réponse, pas toute l’enveloppe by/reply_to : ne pas confondre corrélation de poignée et attestation humaine portée jusqu’à un écrivain.

Pour le métier déclaré, les capacités EntityRecordNode/LinkRecordNode existent pour des entités/relations déclarées et leurs gardes. Elles ne doivent pas être écartées au seul motif qu’un setter Rust existe. Mais écrire une relation de catalogue et modifier le champ du registre Tache.project sont deux effets différents dans le produit actuel : ne pas les déclarer équivalents sans liaison. Le seul écrivain direct de Tache.project repéré est set_task_project, appelé par les routes et les contrôles hôte ; il n’est pas exposé par le hook en service de graphe. Ce serait une arête ULTÉRIEURE à examiner, après l’entrée attestée, pas une justification de créer dès maintenant un ProjectNode ou un modèle universel.

## Suite minimale et limite du résultat

Première vérification utile à définir si mandat : montrer qu’un graphe déclaré reçoit la ligne humaine exacte (id/by/reply_to présent ou absent) et la référence de tâche, puis qu’il distingue la phrase libre d’une réponse corrélée. Réutiliser le port turn JSON et les mécanismes de question existants avant d’ajouter une capacité. Pas de nouveau test joué ici, pas de requalification des verts, pas de choix d’implémentation imposé.

Le gabarit actuel contrôle la présentation et la consigne de choix seulement ; la déclaration d’entités/liens/règles et leur persistance métier ne sont pas migrées par80615. L’action HTTP humaine reste disponible et ses limites au rapport06, mais elle n’est ni le parcours DAG déjà livré ni une obligation architecturale pour les autres produits. Aucun Sairen, modèle réel, droits, API supplémentaire, file ou déploiement. Ticket existant complété ; worktree /home/lucied/git_workspaces/archi/05-12-2026-human-project-choice, branche codex/archi-human-project-choice-05dec.
