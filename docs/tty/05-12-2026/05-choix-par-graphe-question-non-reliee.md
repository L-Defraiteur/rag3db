# Choix de projet par graphe : question non reliée à la tâche

## Premier maillon manquant du 5 décembre

Source **65ac68f43aaf4662d152d539d284b24d869e861a**, branche
codex/tty-project-template-choice-05dec, directement sur pin hôte
b8618acf05135549755ecb717fc51002891193d7.
Témoin the_declared_project_graph_puts_a_real_question_before_a_human_choice :
**0/1/0**, 0,91s. Graphe de remplacement configuré et lié statiquement,
puis réellement exécuté par at_turn_start sur une demande HTTP humaine.
Aucune question dans la boîte : assertion rouge conservée, essais arrêtés.

Refus exact du runtime :
[équipier] at_turn_start : l'exécution du graphe a échoué : AskNode « project »: no one to ask (this graph runs for no task and no caller) and no default to apply past the delay ; le tour part sans rappel

**Propriétaire : Archi, raccord des services de tâche dans at_turn_start.**
La présence de task/interaction dans le JSON du tour n’est pas le prêt de
la capacité QuestionBox. AskNode trouve QUESTION_SERVICE absent et refuse
immédiatement, avant création d’un handle ou attente ListenNode.
Ce n’est ni le garde d’invocation initial déjà corrigé par Archi, ni un
rejet de sélection, ni un défaut du client TTY.

## Composition réellement exercée

Cas synthétique : petit dépôt jetable lié aux deux projets déclarés
Aurora fixture/aurora-fixture et Borealis fixture/borealis-fixture.
Gabarit utilisateur at_turn_start.mmd avec seulement DEUX nœuds existants :

    project[AskNode(question='Quel projet utiliser pour cette demande : $turn.request ?',
                    choices=[Aurora fixture, Borealis fixture], timeout_s=1)]
    choice[ListenNode(mode='all', timeout_s=2)]
    project -- run:channels --> choice

Cette notation résume le graphe ; le fichier source et le reçu conservent
la syntaxe Mermaid exacte avec ses chaînes. Résultat déclaré choice.project,
paramètre turn json! déjà existant, demande attestée interpolée par le mécanisme
de chemin pointé existant. Aucun nœud natif ajouté, script de sélection,
setter, /project, service factice ou default.

Le gabarit et projects.json déclarent les mêmes deux libellés de fixture.
Cela ne qualifie PAS une découverte dynamique arbitraire des projets dans le DAG.
Il s’agit du premier maillon de la composition, pas d’un parcours général livré.

Le témoin lit le fichier configuré, le lie au registre normal et instancie ses
ports avant la demande. Le refus AskNode émis DANS at_turn_start prouve ensuite
l’exécution du graphe effectif, pas seulement la présence du fichier.
Le chargeur privé du hook n’a pas été rendu public pour faciliter le test.

Mémoire absente et scout explicitement off. Le juge ne prête aucune
QUESTION_SERVICE, n’ajoute pas de question à la boîte et ne forge aucune réponse.
Le vrai hôte reçoit la demande par HTTP local avec titre humain, id/by natifs.
La génération est seulement scriptée pour observer la suite, jamais pour créer
la question à la place du graphe. Un appel scripté après le refus, un step_done
succeeded:false/remaining vide ; HTTP ok:true signifie demande acceptée,
pas question publiée ni travail réussi.

Le client est INCHANGÉ, aucun TTY lancé. Le témoin s’arrête avant réponse humaine
corrélée, ListenNode effectif, attribution, écriture ou reprise. Aucune de ces
arêtes ultérieures n’est qualifiée. Le vert b861 sur enveloppe et vraie question
Step reste acquis dans son propre périmètre, pas transféré à AskNode du hook.

## Diagnostic source borné

Dans turn_start.rs, le registre de services est construit pour mémoire/scout
et ne prête pas de SharedQuestionBox sous QUESTION_SERVICE.
Dans ask_node.rs, execute vérifie ce service AVANT le registre des lancements ;
sans destinataire ET sans default, le refus ci-dessus est explicite.
L’absence de default est volontaire : aucune réponse synthétique ne peut faire
passer un choix humain non reçu.

Il faut recouper avec Archi le raccord à la VRAIE boîte et aux mécanismes de
question/réponse de la tâche, puis reprendre ce même premier invariant.
Ajouter une QuestionBox dans le juge ou activer mémoire/scout serait un faux vert.
Aucune correction de turn_start.rs ni de ses diagnostics n’est engagée par TTY :
Archi y porte indépendamment son travail sur le flux de début de tour.

## Rouges de montage conservés

La consigne de Lucie autorise leur correction autonome :
- r1 : E0624, appel du chargeur privé at_turn_start_graph depuis un module frère.
  Réparé dans le test seulement par chargeur de graphe existant + observation
  runtime réelle ; aucun élargissement de visibilité. Aucun essai natif exécuté.
- r2 : paramètre turn déclaré mais inutilisé, refus de la garde de bijection
  avant la demande HTTP (0/1/0,0,47s). Relié au texte de la question par
  $turn.request ; aucun faux nœud de remplissage ou nouvelle primitive.
- r3 : 0/1/0,0,91s, véritable refus QUESTION_SERVICE ; fin des essais.

L’assertion question réelle est inchangée. Aucun réglage permissif ou défaut
d’office, réexécution des témoins d’Archi, matrice ou F9.

## Sources et preuves privées PC

Worktree : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Delta depuis b861 : module privé projects_tests/project_choice_graph.rs,
sa seule déclaration et ticket/documents. Aucun fichier client/runtime commun
modifié. Contrôles de conclusion d647 et projet PTY9f0 restent sur leurs branches.

Target hôte de CE worktree :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Provenance inchangée, codeparsers82df8c08f inchangé/propre ; aucun target effacé
ou réaffecté. Target client et Cargo.lock privé historique non touchés.
Poste cpu, mémoire32GiB, jobs8, plafond target32GiB,
bibliothèque2589c50f… épinglée. Les durées ne sont pas un benchmark exclusif.

Preuves : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-template-choice
Trois journaux/rc séparés, source pins, receipt-r3/proof.json, gabarit configuré,
boîte native, runs zstd+JSON, compteurs, diagnostic.json et refus textuel.
Manifest proof-sha256.txt SHA256 : **15d187ab1e08490207ec0b55a75e7ac75c0655967e162c77c76ba0c6a4870051** (2904 fichiers).
Validation finale validation-kzlj43wa, ROUGE/code101 ; restes[]/nettoyétrue
dans le reçu de confinement. Serveur de fixture fermé, aucun enfant laissé.

Pas de donnée pro, Sairen, fetch, modèle réel, paiement, service artificiel
de question, hausse de plafond ou déploiement.
Ticket multi-dépôts actualisé ; premier blocage transmis au propriétaire hôte.
