# Lot B Ruche : Mon usage après les deux dépendances

## Déblocage et lecture

Passation/amorce/rapport du2décembre et ticket parent relus. Sur luciepc,
queue/log/landed puis PR1201 et1202 MERGED vérifiés. I18n posé b3b8d64c7622cf1ef5349643551d32edc5587aca,
relais posé c4f1da484aaff08ff23d6310ba44850144aa57c8 ; tous deux présents sur
origin/master. Les têtes originales b527f1e894 et d85fd1219e sont bien reliées
par landed au train poussé. Aucun Usage.tsx avant cette vérification effective.

Worktree neuf luciepc `~/git_workspaces/nect4r-main/03-12-2026-hive-usage-view`,
branche `hive-usage-view-03-12` depuis origin/master. Les worktrees des lots
précédents et les autres sessions sont préservés. Un seul target de session :
`~/.cache/rag3weaver-build/target-nect4r-main`, sous poste cpu32G pour Rust,
poste cpu8G pour le bundle. Config/data/state/cache des tests isolés, magasin
de lib explicitement absolu pour ne pas déplacer son choix via XDG_CACHE_HOME.

## Réalisation et limites

Page `/ide/usage` accessible par l'onglet My usage/Mon usage, montants Customer
et détail jour/tâche/mois ; liens optionnels sûrs fournis par l'hôte, jamais une
adresse commerciale inventée. Clé uniquement côté hôte. Incomplet, indisponible
ou refusé ne devient pas zéro. Les instantanés sont liés au mois/groupe demandé.

Le contrat autonome et les preuves sont dans
`extension/rag3weaver/docs/03-decembre-2026-mon-usage/01-page-usage.md`.
La pagination au-delà de month/group_by n'est pas autorisée par le relais
initial : le détail partiel est signalé, ticket de suite
`2026-12-03-usage-pagination-beyond-relay.md`, sans contournement du contrat.

## Qualification

Source comportementale83bafebc2b3be3c8544a3a665b33d1bc010352b9 :3 navigateurs
et3 tests de liens verts, aucun ignoré ; Node usage/i18n et bundle --check verts.
Source840b51cda9 avait vu3 échecs navigateur et1 positif de liens en rouge,
contrôles absence/URL non sûre déjà verts. Le refus initial de compilation du
squelette unused est gardé à part, jamais compté comme rouge de fonctionnalité.
Tous les témoins ont été poussés avant leur exécution, puis les correctifs
avant le vert. Les bruts sont sous ~/.cache/rag3weaver-build/nect4r-main-usage/.
L'attestation actuelle comprend9 jeux, dont nect4r, et non les8 du rapport ancien.
Dépôt au pousseur après attestation exacte ; intégration non anticipée.

La console privée Services est indépendante : PR44c8449cd et clôturePR45
1c35234b9dbd5c0b6ad88311b7c5d9f6ecbc4fd3 fusionnées après deux CI vertes,
arbres identiques aux merges testés. Aucun lien entre ces fusions et le
déblocage Ruche, établi séparément ci-dessus. Aucun déploiement ni clé réelle.
Les décisions de domaine et recharge réservées à Lucie restent en attente.


## Premier dépôt refusé, cause lue avant reprise

Attestation3491f2dc9c VERT9/9, arbre propre ; le dépôt refuse pourtant le vrai
#[test] dont cfg_attr a été étalé par rustfmt. Lecture de witness_check : son
parcours AWK s'arrête au milieu de l'attribut et perd #[test]. Ticket séparé
`docs/orchestration/tickets/2026-12-03-pusher-rejects-multiline-test-attributes.md`.
Le lot remet uniquement cfg_attr sur une ligne, sans changer ses conditions,
son corps ou sa suite navigateur. Les preuves et l'attestation seront rejouées
sur cette tête ; aucun reclassement de suite ou contournement de garde.


## Dépôt accepté et clôture préparée par dépendance

Tête b1562b54bd2bd83558f320d9c23ad6ded98b0034 : CHECK_FEATURES VERT9/9,
arbre propre. Le ticket de garde avait d'abord reçu une Famille non admise ;
la convention lue ne permet que moteur/produit, champ corrigé puis check_tickets
939/939. Aucun rouge de fonctionnalité masqué par cette correction documentaire.
Le nouveau dépôt est accepté à01:44:21, témoin et suite navigateur exacts.
Les3tests ont aussi été reconnus par la sélection de temoins_navigateur.sh.

Le candidat docs de clôture hérite du code : la garde de type lit toute la
branche depuis master et le classe Rust, à raison. Ce candidat n'est pas
entré en file. Avant toute prise du lot de code et sans enfant en file, seule
notre entrée a été retirée. Code et clôture sont regroupés par avance rapide
(pas de rebase ni force) dans un seul lot Rust, pour une publication atomique
et une seule passe d'intégration. Aucune modification du corps des tests ou
du runtime dans ce regroupement ; les3+3preuves restent celles du code qualifié.
Une nouvelle attestation exacte est requise et sera fournie au redépôt.

Ne pas modifier le lot une fois repris en file ; lire queue/log/landed, PR et
ancêtre master avant d'annoncer l'intégration. Le source et les preuves sont
conservés. Ce rapport ne préjuge pas du SHA de repose ou du verdict du pousseur.
La pagination et la garde multiligne gardent leurs tickets ouverts.
