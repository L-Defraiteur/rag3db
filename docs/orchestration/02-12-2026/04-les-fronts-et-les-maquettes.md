# Les fronts et les maquettes de chaque produit

Pour Codex et toute session qui reprend : où vit chaque interface, comment la lancer, et où est sa maquette.
État au 2 décembre 2026 au soir.

## La ruche : l'IDE de rag3weaver

- **Code** : `extension/rag3weaver/ui/ide/` (React, shadcn/ui, lucide ; vues dans `src/views/`, langues dans
  `lib/i18n.ts` à venir, lot `ide-i18n-base` en file). Le bundle servi est `extension/rag3weaver/templates/ide/app/`,
  à rebâtir avant tout commit qui touche l'IDE (`ide_bundle.sh`).
- **Servie par** l'hôte rag3weaver sous `/ide` (hôte de démo de Lucie : `http://127.0.0.1:7991/ide`, à ne pas
  utiliser pour des essais : monter un hôte jetable avec des données d'exemple).
- **Témoins** : navigateur, `src/daemon_host/hive_*_tests.rs` (suite navigateur).
- **Maquette** : `extension/rag3weaver/visions/maquettes/ruche/` ; idées : `visions/2026-11-22-21h55-idees-de-design-de-l-ide.md`.
- **Session** : ED (everything declarative) ; passage en anglais par défaut, sélecteur à drapeaux (sept lots) ;
  page « mon usage » (nect4r-main, lots `hive-usage-page` puis la vue).

## Le terminal de la ruche

- `rag3weaver tty` (session tty) : le même fil que l'IDE, en terminal ; lit les tables de `templates/teammate/`.

## nect4r : la console

- **Dépôt** : `L-Defraiteur/nect4r` (privé ; clone à luciepc `~/git_workspaces/nect4r`, worktrees sous
  `~/git_workspaces/nect4r-main/` et `nect4r-2/`). `gh` depuis luciepc.
- **Code** : `console/` (Vite, React, shadcn, Tailwind ; `npm`) ; essai sans serveur : `NECT4R_FAKE_API=1 npm run dev`,
  clé `nk-adm-demo` ; fixtures dans `console/fixtures/`. Langues : `locales/en.json` et `fr.json` (racine, partagés
  avec le serveur). Le serveur Rust est dans `src/` et `api/`.
- **Maquette** : `design/console/` du dépôt nect4r, et `extension/rag3weaver/visions/maquettes/nect4r/` dans rag3db.
- **Sessions** : nect4r-main (console), arbre principal (serveur, clés), embarquement (plan, lots 3 à 6), nect4r-2 (prix).

## t0w3r

- **Pas encore de front** : plans dans `docs/t0w3r/02-12-2026/` (phase 0, l'admin et le coffre, la ruche seule et
  l'ensemble) ; module générique `extension/rag3weaver/src/infra/`.
- **Maquette** : `extension/rag3weaver/visions/maquettes/t0w3r/` (accueil et console : plan joué à blanc, accord,
  retour en arrière).

## Le site de Luciform Research

- **Dépôt** : `L-Defraiteur/luciformresearch-site` (privé ; Next.js en export statique). Worktree à la tablette :
  `~/git_workspaces/t0w3r/02-12-2026-site-front`.
- **Construire et voir** : `npm run build`, puis `python3 -m http.server 8765` dans `out/` (racine « / » ; liens
  absolus). Contrôles : « rien d'un tiers » au build, `npm run check:layout` (Chromium sans tête : position du logo,
  hauteur des en-têtes produits, logo de chaque carte).
- **Marque** : `public/brand/` (logo LR en SVG, `lr-logo-sunrise.svg` animé), sources et générateurs dans
  `brand/sources/` ; logos produits dans `public/logos/` (sources notées).
- **Backend** : l'entrée publique de rag3weaver (`/public/search`), puis les comptes OIDC (S3, en cours).
- **Session** : t0w3r-2. Pas en ligne ; noindex partout.

## lucivy

- Pas de front : bibliothèque (public, MIT). README avec le logo : PR lucivy #74, à fusionner quand la CI est verte.

## Les artefacts claude.ai

Ceux des produits sont copiés dans `extension/rag3weaver/visions/maquettes/` (voir son README). Les autres
artefacts du compte ne concernent pas ces produits.
