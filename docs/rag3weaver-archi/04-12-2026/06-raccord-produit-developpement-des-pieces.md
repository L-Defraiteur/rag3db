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
