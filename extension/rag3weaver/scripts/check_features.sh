#!/bin/bash
# **Les jeux de features sous lesquels `cargo check --tests` doit passer.**
# Une suite e2e est un module du binaire unique (tests/e2e/main.rs) : une
# suite dont le `#![cfg]` oublie une feature qu'elle emploie (common::burn
# sous burn-embedder) casse la compilation de tout le binaire sous un jeu qui
# ne l'a pas. Chaque jeu employé par une suite, un script ou une session est
# vérifié ici (11 octobre 2026, master rouge sous le jeu de G). À jouer avant
# tout hash qui touche tests/ ou les features.
#
# Usage : scripts/check_features.sh   (depuis extension/rag3weaver). La lib
# est celle du magasin, choisie comme pour run_e2e.sh (`exporter_la_lib`,
# `RAG3DB_LIB=bati|courant|<id>`) : un rebâti en place de build/lecteurs-csv
# ne la change pas pendant le contrôle (lot 3d).
#
# En CI (18 octobre 2026), ni magasin ni dossier de bâti : `RAG3DB_LIB=statique`
# laisse la crate rag3db bâtir le moteur en statique, comme le paquet npm ;
# `CHECK_FEATURES_LOGS=<dossier>` y garde la sortie de chaque jeu (un rouge se
# lit) ; `CHECK_FEATURES_TIMEOUT` (secondes, 1800 par défaut) borne chaque jeu,
# le premier bâtissant tout le moteur.
set -u
JEUX=(
  # Le vrai minimum et le client HTTP, sans moteur ni outils de code.
  ""
  "daemon"
  # L'hôte natif sans les outils de code.
  "rag3db-native,daemon"
  # Celui de run_e2e.sh, la batterie.
  "rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres"
  # Le même, avec les suites qui appellent un vrai modèle.
  "rag3db-native,burn-embedder,burn-ocr,code,daemon,postgres,openai-llm,anthropic-llm"
  # Sans embarqueur local : le jeu du paquet npm (G) et des postes sans carte.
  "rag3db-native,code,daemon,openai-llm"
  # Le minimum natif du backend de code.
  "rag3db-native,code"
  # Le natif seul, sans le code : le contrôle à part qu'on oubliait (un import
  # qui ne sert que sous `code` y devient une erreur ; 11 octobre 2026).
  "rag3db-native"
  # Ce que nect4r compile (2 décembre 2026, embarquement) : rag3weaver sans feature par défaut, avec les deux clients
  # de modèle ; un lot qui casserait nect4r rougit ici, pas au prochain déplacement de son `rev`.
  "nect4r:openai-llm,anthropic-llm"
)
# **Reduced sets** (5 Dec. 2026, Lucie's rule for applicative lots): CHECK_FEATURES_SETS="<set>;<set>" plays only these sets
# of the matrix, the ones the whole lib does not compile; a set the matrix does not hold is refused, so that a typo attests
# nothing. The journal says it under its head (« SETS reduced: … »), and the pusher refuses such an attestation to a heavy lot.
if [ -n "${CHECK_FEATURES_SETS:-}" ]; then
  reduced=()
  IFS=';' read -ra requested <<< "$CHECK_FEATURES_SETS"
  for wanted in "${requested[@]}"; do
    found=""; for jeu in "${JEUX[@]}"; do [ "$jeu" = "$wanted" ] && found=1; done
    [ -n "$found" ] || { echo "ROUGE  CHECK_FEATURES_SETS : « $wanted » n'est pas un jeu de la matrice" >&2; exit 2; }
    reduced+=("$wanted")
  done
  JEUX=("${reduced[@]}")
fi
# Un jeu s'écrit `features` ou `nom:features` ; son nom, sinon ses features, sinon « sans-feature ».
nom_du_jeu() { case "$1" in *:*) echo "${1%%:*}" ;; "") echo sans-feature ;; *) echo "$1" ;; esac; }
features_du_jeu() { case "$1" in *:*) echo "${1#*:}" ;; *) echo "$1" ;; esac; }
# `--jeux` : chaque jeu, son nom et ses features séparés d'une tabulation, sans rien bâtir (le témoin les lit).
if [ "${1:-}" = --jeux ]; then
  for jeu in "${JEUX[@]}"; do printf '%s\t%s\n' "$(nom_du_jeu "$jeu")" "$(features_du_jeu "$jeu")"; done
  exit 0
fi
ICI="$(cd "$(dirname "$0")/.." && pwd)"
# La tête jouée et l'état de l'arbre, en tête du journal (20 novembre 2026) : le pousseur exige ce journal, joué sur la
# tête déposée, arbre propre, comme attestation d'un lot rust.
echo "TÊTE $(git -C "$ICI" rev-parse HEAD 2>/dev/null)"
[ -n "${CHECK_FEATURES_SETS:-}" ] && echo "SETS reduced: $CHECK_FEATURES_SETS"
if [ -z "$(git -C "$ICI/../.." status --porcelain --untracked-files=no -- . ':!extension/rag3weaver/codeparsers' 2>/dev/null)" ]; then echo "ARBRE propre"; else echo "ARBRE modifié"; fi
. "$ICI/scripts/garde_target.sh"
garder_le_target "${CARGO_TARGET_DIR:-$ICI/target}" "$ICI" || exit 2
. "$ICI/scripts/lib_du_magasin.sh"
if [ "${RAG3DB_LIB:-}" = statique ]; then
  unset RAG3DB_SHARED RAG3DB_LIBRARY_DIR RAG3DB_INCLUDE_DIR
  echo "▸ moteur bâti en statique par la crate rag3db (RAG3DB_LIB=statique)" >&2
else
  exporter_la_lib || exit 2
fi
[ -n "${CHECK_FEATURES_LOGS:-}" ] && mkdir -p "$CHECK_FEATURES_LOGS"
refuser() {
  echo "CHECK_FEATURES ROUGE $1"
  exit 1
}
# Les tickets : chaque en-tête complet, et son état d'accord avec son dossier
# (l'index se génère, il ne se compte plus à la main) ; puis le témoin du contrôle.
if ! python3 "$ICI/scripts/check_tickets.py" "$ICI/../.."; then
  refuser tickets
fi
if ! python3 "$ICI/scripts/test_check_tickets.py" > /dev/null 2>&1; then
  refuser test_check_tickets
fi
# Les scripts de procédure ne nomment aucun worktree à plat en dur (20 novembre 2026, c7) : ils prennent leur arbre en
# argument ou le créent sous ~/git_workspaces/<session>/<date>-<nom> ; puis le témoin du contrôle.
if ! bash "$ICI/../../tools/poste/chemins_a_plat.sh" "$ICI/../.."; then
  refuser chemins_a_plat
fi
if ! bash "$ICI/../../tools/poste/test_chemins_a_plat.sh" > /dev/null 2>&1; then
  refuser test_chemins_a_plat
fi
# Les règles de l'analyse (page 06 d'everything declarative, § 13) : un lot qui change l'analyse monte
# REGLES_DE_L_ANALYSE ou dit « sans effet sur l'analyse » ; puis le témoin de la garde.
if ! python3 "$ICI/scripts/check_regles_de_l_analyse.py" --depot "$ICI/../.."; then
  refuser regles_de_l_analyse
fi
if ! python3 "$ICI/scripts/test_check_regles_de_l_analyse.py" > /dev/null 2>&1; then
  refuser test_check_regles_de_l_analyse
fi
# The search_code parity comparator (the bench's judge): its witness, on hand-written relevés.
if ! python3 -B "$ICI/scripts/test_parite_search_code.py" > /dev/null 2>&1; then
  refuser test_parite_search_code
fi
# Vector parity by tolerance (the same text in a batch of another shape gives other last bits): its witness.
if ! python3 -B "$ICI/scripts/test_vector_parity.py" > /dev/null 2>&1; then
  refuser test_vector_parity
fi
# Le lanceur possède et libère son état de fixture ; le garde doit rester
# rouge pour les résidus étrangers et les défauts de nettoyage.
if ! timeout 60 bash "$ICI/scripts/test_etat_suite_e2e.sh"; then
  refuser test_etat_suite_e2e
fi
if ! bash "$ICI/scripts/test_check_features.sh" > /dev/null 2>&1; then
  refuser test_check_features
fi
for entree in "${JEUX[@]}"; do
  nom="$(nom_du_jeu "$entree")"
  jeu="$(features_du_jeu "$entree")"
  sortie=/dev/null
  [ -n "${CHECK_FEATURES_LOGS:-}" ] && sortie="$CHECK_FEATURES_LOGS/${nom//,/+}.log"
  if timeout "${CHECK_FEATURES_TIMEOUT:-1800}" python3 -B "$ICI/scripts/cargo_garde.py" check --tests --no-default-features --features "$jeu" > "$sortie" 2>&1; then
    echo "VERT  $nom"
  else
    echo "ROUGE $nom   (cargo check --tests --no-default-features --features $jeu)"
    refuser "$nom"
  fi
done
# **La conclusion en une ligne, la dernière** : une commande de push lit
# celle-ci et le code de sortie, jamais un compte de lignes VERT (le nombre de
# jeux change ; quatre verts et un rouge sont passés pour un vert le
# 11 octobre au soir).
echo "CHECK_FEATURES VERT ${#JEUX[@]}/${#JEUX[@]}"
