# Identité Git isolée acquise ; script de livraison hors contrat

Recette test-only **1e923b2c5256f4ff2e40680b7fdcfae2856c5df2**, même branche
et worktree visiteur PC. Anciens refus conservés sans réécriture.

## Identité personnelle au seul sous-processus — vert

Même HOME privé que le rouge23, dépôt neuf jetable. Sans identité explicite,
commitrc128 « Author identity unknown ». Quatre variables uniquement :
GIT_AUTHOR_NAME/GIT_COMMITTER_NAME=Lucie Defraiteur,
GIT_AUTHOR_EMAIL/GIT_COMMITTER_EMAIL=luciedefraiteur@gmail.com.
Avec ces variables, même suite gitinit/add/commit de déclaration :rc0,
commitb8209a8adff0d4b169ad19b65bb4aaeafca595f1 vérifié, auteur ET committer
personnels, contenu exact, arbre propre. Aucune identité user.email écrite en
config locale/globale, aucun .gitconfig créé sous HOME privé, aucun réseau,
config générale, credential ou compte copié. Script visitor_identity_env.sh
sourcé seulement dans le lanceur isolé ; aucune modification produit.

## Reprise native unique — premier nouveau rouge

Compilation réussie. Native **0/1/0,5,76s**, validation-_a8do9au ROUGE.
L'identité ne bloque plus les vrais outils : construction catalogue et commits
de déclaration réussissent ; les reçus de commit sont conservés. Les métadonnées
auteur de chaque commit natif ne sont pas relues après disparition du TempDir :
la preuve précise auteur/committer vient du contrôle jetable ci-dessus.

Backend créé **atelier-vo/ecc438d62573**. Le même tour découvre l'exemple routes,
lit README et exemples, puis atteint la livraison. Premier échec : le double
appelle **declare_set avec backend:"atelier-vo"**. Or le catalogue réellement
offert ne contient PAS cette propriété pour declare_set (additionalProperties:false).
Le schéma de **declare**, lui, offre backend enum[atelier-vo]. Le script a donc
présumé une capacité non offerte ; aucun droit supplémentaire n'est acquis.

Réponse réelle catalogue-search-63 : déclaration refusée, rien écrit annoncé,
ancien rechargement maintenu ; chemin d'erreur dans le backend de tâche code,
qui ne possède pas tools/catalogue_vo.mmd. L'appel n'a donc pas été routé vers
la cible présumée. Ce n'est pas une preuve d'impossibilité du site : le contrat
de declare offre une cible, distinct de declare_set. Aucune mutation produit
ou ajout d'autorité n'est entrepris pour rendre le script valide.

Le double émet step_donefalse ; arrêt de l'hôte après3pas sans élément réussi,
ended réel conservé. Stage69, aucune relecture réussie manifeste/vue visiteur.
Collecte avant cleanup conservée. Aucun navigateur, serveur visiteur ni film :
les prérequis de livraison échouent avant leur lancement.

## Suite utile et portée

Banc : corriger les décisions scriptées pour respecter le sélecteur réellement
offert par declare, en tenant compte des dépendances vue/manifeste et en
relisant chaque livraison. Ne pas injecter backend dans declare_set, modifier
les droits ou fabriquer les fichiers côté juge. Ce correctif n'est pas appliqué
et aucune seconde reprise jouée après le nouveau rouge.

Découverte et ancien juge catalogue restent distincts de livraison site et
navigateur. Aucune preuve de prix visiteur rechargé ou de porte publique générale.
Registre SHA après contrôle identique :
1a89dcd817cacfb4b350f83554228f3086391777aa9c349f7656621971806c01.
Aucun paiement/SDK/secret/exposition/déploiement/dépôt/port7991.

Pièces PC : banc-private-home-git-identity-20261204/{check.py,check.log,
verdict.json,repository} et banc-visitor-site-identity-20261204/{launch.log,
search-extension.json,scripted-actual-evidence.json,verdict.json,validation}.
Le nouveau verdict garde le schéma effectivement offert, appel, réponse et
identité du backend ; aucune réponse ou résultat attendu injecté dans l'agent.
