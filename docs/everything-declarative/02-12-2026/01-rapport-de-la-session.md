# Rapport de la session everything declarative — 1er et 2 décembre 2026

Écrit le 2 décembre à 19 h, à la pause générale décidée par Lucie (jusqu'au vendredi 4 décembre au soir).

## Ce qui a atterri

**Le parcours de démo de la ruche**, sur master :
- **D1** à **D3**, les PR 990, 1003 et 1008 : « Lancer », le raccourci du fil, le board en direct, le fil unique et lisible.
- **« Depuis ta dernière visite »** et son témoin robuste : PR 1026 et 1037.
- **Les thèmes dérivés** : PR 1040.
- **Les projets de l'accueil** : PR 1047.

**Le fil et la progression** :
- **Le fil garde chaque pas** pendant qu'une tâche travaille, y compris un pas relancé : PR 1074.
- **« en attente du modèle <nom> depuis <n> s »**, puis « réponse lente du fournisseur » passé 30 s : PR 1082. Son témoin navigateur : PR 1096.

**La page pas à pas de la démo pour Lucie** : `docs/everything-declarative/01-12-2026/01-la-demo-pas-a-pas.md`, PR 1051, 1076 et 1090.

**Des tickets** : la relecture qui ne répond pas sous charge (PR 1057 et 1058), repris par codeparsers.

## Ce qui est en file au pousseur

| Lot | Tête | Ce qu'il apporte |
|---|---|---|
| `ed-tool-summary-3` | 2759e114fa | La tête d'un appel replié montre le résumé que l'outil déclare (convention avec codeparsers : `summary`/`about`, l'erreur, sinon la première ligne hors « > »). |
| `ed-daily-cap` | 1c2cb02c9b | Un plafond **journalier** à côté du mensuel (`daily_cap` dans `prices.json`), voulu par Lucie : additif, le mensuel garde son contrôle. |
| `ed-create-backend-files` | ce9940370e | `create_backend` prend `files` dans l'arbre de la tâche, copiés sous `files/` du backend créé (démo des données, lot A). |
| `ed-launch-pieces` | 712de0cbe3 | Parent `ed-create-backend-files`. « Lancer » joint des fichiers, écrits sous `pieces/` du dossier de la tâche, et `create_backend` les lit là. |

## Ce qui est en cours et pas fini

- **`ed-flux-battement-2`** (06d468ef64), poussé et vert : une page dont le flux se tait se reconnecte seule. Il a été rendu deux fois par des défauts du pousseur : le disque plein, puis la sélection de commits vide (le défaut porté par codeparsers). **Il est à redéposer tel quel** quand le pousseur sera sûr.
- **`ed-ide-preferences`** (2619363d02), poussé : `GET/POST /ide/preferences {lang}`, la langue gardée par l'hôte, par personne. Sa passe a été **arrêtée à la pause**, sans verdict. Le rouge est f38984bf28.
- **Pas commencés** (dans ma file, validés par ca) :
  - le mode rejeu de la page d'une tâche (`?replay=1&speed=N`), pour que banc filme une tentative après coup ;
  - le nom court du modèle dans « en attente du modèle » ;
  - **l'IDE en anglais par défaut**, en lots L1 à L6. La base `i18n.ts` (lot `ide-i18n-base`) est chez nect4r-main, et il vise ma route des préférences. Avant L5, il faut m'accorder avec tty pour les tables du fil, et avec banc pour la page des workflows ;
  - la vue Merge, sur la route des PR de l'arbre principal ;
  - pour la démo des données, l'équipe vue dans l'IDE et le lien du livret, quand le lot B d'archi tiendra.

## Reprendre

Chaque lot se reprend de la même façon : une passe à luciepc par `~/.cache/rag3weaver-build/journaux-ed/passe-lot-2.sh <worktree> <branche> <tête40> <étiquette> <rouge40>:<témoin>`, puis un dépôt par `pusher.sh enqueue` avec l'attestation de la passe. Le poste de travail est `~/git_workspaces/ed/30-11-2026-merges` sur le portable, en tête détachée : tout y est poussé, et rien n'est en local.

- **`ed-flux-battement-2`**, à luciepc. Le worktree de passe est `~/git_workspaces/ed/02-12-2026-flux-battement`, l'attestation `journaux-ed/attestation-battement4.log`. Pour redéposer :
  `VUE=<poste>:ed/30-11-2026-merges CHECK_FEATURES_LOG=- bash .cache/rag3weaver-build/pusher.sh enqueue ed-flux-battement-2 ed-flux-battement-2 06d468ef64a23e270a7485a5ae7421abc0e17ccc rust a_task_page_hears_its_stream_again_after_it_went_mute navigateur - - everything-declarative < attestation-battement4.log`.
  Si master a bougé et qu'il bute, le refaire sur master (cherry-pick des quatre commits) et repasser.
- **`ed-ide-preferences`**, à luciepc, worktree `~/git_workspaces/ed/02-12-2026-ide-preferences`. Relancer la passe :
  `passe-lot-2.sh 02-12-2026-ide-preferences ed-ide-preferences 2619363d0224c20d4bea15db5cc83f9f22f0d5f9 langue2 f38984bf28aa8c679ba41a9db1934c48c4b4d20b:the_persons_language_is_kept_by_the_host_and_an_unknown_one_refused`,
  puis déposer en suite lib. Donner la tête à nect4r-main.

## L'hôte de démo

- **Il tourne à luciepc** sur `127.0.0.1:7991`, bâti sur master 321abd921c par `~/.cache/rag3weaver-build/ed-hote-jetable/hote-demo-5.sh`, pid 1420598 au 2 décembre midi.
- **L'entrée au nom de Lucie** : `ed-hote-jetable/entrer-demo.sh`.
- **La dépense de décembre** : environ 0,18 USD, sur un plafond de 0,40 USD par mois.
- Les trois contournements du rapport sont mis de côté (`*.ecarte` dans sa configuration) : le produit les a corrigés.

## Décisions attendues de Lucie

- **Le plafond de l'hôte de démo**, une fois `ed-daily-cap` sur master : `daily_cap: 10` comme demandé. Il faut aussi relever le plafond mensuel, sinon les 0,40 USD bloquent avant le journalier. Je propose **300 USD par mois** (trente jours à 10 USD), à confirmer par elle avant que je le pose.

## Tickets ouverts de la session

- `docs/everything-declarative/tickets/2026-12-02-la-page-d-une-tache-cesse-de-recevoir-son-flux-et-ne-s-en-remet-pas.md`, corrigé par `ed-flux-battement-2` une fois posé.
- `docs/everything-declarative/tickets/2026-12-02-la-relecture-d-une-tache-ne-repond-pas-sous-la-charge-d-un-train.md`, chez codeparsers.
- Le ticket de `app.js` jamais demandé, toujours ouvert.

## Ce que j'ai appris (mémoire)

- **Vérifier qu'un fichier « neuf » n'existe pas avant de l'écrire**, et relire le diff à trois points avant chaque dépôt. J'ai écrasé un `projects_tests.rs` existant.
- **Ne pas faire le ménage de `/dev/shm` pendant une passe** : `lsof +D` ne prouve pas qu'un dossier temporaire est libre.
