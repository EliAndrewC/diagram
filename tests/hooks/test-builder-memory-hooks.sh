#!/usr/bin/env bash
# test-builder-memory-hooks.sh - prove builder-memory-hooks still bites: the warning the memory sampler left for a builder's tree is
# printed after that builder's next Bash call, once; the main session, an agent with no brief and a tree with no warning hear nothing.
# Red when the guard is deleted: nothing is said.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
HOOK="$HERE/builder-memory-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
mkdir -p "$W/h" "$W/s/subagents"
C="$W/c" T="$W/c-b1"
git init -q "$C" && git -C "$C" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m x
git -C "$C" worktree add -q --detach "$T"
C=$(cd "$C" && pwd -P) T=$(cd "$T" && pwd -P)
printf '{"trees": [{"tree": "%s", "feature": "470", "tasks": ["T06"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"
jq -nc --arg b "BUILDER-BRIEF 470 T06 KIND=fix JOBS=1 TREE=$T" '{type:"user",message:{role:"user",content:$b}}' > "$W/s/subagents/agent-a1.jsonl"
WARNING="$C/.git/karo-events/samples/over-memory/470-T06.json"
mkdir -p "$(dirname "$WARNING")"
# the longest command line the sampler keeps, cut at 240 bytes, so that the notice is judged at its longest
ARGS="python3 $(printf '/tmp/470-t06-%.0s' $(seq 19)) ..."
left() { jq -nc --arg a "$ARGS" '{utc:"2026-12-22T21:01:06Z",gib:"3.52",cap:"3",pid:"2064924",args:$a,args_gib:"3.37"}' > "$WARNING"; }

run() {  # run <agent or ""> <event>
  OUT=$(jq -nc --arg a "$1" --arg e "$2" --arg cwd "$T" --arg tp "$W/s.jsonl" \
    '{hook_event_name:$e,tool_name:"Bash",tool_use_id:"t1",tool_input:{command:"ls"},cwd:$cwd,transcript_path:$tp} + (if $a == "" then {} else {agent_id:$a,agent_type:"builder"} end)' \
    | "$HOOK" posttool 2>&1)
  RC=$?
}
ok() { if "$@"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: $* (rc=$RC: $OUT)"; fi; }
says() { grep -qF -- "$1" <<< "$OUT"; }
silent() { [ "$RC" -eq 0 ] && [ -z "$OUT" ]; }

# --- no warning stands, and then one that is not the asker's
# Asserts BUILDER_MEMORY_WARNED.own_builder_alone.
run a1 PostToolUse; ok silent
left
run "" PostToolUse; ok silent
run a9 PostToolUse; ok silent
# --- the tree's own builder, told once
# Asserts BUILDER_MEMORY_WARNED.warned_at_next_call.
# Asserts BUILDER_MEMORY_WARNED.once_a_crossing.
run a1 PostToolUse
ok says 'took 3.52 GiB of memory at 2026-12-22T21:01:06Z, past the 3 GiB one builder may take'
ok says 'pid 2064924'
run a1 PostToolUse; ok silent

# --- a repair filed for the builder's task: said once, to the builder it was written for
# Asserts REPAIR_TREE_AT_ITS_REF.told_at_next_call.
NOTE="$C/.git/karo-lane/told/470-T06.json"
mkdir -p "$(dirname "$NOTE")"
filed() { jq -nc '{utc:"u",marker:"run-470-T06",repair:"r729",brief:"make builder-brief T=T06 F=470 KIND=fix REPAIR=r729"}' > "$NOTE"; }
filed
KARO_LANE_AGENT=run-470-r729 run a1 PostToolUse; ok silent
filed
KARO_LANE_AGENT=run-470-T06 run a1 PostToolUse
ok says 'the lane filed repair r729 for your task'
ok says 'make builder-brief T=T06 F=470 KIND=fix REPAIR=r729'
KARO_LANE_AGENT=run-470-T06 run a1 PostToolUse; ok silent

echo "test-builder-memory-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
