# Première tâche IDE à deux agents — preuve scriptée et prérequis réels

**Parcours scripté vert sur `094d72380d` : 1PASS/0FAIL/0ignored, 14.77s.** Le vrai IDE lance la tâche ; l’analyste lit la source, rend son rapport, le parent écrit `reports/dispatch.md` et conclut avec A17 visible. Common `validation-sjhnyrcy` : VERT/code0/restes[]/nettoyétrue. Aucun modèle réel lancé. DeepSeek reste bloqué par les prérequis ci-dessous.

[Ticket du parcours](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md), lié au ticket équipe/delegate d’Archi. Le témoin à un équipier reste une brique. [Inventaires SHA et provenance des preuves](05-preuves-premiers-essais-equipe.md).

## Résultat, délégation et chemin observés

Fixture synthétique `tests/fixtures/team-dispatch` : A17 prête mercredi, B04 annulée mercredi, C21 prête jeudi. Demande IDE identique pour la future passe DeepSeek : sélection vérifiée par l’analyste, rapport écrit, conclusion rendue. Oracle : A17 seul, source citée, pièges exclus, source inchangée.

Le parent utilise CallbackLlm ; l’analyste est un rôle déclaré distinct, servi par un serveur SSE local et le véritable AgentTurnNode. Son seul outil offert est `read_file`. Deux requêtes enfant : demande de lecture puis retour contenant réellement les trois lignes CSV. Le parent reçoit `status.state=finished`, rapport sourcé, `trace=[read_file:ok]` et usage200/20 du faux SSE ; il utilise ce retour pour écrire. Trois appels parent. Le fil montre la demande à l’analyste, l’outil déclaré, l’édition du rapport et la conclusion. Cette preuve ne revendique pas une vue hiérarchique d’équipe ni des événements enfant diffusés par B1.

Chemin déclaré `tests/agent-paths/two_agents_finish_a_delivery_summary_in_the_ide.json`. Chemin observé : `ask_delivery_analyst → read_file(enfant) → edit_file → step_done`. Quatre outils conformes, aucun supplémentaire/échoué/répété. Écart(c) accepté : découverte `list_files` facultative omise, puisque la consigne déléguée nomme la source. Une variante correcte plus courte est valide ; les comptes de fixture ne deviennent pas un oracle imposé à DeepSeek.

Les journaux des trois appels parent sont conservés. La lecture enfant provient du `result.trace` réellement retourné ; ce n’est pas un événement LlmCall enfant corrélé. L’alignement dérivé distingue ces provenances et les deux requêtes SSE. Ses titres génériques « real pass » désignent ici l’exécution du chemin scripté ; seuls trois appels modèle parent y sont journalisés, cinq appels scriptés ont joué au total. Jetons parent MockLlm estimés et enfant SSE déclarés ne sont pas une facture. Le coût affiché par la maquette de board n’est pas un registre de cette tentative.

## Essais conservés et diagnostics avant rejeu

| Source / essai | Résultat | Première cause et correction |
|---|---|---|
| 7c1e8c13e3 / initial | 1FAIL,0ignored,2.48s | feature token-count absente, préparation granite refusée avant navigateur ; ajouter la feature |
| 7c1e8c13e3 / token-count | 1FAIL,0ignored,3.58s | run_graph non exposé, analyste0requêtes ; outil nommé déclaré du scénario |
| 7f33c7e0de | 1FAIL,0ignored,1.36s | close(None) sans session ; session IDE de l’hôte privé |
| fcf1bebd7f | 1FAIL,0ignored,22.93s | copie pendant index repris à la réouverture ; attendre la quiescence privée avant lancer |
| c9aebd6fe2 | 1FAIL,0ignored,4.07s | déclaration non commitée hors du worktree de tâche ; commit des deux fichiers synthétiques dans le dépôt temporaire de déclarations |
| 094d72380d | 1PASS,0ignored,14.77s | résultat, outils, rôle et retour vérifiés ; 3618filtered |

Chaque tentative conserve sa première cause. Films des essais ayant atteint le navigateur, traces et inventaires taille/SHA sont archivés PC/tablette. Les essais avant création du navigateur n’ont pas de film. Un refus initial de chemin du superviseur au quatrième essai est aussi conservé séparément, sans exécution Cargo. Aucun service réel ni fichier du principal modifié.

## Contrats vérifiés avec Archi et blocage DeepSeek

B1 atterri `40349ae6e695e0ff10b091af70c97faf25060839` / PR1152. AgentTurnNode résout le modèle du rôle, borne outils/nœuds et max_steps. **B2 absent/nonqualifié confirmé par Archi** : max_depth/max_usd/timeout_s ne sont pas appliqués ici, et l’adaptateur n’ajoute pas le rattachement parent/run ni prix/ledger. Le seul usage rendu ne prouve pas l’imputation au budget. Aucun `agent_adapters.rs` modifié par banc. B3 inutile pour ce scénario sur backend courant ; les rôles B4 livrés ne sont pas revendiqués, l’analyste est une déclaration locale de fixture.

**Capture stricte non qualifiée** : RAG3WEAVER_FILMER est optionnel, ne valide pas de première image avant appel, et une erreur d’assemblage à Drop est seulement affichée. Avant TOUT appel réel, auxiliaires compris : dossier neuf durable, encodeur/écriture vérifiés, première image conservée et ready lié à la tentative ; sans ready aucun départ, perte de capture = arrêt des nouveaux appels, conservation des images et de la première cause. Aucun effacement automatique des preuves de campagne. Les films scriptés conservés ne valent pas qualification de cette garde.

Plafond existant10$/jour cumulé tous agents/tentatives : contrôle avant appel et attribution des coûts enfants/échecs à qualifier avec B2 ; UNKNOWN n’est jamais0. Ensuite seulement même tâche/oracle sur DeepSeek via Vertex, sur hôte jetable, capture avant premier appel et traces/coûts de toutes les tentatives. Aucun identifiant consulté ; gestes réservés à Lucie en attente.

## Suite : le concessionnaire

Mémo orchestration `02-12-2026/05-la-demo-d-equipe-pour-codex.md` relu sur le poste de Lucie. Après la petite tâche qualifiée : réutiliser `tests/fixtures/demo-concession` (XLSX sale, modeles.csv et attendu.json). Demande : catalogue filtrable par prix et fiches ouvrables. Une découverte devient un ticket attribué, puis vérifié avant clôture. Les pièges catalogue sont contrôlés par attendu.json ; pas de nouvelle collecte externe. Le magasin est une brique antérieure.

Queue/landed relus sur luciepc : B1 atterri ; witness-hosts-close-2 encore en file4e634b1a. ed-create-backend-files, created-backend-param et declare-schema encore en file lors du relevé : conserver ces lots, vérifier leur atterrissage avant les scénarios concernés. Ce ne sont pas des prérequis artificiels de la petite tâche courante. Qualification ciblée du témoin seulement, aucune F8 complète ni intégration de ce nouveau lot revendiquée.

## Reprendre

Worktree tablette et PC : `/home/lucied/git_workspaces/banc/02-12-2026-equipe-ide-deux-agents`. Branche poussée `banc/02-12-2026-equipe-ide-deux-agents`, source exécutée immuable `094d72380d`. Témoin : `daemon_host::hive_demo_path_tests::two_agent_ide_tests::two_agents_finish_a_delivery_summary_in_the_ide`.

Preuves PC/tablette : `~/.cache/rag3weaver-build/banc-team-ide-20261202-094d72380d`, notamment trace.json, run.log, run.sh, lib-pin.txt, verdict public et films/*.webm. Dérivés d’alignement sur tablette : actual-calls.json, journals.json, alignment.md. Target unique de session sur PC : `~/.cache/rag3weaver-build/target-banc/02-12-2026-equipe` ; réutiliser ce target. run.sh fixe les features native,code,daemon,openai-llm,navigateur,token-count ; superviseur Common sous posteCPU/32G, aucun GPU.

Premier travail restant : rendre la capture strictement bloquante et la qualifier sans modèle réel ; attendre ensuite une source B2 qualifiée et vérifier les coûts/bornes réels. Ne pas rejouer le vert ciblé sans modification ni question nouvelle. Ne pas lancer Vertex en déduisant un GO de ce rapport. Archi a reçu la preuve et les dépendances précises.

## Autorisation réelle et prévol actualisé

Lucie autorise explicitement les appels DeepSeek/Vertex autonomes porteurs : aucun nouveau GO humain nécessaire. Le [prévol06](06-prevol-de-la-premiere-passe-reelle-a-deux.md) confirme les artefacts scriptés et précise les refus techniques capture/B2/budget/modèle. Aucun appel payé lancé et aucun rejeu redondant ; poursuivre les prérequis puis partir dès qu’ils sont effectivement réunis.
