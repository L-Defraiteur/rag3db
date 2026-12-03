# Reprise, preuves et dépôt de SystemdReadNode, 2 décembre 2026

**Mise à jour du 3 décembre :** r2 a été rendu rouge en lib, puis r3 avant tests pour
conflit README à 08:30:30. Le dépôt ci-dessous est historique, pas une intégration.
Le [portage r4](../03-12-2026/02-portage-systemdreadnode-r4.md) conserve les preuves et les apports amont.

## Périmètre et lectures

Reprise de t0w3r-main au départ donné par Lucie : passation d'orchestration `03`, amorce `04`
(section t0w3r-main), rapport `07` (section Reprendre et tickets), plan P0, procédure de push
et knowledge dump d'orchestration du 11 novembre (seul fichier portant ce nom).

Ticket pris : [`SystemdReadNode`](../../tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md).
Les opérations du coffre, des clés et de l'hébergement réservées à Lucie restent en attente.

## Dépendance et poste

Lecture de queue/log/landed à luciepc : `t0w3r-p0-systemd-read` a atterri par la PR 1156,
commit de fusion `405edf58af85e12a70112b8a69e3ccbbf17ae0af` (PR confirmée `MERGED`
par `gh` à luciepc), ancêtre d'origin/master. Le commit de train consigné par le pousseur
est `f3dccedcdd8566b73a4adfdc4bc29d5194d7246a`, également ancêtre de master.
Le diff des fichiers `src/infra/` entre la tête déposée `53cab2d08f` et master est vide.
Le worktree préparé est propre, à la base `a021b3b0a0` ; il inclut donc cette dépendance.
Aucun lot déjà déposé n'est repris ni modifié.

Le train étranger `film-2+1` a un rouge de lib le 2 décembre à 20:05, puis une bissection :
`film-2` est vert et posé, et le pousseur consigne le témoin instable de worktrees pour
`check-features-nect4r`. Ce train reste à son propriétaire ; aucun rejeu lancé ici.
La boîte `pusher/inbox/t0w3r-main.txt` est absente lors de la reprise.

## Témoins et diagnostics

- `8b9794cd45` : trois témoins P0 et une entrée d'observation provisoire qui rend une erreur explicite.
- `d1137be89d` : témoins supplémentaires de registre, garde absente, configuration injectée et lecture en échec.
- Le premier lancement est refusé avant exécution : `courant` désigne une lib antérieure à celle des passes.
  La lib exigée par `poste` est
  `rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.
- Le lancement sous `code` seul échoue à compiler cinq tests existants de `code.rs` :
  ticket `docs/t0w3r/tickets/2026-12-02-les-tests-code-seuls-demandent-le-moteur.md` (sur la branche Rust en file).
  Ce résultat n'est pas un rouge fonctionnel de P0.
- Le lancement corrigé sur `d1137be89d`, sous `rag3db-native,code`, donne quatre échecs
  fonctionnels : trois observations non implémentées et le registre absent, deux succès, aucun ignoré.
  Journal : `node-red-d1137be89d.log`.
- Implémentation poussée à `98b48c3d7d`, après lecture de ces échecs.
- Sur `34da4a35f0`, 16 témoins d'infra verts, un rouge : le parseur de lignes conserve
  les échappements des quotes imbriquées de la commande distante. Journal `node-green-34da4a35f0.log`.
  Aucun ignoré, arrêt avant attestation. La correction compose les primitives existantes :
  `Commande` porte l'argv SSH ; `Garde::autoriser` rend le permis et `executer` le consomme.
  Aucun shell local ni relecture de quotes n'intervient. Le correctif conserve garde et bac à sable.
- Sur `0da61054234b0133a4808172e1ae734212d9ef93`, 17/17 témoins infra et 1/1 contrôle
  du registre sont verts, aucun ignoré. Journal `node-green-0da6105423.log`.
  Attestation `CHECK_FEATURES VERT 8/8` sur cette même tête propre,
  journal `node-features-0da6105423.log`.

## Contrat retenu pour le nœud

Le nœud enregistré sera `DryRun::Play`. Chaque commande SSH est construite par le nœud,
contrôlée par la garde existante, bornée en temps et en sortie, annulée avec le run.
Pas de commande fournie librement par la configuration.
La propriété `Environment` n'est pas demandée et aucun fichier d'environnement n'est ouvert.
Les noms de variables fournis dans la déclaration restent identifiés comme déclarés,
sans inventer une découverte de noms dans un fichier que le nœud n'a pas lu.
Les lectures de métadonnées et les sondes doivent rendre leurs échecs explicitement.

## Reprendre

- Tablette : `~/git_workspaces/t0w3r/02-12-2026-p0-systemd-node-r2`, branche
  `t0w3r/02-12-2026-p0-systemd-node-r2` (chaque commit poussé).
- luciepc : même chemin, branche locale `t0w3r/02-12-2026-p0-systemd-node-r2-pc`,
  copie de validation sur SHA figé ; ne pas la modifier pendant une validation.
- Target de session à luciepc : `~/.cache/rag3weaver-build/target-t0w3r`.
- Journaux : `~/.cache/rag3weaver-build/journaux-t0w3r/node-red-*.log`.
- Après le rouge fonctionnel et le correctif : rejouer les témoins verts et les contrôles requis,
  attester la tête exacte avec `check_features`, puis déposer au pousseur. Ne pas fermer le
  ticket avant atterrissage réel.

## Limites de cette validation

Les observations fonctionnelles utilisent les fixtures factices ; le refus de la garde est exercé
par le vrai nœud enregistré. Aucune observation réelle ni pose d'unité n'a été effectuée sur luciepc.
La sonde rend le code HTTP de `/sante`, pas l'identité contenue dans son corps.
Les chemins de bibliothèques proviennent des mappings du processus ; leur `file_digest`
est celui du fichier présent à ce chemin. Le digest du binaire porte sur `/proc/<pid>/exe`.
Les arguments de démarrage et les valeurs d'environnement sont omis.

Le suivi documentaire vit dans un lot séparé, worktree
`~/git_workspaces/t0w3r/02-12-2026-p0-systemd-node-followup`, branche `t0w3r/02-12-2026-p0-systemd-node-followup-2`,
pour ne pas changer la tête Rust attestée. Le ticket reste ouvert jusqu'à atterrissage réel.

## Dépôt au pousseur

Lot Rust `t0w3r-p0-systemd-node-r2`, tête `0da61054234b0133a4808172e1ae734212d9ef93`,
déposé avec l'attestation exacte et le témoin
`a_user_unit_is_observed_with_its_drop_ins_and_binary_digest` (suite `lib`, aucune suite
supplémentaire imposée par les chemins touchés). Le pousseur annonce 21 lots en file au dépôt.
Ce dépôt n'est pas une fusion : le ticket reste ouvert jusqu'au verdict et à l'atterrissage réel.

Ce rapport est un lot docs indépendant depuis master : il ne modifie aucun fichier ajouté ou
modifié par le lot Rust en attente. Il peut donc rendre compte de la validation sans attendre
son intégration ni refaire une attestation du code pour une mise à jour documentaire.
Le ticket du jeu `code` seul est dans la branche Rust en file, pas encore sur master.

Après atterrissage : lire queue/log/landed et la boîte `t0w3r-main`, confirmer la PR fusionnée,
le commit posé ancêtre de master et le diff réel du nœud. Fermer alors le ticket existant avec
sa preuve dans un lot docs neuf ; aucune déclaration P1 ni modification d'hôte sans les décisions de Lucie.


## Suivi du 3 décembre : échec navigateur à 09:37

À la demande de Lucie, conservation sans aucun rejeu manuel. Le lot r4 reste en file :
le journal à 09:38:53 annonce « rouge instable, seul dans son train, vert seul ×3 ».
La reprise automatique à 09:39:01 l'associe à `banc-magasin-temoin-1-03dec` ; repose
`da818e1fda` à 09:39:06 sur `b0ca44922d`. Son verdict n'est pas anticipé ici.
La tête r4 `3149c57f54` reste inchangée, pas de retrait ni de redépôt.

Passe conservée : `pusher-20261203-092025-001-t0w3r-p0-systemd-node-r4`,
SHA reposé `4dfbd27d20`, moteur `2589c50f6`. À 09:37:02, étape navigateur :
116 verts, un rouge, aucun ignoré, 110,03s. Le seul échec est
`daemon_host::chat::tests::le_chat_se_mene_et_s_arrete_dans_la_page`, à navigateur.rs:655.
L'attente composée (document neuf/chargé, #model attendu et #lien « flux : ouvert »)
reste fausse en 20s, dont 20s de calme. La page est rendue avec le modèle visible,
le document est complete, app.js et les deux lectures chat répondent 200 ; rien en vol,
aucune erreur. Le journal ne sépare pas les valeurs des deux termes du prédicat et ne
relève pas le statut interne du worker : la cause précise n'est pas établie.

Les trois relances AUTOMATIQUES sur le même commit sont conservées :
1/0/0 chacune, 17,40s / 17,41s / 17,40s. Ces verts ne suppriment pas le rouge et
n'établissent ni une cause de charge ni l'absence d'effet indirect du lot P0.

Archive PC : `~/.cache/rag3weaver-build/archives/t0w3r-p0-r4-browser-20261203-093702/`.
Copie complète de la passe terminée, des trois dossiers relance et de leurs sorties,
sortie/peak de passe, boîte t0w3r-main et snapshots queue/log/returned/landed.
SHA256SUMS vérifié pour chacun des 29 fichiers ; originaux conservés. Les journaux
encore écrits par la seconde passe ne sont pas présentés comme une archive achevée.

Rattachement au [suivi ED des instabilités de lib/navigateur](../../everything-declarative/tickets/2026-11-07-des-tests-de-la-lib-rougissent-sous-charge.md),
qui porte déjà ce témoin. La signature est DISTINCTE des anciens tickets fermés de page
vide/app.js absent, et du tour lent ou de la relecture tardive. Aucun de ces correctifs
n'est déclaré régressé par simple égalité de nom du témoin.
Le recoupement existant du ticket archi sur le focus documente recherche comme porteur
du témoin, ED en appui sur main/host/worker. Cette note conserve ces rôles, sans prétendre
à une réattribution ou à une prise en charge nouvelle déjà confirmée.
Pas de test, build, navigateur, correction produit ni opération de service déclenché ici.
