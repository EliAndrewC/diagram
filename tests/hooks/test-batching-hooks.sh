#!/usr/bin/env bash
# Tests for batching-hooks.sh. Simulates PreToolUse/PostToolUse event sequences and asserts when a
# block fires. Run: tests/hooks/test-batching-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/batching-hooks.sh"
PASS=0; FAIL=0
# GUARD_EDIT_OK: feature 168 - batching-hooks.sh now RECORDS, so this suite writes into a throwaway
# log rather than the session's real one; otherwise `make audit`'s census counts fixture firings.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - the block message is captured in a file of THIS run's own. It was the fixed "$BT_ERR",
# which every concurrent hooks-test (one per session's gate) truncated and rewrote, so the greps below failed on
# whichever checks another run happened to overwrite: 1 and then 3 of them in two back-to-back runs.
BT_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$BT_ERR"' EXIT
# THE SUITE'S CLOCK (feature 449 T98): the guard reads its time from this file beside a fixture's BATCH_STATE_DIR, and `tick` moves it.
# The suite slept 0.75 s before each simulated turn and 2.1 s in a slow one to move the wall clock instead - 29.3 s of the suite alone.
# Each case its own, made by setup(): the cases run in parallel parts (parts.sh), and one shared clock moved every part's time.
tick() { echo $(( $(cat "$BATCH_CLOCK") + $1 )) > "$BATCH_CLOCK"; }

setup() {  # fresh state dir + fast thresholds; the clock moves by `tick`, never by sleeping
  STATE_DIR=$(mktemp -d)
  export BATCH_STATE_DIR="$STATE_DIR" BATCH_THRESHOLD=3 BATCH_WINDOW=6 BATCH_CHEAP_MS=2000 BATCH_SAME_TURN_MS=700
  export BATCH_CLOCK="$STATE_DIR.clock"; date +%s%3N > "$BATCH_CLOCK"
}
teardown() { rm -rf "$STATE_DIR" "$BATCH_CLOCK"; }
ev() { printf '{"session_id":"t1","tool_name":"%s"}' "$1"; }

# one serial turn: a pre, a quick call, a post - with a gap first so it counts as a NEW turn
serial_turn() {
  tick 750                                   # > SAME_TURN_MS: a new turn (700 ms: under the whole suite's load the two calls of a batched turn took over 300 ms apart, and read as two turns)
  "$HOOK" pretool <<<"$(ev Read)" 2>"$BT_ERR"
  local rc=$?
  [ $rc -ne 0 ] && return $rc
  "$HOOK" posttool <<<"$(ev Read)" >/dev/null 2>&1   # immediate post = a fast call
  return 0
}

check() { # label, expected(ok|blocked), actual_rc
  if { [ "$2" = ok ] && [ "$3" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$3" -ne 0 ]; }; then
    echo "  ok    $1"; PASS=$((PASS+1))
  else
    echo "  FAIL  $1 (expected $2, rc=$3)"; [ -s "$BT_ERR" ] && sed 's/^/        /' "$BT_ERR"; FAIL=$((FAIL+1))
  fi
}

# GUARD_EDIT_OK: feature 375 amendment 7, FR-031 - helpers some cases share, defined once before the cases
fold() { tick 750; "$HOOK" pretool <<<"$FOLD" 2>/dev/null; RC=$?; "$HOOK" posttool <<<"$FOLD" >/dev/null 2>&1; return $RC; }
batched_turn() {  # two calls in one turn; echoes the rc of each
  # GUARD_EDIT_OK: feature 164 - the hook's own STDOUT is discarded here. It carries a JSON notice one
  # turn before a block now, and this helper claims to echo the two exit codes and nothing else - so
  # without the redirect the notice landed in the caller's `read` and three vectors failed on text
  # where an integer belonged. The hook's behavior was correct; the harness was conflating the two.
  tick 750
  "$HOOK" pretool <<<"$(ev Read)" >/dev/null 2>"$BT_ERR"; local r1=$?
  "$HOOK" pretool <<<"$(ev Grep)" >/dev/null 2>/dev/null;   local r2=$?
  "$HOOK" posttool <<<"$(ev Read)" >/dev/null 2>&1
  "$HOOK" posttool <<<"$(ev Grep)" >/dev/null 2>&1
  echo "$r1 $r2"
}
slow_turn() { tick 750; "$HOOK" pretool <<<"$(ev Bash)" 2>"$BT_ERR" || return $?; tick 2100; "$HOOK" posttool <<<"$(ev Bash)" >/dev/null 2>&1; }
bg_turn() { tick 750; "$HOOK" pretool <<<'{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"make done","run_in_background":true}}' 2>"$BT_ERR"; local rc=$?; [ $rc -ne 0 ] && return $rc; "$HOOK" posttool <<<'{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"make done","run_in_background":true}}' >/dev/null 2>&1; return 0; }
bash_turn() {  # one Bash turn with the given command string (plain chars only)
  tick 750
  printf '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"%s"}}' "$1" | "$HOOK" pretool 2>"$BT_ERR"
  local rc=$?
  [ $rc -ne 0 ] && return $rc
  printf '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"%s"}}' "$1" | "$HOOK" posttool >/dev/null 2>&1
  return 0
}

case_01() {  # 4 s measured alone 2026-10-12
echo "1. a run of serial single-call turns blocks at the threshold"
# Asserts TOOL_CALLS_BATCHED.run_refused.
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
setup
serial_turn; check "turn 1 allowed" ok $?
serial_turn; check "turn 2 allowed" ok $?
serial_turn; check "turn 3 allowed" ok $?
serial_turn; check "turn 4 BLOCKED (streak hit 3)" blocked $?
teardown; setup
# an image Read is acting on a result, never recon (GM 2026-08-26): at the threshold it passes
serial_turn; serial_turn; serial_turn
tick 750; "$HOOK" pretool <<<'{"session_id":"t1","tool_name":"Read","tool_input":{"file_path":"/tmp/x/crop.png"}}' 2>"$BT_ERR"; check "image Read at the threshold is NOT blocked" ok $?
tick 750; "$HOOK" pretool <<<'{"session_id":"t1","tool_name":"Read","tool_input":{"file_path":"/tmp/x/notes.md"}}' 2>"$BT_ERR"; check "text Read at the threshold still IS" blocked $?
grep -q "you need TOGETHER" "$BT_ERR" && { echo "  ok    block message says what to do"; PASS=$((PASS+1)); } || { echo "  FAIL  block message unhelpful"; FAIL=$((FAIL+1)); }
grep -q "patch MISS" "$BT_ERR" && { echo "  ok    block message carries the retry-patch fold tip"; PASS=$((PASS+1)); } || { echo "  FAIL  no retry-patch tip in the message"; FAIL=$((FAIL+1)); }
grep -q "pad with no-op" "$BT_ERR" && { echo "  ok    block message forbids padding the window"; PASS=$((PASS+1)); } || { echo "  FAIL  no anti-padding tip in the message"; FAIL=$((FAIL+1)); }
teardown
}

case_02() {  # 3 s measured alone 2026-10-12
echo "2. it never deadlocks: the call right after a block is allowed through"
# Asserts TOOL_CALLS_BATCHED.bar_rearmed.
setup
serial_turn; serial_turn; serial_turn
serial_turn; check "blocked once" blocked $?
serial_turn; check "next call allowed (no deadlock)" ok $?
serial_turn; check "and the one after that" ok $?
teardown
}

# GUARD_EDIT_OK: feature 164 - THE WARNING ARRIVES ONE TURN BEFORE THE BLOCK. This is the loudest
# guard in the repository (127 firings in six days, more than every other guard combined) and each
# firing spends the round trip it exists to save; a notice on an ALLOWED call spends nothing.
case_03() {  # 2 s measured alone 2026-10-12
echo "2b. the notice arrives one turn early, and refuses nothing (feature 164)"
# Asserts TOOL_CALLS_BATCHED.notice_first.
setup
serial_turn; serial_turn                       # window "11" - one turn below the bar of 3
tick 750                                     # a NEW turn: without the gap this is call 2 of the last one
NOTICE=$("$HOOK" pretool <<<"$(ev Read)" 2>/dev/null); RC=$?
check "the turn below the bar is still allowed" ok $RC
seen NOTICE -q "BATCHING NOTICE" && { echo "  ok    ...and it carries the notice"; PASS=$((PASS+1)); } || { echo "  FAIL  no notice one turn before the block"; FAIL=$((FAIL+1)); }
printf '%s' "$NOTICE" | jq empty 2>/dev/null && { echo "  ok    ...as valid JSON"; PASS=$((PASS+1)); } || { echo "  FAIL  the notice is not valid JSON"; FAIL=$((FAIL+1)); }
# GUARD_EDIT_OK: ...AND IT IS RECORDED (2026-09-13). The notice fired correctly from the day it landed
# and wrote nothing down, so the log held 700 batching entries, all of them `blocked`, and the GM's
# question - does the one-turn-early notice actually prevent blocks? - had no answer in the record.
# The census test cannot cover this branch: it drives each guard with ONE payload, and reaching the
# notice needs a window of serial turns built up first, which only this suite does.
for _ in $(seq 20); do grep -rlq "serial-recon-notice" "$GUARD_LOG_ROOT" && break; timeout 0.1 tail -f /dev/null; done; grep -rlq "serial-recon-notice" "$GUARD_LOG_ROOT" && { echo "  ok    ...and the notice is recorded, under its own rule"; PASS=$((PASS+1)); } || { echo "  FAIL  the notice left no record - the log cannot price it"; FAIL=$((FAIL+1)); }
grep -rhq '"event": *"reminded"' "$GUARD_LOG_ROOT" 2>/dev/null || grep -rhq 'reminded' "$GUARD_LOG_ROOT" 2>/dev/null && { echo "  ok    ...as a reminder rather than a block"; PASS=$((PASS+1)); } || { echo "  FAIL  the notice recorded itself as something other than a reminder"; FAIL=$((FAIL+1)); }
teardown
setup
QUIET=$("$HOOK" pretool <<<"$(ev Read)" 2>/dev/null)
seen QUIET -q "BATCHING NOTICE" && { echo "  FAIL  a notice on the first turn of all"; FAIL=$((FAIL+1)); } || { echo "  ok    a quiet session gets no notice"; PASS=$((PASS+1)); }
teardown
}

# GUARD_EDIT_OK: feature 249 (GM 2026-09-14) - THE NOTICE SPEAKS ON ANY SINGLE CALL, not only a bare
# read. The history counts a folded single command as a serial turn (one round trip under the cheap
# bound), but the notice carried the block's shape test, so a session reconning in folded commands
# reached the bar with no notice and was blocked cold. The block keeps its shape test (case 3 below
# still proves a folded command is never refused); only the notice is widened.
case_04() {  # 1 s measured alone 2026-10-12
echo "2c. the notice arrives on a FOLDED single call one turn below the bar (feature 249)"
# Asserts TOOL_CALLS_BATCHED.notice_first.
setup
serial_turn; serial_turn                       # window "11" - one below the bar of 3
tick 750
NOTICE=$("$HOOK" pretool <<<'{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"grep -n a f; grep -n b g"}}' 2>/dev/null); RC=$?
check "the folded call is allowed" ok $RC
seen NOTICE -q "BATCHING NOTICE" && { echo "  ok    ...and it carries the notice"; PASS=$((PASS+1)); } || { echo "  FAIL  a folded call one below the bar got no notice"; FAIL=$((FAIL+1)); }
teardown
}
case_05() {  # 1 s measured alone 2026-10-12
echo "2d. ...and on a BACKGROUNDED single call (feature 249: the GM's 'any single call')"
# Asserts TOOL_CALLS_BATCHED.notice_first.
setup
serial_turn; serial_turn
tick 750
NOTICE=$("$HOOK" pretool <<<'{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"make done","run_in_background":true}}' 2>/dev/null); RC=$?
check "the backgrounded call is allowed" ok $RC
seen NOTICE -q "BATCHING NOTICE" && { echo "  ok    ...and it carries the notice"; PASS=$((PASS+1)); } || { echo "  FAIL  a backgrounded call one below the bar got no notice"; FAIL=$((FAIL+1)); }
teardown
}

# GUARD_EDIT_OK: 2026-09-26 - OPTION A (the GM's choice): A FOLDED COMMAND DOES NOT FILL THE WINDOW. It used to count (one
# quick round trip) while only a bare read could be blocked, so a session folding as asked was refused on its first bare
# read afterwards. The fixture sends the real PostToolUse shape, which carries the command, because that is what decides.
case_06() {  # 4 s measured alone 2026-10-12
echo "2e. folded commands never fill the window; bare reads still do, and the notice says which is which"
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
# Asserts TOOL_CALLS_BATCHED.notice_first.
setup
FOLD='{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"grep a f; grep b g"}}'
fold >/dev/null; fold >/dev/null; fold >/dev/null; fold >/dev/null
serial_turn; check "four folded turns then a bare read: allowed" ok $?
serial_turn; check "...and a second bare read (window holds two)" ok $?
NOTICE=$(fold); check "a folded call one below the bar is allowed" ok $?
seen NOTICE -q "BATCHING NOTICE" && { echo "  ok    ...and carries the notice"; PASS=$((PASS+1)); } || { echo "  FAIL  no notice one below the bar"; FAIL=$((FAIL+1)); }
seen NOTICE -q "folded command does not count" && { echo "  ok    ...saying a folded command does not count"; PASS=$((PASS+1)); } || { echo "  FAIL  the notice does not say folding is exempt"; FAIL=$((FAIL+1)); }
serial_turn; check "a third bare read reaches the bar, allowed" ok $?
tick 750; OUT=$("$HOOK" pretool <<<"$(ev Read)" 2>"$BT_ERR"); check "a fourth bare read is refused" blocked $?
[ -z "$OUT" ] && { echo "  ok    ...with no notice printed alongside the refusal"; PASS=$((PASS+1)); } || { echo "  FAIL  a refused call also printed the notice"; FAIL=$((FAIL+1)); }
grep -rhq 'history ' "$GUARD_LOG_ROOT" && { echo "  ok    the log records the window state"; PASS=$((PASS+1)); } || { echo "  FAIL  the log carries no window state"; FAIL=$((FAIL+1)); }
teardown
}

case_07() {  # 1 s measured alone 2026-10-12
echo "3. a batched turn is never interrupted below the threshold"
# Asserts TOOL_CALLS_BATCHED.run_refused.
# NOTE the semantics this pins down: PreToolUse must decide on the FIRST call of a turn, when it
# cannot yet know whether a second call is coming in the same message. So a batch that begins
# exactly at the threshold has its first call blocked - the model re-sends the batch and it goes
# straight through (test 2 proves no deadlock). That is the intended flow, not a bug: the block is
# what prompts the batch. Below the threshold a batch is never interrupted, which is the common case.
setup
serial_turn; serial_turn                       # window "11", under the threshold of 3
read -r r1 r2 <<<"$(batched_turn)"
check "batch below the threshold is never interrupted (call 1)" ok "$r1"
check "batch below the threshold is never interrupted (call 2)" ok "$r2"
teardown
}

case_08() {  # 2 s measured alone 2026-10-12
echo "4. THE REGRESSION: one batched turn no longer absolves the serial run around it"
# Asserts TOOL_CALLS_BATCHED.run_refused.
# The 2026-08-08 finding, and the reason the streak became a window. Under the old CONSECUTIVE
# counter the batch below reset the count to zero, so the two serial turns after it sat at 2 and
# never tripped - which is how a session made 147 single-call round trips out of 162 and was
# blocked twice. In a rolling window the batch is one '0' among the last six and the serial turns
# on either side of it still count.
setup
serial_turn; serial_turn                       # window "11"
read -r r1 r2 <<<"$(batched_turn)"             # window "110"
check "the batch itself is allowed" ok "$r1"
serial_turn; check "serial turn after the batch allowed (window '1101')" ok $?
serial_turn; check "BLOCKED - the batch did not erase the serial turns around it" blocked $?
grep -q "of your last" "$BT_ERR" && { echo "  ok    block message reports the window"; PASS=$((PASS+1)); } || { echo "  FAIL  block message does not report the window"; FAIL=$((FAIL+1)); }
teardown
}

case_09() {  # 4 s measured alone 2026-10-12
echo "5. a SLOW call is real work, not a batchable turn"
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
setup
serial_turn; serial_turn                       # window "11"
slow_turn; check "the slow turn itself is allowed" ok $?   # window "110"
serial_turn; check "serial turn after it allowed" ok $?
serial_turn; check "BLOCKED at 3 serial turns inside the window" blocked $?
teardown
}

case_10() {  # 20 s measured alone 2026-10-12
echo "6. a window of nothing but real work never blocks"
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
setup
slow_turn; slow_turn; slow_turn; slow_turn; slow_turn; slow_turn; slow_turn
slow_turn; check "7 slow turns, no block" ok $?
teardown
}

case_11() {  # 4 s measured alone 2026-10-12
echo "8. a BACKGROUNDED call is never counted as recon, and is never blocked"
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
# Found in use, minutes after the window shipped: `make done` launched with run_in_background
# returns to the model in milliseconds, so the duration test reads the cheapest possible turn -
# and the hook blocked the one thing the loop rules most want you to do.
setup
serial_turn; serial_turn; serial_turn          # window "111" - the very next serial call blocks
bg_turn; check "the backgrounded launch is NOT blocked, even standing at the threshold" ok $?
serial_turn; check "a real serial call right after it still blocks" blocked $?
teardown
setup
bg_turn; bg_turn; bg_turn; bg_turn; bg_turn; check "a run of backgrounded launches never blocks" ok $?
teardown
}
# NOTE what this does NOT claim: a backgrounded turn is still a TURN, so it ages the window like any
# other. Five of them push a serial turn out of a window of six, which is correct - the window asks
# "how much of my RECENT work was one-call recon", and work you did five turns ago is not recent.

case_12() {  # 2 s measured alone 2026-10-12
echo "7. sessions, and the agents of one session, are independent"
# Asserts TOOL_CALLS_BATCHED.window_per_session.
setup
serial_turn; serial_turn; serial_turn
tick 750
"$HOOK" pretool <<<'{"session_id":"other","tool_name":"Read"}' 2>/dev/null
check "a different session is unaffected" ok $?
"$HOOK" pretool <<<'{"session_id":"t1","agent_id":"a1","tool_name":"Read"}' 2>/dev/null
check "an agent of the same session is unaffected" ok $?
"$HOOK" pretool <<<"$(ev Read)" 2>/dev/null
check "the session itself is refused still" blocked $?
teardown
}


case_13() {  # 5 s measured alone 2026-10-12
echo "9. only a recon-SHAPED call is ever blocked (GM 2026-08-10)"
# Asserts TOOL_CALLS_BATCHED.bare_read_counted.
# The 021 profile: 49 of 52 blocks landed on heredoc patch scripts or already-folded commands.
# The batching opportunity is BEHIND a substantive call - blocking it just re-sends it verbatim.
setup
serial_turn; serial_turn; serial_turn          # window "111" - bar is armed
bash_turn "python3 - <<PYEOF_INNER"; check "a heredoc patch script passes at the armed bar" ok $?
bash_turn "grep -n foo x.py && sed -n 1,4p y.py"; check "an &&-fold (the requested batching) passes" ok $?
bash_turn "python3 -m pytest test_checks.py -q"; check "a test run passes" ok $?
tick 750
printf '{"session_id":"t1","tool_name":"Edit","tool_input":{"file_path":"x.py"}}' | "$HOOK" pretool 2>"$BT_ERR"
check "an Edit (real work) passes" ok $?
printf '{"session_id":"t1","tool_name":"Edit","tool_input":{"file_path":"x.py"}}' | "$HOOK" posttool >/dev/null 2>&1
# option A (GM 2026-09-26): the four substantive turns above recorded as NOT counting, so the window is "110000"
H=$("$HOOK" status <<<"$(ev Read)" | sed 's/.*history=\([01]*\).*/\1/')
[ "$H" = 110000 ] && { echo "  ok    the heredoc, fold, test run and Edit did not fill the window"; PASS=$((PASS+1)); } || { echo "  FAIL  substantive turns filled the window (history $H)"; FAIL=$((FAIL+1)); }
serial_turn; serial_turn; serial_turn         # three bare reads re-arm it: "000111"
bash_turn "grep -n foo settlement.py"; check "a naked single grep IS blocked" blocked $?
teardown
}

case_14() {  # 5 s measured alone 2026-10-12
echo "10. after a block the bar re-arms HIGHER (3 -> 6), so a grind session is not blocked forever"
# Asserts TOOL_CALLS_BATCHED.bar_rearmed.
setup
serial_turn; serial_turn; serial_turn
serial_turn; check "first block at 3" blocked $?
serial_turn; serial_turn; serial_turn          # window "111" again
serial_turn; check "NOT re-blocked at 3 - the bar doubled (would have re-fired pre-backoff)" ok $?
serial_turn; serial_turn                       # window "111111": the whole window is serial
serial_turn; check "re-blocked only at the full window of 6" blocked $?
teardown
}

case_15() {  # 11 s measured alone 2026-10-12
echo "11. the raised bar DECAYS back to the threshold as turns batch"
# Asserts TOOL_CALLS_BATCHED.bar_rearmed.
setup
serial_turn; serial_turn; serial_turn
serial_turn; check "block raises the bar to 6" blocked $?
slow_turn; slow_turn; slow_turn                # three real-work turns: bar decays 6 -> 5 -> 4 -> 3
serial_turn; serial_turn; serial_turn          # window "000111"
serial_turn; check "blocked at 3 again - the bar decayed home" blocked $?
teardown
}


# GUARD_EDIT_OK: feature 375 amendment 7 (FR-031) - THE CASES RUN IN PARALLEL PARTS, EACH ITS OWN PROCESS. After a script
# change hooks-test waited on this suite (F375/research.md R3). Each part re-runs the setup above in
# its own process - its own fixture, temporary files and guard log - and then only its cases (CASES), dealt longest first by
# the measured seconds beside each case (10 s for a new one). Every check still runs and is counted; a part that ends before
# a case reports fails the suite and names it. SUITE_PARTS=1 runs the cases one after another in this process, as before.
ALL_CASES=(case_01 case_02 case_03 case_04 case_05 case_06 case_07 case_08 case_09 case_10 case_11 case_12 case_13 case_14 case_15)
declare -A WEIGHT=([case_01]=4 [case_02]=3 [case_03]=2 [case_04]=1 [case_05]=1 [case_06]=4 [case_07]=1 [case_08]=2 [case_09]=4 [case_10]=20 [case_11]=4 [case_12]=2 [case_13]=5 [case_14]=5 [case_15]=11)
if [ -n "${CASES:-}" ]; then
  for c in $CASES; do "$c"; echo "@@reported $c"; done
  echo "@@counts $PASS $FAIL"; exit 0
fi
SUITE_PARTS=${SUITE_PARTS:-4}
if [ "$SUITE_PARTS" -le 1 ]; then
  for c in "${ALL_CASES[@]}"; do "$c"; done
else
  W=$(mktemp -d); declare -a LOAD PART
  for ((k = 0; k < SUITE_PARTS; k++)); do LOAD[k]=0; PART[k]=""; done
  while read -r w c; do
    best=0; for ((k = 1; k < SUITE_PARTS; k++)); do [ "${LOAD[k]}" -lt "${LOAD[best]}" ] && best=$k; done
    LOAD[best]=$((LOAD[best] + w)); PART[best]="${PART[best]} $c"
  done < <(for c in "${ALL_CASES[@]}"; do echo "${WEIGHT[$c]:-10} $c"; done | sort -rn)
  for ((k = 0; k < SUITE_PARTS; k++)); do
    [ -n "${PART[k]}" ] && { CASES="${PART[k]}" bash "${BASH_SOURCE[0]}" > "$W/$k.log" 2>&1 & }
  done
  wait
  for ((k = 0; k < SUITE_PARTS; k++)); do
    [ -n "${PART[k]}" ] || continue
    grep -v '^@@' "$W/$k.log"
    counts=$(grep "^@@counts " "$W/$k.log" | tail -1)
    if [ -n "$counts" ]; then set -- $counts; PASS=$((PASS + $2)); FAIL=$((FAIL + $3))
    else
      for c in ${PART[k]}; do grep -qx "@@reported $c" "$W/$k.log" || { echo "FAIL  $c never reported - its part ended before it finished"; FAIL=$((FAIL + 1)); }; done
    fi
  done
  rm -rf "$W"
fi

echo
if [ "$FAIL" -eq 0 ]; then echo "test-batching-hooks: all $PASS checks passed"; exit 0; fi
echo "test-batching-hooks: $FAIL FAILED, $PASS passed"; exit 1
