#!/usr/bin/env bash
# Tests for listed-hooks: the real guard asks a program that a scratch project lists, and says what it answered.
# Run: tests/hooks/test-listed-hooks.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
export GUARD_LOG_DIR="$T/log"
P="$T/p"; LIST="$P/.settings/project/guards.toml"
mkdir -p "$P/.settings/project" "$P/tools"; git -C "$P" init -q
echo 'PreToolUse = "tools/guard"' > "$LIST"

# is <label> <wanted> <got>
is() { if [ "$2" = "$3" ]; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1: wanted $2, got $3"; FAIL=$((FAIL+1)); fi; }
# does <shell>: what the listed program does
does() { printf '#!/bin/sh\n%s\n' "$1" > "$P/tools/guard"; chmod +x "$P/tools/guard"; }
# run <session> <tool_input json>: OUT and RC of the guard at that call
run() {
  OUT=$(jq -nc --arg s "$1" --arg c "$P" --argjson i "$2" '{session_id: $s, cwd: $c, tool_name: "Bash", tool_input: $i}' \
    | ( cd "$P" && "$HERE/listed-hooks.sh" pretool 2>&1 )); RC=$?
}
says() { case $OUT in *"$1"*) echo yes ;; *) echo no ;; esac; }
LS='{"command": "ls"}'

echo "1. a listed program is asked, and its answer is the guard's"
does 'grep -q "\"command\":\"ls\"" && { echo "not here" >&2; exit 2; }'
run a "$LS"; is "it refuses" "2 not here" "$RC $OUT"
does 'exit 0'
run a "$LS"; is "it lets a call go on" "0 " "$RC $OUT"

echo "2. one that gives no answer is said, and the call goes on"
# Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
does 'exit 75'
run b "$LS"; is "not built" "0 yes" "$RC $(says 'did not judge this call')"
run b "$LS"; is "said once a session" "0 " "$RC $OUT"
rm "$P/tools/guard"
run c "$LS"; is "gone" "0 yes" "$RC $(says 'could not be started')"

echo "3. a broken list refuses all but its own mending"
# Asserts MISSING_SETTINGS_RECORD_SAID.guard_unanswered_said
echo '<<<<<<< ours' > "$LIST"
run d "$LS"; is "a call" "2 yes" "$RC $(says 'Mend that file with Edit')"
run d "$(jq -nc --arg f "$LIST" '{file_path: $f}')"; is "the edit of the list" "0 " "$RC $OUT"
run d '{"command": "LISTED_OK=\"a merge under way\" git status"}'; is "the escape" "0 " "$RC $OUT"

echo; echo "listed-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
