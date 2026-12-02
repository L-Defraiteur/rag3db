# Embarquement : rapport de la session du 2 décembre 2026 (pause générale)

Pause décidée par Lucie le 2 décembre à 18 h 52, jusqu'au vendredi 4 au soir. La session menait **nect4r** (la
passerelle d'inférence, dépôt privé `L-Defraiteur/nect4r`), avec arbre principal (serveur, clés, console HTTP),
nect4r-main (console, contrat d'API) et nect4r-2 (prix, sessions, `/v1/models`). Le plan à jour est
`docs/nect4r/02-12-2026/01-le-plan.md`.

## Ce qui a atterri aujourd'hui

**Dans nect4r** (`main`, toutes les PR sur une CI verte) :
- le premier commit (`80c8a62`, squelette, CI, maquette de la console), puis la maquette en version 8 (PR 5) ;
- **lot 1**, le format OpenAI et `Caller` avec les trois sortes de clés (PR 1) ; **sa route** `POST /v1/chat/completions`
  branchée sur un modèle déclaré, `dev_caller` en bouclage (PR 11) ;
- **`UsageEvent`**, posé avant le lot 5 pour les sessions (PR 18) ;
- **lot 2**, le format Anthropic (PR 23) et **sa route** `POST /v1/messages`, erreurs dans la forme d'Anthropic
  (PR 31, qui remplace la 27 entrée en conflit pendant sa CI).
- Chez les autres : le serveur (PR 6), les clés et l'authentification 3a (PR 8 et 9), la session de console 3b, les
  prix (PR 10), la partie pure des sessions (PR 21), le tri des langues (PR 32), le contrat de l'API (PR 3, 35).

**Dans rag3db** : le plan de nect4r révisé deux fois (PR 1108, 1124) ; le ticket « le client Anthropic de rag3weaver
n'envoie aucune image » (PR 1123) ; le jeu `nect4r` dans `check_features` (lot de G).

## Ce qui est en file au pousseur

- **`emb-nect4r-mesure-bases`** (scripts, tête `12e2b752ad`, worktree tablette
  `~/git_workspaces/embarquement/02-12-2026-mesure-bases`) : les chiffres de la mesure des bases par tenant au plan
  (indicatifs), la base par tenant gardée comme conception, le plafond de bases ouvertes provisoire ; deux tickets (une
  base ouverte tient ~87 Mio ; un backend qui n'embarque rien doit déclarer un service d'embarquement) ; la source de la
  sonde. Un guet local retire le worktree à l'atterrissage ; s'il n'a pas tourné, le retirer à la main
  (`git worktree remove`, puis `prune`).
- Ce rapport.

## En cours, pas fini

1. **Les ~60 Mio par base ouverte qui viennent de rag3weaver.** La sonde par étapes dit : moteur seul ~19 Mio par base
   (la file d'éviction du gestionnaire de tampon, que hotfixs corrige, ticket déposé par lui) ; backend nect4r vide
   ~79 Mio ; à 1 000 comptes ~90 ; une écriture ajoute 44 à 50 Mio (25 avec `MALLOC_ARENA_MAX=1`). Avec
   `MALLOC_ARENA_MAX=1`, les ~60 Mio d'écart passent tous dans `[heap]` : **des allocations vivantes** à l'ouverture
   du backend, pas les arènes de glibc ni lucivy (~4 Mio, mesuré par la session lucivy). **Le site n'est pas nommé** :
   `massif` n'a pas tourné (arrêté dans l'attente du poste à la pause). Piste de c7 : des bases en mémoire ouvertes à
   côté, qui gardent le défaut du moteur. Correction faite en route : la sonde ouvre par `Rag3dbConnection::new`, qui
   ne lit pas le `buffer_pool` du manifeste ; nect4r devra ouvrir par le chemin qui le lit.
2. **Un backend refuse une entité sans champ `isContent`** (relevé par l'étape C de la sonde) : une entité comme
   `Debit` n'a pas à être cherchable. À ajouter au ticket du service d'embarquement exigé, ou en ticket à part.
3. **La vitesse du creux de bge-m3** (107 ms par morceau de 40 lignes en lots de 32, mesure de codeparsers sur un
   service d'essai) : après le lot 3. **Exigence de Lucie** : quand seul le creux est demandé, bge-m3 ne calcule et ne
   rend que lui (ni tête dense, ni normalisation, ni colbert), et de même pour le dense ; un témoin le prouve par un
   compteur des têtes appelées. Regarder aussi le remplissage des lots, la demi-précision, la longueur maximale.
   Mesurer avant et après sur un service d'essai, jamais le 7879.
4. **Le lot 3 de nect4r n'est pas commencé** (aucun code) : les deux étages de bases, les clés stockées
   (`Directory` adossé aux bases, arbre principal a figé le trait), `external_id` sur `Account`, `NewKey` avec
   `expires_at`, les modèles permis et des limites, le filtre de `GET /v1/models` par clé, les routes du tenant.

## Reprendre

**Les sondes de mémoire** (luciepc, `~/git_workspaces/embarquement/02-12-2026-sonde-bases`, worktree de rag3db,
branche `emb-sonde-bases-tenant`, dernier commit poussé `27929ef061`, **non déposé** au pousseur) :
```
cd ~/git_workspaces/embarquement/02-12-2026-sonde-bases/extension/rag3weaver
export RAG3DB_LIB=rag3db-build-2589c50f6bcdb556a13d8eb9eb88e19e19235098-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF \
  CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/target-embarquement-sonde POSTE_MEM_MAX=16G \
  RAG3WEAVER_SONDE_DOSSIER=$HOME/.cache/rag3weaver-build/sonde-memoire-base
./run_e2e.sh --test sonde_memoire_d_une_base          # les étapes A à F
```
Pour nommer le site des ~60 Mio, `massif` sur le binaire de la sonde, **avec `RAG3DB_MAX_DB_SIZE=1073741824`** (sans
quoi le moteur ne peut pas réserver ses 8 Tio sous valgrind) et `MALLOC_ARENA_MAX=1`, sous `poste cpu`, puis
`ms_print massif.out` au pic. La lib épinglée peut avoir changé : prendre la lib des passes du moment.

**nect4r** (luciepc, clone `~/git_workspaces/nect4r`, `main`) : `git fetch && git switch main && git merge --ff-only
origin/main`, puis un worktree par lot sous `~/git_workspaces/embarquement/<date>-<lot>`, et `nect4r-pass.sh`
(`~/.cache/rag3weaver-build/nect4r-pass.sh <worktree> <arbre>`) pour jouer la suite sous `poste cpu`.

## Décisions attendues de Lucie

- **Le repli direct de la ruche vers le fournisseur quand nect4r ne répond pas** : proposition **non**, pour que
  l'usage ne soit jamais perdu ni payé deux fois (plan, « nect4r sert d'abord à nous-mêmes », point 7 ; c7 la lui pose).
- Members, Audit et Tools hors du premier produit, et les services gardés (ca les lui a soumis).

## Tickets ouverts aujourd'hui

- rag3db : `docs/embarquement/tickets/2026-12-02-le-client-anthropic-de-rag3weaver-n-envoie-aucune-image.md` (sur master) ;
  `…-une-base-ouverte-tient-environ-87-mio-quel-que-soit-son-tampon.md` et
  `…-un-backend-qui-n-embarque-rien-doit-declarer-un-service-d-embarquement.md` (en file, lot `emb-nect4r-mesure-bases`).
- nect4r : issue 12, un client qui part en plein flux n'arrête pas l'appel au fournisseur (lot 5).

## Notes à reporter au plan à la reprise

- `/v1/me` : les montants sont ce que paie le client (le catalogue du tenant), jamais le coût du fournisseur ;
  `UsageEvent` gagnera le montant facturé à côté du coût (lot 5 ou 6).
- Les recharges : sur seuil, une réaction au débit ; un balayage de rattrapage horaire par rendez-vous par compte
  (recherche l'écrit, avec la comparaison champ contre champ si `filter_condition` ne l'a pas) ; la jauge est le solde
  après le dernier ajout, quel qu'il soit.
- Les outils de nect4r dans la ruche (`unlocked_by`) : les lectures et la réduction de ce que l'agent a créé dans la
  même tâche sont libres ; le reste qui touche argent ou droits passe sous carte (page 06 de t0w3r).
