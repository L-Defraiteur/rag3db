# isContent confirmé ; en-tête de l'outil de contrôle refusé

Source **e46a6d3edb**, même branche/worktree BancPC. Référence relue :
templates/backends/notebook/backend.json,entities.Note.config.fields.text :
type string/isContenttrue ; la déclaration concession version utilise aussi
isContenttrue. Cela confirme le diagnostic29 et l'emplacement attendu.
Diff unique de code : ref.isContenttrue dans l'entité du contrôle isolé,
aucun champ de concession ou garde du moteur modifié.

Compilation réussie. Contrôle **0/1/0,0,00s**,validation-r7neqh0hROUGE.
Le refus de contenu disparaît ; premier nouveau refus dans PreparedBackend::load :
« fiche d'outil invalide : en-tête sans directive '%% tool:' ». Le fichier
read.mmd de la fixture commence par param/filter/result sans nom d'outil.
Ce contrat préexistant est encore mal respecté par le contrôle ; pas une panne
moteur ou une preuve de mutation impossible.

L'ouverture native, l'écriture et la relecture métier ne sont pas atteintes.
Aucun scénario concession, navigateur ou film nouveau exécuté ; aucun stock
réel ou de concession modifié. La mutation positive reste NONQUALIFIÉE.
Stop après ce nouveau rouge, sans corriger/rejouer l'en-tête. Suite Banc : mettre
la fiche read du contrôle en conformité avec le contrat d'outil public, conserver
la garde sémantique et exiger la vraie relecture avant toute reprise visiteur.

Pièces PC :
`~/.cache/rag3weaver-build/banc-stock-mutation-content-20261204/` : reference.json
avec SHA du gabarit et champ réellement relu, verdict.json, logs de compilation/
test, validation et proof-sha256.txt. Ancien rouge29 et films intacts.
RegistreSHA inchangé
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun SDK/fournisseur/secret/paiement, service visiteur, port7991, exposition,
déploiement ou dépôt. Pas de prix après modification/rechargement qualifié.
