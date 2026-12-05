#!/bin/bash
# **La passe complète de master, la nuit** (5 décembre 2026, règle de Lucie) : le jour, un lot applicatif ne joue que sa
# passe applicative (son témoin, ses suites déclarées, la lib entière, check_features sur deux jeux ; tools/poste/pusher.sh
# et tools/poste/heavy-paths.txt). La nuit, par rag3weaver-night.timer, master joue la passe complète (la matrice de
# check_features, e2e_lectures, e2e_code, le bundle, les témoins navigateur), pour ne rien perdre de ce que les grosses
# suites attrapent :
#   - master n'a pas bougé depuis la dernière nuit verte : rien n'est joué ;
#   - vert : la tête devient la borne verte de la nuit suivante ;
#   - rouge : bissection sur les atterrissages du jour (landed.tsv du pousseur : la tête de master après chaque lot), un
#     ticket sous docs/tickets/ déposé au pousseur comme lot docs, et une ligne dans la boîte de chaque auteur désigné ;
#   - un rouge d'environnement (la passe n'a pas écrit son résumé) est dit, sans bissection ni ticket.
# Elle ne pousse rien sur master et n'en retire rien. Elle joue dans son propre worktree détaché, jamais un autre.
# Usage : night_pass.sh <worktree sous ~/git_workspaces>   (une passe à la fois, sous un verrou)
#   NIGHT_STATE (~/.cache/rag3weaver-build/night) : green (la borne verte), night.log, red.txt (le dernier rouge) ;
#   NIGHT_PASS (passe_epinglee.sh du cache), NIGHT_POSTE (poste du cache ; vide : sans poste), NIGHT_WITNESS (le témoin
#   de lib que la passe exige), NIGHT_PUSHER_DIR (le dossier du pousseur : landed.tsv, log.tsv, inbox/), NIGHT_PUSHER
#   (pusher.sh, pour déposer le ticket), PUSHER_WORKSPACES et PUSHER_JOURNALS_ROOT comme le pousseur.
set -u
CACHE=$HOME/.cache/rag3weaver-build
WTN=${1:?usage: night_pass.sh <worktree sous ~/git_workspaces>}
WS=${PUSHER_WORKSPACES:-$HOME/git_workspaces}
WT=$WS/$WTN
JR=${PUSHER_JOURNALS_ROOT:-$CACHE}
S=${NIGHT_STATE:-$CACHE/night}
PASS=${NIGHT_PASS:-$CACHE/passe_epinglee.sh}
POSTE=${NIGHT_POSTE-$CACHE/poste}
WITNESS=${NIGHT_WITNESS:-the_template_version_stays_out_of_the_model_text}
PD=${NIGHT_PUSHER_DIR:-$CACHE/pusher}
PUSHER=${NIGHT_PUSHER:-$CACHE/pusher.sh}
mkdir -p "$S"
STAMP=$(date +%Y%m%d-%H%M%S)
say() { printf '%s\t%s\n' "$(date +%FT%T)" "$1" >> "$S/night.log"; echo "$1"; }
exec 9>> "$S/night.lock"
flock -n 9 || { echo "une passe de nuit tourne déjà"; exit 0; }
g() { git -C "$WT" "$@"; }
[ -z "$(g status --porcelain --untracked-files=no 2>/dev/null)" ] || { say "refusé : le worktree $WT est modifié ; rien n'est joué"; exit 1; }
timeout 120 git -C "$WT" fetch -q origin master || { say "fetch en échec : rien n'est joué"; exit 1; }
target=$(g rev-parse origin/master)
last=$(cat "$S/green" 2>/dev/null)
[ "$target" = "$last" ] && { say "master ${target:0:10} déjà vert la nuit passée : rien n'est joué"; exit 0; }
PLAYED=0
# deposit_ticket <lot id> <ticket path in the tree> <commit subject>: the ticket, already written in the worktree, committed
# on a branch of its own from the night's head, pushed, and deposited to the pusher as a docs lot.
deposit_ticket() {
  local id=$1 f=$2 subject=$3 branch head out
  branch=night/$(basename "$f" .md)
  if g checkout -q -b "$branch" && g add "$f" && g -c user.email=luciedefraiteur@gmail.com -c user.name="Lucie Defraiteur" commit -qm "$subject" \
    && timeout 120 git -C "$WT" push -q origin "HEAD:refs/heads/$branch"; then
    head=$(g rev-parse HEAD)
    out=$(bash "$PUSHER" enqueue "$id" "$branch" "$head" docs - - - - night 2>&1)
    say "ticket $f : $(echo "$out" | tail -1)"
  else
    say "ticket $f : le commit ou le push a échoué ; le ticket reste dans $WT"
  fi
}
# **The parity oracles of the embedders** (5 Dec. 2026, Lucie through c7 and archi: candle-embedder and bge-m3, which no
# pass played): the examples built, then each candle reference (CPU) and its burn comparison (GPU), the models read offline
# from their caches (HF_HUB_OFFLINE=1; ~/.cache/rag3weaver, ~/.cache/bge-m3-weights), the JSON in the night's folder; then
# wasm-nodes' script tests. Each comparison exits in failure on a broken parity (cosine 0.9999, logits 1e-3, the ranking).
# NIGHT_ORACLES=0 skips them; NIGHT_CARGO, NIGHT_EXAMPLES: the witness's doubles. A red: said, and its ticket deposited.
oracles() {
  [ "${NIGHT_ORACLES:-1}" = 0 ] && return 0
  local O=$S/oracles-$STAMP T=${NIGHT_ORACLES_TARGET:-$CACHE/target-night-oracles} cargo=${NIGHT_CARGO:-cargo} B=$HOME/.cache/rag3weaver
  local EX=${NIGHT_EXAMPLES:-$T/release/examples} red="" n=0 v
  mkdir -p "$O"
  step() { # <name> <cpu|gpu> <command…>
    local name=$1 kind=$2 prefix
    shift 2; n=$((n + 1))
    case "$kind" in cpu) prefix="cpu --" ;; *) prefix="gpu ${NIGHT_ORACLES_GPU_GIB:-8} --" ;; esac
    if [ -n "$POSTE" ]; then
      (cd "$WT/extension/rag3weaver" && HF_HUB_OFFLINE=1 CARGO_TARGET_DIR=$T POSTE_MEM_MAX=32G "$POSTE" $prefix "$@") > "$O/$name.log" 2>&1
    else
      (cd "$WT/extension/rag3weaver" && HF_HUB_OFFLINE=1 CARGO_TARGET_DIR=$T "$@") > "$O/$name.log" 2>&1
    fi || red="$red $name"
  }
  step build cpu "$cargo" build --release --examples --features candle-embedder,bge-m3,burn-embedder
  if [ -z "$red" ]; then
    step bge_m3_reference cpu "$EX/bge_m3_reference" "$HOME/.cache/bge-m3-weights" "$O/bge_m3.json"
    step burn_vs_candle gpu "$EX/burn_vs_candle" "$B/bge-m3/model.bpk" "$B/bge-m3/tokenizer.json" "$O/bge_m3.json"
    step minilm_reference cpu "$EX/minilm_reference" "$O/minilm.json"
    step burn_minilm_vs_candle gpu "$EX/burn_minilm_vs_candle" "$B/minilm/model.bpk" "$B/minilm/tokenizer.json" "$O/minilm.json"
    step multilingual_minilm_reference cpu "$EX/multilingual_minilm_reference" "$O/multilingual_minilm.json"
    step burn_multilingual_minilm_vs_candle gpu "$EX/burn_multilingual_minilm_vs_candle" "$O/multilingual_minilm.json"
    step reranker_reference cpu "$EX/reranker_reference" "$O/reranker.json"
    step burn_reranker_vs_candle gpu "$EX/burn_reranker_vs_candle" "$O/reranker.json"
    for v in mmarco bge; do
      step "xlmr_reranker_reference_$v" cpu "$EX/xlmr_reranker_reference" "$O/xlmr_$v.json" "$v"
      step "burn_xlmr_reranker_vs_candle_$v" gpu "$EX/burn_xlmr_reranker_vs_candle" "$O/xlmr_$v.json" "$v"
    done
  fi
  step wasm_nodes cpu "$cargo" test --lib --features wasm-nodes script::
  # **A witness ignored because it needs a terminal binary of the same tree** (5 Dec. 2026, archi: until it becomes an e2e
  # of e2e_tty with its capability guard, ticket docs/rag3weaver-archi/tickets/2026-12-05-un-temoin-exige-un-binaire-du-terminal-de-fixture.md):
  # the binary built from the night's tree, then the witness under the pinned lib; its « ... ok » line is the verdict,
  # a « 0 passed » a red (the filter found nothing).
  local tty_test=ordinary_sessions_offer_the_declared_projects_before_implicit_assignment
  step tty_build cpu "$cargo" build --manifest-path tty/Cargo.toml --bin rag3weaver-tty
  case " $red " in
    *" tty_build "*) ;;
    *)
      export ARCHI_TTY_BIN=$T/debug/rag3weaver-tty
      step tty_projects cpu bash -c '[ -f scripts/lib_du_magasin.sh ] && { RAG3DB_LIB=$(cat "$HOME/.cache/rag3weaver-build/lib-des-passes" 2>/dev/null); export RAG3DB_LIB RAG3WEAVER_MOTEUR_ANCIEN=1; . scripts/lib_du_magasin.sh; exporter_la_lib > /dev/null; }; exec "$@"' _ \
        "$cargo" test --lib --features rag3db-native,code,daemon -- --ignored "$tty_test"
      unset ARCHI_TTY_BIN
      grep -qE "^test ([^ ]*::)?$tty_test \.\.\. ok$" "$O/tty_projects.log" || case " $red " in *" tty_projects "*) ;; *) red="$red tty_projects" ;; esac
      ;;
  esac
  if [ -z "$red" ]; then say "oracles verts : $n étapes ($O)"; return 0; fi
  say "oracles rouges :$red ($O)"
  local day f
  day=$(date +%Y-%m-%d); f=docs/tickets/$day-les-oracles-de-nuit-rougissent-${target:0:10}.md
  g checkout -q --detach "$target"; mkdir -p "$WT/docs/tickets"
  {
    echo "# Les oracles de parité de nuit rougissent sur master ${target:0:10}"
    echo
    echo "- **État** : ouvert"
    echo "- **Famille** : produit"
    echo "- **Gravité** : réponse fausse possible ; un embarqueur burn qui ne rend plus ce que rend sa référence candle"
    echo "- **Atteignable en service** : à établir par le porteur"
    echo "- **Touche rag3weaver** : oui (les embarqueurs et leurs exemples de parité)"
    echo "- **Pour** : embarquement pour les oracles de parité, archi pour tty_build et tty_projects"
    echo "- **Signalé par** : la passe de nuit de luciepc (tools/poste/night_pass.sh), le $day"
    echo
    echo "## Ce que c'est"
    echo
    echo "Les étapes rouges :$red. Chaque comparaison sort en échec sur une parité rompue (cosinus 0,9999 ; logits 1e-3 ; le classement)."
    echo
    echo "## Les journaux"
    echo
    echo "À luciepc : \`$O/\` (un journal par étape, et les JSON de référence)."
    echo
    echo "## Pour le fermer"
    echo
    echo "La parité rendue, les oracles de la nuit suivante verts ; le ticket passé à « corrigé \`<commit>\` » et déplacé dans \`docs/tickets/closed/\`."
  } > "$WT/$f"
  deposit_ticket "night-oracles-$day-${target:0:10}" "$f" "Ticket : les oracles de parité de nuit rougissent sur master ${target:0:10}"
  g checkout -q --detach "$target"
}
# play <commit> → 0 green, 1 red, 2 environment (no summary written)
play() {
  local c=$1 j=night-$STAMP-${1:0:10} rc
  g checkout -q --detach "$c" || return 2
  g submodule update -q --init extension/rag3weaver/codeparsers 2>/dev/null
  PLAYED=$((PLAYED + 1))
  if [ -n "$POSTE" ]; then
    POSTE_MEM_MAX=32G "$POSTE" cpu -- env SUITE_DU_TEMOIN=lib bash "$PASS" "$WTN" "$j" "$WITNESS" > "$S/$j.out" 2>&1
  else
    env SUITE_DU_TEMOIN=lib bash "$PASS" "$WTN" "$j" "$WITNESS" > "$S/$j.out" 2>&1
  fi
  rc=$?
  LAST_JOURNAL=$JR/$j
  [ -s "$JR/$j/resume.log" ] || return 2
  [ "$(tail -1 "$JR/$j/resume.log")" = VERT ] && return 0
  return 1
}
play "$target"; r=$?
oracles
case $r in
  0) echo "$target" > "$S/green"; say "vert : master ${target:0:10}, passe complète ($LAST_JOURNAL)"; exit 0 ;;
  2) say "rouge d'environnement sur master ${target:0:10} : la passe n'a pas écrit son résumé ($S/night-$STAMP-${target:0:10}.out) ; ni bissection ni ticket"; exit 1 ;;
esac
red_journal=$LAST_JOURNAL
red_line=$(tail -1 "$red_journal/resume.log")
# The landings of the day: master's head after each lot (landed.tsv: id, lot head, master after, …), between the last
# green head and the target, oldest first.
points=()
culprits=""
if [ -n "$last" ] && g cat-file -e "$last^{commit}" 2>/dev/null; then
  while read -r c; do
    awk -F'\t' -v h="$c" '$3 == h {f=1} END {exit !f}' "$PD/landed.tsv" 2>/dev/null && points+=("$c")
  done < <(g rev-list --reverse "$last..$target")
  [ "${#points[@]}" -gt 0 ] && [ "${points[-1]}" = "$target" ] || points+=("$target")
  lo=-1; hi=$((${#points[@]} - 1)); env_red=""
  while [ $((hi - lo)) -gt 1 ]; do
    mid=$(((lo + hi) / 2))
    play "${points[$mid]}"; r=$?
    case $r in 0) lo=$mid ;; 1) hi=$mid; red_journal=$LAST_JOURNAL; red_line=$(tail -1 "$red_journal/resume.log") ;; *) env_red=1; break ;; esac
  done
  first_red=${points[$hi]}
  from=$last; [ "$lo" -ge 0 ] && from=${points[$lo]}
  culprits=$(awk -F'\t' -v h="$first_red" '$3 == h {print $1}' "$PD/landed.tsv" 2>/dev/null | sort -u | paste -sd' ')
  [ -n "$env_red" ] && culprits="" && say "bissection arrêtée par un rouge d'environnement : le rouge reste non attribué"
else
  first_red=$target; from=""
  say "pas de nuit verte d'avant : le rouge n'est pas bissecté"
fi
authors=""
for id in $culprits; do
  a=$(awk -F'\t' -v id="$id" '$2 == id && $3 == "déposé" {d = $4} END {n = split(d, w, " "); for (i = 1; i < n; i++) if (w[i] == "par") {print w[i + 1]; exit}}' "$PD/log.tsv" 2>/dev/null)
  [ -n "$a" ] && authors="$authors $a"
done
authors=$(echo $authors | tr ' ' '\n' | awk 'NF && !s[$0]++' | paste -sd' ')
say "rouge : master ${target:0:10}, premier rouge ${first_red:0:10}${culprits:+, lots : $culprits}${authors:+ (de $authors)} ; $PLAYED passe(s) ; $red_line"
printf 'master\t%s\npremier rouge\t%s\nlots\t%s\nauteurs\t%s\njournaux\t%s\nrouge\t%s\n' "$target" "$first_red" "${culprits:--}" "${authors:--}" "$red_journal" "$red_line" > "$S/red.txt"
# The ticket, a docs lot through the pusher, from master in this worktree, on a branch of its own.
day=$(date +%Y-%m-%d)
name=$day-la-passe-de-nuit-rougit-${target:0:10}
f=docs/tickets/$name.md
g checkout -q --detach "$target"
mkdir -p "$WT/docs/tickets"
{
  echo "# La passe complète de nuit rougit sur master ${target:0:10}"
  echo
  echo "- **État** : ouvert"
  echo "- **Famille** : produit"
  echo "- **Gravité** : réponse fausse possible ; un rouge que la passe applicative du jour n'a pas vu"
  echo "- **Atteignable en service** : à établir par le porteur"
  echo "- **Touche rag3weaver** : à établir par le porteur (le rouge : $red_line)"
  echo "- **Pour** : ${authors:-à attribuer}"
  echo "- **Signalé par** : la passe de nuit de luciepc (tools/poste/night_pass.sh), le $day"
  echo
  echo "## Ce que c'est"
  echo
  echo "La passe complète de master ${target:0:10} est rouge : $red_line."
  if [ -n "$culprits" ]; then
    echo "La bissection sur les atterrissages du jour désigne : $culprits, atterri(s) à ${first_red:0:10} (dernière tête verte avant lui : ${from:0:10})."
  else
    echo "Le rouge n'est pas attribué (pas de nuit verte d'avant, ou une bissection arrêtée par un rouge d'environnement)."
  fi
  echo
  echo "## Les journaux"
  echo
  echo "À luciepc : \`$red_journal\` (son \`resume.log\`), et \`$S/night.log\`."
  echo
  echo "## Pour le fermer"
  echo
  echo "Le correctif atterri, la passe de nuit suivante verte ; le ticket passé à « corrigé \`<commit>\` » et déplacé dans \`docs/tickets/closed/\`."
} > "$WT/$f"
deposit_ticket "night-$day-${target:0:10}" "$f" "Ticket : la passe complète de nuit rougit sur master ${target:0:10}"
g checkout -q --detach "$target"
for a in $authors; do
  mkdir -p "$PD/inbox"
  printf 'nuit\t%s\tla passe complète de nuit désigne ton lot (%s) : %s — ticket %s, journaux %s\n' "$culprits" "${first_red:0:10}" "$red_line" "$f" "$red_journal" >> "$PD/inbox/$a.txt"
done
exit 1
