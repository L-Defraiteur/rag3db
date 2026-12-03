# Routage enfant qualifié sur backend autorisé

## Répartition confirmée et sources

**ED** porte les outils du généraliste : omission/vide, rôle, intersection, catalogue, dry-run.
Son lot ed-delegated-code-tools-2/source d7bde1f62c03c84eb5c90afaca0e86158ce3cdac est distinct.
**Archi** porte le routage explicite sur backend autorisé, le maintien du Scope/live et le classement
réel des erreurs. **TTY** porte le ticket concession, ses pièces, son oracle et les deux verrous
XLSX/portée. Aucun deuxième routeur ni transfert du défaut explicite au généraliste.

Source Archi figée **46ffa64e04b260da9f03987d5f60973cd951e9cc**, branche
cx-archi-delegation-routing-03dec-r1. Base15eeb4d10d : masterb598e3a3 + live1dbbf,
avec les deux conflits MD/module résolus en conservant les apports et la clôture magasin.
[Diagnostic et rouges](06-routage-documentaire-enfant.md). Documentation finale sur branche distincte
cx-archi-delegation-routing-preuves-03dec-r1 ; aucune modification de la tête qualifiée.

## Comportement corrigé

Le Backend pose `AgentTurnContext { backend_manifest }` dans ses services ; AgentTurnNode le transmet
à `AgentAdapter::turn_in`, dont le défaut conserve `turn`. Ce contexte vient du runtime, jamais des
ports, de session, d'un prompt ou d'un cwd supposé. L'adaptateur conserve son backend d'ORIGINE,
son propriétaire et son Scope capturés ; seule la ressource de ses outils peut changer.

Une cible effective différente est acceptée seulement si elle figure parmi les backends réellement
créés par cette tâche. La résolution Name de la porte A2 et la résolution Manifest du contexte
partagent `resolve_created_backend`, sans recherche globale permissive. Le backend explicitement
nommé par l'enfant reprend `call_on_created_backend` et la même autorisation ; un nom existant créé
par une autre tâche est refusé avant la lecture. Un sélecteur backend vide ou non textuel ne retombe
pas silencieusement sur le backend courant. Sans sélecteur, la ressource autorisée courante reste
le défaut. Le modèle ne peut ni émettre un nouveau Scope racine ni réinitialiser ses bornes.

Le rôle, la liste demandée et graph_nodes restent bornants. Le code de sélection n'est pas modifié
par Archi : il reste à composer avec ED. Offered ne dépend pas d'un accès `inner.backend`, afin
de permettre son inner dyn ToolBox gardé. La fabrique de sous-tours conserve l'autorité d'origine
même après un saut de fil, au lieu de la recréer depuis un TLS ambiant absent.

L'agent publie ses événements natifs sur le flux de sa tâche propriétaire ; les graphes de ses
outils gardent leur backend d'exécution et leurs vrais parents. Changer de ressource ne doit pas
retarder l'action dans le fil propriétaire jusqu'au retour. Il n'y a pas de double émission ou de
message d'action inventé dans la boîte.

Le résultat brut d'erreur est conservé. Le classement reconnaît ok:false et une propriété error
JSON non vide/non nulle, ainsi que l'ancien préfixe Error ; une erreur JSON n'est plus trace ok.
`status.tools = { state: "error", errors: n }` garde les refus/erreurs explicites même lorsque
`status.state` dit finished pour la terminaison de boucle. Cette terminaison ne prouve toujours
pas le succès de la lecture ou du but. Les refus de rôle restent refused dans la trace.

## Qualification exacte Archi

Sur46ffa, sous poste CPU32G/j8, budget commun2600s et bus privé :

- **86/0/0 CPU,11.13s** : quatre nouveaux contrôles, vrais create_backend, portes A2, adaptateurs,
  Scope/B2, Agent, BackendTools et AgentTurnNode ;
- **6/0/0 live/projection,8.89s** : acteur/chemin après vrai read_file et avant retour retenu,
  refus budget0, capacité false, isolation par tâche et identité `(run,call_id)` ;
- **F9 exact9/9**, journal tête46ffa/arbre propre ; portée **validation-w3z16fbv VERT/code0/restes[]/nettoyétrue**.

Les quatre nouveaux utilisent deux vraies tâches à workspaces copiés distincts et les vrais appels
create_backend de chacune ; seul le modèle enfant est doublé. Le positif lit les champs id/prix
sur une même ligne réelle du CSV. Le négatif vise un backend EXISTANT de l'autre tâche, dont le
fichier n'est pas dans l'arbre de la première : cause not one this task created et aucune sentinelle
étrangère retournée. Le JSON d'erreur reste trace error/status.tools.error ; une liste de rôle
explicitement vide reste vide. La fabrique est capturée sous le Scope du contrôleur puis appelée
d'un autre fil sans ce Scope dans son TLS ; ses bornes ne sont pas perdues. La vraie action revient
sur le flux propriétaire avec le même run que l'usage.

Rouges conservés : baseline45c61 **1/3/0,12.15s**, puis défaut de chemin de notre harnais55152
**3/1/0,9.69s** (files/ ajouté à une racine déjà files/), puis préservation du flux propriétaire041d
**3/1/0,10.88s**. Les deux erreurs de compilation de préparation sont distinguées. Aucune erreur
n'est effacée ou présentée après coup comme un vert, aucune assertion n'est remplacée par une
simple déclaration du modèle. Bundle de la composition vérifié par node build.mjs --check.

## Verrous TTY exécutés séparément sur le vrai XLSX

Ticket porteur [concession, source8f906](https://github.com/L-Defraiteur/rag3db/blob/8f906440a8f6af099a8a4b9e65113e63e43d983d/docs/tty/tickets/2026-12-03-prouver-la-concession-a-deux-agents-par-les-outils.md).
Source TTY **8f906440a8f6af099a8a4b9e65113e63e43d983d**, branche cx-tty-concession-routing-2,
sur46ffa ; les fichiers runtime routage/live/B2 sont comparés identiques. **2/0/0,13.19s**,
validation-xghpmzt_ **VERT/code0/restes[]/nettoyétrue**, verdict relu par Archi.

Le premier juge relit le retour brut document_range du vrai XLSX copié au backend créé : même
values-row contenant VO-SUR-DEMANDE et Prix/column9 égal à la chaîne sur demande. Le second conserve
le transcript du vrai autre agent avec son create_backend, vérifie que le backend existe et que les
workspaces sont distincts, puis obtient une cause de portée explicite et aucune des deux sentinelles
étrangères. Une erreur de syntaxe, un nom inexistant ou un outil absent ne satisfont pas ce juge.
Le refus reste ok:false/status.tools.error, sans modèle qui fabriquerait le résultat.

TTY a déclaré et commité la racine contrôleur B2 au bootstrap avant la copie de tâche :
`{"max_depth":1,"max_usd":0.1,"timeout_s":120}`. Aucune racine depuis les ports. Les deux défauts
initiaux de préparation1807 sont conservés par TTY. Ancienne assertion de registre enfant persistant
ni rejouée ni qualifiée ; ces deux verrous ne sont pas un catalogue complet, une affectation,
une vérification, une correction ou une clôture. TTY poursuit ces incréments selon son mandat.

Archive TTY sur PC et tablette :
`~/.cache/rag3weaver-build/archives/tty-concession-routing-gates-20261203-8f906440a8`,
23pièces/632178octets, manifeste
f1df09a79c85d38e096463bd9018b8219cbb82c67edc027670e5ef6dc6d99763, réhash0écart annoncé par TTY.
Les témoignages XLSX ne sont pas remplacés par nos contrôles CSV, ni leur F9 déduit de celui de46ffa.

## Archives Archi et frontières préservées

Même racine PC/tablette : `~/.cache/rag3weaver-build/archi-delegation-routing-proofs-v1`.
**101pièces/2201808octets, plus manifeste**, réhash complet deux postes sans écart. Manifeste SHA256 :
346acb7400c408d13ad5293af0bf07b294a9d95361d556f1a71a037b159d4d83.
Archive finalisée avant réception des deux verts TTY ; leur archive séparée et ce rattachement
conservent cet ordre plutôt que de réécrire sa provenance pending.

Journaux :

- F9 archi-routing-46-features.log :7323ae2e1e430667318420d11fb40f51365f562df6b716ea9d8bb07c53f81cdf.
- CPU archi-routing-46-cpu.log :e6cfea4ca0e605c0e3b4b8c65d759ebb16115454ac63ff3b98e2804502f736d5.
- Live archi-routing-46-live.log :8f3cbcbe13e2a3fd9899896384967c90c5d0c9373c1f2ae5051dab147fbe4289.

Lib épinglée : rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF.
Agent.rs, B2/usage_ledger, journal/projection du live, UI/bundle, navigateur et fichiers réservés Banc
sont comparés inchangés depuis15eeb. Aucun modèle réel ni dépense chez Archi ; aucun service partagé
ni7991 modifié. Pas de lib entière ou de train global qualifié, aucun dépôt en file ni fusion revendiqués.

## Union avec ED et reprendre

Points RO acceptés par ED, à éprouver sur la future union plutôt qu'à déclarer déjà verts :

1. Garder turn_in et le contexte runtime après le décodage Option des outils d'ED.
2. Composer son inner dyn ToolBox avec nos champs host/created ; ne pas lire inner.backend.
3. in_task décrit l'autorité d'ORIGINE : le backend ressource créé n'est pas une tâche.
4. Catalogue créé autorisé EXISTANT avant selected_tools, mêmes définitions pour l'exposition et
   l'exécution ; ne pas les ajouter seulement après l'intersection.

ED reste seul porteur omission/vide/rôle/intersection/catalogue/dry-run ; Archi et TTY restent
porteurs du routage explicite et de ses preuves. Ni les verts ED, ni ceux du live1db, ni ceux de46ffa
ne qualifient cette union encore non jouée. Le parent ancre/carte/live n'est pas réputé accepté
par ces travaux : arbitrage et dépôt restent distincts, aucune opération de file par Archi.

WT propre `~/git_workspaces/archi/03-12-2026-delegation-routing` : documentation sur branche preuve
localement, code46ffa détaché à luciepc. Target privé de session archi-witness-close-02dec-target ;
aucune purge. Plus de qualification Archi active ; TTY garde ses tests et son ticket ouverts,
ED sa source autonome. La prochaine intégration se fait sur une composition explicite qualifiée,
sans deuxième routage et sans inférer enfant persistant ou capacité de clôture.
