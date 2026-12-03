# Terminer le relais et construire la page « mon usage » de la ruche

- **État** : corrigé, page b1562b54bd2bd83558f320d9c23ad6ded98b0034 qualifiée ; publication atomique du code et de cette clôture
- **Famille** : produit
- **Gravité** : capacité manquante — le client de la ruche ne voit pas encore son usage nect4r dans l'IDE
- **Atteignable en service** : non, le relais est en file et la vue n'existe pas
- **Touche rag3weaver** : oui (`extension/rag3weaver/src/ide/nect4r_relay.rs` et la vue IDE)
- **Pour** : nect4r-main
- **Signalé par** : rapport `docs/nect4r-main/02-12-2026/01-rapport-de-la-session.md`, suite du lot « mon usage » décidé le 2 décembre

## Demande

Reprendre d'abord le lot existant `hive-usage-page` à sa tête publiée `506c0cd365c6c7cce7e8c8cc85f0645db954603f` :
vérifier le pousseur et le worktree, produire l'attestation `check_features` manquante sous `poste cpu`, puis le
déposer avec le témoin et la suite déclarés. Ne pas redéposer si une lecture fraîche montre qu'il est déjà en file ou
atterri.

Après atterrissage de **`hive-usage-page` et `ide-i18n-base`**, bâtir la vue `Usage.tsx` depuis une branche et un
worktree neufs tirés du master courant. Relier la page à `/ide/nect4r/me*` et à `/ide/nect4r/links`, respecter les
catalogues anglais/français et ajouter le témoin navigateur contre un faux nect4r. Les URLs absentes gardent le bouton
« bientôt » ; ne pas inventer le domaine, la recharge ou le lien d'information.

## Garde-fous et preuve

Le relais ne rend jamais la clé Customer et ne transforme jamais `nect4r_unavailable` en zéro. La page n'expose ni
revente, ni catalogue, ni clés d'équipe, ni trace. Les tests de la page doivent voir les réponses et refus attendus au
navigateur ; le push passe par le pousseur.

## Pour fermer

Le relais et la page sont chacun atterris avec leur preuve ; les dépendances sont citées et les URL commerciales
restent configurables.

## Reprise du 2 décembre, après le redépôt propre

Lecture de la passation `03-passation-a-codex.md`, de l'amorce nect4r-main dans
`04-amorces-quatre-sessions-neuves.md` et du rapport du 2 décembre, section « Reprendre ».

Contrôle sur luciepc après l'événement du pousseur du 2 décembre à 20:21:18 :

- `ide-i18n-base`, tête `b527f1e894ef6e260a4574a5c4898b939cd77649`, est encore en file.
- Le relais est désormais `hive-usage-page-clean`, tête
  `d85fd1219e1fc5688c9d0f063129cafbb0715e0d`, déposé à 19:44:52. Les deux refus de
  l'ancien dépôt à 19:35 concernaient le message de commit. Le diff du code du relais
  entre l'ancienne branche et la tête propre est vide.
- Les deux worktrees du rapport (le relais sous `02-12-2026-hive-usage-clean`) sont
  propres et aux têtes distantes attendues. Les attestations conservées par le pousseur
  commencent par ces SHA et `ARBRE propre`, et finissent par `CHECK_FEATURES VERT 8/8`.
- Aucune entrée pour ces lots dans `landed.tsv` ; ni tête ancêtre de `origin/master`,
  ni équivalence complète par `git cherry`. Aucun rouge de ces lots dans le journal.
  La boîte `pusher/inbox/nect4r-main.txt` ne contient que le rapport déjà poussé (PR 1147).
- Le pousseur n'est pas en pause et traite encore les lots précédents. Aucun rejeu,
  redépôt ou changement des lots en file n'est nécessaire.

Prochaine action : relire queue/log/landed et la boîte, puis confirmer les fusions et
leurs commits réellement présents sur master. La dépendance « hive-usage-page » de la
consigne initiale désigne maintenant le redépôt propre ci-dessus. `Usage.tsx` reste à
commencer seulement après les deux atterrissages, dans un nouveau worktree depuis le
master courant. Les décisions de domaine et de recharge réservées à Lucie restent en attente.


## Déblocage réel du lot B, 3 décembre

Queue/log/landed relus sur luciepc : train ide-i18n-base+1 VERT à00:51:31,
PR1201 et1202 MERGED vérifiées. I18n posé b3b8d64c7622cf1ef5349643551d32edc5587aca ;
relais posé c4f1da484aaff08ff23d6310ba44850144aa57c8. Ce dernier et son parent
sont ancêtres de origin/master ; les deux lignes landed relient les têtes
publiées b527f1e894 et d85fd1219e au train posé. Les fichiers i18n/nect4r_relay
ont été relus sur master. Aucune reprise d'une tête en file.

Nouveau worktree luciepc `~/git_workspaces/nect4r-main/03-12-2026-hive-usage-view`,
branche `hive-usage-view-03-12` depuis origin/master. Construire Usage.tsx et
les liens configurables de l'hôte ; témoins navigateur séparés contre faux
nect4r tiny_http et clé synthétique uniquement. Ne pas lire de clé réelle.
Les décisions commerciales de Lucie restent en attente ; liens absents sans
adresse inventée. Le privé nect4r Services a ses propres preuves/CI, indépendantes.


## Lot B réalisé et qualification

Source83bafebc2b, rapport `docs/nect4r-main/03-12-2026/03-page-usage-ruche.md`.
3 vrais navigateurs+3 tests liens verts sans ignoré, contrôles Node et bundle
verts. Red840b51cda9 observé avant implémentation. Liens absents/sûrs,
mode jour/tâche/mois, trial, erreurs et clé synthétique chez l'hôte prouvés.
Le détail paginé est explicitement partiel ; suite suivie au ticket
2026-12-03-usage-pagination-beyond-relay.md. Aucun contournement de whitelist,
aucune donnée remplacée par zéro. Attestation9 et pousseur restent requis.


## Code et clôture publiés dans le même arbre

Code qualifié : b1562b54bd2bd83558f320d9c23ad6ded98b0034, Native3/3 et liens3/3
sans ignoré, Node usage/i18n, bundle byte-à-byte et CHECK_FEATURES VERT9/9 sur
la tête propre. Les deux dépendances ont été livrées auparavant, PR1201/1202
vérifiées et présentes sur master.

La proposition de clôture docs héritait du code et a été classée Rust par le
pousseur ; elle n'a pas été déposée. Le code et ce déplacement sont regroupés
dans le même lot Rust hive-usage-view-03-12, avec nouvelle attestation exacte.
La clôture ne peut devenir visible sur master qu'avec le code, après le verdict
d'intégration du pousseur. Aucune garde supprimée, aucun lot voisin modifié.
Les attentes écrites plus haut sont les étapes historiques de la reprise.

Suite pagination explicite : docs/nect4r-main/tickets/2026-12-03-usage-pagination-beyond-relay.md,
toujours ouverte ; la vue signale le détail partiel. Défaut du lecteur
d'attributs multiligne du pousseur au ticket orchestration séparé, toujours
ouvert ; le lot garde de vrais tests navigateur, sans suppression de garde.
Aucun paiement, déploiement, donnée ou clé réelle. Les cibles commerciales
restent des réglages de Lucie, absents par défaut.


## Première passe Usage seul, 3 décembre 08:44:56

Source gelée `55e25c72cd7be6c82fe270a014617c92be7cf5c9`, reposée
`6fcb59d8dad802bd85be0a3055c09a1337b7e185` : navigateur **119 réussites, 1 échec, 0 ignoré**.
Les trois témoins Usage passent (navigateur.log lignes 458–460). L'échec est
`the_page_of_a_task_follows_its_teammate_and_answers_its_approval` :
`the card goes once answered`, carte encore visible après ACK (lignes 526–527).
Ce rouge n'est pas attribué à Usage.

Diagnostic Archi : branche `cx-archi-card-ack-03dec-r1`, tête qualifiée
`edab01db21`, ticket
`docs/rag3weaver-archi/tickets/2026-12-03-une-carte-accord-peut-rester-visible-apres-sa-reponse.md`.
Ce correctif séparé n'est ni repris ni déclaré livré ici.

Carte isolée verte trois fois ; disposition officielle du pousseur à 08:46:00 :
« reste en file », rouge instable, seconde passe. Repose suivante `06076909d9`
à 08:46:26 ; verdict non anticipé. Aucune nouvelle exécution ni redépôt manuel.
Bruts préservés sur luciepc dans `~/.cache/rag3weaver-build/archives/usage-alone-20261203-084456`,
inventaire SHA256 : [usage-first-pass-archive.json](../03-12-2026/usage-first-pass-archive.json).

Coordination ED : lecteur, diagnostic `9c65f6b07a`, branche
`cx-ed-design-reader-repose-diagnostic-r2`, ticket
`docs/orchestration/tickets/2026-12-02-lire-les-maquettes-dc.md`.
Union neuve `cx-ed-design-reader-union-r3` : préserver main.tsx/host.ts/ide.rs,
route et vue Usage, catalogue usage.*, flux/langue et bundle rebâti.
Aucun dépôt conflictuel ; attendre disposition/pin Usage ou dépendance explicite
compatible avec la procédure. L1 reste séparé.


### Changement officiel de disposition, 09:00:44

Seconde passe `06076909d9` : **119 réussites, 1 échec, 0 ignoré**.
Les trois Usage passent (lignes 460–462). Cette fois le seul échec est
`a_tasks_page_shows_its_mailbox_as_a_thread_and_the_editor_sends_an_instruction` :
`the anchored message lit`, dataset.lit non vrai sous 20 s (lignes 553–554).
Signature ancre distincte de la carte après ACK de la première passe ; aucune
attribution à Usage, aucune correction inférée de ce changement de signature.
Le pousseur a rendu la tête source : second rouge, sans rejeu ; entrée dans
returned.tsv, plus de parent de file utilisable, aucun atterrissage annoncé.
Bruts : `~/.cache/rag3weaver-build/archives/usage-alone-20261203-090044`,
[manifeste SHA256](../03-12-2026/usage-second-pass-archive.json).
ED informé : union lecteur `139390cd8254be77bba8ebd79bca30004f36a9ca`
conserve Usage, mais ne doit pas déposer indirectement ce lot rendu.
Aucune nouvelle exécution ni redépôt manuel ; reprise attend disposition autorisée.
