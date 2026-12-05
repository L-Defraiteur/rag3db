#!/bin/bash
# The pusher (lot 1, docs/optimiseur/18-11-2026/02-le-pousseur.md): sessions deposit their lot in a queue that lives
# outside the repository; the pusher takes one lot at a time, reposes it on the head of the moment in its single
# worktree, replays it by kind, pushes it, and writes « poussé » or « rouge » to its log and to the author's inbox.
# Lot 1 runs trains of one lot; the train, the bisection and the suspension under an old lib come in lots 2 and 3.
#
# Usage, at luciepc:
#   pusher.sh enqueue <id> <branch> <head> <kind> <witness> <witness_suite> <extra_suites> <parent> <author>
#     (VUE=<poste>:<view name> before it: the lot's view, closed by its host once the lot has landed)
#             kind: docs, scripts or rust (cpp is refused: it lands by the transferable path or a window);
#             « - » for an empty field; extra_suites comma-separated
#   pusher.sh dequeue <id>
#   pusher.sh step          one lot from the head of the queue, then return
#   pusher.sh run           step in a loop (PUSHER_IDLE seconds between empty steps, 60 by default)
#   pusher.sh open-prs <stamp> <journals|-> <final head>
#                           one pull request per lot of the last repose (called through PRE_PUSH by the guard)
#   pusher.sh pr-catchup <id> <master before> <tip> <author> <subject>
#                           the pull request of a lot that landed without it, closed with where it landed
#
# The queue (queue.tsv), the log (log.tsv, never rewritten), the inboxes (inbox/<author>.txt) and the pause file
# (paused) live in PUSHER_DIR. Everything below can be replaced for the witness (tools/poste/test_pusher.sh).
set -u
CACHE=$HOME/.cache/rag3weaver-build
D=${PUSHER_DIR:-$CACHE/pusher}
WS=${PUSHER_WORKSPACES:-$HOME/git_workspaces}
WTN=${PUSHER_WT_NAME:-rag3db-pusher}
WT=$WS/$WTN
JR=${PUSHER_JOURNALS_ROOT:-$CACHE}
PASS=${PUSHER_PASS:-$CACHE/passe_epinglee.sh}
GUARD=${PUSHER_GUARD:-$CACHE/push_garde.sh}
# Empty: commands run directly (the witness). Otherwise the replay goes through `poste lourd` and the push through
# `poste push pusher`, as a session's would.
POSTE=${PUSHER_POSTE-$CACHE/poste}
HELD=${PUSHER_MASTER_HELD:-$CACHE/master-tenu}
TARGET=${PUSHER_TARGET:-target-pusher}
# The second slot (19 Nov., c7 and G): its worktree and target. PUSHER_SLOTS=2 opens it.
SLOTS=${PUSHER_SLOTS:-1}
WTN2=${PUSHER_WT2_NAME:-rag3db-pusher-2}
# The docs lane (23 Nov. 2026): its own worktree; absent, the lane stays closed.
WTN3=${PUSHER_WT_DOCS_NAME:-rag3db-pusher-docs}
TARGET2=${PUSHER_TARGET2:-target-pusher-2}
# Where the cache copies of the poste's scripts live, and the other postes that hold the same copies.
CACHE_DIR=${PUSHER_CACHE:-$CACHE}
PEERS=${PUSHER_PEERS-lucie-tablette}
# What the pinned lib is built from: a change here on master after the lib's commit makes the lib late.
LIB_PATHS=${PUSHER_LIB_PATHS:-src/ extension/vector/}
# The pass that pins the lib: once recopied, lib-des-passes says the lib it pins (tour.sh reads that file first).
PIN_SCRIPT=${PUSHER_PIN_SCRIPT:-passe_epinglee.sh}
# One pull request per lot (19 Nov., c7 and G): gh under the token of PR_ACCOUNT, never the active account.
GH=${PUSHER_GH:-gh}
PR_REPO=${PUSHER_PR_REPO:-L-Defraiteur/rag3db}
PR_ACCOUNT=L-Defraiteur
SELF=$(realpath "$0")
EMAIL=luciedefraiteur@gmail.com
ENGINE_PATHS='^(src|test|extension/vector|tools/rust_api|tools/shell)/'
Q=$D/queue.tsv
LOG=$D/log.tsv
mkdir -p "$D/inbox"
# The files of a step (its lots, its pull requests, its last red…) live in the slot's own folder.
SD=${PUSHER_SD:-$D}; mkdir -p "$SD"
# The test declaration files (24 Nov. 2026, mémoire by c7): a conflict whose two sides only declare modules
# (`///`, `#[path = "…"]`, `mod x;`) is merged by union, sorted, by merge_test_decls.py, the copy next to this script;
# any other conflict there stops the repose as before. A driver that is absent stops it as before too.
printf 'docs/nouveautes.md merge=union\nextension/rag3weaver/tests/*.rs merge=test-decls\n**/teammate_tests.rs merge=test-decls\n' > "$D/attributes"
# The driver next to this script (the cache copy), or else the worktree's (24 Nov. 2026, 02:08: the recopy judged a new
# pusher.sh before its driver was copied next to it, and the queue paused). Read when a repose starts, once $WT is set.
decls_driver() {
  local p=${PUSHER_DECLS_DRIVER:-$(dirname "$SELF")/merge_test_decls.py}
  [ -f "$p" ] || p=$WT/tools/poste/merge_test_decls.py
  printf 'python3 %q %%O %%A %%B %%P' "$p"
}
[ -f "$Q" ] || printf '# id\tbranch\thead\tkind\twitness\twitness_suite\textra_suites\tparent\tauthor\tvue\n' > "$Q"

log() { printf '%s\t%s\t%s\t%s\n' "$(date +%FT%T)" "$1" "$2" "${3:-}" >> "$LOG"; }   # <id> <event> [detail]
# Git in English: the pusher reads its messages (19 Nov.: git spoke French at luciepc, and a conflict had no name).
g() { LC_ALL=C git -C "$WT" "$@"; }
# **The fetch, under a file lock shared with the passes' scripts**, retried on a ref lock (19 Nov., relevé d'archi: a
# « cannot lock ref » when two fetches of the shared repository of luciepc crossed). Three tries, three seconds apart.
FETCH_LOCK=${PUSHER_FETCH_LOCK:-$CACHE/git-fetch.lock}
gfetch() {
  local i out
  for i in 1 2 3; do
    out=$(flock "$FETCH_LOCK" env LC_ALL=C git -C "$WT" fetch "$@" 2>&1) && return 0
    if echo "$out" | grep -qE 'cannot lock ref|Unable to create .*\.lock'; then
      log fetch "verrou de ref" "essai $i : $(echo "$out" | grep -m1 -E 'cannot lock ref|\.lock')"; sleep 3
    else
      echo "$out" >&2; return 1
    fi
  done
  return 1
}
queue_lines() { grep -v '^#' "$Q"; }
# The original head of a lot: from the queue, or from landed.tsv once pushed.
origin_head() { # <id>
  local h
  h=$(queue_lines | awk -F'\t' -v id="$1" '$1 == id {print $3}' | tail -1)
  [ -n "$h" ] || h=$(awk -F'\t' -v id="$1" '$1 == id {print $2}' "$D/landed.tsv" 2>/dev/null | tail -1)
  [ -n "$h" ] && echo "$h"
}
in_queue() { queue_lines | awk -F'\t' -v id="$1" '$1 == id {f=1} END {exit !f}'; }
remove_from_queue() {
  ( flock 9; awk -F'\t' -v id="$1" '/^#/ || $1 != id' "$Q" > "$Q.new" && mv "$Q.new" "$Q" ) 9> "$D/queue.lock"
}
# The ceiling is poste's own (19 Nov.: given to the pass only, poste refused every validation under its 40G default).
# The pusher's lane (POSTE_VOIE=pousseur): its pass heads the queue of heavy jobs, behind a waiting measure (19 Nov.).
# The pass takes a cpu place (21 Nov. 2026: the classes of poste; « lourd » is the older name of cpu).
poste_lourd() { if [ -n "$POSTE" ]; then POSTE_VOIE=pousseur POSTE_MEM_MAX=32G "$POSTE" cpu -- "$@"; else "$@"; fi; }
poste_push() { if [ -n "$POSTE" ]; then "$POSTE" push pusher -- "$@"; else "$@"; fi; }

# The kind of a lot, from what it changes since master: docs (a docs/ folder at any depth, whatever the files, and Markdown
# anywhere; 5 Dec. 2026, Lucie: « ne pas embêter sur docs/**/* »), cpp (an engine path), rust (what the push
# guard counts as code), scripts (the rest: a poste script, a measuring tool).
kind_of() { # <head>
  local mb files code
  mb=$(g merge-base origin/master "$1") || return 1
  if g diff --quiet "$mb" "$1" -- . ':(exclude,glob)**/docs/**' ':!*.md'; then echo docs; return; fi
  files=$(g diff --no-renames --name-only "$mb" "$1") || return 1
  if echo "$files" | grep -qE "$ENGINE_PATHS"; then echo cpp; return; fi
  code=$(cd "$WT" && bash "$GUARD" --code-apporte "$mb" "$1")
  if [ -n "$code" ]; then echo rust; else echo scripts; fi
}

# **Applicative or heavy** (5 Dec. 2026, Lucie through c7): a Rust lot that touches a path of tools/poste/heavy-paths.txt
# (read from origin/master, git glob pathspecs) is heavy, the first such path its reason; any other Rust lot of the crate is
# applicative. Without the table, every Rust lot is heavy, said so.
weight_of() { # <head> → « applicatif », or « lourd : <reason> »
  local mb table pattern hit
  mb=$(g merge-base origin/master "$1") || return 1
  table=$(g show origin/master:tools/poste/heavy-paths.txt 2>/dev/null) || { echo "lourd : table heavy-paths.txt absente de master"; return 0; }
  while IFS= read -r pattern; do
    pattern=${pattern%%#*}; pattern=$(echo "$pattern" | xargs)
    [ -n "$pattern" ] || continue
    hit=$(g diff --no-renames --name-only "$mb" "$1" -- ":(glob)$pattern" | head -1)
    [ -n "$hit" ] && { echo "lourd : $hit"; return 0; }
  done <<< "$table"
  echo applicatif
}

# French identifiers (21 Nov. 2026, Lucie through c7: identifiers are in English): a warning at the deposit, never a
# refusal. The function lives in the crate (extension/rag3weaver/scripts/french_identifiers.py, its word lists in
# data/wordlists), read from master's tree at each deposit (PUSHER_FRENCH_ROOT: a crate folder instead, for the witness).
# The lot is read from its base on master, or from its parent's head; said on the output, to the log and to the inbox.
french_identifiers() { # <id> <head> <parent> <author>
  local base ph root tmp="" out="" n
  base=$(g merge-base origin/master "$2" 2>/dev/null) || return 0
  if [ "$3" != - ]; then
    ph=$(origin_head "$3")
    [ -n "$ph" ] && g merge-base --is-ancestor "$ph" "$2" 2>/dev/null && base=$ph
  fi
  root=${PUSHER_FRENCH_ROOT:-}
  if [ -z "$root" ]; then
    tmp=$(mktemp -d); root=$tmp/extension/rag3weaver
    g archive origin/master extension/rag3weaver/scripts/french_identifiers.py extension/rag3weaver/data/wordlists 2>/dev/null | tar -x -C "$tmp" 2>/dev/null
  fi
  [ -f "$root/scripts/french_identifiers.py" ] && out=$(python3 -I "$root/scripts/french_identifiers.py" "$WT" "$base" "$2" 2>/dev/null)
  [ -n "$tmp" ] && rm -rf "$tmp"
  [ -n "$out" ] || return 0
  n=$(printf '%s\n' "$out" | grep -c .)
  log "$1" "identifiants français" "$n : $(printf '%s\n' "$out" | head -5 | sed 's/  */ /g' | paste -sd';')"
  printf 'avertissement\t%s\tidentifiants français (%s, règle : identifiants en anglais) : %s\n' "$1" "$n" "$(printf '%s\n' "$out" | head -10 | sed 's/  */ /g' | paste -sd';')" >> "$D/inbox/$4.txt"
  echo "avertissement : $n identifiant(s) neuf(s) en français (règle de Lucie : identifiants en anglais ; le lot passe quand même) :"
  printf '%s\n' "$out" | head -20 | sed 's/^/  /'
}

# Commit messages say the fact, never a session nor an AI tool (23 Nov. 2026, Lucie's rule through c7: 204 messages of
# 1 272 since the 20th named sessions, two named an AI tool). The messages of the lot (from its base on master, or from
# its parent's head) are read at the deposit: a warning until PUSHER_COMMIT_NAMES_REFUSE_FROM (a date, the 24th by
# default), a refusal from then on. Said on the output, to the log and to the inbox.
COMMIT_NAMES='claude|co-authored-by|generated (with|by)|\bc7\b|\barchi\b|recherche (for|→|dit)|agreed with|\(G\)|guet de G'
commit_message_names() { # <id> <head> <parent> <author> → 0, or 1 when refused
  local base ph hits n from
  base=$(g merge-base origin/master "$2" 2>/dev/null) || return 0
  if [ "$3" != - ]; then
    ph=$(origin_head "$3")
    [ -n "$ph" ] && g merge-base --is-ancestor "$ph" "$2" 2>/dev/null && base=$ph
  fi
  # The scope of a title (docs(rag3weaver-archi), docs(orchestration): a folder) is not read.
  hits=$(g log --format='%h %s%n%b' "$base..$2" 2>/dev/null | sed -E 's/^([0-9a-f]{7,} )[a-z]+\([^)]*\)!?:/\1/' | grep -iE "$COMMIT_NAMES" | grep -v '^$' | head -10)
  [ -n "$hits" ] || return 0
  n=$(printf '%s\n' "$hits" | grep -c .)
  from=${PUSHER_COMMIT_NAMES_REFUSE_FROM:-2026-11-24}
  if [ "$(date +%s)" -ge "$(date -d "$from" +%s 2>/dev/null || echo 0)" ]; then
    log "$1" "refusé" "nom de session ou d'outil d'IA dans un message de commit : $(printf '%s\n' "$hits" | head -3 | paste -sd';' | cut -c1-200)"
    echo "refusé : $n ligne(s) de message de commit nomment une session ou un outil d'IA (nom de session ; règle de Lucie : un message dit le fait) :"
    printf '%s\n' "$hits" | sed 's/^/  /'
    return 1
  fi
  log "$1" "nom de session" "$n : $(printf '%s\n' "$hits" | head -3 | paste -sd';' | cut -c1-200)"
  printf 'avertissement\t%s\tnom de session ou d outil d IA dans un message de commit (%s ; refus à partir du %s) : %s\n' "$1" "$n" "$from" "$(printf '%s\n' "$hits" | head -5 | paste -sd';' | cut -c1-300)" >> "$D/inbox/$4.txt"
  echo "avertissement : $n ligne(s) de message de commit nomment une session ou un outil d'IA (nom de session ; refus à partir du $from ; le lot passe aujourd'hui) :"
  printf '%s\n' "$hits" | sed 's/^/  /'
}

# **The witness, read in the lot's head at the deposit** (1 Dec. 2026, ticket
# 2026-12-01-le-pousseur-accepte-un-temoin-qui-n-est-pas-un-test: two lots refused after an hour of pass for their
# declaration alone, a module named as a witness and a lib test declared in the suite « navigateur »). The witness is a
# test function of the lot's tree (its last `::` segment), and its suite is where it is played: « lib » a test of
# extension/rag3weaver/src not marked as a browser witness, « navigateur » one marked so (« témoin navigateur » or the
# feature navigateur in its attributes), « tty » a test of the terminal's crate, an e2e suite a test of tests/<suite>.rs
# or of a file it declares by #[path]. Otherwise the deposit is refused at once, in words.
witness_check() {
  local rev=$1 w=${2##*::} suite=$3 hits found="" tests_list mod_hit mod_file
  [[ "$w" =~ ^[A-Za-z_][A-Za-z0-9_]*$ ]] || { echo "refusé : le témoin « $2 » n'est pas un nom de fonction de test" >&2; return 1; }
  # Each definition `fn <w>(` of the tree, with the attributes just above it (one line per definition: path, then the
  # attributes and doc lines read upward, joined).
  # Attributes may stand on the same line (`#[test] fn x() {}`).
  hits=$(g grep -n -E "^[[:space:]]*(#\[[^]]*\][[:space:]]*)*(pub(\([a-z]+\))?[[:space:]]+)?(async[[:space:]]+)?fn[[:space:]]+$w[[:space:]]*(<[^>]*>)?[[:space:]]*\(" "$rev" -- 'extension/rag3weaver/*.rs' 2>/dev/null \
    | while IFS=: read -r _ path line rest; do
        # An attribute over several lines (5 Dec. 2026, card-ack: `#[cfg_attr(` / `not(feature = "navigateur"),` /
        # `ignore = "…"` / `)]`): from its closing `)]`, every line up to the `#[` that opens it is kept (40 at most).
        attrs=$(g show "$rev:$path" 2>/dev/null | awk -v l="$line" 'NR < l { a[NR] = $0 } END {
          s = ""; inside = 0
          for (i = l - 1; i >= 1; i--) {
            x = a[i]; gsub(/^[ \t]+/, "", x)
            if (inside) { s = x " " s; if (x ~ /^#\[/ || ++inside > 40) inside = 0; continue }
            if (x ~ /^\)\]/) { s = x " " s; inside = 1; continue }
            if (x ~ /^#\[/ || x ~ /^\/\// || x ~ /^"/) s = x " " s; else break
          }
          print s }')
        printf '%s\t%s %s\n' "$path" "$attrs" "${rest%%fn *}"
      done)
  if [ -z "$hits" ]; then
    # A module of that name: refused with its tests (the file it declares, read in the same head).
    mod_hit=$(g grep -n -E "^[[:space:]]*(pub(\([a-z]+\))?[[:space:]]+)?mod[[:space:]]+$w[[:space:]]*[;{]" "$rev" -- 'extension/rag3weaver/*.rs' 2>/dev/null | head -1)
    if [ -n "$mod_hit" ]; then
      mod_file=$(g ls-tree -r --name-only "$rev" -- extension/rag3weaver | grep -E "/$w(\.rs|/mod\.rs)$" | head -1)
      tests_list=""
      [ -n "$mod_file" ] && tests_list=$(g show "$rev:$mod_file" | awk '/#\[(tokio::)?test/ { t = 1 } t && /fn[ \t]+[A-Za-z_]/ { x = $0; sub(/.*fn[ \t]+/, "", x); sub(/[ \t(<].*/, "", x); n = n (n ? ", " : "") x; t = 0 } END { print n }')
      echo "refusé : « $w » est un module, pas une fonction de test${tests_list:+ ; ses tests : $tests_list}" >&2; return 1
    fi
    echo "refusé : aucune fonction « $w » dans la tête du lot (extension/rag3weaver) : le témoin est le nom d'une fonction de test" >&2; return 1
  fi
  local tests; tests=$(printf '%s\n' "$hits" | awk -F'\t' '$2 ~ /#\[(tokio::)?test/')
  [ -n "$tests" ] || { echo "refusé : « $w » est une fonction de la tête du lot, mais pas un test (#[test]) : $(printf '%s\n' "$hits" | cut -f1 | head -1)" >&2; return 1; }
  local navigateur; navigateur=$(printf '%s\n' "$tests" | awk -F'\t' '$2 ~ /témoin navigateur/ || $2 ~ /feature = "navigateur"/ {print $1}' | head -1)
  local en_lib en_tty en_e2e
  en_lib=$(printf '%s\n' "$tests" | awk -F'\t' '$1 ~ /^extension\/rag3weaver\/src\// {print $1}' | head -1)
  en_tty=$(printf '%s\n' "$tests" | awk -F'\t' '$1 ~ /^extension\/rag3weaver\/tty\// {print $1}' | head -1)
  en_e2e=$(printf '%s\n' "$tests" | awk -F'\t' '$1 ~ /^extension\/rag3weaver\/tests\// {print $1}' | head -1)
  case "$suite" in
    lib)
      [ -n "$en_lib" ] && [ -z "$navigateur" ] && return 0
      [ -n "$navigateur" ] && { echo "refusé : « $w » est un témoin navigateur ($navigateur) : sa suite est navigateur, pas lib" >&2; return 1; }
      found=${en_e2e:-$en_tty} ;;
    navigateur)
      [ -n "$navigateur" ] && return 0
      [ -n "$en_lib" ] && { echo "refusé : « $w » se joue dans la lib ($en_lib), pas dans la suite navigateur : sa suite est lib" >&2; return 1; }
      found=${en_e2e:-$en_tty} ;;
    tty)
      [ -n "$en_tty" ] && return 0
      found=${en_lib:-$en_e2e} ;;
    *)
      # The suite's file, or a file it declares by #[path] (a witness in its own file, tests/e2e/<x>.rs).
      local fichier=extension/rag3weaver/tests/$suite.rs p
      while IFS= read -r p; do
        [ "$p" = "$fichier" ] && return 0
        g show "$rev:$fichier" 2>/dev/null | grep -qF "\"${p#extension/rag3weaver/tests/}\"" && return 0
      done < <(printf '%s\n' "$tests" | cut -f1)
      found=${en_lib:-${en_e2e:-$en_tty}} ;;
  esac
  echo "refusé : le témoin « $w » ne se joue pas dans la suite « $suite » : il vit dans $found" >&2; return 1
}

# **What a lot erases of what others posed** (1 Dec. 2026, ticket
# 2026-11-30-un-lot-peut-effacer-en-silence-ce-que-d-autres-lots-ont-pose: a lot redone by `git checkout <old head> --`
# on a newer master erased 82 lines landed by others in the meantime; only a conflict of repose stopped it, and without
# one it would have landed green, the witnesses of what disappears disappearing with it). The lines the lot removes
# from its base are attributed (git blame at the base); a line landed on master less than ERASED_WINDOW seconds (24 h)
# before the lot's work began (the oldest author date of its own commits, which a cherry-pick keeps), or since, is an
# erasure. The window: a lot redone by a copy has fresh commits, and the 30 November one began 21 minutes after the lines
# it erased had landed. Measured on 1 December: the 30 November lot is refused (136 lines), the 80 last landed lots pass.
# Only the hunks that remove without adding count (a line rewritten, `}` become `},`, is an edit, not an erasure): the
# 30 November lot removed whole additions, and a file deleted is one such hunk.
# Its lot is the first landed train containing it (landed.tsv). The declared parent is exempt (a pile), and a return
# wanted is declared at the deposit: RETIRE=<lot>[,<lot>…]. Otherwise the deposit is refused, naming files, lines, lots.
erased_check() {
  local rev=$1 parent=$2 master=${3:-origin/master} base start
  base=$(g merge-base "$master" "$rev") || return 0
  start=$(g log --format=%at "$base..$rev" | sort -n | head -1)
  [ -n "$start" ] || return 0
  local rapport; rapport=$(
    g diff -U0 -M "$base" "$rev" | awk '
      /^--- a\// { f = substr($0, 7); next }
      /^--- \/dev\/null/ { f = ""; next }
      /^@@ / { if (f == "") next; split($2, a, ","); s = substr(a[1], 2); n = (a[2] == "" ? 1 : a[2])
               split($3, b, ","); m = (b[2] == "" ? 1 : b[2]); if (n > 0 && m == 0) print f "\t" s "\t" n }' \
    | while IFS=$'\t' read -r f s n; do
        g blame --porcelain -L "$s,+$n" "$base" -- "$f" 2>/dev/null | awk -v f="$f" '/^[0-9a-f]{40} / { print f "\t" $1 }'
      done | sort | uniq -c | while read -r k f c; do
        [ "$(g log -1 --format=%ct "$c" 2>/dev/null || echo 0)" -gt "$(( start - ${ERASED_WINDOW:-86400} ))" ] || continue
        # The landed train that brought it: its lots (one or several).
        local lots; lots=$(awk -F'\t' '{print $1 "\t" $3}' "$D/landed.tsv" 2>/dev/null | while IFS=$'\t' read -r id t; do
            g merge-base --is-ancestor "$c" "$t" 2>/dev/null && { echo "$t"; break; }
          done)
        [ -n "$lots" ] && lots=$(awk -F'\t' -v t="$lots" '$3 == t {print $1}' "$D/landed.tsv" | sort -u | paste -sd, -)
        printf '%s\t%s\t%s\n' "$f" "$k" "${lots:-$(g log -1 --format=%h "$c")}"
      done)
  [ -n "$rapport" ] || return 0
  # Exempt: the declared parent, and the lots of RETIRE.
  local gardes; gardes=$(printf '%s\n' "$rapport" | awk -F'\t' -v p="$parent" -v r=",${RETIRE:-}," '{
      n = split($3, l, ","); ok = 0
      for (i = 1; i <= n; i++) if (l[i] == p || index(r, "," l[i] ",")) ok = 1
      if (!ok) print }')
  [ -n "$gardes" ] || return 0
  local total; total=$(printf '%s\n' "$gardes" | awk -F'\t' '{s += $2} END {print s}')
  echo "refusé : le lot retire $total ligne(s) posées par d'autres lots depuis la veille du début de son travail ($(date -d "@$start" '+%d/%m %H:%M')) : $(printf '%s\n' "$gardes" | awk -F'\t' '{printf "%s%s −%s (%s)", (NR > 1 ? ", " : ""), $1, $2, $3}') ; un retour en arrière voulu se déclare au dépôt : RETIRE=<lot>" >&2
  return 1
}

# ─── The tidying of a landed lot (2 Dec. 2026, Lucie) ─────────────────────────────────────────────────────────────────
# A lot declares at its deposit what will serve no more once it is on master — its worktree, its target, notes, a
# host it launched — as RANGER="<poste>:<path> <poste>:systemd:<unit> <poste>:pid:<n>". The deposit refuses a path
# outside the roots of the declared table (rangement.txt) and any base, and says what will be tidied with the table's
# reminder. Once the landing is proven and the table's delay passed, each step tidies what is due, on its poste (by
# ssh for a peer): a worktree only clean (submodules too) and at the lot's head, removed by git; a folder only when no
# process holds it (lsof +D) and it holds no base; a host stopped (systemctl --user stop, or SIGTERM), never SIGKILL.
# What is kept is said, with why; nothing is tried twice.
HERE=${PUSHER_HERE-$(hostname -s 2>/dev/null | tr '[:upper:]' '[:lower:]')}
# Policy belongs to the admitted repository, never to an ambient script neighbour.
# Ticket: docs/codeparsers/tickets/2026-12-02-la-recopie-du-pousseur-perd-la-table-de-rangement-du-decor.md.
tidy_table() {
  local table
  table=$(g show origin/master:tools/poste/rangement.txt 2>/dev/null) || {
    echo "refusé : table de rangement indisponible dans origin/master:tools/poste/rangement.txt" >&2
    return 1
  }
  printf '%s\n' "$table"
}
tidy_roots() {
  local table; table=$(tidy_table) || return 1
  awk -v a="$1" '$1 == "racine" { r = $2; gsub(/\{auteur\}/, a, r); print r }' <<< "$table"
}
tidy_delay() {
  local table; table=$(tidy_table) || return 1
  echo "${PUSHER_TIDY_DELAY_S:-$(awk '$1 == "delai_s" {print $2; exit}' <<< "$table")}"
}
tidy_check() { # <author> <entry>… — 0, or a refusal said
  local author=$1 e poste rest roots r ok; shift
  [ $# -gt 0 ] || return 0
  roots=$(tidy_roots "$author") || return 1
  for e in "$@"; do
    poste=${e%%:*}; rest=${e#*:}
    [[ "$poste" =~ ^[A-Za-z0-9._-]+$ ]] && [ "$rest" != "$e" ] || { echo "refusé : RANGER « $e » : <poste>:<chemin>, <poste>:systemd:<unité> ou <poste>:pid:<n>" >&2; return 1; }
    case "$rest" in
      systemd:*) [[ "${rest#systemd:}" =~ ^[A-Za-z0-9@._:-]+$ ]] || { echo "refusé : RANGER « $e » : un nom d'unité illisible" >&2; return 1; }; continue ;;
      pid:*) [[ "${rest#pid:}" =~ ^[0-9]+$ ]] || { echo "refusé : RANGER « $e » : un pid est un nombre" >&2; return 1; }; continue ;;
    esac
    case "/$rest/" in */../*|*/./*|*//*) echo "refusé : RANGER « $e » : un chemin sans .., . ni //" >&2; return 1 ;; esac
    case "$rest" in *.rag3db|*.rag3db/*|*.wal) echo "refusé : RANGER « $e » : jamais une base" >&2; return 1 ;; esac
    ok=""; while IFS= read -r r; do [ -n "$r" ] && [ "${rest#"$r"}" != "$rest" ] && [ -n "${rest#"$r"}" ] && ok=1; done <<< "$roots"
    [ -n "$ok" ] || { echo "refusé : RANGER « $e » : hors des racines déclarées (rangement.txt) : $(printf '%s ' $roots)" >&2; return 1; }
  done
  return 0
}
tidy_declare() { # <id> <entry>… — kept for the landing, said with the table's reminder
  local id=$1 table; shift
  table=$(tidy_table 2>/dev/null) || return 0
  if [ $# -gt 0 ]; then
    mkdir -p "$D/tidy-decl"; printf '%s\n' "$@" > "$D/tidy-decl/$id"
    echo "à l'atterrissage (puis $(tidy_delay) s), seront rangés : $*"
  fi
  awk '$1 == "rappel" { sub(/^rappel[ \t]+/, ""); print; exit }' <<< "$table"
}
# The script that tidies one entry on its poste: prints « rangé … » or « gardé : … ».
TIDY_ONE='
k=$1; x=$2; orig=$3; H=${TIDY_HOME:-$HOME}
case $k in
  systemd) systemctl --user stop "$x" 2>&1 | tail -1; systemctl --user is-active -q "$x" && echo "gardé : l unité $x tourne encore" || echo "rangé : unité $x arrêtée"; exit 0 ;;
  pid) kill -0 "$x" 2>/dev/null || { echo "rangé : pid $x déjà fini"; exit 0; }
       kill -TERM "$x"; for i in $(seq 30); do kill -0 "$x" 2>/dev/null || { echo "rangé : pid $x arrêté"; exit 0; }; sleep 1; done
       echo "gardé : pid $x ne s arrête pas au SIGTERM en 30 s (jamais SIGKILL)"; exit 0 ;;
esac
p=${x/#\~/$H}
[ -e "$p" ] || { echo "rangé : $x déjà absent"; exit 0; }
if [ -d "$p" ] && [ "$(git -C "$p" rev-parse --show-toplevel 2>/dev/null)" = "$(cd "$p" && pwd -P)" ]; then
  gd=$(git -C "$p" rev-parse --absolute-git-dir); common=$(git -C "$p" rev-parse --path-format=absolute --git-common-dir)
  [ "$gd" != "$common" ] || { echo "gardé : $x est un dépôt, pas un worktree"; exit 0; }
  [ -z "$(git -C "$p" status --porcelain --ignore-submodules=none 2>&1)" ] || { echo "gardé : $x n est pas propre ($(git -C "$p" status --porcelain --ignore-submodules=none | head -3 | paste -sd" " -))"; exit 0; }
  [ -z "$(git -C "$p" submodule foreach --quiet --recursive "git status --porcelain" 2>&1)" ] || { echo "gardé : un sous-module de $x n est pas propre"; exit 0; }
  h=$(git -C "$p" rev-parse HEAD)
  [ "$h" = "$orig" ] || git -C "$p" merge-base --is-ancestor "$h" "$orig" 2>/dev/null || { echo "gardé : $x est sur $(printf %.10s "$h"), pas sur la tête du lot"; exit 0; }
  git -C "$(dirname "$common")" worktree remove --force "$p" 2>&1 | tail -1 && [ ! -e "$p" ] && echo "rangé : worktree $x retiré" || echo "gardé : git worktree remove a refusé $x"
  exit 0
fi
[ -z "$(find "$p" \( -name "*.rag3db" -o -name "*.wal" \) -print -quit 2>/dev/null)" ] || { echo "gardé : $x porte une base"; exit 0; }
command -v lsof > /dev/null || { echo "gardé : lsof absent, rien ne prouve que personne ne tient $x"; exit 0; }
[ -z "$(lsof +D "$p" 2>/dev/null | tail -n +2)" ] || { echo "gardé : un processus tient $x"; exit 0; }
rm -rf -- "$p" && echo "rangé : $x effacé" || echo "gardé : $x ne s efface pas"
'
tidy_due() {
  [ -s "$D/tidy.tsv" ] || return 0
  local now delay line id t h orig author entries e poste rest kind x said keep=""
  gfetch -q origin master 2>/dev/null || { log rangement "retenu" "fetch de master refusé : aucune ressource touchée"; return 0; }
  delay=$(tidy_delay) || { log rangement "retenu" "table de rangement indisponible : aucune ressource touchée"; return 0; }
  now=$(date +%s); delay=${delay:-3600}
  while IFS= read -r line; do
    [ -n "$line" ] || continue
    IFS=$'\t' read -r id t h orig author entries <<< "$line"
    [ $((now - t)) -ge "$delay" ] || { keep="$keep$line"$'\n'; continue; }
    if ! g merge-base --is-ancestor "$h" origin/master 2>/dev/null; then log "$id" "rangement retenu" "sa tête poussée $(printf %.10s "$h") n'est pas sur master : rien n'est rangé"; continue; fi
    for e in $entries; do
      poste=${e%%:*}; rest=${e#*:}
      case "$rest" in systemd:*) kind=systemd; x=${rest#systemd:} ;; pid:*) kind=pid; x=${rest#pid:} ;; *) kind=path; x=$rest ;; esac
      if [ "$poste" = "$HERE" ]; then said=$(TIDY_HOME=${PUSHER_TIDY_HOME:-} bash -c "$TIDY_ONE" tidy "$kind" "$x" "$orig" 2>&1 | tail -1)
      else said=$(printf '%s' "$TIDY_ONE" | timeout 120 ssh -T -o BatchMode=yes -o ConnectTimeout=10 "$poste" bash -s -- "$kind" "$x" "$orig" 2>&1 | tail -1); fi
      case "$said" in "rangé"*) log "$id" rangé "$poste:${said#rangé : }" ;; *) log "$id" gardé "$poste:${said#gardé : }" ;; esac
    done
  done < "$D/tidy.tsv"
  printf '%s' "$keep" > "$D/tidy.tsv"
}

enqueue() {
  [ $# = 9 ] || { echo "enqueue : neuf champs attendus (id branch head kind witness witness_suite extra_suites parent author)" >&2; return 2; }
  local id=$1 branch=$2 head=$3 kind=$4 parent=$8 remote full computed
  case "$id$branch$9" in *[[:space:]]*) echo "refusé : un champ porte une espace" >&2; return 1 ;; esac
  # The lot's view, VUE=<poste>:<name> (20 Nov., c7 and the tree): written to landed.tsv, where each host reads its poste's
  # landings and closes the view by its name. None: « - ».
  local vue=${VUE:--}
  [ "$vue" = - ] || [[ "$vue" =~ ^[A-Za-z0-9._-]+:[^[:space:]]+$ ]] || { echo "refusé : VUE=<poste>:<nom de la vue> (par exemple lucie-tablette:G/20-11-2026-mon-lot), pas « $vue »" >&2; return 1; }
  case "$kind" in docs|scripts|rust) ;; cpp) echo "refusé : un lot C++ passe par la voie transférable ou une fenêtre, pas par le pousseur" >&2; return 1 ;;
    *) echo "refusé : kind inconnu « $kind » (docs, scripts, rust)" >&2; return 1 ;; esac
  [ "$kind" = rust ] && [ "$5" = - ] && { echo "refusé : un lot rust nomme son témoin (le filtre de run_e2e.sh)" >&2; return 1; }
  # Forced heavy (5 Dec. 2026): LOURD="<reason>", kept in the queue and the log; a bare 1 says nothing.
  local forced=${LOURD:-} weight=-
  forced=$(printf '%s' "$forced" | tr '\t\n' '  ')
  [ "$forced" = 1 ] && { echo "refusé : LOURD=<raison> (par exemple LOURD=\"gros correctif du bus\"), pas 1 : la raison va au journal" >&2; return 1; }
  in_queue "$id" && { echo "refusé : l'id $id est déjà dans la file" >&2; return 1; }
  # What to tidy once the lot is on master (2 Dec. 2026, Lucie): checked against the declared roots before anything else.
  tidy_check "$9" ${RANGER:-} || return 1
  [ "$parent" = - ] || in_queue "$parent" || origin_head "$parent" > /dev/null || { echo "refusé : le parent $parent n'est ni dans la file ni poussé (landed.tsv)" >&2; return 1; }
  gfetch -q origin master "+refs/heads/$branch:refs/remotes/origin/$branch" || { echo "refusé : la branche $branch n'est pas sur origin" >&2; return 1; }
  remote=$(g rev-parse "origin/$branch")
  full=$(g rev-parse -q --verify "$head^{commit}")
  [ "$full" = "$remote" ] || { echo "refusé : la tête de $branch sur origin ($(g rev-parse --short "$remote")) n'est pas $head" >&2; return 1; }
  computed=$(kind_of "$remote") || { echo "refusé : le lot ne se lit pas contre master" >&2; return 1; }
  # The witness's suite is SUITE_DU_TEMOIN: « lib », or the name of an e2e suite of the lot's tree (19 Nov., relevé d'ED).
  # « navigateur » (19 Nov., c7): a witness under the feature navigateur, judged at the pass's step of browser witnesses.
  # « tty » (19 Nov., tty): a witness of the terminal's crate, judged at the pass's tty step.
  if [ "$kind" = rust ] && [ "$6" != lib ] && [ "$6" != navigateur ] && [ "$6" != tty ] && ! g cat-file -e "$remote:extension/rag3weaver/tests/$6.rs" 2>/dev/null; then
    echo "refusé : la suite du témoin « $6 » n'est ni lib, ni navigateur, ni tty, ni une suite e2e du lot (extension/rag3weaver/tests/$6.rs)" >&2; return 1
  fi
  [ "$computed" = cpp ] && { echo "refusé : le lot touche le moteur (cpp), il passe par la voie transférable ou une fenêtre" >&2; return 1; }
  [ "$kind" = rust ] && { witness_check "$remote" "$5" "$6" || return 1; }
  # **Commits of a landed parent possibly copied** (2 Dec. 2026): a commit of the lot that carries the subject of one of
  # its parent's original commits, under another patch (a copy retouched by hand), would be replayed and meet a conflict
  # an hour later; the deposit says it now, without refusing.
  if [ "$parent" != - ] && ! in_queue "$parent"; then
    local pexd pbase psub lsub
    pexd=$(origin_head "$parent" 2>/dev/null)
    if [ -n "$pexd" ] && g cat-file -e "$pexd^{commit}" 2>/dev/null; then
      pbase=$(g merge-base "$pexd" origin/master)
      psub=$(g log --no-merges --format=%s "$pbase..$pexd" | sort -u)
      lsub=$(g log --no-merges --cherry-pick --right-only --format=%s "$pexd...$remote" | sort -u)
      common=$(comm -12 <(printf '%s\n' "$psub") <(printf '%s\n' "$lsub") | grep -v '^$' | paste -sd'|' -)
      [ -n "$common" ] && echo "attention : commits d'un parent atterri possiblement recopiés ($parent) : $common — une copie retouchée serait rejouée ; un lot refait sur master avec ses seuls commits l'évite" >&2
    fi
  fi
  erased_check "$remote" "$parent" || return 1
  [ "$computed" = "$kind" ] || { echo "refusé : le lot est $computed, pas $kind" >&2; return 1; }
  if [ "$kind" = rust ]; then
    if [ -n "$forced" ]; then weight="lourd : $forced"; else weight=$(weight_of "$remote") || { echo "refusé : le poids du lot ne se lit pas contre master" >&2; return 1; }; fi
  fi
  # The check_features attestation of a Rust lot (20 Nov., c7: three lots red at check_features in one night, seen by
  # the pusher and never by their author): the journal of check_features.sh played on this very head, clean tree, last
  # line « CHECK_FEATURES VERT n/n ». CHECK_FEATURES_LOG=<path on this poste>, or « - » for standard input. Kept.
  if [ "$kind" = rust ] && [ "${PUSHER_EXIGER_ATTESTATION:-1}" = 1 ]; then
    local att; att=$(mktemp)
    case "${CHECK_FEATURES_LOG:-}" in
      "") rm -f "$att"; echo "refusé : un lot rust apporte son attestation check_features : jouer extension/rag3weaver/scripts/check_features.sh sur la tête $(g rev-parse --short "$full"), arbre propre, puis déposer avec CHECK_FEATURES_LOG=<journal> (ou - et le journal sur l'entrée)" >&2; return 1 ;;
      -) cat > "$att" ;;
      *) cp "$CHECK_FEATURES_LOG" "$att" 2>/dev/null || { rm -f "$att"; echo "refusé : attestation illisible : $CHECK_FEATURES_LOG" >&2; return 1; } ;;
    esac
    # The head attested, or a descendant of it: the attestation of the top of a linear pile covers its ancestors (20 Nov.,
    # mémoire: nine lots in a pile, nine check_features of eight builds each). The pass still plays check_features on
    # every train: the attestation spares a lost train, it does not replace the pass.
    local atteste; atteste=$(sed -n 's/^TÊTE \([0-9a-f]\{40\}\)$/\1/p' "$att" | head -1)
    [ -n "$atteste" ] && ! g cat-file -e "$atteste^{commit}" 2>/dev/null && gfetch -q origin 2>/dev/null
    if [ -z "$atteste" ] || { [ "$atteste" != "$full" ] && ! g merge-base --is-ancestor "$full" "$atteste" 2>/dev/null; }; then
      echo "refusé : l'attestation check_features n'a pas été jouée sur la tête $(g rev-parse --short "$full") ni sur une tête qui la contient (elle dit : $(grep -m1 '^TÊTE' "$att" 2>/dev/null || echo 'aucune tête'))" >&2; rm -f "$att"; return 1
    fi
    if ! grep -qx "ARBRE propre" "$att"; then rm -f "$att"; echo "refusé : l'attestation check_features a été jouée sur un arbre modifié : la rejouer sur la tête déposée, arbre propre" >&2; return 1; fi
    if ! tail -1 "$att" | grep -qE '^CHECK_FEATURES VERT ([0-9]+)/\1$'; then rm -f "$att"; echo "refusé : l'attestation check_features ne finit pas sur « CHECK_FEATURES VERT n/n » ($(tail -1 "$att"))" >&2; return 1; fi
    # A reduced attestation (« SETS reduced », check_features on two sets) serves an applicative lot only.
    local sets; sets=$(grep -m1 '^SETS reduced' "$att")
    if [ -n "$sets" ] && [ "$weight" != applicatif ]; then rm -f "$att"; echo "refusé : attestation réduite ($sets) pour un lot $weight : jouer check_features.sh entier, sans CHECK_FEATURES_SETS" >&2; return 1; fi
    mkdir -p "$D/attestations"; mv "$att" "$D/attestations/$id-$(date +%Y%m%d-%H%M%S).log"
  fi
  # A lot deposited again under the same id takes the rank of its first deposit: behind every lot of the queue first
  # deposited before it, and behind its parent (19 Nov., c7: every redeposit fell at the tail, behind lots deposited
  # hours after it). A new id goes to the tail.
  local first again="" rang=""
  first=$(awk -F'\t' -v id="$id" '$2 == id && $3 == "déposé" {print $1; exit}' "$D/log.tsv" 2>/dev/null)
  [ -n "$first" ] && again=" (redéposé : rang du premier dépôt, $first)"
  # Returned (red, conflict) and deposited again within the hour: the rank it had at the return, behind its parent
  # (20 Nov., c7: a red of the guard mended in ten minutes must not fall back).
  rang=$(awk -F'\t' -v id="$id" -v now="$(date +%s)" '$2 == id && now - $1 <= 3600 {r = $3} END {print r}' "$D/rendus.tsv" 2>/dev/null)
  [ -n "$rang" ] && again=" (redéposé dans l'heure : rang $rang, celui du rendu)"
  # Before the queue is written: a refusal leaves nothing in the queue.
  commit_message_names "$id" "$full" "$parent" "$9" || return 1
  ( flock 9
    # The id checked again under the queue's lock, with the write (22 Nov. 2026, 01:32: two deposits of user-token-2
    # twelve seconds apart both passed the check above, made without the lock, and the queue held the lot twice).
    in_queue "$id" && { echo "refusé : l'id $id est déjà dans la file (déposé en même temps)" >&2; exit 3; }
    line=$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s' "$id" "$branch" "$full" "$kind" "$5" "$6" "$7" "$parent" "$9" "$vue" "$weight")
    if [ -n "$rang" ]; then
      awk -F'\t' -v rang="$rang" -v line="$line" -v parent="$parent" '
        { a[++n] = $0 }
        END {
          k = 0; pos = 0; ppos = 0
          for (i = 1; i <= n; i++) {
            if (a[i] ~ /^#/) { if (i > pos) pos = i; continue }
            split(a[i], f, "\t"); k++
            if (k < rang) pos = i
            if (f[1] == parent) ppos = i
          }
          if (ppos > pos) pos = ppos
          for (i = 1; i <= n; i++) { if (i == pos + 1) print line; print a[i] }
          if (pos == n) print line
        }' "$Q" > "$Q.new" && mv "$Q.new" "$Q"
    elif [ -z "$first" ]; then printf '%s\n' "$line" >> "$Q"
    else
      awk -F'\t' -v first="$first" -v line="$line" -v parent="$parent" '
        NR == FNR { if ($3 == "déposé" && !($2 in t)) t[$2] = $1; next }
        { a[++n] = $0 }
        END {
          pos = 0
          for (i = 1; i <= n; i++) {
            if (a[i] ~ /^#/) { if (i > pos) pos = i; continue }
            split(a[i], f, "\t"); ti = (f[1] in t) ? t[f[1]] : "9"
            if (ti < first || f[1] == parent) pos = i
          }
          for (i = 1; i <= n; i++) { if (i == pos + 1 || (pos == 0 && i == 1)) print line; print a[i] }
          if (pos == n) print line
        }' "$D/log.tsv" "$Q" > "$Q.new" && mv "$Q.new" "$Q"
    fi
    # A docs lot goes before the Rust lots waiting (19-20 Nov., c7: it costs a minute and delays nothing), unless a Rust
    # ancestor of it is still in the queue, behind which it stays. Placed first by the rules above, then moved up to just
    # before the first Rust lot if it landed behind one.
    if [ "$kind" = docs ] && [ "$(awk -F'\t' -v p="$parent" '
        !/^#/ { k[$1] = $4; par[$1] = $8 }
        END { while (p != "-" && p != "" && (p in k)) { if (k[p] == "rust") { print "non"; exit } ; p = par[p] } ; print "oui" }' "$Q")" = oui ]; then
      awk -F'\t' -v id="$id" '
        { a[++n] = $0 }
        END {
          r = 0; me = 0
          for (i = 1; i <= n; i++) { if (a[i] ~ /^#/) continue; split(a[i], f, "\t"); if (!r && f[4] == "rust") r = i; if (f[1] == id) me = i }
          for (i = 1; i <= n; i++) {
            if (r && me > r && i == r) print a[me]
            if (r && me > r && i == me) continue
            print a[i]
          }
        }' "$Q" > "$Q.new" && mv "$Q.new" "$Q"
    fi ) 9> "$D/queue.lock" || return 1
  local said=$kind; [ "$weight" = - ] || said="$kind, $weight"
  log "$id" déposé "$branch $(g rev-parse --short "$full") $said par $9$again"
  # The warnings first, « déposé » last: the scripts read it with tail -1 (21 Nov., c7).
  french_identifiers "$id" "$full" "$parent" "$9"
  judge_lot "$id" "$full" "$kind" "$9"
  # Said before the last line, « déposé : … », which the depositors read.
  tidy_declare "$id" ${RANGER:-}
  echo "déposé : $id ($said), $(queue_lines | grep -c .) lot(s) dans la file"
  return 0
}

# The lot judge (24 Nov. 2026, Lucie: a report of what breaks the repository's rules; c7: an opinion, never a refusal,
# once per diff): tools/poste/lot_judge.py of the worktree (master's code at the last pushed train; it is not a cache
# copy), in the background so that a deposit never waits for a model. Off unless PUSHER_JUDGE=1 (the unit's drop-in);
# docs lots are not judged. PUSHER_JUDGE_SYNC=1 waits for it (the witness).
judge_lot() { # <id> <head> <kind> <author>
  [ "${PUSHER_JUDGE:-0}" = 1 ] && [ "$3" != docs ] || return 0
  local p=$WT/tools/poste/lot_judge.py
  [ -f "$p" ] || { log "$1" juge "pas d'avis : lot_judge.py absent du worktree"; return 0; }
  if [ "${PUSHER_JUDGE_SYNC:-0}" = 1 ]; then
    (cd "$WT" && PUSHER_DIR="$D" python3 "$p" "$1" "$2" "$4") > /dev/null 2>&1 || true
  else
    (cd "$WT" && PUSHER_DIR="$D" setsid nohup python3 "$p" "$1" "$2" "$4" > /dev/null 2>&1 < /dev/null &)
  fi
  return 0
}

dequeue() {
  in_queue "$1" || { echo "absent de la file : $1" >&2; return 1; }
  remove_from_queue "$1"; log "$1" retiré; echo "retiré : $1"
}

# A red: out of the queue, in the log and in the author's inbox.
# **The entry a step took** (21 Nov., c7: e2e-equipier-faux-modele, dequeued and deposited again under the same id while
# its pass ran; the old train's red removed the new entry). A verdict acts on a queue entry only when it is the very line
# the step took (same id, head, kind, witness, suites, parent, author and view); a line deposited after it is left alone.
declare -A TAKEN=()
own_entry() { # <id> → 0 when the queue holds the entry the step took for this id (or the step took none under this id)
  local t=${TAKEN[$1]-}
  [ -n "$t" ] || return 0
  [ "$(queue_lines | awk -F'\t' -v id="$1" '$1 == id' | head -1)" = "$t" ]
}
red() { # <id> <author> <reason> <detail> → 1 when the verdict concerns an entry no longer queued (deposited again since)
  if in_queue "$1" && ! own_entry "$1"; then
    log "$1" "rouge d'un dépôt retiré" "$3 : $4 — le redépôt d'après reste en file"
    printf 'rouge-ancien\t%s\t%s\t%s (le redépôt reste en file)\n' "$1" "$3" "$4" >> "$D/inbox/$2.txt"
    echo "rouge d'un dépôt retiré $1 : le redépôt reste en file"; return 1
  fi
  # The line is kept: a red of the pusher's own making is deposited again as it was (19 Nov.).
  queue_lines | awk -F'\t' -v id="$1" '$1 == id' >> "$D/returned.tsv"
  # Its rank at the return, for a redeposit within the hour (20 Nov., c7).
  printf '%s\t%s\t%s\n' "$(date +%s)" "$1" "$(queue_lines | awk -F'\t' -v id="$1" '$1 == id {print NR; exit}')" >> "$D/rendus.tsv"
  remove_from_queue "$1"
  log "$1" rouge "$3 : $4"
  printf 'rouge\t%s\t%s\t%s\n' "$1" "$3" "$4" >> "$D/inbox/$2.txt"
  echo "rouge $1 ($3) : $4"
}
pushed() { # <id> <author> <branch>
  local h pr="" tok; h=$(g rev-parse --short HEAD)
  # **landed.tsv takes a lot only once master holds it** (2 Dec. 2026, 12:32: a full disk, four lots written there that
  # master never held, and their redeposits reposed empty): the pushed head, an ancestor of origin/master after a fetch.
  if ! { gfetch -q origin master && g merge-base --is-ancestor HEAD origin/master; } 2>/dev/null; then
    echo "$1 dit poussé, mais master $(g rev-parse --short origin/master 2>/dev/null) ne tient pas $h — rien n'est écrit dans landed.tsv ; la file est en pause ; la lever par rm $D/paused" > "$D/paused"
    log "$1" "file en pause" "$(cat "$D/paused")"; return 1
  fi
  pr=$(awk -F'\t' -v id="$1" '$1 == id {n=$2} END {print n}' "$SD/step-prs.tsv" 2>/dev/null)
  # The lot's original head, kept: a child deposited on it later reposes on its own commits only (19 Nov., c7).
  # id, original head, pushed head, declared witness and its suite (19 Nov., c7: an audit reads what proved each lot).
  # Then the lot's view (« - » when none), read by the hosts to close it.
  queue_lines | awk -F'\t' -v id="$1" -v h="$(g rev-parse HEAD)" '$1 == id {print $1 "\t" $3 "\t" h "\t" $5 "\t" $6 "\t" ($10 == "" ? "-" : $10)}' >> "$D/landed.tsv"
  # What the lot declared to tidy, now due after the declared delay: the lot, the landing's time, the pushed head, the
  # lot's own head (a worktree is removed only at it), its author, the entries.
  if [ -s "$D/tidy-decl/$1" ]; then
    queue_lines | awk -F'\t' -v id="$1" -v h="$(g rev-parse HEAD)" -v t="$(date +%s)" -v e="$(paste -sd' ' "$D/tidy-decl/$1")" \
      '$1 == id {print $1 "\t" t "\t" h "\t" $3 "\t" $9 "\t" e}' >> "$D/tidy.tsv"
    rm -f -- "$D/tidy-decl/$1"
  fi
  remove_from_queue "$1"
  log "$1" poussé "$h${pr:+ PR $pr}"
  printf 'poussé\t%s\t%s\t%s%s\n' "$1" "$h" "$3" "${pr:+	PR $pr}" >> "$D/inbox/$2.txt"
  # The three controls held (push_plain, or the guard's POUSSE): said on the pull request, which GitHub has marked
  # merged since master holds its head. A failed comment is said, never blocking.
  if [ -n "$pr" ]; then
    tok=$(gh_token) && GH_TOKEN=$tok "$GH" pr comment "$pr" --repo "$PR_REPO" --body \
      "Atterri sur master à $(g rev-parse HEAD). Les trois contrôles : status propre, aucun rebase en cours, FETCH_HEAD = HEAD." > /dev/null 2>&1 \
      || log "$1" "PR $pr : commentaire absent"
  fi
  echo "poussé $1 : $h"
}

# The witnesses of a scripts lot: for each script it changes, test_<name>.sh or test_<name>.py next to it, or the
# script itself when it is a witness. A script without a witness counts as the push guard counts it: as docs.
replay_scripts() { # <id> [quiet] → 0 green, 1 red (the failing witness on stdout); quiet: no « sans témoin » line
  local f dir n t played=""
  while IFS= read -r f; do
    [ -n "$f" ] || continue
    case "$f" in *.md) continue ;; esac
    dir=$(dirname "$f"); n=$(basename "$f"); n=${n%.*}
    for t in "$dir/test_$n.sh" "$dir/test_$n.py" "$f"; do
      # Only a witness script, test_*.sh or test_*.py (30 Nov. 2026, ticket
      # 2026-11-30-le-pousseur-joue-avec-bash-un-fichier-rust-dont-le-nom-commence-par-test: a Rust module test_support.rs
      # was played with bash and its lot returned). Any other source is judged by the Rust pass.
      case "$(basename "$t")" in test_*.sh|test_*.py) ;; *) continue ;; esac
      [ -f "$WT/$t" ] || continue
      case " $played " in *" $t "*) continue ;; esac
      played="$played $t"
      if (cd "$WT" && case "$t" in *.py) python3 "$t" ;; *) bash "$t" ;; esac) > "$SD/last-witness.log" 2>&1; then
        log "$1" témoin "$t vert"
      else
        log "$1" témoin "$t rouge"; echo "$t"; return 1
      fi
    done
    [ -n "$played" ] || [ "${2:-}" = quiet ] || log "$1" témoin "$f sans témoin (compté comme doc, comme la garde)"
  done < <(g diff --name-only "$BASE" HEAD)
  return 0
}

# The tickets' headers, for a docs or scripts train (19 Nov., c7: lucivy-ticket-lost-words-2 landed a « corrigé » ticket
# outside closed/, master went red at check_tickets, and three docs lots were pushed behind it). check_tickets.py on the
# reposed tree; when red, on master's own docs: 0 green, 1 red by the train (the refusals in last-red.txt), 4 master
# itself red (the train waits for a lot that mends it).
# Master's own docs at check_tickets: 0 green (or no check_tickets.py), 1 red.
master_tickets_red() {
  local c=extension/rag3weaver/scripts/check_tickets.py t=extension/rag3weaver/templates/tickets tmp r
  g cat-file -e "$BASE:$c" 2>/dev/null || return 1
  tmp=$(mktemp -d)
  # The script reads its table of fields beside the templates (29 Nov., c7: archived without it, the script died, and
  # every Rust train waited from 10:47 to 11:40 behind a master that was green).
  # shellcheck disable=SC2046
  g archive "$BASE" docs "$c" $(g cat-file -e "$BASE:$t" 2>/dev/null && echo "$t") | tar -x -C "$tmp"
  python3 "$tmp/$c" "$tmp" > /dev/null 2>&1; r=$?
  rm -rf -- "$tmp"
  [ $r != 0 ]
}

tickets_gate() {
  local c=extension/rag3weaver/scripts/check_tickets.py
  [ -f "$WT/$c" ] || return 0
  python3 "$WT/$c" "$WT" > "$SD/last-tickets.log" 2>&1 && return 0
  if ! master_tickets_red; then
    { echo "check_tickets rouge sur l'arbre reposé :"; grep -E '^  - ' "$SD/last-tickets.log" | head -3; } | paste -sd' ' > "$SD/last-red.txt"
    return 1
  fi
  return 4
}

# A train waiting on a master red at check_tickets goes behind the next lot of the queue that is not its own child, so
# a lot that mends master reaches the head; once every lot has waited on this master, the pusher idles.
tickets_wait() { # <line>…
  local ids="" line w=$D/tickets-wait.txt
  for line in "$@"; do ids="$ids $(f_ "$line" 1)"; done
  [ "$(head -1 "$w" 2>/dev/null)" = "$BASE" ] || echo "$BASE" > "$w"
  if grep -qx "$(f_ "$1" 1)" "$w"; then sleep "${PUSHER_IDLE:-60}"; return 0; fi
  for line in "$@"; do f_ "$line" 1 >> "$w"; done
  log "$TRAIN_LABEL" "en attente" "master $(g rev-parse --short "$BASE") rouge à check_tickets : le lot passe derrière le suivant"
  # The held lots take their descendants in the queue with them (29 Nov. 2026, ticket
  # 2026-11-29-l-attente-sur-un-master-rouge-aux-tickets-met-un-enfant-devant-son-parent: the held lot alone went behind
  # its grandchild, and the child, now ahead of its parent, was reposed without it): the group keeps its order and goes
  # behind the first lot that is not in it, whose parent is then never in the group.
  ( flock 9
    awk -F'\t' -v ids="$ids" 'BEGIN {n = split(ids, a, " "); for (i = 1; i <= n; i++) mine[a[i]] = 1}
      {l[NR] = $0; id[NR] = $1; par[NR] = (/^#/ ? "" : $8)}
      END {
        do {ch = 0; for (i = 1; i <= NR; i++) if (!(id[i] in mine) && par[i] != "" && (par[i] in mine) && l[i] !~ /^#/) {mine[id[i]] = 1; ch = 1}} while (ch)
        for (i = 1; i <= NR; i++) if (l[i] !~ /^#/ && (id[i] in mine)) {held = held l[i] "\n"; if (!first) first = i}
        for (i = 1; i <= NR; i++) {
          if (l[i] !~ /^#/ && (id[i] in mine)) continue
          print l[i]; if (held != "" && !done && i > first && l[i] !~ /^#/) {printf "%s", held; done = 1}
        }
        if (!done) printf "%s", held
      }' "$Q" > "$Q.new" && mv "$Q.new" "$Q" ) 9> "$D/queue.lock"
}

# confiner_race <journals>: 0 when every « validation : ROUGE (descendants laissés après la commande) » of the pass names
# a verdict with nothing left (restes: []), and there is at least one.
confiner_race() {
  local d n=0
  while IFS= read -r d; do
    [ -n "$d" ] || continue
    python3 -c 'import json, sys; sys.exit(0 if json.load(open(sys.argv[1])).get("restes") == [] else 1)' "$d/verdict.json" 2>/dev/null || return 1
    n=$((n + 1))
  done < <(grep -ho 'validation : ROUGE (descendants laissés après la commande) ; preuves : [^ ]*' "$1"/*.log 2>/dev/null | sed 's/.* ; preuves : //')
  [ "$n" -gt 0 ]
}

# A Rust lot: one pinned pass under `poste lourd`, the peak of its memory in the log. An environment red (code 124,
# poste held, a service that refuses) is replayed once; anything else is a code red.
replay_rust() { # <id> <journals> <witness> <witness_suite> <extra_suites> → 0 green, 1 code red, 2 environment red
  local id=$1 J=$2 witness=$3 suite=$4 extra=$5 rc peak last
  [ "$suite" = - ] && suite=e2e
  [ "$extra" = - ] && extra=
  # A timeout at the head of the command (20 Nov., c7): a measure reads the end of a heavy from it, and refuses behind one
  # whose end is unknown. An expiry (124) is an environment red, replayed once.
  poste_lourd timeout "${PUSHER_PASSE_MAX:-60m}" env CIBLE="$TARGET" APPLICATIVE_PASS="${TRAIN_APPLICATIVE:-}" PASS_IDE="${TRAIN_IDE:-}" SUITE_DU_TEMOIN="$suite" SUITES_EN_PLUS="${extra//,/ }" POSTE_MEM_MAX=32G \
    PEAK_FILE="$JR/$J.peak" bash -c '"$@"; rc=$?; cat "/sys/fs/cgroup$(sed -n "s/^0:://p" /proc/self/cgroup)/memory.peak" > "$PEAK_FILE" 2>/dev/null; exit $rc' \
    _ bash "$PASS" "$WTN" "$J" "$witness" - > "$JR/$J.out" 2>&1
  rc=$?
  peak=$(cat "$JR/$J.peak" 2>/dev/null); peak=${peak:-?}
  last=$(tail -1 "$JR/$J/resume.log" 2>/dev/null)
  log "$id" rejoué "$J : $last (rc $rc) peak=$peak"
  [ "$last" = VERT ] && return 0
  # No summary: the pass never ran (poste refused it, the worktree was missing) — the environment, not the lot.
  [ -s "$JR/$J/resume.log" ] || return 2
  if [ "$rc" = 124 ] || grep -qE '\(124\)|poste tenu|Connection refused|refuse la pose' "$JR/$J/resume.log" 2>/dev/null; then return 2; fi
  # **The confiner's race** (20 Nov., ticket of embarquement, c7): « descendants laissés après la commande » while its
  # verdict says nothing was left at the cleaning (restes: []) is a dbus session not yet closed when the guard looked.
  # An environment red, replayed once, until recherche's fix; a pid really left stays a code red.
  if confiner_race "$JR/$J"; then log "$id" "course du confineur" "descendants laissés, restes: [] — rejeu (ticket du 20 nov.)"; return 2; fi
  return 1
}

# Master, re-read after the replay: docs and scripts are pushed by the pusher itself (the guard is for a pass), under
# `poste push`, and only if master has not moved since the repose; otherwise the lot stays in the queue, reposed next step.
push_plain() { # <base> → 0 pushed, 1 master moved with code, 2 refused
  # Master moved by docs only since the repose (another session's page): the lot is reposed on it without a replay, as
  # the guard does, and pushed in the same step (19 Nov.: a scripts lot was taken three times while sessions wrote
  # pages). Code on master sends it back to the head of the queue, for a replay. Three tries.
  local i fresh base=$1
  for i in 1 2 3; do
    gfetch -q origin master || return 2
    fresh=$(g rev-parse FETCH_HEAD)
    if [ "$fresh" != "$base" ]; then
      g diff --quiet "$base" "$fresh" -- . ':(exclude,glob)**/docs/**' ':!*.md' || return 1
      g rebase -q "$fresh" > /dev/null 2>&1 || { g rebase --abort 2>/dev/null; return 1; }
      log "$TRAIN_LABEL" "master a bougé en docs seules" "reposé sur $(g rev-parse --short "$fresh"), sans rejeu"
      base=$fresh
    fi
    open_prs "$STAMP" - "$(g rev-parse HEAD)"
    if poste_push git -C "$WT" push -q origin HEAD:master; then
      gfetch -q origin master
      [ -z "$(g status --porcelain)" ] && [ ! -d "$(g rev-parse --git-dir)/rebase-merge" ] && [ "$(g rev-parse FETCH_HEAD)" = "$(g rev-parse HEAD)" ]
      return
    fi
    close_step_prs "le push vers master a été refusé (essai $i)"
  done
  return 2
}

# ── One pull request per lot (19 Nov., c7 and G) ──────────────────────────────────────────────────────────────────
# Before the push, each lot of the train gets a branch pusher/<STAMP>-<id>-final at its own tip on the final head, and
# a pull request from it to master. The push is a fast-forward to the final head, so GitHub marks every one of them
# merged. A pull request that cannot be opened (gh down, no token, no tip) is « PR absente » in the log and never
# stops the push; pr-catchup opens it later against a branch at the master of before. No ref is ever deleted.

# The token of PR_ACCOUNT, checked: its login must be PR_ACCOUNT. The active account is never touched.
gh_token() {
  local tok
  tok=$("$GH" auth token --user "$PR_ACCOUNT" 2>/dev/null) && [ -n "$tok" ] || return 1
  [ "$(GH_TOKEN=$tok "$GH" api user --jq .login 2>/dev/null)" = "$PR_ACCOUNT" ] || return 1
  printf '%s' "$tok"
}

# A pull request's body: what was replayed, under which lib; no attribution line.
pr_body() { # <id> <branch> <author> <kind> <witness> <suite> <extra> <tip> <final> <journals>
  local lib="aucune : pas de passe Rust"
  # The lib in its long form, from every journal of the pass, as the guard reads it (the summary's first line carries
  # only the short form, 19 Nov., G).
  if [ "${10}" != - ]; then
    lib=$(grep -ho 'rag3db-build-[0-9a-f]\{40\}' "$JR/${10}"/*.log 2>/dev/null | sort -u | paste -sd' ')
    [ -n "$lib" ] || lib="non lue"
  fi
  printf 'Lot %s de la session %s, branche %s (%s), reposé et poussé par le pousseur.\n\n' "$1" "$3" "$2" "$4"
  printf -- '- Lib : %s\n- Témoin : %s (%s) ; suites en plus : %s\n- Rejeu : %s\n' "$lib" "$5" "$6" "$7" "${10/#-/sans passe}"
  printf -- '- Pointe du lot sur la tête finale : %s ; tête finale : %s\n' "$8" "$9"
  printf -- '- Les trois contrôles suivent le push, en commentaire de cette PR.\n'
}

# Open one pull request per lot of the last repose, on the final head: never fails. Called by push_plain before its
# push, and by the guard through PRE_PUSH (the final head appended after the guard's own rebase).
open_prs() { # <stamp> <journals|-> <final head>
  local stamp=$1 jn=$2 final=$3 tok master id branch author kind w s x pids subj tip last n url err
  local -a lots=()
  # A lot dequeued during the pass or the guard: 75 withdraws the push (the guard stops), before any pull request.
  # The queue lines the step took for the lots of this repose (step-lots.tsv is not in the queue's format).
  [ -s "$SD/step-lots.tsv" ] && mapfile -t lots < <(awk -F'\t' 'NR == FNR {want[$1] = 1; next} ($1 in want)' "$SD/step-lots.tsv" "$D/taken.tsv" 2>/dev/null)
  [ ${#lots[@]} -gt 0 ] && ! left_queue "$stamp" "${lots[@]}" && return 75
  : > "$SD/step-prs.tsv"
  [ -s "$SD/step-lots.tsv" ] || return 0
  if ! tok=$(gh_token); then
    while IFS=$'\t' read -r id _; do log "$id" "PR absente : pas de jeton gh de $PR_ACCOUNT"; done < "$SD/step-lots.tsv"
    return 0
  fi
  gfetch -q origin master 2>/dev/null; master=$(g rev-parse FETCH_HEAD)
  # The commits of the final head over master, in order, by patch id: each lot's tip is its last own commit; the last
  # lot's tip is the final head itself (a commit the guard adds, the copies of closed tickets, goes with it).
  g log -p --no-merges --reverse --format='commit %H' "$master..$final" | g patch-id --stable > "$D/final-patchids"
  last=$(tail -1 "$SD/step-lots.tsv" | cut -f1)
  while IFS=$'\t' read -r id branch author kind w s x pids subj; do
    tip=$(awk -v ids=" $pids " 'index(ids, " " $1 " ") {t=$2} END {print t}' "$D/final-patchids")
    [ "$id" = "$last" ] && [ -n "$tip" ] && tip=$final
    [ -n "$tip" ] || { log "$id" "PR absente : aucun commit du lot sur la tête finale"; continue; }
    g push -q origin "$tip:refs/heads/pusher/$stamp-$id-final" 2>/dev/null || { log "$id" "PR absente : push de pusher/$stamp-$id-final refusé"; continue; }
    if url=$(GH_TOKEN=$tok "$GH" pr create --repo "$PR_REPO" --base master --head "pusher/$stamp-$id-final" \
        --title "$id : $subj" --body "$(pr_body "$id" "$branch" "$author" "$kind" "$w" "$s" "$x" "$tip" "$final" "$jn")" 2>"$SD/last-gh.err"); then
      n=${url##*/}
      log "$id" "PR $n ouverte" "$url"
      printf '%s\t%s\n' "$id" "$n" >> "$SD/step-prs.tsv"
    else
      err=$(head -1 "$SD/last-gh.err"); log "$id" "PR absente : gh pr create a échoué" "$err"
    fi
  done < "$SD/step-lots.tsv"
  return 0
}

# The pull requests of this step that will not land: the push was refused after they opened (master moved, the guard
# stopped). Each is closed with the reason, « PR <n> fermée » in the log; a lot reposed later gets a new one (19 Nov., G).
close_step_prs() { # <reason>
  local tok id n
  [ -s "$SD/step-prs.tsv" ] || return 0
  tok=$(gh_token) || { while IFS=$'\t' read -r id n; do log "$id" "PR $n : fermeture impossible, pas de jeton" "$1"; done < "$SD/step-prs.tsv"; : > "$SD/step-prs.tsv"; return 0; }
  while IFS=$'\t' read -r id n; do
    if GH_TOKEN=$tok "$GH" pr close "$n" --repo "$PR_REPO" --comment "fermée sans atterrir : $1" > /dev/null 2>&1; then
      log "$id" "PR $n fermée" "$1"
    else
      log "$id" "PR $n : fermeture refusée" "$1"
    fi
  done < "$SD/step-prs.tsv"
  : > "$SD/step-prs.tsv"
}

# A lot that landed without its pull request: a branch -base at the master it landed on, -final at its tip, the pull
# request from one to the other, closed with where it landed. No ref is deleted.
pr_catchup() { # <id> <master before> <tip> <author> <subject>
  local tok stamp url n
  tok=$(gh_token) || { log "$1" "PR absente : pas de jeton gh de $PR_ACCOUNT (rattrapage)"; return 1; }
  stamp=$(date +%Y%m%d-%H%M%S)
  g push -q origin "$2:refs/heads/pusher/$stamp-$1-base" "$3:refs/heads/pusher/$stamp-$1-final" || { log "$1" "PR absente : push des branches du rattrapage refusé"; return 1; }
  url=$(GH_TOKEN=$tok "$GH" pr create --repo "$PR_REPO" --base "pusher/$stamp-$1-base" --head "pusher/$stamp-$1-final" \
    --title "$1 : $5" --body "Lot $1 de la session $4, poussé par le pousseur sans sa PR ; rattrapage. Atterri sur master à $3.") \
    || { log "$1" "PR absente : gh pr create a échoué (rattrapage)"; return 1; }
  n=${url##*/}
  log "$1" "PR $n ouverte" "$url (rattrapage)"
  GH_TOKEN=$tok "$GH" pr close "$n" --repo "$PR_REPO" --comment "atterri sur master à $3" > /dev/null 2>&1 \
    && log "$1" "PR $n fermée" "atterri sur master à $3" || log "$1" "PR $n : fermeture refusée"
}

# ── The train (lot 2) ────────────────────────────────────────────────────────────────────────────────────────────
# A step takes up to PUSHER_TRAIN_MAX lots from the head of the queue (4 by default), reposes them in order on
# master, replays the train once and pushes it all when green. When red, the bisection: the first half is reposed
# and replayed alone, down to one lot; a green prefix is pushed, and what follows it stays at the head of the queue
# for the next step. A red lot leaves the queue with its children (a lot written on it).
TRAIN_MAX=${PUSHER_TRAIN_MAX:-4}
# The lots of a train that have left the queue since it was taken, or been deposited again (another entry under the same
# id: c7, 21 Nov., e2e-equipier-faux-modele) (a dequeue during its pass or its guard, 21 Nov.: c7,
# arbre-diffs-des-vues withdrawn at 10:07 during its pass and pushed at 10:13). Each is said « retiré pendant la passe,
# non poussé »; the train is not pushed, its other lots stay in the queue for the next step.
left_queue() { # <label> <line>… → 0 when every lot is still in the queue
  local label=$1 line id gone=""; shift
  for line in "$@"; do id=$(f_ "$line" 1); { in_queue "$id" && [ "$(queue_lines | awk -F'\t' -v id="$id" '$1 == id' | head -1)" = "$line" ]; } || gone="$gone $id"; done
  [ -n "$gone" ] || return 0
  for id in $gone; do log "$id" "retiré pendant la passe, non poussé" "train $label"; done
  log "$label" "train arrêté" "lot(s) retiré(s) pendant la passe :$gone ; les autres restent en file"
  return 1
}
f_() { printf '%s\n' "$1" | cut -f"$2"; }   # <queue line> <field number>
kind_rank() { case "$1" in docs) echo 0 ;; scripts) echo 1 ;; *) echo 2 ;; esac; }

# A red lot and, through the queue, its children and theirs.
red_family() { # <id> <author> <reason> <detail>
  local child
  red "$1" "$2" "$3" "$4" || return 0
  queue_lines | awk -F'\t' -v p="$1" '$8 == p {print $1 "\t" $9}' | while IFS=$'\t' read -r child author; do
    red_family "$child" "$author" "parent rouge" "son parent $1 est rouge"
  done
}

# **Files declared generated are rebuilt at the repose** (20 Nov. 2026, c7: the IDE bundle, a one-line app.js nobody writes
# by hand, returned mode-pair-4 and ide-fenetres-5 at each tty slice). `tools/poste/generated_files.txt` on master lists
# `<path> TAB <command>`. While a cherry-pick stops on conflicts that are all declared generated, each is taken from the
# reposed side (master and the lots before), its command rebuilds it from the merged sources, `<command> --check`
# confirms it, and the cherry-pick continues. Any other file in conflict, a rebuild or a check that fails: the conflict
# stays, returned to the author. 0 when the cherry-pick ended, 1 otherwise (still in progress, for the caller's abort).
rebuild_generated() { # <id>
  local id=$1 list conflicts f cmd cmds path n=0
  list=$(g show HEAD:tools/poste/generated_files.txt 2>/dev/null | grep -v '^#' | grep -P '\t')
  [ -n "$list" ] || return 1
  # **No cherry-pick in progress, nothing to rebuild** (2 Dec. 2026, 13:41: a cherry-pick that failed before it started
  # left no CHERRY_PICK_HEAD, this returned 0, and the lot passed for reposed with none of its commits).
  g rev-parse -q --verify CHERRY_PICK_HEAD > /dev/null || return 1
  # The unit's PATH has no node (fnm puts it in login shells only): its stable alias goes first, when present.
  local gpath=$PATH nb=${PUSHER_NODE_BIN:-$HOME/.local/share/fnm/aliases/default/bin}
  [ -x "$nb/node" ] && gpath=$nb:$PATH
  while g rev-parse -q --verify CHERRY_PICK_HEAD > /dev/null; do
    conflicts=$(g diff --name-only --diff-filter=U)
    [ -n "$conflicts" ] || return 1
    cmds=""
    for f in $conflicts; do
      cmd=$(printf '%s\n' "$list" | awk -F'\t' -v p="$f" '$1 == p { print $2; exit }')
      [ -n "$cmd" ] || return 1
      g checkout -q --ours -- "$f" || return 1
      printf '%s\n' "$cmds" | grep -qxF "$cmd" || cmds="${cmds:+$cmds
}$cmd"
    done
    while IFS= read -r cmd; do
      [ -n "$cmd" ] || continue
      ( cd "$WT" && PATH=$gpath timeout "${PUSHER_GEN_MAX:-900}" bash -c "$cmd" ) >> "$SD/last-repose.log" 2>&1 || { echo "rebâti refusé : $cmd" >> "$SD/last-repose.log"; return 1; }
      ( cd "$WT" && PATH=$gpath timeout "${PUSHER_GEN_MAX:-900}" bash -c "$cmd --check" ) >> "$SD/last-repose.log" 2>&1 || { echo "contrôle refusé : $cmd --check" >> "$SD/last-repose.log"; return 1; }
      while IFS=$'\t' read -r path _; do g add -- "$path"; done < <(printf '%s\n' "$list" | awk -F'\t' -v c="$cmd" '$2 == c')
    done <<< "$cmds"
    n=$((n + 1))
    log "$id" "généré rebâti" "$(printf '%s ' $conflicts)par $(printf '%s' "$cmds" | paste -sd';')"
    if g diff --cached --quiet; then
      g -c core.editor=true cherry-pick --skip >> "$SD/last-repose.log" 2>&1 || true
    else
      g -c core.editor=true -c core.attributesFile="$D/attributes" -c merge.test-decls.driver="$(decls_driver)" cherry-pick --continue >> "$SD/last-repose.log" 2>&1 || true
    fi
    [ "$n" -lt 50 ] || return 1
  done
  return 0
}

# Repose the given lines on BASE, in the pusher's worktree, under the branch RB. Prints the id of the lot whose
# cherry-pick conflicts and returns 1; returns 0 when every lot is reposed.
# **A write refused during a repose pauses the queue** (2 Dec. 2026, 12:32: luciepc's disk full, four lots said
# « déjà sur master » then « poussé », master unmoved; a refused object write was returned to its author as a conflict).
# The disk, a lock or a permission is the poste's, never the lot's: the queue stops with the reason, the lot stays.
# Echoes « #écriture » for the caller, which says the pause and stops the step; returns 2.
write_refused() { # <lot> <what failed> <log>
  local why; why=$(grep -m1 -iE 'No space left|Unable to create|could not write|insufficient permission|cannot lock|Read-only file system|unable to write|Permission denied|Disk quota|fatal' "$3" 2>/dev/null)
  echo "écriture refusée pendant la repose de $1 ($2) : ${why:-$(tail -1 "$3" 2>/dev/null)} — la file est en pause ; la lever par rm $D/paused une fois la cause réglée" > "$D/paused"
  log "$1" "file en pause" "$(cat "$D/paused")"
  echo "#écriture"; return 2
}

# A failed cherry-pick is the lot's (a conflict) only when files are unmerged; otherwise it is the poste's (a lock, the
# disk, a file of the worktree in its way): never the author's to mend, never a repose that went through.
write_failure_in() { # <log>
  [ -z "$(g diff --name-only --diff-filter=U 2>/dev/null)" ]
}

repose() { # <line>…
  local line id head commits par pex before
  if ! { g checkout -q -f -B "$RB" "$BASE" && g clean -q -fd; } > "$SD/last-repose.log" 2>&1; then
    write_refused "$(f_ "$1" 1)" "checkout de $(g rev-parse --short "$BASE" 2>/dev/null)" "$SD/last-repose.log"; return 2
  fi
  # The lots of this repose, for their pull requests (open_prs): one line each, written after its cherry-pick. The
  # pull requests of an earlier step are not this step's: a docs push that landed left its own here (19 Nov.: the
  # guard stopping parent-cache tried to close PR 47, landed twenty minutes before).
  : > "$SD/step-lots.tsv"; : > "$SD/step-prs.tsv"
  for line in "$@"; do
    id=$(f_ "$line" 1); head=$(f_ "$line" 3); par=$(f_ "$line" 8); pex=""
    # A child leaves out its parent's original commits by the parent's original head (c7's rule: rebase --onto it);
    # the patch filter stays under it, for commits already on master by another way.
    [ "$par" = - ] || pex=$(origin_head "$par")
    # By patch: a commit whose change is already on the reposed head (a parent that landed reposed, under new hashes)
    # is left out (19 Nov.: picking it again conflicted with the parent's later commits).
    if ! commits=$(g rev-list --reverse --no-merges --cherry-pick --right-only "HEAD...$head" ${pex:+"^$pex"} 2> "$SD/last-repose.log"); then
      write_refused "$id" "lecture de ses commits" "$SD/last-repose.log"; return 2
    fi
    # **Nor the original commits of any lot that already landed** (1 Dec. 2026, 21:11, ticket
    # 2026-12-01-un-lot-empile-rejoue-les-commits-d-origine-de-son-parent-atterri: a lot redeposited with another parent
    # still held its first parent's original commits). They are taken out **after** the patch filter, by intersection:
    # passed as `^head` to --cherry-pick, the original heads of landed lots also hid master's side from the patch filter
    # (2 Dec. 2026, 05:53: demo-donnees returned on a conflict, its copies replayed because a landed head built on the
    # reposed form of their commits excluded that form from the comparison). The original heads of the last landed lots
    # (landed.tsv); one missing here is ignored.
    if [ -n "$commits" ]; then
      local own
      # Never the lot's own head, which a wrong line could hold (2 Dec. 2026, 12:56).
      own=$(g rev-list --ignore-missing "$head" $(awk -F'\t' -v h="$head" '$2 ~ /^[0-9a-f]{40}$/ && $2 != h {print "^" $2}' "$D/landed.tsv" 2>/dev/null | tail -n "${PUSHER_LANDED_EXCLUDED:-400}"))
      commits=$(printf '%s\n' $commits | grep -xF -f <(printf '%s\n' $own) | paste -sd' ' -)
    fi
    # **Nor the copies of its parent's commits** (2 Dec. 2026, demo-donnees carried copies by cherry-pick, under other sha,
    # of its parent table-cleaning's commits): a copy whose original reached master under another form (another patch id)
    # is known neither by ancestry nor by the patch filter against master. A copy keeps the patch of its original: the commits whose patch id is
    # that of one of the parent's original commits (from its base to its original head) are left out. A copy retouched
    # by hand (a conflict resolved in its cherry-pick) has another patch id and stays invisible: the deposit says so.
    if [ -n "$pex" ] && [ -n "$commits" ]; then
      local pids keep="" c
      pids=$(g log -p --no-merges --format='commit %H' "$(g merge-base "$pex" HEAD)..$pex" 2>/dev/null | g patch-id --stable | awk '{print $1}')
      for c in $commits; do
        printf '%s\n' "$pids" | grep -qx "$(g show "$c" | g patch-id --stable | awk '{print $1}')" || keep="$keep $c"
      done
      commits=${keep# }
    fi
    # **A selection that comes out empty is said** (2 Dec. 2026, 13:41: lots reposed with none of their commits, silently):
    # empty is right only when the lot's head is already on the reposed head.
    if [ -z "$commits" ]; then
      g merge-base --is-ancestor "$head" HEAD 2>/dev/null && continue
      echo "aucun commit de $id n'est choisi pour la repose, mais sa tête $(printf %.10s "$head") n'est pas sur $(g rev-parse --short HEAD)" > "$SD/last-repose.log"
      write_refused "$id" "sélection vide" "$SD/last-repose.log"; return 2
    fi
    # docs/nouveautes.md takes every lot's line at its head: the two sides are kept (union), as a session resolves
    # it by hand. Any other collision stays a conflict for the author.
    # --allow-empty keeps a commit empty from its origin (a marker); --empty=drop still drops one that became empty.
    before=$(g rev-parse HEAD)
    if ! g -c core.attributesFile="$D/attributes" -c merge.test-decls.driver="$(decls_driver)" cherry-pick --allow-empty --empty=drop $commits > "$SD/last-repose.log" 2>&1 \
       && ! rebuild_generated "$id"; then
      if write_failure_in "$SD/last-repose.log"; then
        g cherry-pick --abort 2>/dev/null
        write_refused "$id" "cherry-pick" "$SD/last-repose.log"; return 2
      fi
      # The files in conflict, named for the author (19 Nov., c7: « bute : » said nothing).
      g diff --name-only --diff-filter=U | paste -sd' ' > "$SD/last-conflict.txt"
      g cherry-pick --abort 2>/dev/null
      echo "$id"; return 1
    fi
    # **What was chosen is on the reposed head** (2 Dec. 2026): a cherry-pick that went through but left HEAD where it was
    # (its commits dropped as empty) is not a repose of the lot.
    if [ "$(g rev-parse HEAD)" = "$before" ]; then
      echo "le cherry-pick de $id ($(echo $commits | wc -w) commit(s)) n'a rien posé sur $(g rev-parse --short HEAD)" > "$SD/last-repose.log"
      write_refused "$id" "cherry-pick sans effet" "$SD/last-repose.log"; return 2
    fi
    # id, branch, author, kind, witness, witness suite, extra suites, the patch ids of its reposed commits, subject.
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$id" "$(f_ "$line" 2)" "$(f_ "$line" 9)" "$(f_ "$line" 4)" \
      "$(f_ "$line" 5)" "$(f_ "$line" 6)" "$(f_ "$line" 7)" \
      "$(g log -p --no-merges --format='commit %H' "$before..HEAD" | g patch-id --stable | awk '{print $1}' | paste -sd' ')" \
      "$(g log -1 --format=%s HEAD)" >> "$SD/step-lots.tsv"
  done
  # The submodules at the reposed head's pointers, before the pass and the guard: a checkout and a cherry-pick move a
  # pointer in the index, never the submodule (19 Nov., parent-cache: the pass played the old codeparsers, and the
  # guard saw « M extension/rag3weaver/codeparsers »).
  if ! g submodule update --init --quiet > "$SD/last-repose.log" 2>&1; then
    write_failure_in "$SD/last-repose.log" && { write_refused "${id:-sous-module}" "sous-module" "$SD/last-repose.log"; return 2; }
    echo "le sous-module ne se met pas au pointeur du lot : $(tail -1 "$SD/last-repose.log")" > "$SD/last-conflict.txt"
    echo "${id:-sous-module}"; return 1
  fi
  return 0
}

# Replay the reposed train by its heaviest kind: 0 green, 1 code red, 2 environment red. JNAME receives the journals
# name of a Rust pass, for the guard.
replay_train() { # <line>…
  local line rank=0 r first="" suite=e2e extra="" w s x
  for line in "$@"; do r=$(kind_rank "$(f_ "$line" 4)"); [ "$r" -gt "$rank" ] && rank=$r; done
  case $rank in
    0) return 0 ;;
    1) replay_scripts "$TRAIN_LABEL" > "$SD/last-red.txt" && return 0; return 1 ;;
  esac
  # The witnesses of the scripts a Rust train changes too (19 Nov., archi: ui/ide/lib/boite.ts and its test_boite.sh),
  # before the pass: seconds, and a red one returns the train without twenty minutes of pass.
  replay_scripts "$TRAIN_LABEL" quiet > "$SD/last-red.txt" || return 1
  # A Rust train: one pass. Its witness is the first Rust lot's; the other Rust lots' witnesses (e2e suites) and
  # every lot's extra suites join SUITES_EN_PLUS; a lib witness is covered by the whole lib that the pass plays.
  for line in "$@"; do
    [ "$(f_ "$line" 4)" = rust ] || continue
    w=$(f_ "$line" 5); s=$(f_ "$line" 6); x=$(f_ "$line" 7)
    # A later lot adds its suite: with « e2e » (or « - ») its witness names an e2e suite; with a named suite its
    # witness is a test of it, played by playing the suite (19 Nov.: a test's name was given as a suite).
    if [ -z "$first" ]; then first=$w; [ "$s" = - ] || suite=$s
    else case "$s" in lib|navigateur|tty) ;; e2e|-) extra="$extra,$w" ;; *) extra="$extra,$s" ;; esac; fi
    [ "$x" = - ] || extra="$extra,$x"
  done
  extra=$(echo "${extra#,}" | tr ',' '\n' | awk 'NF && !seen[$0]++' | paste -sd,)
  # **The applicative pass** (5 Dec. 2026, Lucie's rule): a train whose Rust lots are all applicative (the queue's
  # eleventh field, see weight_of) plays APPLICATIVE_PASS=1 — its witness, declared suites, the whole lib, check_features
  # on two sets; PASS_IDE=1 adds the IDE's steps when the train touches what the page reads. A heavy lot, a line written
  # before the weight, or a mixed train, keeps the full pass; the night's pass of master catches what this one skips.
  TRAIN_APPLICATIVE=1; TRAIN_IDE=""
  for line in "$@"; do [ "$(f_ "$line" 4)" = rust ] || continue; [ "$(f_ "$line" 11)" = applicatif ] || TRAIN_APPLICATIVE=""; done
  if [ -n "$TRAIN_APPLICATIVE" ] && ! g diff --quiet origin/master HEAD -- extension/rag3weaver/ui extension/rag3weaver/templates 'extension/rag3weaver/src/daemon_host*'; then TRAIN_IDE=1; fi
  [ -n "$TRAIN_APPLICATIVE" ] && log "$TRAIN_LABEL" "passe applicative" "${TRAIN_IDE:+avec le bundle et le navigateur}"
  # A code red carries the folder of its pass's journals to the author (19 Nov., c7: recherche could not find its red).
  JNAME=pusher-$STAMP-$TRAIN_LABEL
  replay_rust "$TRAIN_LABEL" "$JNAME" "$first" "$suite" "${extra:--}"
  case $? in
    0) return 0 ;;
    1) { tail -1 "$JR/$JNAME/resume.log" 2>/dev/null | tr -d '\n'; echo " — journaux : $JR/$JNAME"; } > "$SD/last-red.txt"; return 1 ;;
  esac
  log "$TRAIN_LABEL" "rouge d'environnement, rejeu"
  JNAME=$JNAME-2
  replay_rust "$TRAIN_LABEL" "$JNAME" "$first" "$suite" "${extra:--}"
  case $? in
    0) return 0 ;;
    1) { tail -1 "$JR/$JNAME/resume.log" 2>/dev/null | tr -d '\n'; echo " — journaux : $JR/$JNAME"; } > "$SD/last-red.txt"; return 1 ;;
    *) return 2 ;;
  esac
}

# Push the reposed train: a Rust train through the guard, the others by the pusher itself. 0 pushed, 1 master moved
# (the lots stay at the head of the queue), 2 refused (the message in $D/last-red.txt).
# lock_back: 0 when the relayed push lock answers again within PUSHER_LOCK_WAIT seconds (« poste push --qui » leaves 3
# while the relay host does not answer), polled every PUSHER_LOCK_POLL seconds (30).
lock_back() {
  local waited=0
  [ -n "$POSTE" ] || return 0
  while :; do
    "$POSTE" push --qui > /dev/null 2>&1; [ $? = 3 ] || return 0
    [ "$waited" -ge "${PUSHER_LOCK_WAIT:-1800}" ] && return 1
    sleep "${PUSHER_LOCK_POLL:-30}"; waited=$((waited + ${PUSHER_LOCK_POLL:-30}))
  done
}
push_train() { # <line>…
  local line rank=0 r out
  for line in "$@"; do r=$(kind_rank "$(f_ "$line" 4)"); [ "$r" -gt "$rank" ] && rank=$r; done
  if [ "$rank" = 2 ]; then
    # The guard calls PRE_PUSH with the final head, after its own rebase: the pull requests open on what lands.
    out=$(PRE_PUSH="bash $SELF open-prs $STAMP $JNAME" poste_push bash "$GUARD" "$WTN" "$JNAME" 2>&1)
    log "$TRAIN_LABEL" garde "$(echo "$out" | tail -1)"
    [ "$(echo "$out" | tail -1)" = POUSSE ] && return 0
    # The relayed push lock unreachable (21 Nov., embarquement by c7): nothing ran, the lot is not at fault (5).
    echo "$out" | grep -q "n'a pas pu être pris (ssh muet ou refusé)" && return 5
    # The guard did not push: the pull requests it opened through PRE_PUSH will not land.
    close_step_prs "la garde n'a pas poussé : $(echo "$out" | grep -m1 'ARRÊT' || echo "$out" | tail -1)"
    echo "$out" | grep -q 'ARRÊT : le pousseur retire le push' && return 4
    echo "$out" | grep -qE 'master a apporté du code|push refusé' && return 1
    echo "$out" | grep -m1 'ARRÊT' > "$SD/last-red.txt"; return 2
  fi
  push_plain "$BASE"; r=$?
  [ $r = 2 ] && echo "push refusé ou contrôles faux après le push" > "$SD/last-red.txt"
  return $r
}

# ── The lib and the cache (lot 3) ─────────────────────────────────────────────────────────────────────────────
# The pinned lib is the one the pass names (RAG3DB_LIB=rag3db-build-<commit>-…). It is late when master has changed
# what it is built from since its commit: the Rust lots wait, c7 is told (lib-late), the bascule stays a window.
# Prints the reason when late, nothing when the lib is up to date.
lib_late() {
  local lc changed
  lc=$(grep -om1 'rag3db-build-[0-9a-f]\{40\}' "$PASS" | sed 's/rag3db-build-//')
  [ -n "$lc" ] || { echo "la passe ($PASS) ne nomme aucune lib"; return; }
  g cat-file -e "$lc^{commit}" 2>/dev/null || { echo "la lib épinglée $lc n'est pas un commit connu du worktree"; return; }
  # shellcheck disable=SC2086
  changed=$(g diff --name-only "$lc" origin/master -- $LIB_PATHS | head -3 | paste -sd' ')
  [ -z "$changed" ] || echo "lib épinglée sur ${lc:0:10}, master a changé le moteur depuis ($changed…) : bascule à faire"
}

# After a pushed train: the cache copies of what it changed, by the table tools/poste/cache_copies.txt of the pushed
# tree (« <source> <name in the cache> <witness> »). The old copy is kept as <name>.avant-<label>, the new one
# installed, its witness played against the copy; a red witness puts the old copy back and pauses the queue. The other
# postes get the same bytes, proved by their sha256. Returns 3 when pusher.sh itself was recopied (run re-executes).
recopy() { # <label> [pushed head]
  local label=$1 src name witness sum peer rc=0 table lib run
  # **What was pushed** (5 Dec. 2026, 16:39: the deduction had checked out the whole red train to rerun its failing test,
  # and this recopy installed the pusher.sh of the lot still in the queue): the worktree back on the pushed head first.
  if [ -n "${2:-}" ] && [ "$(g rev-parse HEAD)" != "$(g rev-parse "$2")" ]; then
    g checkout -q --detach "$2" || { log "$label" "recopie refusée" "le worktree ne revient pas sur la tête poussée $2"; echo "recopie impossible : le worktree ne revient pas sur la tête poussée (lot $label) ; appeler c7" > "$D/paused"; return 1; }
  fi
  table=$(g show HEAD:tools/poste/cache_copies.txt 2>/dev/null | grep -vE '^[[:space:]]*(#|$)') || return 0
  while read -r src name witness; do
    g diff --quiet "$BASE" HEAD -- "$src" && continue
    [ -f "$CACHE_DIR/$name" ] && cp -p "$CACHE_DIR/$name" "$CACHE_DIR/$name.avant-$label"
    install -m 755 "$WT/$src" "$CACHE_DIR/$name.neuf" && mv "$CACHE_DIR/$name.neuf" "$CACHE_DIR/$name"
    sum=$(sha256sum "$CACHE_DIR/$name" | cut -c1-16)
    # A witness runs by its kind: .py by python3, the rest by bash (19 Nov.: test_menage.py by bash ran ImageMagick's
    # import, which waited for a screen, and the queue stood still 40 minutes).
    case "$witness" in *.py) run=(python3 -I) ;; *) run=(bash) ;; esac
    # The witness runs in a clean environment (20 Nov., garde-repousse-docs landed through slot 2: spec_settle exports
    # PILE_AVANT for the train's guard, and test_push_garde.sh, inheriting it, judged every case in pile mode on a foreign
    # commit; the pusher paused at 23:15).
    if (cd "$WT" && env -u PILE_AVANT -u PILE_TESTE -u PRE_PUSH timeout 600 "${run[@]}" "$witness" "$CACHE_DIR/$name") > "$SD/last-recopy.log" 2>&1; then
      log "$label" recopié "$name $sum, témoin vert"
    else
      [ -f "$CACHE_DIR/$name.avant-$label" ] && mv "$CACHE_DIR/$name.avant-$label" "$CACHE_DIR/$name"
      log "$label" "recopie refusée" "$name : témoin rouge contre la copie ($SD/last-recopy.log), ancienne copie remise"
      echo "recopie de $name refusée : témoin rouge contre la copie (lot $label) ; appeler c7" > "$D/paused"
      return 1
    fi
    for peer in $PEERS; do
      if scp -q "$CACHE_DIR/$name" "$peer:.cache/rag3weaver-build/$name.neuf" && \
         ssh -o BatchMode=yes "$peer" bash -s "$name" "$label" "$sum" > "$SD/last-peer.log" 2>&1 <<'PEER'
cd ~/.cache/rag3weaver-build || exit 1
[ -f "$1" ] && cp -p "$1" "$1.avant-$2"
chmod 755 "$1.neuf" && mv "$1.neuf" "$1" && [ "$(sha256sum "$1" | cut -c1-16)" = "$3" ]
PEER
      then log "$label" "recopié chez $peer" "$name $sum"
      else log "$label" "recopie refusée chez $peer" "$name ($D/last-peer.log)"; echo "recopie de $name chez $peer refusée (lot $label) ; appeler c7" > "$D/paused"; return 1
      fi
    done
    [ "$name" = pusher.sh ] && rc=3
    if [ "$name" = "$PIN_SCRIPT" ]; then
      lib=$(grep -om1 'RAG3DB_LIB=rag3db-build-[0-9a-f]\{40\}[^ ]*' "$CACHE_DIR/$name" | cut -d= -f2)
      if [ -n "$lib" ] && [ "$(cat "$CACHE_DIR/lib-des-passes" 2>/dev/null)" != "$lib" ]; then
        [ -f "$CACHE_DIR/lib-des-passes" ] && cp -p "$CACHE_DIR/lib-des-passes" "$CACHE_DIR/lib-des-passes.avant-$label"
        echo "$lib" > "$CACHE_DIR/lib-des-passes.neuf" && mv "$CACHE_DIR/lib-des-passes.neuf" "$CACHE_DIR/lib-des-passes"
        log "$label" "lib-des-passes" "$lib"
      fi
    fi
  done <<< "$table"
  return $rc
}

# **« déjà sur master » only when proven** (2 Dec. 2026, 12:32: a repose that wrote nothing left HEAD on master, and
# four lots were said landed): the lot's head is an ancestor of master — the one proof, # never landed.tsv, which a full disk once filled with lots master did not hold (2 Dec. 2026, 12:56). Unproven: the queue
# pauses, saying so.
landed_proven() { # <line>
  g merge-base --is-ancestor "$(f_ "$1" 3)" "$BASE" 2>/dev/null
}
nothing_reposed() { # <line>… — every lot proven landed is said so; the first unproven pauses the queue (return 1)
  local line
  for line in "$@"; do
    landed_proven "$line" || {
      echo "rien à reposer pour $(f_ "$line" 1), mais sa tête $(f_ "$line" 3 | cut -c1-10) n'est pas prouvée sur master $(g rev-parse --short "$BASE") — la file est en pause ; la lever par rm $D/paused" > "$D/paused"
      log "$(f_ "$line" 1)" "file en pause" "$(cat "$D/paused")"; return 1
    }
  done
  for line in "$@"; do log "$(f_ "$line" 1)" "déjà sur master"; pushed "$(f_ "$line" 1)" "$(f_ "$line" 9)" "$(f_ "$line" 2)"; done
}

# The replay of the train A, with the bisection, then its push: part is the prefix under test.
replay_and_push_a() {
  # The replay, with the bisection: part is the prefix under test.
  part=("${train[@]}")
  local train_red="" train_label="" train_head="" train_jd="" whole=${#train[@]} stayed line res nr nv tests s t
  while :; do
    if [ "$reposed" = 1 ]; then
      TRAIN_LABEL=$(f_ "${part[0]}" 1); [ ${#part[@]} -gt 1 ] && TRAIN_LABEL="$TRAIN_LABEL+$(( ${#part[@]} - 1 ))"
      RB="pusher/$STAMP-$TRAIN_LABEL"
      repose "${part[@]}" > /dev/null || { [ -e "$D/paused" ] || log "$TRAIN_LABEL" "repose d'une moitié refusée"; return 0; }
    fi
    reposed=1
    # Every commit of the part already on master (pushed by another way): nothing to replay or push.
    if [ "$(g rev-parse HEAD)" = "$BASE" ]; then
      nothing_reposed "${part[@]}"; return 0
    fi
    rank=0; for line in "${part[@]}"; do r=$(kind_rank "$(f_ "$line" 4)"); [ "$r" -gt "$rank" ] && rank=$r; done
    # The tickets' gate for every kind (21 Nov., c7: a Rust lot that carries a ticket is gated like a docs lot).
    tickets_gate; gate=$?
    [ $gate = 4 ] && { tickets_wait "${part[@]}"; return 0; }
    if [ $gate = 0 ]; then
      g push -q origin "HEAD:refs/heads/$RB" || { log "$TRAIN_LABEL" "push de la repose $RB refusé, rejoué au pas suivant"; return 0; }
      log "$TRAIN_LABEL" reposé "$RB $(g rev-parse --short HEAD) sur $(g rev-parse --short "$BASE")"
      replay_train "${part[@]}"
      case $? in
        0) break ;;
        2) for line in "${part[@]}"; do red_family "$(f_ "$line" 1)" "$(f_ "$line" 9)" environnement "deux rouges d'environnement pour le train $TRAIN_LABEL : appeler c7"; done
           return 0 ;;
      esac
    fi
    # **No replay of a lot that left the queue** (24 Nov. 2026, c7: ed-lot-judge, dequeued at 04:53:33 while its train
    # replayed, was reposed alone by the bisection at 05:05:53, 13 min on a lot nobody waited for): the departed lots
    # leave the train; the remaining ones are replayed as they are, never halved for a red they may not hold; none left,
    # nothing is replayed. A train so reduced never counts as landed whole (B was reposed on a head that held them).
    stayed=(); for line in "${part[@]}"; do in_queue "$(f_ "$line" 1)" && stayed+=("$line"); done
    if [ ${#stayed[@]} -lt ${#part[@]} ]; then
      for line in "${part[@]}"; do in_queue "$(f_ "$line" 1)" || log "$(f_ "$line" 1)" "retiré pendant la passe" "ni rejoué ni rendu (train $TRAIN_LABEL)"; done
      [ ${#stayed[@]} = 0 ] && return 0
      log "$TRAIN_LABEL" "train réduit" "rejoue les ${#stayed[@]} lot(s) resté(s) en file, sans bissection"
      part=("${stayed[@]}"); train=("${stayed[@]}"); whole=0; train_label=""; continue
    fi
    n=${#part[@]}
    if [ "$n" = 1 ]; then
      # A lone lot red on tests that are not its witness: rerun them before returning it (lone_reruns above).
      lone_reruns "${part[0]}" && return 0
      red_family "$(f_ "${part[0]}" 1)" "$(f_ "${part[0]}" 9)" code "$(cat "$SD/last-red.txt" 2>/dev/null)"
      return 0
    fi
    half=$(( n / 2 ))
    # The red of the whole train, kept for the deduction below (a code red: an environment red returned above).
    [ -z "$train_label" ] && { train_label=$TRAIN_LABEL; train_red=$(head -1 "$SD/last-red.txt" 2>/dev/null)
      train_head=$(g rev-parse HEAD); train_jd=$(sed -n 's/.* — journaux : //p' "$SD/last-red.txt" | head -1); }
    log "$TRAIN_LABEL" bissection "rouge sur $n lots, rejoue les $half premiers"
    part=("${part[@]:0:$half}")
  done
  left_queue "$TRAIN_LABEL" "${part[@]}" || return 0
  push_train "${part[@]}"; rc=$?
  # **The push lock unreachable** (21 Nov. 2026, embarquement by c7: emb-reuse-by-hash, green at 15:40 while the tablet
  # that holds the relayed lock rebooted, was returned red with an empty reason). Not the lot's defect: wait for the lock
  # (PUSHER_LOCK_WAIT seconds, 1800 by default) and push the same train again, without a second pass; still
  # unreachable, the lots stay in the queue, « verrou injoignable » in the log, never red.
  if [ $rc = 5 ]; then
    for line in "${part[@]}"; do log "$(f_ "$line" 1)" "verrou injoignable" "le verrou de push ne répond pas : attente du poste, sans rejeu"; done
    lock_back && { log "$TRAIN_LABEL" "verrou de push revenu" "le même train repoussé, sans seconde passe"; push_train "${part[@]}"; rc=$?; }
    if [ $rc = 5 ]; then log "$TRAIN_LABEL" "verrou injoignable" "après ${PUSHER_LOCK_WAIT:-1800} s : les lots restent en tête de file, rien de rendu"; return 0; fi
  fi
  case $rc in
    4) log "$TRAIN_LABEL" "la garde n'a pas poussé : un lot a quitté la file pendant la garde" ;;
    0) pushed_head=$(g rev-parse HEAD)
       for line in "${part[@]}"; do pushed "$(f_ "$line" 1)" "$(f_ "$line" 9)" "$(f_ "$line" 2)"; done
       [ ${#part[@]} = "$whole" ] && A_FULL_PUSHED=1
       # **The culprit by deduction** (24 Nov. 2026, c7: ed-lot-judge, the second of a red train of two whose first
       # landed green alone, was taken again at the same head and cost a pass): the train was red in code, its green
       # prefix is pushed, one lot is left: that lot is returned red now, never replayed alone.
       # Only on a red reproduced (1 Dec. 2026, the deduction's reruns above): the train's failing tests rerun on its tree.
       if [ -n "$train_label" ] && [ $(( ${#train[@]} - ${#part[@]} )) = 1 ]; then
         line=${train[$(( ${#train[@]} - 1 ))]}
         if [ -n "$train_jd" ] && res=$(deduction_reruns "$train_head" "$train_jd"); then
           read -r nr nv tests <<< "$res"
           if [ "$nv" = 0 ]; then
             red_family "$(f_ "$line" 1)" "$(f_ "$line" 9)" code "le train $train_label a rougi (${train_red:-rouge}) et $(f_ "${part[0]}" 1), rejoué seul, est vert ; $tests rouge à chaque rejeu ($nr sur $DEDUCTION_RERUNS) : ce lot en est la seule cause"
           elif [ "$nr" = 0 ]; then
             log "$(f_ "$line" 1)" "reste en file" "rouge instable dans le train $train_label, vert seul ×$nv : $tests"
           else
             log "$(f_ "$line" 1)" "reste en file" "instable ($nr/$nv) dans le train $train_label : $tests"
             failing_tests "$train_jd" | while IFS=$'\t' read -r s t; do
               printf '%s\t%s\t%s\t%s\t%s\n' "$(date +%Y-%m-%dT%H:%M:%S)" "$s" "$t" "$(f_ "$line" 1)" "$nr/$nv" >> "$D/unstable.tsv"
             done
           fi
         else
           red_family "$(f_ "$line" 1)" "$(f_ "$line" 9)" code "le train $train_label a rougi (${train_red:-rouge}) et $(f_ "${part[0]}" 1), rejoué seul, est vert : ce lot en est la seule cause"
         fi
       fi
       # A refused recopy has paused the queue already; 3 means pusher.sh itself was recopied.
       recopy "$TRAIN_LABEL" "$pushed_head"; [ $? = 3 ] && return 3 ;;
    1) log "$TRAIN_LABEL" "master a bougé : reposé au pas suivant" ;;
    # A rebase that meets a conflict: only the lots in conflict alone are returned (guard_conflicts above).
    *) if grep -q 'rebase.*bute' "$SD/last-red.txt" 2>/dev/null && guard_conflicts "${part[@]}"; then :
       else for line in "${part[@]}"; do red_family "$(f_ "$line" 1)" "$(f_ "$line" 9)" garde "$(cat "$SD/last-red.txt" 2>/dev/null)"; done; fi ;;
  esac
  return 0
}

# ── The second slot (19 Nov., c7 and G) ──────────────────────────────────────────────────────────────────────────
# B, the lots after A, reposed on A's reposed head in the second worktree and replayed while A is. If A lands whole,
# B is pushed without a replay: the guard's pile mode (PILE_AVANT = A's head) checks that A is on master and that B is
# what was replayed. If A does not land whole (red, bisection, master moved), B is thrown away: its lots stay in the
# queue, never returned. If B is red, its lots stay too, for their own replay next step.
slot2_env() { WTN=$WTN2; WT=$WS/$WTN; TARGET=$TARGET2; SD=$D/slot2; mkdir -p "$SD"; export PUSHER_WT_NAME=$WTN PUSHER_TARGET=$TARGET PUSHER_SD=$SD; }
spec_run() { # <A's head> <line>… — in the background; its result in slot2/result: <code>\t<journals>\t<label>
  local line refs="" branch
  slot2_env
  BASE=$1; shift
  echo "$BASE" > "$SD/base"; : > "$SD/result"
  TRAIN_LABEL=$(f_ "$1" 1); [ $# -gt 1 ] && TRAIN_LABEL="$TRAIN_LABEL+$(( $# - 1 ))"
  RB="pusher/$STAMP-$TRAIN_LABEL"
  [ -d "$WT" ] || { log "$TRAIN_LABEL" "créneau 2 jeté" "worktree $WT absent"; printf '6\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return; }
  for line in "$@"; do branch=$(f_ "$line" 2); refs="$refs +refs/heads/$branch:refs/remotes/origin/$branch"; done
  # shellcheck disable=SC2086
  # Every exit says why (24 Nov. 2026, c7: two environment reds of slot 2 with no reason anywhere): git's first line.
  gfetch -q origin $refs 2> "$SD/last-git.err" || { log "$TRAIN_LABEL" "créneau 2 jeté" "fetch des branches du train refusé : $(grep -m1 . "$SD/last-git.err" | sed 's/[[:space:]]*$//')"; printf '6\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return; }
  for line in "$@"; do
    [ "$(g rev-parse "origin/$(f_ "$line" 2)")" = "$(f_ "$line" 3)" ] || { log "$TRAIN_LABEL" "créneau 2 jeté" "$(f_ "$line" 1) a bougé"; printf '4\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return; }
  done
  repose "$@" > /dev/null || { log "$TRAIN_LABEL" "créneau 2 jeté" "$([ -e "$D/paused" ] && echo "écriture refusée, file en pause" || echo "la repose sur la tête de A bute")"; printf '5\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return; }
  # The tickets' gate in slot 2 too (21 Nov., c7: garde-repousse-docs landed through slot 2 with a ticket in closed/
  # whose État said « ouvert », and master went red at check_tickets). Red by the lot: a code red with the refusal; master
  # itself red: thrown, the lots wait in the queue.
  tickets_gate; case $? in
    1) log "$TRAIN_LABEL" "créneau 2 rouge" "$(cat "$SD/last-red.txt")"; printf '1\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return ;;
    4) log "$TRAIN_LABEL" "créneau 2 jeté" "master rouge à check_tickets"; printf '6\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return ;;
  esac
  g push -q origin "HEAD:refs/heads/$RB" 2> "$SD/last-git.err" || { log "$TRAIN_LABEL" "créneau 2 jeté" "push de $RB refusé : $(grep -m1 -vE '^(To |error: failed to push)' "$SD/last-git.err" | sed -e 's/^remote: //' -e 's/[[:space:]]*$//')"; printf '6\t-\t%s\n' "$TRAIN_LABEL" > "$SD/result"; return; }
  log "$TRAIN_LABEL" "reposé (créneau 2)" "$RB $(g rev-parse --short HEAD) sur $(g rev-parse --short "$BASE"), la tête de A"
  JNAME=-
  replay_train "$@"
  printf '%s\t%s\t%s\n' "$?" "$JNAME" "$TRAIN_LABEL" > "$SD/result"
}
spec_settle() { # after A: push B, or leave its lots in the queue
  local res code jn label line
  res=$(cat "$D/slot2/result" 2>/dev/null); code=$(f_ "$res" 1); jn=$(f_ "$res" 2); label=$(f_ "$res" 3)
  if [ "$A_FULL_PUSHED" != 1 ]; then log "${label:-créneau2}" "créneau 2 jeté" "A n'a pas atterri entier : ses lots restent en file"; return 0; fi
  left_queue "$label" "${spec[@]}" || { log "$label" "créneau 2 jeté" "un lot a quitté la file pendant la passe"; return 0; }
  # **Sans verdict sur ses lots, le créneau 2 est jeté, jamais rouge** (20 Nov., c7 and mémoire: at 22:16,
  # memoire-extraction-cut was written « créneau 2 rouge » with an empty reason, its pass cut, nothing failed; a red
  # reads as a defect of the lot). No result (the pass cut or never finished), or an environment red (2): « jeté » with
  # its reason. A code red (1) of the lot keeps « créneau 2 rouge », with its reason or its journals.
  case "$code" in
    0) ;;
    1) log "$label" "créneau 2 rouge" "ses lots restent en file pour leur propre rejeu ($(head -1 "$D/slot2/last-red.txt" 2>/dev/null || true)${jn:+ ; journaux $JR/$jn})"; return 0 ;;
    2) log "${label:-créneau2}" "créneau 2 jeté" "rouge d'environnement, rien de jugé sur ses lots : ils restent en file"; return 0 ;;
    # 6: thrown by spec_run, which already said why on its line (24 Nov. 2026): nothing more to write.
    6) return 0 ;;
    '') log "${label:-créneau2}" "créneau 2 jeté" "sans résultat (passe interrompue ou jamais finie), rien de jugé : ses lots restent en file"; return 0 ;;
    *) log "${label:-créneau2}" "créneau 2 jeté" "code $code, rien de jugé sur ses lots : ils restent en file"; return 0 ;;
  esac
  (
    slot2_env; BASE=$(cat "$SD/base"); JNAME=$jn; TRAIN_LABEL=$label
    PILE_AVANT=$BASE; export PILE_AVANT
    push_train "${spec[@]}"
    case $? in
      5) log "$TRAIN_LABEL" "verrou injoignable" "créneau 2 : ses lots restent en file, rien de rendu" ;;
      0) for line in "${spec[@]}"; do pushed "$(f_ "$line" 1)" "$(f_ "$line" 9)" "$(f_ "$line" 2)"; done
         recopy "$TRAIN_LABEL"; [ $? = 3 ] && exit 3; exit 0 ;;
      1) log "$TRAIN_LABEL" "créneau 2 : master a bougé" "ses lots restent en file" ;;
      4) log "$TRAIN_LABEL" "créneau 2 : la garde n'a pas poussé" "un lot a quitté la file pendant la garde" ;;
      *) log "$TRAIN_LABEL" "créneau 2 : la garde n'a pas poussé" "ses lots restent en file : $(head -1 "$SD/last-red.txt" 2>/dev/null)" ;;
    esac
    exit 0
  )
}

# **A conflict at the guard returns only the lots in conflict** (1 Dec. 2026, 18:38, ticket
# 2026-12-01-un-conflit-a-la-garde-rend-tout-le-train: a docs lot and a Rust lot returned together when the guard's rebase
# met visions pushed by the docs lane; the Rust lot reposed cleanly on its own). Each lot of the train is merged alone on
# the new master, with the repose's merge rules: a lot in conflict is returned, naming its files; the others stay in the
# queue, replayed at the next step. 1 when no lot conflicts alone (the conflict is the train's together): the caller
# returns them all, as before.
guard_conflicts() { # <line>…
  local line b out files n=0 kept=""
  gfetch -q origin master || return 1
  for line in "$@"; do
    b=$(f_ "$line" 2)
    out=$(g -c core.attributesFile="$D/attributes" -c merge.test-decls.driver="$(decls_driver)" \
      merge-tree --write-tree --name-only origin/master "origin/$b" 2>/dev/null) && continue
    files=$(printf '%s\n' "$out" | sed -n '2,/^$/p' | grep -v '^$' | paste -sd' ' -)
    [ -n "$files" ] || continue
    red_family "$(f_ "$line" 1)" "$(f_ "$line" 9)" garde "le rebase sur master $(g rev-parse --short origin/master) bute sur ce lot : $files"
    n=$((n + 1))
  done
  [ "$n" -gt 0 ] || return 1
  for line in "$@"; do
    in_queue "$(f_ "$line" 1)" && { log "$(f_ "$line" 1)" "reste en file" "le conflit à la garde est d'un autre lot du train : rejoué au pas suivant"; }
  done
  return 0
}

# **The docs lane waits for a train that changes the same file** (same ticket): the files a docs lot changes, against
# those of the lots of the train in progress (taken.tsv). Prints the files in common, nothing when none.
docs_overlap() { # <line>
  local b f tf
  b=$(f_ "$1" 2)
  gfetch -q origin "+refs/heads/$b:refs/remotes/origin/$b" 2> /dev/null || return 0
  f=$(g diff --name-only "origin/master...origin/$b" | sort -u)
  tf=$(cut -f2 "$D/taken.tsv" 2>/dev/null | while read -r tb; do [ -n "$tb" ] && g diff --name-only "origin/master...origin/$tb" 2>/dev/null; done | sort -u)
  comm -12 <(printf '%s\n' "$f") <(printf '%s\n' "$tf") | grep -v '^$' | paste -sd' ' -
}

# ── The docs lane (23 Nov. 2026, c7: docs lots of a few seconds waited an hour behind Rust trains) ────────────────────
# While a Rust train replays, a docs lot (its kind says so: nothing outside the docs) does not change what the train
# tests: it is reposed on master in its own worktree and pushed, one at a time, the oldest first, never a lot of the
# step nor a child of a queued lot. The Rust train then lands on the master that moved by docs only, as the guard does.
docs_env() { WTN=$WTN3; WT=$WS/$WTN; SD=$D/docs; mkdir -p "$SD"; }
docs_lane() { # <flag> — in the background, while the flag exists
  local flag=$1 line seen=" " common
  docs_env
  [ -d "$WT" ] || { log docs "voie des docs fermée" "pas de worktree $WT"; return 0; }
  [ "$(g config user.email)" = "$EMAIL" ] || { log docs "voie des docs fermée" "identité git du worktree : $(g config user.email)"; return 0; }
  while [ -e "$flag" ]; do
    line=$(queue_lines | awk -F'\t' -v taken="$(cut -f1 "$D/taken.tsv" 2>/dev/null | paste -sd' ') $seen" '
      BEGIN {n = split(taken, a, " "); for (i = 1; i <= n; i++) t[a[i]] = 1}
      {q[$1] = 1} $4 == "docs" && !($1 in t) && ($8 == "-" || $8 == "" || !($8 in q)) {print; exit}')
    if [ -n "$line" ]; then
      seen="$seen$(f_ "$line" 1) "
      # A docs lot on a file the train changes waits for the end of the train (docs_overlap above).
      common=$(docs_overlap "$line")
      if [ -n "$common" ]; then log "$(f_ "$line" 1)" "attend la fin du train" "il touche $common, que le train en cours modifie aussi"
      else docs_one "$line"; fi
    else sleep "${PUSHER_DOCS_POLL:-5}"; fi
  done
}
docs_one() { # <line>
  local id branch author gate
  id=$(f_ "$1" 1); branch=$(f_ "$1" 2); author=$(f_ "$1" 9)
  TAKEN=(); TAKEN[$id]=$1
  log "$id" pris "$branch docs, par la voie des docs pendant un train"
  gfetch -q origin master "+refs/heads/$branch:refs/remotes/origin/$branch" || { log "$id" "voie des docs : fetch refusé, au pas suivant"; return 0; }
  if [ "$(g rev-parse "origin/$branch")" != "$(f_ "$1" 3)" ]; then
    red_family "$id" "$author" "tête bougée" "$branch est sur $(g rev-parse --short "origin/$branch"), déposé à $(g rev-parse --short "$(f_ "$1" 3)") : redéposer"; return 0
  fi
  BASE=$(g rev-parse origin/master); STAMP=$(date +%Y%m%d-%H%M%S-%3N)-docs; TRAIN_LABEL=$id; RB="pusher/$STAMP-$id"
  if ! repose "$1" > /dev/null; then
    [ -e "$D/paused" ] && return 0
    red_family "$id" "$author" conflit "la repose sur master $(g rev-parse --short "$BASE") bute sur : $(cat "$SD/last-conflict.txt" 2>/dev/null)"; return 0
  fi
  [ "$(g rev-parse HEAD)" = "$BASE" ] && { nothing_reposed "$1"; return 0; }
  tickets_gate; gate=$?
  [ $gate = 4 ] && { log "$id" "voie des docs : master rouge à check_tickets, au pas suivant"; return 0; }
  [ $gate = 0 ] || { red_family "$id" "$author" tickets "$(cat "$SD/last-red.txt" 2>/dev/null)"; return 0; }
  in_queue "$id" && own_entry "$id" || { log "$id" "retiré pendant la voie des docs, non poussé"; return 0; }
  push_plain "$BASE"
  case $? in
    0) pushed "$id" "$author" "$branch" ;;
    1) log "$id" "voie des docs : master a bougé avec du code, au pas suivant" ;;
    *) red_family "$id" "$author" garde "$(cat "$SD/last-red.txt" 2>/dev/null)" ;;
  esac
}

step() {
  [ -e "$D/paused" ] && { echo "file en pause : $(cat "$D/paused")"; return 0; }
  [ -e "$HELD" ] && { echo "master tenu : $(cat "$HELD")"; return 0; }
  tidy_due
  [ "$(g config user.email)" = "$EMAIL" ] || { echo "identité git du worktree : $(g config user.email)" > "$D/paused"; echo "pause : identité git"; return 1; }
  local -a train=() kept=() part=()
  local line id branch author refs="" n half reposed=0 late="" skipped=" "
  [ -n "$(queue_lines)" ] || { echo "file vide"; return 0; }
  gfetch -q origin master || { log train "fetch de master refusé, rejoué au pas suivant"; return 0; }
  late=$(lib_late)
  if [ -n "$late" ]; then
    [ -s "$D/lib-late" ] || log lib "en retard : $late"
    echo "$late" > "$D/lib-late"
  else
    [ -e "$D/lib-late" ] && { rm -f -- "$D/lib-late"; log lib "à jour : les lots rust reprennent"; }
  fi
  # The train: up to TRAIN_MAX lots in queue order; under a late lib, the Rust lots and their children stay queued.
  # A lot that changes the source of a cache copy closes its train: the lots after it run on the new copy, recopied
  # once the train is pushed (19 Nov.: a pass changed with the lot that needed it would run the old copy).
  local sources closed=""
  sources=$(g show origin/master:tools/poste/cache_copies.txt 2>/dev/null | grep -vE '^[[:space:]]*(#|$)' | awk '{print $1}')
  while IFS= read -r line; do
    id=$(f_ "$line" 1)
    if { [ -n "$late" ] && [ "$(f_ "$line" 4)" = rust ]; } || [[ "$skipped" == *" $(f_ "$line" 8) "* ]]; then
      skipped="$skipped$id "; continue
    fi
    [ -z "$closed" ] && [ ${#train[@]} -lt "$TRAIN_MAX" ] || continue
    train+=("$line")
    branch=$(f_ "$line" 2)
    gfetch -q origin "+refs/heads/$branch:refs/remotes/origin/$branch" 2>/dev/null
    if [ -n "$sources" ] && g diff --name-only "$(g merge-base origin/master "origin/$branch" 2>/dev/null)" "origin/$branch" 2>/dev/null | grep -qxF "$sources"; then
      closed=$id; log "$id" "train fermé" "le lot change une copie du cache"
    fi
  done < <(queue_lines)
  [ ${#train[@]} -gt 0 ] || { echo "lots rust suspendus : lib en retard ($late)"; return 0; }
  # B, for the second slot: the next lots, by the same rules, when A replays Rust and does not change a cache copy.
  local -a spec=(); local spec_pid="" ina=" " closed2="" rank=0 rc
  for line in "${train[@]}"; do ina="$ina$(f_ "$line" 1) "; [ "$(f_ "$line" 4)" = rust ] && rank=2; done
  if [ "$SLOTS" -ge 2 ] && [ -z "$closed" ] && [ $rank = 2 ]; then
    while IFS= read -r line; do
      id=$(f_ "$line" 1)
      [[ "$ina" == *" $id "* ]] && continue
      if { [ -n "$late" ] && [ "$(f_ "$line" 4)" = rust ]; } || [[ "$skipped" == *" $(f_ "$line" 8) "* ]]; then
        skipped="$skipped$id "; continue
      fi
      [ -z "$closed2" ] && [ ${#spec[@]} -lt "$TRAIN_MAX" ] || continue
      spec+=("$line")
      branch=$(f_ "$line" 2)
      gfetch -q origin "+refs/heads/$branch:refs/remotes/origin/$branch" 2>/dev/null
      if [ -n "$sources" ] && g diff --name-only "$(g merge-base origin/master "origin/$branch" 2>/dev/null)" "origin/$branch" 2>/dev/null | grep -qxF "$sources"; then
        closed2=$id
      fi
    done < <(queue_lines)
  fi
  # Also on disk, for open-prs (PRE_PUSH), which runs in the guard's process.
  TAKEN=(); : > "$D/taken.tsv"; for line in "${train[@]}" "${spec[@]}"; do TAKEN[$(f_ "$line" 1)]=$line; printf '%s\n' "$line" >> "$D/taken.tsv"; done
  for line in "${train[@]}"; do
    branch=$(f_ "$line" 2); refs="$refs +refs/heads/$branch:refs/remotes/origin/$branch"
    log "$(f_ "$line" 1)" pris "$branch $(f_ "$line" 4), train de ${#train[@]}"
  done
  # shellcheck disable=SC2086
  gfetch -q origin master $refs || { echo "fetch du train" > "$SD/last-red.txt"; log train "fetch refusé, rejoué au pas suivant"; return 0; }
  # A branch that moved since its deposit: returned, with its children.
  for line in "${train[@]}"; do
    id=$(f_ "$line" 1); branch=$(f_ "$line" 2); author=$(f_ "$line" 9)
    in_queue "$id" || continue
    if [ "$(g rev-parse "origin/$branch")" != "$(f_ "$line" 3)" ]; then
      red_family "$id" "$author" "tête bougée" "$branch est sur $(g rev-parse --short "origin/$branch"), déposé à $(g rev-parse --short "$(f_ "$line" 3)") : redéposer"
    else kept+=("$line"); fi
  done
  BASE=$(g rev-parse origin/master)
  # A Rust train is not taken on a master red at check_tickets: its pass would go red at check_features after twenty
  # minutes (19 Nov., the chains of arbre and embarquement). It waits behind the next lot, so a docs lot that mends
  # master reaches the head; the docs and scripts trains are judged on their reposed tree (tickets_gate).
  rank=0; for line in "${kept[@]}"; do r=$(kind_rank "$(f_ "$line" 4)"); [ "$r" -gt "$rank" ] && rank=$r; done
  if [ "$rank" = 2 ] && master_tickets_red; then
    TRAIN_LABEL=$(f_ "${kept[0]}" 1); tickets_wait "${kept[@]}"; return 0
  fi
  # To the millisecond: two steps in the same second reposed under the same branch name, and the push of the second
  # repose was refused (19 Nov.).
  STAMP=$(date +%Y%m%d-%H%M%S-%3N)
  # The repose: a conflicting lot leaves the train (and the queue, with its children), the rest is reposed again.
  while :; do
    train=(); for line in "${kept[@]}"; do in_queue "$(f_ "$line" 1)" && train+=("$line"); done
    [ ${#train[@]} -gt 0 ] || return 0
    TRAIN_LABEL=$(f_ "${train[0]}" 1); [ ${#train[@]} -gt 1 ] && TRAIN_LABEL="$TRAIN_LABEL+$(( ${#train[@]} - 1 ))"
    RB="pusher/$STAMP-$TRAIN_LABEL"
    id=$(repose "${train[@]}") && break
    [ "$id" = "#écriture" ] && return 0
    for line in "${train[@]}"; do [ "$(f_ "$line" 1)" = "$id" ] && author=$(f_ "$line" 9); done
    red_family "$id" "$author" conflit "la repose sur master $(g rev-parse --short "$BASE") bute sur : $(cat "$SD/last-conflict.txt" 2>/dev/null) — $(grep -m1 -E 'CONFLICT|error' "$SD/last-repose.log")"
    kept=("${train[@]}")
  done
  # The second slot: B, reposed on A's head in its own worktree, replayed while A is (19 Nov.).
  [ ${#spec[@]} -gt 0 ] && { A_HEAD=$(g rev-parse HEAD); spec_run "$A_HEAD" "${spec[@]}" & spec_pid=$!; }
  A_FULL_PUSHED=0
  # The docs lane while a Rust train replays, and only with no train B in the second slot (23 Nov., c7): a docs lot
  # landing makes the guard repose A, and B, speculative on A's head, would be thrown away (a replay of 20 to 60 min).
  local docs_pid=""
  if [ $rank = 2 ] && [ ${#spec[@]} = 0 ]; then : > "$D/rust-running"; docs_lane "$D/rust-running" & docs_pid=$!; fi
  replay_and_push_a; rc=$?
  [ -n "$docs_pid" ] && { rm -f -- "$D/rust-running"; wait "$docs_pid"; }
  # A step that waits for B says so (24 Nov. 2026, c7: ten minutes without « pris » after a push read as a halt); said
  # each time B is to be settled, its pass running or just ended.
  if [ -n "$spec_pid" ]; then
    log "$(f_ "${spec[0]}" 1)$([ ${#spec[@]} -gt 1 ] && echo "+$(( ${#spec[@]} - 1 ))")" "attend la passe du créneau 2" "$(for line in "${spec[@]}"; do f_ "$line" 1; done | paste -sd' ')"
  fi
  if [ -n "$spec_pid" ]; then wait "$spec_pid"; spec_settle; [ $? = 3 ] && rc=3; fi
  return $rc
}

# **The deduction's reruns** (1 Dec. 2026, ticket 2026-12-01-la-deduction-du-coupable-accuse-un-lot-sur-un-rouge-instable:
# closed-vocabulary-at-ingest returned « seule cause » of a browser red on 30 Nov., then landed green at the same head).
# Before the last lot of a red train is returned by deduction, the failing tests of the train are rerun, each alone, on
# the train's reposed tree (passe_epinglee.sh … relance), DEDUCTION_RERUNS times: red each time, the lot is returned;
# green each time, it stays in the queue for its own pass; mixed, it stays too, and the tests join unstable.tsv, which
# `pusher.sh summary` shows. One rerun decides nothing about an unstable test: green once proves no innocence, red once
# no fault.
DEDUCTION_RERUNS=${PUSHER_DEDUCTION_RERUNS:-3}
DEDUCTION_RERUN_MAX=${PUSHER_DEDUCTION_RERUN_MAX:-20m}

# failing_tests <journals>: « suite<TAB>test » for each test of a step that a rerun can play alone (témoins navigateur,
# lib, an e2e suite), read as « ... FAILED » in that step's log.
failing_tests() {
  # Only the tests marked « ... FAILED » in their step's own log (1 Dec. 2026, 23:43: a witness that catches its panic by
  # design left a « panicked » line in the summary, though « ... ok », and was rerun and named unstable with the true red).
  local step s log
  awk '/^== / {print substr($0, 4)}' "$1/resume.log" 2>/dev/null | awk '!seen[$0]++' | while IFS= read -r step; do
    case "$step" in
      "témoins navigateur") s=navigateur; log=navigateur.log ;;
      lib) s=lib; log=lib.log ;;
      e2e_*) s=$step; log=$step.log ;;
      *) continue ;;
    esac
    grep -aoE '^test [^ ]+( - should panic)? \.\.\. FAILED$' "$1/$log" 2>/dev/null | awk -v s="$s" '{print s "\t" $2}'
  done | awk '!seen[$0]++'
}

# deduction_reruns <train head> <journals of its red>: « <reds> <greens> <tests> » after DEDUCTION_RERUNS reruns of its
# failing tests on that head; 1 when it has no test to rerun (a red outside a test: the deduction stands as before).
deduction_reruns() {
  local head=$1 jd=$2 tests i r=0 v=0 red s t jn
  tests=$(failing_tests "$jd"); [ -n "$tests" ] || return 1
  g checkout -q --detach "$head" 2> /dev/null || return 1
  for i in $(seq 1 "$DEDUCTION_RERUNS"); do
    red=0
    while IFS=$'\t' read -r s t; do
      jn=$(basename "$jd")-relance-$i
      poste_lourd timeout "$DEDUCTION_RERUN_MAX" env CIBLE="$TARGET" SUITE_DU_TEMOIN="$s" POSTE_MEM_MAX=32G \
        bash "$PASS" "$WTN" "$jn" "$t" relance > "$JR/$jn.out" 2>&1 < /dev/null
      [ "$(tail -1 "$JR/$jn/resume.log" 2>/dev/null)" = "RELANCE code=0" ] || red=1
    done <<< "$tests"
    if [ $red = 1 ]; then r=$((r + 1)); else v=$((v + 1)); fi
  done
  echo "$r $v $(cut -f2 <<< "$tests" | paste -sd' ' -)"
}

# **The lone lot's reruns** (1 Dec. 2026, 19:45: describe-highlights-budget, alone in its train, returned on an unstable
# browser witness that was green ×3 alone at 18:38). A lone lot red in code on tests that are not its witness: those tests
# are rerun DEDUCTION_RERUNS times on its tree. Red each time: returned, the test named. Green each time or mixed: it
# stays in the queue for a second pass (a mixed test joins unstable.tsv). A second red of the same head is returned
# without reruns (second-pass.tsv), so a lot truly red never turns round. 0: the lot stays; 1: return it (last-red.txt
# says why).
lone_reruns() { # <line>
  local line=$1 id head w jd res nr nv tests s t
  id=$(f_ "$line" 1); head=$(f_ "$line" 3); w=$(f_ "$line" 5)
  jd=$(sed -n 's/.* — journaux : //p' "$SD/last-red.txt" | head -1)
  [ -n "$jd" ] || return 1
  if awk -F'\t' -v i="$id" -v h="$head" '$1 == i && $2 == h {f = 1} END {exit !f}' "$D/second-pass.tsv" 2>/dev/null; then
    awk -F'\t' -v i="$id" '$1 != i' "$D/second-pass.tsv" > "$D/second-pass.tsv.new" && mv "$D/second-pass.tsv.new" "$D/second-pass.tsv"
    printf '%s ; second rouge de la même tête, sans rejeu\n' "$(head -1 "$SD/last-red.txt")" > "$SD/last-red.txt"
    return 1
  fi
  # The lot's own witness red: its own fault, no reruns.
  [ "$w" != - ] && failing_tests "$jd" | cut -f2 | grep -qE "(^|::)$w\$" && return 1
  res=$(deduction_reruns "$(g rev-parse HEAD)" "$jd") || return 1
  read -r nr nv tests <<< "$res"
  if [ "$nv" = 0 ]; then
    printf '%s ; %s rouge à chaque rejeu (%s sur %s)\n' "$(head -1 "$SD/last-red.txt")" "$tests" "$nr" "$DEDUCTION_RERUNS" > "$SD/last-red.txt"
    return 1
  fi
  if [ "$nr" = 0 ]; then
    log "$id" "reste en file" "rouge instable, seul dans son train, vert seul ×$nv : $tests — une seconde passe"
  else
    log "$id" "reste en file" "instable ($nr/$nv), seul dans son train : $tests — une seconde passe"
    failing_tests "$jd" | while IFS=$'\t' read -r s t; do
      printf '%s\t%s\t%s\t%s\t%s\n' "$(date +%Y-%m-%dT%H:%M:%S)" "$s" "$t" "$id" "$nr/$nv" >> "$D/unstable.tsv"
    done
  fi
  printf '%s\t%s\n' "$id" "$head" >> "$D/second-pass.tsv"
  return 0
}

# The pusher's summary: the queue, the step in progress, the unstable tests seen by the deduction's reruns.
summary() {
  echo "file : $(queue_lines | grep -c .) lot(s)$(queue_lines | cut -f1 | head -5 | paste -sd' ' - | sed 's/^/ — /')"
  local p; p=$(cat "$D/step.pid" 2>/dev/null)
  [ -n "$p" ] && kill -0 "$p" 2> /dev/null && echo "pas en cours : pid $p" || echo "pas en cours : aucun"
  if [ -s "$D/unstable.tsv" ]; then
    echo "tests instables (rouges dans un train, mêlés aux rejeux ; à ouvrir en ticket) :"
    awk -F'\t' '{n[$2 "\t" $3]++; last[$2 "\t" $3] = $1 " " $4 " " $5} END {for (k in n) {split(k, a, "\t"); printf "  %s (%s) : %d fois, dernier %s\n", a[2], a[1], n[k], last[k]}}' "$D/unstable.tsv" | sort
  else
    echo "tests instables : aucun"
  fi
}

# **One step at a time** (29 Nov. 2026, ticket
# 2026-11-29-un-rejeu-d-environnement-sur-un-arbre-identique-echoue-a-la-preuve-de-compilation: backend-tables taken at
# 21:25:41 and again at 21:27:02, two passes of the same lot in one target). The unit runs with KillMode=process, so a
# restart kills the loop's bash but leaves the step in progress, its pass included, to finish; the new loop then reset
# taken.tsv and took the lot again. The step writes its pid in step.pid (under a short lock, never inherited: a held
# lock would outlive the step in sccache or the pass) and removes it at its end; a step that finds a live pusher.sh
# process there takes nothing, says so once in the log, and the loop waits.
step_once() {
  local f=$D/step.pid p
  p=$( ( flock 9
      p=$(cat "$f" 2>/dev/null)
      if [ -n "$p" ] && [ "$p" != "$1" ] && kill -0 "$p" 2>/dev/null && grep -qa 'pusher.sh' "/proc/$p/cmdline" 2>/dev/null; then
        echo "$p"
      else
        echo "$1" > "$f"
      fi ) 9> "$D/step.lock" )
  if [ -n "$p" ]; then
    [ "$(cat "$D/step-wait" 2>/dev/null)" = "$p" ] || { log pousseur "attend un pas vivant" "pid $p, un pas d'avant un redémarrage, sa passe comprise : aucun lot pris avant sa fin"; echo "$p" > "$D/step-wait"; }
    echo "pas en cours : pid $p"; return 0
  fi
  rm -f -- "$D/step-wait"
  step; local rc=$?
  [ "$(cat "$f" 2>/dev/null)" = "$1" ] && rm -f -- "$f"
  return $rc
}

case "${1:-}" in
  enqueue) shift; enqueue "$@" ;;
  dequeue) dequeue "$2" ;;
  step) step_once "$BASHPID" ;;
  summary) summary ;;
  open-prs) open_prs "$2" "$3" "$4" ;;
  pr-catchup) shift; pr_catchup "$@" ;;
  run) while :; do
         out=$(step_once "$BASHPID"); rc=$?; echo "$out"
         # pusher.sh recopied by the train it just pushed: the new copy takes over.
         [ $rc = 3 ] && exec bash "$CACHE_DIR/pusher.sh" run
         case "$out" in "file vide"|"pas en cours"*|"file en pause"*|"master tenu"*|"lots rust suspendus"*) sleep "${PUSHER_IDLE:-60}" ;; "pause : "*) exit 1 ;; esac
       done ;;
  *) sed -n '2,20p' "$0"; exit 2 ;;
esac
