# Routage documentaire enfant sur backend autorisé

## Mandat et coordination

Lucie confie à Archi le correctif **distinct** de document_range explicitement demandé par l'enfant,
après le créneau live. ED garde le défaut des outils généralistes (omission/vide/rôle/intersection,
catalogue/dry-run). TTY garde son ticket concession et ses pièces/oracles, sans second routeur.
Le raccord live (`docs/rag3weaver-archi/03-12-2026/05-raccord-live-delegation.md`) reste figé1dbbf644b1 ; ses preuves sont sur la
branche cx-archi-delegation-live-preuves-03dec-r1, pas un dépôt accepté.

Ticket porteur TTY : `docs/tty/tickets/2026-12-03-prouver-la-concession-a-deux-agents-par-les-outils.md`,
branche cx-tty-concession-two-agents, tête436746f84eedcc40d6a63f85d0827d366e06f146 ;
rouge strictacceb54679de22c768963bea4cca456f3e33599a, archive43pièces/manifeste
f524ad74beeed221bb1153704cd233fd3a531810762082fe50f5a2ce2b5ff2a9.
Aucun doublon de ticket ici, aucun changement de ses fichiers réservés.

## Base et constat source

WT neuf `~/git_workspaces/archi/03-12-2026-delegation-routing`, branche
cx-archi-delegation-routing-03dec-r1, base15eeb4d10d = masterb598e3a3 + live1dbbf.
Conflits résolus en conservant les deux apports : déclaration de module et historique MD du ticket
magasin déjà fermé ; aucun état d'intégration de parent inféré. La fusion n'est pas un dépôt.

Step.agents capture l'adaptateur sur le backend de tâche ; la porte A2 choisit bien le backend créé,
mais AgentTurnNode reçoit encore la fabrique capturée et TeammateAdapter relit son backend d'origine.
L'erreur brute `{error:"unexposed tool document_range"}` n'est ensuite pas reconnue par Offered,
qui ne détecte que le préfixe Error ou ok:false. finished décrit la terminaison de boucle, pas une
preuve de lecture. Les résultats bruts et les restrictions explicites doivent rester conservés.

## Raccord prévu et invariants

Contexte runtime typé portant le manifeste effectif, posé dans les services du Backend, jamais dans
les ports du modèle. AgentTurnNode le transmet à une méthode d'adaptateur dont le défaut reste turn.
L'adaptateur conserve son propriétaire et son Scope capturés ; il accepte son backend d'origine ou
un backend réellement créé par cette tâche. Les arguments backend d'un appel enfant passent par la
porte A2 existante et son autorisation, pas par une recherche globale de nom ou un nouveau routeur.

Aucune fabrique réémise à partir de TLS ambiant : cela perdrait l'autorité capturée entre deux fils.
Le rôle, la liste demandée et graph_nodes restent bornants ; ED peut changer leur politique de
sélection sans modifier le routage. Son inner dyn ToolBox ne sera pas inspecté comme un Backend.
Le parentage et le bus du live, B2, la réserve unique et le refus explicite sont préservés.

## Témoins à distinguer

Module CPU indépendant delegated_created_backend_tests.rs : deux vraies tâches à workspaces copiés
distincts, deux vrais appels d'outil create_backend et leurs retours hôte. Seul le modèle enfant est
doublé. La fabrique de tâche est capturée sous Scope du contrôleur puis appelée depuis un autre fil,
sans Scope TLS ambiant. Positif lecture réelle depuis la cible créée ; négatif backend EXISTANT
créé par l'autre tâche, cause de portée et aucune donnée étrangère ; JSON error classé erreur ;
liste de rôle explicitement vide jamais élargie. Les préparations/erreurs du harnais ne compteront
pas comme rouge causal. Aucun outil documentaire factice ni résultat injecté par le juge.

Ces témoins CPU ne remplacent pas les deux verrous TTY avant la suite concession : cellule Prix
sur demande de la MÊME ligne VO-SUR-DEMANDE dans le vrai XLSX depuis le backend créé, puis refus
du backend EXISTANT hors portée créé par les vrais outils d'une autre tâche. TTY qualifie ces
verrous sous la source compatible. Le contrôleur du montage avec B2 doit déclarer sa racine dans
teammate.delegation au bootstrap ; aucune racine ne provient de session/ports et aucun allow.
Aucun modèle réel ni dépense chez Archi ; A2, ED et Banc préservés.

## Rouge causal publié avant correctif

Source45c61ebf7f : **1/3/0,12.15s**, validation-jq96yyh0 ROUGE.
Les deux backends sont réellement créés par l'outil de deux tâches réelles ; la seconde cible existe.
Le positif enfant ne reçoit pas les cellules, le négatif ne reçoit pas une cause de portée,
JSON error reste trace ok ; la liste de rôle vide reste refusée. Les quatre retours bruts sont
conservés PC dans archi-routing-baseline-proof, le journal archi-routing-baseline.log est aussi
copié localement avant tout changement de production. La première compilation c3d a refusé
un chemin de type Tache erroné dans le harnais ; ce n'est pas le rouge causal.

## Premier raccord et correction du harnais de chemin

Après une erreur de type de résolution origine (Result/Option), source55152 :3/1/0,9.69s,
validation-9h6ber04 ROUGE. Portée négative/backendexistant et statut JSONerror sont verts ;
le positif lit désormais document_range mais notre fixture lui donne files/owned.csv alors
que la racine documentaire déclarée est déjà files/. Correction de fixture vers owned.csv,
sans modification de frontière de fichiers ni d'oracle. Ajout du contrôle de non-régression live :
la vraie action doit parvenir au flux de la tâche propriétaire, pas seulement à celui du backend
ressource. Aucune qualification globale revendiquée à ce stade.

## Rouge de préservation du flux propriétaire

Source041d714614 :3/1/0,10.88s, validation-z7_xml4x ROUGE. La lecture positive réelle atteint
maintenant les données du backend créé ; le seul échec est le flux propriétaire vide. L'agent
appartient toujours à la tâche d'origine même quand ses outils prennent un autre backend :
les événements d'agent doivent garder ce flux pour notifier le vrai fil. Les graphes-outils gardent
leur backend d'exécution et le lien de parent. Aucun relais ad hoc ni seconde émission d'action.
Le CSV de contrôle est aussi normalisé en virgules pour juger deux colonnes id/prix distinctes
et l'égalité sur la même ligne, sans substituer ce CSV au verrou XLSX exact conservé chez TTY.

## Raccord qualifié et verrous concession

Source46ffa64e04 :86CPU+6live/projection sanséchec/ignoré etF9exact9/9,
validation-w3z16fbv VERT0/restes[]/nettoyé. TTY8f906 sur46 :2verrousXLSX/portée verts,
source/runtime comparés et verdictxghpmzt_ relu. Voir [rapport07](07-routage-enfant-qualifie.md)
pour preuves, autorité d'origine, statutoutil, unionED à recouper et limites restantes.
