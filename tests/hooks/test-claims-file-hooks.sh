#!/usr/bin/env bash
# Tests for claims-file-hooks.sh (feature 376 FR-002): every hand route to the research claims sheet is refused with
# the FR-001 commands; the commands themselves pass. Every case drives the REAL hook with a REAL payload.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/claims-file-hooks.sh"
PASS=0; FAIL=0
LOGROOT=$(mktemp -d); export GUARD_LOG_DIR="$LOGROOT"
trap 'rm -rf "$LOGROOT"' EXIT
SHEET=/diagram/.worktrees/RESEARCH-CLAIMS.md

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
bash_cmd() { OUT=$(jq -nc '{"tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" | "$HOOK" pretool 2>&1); RC=$?; }
file_tool() { OUT=$(jq -nc '{"tool_name":$ARGS.positional[0],"tool_input":{"file_path":$ARGS.positional[1]}}' --args -- "$1" "$2" | "$HOOK" pretool 2>&1); RC=$?; }

echo "1. every hand route to the sheet is refused, naming the tool"
# Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
for c in "cat $SHEET" "grep -n 0060 $SHEET" "tail -5 $SHEET" "echo 'x | 376 | Q=0060' >> $SHEET" "sed -i 's/a/b/' $SHEET" \
         "make lines FILE=$SHEET KEY=homesteads" "make append FILE=$SHEET LINE='x | 376 | Q=0060'" \
         "echo x | awk 'BEGIN{print \"x\" > \"$SHEET\"}'" "echo \"\$(cat $SHEET)\"" \
         "cut -d'|' -f1 $SHEET" "sort -o $SHEET x" "tac $SHEET" "dd if=x of=$SHEET" "ln -sf x $SHEET" "ls > $SHEET" \
         "S=$SHEET; tac \$S" $'python3 - <<\'EOF\'\nopen("'"$SHEET"$'", "w")\nEOF'; do
  bash_cmd "$c"
  [ "$RC" -eq 2 ] && seen OUT -q 'make research-claims Q=' && ok "refused: ${c:0:40}" || no "passed: $c" "(rc=$RC)"
done
for t in Read Edit Write; do
  file_tool "$t" "$SHEET"
  [ "$RC" -eq 2 ] && seen OUT -q "make research-claim Q=" && ok "refused: the $t tool on the sheet" || no "the $t tool passed" "(rc=$RC)"
done

echo "2. the tool's own commands, and everything else, pass"
# Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
for c in 'make research-claims Q="0060 0246"' 'make research-claim Q="0060" FEATURE=376' 'make research-claim Q=0060 FEATURE=376 STATUS=done' "cat /diagram/.worktrees/other.md" "make lines FILE=handoff.md KEY=0060"; do
  bash_cmd "$c"
  [ "$RC" -eq 0 ] && ok "passes: ${c:0:44}" || no "refused: $c" "(rc=$RC)"
done
file_tool Read /diagram/.worktrees/pages/CLAUDE.md
[ "$RC" -eq 0 ] && ok "a Read of another file passes" || no "an unrelated Read was refused" "(rc=$RC)"

echo "3. a MENTION is not an invocation; there is no escape; a refusal is recorded"
# Asserts LARGE_FILE_EDITED_BY_TOOL.mention_passes.
# Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
for c in 'grep -rn "RESEARCH-CLAIMS" docs/' 'grep -rn RESEARCH-CLAIMS.md docs/' "git -C /x commit -m 'the sheet RESEARCH-CLAIMS.md is tooled now'" "echo see RESEARCH-CLAIMS.md in the docs" \
         "make task-add F=463 TITLE=\"a cp of $SHEET was refused\"" "ls -la $SHEET 2>&1" "sed -i 's#/x/RESEARCH-CLAIMS.md#$SHEET#' tests/a.sh" \
         "perl -0pi -e 's#/x/RESEARCH-CLAIMS.md#$SHEET#' a.rs" \
         $'python3 - <<\'EOF\'\ns = open("a.rs").read()\nopen("a.rs", "w").write(s.replace("RESEARCH-CLAIMS.md", "'"$SHEET"$'"))\nEOF'; do
  bash_cmd "$c"
  [ "$RC" -eq 0 ] && ok "a mention passes: ${c:0:40}" || no "a mention was refused: $c" "(rc=$RC)"
done
bash_cmd "CLAIMS_FILE_OK='repair a line' sed -i 's/a/b/' $SHEET"
[ "$RC" -eq 2 ] && ok "CLAIMS_FILE_OK is no escape" || no "an escape token let a write through" "(rc=$RC)"
bash_cmd "cd /diagram/.worktrees && cat RESEARCH-CLAIMS.md"
[ "$RC" -eq 2 ] && ok "a bare file name after a cd is still the sheet" || no "a relative read passed" "(rc=$RC)"
grep -q '"guard": "claims-file"' "$LOGROOT"/*.json 2>/dev/null && ok "a refusal writes a guard-log entry" || no "no guard-log entry"

echo "4. it fires only through its own check"
# Asserts LARGE_FILE_EDITED_BY_TOOL.sheet_hand_refused.
# the same property on the Rust guard (feature 449 T031 decision (b)): another guard, whose decider this is not, answers the same call
SANS="$HERE/no-branch-hooks.sh"
OUT=$(jq -nc '{"tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "cat $SHEET" | "$SANS" pretool 2>&1); RC=$?
[ "$RC" -eq 0 ] && ok "with its check removed the same command passes - the test sees the guard" || no "the stripped hook still blocked" "(rc=$RC)"

echo
echo "claims-file: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
