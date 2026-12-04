# Découvrir le contrat d'un gabarit avant de créer

Produit figé **9050af69c06864624125383f8a47d2cbd1201ee9**, branche
cx-ed-template-discovery-04dec-r1. WT PC
/home/lucied/git_workspaces/ed/04-12-2026-template-discovery.
Parent produit d5f6cf1392 (façade créée dans le même pas, non intégré).
Banc a qualifié cette frontière sur sa composition f2bb4befa2, rapport
publié a3e964f803 ; prochain manque distinct : inventaire des gabarits.
[Ticket parent existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md).

## Source commune et interface

create_backend utilise builtin_templates::root() et les dossiers
backends/*/backend.json. Son énumération est désormais factorisée dans le même
helper que la découverte, pas par une table de noms/capacités parallèle.
La primitive names_under existe pour le contenu embarqué ; elle ne remplace
pas ici la source extraite que la création consomme réellement.

L'outil **backend_templates**, annoncé par le catalogue Etanche et par l'aide
de create_backend, donne :

- sans argument : les noms disponibles à la création ;
- query : filtre textuel sur noms, manifests et README de cette source ;
- template : nom issu de cet inventaire, lecture de backend.json par défaut ;
- template + path : lecture d'un contrat relatif (README.md, graphe, schéma).

query et template sont des modes distincts ; path exige template. Les arguments
inconnus/non textuels, gabarits inconnus, chemins absolus ou parents sont refusés.
La cible canonique doit rester dans la source livrée ; fichier régulier UTF-8,
262144 octets au plus, erreur explicite plutôt qu'une coupe silencieuse.
Aucun chemin source libre fourni par le modèle, aucune configuration utilisateur
ou donnée métier lue, aucune création ou ouverture de backend par cette lecture.
Les trois entrées call/call_in/call_with utilisent la même façade. Les capacités
restent des contrats déclarés à consulter, pas une promesse que tout graphe sera
exécutable : validation et autorisation d'exécution gardent leurs propres portes.

L'aide de création ne cite plus trois noms d'exemples : elle renvoie à cette
surface publique générique. Aucun nom de gabarit documentaire n'est ajouté au
conducteur ou à une liste dans le code. Les droits/racines de la tâche et les
refus de backends étrangers sont conservés par la façade parente.

## Rouge, diagnostic, tête exacte

Témoin9589ee081ce806b63625c7f113d780249c2a2b6b : **0/1/0 en0.13s**,
surface absente du catalogue, arrêt avant création, scope validation-oz8_wy_q
ROUGE/nettoyé. Premier fix aa73528da1 : 29 tests verts mais F9 ROUGE sans-feature
(-Ddead-code sur3fonctions, consommateur runtime absent de ce jeu). Arrêt,
diagnostic, paquet intact ; aucun vert global attribué à cette tête.

Correction9050 : API sous daemon+rag3db-native, helpers également sous test,
aucun allow(dead_code) ni faux usage. Sur cette tête : **29/0/0**, soit
3façade,2découverte source,7pose,4création,1routage,12politiques outils.
Trois nouveaux juges distincts, pas29nouveaux. **Features9/9** exactes/arbre propre.
Les tests de source introduisent un gabarit éphémère après inventaire vide puis
changent son README : découverte/recherche/contrat suivent ces données sans
modifier les exemples. Ils couvrent aussi UTF-8, borne, chemin manquant, modes
incompatibles et lien hors source. Le témoin Etanche choisit uniquement un nom
réellement listé et compare le contrat à la source réelle ; pas de fournisseur.

Aucun extra requis par required_suites pour ces chemins. Pas de lib entière/NAV
auteur, ni reprise du fichier public concession_vertex_tests.rs.

## Preuves et reprise

Scope final **validation-whtbpo_z VERT0/restes[]/nettoyé**, plafond32G/swap0,
j8, budget1800. SDK2589 : quatre empreintes conformes avant/après, lib en place
inchangée. Seul target ED réemployé, garde commune réelle :
/home/lucied/.cache/rag3weaver-build/target-ed-design-reader-env.
Scan indépendant exe/cwd final : found[],1022lectures protégées ; aucune preuve
négative des FD/GPU ni des processus non lisibles. Audit de périmètre : fichier
public Banc, thread_view, TaskThread, Thread et bundle identiques/absences
préservées par rapport à d5f6cf1392. Pas de qualification de la composition UI.

Paquets PC seulement sous ~/.cache/rag3weaver-build/journaux-ed/
template-discovery-20261204-{red-v1,green-v1,green-v2}.
[Manifeste](gabarits-discovery-manifest.json) : tailles/empreintes, reçus privés
sur PC, aucune nouvelle copie vers tablette.

C7 relaie le pin à Banc ; Banc garde son parcours public/échantillon. Reprendre
sur composition neuve en préservant ses écarts de base et témoins, pas par copie
aveugle de fichiers entiers. Ses futurs verts ne sont pas présumés par ce lot.
Le présent HEAD est documentaire, distinct de la tête runtime qualifiée.
Ticket ouvert. Aucun dépôt, fournisseur, secret, troisième essai payé, mutation
file, UI, L1/Usage ni jalon site engagé.
