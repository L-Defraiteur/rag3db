# Démarrage des quatre sessions neuves — 2 décembre 2026

À Lucie : tu as ouvert quatre fenêtres Claude vides — `t0w3r-main`, `t0w3r-2`, `nect4r-main` et `nect4r-2`. Cette page
leur donne leur périmètre et leur premier message à coller. Les rapports du soir restent la source de détail ; cette
page transforme leurs « Reprendre » en consignes de démarrage et évite de refaire un lot déjà déposé.

Le fait que Lucie ait rouvert ces sessions après la pause générale l'emporte sur la consigne de pause écrite plus tôt
le 2 décembre. Les fenêtres sont neuves, mais les worktrees et les lots en file, eux, ne le sont pas.

## Avant chaque reprise

1. Lire `AGENTS.md`, `docs/README.md`, `docs/procedures/push-d-un-lot.md`, puis le rapport indiqué ci-dessous.
2. À luciepc, relire **à l'instant de la reprise** `pusher/queue.tsv`, `log.tsv`, `landed.tsv` et la boîte de la
   session. L'instantané plus bas date du 2 décembre à 19 h 17, heure de Paris ; le pousseur n'était pas en pause.
3. Vérifier le SHA distant, l'état du worktree et le master concerné avant de reprendre. Une tête en file n'est pas
   encore atterrie ; un nom dans `landed.tsv` doit être confirmé par la branche réellement fusionnée.
4. Réutiliser le ticket existant ou celui ouvert ci-dessous. Ne pas créer un second lot pour une tâche déjà en file.
   Un test ou bâti lourd passe par `poste` et le périmètre prévu par le dépôt ; `gh` se lance depuis luciepc.

## t0w3r-main — construire P0 après le lot de lecture

**Référence :** [`rapport t0w3r-main`](../../t0w3r/02-12-2026/07-rapport-de-la-session.md), phase 0 dans
[`02-la-phase-0-nous-d-abord.md`](../../t0w3r/02-12-2026/02-la-phase-0-nous-d-abord.md).

Au dernier relevé, `t0w3r-p0-systemd-read` était encore en file, tête
`53cab2d08fdea04fe5a89905919007faa2ca2a4b`. Il fournit les parseurs purs ; le lot suivant, `SystemdReadNode`, n'a
pas commencé. Le ticket de ce lot est
[`P0 SystemdReadNode`](../../t0w3r/tickets/2026-12-02-p0-systemdreadnode-apres-le-releve.md).

**Premier travail :** vérifier le verdict du lot de lecture et lire son diff posé. S'il n'est pas atterri, ne code pas
le nœud et ne redépose pas les parseurs. Prépare seulement la reprise à partir des contrats de la phase 0. Après
atterrissage confirmé, crée un worktree/une branche neufs depuis `origin/master`, puis implémente le nœud en rouge
d'abord, avec les tests nommés dans le plan.

**Message à coller dans `t0w3r-main` :**

> Tu reprends t0w3r-main. Commence par lire `docs/orchestration/02-12-2026/04-amorces-quatre-sessions-neuves.md`, puis
> le rapport t0w3r-main et la phase 0. Vérifie maintenant l'état de `t0w3r-p0-systemd-read`
> (`53cab2d08fdea04fe5a89905919007faa2ca2a4b`) dans la file et sur master. S'il n'est pas fusionné, ne démarre pas
> `SystemdReadNode` et ne retouche pas le lot en file ; résume le contrat/tests attendus et attends son atterrissage.
> S'il est fusionné, vérifie le SHA posé, puis prends le ticket `docs/t0w3r/tickets/2026-12-02-p0-systemdreadnode-apres-le-releve.md`
> et démarre le nœud dans un worktree neuf depuis master. Secret par défaut : aucune valeur d'environnement ne doit
> être lue ou rendue, seuls les noms autorisés. Rouge d'abord, puis vert, pousseur pour le dépôt. Ne touche à aucun
> secret ni décision qui attend Lucie.

## t0w3r-2 — site, puis entrée publique

**Référence :** [`rapport t0w3r-2`](../../luciformresearch-site/02-12-2026/04-rapport-de-la-session.md), tickets
[`S3`](../../luciformresearch-site/tickets/2026-12-02-s3-la-connexion-google-et-les-comptes.md) et
[`S4`](../../luciformresearch-site/tickets/2026-12-02-s4-le-formulaire-de-contact.md).

Au dernier relevé, deux lots de cette session étaient en file : `logo-rag3weaver` (`5755c614ad297d3b399158448ea50701d4e0d1de`)
et `public-entry-search` (`c72354a71d962e45a92e3bdc8c5968c49d9a565d`). Ne les recommence pas. Le site lui-même était
sur `main` à `f37b43f` dans le worktree décrit au rapport.

**Ordre :** surveiller ces dépôts ; après fusion réelle de `public-entry-search`, prendre S3 dans un worktree neuf.
Avant de commencer S4, lire son ticket et vérifier les fichiers d'entrée publique touchés par S2/S3. Comme les routes
S3 et S4 partagent le même hôte public, ne lance pas en parallèle deux changements de routage qui se chevauchent.
Après S3, reprendre S4 depuis le master courant si son ticket reste ouvert. Les secrets OAuth ne sont créés que par
Lucie au moment de l'essai réel. S5/S6 restent bloqués par le ticket d'architecture et les décisions d'hébergement.

**Message à coller dans `t0w3r-2` :**

> Tu reprends t0w3r-2, périmètre site Luciform Research et entrée publique. Lis la page de démarrage, ton rapport du
> 2 décembre et les tickets S3/S4. Relis le pousseur avant toute reprise : `logo-rag3weaver`
> (`5755c614ad297d3b399158448ea50701d4e0d1de`) et `public-entry-search`
> (`c72354a71d962e45a92e3bdc8c5968c49d9a565d`) étaient en file au relevé, donc ne les duplique pas. S2 doit être
> réellement fusionné avant S3. Prépare l'inspection de S4, mais vérifie le chevauchement des routes avec S2/S3 avant
> d'écrire ; garde S3 et S4 séquentiels si les mêmes fichiers sont concernés. S5/S6 attendent l'architecture et les
> décisions de Lucie. Aucun secret OAuth, aucun déploiement, et pas de décision d'hébergement prise à sa place.

## nect4r-main — finir le relais, puis la page d'usage

> Suite du lot B : [rapport de qualification du 3 décembre](../../nect4r-main/03-12-2026/03-page-usage-ruche.md).
> La clôture est un lot docs déclaré enfant du code, pour ne pas passer devant
> lui au pousseur. Les consignes et instantanés ci-dessous restent historiques.

**Référence :** [`rapport nect4r-main`](../../nect4r-main/02-12-2026/01-rapport-de-la-session.md), ticket nouveau
[`relais et page d'usage`](../../tickets/closed/2026-12-02-la-page-mon-usage-de-la-ruche.md).

`ide-i18n-base` (`b527f1e894ef6e260a4574a5c4898b939cd77649`) était en file. Le lot `hive-usage-page`, tête
`506c0cd365c6c7cce7e8c8cc85f0645db954603f`, avait une branche distante mais **n'était ni en file ni atterri** :
son attestation `check_features` manquait. Le rapport donne le worktree existant à luciepc et la commande exacte
d'attestation.

**Premier travail :** vérifier les trois sources du pousseur, la tête et le worktree `hive-usage-page`. Si la tête
est encore exacte, propre et non déposée, reprendre ce lot, jouer son attestation sous `poste cpu`, puis le déposer.
Ne le redépose pas s'il est déjà en file ou fusionné. La page `Usage.tsx` ne commence qu'après l'atterrissage
confirmé de **ces deux lots** (`ide-i18n-base` et `hive-usage-page`) et dans un worktree neuf. Suivre le contrat,
les langues et les limites de données du rapport ; ne pas inventer d'URL commerciale.

**Message à coller dans `nect4r-main` :**

> Tu reprends nect4r-main. Lis cette page, le rapport de session et le ticket
> `docs/nect4r-main/tickets/2026-12-02-la-page-mon-usage-de-la-ruche.md`. Commence par vérifier queue/log/landed et la
> branche `hive-usage-page` (`506c0cd365c6c7cce7e8c8cc85f0645db954603f`). Au relevé, elle n'était pas déposée et
> son `check_features` manquait ; `ide-i18n-base` (`b527f1e894ef6e260a4574a5c4898b939cd77649`) était en file.
> Si le relais est toujours propre, exact et non pris, reprends son worktree indiqué dans le rapport, joue seulement
> l'attestation prescrite sous `poste cpu`, puis dépose-le au pousseur. Ne double pas un lot déjà pris/atterri.
> N'implémente `Usage.tsx` qu'après confirmation de fusion des deux lots, dans un nouveau worktree. La clé Customer
> ne sort jamais de l'hôte ; `nect4r_unavailable` n'est jamais zéro.

## nect4r-2 — tarifs, puis intégration nect4r

**Référence :** [`rapport nect4r-2`](../../nect4r-2/02-12-2026/01-rapport-de-la-session.md), ticket nouveau
[`intégration paliers/Money`](../../nect4r-2/tickets/2026-12-02-integrer-les-paliers-et-money-dans-nect4r.md).

Au dernier relevé, `nect4r-2-tariff-tiers-3` (`e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8`) et `money-core`
(`5d6ca00fab0c9e0f3a67aa5d275f5f5e995fc395`) étaient en file. Le prochain lot du dépôt privé nect4r dépend des
**deux** fusions : déplacer le `rev` rag3weaver, lire les paliers LiteLLM, appliquer `Tariff::rates` au coût total
et utiliser `Money` scale 6. Le reste des sessions d'appels attend encore les lots 3/5 d'embarquement.

**Premier travail :** relire la file et confirmer la fusion effective des deux SHA. Tant qu'un manque, ne commence pas
l'intégration et ne modifie pas le dépôt privé nect4r. Après les deux fusions, ouvre un worktree neuf du dépôt nect4r,
prends le ticket et écris les témoins rouge puis vert avant le changement.

**Message à coller dans `nect4r-2` :**

> Tu reprends nect4r-2. Lis cette page, ton rapport du 2 décembre et
> `docs/nect4r-2/tickets/2026-12-02-integrer-les-paliers-et-money-dans-nect4r.md`. Vérifie les états du pousseur et
> master pour `nect4r-2-tariff-tiers-3` (`e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8`) **et** `money-core`
> (`5d6ca00fab0c9e0f3a67aa5d275f5f5e995fc395`). Au relevé, les deux étaient en file. N'intègre rien dans nect4r
> avant les deux fusions effectives. Ensuite, worktree neuf nect4r ; intégrer paliers LiteLLM, `Tariff::rates` et
> `Money` scale 6, avec témoins rouge puis vert et CI. Le lot des sessions reste bloqué par Embarquement 3/5.

## Les autres sessions rag3db

Cette page ne redistribue pas leurs lots. Les sessions déjà ouvertes ont leur propre rapport du 2 décembre et leur
section « Reprendre » ; repars de ces pages, pas d'une nouvelle consigne parallèle :

- orchestration : [`rapport du soir`](02-rapport-du-soir-et-pause.md) et [`passation initiale`](03-passation-a-codex.md) ;
- architecture, tty, everything declarative, banc, codeparsers, recherche, optimiseur, cœur C++, hotfixs, lucivy,
  mémoire et embarquement : les liens de session dans [`la passation initiale`](03-passation-a-codex.md).

Le pousseur était encore actif au relevé (fichier `paused` absent). Il poursuit les lots déjà déposés ; les sessions
ne doivent ni refaire ces lots ni prendre la place de leurs propriétaires. Une reprise ou une interruption de ces
autres fils se coordonne avec Lucie et leur rapport propre.

## Instantané du pousseur au 2 décembre, 19 h 17 (Paris)

Vérification en lecture seule sur luciepc. `queue.tsv` contenait alors :

| Lot | Branche | Tête | Propriétaire | État observé |
|---|---|---|---|---|
| `t0w3r-p0-systemd-read` | `t0w3r/02-12-2026-p0-systemd-read` | `53cab2d08fdea04fe5a89905919007faa2ca2a4b` | t0w3r-main | en file |
| `money-core` | `money-core` | `5d6ca00fab0c9e0f3a67aa5d275f5f5e995fc395` | G | en file |
| `logo-rag3weaver` | `logos/02-12-2026-rag3weaver` | `5755c614ad297d3b399158448ea50701d4e0d1de` | t0w3r-2 | en file |
| `nect4r-2-tariff-tiers-3` | `nect4r-2/02-12-2026-tariff-tiers-3` | `e773b62ef1e656f1c22c2c1fd3320bc1e1086ff8` | nect4r-2 | en file |
| `public-entry-search` | `public-entry/02-12-2026-search` | `c72354a71d962e45a92e3bdc8c5968c49d9a565d` | t0w3r-2 | en file |
| `ide-i18n-base` | `ide-i18n-base` | `b527f1e894ef6e260a4574a5c4898b939cd77649` | nect4r-main | en file |

`hive-usage-page` n'apparaissait ni dans la file ni dans les lots atterris ; son rapport indique que l'attestation
manque. La queue complète peut avoir changé depuis cette lecture.

## Ticket de cette passation

Cette page réalise le ticket d'orchestration
[`amorcer les quatre sessions neuves`](../../tickets/closed/2026-12-02-amorcer-les-quatre-sessions-neuves.md), fermé
par le commit de suivi après sa publication. Les tickets de travail mentionnés ci-dessus restent ouverts jusqu'à
réalisation ; ouvrir une session ne les ferme pas.
