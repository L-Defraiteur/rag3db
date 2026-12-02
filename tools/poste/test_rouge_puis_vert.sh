#!/bin/bash
# Témoin de rouge-puis-vert.sh, sur un faux dépôt dont le « test » imite la sortie de cargo : vu rouge puis vert passe ;
# une tête encore rouge, des témoins déjà verts, un témoin non joué (« 0 passed »), un rouge de compilation, un nom de
# branche au lieu d'un SHA et une tête qui ne descend pas des témoins sont refusés. Les worktrees ne restent pas.
X=$(realpath "${1:-$(dirname "$0")/rouge-puis-vert.sh}")
D=$(mktemp -d -p "${TMPDIR:-/tmp}"); trap 'rm -rf "$D"' EXIT
export HOME=$D/home RPV_POSTE=none
mkdir -p "$HOME" "$D/repo"
cd "$D/repo" && git init -q && git config user.email t@t && git config user.name t
cat > t.sh <<'T'
#!/bin/bash
case "$(cat state)" in
  red) printf 'running 1 test\ntest witness ... FAILED\n\ntest result: FAILED. 0 passed; 1 failed\n'; exit 101 ;;
  green) printf 'running 1 test\ntest witness ... ok\n\ntest result: ok. 1 passed; 0 failed\n'; exit 0 ;;
  build) printf 'error[E0425]: cannot find value `x` in this scope\n'; exit 101 ;;
  none) printf 'running 0 tests\n\ntest result: ok. 0 passed; 0 failed; 1 filtered out\n'; exit 0 ;;
esac
T
chmod +x t.sh
sha() { echo "$1" > state; git add -A; git commit -qm "$1"; git rev-parse HEAD; }
red=$(sha red); green=$(sha green); build=$(sha build); none=$(sha none)
git checkout -q -b side "$red" && echo x > other && git add other && git commit -qm side && side=$(git rev-parse HEAD) && git checkout -q -
export RPV_REPO=$D/repo
fails=0
check() {  # <name> <expected rc> <expected last line pattern> <witness> <head>
  local name=$1 want=$2 pat=$3; shift 3
  "$X" s "$@" -- ./t.sh > "$D/out" 2>&1; local rc=$?
  local last; last=$(tail -n 1 "$D/out")
  if [ $rc -eq "$want" ] && echo "$last" | grep -q -- "$pat"; then echo "vert   $name"; else echo "ROUGE  $name (rc $rc, « $last »)"; fails=1; fi
}
check "vu rouge puis vert : vert"                  0 'ROUGE-PUIS-VERT VERT'          "$red" "$green"
[ -f "$HOME/.cache/rag3weaver-build/s/rouge-puis-vert-$green.log" ] && tail -n 1 "$HOME/.cache/rag3weaver-build/s/rouge-puis-vert-$green.log" | grep -q 'ROUGE-PUIS-VERT VERT' \
  && echo "vert   l'attestation est écrite, sa dernière ligne dit VERT" || { echo "ROUGE  l'attestation manque"; fails=1; }
check "la tête encore rouge : refusé"              1 'la tête .* est rouge'           "$red" "$red"
check "des témoins déjà verts : refusé"            1 'sont déjà verts'                "$green" "$green"
check "un témoin non joué (0 passed) : refusé"     1 'témoin non joué'                "$red" "$none"
check "un rouge de compilation : refusé"           1 "n'est pas celui d'un test"      "$build" "$none"
check "un nom de branche : refusé"                 2 "n'est pas le SHA"               master "$green"
check "une tête hors des témoins : refusé"         1 'ne descend pas des témoins'     "$green" "$side"
left=$(git -C "$D/repo" worktree list | wc -l)
[ "$left" -eq 1 ] && [ -z "$(ls -A "$HOME/git_workspaces/s" 2>/dev/null)" ] && echo "vert   aucun worktree ne reste" || { echo "ROUGE  des worktrees restent"; git -C "$D/repo" worktree list; fails=1; }
exit $fails
