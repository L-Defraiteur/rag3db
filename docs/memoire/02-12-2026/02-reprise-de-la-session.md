# Reprise mémoire, 2 décembre 2026

Départ donné par Lucie aux sessions. Lecture de
`docs/orchestration/02-12-2026/03-passation-a-codex.md` sur origin/master et du
rapport mémoire du jour, section **Reprendre**, tickets et ordre des lots.
Cette reprise remplace le STOP du 17 novembre pour les travaux autorisés ; les
opérations réservées à Lucie demeurent en attente.

## Premier lot : le tour écrit avant le signal dense

Ticket repris : `2026-11-23-un-tour-ecrit-avant-le-signal-dense-n-a-pas-de-vecteur`.
Le rapport mémoire (PR1150, c3c5cb38d426ece9c29fdb98dfdb841aee80597f) et le
garde FTS après redémarrage (PR1129, 745ae097e4613984eb5cbafa25e2082bc2ed5375)
sont dans landed.tsv et ancêtres du master relu. Le backfill n'est ni en file ni
dans landed.tsv ; l'ancien dépôt refusé pour un identifiant français a bien été
retiré, il n'autorise aucun doublon de dépôt.

Source conservée propre : `cx-memoire-turn-backfill-r2`,
`d6990b6ec593f6257126b3fbcb753571222b6ba2`. Les journaux PC confirment les suites
mémoire, l'attestation8/8 et la seconde lib entière verte3481/0 sur cette tête.
Les anciens rouges sous charge et les deux rouges du témoin restent conservés.

Master ayant avancé, les deux commits du lot sont reposés sous un nom neuf :
`cx-memoire-turn-backfill-r3`, tête
`583d804e2f259dea27e4831d6d2bd65d009258e9`, poussée. Base
`5985fe9e57` ; seul conflit dans `docs/nouveautes.md`, résolu en conservant toutes
les entrées de master et celle du lot. Range-diff : témoin identique ; code du
correctif identique ; seules les références documentaires et la position de la
nouveauté changent. Le nom anglais du helper est `note_the_debt_of_the_entity`.

Worktree local : `~/git_workspaces/memoire/02-12-2026-turn-backfill-r3`.
PC : `~/git_workspaces/rag3db-p1r-96`, propre avant changement de tête, sans
processus attribuable au WT/target dans le relevé préalable. Aucun reset/clean,
aucune suppression : checkout détaché de la tête publiée et sous-module à jour.
Target conservé : `~/.cache/rag3weaver-build/target-96-4ad3`, propriétaire exact
du crate du WT96. Lib épinglée lue dans lib-des-passes :
`rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF`.

## Validation de la tête reposée : en cours, aucun vert anticipé

Contrôleur privé PC PID3368653 au démarrage, sous timeout extérieur150min.
Racine `~/.cache/rag3weaver-build/cx-memoire-backfill-r3-02dec/` : script
`validate.sh`, `controller.log`, `status.log`, puis journaux de chaque phase.
La première phase attendait encore la place CPU au dernier relevé de rédaction.
Chaque phase prend **poste cpu**,32G/swap0/HIGH0, quota500%, j8 et son timeout.
Ordre : check_features50min, e2e_archiviste, e2e_memoire_modele, e2e_code_sync,
e2e_lectures, e2e_demon_hote, puis lib entière sous jeu large,60min par phase.
`e2e_code_sync` est exigée par `tools/poste/required_suites.txt` pour catalog.rs.
Le script s'arrête au premier rouge ; diagnostic avant tout rejeu.

Services locaux7878/7879 constatés à l'écoute, sans démarrage ou remplacement
de service. Aucun accès aux clés, .env ou .vault. Aucune opération GPU directe.
Ni les résultats de r2 ni une étape START ne valent attestation de r3.

## Suite et Reprendre

1. Lire status.log et le journal de la phase courante sur PC. Si rouge, conserver
   les bruts et établir la cause avant changement/rejeu ; si COMPLETED, contrôler
   résumés réels, tête, arbre et attestation exacte.
2. Relire queue/log/landed avant dépôt du lot memoire-turn-backfill ; déposer au
   pousseur avec CHECK_FEATURES_LOG exact. Ne pas pousser directement sur master.
   Le pousseur fait sa passe sur le master du moment ; son poussé se vérifie par
   landed, PR fusionnée et ascendance Git.
3. Ensuite M1 Secret, selon le ticket
   `../tickets/2026-12-02-livrer-les-champs-secret-chiffres-et-le-refus-sans-cle.md`.
   Pas de code M1 ni de lecture de vraie clé dans cette reprise documentaire.

Le worktree du présent rapport est distinct :
`~/git_workspaces/memoire/02-12-2026-reprise`, branche
`cx-memoire-reprise-02dec-2026-r1`. Il ne modifie pas la tête soumise aux tests.
Les gestes de sécurité, saisies/imports de clés et décisions listées chez Lucie
dans le rapport d'orchestration restent à elle.

## Relais de dépôt conditionnel

Le script privé PC `enqueue-after-validation.sh` dans la même racine de preuves
attend la fin du contrôleur (PID3697323 au démarrage). Il ne rejoue rien. Seuls
COMPLETED sur la tête583d, toutes les phases PASS, les résumés réels avec tests
passés et0échec, l'attestation8/8 exacte, l'arbre propre et la tête distante
inchangée permettent un enqueue. Il refuse un identifiant déjà dans queue ou
landed. Logs `enqueue.log` et `enqueue.pid`, timeout extérieur151min.
Le premier STOP rouge arrête aussi le relais, sans dépôt ; diagnostic nécessaire
avant reprise. Un enqueue réussi n'est pas une fusion et n'est pas annoncé
comme tel : queue/log/landed et l'ascendance du commit restent à vérifier.

Le premier push de cette documentation a été refusé par GitHub avec « failed »
sans autre motif ; branche distante absente vérifiée, puis push normal réussi,
sans force. Aucun rouge de validation produit n'a été rejoué à cette occasion.
