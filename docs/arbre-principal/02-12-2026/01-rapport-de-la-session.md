# Rapport de la session « arbre principal », 1er et 2 décembre 2026

Écrit à la pause générale du mercredi 2 décembre, 18 h 52, jusqu'au vendredi 4 au soir.

## Ce qui a atterri

**Dans rag3db**, par le pousseur :

- `arbre-agent-prs` (PR 1055, 2 déc. 00 h 33). Les PR d'un agent se lisent : `GET /agents/prs` et `/agents/prs/diff`, en lecture seule par `gh`, relayés pour la vue Merge de l'IDE en `/ide/agents/prs` et `/ide/agents/prs/diff`. Ticket `2026-11-21-les-pr-d-un-agent-ne-se-lisent-pas.md` fermé ici.
- `arbre-view-target` (PR 1120, 2 déc. 15 h 05). Sous une vue en écriture, `cargo` construit dans la cible propre de la vue, plus dans le target partagé du dépôt. Les témoins mettent la racine des cibles sous le dossier temporaire, pour ne plus écrire dans `~/.cache/rag3weaver-build`. Ticket `2026-11-21-sous-une-vue-cargo-ecrit-le-target-partage-du-depot.md` fermé ici.

**Dans le dépôt nect4r** (`L-Defraiteur/nect4r`, par PR, CI verte avant chaque fusion), la part HTTP de la passerelle :

- **PR 6, le lot 0** : le serveur axum, la configuration `nect4r.json` (port 7960, `deny_unknown_fields`), `/health`, un identifiant par requête, les en-têtes facultatifs de session, tâche et agent. Il pose aussi :
  - les langues : `locales/en.json`, la référence, et `fr.json`, avec repli sur l'anglais ;
  - les événements produit, fermés à la compilation.
- **PR 8, le lot 3a** : le trait `Directory` convenu avec embarquement, le secret `nk-…` dont seule l'empreinte SHA-256 est gardée, `MemoryDirectory`, et l'authentification de `/v1/*`. Une clé fausse, révoquée ou expirée reçoit 401 avec son code, sans repli.
- **PR 9** : la clé se lit aussi dans `x-api-key`, et deux clés différentes envoyées ensemble sont refusées.
- **PR 16, le lot 3b** : la session de console. L'Admin key collée une fois s'échange contre le cookie `__Host-nect4r_console`. Les bornes sont de 12 h au plus et de 2 h d'inactivité. S'y ajoutent la vérification de l'origine, le débit par IP et par clé, et un journal local.
- **PR 19** : `bootstrap_admin`. La première Admin key d'un serveur local est affichée une seule fois au démarrage, en bouclage seulement.
- **PR 25** : le `type` des erreurs suit leur statut, d'après les types d'OpenAI du contrat, et une route inconnue répond `404 not_found` dans la forme de l'API.
- **PR 32** : les fichiers de langue sont triés par clé, et un témoin exige leur texte canonique exact. Chaque lot ajoutait ses clés à la fin, et les PR se heurtaient à chaque fois.
- **PR 34, le lot 3c** : le consentement (`GET|PUT /v1/events/consent`) et `POST /v1/events`. Un événement ne sort qu'après le « oui » de la personne, et seulement avec des valeurs déclarées côté serveur.

## Ce qui est en file

Rien : aucun lot à moi chez le pousseur, et aucune PR ouverte dans nect4r.

## Ce qui est en cours et pas fini

Aucun travail commencé n'est laissé en route. La suite prévue :

- **nect4r, lot 3d** : les routes des clés d'`api/openapi.yaml` (créer, tourner, révoquer, lister), sur le `Directory`. Une révocation y appellera `close_all_for_key`. `NewKey` y gagne `expires_at`, les modèles permis et les limites, qu'embarquement ajoute au trait à son lot 3.
- **nect4r, lot 0b** : la console embarquée dans le binaire (`rust-embed`, feature `console`, `console/dist/`, repli SPA, `404 console_not_built` sans la feature).
- **nect4r** : aligner les identifiants de clés sur la forme commune convenue avec t0w3r-2 (préfixe de type plus UUID v7 : `key_…`, `acc_…`, `org_…`, `ses_…`), quand sa brique de comptes est sur master. Donner une destination configurable aux événements produit (`NullSink` par défaut aujourd'hui).
- **rag3db**, en attente d'autres sessions : l'appel de `record_fork` au fork d'un agent (outil de mémoire, pas encore sur master) ; la vraie phrase de dernière activité dans `/ide/agents` (`activity::phrase`, `last_action` et `pause_state` d'archi, pas encore sur master).

## Reprendre

**nect4r, lot 3d** :

- **Machine et clone** : luciepc, `~/git_workspaces/arbre/02-12-2026-nect4r-lot0`. C'est un clone de `L-Defraiteur/nect4r`, `gh` étant à n'utiliser que depuis luciepc.
- **Branche** : la dernière, `lot-3c-events` (4ef7ace), est fusionnée ; `main` = 4c0b4ce804.
- **Target** : `~/.cache/rag3weaver-build/target-arbre/02-12-2026-nect4r-lot0`.
- **Commandes** :
  ```bash
  ssh luciepc
  cd ~/git_workspaces/arbre/02-12-2026-nect4r-lot0
  git fetch -q origin && git checkout -q -B lot-3d-keys origin/main
  export CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/target-arbre/02-12-2026-nect4r-lot0 CARGO_BUILD_JOBS=8 CARGO_NET_GIT_FETCH_WITH_CLI=true
  ~/.cache/rag3weaver-build/poste cpu -- cargo test --locked
  ```
- **Modèle des scripts** : `~/.cache/rag3weaver-build/nect4r-*.sh`. Ils posent le rouge sur des souches, poussent, puis posent le vert, jouent `cargo test --locked`, poussent, et contrôlent les messages de commit.
- **Ouvrir et fusionner** : `gh pr create`, puis `gh pr merge --merge` quand la CI est verte.

Côté rag3db, aucun worktree n'est gardé, sous `git_workspaces/arbre/` comme sous `target-arbre/`, sauf celui de ce rapport.

## Décisions attendues de Lucie

Aucune ne bloque. Ont été tranchés avec les sessions de nect4r, et validés par ca quand c'était demandé :

- **l'authentification de la console** : la clé collée une fois, puis un cookie ;
- **les codes de refus** ;
- **l'identité des commits de l'hôte** : `rag3weaver <rag3weaver@localhost>` ;
- **le modèle de compte commun** avec t0w3r-2 : le tenant est une org, et chaque produit garde sa base.

## Ce que la session a appris, et ses faux départs

- **Des messages de commit citaient des sessions** (« c7 for Lucie », « recherche… ») et le nom de l'outil (« a Claude Code root »). Ces commits sont sur master, et l'historique ne se réécrit pas. Depuis le 23 novembre, chaque dépôt passe un contrôle par `grep`.
- **Le script commun `passe_epinglee.sh`** cherche un témoin de la lib dans `e2e_lectures` si `SUITE_DU_TEMOIN=lib` n'est pas posé : zéro test joué, et un faux rouge.
- **Un rouge s'est lu par son message** : le premier témoin des PR échouait sur une liste de vues vide, et non sur la route.
- **Le disque de luciepc a été plein** le 2 décembre à 12 h 31. J'ai rendu mes targets de lots atterris et prévenu G.
- **Les fichiers de langue de nect4r** se heurtaient à chaque PR, d'où le tri canonique (PR 32).

## Tickets ouverts

Deux tickets fermés dans ce lot. Aucun ticket ouvert par la session aujourd'hui. Embarquement en a ouvert un, dans nect4r : une déconnexion en plein flux n'arrête pas l'appel au fournisseur, à traiter avec son lot 5.

## Reprise du 2 décembre après la passation

Le lot0b est livré et qualifié dans nect4r, PR36 fusionnée en
e6516eeee6fd4590091c07a8c7686ed08aa645aa. Voir le
[rapport de qualification](02-console-embedded-qualified.md) : rouges conservés,
85/86Rust et102frontend verts, binaire éprouvé sans dist, CI verte avant fusion.
Le lot3d reste dépendant des extensions Directory d'embarquement ; aucune
modification concurrente du trait ni opération réservée à Lucie.


## Reprendre après livraison des routes 3d

Lucie a levé explicitement la dépendance pour les routes avec injections et
fixtures. Le raccord est livré par nect4r39, fusion
0f1747efab3688312d71c115c64007085aad67ee après deux jobs CI verts.
Voir [qualification 3d](03-key-routes-qualified.md) : huit vrais HTTP rouges puis
verts, 115/116 Rust et102 frontend verts. Directory partagé inchangé ; contexte
Tenant/Account/Service persistant chez Embar, observations/admission chez lot5.
Leur absence produit503 avant mutation, sans devise ni compteur inventé.

WT luciepc arbre/02-12-2026-key-routes et branche arbre/2026-12-02-key-routes,
source f29fc5df60bcbf8866900dedfa75202ac47135fe, propre/poussée/ancêtre de main.
WT d'intégration distinct arbre/02-12-2026-key-routes-integration, tête0f1747e,
propre et égal origin/main après fetch. Preuves hors WTs et copie locale
réempreintée conservées ; target session26,49Go. Pas de service réel déployé.
Ne pas rejouer0b/3d sans nouvelle cause ni confondre les fixtures avec le backend.

Nouveau ticket ouvert : refus par l'API GitHub de l'adresse personnelle explicite,
[diagnostic et contournement borné](../tickets/2026-12-02-github-refuse-ladresse-personnelle-explicite-a-la-fusion.md).
Aucune modification du compte ou des scopes de Lucie ; la fusion Git conserve
l'adresse personnelle des deux identités.
