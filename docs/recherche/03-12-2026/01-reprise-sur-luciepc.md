# Reprise Recherche exclusivement sur luciepc — 3 décembre 2026

Ordre Lucie : arrêt des travaux sur lucie-tablette, sauvegarde puis travail
uniquement sur luciepc. Aucun nouveau run, archive, build ou transfert de preuve
vers la tablette dans cette bascule. Aucun worktree/fichier personnel supprimé.
Depuis cet ordre, toutes les commandes de projet ci-dessous ont été exécutées
par SSH sur PC ; aucune commande de projet locale tablette pour la reprise.

## Pins publiés et état de sauvegarde

Dernier suivi avant bascule : recherche/reprise-02dec-2026,
59d33148e4ac42753ea553aab91f4afc0530b703, égal au HEAD distant vérifié depuis PC.
Source lot schedules-per-account :1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9,
égal au HEAD distant ; pas de modification de la source à la bascule.
Aucun WIP produit/doc non commité connu dans le travail de cette session ;
toutes ses dernières écritures avaient été commitées/poussées. Pas d'affirmation
sur les travaux privés ou fichiers personnels d'autres sessions, non inspectés.
Aucune modification non publiable identifiée à déplacer ; si une telle pièce
est signalée, la préserver en privé sur PC, jamais la publier par défaut.

## Chemins de reprise PC

- Suivi documentaire : /home/lucied/git_workspaces/recherche/03-12-2026-reprise-pc,
  branche recherche/reprise-pc-03dec-2026, créée sur le pin59d33148e4 ci-dessus.
  Le commit de la présente page est le nouveau pin à reprendre, vérifié contre
  origin après push ; il est transmis dans le fil de la session.
- Source qualifiée préservée :
  /home/lucied/git_workspaces/recherche/03-12-2026-schedules-per-account,
  HEAD DÉTACHÉ1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9, status propre,
  sous-module codeparsers82df8c08f833fb6fe4a1362dfba7c7288bc7c27f.
  Ne pas y changer la tête figée : nouveau travail de code sur branche/WT PC
  propre après identification de la base corrigée compatible.
- Target de session existant : /home/lucied/.cache/rag3weaver-build/target-recherche,
  PC seulement ; aucune création, reprise, purge ou réadoption dans ce transfert.
- Journaux d'auteur : /home/lucied/.cache/rag3weaver-build/recherche/.
  Aucun film créé dans ce lot par Recherche ; tout film futur de projet doit
  être produit sur PC, avec ses ressources et autorisations propres.

## Preuves conservées sur PC, pas de copie unique connue sur tablette

Les trois archives PC ont été retrouvées et leurs manifestes réempreintés
sans écart, sans nouvelle archive ni copie de preuve vers tablette :

| Dossier sous /home/lucied/.cache/rag3weaver-build/recherche/ | SHA256 manifeste |
|---|---|
| proofs-schedules-browser-20261203-054453 | 5b9f9e73e45a126be3a3c248fa6c9329ff20d52d3f348fc5bffbff4d65e6cf8e |
| proofs-schedules-browser-20261203-train-060235 | c4212aa0973fb877666d8dea1c07c8d4c93b07d3bc2c538c1a0d9a9045a4eeb8 |
| proofs-schedules-browser-20261203-isolated-061814 | baf8614a9d68705c97fd3ff7d4116d4943040de7f3a8d28f2e8d85994e0f3dfb |

Leurs anciennes copies tablette venaient de ces archives PC : aucune n'est
la seule copie connue. Tous les rapports et tickets de cette session sont
publiés dans Git. Aucun inventaire global des fichiers personnels tablette
n'a été entrepris ; aucune unicité inconnue ne peut en être déduite.

## État fonctionnel à préserver

Lot recherche-schedules-per-account rendu au second rouge le3déc06:18:14,
sorti de file, non intégré. Train23e415114/3/0 et isolé378b2755ab116/1/0
restent distincts ; suivi détaillé dans le rapport Recherche02-12/02.
Ancre ED et préconditions navigation TTY/CP restent des tickets distincts ;
focus non monté porté par le ticket Recherche/Archi23nov. L'occurrence Embar
07:20:35 est une transmission owner, pas un réempreintage Recherche inventé.
Préfixe d'archive Embar transmis depuis :
/home/lucied/.cache/rag3weaver-build/archives/emb-lexical-browser-isolated-20261203-072035/manifest.json,
SHA47b820831d3823e70500ec9831e21d1818c3411d867af2ac0d22b940c7785341.

Aucun redépôt identique, rejeu, correction UI, archive supplémentaire, build,
service, processus, target ou file modifié dans la bascule. Attendre la base
corrigée compatible et sa qualification exacte dans le périmètre autorisé.
Les gestes réservés à Lucie restent réservés. La bascule PC n'est aucun GO
implicite d'exécution ou d'intégration. Les futurs builds/tests passent sur PC
par poste CPU/GPU selon leur ressource, timeout, plafond et preuve appropriés.

## Reprise après levée de pause depuis l'app — 3 décembre

Commande de reprise effectivement jouée sur PC : fetch origin master et des
branches de reprise/source, lecture de queue/log/landed.tsv, status des deux
WT, puis inspection RO de useAnchor dans le master fraîchement fetché.
Aucun run, build, test, archive, transfert de preuve ou dépôt dans cette reprise.

Résultats précis :

- origin/master = ae0c379e21f1895c1f58032ba5c178e8f959b489 ;
- suivi PC090069fa3d propre, égal à sa branche publiée avant cette note ;
- source1b5c2830ab6326f5ed9ed58d5a9c74a58cc53fd9 inchangée et propre ;
- queue.tsv vide (en-tête seulement), aucun nouveau dépôt de notre lot ;
- dernier verdict Recherche inchangé : retour rouge06:18:14, pas de landed enfant.

La dépendance navigateur du lot le plus avancé n'est PAS satisfaite.
Master porte encore ui/ide/src/views/Thread.tsx::useAnchor avec
setTimeout(go,150), retour si l'id manque, écouteur hashchange ; il n'observe
pas l'arrivée ultérieure du nœud. Ce constat est une lecture de source, pas
une nouvelle mesure ni une démonstration de la cause fine de tous les refus.
Branche ED publiée cx-ed-anchor-arrival-r1 =
66efd990ed14e230e374a9b189070d57d445e54e ; branche de preuves publiée
cx-ed-anchor-arrival-proofs-r1 =0a3416325b8772a688088793101f5f51830c5ffc.
Aucune entrée anchor/ancre de landed ne qualifie ce correctif sur master.

Suite : intégration effective de la correction ED et identification d'une base
compatible, en gardant PRETE et le nonmontage du champ comme sujets séparés
avec TTY/CP et Recherche. Les verts propres à ED ne sont pas ceux du lot
rendez-vous. Aucun redépôt identique ni changement d'un lot d'autrui. Après
satisfaction des dépendances seulement : nouveau WT/branche PC si repose,
qualification exacte fraîche et procédure actuelle du pousseur. Ne pas
réutiliser comme nouvelle attestation les anciens F8/22/27 sur1b5c.

La levée de pause autorise la reprise du périmètre, pas les gestes réservés
à Lucie. Les preuves restent sur PC et l'état bloqué est consigné au lieu
de consommer une passe identique. Aucune modification non publiée connue.
