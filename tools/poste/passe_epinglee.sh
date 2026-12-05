#!/bin/bash
# Une passe épinglée sur une lib du magasin (session recherche, puis toutes les sessions). Entrée dans le dépôt le
# 14 novembre 2026 (c7) : la copie du cache, appelée par des dizaines de scripts, n'était dans aucun dépôt et différait
# d'un poste à l'autre (luciepc disait RAG3WEAVER_MOTEUR_ANCIEN au résumé, le portable non). Cette version part de celle
# de luciepc. Les postes l'appellent depuis `~/.cache/rag3weaver-build/passe_epinglee.sh`, recopiée d'ici.
# Usage : passe_epinglee.sh <worktree> <dossier des journaux> <filtre du témoin> [temoins|-] [témoin navigateur de la lib]
#   avec « temoins » en 4e argument : le témoin seul (le rouge), sinon la passe entière :
#   le témoin, e2e_lectures, e2e_code, check_features (et la preuve), la lib entière
#   sous le jeu le plus large. Dernière ligne du résumé : VERT, ou ROUGE et l'étape.
set -u
W=$HOME/git_workspaces/$1
# **Le dossier des journaux est un nom**, sous ~/.cache/rag3weaver-build/ (15 novembre 2026, ticket d'hotfixs) : un chemin
# absolu s'y emboîtait en silence, et le verdict s'écrivait là où ni sa session ni la garde du push (qui lit
# ~/.cache/rag3weaver-build/<journaux>) ne le lisaient. Il est refusé, nommé ; la passe dit ensuite où elle écrit.
case "$2" in
  /*) echo "ROUGE passe épinglée : « $2 » est un chemin absolu ; le dossier des journaux est un nom sous $HOME/.cache/rag3weaver-build/ (la garde du push l'y lit)" >&2; exit 2 ;;
esac
J=$HOME/.cache/rag3weaver-build/$2
echo "journaux : $J"
FILTRE=$3
SEUL=${4:-}
[ "$SEUL" = - ] && SEUL=
mkdir -p $J
cd $W/extension/rag3weaver || exit 1
export CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/${CIBLE:-target-97} CARGO_BUILD_JOBS=8 CARGO_INCREMENTAL=0
# Les services d'embarquement : locaux à luciepc, par les tunnels ailleurs ; le régime doux
# hors de luciepc (l'écran de Lucie).
if [ "$(hostname)" = LuciePC ]; then
  # 7880 (granite-107m) et 7981 (son tunnel) sont arrêtés depuis le 12 novembre 2026, au mot de Lucie : ni l'un ni
  # l'autre n'est cité (un service cité qui ne répond pas fait attendre le client).
  export RAG3WEAVER_EMBED_SERVICE=127.0.0.1:7878,127.0.0.1:7879
  # La base de test de luciepc (rag3weaver-pg), pour e2e_postgres : un lot qui touche un gabarit la joue.
  export RAG3WEAVER_PG=postgres://rag3weaver:rag3weaver@127.0.0.1:5433/rag3weaver_test
  # Le repli des tests sur place (lot repli-de-l-aide d'embarquement, 15 novembre 2026) : un modèle qu'aucun service
  # listé ne sert (granite-107m, depuis l'arrêt de 7880) se charge sur l'iGPU de luciepc, card1, l'i915 ARL, qui ne
  # porte aucun écran (ses quatre sorties sont « disconnected », relevé d'embarquement). Jamais au portable : son seul GPU
  # porte l'écran de Lucie, et `igpu:0` l'y désignerait.
  export RAG3WEAVER_TESTS_REPLI_PERIPHERIQUE=igpu:0
else
  unset RAG3WEAVER_TESTS_REPLI_PERIPHERIQUE
  export RAG3WEAVER_EMBED_SERVICE=127.0.0.1:7979,127.0.0.1:7980
  export RAG3WEAVER_EMBED_CHAR_BUDGET=4096 RAG3WEAVER_GPU_DUTY=70
fi
export RAG3WEAVER_TARGET_REPRENDRE=1
# Épinglée : une bascule de `courant` ne change pas la lib sous la passe.
# 21 novembre 2026 (c7) : lib 4753938c9d, bâtie à e22dede600 avec le moteur HNSW de hotfixs (hnsw-lower-graph-bridge :
# les points isolés d'un index restent atteignables), symboles identiques à 4ad394f4d2, posée aux deux postes.
# 21 novembre 2026, 07 h (c7) : lib cb3624f3ec, bâtie à 3196d6f66f avec le second correctif HNSW de hotfixs
# (hnsw-delete-reachability), symboles identiques à 4753938c9d, posée aux deux postes.
# 21 novembre 2026, 08 h 2x (G) : lib 424ce93e56, bâtie à 4fcbe09fc3 avec dictionary-scan-guard de hotfixs, symboles
# identiques à cb3624f3ec, posée aux deux postes.
# 22 novembre 2026, 00 h 2x (G) : lib 2c4bddcd3c, bâtie à 05301576ba avec fsm-finalize-lock de hotfixs (la course de
# l'allocateur de pages), symboles identiques à 424ce93e56, posée aux deux postes ; verdict e2e_code et e2e_lectures
# VERTS, e2e_demon_hote rouge à l'identique sous 424ce93e56 (lucivy 4.4, commit_tagged), donc hors de la lib.
# 22 novembre 2026, 17 h 3x (G) : lib 6929acb98d, bâtie à 10b5dc12ac avec copy-first-line-wins de hotfixs (un COPY
# multi-fils gardait une ligne tardive au conflit de clé), posée aux deux magasins ; verdict e2e_code 36/36,
# e2e_lectures 28/28, e2e_demon_hote 27/27, VERT.
# 22 novembre 2026, 21 h 3x (G) : lib 4669d5f723, bâtie à 9f8b6ae3ca avec escaped-backtick-in-names de hotfixs,
# posée aux deux magasins ; verdict e2e_code 36/36, e2e_lectures 28/28, e2e_demon_hote 27/27, VERT.
# 23 novembre 2026, 08 h 3x : lib 3a2639714e, bâtie à d5034c8670 avec vector-index-special-names (les noms des tables
# d'un index vectoriel entre accents graves), posée aux deux magasins ; verdict e2e_code 36/36, e2e_lectures 28/28,
# e2e_demon_hote 27/27, VERT.
# 24 novembre 2026, 00 h 4x : lib fc64aca6f3, bâtie à ffd68fa780 avec region-delete-seed (un survivant d'une suppression
# de région gardé joignable dans la couche basse du HNSW), posée aux deux magasins ; verdict e2e_code 36/36,
# e2e_lectures 28/28, e2e_demon_hote 27/27, VERT.
# 2 décembre 2026, 03 h 0x (G) : lib 7c08a82e56, bâtie à master a446ef7d37 avec macro-param-special-names (un paramètre de
# macro entre accents graves, de hotfixs), posée aux deux magasins, planchers tenus (3) ; verdict e2e_code 36/36,
# e2e_demon_hote 27/27, e2e_lectures 27/30 avec les trois mêmes rouges sous fc64aca6f3 sur la même tête (le ticket
# 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas ; le service creux n'était pas déclaré à ce verdict), donc hors
# de la lib.
# 2 décembre 2026, 09 h xx (G) : lib 2589c50f6b, bâtie à master 5badab1d0d avec apostrophe-names (un nom écrit en
# littéral de chaîne, l'apostrophe échappée, de hotfixs), posée aux deux magasins, planchers tenus (3) ; verdict e2e_code
# 36/36, e2e_demon_hote 27/27, e2e_lectures 27/30 avec les trois mêmes rouges sous 7c08a82e56 sur la même tête, hors de
# la lib.
# 5 décembre 2026, 13 h xx (G) : lib 9cfa04514d, bâtie à master 3f447dd046 avec embedding-scan-state-cache-2 (le rejeu du
# journal à l'ouverture garde les états de lecture de groupe sous un index vectoriel, de cœur c++), posée aux deux
# magasins, planchers tenus (3) ; verdict e2e_code 36/36, e2e_demon_hote 27/27, e2e_lectures 27/30 sur ses trois rouges
# connus (ticket 2026-11-22-e2e-lectures-rougit-sur-master-quatre-cas) ; leur départage sous 2589c50f6b sur la même
# tête (RAG3WEAVER_MOTEUR_ANCIEN=1) : à venir, épinglé sans l'attendre à la demande de c7 pour débloquer la file.
# 5 décembre 2026, 14 h xx (G) : lib 8a1f2665a6, bâtie à master a40c05111d avec eviction-queue-untouched-3 (la file
# d'éviction ne touche plus ses pages à l'ouverture, de hotfixs) par-dessus le rejeu de 9cfa04514d, posée aux deux
# magasins, planchers tenus (3) ; verdict e2e_code 36/36, e2e_demon_hote 27/27, e2e_lectures 27/30 avec les trois mêmes
# rouges sous 9cfa04514d sur la même tête (RAG3WEAVER_MOTEUR_ANCIEN=1), hors de la lib. Le départage de 9cfa04514d
# sous 2589c50f6b, annoncé « à venir » plus haut, n'a pas été joué : cette lib est dépassée par celle-ci.
# 5 décembre 2026, 17 h xx (G) : lib 961c133384, bâtie à master 619b683e94 avec pk-index-empty-table-memory (une table
# de nœuds vide ne réserve plus 5,25 Mio pour son index de clé primaire, de hotfixs), posée aux deux magasins, planchers
# tenus (3) ; verdict e2e_code 36/36, e2e_demon_hote 27/27, e2e_lectures 27/30 avec les trois mêmes rouges sous
# 8a1f2665a6 sur la même tête (RAG3WEAVER_MOTEUR_ANCIEN=1), hors de la lib.
export RAG3DB_LIB=rag3db-build-961c13338495515ae2efa3dd9d7442791d01a4e7-Release-p12-v11-g17-s18-rcOFF-stOFF-asanOFF-tsanOFF-ubsanOFF
# Depuis le 20 novembre 2026 (fenêtre de G, train C++ train-20-11 : la quarantaine du dernier lecteur au point de
# reprise de hotfixs et la course des groupes du cœur) : lib 4ad394f4d2 (le commit moteur de master du train, mêmes sources que 501d7ccc90, BUILD_ID seul différent) posée aux deux postes, hôtes source baccb2ea6e
# (l'hôte répété de la bascule vers les versions) ; les passes de cette source ne demandent plus MOTEUR_ANCIEN.
# Avant : 6e2476d41 (19 novembre au soir), 7c2b506ec (19 novembre).
# Depuis le 19 novembre 2026 au soir (bascule de G, train du cœur : DROP qui attend les lecteurs, lock_tables) : lib
# 6e2476d41 posée aux deux postes, hôtes source 8328a87be8 ; les passes de cette source ne demandent plus MOTEUR_ANCIEN.
# Avant : 7c2b506ec (19 novembre, matin), 3d706f709 (18 novembre), 59ac9c86bc
# (16 novembre), 373b5477b (14 novembre),
# puis 29a7bc52a, 9bae60786, cbc06c3e1, dadbf0041.
# Le plafond du target de run_e2e.sh, 32 Go mesurés par G (d845744a2) : une branche d'avant garde 20.
export RAG3WEAVER_TARGET_MAX_GO=32
# Les paquets React des témoins de l'aperçu à chaud (scripts/paquets_react.sh), s'ils sont déballés.
[ -f $HOME/.cache/rag3weaver-build/paquets-react/react-refresh/package.json ] && export RAG3WEAVER_PAQUETS_REACT=$HOME/.cache/rag3weaver-build/paquets-react
FEAT=rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm
R=$J/resume.log
# La base testée, pour la garde hors pile (15 nov. 2026, note d'ED) : le dernier commit de master sous la tête.
git -C $W merge-base HEAD origin/master > $J/base 2>/dev/null || rm -f $J/base
echo "commit $(git -C $W rev-parse --short HEAD) — $(date '+%d/%m %H:%M') — lib ${RAG3DB_LIB:13:9}" > $R
# Les dossiers temporaires en mémoire vive (30 novembre 2026, c7) : à luciepc, sous la charge du disque, les bases et
# les profils de navigateur des suites font des milliers de petites écritures synchronisées ; un témoin de la lib
# tombait en 100 s sur le NVMe et passait en 1,2 s avec TMPDIR sous /dev/shm. La passe y prend son dossier quand la
# mémoire disponible et la place de /dev/shm dépassent PASSE_TMP_RAM_MIN_GO (24 Gio par défaut), l'efface en sortant,
# et le dit au résumé ; PASSE_TMP_DISQUE=1 garde le disque.
PASSE_TMP_RAM_MIN_GO=${PASSE_TMP_RAM_MIN_GO:-24}
dispo_go=$(awk '/^MemAvailable:/ {print int($2 / 1048576)}' /proc/meminfo 2>/dev/null)
shm_go=$(df -BG --output=avail /dev/shm 2>/dev/null | tail -1 | tr -dc 0-9)
if [ -z "${PASSE_TMP_DISQUE:-}" ] && [ -d /dev/shm ] && [ "${dispo_go:-0}" -ge "$PASSE_TMP_RAM_MIN_GO" ] && [ "${shm_go:-0}" -ge "$PASSE_TMP_RAM_MIN_GO" ]; then
  TMP_PASSE=$(mktemp -d /dev/shm/r3w-passe-XXXXXX) && export TMPDIR=$TMP_PASSE && trap 'rm -rf "$TMP_PASSE"' EXIT
  echo "TMPDIR en mémoire vive : $TMPDIR (${dispo_go} Gio disponibles, seuil ${PASSE_TMP_RAM_MIN_GO})" >> $R
fi
# Les non-jugés des suites, dits en première ligne du résumé (21 novembre 2026, c7) : la garde lit le commit testé sur la
# première ligne qui ne commence pas par « NON JUG ».
say_unjudged() { [ "${NJ_SUITES:-0}" -gt 0 ] && sed -i "1i NON JUGÉS : $NON_JUGES — $PREMIER_NJ" $R; return 0; }
rouge() { say_unjudged; echo "ROUGE $1" >> $R; exit 1; }
# **A witness the reposed tree does not hold is said so** (2 Dec. 2026, 13:58: a lot whose commits never reached the train
# was returned on « pas vu ok »): its function, searched in the tree the pass plays.
witness_in_tree() { grep -rqE "fn[[:space:]]+${1##*::}[[:space:]]*[(<]" src tests tty 2>/dev/null; }
# La règle 7 : un C++ du lot plus neuf que la lib épinglée se joue sous RAG3WEAVER_MOTEUR_ANCIEN=1, dit ici.
[ -n "${RAG3WEAVER_MOTEUR_ANCIEN:-}" ] && echo "RAG3WEAVER_MOTEUR_ANCIEN=$RAG3WEAVER_MOTEUR_ANCIEN : le C++ du lot est plus neuf que la lib ${RAG3DB_LIB:13:9}" >> $R

# **Les suites qu'exige le lot** (16 novembre 2026, ticket de c7) : master a rougi sur e2e_code_sync quand chaque passe
# disait « e2e_code 36/36 », le seul binaire e2e_code. tools/poste/required_suites.txt, dans l'arbre du lot, dit quels
# chemins exigent quelle suite ; elle s'ajoute à la passe, même sous SUITES, et la garde du push la redemande.
EXIGEES=""
if [ -x $W/tools/poste/required_suites.sh ] && [ -s $J/base ]; then
  EXIGEES=$(bash $W/tools/poste/required_suites.sh "$(cat $J/base)" HEAD) || rouge "suites exigées : required_suites.sh a échoué"
  [ -n "$EXIGEES" ] && echo "suites exigées par le lot : $(echo "$EXIGEES" | awk '{printf "%s%s (%s)", (NR > 1 ? ", " : ""), $1, $2}')" >> $R
fi
EXIGEES_NOMS=$(echo "$EXIGEES" | awk 'NF {print $1}' | tr '\n' ' ')
# **Un test non jugé n'est pas un test passé** (18 novembre 2026, ticket de c7) : un test qui dit « non jugé : … » et rend
# la main compte parmi les passés de cargo (e2e_lectures, sous une lib d'avant le format 43). Chaque journal est relu : ses
# non-jugés sont listés à part, comptés, et un non-jugé du témoin ou d'une suite exigée rend la passe rouge.
# **Un test sauté n'est pas un test passé** (21 novembre 2026, c7 : e2e_equipier rendait « 2 passed » en 0,00 s, ses deux
# cas sur le vrai Gemini écrivant « SAUTÉ … » et rendant la main) : une ligne SAUTÉ (ou SAUTE, SKIPPED, SKIP) compte non
# jugée comme « non jugé : ». La ligne de résumé « SAUTÉ(S) » de run_e2e.sh n'est pas une marque (suivie d'une parenthèse).
NON_JUGES=0; NJ_SUITES=0; PREMIER_NJ=""
MARQUE_NJ='^non jugé : |(^|[^A-Za-z])(SAUTÉ|SAUTÉE|SAUTÉS|SAUTE|SKIPPED|SKIP)([[:space:]:]|$)'
non_juges() { # <journal> <nom> : ajoute au résumé les non-jugés du journal, et rend leur nombre (255 au plus)
  local n premier; n=$(grep -cE "$MARQUE_NJ" "$1" 2>/dev/null); n=${n:-0}
  if [ "$n" -gt 0 ]; then
    premier=$(grep -m1 -E "$MARQUE_NJ" "$1" | sed 's/^[[:space:]]*//' | cut -c1-160)
    echo "non jugés dans $2 : $n — $premier" >> $R
    NON_JUGES=$((NON_JUGES + n)); NJ_SUITES=$((NJ_SUITES + n))
    [ -n "$PREMIER_NJ" ] || PREMIER_NJ="$2 : $premier"
  fi
  [ "$n" -gt 255 ] && n=255
  return "$n"
}
# Les passés d'un journal de cargo (la somme des « test result: ok. N passed »).
passed_in() { grep -oP '^test result: (ok|FAILED)\. \K[0-9]+(?= passed)' "$1" 2>/dev/null | awk '{s += $1} END {print s + 0}'; }
# **Les rouges connus** (19 novembre 2026, forme de c7) : tools/poste/known_red_e2e.txt, dans l'arbre, une ligne par cas,
# `suite<TAB>cas<TAB>chemin du ticket`. La suite se joue entière ; au verdict, un cas rouge qui a sa ligne compte « rouge
# connu (ticket) », un cas listé qui passe est dit « à lever », tout autre rouge juge. Une ligne dont le ticket est absent,
# rangé dans closed/ ou d'un état qui n'est pas ouvert refuse la passe : la liste ne vieillit pas. Le lot qui corrige
# retire sa ligne dans le même lot, et sa passe juge alors le cas pour de vrai.
CONNUS=""
if [ -f $W/tools/poste/known_red_e2e.txt ]; then
  while IFS=$'\t' read -r ks kc kt; do
    case "$ks" in ''|'#'*) continue ;; esac
    [ -n "$kc" ] && [ -n "$kt" ] || rouge "rouges connus : ligne incomplète ($ks $kc)"
    case "$kt" in */closed/*) rouge "rouges connus : $ks::$kc cite un ticket fermé ($kt), retirer la ligne" ;; esac
    [ -f "$W/$kt" ] || rouge "rouges connus : $ks::$kc cite un ticket absent ($kt)"
    etat=$(grep -m1 -E '^- \*\*État\*\* *:' "$W/$kt" | sed 's/^[^:]*: *//')
    case "$etat" in ouvert*|"en cours"*) ;; *) rouge "rouges connus : le ticket de $ks::$kc n'est pas ouvert ($kt : ${etat:-sans état})" ;; esac
    CONNUS="$CONNUS$ks"$'\t'"$kc"$'\t'"$kt"$'\n'
  done < $W/tools/poste/known_red_e2e.txt
  echo "rouges connus déclarés : $(printf '%s' "$CONNUS" | grep -c .)" >> $R
fi
# juge_connus <suite> <journal> : 0 si chaque cas rouge du journal est un rouge connu de cette suite (et il le dit).
juge_connus() {
  local f base kt rouges
  # « test <nom> ... FAILED », ou « test <nom> - should panic ... FAILED » pour un #[should_panic] (20 nov.).
  rouges=$(grep -oE '^test [^ ]+( - should panic)? \.\.\. FAILED$' "$2" | awk '{print $2}')
  [ -n "$rouges" ] || return 1
  for f in $rouges; do
    base=${f##*::}
    kt=$(printf '%s' "$CONNUS" | awk -F'\t' -v s="$1" -v c="$base" '$1 == s && $2 == c {print $3; exit}')
    [ -n "$kt" ] || return 1
  done
  for f in $rouges; do
    base=${f##*::}
    echo "rouge connu ($(printf '%s' "$CONNUS" | awk -F'\t' -v s="$1" -v c="$base" '$1 == s && $2 == c {print $3; exit}')) : $1::$base" >> $R
  done
  return 0
}
# **relance** (1er décembre 2026, ticket 2026-12-01-la-deduction-du-coupable-accuse-un-lot-sur-un-rouge-instable) : le
# test nommé, son nom complet, joué seul dans sa suite, pour départager un rouge instable d'un rouge vrai avant que le
# pousseur rende un lot par déduction. Un test navigateur est joué sous la feature navigateur, navigateur exigé (le mode
# « temoins » ne le joue pas : il le juge à son étape). Le test doit sortir « ok » : cargo à 0 sans l'avoir joué est rouge
# (code 3). Une suite qui ne se rejoue pas seule (le témoin, tty) rend 2.
if [ "$SEUL" = relance ]; then
  echo "== relance $FILTRE (${SUITE_DU_TEMOIN:-?})" >> $R
  case "${SUITE_DU_TEMOIN:-}" in
    navigateur) RAG3WEAVER_EXIGER_NAVIGATEUR=1 timeout 1800 scripts/cargo_magasin.sh test --lib --features $FEAT,navigateur -- --exact "$FILTRE" > $J/relance.log 2>&1; c=$? ;;
    lib) timeout 1800 scripts/cargo_magasin.sh test --lib --features $FEAT -- --exact "$FILTRE" > $J/relance.log 2>&1; c=$? ;;
    e2e_*) timeout 1800 ./run_e2e.sh --features openai-llm,anthropic-llm --test "$SUITE_DU_TEMOIN" "$FILTRE" > $J/relance.log 2>&1; c=$? ;;
    *) echo "RELANCE code=2" >> $R; exit 2 ;;
  esac
  grep -aE '^test result|panicked at' $J/relance.log | head -5 >> $R
  [ $c = 0 ] && ! grep -qE "^test (.*::)?${FILTRE##*::}( - should panic)? \.\.\. ok$" $J/relance.log && c=3
  echo "RELANCE code=$c" >> $R; exit $c
fi
# **La passe applicative** (5 décembre 2026, règle de Lucie) : le pousseur pose APPLICATIVE_PASS=1 pour un train de lots
# applicatifs seulement (tools/poste/heavy-paths.txt). Elle joue le témoin, les suites déclarées et exigées, la preuve et la
# lib entière ; check_features sur les deux jeux que la lib ne compile pas ; ni e2e_lectures ni e2e_code ; le bundle et les
# témoins navigateur sous PASS_IDE=1 seulement (le train touche ui/, templates/ ou src/daemon_host), ou pour un témoin
# navigateur. La passe complète de master, la nuit, rattrape ce qu'elle ne joue pas.
APPLICATIVE=${APPLICATIVE_PASS:-}
IDE_STEPS=1
if [ "$APPLICATIVE" = 1 ]; then
  [ "${PASS_IDE:-}" = 1 ] || [ "${SUITE_DU_TEMOIN:-}" = navigateur ] || IDE_STEPS=""
  echo "passe applicative : témoin, suites déclarées, lib entière, check_features sur deux jeux${IDE_STEPS:+, bundle et témoins navigateur}" >> $R
fi
echo "== témoin" >> $R
# SUITE_DU_TEMOIN=lib (15 novembre 2026, ticket d'hotfixs) : le témoin est un test de la lib, joué par `run_e2e.sh --lib`.
# SUITE_DU_TEMOIN=navigateur (19 novembre 2026, c7) : le témoin est un test sous la feature `navigateur`. Dans la lib, il
# serait ignoré, donc « 0 passed » et vert sans avoir jugé : il se juge à l'étape des témoins navigateur, où son nom doit
# sortir « ok ».
if [ "${SUITE_DU_TEMOIN:-}" = navigateur ]; then
  echo "témoin navigateur : $FILTRE, jugé à l'étape des témoins navigateur" >> $R
  [ -x scripts/temoins_navigateur.sh ] || rouge "témoin navigateur : pas d'étape des témoins navigateur (scripts/temoins_navigateur.sh) dans cet arbre"
  [ "$SEUL" = temoins ] && { echo "TEMOINS code=0 (témoin navigateur, jugé à son étape)" >> $R; exit 0; }
  c=0
# SUITE_DU_TEMOIN=tty (19 novembre 2026, tty) : le témoin est un test du crate du terminal, qui n'est pas dans la lib de
# rag3weaver. Il se juge à l'étape « tty », où son nom doit sortir « ok » ; un lot qui ne touche pas tty/ n'a pas
# d'étape tty, et ne peut donc pas avoir ce témoin.
elif [ "${SUITE_DU_TEMOIN:-}" = tty ]; then
  echo "témoin tty : $FILTRE, jugé à l'étape tty" >> $R
  echo " $EXIGEES_NOMS " | grep -q " tty " || rouge "témoin tty : le lot ne touche pas extension/rag3weaver/tty/, son témoin n'y serait pas joué"
  [ "$SEUL" = temoins ] && { echo "TEMOINS code=0 (témoin tty, jugé à son étape)" >> $R; exit 0; }
  c=0
elif [ "${SUITE_DU_TEMOIN:-}" = lib ]; then
  timeout 3600 ./run_e2e.sh --features openai-llm,anthropic-llm --lib "$FILTRE" > $J/temoins.log 2>&1; c=$?
else
  timeout 3600 ./run_e2e.sh --features openai-llm,anthropic-llm --test ${SUITE_DU_TEMOIN:-e2e_lectures} "$FILTRE" > $J/temoins.log 2>&1; c=$?
fi
# **extrait <journal> <motif>** : les lignes du motif, sans les paniques attendues (20 novembre 2026, recherche : la
# panique d'un #[should_panic] qui passe, « should panic ... ok », recopiée au résumé, passait pour un rouge). Elles sont
# comptées sur une ligne ; la panique d'un test rouge reste.
extrait() {
  awk -v motif="$2" '
    NR == FNR { if ($0 ~ /^test .* - should panic \.\.\. ok$/) { n = $0; sub(/^test /, "", n); sub(/ - should panic \.\.\. ok$/, "", n); ok[n] = 1 }; next }
    $0 ~ motif {
      if ($0 ~ /^thread .* panicked at/) { th = $0; sub(/^thread \047/, "", th); sub(/\047( \([0-9]+\))? panicked at.*/, "", th); if (th in ok) { omis++; next } }
      print
    }
    END { if (omis) print omis " panique(s) attendue(s) omise(s) : tests « should panic ... ok »" }' "$1" "$1"
}
extrait $J/temoins.log '^test result|panicked at' >> $R
[ "$SEUL" = temoins ] && { echo "TEMOINS code=$c" >> $R; exit $c; }
[ $c = 0 ] || rouge "témoin (code=$c)"
# **Un témoin qui ne joue rien n'est pas vert** (19 novembre 2026, c7) : un filtre qui ne désigne aucun test, ou un test
# ignoré (la lib sans la feature navigateur), dit « 0 passed » avec le code 0. Au moins un test dont le nom porte le
# filtre doit sortir « ok » (le témoin navigateur se juge à son étape).
if [ "${SUITE_DU_TEMOIN:-}" != navigateur ] && [ "${SUITE_DU_TEMOIN:-}" != tty ]; then
  awk -v f="$FILTRE" '$1 == "test" && $(NF - 1) == "..." && $NF == "ok" && index($2, f) {t = 1} END {exit !t}' $J/temoins.log \
    || rouge "témoin : aucun test « $FILTRE » n'a été joué ok ($(grep -m1 '^test result' $J/temoins.log))"
fi
non_juges $J/temoins.log témoin || rouge "témoin : $? test non jugé (un témoin doit juger)"

# SUITES=<liste> (14 novembre 2026, au mot de c7) : la liste des suites e2e remplace celle par défaut
# (e2e_lectures, e2e_code, SUITE_DU_TEMOIN, SUITES_EN_PLUS) ; SUITES=- n'en joue aucune. Le témoin,
# check_features, la preuve, la lib entière et le témoin navigateur restent : c'est le rejeu court
# d'un lot qui ne touche ni le bus ni le code indexé (une ligne de lib, un crochet de test).
if [ -n "${SUITES:-}" ]; then
  LISTE_DES_SUITES=$(echo "$SUITES" | tr "," " " | sed 's/^-$//')
  echo "suites réduites : ${LISTE_DES_SUITES:-aucune} (SUITES=$SUITES)" >> $R
  LISTE_DES_SUITES="$LISTE_DES_SUITES $EXIGEES_NOMS"
else
  # La lib n'est pas une suite e2e : elle se rejoue entière à l'étape « lib ».
  SOCLE_E2E="e2e_lectures e2e_code"; [ "$APPLICATIVE" = 1 ] && SOCLE_E2E=""
  LISTE_DES_SUITES="$EXIGEES_NOMS $SOCLE_E2E $(case "${SUITE_DU_TEMOIN:-}" in lib|navigateur|tty) ;; *) echo "${SUITE_DU_TEMOIN:-}" ;; esac) ${SUITES_EN_PLUS:-}"
fi
JOUEES=""
# **Le crate du terminal** (19 novembre 2026, trou relevé par tty) : un lot qui touche extension/rag3weaver/tty/ (la suite
# « tty » de required_suites.txt) joue les tests du crate avec et sans sa vue, dans le target de son worktree (la ligne
# « Compiling rag3weaver-tty (<worktree>) » vérifiée : un target partagé rejouait le binaire d'un autre arbre),
# clippy -D warnings, puis ses deux mesures plain_* sur le binaire bâti. Ce n'est pas une suite e2e : elle sort de la
# liste, et son journal tty.log porte « test result » pour la garde.
if echo " $EXIGEES_NOMS " | grep -q " tty "; then
  echo "== tty" >> $R
  JOUEES="$JOUEES tty"
  TTY=$W/extension/rag3weaver/tty
  (
    cd $TTY || exit 1
    export CARGO_TARGET_DIR=$HOME/.cache/rag3weaver-build/target-tty-wt/$(basename $W)
    touch src/lib.rs; timeout 1800 cargo test -j 8 || exit 11
    touch src/lib.rs; timeout 1800 cargo test -j 8 --no-default-features || exit 12
    timeout 1800 cargo clippy -j 8 --all-targets -- -D warnings || exit 13
    timeout 1800 cargo build -j 8 --release || exit 14
    for m in plain_stays_attached plain_waits_for_a_resumed_run; do
      timeout 300 python3 mesures/$m.py $CARGO_TARGET_DIR/release/rag3weaver-tty mesures/faux_hote.py $J/tty-$m > $J/tty-$m.log 2>&1
      echo "$m : $(tail -1 $J/tty-$m.log)"
      tail -1 $J/tty-$m.log | grep -qx VERT || exit 15
    done
  ) > $J/tty.log 2>&1; c=$?
  extrait $J/tty.log '^test result|FAILED|panicked|^plain_' | head -20 >> $R
  [ $c = 0 ] || rouge "tty (code=$c)"
  [ "$(grep -c "Compiling rag3weaver-tty v.* ($TTY)" $J/tty.log)" -ge 2 ] || rouge "tty : le crate n'a pas été compilé deux fois depuis $TTY"
  if [ "${SUITE_DU_TEMOIN:-}" = tty ]; then
    witness_in_tree "$FILTRE" || rouge "témoin tty $FILTRE : introuvable dans l'arbre reposé (aucune fonction de ce nom : les commits du lot y sont-ils ?)"
    grep -qE "^test ([^ ]*::)?$FILTRE( - should panic)? \.\.\. ok$" $J/tty.log || rouge "témoin tty $FILTRE : pas vu « ok » à l'étape tty"
    echo "témoin tty $FILTRE : ok" >> $R
  fi
fi
LISTE_DES_SUITES=$(echo " $LISTE_DES_SUITES " | sed 's/ tty / /g')
for suite in $(echo $LISTE_DES_SUITES | tr " " "\n" | awk 'NF && !vu[$0]++'); do
  echo "== $suite" >> $R
  JOUEES="$JOUEES $suite"
  timeout 5400 ./run_e2e.sh --features openai-llm,anthropic-llm --test $suite > $J/$suite.log 2>&1; c=$?
  extrait $J/$suite.log '^test result|FAILED|panicked' | head -20 >> $R
  [ $c = 0 ] || juge_connus "$suite" $J/$suite.log || rouge "$suite (code=$c)"
  printf '%s' "$CONNUS" | awk -F'\t' -v s="$suite" '$1 == s {print $2 "\t" $3}' | while IFS=$'\t' read -r kc kt; do
    grep -qE "^test ([^ ]*::)?$kc( - should panic)? \.\.\. ok$" $J/$suite.log && echo "à lever : $suite::$kc passe (ticket $kt)" >> $R
  done
  # Une suite non jouée faute de feature est rouge (procédure, 7 novembre 2026).
  grep -q 'NON JOUÉES' $J/$suite.log && rouge "$suite : des suites non jouées faute de feature"
  non_juges $J/$suite.log $suite; nj=$?
  # Une suite dont tous les cas sont non jugés n'a pas été jouée : rouge, exigée ou non (une suite non jouée est rouge).
  [ "$nj" -gt 0 ] && [ "$nj" -ge "$(passed_in $J/$suite.log)" ] && rouge "$suite : tous ses cas sont non jugés ($nj sur $(passed_in $J/$suite.log) passés) — une suite non jouée est rouge"
  if [ "$nj" -gt 0 ] && echo " $EXIGEES_NOMS " | grep -q " $suite "; then
    rouge "$suite : suite exigée par le lot, et un de ses tests est non jugé"
  fi
done

echo "== check_features" >> $R
if [ "$APPLICATIVE" = 1 ]; then
  CHECK_FEATURES_SETS="rag3db-native;rag3db-native,code" scripts/check_features.sh > $J/check_features.log 2>&1; c=$?
else
  scripts/check_features.sh > $J/check_features.log 2>&1; c=$?
fi
tail -7 $J/check_features.log >> $R
if [ $c -ne 0 ] || grep -q '^ROUGE' $J/check_features.log || ! tail -1 $J/check_features.log | grep -q '^CHECK_FEATURES VERT'; then rouge "check_features"; fi

# **Le bundle de l'IDE** (1er décembre 2026, ticket 2026-12-01-la-passe-ne-controle-pas-le-bundle-de-l-ide) : un lot qui
# change un fichier importé par l'IDE (ses sources sous ui/ide, ou un gabarit qu'il importe) sans rebâtir le bundle
# commité laissait master servir un IDE qui n'est pas celui du code, et personne ne le voyait. `--check` rebâtit à part
# et compare octet pour octet (node 22 et npm, quelques dizaines de secondes). Un contrôle qui n'a pas pu se jouer est
# rouge : un contrôle non joué n'est pas vert.
if [ -x scripts/ide_bundle.sh ] && [ -n "$IDE_STEPS" ]; then
  echo "== bundle de l'IDE" >> $R
  timeout 900 scripts/ide_bundle.sh --check > $J/ide_bundle.log 2>&1; c=$?
  tail -2 $J/ide_bundle.log >> $R
  if grep -q '^VERT : le bundle commité est celui du code' $J/ide_bundle.log && [ $c = 0 ]; then
    :
  elif grep -q '^ROUGE' $J/ide_bundle.log; then
    rouge "bundle de l'IDE : le bundle commité n'est pas celui du code — rebâtir (cd extension/rag3weaver && scripts/ide_bundle.sh) et commiter templates/ide/app/ avec le lot"
  else
    rouge "bundle de l'IDE : contrôle non joué (code=$c, node 22 et npm requis) — $(tail -1 $J/ide_bundle.log)"
  fi
fi
touch src/lib.rs
timeout 1800 scripts/cargo_magasin.sh check --tests --features $FEAT > $J/preuve.log 2>&1
grep -Eq '(Checking|Compiling) rag3weaver ' $J/preuve.log || rouge "pas de Checking ni de Compiling rag3weaver"
echo "preuve : rag3weaver revérifié" >> $R

echo "== lib" >> $R
timeout 1800 scripts/cargo_magasin.sh test --lib --features $FEAT > $J/lib.log 2>&1; c=$?
extrait $J/lib.log '^test result|FAILED|panicked' | head -20 >> $R
[ $c = 0 ] || rouge "lib (code=$c)"

# Les témoins navigateur (depuis 3ec37ef1e, ignorés dans la lib sans la feature `navigateur`) :
# une étape à part, après la lib, navigateur exigé (un SAUTÉ y est rouge).
if [ -x scripts/temoins_navigateur.sh ] && [ -n "$IDE_STEPS" ]; then
  echo "== témoins navigateur" >> $R
  FEATURES=$FEAT timeout 1800 scripts/temoins_navigateur.sh > $J/navigateur.log 2>&1; c=$?
  extrait $J/navigateur.log '^test result|panicked at|SAUTÉ|ROUGE' | head -10 >> $R
  [ $c = 0 ] || rouge "témoins navigateur (code=$c)"
  if [ "${SUITE_DU_TEMOIN:-}" = navigateur ]; then
    witness_in_tree "$FILTRE" || rouge "témoin navigateur $FILTRE : introuvable dans l'arbre reposé (aucune fonction de ce nom : les commits du lot y sont-ils ?)"
    grep -qE "^test ([^ ]*::)?$FILTRE( - should panic)? \.\.\. ok$" $J/navigateur.log || rouge "témoin navigateur $FILTRE : pas vu « ok » à l'étape des témoins navigateur"
    echo "témoin navigateur $FILTRE : ok" >> $R
  fi
elif [ -n "${5:-}" ]; then
  # Un arbre d'avant 3ec37ef1e : le témoin navigateur nommé, seul et exigé.
  echo "== témoin navigateur" >> $R
  RAG3WEAVER_EXIGER_NAVIGATEUR=1 timeout 1800 scripts/cargo_magasin.sh test --lib --features $FEAT -- "$5" > $J/navigateur.log 2>&1; c=$?
  extrait $J/navigateur.log '^test result|panicked at' >> $R
  [ $c = 0 ] || rouge "témoin navigateur (code=$c)"
fi
# **La suite à faute injectée du confineur** (21 novembre 2026, c7) : une vraie portée systemd crevée, un vrai oom_kill.
# À la demande seulement (FAUTE_INJECTEE=1) : le pousseur ne la pose pas, il tourne pendant que Lucie travaille. Sous une
# session graphique active, la suite se saute en le disant : non jugée, comptée, dite en première ligne du résumé.
if [ -n "${FAUTE_INJECTEE:-}" ] && [ -f scripts/test_confiner_faute_injectee.py ]; then
  echo "== suite à faute injectée" >> $R
  timeout 600 python3 scripts/test_confiner_faute_injectee.py -v > $J/faute-injectee.log 2>&1; c=$?
  [ $c = 0 ] || rouge "suite à faute injectée (code=$c)"
  if grep -q "skipped 'SKIP" $J/faute-injectee.log; then
    m=$(grep -m1 -o "SKIP : [^']*" $J/faute-injectee.log)
    echo "non jugé : suite à faute injectée — $m" >> $R
    NON_JUGES=$((NON_JUGES + 1))
    sed -i "1i NON JUGÉE : la suite à faute injectée du confineur — $m" $R
  else
    echo "suite à faute injectée : jouée" >> $R
  fi
fi
echo "suites jouées :${JOUEES:- aucune}" >> $R
echo "tests non jugés : $NON_JUGES" >> $R
say_unjudged
echo VERT >> $R
