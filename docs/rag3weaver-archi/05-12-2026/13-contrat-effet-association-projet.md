# Association après choix humain : frontière de capacité — 5 décembre

## Diagnostic et portée

Base f1f8fc36c0 (source de témoin TTY9ac95c3bf65f0a0b81ddb8f113b5c59d30798c0f, parent4dae). Réservation TTY : il garde le client et son module de témoin ; aucun diff partagé chez lui. Relecture Archi sans exécution : rouge ciblé TTY réutilisé, pas de répétition. Sa passe0/1/0,1.65s a reçu la vraie question puis réponse humaine et Listen ; Rhai identifie borealis-fixture parmi deux options et rend trace.project_id/task/answer. Tâche et registre sans project. Ce rouge ne démontre ni refus de permission ni défaillance du setter : aucun effet d’association n’a été appelé.

La branche présente est documentaire ; aucune extension d’autorité ou modification runtime. Le contrat C7 autorise un effet explicitement relié à la tâche appelante, vérifié contre la réponse humaine et une option proposée. Le contrat existant ne représente pas encore cet effet. Transformer automatiquement trace.decision=project_identified en écriture violerait cette frontière : une trace Rhai arbitraire peut copier task, answer et project_id. Elle n’est pas une attestation humaine.

## Primitives réutilisables et limites concrètes

- projects.rs : resolve_project et set_task_project existent ; ce dernier applique un ID connu à la tâche trouvée via parent/nom, puis ecrire_le_registre. Il n’atteste pas lui-même une réponse humaine ni une option proposée. task_project_context fournit la racine, les candidats déclarés et le choix courant ; pas de nouvelle hiérarchie projet nécessaire.
- AskNode/BusQuestionBox : la question de la tâche est conservée avec handle et choices. Listen utilise le registre background. Registry.launcher_of permet de relier le handle à l’exécution du hook ; end_of garde le résultat mais PAS l’identité humaine du répondant. Une fin par défaut/expiration ne peut donc pas servir de geste humain.
- post_to_teammate : la réponse est reliée par reply_to à une question de la même boîte ; choices vérifie la valeur. Le registre est résolu AVANT l’append de la réponse à la boîte. Le contrôle d’effet ne peut pas supposer que la ligne humaine est déjà persistée au seul retour de Listen : course possible à traiter, pas une attente arbitraire à ajouter. Un answer de graphe n’est pas en soi une approbation ni une preuve humaine : relire by issu de l’hôte, jamais une copie donnée par Rhai.
- turn_start consomme recall/scout/errors/trace ; aucun port/service d’effet d’association. EntityRecord/LinkRecord traitent leurs entités et liens déclarés ; ils ne modifient pas le registre Tache.project. Aucun outil/setter inventé pour le test.

## Plus petite brique manquante, avant extension d’autorité

Une demande d’effet explicitement déclarée, distincte de trace et du texte de rappel, vers la capacité d’association EXISTANTE. Le graphe choisit le projet et relie l’effet à la question Ask dont il a reçu la réponse ; l’hôte impose la cible (tâche appelante), il ne la prend jamais dans un backend/task émis par Rhai. Pas de service hôte général, nouvelle ACL ou modèle universel de projet.

Le contrat minimal à arrêter pour cette liaison doit porter : type d’effet d’association, ID projet choisi, référence opaque de la question à l’origine du choix. L’hôte retrouve lui-même l’exécution et la tâche, la question réelle et ses choix, puis la réponse acceptée et persistée avec provenance humaine. Il vérifie même tâche/exécution, reply_to exact, valeur parmi les options, correspondance non ambiguë entre valeur et projet choisi selon la déclaration utilisée, absence de substitution de cible, et n’applique qu’une fois le même effet. Il réutilise alors set_task_project et fournit un reçu canonique ; aucune attribution implicite à la lecture de trace.

Deux liaisons manquent au contrat actuel : (1) déclaration/représentation de cette demande d’effet ; (2) reçu de réponse acceptée avec provenance, disponible sans course avec l’append de boîte. Il faut composer/rendre accessibles ces faits existants avant d’ajouter une autorité de mutation. Le champ trace actuel ne les remplace pas. Cette note fixe la frontière ; elle n’annonce pas une nouvelle API livrée et ne choisit pas silencieusement une convention publique.

## Prochaine preuve bornée

Conserver le rouge9ac et le graphe de choix. Ajouter explicitement l’arête d’effet sous le contrat ci-dessus, puis relecture de Tache.project et registre pour borealis-fixture. Contrôle de refus distinct : un graphe émet un effet vers l’autre tâche OU substitue aurora-fixture à la réponse Borealis ; aucune mutation des deux registres et reçu de refus explicite. Une réponse signée agent ou une fin par défaut doit également être incapable d’autoriser l’effet (risque de provenance, non preuve déjà exécutée).

Ces contrôles sont SPÉCIFIÉS, NON JOUÉS. Pas de nouveau test lancé sans raccord de contrat ; pas de nouveau rouge fabriqué par simple répétition d’un manque déjà attesté. Aucun setter appelé par le juge, /project, client TTY, fournisseur, Sairen, droits, file, intégration ou déploiement. Le choix/la formulation demeurent dans le gabarit, les garanties de provenance et de cible dans l’hôte.

## Reprendre

WT /home/lucied/git_workspaces/archi/05-12-2026-project-association-contract ; branche codex/archi-project-association-contract-05dec ; base f1f8fc36c0. Preuves rouges restent celles de TTY référencées dans son rapport06, sans déplacement ni réexécution. Aucun verrou d’édition partagé ou commande de projet active dans ce lot. TTY doit recevoir cette frontière avant de poursuivre ; l’association n’est pas qualifiée et le ticket reste ouvert.
