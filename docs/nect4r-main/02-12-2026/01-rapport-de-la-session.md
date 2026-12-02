# nect4r-main, 2 décembre 2026 : rapport de la session

Session ouverte par Lucie pour **nect4r**, la passerelle d'inférence de Luciform Research. Sa part, confirmée par c7 et
embarquement : **la console** de nect4r, puis **la page « mon usage » de la ruche**. Mise en pause à 18 h 52 sur la
décision de Lucie, jusqu'au vendredi 4 décembre au soir.

> Reprise de la console après PR39 : voir
> [le rapport du 3 décembre](../03-12-2026/01-reprise-console-keys-services.md).
> Les états de file ci-dessous sont historiques ; les dépendances Ruche doivent
> toujours être relues sur luciepc avant le lot B.

## Ce qui a atterri aujourd'hui

Toutes les PR ci-dessous sont dans le dépôt privé `L-Defraiteur/nect4r`, fusionnées sur une CI verte, et leurs témoins ont
été vus rouges avant le correctif.

| PR | Fusion | Ce qu'elle apporte |
|---|---|---|
| 2 | `cbc148b` | La coque de la console (`console/`, Vite, React, Tailwind, shadcn, lucide), servie sous `/console/` ; la barre de la maquette ; l'anglais et le français ; le bandeau de consentement (rien ne part avant le « oui ») ; polices Fontsource avec leur licence OFL, et `check-dist` qui refuse Google Fonts ; job `console` dans la CI ; maquette v7 |
| 3 | `d0aa6a2` | Le contrat `api/openapi.yaml` et les fixtures `console/fixtures/`, validées contre lui par un témoin (ajv) ; tranché par embarquement (services, `MicroAmount`) et arbre principal (cookie `__Host-nect4r_console`, 12 h et 2 h d'inactivité) |
| 13 | `121cba9` | Les textes de la console dans les `locales/` racine, partagées avec le serveur |
| 14 | `af76986` | La connexion par Admin key et ses refus, la déconnexion, le consentement poussé au serveur à la connexion, « soon » sur Tools, Members et Audit ; le faux serveur `console/fake/api.ts` |
| 17 | `fd611fb` | `key_expired` ; `npm run dev` relaie l'API vers nect4r (`NECT4R_API`) |
| 20 | `22cc97e` | L'écran Usage : les deux compteurs, jamais additionnés ; l'usage groupé face aux plafonds ; le coût par tâche |
| 22 | `0ad7442` | L'écran Customers : les totaux, les crédits et l'état de chaque client, son détail et sa recharge |
| 26 | `fe0c0e5` | Ajouter des crédits : une `Idempotency-Key` par ajout, gardée pour les reprises |
| 29 | `56895d9` | `granted_micro` est le solde juste après le dernier ajout (décision d'embarquement) |
| 35 | `bec5cac` | Le contrat de `/v1/me` et `/v1/me/usage` (ce que paie le client, jamais le coût du fournisseur) et quatre fixtures |

La connexion a été essayée **de bout en bout** contre le vrai binaire (amorçage `bootstrap_admin` d'arbre principal). Chaque
écran a été essayé au navigateur. Chaque essai a trouvé un défaut que les témoins ne voyaient pas, et chacun a été corrigé
avec un témoin rouge d'abord : couleurs hors `@layer base`, langue absente à la connexion, « 36% » en français, en-têtes
non transmis par le greffon de développement, confirmation perdue à la relecture, part de crédits au-delà de 100 %. La
console compte 102 témoins vitest.

Deux écarts du serveur, trouvés à l'essai, ont été corrigés par arbre principal (PR 25 de nect4r) : le `type` des erreurs
de session, et le 404 d'une route inconnue.

## En file au pousseur de rag3db

- **`ide-i18n-base`**, tête `b527f1e894ef6e260a4574a5c4898b939cd77649`, déposé à 18 h 5x : les langues de tout l'IDE
  (décision de Lucie : l'anglais par défaut, le français par 🇬🇧/🇫🇷 dans l'en-tête).
  - `ui/ide/lib/i18n.tsx` et `i18n-core.ts` : `t()`, `useI18n()`, montants et pourcentages selon la langue ;
  - `ui/ide/locales/en.json` et `fr.json` ;
  - le choix de la langue gardé par l'hôte (route `/ide/preferences` d'ED, lot `ed-ide-preferences`) ;
  - `lib/i18n.test.mjs`, joué par `build.mjs --check` ;
  - le témoin navigateur `the_flags_switch_the_ides_language_without_reloading_and_it_holds` (suite `navigateur`), vu rouge puis vert ;
  - l'attestation `check_features` VERT 8/8.

  **Le navigateur n'entre pas dans le choix de la langue** : sur les postes de Lucie, en `fr_FR`, il ouvrait l'IDE en
  français, contre sa décision. ED est d'accord.

## En cours, pas fini

- **`hive-usage-page`** (le relais hôte de la page « mon usage »), tête `506c0cd365c6c7cce7e8c8cc85f0645db954603f`,
  poussée. Elle ajoute `GET /ide/nect4r/me` et `/ide/nect4r/me/usage` dans `src/ide.rs`, avec un module à part
  `src/ide/nect4r_relay.rs`.
  - La Customer key reste chez l'hôte : un fichier `0600` hors du dépôt, désigné par `RAG3WEAVER_NECT4R_KEY_FILE`, avec
    un point d'accroche `CustomerKeySource` pour le coffre. L'adresse de nect4r vient de `RAG3WEAVER_NECT4R_URL`.
  - Seules ces deux routes passent, avec `month` et `group_by` pour seuls paramètres.
  - Un nect4r muet est dit `nect4r_unavailable`, jamais affiché comme zéro.
  - 7 témoins de lib, vus rouges puis verts.

  **Il lui manque son attestation `check_features`** : elle attendait sa place au verrou quand la pause est tombée, et je
  l'ai arrêtée par ses pids. Elle n'est donc pas déposée.
- **Le lot B, la page elle-même** (`ui/ide/src/views/Usage.tsx`), **pas commencé**. Ce qui est décidé :
  - la page lit `/ide/nect4r/me*` ;
  - une route `GET /ide/nect4r/links → {topup, upgrade}` (c7), alimentée par `RAG3WEAVER_TOPUP_URL` et
    `RAG3WEAVER_NECT4R_INFO_URL`, en `https://` seulement (ou `http://localhost`). Vide, le bouton « Recharger » dit
    « bientôt », et « Pour revendre à vos clients, passez à nect4r » reste un texte sans lien. Un témoin pour chaque cas ;
  - `/ide/usage` dans la liste des chemins qui servent `index.html` (`ide.rs`) ;
  - la vue branchée dans `main.tsx`, et ses textes sous `usage.*` dans les catalogues de l'IDE ;
  - un témoin navigateur dans un fichier à part, contre un faux nect4r `tiny_http`. Le relais a déjà un point
    d'accroche pour ses témoins : `TEST_RELAY`.

  Règles d'embarquement à tenir : montants et détail par jour et par tâche, ce que paie le client ; rien de la revente, du
  catalogue, des clés d'équipe ni de la trace.

## Reprendre

### `hive-usage-page` (le relais), à luciepc

- Worktree : `~/git_workspaces/nect4r-main/02-12-2026-hive-usage` (luciepc), branche `hive-usage-page`, dernier commit
  poussé `506c0cd365c6c7cce7e8c8cc85f0645db954603f`, arbre propre, sous-module à jour.
- Contrôle de début de passe (arrêter si la branche a atterri ou a plus de 200 commits de retard) :
  ```bash
  cd ~/git_workspaces/nect4r-main/02-12-2026-hive-usage && git fetch -q origin master
  git cherry origin/master HEAD | grep '^+' ; git rev-list --count HEAD..origin/master
  ```
- Attestation, puis dépôt :
  ```bash
  cd ~/git_workspaces/nect4r-main/02-12-2026-hive-usage/extension/rag3weaver
  POSTE_MEM_MAX=32G CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/target-nect4r-main ~/.cache/rag3weaver-build/poste cpu timeout 50m bash scripts/check_features.sh > ~/.cache/rag3weaver-build/n4-attestations/02-12-2026-hive-usage.log 2>&1
  tail -1 ~/.cache/rag3weaver-build/n4-attestations/02-12-2026-hive-usage.log   # CHECK_FEATURES VERT 8/8
  cd ~ && VUE=luciepc:nect4r-main/02-12-2026-hive-usage CHECK_FEATURES_LOG=$HOME/.cache/rag3weaver-build/n4-attestations/02-12-2026-hive-usage.log bash ~/.cache/rag3weaver-build/pusher.sh enqueue hive-usage-page hive-usage-page 506c0cd365c6c7cce7e8c8cc85f0645db954603f rust the_host_relays_the_customers_summary_with_its_key_and_never_hands_the_key_back lib - - nect4r-main
  ```
- Le target `target-nect4r-main` a été effacé avant la pause (disque à 84 %). `check_features` le recrée.
- Les témoins à la main : `. scripts/lib_du_magasin.sh && exporter_la_lib`, puis
  `cargo test --lib --features rag3db-native,daemon -- ide::nect4r_relay`, sous `poste cpu`, en `cargo` direct et sur un
  target que `cargo_magasin.sh` n'a pas fait. Sa garde de provenance refuse un target rempli à la main.

### `ide-i18n-base` (en file)

- Worktree : `~/git_workspaces/nect4r-main/02-12-2026-ide-i18n` (luciepc), branche `ide-i18n-base`, tête
  `b527f1e894ef6e260a4574a5c4898b939cd77649`, arbre propre. Il est à retirer quand le pousseur dit « poussé ».

### Le lot B (la page)

- Il partira de master, une fois `ide-i18n-base` et `hive-usage-page` atterris, dans un worktree neuf
  `~/git_workspaces/nect4r-main/<jj-mm-aaaa>-hive-usage-view`. Les deux lots sont indépendants : aucun n'est le parent de
  l'autre.
- Le témoin navigateur se joue par `RAG3WEAVER_EXIGER_NAVIGATEUR=1 cargo test --lib --features
  rag3db-native,code,daemon,navigateur -- <témoin>`, et sa suite au dépôt est `navigateur`.

### La console de nect4r

- Aucun worktree en cours : tout est fusionné sur `main` (`bd7de70` à l'heure du rapport).
- La suite :
  - **Keys** et **Services**, quand le lot 3d d'arbre principal sert les routes des clés ;
  - **Sessions & trace**, au lot 9 ;
  - **Overview** ;
  - la facturation, les exports et le catalogue, au lot 6.
- Pour l'essayer : `NECT4R_FAKE_API=1 npm run dev` dans `console/`, puis la clé `nk-adm-demo`. Contre le vrai binaire :
  `nect4r.json` avec `bootstrap_admin`, puis `NECT4R_API=http://127.0.0.1:<port> npm run dev`.
- Au navigateur, toujours derrière la boucle locale, avec un tunnel `ssh -L` : le classifieur refuse `--host 0.0.0.0`.

## Décisions attendues de Lucie

- **Le nom et le domaine de nect4r** (marques, classes 9 et 42). Tant qu'ils ne sont pas vérifiés, aucune adresse n'est
  écrite en dur : le lien « passez à nect4r » de la ruche reste un texte sans lien (`RAG3WEAVER_NECT4R_INFO_URL` vide).
- **La cible de « Recharger »** pour un client de la ruche : la page de paiement de la ruche n'existe pas encore, et le
  bouton dira « bientôt » tant que `RAG3WEAVER_TOPUP_URL` est vide.
- **La bascule de tout l'IDE en anglais** est décidée (c7, 2 décembre). La base est en file. Faire basculer les vues une à
  une revient à ED.

## Tickets

Aucun ticket ouvert par cette session : chaque défaut trouvé aujourd'hui a été corrigé dans son lot.
