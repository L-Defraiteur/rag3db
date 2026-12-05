# Pousser un lot sur master

Ce qui est en vigueur le 25 octobre 2026, rassemblé par c7 depuis le fil et les mémoires des
sessions. Court, parce que chaque ligne a coûté un rouge ou un push perdu.

## Avant la passe

- **Tout nouveau travail a un ticket**, y compris une suite de lot, une mesure, une conception
  à compléter ou un signalement à une autre session. Créer ou compléter le ticket avant la
  transmission ; citer son chemin, le porteur attendu, les preuves et les critères de fin.
  Un envoi ne ferme pas le ticket. À la reprise, relier les actions encore sans ticket.
  Convention complète : `docs/tickets/README.md` et `docs/README.md`.
- **Un worktree par lot**, jamais l'arbre de Lucie (`~/git_workspaces/rag3db`) : on n'y commite
  pas, on n'y bascule pas, on n'y laisse rien. **Un seul target par session** (Lucie, 7 novembre
  2026) : le même dossier sous `~/.cache/rag3weaver-build/` (`target-<session>`), partagé par
  tous les worktrees de la session et gardé d'un lot au suivant ; pas un target par lot ni par
  essai. On passe d'un worktree à l'autre avec `RAG3WEAVER_TARGET_REPRENDRE=1` : la garde du
  target efface les empreintes des paquets locaux, qui se recompilent, et garde les dépendances.
  **Pourquoi** (mesure du 5 décembre 2026, `cargo test --no-run --lib` de la passe, `-j8`) : un
  target neuf coûte un bâti de dix minutes, et sccache ne le rattrape pas, car le chemin du target
  entre dans sa clé (zéro réutilisation d'un target à l'autre ; 846 sur 852 au même chemin, trois
  minutes).
  **Une passe à la fois par target** (5 décembre 2026) : la garde du target (`scripts/garde_target.sh`,
  `tenir_le_target`), `cargo_garde.py` et la passe épinglée tiennent un verrou exclusif du target pour
  toute leur durée ; une seconde passe sur ce target attend en disant laquelle le tient, ou refuse
  sous `RAG3WEAVER_TARGET_ATTENDRE=0`. Jamais de reprise sous un bâti en cours. **Pour attendre une
  passe, attendre son verrou** (`flock <target>/.verrou-de-passe true`), **pas un `pgrep`**, qui peut
  se trouver lui-même.
  **Son plafond est de 32 Go** (`run_e2e.sh`, `RAG3WEAVER_TARGET_MAX_GO`, 7 novembre 2026) : une
  passe complète sous le jeu large (check_features, la lib entière, l'étape navigateur, les e2e)
  pèse 19 à 26 Go, une rlib et un binaire de tests par jeu de features. Un target sous 32 Go
  n'est pas une accumulation : il ne s'efface pas en cours de lot.
- **La lib entière se joue avec ou sans `RAG3WEAVER_EMBED_SERVICE`** (depuis le lot du délai,
  « fix(délai): un délai partout », 8 novembre 2026) : un service d'embarquement qui ne rend pas
  fait rougir en N s (« service d'embarquement <adresse> muet après N s »), il ne fige plus. Du 7
  au 8 novembre, la lib entière se jouait **sans** service (règle de c7) : derrière un bge-m3 en
  file, le relecteur et l'OCR attendaient sans délai, et l'arrêt borné des réactions comptait son
  délai sur les deux fils du runtime du crate que ces attentes tenaient — la lib entière se
  figeait (ticket `docs/tickets/closed/2026-11-07-la-lib-entiere-se-fige-ou-rougit-par-intermittence.md`).
- **Un worktree est jetable** (vision du 6 novembre, « Un worktree est jetable, donc
  distribuable » ; Lucie, 7 novembre : 46 worktrees à luciepc ce matin, 32 déjà fusionnés). Un
  contrôle **en début de passe** refuse un worktree dont la branche est déjà atterrie
  (`git cherry origin/master HEAD` sans ligne `+`) ou dont la base a plus de **200** commits de
  retard sur master (`git rev-list --count HEAD..origin/master`, seuil à régler) : on l'efface et
  on en refait un neuf depuis master, on ne le rattrape pas.

  ```bash
  git fetch -q origin master
  [ -n "$(git cherry origin/master HEAD | grep '^+')" ] || { echo "ARRÊT : rien à pousser, branche déjà atterrie — effacer ce worktree"; exit 1; }
  r=$(git rev-list --count HEAD..origin/master)
  [ "$r" -le "${RETARD_MAX:-200}" ] || { echo "ARRÊT : $r commits de retard sur master — effacer ce worktree et repartir de master"; exit 1; }
  ```
- **Identité gmail** (`user.email = luciedefraiteur@gmail.com`), vérifiée avant chaque commit ; pas
  de ligne d'attribution dans les messages.
  Pour une fusion avec `gh pr merge` depuis luciepc, ajouter explicitement
  `--author-email luciedefraiteur@gmail.com` : la configuration Git locale et
  le bon login GitHub ne fixent pas l'adresse auteur choisie par l'API.
  Vérifier l'auteur du commit retourné ; ne jamais réécrire un commit poussé
  pour corriger son identité. Incident documenté dans
  `docs/lucivy/tickets/2026-12-02-la-fusion-github-utilise-ladresse-professionnelle.md`.

- **Chaque commit poussé sur sa branche dans la minute** (`origin/<nom-du-lot>`), rien ne reste en
  local, et aucun travail ne reste sur luciepc.
- **Après un rebase ou un amend, un nom de branche neuf** (`-2`, `-3`) : jamais de force, jamais
  d'amend d'un commit déjà poussé.

## La passe (à luciepc, sous `poste cpu`)

**Les places du poste (21 nov. 2026)** : on déclare la ressource qu'on prend, jamais « lourd » sans dire laquelle (Lucie). `poste cpu -- <commande>` prend une place de cœurs ; `poste gpu <Gio> [--cpu] -- <commande>` prend de la mémoire de carte (luciepc : card2, toute la semaine ; la tablette : le week-end, en laissant 30 Gio ; card0 la nuit, de 1 h à 8 h, sans seat1, seulement avec `--disposable` et un timeout). `poste lourd` reste un alias de `cpu`. **Bâtis et passes à luciepc** : la tablette n'a qu'un To, et son disque plein a gelé l'écran de Lucie le 21 novembre.

**Une passe se fige sur un SHA, et rien ne dort en local (Lucie et c7, 2 déc. 2026).** Les témoins se commitent et se
poussent ; le rouge se joue sur **leur SHA** ; le correctif se commite et se **pousse aussitôt** ; le vert se joue sur
le SHA de la tête. Jamais une passe par nom de branche (`checkout origin/<branche>`) : la branche bouge pendant la
passe. C'était la raison de garder un correctif en local, un patch ou des fichiers non commités, le temps du rouge :
du travail qui ne vivait que sur un disque, parfois des heures (« et si demain mon pc brûle ? », Lucie). L'outil :
`tools/poste/red-then-green.sh <session> <sha-témoins> <sha-tête> -- <commande de test>`, sous `poste cpu`. Il crée deux
worktrees détachés, initialise les sous-modules, prend un target par SHA, exige un rouge **d'un test** (pas d'une
compilation) puis un vert **d'un test joué** (pas « 0 passed »), efface tout, et laisse l'attestation dans
`~/.cache/rag3weaver-build/<session>/red-then-green-<sha-tête>.log` (dernière ligne `RED-THEN-GREEN GREEN`). Son
témoin : `tools/poste/test_red_then_green.sh`.

**Depuis le pousseur, l'auteur ne joue plus la passe complète (c7, 19 nov. 2026).** Pour déposer un lot au pousseur,
l'auteur prouve **son témoin, rouge puis vert**, et **les suites qu'exigent ses chemins** (`tools/poste/required_suites.txt`),
les plus courtes. La passe complète (lib entière, check_features, e2e_code, e2e_lectures) est jouée **une fois, par le
pousseur**, sur la tête du moment. Le 19 novembre, le poste de luciepc tenait quatre lourds et six en attente, presque
tous des rejeux d'auteurs que le pousseur allait refaire. Une passe complète d'auteur ne se justifie que pour un lot qui
touche une suite lourde partout (le catalogue, l'index) : l'auteur le dit en déposant. Le dépôt et la file :
`docs/optimiseur/18-11-2026/02-le-pousseur.md`.

**Les docs aussi passent par le pousseur, et personne ne pousse direct sur master (c7, 21 nov. 2026, 00 h 2x).** Le
20 novembre au soir, deux tickets déplacés dans `closed/` avec un État « ouvert » (le `git mv` commité sans le `git add`
du fichier corrigé) ont mis `check_tickets` rouge sur master et retenu toute la file rust ; l'un était passé par le
créneau 2, qui ne jouait pas la garde des tickets, l'autre par un push direct, que le pousseur ne pouvait pas voir ; et
un commit de docs poussé direct pendant le push d'un lot rust avait coûté une passe entière à 19 h 24. Depuis : un
ticket, une page, une correction de docs se déposent en train docs (`… enqueue <id> <branche> <tête> docs - - - -
<session>`, avec `VUE=`), qui passe en une minute et joue `check_tickets` sur l'arbre reposé avant de pousser
(`pusher-tickets-partout`) ; aucun push direct sur master, même de docs. Avant de déposer un ticket fermé :
`git status --porcelain` vide, et le contrôle joué sur ce qui est commité (`git show HEAD:<chemin>` ou
`git archive HEAD`), jamais sur l'arbre de travail.

**Un lot rust se dépose avec son attestation check_features (20 nov. 2026, c7, lot pusher-attestation).** Le 20
novembre, trois lots ont été rendus rouges à check_features dans la même nuit : un `cfg` de feature manquait, le
pousseur l'a vu, jamais leur auteur. Chaque fois, un train était perdu et un rang à reprendre. Depuis 11 h 04, le
pousseur refuse à l'enqueue un lot rust sans attestation. Les lots docs et scripts en sont exempts.
1. Sur la tête exacte que l'on dépose, arbre propre, sous-module à jour : sans `git submodule update --init`,
   `sans-feature` rougit sur « failed to get codeparsers ». La commande, depuis `extension/rag3weaver` :
   `POSTE_MEM_MAX=32G CARGO_TARGET_DIR=<target> ~/.cache/rag3weaver-build/poste cpu timeout 50m bash scripts/check_features.sh > <journal> 2>&1`
   Le journal commence par `TÊTE <hash>` et `ARBRE propre`, et finit par `CHECK_FEATURES VERT 8/8`.
2. Le dépôt passe le journal sur l'entrée :
   `ssh -T lucied@luciepc "CHECK_FEATURES_LOG=- bash .cache/rag3weaver-build/pusher.sh enqueue <id> <branche> <tête> rust <témoin> <suite> <suites en plus> <parent> <auteur>" < <journal>`
   À luciepc même : `CHECK_FEATURES_LOG=<journal> bash ~/.cache/rag3weaver-build/pusher.sh enqueue …`.
3. Un refus dit pourquoi : pas d'attestation, une autre tête, un arbre modifié, ou une dernière ligne qui n'est pas
   `VERT n/n`. Une tête qui change, par une repose ou un commit de plus, demande une attestation rejouée. Le pousseur
   garde chaque attestation dans `pusher/attestations/`.
4. Une tête plus ancienne que le `check_features.sh` qui écrit `TÊTE` et `ARBRE` (20 nov. 2026, c7) s'atteste avec la
   version de master, posée **en fichier non suivi dans `extension/rag3weaver/scripts/` de l'arbre de cette tête**, par
   exemple `git show origin/master:extension/rag3weaver/scripts/check_features.sh > scripts/check_features_du_maitre.sh`,
   puis `bash scripts/check_features_du_maitre.sh`. Copiée ailleurs, elle ne trouve ni ses aides ni la tête. Le fichier
   non suivi ne rend pas l'arbre « modifié » : l'état de l'arbre ignore les fichiers non suivis.

**L'empreinte de l'analyse (20 nov. 2026, codeparsers, au mot de c7 ; en vigueur depuis l'atterrissage du garde-fou
`codeparsers/analysis-fingerprint`).** Un lot qui change le texte d'un scope, son découpage, sa candidature ou ses
arêtes monte `REGLES_DE_L_ANALYSE` (`extension/rag3weaver/src/code.rs`, avec sa ligne d'historique) **dans le même
lot**, et il ajoute la ligne `<règles> <empreinte>` à `extension/rag3weaver/tests/fixtures/empreinte_analyse.txt`. C'est
vrai aussi d'un pointeur codeparsers qui change l'analyse.
Le témoin `empreinte_de_l_analyse::l_empreinte_de_l_analyse_ne_change_qu_avec_les_regles` (lib, feature `code`, joué par
le pousseur à chaque lot) analyse un corpus figé de sept langues (`tests/fixtures/empreinte_analyse/`). Il rougit quand
l'empreinte change sans que le numéro monte, et quand le numéro monte sans que sa ligne soit notée. Son message donne la
ligne exacte à copier.
Sans montée, une base reçoit le changement fichier par fichier, et le lot suivant qui monte les règles l'applique d'un
coup et en porte le chapeau. C'est arrivé le 20 novembre : 57bfc142bf (14 novembre, le contenu d'un scope borné à ses
octets) a coûté dix points de recherche à la bascule de luciepc. On ne touche pas au corpus figé pour faire passer le
témoin : un lot qui en a besoin le dit dans son message.
**Un corpus qui change remplace la ligne du numéro courant** (c7, 20 nov. 2026) : le lot prouve d'abord, par un commit
qui ne touche pas le corpus, que l'empreinte calculée est encore celle notée ; puis il ajoute ses fichiers au corpus et
remplace la ligne du numéro courant par la nouvelle valeur, en citant la preuve dans son message. Une analyse qui change
monte le numéro ; un corpus ne monte jamais les règles, ce qui ferait repasser les bases pour rien.

**Toute passe lourde part sous `timeout`, dans `poste` (c7, 15 nov. 2026, rappel de la règle du 10 octobre)** : `poste cpu timeout <N> <commande>`, aux deux postes, lib comme batterie. Le 15 novembre, un `cargo test --lib` sans borne a tenu la seule place lourde du portable 80 minutes à 1,7 de charge : des témoins attendaient un superviseur sans délai, et quatre passes attendaient derrière. Une attente sans borne dans un test est un défaut du produit à écrire (le produit a un délai réglé et le dit), pas une raison de laisser la place.

**Mémoire (c7, 13 nov. 2026)** : **32 Gio pour toute validation**, l'invariant de `scripts/confiner_validation.py`. `poste` garde son défaut de **40 Gio pour les bâtis**. Donc `run_e2e.sh` se lance seul (il prend `poste` avec 32G), ou bien `POSTE_MEM_MAX=32G poste cpu … run_e2e.sh` : sous un `poste cpu` sans cette variable, la portée existe déjà à 40 Gio et le confineur refuse la passe.

**Journaux (c7, 13 nov. 2026)** : après le push, les journaux de la passe **s'archivent** (sous `~/.cache/rag3weaver-build/archives/<lot>-<date>/`), ils ne s'effacent pas ; seuls le worktree et les targets s'effacent. Un rouge vu pendant la passe reste lisible après coup : un journal effacé a privé everything declarative de la vue d'un rouge du navigateur.

**Le rejeu court d'un lot d'une ligne (c7 et recherche, 14 nov. 2026)** : un lot qui ne touche ni l'arrêt, ni le bus, ni le code indexé (une ligne de lib, un crochet de test) n'a pas à rejouer `e2e_lectures` et `e2e_code`. Le script de passe de recherche (`~/.cache/rag3weaver-build/passe_epinglee.sh`) prend `SUITES=<liste>` (séparée par des virgules), qui remplace la liste des suites e2e, ou `SUITES=-`, qui n'en joue aucune. Le témoin, check_features avec sa preuve, la lib entière et le témoin navigateur restent. **Un journal de passe se produit par la passe, jamais à la main** : la garde le lit comme preuve, et un journal composé, même des seuls vrais résultats, la contourne (le 14 novembre, la ligne `try_update` a refait sa passe entière pour cette raison).

**La passe épinglée vit dans le dépôt** (c7, 14 nov. 2026) : `tools/poste/passe_epinglee.sh`, avec son témoin
`tools/poste/test_passe_epinglee.sh`. Les postes l'appellent par sa copie `~/.cache/rag3weaver-build/passe_epinglee.sh`,
recopiée depuis master au mot de c7 (sha256 avant et après, l'ancienne gardée), comme `push_garde.sh`. Une copie du cache
qui diffère du dépôt se corrige dans le dépôt, puis se recopie : jamais à la main dans le cache.
**La recopie elle-même** (15 nov. 2026, relevé de recherche) : `install -m 755 <copie de master> <cible>`. `git show` ne
porte pas le mode, et un `cp` par-dessus réécrit l'inode qu'une passe en cours lit peut-être encore. L'ancienne se garde
par `cp -p` en `.avant-<lot>`. Ensuite, relire le sha256 et le mode, puis jouer le témoin du script contre la copie posée.

### Portée commune des validations Linux

`run_e2e.sh` et `scripts/temoins_navigateur.sh` entrent désormais par
`scripts/confiner_validation.py`. La primitive prend le vrai `poste` avant de poser
un marqueur, exige un plafond mémoire effectif d’au plus32Gio, pose HIGH=0 et crée
un bus de session privé sans répertoire d’activation. Elle contrôle les cgroups
des descendants et leur arrêt ; elle n’ouvre pas le bus de Lucie et ne change
aucun argument du navigateur ou de sa sandbox. Un marqueur seul, un reçu périmé,
un outil manquant ou une limite absente provoquent un refus explicite.

Pour une passe composée, posséder une seule portée et un seul budget :

```bash
python3 scripts/confiner_validation.py lancer --delai 2400 -- bash /chemin/passe-privee.sh
```

Les entrées e2e/navigateur appelées à l’intérieur vérifient le reçu du superviseur
vivant et héritent de son budget/bus/plafond ; elles ne reprennent pas de verrou ni
ne créent de scope sœur. Avec un poste extérieur, poser POSTE_MEM_MAX=32G **avant**
son acquisition ; un parent à40Gio n’est pas une preuve de32Gio et est refusé.
Le mode est acquis pour toute la portée : une commande imbriquée ne peut pas
transformer un verrou partagé en exclusif. Si la passe composée contient un
`run_e2e.sh --build` ou `--build-only`, choisir `lancer --mode mesure` dès l’extérieur
(et appliquer nice/ionice aux rebâtis ordinaires, sans déclarer une mesure de coût).
Les témoins argv des rebâtis couvrent l’entrée autonome ; ils ne prouvent pas un
upgrade de mode dans une portée déjà active. Une passe e2e sans rebâti utilise lourd.
Hors portée composée, `RAG3WEAVER_VALIDATION_TIMEOUT` fixe le délai global de l’entrée
(18000s e2e,600s navigateur par défaut). Réduire ces valeurs aux bornes du lot.
Le délai commence après acquisition et inclut l’arrêt/nettoyage ; aucun réessai.

Les preuves sont hors target sous `~/.cache/rag3weaver-build/validations/validation-*`
(recette/config, PID/starttime/cgroups/plafonds, code/verdict/quiescence). L’option
`--preuves <parent privé>` choisit un autre parent pour une passe composée. Les
seuls processus attribués sont arrêtés par pidfd ; un résidu après succès rend la
validation rouge. Le temporaire du bus n’est supprimé qu’après quiescence ; en cas
de détenteur subsistant il reste conservé et rouge. Les témoins CPU de la primitive
se jouent par `python3 scripts/test_confiner_validation.py`, sans Cargo/bus réel.


- **`RAG3DB_LIB` épinglée** par son identifiant complet au début de la passe
  (`rag3db-build-<hash>-Release-…`), jamais `courant` : une bascule le repointe pendant la passe.
  Quand la lib est plus vieille que le C++ de master, les e2e portent `RAG3WEAVER_MOTEUR_ANCIEN=1`.
- **`scripts/check_features.sh`** (cargo check --tests sous les jeux de features), puis **la lib
  entière** sous le jeu le plus large :
  `rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm` (`RAG3WEAVER_PG` posé).
- **L'étape navigateur** à part, après la lib : `FEATURES=… scripts/temoins_navigateur.sh`
  (`RAG3WEAVER_EXIGER_NAVIGATEUR=1`). Depuis l'IDE en React (25 octobre 2026), elle **exige les
  paquets React** de l'aperçu à chaud : une fois par poste, `scripts/paquets_react.sh <dossier>`
  (react, react-dom, scheduler, react-refresh épinglés, déballés par `npm pack`), puis
  `export RAG3WEAVER_PAQUETS_REACT=<dossier>` au début de la passe (à luciepc :
  `/home/lucied/.cache/rag3weaver-build/I-paquets-react`). Sans la variable ou sans le dossier,
  les témoins de l'aperçu rougissent en le disant : « RAG3WEAVER_PAQUETS_REACT ne désigne pas les
  paquets React : préparer par scripts/paquets_react.sh <dossier> ». Chrome ou Chromium sur le
  poste, et `RAG3WEAVER_PAQUETS_REACT` posé, c'est tout ce que l'étape demande.
- **Les e2e du changement** (une suite par appel de `run_e2e.sh`, lire « running N tests ») :
  `e2e_postgres` si `code.rs`, l'IR ou un gabarit sont touchés ; `e2e_lectures` si le bus,
  `Backend::run` ou l'hôte ; les `e2e_tx_*` si le catalogue ; `e2e_juge` et `e2e_equipier` (Gemini
  exigé, `RAG3WEAVER_EXIGER_GEMINI=1`, identifiants par le chemin de `.vault`, jamais leur contenu)
  si le juge ou l'équipier. Les trois lignes à poser au début de la passe, et rien d'autre (le crate
  lit lui-même ces deux variables ; le fichier ne se lit, ne s'affiche et ne se copie jamais) :

  ```bash
  export GOOGLE_APPLICATION_CREDENTIALS=$HOME/git_workspaces/rag3db/.vault/vertex-sa.json
  export GOOGLE_CLOUD_PROJECT=lr-hub-472010
  export RAG3WEAVER_EXIGER_GEMINI=1
  ```

  Sans `RAG3WEAVER_EXIGER_GEMINI=1`, les témoins Gemini se sautent (« ignored ») et la suite se dit
  verte à tort : lire « running N tests » et « 0 ignored » sur `e2e_juge` et `e2e_equipier`.
- Un témoin qui se saute n'est pas vert : `SAUTÉ` compte comme un rouge dans la passe.
- **Les bancs** ne sont pas des suites de la passe. Un banc à services (aujourd'hui
  `e2e_banc_fiches_classees`, sa voie : `RAG3WEAVER_BANC_VERTEX` avec la feature `openai-llm`, ou
  `RAG3WEAVER_BANC_DECIDE` et un llama-server) n'entre jamais dans l'e2e entier : `run_e2e.sh`
  l'écarte en le disant, ses variables posées ou non, et la passe se dit « complète hors bancs à
  services ». Il se joue **seul**, quand sa tentative ou son code change :
  `RAG3WEAVER_BANC_VERTEX=1 RAG3WEAVER_LLM=vertex ./run_e2e.sh --test e2e_banc_fiches_classees`,
  les identifiants Vertex par le chemin de `.vault`. Nommé sans sa voie, ou avec une voie dont la
  feature manque au jeu, il est refusé rouge avant tout bâti en disant quoi poser : c'est voulu,
  un banc sauté n'est pas un banc vert. Une mesure de durée (un banc de charge) se joue sous
  `poste mesure`.
- **Les tickets du lot se relisent** avant le push : `python3 extension/rag3weaver/scripts/check_tickets.py --lot origin/master` imprime ceux que le lot ouvre, ferme ou change d'état (l'index ne se compte plus à la main depuis le 7 novembre 2026 ; il se génère par `--index`).
- **Un contrôle qui ne trouve rien à juger est ROUGE**, jamais vert par défaut : un filtre ctest qui ne trouve aucun test (« No tests were found », code 0) a fait dire VERTE une passe dont la comparaison du banc n'avait pas tourné (hotfixs, 7 novembre 2026). Le verdict se lit sur la sortie qui juge (« bench matches », « running N tests »), pas sur un code de sortie seul.
- **Les e2e d'une passe se jouent sous le jeu large de features**
  (`rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm`) ; une
  suite **non jouée faute de feature est ROUGE** et nomme la suite, et le verdict dit « N suites
  jouées sur N attendues » (96 et c7, 7 novembre 2026 : `run_e2e.sh` sautait les suites sous
  `openai-llm` en prévenant seulement, et un témoin du pas 1 de M4 est arrivé sur master sans
  avoir jamais été joué). Lire « running N tests » de chaque suite du changement avant de dire
  vert.

- **Une suite rend son TMPDIR vide** (8 novembre 2026, lot residus-de-suite) : `run_e2e.sh` regarde
  le TMPDIR de chaque suite avant de l'effacer. Une suite qui y laisse quelque chose est ROUGE,
  avec la liste de ce qu'elle laisse, sauf si `tests/e2e/suites_qui_laissent_des_residus.txt` la
  nomme. Une entrée `<suite>` seule : elle en laisse à chaque passe, et propre, elle est rouge.
  Une entrée `<suite> <ticket>` : un résidu intermittent dont la cause est en ticket, dit
  « résidu connu : … ». Un lot qui rend une suite propre la retire de la liste dans son commit,
  prouvé par plusieurs passes propres, et le ticket le dit.
- **Un e2e entier arrête tout son arbre à l'échéance**, jamais le seul haut. Le 8 novembre 2026,
  `poste lourd timeout 14000` a expiré : la place s'est rendue, mais `run_e2e.sh` et son binaire,
  orphelins, ont tenu bge-m3 (7879) à 100 % de la carte une heure de plus. `timeout` ne signale
  que son fils. Le lanceur pose `run_e2e.sh` dans sa propre session (`setsid`), arrête son groupe
  entier (`kill -TERM -- -<pid>`, puis KILL) à son échéance ou s'il est lui-même arrêté (un
  `trap`), et le délai de `poste lourd` dépasse le sien. Après toute expiration, chercher les
  restes par l'exécutable du target (`readlink /proc/<pid>/exe`) avant de rendre la carte, et les
  arrêter par l'arbre de leurs pids, jamais par nom. Un e2e entier qui embarque en creux est un
  lourd GPU : il passe quand la carte est à personne. Une mesure qui tient la carte longtemps
  (e2e_charge_ingestion, près de deux heures) s'écarte d'un e2e entier par
  `RAG3WEAVER_E2E_SAUF="<suite> …"` (dite NON JOUÉE) et se joue seule sous `poste mesure`.

## Le push (sous `poste push`, dans le worktree de push)

**Le format C++ se contrôle à blanc avant le push (cœur, 15 nov. 2026)** : la CI juge avec clang-format-18, et le job de format joue de nouveau depuis le 15 novembre. Sur les fichiers du lot : `docker run --entrypoint sh rag3db-clang-format-18 -c "clang-format-18 --dry-run -Werror <fichiers>"` (l'image n'a pas de `clang-format` nu) ; un écart se corrige par un commit de format pur dans le lot.

- **Le verrou `poste push` ne couvre que le dernier pas** : fetch, rebase, push et les trois contrôles,
  une trentaine de secondes. La passe, et tout rejeu qu'un rebase imposerait, se jouent **hors verrou**,
  avant de le prendre. Si le rebase sous le verrou apporte du code, le script **s'arrête et rend le verrou**
  au lieu de rejouer dessous : on rejoue dehors, puis on reprend le verrou pour pousser. Un verrou tenu au-delà
  de 1 200 s se lit dans `poste --qui` ; on prévient la session, on ne touche jamais à son pid
  (7 novembre 2026 : une passe complète jouée sous le verrou a tenu 44 minutes, deux lots verts derrière).
- **Le rebase sur master au moment du push**, puis **le diff du rebase lu** :
  `git diff origin/master...HEAD --stat` (trois points), et ce que master a reçu depuis la base :
  si du code est arrivé sous `extension/rag3weaver` (hors `.md`, hors `src/` et `test/` du moteur,
  qui ne sont pas liés par la lib épinglée), **la passe se rejoue** sur le nouveau master ; des docs
  ou du C++ du moteur seuls : rebase sans rejeu.
  **Ce qui compte comme du code** (13 novembre 2026, `tools/poste/push_garde.sh --code-apporte`) : le
  Rust, le Cargo, `src/`, `ir/`, `ui/`, les gabarits, les tests, `tools/rust_api`, `extension/vector`, le
  sous-module, les scripts de passe, et tout fichier dont le nom apparaît dans ce code ou dans un script
  qu'il appelle ; un outil de mesure que rien de joué n'appelle (`scripts/oracle_lsp.py`) compte comme de
  la doc. La garde vit dans le dépôt (`tools/poste/`, son témoin `test_push_garde.sh`) ; la copie qu'exécute
  `poste push` est `~/.cache/rag3weaver-build/push_garde.sh` aux deux postes, et **c'est elle qui fait
  autorité** : un lot ne peut pas affaiblir la garde qui le juge. Elle dit à chaque push son hash et celui
  du dépôt, et « garde en retard sur le dépôt » quand ils diffèrent, sans refuser. **La recopie au cache des
  deux postes se fait après la relecture du changement et sur le mot de l'orchestration, jamais au push.**
  **Un dossier de journaux neuf par passe** (14 novembre 2026, relecture de recherche sur garde-pile) : la garde
  cherche la lib de la passe dans tous les `*.log` de ce dossier, et ne sait pas quel journal est de quelle
  passe. Un vieux journal qui nomme la même lib masquerait une passe dont aucun journal n'en nomme. Une passe
  écrit donc dans un dossier vide (le renommer en `<dossier>.vieux` avant de relancer), et `resume.log` y est
  le dernier fichier écrit.
- **Le garde du rebase en conflit**, juste après le rebase et avant toute lecture de HEAD :

  ```bash
  git rebase -q "$M" || true
  d=$(git rev-parse --git-dir)
  if [ -d "$d/rebase-merge" ] || [ -d "$d/rebase-apply" ]; then
    echo "ARRÊT : rebase en conflit"; git status --short | grep '^UU'; git rebase --abort; exit 1
  fi
  ```

  Un `[ ! -d … ] && echo …` n'est pas un garde ; pendant un rebase arrêté, HEAD est la tête de
  master, le contrôle d'ancêtre passe, et `git rev-parse HEAD` rend un hash qui n'est pas le lot.
- **Master se relit juste avant le push**, pas seulement au départ de la passe (96, deux courses
  perdues le 7 novembre 2026) : si master a bougé **sans Rust** sous `extension/rag3weaver`, le
  tour repose le lot dessus (rebase) et pousse ; s'il a bougé **avec du Rust**, il repose et
  rejoue court (`check_features`, la lib entière, les e2e du changement), puis relit encore. **Trois
  fois au plus**, puis il demande une fenêtre à c7. C'est la seule façon d'atterrir sans fenêtre
  quand les pushes se suivent à l'heure.
- **Le push de master dans `if grep -qx VERT`**, jamais enchaîné après la passe par `;` ou `&&`.
- **Les trois contrôles lus avant de dire « poussé »** : `git status --short` propre, aucun
  rebase en cours (`rebase-merge`, `rebase-apply`), et `git log -1 origin/master` après un `fetch`
  égal à HEAD.
- Deux passes qui écrivent le même journal, c'est deux passes : une passe arrêtée se relit
  (`pgrep` de ses propres pids, jamais par nom) avant d'en relancer une dans le même worktree.
- **Le verdict de la CI pour un commit** se lit sur le run qui l'a joué, ou sur le premier run
  plus récent qui a fini. Un « cancelled » sans job est un run remplacé par le suivant : GitHub ne
  garde qu'un run en attente par groupe, et sur master le run qui tourne n'est jamais annulé. Ce
  n'est pas un échec. Le bandeau de `poste push` dit le dernier run fini (c7, 8 novembre 2026).
- Le hash va à c7 ; les docs seules se poussent sans verrou ni passe (voir
  `extension/rag3weaver/docs/optimiseur/11-octobre-2026-15h27/01-poste-push.md`).

## Après

- **Le script de push efface lui-même le worktree, sa branche locale et le target du lot, juste
  après les trois contrôles** — dans le même script, pas « plus tard » (Lucie, 7 novembre 2026) :

  ```bash
  depot=$(git rev-parse --path-format=absolute --git-common-dir); depot=${depot%/.git}
  branche=$(git rev-parse --abbrev-ref HEAD)
  # Preuve hors cible et hors administration : copie fidèle préparée séparément.
  # Répéter --archive pour chaque racine administrative qui serait détruite.
  # La garde ne copie rien, ne répare rien et refuse toujours le partage.
  python3 "$W/extension/rag3weaver/scripts/garde_worktree.py" \
    --depot "$depot" --worktree "$W" --rapport "$RAPPORT_NEUF_HORS_CIBLE" \
    --archive "$ADMIN_DETRUITE" "$COPIE_FIDELE_HORS_CIBLE" || exit 1
  cd "$depot" && git worktree remove --force "$W" && git branch -D "$branche"
  rm -rf "$TARGET"
  echo "EFFACÉ : worktree $W, branche $branche, target $TARGET"
  ```

  La branche distante reste (rien ne s'efface sur origin sans Lucie). Les worktrees de luciepc
  suivent la même règle à la fin de chaque lot, plus seulement à la fin de la session.
- **Avant tout retrait de parent**, inventorier les administrations Git qui seraient détruites
  (celle du worktree et les administrations de sous-modules, y compris les résidus). Le lanceur
  préserve séparément leurs copies fidèles hors cible ; `garde_worktree.py` compare types, modes,
  propriétaires, dates de modification et empreintes des fichiers, sans afficher leur contenu.
  `--archive ADMIN COPIE` désigne chaque racine détruite (une copie d'une racine couvre ses
  administrations imbriquées) ; une administration commune hors zone détruite ne se copie pas.
  Aucune sélection sémantique des références « utiles » : index, références, reflogs, objets et
  configuration de chaque administration détruite doivent tous être préservés.
  Une administration partagée avec un autre worktree est **toujours refusée**, même archivée.
  Une ambiguïté, une copie différente, un verrou, des données locales/ignorées non préservées
  ou un rapport déjà présent refusent le retrait. Le rapport JSON est créé exclusivement hors
  cible, hors administration et hors copie. Garder copies et rapport, ne pas réessayer en force.
  Un lien source suivi dans l'index en mode 120000, inchangé et dans un arbre propre est une
  feuille : readlink/lstat sont enregistrés sans suivre sa cible. Lien source modifié ou non
  suivi, racine/admin/copie/.git liés restent refusés. Les administrations séparées sans nom
  `.git` sous les sources sont aussi inventoriées et attribuées par Git avant retrait.

  Les checkouts sont attribués par leurs **ancrages vérifiés** : source `.git`,
  core.worktree explicite et allers-retours avec l’administration ; les inscriptions
  liées exigent gitdir/commondir réciproques. `git --git-dir ... worktree list` ou
  `--show-toplevel` ne prouvent pas une source : après deinit ils peuvent rendre le
  cwd ou l’administration. Ne jamais changer de cwd ou réécrire core.worktree pour
  faire passer une garde.

  Une administration de sous-module désinitialisée reste inventoriée et archivée.
  L’état `desinitialise` exige une preuve positive : .gitmodules, gitlink160000
  stage0, rangement privé attendu sous modules/nom, source vide ou absente et zéro
  inscription liée. Absence de core.worktree seule, source non vide, partage,
  ancrage cassé ou configuration ambiguë restent rouges. La garde ne lance aucun
  deinit/prune/repair et ne supprime aucun contrôle d’archive.

  Le propriétaire du lot relit le **nouveau** script qualifié intégré et son hash,
  prépare les archives fidèles à l’état courant, puis produit un rapport frais hors
  cible. Une ancienne garde rouge ou une ancienne copie du script ne se convertit
  pas en autorisation de retrait. En particulier, le correctif de l’inventaire ne
  retire pas de lui-même les ressources du porteur ; celui-ci vérifie quiescence,
  fidélité des copies et rapport VERT sans nouvelle mutation entre garde et retrait.
  La quiescence relève du propriétaire ; une réussite est périmée dès qu'un état change avant
  le retrait. La garde ne supprime ni ne répare et ne garantit pas l'arrêt de writers tiers.
  Incident : `docs/codeparsers/tickets/2026-11-11-le-nettoyage-du-parent-invalide-un-worktree-de-sous-module.md`.
- Les rapports de session (`01-rapport`, `02-knowledge-dump` du jour) se tiennent à jour après
  chaque lot et citent les tickets de ses actions et de ses suites. Tout nouveau travail reçoit
  un ticket dans le dossier de son porteur, ou `docs/tickets/` si celui-ci reste à attribuer.
  Travail terminé ou abandonné : `git mv` vers `docs/tickets/closed/` et État mis à jour dans
  le même commit, avec la preuve de réalisation ou la raison de l’abandon. Un blocage ou un
  transfert ne vaut pas clôture.
- **Le README suit ce que l'utilisateur voit** (Lucie, 8 novembre 2026) : un lot dont la ligne de
  `docs/nouveautes.md` change ce que l'utilisateur voit ou fait — un outil, une commande, un
  réglage, un comportement visible — met aussi à jour le README concerné (`README.md` à la racine,
  `extension/rag3weaver/README.md`) dans le même lot. Sinon, un rattrapage des README depuis
  `nouveautes.md` toutes les semaines.

## Un lot du moteur seul (C++) : une seule recette (16 novembre 2026)

Un lot qui ne touche que `src/`, `test/`, `extension/vector`, les CMakeLists et `cmake/` passe par la **voie des suites
C++ transférables** de `push_garde.sh` (`cpp_transferable`) : ses suites C++ ne lient pas le Rust, elles ne se rejouent
pas parce que du Rust a atterri. La commande est la même que pour tout lot :

```
poste push <session> -- bash push_garde.sh <worktree> <journaux>   # dans un if grep -qx VERT
```

La « lib de toute la passe » que la garde cherche dans les journaux est **le BUILD_ID du moteur bâti depuis la tête du
lot** (`rag3db-build-<40 hex>…`), que les binaires de test écrivent eux-mêmes ; on ne déclare pas la lib courante du
magasin, et on n'écrit jamais une ligne de lib à la main. Un lot moteur dont aucun journal ne nomme ce BUILD_ID est un
ARRÊT : la passe n'a pas joué les binaires de la tête. Ce qui a atterri ainsi la nuit du 15 au 16 : le SIGSEGV de la
colonne ajoutée, le pool saturé, le fichier de déversement.
