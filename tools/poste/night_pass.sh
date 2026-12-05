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
branch=night/$name
if g checkout -q -b "$branch" && g add "$f" && g -c user.email=luciedefraiteur@gmail.com -c user.name="Lucie Defraiteur" commit -qm "Ticket : la passe complète de nuit rougit sur master ${target:0:10}" \
  && timeout 120 git -C "$WT" push -q origin "HEAD:refs/heads/$branch"; then
  head=$(g rev-parse HEAD)
  out=$(bash "$PUSHER" enqueue "night-$day-${target:0:10}" "$branch" "$head" docs - - - - night 2>&1)
  say "ticket $f : $(echo "$out" | tail -1)"
else
  say "ticket $f : le commit ou le push a échoué ; le ticket reste dans $WT"
fi
g checkout -q --detach "$target"
for a in $authors; do
  mkdir -p "$PD/inbox"
  printf 'nuit\t%s\tla passe complète de nuit désigne ton lot (%s) : %s — ticket %s, journaux %s\n' "$culprits" "${first_red:0:10}" "$red_line" "$f" "$red_journal" >> "$PD/inbox/$a.txt"
done
exit 1
