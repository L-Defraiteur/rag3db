# Passation t0w3r-main — pause du 4 décembre, reprise le 5 au matin

## État et périmètre

Pause demandée par Lucie pour le 4 décembre 2026. Vérifications et sauvegarde faites sur
luciepc exclusivement, sur `origin/master` à `d5beef3300d43ff3155ad9dcd2a75409dd3e7bda`.
Aucun nouveau travail produit, build, essai, appel payant ou rejeu lancé. Ce rapport seul
est poussé sur une branche de travail : aucune fusion, aucun dépôt dans la file du pousseur,
aucun commit ni changement de branche dans le principal de Lucie.

## Réalisé depuis le dernier état

Le dernier état est [le rapport du 3 décembre](../03-12-2026/03-etat-apres-reprise-desktop.md),
source `301d3ddb3595be9c4f6148605024b725da84648e`. Sa publication est confirmée dans
landed.tsv au commit `07757e59d8709ad23004205d992447beb6e4d418`, ancêtre du master relu.
Aucun changement produit ni WIP nouveau depuis ce rapport.

P0 reste livré et clos : PR1231, commit P0 `0470610d6b93d579c9ce9092fc8b742011a1199d`,
train `da818e1fdac2f87a9e27559a9f252a562e374294` ; suivi PR1233
`88bfee518aea18ba3efda6e864770b1fc37857a9` ; clôture PR1235
`b598e3a3e23f0bf6fa3b2abfd8c1d4396af03fa7`. La clôture est ancêtre du master vérifié.
[Ticket P0 fermé](../../tickets/closed/2026-12-02-p0-systemdreadnode-apres-le-releve.md).
Ne pas relancer une qualification identique de P0.

## Tests et limites

**Le 4 décembre pour cette passation : aucun test produit, build ou navigateur.**
Seulement lectures Git/états du pousseur, contrôles des worktrees et des références distantes,
et vérification de l'absence de processus propres par leurs cwd/exe. Pas de nouveau vert revendiqué.

Preuves antérieures conservées, non rejouées : auteur r4, 26 témoins ciblés verts, zéro ignoré,
features 9/9 sur `3149c57f54`. Seconde passe automatique da818e1fda : lib 3576 verts,
0 échec, 148 ignorés dans cette étape ; navigateur 117 verts, zéro échec/ignoré ;
e2e lectures 30 et code 36 verts, features 9/9 ; résumé VERT et zéro test non jugé.
Ces comptes ne sont pas un nouveau résultat du 4 décembre ni une preuve de résolution du rouge navigateur.

Le [suivi navigateur ED](../../everything-declarative/tickets/2026-11-07-des-tests-de-la-lib-rougissent-sous-charge.md)
reste distinct. Recherche porte le témoin, ED appuie le diagnostic page/flux ; aucune
réattribution ou correction nouvelle ici. Les trois verts isolés ne suppriment pas le brut.

## WIP, dépendances et opérations réservées

Aucun ticket ouvert attribué à t0w3r-main et débloqué n'avait été établi au dernier relevé.
Les trois tickets du dossier restent chez leurs propriétaires :
- [Secrets mal rangés](../tickets/2026-12-02-des-fichiers-de-secrets-mal-ranges.md) : Lucie ; aucun fichier ou droit de secrets touché.
- [Tests sous code seul](../tickets/2026-12-02-les-tests-code-seuls-demandent-le-moteur.md) : arbre principal ; pas de nouvelle compilation.
- [Retrait/redépôt du pousseur](../tickets/2026-12-02-un-lot-retire-pendant-son-train-atterrit-avec-son-ancienne-tete.md) : optimiseur ; aucun changement de file ou de pousseur.

Coffre : le [plan](../02-12-2026/04-l-admin-et-le-coffre.md) attend M1 puis M2 et la validation
de Lucie avant créations/déplacements. Le [ticket M1](../../memoire/tickets/2026-12-02-livrer-les-champs-secret-chiffres-et-le-refus-sans-cle.md)
relu conserve le retour de `7c36d9f41a1207b85edb0131d6bb830ed1dbfd5e` et ses diagnostics
ED/Archi ; aucun déblocage nouveau n'est déduit de cette passation. À revérifier à la reprise.
P1 : choix du dépôt de déclaration et relecture de Lucie non établis dans le dernier état t0w3r.
Pas de déclaration réelle, de clé, de migration, de service ou de déploiement engagé.

## Worktrees PC et sources sauvegardées

Les quatre worktrees ci-dessous sont propres (aucune modification suivie ou non ignorée
signalée par git status) ; leurs HEAD correspondent aux branches distantes canoniques,
vérifiées directement par git ls-remote. Les suffixes -pc sont des noms locaux de validation,
pas des commits inédits à publier. Aucun changement de ces anciens arbres n'est sauvegardé à nouveau.

| Chemin absolu PC | Branche locale ; branche distante canonique | SHA vérifié distant |
|---|---|---|
| `/home/lucied/git_workspaces/t0w3r/02-12-2026-p0-systemd-node-r2` | `t0w3r/02-12-2026-p0-systemd-node-r2-pc` ; `t0w3r/02-12-2026-p0-systemd-node-r2` | `0da61054234b0133a4808172e1ae734212d9ef93` |
| `/home/lucied/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r3` | `t0w3r/03-12-2026-p0-systemd-node-r3-pc` ; `t0w3r/03-12-2026-p0-systemd-node-r3` | `e284dafd8a5baf0d6d1ed492ae3b422c6cf8b00a` |
| `/home/lucied/git_workspaces/t0w3r/03-12-2026-p0-systemd-node-r4` | `t0w3r/03-12-2026-p0-systemd-node-r4-pc` ; `t0w3r/03-12-2026-p0-systemd-node-r4` | `3149c57f545e7063a01df7da1025e67459df4230` |
| `/home/lucied/git_workspaces/t0w3r/03-12-2026-resume-status` | `t0w3r/03-12-2026-resume-status` | `301d3ddb3595be9c4f6148605024b725da84648e` |

Le présent rapport :
`/home/lucied/git_workspaces/t0w3r/04-12-2026-passation/docs/t0w3r/04-12-2026/01-passation-pour-le-5-decembre.md`,
branche `t0w3r/04-12-2026-passation`. Le SHA exact poussé est communiqué dans l'accusé de pause
après vérification distante ; il est le HEAD de cette branche documentaire.

## Preuves locales à garder hors Git

Sous `/home/lucied/.cache/rag3weaver-build/archives/`, dossiers présents au relevé :
- `t0w3r-p0-systemd-node-r2-red-20261203-012240/` ;
- `t0w3r-p0-systemd-node-r3-conflict-20261203-083030/`, dont reproduction et preuve README ;
- `t0w3r-p0-systemd-node-r3-e284dafd8a/` ;
- `t0w3r-p0-systemd-node-r4-3149c57f54/` ;
- `t0w3r-p0-r4-browser-20261203-093702/` ;
- `t0w3r-p0-r4-landed-20261203-095624/`.

Garder également `/home/lucied/.cache/rag3weaver-build/journaux-t0w3r/`, dont
`reprise-desktop-20261203/`, et le target de session
`/home/lucied/.cache/rag3weaver-build/target-t0w3r` s'il est encore présent.
Les manifestes SHA256SUMS ont été vérifiés lors des archivages ; pas de nouveau test ou
réempreinte globale des archives le 4 décembre. Aucun brut, target, vidéo, donnée privée,
secret ou travail d'autrui n'est ajouté au commit de passation.

## Commandes, verrous et première action le 5 au matin

Au relevé : poste CPU/mesure/GPU libre (0/4 lourds), verrou poste push libre.
Le scan cwd/exe des processus de l'utilisateur ne trouve aucun processus dans les quatre
worktrees ci-dessus ni dans le target t0w3r. Ce relevé est limité à ce périmètre ; il
n'affirme pas l'arrêt des services partagés ou des processus d'autres sessions.
Aucune commande longue propre à arrêter ; aucun équipier lancé par cette session.
Les worktrees et preuves sont conservés sans nettoyage.

Première action utile : lire ce rapport et le dernier master, puis queue/log/returned/landed
sur PC ; vérifier auprès du ticket mémoire l'atterrissage réel de M1/M2 et les validations
réservées à Lucie. Si rien n'est débloqué, conserver cet état ; ne pas rejouer P0 ni les
passes des autres propriétaires. Ne reprendre un travail produit qu'après levée de la pause.

**Pause du 4 décembre : active après cette sauvegarde. Aucun nouveau travail après l'accusé.**
