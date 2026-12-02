# Première tâche IDE à deux agents — préparation et essais scriptés

Priorité de Lucie : [ticket du parcours](../tickets/2026-12-02-deux-agents-terminent-une-petite-tache-dans-l-ide.md), lié au ticket équipe/delegate d'Archi. Le témoin à un équipier reste une brique.

## Scénario minimal et oracle visible

Un petit projet synthétique contient notes/deliveries.csv : A17 prête mercredi, B04 annulée mercredi, C21 prête jeudi. Depuis l'IDE, demander la liste des commandes prêtes pour mercredi, vérifiée par l'analyste, puis un rapport reports/dispatch.md et une conclusion. Seul A17 doit apparaître dans le résultat ; les deux pièges sont exclus. L'analyste ne lit qu'avec read_file ; l'orchestrateur utilise son retour pour écrire. Le fil montre délégation, résultat et chemin du rapport ; le fichier et la source sont vérifiés.

Fixture tests/fixtures/team-dispatch ; chemin déclaré tests/agent-paths/two_agents_finish_a_delivery_summary_in_the_ide.json ; témoin src/daemon_host/two_agent_ide_tests.rs, enregistré sous hive_demo_path_tests. Découverte list_files optionnelle dans la référence ; une variante plus courte correcte est acceptée. Ne jamais confondre nombre d'appels et oracle de coopération/résultat.

## Contrats vérifiés avec Archi

B1 intégré40349ae6e695e0ff10b091af70c97faf25060839/PR1152. Rôles d'agents par dataflow/agents.json ; AgentTurnNode utilise le modèle du rôle, borne outils/nœuds et max_steps. Archi confirme B2 non écrit et non qualifié : profondeur, délai et plafond USD non appliqués ici ; pas de rattachement parent/run ni prix/ledger ajouté par cet adaptateur. B3 inutile pour ce scénario sur le backend courant, contrairement au magasin. Les cinq rôles livrés/B4 ne sont pas revendiqués : le témoin fournit la déclaration locale de son analyste, sans toucher agent_adapters.rs.

## Essais et limites actuelles

Source7c1e8c13e3cbd36ffc7c3cfdb599e1bfaceb9652 poussée, compilation du témoin réussie. Premier essai1FAIL/0ignored/3617filtered en2.48s pendant la préparation de l'index : jeu sans token-count, erreur précise granite-278m, réouverture du backend. Aucun navigateur ni agent n'a encore exécuté la tâche ; aucune coopération prouvée. ScopeROUGE101/restes[]/nettoyétrue et codeappelant1, conservés sous ~/.cache/rag3weaver-build/banc-team-ide-20261202-7c1e8c13e3 à luciepc. Rejeu prévu sur mêmeSHA, featuretoken-count et journaux privés explicites, nouveau dossier ; aucune assertion affaiblie.

## Avant toute tentative DeepSeek via Vertex

Même tâche/fixture/oracle après prérequis réels. Budget existant10$/jour cumulé sur deuxagents et toutes tentatives ; réserve/contrôle avant appel, coût attribué par tâche et enfant, échecs compris. UNKNOWN n'est pas zéro. Les modèles réels ne partent pas tant que B2/attribution ne sont pas qualifiés.

La capture est une garde de départ : dossier neuf durable hors dépôt, sortie/encodeur vérifiés et première image conservée avant le premier appel de n'importe quel agent ou auxiliaire. L'absence de ready interdit d'appeler ; une perte de capture arrête les nouveaux appels, garde la première cause et les images récupérables. Film/frames/traces/runs/usage/erreur/code final conservés pour chaque tentative, y compris les échecs. Aucune purge automatique du dossier de campagne. La seule variable RAG3WEAVER_FILMER ne prouve pas ready : le module actuel est optionnel et une erreur d'assemblage à Drop est seulement affichée. Ce raccord strict reste à qualifier avant appel réel.

Après ce premier parcours qualifié, reprendre la vraie tâche magasin déjà envisagée : export sale, 16 relevés liés, cinq bonnes réponses/pièges, avec les rôles et dépendances effectivement livrés. Les données synthétiques permettent d'avancer ; licences/données externes et opérations réservées à Lucie restent en attente.

### Deuxième essai conservé

Avec token-count, la page s'ouvre et le refus apparaît dans son vrai fil : run_graph est un outil non exposé. L'analyste reçoit zéro requête et le rapport est absent ;1FAIL/0ignored/3618filtered,3.58s, cleanup sans reste. Échec filmé et traceJSON conservés dans le dossier -token-count ; pas un succès de deuxagents. Le chemin est corrigé pour appeler l'outil déclaré du scénario ask_delivery_analyst, composé d'AgentTurnNode, sans élargir les permissions globales. La configuration locale est une fixture explicite, pas la livraison des rôles B4.

### Troisième essai : fermeture sans session refusée

Source `7f33c7e0de`, répertoire de preuves PC `~/.cache/rag3weaver-build/banc-team-ide-20261202-7f33c7e0de`. Le témoin échoue avant navigateur et appels : `close(None, manifest)` est refusé. Le contrat `check_session` impose une session enregistrée. Correction du témoin : utiliser la session IDE de son hôte privé et afficher la réponse entière en cas de refus. Aucun changement de contrôle d’accès produit.

### Quatrième essai : copie pendant indexation refusée

Sourcefcf1bebd7f :1FAIL/0ignored/3618filtered,22.93s, film conservé. Le lancement IDE refuse de copier le backend dont la réouverture a repris l’indexation. Le témoin attend maintenant la quiescence privée après rattachement et avant lancement. La suite envisagée est précisée par le mémo orchestration05 : concessionnaire/demo-concession, catalogue filtrable, fiches et découverte devenue ticket ; le magasin est une brique antérieure.

## Cinquième essai : déclaration absente du commit de départ

Sourcec9aebd6fe2 :1FAIL/0ignored/3618filtered,4.07s. La tâche démarre, ask_delivery_analyst reste unexposed, analyste0requêtes ; film, trace et vrais journaux préservés. Diagnostic : code_tree::add_files crée un dépôt Git de déclarations ; open_task_from ouvre son worktree depuis commit_de_depart. La déclaration ajoutée non commitée ne figurait pas dans cet état. Correction du témoin : commiter seulement les deux déclarations synthétiques dans ce dépôt temporaire (identité de fixture), avant toute tâche. Aucune modification du produit ni du dépôt de Lucie.
