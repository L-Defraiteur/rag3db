# Projet identifié, association à la tâche non raccordée

## Verdict du 5 décembre

Source **9ac95c3bf65f0a0b81ddb8f113b5c59d30798c0f**, branche
codex/tty-project-choice-association-05dec, directement sur pin qualifié
4dae6b6b71fd31464664796a1a8198deaf68ced8.
UNE passe ciblée : **0/1/0**, 1,65s. Premier rouge atteint après identification :
tâche project=null, attendu borealis-fixture ; même absence dans le registre relu.

**Propriétaire du maillon manquant : Archi, intégration hôte**, avec C7 pour le
contrat d’effet déclaratif. Aucun client ni runtime partagé modifié.
Arrêt avant contrôle TTY, puisque l’association préalable n’est pas acquise.

## Préfixe réellement acquis dans ce ciblé rouge

Le témoin existant de question4dae est étendu, pas remplacé par /project :
- graphe utilisateur AskNode→ListenNode, vraie question graph dans la tâche ;
- réponse HTTP humaine «Borealis fixture» à son VRAI id, by.kind=human et reply_to
  natifs, pas réponse modèle ni append de boîte par le juge ;
- Listen rend ce libellé au même tour ;
- un RhaiNode sans accès hôte compare le libellé aux deux propositions et
  produit project_id=borealis-fixture, project_name=Borealis fixture ;
- la trace contient aussi la VRAIE tâche issue de turn.task, dont backend
  correspond à la tâche appelante, pas à l’autre tâche témoin.

Les assertions de ce préfixe passent avant celle d’association. Une seule question
graph, une seule réponse humaine corrélée ; autre tâche vide, deux générations
scriptées/deux LlmCall natifs. Les identifiants sont tirés des traces privées,
pas fabriqués dans le juge.

Les deux options ID/libellé sont déclarées dans le gabarit synthétique, alignées
sur projects.json. Le script reconnaît le libellé effectivement revenu de Listen
parmi ces options et exige une correspondance unique ; aucune constante «projet
déjà choisi» fournie dans la requête. Le choix B est l’entrée humaine de fixture,
pas une affectation du juge. Le script ne lit pas le disque et ne généralise pas
la découverte dynamique de n’importe quelle déclaration projet.
Le refus des réponses inconnues existe dans le script mais n’a PAS reçu un
nouveau contrôle négatif dans cette passe.

## Association non acquise : observation n’est pas effet

Trace native conservée :
decision=project_identified, project_id=borealis-fixture,
project_name=Borealis fixture, answer=Borealis fixture, task.backend réel.
Son kind historique scout vient de la collecte de trace du hook ; scout est OFF
et cela ne prouve aucun appel à un éclaireur.

Après cette identification, host.tache(...).project vaut None ; la même tâche
dans taches/registre.json n’a pas de champ project. Le registre est donc bien
relu, mais n’y contient aucune association choisie. Les deux valeurs sont
sauvegardées AVANT l’assertion rouge :
«first missing association: graph identified the choice but the host task has
no persisted association; no setter injected» (Null contre borealis-fixture).

Aucun appel d’écriture n’a été tenté : ce n’est PAS le refus de permission
d’un setter appelé. Le graphe produit ici une observation, pas un effet implicite.
Le test rend le manque de raccord concret, sans inventer un CallTool ou une
commande d’effet qui n’existe pas dans l’offre.

RO source4dae, recoupée avec Archi :
projects.rs::set_task_project appelle resolve_project puis écrit le registre ;
ce setter hôte n’est pas un outil/service prêté au hook.
turn_start reçoit les capacités question/background et les services optionnels
mémoire/scout. Sa sortie consomme recall/scout/errors/trace, pas une association.
Une trace project_id ne constitue donc pas une commande d’écriture.
Les EntityRecord/LinkRecord de données ne sont pas, par leur seule existence,
un raccord à Tache.project. Aucun essai de contourner cette différence.

Suite à définir par le propriétaire : une arête d’effet déclarée et autorisée
vers la tâche réelle, dans son périmètre, avant de rejouer le même invariant.
Ne pas convertir aveuglément une trace en commande, ajouter un droit d’écriture
au modèle, appeler le setter depuis le juge ou utiliser /project pour qualifier
ce graphe. Aucun choix n’est injecté dans mailbox.project.

## Limites et séparation

Le retour Ask/réponse/Listen4dae reste qualifié ; ce ciblé étend sa preuve à
l’identification. Association et relecture d’une association choisie NON ACQUISES.
Reprise/réouverture choisie et parcours TTY NON TESTÉS après ce rouge.
L’API de compatibilité80615 ou son contrôle hôte ne remplace pas ce maillon.

Graphe de trois nœuds existants : AskNode, ListenNode, RhaiNode ; même délais
Ask1s/Listen2s et hook1000ms que le témoin amont. Rhai enrichit le retour d’une
trace et conserve recall=libellé pour vérifier que Listen revient au tour.
Le modèle local observe, ferme en échec et ne choisit/écrit aucun projet.
Pas de nouveau nœud natif, capacité de service, seuil de production ou client.

## Provenance et preuves privées PC

Worktree : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Delta depuis4dae : seul module de tests projects_tests/project_choice_graph.rs
étendu et ticket/documents. Aucune modification de turn_start.rs, projects.rs,
du setter ou du client. Anciens rouges65ac/9f0 et contrôlesd647 séparés.

Target hôte existant de CE worktree, provenance conservée :
/home/lucied/.cache/rag3weaver-build/target-tty-conclusion-isolated-host-r1-04dec.
Poste cpu, mémoire32GiB, jobs8, plafond target32GiB, bibliothèque2589c50f… épinglée.
Aucun target effacé/réaffecté, pas de touche au Cargo.lock privé historique.
Aucune matrice/F9 ou reprise du TTY ; durées non revendiquées comme benchmark.

Preuves : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-choice-association
receipt-r1/association-proof.json contient identification, boîte, reçu de
réponse et tâche du registre ; cycle-proof.json garde l’aller-retour réel ;
gabarit configuré, runs natifs zstd+JSON, log/rc, source et diagnostic.json.
Manifest proof-sha256.txt SHA256 : **24e4616089de5979b6a54c800fc19ac65d4309d84e2e40784c948e448397392a** (2047 fichiers).
Validation-wyj3ruqt ROUGE/code101, restes[]/nettoyétrue ; serveur local fermé.
Pas de Sairen, donnée pro, fetch, modèle réel, paiement ou service partagé.
Les seuls transports sont le HTTP de fixture local et SSH/push de travail.

Ticket multi-dépôts actualisé ; premier manque transmis à Archi. Aucun autre
essai ou diff de capacité entrepris après ce constat.
