#!/usr/bin/env bash
# test-wake-calls-hooks.sh - prove wake-calls-hooks still bites (feature 470 T60): the coordinating session's fifth tool-calling turn
# since a task-notification is noticed, naming the count and the one-call batch, once a wake (468 T107); its fourth turn, a turn's
# second parallel call, a subagent and a clone with no pool pass; a Stop writes the wake's Phase line; the ninth command of its own in a row is refused (S1780). Red when the guard is deleted: no notice, no line.
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/wake-calls-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h" L7R_EVENTS_DIR="$W/events"
mkdir -p "$W/h"
C="$W/c"
git init -q "$C"
C=$(cd "$C" && pwd -P)
export COORDINATOR_ROOT="$C"
printf '{"trees": [{"tree": "%s-t1", "feature": "470", "tasks": ["T1"], "since": ""}]}\n' "$C" > "$C/.git/builder-pool.json"

transcript() {  # transcript <turns>: a task-notification, then <turns> turns of one call each, the last with a parallel second call
  local n=$1 i
  {
    jq -nc '{type:"user",timestamp:"2026-12-02T11:22:33.000Z",message:{role:"user",content:"<task-notification>\n<task-id>b1</task-id>"}}'
    for i in $(seq 1 "$n"); do
      jq -nc --arg m "m$i" --arg u "u$i" '{type:"assistant",message:{id:$m,role:"assistant",content:[{type:"tool_use",id:$u,name:"Bash",input:{}}]}}'
      if [ "$i" -eq "$n" ]; then
        jq -nc --arg m "m$i" --arg u "u${i}b" '{type:"assistant",message:{id:$m,role:"assistant",content:[{type:"tool_use",id:$u,name:"Bash",input:{}}]}}'
      else
        jq -nc --arg u "u$i" '{type:"user",message:{role:"user",content:[{type:"tool_result",tool_use_id:$u}]}}'
      fi
    done
  } > "$W/s.jsonl"
}
run() {  # run <agent or ""> <event> <tool_use_id>
  OUT=$(jq -nc --arg a "$1" --arg e "$2" --arg id "$3" --arg tp "$W/s.jsonl" --arg cwd "$C" \
    '{hook_event_name:$e,tool_name:"Bash",tool_input:{command:"true"},tool_use_id:$id,transcript_path:$tp,session_id:"s1",cwd:$cwd} + (if $a == "" then {} else {agent_id:$a} end)' \
    | "$HOOK" "$2" 2>&1)
  RC=$?
}
expect_notice() {  # <agent> <id> <words>
  run "$1" PreToolUse "$2"
  if [ "$RC" -eq 0 ] && grep -qF -- "$3" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected a notice naming '$3', got rc=$RC: $OUT"; fi
}
expect_quiet() {  # <agent> <id>
  run "$1" PreToolUse "$2"
  if [ "$RC" -eq 0 ] && ! grep -qF 'WAKE NOTICE' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected no notice for $2, got rc=$RC: $OUT"; fi
}

# --- the notice past the bar
# Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
transcript 4
expect_quiet "" u4
transcript 5
expect_notice "" u5 'WAKE NOTICE: turn 5 since the 11:22Z task-notification woke you (bar 4)'
grep -qF -- '(reads, brief, dispatch) as parallel calls in ONE message' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the notice lacks its batch: $OUT"; }
expect_quiet "" u5b
# 468 T107: said once a wake - the wake's next turn past the bar is quiet
transcript 6
expect_quiet "" u6
transcript 5
expect_quiet a1 u5
WAKE_CALLS_BAR=9 expect_quiet "" u5

# --- a hunt by hand past the setting: the ninth command in a row refused with the one that hands it over
# Asserts COORDINATOR_ONLY_ORCHESTRATES.hunt_handed_over.
transcript 9
run "" PreToolUse u9
if [ "$RC" -eq 2 ] && grep -qF 'make task-add FORM=file BUGFIX=1' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the ninth command refused, got rc=$RC: $OUT"; fi
transcript 8
expect_quiet "" u8
transcript 5

# --- the Stop's line
# Asserts TOOL_CALLS_BATCHED.wake_count_logged.
run "" Stop ""
if grep -qs '"src":"coordinator-wake"' "$W"/events/*.jsonl && grep -qs '"turns":5' "$W"/events/*.jsonl; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the wake's Phase line, got: $(cat "$W"/events/*.jsonl 2>&1)"; fi

# --- a message typed mid-turn
# Asserts GM_MESSAGE_ACKNOWLEDGED.mid_turn_message_told.
# Asserts GM_MESSAGE_ACKNOWLEDGED.text_is_no_bar.
# 477 T353: a message the GM typed mid-turn (a queued_command attachment, origin human) is told once, quoted, below the bar too;
# a line of text after it is no bar (a hook cannot tell an acknowledgement from a progress line)
mid() {  # mid <with a line of text after it: 1 or "">
  {
    jq -nc '{type:"user",timestamp:"2026-12-10T13:21:17.000Z",message:{role:"user",content:"please look at the map"}}'
    jq -nc '{type:"assistant",message:{id:"m1",role:"assistant",content:[{type:"tool_use",id:"v1",name:"Bash",input:{}}]}}'
    jq -nc '{type:"user",message:{role:"user",content:[{type:"tool_result",tool_use_id:"v1"}]}}'
    jq -nc '{type:"attachment",timestamp:"2026-12-10T13:25:34.857Z",attachment:{type:"queued_command",origin:{kind:"human"},prompt:"leaving for work"}}'
    [ -n "$1" ] && jq -nc '{type:"assistant",message:{id:"m1b",role:"assistant",content:[{type:"text",text:"Seen."}]}}'
    jq -nc '{type:"assistant",message:{id:"m2",role:"assistant",content:[{type:"tool_use",id:"v2",name:"Bash",input:{}}]}}'
  } > "$W/s.jsonl"
}
mid 1
expect_notice "" v2 'GM MESSAGE (13:25Z, mid-turn): \"leaving for work\". If no line of yours has acknowledged it yet'
run "" PreToolUse v2
grep -qF 'GM MESSAGE' <<< "$OUT" && { fail=$((fail+1)); echo "FAIL: the same message told twice: $OUT"; } || pass=$((pass+1))

# --- a clone with no pool passes, and an empty input
# Asserts TOOL_CALLS_BATCHED.wake_turns_noticed.
rm "$C/.git/builder-pool.json"
expect_quiet "" u5

printf '{}' | "$HOOK" PreToolUse >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-wake-calls-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
