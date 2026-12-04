# Occurrence autorisée d'une pièce à la réception — premier contrat

[Ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
[contrat ED dca5a00a0d](../../everything-declarative/04-12-2026/05-formats-joints-et-refus-de-lecture-texte.md).
Lecture sur cette source exacte, pas une fonctionnalité livrée. PC exclusivement.
Archi porte réception/source/occurrence ; TTY documents/détection ; CP lecture ; ED
indice et action issue du catalogue final. Aucun diff runtime ni interface publique
modifiée. Aucun verrou actif Archi/ED annoncé lors du recoupement.

## Chemin réel, y compris le sélecteur

- `ui/ide/src/components/hive/Composer.tsx:94–113` : `take(File[])` accepte un
  non-image sous la borne de taille, conserve son nom/type/bytes et un object URL.
  Le sélecteur `input type=file multiple` ligne227 n'a pas d'attribut accept ; paste
  et drop rejoignent take lignes155–156. Ce n'est donc PAS une absence de sélecteur.
- `ui/ide/src/views/TaskThread.tsx:23` : forHost lit ces octets via l'object URL et
  sérialise name/mime/data_base64. send ligne169 place TOUTES ces pièces sous
  `images` dans POST `/ide/teammate/mailbox`, avec backend/task/request ou instruction.
- `src/ide.rs:1450–1472` : la route transmet images à post_to_teammate, avec by
  calculé par l'hôte (pas celui du corps). `teammate.rs:2710` valide la demande et
  ouvre éventuellement la tâche, puis lignes2895–2920 traite images uniquement
  pour request/instruction. `request_images::save:135–171` décode et applique les
  types images déclarés AVANT ses écritures ; MIME XLSX est refusé ligne151.
- Les images acceptées ont leurs chemins dans la ligne de mailbox, leurs octets
  restent dans le stockage de la tâche ; Step.with_images ligne3422 reçoit les
  images des nouvelles de ce pas. Ce contrat inclut réduction et lecture visuelle.

Conclusion SOURCE, sans nouveau test produit : UI accepte une pièce XLSX, mais la
transporte comme image et l'hôte refuse son MIME. Aucun reçu générique de fichier
joint autorisé n'est attesté. files/create_backend copie des sources déjà accessibles
vers un backend créé : ni réception d'une demande ni preuve d'arrivée. Il ne doit pas
servir à déclencher cet indice. Une demande refusée peut déjà avoir ouvert sa tâche :
ne pas inventer une transaction globale ou promettre zéro effet d'ouverture.

## Contrat interne nécessaire, sans schéma HTTP fixé

Le contenu, son occurrence et son autorité sont distincts. La réception autorisée
produirait une occurrence liée à la demande réellement acceptée, pas un chemin lu
par opportunisme dans le texte. Les noms ci-dessous désignent des notions ; ils ne
créent ni champs publics ni API Rust à cette étape.

- **Occurrence** : identité opaque attribuée par l'hôte, rattachement explicite au
  backend/tâche et au reçu request/instruction, rang dans la réception. Même nom ou
  mêmes octets ne fusionnent pas deux occurrences. Un rejeu HTTP ne sera pas déclaré
  idempotent sans mécanisme existant vérifié ; cette garantie reste à décider.
- **Source autorisée** : référence résolue par l'hôte vers le stockage de la tâche
  propriétaire, accès borné en octets, révocable/refusé pour une autre tâche. Pas de
  chemin absolu arbitraire, URL distante, chemin client ou object URL accepté comme
  autorité serveur. Réutiliser les primitives de confinement/source disponibles ;
  pas d'accès disque de secours derrière une source abstraite.
- **Version** : taille et empreinte des octets reçus calculées côté hôte, ou échec
  explicite si la source ne peut établir sa version. Le nom/MIME du client sont
  déclaratifs et non un format vérifié. Toute transformation produit une autre
  version identifiée ; ne pas annoncer les octets d'origine sous un hash différent.
- **Provenance** : reçu d'origine et identité by fournie par l'hôte ; jamais prendre
  un acteur, format vérifié, backend propriétaire ou empreinte dans le JSON client
  pour une preuve. La portée vient du contexte autorisé de réception.
- **Disponibilité** : ne publier l'occurrence comme lisible qu'après conservation
  effective de ses octets. Une erreur laisse un refus, pas un reçu d'arrivée réussi.
  Récupération des écritures interrompues à spécifier avant implémentation ; ne pas
  déduire une atomicité fichier+mailbox de l'existant.

L'accès à cette source par le détecteur ne crée AUCUN droit read_file, graphe ou
backend, et n'élargit aucune racine d'outil. La mailbox peut référencer l'occurrence,
jamais conserver les octets ZIP. Pour la détection et l'indice, transmettre une
référence autorisée et sa version, pas injecter le contenu dans l'invite. TTY reste
seul propriétaire de la vérification de format. Inconnu reste inconnu.

## Compatibilité images et capacités du tour

Conserver le chemin images existant, ses limites déclarées, MIME/réduction et les
images du user turn. Un futur raccord générique ne rebaptise pas simplement images
et ne fait pas entrer tout ZIP dans request_images. L'envoi mixte, les refus et les
écritures partielles devront avoir un contrat explicite avant modification de
l'enveloppe publique. Aucun changement de cette enveloppe dans le présent lot.

ED consomme l'occurrence autorisée et le résultat de détection TTY ; son conseil
provient du catalogue FINAL du demandeur, avec schéma et backend réels. Etanche
(teammate_tools.rs364) compose les outils de la tâche et de ses backends créés ;
StepTools (teammate.rs2105) ajoute/filtre ses outils. Chez l'enfant, OutilsDuChat
puis selected_tools et Offered assurent les restrictions de rôle/ports. Agent.rs1997
rafraîchit les ToolDef avant une génération. Ne pas prendre BackendTools brut comme
catalogue final, ne pas maintenir une seconde liste de droits, et recomposer après
retrait/création/collision. La présence d'une pièce n'accorde aucune capacité.

## Témoin minimal préparé, non exécuté

[Protocole structuré](attachment-occurrence-witness.json). Il ne contient pas une
extension d'API proposée comme existante. Première étape : sélecteur réel/forHost
puis route publique existante, PNG connu et petit fichier non-image aux octets
stables. Capturer sélection, corps réellement envoyé, réponse et mailbox/stockage.
Le refus MIME attendu aujourd'hui du non-image établit le raccord manquant ; il ne
prouve ni détection OOXML ni défaut d'un parseur. Ne pas utiliser create_backend.

Après accord du contrat d'entrée seulement, le même témoin doit exiger une
occurrence autorisée, ses octets exacts et sa version liée au reçu ; deux pièces de
même nom/mêmes octets dans deux demandes restent distinctes. Autre tâche et chemin
hostile n'accèdent pas à la source. Une image garde le chemin et les bornes actuels.
Aucun Agent/modèle/scout nécessaire pour la réception ; pour l'indice futur, TTY/ED
porteront séparément détection et catalogue avec doubles locaux. Avant une correction,
publier le témoin natif réellement exécutable et acquérir son rouge d'assertion.

## Reprendre

WT PC `/home/lucied/git_workspaces/archi/04-12-2026-attachment-occurrence-contract`,
branche `cx-archi-attachment-occurrence-contract-04dec-r1`, base dca5a00a0d. Contrat et
protocole seulement, aucun test natif lancé ni rouge/vert produit revendiqué. Besoin
établi par lecture source ; choix de représentation publique et traitement mixte
encore à arrêter avant diff runtime. Pas de paiement, build, scout, détection,
politique outil, copie tablette, mouvement de file ou migration implicite.

## Complément Lucie : handle et conservation explicite

Une pièce réellement reçue doit fournir un handle opaque d'occurrence, lié à la
tâche, reprenable au tour suivant. Sa durée de disponibilité n'est pas la durée de
la copie que l'agent demande explicitement à conserver. Ni chemin hôte ni output:
handle d'OutputKeep ne prouvent cette capacité : OutputKeep conserve des sorties
d'outils du demandeur, pas un droit aux octets reçus.

Recoupement ED : aucun verrou réception/source/copie ; create_backend(files) copie
le workspace vers le NOUVEAU backend et rend files/…, mais ne couvre ni handle de
pièce, ni destination backend existante, ni absence d'écrasement. FileSource expose
le contenu texte de ses sources ; ne pas en déduire une copie binaire universelle.
Aucune nouvelle primitive ou interface publique n'est livrée par ce constat.

Critère ultérieur : dans un tour ultérieur l'agent choisit une destination autorisée
(workspace ou backend possédé), appelle le vrai outil de copie à partir du handle
et reçoit une référence destination ; après fermeture/réouverture, mêmes octets et
empreinte, sans transcodage, écrasement implicite, accès inter-tâche/hors racine.
Le juge ne fabrique pas le fichier destination. Distinguer expiration/nettoyage du
handle original, copie durable explicitement choisie et son nettoyage. Tant que
la réception générique échoue, handle, copie, reprise et lecture sont NON ATTEINTS.
Pas de promesse de durabilité basée sur le fichier temporaire d'une fixture.

## Premier verdict et extension des formats

6e132cc1c5 : rouge causal0/1/0,4.23s, validation-jhkl00b3ROUGE/nettoyé. PNG accepté,
70octets identiques conservés ; XLSX synthétique valide1387octets sélectionné avec
MIME officiel et transmis sans modification, HTTP200 mais JSON okfalse/refus MIME.
Mailboîte XLSX : gate_level seulement ; pas request ni octets de la pièce persistés.
La tâche/le contrôle existent déjà, donc aucune atomicité globale revendiquée.
Preuves originales PC archi-attachment-reception-causal-proof intouchées. Avant ce
rouge, refus de préparation sous-module et rouge d'oracle fabrique conservés ;
chat_state consultait une closure refusante pour les métadonnées, pas un modèle.

Suite Lucie : cas indépendants texte/Markdown/CSV/PDF/DOCX/ODT/PPTX/XLSM/XLS/XLSB/ODS
avec fichiers valides/synthétiques ou fixtures de test du projet, sans renommage
mensonger. Chaque cas conserve sélection, vrai corps/réponse, boîte et inventaires
avant/après. La cartographie peut être verte sur l'ASSERTION DU REFUS COMMUN ; elle
ne rend pas verte la réception. Toute divergence nouvelle inexpliquée arrête le
pilote avant le cas suivant. Le témoin causal PNG/XLSX reste rouge et inchangé sur
sa source ; aucun format autorisé automatiquement. NON TESTÉ si fixture absente,
NON ATTEINT pour lecture/handle/copiedurable si réception refusée, et refus d'entrée
confirmé seulement après observation de la route réelle. Ni parser ni hint promis.
