# Réception opaque : contrat candidat et premier témoin avant correction

Même [ticket](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
suite des [preuves1ab83f7a05](03-premiere-reception-et-matrice-des-formats.md).
Aucune nouvelle autorisation de lecture, détection, copie, import ou déploiement.
Archi réception/source ; ED conseil/catalogue, CP lecture, TTY détection. ED confirme
aucun verrou stockage/copieur et aucun outil de copie parallèle prévu.

## Besoin et transport candidat, pas modification publique

L'entrée actuelle traite des images mais refuse les documents et n'émet aucun handle
générique. Le jalon demandé est PLUS PETIT qu'un lecteur : conserver exactement une
pièce opaque et donner sa référence dans la tâche, même sans parseur. Recevoir n'est
ni décompresser, ni interpréter, ni exécuter. Ne pas corriger par une liste de MIME.

Pour le témoin HTTP natif, proposition additive à la route existante
POST /ide/teammate/mailbox : `attachments:[{name,mime,data_base64}]`, indépendante du
champ `images` inchangé. Le corps est un candidat de contrat envoyé à la VRAIE route
existante, pas un nouvel endpoint ni une couture vide. La route actuelle ignore ce
champ : le témoin doit refuser le faux succès sans référence retournée.
La réception n'a pas encore d'interface publique générique ; ce test ne prétend pas
que le sélecteur transporte déjà attachments. Son ancien parcours reste attesté par
le rouge PNG/XLSX et la matrice, sans refaire ces preuves.

Réponse candidate d'une réception réussie : la vraie ligne request/instruction porte
`attachments:[{handle,name,mime,bytes,sha256}]`. Le handle de type `attachment:…` est
opaque, attribué par l'hôte et attaché à l'occurrence dans CETTE tâche. Aucun chemin
hôte ni donnée base64 dans la ligne persistée/réponse. Nom/MIME sont des étiquettes
non fiables du client ; taille/empreinte/propriétaire/référence sont établis par
l'hôte, jamais prêtés depuis le corps. Même contenu ou même nom dans deux demandes
ne fusionnent pas les occurrences. Le handle n'est pas un bearer token d'accès.

## Stockage et droits

Réemployer le dossier durable que teammate_files déduit de la tâche (parent de
Tache.arbre), à côté d'images/plans/mailbox, pas un cache de session ni OutputKeep.
Sous-dossier dédié proposé `attachments/`, noms de stockage générés, octets intacts
et métadonnées versionnées ; ne pas utiliser name comme chemin. La mailbox relie
l'occurrence au reçu immuable de la demande. Les bases/modèles ne sont pas créés par
la réception. FileSource.read/write textuels ne doivent pas transcoder ces octets.

Toute future résolution demande le contexte autorisé de tâche/caller, vérifie
backend+tâche propriétaires AVANT accès aux octets, puis version/empreinte ; aucune
résolution d'un chemin/URL arbitraire, aucun contournement par disque ou lien hors
racine. Donner une référence à un outil ne lui accorde aucun droit supplémentaire.
Une autre tâche ne peut pas employer le handle, même avec le même nom/contenu.
Un éventuel lecteur/copieur passera cette frontière commune ; aucun nouveau routing
ni nouvelle politique d'outil n'est introduit ici. L'autorité ne vient pas d'un
champ backend propriétaire/by/handle fourni par le client.

## Bornes et demandes mixtes : explicites, encore à valider avant activation

Le premier témoin envoie UN fichier opaque minuscule. Il n'établit aucun quota de
réception validé. Proposition conservatrice de v1 : un générique par demande,
au plus la borne actuelle de l'éditeur (5Mio issue d'images.json), longueur de nom
bornée et requête/base64 bornés AVANT allocation ; aucun nombre non borné ni archive
extraite. Ces valeurs doivent être déclarées dans le contrat de réception propre,
non déduites des bornes de create_backend(files). Ne pas modifier images.json pour
inventer cette politique. Zéro octet est un contenu opaque possible ; MIME inconnu
n'est pas à lui seul un refus de réception. Nom invalide/horsracine refuse, ne donne
jamais une source arbitraire. Aucune borne proposée n'est appliquée dans cette passe.

ED n'a aucune décision validée à transmettre sur limites/durée/destinations ; aucun
HOLD précis antérieur de Lucie sur ces valeurs n'a été retrouvé. L'activation publique
reste donc à arbitrer sur ces propositions par C7/Lucie ; ce n'est pas un nouveau GO
nécessaire pour acquérir le présent rouge déjà autorisé.

Images seules : contrat public, réduction, bornes et user turn INCHANGÉS. Pour v1,
proposition mixte images+attachments : refus explicite AVANT conservation des pièces
et publication de références ; ni succès partiel silencieux ni redirection du PNG
vers un lecteur opaque. Une acceptation mixte ultérieure sera un autre témoin après
accord de sa sémantique. Les champs absents gardent le comportement existant.

## Publication, interruption et reprise

Préparer les octets et métadonnées privés sous stockage de tâche avant publication.
Une référence n'est résoluble que si une ligne de mailbox acceptée de la bonne tâche
la relie à son occurrence ET que ses octets/version sont présents. Un refus ne rend
aucun handle publiquement résoluble ; un fichier de staging sans reçu ne peut être
interprété comme une arrivée. L'ouverture de tâche/gate_level peut avoir eu lieu,
comme attesté : ne pas promettre annulation de ces effets préexistants.

append_with sérialise l'ajout mailbox mais n'est pas une transaction avec plusieurs
fichiers. L'implémentation devra donc prévoir préparation privée, publication et
récupération des interruptions : octets sans reçu restent privés/nettoyables ; reçu
avec octets absents/corrompus rend une erreur explicite, jamais un handle mensonger.
Ne pas prétendre avoir déjà livré journal/atomicité/fsync. Refus sans référence
orpheline est distinct de la collecte physique d'un staging abandonné, à borner.

La référence acceptée doit survivre à la fermeture/réouverture du backend de tâche
sans changer et ses octets rester identiques dans son stockage. Elle est disponible
pour un tour ultérieur de la même tâche. Proposition de durée : celle de la tâche,
sans TTL de sortie d'outil ; suppression/purge explicite de la tâche invalide son
origine. Pas de garantie éternelle ni résistance aux pannes d'alimentation déduite.
Conservation explicitement choisie par copie vers workspace/backend possédé et import
après redémarrage restent des preuves distinctes. Ni copie implicite ni outil public
supplémentaire, pas d'écrasement, ni transcodage par le juge dans ce jalon.

## Premier témoin exécutable et statut avant passe

Nouveau module séparé attachment_opaque_contract_tests.rs, publié avant exécution.
Hôte réel jetable loopback hors7991, tâches pré-ouvertes pour éviter d'attribuer la
création de tâche au stockage. Créneau de scheduler occupé par fixture sans agent ;
fabrique modèle retourne Err avant construction, aucune génération/scout.
La vraie route reçoit un petit binaire opaque avec NUL et octets non UTF8, MIME
application/octet-stream ; aucun parseur. Capture corps HTTP exact, réponse, mailbox
et inventaire des fichiers de tâche avant toute assertion. D'abord vérifier présence
d'une référence d'occurrence, métadonnées calculées, octets persistés ; puis seulement
fermer/réouvrir le backend et relire le reçu/référence/contenu. Une assertion manquante
arrête la passe. Copie/import, négatifs de résolution inter-tâche et demandes mixtes
restent SPÉCIFIÉS/NON JOUÉS tant que ce premier point manque. Pas de vert prêté.

PC WT `/home/lucied/git_workspaces/archi/04-12-2026-attachment-opaque-contract`, branche
`cx-archi-attachment-opaque-contract-04dec-r1`, base1ab83f7a05. Contrat candidat et test,
pas correctif. Publication/red et verdict seront ajoutés sans effacer les anciens rouges.


## Verdict réel du premier témoin — arrêt sans correction

Source exacte `291e27cd640db0d1b90528cf5ef1f6c8689ec448`, publiée avant exécution sous poste CPU32G/j8 et confineur,
arbre propre/sous-module initialisé. **0/1/0,2.84s**, rc101,
**validation-dx77asc5ROUGE/nettoyé/restes[]**. L'assertion échoue sur l'absence de la
liste de références dans la vraie réponse, pas sur compilation ni couture vide.
Aucun autre témoin natif, correctif ou rejeu après ce premier rouge ; seul le contrôle documentaire des en-têtes est rejoué avant publication.

Hôte réel `http://127.0.0.1:46395`, pas7991. Le corps candidat contient34octets opaques
avec NUL/nonUTF8, MIME application/octet-stream, SHA256
`95862343bd52c33796f16c18b970356c4445c960618e9d4378c903e4b3662f12`.
La réponse HTTP200/JSONoktrue contient une request réelle
`092aa9b813e5/opaque:0`, started=false, mais PAS attachments ni handle. Boîte=request
seulement, inventaire de tâche sans fichier de ces octets. L'autre boîte est vide.
Fabrique modèle consultée0fois : aucun Llm/generate/scout/fournisseur. Scheduler
occupé par fixture sans agent réel ; aucun reçu fabriqué par le juge.

Cause SOURCE recoupée avec cette observation : ide.rs construit extra en énumérant
les champs connus et images, sans transmettre attachments à post_to_teammate.
Cette expérience établit que le CONTRAT CANDIDAT manque dans le produit actuel ;
elle n'appelle pas cela une régression d'un champ public déjà livré. Le précédent
trajet sélecteur/images refuse les documents et reste documenté séparément. Élargir
la liste de MIME ne suffit pas à construire occurrence/référence/durée/autorité.

Le checkpoint suivant (octets/référence après close/reopen backend) est **NON ATTEINT**,
comme résolution scoped négative, requête mixte, reprise après interruption, copie
backend et import après redémarrage. La présence d'une request textuelle acceptée ne
prouve pas une pièce reçue. Aucune garantie de durabilité ni politique de limites
n'est déduite d'un champ ignoré ; propositions ci-dessus toujours non activées.

Preuves PC exclusivement :
`/home/lucied/.cache/rag3weaver-build/archi-attachment-opaque-first-proofs-v1`,
8fichiers/194461octets avant manifeste et reçu de rehash, manifesteSHA256
`571fd9bc5f542f2aa0e209f7d0bdfe87adc43e4d780b81653e794d646ed14cb9`, tous réhashs concordants. Script tête exacte, journal, JSON
corps/réponse/mailbox/inventaires et reçu du confinement conservés. Sources produit
intactes, images inchangées. Documentation sur branche
`cx-archi-attachment-opaque-proofs-04dec-r1`, WT PC suffixe `attachment-opaque-proofs`.
Ticket toujours ouvert, aucun dépôt, paiement, service, déploiement ou mouvement de file.
