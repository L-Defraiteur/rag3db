# Choix visible, réponse utilisateur reçue, attribution manquante

## Verdict du 5 décembre

Source **7846b2a69a67cf21393cef9f1073246ca969a242**, branche
codex/tty-project-choice-synthetic-05dec, produit exact
e4ec99625e3250f863192fa2f38313690c894c61.
Après réparation du montage compris, premier maillon produit manquant conservé :
**0/1/0**, 6,31s ; validation-l1ala446 ROUGE/code101, nettoyage attesté
dans son verdict privé. Aucun correctif runtime ni reprise après ce constat.

Un seul vrai client TTY riche par passe, pas --plain. Racine SYNTHÉTIQUE liée
aux deux déclarations Aurora fixture/aurora-fixture et
Borealis fixture/borealis-fixture. Aucun --repo, projet de lancement fourni
par le juge, injection d’attribution, ACL nouvelle, donnée Sairen ou modèle réel.

## Ce qui est effectivement observé dans la passe finale r5

1. Le client ouvre sa racine ordinaire. Le pilote attend l’invite
   «tape ta demande», puis tape la demande neutre par le PTY.
2. Le double reçoit les deux IDs/libellés depuis le contexte hôte e4ec,
   selected=null. Il compose la proposition à partir de ces données reçues.
3. AVANT toute réponse de choix, le journal TTY contient :
   «Les projets déclarés sont : Aurora fixture ou Borealis fixture.
   Quel projet souhaites-tu utiliser ?». Les deux libellés sont aussi présents
   dans la sortie brute du terminal. Pas seulement une assertion sur les prompts.
4. Le pilote saisit «Je choisis le projet Borealis fixture.» comme texte ordinaire.
   La boîte l’enregistre by.kind=human/client=tty ; le deuxième appel scripté
   reçoit ce texte. Son accusé est présent dans le journal avant fermeture.
5. Le champ project de la tâche est toujours absent dans registre.json et
   selected_project=null en mémoire. Aucun outil dont le nom contient project
   dans les deux offres capturées ; aucun appel d’attribution exécuté.
6. Assertion rouge : attendu borealis-fixture, obtenu null. **Reprise non tentée**,
   car il n’existe pas encore de sélection explicite à relire.

Deux générations scriptées et deux LlmCall natifs ; une demande initiale puis
une instruction utilisateur ordinaire, deux fins de pas. Client fermé
normalement, code0 ; serveur local fermé et garde nettoyée. Aucun fournisseur
réel. La réussite de transport ne signifie pas réussite de l’attribution.

## Borne du diagnostic et propriétaire à coordonner

Le double est volontairement transparent : après réception du choix, il dit
qu’il ne l’a pas enregistré et ne fabrique pas une affectation. Aucun appel
d’API hôte n’est exécuté à la place de l’agent. Si un outil projet était présent,
le témoin refuserait d’attribuer l’inaction de ce double passif au produit.
Cette précondition passe : offre projet directe absente dans ce montage.

Le constat prouve la proposition livrée, la saisie ordinaire reçue, l’absence
d’attribution implicite et l’absence d’opération projet nommée dans l’offre
capturée. **Il ne prouve pas le rejet d’un appel d’attribution autorisé** :
aucun tel appel n’a été tenté. Il ne prouve pas une impossibilité absolue de
composition via tout futur graphe ou une future capacité. Un raccord effectif
devra être offert/appelé avant de qualifier l’enregistrement puis la reprise.

Recoupement source e4ec : projects.rs::set_task_project existe ; ide.rs:1475
l’appelle quand le champ project de la requête est fourni. Le témoin HTTP31b5
teste ce lancement explicite, distinct du texte ordinaire TTY.
Le client TTY ne transmet aucun champ projet déduit du texte ; aucun routeur
de sélection ni outil projet direct identifié dans ce parcours.
La simple présence de données candidates dans le prompt n’établit pas cette capacité.

Prochain raccord à définir avec Archi/C7 : porter le choix humain explicite vers
la primitive existante sans sélection automatique, droit nouveau ou parsing
arbitraire d’un texte comme ID. Pas de deuxième setter ni attribution juge.
Aucun diff partagé entrepris ici. La survie à la reprise reste NON QUALIFIÉE.

## Prévol réparé, rouges conservés

Le refus61a3 reste intact : target hôte utilisé à tort pour /tty, garde de
provenance avant compilation. La reprise autorisée crée un target TTY NEUF :
/home/lucied/.cache/rag3weaver-build/target-tty-project-choice-client-r2-05dec
Provenance /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated/extension/rag3weaver/tty.
Build client VERT en4,69s, validation-w9cr6r2p ; SHA256 binaire :
7dfb59a90a68efdabe75528a88e1878106839598b7cf5fa8b7d6436b724e78fb.
Target hôte existant conserve sa provenance crate racine, jamais réaffectée.
Ancien target TTY et Cargo.lock privé historique intacts ; aucun target effacé.

La consigne ultérieure de Lucie autorise la réparation autonome du montage :
- r2 : build client vert, puis E0283 du harnais natif sur step_done.into()
  ambigu. Aucun test/client démarré. Correction test seule0396310589 :
  String::from explicite, assertions inchangées.
- r3 : pilote nommé pty.py masquant le module standard, AttributeError avant
  client/modèle ; serveur de fixture seul démarré. Contrôle0/1/0 après délai
 30,24s, traces conservées. Recette PYTHONSAFEPATH=1 corrige cette collision,
  sans changer le runtime ou rebâtir le client.
- r4 : client et deux générations atteints, mais pilote envoyait le choix dès
  ended natif, sans attendre la proposition au rendu. Journal insuffisant pour
  juger l’ordre utilisateur ; rouge4,32s gardé comme montage confondu.
- r5 : première demande tapée, barrières invite/proposition dans le journal puis
  réponse, accusé avant fermeture. Même assertion d’attribution. Source7846,
  aucun binaire TTY rebâti. Rouge6,31s décrit plus haut, essais arrêtés.

Ces réparations ne sont pas un vert produit et ne cachent aucun premier rouge.
Ni matrice, ni F9, ni répétition de routine. Poste cpu, mémoire32GiB, jobs8,
plafond32GiB, bibliothèque native2589c50f… épinglée. Aucun moteur/index produit
modifié. L’ouverture standard de la fixture a indexé ses propres traces/historique
synthétiques ; ce n’est ni un index Sairen ni une qualification d’indexation.

## Coordination et preuves

WorktreePC : /home/lucied/git_workspaces/tty/04-12-2026-conclusion-isolated
Delta depuis e4ec : uniquement module de test privé, déclaration et documents.
Aucun changement des clients, projects.rs, teammate.rs, gabarits ou droits.
Archi porte séparément union6f29 et migration déclarative du contexte :
non importées ici, aucun vert ni effet transféré. Aucun verrou TTY sur ces zones.
Le préfixe de contexte que lit ce double est propre au pin e4ec, pas un contrat
imposé aux gabarits futurs ; adapter sa lecture lors d’une future composition.

Le contrôle de conclusion d647 est séparé. Le journal réaffiche aussi la première
proposition lors du second tour : observation conservée, aucun diagnostic de
cause ou correctif de rendu dans ce lot, ni confusion avec la sélection absente.

Preuves privéesPC : /home/lucied/.cache/rag3weaver-build/journaux-tty/2026-12-05-project-choice
Reçus r3/r4/r5 séparés, r5/proof.json, proposal-rendering.json, journal et PTY,
registre et runs natifs zstd+JSON, offres exactes, log/rc, SHA binaire et gardes.
Manifest reprise-proof-sha256.txt SHA256 : **91e9e49f9d515139c40924ff8dbd0a9592ea2143ecada4eba73041145144e0d4** (3819 fichiers).
L’ancien proof-sha256.txt de61a3 est conservé sans réécriture.
Pas de données pro/bruts métier en Git, preuve lourde tablette, fetch, OAuth,
clé personnelle, modèle réel, paiement ou déploiement.

Ticket existant multi-dépôts actualisé. Première suite utile : contrat du raccord
de sélection humaine avec Archi/C7, puis même test jusqu’à choix enregistré.
Reprise seulement après ce maillon ; aucun autre essai lancé ici.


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
