#!/usr/bin/env bash
# Témoin de charge.py (30 nov. 2026) : chaque échantillon dit la mémoire disponible (MemAvailable) et le nombre de
# lourds du poste en cours ; le résumé d'une passe dit le minimum de la mémoire disponible, horodaté, avec les lourds
# en cours à ce moment, et le pic de lourds. Pour qu'un rouge sous charge dise si la mémoire s'est effondrée pendant
# que d'autres sessions chargeaient la machine.
set -u
ICI=$(cd "$(dirname "$0")" && pwd); C="$ICI/../charge.py"
X=$(mktemp -d); trap 'rm -rf "$X"' EXIT
echec=0
cas() { if [ "$1" = 0 ]; then echo "OK     $2"; else echo "ÉCHEC  $2"; echec=1; fi; }

# Un échantillon : les colonnes dispo_mo et lourds, une place tenue par un processus vivant et une par un mort.
mkdir -p "$X/verrous/fiches"
sleep 30 & vivant=$!
echo "tient cpu depuis 21:00:00 — cargo test" > "$X/verrous/fiches/$vivant"
echo "tient cpu depuis 21:00:00 — mort" > "$X/verrous/fiches/999999999"
echo "attend cpu depuis 21:00:00 — en file" > "$X/verrous/fiches/$$"
POSTE_LOCK_DIR="$X/verrous" python3 "$C" --une-fois > "$X/une.tsv"
kill "$vivant" 2>/dev/null
python3 - "$X/une.tsv" <<'P'
import sys
l = [x.rstrip("\n").split("\t") for x in open(sys.argv[1])]
h, v = l[0], l[1]
d = dict(zip(h, v))
ok = d.get("lourds") == "1" and d.get("dispo_mo", "").isdigit() and int(d["dispo_mo"]) > 0
print(f"  dispo_mo={d.get('dispo_mo')} lourds={d.get('lourds')}")
sys.exit(0 if ok else 1)
P
cas $? "un échantillon dit la mémoire disponible et un lourd en cours (le mort et celui en file ne comptent pas)"

# Le résumé : le minimum de dispo_mo, horodaté, avec les lourds à ce moment ; le pic de lourds.
printf 'heure\tram%%\tswap_mo\tdispo_mo\tlourds\n21:00:00\t40\t100\t60000\t1\n21:00:05\t70\t900\t2100\t3\n21:00:10\t50\t500\t30000\t4\n' > "$X/passe.tsv"
python3 "$C" --resume "$X/passe.tsv" > "$X/resume.txt"
grep -q 'minimum mémoire disponible *2100 Mo (à 21:00:05, 3 lourds en cours)' "$X/resume.txt"
cas $? "le résumé dit le minimum de la mémoire disponible, son heure et les lourds en cours ($(grep -m1 disponible "$X/resume.txt" | sed 's/^ *//'))"
grep -q 'pic lourds du poste *4 (à 21:00:10)' "$X/resume.txt"
cas $? "le résumé dit le pic de lourds du poste ($(grep -m1 'lourds du poste' "$X/resume.txt" | sed 's/^ *//'))"
# Un journal d'avant, sans ces colonnes, se résume comme avant.
printf 'heure\tram%%\n21:00:00\t40\n' > "$X/ancien.tsv"
python3 "$C" --resume "$X/ancien.tsv" > "$X/ancien.txt" 2>&1 && grep -q 'pic RAM' "$X/ancien.txt" && ! grep -q disponible "$X/ancien.txt"
cas $? "un journal sans ces colonnes se résume comme avant"
exit $echec
