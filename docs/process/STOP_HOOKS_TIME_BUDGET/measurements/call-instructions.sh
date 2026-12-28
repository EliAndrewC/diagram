#!/usr/bin/env bash
# call-instructions.sh [<guard>]: the processor instructions, in millions, that a guard spends before and after one ordinary call (`git log`) and
# before a Read, counted by valgrind's callgrind, so the machine's load does not move them. The guard: the shipped one, unless one is named.
set -euo pipefail
guard=${1:-$HOME/.cache/l7r-tools/good/l7r-guard}
d=$(mktemp -d); trap 'rm -rf "$d"' EXIT
mkdir "$d/log"; : > "$d/t.jsonl"
export GUARD_LOG_DIR=$d/log L7R_EVENTS_DIR=$d/log MEASURE_STATE_DIR=$d/log L7R_ATTEMPTS_ROOT=$d L7R_GUARD_HOOK=1 L7R_SELF_CHECK=1
bash='"tool_name":"Bash","tool_input":{"command":"git log --oneline -3"}'
read='"tool_name":"Read","tool_input":{"file_path":"'$PWD'/rust/guard/src/lib.rs"}'
count() {
  printf '{"hook_event_name":"%s","session_id":"count","transcript_path":"%s","cwd":"%s","tool_use_id":"toolu_count",%s,"tool_response":{"stdout":"a","stderr":""}}' \
    "$1" "$d/t.jsonl" "$PWD" "$2" > "$d/in"
  "$guard" "$1" < "$d/in" > /dev/null   # what a first call keeps for the next is made here
  valgrind --tool=callgrind --callgrind-out-file=/dev/null "$guard" "$1" < "$d/in" 2>&1 > /dev/null |
    awk -v at="$1 $3" '/Collected/ {printf "%s %.1f\n", at, $NF / 1e6}'
}
count PreToolUse "$bash" Bash
count PostToolUse "$bash" Bash
count PreToolUse "$read" Read
