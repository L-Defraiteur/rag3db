# Passation nect4r-main — pause du 4 décembre, reprise Claude le 5 au matin

## État et consigne

Pause demandée par Lucie : aucun nouveau travail produit, build, essai, appel
payant ou rejeu. Cette passation est publiée seulement sur sa branche personnelle,
sans fusion ni dépôt en file. Toutes les commandes de projet et preuves restent
sur luciepc. Aucun fichier/worktree personnel supprimé, aucun réglage de compte
modifié. Ne pas reprendre avant la levée de pause par Lucie.

## Réalisé depuis la précédente passation

Console privée nect4r : défaut de mise en page étroite corrigé indépendamment
de la Ruche. Le shell flex-wrap plaçait le contenu sous toute la navigation.
Sous1024px, barre compacte et bouton Navigation accessible au clavier ; bureau
avec navigation permanente. Routes, langue, consentement et déconnexion gardent
leurs handlers. Maquette Narrow.dc.html publiée avant code.

PR47 intégrée par Orchestration ae1103fbfb4696e85a4cbbf20bf2c3fb22ae425c.
Clôture du seul ticket via PR48 f67d1abe2cb10e4d1a94e504ea06a8437ffb6fcf,
arbres identiques aux têtes qualifiées, deux CI vertes pour chaque PR,
auteur et committer Gmail personnels vérifiés. Ticket privé clos :
docs/tickets/closed/2026-12-02-console-narrow-layout.md.
Rapport privé docs/2026-12-03-console-narrow.md et manifeste SHA256 associé.

Rapport racine actualisé : docs/nect4r-main/03-12-2026/04-reprise-pc-apres-pause.md.
Dernière actualisation intégrée PR1250/d5beef3300 (ancêtre origin/master vérifié
au moment de cette passation). Les rapports et archives précédents ont atterri
PR1248/35cacfe7fb et PR1249/023230c03a.

Le refus de fusion API GitHub avec Gmail explicite demeure distinct. Git normal
avec identités personnelles a permis47/48 ; aucune modification de compte,
scope ou authentification. Suivi existant :
docs/lucivy/tickets/2026-12-02-la-fusion-github-utilise-ladresse-professionnelle.md.

## Tests réellement exécutés et limites

Sur console étroite :139 tests frontend sans ignoré, TypeScript/build et
check-dist verts ; navigateur Chromium local sur données synthétiques à780×437,
375×667 et1440×1000. Le témoin teste titre et vraie action New service visibles,
menu activé par Entrée natif, routes présentes et clic réel vers Keys.
Rouge causal baseline9de23d4 puis correctif0e8e505 ; dernier témoin8ad29d3 vert.
CI PR47 run47194853375 : console2m10, test4m39, SUCCESS.
CI PR48 run47197565110 : console2m38, test3m06, SUCCESS.
Aucun nouveau test/build pour rédiger cette passation.

Les essais invalides sont conservés : premier témoin cherchait une création
Customer absente ; red-2 cherchait Create service (submit) au lieu de New
service (action liste). Red-3 utilise la vraie action. Green-2 échouait sur la
saisie CDP incomplète ; green-3 ajoute focus navigateur et caractère Entrée
natif. Aucun rouge effacé, aucune assertion contournée. Pas de preuve sur clés,
clients ou services réels ; aucun paiement ou déploiement.

## WIP / blocage : Usage et traduction

Source Usage55e25c72cd7be6c82fe270a014617c92be7cf5c9 : toujours rendue par le
pousseur le3décembre09:00:44 après second rouge06076909d9. Première passe
6fcb59d8da119/1/0 : carte approbation visible après ACK ; seconde119/1/0 : ancre
message dataset.lit non vraie en20s. Les3témoins Usage passent dans les deux
passes. Cela ne rend pas le lot global vert et n'attribue pas les défauts à
Usage. Aucun redépôt ni rejeu manuel effectué depuis.

Ticket ouvert racine :
docs/nect4r-main/tickets/2026-12-02-la-page-mon-usage-de-la-ruche.md.
Les deux archives et leurs manifestes sont rattachés au ticket. La branche
Usage contient une clôture proposée atomique avec le code ; elle n'est PAS
visible sur master tant que ce lot n'est pas intégré. Ne pas reprendre cette
clôture seule. Suite pagination toujours ouverte sur la branche Usage :
docs/nect4r-main/tickets/2026-12-03-usage-pagination-beyond-relay.md.

ED conserve lecteur139390cd8254be77bba8ebd79bca30004f36a9ca et L1 en attente.
Aucun atterrissage d'ancre compatible vérifié, aucune source IDE partagée modifiée
par cette session depuis reprise. Ne pas déposer Usage indirectement dans le
lecteur. Revalider queue/log/landed et ancêtres avant d'annoncer un déblocage de
traduction. Les trois Usage verts seuls ne constituent pas ce déblocage.

## Chemins PC et pins publiés vérifiés

Préfixe de tous les worktrees ci-dessous : /home/lucied/git_workspaces/nect4r-main/.
Les cinq worktrees actifs récents suivants sont propres et leurs HEAD distants
ont été comparés égaux lors de la sauvegarde du4décembre :

| Worktree | Branche | HEAD distant vérifié |
|---|---|---|
|03-12-2026-hive-usage-view|hive-usage-view-03-12|55e25c72cd7be6c82fe270a014617c92be7cf5c9|
|03-12-2026-console-narrow|nect4r-main/03-12-2026-console-narrow-r2|828dea7cd0a7e1f4995aef6523c3916d628f01cb|
|03-12-2026-console-narrow-closed|nect4r-main/03-12-2026-console-narrow-closed|bcfbb35fe6ca01267c1068e6ac30ccf1debb07d6|
|03-12-2026-integration-console-48|integration/03-12-2026-console-48|f67d1abe2cb10e4d1a94e504ea06a8437ffb6fcf|
|03-12-2026-console-landed|nect4r-main-console-landed-03dec-r1|c1fa4fed2bab3fd6b5cee3a4cee7e1cb268d0ad5|

Présent rapport : /home/lucied/git_workspaces/nect4r-main/04-12-2026-passation/docs/nect4r-main/04-12-2026/01-passation-claude-05-decembre.md,
branche nect4r-main-passation-04dec-2026. SHA final communiqué après push et
comparaison distante. Les anciens worktrees/branches restent conservés.

## Preuves privées à conserver sur PC

Sous /home/lucied/.cache/rag3weaver-build/ :

- nect4r-main-narrow/ : journaux rouges/verts, captures et profils Chromium.
- archives/usage-alone-20261203-084456/ : première passe et relances officielles.
- archives/usage-alone-20261203-090044/ : seconde passe et disposition de retour.
- nect4r-main-usage/ : qualifications auteur et check_features exact9/9.
- nect4r-main-services/ et nect4r-main-keys/ : preuves des lots privés antérieurs.
- target-nect4r-main/ : target propre à la session ; préserver, ne pas réutiliser
  simultanément avec un autre propriétaire ni modifier un target d'autrui.

Ces bruts, profils, films éventuels et targets ne sont pas publiés dans Git.
Les manifestes seuls sont versionnés. Aucun reste de source non publié détecté
sur les worktrees vérifiés ; les preuves PC sont les copies canoniques à garder.
Aucune copie unique connue sur tablette. Ne rien recopier vers tablette.

## Commandes / verrous et première action utile

Aucune commande de build, test ou navigateur appartenant à cette session repérée
active lors du contrôle de pause. Pas de poste CPU/GPU détenu pour cette session
ni de service réel lancé par elle ; ne pas toucher aux verrous d'autrui ou au
pousseur partagé. La seule activité de sauvegarde est ce commit/push documentaire.

Après autorisation de reprise : lire cette passation puis le ticket Usage ;
relire sur luciepc queue.tsv/log.tsv/returned.tsv/landed.tsv, fetch origin/master
et vérifier les pins des correctifs ancre/carte réellement intégrés. Coordonner
avec ED la disposition du lecteur/L1. Si le blocage reste identique, conserver
Usage rendu sans rejeu et ne pas annoncer un déblocage fictif. La console étroite
est livrée : aucune relance de ses tests n'est nécessaire sans delta nouveau.
Les décisions commerciales, clés réelles et déploiement restent à Lucie.

## Addendum du 5 décembre — arrêt pour reprise Claude à 11 h

Observation postérieure à la sauvegarde5603cf37, issue de la dernière reprise
strictement en lecture : hostname LuciePC, origin/master fraîchement fetché,
Usage toujours rendu après le rouge du3décembre09:00:44. Présent returned.tsv,
absent queue.tsv et landed.tsv. Les commits edab01db21 (carte) et66efd990ed
(ancre) ne sont pas ancêtres de master ; seul ancienb1c4105c80 l'est. Aucun
nouveau déblocage prouvé pour la traduction, le lecteur ou L1. Aucun rejeu,
redépôt, build, test ou déploiement n'a suivi ce constat. Ne pas confondre
les trois témoins Usage verts avec un verdict global d'intégration.

Cette vérification est le seul résultat postérieur à l'index du4décembre de
cette session. Le5décembre, seule cette mise à jour documentaire est autorisée
pour l'arrêt ; aucun nouveau diagnostic produit. Les bruts privés et leurs
chemins restent ceux de la section Preuves privées à conserver sur PC. Rien
n'a été transféré à la tablette, supprimé ou publié hors des documents Git.
Les worktrees et les preuves restent en place. Aucune commande de projet
persistante ni verrou propre actif identifié lors du contrôle de pause.
Passation sur branche personnelle uniquement, aucune fusion ni mise en file.
Pause maintenue après push et vérification du HEAD distant ; reprise par Claude
sur consigne de Lucie ce samedi5décembre à11h (Europe/Paris).
