# Collecte avant nettoyage et sonde courte du contrat routes

Même ticket site, PC uniquement. Aucun scénario concession entier rejoué.
Rapport19 et ses tours perdus restent historiques, non reconstruits.

## Collecte isolée : rouge puis vert

Source3eb68ddba7 :0/1/0,0,00s,validation-f8vaxw3d ROUGE. Nettoyer avant
sauvegarde efface calls/responses/terminal et rend null. Contrôle synthétique
explicitement marqué, pas une réponse produit fabriquée.
Correctifbac9f99b20 :1/0/0,0,01s,validation-f65xj3_i VERT : snapshot puis fichier
synchronisé avant cleanup, pour arrêt ET timeout, succeeded:false conservé.
Pièces banc-visitor-collection-{red,green}-20261204. C'est l'ordre de collecte
qui est qualifié ; le rouge19 n'est pas réexécuté.

## Une seule sonde native courte — résultat et nouveau rouge séparés

Source4149f1a0cd,0/1/0,22,53s,validation-jkw5z6zj ROUGE. Tâche neuve du même
profil/droits, pièces présentes, seuls modèles locaux doublés. Pas de backend
catalogue construit. Le double appelle backend_templates query=routes puis
step_done avec succeeded:false et un remaining explicite ; ensuite erreur locale
pour ne pas inventer une livraison. Les vrais appels passent par le tour hôte.

Au bout de20s (borne plus courte, aucun délai augmenté), la tâche est encore
en cours ; snapshot état/mailbox/transcript écrit et sync AVANT finish/cleanup.
Le vérificateur échoue parce qu'il cherche le retour step_done uniquement dans
les entrées des appels modèle, alors que le pas suivant n'emporte pas le retour
outil du pas précédent. Ce retour est bien dans le transcript durable capturé.
Aucun correctif/rejeu après ce rouge : rapprochement hors ligne seulement.

## Reçus réels conservés

- backend_templates retourne exactement
  `{"ok":true,"source":"create_backend","templates":[]}` pour query routes.
  Le catalogue offert contient cet outil et son schéma. Ce chemin public ne
  fournit donc aucun candidat de contrat routes. Cela ne prouve pas l'absence
  de toute documentation accessible par une autre voie ; aucun grep du dépôt
  interne n'est substitué à la découverte agent.
- step_done, ID short-failed-closure, reçoit réellement
  `{"item":"","ok":true,"step":1,"succeeded":false}`. La boîte conserve
  kind step_done/succeeded:false, puis « pas fini : reste […] ; le pas suivant
  part ». ok:true signifie appel pris en compte, pas mission réussie.
- Le snapshot observe running:true et timeout, PAS un ended terminal hôte.
  L'erreur locale du callback au pas suivant est aussi conservée. Ce sont les
  observations avant arrêt explicite, sans transformer false en succès.

Deux preuves distinctes : collecte verte isolée ; sonde native rouge du
vérificateur, dont la relecture hors ligne établit réponse/découverte. Pas de
vert global ni de livraison de routes/interface. Suite utile : corriger la
lecture du vérificateur depuis transcript, puis seulement examiner une autre
voie de contrat public si mandat, sans répétition aveugle de la même recherche.

## Pièces, sécurité, reprise

PC `~/.cache/rag3weaver-build/banc-visitor-short-probe-20261204/` :
short-probe-retained.json (état, entrées et catalogue, fil, boîte, raison),
short-probe-result.json (vérificateur rouge original), offline-verdict.json,
launch.log, build.log et validation. proof-sha256.txt indexe les pièces de tête.
Registre SHA après sonde identique
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun SDK, secret, paiement, serveur/navigateur/film, droits changés ou déploiement.
Worktree/branche visiteur inchangés ; aucune mise en file. Pas de preuve prix,
stock rechargé ou site visiteur revendiquée.
