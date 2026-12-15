#!/usr/bin/env bash
# test-pool-idle-hooks.sh - prove pool-idle-hooks still bites (feature 451 T313): the coordinating session's Stop over a free pool
# tree and a READY queue entry that overlaps nothing in flight is blocked, naming the tree, the task and the one command; a builder
# or any subagent, a coordinator's tree with no pool tree, the settled count reached, a queue whose open entries wait or run alone, an overlapping
# entry, a malformed queue and the escape with its reason where no pick stands pass (470 T133: over a pick, it is held). Red when the guard's block is removed: every expect_block then
# finds no decision.
set -u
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
mkdir -p "$C/specs/451-x"
export POOL_IDLE_ROOT="$C"
printf -- '- [x] T1 landed\n- [ ] T3 open\n- [ ] T4 open\n- [ ] T5 open\n' > "$C/specs/451-x/tasks.md"
# an open GM question naming T3: a waits=GM holds only while one does (468 T90)
printf '{"kind": "question", "status": "kept", "question": "may T3 go?"}\n' > "$C/specs/451-x/gm-review.jsonl"

coord() { printf '{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}' "$C"; }
pool() {  # pool <tasks json of the first tree> : the coordinator's tree, the first tree held by them (or free), the second free
  printf '{"trees": [%s, {"tree": "%s", "feature": "451", "tasks": %s, "since": ""}, {"tree": "%s", "feature": "", "tasks": [], "since": ""}]}\n' \
    "$(coord)" "$B0" "$1" "$B1" > "$CM/builder-pool.json"
}
queue() { printf '%b' "$1" > "$C/specs/451-x/queue.txt"; }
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

# --- blocked: a free tree, one tree held (under the count of 3), a READY entry that overlaps nothing in flight
pool '["T5"]'
queue 'T5 fix crates=rust/guard files=-\nT3 fix files=rust/guard/src/lib.rs\nT4 fix jobs=2 crates=rust/gate/crates/task files=Makefile\n'
expect_block 'the tree, the task and the command' "$B1 is free and 451 T4 is READY"
expect_block 'the one command' 'make builder-brief T=T4 F=451 KIND=fix JOBS=2 CRATE=\"rust/gate/crates/task\"'
expect_block 'the departure named' 'start a final-message line with: SCHED_OK: <N TN>'
# nothing held: the first READY entry
pool '[]'
expect_block 'nothing in flight' '451 T5 is READY'
pool '["T5"]'
# the escape with no reason, and a mention of it in a sentence, do not pass
expect_block 'the escape bare' 'POOL_IDLE_OK with no reason' 'POOL_IDLE_OK: ok'
expect_block 'a mention is no escape' '451 T4 is READY' 'I could write POOL_IDLE_OK: but the tree is simply free'
# the token STARTS its line, and the block says so: after a bullet or in backticks it is not taken
expect_block 'the block says where the token goes' 'Or, if the pick cannot be worked yet, start a final-message line with: SCHED_OK: '
expect_block 'a bulleted token is no escape' '451 T4 is READY' $'Stopping.\n- POOL_IDLE_OK: the next entries wait on the GM'
expect_block 'a backticked token is no escape' '451 T4 is READY' '`POOL_IDLE_OK: the next entries wait on the GM`'
# --- the pool's pause (468 T140, make pool-pause): the same stop says nothing, the pass recorded; lifted, it blocks again
printf '{"tasks": [], "paused": {"reason": "the GM stopped the run", "utc": "t"}}\n' > "$CM/pool-hold.json"
expect_allow 'the pool paused'
grep -rqs '"rule": *"pool-paused"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the pause's pass is not in the guard log"; }
rm -f "$CM/pool-hold.json"
expect_block 'the pause lifted' '451 T4 is READY'
# --- the soft cap's pause (477 T401, make pool-pause SOFT_CAP=1): it stands while the account's cap is at the figure it was made
# at; raised above it, the Stop takes it out, its line ending the block, once (the cap's state where USAGE_CAP_DIR names it)
export USAGE_CAP_DIR="$W/usage-cap"; mkdir -p "$USAGE_CAP_DIR"
printf '{"tasks": [], "paused": {"reason": "the weekly soft cap (60%%) is reached", "utc": "2026-12-10T00:18:39Z", "soft_cap": {"account": "a", "usage": 61, "cap": 60}}}\n' > "$CM/pool-hold.json"
printf '{"a": {"cap": 60}}\n' > "$USAGE_CAP_DIR/caps.json"
expect_allow 'the soft cap paused'
printf '{"a": {"cap": 85}}\n' > "$USAGE_CAP_DIR/caps.json"
expect_block 'the soft cap raised past the pause' 'pause lifted (the cap now 85%)'
grep -qs '"paused"' "$CM/pool-hold.json" && { fail=$((fail+1)); echo "FAIL: the lifted pause is still in the file"; } || pass=$((pass+1))
run 'The builders are running.'
grep -qF 'pause lifted' <<< "$OUT" && { fail=$((fail+1)); echo "FAIL: the lift said twice: $OUT"; } || pass=$((pass+1))
rm -f "$CM/pool-hold.json" "$USAGE_CAP_DIR/caps.json"; unset USAGE_CAP_DIR
# --- the handout's base refused over develop and main as they are (470 T108): no block, the wait named once a session
D=1111111111111111111111111111111111111111 M=2222222222222222222222222222222222222222
mkdir -p "$CM/refs/remotes/origin"
echo "$D" > "$CM/refs/heads/develop"; echo "$M" > "$CM/refs/remotes/origin/main"
printf '{"develop": "%s", "main": "%s", "said": "merge-main: stops in scripts/both.py"}\n' "$D" "$M" > "$CM/pool-base-refused.json"
run 'The builders are running.' '{"session_id": "s-base"}'
if [ "$RC" -eq 0 ] && ! grep -qF '"decision"' <<< "$OUT" && grep -qF 'every handout is refused while origin/main 2222222222' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the wait named (a refused base), got rc=$RC: $OUT"; fi
expect_allow 'a refused base, its wait said already' 'The builders are running.' '{"session_id": "s-base"}'
rm -f "$CM/pool-base-refused.json" "$CM/refs/heads/develop"
# --- 477 T133: every take refused for the clone's own commits holds no Stop, the refusal and its route said once
echo "$D" > "$CM/refs/heads/staging"
printf '{"staging": "%s", "main": "%s", "said": "builder-tree: refused - no tree handed out: the clone'"'"'s HEAD holds 1 commit(s) refs/heads/staging lacks, and at hand-in-base staged the coordinator'"'"'s commits reach a builder only through staging and develop - file them: make file-staged MSG=\\"<subject>\\" in /c, then make builder-tree again"}\n' "$D" "$M" > "$CM/pool-clone-refused.json"
run 'The builders are running.' '{"session_id": "s-clone"}'
if [ "$RC" -eq 0 ] && ! grep -qF '"decision"' <<< "$OUT" && grep -qF 'every handout is refused until staging or origin/main moves - builder-tree said: refused' <<< "$OUT" && grep -qF 'make file-staged' <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected the take's refusal named (the clone's own commits), got rc=$RC: $OUT"; fi
expect_allow 'the take refused, its refusal said already' 'The builders are running.' '{"session_id": "s-clone"}'
rm -f "$CM/pool-clone-refused.json" "$CM/refs/heads/staging" "$CM/refs/remotes/origin/main"
expect_block 'the refused base gone' '451 T4 is READY'
expect_block 'the bare escape says where it goes' 'Start a line with: POOL_IDLE_OK: <why the free tree stays free, two words or more>' 'POOL_IDLE_OK:'

# --- 470 T133: the escape is no decision over a pick that stands - held, naming the pick (its reason recorded)
expect_block 'the escape over a standing pick' 'POOL_IDLE_OK does not clear 451 T4 - only a recorded decision does' $'Stopping for now.\nPOOL_IDLE_OK: nothing else can be briefed'
grep -rqs '"rule": *"POOL_IDLE_OK-undecided"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the undecided escape is not in the guard log"; }
# --- allowed: a builder or any subagent
expect_allow 'a subagent' 'done' '{"agent_id": "a1b2"}'
# --- allowed: the settled count reached
L7R_BUILDERS=1 expect_allow 'the count reached'
# --- allowed: every READY entry overlaps the task in flight, waits, or runs alone while a tree is held
queue 'T5 fix crates=rust/guard files=-\nT3 fix files=rust/guard/src/lib.rs\n'
expect_allow 'the READY entry overlaps the task in flight'
queue 'T5 fix crates=rust/guard files=-\nT3 fix files=docs/a.md waits=GM\nT4 fix files=docs/b.md waits=T3\n'
expect_allow 'the open entries wait on the GM and on a task'
# --- allowed: the escape on a line of the final message, with its reason (recorded), where no pick stands
expect_allow 'the escape' $'Stopping for now.\nPOOL_IDLE_OK: the next entries wait on the GM'
grep -rqs '"rule": *"POOL_IDLE_OK"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the escape's use is not in the guard log"; }
queue 'T5 fix crates=rust/guard files=-\nT3 fix files=docs/a.md waits=alone\n'
expect_allow 'the only READY entry runs alone and a tree is held'
# --- 468 T90: a waits=GM no open GM question names holds nothing: READY, and the block flags it
queue 'T5 fix crates=rust/guard files=-\nT4 fix files=docs/a.md waits=GM\n'
expect_block 'a GM wait with no question is handed out' '451 T4 is READY'
expect_block 'and flagged' 'FLAG: T4 waits=GM but no open GM question names it. Ask one'
expect_block 'its command kept above the flag' 'make builder-brief T=T4 F=451 KIND=fix'
# --- 468 T94: a waits=lane:<batch|repair> holds while that batch is open in the lane's log; naming none, it is READY and flagged
queue 'T5 fix crates=rust/guard files=-\nT4 fix files=docs/a.md waits=lane:lane-3\n'
expect_block 'a lane wait on no batch is handed out' '451 T4 is READY'
expect_block 'and flagged' "FLAG: T4 waits=lane:lane-3 but the lane's log names no such batch or repair, so it is READY."
expect_block 'its command kept above the lane flag' 'make builder-brief T=T4 F=451 KIND=fix'
mkdir -p "$CM/l7r-lane"
printf '{"event":"batch","batch":"lane-3","changes":[]}\n' > "$CM/l7r-lane/lane.jsonl"
expect_allow 'a lane wait on an open batch holds' $'Stopping.\nLANE_WAIT_OK: the suite starts no lane-wait'
printf '{"event":"landed","batch":"lane-3"}\n' >> "$CM/l7r-lane/lane.jsonl"
expect_block 'the batch landed, the wait ends on its own' '451 T4 is READY'
rm -r "$CM/l7r-lane"
queue 'T1 fix files=-\n'
expect_allow 'every entry landed'
# a task whose box the tick archived to tasks-done.md is landed too, and a wait on it is over
printf -- '- [x] T9 archived\n' > "$C/specs/451-x/tasks-done.md"
queue 'T9 fix files=-\n'
expect_allow 'the one entry is archived as landed'
queue 'T9 fix files=-\nT3 fix files=docs/a.md waits=T9\n'
expect_block 'a wait on an archived task is over' '451 T3 is READY'
# --- allowed: no free tree; no pool tree; a queue that cannot be read; no queue
queue 'T3 fix files=docs/a.md\n'
printf '{"trees": [%s, {"tree": "%s", "feature": "451", "tasks": ["T5"], "since": ""}]}\n' "$(coord)" "$B0" > "$CM/builder-pool.json"
expect_allow 'no free tree'
printf '{"trees": [%s]}\n' "$(coord)" > "$CM/builder-pool.json"
expect_allow "no pool tree beside the coordinator's"
pool '["T5"]'
queue 'T3 mend files=docs/a.md\n'
expect_allow 'a malformed line holds nobody'
grep -rqs 'queue-unread' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the unread queue is not in the guard log"; }
# another feature's file of the same name that is no builders' queue (a page session's queue.txt, as features 269 and 280 hold)
# hides nothing: the readable queue's READY entry is still reached, and with none to hand out the Stop passes
mkdir -p "$C/specs/269-pages"; printf '/c/briefs/h1-write.md then:/c/briefs/h1-checks.sh\n' > "$C/specs/269-pages/queue.txt"
queue 'T3 fix files=docs/a.md\n'
expect_block "another feature's queue.txt of another form hides nothing" '451 T3 is READY'
queue 'T3 fix files=docs/a.md waits=GM\n'
expect_allow "another feature's queue.txt of another form holds nobody"
rm -r "$C/specs/269-pages"
# --- 451 T313's round-3 ruling (T421), as 461 T178 restated it: an open performance task of a started feature with no queue line
# is named as the scheduling policy's pick, with the make builder-brief command that hands it out, though nothing is READY; its
# line with waits= quiets it
printf -- '- [ ] T3 open\n- [ ] T6 [perf] the faster gate\n' > "$C/specs/451-x/tasks.md"
printf '{"feature": "451-x", "task": "T3", "utc": "2026-11-27T01:00:00Z"}\n' > "$CM/task-starts.jsonl"
expect_block 'an unlisted performance task is named the pick' "451 T6 has no queue line and is the scheduling policy's pick"
expect_block 'with the command that hands it out' 'make builder-brief T=T6 F=451 KIND=fix'
expect_block 'and the one that records what it waits on' 'make queue-add T=T6 F=451 KIND=fix WAITS='
queue 'T3 fix files=docs/a.md waits=session\nT6 fix files=- waits=session\n'
expect_allow 'its line with waits= quiets it'
rm "$CM/task-starts.jsonl"
# --- 451 T481: a READY fix entry whose task line names a new mechanism is a command make builder-brief refuses: the block says
# make queue's flag under it, with the build-half command
printf -- '- [ ] T3 a new guard over the queue\n' > "$C/specs/451-x/tasks.md"
queue 'T3 fix files=docs/a.md\n'
expect_block 'a refused fix command is flagged' "FLAG: T3 is typed fix but names a new mechanism"
expect_block 'with the build-half command' 'make builder-brief T=T3 F=451 KIND=build-half ENTRY=1'
# --- 470 T160: past the memory line the fix ranked first is refused and the measurement under it takes its share: the Stop walks
# to the measurement, naming the work it passed and briefing it with that SCHED_OK
printf -- '- [ ] T3 open\n- [ ] T4 open\n' > "$C/specs/451-x/tasks.md"
queue 'T3 fix files=docs/a.md\nT4 measurement measures=1 files=-\n'
mkdir -p "$CM/l7r-events/samples" "$W/proc-empty"
printf '{"shared": {"used": 6442450944, "max": 10737418240}}\n' > "$CM/l7r-events/samples/mem-samples.jsonl"
POOL_IDLE_PROC="$W/proc-empty" expect_block 'the work passed over named' '451 T3, ranked above it, the handout refuses (builder-tree refuses every tree: memory in use is 6.00 of 10.00 GiB'
POOL_IDLE_PROC="$W/proc-empty" expect_block 'the lower pick briefed past it' 'SCHED_OK=\"451 T3 refused by the handout\"'
rm "$CM/l7r-events/samples/mem-samples.jsonl"
# --- 477 T19: the lane's runner owes repair r266 of 451 T9, holding no tree: the held Stop offers the SCHED_OK line naming its id,
# and a SCHED_OK citing a repair with no id is held, the line said again with the id
mkdir -p "$CM/l7r-lane" "$C/docs/settings"
printf '{"lane-dispatch": {"state": "runner", "why": "477 T19 suite", "who": "t", "utc": "2026-12-06T01:20:00Z"}}\n' > "$C/docs/settings/switches.json"
printf '{"utc": "2026-12-06T01:20:00Z", "repair": "r266", "feature": "451-x", "tasks": ["T9"], "kind": "fix", "ejected": ["0123456789abcdef0123456789abcdef01234566"], "batch": "lane-1", "why": "red", "units": ["rust/gate lint"], "attempt": "/c/a.log"}\n' > "$CM/l7r-lane/repairs.jsonl"
printf '{"utc": "2026-12-06T01:20:00Z", "event": "eject", "batch": "lane-1", "change": "0123456789abcdef0123456789abcdef01234566", "repair": "r266", "why": "red"}\n{"utc": "2026-12-06T01:20:01Z", "event": "owed", "batch": "lane-1", "repair": "r266", "line": "lane: ...", "moved": true}\n' > "$CM/l7r-lane/lane.jsonl"
queue 'T3 fix files=docs/a.md\n'
expect_block 'the SCHED_OK line naming the owed repair offered' "SCHED_OK: 451 T3 yields to the lane's owed repair 451 T9 (repair r266), which holds no tree yet"
expect_block 'a SCHED_OK citing a repair with no id held' "SCHED_OK: 451 T3 waits on the lane's owed repair (repair r266)" "SCHED_OK: 451 T3 waits on the lane's owed repair"
rm "$CM/l7r-lane/repairs.jsonl" "$CM/l7r-lane/lane.jsonl" "$C/docs/settings/switches.json"
rm "$C/specs/451-x/queue.txt"
expect_allow 'no queue'
# --- 461 T21 (D9): the lane holds an open batch and no make lane-wait of this clone runs: blocked with the command; the wait's
# make in the coordinator's tree, the lane's escape with its reason, and the batch landed pass
P="$W/proc"; mkdir -p "$P/self" "$CM/l7r-lane"
export POOL_IDLE_PROC="$P"
printf '{"event": "batch", "batch": "461-1", "changes": ["abcdef1"]}\n' > "$CM/l7r-lane/lane.jsonl"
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
exec 9>"$CM/l7r-lane/watchdog.lock"; flock -n 9
pre "make -C $C -s lane-wait"
[ "$RC" -eq 2 ] && grep -qF 'the watchdog of this clone runs and steps the lane' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a lane-wait beside a running watchdog is not refused, got rc=$RC: $OUT"; }
flock -u 9; exec 9>&-
# --- 477 T216: a session's tier-cycle for a batch whose runner-started tier-cycle runs, or whose reply is recorded, is refused
agent() {  # agent <prompt> -> sets RC and OUT
  OUT=$(jq -nc --arg p "$1" --arg d "$W" '{hook_event_name: "PreToolUse", tool_name: "Agent", cwd: $d, tool_input: {subagent_type: "tier-cycle", prompt: $p}}' | "$HOOK" pretool 2>&1)
  RC=$?
}
TC="MODE review: TREE=$C BATCH=461-1 BUNDLE=$CM/l7r-lane/reviews/461-1.md"
printf '{"event": "owed", "batch": "461-1", "review": "%s", "moved": true, "pid": 13, "agent_log": "%s"}\n' "$CM/l7r-lane/reviews/461-1.md" "$CM/l7r-lane/agents/461-1.log" >> "$CM/l7r-lane/lane.jsonl"
mkdir -p "$P/13"; printf '13 (claude) S 1 2 3' > "$P/13/stat"; printf 'L7R_LANE_AGENT=461-1\0' > "$P/13/environ"
agent "$TC"
[ "$RC" -eq 2 ] && grep -qF "batch 461-1's tier review is already dispatched: the lane's runner started its tier-cycle (pid 13" <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle beside the runner's running one is not refused, got rc=$RC: $OUT"; }
agent "$TC"$'\nTIER_CYCLE_OK: x'
[ "$RC" -eq 2 ] && grep -qF 'TIER_CYCLE_OK with no reason given' <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a bare TIER_CYCLE_OK passes, got rc=$RC: $OUT"; }
rm -r "$P/13"
agent "$TC"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle after the runner's ended with no reply is refused, got rc=$RC: $OUT"; }
printf '{"event": "reviewed", "batch": "461-1"}\n' > "$CM/l7r-lane/findings.jsonl"
agent "$TC"
[ "$RC" -eq 2 ] && grep -qF "batch 461-1's tier review reply is already recorded" <<< "$OUT" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a tier-cycle over a recorded reply is not refused, got rc=$RC: $OUT"; }
rm "$CM/l7r-lane/findings.jsonl"
printf '{"event": "landed", "batch": "461-1"}\n' >> "$CM/l7r-lane/lane.jsonl"
expect_allow 'the batch landed'
# --- 477 T295: a session's spec-cycle (or spec-amend) on a feature whose spec-cycle still runs is refused, naming it (483 on
# 2026-12-09: a SendMessage resumed its spec-cycle, and the session dispatched a second beside it)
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
# --- 477 T332: a SendMessage resuming a finished drafter of a feature is refused while another drafter of that feature runs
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
# --- 461 T152: the lane's hold (make lane-hold). Hand-ins waiting under a hold older than LANE_HOLD_STALE_S (30 minutes) hold the
# Stop with the release command; the escape LANE_HOLD_OK with its reason passes, recorded; a passing Stop says nothing of a hold
# (the prompt names it: test-clone-sync-hooks.sh), and another rule's block ends with the hold's one line
hold() { printf '{"utc": "%s", "reason": "the hand landing of T101", "who": "the tree c"}\n' "$1" > "$CM/l7r-lane/hold.json"; }
# the hold is placed now in every case, so each rendered message reads the same ("0 min") whenever the suite runs; a stale hold is
# the bound set to 0 (the knob), a young one the default bound
hold "$(date -u +%Y-%m-%dT%H:%M:%SZ)"
expect_allow 'a young hold holds no stop and says nothing at it'
expect_allow 'a subagent under a hold' 'done' '{"agent_id": "a1b2"}'
LANE_HOLD_STALE_S=0 expect_allow 'a hold past the bound that nothing waits under holds no stop'
# a hand-in queued under the hold: its commit on the pool's log and under its done ref
git -C "$C" -c user.name=t -c user.email=t@t commit -q --allow-empty -m one
sha=$(git -C "$C" rev-parse HEAD)
git -C "$C" update-ref refs/l7r/done/461-T12 "$sha"
printf '{"event": "done", "handed_in": true, "detail": "461 T12", "commit": "%s", "utc": "2026-11-28T19:05:00Z"}\n' "$sha" > "$CM/builder-pool.log"
LW=$'LANE_WAIT_OK: the GM asked to stop'
LANE_HOLD_STALE_S=0 expect_block 'hand-ins waiting under a hold past the bound' 'and 1 hand-in(s) wait under it. Release it before this turn ends (it starts the runner):' "$LW"
LANE_HOLD_STALE_S=0 expect_block 'with the release command' "make -C $C lane-release" "$LW"
LANE_HOLD_STALE_S=0 expect_block 'the escape named' 'LANE_HOLD_OK: <why the lane stays held, two words or more>' "$LW"
LANE_HOLD_STALE_S=0 expect_block 'the bare hold escape' 'LANE_HOLD_OK with no reason' "$LW"$'\nLANE_HOLD_OK: later'
LANE_HOLD_STALE_S=0 expect_allow 'the hold escape passes' "$LW"$'\nLANE_HOLD_OK: the hand landing still runs'
grep -rqs '"rule": *"LANE_HOLD_OK"' "$W/log" && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the hold escape's use is not in the guard log"; }
expect_allow 'a young hold with a hand-in waiting holds no stop' "$LW"
# another rule's block ends with the hold's one line
expect_block 'a young hold ends the lane rule'"'"'s block' 'pool-idle: the lane is HELD ('
expect_block '...its one line, with the release command' "1 hand-in(s) waiting under it - no runner starts until: make -C $C lane-release"
rm "$CM/l7r-lane/hold.json" "$CM/builder-pool.log"; git -C "$C" update-ref -d refs/l7r/done/461-T12
expect_allow 'released: nothing said'
# --- the handover note (470 T59; its restart half retired by 477 T269): past 200k the coordinator's Stop is held by no handover
# rule, paused or not, and is still noted for make coordinator-handover; a SessionStart after /clear is handed nothing
printf '%s\n' '{"type":"assistant","message":{"usage":{"input_tokens":250000}}}' > "$W/s1.jsonl"
HO=$(jq -nc --arg t "$W/s1.jsonl" '{session_id: "s1", transcript_path: $t}')
run 'Done.' "$HO"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a Stop past 200k is held, got rc=$RC: $OUT"; }
printf '{"tasks": [], "paused": {"reason": "the GM stopped the run", "utc": "t"}}\n' > "$CM/pool-hold.json"
run 'Done.' "$HO"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a paused Stop past 200k is held, got rc=$RC: $OUT"; }
rm -f "$CM/pool-hold.json"
[ -s "$CM/l7r-handover/session.json" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: the Stop did not note the session"; }
printf '# handover\n' > "$W/h1.md"
printf '%s\n' "{\"session\": \"s1\", \"tokens\": 250000, \"file\": \"$W/h1.md\"}" > "$CM/l7r-handover/log.jsonl"
OUT=$(printf '{"hook_event_name": "SessionStart", "session_id": "s2", "source": "clear"}' | "$HOOK" SessionStart 2>&1); RC=$?
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a start after /clear is handed a handover, got rc=$RC: $OUT"; }
# --- 477 T385: an open owed item with nothing to wake the session holds the Stop naming the wait; the wait running, the escape and
# every item done pass
printf '{"note": "land T384", "when": "T384 reaches develop", "state": "open"}\n' > "$CM/l7r-owed.jsonl"
rm -rf "$P/12"; mkdir -p "$P/12"; printf 'make\0lane-wait\0' > "$P/12/cmdline"; ln -s "$C" "$P/12/cwd"
expect_allow 'an open owed item with the wait running'
rm -rf "$P/12"
expect_block 'an open owed item with nothing to wake the session' 'pool-idle: the owed list holds open item(s) #1 (make owed names them), and nothing will wake this session'
expect_block '...with the watchdog to start' "make -C $C watchdog"
expect_allow 'the owed rule escaped' $'Stopping.\nLANE_WAIT_OK: the GM asked to stop'
printf '{"note": "land T384", "when": "T384 reaches develop", "state": "done"}\n' > "$CM/l7r-owed.jsonl"
expect_allow 'every owed item done'
rm "$CM/l7r-owed.jsonl"
unset POOL_IDLE_PROC
printf '{}' | "$HOOK" stop >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-pool-idle-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
