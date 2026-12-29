#!/usr/bin/env bash
# test-builder-confine-hooks.sh - prove builder-confine-hooks still bites (feature 470 T06): a pool builder's Edit, Write or shell
# write outside the tree the registry holds for its task is refused naming the tree; its tree, scratch, its handoff and report, the
# main session and an agent with no marker pass; and (472 T23) its Read, grep or sed of a plan file is refused naming make
# plan-section; (499 T20) its whole read of a file over the bar is refused naming the ranged read. Red when the guard is deleted: every expect_block then exits 0.
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/builder-confine-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
mkdir -p "$W/h"
C="$W/c" T="$W/c-b1"
git init -q "$C" && git -C "$C" -c user.name=t -c user.email=t@t -c commit.gpgsign=false commit -q --allow-empty -m x
git -C "$C" worktree add -q --detach "$T"
C=$(cd "$C" && pwd -P) T=$(cd "$T" && pwd -P)
printf '{"trees": [{"tree": "%s", "feature": "470", "tasks": ["T06"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"
mkdir -p "$W/s/subagents"
jq -nc --arg b "BUILDER-BRIEF 470 T06 KIND=build-half JOBS=1 TREE=$T
STOP POINT (build half)" '{type:"user",message:{role:"user",content:$b}}' > "$W/s/subagents/agent-a1.jsonl"

run() {  # run <agent or ""> <tool> <tool_input json>
  OUT=$(jq -nc --arg a "$1" --arg t "$2" --argjson i "$3" --arg cwd "$C" --arg tp "$W/s.jsonl" \
    '{hook_event_name:"PreToolUse",tool_name:$t,tool_input:$i,cwd:$cwd,transcript_path:$tp} + (if $a == "" then {} else {agent_id:$a,agent_type:"general-purpose"} end)' \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_block() {  # <agent> <tool> <input> <words>
  run "$1" "$2" "$3"
  if [ "$RC" -eq 2 ] && grep -qF -- "$4" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$4', got rc=$RC for: $2 $3"; fi
}
expect_allow() {
  run "$1" "$2" "$3"
  if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $2 $3 ($OUT)"; fi
}
w() { jq -nc --arg f "$1" '{file_path:$f,content:"x"}'; }
b() { jq -nc --arg c "$1" '{command:$c}'; }

# --- blocked: the session's clone, by the Write tool and the shell (a builder's cwd is reset there), and the git dir's other state
expect_block a1 Write "$(w "$C/rust/x.rs")" "write $T/rust/x.rs"
expect_block a1 Bash "$(b 'echo x > notes.txt')" "cd $T && <command>"
expect_block a1 Write "$(w "$C/.git/builder-pool.json")" 'builder-confine'
expect_block a1 Bash "$(b 'echo x > notes.txt  # BUILDER_CONFINE_OK')" 'with no reason'
# 477 T232: a git write standing in the clone, and one on a line after a cd that may fail (477 T226's builder, 2026-12-08)
expect_block a1 Bash "$(b 'git add -A && git commit -qm c')" 'git -C <dir>'
expect_block a1 Bash "$(b "cd $W/none && git init -q r && cd r
git add -A")" 'cd <dir> || exit 1'
expect_allow a1 Bash "$(b "cd $T || exit 1
git add -A && git -C $T commit -qm c")"
# --- allowed: its tree, /dev/null, its handoff and report, the escape, the main session, an agent with no marker
expect_allow a1 Write "$(w "$T/rust/x.rs")"
expect_allow a1 Bash "$(b "cd $T && echo x > notes.txt 2>/dev/null")"
expect_allow a1 Write "$(w "$C/.git/karo-handoffs/T06-build.md")"
expect_allow a1 Write "$(w "$C/.git/karo-reports/470-T06.md")"
# 497 T81: its own task's scratch, the place its brief names, and another task's
# Asserts WHO_MAY_WRITE_WHERE.builder_confined.
expect_allow a1 Bash "$(b "cd $T && make x > /tmp/470-t06-run.log 2>&1")"
# Asserts WHO_MAY_WRITE_WHERE.builder_confined.
expect_block a1 Write "$(w /tmp/470-t07-run.log)" '`/tmp/470-t06-*`'
# --- allowed: the escape, a fresh mktemp place, the main session, an agent with no marker
expect_allow a1 Bash "$(b 'echo x > notes.txt  # BUILDER_CONFINE_OK: a fixture for a suite')"
expect_allow a1 Bash "$(b 'T=$(mktemp -d) && echo x > $T/f.sh; rm -rf $T')"
expect_allow a1 Bash "$(b "make x MSG='it'\\''s; echo x > /zz/f' > /dev/null")"
expect_allow "" Write "$(w "$C/rust/x.rs")"
expect_allow a9 Write "$(w "$C/rust/x.rs")"

# --- 472 T23: a builder reads its plan by make plan-section, never by Read, grep or sed of a plan file
# Asserts PLAN_READ_BY_SECTION.direct_read_refused.
r() { jq -nc --arg f "$1" '{file_path:$f,offset:10,limit:40}'; }
P="$T/specs/open/features/470-x/plan.md"
mkdir -p "$T/specs/open/features/470-x/archive/plan-done" "$T/specs/open/features/451-x"
printf '### T06 (why)\n\nthe section\n' > "$P"
printf '### T05 (why)\n' > "$T/specs/open/features/470-x/archive/plan-done/part-1.md"
printf '### T06 (why)\n' > "$T/specs/open/features/451-x/plan.md"
printf '### T04 (why)\n' > "$T/specs/open/features/470-x/plan-done.md"
expect_block a1 Read "$(r "$P")" 'make plan-section T=T06 F=470'
expect_block a1 Read "$(r "$T/specs/open/features/470-x/archive/plan-done/part-1.md")" 'plan-section'
expect_block a1 Bash "$(b "grep -n 'T06' $P")" 'plan-section'
expect_block a1 Bash "$(b "cd $T && sed -n '10,60p' specs/open/features/470-x/plan-done.md")" 'plan-section'
expect_block a1 Grep "$(jq -nc --arg p "$P" '{pattern:"T06",path:$p,output_mode:"content"}')" 'plan-section'
expect_block a1 Bash "$(b "grep -n T06 $P  # PLAN_READ_OK")" 'with no reason'
expect_allow a1 Bash "$(b 'make plan-section T=T06 F=470 | grep -n Approach')"
expect_allow a1 Bash "$(b "git diff -- $P | grep -n plan.md")"
expect_allow a1 Bash "$(b "grep -n T06 $P  # PLAN_READ_OK: the section has no heading of its own")"
expect_allow a1 Read "$(r "$T/specs/open/features/470-x/tasks.md")"
expect_allow a1 Bash "$(b "grep -c '^<<<<<<<' $P")"
# another feature's plan, and a feature whose plan has no section of the task (plan-section prints none): not refused
expect_allow a1 Read "$(r "$T/specs/open/features/451-x/plan.md")"
printf '### Step 2 - a unit\n' > "$P"
expect_allow a1 Read "$(r "$P")"
expect_allow "" Read "$(r "$P")"
expect_allow a9 Read "$(r "$P")"

# --- 468 T263: a builder's long make in the background runs in the foreground (the harness kills a headless background call at
# 10 min); another target, the main session and a foreground call pass untouched
# Asserts CHECK_OUTLIVES_ITS_CALL.long_make_foreground.
bg() { jq -nc --arg c "$1" '{command:$c,run_in_background:true}'; }
# a check the last-run stand-in keeps is waited on by itself, any other by its pid (494 T95)
for c in 'crate-checks:timeout 170 make crate-checks <the same arguments>' 'lint-fix:tail --pid=<pid>'; do
  run a1 Bash "$(bg "cd $T && make ${c%%:*} CRATE=rust/guard")"
  if [ "$RC" -eq 0 ] && grep -qF '"run_in_background":false' <<< "$OUT" && grep -qF -- "${c#*:}" <<< "$OUT"; then
    pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the foreground rewrite of ${c%%:*}, got rc=$RC: $OUT"; fi
done
for who in a1 ""; do
  run "$who" Bash "$(bg "cd $T && make plan-section T=T06")"
  [ "$RC" -eq 0 ] && ! grep -qF 'updatedInput' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: '$who' plan-section rewritten: $OUT"; }
done
run "" Bash "$(bg "cd $T && make crate-checks CRATE=rust/guard")"
[ "$RC" -eq 0 ] && ! grep -qF 'updatedInput' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the main session rewritten: $OUT"; }

# --- 477 T413: a call that only sleeps while its plan review is unanswered names make wait-reply; a wait on a process passes, and
# once the review's notification has come the sleep passes
# Asserts NO_POLLING.review_waited_by_reply.
O=/tmp/claude-1000/x/tasks/abc123.output
jq -nc '{type:"assistant",message:{content:[{type:"tool_use",id:"tu1",name:"Agent",input:{subagent_type:"spec-fidelity"}}]}}' >> "$W/s/subagents/agent-a1.jsonl"
jq -nc --arg t "Async agent launched successfully.
agentId: abc123 (internal)
output_file: $O" '{type:"user",message:{content:[{type:"tool_result",tool_use_id:"tu1",content:[{type:"text",text:$t}]}]}}' >> "$W/s/subagents/agent-a1.jsonl"
expect_block a1 Bash "$(b 'timeout 170 tail -f /dev/null')" "make wait-reply FORM=plan-review OUTPUT=$O"
expect_block a1 Bash "$(b 'sleep 150  # REVIEW_SLEEP_OK')" 'with no reason'
expect_allow a1 Bash "$(b 'timeout 170 tail --pid=4242 -f /dev/null')"
expect_allow a1 Bash "$(b 'sleep 150  # REVIEW_SLEEP_OK: a file lock held elsewhere')"
expect_allow "" Bash "$(b 'sleep 150')"
jq -nc '{type:"user",message:{content:"<task-notification>\n<task-id>abc123</task-id>\n"}}' >> "$W/s/subagents/agent-a1.jsonl"
expect_allow a1 Bash "$(b 'sleep 150')"

# --- S2365: a speed-up's timed trial past 10 minutes of them is refused with the load; the escape, a call that times nothing and a task
# that is no speed-up pass
# Asserts TIME_THE_GOAL_COUNT_THE_GATE.trial_not_waited_out.
expect_allow a1 Bash "$(b 'time ./new')"
jq -nc '{type:"assistant",timestamp:"2026-12-28T08:00:00Z",message:{content:[{type:"tool_use",id:"tt1",name:"Bash",input:{command:"time ./old"}}]}}' >> "$W/s/subagents/agent-a1.jsonl"
jq -nc '{type:"user",timestamp:"2026-12-28T08:12:00Z",message:{content:[{type:"tool_result",tool_use_id:"tt1",content:"ok"}]}}' >> "$W/s/subagents/agent-a1.jsonl"
expect_allow a1 Bash "$(b 'time ./new')"
mkdir -p "$T/specs/open/features/470-x/tasks"
printf -- '---\nid: F470.T06\ntitle: t\ntype: Speed-up\n---\n' > "$T/specs/open/features/470-x/tasks/F470.T06.md"
expect_block a1 Bash "$(b 'time ./new')" 'waited 12 minutes on timed trials and replays'
expect_block a1 Bash "$(b 'time ./new  # TRIAL_OK')" 'with no reason'
expect_allow a1 Bash "$(b 'time ./new  # TRIAL_OK: the two forms differ in kind')"
expect_allow a1 Bash "$(b './new')"
expect_allow "" Bash "$(b 'time ./new')"
# S2453: any other task's replay over past cases is held to the same minutes, a wait on it too
WAIT="timeout 170 tail --pid=\$(pgrep -f 'bash /tmp/470-t06-replay.sh') -f /dev/null"
printf -- '---\nid: F470.T06\ntitle: t\ntype: Lane\n---\n' > "$T/specs/open/features/470-x/tasks/F470.T06.md"
expect_allow a1 Bash "$(b "$WAIT")"
jq -nc --arg c "$WAIT" '{type:"assistant",timestamp:"2026-12-28T08:20:00Z",message:{content:[{type:"tool_use",id:"tt2",name:"Bash",input:{command:$c}}]}}' >> "$W/s/subagents/agent-a1.jsonl"
jq -nc '{type:"user",timestamp:"2026-12-28T08:31:00Z",message:{content:[{type:"tool_result",tool_use_id:"tt2",content:"ok"}]}}' >> "$W/s/subagents/agent-a1.jsonl"
expect_block a1 Bash "$(b "$WAIT")" 'waited 11 minutes on replays'
expect_allow a1 Bash "$(b "$WAIT  # TRIAL_OK: a rare case is looked for")"
rm -r "$T/specs"

# --- 499 T20, 501 T84: a call's reads over the bar together (builder-read-bar, 16,000 bytes) name each file's bytes and the ranged
# read; a part under it passes
# Asserts BUILDER_CONTEXT_CAP.call_reads_barred.
head -c 17000 /dev/zero | tr '\0' 'x' > "$T/big.txt"
expect_block a1 Read "$(jq -nc --arg f "$T/big.txt" '{file_path:$f}')" '17000 of 17000 bytes, 0 lines'
expect_block a1 Bash "$(b "cd $T && cat big.txt")" "sed -n '<a>,<b>p'"
expect_block a1 Bash "$(b "cat $T/big.txt  # WHOLE_READ_OK")" 'with no reason'
expect_allow a1 Bash "$(b "cat $T/big.txt  # WHOLE_READ_OK: the whole fixture compared")"
expect_block a1 Read "$(jq -nc --arg f "$T/big.txt" '{file_path:$f,offset:1,limit:20}')" 'this one reads 17000'
for i in 1 2 3 4 5 6 7; do seq -f '%099g' 1 60 > "$T/part$i.txt"; done
expect_allow a1 Read "$(jq -nc --arg f "$T/part1.txt" '{file_path:$f,offset:1,limit:20}')"
expect_allow a1 Bash "$(b "cd $T && cat part1.txt; sed -n '1,60p' part2.txt")"
expect_block a1 Bash "$(b "cd $T && cat part1.txt; sed -n '1,60p' part2.txt; head -50 part3.txt")" '5000 of 6000 bytes'
expect_block a1 Bash "$(b "cd $T && for f in 1 2 3 4 5 6 7; do cat part\$f.txt; done")" 'and 2 more'
rm -f "$T"/part?.txt
expect_allow a1 Bash "$(b "cd $T && cat big.txt | wc -c")"
expect_allow "" Read "$(jq -nc --arg f "$T/big.txt" '{file_path:$f}')"
rm -f "$T/big.txt"

# --- S2771: a runner-started builder's wait is cut to what its message has left of its five-minute cache
# Asserts AGENT_SHARED_PROMPT_IN_FILE.cache_kept_as_needed.
cp "$W/s/subagents/agent-a1.jsonl" "$W/s.jsonl"
lane() {  # lane <command> <timeout>: the call of a runner-started builder, which has a session and no agent
  OUT=$(jq -nc --arg c "$1" --argjson t "$2" --arg cwd "$C" --arg tp "$W/s.jsonl" \
    '{hook_event_name:"PreToolUse",tool_name:"Bash",tool_input:{command:$c,timeout:$t},cwd:$cwd,transcript_path:$tp,session_id:"s2771",tool_use_id:"w1"}' \
    | KARO_LANE_AGENT=lane-9 "$HOOK" pretool 2>&1)
  RC=$?
}
lane "cd $T && timeout 170 make builder-checks CRATE=rust/guard" 590000
if [ "$RC" -eq 0 ] && grep -qF '"timeout":240000' <<< "$OUT" && grep -qF 'this wait is cut to 240 s' <<< "$OUT"; then
  pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the wait cut to 240 s, got rc=$RC: $OUT"; fi
lane "cd $T && timeout 590 bash /tmp/470-t06-run.sh" 600000
if [ "$RC" -eq 2 ] && grep -qF 'this call may end 600 s after its message began' <<< "$OUT"; then
  pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the long wait refused, got rc=$RC: $OUT"; fi
rm -f "$W/s.jsonl"

# --- 497 T09: a light builder's build is refused, its documents' checks pass; the registry names a light tree for the same brief
# Asserts LIGHT_BUILDER_COMPILES_NOTHING.nothing_compiles_there.
jq -nc --arg t "$(dirname "$T")/light1" '{trees:[{tree:$t,feature:"470",tasks:["T06"],since:""}]}' > "$(git -C "$T" rev-parse --path-format=absolute --git-common-dir)/builder-pool.json"
expect_block a1 Bash "$(b 'make rust-test CRATE=rust/guard')" 'is a light tree, where nothing does'
expect_block a1 Bash "$(b 'cargo check')" '`cargo` compiles'
expect_allow a1 Bash "$(b 'make builder-checks CRATE=rust/guard')"

printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-builder-confine-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
