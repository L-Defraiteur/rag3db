#!/bin/bash
# Witness of pusher.sh (lot 1 of the pusher, docs/optimiseur/18-11-2026/02-le-pousseur.md): a throwaway origin, an
# author clone and the pusher's single worktree; the pass and the push guard are replaced by doubles, the guard's
# --code-apporte is the real one. Each case deposits a lot, runs one step, and reads master, the log and the inbox.
# Usage: bash tools/poste/test_pusher.sh [path of pusher.sh] — exit 0 when every case is green.
set -u
PUSHER=$(realpath "${1:-$(dirname "$0")/pusher.sh}")
HERE=$(dirname "$(realpath "$0")")
[ -f "$PUSHER" ] || { echo "ROUGE  pusher.sh absent : $PUSHER"; exit 1; }
# The witness sets its own PUSHER_*: none comes from whoever runs it (19 Nov.: played by the pusher's unit, it took its
# PUSHER_TRAIN_MAX=1, and every train case went red).
unset $(compgen -e | grep '^PUSHER_')
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
# Git speaks French at luciepc (19 Nov.: « CONFLIT », and a filter on « CONFLICT » named no conflict).
export LANG=fr_FR.UTF-8 LC_ALL=fr_FR.UTF-8
# The submodule case clones a file:// submodule, which git refuses by default.
export GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=protocol.file.allow GIT_CONFIG_VALUE_0=always
red=0
ok() { echo "vert   $1"; }
ko() { echo "ROUGE  $1"; red=1; }

# The origin, seeded with a master that has docs, a poste script and its witness, Rust and engine code.
git init -q --bare -b master "$D/origin.git"
git clone -q "$D/origin.git" "$D/author" 2>/dev/null
cd "$D/author" && git config user.email luciedefraiteur@gmail.com && git config user.name t
mkdir -p docs tools/poste extension/rag3weaver/src src
echo '# notes' > docs/notes.md
printf '# Nouveautés\n\n- le début\n' > docs/nouveautes.md
printf '#!/bin/bash\necho ok\n' > tools/poste/foo.sh
printf '#!/bin/bash\ngrep -q "echo ok" "${1:-$(dirname "$0")/foo.sh}"\n' > tools/poste/test_foo.sh
printf 'tools/poste/foo.sh foo.sh tools/poste/test_foo.sh\ntools/poste/bar.sh bar.sh tools/poste/test_bar.sh\ntools/poste/pin.sh pin.sh tools/poste/test_pin.sh\n' > tools/poste/cache_copies.txt
# pin.sh stands for passe_epinglee.sh: the lib it pins, under the same line the real one has.
printf '#!/bin/bash\nexport RAG3DB_LIB=rag3db-build-%040d-Release\n' 1 > tools/poste/pin.sh
printf '#!/bin/bash\ngrep -q RAG3DB_LIB= "${1:-$(dirname "$0")/pin.sh}"\n' > tools/poste/test_pin.sh
# mv.sh's witness pushes a commit to master while it runs (MOVE_MASTER=docs or code): master moves during a step.
printf '#!/bin/bash\necho mv\n' > tools/poste/mv.sh
cat > tools/poste/test_mv.sh <<'MV'
#!/bin/bash
[ -n "${MOVE_MASTER:-}" ] || exit 0
c=$(mktemp -d); git clone -q "$ORIGIN" "$c/x" 2>/dev/null && cd "$c/x" && git config user.email t@t && git config user.name t
if [ "$MOVE_MASTER" = docs ]; then echo "# moved $(date +%s%N)" > docs/moved-$RANDOM.md; else echo "fn m() {}" > extension/rag3weaver/src/moved$RANDOM.rs; fi
git add -A && git commit -qm "moved by another session" && git push -q origin HEAD:master
MV
# bar.sh's witness goes red against a cache copy when $BREAK_COPY exists: a copy that behaves otherwise at the cache.
printf '#!/bin/bash\necho bar\n' > tools/poste/bar.sh
printf '#!/bin/bash\n[ -n "${1:-}" ] && [ -e "${BREAK_COPY:-/nonexistent}" ] && exit 1\nexit 0\n' > tools/poste/test_bar.sh
cp "$HERE/push_garde.sh" tools/poste/push_garde.sh
cp "$HERE/merge_test_decls.py" tools/poste/merge_test_decls.py
cp "$HERE/lot_judge.py" tools/poste/lot_judge.py
# The deployed script reads policy from Git, including when its cache has no
# sidecar. A source-adjacent fallback used to hide this missing fixture resource.
cp "$HERE/rangement.txt" tools/poste/rangement.txt
cp "$HERE/heavy-paths.txt" tools/poste/heavy-paths.txt
echo 'fn main() {} // Main.dc.html canvas.json icon.png' > extension/rag3weaver/src/lib.rs
mkdir -p extension/rag3weaver/tests && printf '#[test] fn t() {}\n#[test] fn some_witness() {}\n#[test] fn lw_witness() {}\n' > extension/rag3weaver/tests/e2e_code.rs && cp extension/rag3weaver/tests/e2e_code.rs extension/rag3weaver/tests/e2e_code_sync.rs
echo '#[test] fn usages_does_not_show_the_declaration() {}' >> extension/rag3weaver/tests/e2e_code_sync.rs
# The witnesses the lots below declare, as test functions of the tree (1 Dec. 2026: a witness that is not a test of the
# lot's head is refused at the deposit): a lib test, a browser test, a test of the terminal's crate.
printf '#[test] fn some_lib_test() {}\n\n#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : une étape de passe")]\n#[test]\nfn la_page_du_chat_nomme() {}\n' > extension/rag3weaver/src/temoins_du_banc.rs
mkdir -p extension/rag3weaver/tty/src && echo '#[test] fn the_view_says_it() {}' > extension/rag3weaver/tty/src/lib.rs
echo 'int main() {}' > src/engine.cpp
git add -A && git commit -qm base && git push -q origin HEAD:master
BASE0=$(git rev-parse HEAD)
# A lot: lot <branch> <file> <content> — a branch from origin/master (or from $FROM) with one commit, pushed; echoes its head.
lot() {
  git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B "$1" "${FROM:-origin/master}"
  mkdir -p "$D/author/$(dirname "$2")" && printf '%s\n' "$3" > "$D/author/$2"
  git -C "$D/author" add -A && git -C "$D/author" commit -qm "$1" && git -C "$D/author" push -q origin "HEAD:$1"
  git -C "$D/author" rev-parse HEAD
}

# The pusher's single worktree, its folder, and the doubles.
mkdir -p "$D/ws" "$D/journals" "$D/pusher"
git clone -q "$D/origin.git" "$D/ws/wt" 2>/dev/null && git -C "$D/ws/wt" config user.email luciedefraiteur@gmail.com && git -C "$D/ws/wt" config user.name t
git -C "$D/ws/wt" worktree add -q --detach "$D/ws/wt2" 2>/dev/null; git -C "$D/ws/wt" worktree add -q --detach "$D/ws/wt-docs" 2>/dev/null; mkdir -p "$D/outcomes.d"
# The pass double: one outcome per call, read from $D/outcomes (VERT, ROUGE <step> or 124).
cat > "$D/pass.sh" <<'P'
#!/bin/bash
echo "$*" >> "$PASS_CALLS"
# What the pusher told the pass about the train's weight (5 Dec. 2026): an applicative pass, and the IDE's steps.
echo "$2 APPLICATIVE=${APPLICATIVE_PASS:-} IDE=${PASS_IDE:-}" >> "${PASS_WEIGHT:-/dev/null}"
# A hook run once during the pass (21 Nov.: a lot dequeued while its pass runs).
[ -f "${PASS_HOOK:-/nonexistent}" ] && { bash "$PASS_HOOK"; rm -f "$PASS_HOOK"; }
echo "${SUITES_EN_PLUS:-}" >> "$PASS_ENV"
# The codeparsers it plays with, when the worktree has the submodule (19 Nov.: the pass played the old pointer).
[ -e "$PUSHER_WORKSPACES/$1/extension/rag3weaver/codeparsers/.git" ] && echo "$2 $(git -C "$PUSHER_WORKSPACES/$1/extension/rag3weaver/codeparsers" rev-parse HEAD)" >> "$PASS_SUB"
J=$PUSHER_JOURNALS_ROOT/$2; mkdir -p "$J"
echo "commit $(git -C "$PUSHER_WORKSPACES/$1" rev-parse HEAD) ; lib 0000000001" > "$J/resume.log"
# A rerun of a failing test (mode « relance », the test in $3): one outcome per call from $RERUN_OUTCOMES (VERT or ROUGE).
if [ "${4:-}" = relance ]; then
  r=$(head -1 "$RERUN_OUTCOMES"); sed -i 1d "$RERUN_OUTCOMES"; echo "$3 ${SUITE_DU_TEMOIN:-} $r" >> "$RERUN_CALLS"
  [ "$r" = VERT ] && { echo "RELANCE code=0" >> "$J/resume.log"; exit 0; }
  echo "RELANCE code=101" >> "$J/resume.log"; exit 101
fi
echo "RAG3DB_LIB=rag3db-build-$(printf '%040d' 1)-Release" > "$J/lib.log"
# An outcome named for a lot (outcomes.d/<id>) wins over the queue of outcomes: two passes at once have no order.
o=""
for f in "$OUTCOMES_DIR"/*; do
  [ -f "$f" ] || continue
  case "$2" in *-"${f##*/}"|*-"${f##*/}"+*|*-"${f##*/}"-2) o=$(cat "$f"); rm -f "$f"; break ;; esac
done
if [ -z "$o" ]; then o=$(head -1 "$OUTCOMES"); sed -i 1d "$OUTCOMES"; fi
echo "$1 $2 start $(date +%s%N)" >> "$PASS_TIMES"; sleep 1; echo "$1 $2 end $(date +%s%N)" >> "$PASS_TIMES"
case "$o" in
  VERT) echo VERT >> "$J/resume.log" ;;
  124) echo "ROUGE e2e_code (124)" >> "$J/resume.log"; exit 124 ;;
  # The confiner's verdict of « descendants laissés »: COURSE, nothing left at the cleaning (restes: []); FUITE, a pid left.
  COURSE|FUITE) v=$J/validation-x; mkdir -p "$v"; [ "$o" = COURSE ] && r='[]' || r='[4242]'
    printf '{"verdict": "ROUGE", "code": 0, "erreur": "descendants laissés après la commande", "restes": %s}\n' "$r" > "$v/verdict.json"
    echo "validation : ROUGE (descendants laissés après la commande) ; preuves : $v" >> "$J/temoins.log"
    echo "TEMOINS code=1" >> "$J/resume.log"; exit 1 ;;
  # NAV:<test>: the browser witnesses red on that test, as the real pass writes it.
  NAV:*) printf 'test %s ... FAILED\n' "${o#NAV:}" > "$J/navigateur.log"; printf '== témoins navigateur\nthread %s (4242) panicked at src/daemon_host/navigateur.rs:441:17:\ntest result: FAILED. 9 passed; 1 failed\nROUGE témoins navigateur (code=1)\n' "'${o#NAV:}'" >> "$J/resume.log"; exit 1 ;;
  # NAVC:<test>: the same red, after an e2e step where a test that catches its own panic passed (its « panicked » line
  # is in the summary, its « ... ok » in the step's log).
  NAVC:*) printf '== e2e_lectures\nthread %s (4243) panicked at tests/e2e/../common/mod.rs:48:13:\ntest result: ok. 30 passed; 0 failed\n' "'e2e_lectures::a_witness_that_catches_its_panic'" >> "$J/resume.log"
    printf 'test e2e_lectures::a_witness_that_catches_its_panic ... ok\n' > "$J/e2e_lectures.log"
    printf 'test %s ... FAILED\n' "${o#NAVC:}" > "$J/navigateur.log"
    printf '== témoins navigateur\nthread %s (4242) panicked at src/daemon_host/navigateur.rs:441:17:\ntest result: FAILED. 9 passed; 1 failed\nROUGE témoins navigateur (code=1)\n' "'${o#NAVC:}'" >> "$J/resume.log"; exit 1 ;;
  *) echo "$o" >> "$J/resume.log"; exit 1 ;;
esac
P
echo "# RAG3DB_LIB=rag3db-build-$BASE0-Release" >> "$D/pass.sh"
# The guard double: the real --code-apporte; otherwise the push of the worktree, as the guard ends.
cat > "$D/guard.sh" <<'G'
#!/bin/bash
if [ "$1" = --code-apporte ]; then exec bash "$REAL_GUARD" "$@"; fi
echo "$*" >> "$GUARD_CALLS"
cd "$PUSHER_WORKSPACES/$1" || exit 1
tail -1 "$PUSHER_JOURNALS_ROOT/$2/resume.log" | grep -qx VERT || { echo "ARRÊT : la passe n'est pas VERTE"; exit 1; }
[ -z "$(git status --porcelain)" ] || { echo "ARRÊT : arbre sale"; exit 1; }
[ -f "${GUARD_HOOK:-/nonexistent}" ] && { bash "$GUARD_HOOK"; rm -f "$GUARD_HOOK"; }
# As the real guard: PRE_PUSH at 75 is the pusher withdrawing the push.
if [ -n "${PRE_PUSH:-}" ]; then ${PRE_PUSH} "$(git rev-parse HEAD)"; pr=$?
  [ $pr = 75 ] && { echo "ARRÊT : le pousseur retire le push (un lot du train a quitté la file)"; exit 1; }
  [ $pr = 0 ] || echo "PR absente : le crochet PRE_PUSH a rendu $pr"; fi
[ -e "${GUARD_REFUSE:-/nonexistent}" ] && { echo "ARRÊT : push refusé"; exit 1; }
# As the real guard: master moved with no code since the tested base (a docs lot pushed meanwhile, 23 Nov.): rebased
# and pushed, without a second pass ; with code, stopped.
git fetch -q origin master
if ! git merge-base --is-ancestor FETCH_HEAD HEAD; then
  b=$(cat "$PUSHER_JOURNALS_ROOT/$2/base" 2>/dev/null || git merge-base HEAD FETCH_HEAD)
  [ -z "$(bash "$REAL_GUARD" --code-apporte "$b" "$(git rev-parse FETCH_HEAD)")" ] || { echo "ARRÊT : master a apporté du code depuis la base testée"; exit 1; }
  git rebase -q FETCH_HEAD > /dev/null 2>&1 || { git rebase --abort 2>/dev/null; echo "ARRÊT : le rebase bute"; exit 1; }
fi
git push -q origin HEAD:master || { echo "ARRÊT : push refusé"; exit 1; }
echo POUSSE
G
mkdir -p "$D/cache" && cp "$D/author/tools/poste/foo.sh" "$D/author/tools/poste/bar.sh" "$D/cache/"
export BREAK_COPY=$D/break-copy
cat > "$D/poste.sh" <<'Q'
#!/bin/bash
# The poste double: `lourd <cmd>` refuses a validation unless POSTE_MEM_MAX=32G is in poste's own environment (the
# real one refuses before its queue, 19 Nov.); FAKE_POSTE_DOWN refuses everything. `push <session> -- <cmd>` runs it.
[ -n "${FAKE_POSTE_DOWN:-}" ] && { echo "poste: refusé (doublure)"; exit 2; }
case "$1" in
  lourd|cpu) shift; [ "${1:-}" = -- ] && shift; [ "${POSTE_MEM_MAX:-}" = 32G ] || { echo "poste: refusé avant la file : une validation sous un plafond de 40G"; exit 2; }
         echo "${POSTE_VOIE:-}" >> "$POSTE_VOIES"; echo "$1" >> "${POSTE_CMDS:-/dev/null}"; exec "$@" ;;
  # The relayed push lock down (POSTE_RELAY_DOWN exists): the real poste says it and returns 3, nothing run.
  push) [ "${2:-}" = --qui ] && { [ -e "${POSTE_RELAY_DOWN:-/nonexistent}" ] && { echo "poste push : le verrou de l'hôte relais ne répond pas (ssh)"; exit 3; }; exit 0; }
        [ -e "${POSTE_RELAY_DOWN:-/nonexistent}" ] && { echo "poste push : le verrou de l'hôte relais n'a pas pu être pris (ssh muet ou refusé) — rien n'est exécuté, jamais de push sans verrou"; exit 3; }
        shift 3; exec "$@" ;;
esac
exit 2
Q
chmod +x "$D/poste.sh"
export ORIGIN=$D/origin.git PUSHER_PIN_SCRIPT=pin.sh PUSHER_FETCH_LOCK=$D/fetch.lock PUSHER_CACHE=$D/cache PUSHER_PEERS= PUSHER_DIR=$D/pusher PUSHER_WORKSPACES=$D/ws PUSHER_WT_NAME=wt PUSHER_WT_DOCS_NAME=wt-docs PUSHER_JOURNALS_ROOT=$D/journals \
  PUSHER_PASS=$D/pass.sh PUSHER_GUARD=$D/guard.sh PUSHER_POSTE=$D/poste.sh PUSHER_MASTER_HELD=$D/master-tenu \
  REAL_GUARD=$HERE/push_garde.sh OUTCOMES=$D/outcomes PASS_CALLS=$D/pass_calls GUARD_CALLS=$D/guard_calls PASS_ENV=$D/pass_env OUTCOMES_DIR=$D/outcomes.d RERUN_OUTCOMES=$D/rerun_outcomes RERUN_CALLS=$D/rerun_calls PASS_TIMES=$D/pass_times POSTE_VOIES=$D/poste_voies PASS_SUB=$D/pass_sub PASS_WEIGHT=$D/pass_weight PASS_HOOK=$D/pass-hook GUARD_HOOK=$D/guard-hook
: > "$D/outcomes"; : > "$D/pass_calls"; : > "$D/guard_calls"
: > "$D/rerun_outcomes"; : > "$D/rerun_calls"
# The gh double (one pull request per lot, 19 Nov.): notes each call, and each --body apart; $GH_DOWN existing makes
# every call fail. A pull request it creates is numbered from 41.
cat > "$D/gh.sh" <<'H'
#!/bin/bash
printf '%s\n' "$*" >> "$GH_CALLS"
prev=""; for a in "$@"; do [ "$prev" = --body ] && printf '%s\n----\n' "$a" >> "$GH_BODIES"; prev=$a; done
[ -e "${GH_DOWN:-/nonexistent}" ] && { echo "gh: down (doublure)" >&2; exit 1; }
case "$1 $2" in
  "auth token") echo tok-L ;;
  "api user") [ "${GH_TOKEN:-}" = tok-L ] && echo L-Defraiteur || echo someone-else ;;
  "pr create") echo "https://github.com/L-Defraiteur/rag3db/pull/$(( 40 + $(grep -c '^pr create' "$GH_CALLS") ))" ;;
  "pr comment"|"pr close") ;;
  *) exit 2 ;;
esac
H
chmod +x "$D/gh.sh"
# The check_features attestation of a Rust lot (case 42) is required by default; the other cases deposit without it.
export PUSHER_EXIGER_ATTESTATION=0
# The French identifiers (case 45) are read by the crate's own function, not from the throwaway origin's master.
export PUSHER_FRENCH_ROOT=$(realpath "$HERE/../../extension/rag3weaver")
export PUSHER_GH=$D/gh.sh GH_CALLS=$D/gh_calls GH_BODIES=$D/gh_bodies GH_DOWN=$D/gh-down GUARD_REFUSE=$D/guard-refuse
: > "$D/gh_calls"; : > "$D/gh_bodies"
P() { bash "$PUSHER" "$@"; }
master() { git -C "$D/author" fetch -q origin && git -C "$D/author" rev-parse origin/master; }
on_master() { git -C "$D/author" fetch -q origin && git -C "$D/author" log --format=%s origin/master | grep -qx "$1"; }
calls() { grep -c . "$1"; }

# Design artifacts under the root docs/ can share filenames with runtime inputs.
assets=$(cd "$D/author" && git checkout -qb docs-assets origin/master &&
  mkdir -p docs/design && echo '<main/>' > docs/design/Main.dc.html &&
  echo '{}' > docs/design/canvas.json && printf '\211PNG\r\n\032\n' > docs/design/icon.png &&
  git add docs/design && git commit -qm docs-assets && git push -q origin HEAD && git rev-parse HEAD) || exit 1
code=$(cd "$D/author" && bash "$REAL_GUARD" --code-apporte "$BASE0" "$assets") || exit 1
[ -z "$code" ] || { ko "la garde compte une maquette comme du code : $code"; exit 1; }
# Moving product code into docs/ also removes it from the product.
moved=$(cd "$D/author" && git checkout -qb moved-to-docs "$BASE0" &&
  git mv extension/rag3weaver/src/lib.rs docs/example.md && git commit -qm moved-to-docs &&
  git push -q origin HEAD && git rev-parse HEAD) || exit 1
if ! P enqueue docs-assets docs-assets "$assets" docs - - - - author-a; then
  ko "les maquettes HTML, JSON et image sous docs/ doivent entrer dans la voie docs"
  exit 1
fi
P dequeue docs-assets >/dev/null || exit 1
ok "maquettes sous docs/ acceptées en lot docs"
# **docs/** at any depth** (5 Dec. 2026, Lucie: « ne pas embêter sur docs/**/* »): a lot that only touches paths under a
# docs/ folder, wherever it is (extension/rag3weaver/docs/ holds sessions' docs too), is a docs lot whatever its files;
# a folder whose name only ends in docs is not one.
deep=$(cd "$D/author" && git checkout -qb docs-deep origin/master &&
  mkdir -p extension/rag3weaver/docs/sessions && echo '{"a": 1}' > extension/rag3weaver/docs/sessions/table.json &&
  printf '\211PNG\r\n\032\n' > extension/rag3weaver/docs/sessions/shot.png &&
  git add extension/rag3weaver/docs && git commit -qm docs-deep && git push -q origin HEAD && git rev-parse HEAD) || exit 1
code=$(cd "$D/author" && bash "$REAL_GUARD" --code-apporte "$BASE0" "$deep") || exit 1
if [ -z "$code" ] && out=$(P enqueue docs-deep docs-deep "$deep" docs - - - - author-a 2>&1); then
  ok "des fichiers de tout format sous extension/rag3weaver/docs/ forment un lot docs"
  P dequeue docs-deep >/dev/null
else
  ko "un lot sous extension/rag3weaver/docs/ n'est pas docs : garde « $code », dépôt « $(echo "$out" | tail -1) »"
fi
notdocs=$(cd "$D/author" && git checkout -qb mydocs origin/master && mkdir -p tools/mydocs && echo x > tools/mydocs/a.json &&
  git add tools/mydocs && git commit -qm mydocs && git push -q origin HEAD && git rev-parse HEAD) || exit 1
P enqueue mydocs mydocs "$notdocs" docs - - - - author-a >/dev/null 2>&1 && { ko "tools/mydocs/ est entré dans la voie docs"; P dequeue mydocs >/dev/null; } \
  || ok "un dossier mydocs/ n'est pas un dossier docs/"
if P enqueue moved-to-docs moved-to-docs "$moved" docs - - - - author-a >/dev/null 2>&1; then
  ko "le retrait de code renommé vers docs/ est entré dans la voie docs"
  exit 1
fi

# Both sides of a rename matter, including a Markdown destination outside docs/.
outside=$(cd "$D/author" && git checkout -qb moved-out-of-docs "$assets" &&
  mkdir -p extension/rag3weaver/src &&
  git mv docs/design/canvas.json extension/rag3weaver/src/canvas.json &&
  git commit -qm moved-out-of-docs && git push -q origin HEAD && git rev-parse HEAD) || exit 1
mixed=$(cd "$D/author" && git checkout -qb docs-and-code "$BASE0" &&
  echo '<main/>' > docs/mixed.html && echo 'pub fn mixed() {}' >> extension/rag3weaver/src/lib.rs &&
  git add . && git commit -qm docs-and-code && git push -q origin HEAD && git rev-parse HEAD) || exit 1
for pair in "moved-out-of-docs:$outside" "docs-and-code:$mixed"; do
  branch=${pair%%:*}; sha=${pair#*:}
  if P enqueue "$branch" "$branch" "$sha" docs - - - - author-a >/dev/null 2>&1; then
    ko "$branch est entré dans la voie docs"; exit 1
  fi
  code=$(cd "$D/author" && bash "$REAL_GUARD" --code-apporte "$BASE0" "$sha") || exit 1
  [ -n "$code" ] || { ko "la garde oublie le code de $branch"; exit 1; }
  ok "$branch reste hors de la voie docs et la garde voit son code"
done

# 1. Deposits refused.
h=$(lot docs-1 docs/notes.md '# notes, more')
P enqueue docs-1 docs-1 "$h" docs - - - - author-a > /dev/null && ok "dépôt d'un lot de docs accepté" || ko "dépôt d'un lot de docs refusé"
P enqueue docs-1 docs-1 "$h" docs - - - - author-a > /dev/null 2>&1 && ko "id en double accepté" || ok "id en double refusé"
P enqueue docs-x docs-1 0123456789 docs - - - - author-a > /dev/null 2>&1 && ko "tête autre que celle d'origin acceptée" || ok "tête autre que celle d'origin refusée"
P enqueue docs-y docs-1 "$h" rust some_witness e2e_code - - author-a > /dev/null 2>&1 && ko "kind faux (rust pour des docs) accepté" || ok "kind faux refusé"
hc=$(lot cpp-1 src/engine.cpp 'int main() { return 1; }')
P enqueue cpp-1 cpp-1 "$hc" cpp - - - - author-a > /dev/null 2>&1 && ko "lot C++ accepté" || ok "lot C++ refusé (hors du pousseur)"
P enqueue docs-z docs-1 "$h" docs - - - absent author-a > /dev/null 2>&1 && ko "parent absent de la file accepté" || ok "parent absent de la file refusé"
hw=$(lot rust-w extension/rag3weaver/src/w.rs 'fn w() {}')
out=$(P enqueue rust-w rust-w "$hw" rust some_witness e2e - - author-c 2>&1) && ko "suite du témoin « e2e » acceptée" || { echo "$out" | grep -q 'e2e' && ok "suite du témoin ni lib ni e2e existante : refusée, nommée" || ko "suite du témoin refusée sans la nommer ($out)"; }

hr=$(lot rust-0 extension/rag3weaver/src/lib.rs 'fn main() { let _ = 0; }')
P enqueue rust-0 rust-0 "$hr" rust - e2e - - author-c > /dev/null 2>&1 && ko "lot rust sans témoin accepté" || ok "lot rust sans témoin refusé"

# 2. Paused, then master held: nothing taken.
echo "essai" > "$D/pusher/paused"; m0=$(master)
P step > /dev/null 2>&1; [ "$(master)" = "$m0" ] && ok "file en pause : rien de poussé" || ko "file en pause : master a bougé"
rm "$D/pusher/paused"; echo "fenêtre" > "$D/master-tenu"
P step > /dev/null 2>&1; [ "$(master)" = "$m0" ] && ok "master tenu : rien de poussé" || ko "master tenu : master a bougé"
rm "$D/master-tenu"

# 3. A docs lot: pushed without a pass.
P step > /dev/null 2>&1
on_master docs-1 && [ "$(calls "$D/pass_calls")" = 0 ] && ok "docs poussés sans passe" || ko "docs : pas poussés, ou une passe jouée"
grep -q "^poussé	docs-1	" "$D/pusher/inbox/author-a.txt" 2>/dev/null && ok "boîte de l'auteur : poussé" || ko "boîte de l'auteur sans « poussé docs-1 »"
[ -z "$(grep -v '^#' "$D/pusher/queue.tsv")" ] && ok "file vide après le push" || ko "le lot est resté dans la file"
# The docs lot's pull request (19 Nov.): opened before the push, from pusher/<stamp>-docs-1-final to master, its title
# « <id> : <subject> », a body with no attribution; GitHub marks it merged by the fast-forward; « poussé » says its number.
pr=$(grep -m1 '^pr create' "$D/gh_calls")
fin=$(git -C "$D/author" ls-remote origin 'refs/heads/pusher/*-docs-1-final' | cut -f1)
[[ "$pr" == *"--base master"* ]] && [[ "$pr" == *"--head pusher/"*"-docs-1-final"* ]] && [[ "$pr" == *"--title docs-1 : docs-1"* ]] \
  && [ -n "$fin" ] && [ "$fin" = "$(master)" ] && ok "PR du lot de docs : pusher/…-docs-1-final à sa pointe, vers master, titre « id : sujet »" \
  || ko "PR du lot de docs absente ou fausse (« $pr », branche $fin)"
! grep -qiE 'claude|co-authored|generated' "$D/gh_bodies" && grep -q 'Lib : ' "$D/gh_bodies" && ok "corps de PR : lib, témoin, sans ligne d'attribution" || ko "corps de PR : attribution, ou lib absente"
grep -q "	docs-1	PR 41 ouverte	" "$D/pusher/log.tsv" && grep -q "^poussé	docs-1	.*	PR 41$" "$D/pusher/inbox/author-a.txt" \
  && grep -q '^pr comment 41 ' "$D/gh_calls" && ok "« PR 41 ouverte » au journal, son numéro dans « poussé », les trois contrôles en commentaire" || ko "PR 41 : journal, boîte ou commentaire manquant"

# 4. A scripts lot, witness green; then one whose witness is red.
h=$(lot scripts-1 tools/poste/foo.sh '#!/bin/bash
echo ok; echo more')
P enqueue scripts-1 scripts-1 "$h" scripts - - - - author-b > /dev/null && P step > /dev/null 2>&1
on_master scripts-1 && ok "scripts : témoin vert, poussé" || ko "scripts au témoin vert : pas poussé"
grep -q 'echo more' "$D/cache/foo.sh" && [ -f "$D/cache/foo.sh.avant-scripts-1" ] && grep -q "	scripts-1	recopié	foo.sh .*témoin vert" "$D/pusher/log.tsv" \
  && ok "recopie au cache : copie neuve, ancienne gardée, témoin joué contre la copie" || ko "recopie au cache : absente ou incomplète"
h=$(lot bar-1 tools/poste/bar.sh '#!/bin/bash
echo bar, new')
touch "$D/break-copy"
P enqueue bar-1 bar-1 "$h" scripts - - - - author-b > /dev/null && P step > /dev/null 2>&1
on_master bar-1 && ! grep -q 'bar, new' "$D/cache/bar.sh" && grep -q 'recopie de bar.sh' "$D/pusher/paused" 2>/dev/null \
  && ok "témoin rouge contre la copie : ancienne copie remise, file en pause" || ko "témoin rouge contre la copie : copie neuve gardée, ou file pas en pause"
rm -f "$D/break-copy" "$D/pusher/paused"
h=$(lot scripts-2 tools/poste/foo.sh '#!/bin/bash
echo broken')
P enqueue scripts-2 scripts-2 "$h" scripts - - - - author-b > /dev/null && P step > /dev/null 2>&1
! on_master scripts-2 && grep -q "^rouge	scripts-2	code	" "$D/pusher/inbox/author-b.txt" && ok "scripts : témoin rouge, rendu à l'auteur" || ko "scripts au témoin rouge : poussé, ou pas rendu"
[ -z "$(grep -v '^#' "$D/pusher/queue.tsv")" ] && ok "rouge sorti de la file" || ko "rouge resté dans la file"

# 5. A Rust lot: one pass, then the guard.
h=$(lot rust-1 extension/rag3weaver/src/lib.rs 'fn main() { println!(); }')
echo VERT >> "$D/outcomes"
P enqueue rust-1 rust-1 "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
on_master rust-1 && [ "$(calls "$D/pass_calls")" = 1 ] && [ "$(calls "$D/guard_calls")" = 1 ] && ok "rust : une passe, la garde, poussé" || ko "rust : pas poussé, ou passe ou garde manquante"
grep -q "	rust-1	.*peak=" "$D/pusher/log.tsv" && ok "pic mémoire du rejeu au journal" || ko "pas de pic mémoire au journal"
grep -qx pousseur "$D/poste_voies" 2>/dev/null && ! grep -vqx pousseur "$D/poste_voies" && ok "la passe du pousseur prend la voie du pousseur (POSTE_VOIE)" || ko "la passe du pousseur ne demande pas sa voie ($(sort -u "$D/poste_voies" 2>/dev/null | tr '\n' ' '))"

# 6. A Rust lot red on code: returned, no guard.
h=$(lot rust-2 extension/rag3weaver/src/lib.rs 'fn main() { panic!(); }')
echo "ROUGE e2e_code" >> "$D/outcomes"
P enqueue rust-2 rust-2 "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
! on_master rust-2 && [ "$(calls "$D/guard_calls")" = 1 ] && grep -q "^rouge	rust-2	code	" "$D/pusher/inbox/author-c.txt" && ok "rust rouge de code : rendu, sans garde" || ko "rust rouge de code : mal traité"

# 7. Environment red: replayed once, then green; twice: returned as environment.
h=$(lot rust-3 extension/rag3weaver/src/lib.rs 'fn main() { let _ = 3; }')
printf '124\nVERT\n' >> "$D/outcomes"
P enqueue rust-3 rust-3 "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
on_master rust-3 && [ "$(calls "$D/pass_calls")" = 4 ] && ok "rouge d'environnement rejoué une fois, puis poussé" || ko "rouge d'environnement : pas rejoué, ou pas poussé"
h=$(lot rust-4 extension/rag3weaver/src/lib.rs 'fn main() { let _ = 4; }')
printf '124\n124\n' >> "$D/outcomes"
P enqueue rust-4 rust-4 "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
! on_master rust-4 && grep -q "^rouge	rust-4	environnement	" "$D/pusher/inbox/author-c.txt" && ok "deux rouges d'environnement : rendu comme environnement" || ko "deux rouges d'environnement : mal traités"

# 8. A conflict at the repose: returned, master unchanged.
h=$(FROM=$BASE0 lot docs-2 docs/notes.md '# notes, the other way')
P enqueue docs-2 docs-2 "$h" docs - - - - author-a > /dev/null; m0=$(master)
P step > /dev/null 2>&1
[ "$(master)" = "$m0" ] && grep -q "^rouge	docs-2	conflit	.*docs/notes.md" "$D/pusher/inbox/author-a.txt" && ok "conflit à la repose : rendu à l'auteur, nommé" || ko "conflit à la repose : mal traité, ou sans son nom"
grep -q "^docs-2	" "$D/pusher/returned.tsv" 2>/dev/null && ok "la ligne rendue est gardée (returned.tsv)" || ko "la ligne rendue est perdue"

# 9. A branch moved after its deposit: returned.
h=$(lot docs-3 docs/other.md '# other')
P enqueue docs-3 docs-3 "$h" docs - - - - author-a > /dev/null
FROM=docs-3 lot docs-3 docs/other.md '# other, moved' > /dev/null
P step > /dev/null 2>&1
! on_master docs-3 && grep -q "^rouge	docs-3	tête bougée	" "$D/pusher/inbox/author-a.txt" && ok "branche bougée après le dépôt : rendue" || ko "branche bougée après le dépôt : poussée ou pas rendue"

# 10. The repose is under a new name, pushed to origin; the log has one line per event.
git -C "$D/author" ls-remote -q origin 'refs/heads/pusher/*' | grep -q . && ok "repose poussée sous un nom neuf (pusher/…)" || ko "aucune branche pusher/… sur origin"
grep -q "^.*	docs-1	pris" "$D/pusher/log.tsv" && grep -q "	docs-1	poussé	" "$D/pusher/log.tsv" && ok "journal : pris puis poussé" || ko "journal incomplet"

# Lot 2, the train. 11. Three docs lots deposited before one step: one step pushes all three, no pass.
c0=$(calls "$D/pass_calls")
h1=$(lot tr-a docs/a.md '# a'); h2=$(lot tr-b docs/b.md '# b'); h3=$(lot tr-c docs/c.md '# c')
for x in "tr-a $h1" "tr-b $h2" "tr-c $h3"; do set -- $x; P enqueue "$1" "$1" "$2" docs - - - - author-a > /dev/null; done
P step > /dev/null 2>&1
on_master tr-a && on_master tr-b && on_master tr-c && [ "$(calls "$D/pass_calls")" = "$c0" ] && ok "train de trois lots de docs poussé en un pas" || ko "train de docs : pas tout poussé en un pas"

# 12. A Rust train of four, the third red: the train is red, its first half green and pushed; then C,D red, C alone
# red and returned; then D pushed. Five passes in all, A, B and D on master, C returned.
c0=$(calls "$D/pass_calls")
ha=$(lot bi-a extension/rag3weaver/src/a.rs 'fn a() {}'); hb=$(lot bi-b extension/rag3weaver/src/b.rs 'fn b() {}')
hc=$(lot bi-c extension/rag3weaver/src/c.rs 'fn c() {}'); hd=$(lot bi-d extension/rag3weaver/src/d.rs 'fn d() {}')
for x in "bi-a $ha" "bi-b $hb" "bi-c $hc" "bi-d $hd"; do set -- $x; P enqueue "$1" "$1" "$2" rust some_witness e2e_code - - author-c > /dev/null; done
printf 'ROUGE e2e_code
VERT
ROUGE e2e_code
ROUGE e2e_code
VERT
' >> "$D/outcomes"
P step > /dev/null 2>&1; P step > /dev/null 2>&1; P step > /dev/null 2>&1
on_master bi-a && on_master bi-b && on_master bi-d && ! on_master bi-c && [ "$(( $(calls "$D/pass_calls") - c0 ))" = 5 ] \
  && grep -q "^rouge	bi-c	code	" "$D/pusher/inbox/author-c.txt" && ok "bissection : A, B, D poussés, C rendu, cinq passes" || ko "bissection : mauvais lots poussés ou mauvais nombre de passes ($(( $(calls "$D/pass_calls") - c0 )))"

# 13. A conflict in the middle of a train: the middle lot returned, the two others pushed in the same step.
m0=$(master)
h1=$(lot cf-a docs/notes.md '# notes, by a'); h2=$(FROM=$m0 lot cf-b docs/notes.md '# notes, a third way'); h3=$(lot cf-c docs/cf-c.md '# c')
for x in "cf-a $h1" "cf-b $h2" "cf-c $h3"; do set -- $x; P enqueue "$1" "$1" "$2" docs - - - - author-a > /dev/null; done
P step > /dev/null 2>&1
on_master cf-a && on_master cf-c && ! on_master cf-b && grep -q "^rouge	cf-b	conflit	" "$D/pusher/inbox/author-a.txt" && ok "conflit au milieu du train : rendu, les deux autres poussés" || ko "conflit au milieu du train : mal traité"

# 14. The child of a red lot is returned with it.
hp=$(lot pa-1 extension/rag3weaver/src/p.rs 'fn p() {}')
hk=$(FROM=pa-1 lot pa-2 extension/rag3weaver/src/k.rs 'fn k() {}')
P enqueue pa-1 pa-1 "$hp" rust some_witness e2e_code - - author-c > /dev/null; P enqueue pa-2 pa-2 "$hk" rust some_witness e2e_code - pa-1 author-c > /dev/null
printf 'ROUGE e2e_code\nROUGE e2e_code\n' >> "$D/outcomes"
P step > /dev/null 2>&1
grep -q "^rouge	pa-1	code	" "$D/pusher/inbox/author-c.txt" && grep -q "^rouge	pa-2	parent rouge	" "$D/pusher/inbox/author-c.txt" && [ -z "$(grep -v '^#' "$D/pusher/queue.tsv")" ] \
  && ok "l'enfant d'un lot rouge est rendu avec lui" || ko "l'enfant d'un lot rouge : pas rendu, ou resté dans la file"

# Lot 3. 15. C++ lands on master after the pinned lib: a Rust lot waits in the queue without a pass, a docs lot
# deposited behind it passes; after the bascule (the pass names a lib on the new master), the Rust lot passes.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B cpp-lands origin/master
echo 'int main() { return 2; }' > "$D/author/src/engine.cpp"
git -C "$D/author" commit -qam cpp-lands && git -C "$D/author" push -q origin HEAD:master
hr=$(lot late-r extension/rag3weaver/src/late.rs 'fn late() {}'); hd=$(lot late-d docs/late.md '# late')
P enqueue late-r late-r "$hr" rust some_witness e2e_code - - author-c > /dev/null; P enqueue late-d late-d "$hd" docs - - - - author-a > /dev/null
c0=$(calls "$D/pass_calls")
P step > /dev/null 2>&1
on_master late-d && ! on_master late-r && [ "$(calls "$D/pass_calls")" = "$c0" ] && grep -q "^late-r	" "$D/pusher/queue.tsv" && [ -s "$D/pusher/lib-late" ] \
  && ok "lib en retard : lot rust suspendu dans la file, docs poussés, c7 prévenu (lib-late)" || ko "lib en retard : lot rust joué ou sorti, ou docs bloqués"
sed -i "s/rag3db-build-$BASE0-/rag3db-build-$(master)-/" "$D/pass.sh"
echo VERT >> "$D/outcomes"
P step > /dev/null 2>&1
on_master late-r && [ ! -e "$D/pusher/lib-late" ] && ok "après la bascule : le lot rust passe, lib-late retiré" || ko "après la bascule : lot rust pas poussé, ou lib-late resté"

# 16. Two lots each adding their line at the head of docs/nouveautes.md, from the same base: one train, both pushed,
# both lines on master (union, as a session resolves it by hand).
m0=$(master)
h1=$(FROM=$m0 lot nv-a docs/nouveautes.md '# Nouveautés

- la ligne de a
- le début'); h2=$(FROM=$m0 lot nv-b docs/nouveautes.md '# Nouveautés

- la ligne de b
- le début')
P enqueue nv-a nv-a "$h1" docs - - - - author-a > /dev/null; P enqueue nv-b nv-b "$h2" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
git -C "$D/author" fetch -q origin
on_master nv-a && on_master nv-b && git -C "$D/author" show origin/master:docs/nouveautes.md | grep -q 'la ligne de a' && git -C "$D/author" show origin/master:docs/nouveautes.md | grep -q 'la ligne de b' \
  && ok "nouveautes.md : les deux lignes, un train" || ko "nouveautes.md : un lot rendu, ou une ligne perdue"

# 17. Poste refuses the pass (no summary written): an environment red, never a code red.
h=$(lot env-poste extension/rag3weaver/src/envp.rs 'fn envp() {}')
P enqueue env-poste env-poste "$h" rust some_witness e2e_code - - author-c > /dev/null
c0=$(calls "$D/pass_calls")
FAKE_POSTE_DOWN=1 P step > /dev/null 2>&1
! on_master env-poste && [ "$(calls "$D/pass_calls")" = "$c0" ] && grep -q "^rouge	env-poste	environnement	" "$D/pusher/inbox/author-c.txt" \
  && ok "passe refusée par poste : rouge d'environnement" || ko "passe refusée par poste : comptée rouge de code, ou jouée"

# 18. A Rust train of two: the second lot's witness is a test of the suite e2e_code_sync. The pass gets the suite in
# its extra suites, never the test's name (19 Nov.: a test name given as a suite).
h1=$(lot sx-a extension/rag3weaver/src/sxa.rs 'fn sxa() {}'); h2=$(lot sx-b extension/rag3weaver/src/sxb.rs 'fn sxb() {}')
P enqueue sx-a sx-a "$h1" rust some_lib_test lib - - author-c > /dev/null
P enqueue sx-b sx-b "$h2" rust usages_does_not_show_the_declaration e2e_code_sync e2e_code - author-c > /dev/null
echo VERT >> "$D/outcomes"
P step > /dev/null 2>&1
x=$(tail -1 "$D/pass_env" | tr " " ",")
on_master sx-a && on_master sx-b && [[ ",$x," == *,e2e_code_sync,* ]] && [[ ",$x," == *,e2e_code,* ]] && [[ "$x" != *usages_does_not* ]] \
  && ok "train rust : la suite du second lot en plus, pas son témoin ($x)" || ko "train rust : suites en plus fausses ($x)"

# 19. A lot that changes a cache copy's source closes its train: the docs lot behind it waits for the next step,
# which runs on the new copy.
h1=$(lot cc-a tools/poste/foo.sh '#!/bin/bash
echo ok; echo cut'); h2=$(lot cc-b docs/cc.md '# cc')
P enqueue cc-a cc-a "$h1" scripts - - - - author-b > /dev/null; P enqueue cc-b cc-b "$h2" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
on_master cc-a && ! on_master cc-b && grep -q 'echo cut' "$D/cache/foo.sh" && ok "un lot qui change une copie du cache ferme son train" || ko "le lot d'après est parti dans le même train"
P step > /dev/null 2>&1
on_master cc-b && ok "le lot d'après passe au pas suivant" || ko "le lot d'après n'est pas passé"

# 20. A fetch that meets a ref lock held a few seconds (another fetch in the shared repository, 19 Nov.): retried, the
# lot passes; never returned.
h=$(lot fl-a docs/fl.md '# fl')
P enqueue fl-a fl-a "$h" docs - - - - author-a > /dev/null
gd=$(git -C "$D/ws/wt" rev-parse --git-common-dir); case "$gd" in /*) ;; *) gd=$D/ws/wt/$gd ;; esac
# Master moves first (another session's push), so the fetch must write the ref and meets the lock.
FROM=origin/master lot fl-other docs/fl-other.md '# other' > /dev/null && git -C "$D/author" push -q origin fl-other:master
mkdir -p "$gd/refs/remotes/origin" && touch "$gd/refs/remotes/origin/master.lock"
( sleep 4; rm -f "$gd/refs/remotes/origin/master.lock" ) &
P step > /dev/null 2>&1; wait
on_master fl-a && ! grep -q "^rouge	fl-a	" "$D/pusher/inbox/author-a.txt" && ok "fetch sur un verrou de ref : retenté dans le même pas, le lot passe" || ko "fetch sur un verrou de ref : lot rendu ou pas passé"
grep -q "	fl-a	.*\|	train	fetch" "$D/pusher/log.tsv" && grep -q "verrou de ref" "$D/pusher/log.tsv" && ok "le journal dit le verrou de ref retenté" || ko "le journal ne dit pas le verrou de ref"

# 21. A child lot written on a parent that landed reposed (new hashes): the parent's first commit adds a line that its
# second commit rewrites; picking the parent's commits again would conflict. Commits are chosen by patch (19 Nov.:
# rangement-lot-2 and memoire-turns returned « conflit » after pile-archi-19 landed).
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B ch-p origin/master
echo 'step one' > "$D/author/docs/ch.md" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "ch-p 1"
echo 'step two' > "$D/author/docs/ch.md" && git -C "$D/author" commit -qam "ch-p 2" && git -C "$D/author" push -q origin HEAD:ch-p
hp=$(git -C "$D/author" rev-parse HEAD)
hk=$(FROM=ch-p lot ch-k docs/ch-k.md '# child')
FROM=origin/master lot ch-move docs/ch-move.md '# master moves' > /dev/null && git -C "$D/author" push -q origin ch-move:master
P enqueue ch-p ch-p "$hp" docs - - - - author-a > /dev/null; P enqueue ch-k ch-k "$hk" docs - - - ch-p author-a > /dev/null
P step > /dev/null 2>&1; P step > /dev/null 2>&1
on_master "ch-p 2" && on_master ch-k && ok "l'enfant d'un parent reposé passe (commits choisis par patch)" || ko "l'enfant d'un parent reposé bute ($(grep -P '\tch-k\t' "$D/pusher/log.tsv" | tail -1 | cut -f3-))"

# 22. A lot holding a commit empty from its origin (git commit --allow-empty): kept, not a conflict (19 Nov.: pile-arbre-2a3).
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B em-a origin/master
git -C "$D/author" commit -q --allow-empty -m "em-a marker" && echo '# em' > "$D/author/docs/em.md" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "em-a" && git -C "$D/author" push -q origin HEAD:em-a
P enqueue em-a em-a "$(git -C "$D/author" rev-parse HEAD)" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
on_master em-a && ok "un commit vide à l'origine passe" || ko "un commit vide à l'origine bute ($(grep -P '\tem-a\t' "$D/pusher/log.tsv" | tail -1 | cut -f3-))"

# 23. A child deposited after its parent landed, the parent's nouveautes line merged by union (so its patch changed): the
# child's repose leaves out the parent's original commits by its original head (landed.tsv), never by patch alone — the
# line would come twice (19 Nov., c7's rule: rebase --onto the parent's original head).
m0=$(master)
FROM=$m0 lot un-m docs/nouveautes.md '# Nouveautés

- la ligne de master
- le début' > /dev/null && git -C "$D/author" push -q origin un-m:master
hp=$(FROM=$m0 lot un-p docs/nouveautes.md '# Nouveautés

- la ligne du parent
- le début')
hk=$(FROM=un-p lot un-k docs/un-k.md '# child of un-p')
P enqueue un-p un-p "$hp" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
P enqueue un-k un-k "$hk" docs - - - un-p author-a > /dev/null 2>&1 || echo "dépôt de l'enfant d'un parent atterri refusé" >> "$D/un-k.refus"
P step > /dev/null 2>&1
git -C "$D/author" fetch -q origin
n=$(git -C "$D/author" show origin/master:docs/nouveautes.md | grep -c 'la ligne du parent')
[ ! -e "$D/un-k.refus" ] && on_master un-p && on_master un-k && [ "$n" = 1 ] && ok "l'enfant d'un parent atterri se repose sur ses seuls commits (ligne du parent une fois)" || ko "l'enfant d'un parent atterri : refusé, absent, ou la ligne du parent $n fois"

# 24. A lot that changes the pinned lib: once recopied, lib-des-passes says that lib, the old file kept (19 Nov., relevé de
# mémoire: lib-des-passes said 59ac9c86b, two bascules late, and tour.sh reads it first).
cp "$D/author/tools/poste/pin.sh" "$D/cache/pin.sh"; echo rag3db-build-old > "$D/cache/lib-des-passes"
newlib=rag3db-build-$(printf '%040d' 2)-Release
h=$(lot pin-2 tools/poste/pin.sh "#!/bin/bash
export RAG3DB_LIB=$newlib")
P enqueue pin-2 pin-2 "$h" scripts - - - - author-b > /dev/null && P step > /dev/null 2>&1
on_master pin-2 && [ "$(cat "$D/cache/lib-des-passes")" = "$newlib" ] && [ "$(cat "$D/cache/lib-des-passes.avant-pin-2" 2>/dev/null)" = rag3db-build-old ] \
  && ok "après une épingle, lib-des-passes dit la lib épinglée (ancien gardé)" || ko "lib-des-passes : $(cat "$D/cache/lib-des-passes")"
# 25. One pull request per lot in a train: each from its own tip on the final head.
h1=$(lot pt-a docs/pt-a.md '# pt-a'); h2=$(lot pt-b docs/pt-b.md '# pt-b')
P enqueue pt-a pt-a "$h1" docs - - - - author-a > /dev/null; P enqueue pt-b pt-b "$h2" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
fa=$(git -C "$D/author" ls-remote origin 'refs/heads/pusher/*-pt-a-final' | cut -f1); fb=$(git -C "$D/author" ls-remote origin 'refs/heads/pusher/*-pt-b-final' | cut -f1)
on_master pt-a && on_master pt-b && [ -n "$fa" ] && [ "$fb" = "$(master)" ] && [ "$(git -C "$D/author" log -1 --format=%s "$fa")" = pt-a ] \
  && grep -q "	pt-a	PR [0-9]* ouverte	" "$D/pusher/log.tsv" && grep -q "	pt-b	PR [0-9]* ouverte	" "$D/pusher/log.tsv" \
  && ok "train de deux lots : deux PR, chacune de la pointe de son lot" || ko "train de deux lots : PR absentes ou pointes fausses ($fa / $fb)"

# 26. A Rust lot: the pull request opens through the guard (PRE_PUSH), on the final head.
h=$(lot pr-r extension/rag3weaver/src/prr.rs 'fn prr() {}')
echo VERT >> "$D/outcomes"
P enqueue pr-r pr-r "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
fr=$(git -C "$D/author" ls-remote origin 'refs/heads/pusher/*-pr-r-final' | cut -f1)
on_master pr-r && [ "$fr" = "$(master)" ] && grep -q "	pr-r	PR [0-9]* ouverte	" "$D/pusher/log.tsv" && ok "lot rust : la PR s'ouvre par la garde, sur la tête finale" || ko "lot rust : pas de PR par la garde ($fr)"
grep -q "Lot pr-r " "$D/gh_bodies" && awk '/^Lot pr-r /{f=1} f && /^- Lib : /{print; exit}' "$D/gh_bodies" | grep -q "rag3db-build-$(printf '%040d' 1)" \
  && ok "corps de la PR rust : la lib en forme longue, lue dans les journaux de la passe" || ko "corps de la PR rust : lib absente ($(awk '/^Lot pr-r /{f=1} f && /^- Lib : /{print; exit}' "$D/gh_bodies"))"

# 27. gh down: the lot is pushed all the same, « PR absente » in the log.
touch "$D/gh-down"
h=$(lot pr-down docs/pr-down.md '# down')
P enqueue pr-down pr-down "$h" docs - - - - author-a > /dev/null && P step > /dev/null 2>&1
rm -f "$D/gh-down"
on_master pr-down && grep -q "	pr-down	PR absente : " "$D/pusher/log.tsv" && ok "gh en panne : le lot est poussé, « PR absente » au journal" || ko "gh en panne : lot bloqué, ou pas de « PR absente »"

# 27 bis. A push refused after the pull requests opened (G, 19 Nov.): they are closed, said in the log, and nothing of
# theirs stays open. Docs refused by poste: the lot is returned; Rust refused by the guard: it stays, reposed next step.
h=$(lot pr-o docs/pr-o.md '# orphan')
P enqueue pr-o pr-o "$h" docs - - - - author-a > /dev/null && FAKE_POSTE_DOWN=1 P step > /dev/null 2>&1
no=$(grep "	pr-o	PR [0-9]* ouverte	" "$D/pusher/log.tsv" | tail -1 | sed -E 's/.*	PR ([0-9]+) ouverte	.*/\1/')
! on_master pr-o && [ -n "$no" ] && grep -q "^pr close $no .*--comment" "$D/gh_calls" && grep -q "	pr-o	PR $no fermée	" "$D/pusher/log.tsv" \
  && ok "push refusé après l'ouverture : la PR fermée, dite au journal" || ko "push refusé après l'ouverture : PR $no laissée ouverte"
h=$(lot pr-g extension/rag3weaver/src/prg.rs 'fn prg() {}')
printf 'VERT\nVERT\n' >> "$D/outcomes"; touch "$D/guard-refuse"
P enqueue pr-g pr-g "$h" rust some_witness e2e_code - - author-c > /dev/null && P step > /dev/null 2>&1
rm -f "$D/guard-refuse"; P step > /dev/null 2>&1
opened=$(grep -c "	pr-g	PR [0-9]* ouverte	" "$D/pusher/log.tsv"); closed=$(grep -c "	pr-g	PR [0-9]* fermée	" "$D/pusher/log.tsv")
on_master pr-g && [ "$opened" = 2 ] && [ "$closed" = 1 ] && ok "la garde refuse après PRE_PUSH : la PR fermée, une seule neuve au pas suivant" || ko "garde refusée : $opened ouvertes, $closed fermées"

# 28. The catch-up: a -base branch at the master of before, the pull request from the -final to it, closed with where it
# landed; no ref deleted.
before=$(git -C "$D/author" rev-parse "$(master)~1"); tip=$(master)
P pr-catchup pr-down "$before" "$tip" author-a "pr-down" > /dev/null 2>&1
cb=$(git -C "$D/author" ls-remote origin 'refs/heads/pusher/*-pr-down-base' | cut -f1)
[ "$cb" = "$before" ] && grep -q -- "--base pusher/.*-pr-down-base --head pusher/.*-pr-down-final" "$D/gh_calls" \
  && grep -q "^pr close [0-9]* .*--comment atterri sur master à $tip" "$D/gh_calls" && ok "rattrapage : -base au master d'avant, PR de la finale vers elle, fermée « atterri sur master »" || ko "rattrapage faux ($cb)"
grep -vE '^[[:space:]]*#' "$PUSHER" | grep -qE 'push[^|;]*(--delete|[[:space:]]:refs/)' && ko "le pousseur efface une ref" || ok "aucune ref effacée par le pousseur"


# The second slot (19 Nov., c7 and G). 25. Two Rust lots, trains of one, two slots: the second is reposed on the first's
# head in the second worktree and replayed at the same time; both green, both pushed in one step.
h1=$(lot sl-a extension/rag3weaver/src/sla.rs 'fn sla() {}'); h2=$(FROM=sl-a lot sl-b extension/rag3weaver/src/slb.rs 'fn slb() {}')
P enqueue sl-a sl-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue sl-b sl-b "$h2" rust some_witness e2e_code - sl-a author-c > /dev/null
echo VERT > "$D/outcomes.d/sl-a"; echo VERT > "$D/outcomes.d/sl-b"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
ea=$(awk '$2 ~ /-sl-a$/ && $3 == "end" {print $4}' "$D/pass_times")
sb=$(awk '$2 ~ /-sl-b/ && $3 == "start" {print $4}' "$D/pass_times"); wb=$(awk '$2 ~ /-sl-b/ && $3 == "start" {print $1}' "$D/pass_times")
on_master sl-a && on_master sl-b && [ "$wb" = wt2 ] && [ -n "$sb" ] && [ -n "$ea" ] && [ "$sb" -lt "$ea" ] \
  && ok "second créneau : B reposé sur A dans wt2, rejoué en même temps, les deux poussés en un pas" || ko "second créneau : A ou B pas poussé, ou B pas rejoué dans wt2 en même temps (wt=$wb)"

# 26. A red, B speculative on A: A returned, B thrown away but kept in the queue (never returned), then replayed alone.
h1=$(lot sr-a extension/rag3weaver/src/sra.rs 'fn sra() {}'); h2=$(lot sr-b extension/rag3weaver/src/srb.rs 'fn srb() {}')
P enqueue sr-a sr-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue sr-b sr-b "$h2" rust some_witness e2e_code - - author-c > /dev/null
echo "ROUGE e2e_code" > "$D/outcomes.d/sr-a"; echo VERT > "$D/outcomes.d/sr-b"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
q1=$(grep -c "^sr-b	" "$D/pusher/queue.tsv")
echo VERT > "$D/outcomes.d/sr-b"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
! on_master sr-a && grep -q "^rouge	sr-a	code	" "$D/pusher/inbox/author-c.txt" && [ "$q1" = 1 ] && ! grep -q "^rouge	sr-b	" "$D/pusher/inbox/author-c.txt" && on_master sr-b \
  && ok "A rouge : B spéculatif jeté sans être rendu, puis rejoué seul et poussé" || ko "A rouge : B rendu, perdu ou pas repris (B en file après le pas 1 : $q1)"

# 27. A green, B red: A pushed, B kept in the queue (not returned) for its own replay.
h1=$(lot sg-a extension/rag3weaver/src/sga.rs 'fn sga() {}'); h2=$(lot sg-b extension/rag3weaver/src/sgb.rs 'fn sgb() {}')
P enqueue sg-a sg-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue sg-b sg-b "$h2" rust some_witness e2e_code - - author-c > /dev/null
echo VERT > "$D/outcomes.d/sg-a"; echo "ROUGE e2e_code" > "$D/outcomes.d/sg-b"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
on_master sg-a && ! on_master sg-b && grep -q "^sg-b	" "$D/pusher/queue.tsv" && ! grep -q "^rouge	sg-b	" "$D/pusher/inbox/author-c.txt" \
  && ok "A vert, B rouge : A poussé, B gardé en file pour son propre rejeu" || ko "A vert, B rouge : mal traité"
P dequeue sg-b > /dev/null 2>&1

# 28. Master moves by docs while a scripts lot replays (another session pushes a page): the lot lands in the same step,
# reposed on the new master, never sent back to the next step (19 Nov.: pusher-second-slot was taken three times).
h=$(lot mv-d tools/poste/mv.sh '#!/bin/bash
echo mv docs')
P enqueue mv-d mv-d "$h" scripts - - - - author-b > /dev/null
MOVE_MASTER=docs P step > /dev/null 2>&1
on_master mv-d && [ "$(grep -cP '\tmv-d\tpris' "$D/pusher/log.tsv")" = 1 ] && ok "master bouge en docs pendant le pas : le lot atterrit dans le même pas" || ko "master bouge en docs : le lot n'a pas atterri dans le pas ($(grep -P '\tmv-d\t' "$D/pusher/log.tsv" | tail -1 | cut -f3))"

# 29. Master moves by code while a scripts lot replays: the lot stays at the head of the queue, replayed next step.
h=$(lot mv-c tools/poste/mv.sh '#!/bin/bash
echo mv code')
P enqueue mv-c mv-c "$h" scripts - - - - author-b > /dev/null
MOVE_MASTER=code P step > /dev/null 2>&1
! on_master mv-c && grep -q "^mv-c	" "$D/pusher/queue.tsv" && ok "master bouge en code pendant le pas : le lot reste en tête pour un rejeu" || ko "master bouge en code : le lot est parti sans rejeu"
# The next step, in the same second: its repose goes under a name of its own, and the lot lands (19 Nov.: two steps in
# one second reposed under the same name, the push of the second repose was refused, the lot looped).
P step > /dev/null 2>&1
on_master mv-c && ok "le pas suivant, dans la même seconde, repose sous un nom neuf et pousse" || ko "le pas suivant n'a pas poussé ($(grep -P '\tmv-c\t' "$D/pusher/log.tsv" | tail -1 | cut -f3))"

# 30. A lot whose only witness is a browser test (19 Nov., c7): witness suite « navigateur » accepted at the deposit, and
# handed to the pass as SUITE_DU_TEMOIN=navigateur.
h=$(lot nav-1 extension/rag3weaver/src/nav.rs 'fn nav() {}')
P enqueue nav-1 nav-1 "$h" rust la_page_du_chat_nomme navigateur - - author-c > /dev/null 2>&1 && ok "suite du témoin « navigateur » acceptée au dépôt" || ko "suite du témoin « navigateur » refusée au dépôt"
P dequeue nav-1 > /dev/null 2>&1

# 32. A lot of the terminal's crate (19 Nov., tty): witness suite « tty » accepted at the deposit, and handed to the
# pass as SUITE_DU_TEMOIN=tty (judged at the pass's tty step).
h=$(lot tty-1 extension/rag3weaver/tty/src/t.rs 'fn t() {}')
P enqueue tty-1 tty-1 "$h" rust the_view_says_it tty - - author-c > /dev/null 2>&1 && ok "suite du témoin « tty » acceptée au dépôt" || ko "suite du témoin « tty » refusée au dépôt"
P dequeue tty-1 > /dev/null 2>&1

# 31. landed.tsv keeps the declared witness and its suite of each landed lot (19 Nov., c7: for an audit of what proved it).
h=$(lot lw-1 extension/rag3weaver/src/lw.rs 'fn lw() {}')
P enqueue lw-1 lw-1 "$h" rust lw_witness e2e_code - - author-c > /dev/null; echo VERT > "$D/outcomes.d/lw-1"
P step > /dev/null 2>&1
awk -F'\t' '$1 == "lw-1" && $4 == "lw_witness" && $5 == "e2e_code" {f = 1} END {exit !f}' "$D/pusher/landed.tsv" \
  && ok "landed.tsv garde le témoin déclaré et sa suite" || ko "landed.tsv sans le témoin : $(grep '^lw-1' "$D/pusher/landed.tsv")"
# 33. A lot that moves the codeparsers submodule's pointer (19 Nov., parent-cache): the pass plays the lot's pointer, the
# guard sees a clean tree, and the pull request of the previous step's docs lot is never closed by this step.
git init -q -b master "$D/sub" && git -C "$D/sub" config user.email t@t && git -C "$D/sub" config user.name t
echo v1 > "$D/sub/p.rs" && git -C "$D/sub" add -A && git -C "$D/sub" commit -qm c1 && c1=$(git -C "$D/sub" rev-parse HEAD)
echo v2 > "$D/sub/p.rs" && git -C "$D/sub" commit -qam c2 && c2=$(git -C "$D/sub" rev-parse HEAD)
git -C "$D/sub" checkout -q "$c1"
( cd "$D/author" && git fetch -q origin && git checkout -q -B sub-base origin/master && git submodule add -q "$D/sub" extension/rag3weaver/codeparsers \
  && git -C extension/rag3weaver/codeparsers checkout -q "$c1" && git add -A && git commit -qm "the submodule" && git push -q origin HEAD:master )
# The pusher's worktree has the submodule at master's pointer, as at luciepc.
git -C "$D/ws/wt" fetch -q origin && git -C "$D/ws/wt" checkout -q -f origin/master && git -C "$D/ws/wt" submodule update -q --init
h=$(lot sub-docs docs/sub.md '# sub'); P enqueue sub-docs sub-docs "$h" docs - - - - author-a > /dev/null; P step > /dev/null 2>&1
dpr=$(grep -P '\tsub-docs\tPR [0-9]+ ouverte' "$D/pusher/log.tsv" | tail -1 | cut -f3 | awk '{print $2}')
( cd "$D/author" && git fetch -q origin && git checkout -q -B sub-bump origin/master && git submodule update -q --init \
  && git -C extension/rag3weaver/codeparsers fetch -q origin && git -C extension/rag3weaver/codeparsers checkout -q "$c2" \
  && git add extension/rag3weaver/codeparsers && git commit -qm sub-bump && git push -q origin HEAD:sub-bump )
h=$(git -C "$D/author" rev-parse sub-bump)
P enqueue sub-bump sub-bump "$h" rust some_witness e2e_code - - author-c > /dev/null; echo VERT > "$D/outcomes.d/sub-bump"
P step > /dev/null 2>&1
played=$(awk '$1 ~ /-sub-bump/ {print $2}' "$D/pass_sub" | tail -1)
[ "$played" = "$c2" ] && ok "un lot qui bouge le pointeur du sous-module : la passe joue son codeparsers" || ko "la passe a joué le codeparsers $played, pas celui du lot ($c2)"
on_master sub-bump && ok "le lot du sous-module poussé, la garde voit un arbre propre" || ko "le lot du sous-module rendu : $(grep -P '\tsub-bump\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
[ -n "$dpr" ] && ! grep -q "^pr close $dpr " "$D/gh_calls" && ok "la PR du lot de docs du pas d'avant n'est jamais fermée par ce pas" || ko "la PR $dpr du pas d'avant visée par une fermeture"
# 34. The tickets' headers (19 Nov., c7): master carries check_tickets.py; a docs lot whose ticket says « corrigé » outside
# closed/ is returned with the refusal; with master red at check_tickets, a docs lot that does not mend it waits behind
# the next lot, the lot that mends it lands, and the waiting one lands after.
tk() { printf '# %s\n\n- **État** : %s\n- **Famille** : produit\n- **Gravité** : faible\n- **Atteignable en service** : non\n- **Touche rag3weaver** : non\n' "$1" "$2"; }
( cd "$D/author" && git fetch -q origin && git checkout -q -B tk-base origin/master && mkdir -p extension/rag3weaver/scripts docs/s/tickets docs/tickets/closed && touch docs/tickets/closed/.keep \
  && cp "$HERE/../../extension/rag3weaver/scripts/check_tickets.py" extension/rag3weaver/scripts/ \
  && mkdir -p extension/rag3weaver/templates/tickets && cp "$HERE/../../extension/rag3weaver/templates/tickets/tickets.json" extension/rag3weaver/templates/tickets/ \
  && tk un ouvert > docs/s/tickets/un.md \
  && git add -A && git commit -qm "check_tickets" && git push -q origin HEAD:master )
( cd "$D/author" && python3 extension/rag3weaver/scripts/check_tickets.py . > /dev/null ) && ok "master du témoin vert à check_tickets" || ko "master du témoin déjà rouge à check_tickets"
h=$(lot tk-bad docs/s/tickets/deux.md "$(tk deux corrigé)")
P enqueue tk-bad tk-bad "$h" docs - - - - author-a > /dev/null; P step > /dev/null 2>&1
! on_master tk-bad && grep -q "^rouge	tk-bad	.*check_tickets" "$D/pusher/inbox/author-a.txt" && ok "un ticket « corrigé » hors closed/ : le lot rendu avec le refus" || ko "le lot au ticket faux : $(grep -P '\ttk-bad\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
# master made red by another way, then a docs lot that does not mend it, and one that does
( cd "$D/author" && git fetch -q origin && git checkout -q -B tk-red origin/master && tk trois corrigé > docs/s/tickets/trois.md && git add -A && git commit -qm "red tickets" && git push -q origin HEAD:master )
h1=$(lot tk-wait docs/other.md '# other'); P enqueue tk-wait tk-wait "$h1" docs - - - - author-a > /dev/null
h2=$(lot tk-mend docs/s/tickets/trois.md "$(tk trois ouvert)"); P enqueue tk-mend tk-mend "$h2" docs - - - - author-a > /dev/null
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
w1=$(on_master tk-wait && echo poussé || echo attend)
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$w1" = attend ] && ! grep -q "^rouge	tk-wait	" "$D/pusher/inbox/author-a.txt" && ok "master rouge à check_tickets : le lot qui ne le répare pas attend, sans être rendu" || ko "master rouge : le lot qui ne répare pas est $w1"
on_master tk-mend && on_master tk-wait && ok "le lot qui répare atterrit, puis celui qui attendait" || ko "après la réparation : tk-mend $(on_master tk-mend && echo poussé || echo absent), tk-wait $(on_master tk-wait && echo poussé || echo absent)"
# 35. Master red at check_tickets (19 Nov., c7: two Rust trains replayed twenty minutes to go red on the tickets): a Rust
# lot is not taken, the docs lot that mends master lands, then the Rust lot is replayed and lands.
( cd "$D/author" && git fetch -q origin && git checkout -q -B tk-red2 origin/master && tk quatre corrigé > docs/s/tickets/quatre.md && git add -A && git commit -qm "red tickets 2" && git push -q origin HEAD:master )
hr=$(lot tk-rust extension/rag3weaver/src/tkr.rs 'fn tkr() {}'); P enqueue tk-rust tk-rust "$hr" rust some_witness e2e_code - - author-c > /dev/null
hm=$(lot tk-mend2 docs/s/tickets/quatre.md "$(tk quatre ouvert)"); P enqueue tk-mend2 tk-mend2 "$hm" docs - - - - author-a > /dev/null
echo VERT > "$D/outcomes.d/tk-rust"; c0=$(calls "$D/pass_calls")
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
c1=$(calls "$D/pass_calls")
[ "$c1" = "$c0" ] && ok "master rouge aux tickets : le lot rust n'est pas pris" || ko "master rouge aux tickets : un lot rust est pris et rejoué"
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master tk-mend2 && on_master tk-rust && ok "le lot de docs qui répare atterrit, puis le lot rust" || ko "après la réparation : tk-mend2 $(on_master tk-mend2 && echo poussé || echo absent), tk-rust $(on_master tk-rust && echo poussé || echo absent)"
rm -f "$D/outcomes.d/tk-rust"
# 35b. Master green at check_tickets, whose script reads a table outside docs/ (29 Nov., c7: check_tickets.py reads
# extension/rag3weaver/templates/tickets/tickets.json since that morning; the pusher's look at master archived docs/ and
# the script alone, the script died on the missing table, and every Rust train waited from 10:47 to 11:40 behind a master
# that was green): the Rust lot is taken and lands.
hr=$(lot tk-rust2 extension/rag3weaver/src/tkr2.rs 'fn tkr2() {}'); P enqueue tk-rust2 tk-rust2 "$hr" rust some_witness e2e_code - - author-c > /dev/null
echo VERT > "$D/outcomes.d/tk-rust2"; c0=$(calls "$D/pass_calls")
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(calls "$D/pass_calls")" != "$c0" ] && on_master tk-rust2 && ok "master vert aux tickets, sa table hors de docs/ : le lot rust est pris et atterrit" \
  || ko "master vert aux tickets, sa table hors de docs/ : le lot rust $(on_master tk-rust2 && echo poussé || echo attend) — $(grep -P '\ttk-rust2\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
rm -f "$D/outcomes.d/tk-rust2"
# 36. A Rust lot that also changes a script with a witness next to it (19 Nov., archi: ui/ide/lib/boite.ts and its
# test_boite.sh): the witness is played before the pass, and a red witness returns the lot without a pass.
h=$(lot rs-w extension/rag3weaver/src/rsw.rs 'fn rsw() {}')
git -C "$D/author" checkout -q rs-w && printf '#!/bin/bash\necho broken\n' > "$D/author/tools/poste/foo.sh" && git -C "$D/author" commit -qam "rs-w breaks foo" && git -C "$D/author" push -q origin HEAD:rs-w
h=$(git -C "$D/author" rev-parse rs-w)
P enqueue rs-w rs-w "$h" rust some_witness e2e_code - - author-c > /dev/null; echo VERT > "$D/outcomes.d/rs-w"; c0=$(calls "$D/pass_calls")
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
! on_master rs-w && grep -q "^rouge	rs-w	.*test_foo.sh" "$D/pusher/inbox/author-c.txt" && [ "$(calls "$D/pass_calls")" = "$c0" ] \
  && ok "un lot rust qui casse le témoin d'un script : rendu sans passe" || ko "un lot rust qui casse le témoin d'un script : $(grep -P '\trs-w\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
rm -f "$D/outcomes.d/rs-w"
# 37. A lot deposited again under the same id takes the rank of its first deposit (19 Nov., c7: every redeposit fell at
# the tail, behind lots deposited hours after it), behind its parent when its parent is in the queue.
P dequeue tk-rust > /dev/null 2>&1; P dequeue tk-mend2 > /dev/null 2>&1
for x in rd-a rd-b rd-c; do lot $x docs/$x.md "# $x" > /dev/null; done
P enqueue rd-a rd-a "$(git -C "$D/author" rev-parse rd-a)" docs - - - - author-a > /dev/null; sleep 1
P enqueue rd-b rd-b "$(git -C "$D/author" rev-parse rd-b)" docs - - - - author-a > /dev/null; sleep 1
P dequeue rd-a > /dev/null; P enqueue rd-c rd-c "$(git -C "$D/author" rev-parse rd-c)" docs - - - - author-a > /dev/null; sleep 1
P enqueue rd-a rd-a "$(git -C "$D/author" rev-parse rd-a)" docs - - - - author-a > /dev/null
order=$(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | grep -E '^rd-' | paste -sd' ')
[ "$order" = "rd-a rd-b rd-c" ] && ok "un lot redéposé reprend le rang de son premier dépôt" || ko "redéposé en queue : $order"
for x in rd-a rd-b rd-c; do P dequeue $x > /dev/null 2>&1; done
# 38. A cache copy whose witness is Python (19 Nov., menage.py: the recopy ran test_menage.py by bash, whose « import »
# line started ImageMagick's import, which waited for a screen; the queue stood still 40 minutes): a .py witness runs by
# python3, given the copy.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B py-1 origin/master
printf '#!/usr/bin/env python3\nprint("qux")\n' > "$D/author/tools/poste/qux.py"
printf '#!/usr/bin/env python3\nassert open((__import__("sys").argv[1:] or ["tools/poste/qux.py"])[0]).read().startswith("#!"), "pas la copie"\n' > "$D/author/tools/poste/test_qux.py"
echo 'tools/poste/qux.py qux.py tools/poste/test_qux.py' >> "$D/author/tools/poste/cache_copies.txt"
git -C "$D/author" add -A && git -C "$D/author" commit -qm py-1 && git -C "$D/author" push -q origin HEAD:py-1
P enqueue py-1 py-1 "$(git -C "$D/author" rev-parse py-1)" scripts - - - - author-b > /dev/null
rm -f "$D/pusher/paused"; timeout 120 bash "$PUSHER" step > /dev/null 2>&1
on_master py-1 && [ -f "$D/cache/qux.py" ] && grep -q "	py-1	recopié	qux.py .*témoin vert" "$D/pusher/log.tsv" && [ ! -e "$D/pusher/paused" ] \
  && ok "une copie au témoin Python : témoin joué par python3, recopiée" || ko "copie au témoin Python : $(grep -P '\tpy-1\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
rm -f "$D/pusher/paused"
# 39. A code red says where its pass's journals are (19 Nov., c7: recherche could not find why its lot went red).
h=$(lot rj-1 extension/rag3weaver/src/rj.rs 'fn rj() {}')
P enqueue rj-1 rj-1 "$h" rust some_witness e2e_code - - author-c > /dev/null; echo "ROUGE e2e_code" > "$D/outcomes.d/rj-1"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
grep -qP "^rouge\trj-1\tcode\t.*journaux : $D/journals/pusher-[0-9-]+-rj-1" "$D/pusher/inbox/author-c.txt" \
  && ok "un rouge de code dit le dossier des journaux de sa passe" || ko "rouge sans ses journaux : $(grep -P '^rouge\trj-1' "$D/pusher/inbox/author-c.txt" | cut -f4 | cut -c1-120)"
# 40. A lot returned (red) and deposited again under the same id within the hour takes back the rank it had when it
# was returned (20 Nov., c7: stop-words-locals, moved to the head by hand, red at the guard and mended in ten minutes,
# fell back to the rank of its first deposit, 45th).
for x in rk-b rk-c; do lot $x docs/$x.md "# $x" > /dev/null; P enqueue $x $x "$(git -C "$D/author" rev-parse $x)" docs - - - - author-a > /dev/null; sleep 1; done
h=$(lot rk-a extension/rag3weaver/src/rka.rs 'fn rka() {}'); P enqueue rk-a rk-a "$h" rust some_witness e2e_code - - author-c > /dev/null
# by hand to the head, as c7 orders it
( grep '^#' "$D/pusher/queue.tsv"; grep -P '^rk-a\t' "$D/pusher/queue.tsv"; grep -v '^#' "$D/pusher/queue.tsv" | grep -vP '^rk-a\t' ) > "$D/q.new" && mv "$D/q.new" "$D/pusher/queue.tsv"
echo "ROUGE e2e_code" > "$D/outcomes.d/rk-a"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
P enqueue rk-a rk-a "$h" rust some_witness e2e_code - - author-c > /dev/null
first=$(grep -v '^#' "$D/pusher/queue.tsv" | head -1 | cut -f1)
[ "$first" = rk-a ] && ok "un lot rendu et redéposé dans l'heure reprend le rang qu'il avait au rendu" || ko "redéposé au rang du premier dépôt : en tête, $first ; rk-a au rang $(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | grep -nx rk-a | cut -d: -f1)"
for x in rk-a rk-b rk-c; do P dequeue $x > /dev/null 2>&1; done; rm -f "$D/outcomes.d/rk-a"
# 41. A docs lot goes before the Rust lots waiting (19-20 Nov., c7: docs lots of a minute waited hours behind Rust trains),
# unless a Rust ancestor of it is still in the queue: then it stays behind its parent.
for x in df-r1 df-r2; do h=$(lot $x extension/rag3weaver/src/$x.rs "fn x() {}"); P enqueue $x $x "$h" rust some_witness e2e_code - - author-c > /dev/null; done
h=$(lot df-d docs/df-d.md '# df'); P enqueue df-d df-d "$h" docs - - - - author-a > /dev/null
h=$(lot df-c docs/df-c.md '# df child'); P enqueue df-c df-c "$h" docs - - - df-r2 author-a > /dev/null
order=$(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | grep -E '^df-' | paste -sd' ')
[ "$order" = "df-d df-r1 df-r2 df-c" ] && ok "un lot docs passe devant les rust en file, sauf derrière son parent rust" || ko "docs devant les rust : $order"
for x in df-d df-r1 df-r2 df-c; do P dequeue $x > /dev/null 2>&1; done
# 42. A Rust lot brings its check_features attestation at the deposit (20 Nov., c7: three lots red at check_features in one
# night, each a train lost): the journal of check_features.sh played by the author on this very head, clean tree, last
# line « CHECK_FEATURES VERT n/n ». Given by CHECK_FEATURES_LOG=<path>, or « - » on standard input. Docs and scripts need none.
h=$(lot at-1 extension/rag3weaver/src/at1.rs 'fn at1() {}')
att() { printf 'TÊTE %s\nARBRE %s\nVERT  sans-feature\nCHECK_FEATURES %s\n' "$1" "$2" "$3"; }
out=$(PUSHER_EXIGER_ATTESTATION=1 P enqueue at-1 at-1 "$h" rust some_witness e2e_code - - author-c 2>&1)
! grep -q '^at-1	' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'attestation' && ok "un lot rust sans attestation check_features est refusé au dépôt" || ko "sans attestation : $out"
att 0000000000000000000000000000000000000000 propre "VERT 8/8" > "$D/att-autre"
out=$(PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG="$D/att-autre" P enqueue at-1 at-1 "$h" rust some_witness e2e_code - - author-c 2>&1)
! grep -q '^at-1	' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'tête' && ok "une attestation jouée sur une autre tête est refusée" || ko "autre tête : $out"
att "$h" modifié "VERT 8/8" > "$D/att-sale"
out=$(PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG="$D/att-sale" P enqueue at-1 at-1 "$h" rust some_witness e2e_code - - author-c 2>&1)
! grep -q '^at-1	' "$D/pusher/queue.tsv" && ok "une attestation jouée sur un arbre modifié est refusée" || ko "arbre modifié : $out"
att "$h" propre "ROUGE sans-feature" > "$D/att-rouge"
out=$(PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG="$D/att-rouge" P enqueue at-1 at-1 "$h" rust some_witness e2e_code - - author-c 2>&1)
! grep -q '^at-1	' "$D/pusher/queue.tsv" && ok "une attestation qui ne finit pas sur « CHECK_FEATURES VERT n/n » est refusée" || ko "attestation rouge : $out"
out=$(att "$h" propre "VERT 8/8" | PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG=- P enqueue at-1 at-1 "$h" rust some_witness e2e_code - - author-c 2>&1)
grep -q '^at-1	' "$D/pusher/queue.tsv" && ls "$D/pusher/attestations/" 2>/dev/null | grep -q '^at-1-' && ok "l'attestation de la tête, arbre propre, vert 8/8, par l'entrée : déposé, attestation gardée" || ko "attestation juste refusée : $out"
P dequeue at-1 > /dev/null 2>&1
h=$(lot at-d docs/at-d.md '# at'); out=$(PUSHER_EXIGER_ATTESTATION=1 P enqueue at-d at-d "$h" docs - - - - author-a 2>&1)
grep -q '^at-d	' "$D/pusher/queue.tsv" && ok "un lot docs se dépose sans attestation" || ko "docs refusé : $out"
P dequeue at-d > /dev/null 2>&1
# 43. The attestation of the top of a pile covers its ancestors (20 Nov., mémoire: nine Rust lots in a linear pile, nine
# check_features of eight builds each): a head that is an ancestor of the attested head is accepted; a head that is not is
# refused.
h1=$(lot as-1 extension/rag3weaver/src/as1.rs 'fn as1() {}'); h2=$(FROM=as-1 lot as-2 extension/rag3weaver/src/as2.rs 'fn as2() {}')
h3=$(lot as-x extension/rag3weaver/src/asx.rs 'fn asx() {}')
printf 'TÊTE %s\nARBRE propre\nCHECK_FEATURES VERT 8/8\n' "$h2" > "$D/att-sommet"
out=$(PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG="$D/att-sommet" P enqueue as-1 as-1 "$h1" rust some_witness e2e_code - - author-c 2>&1)
grep -q '^as-1	' "$D/pusher/queue.tsv" && ok "l'attestation du sommet d'une pile vaut pour un parent, ancêtre de la tête attestée" || ko "parent refusé avec l'attestation du sommet : $out"
out=$(PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG="$D/att-sommet" P enqueue as-x as-x "$h3" rust some_witness e2e_code - - author-c 2>&1)
! grep -q '^as-x	' "$D/pusher/queue.tsv" && ok "l'attestation d'une autre pile ne vaut pas pour une tête qui n'en est pas l'ancêtre" || ko "tête étrangère acceptée"
for x in as-1 as-x; do P dequeue $x > /dev/null 2>&1; done
# 44. A pass of the pusher goes under poste with a timeout at the head of its command (20 Nov., c7: a measure refuses
# behind a heavy whose end is unknown; the pusher's passes had none, and would have been counted as long).
h=$(lot pt-1 extension/rag3weaver/src/pt.rs 'fn pt() {}')
P enqueue pt-1 pt-1 "$h" rust some_witness e2e_code - - author-c > /dev/null; echo VERT > "$D/outcomes.d/pt-1"
: > "$D/poste_cmds"; POSTE_CMDS="$D/poste_cmds" PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(head -1 "$D/poste_cmds")" = timeout ] && ok "la passe du pousseur part sous poste avec un timeout en tête" || ko "passe sans timeout en tête : « $(head -1 "$D/poste_cmds") »"
P dequeue pt-1 > /dev/null 2>&1
# 45. A file declared generated (tools/poste/generated_files.txt: <path> TAB <command>) that conflicts at the repose is
# taken from master and rebuilt by its command, then checked by `<command> --check` (20 Nov., c7: the IDE bundle, a
# one-line app.js nobody writes by hand, returned mode-pair-4 and ide-fenetres-5 at every tty slice). A conflict that
# also holds a source stays the author's.
mkdir -p "$D/gen" && git clone -q "$D/origin.git" "$D/gen/m" 2>/dev/null && cd "$D/gen/m" && git config user.email t@t && git config user.name t
mkdir -p tools/gen docs/gen
cat > tools/gen/gen.sh <<'G'
#!/bin/bash
# Writes docs/gen/out.md from docs/gen/src-*.md; --check rebuilds aside and compares.
cd "$(dirname "$0")/../.."
if [ "${1:-}" = --check ]; then cat docs/gen/src-*.md | cmp -s - docs/gen/out.md; exit; fi
cat docs/gen/src-*.md > docs/gen/out.md
G
printf 'docs/gen/out.md\tbash tools/gen/gen.sh\n' > tools/poste/generated_files.txt
echo a0 > docs/gen/src-a.md; echo b0 > docs/gen/src-b.md; bash tools/gen/gen.sh
git add -A && git commit -qm "gen base" && git push -q origin HEAD:master; cd "$HERE"
g0=$(master)
# The lot: src-b and its rebuilt out.md, from g0. Then master moves src-a and its out.md: out.md conflicts.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B ge-b "$g0"
echo b1 > "$D/author/docs/gen/src-b.md"; ( cd "$D/author" && bash tools/gen/gen.sh ) && git -C "$D/author" add -A && git -C "$D/author" commit -qm ge-b && git -C "$D/author" push -q origin HEAD:ge-b
hb=$(git -C "$D/author" rev-parse HEAD)
git -C "$D/author" checkout -q -B ge-x "$g0"
echo bx > "$D/author/docs/gen/src-a.md"; ( cd "$D/author" && bash tools/gen/gen.sh ) && git -C "$D/author" add -A && git -C "$D/author" commit -qm ge-x && git -C "$D/author" push -q origin HEAD:ge-x
hx=$(git -C "$D/author" rev-parse HEAD)
cd "$D/gen/m" && git pull -q origin master 2>/dev/null; echo a1 > docs/gen/src-a.md; bash tools/gen/gen.sh; git commit -qam "gen master moves" && git push -q origin HEAD:master; cd "$HERE"
P enqueue ge-b ge-b "$hb" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
out=$(git -C "$D/author" fetch -q origin && git -C "$D/author" show origin/master:docs/gen/out.md 2>/dev/null | paste -sd,)
on_master ge-b && [ "$out" = a1,b1 ] && ok "un fichier généré en conflit est rebâti à la repose, le lot atterrit (out.md : $out)" \
  || ko "fichier généré en conflit : lot rendu ou mal rebâti (out.md : $out ; $(grep -P '\tge-b\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4 | cut -c1-120))"
# A source in conflict too (src-a changed on both sides): the lot is returned to its author.
P enqueue ge-x ge-x "$hx" docs - - - - author-a > /dev/null
P step > /dev/null 2>&1
! on_master ge-x && grep -q "^rouge	ge-x	conflit	" "$D/pusher/inbox/author-a.txt" && ok "un conflit qui tient aussi une source est rendu à l'auteur" || ko "conflit d'une source : pas rendu"
# 46. A lot declares its view at the deposit, VUE=<poste>:<name>, and landed.tsv carries it (20 Nov., c7 and the tree:
# each host reads its poste's landings and closes its views; the view is named, never found by its branch).
h=$(lot vu-a docs/vu-a.md '# vu a'); VUE=lucie-tablette:G/20-11-2026-vu-a P enqueue vu-a vu-a "$h" docs - - - - author-a > /dev/null
h=$(lot vu-b docs/vu-b.md '# vu b'); P enqueue vu-b vu-b "$h" docs - - - - author-a > /dev/null
h=$(lot vu-x docs/vu-x.md '# vu x'); out=$(VUE=sans-poste P enqueue vu-x vu-x "$h" docs - - - - author-a 2>&1)
P step > /dev/null 2>&1
va=$(awk -F'\t' '$1 == "vu-a" {print $6}' "$D/pusher/landed.tsv" | tail -1); vb=$(awk -F'\t' '$1 == "vu-b" {print $6}' "$D/pusher/landed.tsv" | tail -1)
[ "$va" = lucie-tablette:G/20-11-2026-vu-a ] && [ "$vb" = - ] && ok "la vue déclarée au dépôt est dans landed.tsv ; sans vue, « - »" || ko "vue dans landed.tsv : vu-a « $va », vu-b « $vb »"
! grep -q '^vu-x	' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'VUE' && ok "une vue sans poste est refusée au dépôt" || ko "vue mal formée acceptée : $out"
# 47. The confiner judges the descendants before a dbus session has closed (20 Nov., ticket of the day, embarquement):
# « descendants laissés après la commande » with restes: [] at the cleaning is that race, replayed once rather than
# returned (c7, until recherche's fix); a pid really left is a code red, returned.
h=$(lot rc-a extension/rag3weaver/src/rca.rs 'fn rca() {}'); P enqueue rc-a rc-a "$h" rust some_witness e2e_code - - author-c > /dev/null
echo COURSE > "$D/outcomes.d/rc-a"; { echo VERT; cat "$D/outcomes" 2>/dev/null; } > "$D/outcomes.n" && mv "$D/outcomes.n" "$D/outcomes"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master rc-a && grep -qP '\trc-a\tcourse du confineur\t' "$D/pusher/log.tsv" && ok "la course du confineur (restes: []) est rejouée, le lot atterrit" \
  || ko "course du confineur : $(grep -P '\trc-a\t' "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ' | cut -c1-160)"
h=$(lot rc-b extension/rag3weaver/src/rcb.rs 'fn rcb() {}'); P enqueue rc-b rc-b "$h" rust some_witness e2e_code - - author-c > /dev/null
echo FUITE > "$D/outcomes.d/rc-b"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
! on_master rc-b && grep -q "^rouge	rc-b	" "$D/pusher/inbox/author-c.txt" && ! grep -qP '\trc-b\tcourse du confineur' "$D/pusher/log.tsv" && ok "un descendant vraiment laissé reste un rouge rendu" || ko "fuite du confineur : pas rendue, ou prise pour une course"
P dequeue rc-b > /dev/null 2>&1
# 49. A cache copy recopied from slot 2 is judged by its witness in a clean environment (20 Nov., garde-repousse-docs:
# spec_settle exports PILE_AVANT for the train's guard, the recopy inherited it, test_push_garde.sh saw every case in
# pile mode on a foreign commit, and the pusher paused at 23:15). Here B changes foo.sh and its witness, which refuses an
# inherited PILE_AVANT, and lands through slot 2: the copy is recopied, nothing paused.
h1=$(lot rp-a extension/rag3weaver/src/rpa.rs 'fn rpa() {}')
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B rp-b origin/master
printf '#!/bin/bash\necho ok, rp\n' > "$D/author/tools/poste/foo.sh"
printf '#!/bin/bash\n[ -z "${PILE_AVANT:-}" ] || { echo "PILE_AVANT hérité : $PILE_AVANT"; exit 1; }\ngrep -q "echo ok" "${1:-$(dirname "$0")/foo.sh}"\n' > "$D/author/tools/poste/test_foo.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm rp-b && git -C "$D/author" push -q origin HEAD:rp-b; h2=$(git -C "$D/author" rev-parse HEAD)
P enqueue rp-a rp-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue rp-b rp-b "$h2" scripts - - - - author-c > /dev/null
echo VERT > "$D/outcomes.d/rp-a"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
on_master rp-b && grep -q 'echo ok, rp' "$D/cache/foo.sh" && [ ! -e "$D/pusher/paused" ] \
  && ok "une copie recopiée depuis le créneau 2 : son témoin joué sans PILE_AVANT hérité" \
  || ko "recopie depuis le créneau 2 : $(grep -P '\trp-b\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4) ; $(cat "$D/pusher/paused" 2>/dev/null)"
rm -f "$D/pusher/paused"
# 48. A slot-2 pass with no verdict on its lot is « jeté », never « rouge » (20 Nov., c7 and mémoire: at 22:16,
# memoire-extraction-cut was written « créneau 2 rouge » with an empty reason; its pass had been cut, nothing had failed).
# An environment red (124, twice) says so; a red of the lot keeps « créneau 2 rouge » with its reason.
h1=$(lot sj-a extension/rag3weaver/src/sja.rs 'fn sja() {}'); h2=$(lot sj-b extension/rag3weaver/src/sjb.rs 'fn sjb() {}')
P enqueue sj-a sj-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue sj-b sj-b "$h2" rust some_witness e2e_code - - author-c > /dev/null
echo VERT > "$D/outcomes.d/sj-a"; echo 124 > "$D/outcomes.d/sj-b"; { echo 124; cat "$D/outcomes" 2>/dev/null; } > "$D/outcomes.n" && mv "$D/outcomes.n" "$D/outcomes"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
l=$(grep -P '\tsj-b\tcréneau 2 ' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)
on_master sj-a && grep -q "^sj-b	" "$D/pusher/queue.tsv" && [[ "$l" == "créneau 2 jeté"*environnement* ]] \
  && ok "créneau 2 sans verdict sur son lot (rouge d'environnement) : « jeté », avec sa raison" || ko "créneau 2 d'environnement écrit « $l »"
P dequeue sj-b > /dev/null 2>&1
# 50. The tickets' headers on every path (21 Nov., c7: garde-repousse-docs landed through slot 2 with a ticket in closed/
# whose État said « ouvert », and master went red at check_tickets): a lot judged in slot 2, and a Rust lot in A, are
# gated like a docs train in A — returned with the ticket's name, master untouched.
h1=$(lot tp-a extension/rag3weaver/src/tpa.rs 'fn tpa() {}')
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B tp-b origin/master
tk quatre ouvert > "$D/author/docs/tickets/closed/quatre.md"; printf '#!/bin/bash\necho ok\n' > "$D/author/tools/poste/foo.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm tp-b && git -C "$D/author" push -q origin HEAD:tp-b; h2=$(git -C "$D/author" rev-parse HEAD)
P enqueue tp-a tp-a "$h1" rust some_witness e2e_code - - author-c > /dev/null; P enqueue tp-b tp-b "$h2" scripts - - - - author-c > /dev/null
echo VERT > "$D/outcomes.d/tp-a"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
( cd "$D/author" && git fetch -q origin && git checkout -q --detach origin/master && python3 extension/rag3weaver/scripts/check_tickets.py . > /dev/null 2>&1 ); mr=$?
on_master tp-a && ! on_master tp-b && [ "$mr" = 0 ] && grep -P '\ttp-b\t' "$D/pusher/log.tsv" | grep -q 'quatre' \
  && ok "créneau 2 : un ticket mal rangé rend le lot (nommé), master reste vert à check_tickets" \
  || ko "créneau 2 et ticket mal rangé : master $([ "$mr" = 0 ] && echo vert || echo ROUGE), tp-b $(on_master tp-b && echo poussé || echo gardé) ; $(grep -P '\ttp-b\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4 | cut -c1-120)"
P dequeue tp-b > /dev/null 2>&1
h=$(lot tp-r extension/rag3weaver/src/tpr.rs 'fn tpr() {}'); git -C "$D/author" checkout -q tp-r && tk cinq ouvert > "$D/author/docs/tickets/closed/cinq.md" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "tp-r ticket" && git -C "$D/author" push -q origin HEAD:tp-r; h=$(git -C "$D/author" rev-parse HEAD)
P enqueue tp-r tp-r "$h" rust some_witness e2e_code - - author-c > /dev/null; echo VERT > "$D/outcomes.d/tp-r"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
! on_master tp-r && grep -q "^rouge	tp-r	.*check_tickets" "$D/pusher/inbox/author-c.txt" && ok "un lot rust au ticket mal rangé : rendu par la garde des tickets, avant sa passe" || ko "lot rust au ticket mal rangé : $(on_master tp-r && echo poussé || echo gardé)"
P dequeue tp-r > /dev/null 2>&1
# 45. French identifiers (21 Nov., Lucie through c7): a warning at the deposit, never a refusal. A lot that adds a French
# function and a French route is deposited, and said to its author (output, log, inbox); one that adds only French
# comments is said nothing.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B fr-1 origin/master
printf '#!/bin/bash\nouvrir_un_dossier() {\n  curl -s "http://h/dossiers/x"\n  curl -s "/dossiers/x"\n}\n' > "$D/author/tools/poste/fr1.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm fr-1 && git -C "$D/author" push -q origin HEAD:fr-1; h=$(git -C "$D/author" rev-parse HEAD)
out=$(P enqueue fr-1 fr-1 "$h" scripts - - - - author-f 2>&1); rc=$?
[ $rc = 0 ] && echo "$out" | grep -q 'ouvrir_un_dossier' && echo "$out" | grep -q '/dossiers/x' \
  && grep -P '\tfr-1\tidentifiants français\t' "$D/pusher/log.tsv" | grep -q ouvrir_un_dossier \
  && grep -q "^avertissement	fr-1	.*ouvrir_un_dossier" "$D/pusher/inbox/author-f.txt" 2>/dev/null \
  && echo "$out" | tail -1 | grep -q '^déposé : fr-1' \
  && ok "identifiants français : le lot est déposé, et l'auteur averti (sortie, journal, boîte)" \
  || ko "identifiants français non dits ou lot refusé : rc $rc ; $(echo "$out" | tr '\n' ' ' | cut -c1-200) ; journal : $(grep -P '\tfr-1\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
git -C "$D/author" checkout -q -B fr-2 origin/master
printf '#!/bin/bash\n# ouvrir le dossier racine, puis fermer la tâche\necho ok  # retirer le dépôt\n' > "$D/author/tools/poste/fr2.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm fr-2 && git -C "$D/author" push -q origin HEAD:fr-2; h=$(git -C "$D/author" rev-parse HEAD)
out=$(P enqueue fr-2 fr-2 "$h" scripts - - - - author-f 2>&1)
! echo "$out" | grep -q avertissement && ! grep -qP '\tfr-2\tidentifiants français' "$D/pusher/log.tsv" \
  && ok "des commentaires français seuls : aucun avertissement" || ko "commentaires français signalés : $(echo "$out" | tr '\n' ' ' | cut -c1-200)"
P dequeue fr-1 > /dev/null 2>&1; P dequeue fr-2 > /dev/null 2>&1
# 46. A lot dequeued while its train runs (21 Nov., c7: arbre-diffs-des-vues, withdrawn at 10:07 during its pass, was
# pushed at 10:13). It is not pushed, whether it leaves during a scripts witness, a Rust pass or the guard; the log says
# « retiré pendant la passe, non poussé »; master does not move.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B dq-s origin/master
printf '#!/bin/bash\necho dq\n' > "$D/author/tools/poste/dq.sh"
printf '#!/bin/bash\nbash %q dequeue dq-s > /dev/null\n' "$PUSHER" > "$D/author/tools/poste/test_dq.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm dq-s && git -C "$D/author" push -q origin HEAD:dq-s; h=$(git -C "$D/author" rev-parse HEAD)
P enqueue dq-s dq-s "$h" scripts - - - - author-d > /dev/null; m0=$(master)
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(master)" = "$m0" ] && grep -P '\tdq-s\t' "$D/pusher/log.tsv" | grep -q 'retiré pendant la passe, non poussé' \
  && ok "un lot de scripts retiré pendant son témoin : non poussé, dit au journal" \
  || ko "lot de scripts retiré pendant son témoin : master $([ "$(master)" = "$m0" ] && echo immobile || echo BOUGÉ) ; $(grep -P '\tdq-s\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
h=$(lot dq-r extension/rag3weaver/src/dqr.rs 'fn dqr() {}')
P enqueue dq-r dq-r "$h" rust some_witness e2e_code - - author-d > /dev/null; echo VERT > "$D/outcomes.d/dq-r"; m0=$(master)
printf 'bash %q dequeue dq-r > /dev/null\n' "$PUSHER" > "$D/pass-hook"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(master)" = "$m0" ] && grep -P '\tdq-r\t' "$D/pusher/log.tsv" | grep -q 'retiré pendant la passe, non poussé' \
  && ok "un lot rust retiré pendant sa passe : train arrêté avant la garde, non poussé" \
  || ko "lot rust retiré pendant sa passe : master $([ "$(master)" = "$m0" ] && echo immobile || echo BOUGÉ) ; $(grep -P '\tdq-r\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
rm -f "$D/pass-hook"
h=$(lot dq-g extension/rag3weaver/src/dqg.rs 'fn dqg() {}')
P enqueue dq-g dq-g "$h" rust some_witness e2e_code - - author-d > /dev/null; echo VERT > "$D/outcomes.d/dq-g"; m0=$(master)
printf 'bash %q dequeue dq-g > /dev/null\n' "$PUSHER" > "$D/guard-hook"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(master)" = "$m0" ] && grep -P '\tdq-g\t' "$D/pusher/log.tsv" | grep -q 'retiré pendant la passe, non poussé' \
  && ! grep -q "^rouge	dq-g" "$D/pusher/inbox/author-d.txt" 2>/dev/null \
  && ok "un lot rust retiré pendant la garde : la garde ne pousse pas, et rien n'est rendu rouge" \
  || ko "lot rust retiré pendant la garde : master $([ "$(master)" = "$m0" ] && echo immobile || echo BOUGÉ) ; $(grep -P '\tdq-g\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
rm -f "$D/guard-hook"
# 47. A verdict touches only the entry its train took (21 Nov., c7: e2e-equipier-faux-modele, taken at 11:20:19, dequeued
# at 11:20:39 and deposited again under the same id with another witness suite at 11:20:54; the old train went red at
# 11:21:22, and its red removed the new entry). Dequeued and deposited again during the pass: a red end leaves the new
# entry queued; a green end does not push the old train, and leaves the new entry queued too.
for fin in ROUGE VERT; do
  id=eq-$fin; h=$(lot "$id" extension/rag3weaver/src/$id.rs "fn eq_$fin() {}")
  P enqueue "$id" "$id" "$h" rust some_witness e2e_code - - author-e > /dev/null
  [ $fin = ROUGE ] && echo "ROUGE témoin" > "$D/outcomes.d/$id" || echo VERT > "$D/outcomes.d/$id"; m0=$(master)
  printf 'bash %q dequeue %s > /dev/null; bash %q enqueue %s %s %s rust some_witness e2e_code_sync - - author-e > /dev/null\n' "$PUSHER" "$id" "$PUSHER" "$id" "$id" "$h" > "$D/pass-hook"
  PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
  nouvelle=$(grep -v '^#' "$D/pusher/queue.tsv" | awk -F'\t' -v id="$id" '$1 == id {print $6}')
  [ "$nouvelle" = e2e_code_sync ] && [ "$(master)" = "$m0" ] \
    && ok "retiré puis redéposé pendant la passe, fin $fin de l'ancien train : le redépôt reste en file, rien de poussé" \
    || ko "redépôt pendant la passe, fin $fin : entrée en file « ${nouvelle:-aucune} », master $([ "$(master)" = "$m0" ] && echo immobile || echo BOUGÉ) ; $(grep -P "\t$id\t" "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
  rm -f "$D/pass-hook"; P dequeue "$id" > /dev/null 2>&1
done
# 48. The relayed push lock unreachable (21 Nov., embarquement by c7: emb-reuse-by-hash, replayed green at 15:40 while the
# tablet rebooted; `poste push` could not reach the lock on the tablet, « ssh muet ou refusé », and the lot was returned
# red with an empty reason). An unreachable lock is not the lot's defect: the pusher waits for it (up to
# PUSHER_LOCK_WAIT seconds), then pushes the same train without a second pass; still unreachable, the lot stays at the
# head of the queue, « verrou injoignable » in the log, never red.
export POSTE_RELAY_DOWN=$D/relay-down PUSHER_LOCK_WAIT=6 PUSHER_LOCK_POLL=1
h=$(lot vi-1 extension/rag3weaver/src/vi1.rs 'fn vi1() {}')
P enqueue vi-1 vi-1 "$h" rust some_witness e2e_code - - author-v > /dev/null; echo VERT > "$D/outcomes.d/vi-1"
touch "$POSTE_RELAY_DOWN"; ( sleep 3; rm -f "$POSTE_RELAY_DOWN" ) & n0=$(calls "$D/pass_calls")
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; wait
on_master vi-1 && [ "$(calls "$D/pass_calls")" = $((n0 + 1)) ] && grep -P '\tvi-1\t' "$D/pusher/log.tsv" | grep -q 'verrou injoignable' \
  && ! grep -q "^rouge	vi-1" "$D/pusher/inbox/author-v.txt" 2>/dev/null \
  && ok "verrou de push injoignable puis revenu : le même train poussé, sans seconde passe ni rouge" \
  || ko "verrou injoignable puis revenu : $(on_master vi-1 && echo poussé || echo 'pas poussé'), passes $(( $(calls "$D/pass_calls") - n0 )) ; $(grep -P '\tvi-1\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
h=$(lot vi-2 extension/rag3weaver/src/vi2.rs 'fn vi2() {}')
P enqueue vi-2 vi-2 "$h" rust some_witness e2e_code - - author-v > /dev/null; echo VERT > "$D/outcomes.d/vi-2"
touch "$POSTE_RELAY_DOWN"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
! on_master vi-2 && grep -v '^#' "$D/pusher/queue.tsv" | head -1 | cut -f1 | grep -qx vi-2 && grep -P '\tvi-2\t' "$D/pusher/log.tsv" | grep -q 'verrou injoignable' \
  && ! grep -q "^rouge	vi-2" "$D/pusher/inbox/author-v.txt" 2>/dev/null \
  && ok "verrou de push toujours injoignable : rien de poussé, le lot reste en tête, jamais rouge" \
  || ko "verrou toujours injoignable : $(on_master vi-2 && echo POUSSÉ || echo 'pas poussé'), tête de file $(grep -v '^#' "$D/pusher/queue.tsv" | head -1 | cut -f1) ; $(grep -P '\tvi-2\t' "$D/pusher/log.tsv" | cut -f3 | paste -sd,)"
rm -f "$POSTE_RELAY_DOWN"; P dequeue vi-2 > /dev/null 2>&1; unset POSTE_RELAY_DOWN PUSHER_LOCK_WAIT PUSHER_LOCK_POLL
# 49. Two deposits of the same id at the same moment (22 Nov., 01:32: tty and G deposited user-token-2 twelve seconds
# apart, and the queue held it twice). The id check is made under the queue's lock, with the write: one line, never two.
h=$(lot dup-1 docs/dup1.md '# dup')
for i in 1 2 3 4 5 6; do ( P enqueue dup-1 dup-1 "$h" docs - - - - author-a > /dev/null 2>&1 ) & done; wait
n=$(grep -v '^#' "$D/pusher/queue.tsv" | awk -F'\t' '$1 == "dup-1"' | wc -l)
[ "$n" = 1 ] && ok "six dépôts simultanés du même id : une seule ligne en file" || ko "six dépôts simultanés du même id : $n lignes en file"
P dequeue dup-1 > /dev/null 2>&1
# 50. Two slots and trains of two (22 Nov., c7: the queue waits 30 min in median with trains of one; every two-slot
# case above runs with PUSHER_TRAIN_MAX=1). (a) Four Rust lots, all green: A (two lots) and B (the next two, reposed
# on A in the second worktree) replay at the same time, and all four land in one step.
for x in ta tb tc td; do eval "h_$x=\$(lot t2$x extension/rag3weaver/src/t2$x.rs 'fn t2$x() {}')"; done
for x in ta tb tc td; do eval "P enqueue t2$x t2$x \"\$h_$x\" rust some_witness e2e_code - - author-c > /dev/null"; done
echo VERT > "$D/outcomes.d/t2ta"; echo VERT > "$D/outcomes.d/t2tc"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=2 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
wb=$(awk '$2 ~ /-t2tc\+1$/ && $3 == "start" {print $1}' "$D/pass_times")
on_master t2ta && on_master t2tb && on_master t2tc && on_master t2td && [ "$wb" = wt2 ] \
  && ok "deux créneaux, trains de deux : A et B rejoués ensemble, les quatre lots poussés en un pas" \
  || ko "deux créneaux, trains de deux : $(for x in ta tb tc td; do on_master t2$x && printf 'poussé ' || printf 'PAS-poussé '; done) B dans « $wb »"
# (b) The second lot of A red: A bisected, its green prefix (the first lot) pushed; the second, the only possible cause,
# returned red to its author in the same step with the train's red (24 Nov. 2026, c7: ed-lot-judge, the second of a
# red train of two whose first landed green alone, was taken again at the same head at 04:52), never replayed alone.
# B, speculative on the whole of A, thrown away and never returned; next step: B replayed and pushed.
for x in ua ub uc ud; do eval "h_$x=\$(lot t2$x extension/rag3weaver/src/t2$x.rs 'fn t2$x() {}')"; done
for x in ua ub uc ud; do eval "P enqueue t2$x t2$x \"\$h_$x\" rust some_witness e2e_code - - author-c > /dev/null"; done
# The train's own pass reads outcomes.d/t2ua; the bisection's pass (t2ua alone) reads the queue.
echo "ROUGE e2e_code" > "$D/outcomes.d/t2ua"; echo VERT > "$D/outcomes.d/t2uc"; printf 'VERT\n' > "$D/outcomes"
c0=$(calls "$D/pass_calls")
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=2 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
on_master t2ua && ! on_master t2ub && ! on_master t2uc && ! grep -q "^t2ub	" "$D/pusher/queue.tsv" && grep -q "^t2uc	" "$D/pusher/queue.tsv" \
  && grep -q "^rouge	t2ub	" "$D/pusher/inbox/author-c.txt" && ! grep -q "^rouge	t2u[acd]	" "$D/pusher/inbox/author-c.txt" \
  && ok "train de deux rouge, le premier vert seul : le premier poussé, le second rendu rouge au même pas, B jeté sans être rendu" \
  || ko "train de deux rouge : $(for x in ua ub uc ud; do on_master t2$x && printf "t2$x:poussé " || printf "t2$x:non "; done); en file : $(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | paste -sd' ') ; rendus : $(grep -o '^rouge	t2u[a-d]' "$D/pusher/inbox/author-c.txt" | cut -f2 | paste -sd' ')"
grep "^rouge	t2ub	" "$D/pusher/inbox/author-c.txt" | grep -q 'seul' && ok "le rendu du second dit la déduction (le premier rejoué seul est vert)" || ko "le rendu du second ne dit pas la déduction : $(grep "^rouge	t2ub	" "$D/pusher/inbox/author-c.txt" | cut -f3- | cut -c1-120)"
for i in 1 2 3; do echo VERT >> "$D/outcomes"; done
on_master t2uc || PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=2 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
on_master t2uc && on_master t2ud && ! grep -q "^rouge	t2u[cd]	" "$D/pusher/inbox/author-c.txt" \
  && ok "train de deux rouge, suite : B rejoué et poussé, jamais rendu" \
  || ko "train de deux rouge, suite : $(for x in uc ud; do on_master t2$x && printf "t2$x:poussé " || printf "t2$x:non "; done)"
: > "$D/outcomes"; rm -f "$D"/outcomes.d/t2u*
# 51. A commit message says the fact, never a session nor an AI tool (23 Nov. 2026, c7 by Lucie's rule: 204 messages of
# 1 272 named sessions, two named an AI tool). At the deposit: a warning until PUSHER_COMMIT_NAMES_REFUSE_FROM (the 24th),
# a refusal from then on. A clean message is said nothing.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B cn-1 origin/master
echo cn1 > "$D/author/tools/poste/cn1.txt"; git -C "$D/author" add -A && git -C "$D/author" commit -qm "fix(poste): a thing done (asked by c7, guet de G)"
git -C "$D/author" push -q origin HEAD:cn-1; h=$(git -C "$D/author" rev-parse HEAD)
out=$(PUSHER_COMMIT_NAMES_REFUSE_FROM=2099-01-01 P enqueue cn-1 cn-1 "$h" scripts - - - - author-n 2>&1); rc=$?
[ $rc = 0 ] && echo "$out" | grep -q 'nom de session' && echo "$out" | tail -1 | grep -q '^déposé : cn-1' \
  && grep -q "^avertissement	cn-1	.*nom de session" "$D/pusher/inbox/author-n.txt" 2>/dev/null \
  && ok "message de commit qui nomme une session : déposé, l'auteur averti (sortie, boîte)" \
  || ko "message qui nomme une session, avant le refus : rc $rc ; $(echo "$out" | tr '\n' ' ' | cut -c1-200)"
P dequeue cn-1 > /dev/null 2>&1
out=$(PUSHER_COMMIT_NAMES_REFUSE_FROM=2000-01-01 P enqueue cn-1 cn-1 "$h" scripts - - - - author-n 2>&1); rc=$?
[ $rc != 0 ] && echo "$out" | grep -q 'nom de session' && ! grep -q "^cn-1	" "$D/pusher/queue.tsv" \
  && ok "message de commit qui nomme une session, après la date : refusé, dit" \
  || ko "message qui nomme une session, après la date : rc $rc, en file ? $(grep -c "^cn-1	" "$D/pusher/queue.tsv")"
git -C "$D/author" checkout -q -B cn-2 origin/master
echo cn2 > "$D/author/tools/poste/cn2.txt"; git -C "$D/author" add -A && git -C "$D/author" commit -qm "fix(poste): the queue keeps its order under the lock"
git -C "$D/author" push -q origin HEAD:cn-2; h=$(git -C "$D/author" rev-parse HEAD)
out=$(PUSHER_COMMIT_NAMES_REFUSE_FROM=2000-01-01 P enqueue cn-2 cn-2 "$h" scripts - - - - author-n 2>&1); rc=$?
[ $rc = 0 ] && ! echo "$out" | grep -q 'nom de session' && ok "message de commit propre : rien de dit, déposé" || ko "message propre : rc $rc ; $(echo "$out" | tr '\n' ' ' | cut -c1-160)"
P dequeue cn-2 > /dev/null 2>&1
# 51 (suite). The scope of a title is not read (docs(rag3weaver-archi), docs(orchestration) are folders, allowed); a bare
# « generated » is an ordinary word; and a message that lends a gesture to Lucie is not detectable by a pattern (each
# session quotes only her real words) : all three deposited, said nothing.
for m in "docs(rag3weaver-archi): the page of the night" "docs(orchestration): the report of the 22nd" "fix(ir): the generated code keeps its order" "fix(poste): as Lucie asked, the lock is kept"; do
  git -C "$D/author" checkout -q -B cn-3 origin/master
  echo "$m" > "$D/author/tools/poste/cn3.txt"; git -C "$D/author" add -A && git -C "$D/author" commit -qm "$m"
  git -C "$D/author" push -q -f origin HEAD:cn-3 2>/dev/null; h=$(git -C "$D/author" rev-parse HEAD)
  out=$(PUSHER_COMMIT_NAMES_REFUSE_FROM=2000-01-01 P enqueue cn-3 cn-3 "$h" scripts - - - - author-n 2>&1); rc=$?
  [ $rc = 0 ] && ! echo "$out" | grep -q 'nom de session' && ok "message « $m » : déposé, rien de dit" || ko "message « $m » : rc $rc ; $(echo "$out" | tr '\n' ' ' | cut -c1-160)"
  P dequeue cn-3 > /dev/null 2>&1
done
# 52. A docs lot passes while a Rust train replays (23 Nov. 2026, c7: docs lots of a few seconds waited an hour behind
# Rust trains). Deposited during the Rust pass, it is reposed on master in the docs worktree and pushed before the pass
# ends; the Rust train then lands on the master that moved by docs only, without a second replay.
h=$(lot dl-r extension/rag3weaver/src/dlr.rs 'fn dlr() {}')
P enqueue dl-r dl-r "$h" rust some_witness e2e_code - - author-l > /dev/null; echo VERT > "$D/outcomes.d/dl-r"
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B dl-d origin/master
mkdir -p "$D/author/docs/essai"; echo "une page" > "$D/author/docs/essai/dl-d.md"
git -C "$D/author" add -A && git -C "$D/author" commit -qm dl-d && git -C "$D/author" push -q origin HEAD:dl-d; hd=$(git -C "$D/author" rev-parse HEAD)
cat > "$D/pass-hook" <<HOOK
bash $(printf %q "$PUSHER") enqueue dl-d dl-d $hd docs - - - - author-l > /dev/null 2>&1
for i in \$(seq 1 40); do grep -qP '\tdl-d\tpoussé' "$D/pusher/log.tsv" && { echo vu > "$D/dl-vu"; break; }; sleep 1; done
HOOK
calls0=$(calls "$D/pass_calls")
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ -s "$D/dl-vu" ] && on_master dl-d && on_master dl-r && [ "$(calls "$D/pass_calls")" = $((calls0 + 1)) ] \
  && ok "un lot de docs déposé pendant un train rust : poussé avant la fin de la passe, le train poussé ensuite sans seconde passe" \
  || ko "docs pendant un train rust : vu pendant la passe ? $([ -s "$D/dl-vu" ] && echo oui || echo NON) ; docs $(on_master dl-d && echo poussé || echo 'pas poussé'), rust $(on_master dl-r && echo poussé || echo 'pas poussé'), passes $(( $(calls "$D/pass_calls") - calls0 ))"
rm -f "$D/pass-hook" "$D/dl-vu"; P dequeue dl-d > /dev/null 2>&1
# 52 (suite). With a train B in the second slot, the docs lane stays closed (23 Nov., c7): a docs lot landing would
# make the guard repose A, and B, speculative on A's head, would be thrown away (a replay of 20 to 60 min). The docs
# lot waits for the next step; A and B land.
h1=$(lot dm-a extension/rag3weaver/src/dma.rs 'fn dma() {}'); h2=$(lot dm-b extension/rag3weaver/src/dmb.rs 'fn dmb() {}')
P enqueue dm-a dm-a "$h1" rust some_witness e2e_code - - author-l > /dev/null; P enqueue dm-b dm-b "$h2" rust some_witness e2e_code - - author-l > /dev/null
echo VERT > "$D/outcomes.d/dm-a"; echo VERT > "$D/outcomes.d/dm-b"
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B dm-d origin/master
mkdir -p "$D/author/docs/essai"; echo "une autre page" > "$D/author/docs/essai/dm-d.md"
git -C "$D/author" add -A && git -C "$D/author" commit -qm dm-d && git -C "$D/author" push -q origin HEAD:dm-d; hd=$(git -C "$D/author" rev-parse HEAD)
cat > "$D/pass-hook" <<HOOK
bash $(printf %q "$PUSHER") enqueue dm-d dm-d $hd docs - - - - author-l > /dev/null 2>&1
for i in \$(seq 1 8); do grep -qP '\tdm-d\tpoussé' "$D/pusher/log.tsv" && { echo vu > "$D/dm-vu"; break; }; sleep 1; done
HOOK
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
[ ! -s "$D/dm-vu" ] && on_master dm-a && on_master dm-b && grep -q "^dm-d	" "$D/pusher/queue.tsv" \
  && ok "un train B au créneau 2 : la voie des docs fermée, le lot de docs attend le pas suivant, A et B poussés" \
  || ko "docs avec un train B : poussé pendant la passe ? $([ -s "$D/dm-vu" ] && echo OUI || echo non) ; A $(on_master dm-a && echo poussé || echo non), B $(on_master dm-b && echo poussé || echo non)"
rm -f "$D/pass-hook" "$D/dm-vu"; P dequeue dm-d > /dev/null 2>&1
# 53. Two lots that each add a `#[path = "…"] mod x;` at the same place of a tests/*.rs (24 Nov. 2026, c7 after
# mémoire: half a dozen reposes in a day, each lot with its own witness file): the repose merges them by union, sorted,
# and both land in one train; the replay of the suite still judges.
m0=$(master); seed=$(git -C "$D/author" show "$m0:extension/rag3weaver/tests/e2e_code.rs")
h1=$(FROM=$m0 lot decl-a extension/rag3weaver/tests/e2e_code.rs "#[path = \"e2e/beta.rs\"]
mod beta;
$seed"); h2=$(FROM=$m0 lot decl-b extension/rag3weaver/tests/e2e_code.rs "/// The alpha witnesses.
#[path = \"e2e/alpha.rs\"]
mod alpha;
$seed")
printf 'VERT\nVERT\nVERT\n' >> "$D/outcomes"
P enqueue decl-a decl-a "$h1" rust some_witness e2e_code - - author-a > /dev/null 2>&1
P enqueue decl-b decl-b "$h2" rust some_witness e2e_code - - author-a > /dev/null 2>&1
P step > /dev/null 2>&1; P step > /dev/null 2>&1
f=$(git -C "$D/author" fetch -q origin && git -C "$D/author" show origin/master:extension/rag3weaver/tests/e2e_code.rs)
a=$(printf '%s\n' "$f" | grep -n '^mod alpha;' | cut -d: -f1); b=$(printf '%s\n' "$f" | grep -n '^mod beta;' | cut -d: -f1)
on_master decl-a && on_master decl-b && [ -n "$a" ] && [ -n "$b" ] && [ "$a" -lt "$b" ] && printf '%s\n' "$f" | grep -q '^/// The alpha witnesses.$' \
  && ok "deux déclarations de module au même endroit d'un tests/*.rs : union triée, les deux lots poussés" \
  || ko "déclarations de tests : decl-a $(on_master decl-a && echo poussé || echo non), decl-b $(on_master decl-b && echo poussé || echo non), alpha ligne ${a:-absente}, beta ligne ${b:-absente}"
P dequeue decl-a > /dev/null 2>&1; P dequeue decl-b > /dev/null 2>&1; : > "$D/outcomes"
# 54. Slot 2 says why it leaves (24 Nov. 2026, c7: at 01:19:27 and 01:36:58 slot 2 was thrown, « rouge d'environnement,
# rien de jugé », with no repose and no pass; two exits of spec_run wrote their code without a line). The origin refuses
# the push of B's reposed branch: the line « créneau 2 jeté » names that push and git's message.
for x in sa sb; do eval "h_$x=\$(lot s2$x extension/rag3weaver/src/s2$x.rs 'fn s2$x() {}')"; done
for x in sa sb; do eval "P enqueue s2$x s2$x \"\$h_$x\" rust some_witness e2e_code - - author-c > /dev/null"; done
cat > "$D/origin.git/hooks/pre-receive" <<'HOOK'
#!/bin/bash
while read -r _ _ ref; do case "$ref" in refs/heads/pusher/*-s2sb) echo "refusé par le témoin : $ref" >&2; exit 1 ;; esac; done
exit 0
HOOK
chmod +x "$D/origin.git/hooks/pre-receive"
echo VERT > "$D/outcomes.d/s2sa"
PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=1 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
rm -f "$D/origin.git/hooks/pre-receive"
l=$(grep -P '\ts2sb\tcréneau 2 jeté\t' "$D/pusher/log.tsv" | head -1); grep -P '\ts2sb\t' "$D/pusher/log.tsv" | cut -f3,4 | sed "s/^/       /"
nj=$(grep -cP '\ts2sb\tcréneau 2 jeté\t' "$D/pusher/log.tsv")
[ "$nj" = 1 ] && printf '%s' "$l" | grep -q 'push' && printf '%s' "$l" | grep -q 'refusé par le témoin' \
  && ok "créneau 2 : un push de la branche de B refusé se dit, avec le message de git" \
  || ko "créneau 2 : la sortie ne dit pas sa raison, ou la dit $nj fois (« ${l##*	} »)"
P dequeue s2sa > /dev/null 2>&1; P dequeue s2sb > /dev/null 2>&1; : > "$D/outcomes"; rm -f "$D"/outcomes.d/s2*
# 55. The cache copy alone (24 Nov. 2026, 02:08: the recopy installed and judged ~/.cache/rag3weaver-build/pusher.sh
# before the union's driver was copied next to it; the witness went red against the copy and the queue paused). A copy
# of the pusher with no driver beside it takes the driver of its worktree: the two declarations still land together.
mkdir -p "$D/alone" && cp "$PUSHER" "$D/alone/pusher.sh"
m0=$(master); seed=$(git -C "$D/author" show "$m0:extension/rag3weaver/tests/e2e_code.rs")
h1=$(FROM=$m0 lot dcl-c extension/rag3weaver/tests/e2e_code.rs "#[path = \"e2e/delta.rs\"]
mod delta;
$seed"); h2=$(FROM=$m0 lot dcl-d extension/rag3weaver/tests/e2e_code.rs "#[path = \"e2e/gamma.rs\"]
mod gamma;
$seed")
printf 'VERT\nVERT\nVERT\n' >> "$D/outcomes"
A() { bash "$D/alone/pusher.sh" "$@"; }
A enqueue dcl-c dcl-c "$h1" rust some_witness e2e_code - - author-a > /dev/null 2>&1
A enqueue dcl-d dcl-d "$h2" rust some_witness e2e_code - - author-a > /dev/null 2>&1
A step > /dev/null 2>&1; A step > /dev/null 2>&1
f=$(git -C "$D/author" fetch -q origin && git -C "$D/author" show origin/master:extension/rag3weaver/tests/e2e_code.rs)
on_master dcl-c && on_master dcl-d && printf '%s\n' "$f" | grep -q '^mod delta;' && printf '%s\n' "$f" | grep -q '^mod gamma;' \
  && ok "une copie du pousseur sans son pilote à côté prend celui de son worktree : l'union tient" \
  || ko "copie seule du pousseur : dcl-c $(on_master dcl-c && echo poussé || echo non), dcl-d $(on_master dcl-d && echo poussé || echo non)"
P dequeue dcl-c > /dev/null 2>&1; P dequeue dcl-d > /dev/null 2>&1; : > "$D/outcomes"
# 56. The lot judge at the deposit (24 Nov. 2026, Lucie: a report of what breaks the repository's rules; c7: an opinion,
# never a refusal, once per diff). A fake backend counts its calls. A first deposit calls it once: the opinion in the
# log and in the author's inbox; the same diff deposited under another id is served again without a call; the daily cap
# stops a call; and without PUSHER_JUDGE=1 nothing is judged.
cat > "$D/fake-judge.sh" <<'FJ'
#!/bin/bash
echo x >> "$JUDGE_CALLS"; cat > "$JUDGE_INPUT"
printf '%s\n' '{"ok":true,"result":{"model":{"findings":[{"rule":"identifier_not_english","file":"a.rs","line":1,"excerpt":"let x","severity":"low","why":"w"}],"summary":"s"}}}' '{"ok":true,"result":{"closed":true}}'
FJ
chmod +x "$D/fake-judge.sh"; : > "$D/judge-calls"; echo '{}' > "$D/fake-manifest.json"
J1() { JUDGE_CALLS="$D/judge-calls" JUDGE_INPUT="$D/judge-input" PUSHER_JUDGE=1 PUSHER_JUDGE_SYNC=1 PUSHER_JUDGE_CMD="$D/fake-judge.sh" PUSHER_JUDGE_MANIFEST="$D/fake-manifest.json" "$@"; }
m0=$(master)
h1=$(FROM=$m0 lot jg-1 extension/rag3weaver/src/jg.rs 'fn jg() {}'); J1 P enqueue jg-1 jg-1 "$h1" rust some_witness e2e_code - - author-j > /dev/null 2>&1
h2=$(FROM=$m0 lot jg-2 extension/rag3weaver/src/jg.rs 'fn jg() {}'); J1 P enqueue jg-2 jg-2 "$h2" rust some_witness e2e_code - - author-j > /dev/null 2>&1
h3=$(FROM=$m0 lot jg-3 extension/rag3weaver/src/jg3.rs 'fn jg3() {}'); PUSHER_JUDGE_MAX_PER_DAY=1 J1 P enqueue jg-3 jg-3 "$h3" rust some_witness e2e_code - - author-j > /dev/null 2>&1
h4=$(FROM=$m0 lot jg-4 extension/rag3weaver/src/jg4.rs 'fn jg4() {}'); P enqueue jg-4 jg-4 "$h4" rust some_witness e2e_code - - author-j > /dev/null 2>&1
jl() { grep -P "\t$1\tjuge\t" "$D/pusher/log.tsv" | tail -1 | cut -f4; }
calls=$(wc -l < "$D/judge-calls")
[ "$calls" = 1 ] && jl jg-1 | grep -q '^1 constat ' && grep -q '^juge	jg-1	1 constat' "$D/pusher/inbox/author-j.txt" \
  && grep -q 'fn jg() {}' "$D/judge-input" \
  && ok "juge des lots : un appel au dépôt, l'avis au journal et à l'auteur, le diff donné au juge" \
  || ko "juge des lots, premier dépôt : $calls appel(s), journal « $(jl jg-1) »"
jl jg-2 | grep -q '^avis repris (1 constat)' && ok "juge des lots : le même diff sous un autre id, avis repris sans appel" \
  || ko "juge des lots, même diff : « $(jl jg-2) », $calls appel(s)"
jl jg-3 | grep -q '^plafond du jour atteint' && ok "juge des lots : le plafond du jour arrête l'appel, et le dit" || ko "juge des lots, plafond : « $(jl jg-3) »"
[ -z "$(jl jg-4)" ] && ok "juge des lots : éteint sans PUSHER_JUDGE=1" || ko "juge des lots allumé par défaut : « $(jl jg-4) »"
for x in 1 2 3 4; do P dequeue jg-$x > /dev/null 2>&1; done
# 57. A bisection replays no lot that left the queue (24 Nov. 2026, c7: ed-lot-judge, dequeued at 04:53:33 while its
# train of two was replaying, was reposed alone at 05:05:53 by the bisection, a second pass of 13 min on a lot nobody
# waited for). The train red, its first lot dequeued during the pass: the remaining lot is replayed alone and pushed;
# the departed lot is never replayed nor returned.
for x in wa wb; do eval "h_$x=\$(lot bq$x extension/rag3weaver/src/bq$x.rs 'fn bq$x() {}')"; done
for x in wa wb; do eval "P enqueue bq$x bq$x \"\$h_$x\" rust some_witness e2e_code - - author-q > /dev/null"; done
echo "bash $(printf %q "$PUSHER") dequeue bqwa > /dev/null 2>&1" > "$D/pass-hook"
echo "ROUGE e2e_code" > "$D/outcomes.d/bqwa"; printf 'VERT\n' > "$D/outcomes"
c0=$(calls "$D/pass_calls")
PASS_HOOK="$D/pass-hook" PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
c1=$(calls "$D/pass_calls"); replayed=$(tail -n +$((c0 + 1)) "$D/pass_calls" | grep -c -- '-bqwa ')
on_master bqwb && ! on_master bqwa && [ "$replayed" = 0 ] && ! grep -q "^rouge	bqwa	" "$D/pusher/inbox/author-q.txt" 2>/dev/null \
  && ok "bissection : un lot retiré pendant la passe n'est ni rejoué ni rendu, le lot restant rejoué seul et poussé" \
  || ko "bissection après un retrait : bqwb $(on_master bqwb && echo poussé || echo non), bqwa rejoué seul $replayed fois, rendu $(grep -c "^rouge	bqwa	" "$D/pusher/inbox/author-q.txt" 2>/dev/null) fois ($((c1 - c0)) passes)"
rm -f "$D/pass-hook"; P dequeue bqwb > /dev/null 2>&1; : > "$D/outcomes"; rm -f "$D"/outcomes.d/bq*
# 58. A step that waits for slot 2 says so (24 Nov. 2026, c7: no « pris » for ten minutes after a push, read as a halt;
# the step was waiting for B's pass). Each time a step settles B, the log says « attend la passe du créneau 2 » with B's
# lots (B's pass is made slow here, as it was at 05:36).
for x in wc wd we wf; do eval "h_$x=\$(lot w2$x extension/rag3weaver/src/w2$x.rs 'fn w2$x() {}')"; done
for x in wc wd we wf; do eval "P enqueue w2$x w2$x \"\$h_$x\" rust some_witness e2e_code - - author-c > /dev/null"; done
cat > "$D/hook-src" <<HK
if [ "\${PUSHER_WT_NAME:-}" = wt2 ]; then sleep 4; else ( sleep 0.3; cp "$D/hook-src" "$D/pass-hook" ) & fi
HK
cp "$D/hook-src" "$D/pass-hook"; echo VERT > "$D/outcomes.d/w2wc"; echo VERT > "$D/outcomes.d/w2we"
PASS_HOOK="$D/pass-hook" PUSHER_SLOTS=2 PUSHER_TRAIN_MAX=2 PUSHER_WT2_NAME=wt2 P step > /dev/null 2>&1
grep -P '\tattend la passe du créneau 2\t' "$D/pusher/log.tsv" | tail -1 | grep -q 'w2we' \
  && ok "un pas qui attend la passe du créneau 2 le dit, avec ses lots" \
  || ko "un pas qui attend le créneau 2 ne le dit pas (« $(grep -P '\tattend la passe' "$D/pusher/log.tsv" | tail -1 | cut -f3-) »)"
rm -f "$D/pass-hook" "$D/hook-src"; for x in wc wd we wf; do P dequeue w2$x > /dev/null 2>&1; done; : > "$D/outcomes"; rm -f "$D"/outcomes.d/w2*

# 60. The deposit refuses a witness that is not a test function of the lot's head, or declared in the wrong suite
# (1 Dec. 2026, ticket 2026-12-01-le-pousseur-accepte-un-temoin-qui-n-est-pas-un-test: two lots refused after an hour of
# pass for their declaration alone). A module named as a witness is refused with its tests; a lib test declared in
# the suite « navigateur » is refused; a function that is not a test is refused; a right declaration passes.
FROM= hm=$(lot wt-mod extension/rag3weaver/src/hive_layout_tests.rs '#[test] fn the_layout_holds() {}
#[test] fn the_layout_breaks_nothing() {}')
git -C "$D/author" checkout -q wt-mod && printf '\n#[path = "hive_layout_tests.rs"]\nmod hive_layout_tests;\n' >> "$D/author/extension/rag3weaver/src/lib.rs" \
  && git -C "$D/author" commit -qam "wt-mod declares its module" && git -C "$D/author" push -q origin HEAD:wt-mod && hm=$(git -C "$D/author" rev-parse HEAD)
out=$(P enqueue wt-mod wt-mod "$hm" rust hive_layout_tests lib - - author-c 2>&1) && { ko "un module accepté comme témoin"; P dequeue wt-mod > /dev/null 2>&1; } \
  || { echo "$out" | grep -q 'module' && echo "$out" | grep -q 'the_layout_holds' && ok "un module refusé comme témoin, ses tests nommés" || ko "un module refusé sans le dire : $out"; }
out=$(P enqueue wt-nav wt-mod "$hm" rust some_lib_test navigateur - - author-c 2>&1) && { ko "un test de lib accepté en suite navigateur"; P dequeue wt-nav > /dev/null 2>&1; } \
  || { echo "$out" | grep -q 'lib' && ok "un test de lib déclaré en suite navigateur refusé" || ko "un test de lib en suite navigateur refusé sans le dire : $out"; }
out=$(P enqueue wt-fn wt-mod "$hm" rust main lib - - author-c 2>&1) && { ko "une fonction qui n'est pas un test acceptée comme témoin"; P dequeue wt-fn > /dev/null 2>&1; } \
  || { echo "$out" | grep -q 'test' && ok "une fonction qui n'est pas un test refusée comme témoin" || ko "une fonction refusée sans le dire : $out"; }
P enqueue wt-ok wt-mod "$hm" rust the_layout_holds lib - - author-c > /dev/null 2>&1 && ok "un test de lib déclaré en lib accepté" || ko "un témoin juste refusé"
P dequeue wt-ok > /dev/null 2>&1

# 61. A lot redone on a newer master by copying back an old version of what others posed is refused at the deposit,
# naming the files, the lines and the lots they came from (1 Dec. 2026, ticket
# 2026-11-30-un-lot-peut-effacer-en-silence-ce-que-d-autres-lots-ont-pose: a lot redone by git checkout <old head> --
# erased 82 lines landed by others; only a conflict of repose stopped it). A return declared by RETIRE=<lot> passes.
m0=$(master)
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B er-b "$m0" && mkdir -p "$D/author/docs" \
  && echo "le travail de B" > "$D/author/docs/er-b.md" && git -C "$D/author" add -A \
  && GIT_AUTHOR_DATE="@$(( $(date +%s) - 3600 )) +0100" git -C "$D/author" commit -qm "er-b : son travail, commencé avant A" \
  && eb=$(git -C "$D/author" rev-parse HEAD)
ha=$(FROM=$m0 lot er-a docs/er-partage.md "une ligne posée par A
une deuxième ligne posée par A")
P enqueue er-a er-a "$ha" docs - - - - author-a > /dev/null 2>&1; P step > /dev/null 2>&1
on_master er-a || ko "er-a n'a pas atterri (le décor du cas 61)"
# B redone on master after A: its own commit picked again (its author date kept), then the old version copied back.
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B er-b origin/master && git -C "$D/author" cherry-pick "$eb" > /dev/null \
  && git -C "$D/author" rm -q docs/er-partage.md && git -C "$D/author" commit -qm "er-b : l'ancienne version recopiée" \
  && git -C "$D/author" push -q -f origin HEAD:er-b && hb=$(git -C "$D/author" rev-parse HEAD)
out=$(P enqueue er-b er-b "$hb" docs - - - - author-b 2>&1) && { ko "un lot qui efface les lignes d'un autre lot accepté"; P dequeue er-b > /dev/null 2>&1; } \
  || { echo "$out" | grep -q 'er-partage.md' && echo "$out" | grep -q 'er-a' && ok "un lot qui efface les lignes d'un autre lot refusé, le fichier et le lot nommés" \
       || ko "un lot qui efface refusé sans nommer le fichier et le lot : $out"; }
RETIRE=er-a P enqueue er-b er-b "$hb" docs - - - - author-b > /dev/null 2>&1 && ok "un retour en arrière déclaré (RETIRE=er-a) accepté" || ko "un retour en arrière déclaré refusé"
P dequeue er-b > /dev/null 2>&1

# 62. Master red at check_tickets, and a chain of Rust lots parent → child → grandchild (29 Nov. 2026, ticket
# 2026-11-29-l-attente-sur-un-master-rouge-aux-tickets-met-un-enfant-devant-son-parent: the wait reordered the queue at
# each lot it held, the child listen-node-any-each went ahead of its parent, was reposed on master without it, met a
# conflict, and two descendants were returned « parent rouge »): after the docs lot that mends master, the three land in
# order, none returned.
( cd "$D/author" && git fetch -q origin && git checkout -q -B tk-red3 origin/master && tk cinq corrigé > docs/s/tickets/cinq.md && git add -A && git commit -qm "red tickets 3" && git push -q origin HEAD:master )
l1=$(lot ln-1 extension/rag3weaver/src/lignee.rs 'fn un() {}')
l2=$(FROM=ln-1 lot ln-2 extension/rag3weaver/src/lignee.rs 'fn un() {}
fn deux() {}')
l3=$(FROM=ln-2 lot ln-3 extension/rag3weaver/src/lignee.rs 'fn un() {}
fn deux() {}
fn trois() {}')
P enqueue ln-1 ln-1 "$l1" rust some_witness e2e_code - - author-c > /dev/null 2>&1
P enqueue ln-2 ln-2 "$l2" rust some_witness e2e_code - ln-1 author-c > /dev/null 2>&1
P enqueue ln-3 ln-3 "$l3" rust some_witness e2e_code - ln-2 author-c > /dev/null 2>&1
for i in 1 2 3; do echo VERT > "$D/outcomes.d/ln-$i"; done
for i in 1 2 3; do PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; done
# The wait's order: no lot of the chain ahead of its parent still in the queue.
order=$(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | grep '^ln-' | tr '\n' ' ')
[ "$order" = "ln-1 ln-2 ln-3 " ] && ok "master rouge aux tickets : l'attente garde la chaîne dans l'ordre (parent, enfant, petit-enfant)" || ko "l'attente a réordonné la chaîne : $order"
hm=$(lot tk-mend3 docs/s/tickets/cinq.md "$(tk cinq ouvert)"); P enqueue tk-mend3 tk-mend3 "$hm" docs - - - - author-a > /dev/null
for i in 1 2 3 4 5 6; do PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; done
on_master tk-mend3 && on_master ln-1 && on_master ln-2 && on_master ln-3 && ! grep -q "^rouge	ln-" "$D/pusher/inbox/author-c.txt" \
  && ok "après la réparation, la chaîne atterrit dans l'ordre, aucun lot rendu" \
  || ko "après la réparation : $(for x in tk-mend3 ln-1 ln-2 ln-3; do printf '%s %s, ' $x "$(on_master $x && echo poussé || echo absent)"; done)rendus : $(grep "^rouge	ln-" "$D/pusher/inbox/author-c.txt" | cut -f2,3 | tr '\n' ' ')"
rm -f "$D/outcomes.d/ln-1" "$D/outcomes.d/ln-2" "$D/outcomes.d/ln-3"

# 63. A Rust source whose name begins with test_ is not a witness script (30 Nov. 2026, ticket
# 2026-11-30-le-pousseur-joue-avec-bash-un-fichier-rust-dont-le-nom-commence-par-test: detect-changes-node returned
# « code : …/workspace_snapshot/test_support.rs », played with bash, « use: commande introuvable »): the lot lands, no
# witness script played; a lot that breaks a witness script test_*.sh is still returned.
h=$(lot ts-rs extension/rag3weaver/src/x/test_support.rs 'use std::fmt;
pub(crate) fn support() {}')
P enqueue ts-rs ts-rs "$h" rust some_witness e2e_code - - author-c > /dev/null 2>&1; echo VERT > "$D/outcomes.d/ts-rs"
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master ts-rs && ! grep -P '\tts-rs(\+[0-9])?\ttémoin\t.*test_support' "$D/pusher/log.tsv" > /dev/null \
  && ok "un source Rust test_support.rs n'est pas joué comme témoin, le lot atterrit" \
  || ko "test_support.rs : $(grep -P '\tts-rs(\+[0-9])?\t' "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ')"
rm -f "$D/outcomes.d/ts-rs"
h=$(lot ts-sh tools/poste/test_foo.sh '#!/bin/bash
exit 1')
P enqueue ts-sh ts-sh "$h" scripts - - - - author-a > /dev/null 2>&1
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
! on_master ts-sh && grep -q "^rouge	ts-sh	" "$D/pusher/inbox/author-a.txt" && ok "un lot qui casse un témoin test_*.sh est toujours rendu" || ko "un lot qui casse test_foo.sh : $(on_master ts-sh && echo poussé || echo 'non rendu')"
P dequeue ts-sh > /dev/null 2>&1

# 64. One step at a time (29 Nov. 2026, ticket
# 2026-11-29-un-rejeu-d-environnement-sur-un-arbre-identique-echoue-a-la-preuve-de-compilation: backend-tables taken at
# 21:25:41 and again at 21:27:02, two passes of the same lot in one target, the second « Fresh » behind the first's
# build lock and returned « pas de Checking »): a step whose predecessor still lives (its pid in step.pid, a pusher.sh
# process) takes nothing and says so once in the log; once that step is gone, the lot is taken.
h=$(lot one-step extension/rag3weaver/src/onestep.rs 'fn onestep() {}')
P enqueue one-step one-step "$h" rust some_witness e2e_code - - author-c > /dev/null 2>&1; echo VERT > "$D/outcomes.d/one-step"
bash -c 'sleep 120; :' pusher.sh & vivant=$!
echo "$vivant" > "$D/pusher/step.pid"; c0=$(calls "$D/pass_calls")
out=$(PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step 2>&1); PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(calls "$D/pass_calls")" = "$c0" ] && ! on_master one-step && ok "un pas vivant : le pas suivant ne prend aucun lot" || ko "un pas vivant : le lot a été pris ($out)"
[ "$(grep -cP '\tpousseur\tattend un pas vivant\t.*'"$vivant" "$D/pusher/log.tsv")" = 1 ] && ok "le journal dit une fois le pas vivant attendu" \
  || ko "le journal du pas vivant : $(grep -P '\tpousseur\t' "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ')"
kill "$vivant" 2> /dev/null; wait "$vivant" 2> /dev/null
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master one-step && [ ! -e "$D/pusher/step.pid" ] && ok "le pas vivant parti, le lot est pris et atterrit ; step.pid ôté à la fin du pas" \
  || ko "après le pas vivant : one-step $(on_master one-step && echo poussé || echo absent), step.pid $([ -e "$D/pusher/step.pid" ] && echo reste || echo ôté)"
rm -f "$D/outcomes.d/one-step"

# 65. The culprit by deduction only on a red reproduced (30 Nov. 2026, ticket
# 2026-12-01-la-deduction-du-coupable-accuse-un-lot-sur-un-rouge-instable: closed-vocabulary-at-ingest returned « seule
# cause » of a browser red, then landed green at the same head). A red train of two whose first lot is green alone:
# its failing test is rerun three times on the train's tree; red each time, the second lot is returned with the test
# named; green each time, or mixed, it stays in the queue for its own pass, and a mixed one joins the pusher's list of
# unstable tests, shown by its summary.
dd() { # dd <a> <b> <rerun outcomes…>: a red train of a and b on a browser test, a green alone, then the reruns
  local a=$1 b=$2 ha hb; shift 2
  ha=$(lot "$a" "extension/rag3weaver/src/$a.rs" 'fn a() {}'); hb=$(lot "$b" "extension/rag3weaver/src/$b.rs" 'fn b() {}')
  P enqueue "$a" "$a" "$ha" rust some_witness e2e_code - - author-c > /dev/null 2>&1 || ko "dépôt de $a refusé (décor du cas 65)"
  P enqueue "$b" "$b" "$hb" rust some_witness e2e_code - - author-c > /dev/null 2>&1 || ko "dépôt de $b refusé (décor du cas 65)"
  printf 'NAV:daemon_host::chat::a_bubble_%s\nVERT\nVERT\n' "$b" > "$D/outcomes"; printf '%s\n' "$@" > "$D/rerun_outcomes"; : > "$D/rerun_calls"
  PUSHER_IDLE=0 PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
}
dd dd-a dd-b VERT ROUGE VERT
[ "$(calls "$D/rerun_calls")" = 3 ] && grep -q "a_bubble_dd-b navigateur" "$D/rerun_calls" && ok "le test en échec du train rejoué trois fois, dans sa suite (navigateur)" || ko "rejeux du test en échec : $(cat "$D/rerun_calls" | tr '\n' ' ')"
on_master dd-a && ! grep -q "^rouge	dd-b	" "$D/pusher/inbox/author-c.txt" && grep -qP '\tdd-b\t.*instable \(1/2\)' "$D/pusher/log.tsv" \
  && ok "rouge mêlé (1 rouge, 2 verts) : le dernier lot n'est pas rendu, le journal dit « instable (1/2) »" \
  || ko "rouge mêlé : dd-a $(on_master dd-a && echo poussé || echo absent), dd-b $(grep -q "^rouge	dd-b	" "$D/pusher/inbox/author-c.txt" && echo rendu || echo 'non rendu') — $(grep -P '\tdd-b\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
P summary 2>&1 | grep -q 'a_bubble_dd-b' && ok "le résumé du pousseur liste le test instable" || ko "le résumé ne liste pas le test instable : $(P summary 2>&1 | tail -3 | tr '\n' ' ')"
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master dd-b && ok "le lot resté en file atterrit après sa propre passe" || ko "dd-b, resté en file : $(grep -P '\tdd-b\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
dd dd-c dd-d VERT VERT VERT
on_master dd-c && ! grep -q "^rouge	dd-d	" "$D/pusher/inbox/author-c.txt" && grep -qP '\tdd-d\t.*vert seul ×3' "$D/pusher/log.tsv" \
  && ok "vert à chaque rejeu : le dernier lot n'est pas rendu, « rouge instable dans le train, vert seul ×3 »" \
  || ko "vert ×3 : dd-d $(grep -q "^rouge	dd-d	" "$D/pusher/inbox/author-c.txt" && echo rendu || echo 'non rendu') — $(grep -P '\tdd-d\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
P dequeue dd-d > /dev/null 2>&1
dd dd-e dd-f ROUGE ROUGE ROUGE
on_master dd-e && ! on_master dd-f && grep "^rouge	dd-f	" "$D/pusher/inbox/author-c.txt" | grep "rouge à chaque rejeu" | grep -q "a_bubble_dd-f" \
  && ok "rouge à chaque rejeu : le dernier lot est rendu, le test nommé" \
  || ko "rouge ×3 : dd-f $(on_master dd-f && echo poussé || echo absent) — $(grep "^rouge	dd-f	" "$D/pusher/inbox/author-c.txt" | cut -f3- | cut -c1-300)"
: > "$D/outcomes"; : > "$D/rerun_outcomes"

# 66. A lone lot red on a test that is not its witness (1 Dec. 2026, 19:45: describe-highlights-budget, alone in its
# train, returned on daemon_host::hive_since_tests::since_your_last_visit…, an unstable browser witness green ×3 alone at
# 18:38): its failing tests are rerun three times on its tree. Red each time: returned, the test named. Green each time
# or mixed: it stays in the queue for a second pass (a mixed test joins unstable.tsv). A second red of the same head is
# returned without reruns.
ul() { # ul <id> <rerun outcomes…>: a lone Rust lot red on a browser test, then its reruns
  local id=$1 h; shift
  h=$(lot "$id" "extension/rag3weaver/src/$id.rs" 'fn l() {}')
  P enqueue "$id" "$id" "$h" rust some_witness e2e_code - - author-c > /dev/null 2>&1 || ko "dépôt de $id refusé (décor du cas 66)"
  printf 'NAV:daemon_host::hive::a_flaky_%s\n' "$id" > "$D/outcomes"; printf '%s\n' "$@" > "$D/rerun_outcomes"; : > "$D/rerun_calls"
  PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
}
ul ul-a VERT VERT VERT
[ "$(calls "$D/rerun_calls")" = 3 ] && ! grep -q "^rouge	ul-a	" "$D/pusher/inbox/author-c.txt" && ! on_master ul-a && grep -qP '\tul-a\treste en file\t.*vert seul ×3' "$D/pusher/log.tsv" \
  && ok "un lot seul rouge sur un témoin instable, vert ×3 seul : il reste en file" \
  || ko "lot seul, vert ×3 : $(calls "$D/rerun_calls") rejeux, $(grep -q "^rouge	ul-a	" "$D/pusher/inbox/author-c.txt" && echo rendu || echo 'non rendu') — $(grep -P '\tul-a\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
echo VERT > "$D/outcomes"; PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master ul-a && ok "sa seconde passe verte : il atterrit" || ko "ul-a après sa seconde passe : $(grep -P '\tul-a\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
ul ul-b ROUGE ROUGE ROUGE
! on_master ul-b && grep "^rouge	ul-b	" "$D/pusher/inbox/author-c.txt" | grep "rouge à chaque rejeu" | grep -q "a_flaky_ul-b" \
  && ok "un lot seul rouge ×3 aux rejeux : rendu, le test nommé" || ko "lot seul rouge ×3 : $(grep "^rouge	ul-b	" "$D/pusher/inbox/author-c.txt" | cut -f3- | cut -c1-200)"
ul ul-c VERT ROUGE VERT
! grep -q "^rouge	ul-c	" "$D/pusher/inbox/author-c.txt" && grep -q 'a_flaky_ul-c' "$D/pusher/unstable.tsv" 2>/dev/null \
  && ok "rejeux mêlés : il reste en file, le test entre dans unstable.tsv" || ko "lot seul, rejeux mêlés : $(grep -P '\tul-c\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
printf 'NAV:daemon_host::hive::a_flaky_ul-c\n' > "$D/outcomes"; : > "$D/rerun_calls"; PUSHER_IDLE=0 PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(calls "$D/rerun_calls")" = 0 ] && grep -q "^rouge	ul-c	" "$D/pusher/inbox/author-c.txt" \
  && ok "un second rouge de la même tête : rendu sans rejeu" || ko "second rouge de ul-c : $(calls "$D/rerun_calls") rejeux, $(grep -q "^rouge	ul-c	" "$D/pusher/inbox/author-c.txt" && echo rendu || echo 'non rendu')"
: > "$D/outcomes"; : > "$D/rerun_outcomes"
# 67. A conflict at the guard returns only the lots in conflict, and the docs lane waits for a train that changes the
# same file (1 Dec. 2026, 18:38, ticket 2026-12-01-un-conflit-a-la-garde-rend-tout-le-train: the train
# c7-vision-intentions+1, a docs lot and a Rust lot, was returned whole when the guard's rebase met the visions the
# docs lane had pushed during its pass; the Rust lot reposed cleanly on its own).
docs_lot() { # docs_lot <id> <file> <content>: a docs lot from master
  git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B "$1" origin/master
  mkdir -p "$D/author/$(dirname "$2")"; printf '%s\n' "$3" > "$D/author/$2"
  git -C "$D/author" add -A && git -C "$D/author" commit -qm "$1" && git -C "$D/author" push -q origin "HEAD:$1"
  git -C "$D/author" rev-parse HEAD
}
( cd "$D/author" && git fetch -q origin && git checkout -q -B gv-base origin/master && mkdir -p docs/visions \
  && printf 'une vision\n' > docs/visions/gv.md && printf 'une autre\n' > docs/visions/gw.md && git add -A && git commit -qm "gv base" && git push -q origin HEAD:master )
# The docs lane: a docs lot on the train's file waits for the end of the train.
hd=$(docs_lot gv-d docs/visions/gv.md 'la vision du train'); hr=$(lot gv-r extension/rag3weaver/src/gvr.rs 'fn gvr() {}')
ho=$(docs_lot gv-o docs/visions/gv.md 'une vision poussée à part')
P enqueue gv-d gv-d "$hd" docs - - - - author-v > /dev/null 2>&1; P enqueue gv-r gv-r "$hr" rust some_witness e2e_code - - author-v > /dev/null 2>&1
printf 'VERT\nVERT\n' > "$D/outcomes"
cat > "$D/pass-hook" <<HOOK
bash $(printf %q "$PUSHER") enqueue gv-o gv-o $ho docs - - - - author-v > /dev/null 2>&1
for i in \$(seq 1 12); do grep -qP '\tgv-o\tpoussé' "$D/pusher/log.tsv" && { echo vu > "$D/gv-vu"; break; }; sleep 1; done
HOOK
PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
[ ! -s "$D/gv-vu" ] && grep -qP '\tgv-o\tattend la fin du train\t.*docs/visions/gv.md' "$D/pusher/log.tsv" \
  && ok "la voie des docs ne prend pas un lot de docs qui touche un fichier du train en cours, et le dit" \
  || ko "voie des docs, fichier du train : gv-o $([ -s "$D/gv-vu" ] && echo 'poussé pendant la passe' || echo 'non poussé') — $(grep -P '\tgv-o\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
rm -f "$D/pass-hook" "$D/gv-vu"; P dequeue gv-o > /dev/null 2>&1; P dequeue gv-d > /dev/null 2>&1; P dequeue gv-r > /dev/null 2>&1
# The guard: master moved on the docs lot's file during the pass; only that lot is returned, the Rust lot lands.
hd=$(docs_lot gw-d docs/visions/gw.md 'la vision du train'); hr=$(lot gw-r extension/rag3weaver/src/gwr.rs 'fn gwr() {}')
P enqueue gw-d gw-d "$hd" docs - - - - author-w > /dev/null 2>&1; P enqueue gw-r gw-r "$hr" rust some_witness e2e_code - - author-w > /dev/null 2>&1
cat > "$D/guard-hook" <<HOOK
cd "$D/author" && git fetch -q origin && git checkout -q -B gw-m origin/master && printf 'une vision poussée pendant la passe\n' > docs/visions/gw.md && git commit -qam "gw master" && git push -q origin HEAD:master
HOOK
printf 'VERT\nVERT\nVERT\n' > "$D/outcomes"
GUARD_HOOK="$D/guard-hook" PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
grep "^rouge	gw-d	" "$D/pusher/inbox/author-w.txt" 2>/dev/null | grep -q 'docs/visions/gw.md' && ! grep -q "^rouge	gw-r	" "$D/pusher/inbox/author-w.txt" 2>/dev/null \
  && ok "un conflit à la garde rend seulement le lot en conflit, nommé avec son fichier" \
  || ko "conflit à la garde : gw-d $(grep -c "^rouge	gw-d	" "$D/pusher/inbox/author-w.txt" 2>/dev/null) rendu(s), gw-r $(grep -c "^rouge	gw-r	" "$D/pusher/inbox/author-w.txt" 2>/dev/null) rendu(s) — $(grep "^rouge	gw-d	" "$D/pusher/inbox/author-w.txt" 2>/dev/null | cut -f3- | cut -c1-160)"
PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
on_master gw-r && ok "le lot rust du train, resté en file, atterrit" || ko "gw-r après le conflit : $(grep -P '\tgw-r\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
rm -f "$D/guard-hook"; P dequeue gw-r > /dev/null 2>&1; : > "$D/outcomes"

# 68. A lot whose branch holds the original commits of a lot that already landed, reposed, does not replay them (1 Dec.
# 2026, 21:11, ticket 2026-12-01-un-lot-empile-rejoue-les-commits-d-origine-de-son-parent-atterri: describe-highlights-
# budget, deposited on creux-waits-for-ready, redeposited with another parent; creux landed reposed, other lots changed
# its file since, and the repose of describe replayed creux's original commits and met a conflict on a file describe's
# own commits do not touch).
( cd "$D/author" && git fetch -q origin && git checkout -q -B lp-base origin/master \
  && printf 'fn l1() {}\nfn l2() {}\nfn l3() {}\nfn l4() {}\nfn l5() {}\nfn l6() {}\nfn l7() {}\n' > extension/rag3weaver/src/lpf.rs && git add -A && git commit -qm "lp base" && git push -q origin HEAD:master )
# P changes line 4; C, on P, adds its own file; X, landed before P, changes line 2 (in P's context, not adjacent), so P lands
# reposed with another context (another patch id); then Y changes line 4 again.
hp=$(lot lp-p extension/rag3weaver/src/lpf.rs 'fn l1() {}
fn l2() {}
fn l3() {}
fn l4() { 4 }
fn l5() {}
fn l6() {}
fn l7() {}')
hc=$(FROM=lp-p lot lp-c extension/rag3weaver/src/lpc.rs 'fn lpc() {}')
hx=$(lot lp-x extension/rag3weaver/src/lpf.rs 'fn l1() {}
fn l2() { 2 }
fn l3() {}
fn l4() {}
fn l5() {}
fn l6() {}
fn l7() {}')
P enqueue lp-x lp-x "$hx" rust some_witness e2e_code - - author-p > /dev/null 2>&1
P enqueue lp-p lp-p "$hp" rust some_witness e2e_code - - author-p > /dev/null 2>&1
printf 'VERT\nVERT\nVERT\nVERT\n' > "$D/outcomes"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master lp-x && on_master lp-p || ko "lp-x puis lp-p n'ont pas atterri (décor du cas 68)"
hy=$(lot lp-y extension/rag3weaver/src/lpf.rs 'fn l1() {}
fn l2() { 2 }
fn l3() {}
fn l4() { 44 }
fn l5() {}
fn l6() {}
fn l7() {}')
P enqueue lp-y lp-y "$hy" rust some_witness e2e_code - - author-p > /dev/null 2>&1
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master lp-y || ko "lp-y n'a pas atterri (décor du cas 68)"
P enqueue lp-c lp-c "$hc" rust some_witness e2e_code - - author-p > /dev/null 2>&1
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master lp-c && ! grep -q "^rouge	lp-c	" "$D/pusher/inbox/author-p.txt" 2>/dev/null \
  && ok "un lot qui porte les commits d'origine d'un lot atterri reposé ne les rejoue pas, et atterrit" \
  || ko "lp-c : $(grep -P '\tlp-c\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4 | cut -c1-200)"
: > "$D/outcomes"

# 69. Only the tests marked « ... FAILED » in their step's log are rerun (1 Dec. 2026, 23:43: the train
# index-wait-dumps-stacks+1 red on one browser witness; its e2e witness that catches its own panic by design was « ok »,
# but its « panicked » line in the summary had it rerun and named unstable with the true red).
hca=$(lot fx-a extension/rag3weaver/src/fxa.rs 'fn fxa() {}'); hcb=$(lot fx-b extension/rag3weaver/src/fxb.rs 'fn fxb() {}')
P enqueue fx-a fx-a "$hca" rust some_witness e2e_code - - author-c > /dev/null 2>&1; P enqueue fx-b fx-b "$hcb" rust some_witness e2e_code - - author-c > /dev/null 2>&1
printf 'NAVC:daemon_host::chat::a_true_red\nVERT\nVERT\n' > "$D/outcomes"; printf 'VERT\nVERT\nVERT\nVERT\nVERT\nVERT\n' > "$D/rerun_outcomes"; : > "$D/rerun_calls"
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
[ "$(calls "$D/rerun_calls")" = 3 ] && ! grep -q 'a_witness_that_catches_its_panic' "$D/rerun_calls" \
  && ok "seuls les tests « ... FAILED » de leur étape sont rejoués, pas un test qui rattrape sa panique" \
  || ko "tests rejoués : $(cut -d' ' -f1 "$D/rerun_calls" | sort | uniq -c | tr '\n' ' ')"
P dequeue fx-b > /dev/null 2>&1; : > "$D/outcomes"; : > "$D/rerun_outcomes"

# 70. Copies by cherry-pick of a landed parent's commits (2 Dec. 2026, 05:53: demo-donnees carried copies, under other
# sha, of its parent table-cleaning's commits; the parent landed under another form, and the repose replayed the copies
# and met a conflict). A copy has the patch of its original: it is left out by the parent's original commits' patch ids.
# A copy retouched by hand (a conflict resolved) has another patch id and stays invisible: the deposit says so.
m0=$(master)
# Q, another lot, brings cp.rs first, with a file of its own (another patch id); P, the parent, adds the same cp.rs
# (empty at its repose), then retouches it; C, from the same base, carries a copy of P's first commit. So master holds
# P's first commit under another form (Q's), as table-cleaning's typed filters had landed by another lot.
hq=$( git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B cp-q "$m0" \
  && printf 'pub fn cp() {}\n' > "$D/author/extension/rag3weaver/src/cp.rs" && printf 'pub fn q() {}\n' > "$D/author/extension/rag3weaver/src/q.rs" \
  && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cp-q : le fichier, sous une autre forme" && git -C "$D/author" push -q origin HEAD:cp-q \
  && git -C "$D/author" rev-parse HEAD )
hp=$( git -C "$D/author" checkout -q -B cp-p "$m0" && printf 'pub fn cp() {}\n' > "$D/author/extension/rag3weaver/src/cp.rs" \
  && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cp-p : le fichier" && echo "$(git -C "$D/author" rev-parse HEAD)" > "$D/cp-p1" \
  && printf 'pub fn cp() -> u32 {\n    2\n}\n' > "$D/author/extension/rag3weaver/src/cp.rs" && git -C "$D/author" commit -qam "cp-p : le fichier retouché" \
  && git -C "$D/author" push -q origin HEAD:cp-p && git -C "$D/author" rev-parse HEAD )
# -x: a copy under another sha (its message names the original), as banc's copies were; a copy made in the same second
# without it would be the very same commit, an ancestor of the parent's head.
hc=$( git -C "$D/author" checkout -q -B cp-c "$m0" && git -C "$D/author" cherry-pick -x "$(cat "$D/cp-p1")" > /dev/null \
  && printf 'pub fn cc() {}\n' > "$D/author/extension/rag3weaver/src/cc.rs" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cp-c : le sien" \
  && git -C "$D/author" push -q origin HEAD:cp-c && git -C "$D/author" rev-parse HEAD )
printf 'VERT\nVERT\nVERT\n' > "$D/outcomes"
P enqueue cp-q cp-q "$hq" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
P enqueue cp-p cp-p "$hp" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master "cp-q : le fichier, sous une autre forme" && on_master "cp-p : le fichier retouché" || ko "cp-q puis cp-p n'ont pas atterri (décor du cas 70) : $(grep -P '\tcp-[qp]\t' "$D/pusher/log.tsv" | tail -4 | cut -f2-4 | tr '\n' ' ' | cut -c1-300)"
P enqueue cp-c cp-c "$hc" rust some_witness e2e_code - cp-p author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master "cp-c : le sien" && ! grep -q "^rouge	cp-c	" "$D/pusher/inbox/author-p.txt" 2>/dev/null \
  && ok "les copies par cherry-pick des commits d'un parent atterri ne sont pas rejouées : l'enfant atterrit" \
  || ko "cp-c : $(grep -P '\tcp-c\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4 | cut -c1-200)"
# C2: a copy retouched by hand, under the same subject: the deposit says it.
h2=$( git -C "$D/author" checkout -q -B cp-c2 "$m0" && printf 'pub fn cp() { /* retouché */ }\n' > "$D/author/extension/rag3weaver/src/cp.rs" \
  && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cp-p : le fichier" \
  && printf 'pub fn cc2() {}\n' > "$D/author/extension/rag3weaver/src/cc2.rs" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cp-c2 : le sien" \
  && git -C "$D/author" push -q origin HEAD:cp-c2 && git -C "$D/author" rev-parse HEAD )
out=$(P enqueue cp-c2 cp-c2 "$h2" rust some_witness e2e_code - cp-p author-p 2>&1)
echo "$out" | grep -q 'possiblement recopiés' && echo "$out" | grep -q 'cp-p : le fichier' \
  && ok "une copie retouchée d'un commit d'un parent atterri : le dépôt le dit" || ko "copie retouchée : le dépôt ne dit rien ($out)"
P dequeue cp-c2 > /dev/null 2>&1; : > "$D/outcomes"

# 71. The exclusion of landed heads never hides master's side from the patch filter (2 Dec. 2026, 05:53: demo-donnees
# returned on a conflict; the original head of a landed lot, built on a master that already held the reposed form of
# commits, excluded that form from master's side of --cherry-pick, and copies of those commits were replayed).
m0=$(master)
hx=$( git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B rg-x "$m0" && printf 'x\n' > "$D/author/docs/rg-x.md" \
  && git -C "$D/author" add -A && git -C "$D/author" commit -qm "rg-x : une page" && git -C "$D/author" push -q origin HEAD:rg-x && git -C "$D/author" rev-parse HEAD )
ha=$( git -C "$D/author" checkout -q -B rg-a "$m0" && printf 'pub fn ra() {}\n' > "$D/author/extension/rag3weaver/src/ra.rs" \
  && git -C "$D/author" add -A && git -C "$D/author" commit -qm "rg-a : le fichier" && git -C "$D/author" push -q origin HEAD:rg-a && git -C "$D/author" rev-parse HEAD )
# C, from the old base: a copy of A under another sha, then its own.
hc=$( git -C "$D/author" checkout -q -B rg-c "$m0" && git -C "$D/author" cherry-pick -x "$ha" > /dev/null \
  && printf 'pub fn rc() {}\n' > "$D/author/extension/rag3weaver/src/rc.rs" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "rg-c : le sien" \
  && git -C "$D/author" push -q origin HEAD:rg-c && git -C "$D/author" rev-parse HEAD )
printf 'VERT\nVERT\nVERT\nVERT\n' > "$D/outcomes"
P enqueue rg-x rg-x "$hx" docs - - - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
P enqueue rg-a rg-a "$ha" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
# L, built on the master that holds A reposed (A'), lands: its original head descends from A'.
hl=$(lot rg-l extension/rag3weaver/src/rl.rs 'pub fn rl() {}')
P enqueue rg-l rg-l "$hl" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
# Y retouches A's file.
hy=$(lot rg-y extension/rag3weaver/src/ra.rs 'pub fn ra() -> u32 { 2 }')
P enqueue rg-y rg-y "$hy" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
for x in "rg-x : une page" "rg-a : le fichier" rg-l rg-y; do on_master "$x" || ko "le décor du cas 71 : « $x » n'a pas atterri"; done
P enqueue rg-c rg-c "$hc" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master "rg-c : le sien" && ! grep -q "^rouge	rg-c	" "$D/pusher/inbox/author-p.txt" 2>/dev/null \
  && ok "une tête atterrie posée sur la forme reposée d'un commit ne cache pas cette forme au filtre par patch : la copie n'est pas rejouée" \
  || ko "rg-c : $(grep -P '\trg-c\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4 | cut -c1-200)"
: > "$D/outcomes"

# 72. A write that fails during the repose pauses the queue, the lot neither returned nor said landed (2 Dec. 2026, 12:32:
# luciepc's disk full, tool-output-handles and three lots of tty said « déjà sur master » then « poussé », master
# unmoved: the repose had failed and the empty lot was taken for landed). « déjà sur master » is said only when proven.
wf_case() { # <label> <how the write fails: lock|objects>
  local id=$1 how=$2 h gd common
  h=$(lot "$id" "extension/rag3weaver/src/$id.rs" "pub fn wf() {}")
  printf 'VERT\n' > "$D/outcomes"
  P enqueue "$id" "$id" "$h" rust some_witness e2e_code - - author-p > /dev/null 2>&1
  gd=$(git -C "$D/ws/wt" rev-parse --absolute-git-dir); common=$(git -C "$D/ws/wt" rev-parse --path-format=absolute --git-common-dir)
  case $how in
    lock) : > "$gd/index.lock" ;;
    objects) find "$common/objects" -type d -exec chmod a-w {} + ;;
  esac
  PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
  case $how in
    lock) rm -f -- "$gd/index.lock" ;;
    objects) find "$common/objects" -type d -exec chmod u+w {} + ;;
  esac
  local said; said=$(grep -P "\t$id\t" "$D/pusher/log.tsv" | cut -f3 | paste -sd'|' -)
  if [ -e "$D/pusher/paused" ] && grep -qP "^$id\t" "$D/pusher/queue.tsv" && ! echo "$said" | grep -qE 'déjà sur master|poussé' \
     && ! grep -q "^rouge	$id	" "$D/pusher/inbox/author-p.txt" 2>/dev/null; then
    ok "une écriture refusée pendant la repose ($how) met la file en pause ($(cut -c1-80 "$D/pusher/paused")) : le lot reste, ni rendu ni dit atterri"
  else
    ko "écriture refusée ($how) : pause $([ -e "$D/pusher/paused" ] && echo oui || echo non), journal « $said », file « $(grep -v '^#' "$D/pusher/queue.tsv" | cut -f1 | paste -sd' ' -) »"
  fi
  rm -f -- "$D/pusher/paused"
  printf 'VERT\n' > "$D/outcomes"
  PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
  on_master "$id" && ok "la pause levée, $id atterrit" || ko "$id n'a pas atterri après la pause levée : $(grep -P "\t$id\t" "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ' | cut -c1-200)"
  : > "$D/outcomes"
}
wf_case wf-lock lock
# The objects made read-only did not always refuse the cherry-pick (2 Dec. 2026: green 171 times, red twice, at the
# tablet and at luciepc, a cherry-pick that went through): case 75 holds that path, a cherry-pick refused without a
# conflict, by the sequencer an interrupted cherry-pick leaves, every time.

# 73. A lot's head written by mistake in landed.tsv neither empties its repose nor lands it (2 Dec. 2026, 12:56: four
# lots written in landed.tsv on a full disk, redeposited: their own heads read as landed, the repose came out empty,
# « déjà sur master » then « poussé », master unmoved). Only an ancestry proves a landing; landed.tsv is written only
# after a push that master holds.
h=$(lot ld-a extension/rag3weaver/src/ld.rs 'pub fn ld() {}')
printf 'ld-a\t%s\t%s\tsome_witness\te2e_code\t-\n' "$h" "$h" >> "$D/pusher/landed.tsv"
lines_before=$(wc -l < "$D/pusher/landed.tsv")
printf 'VERT\n' > "$D/outcomes"
P enqueue ld-a ld-a "$h" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
said=$(grep -P "\tld-a\t" "$D/pusher/log.tsv" | cut -f3 | paste -sd'|' -)
if on_master ld-a; then
  ok "une tête écrite à tort dans landed.tsv ne vide pas la repose : ld-a atterrit pour de vrai"
elif [ -e "$D/pusher/paused" ] && ! echo "$said" | grep -qE 'déjà sur master|poussé'; then
  ok "une tête écrite à tort dans landed.tsv : la file se met en pause, le lot n'est pas dit atterri"
else
  ko "ld-a dit « $said », master sans lui, pause $([ -e "$D/pusher/paused" ] && echo oui || echo non)"
fi
grep -P "^ld-a\t" "$D/pusher/landed.tsv" | grep -v "^ld-a	$h	$h	" | grep -q . && ! on_master ld-a \
  && ko "landed.tsv a reçu ld-a sans que master le tienne" || ok "landed.tsv ne reçoit ld-a que si master le tient"
rm -f -- "$D/pusher/paused"; : > "$D/outcomes"

# 75. A cherry-pick that fails before it starts is not a repose (2 Dec. 2026, 13:41: the queue unpaused, the fix of
# case 72 taken alone, « déjà sur master » then « poussé », its commits not on master). With a generated-files table on
# master, rebuild_generated returned 0 when no cherry-pick was in progress, and the failed cherry-pick passed for a repose
# that changed nothing. Here the state of an interrupted cherry-pick (its sequencer folder), which checkout -f leaves,
# refuses a cherry-pick of two commits before it starts: the queue pauses on the cherry-pick's own error, the lot stays.
gd=$(git -C "$D/ws/wt" rev-parse --absolute-git-dir)
h=$( git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B cpe-a origin/master \
  && printf 'pub fn c1() {}\n' > "$D/author/extension/rag3weaver/src/cpe1.rs" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cpe-a : un" \
  && printf 'pub fn c2() {}\n' > "$D/author/extension/rag3weaver/src/cpe2.rs" && git -C "$D/author" add -A && git -C "$D/author" commit -qm "cpe-a : deux" \
  && git -C "$D/author" push -q origin HEAD:cpe-a && git -C "$D/author" rev-parse HEAD )
mkdir -p "$gd/sequencer"
printf 'VERT\n' > "$D/outcomes"
P enqueue cpe-a cpe-a "$h" rust some_witness e2e_code - - author-p > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
said=$(grep -P "\tcpe-a\t" "$D/pusher/log.tsv" | cut -f3 | paste -sd'|' -)
if [ -e "$D/pusher/paused" ] && grep -q 'cherry-pick' "$D/pusher/paused" && grep -qP '^cpe-a\t' "$D/pusher/queue.tsv" && ! echo "$said" | grep -qE 'déjà sur master|poussé'; then
  ok "un cherry-pick qui échoue avant de commencer met la file en pause sur sa propre erreur ($(cut -c1-110 "$D/pusher/paused"))"
else
  ko "cherry-pick échoué avant de commencer : pause « $(cat "$D/pusher/paused" 2>/dev/null | cut -c1-120) », journal « $said »"
fi
rm -rf -- "$gd/sequencer" "$D/pusher/paused"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master "cpe-a : deux" && ok "le séquenceur ôté, cpe-a atterrit" || ko "cpe-a n'a pas atterri après la pause levée"
: > "$D/outcomes"

# 76. The tidying of a landed lot (2 Dec. 2026, Lucie): the lot declares at its deposit what to tidy once it is on master
# (RANGER="<poste>:<path> …"); the deposit says what will be tidied and the reminder of rangement.txt; a path outside the
# declared roots is refused at the deposit; after the landing, proven, and the delay, a clean worktree is removed and a
# target erased, a dirty worktree is kept and said. Under a home of its own ($D/home), never the real one.
export PUSHER_TIDY_HOME=$D/home PUSHER_HERE=ici PUSHER_TIDY_DELAY_S=0
mkdir -p "$D/home/git_workspaces/author-p" "$D/home/.cache/rag3weaver-build/target-author-p-rg" "$D/home/ailleurs"
echo x > "$D/home/.cache/rag3weaver-build/target-author-p-rg/objet"
out=$(RANGER="ici:~/ailleurs/x" P enqueue tl-hors tl-hors "$(lot tl-hors extension/rag3weaver/src/tlhors.rs 'pub fn h() {}')" rust some_witness e2e_code - - author-p 2>&1)
! grep -qP '^tl-hors\t' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'racine' \
  && ok "un chemin hors des racines déclarées est refusé au dépôt" || ko "chemin hors racine : $out"
ha=$(lot tl-a extension/rag3weaver/src/tla.rs 'pub fn a() {}')
git -C "$D/author" worktree add -q --detach "$D/home/git_workspaces/author-p/wt-propre" "$ha" 2>/dev/null
out=$(RANGER="ici:~/git_workspaces/author-p/wt-propre ici:~/.cache/rag3weaver-build/target-author-p-rg" P enqueue tl-a tl-a "$ha" rust some_witness e2e_code - - author-p 2>&1)
echo "$out" | grep -q 'seront rangés' && echo "$out" | grep -q 'wt-propre' && echo "$out" | grep -q 'target-author-p-rg' && echo "$out" | grep -q 'Une fois ce lot sur master' \
  && ok "le dépôt dit ce qui sera rangé, et le rappel de la table" || ko "le dépôt ne dit pas le rangement : $out"
hb=$(lot tl-b extension/rag3weaver/src/tlb.rs 'pub fn b() {}')
git -C "$D/author" worktree add -q --detach "$D/home/git_workspaces/author-p/wt-sale" "$hb" 2>/dev/null
echo 'pub fn b() { /* en cours */ }' > "$D/home/git_workspaces/author-p/wt-sale/extension/rag3weaver/src/tlb.rs"
RANGER="ici:~/git_workspaces/author-p/wt-sale" P enqueue tl-b tl-b "$hb" rust some_witness e2e_code - - author-p > /dev/null 2>&1
printf 'VERT\nVERT\n' > "$D/outcomes"
PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1; P step > /dev/null 2>&1
on_master tl-a && on_master tl-b || ko "le décor du cas 74 : tl-a et tl-b n'ont pas atterri"
[ ! -e "$D/home/git_workspaces/author-p/wt-propre" ] && ! git -C "$D/author" worktree list | grep -q wt-propre && [ ! -e "$D/home/.cache/rag3weaver-build/target-author-p-rg" ] \
  && ok "après l'atterrissage, le worktree propre est retiré et le target effacé" \
  || ko "rangement : wt-propre $([ -e "$D/home/git_workspaces/author-p/wt-propre" ] && echo reste || echo parti), target $([ -e "$D/home/.cache/rag3weaver-build/target-author-p-rg" ] && echo reste || echo parti) ; $(grep -P '\ttl-a\t' "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ' | cut -c1-200)"
[ -e "$D/home/git_workspaces/author-p/wt-sale/extension/rag3weaver/src/tlb.rs" ] && grep -P '\ttl-b\t' "$D/pusher/log.tsv" | grep -q 'gardé' \
  && ok "un worktree sale est gardé, et le journal le dit" || ko "worktree sale : $(grep -P '\ttl-b\t' "$D/pusher/log.tsv" | tail -2 | cut -f3,4 | tr '\n' ' ' | cut -c1-200)"
unset PUSHER_TIDY_HOME PUSHER_HERE PUSHER_TIDY_DELAY_S; : > "$D/outcomes"
# 77. Applicative lots and heavy lots (5 Dec. 2026, Lucie through c7): a Rust lot of the crate's application (graphs,
# templates, nodes, host, IDE) is applicative; one that touches a path of tools/poste/heavy-paths.txt (read from
# master: the catalogue, the indexing, the embedders, burn, Cargo.lock) is heavy, the path its reason; LOURD="<reason>"
# forces heavy, and a bare LOURD=1 is refused (say why). The deposit says the weight, the queue keeps it.
weight() { # <id> → the weight the deposit said, from its last line
  echo "$1" | tail -1 | sed -n 's/^déposé : [^ ]* (rust, \([^)]*\)).*/\1/p'
}
out=$(P enqueue wa-node wa-node "$(lot wa-node extension/rag3weaver/src/dataflow/code_nodes.rs 'pub fn n() {}')" rust some_witness e2e_code - - author-q 2>&1)
[ "$(weight "$out")" = applicatif ] && grep -qP '^wa-node\t.*\tapplicatif$' "$D/pusher/queue.tsv" \
  && ok "un lot de nœud est applicatif, et la file le garde" || ko "lot de nœud : « $(echo "$out" | tail -1) » ; file : $(grep -P '^wa-node\t' "$D/pusher/queue.tsv" | cut -f11)"
out=$(P enqueue wa-cat wa-cat "$(lot wa-cat extension/rag3weaver/src/catalog.rs 'pub fn c() {}')" rust some_witness e2e_code - - author-q 2>&1)
[ "$(weight "$out")" = "lourd : extension/rag3weaver/src/catalog.rs" ] \
  && ok "un lot du catalogue est lourd, son chemin pour raison" || ko "lot du catalogue : « $(echo "$out" | tail -1) »"
out=$(P enqueue wa-lock wa-lock "$(lot wa-lock extension/rag3weaver/Cargo.lock '# lucivy 4.4.2')" rust some_witness e2e_code - - author-q 2>&1)
[ "$(weight "$out")" = "lourd : extension/rag3weaver/Cargo.lock" ] \
  && ok "un lot qui change Cargo.lock est lourd" || ko "Cargo.lock : « $(echo "$out" | tail -1) »"
out=$(P enqueue wa-toml wa-toml "$(lot wa-toml extension/rag3weaver/Cargo.toml '[[test]]')" rust some_witness e2e_code - - author-q 2>&1)
[ "$(weight "$out")" = applicatif ] \
  && ok "un lot qui ne touche que Cargo.toml reste applicatif" || ko "Cargo.toml : « $(echo "$out" | tail -1) »"
out=$(LOURD="gros correctif du bus" P enqueue wa-force wa-force "$(lot wa-force extension/rag3weaver/src/daemon_host.rs 'pub fn f() {}')" rust some_witness e2e_code - - author-q 2>&1)
[ "$(weight "$out")" = "lourd : gros correctif du bus" ] && grep -P '\twa-force\tdéposé\t' "$D/pusher/log.tsv" | grep -q 'lourd : gros correctif du bus' \
  && ok "LOURD=<raison> force lourd, et le journal garde la raison" || ko "LOURD forcé : « $(echo "$out" | tail -1) »"
out=$(LOURD=1 P enqueue wa-bare wa-bare "$(lot wa-bare extension/rag3weaver/src/agent.rs 'pub fn b() {}')" rust some_witness e2e_code - - author-q 2>&1)
! grep -qP '^wa-bare\t' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'raison' \
  && ok "LOURD=1 sans raison est refusé" || ko "LOURD=1 nu : « $(echo "$out" | tail -1) »"
for i in wa-node wa-cat wa-lock wa-toml wa-force wa-bare; do P dequeue $i > /dev/null 2>&1; done
# 78. The applicative pass (5 Dec. 2026, Lucie through c7): a train of applicative lots only is played with
# APPLICATIVE_PASS=1 (its witness, its declared suites, the whole lib, check_features on two sets), and PASS_IDE=1 when it
# touches what the page reads (ui/, templates/, src/daemon_host); a heavy lot, a queue line written before the weight, or
# a train that mixes both, keeps the full pass. A reduced attestation (« SETS reduced ») serves an applicative lot only.
: > "$D/pass_weight"
told() { grep -E "^pusher-[0-9-]+-$1(\+[0-9]+)?(-2)? " "$D/pass_weight" | tail -1 | sed 's/^[^ ]* //'; }
ap=$(lot ap-node extension/rag3weaver/src/dataflow/ap_node.rs 'pub fn n() {}')
P enqueue ap-node ap-node "$ap" rust some_witness e2e_code - - author-q > /dev/null 2>&1
echo VERT > "$D/outcomes.d/ap-node"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
on_master ap-node && [ "$(told ap-node)" = "APPLICATIVE=1 IDE=" ] \
  && ok "un lot applicatif est joué en passe applicative, sans l'IDE" || ko "lot applicatif : $(told ap-node) ; $(grep -P '\tap-node\t' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
ai=$(lot ap-ide extension/rag3weaver/ui/ide/lib/ap.ts 'export const a = 1;')
P enqueue ap-ide ap-ide "$ai" rust some_witness e2e_code - - author-q > /dev/null 2>&1
echo VERT > "$D/outcomes.d/ap-ide"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(told ap-ide)" = "APPLICATIVE=1 IDE=1" ] && ok "un lot applicatif qui touche l'IDE joue ses étapes" || ko "lot de l'IDE : $(told ap-ide)"
hv=$(lot ap-heavy extension/rag3weaver/src/catalog.rs 'pub fn c2() {}')
P enqueue ap-heavy ap-heavy "$hv" rust some_witness e2e_code - - author-q > /dev/null 2>&1
echo VERT > "$D/outcomes.d/ap-heavy"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(told ap-heavy)" = "APPLICATIVE= IDE=" ] && ok "un lot lourd garde la passe complète" || ko "lot lourd : $(told ap-heavy)"
# A queue line written before the weight (ten fields): heavy.
old=$(lot ap-old extension/rag3weaver/src/ap_old.rs 'pub fn o() {}')
P enqueue ap-old ap-old "$old" rust some_witness e2e_code - - author-q > /dev/null 2>&1
sed -i -E 's/^(ap-old(\t[^\t]*){9})\t.*$/\1/' "$D/pusher/queue.tsv"
echo VERT > "$D/outcomes.d/ap-old"; PUSHER_TRAIN_MAX=1 P step > /dev/null 2>&1
[ "$(told ap-old)" = "APPLICATIVE= IDE=" ] && ok "une ligne de file d'avant le poids garde la passe complète" || ko "ligne d'avant le poids : $(told ap-old)"
m1=$(lot ap-mix-a extension/rag3weaver/src/ap_mix.rs 'pub fn m() {}')
P enqueue ap-mix-a ap-mix-a "$m1" rust some_witness e2e_code - - author-q > /dev/null 2>&1
m2=$(lot ap-mix-b extension/rag3weaver/src/chunker.rs 'pub fn k() {}')
P enqueue ap-mix-b ap-mix-b "$m2" rust some_witness e2e_code - - author-q > /dev/null 2>&1
echo VERT > "$D/outcomes"; P step > /dev/null 2>&1
grep -E "^pusher-[0-9-]+-ap-mix-a(\+1)? " "$D/pass_weight" | tail -1 | grep -q "APPLICATIVE= IDE=" \
  && ok "un train qui mêle un applicatif et un lourd garde la passe complète" || ko "train mêlé : $(tail -1 "$D/pass_weight")"
: > "$D/outcomes"
for i in ap-mix-a ap-mix-b; do P dequeue $i > /dev/null 2>&1; done
ra=$(lot ap-att-a extension/rag3weaver/src/dataflow/ap_att.rs 'pub fn r() {}')
reduced() { printf 'TÊTE %s\nARBRE propre\nSETS reduced: rag3db-native;rag3db-native,code\nVERT  rag3db-native\nCHECK_FEATURES VERT 2/2\n' "$1"; }
out=$(reduced "$ra" | PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG=- P enqueue ap-att-a ap-att-a "$ra" rust some_witness e2e_code - - author-q 2>&1)
grep -qP '^ap-att-a\t' "$D/pusher/queue.tsv" && ok "une attestation réduite sert un lot applicatif" || ko "attestation réduite d'un applicatif : $(echo "$out" | tail -1)"
rh=$(lot ap-att-h extension/rag3weaver/src/sparse_index.rs 'pub fn s() {}')
out=$(reduced "$rh" | PUSHER_EXIGER_ATTESTATION=1 CHECK_FEATURES_LOG=- P enqueue ap-att-h ap-att-h "$rh" rust some_witness e2e_code - - author-q 2>&1)
! grep -qP '^ap-att-h\t' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'réduite' \
  && ok "une attestation réduite est refusée à un lot lourd" || ko "attestation réduite d'un lourd : $(echo "$out" | tail -1)"
for i in ap-att-a ap-att-h; do P dequeue $i > /dev/null 2>&1; done
# 79. A browser witness whose cfg_attr spans several lines (5 Dec. 2026, card-ack refused while green): the upward reading
# of the attributes keeps the inner lines of an open attribute, up to its « #[ », and reaches the #[test].
ml=$(lot ml-nav extension/rag3weaver/src/ml_nav.rs '#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : une étape de passe"
)]
#[test]
fn a_card_is_acknowledged_in_the_page() {}

#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read() {}')
out=$(P enqueue ml-nav ml-nav "$ml" rust a_card_is_acknowledged_in_the_page navigateur - - author-q 2>&1)
grep -qP '^ml-nav\t' "$D/pusher/queue.tsv" && ok "un témoin navigateur au cfg_attr sur plusieurs lignes est accepté" || ko "cfg_attr sur plusieurs lignes : $(echo "$out" | tail -1)"
P dequeue ml-nav > /dev/null 2>&1
# The exact form of card-ack (daemon_host/ide_card_tests/answer_ack.rs): #[test] above the attribute.
out=$(P enqueue ml-nav ml-nav "$ml" rust an_accepted_answer_closes_its_card_before_the_delayed_mailbox_read navigateur - - author-q 2>&1)
grep -qP '^ml-nav\t' "$D/pusher/queue.tsv" && ok "la forme de card-ack, #[test] au-dessus du cfg_attr sur plusieurs lignes, est acceptée" || ko "forme de card-ack : $(echo "$out" | tail -1)"
P dequeue ml-nav > /dev/null 2>&1
out=$(P enqueue ml-nav ml-nav "$ml" rust a_card_is_acknowledged_in_the_page lib - - author-q 2>&1)
! grep -qP '^ml-nav\t' "$D/pusher/queue.tsv" && echo "$out" | grep -q 'témoin navigateur' \
  && ok "le même témoin déclaré en lib est refusé comme navigateur" || { ko "cfg_attr sur plusieurs lignes, en lib : $(echo "$out" | tail -1)"; P dequeue ml-nav > /dev/null 2>&1; }
# 80. The recopy reads what was pushed (5 Dec. 2026, 16:39: after a bisection, the deduction checked out the whole train to
# rerun its failing test, and the recopy that followed installed at the cache the pusher.sh of the lot still in the queue,
# ten minutes before it landed). A red train of two whose second lot also changes a cache copy (foo.sh): the first lands
# alone, the deduction reruns on the train's tree, and the cache copy stays as master has it.
ra=$(lot recopy-pa extension/rag3weaver/src/recopy_pa.rs 'fn recopy_pa() {}')
git -C "$D/author" fetch -q origin && git -C "$D/author" checkout -q -B recopy-pb origin/master
echo 'fn recopy_pb() {}' > "$D/author/extension/rag3weaver/src/recopy_pb.rs"
printf '#!/bin/bash\necho ok # from recopy-pb, not landed\n' > "$D/author/tools/poste/foo.sh"
git -C "$D/author" add -A && git -C "$D/author" commit -qm recopy-pb && git -C "$D/author" push -q origin HEAD:recopy-pb; rb=$(git -C "$D/author" rev-parse HEAD)
out=$(P enqueue recopy-pa recopy-pa "$ra" rust some_witness e2e_code - - author-q 2>&1) || ko "dépôt de recopy-pa refusé (décor du cas 80) : $(echo "$out" | tail -2 | tr '\n' ' ')"
out=$(P enqueue recopy-pb recopy-pb "$rb" rust some_witness e2e_code - - author-q 2>&1) || ko "dépôt de recopy-pb refusé (décor du cas 80) : $(echo "$out" | tail -2 | tr '\n' ' ')"
before=$(cat "$D/cache/foo.sh" 2>/dev/null)
printf 'NAV:daemon_host::chat::a_bubble_rc\nVERT\n' > "$D/outcomes"; printf 'VERT\nVERT\nVERT\n' > "$D/rerun_outcomes"; : > "$D/rerun_calls"
PUSHER_IDLE=0 PUSHER_TRAIN_MAX=2 P step > /dev/null 2>&1
on_master recopy-pa && ! on_master recopy-pb && [ "$(calls "$D/rerun_calls")" = 3 ] || ko "décor du cas 80 : recopy-pa $(on_master recopy-pa && echo poussé || echo absent), recopy-pb $(on_master recopy-pb && echo poussé || echo 'en file'), $(calls "$D/rerun_calls") rejeu(x)"
! grep -q 'from recopy-pb' "$D/cache/foo.sh" 2>/dev/null && [ "$(cat "$D/cache/foo.sh" 2>/dev/null)" = "$before" ] \
  && ok "la recopie installe ce qui a été poussé, pas le train rejoué par la déduction" \
  || ko "la copie du cache a pris le lot resté en file : $(cat "$D/cache/foo.sh" 2>/dev/null | tail -1) ; $(grep -P '\trecopy-pa(\+1)?\trecopi' "$D/pusher/log.tsv" | tail -1 | cut -f3,4)"
: > "$D/outcomes"; P dequeue recopy-pb > /dev/null 2>&1
exit $red
