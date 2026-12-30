#!/bin/bash
set -eu
cp=$(python3 - <<'PY'
from pathlib import Path
import re
paths={}
def key(p):
 return tuple(int(s) for s in re.findall('[0-9]+',p.parts[-3]))
for root in (Path.home()/'.gradle/caches/modules-2/files-2.1',Path('.tools/gradle/caches/modules-2/files-2.1')):
 for p in root.glob('*/*/*/*/*.jar'):
  n=p.parts[-5:-3]
  if n not in paths or key(paths[n]) < key(p): paths[n]=p
print(':'.join(str(p) for n,p in sorted(paths.items(),key=lambda t:('bundletool' not in t[0],'protobuf-java' not in t[0],t[0]))))
PY
)
exec java -cp "$cp" com.android.tools.build.bundletool.BundleToolMain "$@"
