# Garde de mutation ; premier refus du schéma de contrôle

Même ticket/branche/worktree BancPC. Film et rouge natif27 intacts.
Aucun nouveau scénario concession ou navigateur exécuté dans cette passe.

## Rouge isolé de la garde

Source **9732854a6d**,0/1/0,0,00s,validation-31gnk1p1 ROUGE. Le vrai reçu
historique valid:false/spec du27 est réutilisé : le témoin démontre qu'une
admission fondée sur le seul statut200 autorise à tort le rechargement.
Aucune reconstruction du film ou de l'écriture historique.

Correctif **80418b4e31** dans le seul harnais : paramètre rows du graphe neutre
complété par sa description ; garde exige transport admis, pas valid:false/
erreur/refusvalidation, dry_runfalse, runID réel et rapport un record Vehicule
traité. Puis relecture de cette même fiche dans le même backend avant clic.
HTTP200 est une condition nécessaire mais insuffisante ; le vrai appel bibliothèque
utilisé pour la mutation n'est pas présenté comme un nouvel appel HTTP.

## Premier nouveau rouge — fixture isolée, pas de vert métier

Source80418 : **0/1/0,0,00s**,validation-6_gyjhu3 ROUGE. Les assertions de
refus passent avant l'ouverture de la fixture (reçu historique, faux payload,
dry-run, zéro record traité, transport503) ; un rapport synthétique positif
passe aussi. Cela prouve une sélection de reçus, PAS une écriture native réussie.

La fixture isolée suivante échoue dans PreparedBackend::load :
« invalid type: map, expected path string ». Elle fournit BackendEntity.schema
sous forme d'objet JSON alors que le contrat backend.rs:BackendEntity.schema
est PathBuf. Le contrôle n'a donc pas atteint l'ouverture du stock natif,
le graphe de mutation corrigé ni sa relecture. Le dossier temporaire disparaît
normalement après panique, source du manifeste de contrôle conservée enGit.

Arrêt après ce premier nouveau rouge, sans corriger/rejouer la fixture.
La condition d'une reprise navigateur (mutation positive réellement qualifiée)
n'est pas acquise. Aucun film ni image nouvelle ne peut exister dans ce contrôle
arrêté avant le parcours ; aucun stock de concession n'a été modifié.

## Suite portée par Banc et pièces

Corriger seulement la fixture isolée : schema désigne un fichier de schéma
réel dans son répertoire jetable, conformément au contrat. Prouver alors le
même graphe et relecture métier avant une unique reprise visiteur justifiée.
Pas de nouveau runner, accès DB vivant, writer parallèle, droit élargi ou
résultat fabriqué dans l'UI. Cette suite n'est pas exécutée ici.

PC `~/.cache/rag3weaver-build/banc-stock-mutation-{red,green}-20261204` :
launch.log/build.jsonl/build.log, source du lanceur, validation et verdict.json
(dossier green au nom de l'intention, son verdict est bien ROUGE), manifestes.
RegistreSHA inchangé
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun SDK/fournisseur/secret/paiement, serveur visiteur, port7991, exposition,
déploiement ou dépôt. Mutation et prix rechargé restent NONQUALIFIÉS.
