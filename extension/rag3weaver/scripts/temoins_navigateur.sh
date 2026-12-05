#!/bin/bash
# **Les témoins navigateur, leur étape de passe** (c7, 25 octobre 2026) : joués seuls, après la
# lib, sous la feature `navigateur`, jamais dans `cargo test --lib`. Sous la lib entière, les cœurs
# tenus, Chrome sans tête ne rendait pas la page en 20 s : quatre rouges, une charge qu'aucune
# personne devant l'IDE n'aura. Le même témoin, pas affaibli, dans de bonnes conditions.
#
# Les témoins sont ceux que marque `#[cfg_attr(not(feature = "navigateur"), ignore = …)]` dans
# src/ : un témoin neuf qui porte la marque entre dans l'étape sans rien toucher ici.
# RAG3WEAVER_EXIGER_NAVIGATEUR=1 par défaut : sans navigateur, un rouge, jamais un saut.
#
# Usage : scripts/temoins_navigateur.sh [features de la lib]
#   (défaut : $FEATURES, sinon rag3db-native,code,daemon ; `navigateur` s'ajoute)
# La lib du moteur se choisit comme pour la lib (RAG3DB_LIB, scripts/cargo_magasin.sh).
set -u
# The witnesses' names alone, read in `TEMOINS_NAVIGATEUR_SRC` (default: src/): `TEMOINS_NAVIGATEUR_LISTER=1`.
# An attribute is read whole, from its `#[cfg_attr(` to its `)]`, on one line or over several (rustfmt's form); the
# first `fn` after a marked one is the witness. A `#[cfg(not(feature = "navigateur"))]` is no mark.
temoins() {
  find "$1" -name '*.rs' -print0 | xargs -0 awk '
    FNR == 1 { attr = ""; inside = 0; marked = 0 }
    /^[[:space:]]*#\[cfg_attr\(/ { attr = $0; inside = 1 }
    inside && !/^[[:space:]]*#\[cfg_attr\(/ { attr = attr " " $0 }
    inside && /\)\][[:space:]]*$/ {
      inside = 0
      if (attr ~ /not\(feature *= *"navigateur"\)/ && attr ~ /ignore/) marked = 1
      next
    }
    marked && /fn [a-z0-9_]+\(/ { match($0, /fn [a-z0-9_]+\(/); print substr($0, RSTART + 3, RLENGTH - 4); marked = 0 }
  ' | sort -u
}
if [ "${TEMOINS_NAVIGATEUR_LISTER:-0}" = 1 ]; then
  temoins "${TEMOINS_NAVIGATEUR_SRC:-$(cd "$(dirname "$0")/.." && pwd)/src}"
  exit 0
fi
CONFINEUR="$(cd "$(dirname "$0")" && pwd)/confiner_validation.py"
if ! python3 "$CONFINEUR" verifier >/dev/null 2>&1; then
  exec python3 "$CONFINEUR" lancer --delai "${RAG3WEAVER_VALIDATION_TIMEOUT:-600}" -- bash "$0" "$@"
fi
ICI="$(cd "$(dirname "$0")/.." && pwd)"
F="${1:-${FEATURES:-rag3db-native,code,daemon}}"
noms=$(temoins "$ICI/src")
if [ -z "$noms" ]; then
  echo "ROUGE : aucun témoin navigateur marqué dans src/" >&2
  exit 1
fi
echo "▸ témoins navigateur ($(echo $noms | wc -w)) : $(echo $noms | tr '\n' ' ')" >&2
export RAG3WEAVER_EXIGER_NAVIGATEUR="${RAG3WEAVER_EXIGER_NAVIGATEUR:-1}"
cd "$ICI"
# shellcheck disable=SC2086
exec bash scripts/cargo_magasin.sh test --lib --features "$F,navigateur" -- $noms
