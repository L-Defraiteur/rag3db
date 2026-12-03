#!/bin/bash
# Only the two phases never qualified in J04. No build, transaction replay or SDK update.
set -euo pipefail
W=$HOME/git_workspaces/hotfixs/02-12-2026-file-d-eviction
B=$W/build/release
J=${1:?fresh journal directory required}
CONTROL=${2:?exact published control HEAD required}
PRIOR=$HOME/.cache/rag3weaver-build/mesures-hotfixs/file-d-eviction-reprise-02dec-04
SOURCE=a57fe60a6bdd280d72bce8bb47fe6e5192183a49
cd "$W"
[[ $(git rev-parse HEAD) = "$CONTROL" && $(git rev-parse origin/eviction-queue-untouched) = "$CONTROL" && -z $(git status --porcelain) ]]
git diff --exit-code "$SOURCE" HEAD -- src test extension/vector cmake CMakeLists.txt
mkdir "$J"
fail() { printf 'ROUGE %s\n' "$1" >> "$J/resume.log"; exit 1; }
trap 'fail signal' TERM INT
python3 - "$PRIOR/prior-and-artifacts.json" "$J" "$CONTROL" <<'PY'
import sys,json,hashlib
from pathlib import Path
prior=json.loads(Path(sys.argv[1]).read_text());assert prior['source']=='a57fe60a6bdd280d72bce8bb47fe6e5192183a49'
for name,record in prior['artifacts'].items():
 p=Path(name)
 with p.open('rb') as f:h=hashlib.file_digest(f,'sha256').hexdigest()
 assert p.stat().st_size==record['bytes'] and h==record['sha256'],name
with (Path(sys.argv[2])/'admission.json').open('x') as out:json.dump(dict(source=prior['source'],control=sys.argv[3],unchanged_artifacts=prior['artifacts'],prior_transactions_replayed=False),out,indent=2)
PY
for phase in vector e2e; do
 if [[ $phase = vector ]]; then ROOT=extension/vector/test/test_files; else ROOT=test/test_files; fi
 printf 'START %s source=%s\n' "$phase" "$SOURCE" >> "$J/resume.log"
 # checkGtestParams only examines argv[1]: filter MUST precede the XML option.
 (cd "$B/test/runner" && E2E_TEST_FILES_DIRECTORY="$ROOT" ./e2e_test '--gtest_filter=*' --gtest_output=xml:"$J/$phase.xml" --gtest_fail_fast) > "$J/$phase.log" 2>&1 || fail "$phase native"
 python3 - "$J/$phase.xml" <<'PY' || fail "$phase XML"
import sys,xml.etree.ElementTree as E
r=E.parse(sys.argv[1]).getroot();c=list(r.iter('testcase'))
assert c and int(r.get('tests','0'))==len(c),'empty/mismatched test inventory'
assert int(r.get('disabled','-1'))==0 and int(r.get('failures','-1'))==0 and int(r.get('errors','-1'))==0
assert all(x.get('status')=='run' and x.get('result')=='completed' for x in c)
assert not any(list(r.iter(tag)) for tag in ['failure','error','skipped'])
print(sys.argv[1],len(c),'passed; no skip/disabled/error')
PY
 printf 'PASS %s\n' "$phase" >> "$J/resume.log"
done
printf 'VERT phases vector/e2e only; prior verdicts unchanged\n' >> "$J/resume.log"
