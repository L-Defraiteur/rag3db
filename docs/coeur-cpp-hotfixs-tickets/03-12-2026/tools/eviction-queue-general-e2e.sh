#!/bin/bash
# General e2e only. Disabled names are inventoried before execution and never counted as passes.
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
python3 - "$PRIOR/prior-and-artifacts.json" "$B/test/runner/e2e_test" <<'PY'
import sys,json,hashlib
from pathlib import Path
prior=json.loads(Path(sys.argv[1]).read_text());p=Path(sys.argv[2]);record=prior['artifacts'][str(p)]
with p.open('rb') as f:h=hashlib.file_digest(f,'sha256').hexdigest()
assert p.stat().st_size==record['bytes'] and h==record['sha256']
PY
(cd "$B/test/runner" && E2E_TEST_FILES_DIRECTORY=test/test_files timeout 120 ./e2e_test --gtest_list_tests) > "$J/inventory.log" 2>&1 || fail inventory
python3 - "$J" "$CONTROL" <<'PY' || fail 'inventory contract'
import sys,json,re
from pathlib import Path
j=Path(sys.argv[1]);suite=None;names=[];disabled=[]
for line in (j/'inventory.log').read_text().splitlines():
 if re.fullmatch(r'[^\s]+\.',line):suite=line[:-1]
 elif line.startswith('  ') and not line.startswith('    '):
  case=line.strip().split(' #',1)[0]
  if not re.fullmatch(r'\S+',case):continue
  assert suite is not None
  name=suite+'.'+case;names.append(name)
  if any(p.startswith('DISABLED_') for p in suite.split('/')+case.split('/')):disabled.append(name)
assert names and len(names)==len(set(names)) and len(disabled)<len(names)
with (j/'inventory.json').open('x') as out:json.dump(dict(source='a57fe60a6bdd280d72bce8bb47fe6e5192183a49',control=sys.argv[2],names=names,disabled_nonqualified=disabled,runnable=len(names)-len(disabled)),out,indent=2)
print('inventoried',len(names),'runnable',len(names)-len(disabled),'disabled NON QUALIFIED',len(disabled))
PY
printf 'START general e2e; inventory published before native invocation\n' >> "$J/resume.log"
(cd "$B/test/runner" && E2E_TEST_FILES_DIRECTORY=test/test_files ./e2e_test '--gtest_filter=*' --gtest_output=xml:"$J/e2e.xml" --gtest_fail_fast) > "$J/e2e.log" 2>&1 || fail 'e2e native'
python3 - "$J" <<'PY' || fail 'e2e XML'
import sys,json,xml.etree.ElementTree as E
from pathlib import Path
j=Path(sys.argv[1]);inv=json.loads((j/'inventory.json').read_text());r=E.parse(j/'e2e.xml').getroot();cs=list(r.iter('testcase'))
rows={c.get('classname')+'.'+c.get('name'):c for c in cs}
assert len(rows)==len(cs) and set(rows)==set(inv['names']) and int(r.get('tests','0'))==len(cs)
assert not any(list(r.iter(t)) for t in ['failure','error','skipped'])
assert int(r.get('failures','-1'))==0 and int(r.get('errors','-1'))==0
for name,c in rows.items():
 if name in inv['disabled_nonqualified']:assert c.get('status')=='notrun' and c.get('result')=='suppressed'
 else:assert c.get('status')=='run' and c.get('result')=='completed'
assert int(r.get('disabled','-1'))==len(inv['disabled_nonqualified'])
with (j/'qualification.json').open('x') as out:json.dump(dict(status='RUNNABLE_GENERAL_E2E_PASSED',passed=inv['runnable'],disabled_nonqualified=inv['disabled_nonqualified'],source=inv['source'],prior_verdicts_unchanged=True),out,indent=2)
print(inv['runnable'],'real cases passed; disabled names remain NON QUALIFIED')
PY
printf 'VERT executable general e2e scope only; disabled cases NON QUALIFIED\n' >> "$J/resume.log"
