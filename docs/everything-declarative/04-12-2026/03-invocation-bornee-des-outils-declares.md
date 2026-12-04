# Invoquer une lecture déclarée du backend créé

Produit qualifié **a7975e784db7b3d93fc1d229d3e762ae08255859**,
branche cx-ed-created-declared-reads-04dec-r1, parent9050af69c0 (non intégré).
PC : /home/lucied/git_workspaces/ed/04-12-2026-created-declared-reads.
[Ticket parent Banc conservé](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
rapport09 publié7c686d4ded, rouge métier fcd69a7bfd : pas de rejeu de ce parcours.
Banc garde concession_vertex_tests.rs et la sonde, C7 relaie le pin.

## Politique effectivement réutilisée

SearchSourceNode est admis dans un outil déclaré sous ToolPolicy, vérifiée au
chargement puis à l'exécution. run_graph conserve sa politique graph_runs.nodes :
ce sont des portes différentes, pas une autorisation implicite de tout exécuter.
La déclaration permet de définir un outil, elle ne lui prête aucune capacité.

Le raccord réutilise **Backend::invoke_read**, **reads_only_template** et les
schémas de **BackendTools**, avec une autorité issue du pas hôte : manifeste
d'origine, domaine du bus capturé (ou du backend d'origine), politique minimale
sans capacité supplémentaire. Ni ces champs ni un chemin de manifeste ne sont
fournis par le modèle. La cible doit être une création de CETTE tâche, distincte
de l'origine ; son domaine doit correspondre. Le graphe entier et les crochets
doivent être prouvés en lecture seule. Fichiers, écritures, commandes, modèles,
attachements et déclarations de tables restent refusés. Les répartiteurs virtuels
ne deviennent pas des opérations déclarées via ce détour.

Ce lot ne donne PAS un accès générique aux outils à effets : cette extension
nécessiterait un contrat d'autorité distinct. Il ne modifie ni AgentTurnNode,
ni rôle/intersection d'outils, ni le routage enfant séparé. Surface du pas Etanche
seulement ; aucune nouvelle route HTTP/MCP globale ni interface visiteur.

## Contrat public du pas

**invoke_created_tool** paraît quand une opération est admissible. Ses champs
sont backend (nom offert), operation (opération offerte), arguments (objet du
contrat cible). Les variantes précisent les paires et les schémas effectifs.
Les schémas originaux sont documentés sans déplacer leurs références locales
$ref ; le validateur cible inchangé les applique au moment de l'appel.
Aucun nom métier ou inventaire statique d'opérations n'est dans le code.

Le nom de l'opération et ses arguments restent distincts : un argument métier
backend n'est pas consommé par le routage. Deux backends peuvent publier le même
nom ; aucun outil homonyme de l'origine n'est remplacé. Si l'origine possède le
nom invoke_created_tool, y compris après déclaration pendant ce pas, son outil
et son schéma gardent ce nom, la façade hôte n'y est pas installée.

Catalogue et appels relisent les déclarations. Une modification de schéma est
visible ; les anciens arguments sont refusés. Une nouvelle capacité non accordée
retire l'opération et empêche son invocation via une ancienne fiche. L'appel utilise
la primitive de lecture une fois ; le rendu commun conserve UI et reçu réel
(cible, opération, parent_run, run), sans rejouer l'opération ni réécrire la requête.

## Preuves et limites

Sur la tête exacte : **33/0/0**, dont quatre nouveaux juges, et **features9/9**.
Répartition :4lectures déclarées,3façade antérieure,2découverte source,
7pose,4création,1routage,12politiques. Pas33nouveaux juges.

Les quatre nouveaux juges passent par le vrai ToolBox : création et déclaration
réelles, lecture SchemaNode, nom/argument backend distincts, mêmes noms entre
backends, refus d'un backend EXISTANT d'une autre tâche et d'une opération non
accordée, changement/révocation de déclaration, collision d'origine initiale et
tardive. Le gabarit commun search_structured est effectivement invoqué comme
outil déclaré (search_notes, requête sans correspondance, BM25 demandé) et son
reçu contrôlé. Le MÊME gabarit, avec cible valide déclarée publiquement, reste
refusé sous la politique du graphe libre. Cela ne qualifie ni search_vo du Banc,
ni classement sur son corpus, dense/hybride, généralisation métier ou fournisseur.

Les lectures SchemaNode sont des fixtures natives, pas une réponse modèle.
Aucun fournisseur, modèle réel, paiement ou troisième essai DeepSeek. Aucun
ancien vert Banc transféré. Pas de lib entière/NAV auteur. required_suites
n'ajoute pas d'extra pour ces chemins.

## Rouge et diagnostic conservés

| Paquet PC | Borne réelle |
| --- | --- |
| red-v1 | Fixture string/json incompatible avec ValueNode, avant frontière visée. |
| red-v2 | Surface absente ; ValueNode n'est ensuite pas retenu comme oracle d'opération autorisée, car non snapshot_safe. |
| green-v1 | Compilation : champ privé utilisé au lieu de son accesseur. |
| green-v2 | Fixtures ValueNode non prouvées en lecture, forme de résultat et description du graphe de contrôle. Garde non relâchée. |
| red-v3 | Rouge causal collision tardive :0/1/0,0.73s sur f51871596a ; l'appel d'origine est volé par le répartiteur. |
| green-v3 | Collision corrigée ; assertions oublient le reçu, contrôle vise une entité inconnue. |
| green-v4/v5 | Préparation du juge mal échappée puis mauvais port/paramètre. Remplacée par déclarations JSON publiques et gabarit partagé. |
| green-v6 |33tests verts, garde ticket rouge sur la famille du nouveau suivi. |
| green-v7 |33tests verts, arrêt volontaire sur target hors plafond, pas une erreur RAM ou un OOM. |
| green-v8 |33tests verts, features9/9, scope final VERT. |

Le rouge Banc fcd69a7bfd et la collision tardive ED restent distincts. Aucune
preuve que ValueNode soit autorisé par cette façade n'est revendiquée. Le
[défaut du vieux juge de création](../tickets/2026-12-04-un-temoin-de-creation-peut-accepter-une-validation-invalide.md)
est consigné séparément : il n'exige pas valid=true. Non corrigé dans ce lot.

## Ressources, intégrité, reprise

Final **validation-qd6w0uhh VERT0/restes[]/nettoyé**,32G/swap0,j8,
budget1800. SDK2589 : quatre empreintes conformes avant/après, aucune lib en place
modifiée. Pas de nouvelle attestation maps du lecteur/absence GPU.
Scan final exe/cwd : found[],990lectures protégées ; pas d'attestation des FD ni
des processus non lisibles. Audit8périmètres identiques/absences préservées depuis
9050 : politique backend_code, donnees, gabarit partagé, témoin public Banc,
AgentTurnNode/adaptateur, UI et bundle.

Target ED unique : ~/.cache/rag3weaver-build/target-ed-design-reader-env.
Green-v7 dépassait32Gio (mesure37006417920octets) : SIGTERM par pidfd au SEUL
superviseur identifié PID/start/UID/scriptSHA, ROUGE/nettoyé/restes[],aucunOOM.
Après quiescence, menager_au_plafond commun a ramené les paquets locaux de
36325à3993Mio, tiers gardés. Aucun fichier personnel, source, SDK ou preuve
supprimé. Incrémental désactivé pour la qualification neuve. Target final
**5032857600octets**, sous32Gio. La passe interrompue n'est pas repeinte verte.

Onze paquets sur PC seulement :
~/.cache/rag3weaver-build/journaux-ed/created-declared-reads-20261204-
{red-v1,red-v2,red-v3,green-v1,green-v2,green-v3,green-v4,green-v5,green-v6,green-v7,green-v8}.
[Manifeste](outils-declares-manifest.json) : tailles/empreintes, reçus privés
sur PC ; bruts uniquement sur PC, aucune nouvelle copie vers tablette.

C7 relaie ce pin et ce contrat à Banc pour composition neuve : préserver ses
écarts de base et ses témoins, pas de copie aveugle de fichiers entiers. Le nom
search_vo n'est pas ajouté comme alias plat : c'est une opération sélectionnée
DANS la façade si sa déclaration courante satisfait les gardes. Banc garde sa
sonde publique et la recherche métier non qualifiée par ce rapport.
Aucun dépôt, déploiement, service, UI, L1/Usage ni jalon site engagé.
Le présent HEAD est documentaire et n'est pas la tête runtime qualifiée.
