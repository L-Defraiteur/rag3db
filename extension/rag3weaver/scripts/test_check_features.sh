#!/bin/bash
# **Le témoin des jeux de check_features** (2 décembre 2026, à la demande d'embarquement) : `check_features.sh --jeux`
# liste chaque jeu, son nom et ses features, sans rien bâtir. Le jeu `nect4r` est celui que nect4r compile
# (rag3weaver sans feature par défaut, avec openai-llm et anthropic-llm) : sans lui, un lot de rag3weaver casserait
# nect4r sans qu'aucune attestation ne le voie. Chaque nom est unique ; le jeu sans feature reste.
set -u
ICI="$(cd "$(dirname "$0")/.." && pwd)"
liste=$(timeout 20 bash "$ICI/scripts/check_features.sh" --jeux 2>/dev/null < /dev/null)
rc=$?
echc() { echo "ROUGE test_check_features : $1"; exit 1; }
[ "$rc" = 0 ] || echc "--jeux sort par $rc"
printf '%s\n' "$liste" | grep -qxP 'nect4r\topenai-llm,anthropic-llm' || echc "le jeu nect4r manque : $liste"
printf '%s\n' "$liste" | grep -qxP 'sans-feature\t' || echc "le jeu sans feature manque : $liste"
[ "$(printf '%s\n' "$liste" | wc -l)" -ge 9 ] || echc "moins de neuf jeux : $liste"
doubles=$(printf '%s\n' "$liste" | cut -f1 | sort | uniq -d)
[ -z "$doubles" ] || echc "noms en double : $doubles"
# **Les jeux réduits** (5 décembre 2026) : CHECK_FEATURES_SETS=<jeu>;<jeu> remplace la matrice par ces jeux, ceux que la lib
# ne compile pas (la passe d'un lot applicatif) ; un jeu inconnu de la matrice est refusé, pour qu'une faute de frappe
# n'atteste rien.
reduits=$(CHECK_FEATURES_SETS="rag3db-native;rag3db-native,code" timeout 20 bash "$ICI/scripts/check_features.sh" --jeux 2>/dev/null < /dev/null)
[ "$reduits" = "$(printf 'rag3db-native\trag3db-native\nrag3db-native,code\trag3db-native,code')" ] || echc "jeux réduits : $reduits"
CHECK_FEATURES_SETS="rag3db-natif" timeout 20 bash "$ICI/scripts/check_features.sh" --jeux > /dev/null 2>&1 && echc "un jeu inconnu de la matrice est accepté"
echo "VERT  test_check_features ($(printf '%s\n' "$liste" | wc -l) jeux)"
