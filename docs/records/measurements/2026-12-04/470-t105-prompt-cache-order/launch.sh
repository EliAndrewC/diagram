#!/bin/bash
# launch.sh LABEL CWD [extra claude args...]  -> one headless launch, prints LABEL cwd first-request usage
label=$1; cwd=$2; shift 2
out=/tmp/claude-1000/-diagram/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/scratchpad/470-t105/$label.jsonl
nonce=$(head -c6 /dev/urandom | od -An -tx1 | tr -d ' \n')
( cd "$cwd" && claude -p "Reply with the single word OK. ($nonce)" --permission-mode bypassPermissions \
   --output-format stream-json --verbose --max-turns 1 --no-session-persistence "$@" ) > "$out" 2>&1
python3 -I - "$out" "$label" "$cwd" <<'PY'
import json,sys
first=None
for l in open(sys.argv[1]):
    try: d=json.loads(l)
    except: continue
    if d.get('type')=='assistant':
        first=d['message'].get('usage'); break
u=first or {}
print(f"{sys.argv[2]:14s} {sys.argv[3]:40s} read={u.get('cache_read_input_tokens')} create={u.get('cache_creation_input_tokens')} input={u.get('input_tokens')}")
PY
