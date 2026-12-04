# Réception réelle des pièces : PNG accepté, documents refusés

## Verdict et source

[Ticket existant](../../banc/tickets/2026-12-03-juger-la-concession-reelle-sans-imposer-le-script.md),
[contrat d'occurrence et copie](02-occurrence-de-piece-a-la-reception.md).
Témoin original publié avant exécution sur a3d54c95cc ; source causale corrigée du
seul oracle de fabrique **6e132cc1c5**, branche
`cx-archi-attachment-reception-witness-04dec-r1`, WT PC
`/home/lucied/git_workspaces/archi/04-12-2026-attachment-reception-witness`.
Matrice indépendante **53ef9d123419c1998ac553e1183d7c120f9ce6f0**, branche
`cx-archi-attachment-matrix-04dec-r1`, WT PC suffixe `attachment-matrix`.
Aucun runtime/enveloppe publique modifié : seuls module de test cfg(test), fixtures,
déclaration du module et documentation. Aucun modèle, scout, fournisseur, secret,
service7991 ou concession. Hôtes loopback éphémères, base différente pour chaque cas.

## Mesure effective, pas lecture source

Le navigateur réel renseigne le vrai input file par CDP ; l'événement change et
l'élément de pièce du Composer sont observés. Tiptap reçoit du texte et le bouton
Envoyer est cliqué. Un observateur fetch conserve le corps réellement envoyé et
la réponse clonée, sans modifier la demande, le MIME, la représentation ou le retour.
Les octets base64 décodés du corps sont comparés aux octets sélectionnés.

Une admission du scheduler est occupée par la fixture APRÈS chargement UI, avant
send ; aucun agent n'existe derrière ce marqueur. L'interface envoie bien request,
la route réelle rend started=false pour le PNG. Les reçus ne sont pas fabriqués.
C'est un témoin de réception, pas d'exécution de tâche. La fabrique du chat retourne
Err systématiquement avant création d'un Llm ; l'ancienne source la consulte pour
les métadonnées UI. Ces rejets ne sont ni générations ni appels de scout. Aucun
contournement ADC ou import d'un autre correctif runtime pour rendre le harnais vert.

Pour le PNG,70octets sont persistés sous task/images avec même empreinte et même
contenu lu directement par le juge ; la réponse et la mailbox donnent l'ID de request
et le chemin image. Ce chemin n'est PAS un handle opaque de pièce, ni une preuve
que l'agent a lu/copiedurable. Le test ne lance pas read_image qui demanderait un modèle.

Pour les documents, HTTP200 porte JSON ok=false avec le nom et le MIME exacts :
« le type … n'est pas pris (image/png, image/jpeg, image/webp, image/gif) ».
La boîte contient gate_level seulement ; pas request acceptée, pas fichier de la
pièce dans l'inventaire de tâche. Des fichiers de tâche/base et le contrôle gate
existent déjà : persistance partielle de contrôle, pas absence globale d'effets.
Les JSON de matrice conservent les inventaires SHA avant/après ; aucune occurrence
réceptionnée ni référence de récupération ne peut être tirée de ce refus.

## Matrice observée

Chaque type est un cas séparé, pilote fail-fast au premier effet inexpliqué. Le
vert des11contrôles cartographie le REFUS ATTENDU, pas une réception réussie.
Toutes les cellules ci-dessous viennent des demandes/réponses enregistrées.

| Format | Octets | MIME transmis réel | Entrée de pièce |
|---|---:|---|---|
| PNG | 70 | `image/png` | Acceptée, request + chemin image |
| XLSX | 1387 | `application/vnd.openxmlformats-officedocument.spreadsheetml.sheet` | Refus MIME confirmé ; aucun fichier joint conservé |
| TXT | 61 | `text/plain` | Refus MIME confirmé ; aucun fichier joint conservé |
| MD | 61 | `text/markdown` | Refus MIME confirmé ; aucun fichier joint conservé |
| CSV | 20 | `text/csv` | Refus MIME confirmé ; aucun fichier joint conservé |
| PDF | 13566 | `application/pdf` | Refus MIME confirmé ; aucun fichier joint conservé |
| DOCX | 5021 | `application/vnd.openxmlformats-officedocument.wordprocessingml.document` | Refus MIME confirmé ; aucun fichier joint conservé |
| ODT | 8334 | `application/vnd.oasis.opendocument.text` | Refus MIME confirmé ; aucun fichier joint conservé |
| PPTX | 8225 | `application/vnd.openxmlformats-officedocument.presentationml.presentation` | Refus MIME confirmé ; aucun fichier joint conservé |
| XLSM | 1404 | `application/vnd.ms-excel.sheet.macroEnabled.12` | Refus MIME confirmé ; aucun fichier joint conservé |
| XLS | 5632 | `application/vnd.ms-excel` | Refus MIME confirmé ; aucun fichier joint conservé |
| XLSB | 7711 | `application/vnd.ms-excel.sheet.binary.macroEnabled.12` | Refus MIME confirmé ; aucun fichier joint conservé |
| ODS | 9500 | `application/vnd.oasis.opendocument.spreadsheet` | Refus MIME confirmé ; aucun fichier joint conservé |

Les TXT/Markdown/CSV sont écrits UTF-8. DOCX/ODT/PDF et PPTX sont des exports
LibreOffice de documents plats synthétiques ; ODS dérive du types.fods du projet.
XLSX est un conteneur OOXML synthétique ; XLSM est un package macroEnabled réel,
avec Content_Types adapté et aucune partie VBA, pas un simple renommage. XLS vient
de la fixture synthétique FODS du projet ; XLSB est date.xlsb de calamine (MIT,
trois dates, provenance/licence existantes). Les tableurs sont ouverts et vérifiés
par le parseur existant AVANT le sélecteur. Aucun contenu actif exécuté. Provenance
et sources plates livrées dans tests/fixtures/attachment-reception/matrix/README.md.
Aucune promesse de parser/hint pour les autres familles ne découle des exports.

## Chronologie conservée

1. a3d54c95cc : refus préparation metadata/sous-module non initialisé,
   validation-259_b7qhROUGE. Après initialisation,0/1/0,4.06s,
   validation-va8uk9nqROUGE : PNG accepté, puis oracle zéro-fabrique trop fort.
   Source chat_state confirme l'appel de fabrique pour name/context ; closure
   refuse toutes ses consultations, aucun Llm n'est construit. XLSX NON ATTEINT.
2. 6e132cc1c5 : oracle renommé rejets de fabrique, aucun runtime modifié.
   **Rouge causal0/1/0,4.23s**, validation-jhkl00b3ROUGE/nettoyé/restes[].
   PNG accepté puis assertion de réception XLSX échoue sur le vrai refus MIME.
   Arrêt et traces conservés, aucune correction du défaut.
3. 53ef9d1234 : matrice séparée,11cas joués une fois chacun,1/0/0 sans ignoré,
   entre4.53s et4.99s par cas. **validation-s_hljiyjVERT/nettoyé/restes[]**.
   Tous les refus correspondent au défaut commun, aucune divergence inconnue.
   Le témoin causal original reste rouge ; aucun rejeu pour le repeindre.

## Handle, lecture et durabilité

Pour toutes les pièces non-images : **handle d'occurrence, lecture agent, copie
explicite, reprise après fermeture/réouverture : NON ATTEINTS**, car réception refusée.
Pour le PNG : réception et lecture directe de preuve confirmées ; lecture agent
NON TESTÉE, handle opaque/copie durable NON ATTEINTS dans ce protocole. Aucun autre
format demandé n'est resté NON TESTÉ faute de fixture. « Refus confirmé » vise
cette entrée IDE actuelle, pas une incapacité du moteur à lire le format ailleurs.

ED a confirmé la frontière : create_backend(files) copie des fichiers du workspace
vers un backend NOUVEAU et rend files/… ; pas un handle d'arrivée, pas une copie
ultérieure vers backend existant, pas garantie sans écrasement. FileSource.read/write
est textuel ; OutputKeep garde des sorties texte scopées, pas des pièces binaires.
Aucun chemin hôte ne constitue une autorisation universelle. TTY garde détection,
CP lecture et ED action/catalogue final ; Archi réception/occurrence/source.

Le futur critère reste celui de Lucie, au même ticket : handle opaque de la tâche
repris dans un autre tour ; destination autorisée choisie par l'agent ; vrai outil
copie, référence destination retournée ; close/reopen et mêmes octets. Ni fichier
fabriqué par juge, transcodage, overwrite implicite, inter-tâche/horsroot. Durée du
handle original distincte de conservation explicite et nettoyage. Rien de cela
n'est déduit des fichiers temporaires du présent témoin.

## Preuves et reprendre

PC exclusivement : `/home/lucied/.cache/rag3weaver-build/archi-attachment-reception-proofs-v1`.
57fichiers/4397348octets avant manifeste et reçu de rehash, SHA256 manifeste
`9aa28518e4978eb63b8cd9e33cbfb6c82d94ea1583159d78ca4605aa5b5b44b0` ;57réhashs concordants.
Premiers refus/logs et preuves PNG/XLSX conservés,11dossiers de matrice indépendants,
script source exacte, reçus de confinement, logs de production des fixtures et
matrix-summary.json avec chemins vers les JSON intégraux. Rien copié sur tablette.

Pas de F9/lib entière/film métier/dépôt/merge revendiqué. Ticket ouvert ; pas de
modification publique avant contrat de réception générique et compatibilité images.
Le prochain besoin produit est cette réception avec handle, pas une correction des
MIME autorisés au jugé. Conserver6e et son rouge. Documentation de preuve sur branche
`cx-archi-attachment-reception-proofs-04dec-r1`, WT PC suffixe `attachment-reception-proofs`.
