# Ligne humaine et question dans le DAG — 5 décembre

## Raccord de données existantes

Suite autorisée du rapport09/44d031e32b. Base identique, WT PC isolé /home/lucied/git_workspaces/archi/05-12-2026-turn-interaction-binding, branche codex/archi-turn-interaction-binding-05dec. TTY coordonné avant diff, aucun verrou/diff client ; son témoin PTY reste distinct. Source qualifiée b8618acf05135549755ecb717fc51002891193d7. Aucun nouveau nœud, port, moteur, modèle de projet, setter ou API.

Le port turn JSON existant reçoit maintenant :
- task : parent, task (nom de la tâche), backend, key (clé de boîte parent/task), agent_key ; valeurs de la tâche vérifiée par l’hôte et de sa boîte.
- interaction : la ligne complète sélectionnée dans les nouvelles lignes de cette boîte, pas une reconstruction du prompt. Elle conserve id/at/kind/from/text/by et reply_to lorsqu’il existe ; by provient toujours de l’authentification hôte, pas du corps déclaré par le modèle.
- question : présente SEULEMENT si reply_to retrouve dans la même boîte une vraie ligne kind=question émise par teammate ou graph. La référence et les données de question sont recopiées, aucune question fabriquée depuis la prose.

request/recent/recall/scout/threshold restent compatibles. Le point d’appel transmet l’objet de boîte au lieu de sa seule chaîne text. Les réponses answer sont proposées au hook, mais retournent sans action si aucun graphe utilisateur valide n’est déclaré : le comportement request/instruction du graphe livré reste. Pour les réponses, pas de scout implicite ni de nouveau service LLM ; les données et le graphe explicitement déclaré suffisent. Chargement déclaré, bornes et frontière de stop du lot précédent conservés.

La déclaration de paramètre dans at_turn_start.mmd documente ces champs sans changer le type JSON ni le corps du DAG livré. Les seuls fichiers produit modifiés sont turn_start.rs, le point d’appel de teammate.rs et cette description du port. Pas de changement du setter, /project, droits, TTY réel ou critère de diagnostic flux c7fa43e6a6.

## Rouge conservé et même témoin étendu

Le témoin a7d994 et son rouge sur absence de task.backend restent au rapport09. Extension prépubliée e4081f7ffb, SANS retrait des assertions du cas libre : après ce premier cas, un deuxième request demande une vraie question ; le double appelle réellement edit_plan avec un élément bloqué/question. Le juge attend la question persistée puis répond via HTTP humain à son id. Il ne fait aucun append privilégié de question/answer ni attribution de projet. Le graphe déjà déclaré compare la référence reply_to à question.id.

Rouge sur produit précédent, sourcee408 :0/1/0,0.85s, validation-3pdnv4h7. Même premier invariant manquant task.backend Null, cas corrélé non encore atteint. Après raccord b861, EXACT même fichier de témoin byte pour byte :1/0/0,0.89s, validation-2rfnlhqv VERT/code0/restes=[]/nettoye=true, sous poste cpu/32G/j8/confineur. Pas de matrice ni F9.

Preuve effective : même tâche backend814b79c3ac19, parent4ad628cde548, key4ad628cde548/interaction, agent:interaction-b95925. Premier request humain ligne:0, sans reply_to, reçu identique par le DAG et sortie free. Question créée par l’outil du modèle ligne:9, kindquestion/fromteammate. Réponse HTTP humaine ligne:11, by.kindhuman/clienttty, reply_to=:9 ; received.interaction est exactement cette ligne, received.question.id=:9 et la sortie du DAG est correlated. Reçu HTTP started=false pour la réponse : la boucle existante reprend, pas de second équipier lancé. Cinq callbacks locaux nécessaires au dialogue/question/clôture, deux ended ; zéro fournisseur, mémoire absente/scoutoff tout au long.

Les traces utilisent le kind scout historique du hook avec received et decision ; leur étiquette ne signifie pas un appel scout (received.scout=false). Le libellé/critère diagnostic relève du ticket flux séparé, pas corrigé ici.

## Ce qui est utilisable et ce qui ne l’est pas encore

TTY peut maintenant composer son graphe de produit avec ces données attestées sur b861, sans adopter une primitive de projet ou /project. La présentation/politique et l’interprétation du choix restent dans le DAG/gabarit. Les valeurs sont des faits de contexte dans CETTE invocation hôte, pas un jeton humain transférable à n’importe quel appel de graphe ou une nouvelle autorisation d’écriture.

Cette preuve qualifie la transmission et la distinction saisie libre/réponse corrélée. Elle ne qualifie pas la transformation d’une phrase libre en ID projet, la validité métier d’un choix, l’écriture d’un lien, l’affectation du registre, la gestion d’un reply_to inconnu/expiré/rejoué, ni la persistance du résultat de sélection. Une question AskNode appelée directement depuis ce hook a encore besoin de sa liaison de question box : le témoin utilise une question réelle de l’outil edit_plan existant, sans prétendre avoir raccordé QUESTION_SERVICE au hook. Aucune suite implicite ni moteur neuf.

## Reprise et preuves PC

Pin utilisable transmis à TTY : b8618acf05135549755ecb717fc51002891193d7, branche codex/archi-turn-interaction-binding-05dec ; modèle de graphe/test dans turn_start/interaction_witness.rs. Le client et la preuve TTY restent sa propriété, aucun run supplémentaire demandé ici. Prochain maillon utile : composition du choix déclaré par son propriétaire, sans confondre réception de réponse et écriture acquise.

Preuves /home/lucied/.cache/rag3weaver-build/archi-turn-binding-20261205/{rouge,vert} : scripts fixant le SHA, logs, evidence-7b1f.json (nom historique, sourceb861 effective), summary.json et manifestes. Manifeste rouge9771fb99d3232a4b1b52182ef685a53b8ee27fcbbaf09c9e78ff4f4a0b0ba52b ; vertf096e7a8c086ae9992f45349041115d427d55b4c74a9cfd120dacc7cc5496d52 ; preuve vertef7701281a431a0cece4d47175872ed3cee27589b3f06e43833efca3ee9cb430b. Anciennes preuves intactes, aucun job de cet exercice actif. Pas de service partagé, Sairen, fournisseur, suite globale, file, intégration master ou déploiement. Ticket parent ouvert.
