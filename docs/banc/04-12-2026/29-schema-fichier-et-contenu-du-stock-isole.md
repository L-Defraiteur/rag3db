# Schéma fichier corrigé ; contenu de l'entité de contrôle manquant

Source **f822969c6c**, même branche/worktree BancPC. Diff limité à la fixture
isolée : BackendEntity.schema est maintenant le chemin Vehicule.schema.json,
et ce fichier contient le même schéma qu'au contrôle précédent. Garde
valid:false/erreurs/dry-run/rapport métier et relecture obligatoires inchangées.
Rouge28 et films/concession antérieurs intacts.

Compilation réussie. Contrôle unique **0/1/0,0,00s**,validation-1af8hwlnROUGE.
Le refus de type map/path n'apparaît plus. Premier nouveau refus au chargement :
« Vehicule: aucun champ de contenu — marquez au moins un champ isContent:true
(ou contentFor/titleFor) ». L'entité minimale du contrôle ne déclare que ref et
prix_ttc sans champ de contenu. C'est un défaut de fixture face au contrat
existant ; aucune preuve de panne moteur ou d'impossibilité de mutation.

L'échec survient dans PreparedBackend::load avant ouverture native, écriture
et relecture. Les contrôles de garde précédant le chargement ne suffisent pas
à qualifier une mutation positive. Aucun navigateur, film ou scénario concession
relancé puisque ce prérequis n'est pas acquis. Aucun stock métier modifié.

Arrêt au premier nouveau rouge, aucun correctif supplémentaire/rejeu. Suite
Banc : compléter le seul champ de contenu de cette entité de contrôle selon le
contrat, sans affaiblir le chargeur ni modifier les déclarations de concession,
puis prouver écriture et relecture natives avant rafraîchissement visiteur.

Pièces PC :
`~/.cache/rag3weaver-build/banc-stock-mutation-schema-20261204/verdict.json`,
launch.log/build.jsonl/build.log, source du lanceur, validation et proof-sha256.txt.
RegistreSHA inchangé
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun fournisseur/SDK/secret/paiement, service visiteur, port7991, exposition,
déploiement ou dépôt. Prix après modification/rechargement toujours nonqualifié.
