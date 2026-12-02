#!/bin/bash
# red-then-green.sh — **un témoin vu rouge sur le SHA de ses témoins, puis vert sur le SHA de la tête** (2 décembre 2026,
# lucivy et c7, règle de Lucie : rien ne dort en local). Une passe se fige sur un SHA, jamais sur un nom de branche :
# les témoins commités et poussés, le rouge joué sur leur SHA, le correctif commité et poussé aussitôt, le vert joué sur
# le SHA de la tête. Avant, des sessions gardaient leur correctif en local pour qu'une passe faite par nom de branche
# ne le prenne pas : du travail qui ne vivait que sur un disque.
#
# Usage : red-then-green.sh <session> <sha-témoins> <sha-tête> -- <commande de test…>
#   La commande se joue dans chaque worktree (dans RTG_DIR s'il est donné), sous `poste cpu`, et doit être la même aux
#   deux SHA. Elle hérite de l'environnement (RAG3DB_LIB, CIBLE…). Sans `-q` pour cargo, ou avec : les deux formes sont
#   lues (`test … ok` / `test … FAILED`, et `test result: …`).
# Variables : RTG_REPO (le dépôt ; défaut : celui du dossier courant), RTG_DIR (sous-dossier où jouer la commande),
#   RTG_POSTE (défaut ~/.cache/rag3weaver-build/poste ; `none` joue sans poste, pour le banc), RTG_PASS_RE et
#   RTG_FAIL_RE (ce qui prouve un test passé ou échoué), RTG_KEEP_TARGETS=1 (garder les deux targets).
# Attestation : ~/.cache/rag3weaver-build/<session>/red-then-green-<sha-tête>.log ; dernière ligne
#   `RED-THEN-GREEN GREEN`, ou `RED-THEN-GREEN REFUSED <raison>`. Sortie 0 si vert, 1 si refusé, 2 si mal appelé.
# Les deux worktrees (~/git_workspaces/<session>/rtg-<sha>-{witnesses,head}) et leurs targets s'effacent à la fin.
set -u

usage() { echo "usage : red-then-green.sh <session> <sha-témoins> <sha-tête> -- <commande de test…>" >&2; exit 2; }
[ $# -ge 5 ] || usage
session=$1 witness_arg=$2 head_arg=$3
shift 3
[ "$1" = -- ] || usage
shift
cmd=("$@")

repo=${RTG_REPO:-$(git rev-parse --show-toplevel 2>/dev/null)} || true
[ -n "$repo" ] && git -C "$repo" rev-parse --git-dir >/dev/null 2>&1 || { echo "RED-THEN-GREEN REFUSED pas de dépôt (RTG_REPO)" >&2; exit 2; }
pass_re=${RTG_PASS_RE:-'^test .* \.\.\. ok$|^test result: ok\. [1-9][0-9]* passed'}
fail_re=${RTG_FAIL_RE:-'^test .* \.\.\. FAILED$|^test result: FAILED\.'}
poste=${RTG_POSTE:-$HOME/.cache/rag3weaver-build/poste}

logdir=$HOME/.cache/rag3weaver-build/$session
mkdir -p "$logdir"

# A SHA, never a branch name: a name moves while the pass runs.
resolve_sha() {
  case "$1" in
    *[!0-9a-f]*|'') return 1 ;;
  esac
  [ ${#1} -ge 7 ] || return 1
  git -C "$repo" rev-parse --verify --quiet "$1^{commit}"
}
witness_sha=$(resolve_sha "$witness_arg") || { echo "RED-THEN-GREEN REFUSED « $witness_arg » n'est pas le SHA d'un commit (un nom de branche bouge pendant la passe)" >&2; exit 2; }
head_sha=$(resolve_sha "$head_arg") || { echo "RED-THEN-GREEN REFUSED « $head_arg » n'est pas le SHA d'un commit (un nom de branche bouge pendant la passe)" >&2; exit 2; }
log=$logdir/red-then-green-$head_sha.log
: > "$log"

say() { echo "$*" | tee -a "$log"; }
refuse() { say "RED-THEN-GREEN REFUSED $*"; exit 1; }

say "SESSION $session"
say "REPOSITORY $repo"
say "COMMAND ${cmd[*]}${RTG_DIR:+ (dans $RTG_DIR)}"
git -C "$repo" merge-base --is-ancestor "$witness_sha" "$head_sha" || refuse "la tête $head_sha ne descend pas des témoins $witness_sha"

# Plays the command in a worktree detached on `sha`; leaves its output in $out and its exit code in $rc.
run_at() {
  local sha=$1 label=$2
  local wt=$HOME/git_workspaces/$session/rtg-${sha:0:10}-$label
  local target=$logdir/rtg-target-${sha:0:10}-$label
  out=$logdir/rtg-${sha:0:10}-$label.out
  mkdir -p "$HOME/git_workspaces/$session"
  git -C "$repo" worktree add -q --detach "$wt" "$sha" || refuse "le worktree $label n'a pas pu être créé"
  if [ -f "$wt/.gitmodules" ]; then
    git -C "$wt" submodule update -q --init --recursive || { cleanup_wt "$wt" "$target"; refuse "les sous-modules de $label ne s'initialisent pas"; }
  fi
  (
    cd "$wt/${RTG_DIR:-.}" || exit 97
    export CARGO_TARGET_DIR=$target
    if [ "$poste" = none ]; then "${cmd[@]}"; else "$poste" cpu -- "${cmd[@]}"; fi
  ) > "$out" 2>&1
  rc=$?
  cleanup_wt "$wt" "$target"
}

cleanup_wt() {
  git -C "$repo" worktree remove --force "$1" 2>/dev/null
  git -C "$repo" worktree prune
  [ "${RTG_KEEP_TARGETS:-}" = 1 ] || rm -rf -- "$2"
}

# The witnesses: red, and red by a test that ran and failed, not by a build that broke.
run_at "$witness_sha" witnesses
if [ $rc -eq 0 ]; then
  refuse "les témoins $witness_sha sont déjà verts : le témoin ne prouve rien"
fi
if ! grep -Eq "$fail_re" "$out"; then
  tail -n 5 "$out" | sed 's/^/  | /' | tee -a "$log"
  refuse "le rouge des témoins $witness_sha n'est pas celui d'un test (compilation, bâti ?)"
fi
say "WITNESSES $witness_sha RED"
grep -E "$fail_re|panicked at|assertion" "$out" | head -n 6 | sed 's/^/  | /' | tee -a "$log"

# The head: green, and green by a test that ran.
run_at "$head_sha" head
if [ $rc -ne 0 ]; then
  grep -E "$fail_re|panicked at|^error" "$out" | head -n 6 | sed 's/^/  | /' | tee -a "$log"
  refuse "la tête $head_sha est rouge"
fi
if ! grep -Eq "$pass_re" "$out"; then
  refuse "témoin non joué à la tête $head_sha (aucun test passé : un filtre qui ne désigne rien sort « 0 passed » et rc 0)"
fi
say "HEAD $head_sha GREEN"
say "RED-THEN-GREEN GREEN"
exit 0
