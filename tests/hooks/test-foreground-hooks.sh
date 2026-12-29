#!/usr/bin/env bash
# test-foreground-hooks.sh - prove foreground-hooks still bites (feature 501 T30, S1532, S2442): the coordinating session's `make file-staged` runs
# as a quiet job, its `make wait-for` starts in the background with its timeout dropped, any other foreground call is capped at the knob coordinator-foreground-s and told so once;
# one more job in a turn that a job's end opened is refused within 30 minutes; a call already in the background, a subagent and a clone with no pool pass. Red when the guard is deleted: no rewrite.
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/foreground-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
mkdir -p "$W/h"
C="$W/c"
git init -q "$C"
C=$(cd "$C" && pwd -P)
export COORDINATOR_ROOT="$C"
printf '{"trees": [{"tree": "%s-t1", "feature": "501", "tasks": ["T1"], "since": ""}]}\n' "$C" > "$C/.git/builder-pool.json"

run() {  # run <agent or ""> <tool_input json>
  OUT=$(jq -nc --arg a "$1" --argjson ti "$2" --arg cwd "$C" --arg t "$W/t.jsonl" \
    '{hook_event_name:"PreToolUse",tool_name:"Bash",tool_input:$ti,session_id:"s1",cwd:$cwd,transcript_path:$t} + (if $a == "" then {} else {agent_id:$a} end)' \
    | "$HOOK" PreToolUse 2>&1)
  RC=$?
}
expect() {  # <what> <jq test over the answer>
  if [ "$RC" -eq 0 ] && jq -e ".hookSpecificOutput | $2" <<< "$OUT" >/dev/null 2>&1; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $1, got rc=$RC: $OUT"; fi
}
expect_quiet() {  # <what>
  if [ "$RC" -eq 0 ] && [ -z "$OUT" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $1 should pass untouched, got rc=$RC: $OUT"; fi
}

# --- the coordinating session's calls, and who passes
# Asserts COORDINATOR_ONLY_ORCHESTRATES.long_calls_leave_turn.
run "" '{"command":"make wait-for COND=x","timeout":500000}'
expect "a slow target is backgrounded, its timeout dropped" '.updatedInput == {"command":"make wait-for COND=x","run_in_background":true}'
expect "a slow target's notice names it" '.additionalContext | contains("`make wait-for` was started in the background")'
run "" '{"command":"git log","timeout":500000}'
expect "a foreground call is capped" '.updatedInput.timeout == 5000'
expect "the cap's notice names the cap and the knob" '.additionalContext | contains("capped at 5 s (to change: make tiers SET=coordinator-foreground-s=")'
run "" '{"command":"git log"}'
expect "a call with no timeout is capped, told once" '.updatedInput.timeout == 5000 and (has("additionalContext") | not)'
run "" '{"command":"git log","timeout":4000}'
expect_quiet "a shorter timeout"
run "" '{"command":"make lane-wait","run_in_background":true}'
expect_quiet "a background call"
# Asserts COORDINATOR_KEPT_AWAKE.quiet_job.
run "" '{"command":"make file-staged MSG=x","description":"File S9","run_in_background":true}'
expect "a filing is run as a quiet job" '.updatedInput | (has("run_in_background") | not) and (.command | test(" quiet-job SCRIPT=.* WHAT=.File S9.$"))'
expect "a filing's notice says who hears of its end" '.additionalContext | contains("its failure wakes you, its good end does not")'
# GUARD_EDIT_OK: S2570 - a filing with the token is a quiet job all the same; one beside another make keeps its wake
run "" '{"command":"WAKE_OK=\"its number is told\" make file-staged MSG=x","run_in_background":true}'
expect "a filing with the token is a quiet job too" '.updatedInput.command | test(" quiet-job SCRIPT=")'
run "" '{"command":"WAKE_OK=\"its id is needed\" make file-staged MSG=x; make rust-test CRATE=y","run_in_background":true}'
expect_quiet "a filing beside a make whose result is needed"
find "$GUARD_LOG_DIR" -type f -exec cat {} + | jq -se 'any(.[]; .event == "escaped" and .detail == "its id is needed")' >/dev/null && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the kept filing is recorded without its reason"; }
# GUARD_EDIT_OK: S2442 - one more job in a turn that a job's end opened goes to the desk; the kept filing above is the job before it
# Asserts COORDINATOR_KEPT_AWAKE.one_wake_kept.
mkdir -p "$C/.settings"; printf '[run-dispatch]\nstate = "runner"\n' > "$C/.settings/switches.toml"
printf '%s\n' '{"type":"user","origin":{"kind":"task-notification"},"message":{"content":"<task-notification>\n<task-id>b1</task-id>"}}' > "$W/t.jsonl"
run "" '{"command":"bash /x/mend.sh","run_in_background":true}'
if [ "$RC" -eq 2 ] && grep -qF 'make desk ASK="' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: one more job should go to the desk, got rc=$RC: $OUT"; fi
# a call moved to the background at the cap is a job from then on (S2508)
rm "$C/.git/karo-lane/wake-kept"
jq -nc --arg cwd "$C" '{hook_event_name:"PostToolUse",tool_name:"Bash",tool_input:{command:"bash /x/slow.sh"},tool_response:{backgroundTaskId:"b7"},session_id:"s1",cwd:$cwd}' | "$HOOK" PostToolUse >/dev/null 2>&1
run "" '{"command":"bash /x/next.sh","run_in_background":true}'
if [ "$RC" -eq 2 ] && grep -qF 'make desk ASK="' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: a job after a moved call should go to the desk, got rc=$RC: $OUT"; fi
run "" '{"command":"bash /x/next.sh"}'
if [ "$RC" -eq 2 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: a refused job sent again in the foreground should be refused, got rc=$RC: $OUT"; fi
run a1 '{"command":"make file-staged"}'
expect_quiet "a subagent"
rm "$C/.git/builder-pool.json"
run "" '{"command":"make file-staged"}'
expect_quiet "a clone with no pool"

printf '{}' | "$HOOK" PreToolUse >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-foreground-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
