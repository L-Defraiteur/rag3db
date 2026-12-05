# Travailler à deux agents depuis une racine multi-dépôts

- **État** : ouvert
- **Famille** : produit
- **Gravité** : premier usage professionnel bloqué si l’agent ne retrouve pas les index de ses dépôts depuis la racine.
- **Atteignable en service** : oui, TTY lancé dans un dossier parent hors Git.
- **Touche rag3weaver** : oui, projet, routage de recherche, TTY, mémoire et boîte des agents.
- **Pour** : orchestration ; TTY pour le parcours réel, Recherche pour les cibles, mémoire et architecture pour la reprise entre agents.
- **Signalé par** : Lucie le 4 décembre après l’essai sur son projet professionnel.

## Premier résultat utile

Depuis la racine du projet sur la tablette de Lucie avec le vrai TTY et le profil ChatGPT personnel, inventorier les dépôts autorisés, retrouver ou indexer « server » sur la révision choisie, chercher dans l’index depuis cette même session et ouvrir un passage. Question métier de lecture : suivre une route réelle de la déclaration au traitement et à un test s’il existe. Rendre les références du dépôt et de la révision et les chemins/lignes vérifiables. L’absence de test doit pouvoir être signalée. Ne pas changer le checkout de Lucie. Pour chaque dépôt et à chaque demande, récupérer release auprès du remote configuré. Figer son SHA avant la décision de réutiliser ou construire, au moyen d’une vue ou d’un worktree isolé. Si la récupération échoue ou que release est absente, ne pas indexer HEAD ou une référence en cache. Aucun push dans le projet professionnel.

Le comptage de 40 enfants Git directs sur la copie PC est hors périmètre. Sur la tablette, 267 dossiers directs non symboliques possèdent une entrée .git au premier relevé. Ce nombre ne prouve ni 267 dépôts distincts, ni 267 branches release disponibles. Le checkout server affiche 30 commits de retard sur sa référence de suivi locale avant actualisation ; ce relevé ne prouve pas l’état du remote. Étendre par lots après le premier succès. Inventaire avant action, résultats par cible (déjà cherchable, à créer, en cours, échec), gestion des homonymes, possibilité de reprendre sans doubler une indexation. Mesurer coût disque et mémoire et respecter les services d’embedding et les verrous. Le lot complet n’est terminé qu’après vérification sur tout le périmètre convenu ; un index « prêt » doit rendre une recherche effectivement adressable depuis la racine.

## Identité de projet, membres et mémoire

Réutiliser le projet déclaré dans projects.json, ses dépôts/backends et l’association de tâche existante. Proposition : associer une racine canonique à un projet connu ; la session lancée là peut résoudre ou se voir proposer son handle. Un dépôt peut appartenir à plusieurs projets. En cas d’ambiguïté demander un choix, puis mémoriser le choix de session. Le chemin ne donne aucun droit. Rendre consultables les pairs réellement associés et visibles dans ce projet avec leur disponibilité. Éviter la diffusion à toute la machine et ne pas fusionner les conversations.

Oracle de coopération : deux sessions ordinaires lancées séparément à la racine retrouvent le même projet. A trouve un élément, dépose une fiche sourcée (cible, révision, chemin/lignes), découvre B et lui adresse une question. B reçoit le message, lit la source avec ses propres droits, répond à A. Une session neuve retrouve la fiche après fermeture sans recevoir l’historique du chat. Un autre projet ne reçoit ni présence, ni message, ni fiche sans partage explicite. Prouver séparément présence, livraison de message et persistance. Vérifier ce que la boucle du modèle voit effectivement.

## Conditions du premier essai

Consigne corrigée par Lucie : lancer une session TTY de test depuis sa vraie racine sur la tablette et la refermer à la fin. Utiliser les dépôts de la tablette. Garder les services de modèles distants habituels et les opérations de développement sur luciepc. Distinguer stockage effectif des index et calcul des embeddings. Utiliser le TTY natif, jamais le lanceur chat réduit à save_artifact. Prévol sans génération, outils effectifs, profil personnel seul, hôte jetable hors 7991, capture et trace privées avant modèle. Pas de secrets, de publication de code, de copies du corpus ni de bruts métier dans ce dépôt ; choisir une tâche de lecture et limiter le contexte aux pièces nécessaires. Un refus, une exigence de reconnexion ou une route non exposée est un résultat à diagnostiquer. La réussite requiert une recherche depuis la session parente sur la tablette et une preuve du SHA source. Un index préexistant sans provenance établie ne suffit pas. L’indexation de masse et la pile de mémoire ne sont pas des préalables au premier parcours.

Réutiliser le ticket de routage 2026-12-04-rechercher-un-depot-attache-depuis-le-parent.md sur la branche Recherche et le [ticket de lecture de mémoire](../../memoire/tickets/2026-11-21-l-equipier-ecrit-sa-memoire-mais-ne-la-relit-jamais.md). Pour le catalogue, voir extension/rag3weaver/src/daemon_host/projects.rs et projects_tests.rs. Les succès de branches isolées ne qualifient pas le binaire installé.

## Premier témoin natif Archi projet/présence — prépublication

Fixture luciepc, branche codex/archi-project-presence-witness-04dec, basec21cb3b5a2.
Deux vrais processus TTY ordinaires --plain sur hôte natif jetable, conversations
nommées explicitement (collision d'horloge hors de ce juge), même cwd racine
horsGit contenant2dépôts Git synthétiques. Aucun --repo ni projet injecté.
projects.json existant déclare deux projets partageant cette racine et repo-a ;
aucun champ/API nouveau. Le modèle Callback local ne simule ni sélection ni
coopération ; ses GenOptions.tools et frontières réelles sont capturées.
Une tâche de contrôle seule vérifie set_task_project, sans affecter A/B.
Premier invariant : le démarrage doit résoudre/proposer les projets déclarés,
pas laisser une association implicite silencieuse sans choix. Arrêt au premier
rouge ; pairs/adresses/livraison NON ATTEINTS si ce maillon manque.
TTY reste seul sur le vrai lancement tablette, mémoire garde ses imports ;
aucun produit partagé, UI, donnée pro, LLM réel, file ou déploiement.

## Reprise Archi après dépendance du cache — 4 décembre

Source 00f4a33fae : commentaire include! seul corrigé, assertions inchangées. Nouveau refus de compilation E0277 (ToolDef non Serialize et String + &String), déjà présents au journal E0753 conservé. Aucune session ni invariant produit atteint ; arrêt sans autre correction. Voir [rapport 18](../../rag3weaver-archi/04-12-2026/18-reprise-du-temoin-projet-presence.md).

## Reprise-3 Archi : démarrage partiel des deux sessions

Source 9862db9571, harnais seul corrigé, assertions inchangées. Exercice unique : 0/1/0, 7.57s. Premier invariant manquant : deux clients ordinaires doivent démarrer ; l’un refuse code-multi-root déjà existant, l’autre ouvre sa tâche. Preuve sauvegardée avant assertion ; choix projet/pairs/boîte/livraison NON ATTEINTS. Arrêt sans correction produit ni rejeu. Voir [rapport 19](../../rag3weaver-archi/04-12-2026/19-premier-refus-de-demarrage-des-deux-sessions.md).

## Contrôle séquentiel Archi — 4 décembre

Source bfdf2fe6e1, une passe : 0/1/0, 7.47s. Barrière sur première tâche réellement ouverte avant lancement du second client. Deux clients code0/deux tâches : démarrage franchi, contrairement au concurrent figé. Premier invariant manquant ensuite : choix des projets déclarés ; selected_project=null, projet implicite multi-root, aucun nom déclaré dans les six observations modèle. Contrôle hôte set_task_project positif sur troisième tâche seulement. Présence/boîte/livraison non atteintes ; arrêt sans produit ni rejeu. Voir [rapport 20](../../rag3weaver-archi/04-12-2026/20-controle-sequentiel-projet-presence.md).

## Diagnostic du choix avant premier tour — Archi

Lecture seule après bb8f198379 : resolve_project valide un choix fourni, project_of_task retombe sur implicite sans proposer les appartenances déclarées. Route mailbox : project validé avant demande mais affecté APRÈS post_to_teammate/start ; ordre à traiter au raccord hôte. Proposition minimale : contexte de candidats depuis déclaration/racine d’origine, sans sélection ; geste explicite validé et persisté via set_task_project AVANT premier tour. TTY n’envoie pas project sur ce pin ; propriétaire averti, aucun client modifié. Attention : une question host naïve n’est pas reconnue par open_question. Prochain témoin proposé : contexte avant generate sans mutation, puis request portant B avec registre B déjà fixé au premier callback, refus inconnu et réouverture. NON ÉCRIT/NON JOUÉ. Voir [rapport21](../../rag3weaver-archi/04-12-2026/21-choix-du-projet-avant-le-premier-tour.md). Recherche garde attachement ; TTY essai réel ; pairs/livraison restent distincts.


## 5 décembre — premier témoin TTY riche sur e4ec, refus de recette

Harnais0928d604d191280c4addbdb77447d6097b90dce4/branchecodex/tty-project-choice-synthetic-05dec,
produit exact e4ec99625e. Rapport docs/tty/05-12-2026/03-premier-temoin-choix-projet-tty.md.
UNE préparation : garde_target refuse le target hôte (provenance crate racine)
pour buildTTY (provenance attendue /tty), avant compilation/client/hôte/modèle.
Premier rouge arrêté ; aucun verdict sur choix interactif ni reprise.
Harnais publié : PTY riche unique, racine synthétique à2projets, sans --repo/projet
juge ; réponse utilisateur ordinaire, jamais set_task_project injecté. Non exécuté.
Reprise prévue : targetTTY neuf distinct, garder target hôte/ancienTTY intacts,
puis une passe ciblée si build vert. CoordinationArchi reçue ; runtime/ACL inchangés.
Conclusion d647 reste distincte ; pas de Sairen/fetch/modèle réel/déploiement.


## 5 décembre — vrai TTY : proposition visible puis choix non attribué

Source7846b2a69a67cf21393cef9f1073246ca969a242/produite4ec, branchecodex/tty-project-choice-synthetic-05dec.
Rapport docs/tty/05-12-2026/04-choix-visible-et-reponse-sans-attribution.md.
TargetTTY neuf distinct construit/épinglé ; refus61a3 conservé. Réparations de
montage autonomes selon nouvelle consigne (E0283, Python masqué, barrière rendu),
chaque rouge conservé. Dernier ciblé0/1/0,6.31s : deux choix dans journal+PTY
avant réponse ; choix Borealis saisi au clavier et reçu by human/tty ; registre
sans project/mémoire null, aucun outil projet direct offert ni appel attribution.
Client sorti0, deux générations locales, aucune reprise tentée après sélection
manquante. Ce constat ne teste pas un rejet de setter autorisé : aucune telle
opération n’est offerte/exercée. Raccord choix humain→primitive existante à
coordonner Archi/C7 avant diff commun, sans autochoix/ACL nouvelle/judge setter.
Survie à reprise NON QUALIFIÉE. Aucun runtime/client réel/modèle payé modifié.


## Recoupement client/hôte du 5 décembre, avant diff

Archi porte le raccord de sélection explicite sur base proposée df0c24cf48.
TTY n’a aucune réservation sur projects.rs, teammate.rs, ide.rs ou les gabarits.
Surface client minimale proposée : commandes.rs (commande structurée /project ID
et aide), tui.rs (envoi avec client::post_typed existant). Aucun nouveau client
HTTP, parser libre de «je choisis», choix automatique ou API d’attribution du juge.
Cette surface n’est pas encore modifiée.

Le parcours structuré est DISTINCT du texte ordinaire9f0a : conserver son rouge,
créer le ciblé explicite à côté, puis vérifier persistance et reprise si sélection
acquise. La migration déclarative df0c garde la proposition dans les gabarits ;
le préfixe Rust utilisé par l’ancien double n’est pas un contrat à préserver.

Point de cohérence source : endpoint mailbox pose aujourd’hui le projet APRÈS
post_to_teammate, qui peut démarrer une génération. Contrat hôte à figer avant
raccord client : valider titre utilisateur/ID puis persister AVANT génération,
retour explicite succès/refus et absence de mutation au refus. Le client ne
s’auto-attribue pas un projet sur une simple réponse textuelle ou un HTTP200.
Authenticité by, refus sans titre/ID inconnu et ordre persistance/génération
restent des contrôles ciblés du porteur hôte, pas des ACL ajoutées par TTY.
La commande minimale vise d’abord la conversation déjà ouverte du témoin.

Aucun nouvel essai/build ou diff runtime/client dans ce recoupement.


### Accord de surface avec Archi

La proposition hôte reçue après recoupement évite le réveil induit par mailbox :
POST /ide/teammate/project {backend,task,project}, tâche déjà ouverte,
titre humain vérifié par l’hôte, setter existant, reçu
{ok,result:{project,project_name}}, aucun appel modèle/réveil.
TTY peut réutiliser post_typed pour /project ID ; pas de parser de prose,
d’outil modèle ou de nouvelle ACL. Reprise ordinaire séparée après reçu validé.

Surface compatible retenue pour la coordination. Archi garde route et contrôles
human/agent/ID inconnu/persistance/prochain tour ; TTY garde commandes.rs/tui.rs
et son témoin PTY, sans édition concurrente des zones hôte. Aucun diff client
engagé ici ; le raccord devra être composé sur le pin hôte qualifié.
Le rouge de phrase libre9f0a reste une limite distincte, non réétiquetée en vert.
