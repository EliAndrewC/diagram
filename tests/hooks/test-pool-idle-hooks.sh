#!/usr/bin/env bash
# test-pool-idle-hooks.sh - prove pool-idle-hooks still bites (feature 451 T313): the coordinating session's Stop is held over an
# open batch with no wake source, an owed item with nothing to wake the session and a stale lane hold, each naming its one
# command; a subagent, a running wait and each escape with its reason pass. The pool rule's demand over a free tree and a READY
# entry is retired (477 T633): that Stop, a bare SCHED_OK and a bare POOL_IDLE_OK pass. Red when the guard's block is removed:
# every expect_block then finds no decision.
set -u
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HOOK="$(cd "$(dirname "$0")" && pwd)/pool-idle-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
# the develop branch layout's world (476 T66): the checkout N holds the common directory CM; the coordinator's tree C and the pool's
# trees stand under its .worktrees/, the registry naming C the coordinator's
N="$W/co"; C="$N/.worktrees/coordinator"; CM="$N/.git"; B0="$N/.worktrees/b0"; B1="$N/.worktrees/b1"
mkdir -p "$N" "$B1" "$W/h"
git -C "$N" init -q && git -C "$N" -c user.name=t -c user.email=t@t commit -q --allow-empty -m base
printf '.worktrees/\n' >> "$CM/info/exclude" && git -C "$N" worktree add -q --detach "$C"
mkdir -p "$C/specs/open/features/451-x"
export POOL_IDLE_ROOT="$C"
printf -- '- [x] T1 landed\n- [ ] T3 open\n- [ ] T4 open\n- [ ] T5 open\n' > "$C/specs/open/features/451-x/tasks.md" && task_files "$C/specs/open/features/451-x"
# an open GM question naming T3: a hold on the GM stands only while one does (468 T90)
printf '{"kind": "question", "status": "kept", "question": "may T3 go?"}\n' > "$C/specs/open/features/451-x/gm-review.jsonl"

coord() { printf '{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}' "$C"; }
pool() {  # pool <tasks json of the first tree> : the coordinator's tree, the first tree held by them (or free), the second free
  printf '{"trees": [%s, {"tree": "%s", "feature": "451", "tasks": %s, "since": ""}, {"tree": "%s", "feature": "", "tasks": [], "since": ""}]}\n' \
    "$(coord)" "$B0" "$1" "$B1" > "$CM/builder-pool.json"
}
run() {  # run <final message> [extra json fields] -> sets RC and OUT
  OUT=$(jq -nc --arg m "$1" --argjson x "${2:-{\}}" '{hook_event_name: "Stop", last_assistant_message: $m} + $x' | "$HOOK" stop 2>&1)
  RC=$?
}
expect_block() {  # <what the case is> <words the block holds> [message]
  run "${3:-The builders are running.}"
  if grep -qF -- '"decision":"block"' <<< "$OUT" && grep -qF -- "$2" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$2' ($1), got rc=$RC: $OUT"; fi
}
expect_allow() {  # <what the case is> [message] [extra json fields]
  run "${2:-The builders are running.}" "${3:-{\}}"
  if [ "$RC" -eq 0 ] && [ -z "$OUT" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW ($1), got rc=$RC: $OUT"; fi
}

# --- 477 T633: the pool rule's demand retired - a free tree, one tree held (under the count of 3) and an open task that overlaps
# nothing in flight hold no Stop, and the escapes it read are words now
pool '["T5"]'
expect_allow 'a free tree and an open task'
expect_allow 'a bare SCHED_OK' 'SCHED_OK:'
expect_allow 'a bare POOL_IDLE_OK' 'POOL_IDLE_OK:'
expect_allow 'a POOL_IDLE_OK over the pick' $'Stopping for now.\nPOOL_IDLE_OK: nothing else can be briefed'
# --- the pool's pause (468 T140, make pool-pause): the stop says nothing, the pass recorded
printf '{"tasks": [], "paused": {"reason": "the GM stopped the run", "utc": "t"}}\n' > "$CM/pool-hold.json"
expect_allow 'the pool paused'
grep -rqs '"rule": *"pool-paused"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the pause's pass is not in the guard log"; }
rm -f "$CM/pool-hold.json"
# --- the soft cap's pause (477 T401, make pool-pause SOFT_CAP=1): it stands while the account's cap is at the figure it was made
# at; raised above it, the Stop takes it out, its line printed with no block, once (the cap's state where USAGE_CAP_DIR names it)
export USAGE_CAP_DIR="$W/usage-cap"; mkdir -p "$USAGE_CAP_DIR"
printf '{"tasks": [], "paused": {"reason": "the weekly soft cap (60%%) is reached", "utc": "2026-12-10T00:18:39Z", "soft_cap": {"account": "a", "usage": 61, "cap": 60}}}\n' > "$CM/pool-hold.json"
printf '{"a": {"cap": 60}}\n' > "$USAGE_CAP_DIR/caps.json"
expect_allow 'the soft cap paused'
printf '{"a": {"cap": 85}}\n' > "$USAGE_CAP_DIR/caps.json"
run 'The builders are running.'
if [ "$RC" -eq 0 ] && ! grep -qF '"decision"' <<< "$OUT" && grep -qF 'pause lifted (the cap now 85%)' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the lift said with no block, got rc=$RC: $OUT"; fi
grep -qs '"paused"' "$CM/pool-hold.json" && { fail=$((fail+1)); echo "FAIL: the lifted pause is still in the file"; } || pass=$((pass+1))
run 'The builders are running.'
grep -qF 'pause lifted' <<< "$OUT" && { fail=$((fail+1)); echo "FAIL: the lift said twice: $OUT"; } || pass=$((pass+1))
# its week reset: lifted at the cap it was made at (S916)
# Asserts COORDINATOR_KEPT_AWAKE.pause_holds_wake.
# Asserts POOL_TREES_KEPT_BUSY.pause_silences.
printf '{"tasks": [], "paused": {"reason": "the weekly soft cap (60%%) is reached", "utc": "t", "soft_cap": {"account": "a", "usage": 61, "cap": 60, "resets": 1000}}}\n' > "$CM/pool-hold.json"
printf '{"a": {"cap": 60}}\n' > "$USAGE_CAP_DIR/caps.json"
run 'The builders are running.'
if ! grep -qF '"decision"' <<< "$OUT" && grep -qF 'pause lifted (the account'"'"'s week has reset)' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the reset's lift said with no block, got rc=$RC: $OUT"; fi
rm -f "$CM/pool-hold.json" "$USAGE_CAP_DIR/caps.json"; unset USAGE_CAP_DIR
# --- allowed: a builder or any subagent
expect_allow 'a subagent' 'done' '{"agent_id": "a1b2"}'
# --- 461 T21 (D9): the lane holds an open batch and no make lane-wait of this clone runs: blocked with the command; the wait's
# make in the coordinator's tree, the lane's escape with its reason, and the batch landed pass
P="$W/proc"; mkdir -p "$P/self" "$CM/karo-lane"
export POOL_IDLE_PROC="$P"
printf '{"event": "batch", "batch": "461-1", "changes": ["abcdef1"]}\n' > "$CM/karo-lane/lane.jsonl"
expect_block 'an open batch with no wait' "batch 461-1 is open on the lane, and no watchdog of this clone runs"
expect_block 'with the command to start' "make -C $C watchdog"
expect_block 'the bare lane escape' 'LANE_WAIT_OK with no reason' 'LANE_WAIT_OK: later'
expect_allow 'the lane escape' $'Stopping.\nLANE_WAIT_OK: the GM asked to stop'
grep -rqs '"rule": *"LANE_WAIT_OK"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the lane escape's use is not in the guard log"; }
expect_allow 'a subagent over an open batch' 'done' '{"agent_id": "a1b2"}'
mkdir -p "$P/12"; printf 'make\0lane-wait\0' > "$P/12/cmdline"; ln -s /elsewhere "$P/12/cwd"
expect_block 'a wait of another tree' 'batch 461-1 is open on the lane'
rm "$P/12/cwd"; ln -s "$C" "$P/12/cwd"
expect_allow "the wait runs in the coordinator's tree"
# --- 468 T216: a second make lane-wait of the coordinator's tree is refused at PreToolUse while one runs, its pid named; LANE_WAIT_OK passes it
pre() {  # pre <command> -> sets RC and OUT
  OUT=$(jq -nc --arg c "$1" --arg d "$W" '{hook_event_name: "PreToolUse", tool_name: "Bash", cwd: $d, tool_input: {command: $c}}' | "$HOOK" pretool 2>&1)
  RC=$?
}
pre "make -C $C -s lane-wait"
[ "$RC" -eq 2 ] && grep -qF 'a make lane-wait of this clone already runs (pid 12)' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a second lane-wait is not refused naming the first's pid, got rc=$RC: $OUT"; }
pre "LANE_WAIT_OK=\"the first one is stuck\" make -C $C -s lane-wait"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: LANE_WAIT_OK with its reason does not pass a second lane-wait, got rc=$RC: $OUT"; }
grep -rqs '"rule": *"lane-wait-again-ok"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the second lane-wait's escape is not in the guard log"; }
pre "LANE_WAIT_OK=x make -C $C -s lane-wait"
[ "$RC" -eq 2 ] && grep -qF 'LANE_WAIT_OK with no reason given' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a bare LANE_WAIT_OK passes a second lane-wait, got rc=$RC: $OUT"; }
rm "$P/12/cwd"; ln -s /elsewhere "$P/12/cwd"
pre "make -C $C -s lane-wait"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a lane-wait is refused while only another tree's runs, got rc=$RC: $OUT"; }
rm -r "$P/12"
pre "make -C $C -s lane-wait"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the first lane-wait is refused, got rc=$RC: $OUT"; }
# 477 T548: the clone's watchdog running (its lock held), a lane-wait beside it is refused - the watchdog steps the same wait
exec 9>"$CM/karo-lane/watchdog.lock"; flock -n 9
pre "make -C $C -s lane-wait"
[ "$RC" -eq 2 ] && grep -qF 'the watchdog of this clone runs and steps the lane' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a lane-wait beside a running watchdog is not refused, got rc=$RC: $OUT"; }
# 494 T44: a hand start of the clone's make watchdog while its lock is held is refused before it launches; its stop passes
# Asserts COORDINATOR_KEPT_AWAKE.one_wake_up.
pre "make -C $C watchdog"
[ "$RC" -eq 2 ] && grep -qF 'the watchdog of this clone already runs' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a second make watchdog is not refused, got rc=$RC: $OUT"; }
pre "make -C $C watchdog-stop REASON=\"rightly idle now\""
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: make watchdog-stop is refused beside a running watchdog, got rc=$RC: $OUT"; }
flock -u 9; exec 9>&-
# --- 477 T216: a session's tier-cycle for a batch whose runner-started tier-cycle runs, or whose reply is recorded, is refused
# Asserts ONE_AGENT_PER_JOB.one_tier_cycle_a_batch.
agent() {  # agent <prompt> -> sets RC and OUT
  OUT=$(jq -nc --arg p "$1" --arg d "$W" '{hook_event_name: "PreToolUse", tool_name: "Agent", cwd: $d, tool_input: {subagent_type: "tier-cycle", prompt: $p}}' | "$HOOK" pretool 2>&1)
  RC=$?
}
TC="MODE review: TREE=$C BATCH=461-1 BUNDLE=$CM/karo-lane/reviews/461-1.md"
printf '{"event": "owed", "batch": "461-1", "review": "%s", "moved": true, "pid": 13, "agent_log": "%s"}\n' "$CM/karo-lane/reviews/461-1.md" "$CM/karo-lane/agents/461-1.log" >> "$CM/karo-lane/lane.jsonl"
mkdir -p "$P/13"; printf '13 (claude) S 1 2 3' > "$P/13/stat"; printf 'KARO_LANE_AGENT=461-1\0' > "$P/13/environ"
agent "$TC"
[ "$RC" -eq 2 ] && grep -qF "batch 461-1's tier review is already dispatched: the lane's runner started its tier-cycle (pid 13" <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle beside the runner's running one is not refused, got rc=$RC: $OUT"; }
agent "$TC"$'\nTIER_CYCLE_OK: x'
[ "$RC" -eq 2 ] && grep -qF 'TIER_CYCLE_OK with no reason given' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a bare TIER_CYCLE_OK passes, got rc=$RC: $OUT"; }
rm -r "$P/13"
agent "$TC"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle after the runner's ended with no reply is refused, got rc=$RC: $OUT"; }
printf '{"event": "reviewed", "batch": "461-1"}\n' > "$CM/karo-lane/findings.jsonl"
agent "$TC"
[ "$RC" -eq 2 ] && grep -qF "batch 461-1's tier review reply is already recorded" <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle over a recorded reply is not refused, got rc=$RC: $OUT"; }
rm "$CM/karo-lane/findings.jsonl"
printf '{"event": "landed", "batch": "461-1"}\n' >> "$CM/karo-lane/lane.jsonl"
expect_allow 'the batch landed'
# --- 477 T295: a session's spec-cycle (or spec-amend) on a feature whose spec-cycle still runs is refused, naming it (483 on
# 2026-12-09: a SendMessage resumed its spec-cycle, and the session dispatched a second beside it)
# Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
SA="$W/s/sess/subagents"; mkdir -p "$SA"
cycle() {  # cycle <kind> <prompt> [agent_id] -> sets RC and OUT
  OUT=$(jq -nc --arg k "$1" --arg p "$2" --arg t "$W/s/sess.jsonl" --arg a "${3:-}" '{hook_event_name: "PreToolUse", tool_name: "Agent", transcript_path: $t, tool_input: {subagent_type: $k, prompt: $p}} + (if $a == "" then {} else {agent_id: $a} end)' | "$HOOK" pretool 2>&1)
  RC=$?
}
printf '{"agentType":"spec-cycle","description":"483 amendment: the GM pilot review"}' > "$SA/agent-a483.meta.json"
jq -nc '{type: "user", message: {role: "user", content: "Feature 483 in /t: amend its spec"}}' > "$SA/agent-a483.jsonl"
SC='TREE=/t FEATURE=483 WHAT=round 2'
cycle spec-cycle "$SC"
[ "$RC" -eq 2 ] && grep -qF 'pool-idle: feature 483 already has a spec-cycle running (agent a483, "483 amendment: the GM pilot review"' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a second spec-cycle on 483 is not refused, got rc=$RC: $OUT"; }
cycle spec-amend 'Feature 483 in /t: draft it'
[ "$RC" -eq 2 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a spec-amend beside 483's spec-cycle is not refused, got rc=$RC: $OUT"; }
cycle spec-cycle "$SC"$'\nSPEC_CYCLE_OK: x'
[ "$RC" -eq 2 ] && grep -qF 'SPEC_CYCLE_OK with no reason given' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a bare SPEC_CYCLE_OK passes, got rc=$RC: $OUT"; }
cycle spec-cycle "$SC"$'\nSPEC_CYCLE_OK: its agent was stopped by hand'
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: SPEC_CYCLE_OK with its reason is refused, got rc=$RC: $OUT"; }
for c in "spec-cycle|TREE=/t FEATURE=484 WHAT=x|" "spec-amend|Feature 483 in /t|a483" "spec-fidelity|$SC|"; do
  IFS='|' read -r k p a <<< "$c"
  cycle "$k" "$p" "$a"
  [ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: expected ALLOW ($c), got rc=$RC: $OUT"; }
done
printf '{"agentType":"spec-cycle","description":"483 amendment: the GM pilot review","finished":true}' > "$SA/agent-a483.meta.json"
cycle spec-cycle "$SC"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a spec-cycle after 483's finished one is refused, got rc=$RC: $OUT"; }
# a cycle that `make spec-cycle` asked for stands on 485: the session's own is refused beside it, and passes once the ask is gone
mkdir -p "$CM/karo-spec-cycle/asks"; echo '{}' > "$CM/karo-spec-cycle/asks/485.json"
beside() { OUT=$(jq -nc --arg t "$W/s/sess.jsonl" --arg c "$CM/.." '{hook_event_name: "PreToolUse", tool_name: "Agent", transcript_path: $t, cwd: $c, tool_input: {subagent_type: "spec-cycle", prompt: "TREE=/t FEATURE=485 WHAT=x"}}' | "$HOOK" pretool 2>&1); RC=$?; }
beside
[ "$RC" -eq 2 ] && grep -qF 'pool-idle: feature 485 already has a cycle by `make spec-cycle` standing' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a spec-cycle beside the program's on 485 is not refused, got rc=$RC: $OUT"; }
rm -r "$CM/karo-spec-cycle"; beside
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a spec-cycle after the program's cycle is refused, got rc=$RC: $OUT"; }
# --- 477 T332: a SendMessage resuming a finished drafter of a feature is refused while another drafter of that feature runs
# Asserts ONE_AGENT_PER_JOB.one_drafter_a_feature.
send() {  # send <to> <message> [agent_id] -> sets RC and OUT
  OUT=$(jq -nc --arg to "$1" --arg m "$2" --arg t "$W/s/sess.jsonl" --arg a "${3:-}" '{hook_event_name: "PreToolUse", tool_name: "SendMessage", transcript_path: $t, tool_input: {to: $to, message: $m}} + (if $a == "" then {} else {agent_id: $a} end)' | "$HOOK" pretool 2>&1)
  RC=$?
}
send a483 'round 2: apply the verdict'
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: resuming 483's finished drafter with no other running is refused, got rc=$RC: $OUT"; }
printf '{"agentType":"spec-cycle","description":"483 second cycle"}' > "$SA/agent-a483b.meta.json"
jq -nc '{type: "user", message: {role: "user", content: "TREE=/t FEATURE=483 WHAT=round 2"}}' > "$SA/agent-a483b.jsonl"
send a483 'round 2: apply the verdict'
[ "$RC" -eq 2 ] && grep -qF 'pool-idle: feature 483 already has a spec-cycle running (agent a483b, "483 second cycle"' <<< "$OUT" && grep -qF 'resuming spec-cycle a483 would draft beside it' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: resuming 483's drafter beside a running one is not refused, got rc=$RC: $OUT"; }
send a483 $'round 2\nSPEC_CYCLE_OK: x'
[ "$RC" -eq 2 ] && grep -qF 'SPEC_CYCLE_OK with no reason given' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a bare SPEC_CYCLE_OK on a resume passes, got rc=$RC: $OUT"; }
send a483 $'round 2\nSPEC_CYCLE_OK: the other one was stopped by hand'
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: SPEC_CYCLE_OK with its reason on a resume is refused, got rc=$RC: $OUT"; }
for c in "a483|round 2|a483b" "a483b|go on|" "amissing|go on|" "../x|go on|"; do
  IFS='|' read -r to m a <<< "$c"
  send "$to" "$m" "$a"
  [ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: expected ALLOW ($c), got rc=$RC: $OUT"; }
done
rm "$SA/agent-a483b.meta.json" "$SA/agent-a483b.jsonl"
# --- 461 T152: the lane's hold (make lane-hold), as 477 T750 reads it: a deliberate stop. A passing Stop under it prints the hold's
# one line, the lane rule's hold of the waiting hand-in not asked; a hold with hand-ins waiting past LANE_HOLD_STALE_S (30 minutes),
# or standing past DELIBERATE_STOP_REMIND_S, holds the Stop ONCE with its reminder and the release command, no escape asked
# Asserts LANE_HOLD_RELEASED.stale_bound, LANE_HOLD_RELEASED.standing_bound and LANE_HOLD_RELEASED.reminded_once.
expect_said() {  # <what the case is> <words the line holds> [message]
  run "${3:-The builders are running.}"
  if [ "$RC" -eq 0 ] && ! grep -qF -- '"decision"' <<< "$OUT" && grep -qF -- "$2" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected a pass saying '$2' ($1), got rc=$RC: $OUT"; fi
}
hold() { printf '{"utc": "%s", "reason": "the hand landing of T101", "who": "the tree c"}\n' "$1" > "$CM/karo-lane/hold.json"; }
# the hold is placed now in every case, so each rendered message reads the same ("0 min") whenever the suite runs; a stale hold is
# the bound set to 0 (the knob), a young one the default bound
hold "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
expect_said 'a young hold holds no stop, its one line printed' "pool-idle: a deliberate stop: the lane is HELD (0 min, by the tree c: the hand landing of T101), 0 hand-in(s) waiting under it - no runner starts until: make -C $C lane-release - the lane resting under it is no stall, so no watchdog or escape is asked for it"
expect_allow 'a subagent under a hold' 'done' '{"agent_id": "a1b2"}'
LANE_HOLD_STALE_S=0 expect_said 'a hold past the stale bound that nothing waits under holds no stop' 'a deliberate stop: the lane is HELD'
# a hand-in queued under the hold: its commit on the pool's log and under its done ref
git -C "$C" -c user.name=t -c user.email=t@t commit -q --allow-empty -m one
sha=$(git -C "$C" rev-parse HEAD)
git -C "$C" update-ref refs/karo/done/461-T12 "$sha"
printf '{"event": "done", "handed_in": true, "detail": "461 T12", "commit": "%s", "utc": "2026-11-28T19:05:00Z"}\n' "$sha" > "$CM/builder-pool.log"
expect_said 'a young hold with a hand-in waiting holds no stop' '1 hand-in(s) waiting under it'
LANE_HOLD_STALE_S=0 expect_block 'hand-ins waiting under a hold past the stale bound: reminded' "pool-idle: a deliberate stop has stood past its reminder bound: the lane is HELD (0 min, by the tree c: the hand landing of T101), 1 hand-in(s) waiting under it - no runner starts until: make -C $C lane-release. Said once: if it is over, release it; if not, end the turn again"
LANE_HOLD_STALE_S=0 expect_said '...once' 'a deliberate stop: the lane is HELD'
grep -rqs '"rule": *"lane-held-remind"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the hold's reminder is not in the guard log"; }
rm -f "$CM/karo-lane/deliberate-reminded.json"
DELIBERATE_STOP_REMIND_S=0 expect_block 'a hold past the reminder bound: reminded' 'a deliberate stop has stood past its reminder bound'
# released: the hand-in waiting with no wait running holds the Stop again, the lane rule's own block
rm "$CM/karo-lane/hold.json" "$CM/karo-lane/deliberate-reminded.json"
expect_block 'released: the waiting hand-in holds the stop' 'waiting on the lane, and no watchdog'
rm "$CM/builder-pool.log"; git -C "$C" update-ref -d refs/karo/done/461-T12
expect_allow 'released: nothing said'
# --- the handover note (470 T59; its restart half retired by 477 T269): past 200k the coordinator's Stop is held by no handover
# rule, paused or not, and is still noted for make coordinator-handover; a SessionStart after /clear is handed nothing
# Asserts COORDINATOR_HANDOVER_NOTE.handover_by_hand and COORDINATOR_HANDOVER_NOTE.stop_noted.
printf '%s\n' '{"type":"assistant","message":{"usage":{"input_tokens":250000}}}' > "$W/s1.jsonl"
HO=$(jq -nc --arg t "$W/s1.jsonl" '{session_id: "s1", transcript_path: $t}')
run 'Done.' "$HO"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a Stop past 200k is held, got rc=$RC: $OUT"; }
printf '{"tasks": [], "paused": {"reason": "the GM stopped the run", "utc": "t"}}\n' > "$CM/pool-hold.json"
run 'Done.' "$HO"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a paused Stop past 200k is held, got rc=$RC: $OUT"; }
rm -f "$CM/pool-hold.json"
[ -s "$CM/karo-handover/session.json" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the Stop did not note the session"; }
printf '# handover\n' > "$W/h1.md"
printf '%s\n' "{\"session\": \"s1\", \"tokens\": 250000, \"file\": \"$W/h1.md\"}" > "$CM/karo-handover/log.jsonl"
OUT=$(printf '{"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"}' | "$HOOK" SessionStart 2>&1); RC=$?
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a start after /clear is handed a handover, got rc=$RC: $OUT"; }
# --- 477 T385: an open owed item with nothing to wake the session holds the Stop naming the wait; the wait running, the escape and
# every item done pass
printf '{"note": "land T384", "when": "T384 reaches develop", "state": "open"}\n' > "$CM/karo-owed.jsonl"
rm -rf "$P/12"; mkdir -p "$P/12"; printf 'make\0lane-wait\0' > "$P/12/cmdline"; ln -s "$C" "$P/12/cwd"
expect_allow 'an open owed item with the wait running'
rm -rf "$P/12"
expect_block 'an open owed item with nothing to wake the session' 'pool-idle: the owed list holds open item(s) #1 (make owed names them), and nothing will wake this session'
expect_block '...with the watchdog to start' "make -C $C watchdog"
expect_allow 'the owed rule escaped' $'Stopping.\nLANE_WAIT_OK: the GM asked to stop'
printf '{"note": "land T384", "when": "T384 reaches develop", "state": "done"}\n' > "$CM/karo-owed.jsonl"
expect_allow 'every owed item done'
rm "$CM/karo-owed.jsonl"
unset POOL_IDLE_PROC
printf '{}' | "$HOOK" stop >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-pool-idle-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
