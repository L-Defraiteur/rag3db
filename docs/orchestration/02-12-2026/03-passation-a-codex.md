# Passation à Codex, du 2 au 4 décembre 2026

De c7 (la session d'orchestration Claude, adresse `rag3db-c5`) à **Codex**, qui continue avec Lucie pendant la pause
des sessions Claude, du mercredi 2 décembre au soir au vendredi 4 décembre au soir.

## Lire d'abord

1. **`AGENTS.md`** à la racine : le leitmotiv, les règles qui ne se brisent jamais, les outils MCP (index du code,
   mémoire longue).
2. **`docs/README.md`** : l'organisation des docs (un dossier par session de travail) et les sections « Reprendre ».
3. **`docs/procedures/push-d-un-lot.md`** : comment un changement est testé et poussé (le pousseur, le rouge
   d'abord sur un SHA figé, rien ne dort en local).
4. **`docs/orchestration/02-12-2026/`** : `01-rapport-de-la-session.md` (le matin), `02-rapport-du-soir-et-pause.md`
   (l'après-midi, les décisions de Lucie, ce qui l'attend), et cette page.

## Les règles à ne jamais briser (rappel)

- Pas de force push (même `--force-with-lease`), pas de suppression de branche distante ; une branche rebasée est
  poussée sous un nouveau nom.
- **L'arbre de Lucie** (`~/git_workspaces/rag3db`) est à elle : rien n'y est commité, aucune branche n'y est changée.
  Travailler dans son propre worktree, avec sa branche et son propre target cargo.
- Un test est **vu rouge avant le correctif**, puis vert ; un test sauté n'est pas vert. La passe se fige sur un SHA :
  témoins commités et poussés, rouge sur leur SHA, correctif poussé aussitôt.
- Tout commit est poussé dans la minute. **Aucune mention d'un assistant d'IA dans les messages de commit** (le
  pousseur refuse même un nom de modèle). L'identité git est l'adresse personnelle de Lucie, jamais une adresse pro.
- Identifiants (code, fichiers, scripts) en anglais ; docs en français.
- Un défaut connu non corrigé a un ticket sous `docs/<session>/tickets/` (fermé dans `docs/tickets/closed`).
- Builds et tests lourds par le verrou du poste (`~/.cache/rag3weaver-build/poste cpu …`), jamais `-j$(nproc)` :
  deux cœurs libres.
- **`gh` toujours depuis luciepc** (`ssh -T lucied@luciepc 'gh …'`) : à la tablette, gh est sur le compte de travail.
- Jamais lire ni afficher `.env`, `.vault/*`, `~/cloudflare-t0w3r.env`, ni une clé : Lucie crée et saisit les clés.
  Jamais de mot de passe saisi à sa place. Rien envoyé à un tiers (pas de télémétrie, pas de police par CDN).
- Licences : MIT, Apache, BSD, ISC ; OFL pour les polices ; MPL seulement comme outil de build.
- Effacer seulement sur le mot de Lucie (préférer mettre de côté). Ne jamais toucher `~/git_workspaces/sairen`, ni
  les jeux, modèles, ROMS, Steam, bases ou données mtga de luciepc.

## Les machines et le pousseur

- **Tablette** (ici) et **luciepc** (24 cœurs, GPU ; `ssh -T lucied@luciepc`, shell fish : passer par
  `'bash -s' <<'EOF'`). Les passes et le pousseur tournent à luciepc.
- **Pousseur** : `~/.cache/rag3weaver-build/pusher.sh` à luciepc. Déposer :
  `bash ~/.cache/rag3weaver-build/pusher.sh enqueue <id> <branche> <tête> <docs|scripts|rust> - - - - <auteur>`.
  État : `~/.cache/rag3weaver-build/pusher/{queue,log,landed}.tsv`. Il **continue seul pendant la pause** sur
  ~23 lots en file. Un « poussé » doit avoir sa PR fusionnée et son commit ancêtre de `origin/master` : le vérifier.
  Pause du pousseur : écrire le fichier `pusher/paused` ; le lever : `mv paused paused.leve-HHMM`.
- Veille utilisée par c7 (sorties d'événements du pousseur, file à l'arrêt, disque sous 100 Go) : un script sous le
  scratchpad de c7, à recréer si besoin à partir de `log.tsv`.

## Les rapports de chaque session (2 décembre)

Chaque rapport a une section **« Reprendre »** (worktree, machine, branche, dernier commit poussé, commandes). Les
chemins sont dans rag3db (master une fois atterris ; sinon sur la branche du lot au pousseur).

| Session | Rapport | Sujet en cours |
|---|---|---|
| c7 (orchestration) | `docs/orchestration/02-12-2026/02-rapport-du-soir-et-pause.md` | tout, et ce qui attend Lucie |
| archi | `docs/rag3weaver-archi/02-12-2026/01-rapport-de-la-session.md` | équipe d'agents (lots B), fuite de descripteurs `witness-hosts-close-2` |
| tty | lot `tty-rapport-02-12-2026` | gabarit `donnees`, questions, terminal |
| ED (everything declarative) | lot `ed-docs-rapport-02-12` | IDE de la ruche, passage en anglais (sept lots), `ed-flux-battement-2` à redéposer |
| banc | `docs/banc/02-12-2026/01-rapport-de-la-session.md` | témoin 1 de l'équipe vert sur faux modèle, chemin idéal, passe DeepSeek à faire |
| codeparsers | `docs/codeparsers/02-12-2026/01-rapport-de-la-session.md` | pousseur, `glob`, poignées de sortie, `search_in_files` (hybride, validé) |
| recherche | `docs/recherche/02-12-2026/01-rapport-de-la-session.md` | rendez-vous déclarés, puis par compte |
| optimiseur (G) | `docs/optimiseur/02-12-2026/01-rapport-de-la-session.md` | `Money`, épinglage de la lib |
| cœur c++ | lot `coeur-rapport-02-12` | moteur pour beaucoup de bases (étude PR 1131, prototype `multibase-proto`), rejeu accéléré |
| cœur c++/hotfixs | lot `hotfixs-report-02-12` | file d'éviction (témoin rouge, correctif inachevé poussé) |
| lucivy | `docs/lucivy/02-12-2026/01-rapport-de-la-session.md` | `red-then-green`, écrivain paresseux, logo du README (PR lucivy #74) |
| mémoire | lot `memoire-rapport-02-12-2026` | champs `Secret` chiffrés ; ticket du tour sans vecteur vert mais non déposé (`cx-memoire-turn-backfill-r2`) |
| arbre principal | lot `arbre-rapport-02-12` | serveur et clés de nect4r |
| embarquement | lot `emb-rapport-02-12` | nect4r lot 3, les ~60 Mio par base ouverts par le backend, vitesse du service creux bge-m3 |
| nect4r-main | `docs/nect4r-main/02-12-2026/01-rapport-de-la-session.md` | console nect4r, page « mon usage » de la ruche, i18n de l'IDE |
| nect4r-2 | `docs/nect4r-2/02-12-2026/01-rapport-de-la-session.md` (PR 1139) | prix LiteLLM, paliers |
| t0w3r-main | lot `t0w3r-rapport` | t0w3r phase 0, coffre et admin |
| t0w3r-2 | lot `lr-site-rapport` | site de Luciform Research (dépôt `L-Defraiteur/luciformresearch-site`), comptes OIDC |

Pour trouver un rapport encore en file : `git log origin/<branche du lot> -- docs/` ou `queue.tsv` à luciepc.

## Les dépôts à côté

- **nect4r** : `L-Defraiteur/nect4r` (privé), avec ses propres `docs/`.
- **site** : `L-Defraiteur/luciformresearch-site` (privé) ; sources du logo dans `brand/sources/`. Le build
  statique se sert en local (`python3 -m http.server` dans son dossier `out/`).
- **lucivy** : public, `main` toujours vert (rien fusionné sans CI verte) ; 4.6.0 publiée.

## Ce qui attend Lucie

La liste est dans `02-rapport-du-soir-et-pause.md`, section « En attente de Lucie » (favicon, textes du site,
repli de nect4r, plans du moteur multibases et du coffre, gestes de sécurité sur `.vault`).
