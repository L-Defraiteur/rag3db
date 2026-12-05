#!/bin/bash
# Témoin de night_pass.sh (la passe complète de master, la nuit ; 5 décembre 2026) : une origine jetable, quatre lots
# atterris dans le landed.tsv d'un faux pousseur, une fausse passe dont l'issue se lit par commit, un faux pusher.sh qui
# note le dépôt du ticket. Chaque cas dit vert ou ROUGE.
# Usage : bash tools/poste/test_night_pass.sh [chemin de night_pass.sh] — sortie 0 si tout est vert.
set -u
X=$(realpath "${1:-$(dirname "$0")/night_pass.sh}" 2>/dev/null)
[ -f "$X" ] || { echo "ROUGE  night_pass.sh absent : ${1:-$(dirname "$0")/night_pass.sh}"; exit 1; }
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
export LANG=C.UTF-8 LC_ALL=C.UTF-8
red=0
ok() { echo "vert   $1"; }
ko() { echo "ROUGE  $1"; red=1; }
git init -q --bare -b master "$D/origin.git"
git clone -q "$D/origin.git" "$D/author" 2>/dev/null
cd "$D/author" && git config user.email t@t && git config user.name t
mkdir -p extension/rag3weaver docs/tickets && echo base > extension/rag3weaver/a.txt
git add -A && git commit -qm base && git push -q origin HEAD:master
BASE=$(git rev-parse HEAD)
mkdir -p "$D/ws" "$D/journals" "$D/pusher/inbox" "$D/state"
git clone -q "$D/origin.git" "$D/ws/night" 2>/dev/null
git -C "$D/ws/night" checkout -q --detach
# The fake pass: its outcome by the commit it plays ($D/outcomes: « <sha> VERT|ROUGE|ENV », VERT otherwise).
cat > "$D/pass.sh" <<'P'
#!/bin/bash
h=$(git -C "$PUSHER_WORKSPACES/$1" rev-parse HEAD); echo "$h" >> "$PLAYS"
o=$(awk -v h="$h" '$1 == h {print $2}' "$OUTCOMES" 2>/dev/null); o=${o:-VERT}
[ "$o" = ENV ] && exit 3
mkdir -p "$PUSHER_JOURNALS_ROOT/$2"
case "$o" in VERT) echo VERT ;; *) echo "ROUGE lib (code=101)" ;; esac >> "$PUSHER_JOURNALS_ROOT/$2/resume.log"
P
printf '#!/bin/bash\necho "$*" >> "%s"\necho "déposé : $2 (docs), 1 lot(s) dans la file"\n' "$D/enqueued" > "$D/pusher.sh"
export PUSHER_WORKSPACES=$D/ws PUSHER_JOURNALS_ROOT=$D/journals NIGHT_STATE=$D/state NIGHT_PASS=$D/pass.sh NIGHT_POSTE= \
  NIGHT_PUSHER_DIR=$D/pusher NIGHT_PUSHER=$D/pusher.sh PLAYS=$D/plays OUTCOMES=$D/outcomes
: > "$D/plays"; : > "$D/outcomes"; : > "$D/enqueued"; : > "$D/pusher/landed.tsv"; : > "$D/pusher/log.tsv"
night() { : > "$D/plays"; bash "$X" night > "$D/out" 2>&1; }
plays() { grep -c . "$D/plays"; }

night
[ "$(cat "$D/state/green" 2>/dev/null)" = "$BASE" ] && [ "$(plays)" = 1 ] && ok "la première nuit verte devient la borne" || ko "première nuit : borne « $(cat "$D/state/green" 2>/dev/null) », $(plays) passe(s) ; $(tail -1 "$D/out")"
night
[ "$(plays)" = 0 ] && grep -q 'rien n.est joué' "$D/state/night.log" && ok "une nuit sans changement de master ne joue rien" || ko "nuit sans changement : $(plays) passe(s)"

# Four lots land; the third makes master red.
heads=()
for i in 1 2 3 4; do
  echo "lot $i" > "$D/author/extension/rag3weaver/l$i.txt"; git -C "$D/author" add -A; git -C "$D/author" commit -qm "lot $i"
  git -C "$D/author" push -q origin HEAD:master; h=$(git -C "$D/author" rev-parse HEAD); heads+=("$h")
  printf 'lot-%s\t%s\t%s\t-\t-\t-\n' "$i" "$h" "$h" >> "$D/pusher/landed.tsv"
  printf '2026-12-05T1%s:00:00\tlot-%s\tdéposé\tbranche-%s %s rust, applicatif par author-%s\n' "$i" "$i" "$i" "${h:0:10}" "$i" >> "$D/pusher/log.tsv"
done
printf '%s ROUGE\n%s ROUGE\n' "${heads[2]}" "${heads[3]}" > "$D/outcomes"
night
grep -q "^premier rouge	${heads[2]}$" "$D/state/red.txt" && grep -q "^lots	lot-3$" "$D/state/red.txt" && grep -q "^auteurs	author-3$" "$D/state/red.txt" \
  && ok "la bissection désigne le troisième lot et son auteur" || ko "bissection : $(tr '\n' '|' < "$D/state/red.txt" 2>/dev/null)"
[ "$(plays)" = 3 ] && ok "trois passes : master, puis deux de bissection sur quatre atterrissages" || ko "passes de la bissection : $(plays)"
[ "$(cat "$D/state/green")" = "$BASE" ] && ok "un rouge ne déplace pas la borne verte" || ko "borne déplacée par un rouge"
grep -q "^enqueue night-[0-9-]*-${heads[3]:0:10} night/[^ ]* [0-9a-f]* docs - - - - night$" "$D/enqueued" \
  && ok "le ticket est déposé au pousseur comme lot docs" || ko "dépôt du ticket : $(cat "$D/enqueued")"
b=$(awk '{print $3}' "$D/enqueued" | tail -1)
t=$(git -C "$D/author" fetch -q origin "$b" 2>/dev/null && git -C "$D/author" show --name-only --format= FETCH_HEAD | grep '^docs/tickets/')
[ -n "$t" ] && git -C "$D/author" show "FETCH_HEAD:$t" | grep -q 'lot-3' && git -C "$D/author" show "FETCH_HEAD:$t" | grep -q '^- \*\*Pour\*\* : author-3$' \
  && ok "le ticket, poussé sur sa branche, nomme le lot et son porteur" || ko "ticket : branche « $b », fichier « $t »"
[ "$(git -C "$D/author" rev-parse origin/master 2>/dev/null)" = "${heads[3]}" ] && ok "master n'est pas touché" || ko "master a bougé"
grep -q "^nuit	lot-3	" "$D/pusher/inbox/author-3.txt" 2>/dev/null && [ ! -e "$D/pusher/inbox/author-1.txt" ] \
  && ok "l'auteur désigné, et lui seul, a une ligne dans sa boîte" || ko "boîtes : $(ls "$D/pusher/inbox")"

# An environment red on master: said, neither bisection nor ticket.
echo "lot 5" > "$D/author/extension/rag3weaver/l5.txt"; git -C "$D/author" add -A; git -C "$D/author" commit -qm "lot 5"; git -C "$D/author" push -q origin HEAD:master
h5=$(git -C "$D/author" rev-parse HEAD); echo "$h5 ENV" >> "$D/outcomes"; : > "$D/enqueued"
night
[ "$(plays)" = 1 ] && [ ! -s "$D/enqueued" ] && tail -1 "$D/state/night.log" | grep -q "rouge d'environnement" \
  && ok "un rouge d'environnement est dit, sans bissection ni ticket" || ko "rouge d'environnement : $(plays) passe(s), dépôt « $(cat "$D/enqueued") »"
exit $red
