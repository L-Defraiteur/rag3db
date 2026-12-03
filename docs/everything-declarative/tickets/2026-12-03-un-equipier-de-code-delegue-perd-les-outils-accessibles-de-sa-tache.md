# Un équipier de code délégué perd les outils accessibles de sa tâche

- **État** : ouvert (3 décembre 2026)
- **Famille** : produit
- **Gravité** : un enfant généraliste ne peut pas lire, chercher ou modifier dans le workspace autorisé sans répéter la liste dans son graphe.
- **Atteignable en service** : oui, AgentTurnNode déléguant à teammate et aux rôles de son adaptateur.
- **Touche rag3weaver** : oui, agent_adapters, contrat AgentTurnNode et son admission/dry_run.
- **Pour** : everything-declarative, coordination Archi et TTY
- **Signalé par** : Lucie, mandat explicite du 3 décembre ; refus document_range observé par TTY dans la concession à deux agents.

## Contrat et frontière

Un équipier de code généraliste délégué reçoit sans liste répétée les outils
réellement accessibles dans le workspace/backend autorisé de sa tâche.
Liste omise : défaut du catalogue autorisé ; liste vide explicite : aucun
outil ; rôle spécialisé : borne supplémentaire ; liste explicite : intersection.
Même contrat pour catalogue affiché, appels exécutables et dry_run, y compris
rôles et port tools. Un appel hors catalogue reste refusé.

Réutiliser catalogue et gardes existants, sans élargir permissions, racines,
sources de données ou politiques d'écriture. Pas de deuxième implémentation
du routage enfant : Archi porte le raccord live/parent/backend en cours.

## Reprise et coordination avant diff

WT propre neuf cx-ed-delegated-tools-r1, base master fraîche b598e3a3e2.
Coordination immédiate demandée à Archi sur agent_adapters.rs/base live et à
TTY sur son rouge document_range (ticket concession à deux agents).
Aucune édition de leurs branches. L1/Usage et le lecteur Design restent
indépendants et figés. Le pin compatible Archi sera consigné avant code.

## Preuve attendue

Témoin rouge publié avant correctif par le point d'entrée AgentTurnNode,
vrais appels lecture/recherche/édition autorisée dans un workspace jetable,
modèle synthétique sans appel payant. Contrôles omission/vide/rôle/intersection,
port tools, catalogue de la requête modèle, appel hors catalogue refusé,
dry_run et isolation workspace/backend. Vert sur la tête corrective exacte,
suites requises et features avant dépôt ordinaire, suivi du verdict officiel.
Ni statut finished ni trace ok seuls ne qualifient les opérations.


Arbitrage de base avant diff produit : Archi confirme source live1db figée,
mais non déposée et dépendante de son arbitrage ancre/carte. Pour ne pas
contourner ces lots, reprise r2 sur master frais seul ; r1/69c3 reste une
préparation historique non qualifiée/non déposée. Propriété politique des
outils agent_adapters/AgentTurnNode ED, aucune édition concurrente Archi.
Futur raccord live préservé par coordination du delta, pas importé artificiellement.
Le refus document_range EXPLICITE sur backend créé est distinct et reste
au ticket concession TTY436746f84e/Archi ; aucun rebinding enfant ajouté ici.


Premier lancement cfa6e7c630 refusé à la compilation du témoin : helper
agent_turn_tests sous cfg openai-llm et import super inutile. Rouge de harnais,
non qualifiant pour le défaut ; log red/tests.log conservé avant correction.
Extraction locale de la vraie réponse, sans changer runtime ni features pour
masquer cette dépendance. Témoins additionnels rôles/ports/dry_run publiés
avant leur exécution et avant tout correctif produit.


8cec70f6e2 compile puis refuse les 11 fixtures avant leur scénario : manifeste
commands=off gardait un outil run_commands (contrat de chargement invalide),
et trois arêtes employaient une syntaxe pointée au lieu du label Mermaid.
Rouge de préparation conservé red2 ; correction fixture seule : retire les
outils à politique run_commands avec la porte off, câble value:tools selon
la syntaxe du système. Aucun correctif runtime encore appliqué.


Rouge produit réel de001f58e5 : 5PASS/6FAIL/0ignored en6,73s sousposte,
red3/tests.log ; omission sans catalogue, vide rôle contourné, nom absent du
catalogue exécuté, rôle lecture dry_run non reconnu et tools câblé qui édite
sous dry_run sont observés. Produit inchangé avant ce rouge. Correctif :
Option tools (omission/vide distincts), intersection commune sur les defs de
OutilsDuChat/DeclarationTools existants, mêmes gardes de tâche et empreintes ;
dry_plan tient compte des capacités de l'adaptateur réel et du port tools
câblé (effet conservateur). Aucun routage backend créé ni classement erreur
Offered modifié : propriété Archi distincte, coordination maintenue.


9314522773 : 10PASS/1FAIL/0ignored en12,14s. Dernière assertion exigeait le
principal intact alors que la fixture avait gardé teammate.workspace par
défaut (sur place). Ce n'est pas une fuite de racine : contrat de fixture
incorrect. Déclare workspace=copy comme le témoin chat_qui_code existant et
ajoute assert_ne des racines canoniques avant toute opération. Gardes et
assertion principal inchangé restent exigées. Résultat historique conservé
(green/tests.log), aucune modification supplémentaire du runtime.


d1525f15de : 11PASS/0FAIL/0ignored en11,96s, mêmes juges, vraie copie
séparée, lecture/grep/édition réels et principal intact. Qualification finale
prévue : ces 11 exacts, régressions AgentTurnNode/B1 et nature dry_run,
check_features9/9 sur tête propre finale. required_suites.sh ne prescrit
aucune suite supplémentaire pour ces chemins. Pas de lib entière auteur.
Target ED connu conservé ; ménage local par helper commun si plafond/volume
l'impose, aucun SDK rebâti. Dépôt indépendant sur master, pas parent live,
ni Usage/L1, ni correction du routage document_range.


Contre-exemple complémentaire avant finalisation : un backend peut donner
le nom read_file à un graphe d'édition autorisé. La table reading_tools ne
suffit pas à qualifier ce catalogue réel pour dry_run. Nouveau juge publié
avant correction : rôle borné read_file, même nom sur graphe/politique write,
dry_run doit remplacer le tour avant le modèle et laisser le fichier intact.
Réutiliser reads_only/snapshot_safe et la politique réelles du catalogue,
aucun routage supplémentaire. La passe 2080 est conservée comme étape,
pas qualification de la future tête comportant ce nouveau juge.


Contre-exemple73b67590c9 : 0PASS/1FAIL/0ignored en2,15s, le dry-run
jouait réellement l'outil d'écriture nommé read_file (red-alias2). Le premier
lanceur exact avait placé --exact du mauvais côté de -- : erreur de CLI
conservée red-alias, non qualifiante. Correction après rouge : factorise le
garde commun reads_only (politique/harnais/hooks) et exige snapshot_safe du
graphe réel pour tous arguments avant la classification Model. Noms seuls
insuffisants, imports non prouvés conservateurs. Omission sérialisée omise,
liste vide sérialisée [] ; aucun changement de protocole public des graphes.
Qualification finale nouvelle tête : 12 juges +5 régressions AgentTurnNode/B1
+1 nature dry_run, features9 ; les verts2080 restent historiques seulement.


Qualification finale459a9ffcc725a33f76ccec1c86bd49b7259898dc : 12/0/0
juges produit, 5/0/0 régressions AgentTurnNode/B1, 1/0/0 nature dry_run,
features9/9 sur tête propre. Scope validation-wxw8kyo7 VERT0/restes[]/nettoyé,
SDK inchangé, quiescence exe/cwd trouvée vide. 119 fichiers de preuves
PC/local réhachés zéro écart, manifeste
fa3d08118c3fc0a1ebf9f01ddca81e0f449c0cafc25fdfe02f56eedc903fe6f9.
[Rapport et reprise](../03-12-2026/05-outils-des-equipiers-delegues.md).
Dépôt ordinaire demandé sous ed-delegated-code-tools-03dec, sans parent
live/Usage/edab ; ticket ouvert jusqu'à verdict officiel/landed/ascendance.
