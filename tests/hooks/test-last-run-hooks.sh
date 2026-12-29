#!/usr/bin/env bash
# test-last-run-hooks.sh - prove last-run-hooks still bites (489 T86): a pool builder's slow check is put through its tree's stand-in
# make, the same command again on the same code is answered from the last output and said so after the call; another target, the main
# session and an agent with no marker pass untouched. Red when the guard is deleted: no call is rewritten and nothing is said.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
HOOK="$HERE/last-run-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
mkdir -p "$W/h"
C="$W/c" T="$W/c-b1"
git init -q "$C" && git -C "$C" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m x
git -C "$C" worktree add -q --detach "$T"
C=$(cd "$C" && pwd -P) T=$(cd "$T" && pwd -P)
printf '{"trees": [{"tree": "%s", "feature": "470", "tasks": ["T06"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"
mkdir -p "$W/s/subagents" "$T/scripts/gates/last-run"
jq -nc --arg b "BUILDER-BRIEF 470 T06 KIND=fix JOBS=1 TREE=$T" '{type:"user",message:{role:"user",content:$b}}' > "$W/s/subagents/agent-a1.jsonl"
cp "$HERE/../../scripts/gates/last-run.sh" "$T/scripts/gates/"
cp "$HERE/../../scripts/gates/last-run/make" "$T/scripts/gates/last-run/"
printf 'rust-test:\n\t@echo ran >> %s/count; echo one; echo two\ndecide:\n\t@echo the finding; echo its fix; exit 1\n' "$W" > "$T/Makefile"

run() {  # run <agent or ""> <event> <mode> <command>
  OUT=$(jq -nc --arg a "$1" --arg e "$2" --arg c "$4" --arg cwd "$T" --arg tp "$W/s.jsonl" \
    '{hook_event_name:$e,tool_name:"Bash",tool_use_id:"t1",tool_input:{command:$c},cwd:$cwd,transcript_path:$tp} + (if $a == "" then {} else {agent_id:$a,agent_type:"builder"} end)' \
    | "$HOOK" "$3" 2>&1)
  RC=$?
}
ok() { if "$@"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $* (rc=$RC: $OUT)"; fi; }
says() { grep -qF -- "$1" <<< "$OUT"; }
silent() { [ "$RC" -eq 0 ] && [ -z "$OUT" ]; }
asked() {  # asked <command>: the command as the guard leaves it, run in the tree
  run a1 PreToolUse pretool "$1"
  (cd "$T" && env -u MAKEFLAGS -u MAKELEVEL -u GIT_DIR -u GIT_WORK_TREE bash -c "$(jq -r .hookSpecificOutput.updatedInput.command <<< "$OUT")")
}
ran() { [ "$(wc -l < "$W/count")" -eq "$1" ]; }

# --- a finished check asked again, the escape, and the calls left alone
# Asserts EXPENSIVE_RUN_NOT_REPEATED.last_output_answers.
ok [ "$(asked 'make rust-test CRATE=a | grep one')" = one ]
ok [ "$(asked 'make rust-test CRATE=a | grep two')" = two ]
ok ran 1
run a1 PostToolUse posttool 'make rust-test CRATE=a | grep two'
ok says 'last-run: not run again'
ok says 'LAST_RUN_OK='
run a1 PostToolUse posttool 'make rust-test CRATE=a | grep two'
ok silent
asked 'make rust-test CRATE=a # LAST_RUN_OK: a flaky test again' > /dev/null
ok ran 2
run a1 PreToolUse pretool 'make rust-test CRATE=a # LAST_RUN_OK'
ok says 'with no reason'
run a1 PreToolUse pretool 'make plan-section T=T06'; ok silent
run "" PreToolUse pretool 'make rust-test CRATE=a'; ok silent
run a9 PreToolUse pretool 'make rust-test CRATE=a'; ok silent

# --- a red whose top a pipe cut off comes whole with the same call; an asking again is counted
# Asserts EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole.
asked 'make decide T=T06 2>&1 | tail -1' > /dev/null
run a1 PostToolUse posttool 'make decide T=T06 2>&1 | tail -1'
ok says 'the finding'
ok says 'was red (exit 2)'
asked 'make decide T=T06 2>&1 | grep fix' > /dev/null
run a1 PostToolUse posttool 'make decide T=T06 2>&1 | grep fix'
ok says 'the finding'
ok grep -rqF 'red-read-again' "$W/log"

echo "test-last-run-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
