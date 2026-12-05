# DAG de tour atteint, enveloppe encore absente — 5 décembre

## Raccord d’invocation sur déclaration existante

Suite autorisée du rouge a7d99436c2 / rapport08, base5d8ca47165. WT PC neuf /home/lucied/git_workspaces/archi/05-12-2026-declared-turn-hook, branche codex/archi-declared-turn-hook-05dec. TTY coordonné sur les blocs de chargement/exécution ; aucun doublon de client, setter, Step::tool_defs ou browser.

Source prépubliée et distante vérifiée6fa97474d7e959494f3bed7d1940550a7415572e. Le mécanisme de déclaration est le fichier existant <config>/templates/teammate/graphs/at_turn_start.mmd. Le chargeur distingue maintenant déclaration utilisateur valide et graphe livré. Une déclaration valide peut être exécutée sans mémoire/scout ; sans déclaration ni service, le saut précédent reste. Déclaration invalide : pas de faux service ni de nouvelle capacité, le repli livré reste conditionné aux services habituels. Le wrapper de chargement utilisé par le témoin reste disponible sous cfg(test).

L’attente du graphe explicite reprend la borne existante max_ms de la table, sans nouveau paramètre : worker borné côté attente hôte, mêmes NodeRegistry/NodeTypePolicy et limites du runtime. Aucun service supplémentaire enregistré ni modèle résolu pour le cas scoutoff. Le comportement livré avec mémoire seule reste synchrone comme auparavant ; le scout garde sa borne. Un stop non hôte/non équipier présent en boîte est vérifié pendant l’attente bornée ; le retour passe par la frontière de boîte existante avant tout pas modèle. Aucun signal d’arrêt ni commande de stop reclassé en texte modèle. Ce sont des préservations de mécanisme en lecture de diff ; délais/stop concurrent ne sont pas exercés par le témoin courant. L’abandon de l’attente ne prouve pas une destruction physique du worker ; le graphe garde les limites et l’annulation coopérative du runtime existant, sans nouveau moteur.

## Même témoin, nouvel invariant effectivement atteint

interaction_witness.rs est byte-identique à a7d994 (précondition observe.result, même demande HTTP, même scoutoff et mémoire absente). Une seule passe du même exact sous poste cpu/32G/j8/confineur. Résultat0/1/0,0.83s, validation-3hehetqw ROUGE/code101/restes=[]/nettoye=true.

L’ancien refus « declared DAG reached » est franchi : trace du RhaiNode effectivement publiée et marqueur INTERACTION-DAG:free présent dans le tour. received est exactement {request:"Je choisis le projet Borealis fixture.",recent:"",recall:false,scout:false,threshold:0.5}. Un seul callback local, comme le témoin précédent ; zéro modèle fournisseur et zéro service mémoire/scout activé. La trace est rangée sous le kind scout hérité du hook ; cette étiquette NE prouve PAS qu’un service scout a tourné (le fait reçu scout=false l’exclut ici).

Le premier NOUVEAU rouge est l’assertion suivante, turn.task.backend : attendu47e17679c279, obtenuNull. La tâche réelle existe (parent4a90f718852c, nominteraction), et la ligne réelle4a90f718852c/interaction:0 a by.kind=human/client=tty, texte libre et aucun reply_to. Ces faits sont dans la boîte/preuve, mais absents du JSON reçu par le graphe. Le raccord d’invocation fonctionne ; la liaison de données du rapport07 manque toujours.

Les assertions id/by/reply_to suivantes ne sont pas franchies, même si l’absence des champs est directement lisible dans received. Le label free est le défaut du petit script en l’absence d’interaction/question, PAS une qualification de la distinction avec une réponse humaine corrélée. Ce second parcours n’est pas exécuté. Aucun choix de projet/persistance ou effet d’écriture n’est qualifié.

## Arrêt, preuves et première suite utile

Arrêt au premier nouveau rouge, sans corriger l’enveloppe dans cette passe ni lancer d’autre suite. Petit raccord suivant identifié : transmettre dans le port turn JSON existant la référence de tâche et la ligne humaine attestée au lieu du seul request/recent. Préserver source id/by/reply_to hôte ; ne pas inventer une question/réponse depuis le texte. Pas de nouveau port ou ProjectNode établi nécessaire. Les graphes peuvent maintenant être appelés sans services artificiels, mais le raccord humain complet n’est pas encore utilisable par le témoin TTY ; pas de pin déclaré complet ni nouvelle passe TTY sollicitée.

Preuves PC /home/lucied/.cache/rag3weaver-build/archi-declared-turn-hook-20261205 ; run.sh/log, evidence-7b1f.json (nom historique, source6fa974), summary.json, manifest.json. SHA256 manifeste cca7341091b64136616b63211aa83336004bdd8fcf86077c113141b460846105 ; preuve841343ecb1ba0302382e60834434fc844642ecdff6bac44c160ded7fd8cd11ce. Ancien rouge et montage réparé du rapport08 intacts. Aucun job de cet exercice actif, WT propre après publication documentaire, sous-module82df conservé.

Pas de faux service, setter, droits, TTY réel, Sairen, fournisseur, moteur neuf, F9, intégration /project, file, master ou déploiement. L’héritage des routes de la base demeure hors exercice. La qualification est partielle (invocation acquise, données non acquises), pas un lot global vert.
