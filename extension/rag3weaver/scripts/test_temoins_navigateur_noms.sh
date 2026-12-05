#!/bin/bash
# **Which tests are browser witnesses** (5 December 2026): `temoins_navigateur.sh` plays every test marked
# `#[cfg_attr(not(feature = "navigateur"), ignore = …)]`, written on one line or over several (rustfmt's form). A
# witness it does not list is never played, and the pusher then reads « pas vu ok » on a lot whose pass was green
# (card-ack, 5 December). A `#[cfg(not(feature = "navigateur"))]` on a helper is no witness.
set -u
ICI="$(cd "$(dirname "$0")" && pwd)"
D=$(mktemp -d); trap 'rm -rf "$D"' EXIT
mkdir -p "$D/src/a"
cat > "$D/src/a/one_line.rs" <<'R'
#[test]
#[cfg_attr(not(feature = "navigateur"), ignore = "témoin navigateur : étape séparée")]
fn a_witness_on_one_line() {}
R
cat > "$D/src/a/several_lines.rs" <<'R'
#[test]
#[cfg_attr(
    not(feature = "navigateur"),
    ignore = "témoin navigateur : étape séparée"
)]
fn a_witness_over_several_lines() {
    let x = 1;
}

#[cfg(not(feature = "navigateur"))]
fn a_helper_that_is_no_witness() {}

#[test]
fn an_ordinary_test() {}
R
got=$(TEMOINS_NAVIGATEUR_LISTER=1 TEMOINS_NAVIGATEUR_SRC="$D/src" bash "$ICI/temoins_navigateur.sh" 2>/dev/null | sort | tr '\n' ' ')
want="a_witness_on_one_line a_witness_over_several_lines "
if [ "$got" = "$want" ]; then
  echo "VERT : les témoins navigateur sont listés, sur une ligne ou sur plusieurs, et rien d'autre"
else
  echo "ROUGE : témoins listés « $got », attendus « $want »"
  exit 1
fi
