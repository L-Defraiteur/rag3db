# Raccord de développement : sélection IDE vers workspace de tâche

Même ticket de réception, base3c9fd2be3e ; rouge291 et toutes les premières preuves
conservés sur leurs têtes. Aucun déploiement, service7991 ou enqueue. Nouvelle branche
cx-archi-attachment-product-dev-04dec-r1, WT PC archi/04-12-2026-attachment-product-dev.

## Un composant réemployé, sans activation par défaut

Le module attachment_private_store est maintenant le composant interne produit sur
Unix+code ; mêmes opérations et mêmes tests, aucune seconde implémentation cfg(test).
Réception générique désactivée par défaut. Le constructeur d'hôte explicite
with_task_attachment_reception(max_bytes) active UNE pièce par request/instruction,
avec une borne obligatoire. Aucun flag CLI/env ni paramètre du client ne l'active.
Autres profils répondent indisponible, jamais succès textuel en perdant la pièce.

Le vrai Composer conserve son sélecteur. TaskThread sépare les images (enveloppe
images inchangée) et les non-images (attachments). La route IDE transmet réellement
ce champ à post_to_teammate ; plus d'injection de fichier/référence par le juge.
Le traitement refuse avant ouverture/contrôle de tâche les pièces désactivées,
malformées/hors borne, noms invalides, handle client sans octets et demandes mixtes.
Le candidat d'hôte de développement n'accepte qu'une pièce ; ce n'est pas le choix
public définitif de nombre/taille/mixte. La route publique par défaut reste fermée.

Les octets ne sont ni parsés, ni transcodés, ni copiés dans un backend. Le composant
écrit dans le workspace de tâche capturé, rend handle et chemin relatif ; la ligne
acceptée conserve ces métadonnées et dit ce chemin dans son texte pour la frontière
du pas suivant. MIME est une déclaration du client, pas un format vérifié. Détection
TTY et indice ED restent distincts et non raccordés ici. Droits de fichier inchangés.
Si l'ajout mailbox échoue après conservation, le traitement tente le rollback de
l'occurrence exacte/scopée et dit tout échec, pas un faux succès. Ce n'est pas une
preuve de transaction de plusieurs supports sous panne physique.

## Témoins et politique de fixture

Hôte natif/browser jetable loopback hors7991, opt-in explicite4096octets/UNE pièce,
mixte refusé. Vrai sélecteur/envoi HTTP pour PNG, XLSX synthétique valide, puis note
UTF8. Observer corps/réponses/mailbox avant assertion, octets exacts et chemin dans
le workspace ; vrai composeur de contexte du pas2 depuis les nouvelles de la boîte,
puis close/open backend avec session réelle et même contenu, sans import/copieur.
Vrai read_file déclaré/gardé après réouverture pour la note UTF8 ; ne pas prétendre
lire le XLSX opaque par un lecteur texte. Aucun modèle/scout lancé : scheduler occupé
par fixture APRÈS montage UI, fabrique de métadonnées refusante. Ce contrôle démontre
la disponibilité au contexte du pas suivant et à l'outil, pas une décision d'un LLM.

Le témoin HTTP opaque291 est réemployé avec l'opt-in explicite ; négatifs de vraie
route sur hôte désactivé puis hôte32octets : dépassement, chemin, mixte, plusieurs,
base64 invalide, mauvaise liste et handle étranger sans contenu. Les cartographies
historiques par format restent distinctes : sur la tête courante leur profil sans
opt-in doit constater le refus explicite d'activation, plus le refus MIME historique.

Décisions de production restantes : activation/defaults et surfaces administrables,
nombre/taille/borne HTTP globale, sémantique mixte choisie, durée/purge. Aucune valeur
utilisateur imposée par les fixtures. Pas de nouvelle destination ou migration ;
backend/import restent optionnels hors critère réception. Arrêt au premier nouveau
rouge, qualification de tête exacte seulement après preuve. ACK/ancre/ED/Nav préservés.


## Verdicts sur la tête exacte et arrêt au premier nouveau rouge

Source **`7efb068cd529ebd5e8a229ee0068f06bfae85976`**, publiée/arbre propre, bundle canonique reconstruit.
**Discriminant du vrai sélecteur1/0/0,7.99s**, validation-39kyu8glVERT/nettoyé/restes[].
PNG image seule compatible ; XLSX valide et note UTF8 sélectionnés sur le vrai input,
envoyés par TaskThread dans attachments, route réelle oktrue, handle+path dans le
reçu et la vraie mailbox. Octets exacts lus DANS le workspace, contexte réel du pas2
composé depuis ces nouvelles contenant ce chemin ; close/open backend avec session
réelle puis mêmes empreintes. Note relue par read_file déclaré/gardé après ouverture.
Preuves JSON distinctes par demande. Aucun fichier destination créé par le juge ;
les seules écritures de fixture préalables sont les sources à sélectionner.

La disponibilité au pas suivant est mesurée par le vrai composeur de frontière et
l'appel réel de l'outil ; pas par un second appel de modèle/agent. Scheduler occupé
par fixture APRÈS montage UI, pas d'injection de réception. Fabrique de métadonnées
refusante, aucune instance/génération/scout/fournisseur. Ne pas annoncer adoption
spontanée ni exécution d'un tour agent complet à partir de cette disponibilité.

Complément de qualification : **9/1/0,17.21s**, validation-wdxg3f6kROUGE/nettoyé/restes[].
Sept contrôles du stockage réemployé verts ; refus de vraie route verts (hôte sans
opt-in, puis32octets explicites : nom, taille, mixte, plusieurs, base64, mauvaise
liste, handle sans octets), sans request ni pièce conservée. Mailbox/erreurs exactes
conservées dans les JSON. Contrôle mailbox tardif1vert. Les autres filtres ACK/ancre
ne correspondent pas à des tests sur cette base : ils ne sont PAS prêtés comme
verts. Le complément s'arrête sur le nouveau rouge, pas de F9/lib entière lancé.

### Nouveau rouge : oracle de racine à réconcilier, pas perte de pièce affirmée

one_opaque_file_has_a_task_reference_and_exact_bytes_after_backend_reopen échoue à
attachment_opaque_contract_tests.rs131 : il cherche le fichier de34octets sous
TeammateFiles.dir. La réponse réelle a déjà une référence scoped, bytes34 et hash
correct, et une request acceptée. Mais son inventaire ne parcourt que le dossier
d'ÉTAT de tâche (arbre/attachment-records-private/base/mailbox), PAS le workspace
capturé par Tache.workspace. Ce point de l'oracle est resté lié à l'ancien cadrage
caché. Le stockage produit, lui, reçoit workspace.racine et y écrit pieces/id/file-nom.

La preuve opaque n'a PAS capturé la racine workspace ni ses octets avant le nettoyage.
On ne peut donc pas la repeindre verte ou affirmer depuis elle seule que ces octets
étaient récupérables. Le discriminant IDE séparé atteste sa propre racine workspace
et ses fichiers ; il n'innocente pas rétrospectivement cette autre invocation.
Première correction/contrôle justifié pour la reprise : capturer le workspace de
CETTE tâche/réponse, comparer le fichier reçu à workspace.join(reference.path), puis
reprendre close/open sur la même référence. Aucun patch de ce témoin ni nouveau run
après constat du rouge dans cette passe, conformément à l'arrêt demandé.

Le checkpoint close/open de CE cas HTTP opaque reste NON ATTEINT ; pas d'argument de
réussite déduit de l'absence de fichier dans le mauvais inventaire. Le rouge291 reste
conservé sur sa source ; F9, ACK/ancre complémentaires et qualification globale
NON ACQUISES pour cette tête. Source de développement seulement, pas candidate annoncée
pour dépôt/intégration. Aucun service/deploiement/enqueue/port7991/Vertex/paiement.

## Reprise et preuves

WT code PC `/home/lucied/git_workspaces/archi/04-12-2026-attachment-product-dev`,
branche `cx-archi-attachment-product-dev-04dec-r1` figée sur7efb068cd5.
Documentation de preuve branche `cx-archi-attachment-product-dev-proofs-04dec-r1`, WT PC
suffixe `attachment-product-dev-proofs`. Même ticket ouvert, décisions de production
et réception par défaut inchangées/désactivées. Aucune fusion n'est déduite du push.

Capsule PC `/home/lucied/.cache/rag3weaver-build/archi-attachment-product-dev-proofs-v1`,
22fichiers/1165236octets avant manifeste et reçu de rehash, manifesteSHA256
`66ff7db0bf55c0d5f6754b2b6d9b4c0a97f75cdf67bd768b1660713a20c32456`, tous réhashs concordants. Journaux bundle/native, scripts tête exacte,
JSON sélections/corps/réponses/mailbox et reçus de confinement conservés. Rien sur tablette.

## Reprise autorisée : oracle opaque seulement

Branche neuve cx-archi-attachment-http-oracle-04dec-r1, base42fc1cb2fc.
Seul attachment_opaque_contract_tests.rs change côté code : capturer le workspace
réel de CETTE tâche avant/juste après réponse, reçu et contenu observé avant assertion ;
refuser un path absolu/horsracine dans l'oracle, comparer octets à workspace/path.
Puis capturer close, reconstruire le contexte workspace après reopen, sauvegarder
reçu/path/octets avant comparaison. Même hôte privé opt-in4096/unePJ/mixte refusé,
même payload34octets, pas de fichier destination écrit par juge. Runtime/TSX/bundle
strictement identiques7efb068cd5 ; pas de fix de réception dans cette reprise.
ED prévenu : ses modules locaux format_hint* disponibles dans sa composition isolée,
pas de changement concurrent de ces fichiers partagés sans coordination ; aucun
vert de réception/F9 transféré à sa tête. Prendre le runtime de réception ensemble,
jamais app.js seul. Discriminant IDE vert et anciens rouges gardés séparément.
