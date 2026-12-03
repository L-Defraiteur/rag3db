# Deux agents terminent une petite tâche dans le vrai parcours IDE

- **État** : en cours — doubles et raccord Ledger/fabriques qualifiés00dc ; réel REFUSÉ : inventaire G UNKNOWN/cutoverBLOCKED et ordre§4 encore incomplet
- **Famille** : produit
- **Gravité** : planification ; prouver la délégation utile de bout en bout, résultat visible et coût attribué
- **Atteignable en service** : oui pour les briques IDE/AgentTurnNode ; parcours complet à qualifier
- **Touche rag3weaver** : oui, parcours IDE, rôles déclarés, trace des tours et capture du banc
- **Pour** : banc pour scénario/oracle/témoins ; archi pour rôles, bornes et rattachement des tours
- **Signalé par** : Lucie, priorité du 2 décembre ; parent docs/rag3weaver-archi/tickets/2026-11-16-delegate-l-equipier-delegue.md

## Premier objectif, avant le scénario concessionnaire

Depuis l'IDE : ouvrir le petit projet, saisir une demande, lancer une tâche. L'orchestrateur demande à l'analyste de lire notes/deliveries.csv et identifier les commandes prêtes pour mercredi. L'analyste ne dispose que de read_file ; il rend sa sélection sourcée. L'orchestrateur écrit reports/dispatch.md et conclut dans le fil. Deux agents distincts, pas deux appels du même agent ; identités/rôles et demande/réponse liés à la tâche visibles et archivés.

Fixture synthétique : A17,ready,Wednesday ; B04,cancelled,Wednesday ; C21,ready,Thursday. Oracle visible : seul A17, B04/C21 exclus, rapport de l'analyste utilisé, fichier résultant ouvrable dans l'IDE et conclusion rendue. Aucune base ni donnée utilisateur. Le témoin à un équipier existant est une brique, pas l'oracle de ce parcours à deux.

## Méthode et frontières

Chemin déclaré de référence, comparaison par outils/étapes ; une variante correcte plus courte est acceptée. La coopération, les données consultées, le résultat visible et les bornes restent des invariants, pas un nombre imposé d'appels. Premiers essais scriptés via les vrais hôte/routes/page IDE, sans mock de la délégation ; même fixture/demande/oracle ensuite sur DeepSeek via Vertex.

B1 est atterri40349ae6e695e0ff10b091af70c97faf25060839/PR1152. B2/bornes et rôle livré analyste/B4 sont à coordonner avec Archi ; B3 ne devient préalable que si le scénario exige un autre backend. Le scénario minimal doit lire le backend de sa tâche et ne doit pas attendre artificiellement les trois dépendances du magasin encore en file. Aucun correctif moteur/rôles en parallèle sur les fichiers d'Archi sans coordination.

## Avant toute tentative réelle : filmer ou ne pas partir

Chaque tentative réelle, échec compris : capture active et première image conservée AVANT le premier appel de l'un ou l'autre agent ; dossier neuf durable hors dépôt, test d'écriture/encodage, preuve ready liée à la tentative et lancement interdit si indisponible. Garder film/images récupérables, journaux/runs/outils/retours/erreurs/coûts, première cause et code final ; ne pas jeter l'échec ni le remplacer par le succès suivant. Aucun nettoyage automatique des preuves de ces tentatives. Plafond existant10$/jour cumulé tous agents et tentatives ; réserver avant l'appel, conserver le coût de chaque sous-tour, pas de dépense UNKNOWN transformée en0.

Le module film actuellement livré est optionnel : from_env peut ne rien capturer, start_filming ne valide pas de première image et une erreur d'assemblage à Drop est seulement affichée. Cela ne satisfait PAS à lui seul la garde de départ demandée. Utiliser/qualifier un raccord strict avant tout modèle réel ; pas de simple variable RAG3WEAVER_FILMER comme preuve de capture prête.

## Fin et suite

Preuve scriptée du parcours IDE à deux agents avec oracle visible, trace corrélée délégation/retour, arrêt/cleanup ; prérequis réels vérifiés sur les SHA réellement exécutés. Puis même tâche DeepSeek Vertex filmée dès avant appel, coût et comparaison du chemin, y compris les échecs. Ensuite le concessionnaire déjà envisagé : fixture `demo-concession` XLSX sale et oracle `attendu.json`, catalogue filtrable par prix, fiches, découverte devenue ticket attribué puis vérifié avant clôture. Le magasin reste une brique existante. Référence : orchestration/02-12-2026/05-la-demo-d-equipe-pour-codex.md relu sur le poste de Lucie. Licences/données réelles et gestes réservés à Lucie restent en attente.

## Préparation scriptée et contrats relus

Worktree/branche banc/02-12-2026-equipe-ide-deux-agents depuis origin/master93c2de439c. Fixture tests/fixtures/team-dispatch ; chemin tests/agent-paths/two_agents_finish_a_delivery_summary_in_the_ide.json ; témoin navigateur src/daemon_host/two_agent_ide_tests.rs via hive_demo_path_tests. Le parcours ouvre réellement le projet dans le navigateur, lance la demande, ouvre le fil et exige le résultat visible. Le parent scripté appelle le vrai AgentTurnNode ; l'analyste utilise un serveurSSElocal distinct et le vrai read_file. Aucun adaptateur de délégation simulé. Le rapport est construit à partir du retour reçu, pas injecté directement dans le fichier par le harnais.

Archi confirme B2 absent et nonqualifié, B1 intégré, B3 nonrequis pour le backend courant de tâche. Dans agent_adapters.rs la boucle enfant est créée avec Agent::new sans with_events/with_run_id/with_meter ; seuls max_steps et les sorties locales trace/usage sont branchés. Le rattachement et la prise en compte réelle dans registre/plafond ne se déduisent pas des seuls jetons rendus ; à prouver avec Archi avant Vertex. Aucun appel réel lancé dans cette préparation.

## Premier essai du témoin scripté

Source figée7c1e8c13e3cbd36ffc7c3cfdb599e1bfaceb9652, premier essai sous posteCPU/32G : compilation réussie,1test réellement joué/1FAIL/0ignored/3617filtered,2.48s, Cargo101 et superviseurROUGE/codeappelant1. Première cause : token-count absent du jeu rag3db-native,code,daemon,openai-llm,navigateur ; l'indexation du dépôt refuse granite-278m, provoque la réouverture puis l'attente d'index échoue avant création du navigateur et des modèles scriptés. Pas un rouge de coopération, aucun résultat deuxagents acquis. Preuves PC ~/.cache/rag3weaver-build/banc-team-ide-20261202-7c1e8c13e3 ; validation-e5ronz76 restes[]/nettoyétrue.

Rejeu justifié sur même source avec token-count en plus, sans affaiblir oracle/attente et dans un dossier de preuves neuf. RAG3WEAVER_RUNS_DIR doit désigner ce dossier privé pour conserver les journaux parents (par défaut ils sont désactivés sous tests). Aucun modèle réel n'est armé.

## Essai avec token-count : vrai parcours IDE, refus d'outil exposé

Même7c1e8c13, features avec token-count :1test joué/1FAIL/0ignored/3618filtered,3.58s. La page crée la tâche et son fil montre run_graph → unexposed tool run_graph ; deux appels de l'orchestrateur scripté, zéro requête de l'analyste, aucun fichier résultat. Le témoin reste rouge, sans inventer une coopération. TraceJSON et filmWEBM+fiche conservés sous ~/.cache/rag3weaver-build/banc-team-ide-20261202-7c1e8c13e3-token-count ; validation-fh6sb8v9 ROUGE101/restes[]/nettoyétrue. Pas de Vertex ni de coût réel.

Diagnostic(c), chemin inadéquat pour le backend code : ne pas présumer un run_graph générique. Préparation suivante : déclaration locale explicite d'un outil ask_delivery_analyst qui compose AgentTurnNode et sa politique call_models/read_files ; fermeture/réouverture du seul backend privé du témoin pour appliquer cette déclaration. Ce raccord est une configuration de scénario, pas une ouverture globale des outils ni un B4 livré. Le chemin de référence est corrigé ; l'oracle des données et la délégation restent obligatoires. Les journaux réels de la tâche sont aussi conservés par RAG3WEAVER_RUNS_DIR et exportés dans la trace, pas reconstruits depuis les appels attendus.

## Essais suivants : session puis quiescence de la copie

Source7f33c7e0de :1FAIL/0ignored/3618filtered,1.36s ; fermeture sans session refusée par check_session, avant navigateur/modèles. Corrigé dans le témoin par la session IDE enregistrée, aucun contournement produit.

Sourcefcf1bebd7f :1FAIL/0ignored/3618filtered,22.93s. Fermeture désormais acceptée ; le vrai lancement IDE refuse sa copie pendant une indexation reprise après réouverture (dette vectorielle sans service dans ce témoin). Film et journal conservés, aucun analyste exécuté ni résultat acquis. Correction de préparation : attendre l'index privé après rattachement dans l'IDE et avant lancer ; ne pas relancer en boucle le POST refusé.

Queue/landed relus sur luciepc : B1 atterri40349ae6, witness-hosts-close-2 encore en file4e634b1a ; B2 absent confirmé par Archi. ed-create-backend-files, created-backend-param et declare-schema encore en file : pas un prérequis artificiel de la petite tâche sur backend courant, ils restent nécessaires aux scénarios de données concernés.

## Cinquième essai : déclaration absente du commit de départ

Sourcec9aebd6fe2 :1FAIL/0ignored/3618filtered,4.07s. La tâche démarre, ask_delivery_analyst reste unexposed, analyste0requêtes ; film, trace et vrais journaux préservés. Diagnostic : code_tree::add_files crée un dépôt Git de déclarations ; open_task_from ouvre son worktree depuis commit_de_depart. La déclaration ajoutée non commitée ne figurait pas dans cet état. Correction du témoin : commiter seulement les deux déclarations synthétiques dans ce dépôt temporaire (identité de fixture), avant toute tâche. Aucune modification du produit ni du dépôt de Lucie.

## Preuve scriptée verte et suite bloquée

Source094d72380d :1PASS/0FAIL/0ignored/3618filtered,14.77s ; Common validation-sjhnyrcy VERT0/restes[]/nettoyétrue. Deux agents distincts : trois appels parent, deux requêtes SSE analyste, seul read_file offert. Retour fini sourcé/trace lu et utilisé pour écrire reports/dispatch.md ; A17/source/conclusion visibles, pièges exclus, CSV inchangé. Film641522octets, trace/journaux/runs/outils/retours et preuves SHA copiés strictement PC/tablette, dossier banc-team-ide-20261202-094d72380d. Rapport04 et manifeste05 donnent les chemins.

Alignement : quatre outils nécessaires conformes ; list_files optionnel omis, variante(c) plus courte correcte acceptée. L’enfant a une trace locale rendue, pas encore les événements parent/run ni une attribution de coût B2. Le témoin ciblé n’est pas une F8 complète et le lot n’est pas déclaré intégré. Archi informé du vert et du blocage réel inchangé. Premier travail restant : garde capture strictement bloquante à qualifier sans modèle réel ; source B2 bornes+coût enfant qualifiée nécessaire avant toute tentative DeepSeek. Aucun départ Vertex.

## Précision sur le jalon après le minimum

Le ticket équipe parent consigne désormais le critère d’orchestration autonome demandé par Lucie : objectif + pièces + résultat observable seulement ; tickets créés à la volée, équipiers instanciés et affectés par l’orchestrateur, retours et livrables vérifiés avant clôture, auteurs/affectations/retours/justifications tracés dans l’IDE. Candidat : catalogue `demo-concession`, filtre et fiches contrôlés sur XLSX/attendu.json. Aucun script de répartition imposé au modèle réel. Ce jalon ne remplace pas la priorité actuelle à deux agents ; film avant tout appel réel, budget et dépendances inchangés.

## Référence locale de Lucie et ordre des jalons

Page relue dans son arbre local : `/home/lucied/git_workspaces/rag3db/docs/orchestration/02-12-2026/05-la-demo-d-equipe-pour-codex.md`, notamment §4. Ordre conservé :

1. Dépôt du témoin1 magasin (un équipier, modèle scripté, chemin déclaré).
2. Petite tâche à deux agents : scriptée, puis même tâche DeepSeek via Vertex, chaque tentative réelle filmée avant le premier appel. La preuve scriptée094d72380d ne dispense pas de la passe réelle et de ses prérequis.
3. Ensuite seulement concessionnaire en équipe, depuis la fixture `demo-concession` existante.

Pour le concessionnaire, les agents **construisent eux-mêmes le backend** : schéma, ingestion et requêtes depuis les pièces et une consigne courte ; pas de backend/graphe de solution fourni à jouer. Entrée agent : XLSX sale et pièces de données associées, notamment modeles.csv ; objectif observable : catalogue filtrable par prix et fiches vérifiables. **attendu.json reste exclusivement côté juge**, hors workspace, pièces jointes, prompts et outils accessibles aux agents. Le backend de référence de la fixture reste également côté qualification. Les contrôles comparent filtre et fiches aux données et à l’oracle sans dicter une répartition au modèle réel.

Pièges déjà présents : conversion HT/TTC et hybrides essence/diesel distingués par le modèle ADEME lié. Un prix « sur demande » est seulement une hypothèse d’extension, pas une donnée existante ni une découverte à forcer. Le critère de découverte devenue ticket porte sur un constat réel, puis affectation, retour et clôture vérifiée visibles dans l’IDE.

Hôte jetable isolé avec fixtures uniquement, propre configuration/bases/registre et port libre **hors7991** et hors services existants. Budget cumulé **10USD/jour**, tous agents et tentatives compris ; conserver aussi échecs, traces et coûts. Film prêt avant tout appel réel, auxiliaires compris ; aucun départ sans capture disponible. Les garde-fous B2 et capture stricte restent à qualifier.

Contrôle queue.tsv/landed.tsv effectué sur luciepc pour cette mise à jour : B1 `b1-team-roles` atterri40349ae6e695e0ff10b091af70c97faf25060839 ; A1 `template-donnees` atterri a021b3b0a0d39674aba845ccb9e466327bb3666e ; `film-2` atterri5985fe9e577cdfab56912eeca3bb048629c84c37. Les trois autres dépendances restent en file : `ed-create-backend-files` ce9940370ef4348a37d816e4ab8a678627bbfb00 ; A2 `created-backend-param` c519284dccd221554d74df6d488d233b2d961daa ; `declare-schema` be6cc9aace54884d16a6fa60ff867ae8f23e913a. Ce relevé actualise la mention historique « B1 en file » de la page ; revérifier avant les scénarios concernés, sans modifier ni redéposer ces lots.

## Préparation Vertex : chemin des identifiants avant HOME isolé

Dernière section « Jouer avec un vrai modèle (Vertex) sur un hôte jetable » de la page05 locale relue uniquement en Markdown. Pour la future passe sur luciepc, fournir au client Vertex `GOOGLE_APPLICATION_CREDENTIALS=/home/lucied/git_workspaces/rag3db/.vault/vertex-sa.json` : chemin absolu résolu depuis le HOME initial **avant** de donner au processus de test son HOME jetable. Ne pas réévaluer `$HOME/git_workspaces/...` sous le HOME isolé. Le JSON ne doit être ni inspecté, ni copié, ni affiché ; aucun accès à son contenu lors de cette préparation documentaire.

Reprendre l’identifiant exact du modèle dans `docs/banc/01-12-2026/02-le-cout-du-filet.md`, sans le deviner. Conserver la garde qui arrête l’hôte en cas d’appel payé à un modèle inattendu, le plafond cumulé10USD/jour (le monthly_cap de l’hôte ne remplace pas ce cumul), les fixtures seules, l’oracle côté juge et le film prêt avant tout appel réel. Les prérequis B2/capture restent inchangés. Cette mise à jour documentaire ne lance aucun appel payant et ne constitue pas un GO de départ.

## Autorisation autonome acquise ; prévol réel refusé techniquement

Lucie confirme les appels DeepSeek/Vertex autonomes lorsqu’ils portent une question utile : **aucun nouveau GO humain à attendre**. Première question retenue : sur la même demande IDE, le modèle réel utilise-t-il la délégation analyste disponible, exploite-t-il son retour pour écrire le rapport correct et conclut-il visiblement ? Ni smoke payant ni séquence d’outils imposée ; accepter une variante correcte plus courte.

Rapport [06-prévol](../02-12-2026/06-prevol-de-la-premiere-passe-reelle-a-deux.md) : artefacts scriptés094d72380d réhachés7/7, résultat visible confirmé, pas de rejeu redondant. Capture préappel toujours non qualifiée ; Archi confirme à nouveau aucune source B2 qualifiée pour bornes/coût enfant→parent ; ed-daily-cap encore en file et aucun reste journalier supposé. Le Markdown de renvoi donne le libellé DeepSeek mais pas d’identifiant Vertex exact : ne pas substituer le défaut Gemini. Prévol JSON horsGit avec SHA sources ;0appel payé commencé. Le témoin reste explicitement scripté, une variable d’environnement seule ne remplace pas ses deux modèles.

Suite autorisée : qualifier la capture sans modèle réel, raccorder les modèles au même parcours avec source B2/coûts qualifiée, identifier le modèle exact et vérifier le cumul10USD/jour avant la tentative utile ; alors partir sans solliciter un nouveau feu vert. Tout montage cassé se diagnostique avant nouveau paiement ; conserver échecs, film, traces et coûts. Aucun accès au JSON d’identifiants.

## Capture indépendante qualifiée ; contrat modèle retrouvé

[Rapport07](../02-12-2026/07-capture-prete-avant-appel.md) : rouge29133c1edb puis garde466e431fc2,5PASS/0FAIL/0ignored. Première image persistée, véritable sonde encodeur bornée, reçu ready haché/synchronisé puis admission avant generate. Capture absente, stockage refusé, pas d’image, encodeur manquant/en échec/sans fichier :0invocationCallbackLlm ; reçu perdu et capture arrêtée refusent les nouveaux appels. Film final montre avant appel puis le retour réel du faux modèle. Frames/échecs/traces copiés PC/tablette avec manifestes SHA. Compatibilité film et parcours IDE à deux verte sur4a6309e890. Aucun appel payé.

Contrat retrouvé par lecture des anciens scripts tablette ~/essai-petites-mains : deepseek-ai/deepseek-v4.1-flash-maas, medium, reasoning_effort, request_extras[]. Cinq tests existants de corps de requête jouent hors réseau ; quatre cas synthétiques exercent le classificateur historique. Ancienne garde = surveillance après appel toutes2s, non admission avant paiement ; son autorisation Flash-Lite pour petits rôles ne devient pas automatiquement la nouvelle politique.

Cette preuve indépendante n’enveloppe pas encore toutes les fabriques de l’hôte Vertex : composer la même CaptureGate dans ChatModel et with_modele_nomme (enfant/auxiliaires), puis préparer avant lancement. Ne pas présenter un modèle non enveloppé comme protégé. Archi prépare B2 indépendant9eac0b3feb, annoncé non qualifié ; bornes/coûts enfants et cumul10USD/jour restent requis. Prévol06 historique refusé conservé, ses inconnues capture/identifiant actualisées ici sans effacer ses preuves. Autorisation autonome maintenue ; aucun vrai appel tant que prévol incomplet.

## Montage complet à deux avec fabriques gardées

[Rapport08](../02-12-2026/08-fabriques-gardees-dans-le-parcours-ide.md) : rouge b9ca47df84 (modèle de chat inattendu effectivement appelé1fois), puis6PASS/0FAIL/0ignored surfd06aa1219,17.28s, Common validation-eoiiahzm VERT0/restes[]/nettoyétrue. Même parcours IDE, même oracle A17 ; le parent écrit depuis le retour réel de l’analyste et conclut visiblement. Film338images/10.3s conservé et dernière image relue.

Une CaptureGate partagée compose ChatModel et with_modele_nomme. Sources complètes figées contrôlées avant connexion, nom du client contrôlé avant chaque generate. Prévol des rôles effectivement résolus (large prioritaire puis défaut parent, delivery-analyst, small, vision), aucun repli inattendu ; manifeste/roles/catalog/agents identiques en empreinte avant/après. Six générations locales (parent3, enfant2, auxiliaire1) toutes après reçu ready. Refus conservés : clients inattendus0callback, sources altérées0connexion, capture absente0parent/0HTTPenfant, mauvais rôle vers modèle pourtant autorisé0fabrique.

Preuves PC/tablette : banc-team-factories-final-20261202-fd06aa1219,355fichiers vérifiés taille/SHA ; manifeste6d0c5f4d89bff00211a691d3c19b8ea14fe51b0cfb91dd964677c260e758a298. Qualification ciblée et branche poussée, pas d’atterrissage ni F8 complète revendiqués. Aucun vrai appel, secret consulté, GPU ou service touché. B2 synthétique annoncé vert par Archi n’est pas un provider qualifié ; cumul10USD/jour encore à prouver, ed-daily-cap encore en file au relevé. Ne pas empiler Scope.reserve et la réserve ordinaire du même MeteredLlm lors du futur raccord. Aucun départ Vertex tant que prévol incomplet.

Interface B2 actualisée après notification d’Archi : rapport05 relu au commit fe73f991e8f2d2a56c574866b8beb082d7c92075, source indépendante ef64dae3dd84ca81d297cefe6424559f34871335,42/42 synthétiques ; aucun raccord adapters/MeteredLlm/IDE/provider dans ce lot. Ce progrès ne lève pas les prérequis du vrai essai. Aucun import de code B2 ici.

## Cumul quotidien indépendant — dépendance levée, preuve en cours

PR1186 ed-daily-cap atterrie75c2e02387933bd0e2051731c7c821521c57585c : ascendance origin/master et ligne landed.tsv vérifiées sur luciepc. witness-hosts-close-2 reste en file ; Archi garde le raccord B2. Aucun Vertex à cette étape.

Le lot est reposé depuis ce master sur la nouvelle branche banc/02-12-2026-cumul-quotidien, dans le même worktree de banc (cible Cargo de session réutilisée). Ancienne branche et preuves fd06 préservées, sans force ni suppression. Témoin de remise à zéro par hôte ajouté : premier lanceur dc3f6eba35 refusé à la compilation pour import inutilisé, corrigé535efc91db ; aucun rouge fonctionnel déduit de ce refus. Passe535efc91db en attente du poste lors de ce relevé.

Preuve indépendante visée : un seul registre synthétique durable, hors HOME des hôtes jetables ; compteur dérivé des lignes Ledger et tarif USD synthétique, jamais un second compteur. Deux tentatives admises dépensent4.5 puis4.5USD ; à9USD, une borne1.5USD est refusée avant le double, reste1USD ; un petit appel borné1USD épuise exactement le reste. Identités agent/session/run fixées par le contrôleur synthétique, human=false, y compris si un contexte humain est présent ; la propagation réelle parent/enfant reste le périmètre B2. Vérifier la réouverture depuis un processus distinct et la conservation des réserves/règlements, sans secret ni provider réel.

## Cumul quotidien indépendant acquis — reprise du3décembre

[Rapport du3décembre](../03-12-2026/01-cumul-quotidien-sur-registre-de-demo.md) : source5560e1f4e9,6PASS/0FAIL/0ignored,4.17s, Common validation-1o28alka VERT0/restes[]/nettoyétrue. Registre synthétique unique hors homes jetables, rouvert depuis un autre processus :0→4.5→9USD ; reste1USD, borne1.5 refusée avec0callback/0ligne nouvelle ; appel borné1USD admis, reste0 ; appel suivant refusé.14lignes/7paires et7acteurs attendus vérifiés exactement agent/session/run/PID, toutes human=false malgré contexte humain ambiant ; homes supprimés, coût conservé. Capture/identités restent devant un unique MeteredLlm, aucun Scope.reserve empilé.

Un second rouge c214 a prouvé qu’une réservation abandonnée pouvait réapparaître comme budget disponible ; garde de banc corrigée sans toucher usage_ledger/B2 : coût UNKNOWN bloque les appels. Corruption et abandon donnent0callback, preuves et registres originaux conservés. Prix artificiels et jour UTC2026-12-02 explicités ; aucune dépense/solde réel Vertex revendiqués. Régression A17 gardée sur06adaa8018,1PASS/0ignored/23.10s.

Dernière archive PC/tablette : banc-daily-demo-visible-20261203-5560e1f4e9,97fichiers vérifiés taille/SHA ; manifeste5e214a7e94352870d8eeff6b1822b5ebb8acbea04bc76973e91d5215b818a0dc. Nouvelle branche banc/02-12-2026-cumul-quotidien depuis master75c2, même worktree/target, ancienne branche/proofs préservées. Dépendance ed-daily-cap levée ; witness-hosts-close-2 et raccord B2 restent à leur porteur. Les identités de cette preuve sont celles d’un contrôleur synthétique, pas une propagation AgentTurnNode qualifiée. Aucun Vertex à cette étape.

## Raccord B2 sur parcours gardé —3décembre

FD désormais intégré554dfab1a0, retrouvé landed ; base du runtime B2 reçu130444de4b, rapport d’Archi d33aab1f3e relu. Reprise dans une nouvelle branche banc/03-12-2026-b2-parcours-garde, anciennes branches intactes. [Rapport02](../03-12-2026/02-raccord-b2-au-parcours-ide-garde.md) : rouge IDE sans politique racine constaté puis diagnostiqué dans la trace8ec693666c, enfant refusé avant HTTP. Montage2f6e6f96ac déclare les bornes et un Metered unique par client, registre synthétique distinct, gardes capture/identité conservées. Qualification effective en cours, aucun Vertex ni modification du runtime d’Archi ; filiation réelle non encore acquise.

### Rouge de provenance auxiliaire — source6694a586ca

[Rapport02, résultat](../03-12-2026/02-raccord-b2-au-parcours-ide-garde.md) : A17 fichier/UI acquis mais1FAIL/0ignored21.75s, Common validation-4y0rpx1k ROUGE.12lignes/6paires : parent3 et enfant2 ont identités contrôleur/filiation attendues ; appel scripted-auxiliary1 a agent/session/run vides (human=false, non gratuit). Blocage avant qualification globale et Vertex. Porteur du raccord runtime : Archi ; banc conserve traces/film/ledger et assertion. Attendu : provenance contrôleur explicite pour l’auxiliaire, sans injection d’un acteur inventé par le harnais ; puis vérifier toutes les identités et refus de borne sur le parcours gardé. Ne pas assimiler succès visible A17 à ce contrat comptable.

### Provenance scout corrigée, premier parcours repris vert

Correctif runtime e80c6314ee d’Archi reçu ; fusion987f436d05 qualifiée12PASS/0FAIL/0ignored28.66s/Commonvalidation-6vat69f5VERT0. Le scout porte exactement l’identité racine, parent/enfant et paires uniques intacts, A17 visible/filmé. Archive281fichiers vérifiée aux deux postes, manifeste bdb17e9899fa471185ff93330353c5a1ce11e7c9ac0e71281cad86e639ab343a ; rouge6694 intact. [Rapport02](../03-12-2026/02-raccord-b2-au-parcours-ide-garde.md) actualisé. Variante de refus enfant max_usd0 b7889c6a8a en qualification ; aucun Vertex, pas de qualification physique/durable déduite.

### Nouveau rouge de journal à conserver avant rejeu

b7889c6a8a : refus enfant seul1PASS/0ignored11.83s, validation-j5nnzpzl VERT ;0HTTP/0ligne enfant, raison delegation max_usd reçue, échec visible et aucun rapport. Mais passe groupée suivante11PASS/2FAIL/0ignored47.56s, validation-w0tix0ov ROUGE : les deux parcours échouent sur l’assertion de journal ToolCallFinished/step_done absent sous task.id, malgré UI/conclusion et facturation correctes. L’assertion de journal est conservée ; le groupe12vert précédent ne la contenait pas explicitement. Les premiers rouges333c/8ec signalaient déjà cette absence intermittente. Diagnostic banc avant rejeu : capturer toutes les partitions du journal privé pour distinguer perte d’événement, écriture/achèvement et erreur de rattachement. Ni défaut B2 ni succès de journal global déduits. Aucun changement runtime concurrent/Vertex.

### Diagnostic8aabbf64c6 : journal présent, hypothèse de nombre scout trop stricte

Passe instrumentée12PASS/1FAIL/0ignored43.51s, validation-crjlda5o ROUGE : journaux agent complets et bonne partition pour les deux parcours ; cellules catalog/publication default/default, pending[]. La piste d’un décalage de cellule n’est donc pas prouvée. Le refus enfant a2appels parent et aucun scout exécuté, alors que le harnais exige3réserves : hypothèse de fixture trop stricte, variante plus courte correcte. Correction banc : observer les générations réelles à l’intérieur de l’unique Metered, comparer nombre et slug aux réserves/règlements, vérifier l’identité du scout pour chaque appel effectivement exécuté. Aucun compteur de budget ajouté, aucun acteur/Scope fabriqué ; l’absence intermittente de journal dans la passe précédente reste ouverte et son assertion demeure.

### Blocage précis de reprise —016892e8bb

Dernière passe12PASS/1FAIL/0ignored49.64s, validation-y2i8apz_ ROUGE101/restes[]/nettoyé. A17 et les6régressions quotidiennes passent, réserves/générations réelles concordent par modèle, identités scout/parent/enfant intactes ; refus enfant0HTTP/0ligne enfant. Seul rouge : journal du refus enfant. journal_pending contient agent-1a239db84db-13 sous backendc6e704336eee,5tours dont résultat step_done ok, mais debut=null/fin=null et aucun fichier agent dans aucune partition. Les événements début/fin n’ont pas été vus, malgré ajouts chat connus ; cellules catalogue/publication relevées identiques. Cause encore à établir, pas de simple erreur de chemin ni de causalité B2 conclue. Archi sollicité pour diagnostic runtime agent/bus, banc conserve le témoin et ne change aucun de ses fichiers. Pas de rejeu identique/Vertex. Archive762fichiers vérifiée aux deux postes, manifeste de9088a8d380474ca3176fb3884e2072f1eae886178e601d9e6f7851f7e32bb0. Détails et toutes les archives dans [rapport02](../03-12-2026/02-raccord-b2-au-parcours-ide-garde.md).

Archi reprend le diagnostic runtime dans un WT distinct : piste propriété TLS de l’hôte par un fil auxiliaire, puis DropWitnessHosts.shutdown global/journal.vider à sa sortie. Cela peut expliquer ajouter(chat) encore accepté mais noter(bus) refusé ; attribution0168 non encore prouvée. Témoin CPU déterministe en préparation, banc ne touche pas le runtime et conserve le rouge sans rejeu IDE.

### Couple ownership repris vert —4cc3793906

Report des3commits d’Archi13c1/51a2/f8b seuls, sans autre master :13PASS/0FAIL/0ignored33.37s du groupe IDE/gardes/cumul, puis2PASS/0FAIL/0ignored0.25s ownership, validation-6me4lv63 VERT0/restes[]/nettoyé. Journaux durables présents pour les deux parcours ; assertions intactes. Rouge0168 conservé, attribution chronologique ancienne non réécrite. Le log révèle aussi un défaut de réponse du double auxiliaire : {} manque knows/queries/usages exigés par at_turn_start_scout.mmd ; le runtime continue sans ce scout optionnel. Correction de fixture vers une réponse conforme knows1/queries[]/usages vide pour cette tâche CSV, avant prochaine qualification ; aucun changement runtime ou fournisseur réel.

### Étape doubles gardés acquise — b56ef59dc5

[Rapport02, qualification finale](../03-12-2026/02-raccord-b2-au-parcours-ide-garde.md) :13PASS/0FAIL/0ignored34.84s, Commonvalidation-n1tgw7tvVERT0/restes[]/nettoyé. Couple B2e80c+ownershipf8b reporté4cc, réponse du double scout conforme surb56. A17 fichier/UI et refus enfant0 filmés, journaux agent durables avec début/fin/step_done, aucune erreur scout ; identités racine/scout/enfant et paires uniques concordent avec les générations réellement exécutées. Enfant0 :0HTTP/0ligne enfant, raison retournée et échec visible, aucun rapport fabriqué. Six régressions du cumul quotidien dans ce groupe. Deux témoins CPU ownership également verts sur4cc, inchangés par la correction de réponse.

Dernière archive619fichiers PC/tablette recontrôlés taille/SHA, manifeste ee3620736eb583dba778c7a3321755025530dd1df4d1b010dcb9ea51fc3466b3 ; rouges et refus antérieurs conservés. Blocage de journal levé sur ce couple ; le ticket ownership d’Archi garde ses propres critères F9/intégration, sans clôture parallèle ici. Aucun Vertex à cette étape. Ticket équipe ouvert : prévol réel/continuité/arrêt/reprise restent distincts, campagne réelle à deux avant scénario autonome concessionnaire ; pas de solde réel inventé ni de nouvelle approbation humaine ajoutée.


## Prévol réel demandé par Lucie —3décembre

[Rapport03](../03-12-2026/03-prevol-du-premier-essai-reel-a-deux.md), REFUSE/0génération Vertex/0authentification. État effectif36ed0f29cc : A1/declare-schema acquis, ED/files intégré PR1226 pendant le contrôle ; A2 tête3c8639b425 rendu04:51:18 pour conflit README.md, porteurTTY. Témoin magasin absent de master/non déposé ; sonde vertee961 seulement, porteurbanc après A2, selon ordre§4. Aucun parent modifié ni rouge rejoué.

Solde réel commun UTC03-12 UNKNOWN : deux registres réels retrouvés ont0ligne du jour mais couverture de toutes les démos non attestée ; PCdefault sansdaily_cap ni prix DeepSeek. Orchestration/C7 porte l’autorité/inventaire commun ; banc porte raccord Ledger explicite à toutes les fabriques, tarifs et refus UNKNOWN. cfg(test) of_user parPID est impropre à cette campagne. Scope d’un lancement ne prouve ni plafond absolu après relance ni coupure physique silencieuse, limites confirmées par Archi ; ne pas les qualifier par les verts d’admission.

Candidat hors ligne : but d’équipe sans liste d’outils, oracle A17 côté juge, root0.10USD/enfant0.05 inclus, DeepSeekV4.1Flash Vertex global/medium pour tous les rôles, pas de repli. HOME privé avec seule fixtureCSV et oracle extérieur, bind0 hors7991 contrôlé, aucun hôte réel démarré/client construit. Chemin ADC absolu résolu avant HOME, fichier contrôlé par métadonnées seulement ; JSON jamais lu/copié/affiché/haché.

Capture opérationnelle rafraîchie surb56 :5PASS/0FAIL/0ignored2.76s, Commonvalidation-y_h1_utoVERT0/restes[]/nettoyé,3callbacks factices admis aprèsready/0dans refus. Le film est terminé : nouveau reçu obligatoire pour la vraie tentative. Preuves116fichiers PC/tablette rehash0écart, proof-manifest-v3.json SHA d8e42c365a6346531a213192daa8da324bf6d5663d2fabb6ea73b1249384e84a ; un sous-relevé Git horsdépôt invalide est conservé/écarté avec erratum, effectif final sur SHA littéral. Aucun appel payé ; aucun nouveau GO humain demandé.

Retour TTY après signalement : A2 est bien rendu (returned.tsv tête3c863), non en file, conflit README seulement. TTY rapporte une consigne directe Lucie de le conserver intact. Banc a retiré sa demande de redépôt/rejeu au titre du prévol ; aucune dérogation ni nouvelle permission inventée. Dépendance magasin conservée comme attente de livraison, budget traité séparément. Voir complément rapport03.

## Décision C7 / Lucie : campagne prospective commune sur PC

Origine : décision C7 transmise directement par Lucie dans ce fil le3décembre. Base privée persistante `/home/lucied/.local/state/rag3weaver/demo-campaign` déjà créée à luciepc ; Ledger::new(base/usage,base/prices.json), même chemin/instance pour chaque hôte jetable et toutes les fabriques. Tous appels démo coordonnés par banc sur PC, aucune copie locale concurrente. Aucun registre historique modifié, aucun solde initial présumé. **G** porte inventaire réel des dépenses ET réserves toutes démos/UTC ; UNKNOWN tant que couverture non établie. Banc porte raccord gardé et qualification tarifs/limites sur fixture séparée puis prévol réel. Aucun appel avant tous les critères§4 ; consigne A2 préservée jusqu’à son évolution explicite.

Constat RO : base réelle existe, prices.json et usage absents ; aucune initialisation par défaut, aucun appel/authentification. Contrat d’inventaire demandé à G avant écriture réelle ; proposition banc d’une charge d’ouverture explicite traduite dans la limite prospective atomique, sans second compteur, à distinguer du choix C7 du chemin/portage.

## Inventaire réel G reçu — couverture encore UNKNOWN

Origine : mandat Lucie/C7, porté par **G**, note publiée53c27a6111bc74de4b12e7414b9cf0238668b37e sur demo-budget-inventory-20261203, `docs/optimiseur/03-12-2026/demo-budget/README.md`. Certificat `opening-inventory.json` du même dossier, source2de82cb365fc7a12b2a8cca98c0a4805229c4931, SHA256 **c6a7f4c13009c9dbad98cb7526e6cac95ac97df394b73bab34b1d9f9665d2887**.

schema_version1/day_utc2026-12-03/USD : verdict **UNKNOWN**, coverage.status=incomplete, opening_spent_usd=NULL/opening_held_usd=NULL, prospective_daily_cap_usd=NULL, cutover.status=BLOCKED. available_lower_usd=0 est une **borne d’admission**, pas un solde réel de0USD. Quatre familles réelles/sept fichiers/19 667lignes, aucun événementUTC3déc observé jusqu’aux instantanés vers04:05UTC ; cela ne prouve pas l’exhaustivité des lanceurs ni une coupure exclusive. Trois réservesNOV sans règlement sont déclarées sans les imputer automatiquement au3déc, ni les libérer. L’incertitude de couverture suffit indépendamment à maintenir UNKNOWN ; pas de blocage inventé du seul fait de ces réserves anciennes.

Preuves agrégées G : R/G-demo-budget-inventory-20261203-01,7JSON identiques PC/tablette rehash7/7 ; SHA256SUMS SHA4a6cb5a586a0dc6916d16f9da1e39b2ce08daa29278c22a667a638f56c574cf3. Aucun registre réel ni base/demo-campaign modifié par G. Banc garde seul cet append dans le ticket coordonné, sans dupliquer sa note. Qualification tarifs/limite sur fixture distincte poursuit le raccord ; aucune autorisation de modèle réel déduite.

Complément documentaire G40b87b48e71f460cffbeafd2de9a4f269d06f6a0, même branche : independent-source-supplement.json SHA4962ae470bf18fa79a7dbc3b9a9211f57e3f09f2be1d528cd23aa73a6054e8f5. La seule pièce indépendante retrouvée est un CSV de facturation ancien (32lignes, périodesaoût/servicejusqu’au1sept, EUR,mtime14sept), hors3déc et sans engagements courants ; identités/montants non exportés. Aucun API ni nouveau parcours. Certificatc6a7 inchangé, fenêtres00–04:05UTC non étendues, UNKNOWN/cutoverBLOCKED maintenus, aucune réserveNOV libérée. Il manque toujours un export local exhaustif dépenseETengagement du jour, ou un ensemble exhaustif de voies attestées et reçus, puis la coupure exclusive. Aucun 0.10USD disponible déduit.

A2 évolue après levée explicite de la consigne conservatoire rapportée par TTY : dépôt created-backend-param-4/ace502408e9fcd08cdc71e66796f7e5e3f38c11b accepté05:07:42, branchecx-created-backend-param-4, F9exact et témoins verts annoncés. Ancien3c863 inchangé. Dépôt ne vaut pas landed ; banc attend l’ascendance vérifiée avant repose du magasin, aucun lot TTY touché.


## Raccord prospectif qualifié sur fixture —00dc57172f

[Rapport04](../03-12-2026/04-registre-prospectif-et-fabriques-gardees.md) :25PASS/0FAIL/0ignored22.25s, Commonvalidation-yr43au0uVERT0/restes[]/nettoyé. Un Ledger explicite hors HOME est installé dans hôte/ChatModel/named ; clients paresseux après identité/capture/inventaire/Scope. Le connecteur existant apporte un seul Metered, pas de deuxième compteur/réserve. Douze nouveaux témoins avec les13régressions A17/gardes/cumul.

Fixture uniquement : ouvertureupper2+held1=>limite prospective7 ; tarifs0.30/0.03/1.20,100entrée dont20cached+10sortie=>0.0000366USD. Deux hôtes admis6clientsHTTP locaux/12lignes,0.0002196USD conservés ; deux hôtes refusés(inventaire/capture),6refus de rôles avec0nouveau client/HTTP/ligne. Limite atomique, NULL/cutover/provenance/hash/région/identité/Scope/corruption/orphelin exercés. Certificat G exactc6a7 consommé et refuséUNKNOWN avantclient, aucun défaut d’ouverture0 présumé. Production limitée au cheminC7/luciepc/certificat validé ; base réelle toujours sansprices/usage au relevé, non initialisée par banc.

Un rouge a établi que Backend.models.llm construit le client à l’ouverture hors fabriquehôte ; échec local de recherche d’identifiants, aucun jeton/requête. Profil retenu : backend sansLLMbrut, parentrôlelarge/named gardé ; ChatModelfallback testé surPrepared seulement. Ce profil remplace l’ancien candidat largevide ; pas de qualification de servicesLLM arbitraires ni de tâche A17 par vrai prestataire. Tous les échecs et films conservés.522preuves finales PC/tablette0écart, manifeste fda0388163a2dc265eb73ea88e886a544c30d0e05b80912bb05ba795021dc638.

Prévol réel demeureREFUSE : GUNKNOWN/NULL/coupureBLOCKED, aucun0.10USDdisponible établi ; A2-4déposé mais nonlanded au relevé, magasin§4àlivrer ensuite. Aucune authentification/générationVertex, modificationhistorique/service/GPU, copie réelle concurrente ni nouvelle permission demandée. Sourceexécutée00dc ; suite documentaire seulement, pasF9couple/dépôtBanc revendiqué.

### Prise lisible HD — décision directe de Lucie, 3 décembre

Après dépôt magasin accepté, reprise de la prise scriptée : fenêtre ET screencast 1920×1080 natifs, demande/délégation/source/retour/rapport dans la vraie UI avec temps de lecture ; vérifier des images extraites du film exporté à taille normale. Films initiaux b56 (800×600, 12.48s/6.52s) et leurs traces préservés. Aucun paiement pour régler l’image. Une étape non exposée par le produit doit être nommée, pas reconstituée.

Clarification budgétaire de Lucie : 10USD disponibles au départ du3décembre, nous seuls dépensons ; sommer nos registres des hôtes lancés et tenir le total par tentative, respecter monthly_cap et modèle attendu. Cette décision remplace le besoin d’audit global/console comme préalable ; elle ne transforme pas les coûts inconnus de nos propres tentatives en zéro. Première prise réelle déjà autorisée, plafonnée à0.10USD après preuve scriptée lisible, outils et oracle vérifiés, capture démarrée avant tout appel et hôte hors7991. Les anciennes preuves d’inventaire UNKNOWN restent historiques.

Branche de reprise `banc/03-12-2026-equipe-film-hd`, même worktree privé, même target de session ; rouge fonctionnel de dimensions lancé sur63de806644 avant correction. Gardes capture/identité/B2 et compteurs existants préservés.

PriseHD qualifiée sur8bf1d42caa : **25/0/0,154.30s**, Commonvalidation-79avh001VERT/restes[]/nettoyé. [Rapport06](../03-12-2026/06-prise-equipe-hd-native.md) : réussite1920×1080/64.44s, refus1920×1080/28.64s ; premierJPEG contrôlé AVANT agents, tous993+372JPEGHD, images extraites de l’export inspectées, source et rapport ouverts dans la vraie UI. Manifest1533fichiersSHA256 `e3498c8f45a867957a919dfeb9ef3983101f7c97dbea337b2f02ff9397549559`, PC/tablette0écart ; rouges et films initiaux conservés.

Limite précise ouverte : pendant l’attente le fil montreask_delivery_analyst et l’attenteparent, mais pas acteuranalyste distinct/read_file en direct (`streams_events:false`). Trace de lecture et retour disponibles après coup ; source affichée après retour, sans prétendre filmer la lecture interne. Porteur attenduArchi pour remontée/affichage, Banc pour preuve filmée ; signalé àArchi sans modification concurrente de sonruntime. Tableau initial spécimen (cartes/4.12€) illustratif, pas preuve budgétaire ni orchestration autonome. Aucunappelpayé ; décisionLucie10USDdépart et futurplafond0.10USD conservés, sansauditglobal requis.

### Départ du prévol après inspection HD et magasin intégré

Lucie confirme magasin source4d240bbb86 intégréda818e1fdac2f87a9e27559a9f252a562e374294/PR1232, ancêtreorigin/master88bfee518a ; contrôle indépendant landed/ascendance effectué. Clôture magasin déplacée dans docs/tickets/closed par lotdocs `banc-cloture-magasin-03dec`/d6e5337f6d, dépôt accepté. Dépendance§4 acquise.

Lucie confirme reprendre le premier essai réel déjà autorisé si prévol vert, exportsHD rendus accessibles par elle depuisdémos/. Hypothèse conservée : à partir du but et des pièces, le vrai modèle choisit la délégation et les outils puis exploite le retour pour livrerA17 ; pas de script d’actions imposé. Prévol à actualiser sur état effectif : somme de NOS registres parhôte/tentative (10USD initiaux directement déclarés parLucie, pasd’auditglobal), monthly_cap, plafondtentative0.10USD, modèle/région, outils accessibles, captureHD prête AVANT appel, portéphémère hors7991. AucunbudgetUNKNOWN historique ne remplace sa clarification.

Archi a reçu directementLucie le diagnostic discriminant analyste/read_file live ; Banc lui confirme réservationruntime/contrats/fil à coordonner, en préservant navigateur.rs/two_agent_ide_tests et fabriques/campagne du prévolBanc. Son diagnostic reste distinct du prévol réel, aucune modification concurrente ni nouvelle permission humaine inventée.

DiagnosticArchi relu source exacte271483e475, branche `cx-archi-delegation-live-diagnostic-03dec-r1`, rapport `docs/rag3weaver-archi/03-12-2026/04-analyste-et-lecture-dans-le-fil.md`. Aucun code/témoin modifié ni joué. Coupures identifiées : enfant sanswith_events, RunStarted.parentNone, projection du fil limitée au parent, Activity sans acteur ni isolation parrun. Proposition : bus existant+parent du graphe+projection du journal en cours/archivé scopedStepRef+acteurUI ; simple streams_events:true insuffisant. Témoin à écrire/jouer parArchi : barrière aprèsvrairead_file et avant retour, exigenceDOM/API/événementsparentés avantlibération, isolationtâcheB et refuscap0. Raccord nonqualifié, prévol réelBanc indépendant.

### Premier essai réel A17 — rouge du juge à diagnostiquer hors réseau

Sourcefcf3a332a3 : modèleDeepSeek attendu,6appels réglés0.00953016USD, aucune réserve ouverte, vraiedélégation etread_file enfant avec retourA17. Produit a écrit reports/dispatch.md et conclu seulA17 prêt mercredi ; B04/C21 sont cités explicitement comme exclus. TestROUGE0/1/0 78.62s caroraclecodé refuse toute mention des pièges, même dans les exclusions ; Commonvalidation-p9_jix6iROUGE maisrestes[]/nettoyétrue. Film1920×1080/37.92s ettracesconservés. Aucunrejeu payé : correctiondujuge horsréseau, sans prêter un verdict àl’étatproduit. Autredéfaut delecturedujuge : préfixe warning view{} avantpayloadJSON du retour, à conserver et traiter sans inventerd’événement.

### Résultat réel et relecture hors réseau — rapport07

[Rapport07](../03-12-2026/07-premier-essai-reel-a17.md) : DeepSeek a choisi la délégation, enfantvrairead_file/A17, parentoutilsréels etwrite du rapport puisstep_done réussi observé. Sixappels réglés **0.00953016USD**,0réserve, restejour **9.99046984USD** ; firstscope/monthly0.10respectés. Filmettracesréels conservés1920×1080/37.92s, captureprête avant les6admissions. Originaltest **ROUGE** conservé : juge rejetait même B04/C21 correctement cités comme exclus. RelectureOFFLINE distingue étatproduit et critères dujuge : réponse/cooperation/sourcevalidées ; Python8/0 etnouvelle recette locale1/0/0 sura0e089b475, sansrepaiement. La vueFile n’est pas ouverte dans le film réel initial (assertionjuge antérieure), aucune ouverture simulée ou nouveau modèle pour l’image.

Preuves principales1374fichiersSHAba902b1bab4de54f34a09931e474d7bc5f4209754ab107c6a8cd963be0425401 ; index12archives/5000fichiersSHA3a8f73349b35f7f88fe47f18d4cecaec9018904174ba739e22a3e3703941de3e, deuxpostes0écart. DéclarationLucie etnos24traceslocales remplacent auditglobal, aucunhistorique modifié. Clôturemagasin intégrée b040aa569a/ancêtre mastervérifiée.

Archi live reçu1dbbf644b13777652015a98ed331171a2dc20809/rapport5058d6182d,14NAV+72CPU+F9exact9/9 annoncés : renvoi rapport07, pas encore dans notrecouple. Concessionindépendante reste bloquée côtéTTY/Archi surdocument_range enfantnonexposé, dernier18831/sourceacceb2verts1rouge ; aucunGO réelconcession avantpreuveCOMPLÈTE avecmêmeoracleSHA27b7e53d506dbd8ed9e3df2b96206efaaaac209ce5617e3521ca12e241b9fc8c. Aucunfaux étatproduit crééparlejuge.

Comparaison horsréseau du MÊMEessai complétée dans rapport07 : search_code/read_file/list_files sont duparent ; enfantseulread_file en délégation. Recherche+delegation demandéesensemble, puis parentread_file+listingensemble. Recherche0résultat/listingseulement2dossiers : pasd’apportmétier démontré ; contrelectureparent confirme retour etfournit tableau détaillé, sanschangerA17. Doublesontdéjàrésolu avec4outils (déléguer/lireenfant/écrire/clore), sanssearch/list/relectureparent ; cela ne prouvepas uneablation réelle ni un gain de coût. Rougehistorique,5verts horsligne etlimitesfilm séparés, originaux inchangés. Nouvellepiècebanc-a17-path-comparison-20261203 manifeste98b4e2d78fc6611b730c4fea6b128744d81a68af53eb1056fb49ec211d1bb708 ; aucun modèle payé ni oracle rejoué.

### Prise HD live A17 — reprise autorisée

[Rapport08](../03-12-2026/08-prise-hd-a17-analyste-live.md) : composition171478+1dbbf sansconflit (mergee099), interface9feaArchi relue ; nouvelle branchebanc/03-12-2026-a17-live-hd. Barrière locale aprèsvrairead_file et avantretour, exigenceDOM/API acteur/run/call, pausesJPEGrepérables pourfilmHD. Refuscompilation8a469 diagnostiqué/corrigé16c ; rougecausalstreams_events:false en cours avanttrue explicite. Modèlesdoubles seulement, originaux/cout0.00953016USD du réel intacts, aucunefusion du correctifdocument_range ni vertconcession prêté.


### Prise HD live A17 terminée — aucun paiement

[Rapport08](../03-12-2026/08-prise-hd-a17-analyste-live.md) final : source355060f25f composée avec1dbbf/rapport9fea, rôleanalyste streams_events:true. Rougecausalfalse16c acquis et conservé, puis vrai acteur/read_file(notes/deliveries.csv) visibleDOM/API AVANTretour enfant retenu ; aucune conclusionparent et un seulHTTPenfant entré à cet instant. Prise finale1/0/0,120.01s, Commonvalidation-m88par62VERT/restes[]/nettoyé. Isolation3CPU+3NAV verte surd1, modules identiques ; aucunroutagedocument_range importé.

Filmfinal1920×1080/75.00s,1430JPEGHD,8imagesexportées inspectées : demande, début/milieu/fin lecture avantretour, retour, A17, source, rapportouvert. Livraisondémos/2026-12-03/07-ruche-A17-analyste-live-HD-scripté.webm et fichierslecture/temps ; pauses4.07/8.30/6.10/5.18/5.18/8.22s, repères rapport08. Captureprête avantles6générationslocales ; outils/oracle réels, doublesseulement, registre réelSHAinchangé. Coût réelantérieur0.00953016USD et verdictshistoriques/filmréel inchangés.

Cinqarchives3602fichiersdeuxpostes0écart, indexSHAfdacb398fe544a6d7ce1888a2ad3be1e4abdfa99432e8a9dd6fcbb7e5467e0ad ; final1470fichiersmanifestd26802fc03aad43dd352d997561946a2f0164bc5767fc2ea43e3d56a6685cf73. Paquetdémo11fichiersmanifest583c38eb3834277c02a27a762ca56ad1daeb094a6f91e3239ce02aee4c0705b2, R/banc-a17-live-hd-demo-20261203. Étapeimage acquise, pasdevertprêtéàconcession/orchestrationautonome ni fusionmaster annoncée.
