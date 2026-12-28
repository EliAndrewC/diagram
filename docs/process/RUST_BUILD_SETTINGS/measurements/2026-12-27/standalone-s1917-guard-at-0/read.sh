#!/bin/sh
# S148's four scripts over any window, their fixed paths made arguments and guard_builds.py counting every opt level, then suites.py.
# usage: read.sh <scratch dir> <name> <from> <to>
set -e
here=$(cd "$(dirname "$0")" && pwd); s148=$here/../../2026-12-26/standalone-s148-long-builds; d=$1; w=$d/$2.json
mkdir -p "$d"
sed "s#'/tmp/standalone-s148-%s.json'%A\[:10\]#sys.argv[3]#" "$s148/phases.py" > "$d/phases.py"
for f in causes guard_builds; do
  sed "s#'/tmp/standalone-s148-2026-12-25.json'#__import__('sys').argv[1]#; s# or x.get('profile')!='opt 2'##" "$s148/$f.py" > "$d/$f.py"
done
python3 "$d/phases.py" "$3" "$4" "$w"
python3 "$s148/long_builds.py" "$w" | sed '/=== each/,$d'
python3 "$d/causes.py" "$w"
python3 "$d/guard_builds.py" "$w"
python3 "$here/suites.py" "$w"
