# delegate : l'équipier lance un sous-agent et lui parle

- **État** : ouvert, le 16 novembre 2026 ; à faire par Codex (passation d'archi).
- **Famille** : produit
- **Pour** : archi (passation à Codex)
- **Gravité** : fonction manquante, voulue par Lucie (« j'ai pas l'impression qu'il sache lancer de sous-agent ni leur parler en temps réel »).
- **Atteignable en service** : non, à construire.
- **Touche rag3weaver** : oui
- **Signalé par** : c7 et Lucie, le 15 novembre 2026

## Ce qu'il faut faire

Suivre la conception acceptée par c7 : `docs/rag3weaver-archi/15-11-2026/10-conception-delegate.md`
(quatre outils `delegate`, `reply`, `stop`, `wait` ; branche `agent/<parent>--<nom>` ; les lignes du
sous-agent recopiées chez le parent en `from: "subagent"` avec `name` et `task` ; fusion ou
proposition ; bornes `teammate.delegation`). Les deux préalables vérifiés y sont écrits : la branche
d'une sous-tâche (`taches.rs:634`) et `parent_task` en dur à `null` (`daemon_host.rs:1645`).

## Comment le prouver

Les témoins rouges de la page, sur le faux modèle, en commençant par les préalables (une sous-tâche
prend `agent/<parent>--<nom>` et part de la tête du parent ; `parent_task` exposé). Passe comme le
plafond, plus `e2e_demon_hote`.

## Taille et blocage

3 jours, en trois lots (préalables ; outils et boîte ; fusion et bornes). Après S1 et S2 : un
sous-agent qui s'épuise en lecture n'apporte rien.


## Priorité du 2 décembre : une petite tâche IDE terminée par deux agents

Lucie demande maintenant une preuve minimale dans le vrai parcours IDE, d'abord modèles scriptés puis DeepSeek Vertex, coopération et résultat visibles. Le banc porte scénario/oracle/trace/film sous docs/banc/tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md ; la brique à un équipier est déjà verte sur sonde, elle ne vaut pas preuve de deux agents.

B1 atterri40349ae6/PR1152 : réutiliser les rôles déclarés et AgentTurnNode avant de fabriquer un nouvel outil de délégation. Archi garde rôles/bornes B2 et rattachement des tours ; confirmer le contrat disponible et les sorties trace/coût. Scénario proposé : analyste read_file seul lit trois lignesCSV, rend A17 pour mercredi ; orchestrateur écrit le rapport et répond dans l'IDE. Pas d'autre backend nécessaire au minimum. La capture doit être prête avant tout appel réel, tous les échecs/traces/coûts conservés ; pas de départ si capture indisponible. Le parent reste ouvert jusqu'à la preuve du parcours, pas clos sur seule présence des primitives.

## Jalon suivant : orchestration autonome à partir d’un objectif

Précision de Lucie, le 2 décembre 2026 : ce jalon vient **après la preuve minimale à deux agents**, qui garde la priorité. La preuve scriptée du minimum est acquise sur094d72380d ; sa passe réelle reste soumise à B2/coûts et à la capture stricte (rapport banc/02-12-2026/04). Ce résultat ne clôt pas le présent ticket équipe.

L’entrée du jalon autonome donne seulement un objectif, les pièces disponibles et un résultat observable. L’orchestrateur choisit sa décomposition : il crée ses tickets à la volée, instancie les équipiers utiles, leur attribue les tickets, recueille leurs retours et vérifie leurs livrables avant de clore. Ne pas fournir au modèle réel un script de répartition, une liste de rôles à instancier obligatoirement, un ordre d’affectations ni un nombre imposé de sous-tâches. Les capacités et bornes déclarées restent applicables. Une répartition différente ou plus courte est recevable si elle satisfait l’objectif et les preuves de coopération/vérification.

Critère observable dans l’IDE : relier chaque ticket à son auteur et à son objectif, montrer ses affectations et les identités des équipiers, garder demandes et retours, puis la vérification et les motifs/preuves de clôture. Un compte rendu final affirmant « terminé » ne suffit pas : les livrables et leurs contrôles doivent être consultables, et une clôture justifiée par un contrôle raté ou absent reste non qualifiée.

Scénario candidat déjà envisagé : petit catalogue de véhicules depuis le XLSX sale de `tests/fixtures/demo-concession`, avec filtre de prix et fiche véhicule. Les résultats du filtre et les valeurs des fiches se vérifient contre les données et `attendu.json`. Donner le classeur, les pièces associées et cet objectif ; laisser le modèle décider qui fait quoi. Si une découverte appelle du travail supplémentaire, sa création de ticket, son attribution, son retour et sa clôture vérifiée doivent se voir dans l’IDE, sans injecter à l’avance leur séquence au modèle réel.

Les étapes sont d’abord éprouvées avec déclarations et modèles scriptés ; ces témoins servent à vérifier les capacités et l’oracle, pas à imposer leur répartition au modèle réel. Pour **toute tentative réelle**, capture prête et première image conservée avant le premier appel de tout agent ou auxiliaire ; pas de départ si indisponible. Garder également les échecs, traces et coûts, sous le budget existant10$/jour cumulé et après qualification des dépendances réelles. Aucun appel réel ni opération réservée à Lucie n’est autorisé par le seul ajout de ce critère.

## Référence locale de Lucie et ordre des jalons

Page relue dans son arbre local : `/home/lucied/git_workspaces/rag3db/docs/orchestration/02-12-2026/05-la-demo-d-equipe-pour-codex.md`, notamment §4. Ordre conservé :

1. Dépôt du témoin1 magasin (un équipier, modèle scripté, chemin déclaré).
2. Petite tâche à deux agents : scriptée, puis même tâche DeepSeek via Vertex, chaque tentative réelle filmée avant le premier appel. La preuve scriptée094d72380d ne dispense pas de la passe réelle et de ses prérequis.
3. Ensuite seulement concessionnaire en équipe, depuis la fixture `demo-concession` existante.

Pour le concessionnaire, les agents **construisent eux-mêmes le backend** : schéma, ingestion et requêtes depuis les pièces et une consigne courte ; pas de backend/graphe de solution fourni à jouer. Entrée agent : XLSX sale et pièces de données associées, notamment modeles.csv ; objectif observable : catalogue filtrable par prix et fiches vérifiables. **attendu.json reste exclusivement côté juge**, hors workspace, pièces jointes, prompts et outils accessibles aux agents. Le backend de référence de la fixture reste également côté qualification. Les contrôles comparent filtre et fiches aux données et à l’oracle sans dicter une répartition au modèle réel.

Pièges déjà présents : conversion HT/TTC et hybrides essence/diesel distingués par le modèle ADEME lié. Un prix « sur demande » est seulement une hypothèse d’extension, pas une donnée existante ni une découverte à forcer. Le critère de découverte devenue ticket porte sur un constat réel, puis affectation, retour et clôture vérifiée visibles dans l’IDE.

Hôte jetable isolé avec fixtures uniquement, propre configuration/bases/registre et port libre **hors7991** et hors services existants. Budget cumulé **10USD/jour**, tous agents et tentatives compris ; conserver aussi échecs, traces et coûts. Film prêt avant tout appel réel, auxiliaires compris ; aucun départ sans capture disponible. Les garde-fous B2 et capture stricte restent à qualifier.

Contrôle queue.tsv/landed.tsv effectué sur luciepc pour cette mise à jour : B1 `b1-team-roles` atterri40349ae6e695e0ff10b091af70c97faf25060839 ; A1 `template-donnees` atterri a021b3b0a0d39674aba845ccb9e466327bb3666e ; `film-2` atterri5985fe9e577cdfab56912eeca3bb048629c84c37. Les trois autres dépendances restent en file : `ed-create-backend-files` ce9940370ef4348a37d816e4ab8a678627bbfb00 ; A2 `created-backend-param` c519284dccd221554d74df6d488d233b2d961daa ; `declare-schema` be6cc9aace54884d16a6fa60ff867ae8f23e913a. Ce relevé actualise la mention historique « B1 en file » de la page ; revérifier avant les scénarios concernés, sans modifier ni redéposer ces lots.
