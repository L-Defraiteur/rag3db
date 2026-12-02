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
echo "VERT  test_check_features ($(printf '%s\n' "$liste" | wc -l) jeux)"
