#!/usr/bin/env bash
# GUARD_EDIT_OK: the test companion of the new measure-hooks.sh guard (feature 146, at the GM's request).
#
# Tests for measure-hooks.sh. Feeds PreToolUse events and asserts when an expensive measurement is
# blocked. Run: tests/hooks/test-measure-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T008: the guard is Rust - the link `measure-hooks.sh` beside this suite runs `l7r-guard --only measure-hooks`
HOOK="$HERE/measure-hooks.sh"
PASS=0; FAIL=0
# GUARD_EDIT_OK: feature 162 - EVERY vector in this file writes its guard-log entries to a
# throwaway directory. Without this the suite pollutes the real census (`make audit`), which
# exists to answer whether a guard is worth what it costs: 160 entries appeared there within
# minutes of the census landing, nearly all of them fixtures.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR"' EXIT

# GUARD_EDIT_OK: feature 328 (2026-10-08) - every event names a throwaway tree as its cwd: the cadence rule reads that
# tree's run records (its .git/l7r-records/run-log, 462 T595), and the repository's own log (whatever gate ran last) must not decide a vector here.
setup() { STATE_DIR=$(mktemp -d); export MEASURE_STATE_DIR="$STATE_DIR"; EV_CWD=$(mktemp -d); mkdir -p "$EV_CWD/.git"; export EV_CWD; }
teardown() { rm -rf "$STATE_DIR" "$EV_CWD"; }

# GUARD_EDIT_OK: feature 164 - a REAL json encode. The old printf left a multi-line command as raw
# newlines inside a JSON string, which is invalid JSON, so a hook doing a proper parse saw an empty
# command and every heredoc vector here passed for the wrong reason.
bash_ev() { CMD="$1" jq -nc '{"session_id":"m1","cwd":(env.EV_CWD // "/nonexistent"),"tool_name":"Bash","tool_input":{"command":env.CMD}}'; }
# a run-log record in the event tree's store: gate_rec <minutes ago> <result> [target] [the tree it ran in, the event tree by default]
gate_rec() { mkdir -p "$EV_CWD/.git/l7r-records/run-log/2026-10"; local at=$(( $(date +%s) - 60 * $1 - 300 )); jq -nc --arg u "$(date -u -d "@$at" +%Y-%m-%dT%H:%M:%SZ)" --arg t "${3:-done}" --arg r "$2" --arg w "$(realpath "${4:-$EV_CWD}")" '{"utc": $u, "target": $t, "seconds": 300, "result": $r, "tree": $w}' > "$EV_CWD/.git/l7r-records/run-log/2026-10/$(date -u -d "@$at" +%Y%m%dT%H%M%S)-1.json"; }
edit_ev() { printf '{"session_id":"m1","tool_name":"Edit","tool_input":{"file_path":"%s"}}' "$1"; }
run() { "$HOOK" pretool <<<"$1" 2>"$HOOK_ERR"; }

check() { # label expected(ok|blocked) rc
  if { [ "$2" = ok ] && [ "$3" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$3" -ne 0 ]; }; then
    echo "  ok    $1"; PASS=$((PASS+1))
  else
    echo "  FAIL  $1 (expected $2, rc=$3)"; [ -s "$HOOK_ERR" ] && sed 's/^/        /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

# GUARD_EDIT_OK: feature 162 - the budget is 1 now (GM 2026-08-30: *"should we make it so we start
# blocking at 2 in a row instead of 3 in a row?"*), so the vectors move from "the third" to "the
# second". Nothing else about the state machine changed and every other vector below is untouched.
echo "1. THE MOTIVATING CASE: measure, write one test, measure"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
setup
run "$(bash_ev 'make done FULL=1')"; check "the first measurement is allowed" ok $?
run "$(edit_ev '/diagram/rust/phases/src/ways/tests.rs')"
run "$(bash_ev 'make done FULL=1')"; check "the SECOND is BLOCKED" blocked $?
grep -q "Measure ONCE" "$HOOK_ERR" && { echo "  ok    the message says what to do instead"; PASS=$((PASS+1)); } || { echo "  FAIL  message unhelpful"; FAIL=$((FAIL+1)); }
grep -q "make quick" "$HOOK_ERR" && { echo "  ok    the message names the cheap loop"; PASS=$((PASS+1)); } || { echo "  FAIL  message does not name make quick"; FAIL=$((FAIL+1)); }
# ...AND THE COMMAND THAT ANSWERS THE BLOCKED QUESTION. A session reaching for `make done FULL=1` a third time
# is almost always asking "which lines does this test reach?", and `make quick` does not answer that - so a
# message that names only the cheap loop sends it back to the expensive call (GM 2026-08-29: *"Does the make
# cov-file get suggested automatically when you are warned about running make test-full too often"* - it did
# not). A guard that blocks a legitimate question without giving the route is one that gets worked around. `make cov-file` left
# with pytest (449 T213); the lines no test reaches are `make static`'s, its cover step listing them file by file (449 T218).
grep -q "make static" "$HOOK_ERR" && { echo "  ok    the message names the command that lists the lines no test reaches"; PASS=$((PASS+1)); } || { echo "  FAIL  message does not name make static"; FAIL=$((FAIL+1)); }
grep -q "make cov-file" "$HOOK_ERR" && { echo "  FAIL  the message names make cov-file, deleted with pytest"; FAIL=$((FAIL+1)); } || { echo "  ok    ...and no deleted target"; PASS=$((PASS+1)); }
run "$(bash_ev 'make done FULL=1')"; check "re-issuing goes through (blocks once, no deadlock)" ok $?
teardown

echo "2. an ENGINE edit resets it - the numbers really are stale now"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_reset.
setup
run "$(bash_ev 'make done FULL=1')"; run "$(bash_ev 'make done FULL=1')"
run "$(edit_ev '/diagram/rust/phases/src/ways.rs')"
run "$(bash_ev 'make done FULL=1')"; check "allowed after an engine edit" ok $?
teardown

echo "3. a COMMIT resets it - a landed batch is the unit this rule is about"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_reset.
setup
run "$(bash_ev 'make done FULL=1')"; run "$(bash_ev 'make done FULL=1')"
run "$(bash_ev 'git commit -q -m \"a batch of tests\"')"
run "$(bash_ev 'make done FULL=1')"; check "allowed after a commit" ok $?
teardown

echo "4. the CHEAP loop is never blocked, however often it runs"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
setup
for _ in 1 2 3 4 5 6; do run "$(bash_ev 'make quick ALL=1')"; done
check "six make quick runs, still fine" ok $?
for _ in 1 2 3 4 5 6; do run "$(bash_ev 'make test-file FILE=tests/settlement/test_geom.py')"; done
check "six make test-file runs, still fine" ok $?
run "$(bash_ev 'make done')"; check "the ordinary gate is not a measurement" ok $?
teardown

echo "5. the ESCAPE works, and is checked BEFORE the count"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape.
setup
run "$(bash_ev 'make done FULL=1')"; run "$(bash_ev 'make done FULL=1')"
run "$(bash_ev 'make done FULL=1  # MEASURE_OK: re-run after fixing the red this very measurement found')"; check "MEASURE_OK passes at the budget" ok $?
run "$(bash_ev 'make done FULL=1')"; check "...and it reset the count, so the next one is fine too" ok $?
teardown

# GUARD_EDIT_OK: feature 162 - both sequences lose one run, for the same reason as section 1: at a
# budget of 1 the SECOND is the blocked one, and a third would be allowed again (the block clears the
# counter so it can never deadlock).
echo "6. FULL=1 counts too - it is the same expensive run"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
setup
run "$(bash_ev 'make done FULL=1')"
run "$(bash_ev 'make done FULL=1')"; check "the second done FULL=1 is BLOCKED" blocked $?
teardown

# GUARD_EDIT_OK: feature 164 - THE MENTION FALSE POSITIVE IS FIXED, so this section inverts. It used
# to assert the limitation ("a third mention blocks - the known false positive"); the shapes are
# matched against the sanitized command now, so prose about a measurement is not a measurement. The
# cost of the old reading was measured on feature 164's own work: writing its spec spent a budget
# slot, which would have refused the next genuine run.
echo "7. a MENTION is not a run (feature 164)"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
setup
run "$(bash_ev 'grep -rn \"make done FULL=1\" docs/')"
run "$(bash_ev 'grep -rn \"make done FULL=1\" docs/')"
run "$(bash_ev 'grep -rn \"make done FULL=1\" docs/')"; check "three quoted mentions, none of them counted" ok $?
run "$(bash_ev 'python3 - <<PY
print(\"the gate is make done FULL=1 and it is expensive\")
PY')"; check "a heredoc naming the full gate is prose, not a run" ok $?
run "$(bash_ev 'make done FULL=1')"; check "...and a REAL measurement still counts as the first" ok $?
run "$(bash_ev 'make done FULL=1')"; check "...with the second still blocked" blocked $?
teardown

# GUARD_EDIT_OK: feature 162 - two NEW behaviors, both non-blocking: the reminder that arrives on the
# first run (so a session is told before it is ever refused) and the firing log that makes "is this
# guard worth what it costs" a total. Neither refuses anything that was not refused before.
echo "9. the REMINDER arrives on the FIRST successful measurement, not at the first failure"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.first_run_reminded.
setup
FIRST=$("$HOOK" pretool <<<"$(bash_ev 'make done FULL=1')" 2>/dev/null)
seen FIRST -q '"additionalContext"' && { echo "  ok    the first run carries a reminder"; PASS=$((PASS+1)); } || { echo "  FAIL  no reminder on the first run"; FAIL=$((FAIL+1)); }
printf '%s' "$FIRST" | jq empty 2>/dev/null && { echo "  ok    ...as valid JSON on stdout"; PASS=$((PASS+1)); } || { echo "  FAIL  the reminder is not valid JSON"; FAIL=$((FAIL+1)); }
seen FIRST -q 'make static' && { echo "  ok    ...naming the command that answers the usual question"; PASS=$((PASS+1)); } || { echo "  FAIL  the reminder does not name make static"; FAIL=$((FAIL+1)); }
seen FIRST -q 'make cov-file' && { echo "  FAIL  the reminder names make cov-file, deleted with pytest"; FAIL=$((FAIL+1)); } || { echo "  ok    ...and no deleted target"; PASS=$((PASS+1)); }
SECOND=$("$HOOK" pretool <<<"$(bash_ev 'make done FULL=1')" 2>/dev/null || true)
seen SECOND -q '"additionalContext"' && { echo "  FAIL  the reminder repeated on the blocked run"; FAIL=$((FAIL+1)); } || { echo "  ok    it is not repeated - a reminder that repeats is skimmed"; PASS=$((PASS+1)); }
CHEAP=$("$HOOK" pretool <<<"$(bash_ev 'make quick')" 2>/dev/null)
[ -z "$CHEAP" ] && { echo "  ok    the cheap loop gets no reminder at all"; PASS=$((PASS+1)); } || { echo "  FAIL  make quick was given a reminder"; FAIL=$((FAIL+1)); }
teardown

echo "10. every firing is RECORDED (feature 162)"
setup
GL=$(mktemp -d); export GUARD_LOG_DIR="$GL"
run "$(bash_ev 'make done FULL=1')"                  # reminded
run "$(bash_ev 'make done FULL=1')"                  # blocked
run "$(bash_ev 'make done FULL=1  # MEASURE_OK: the record')"   # escaped
for want in reminded blocked escaped; do
  grep -lq "\"event\": \"$want\"" "$GL"/*.json 2>/dev/null && { echo "  ok    a $want entry was written"; PASS=$((PASS+1)); } || { echo "  FAIL  no $want entry in the guard log"; FAIL=$((FAIL+1)); }
done
grep -hq '"detail": "make done FULL=1"' "$GL"/*.json 2>/dev/null && { echo "  ok    the entry records the command, parsed rather than greedily matched"; PASS=$((PASS+1)); } || { echo "  FAIL  the recorded detail is not the command"; FAIL=$((FAIL+1)); }
rm -rf "$GL"; export GUARD_LOG_DIR="$GUARD_LOG_ROOT"   # GUARD_EDIT_OK: feature 162 - restore the FILE-level isolation, never unset it
teardown

echo "11. a log that cannot be written never takes the guard down with it"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.streak_refused_once.
setup
export GUARD_LOG_DIR=/proc/nonexistent/guard-log
run "$(bash_ev 'make done FULL=1')"; check "the first run still succeeds with an unwritable log" ok $?
run "$(bash_ev 'make done FULL=1')"; check "...and the second is still blocked" blocked $?
export GUARD_LOG_DIR="$GUARD_LOG_ROOT"   # GUARD_EDIT_OK: feature 162 - restore the FILE-level isolation, never unset it
teardown

echo "12. THE CADENCE RULE (feature 328, GM 2026-10-08): a full gate soon after a GREEN one is refused once"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
# Asserts EXPENSIVE_RUN_NOT_REPEATED.red_rerun_free.
# Asserts EXPENSIVE_RUN_NOT_REPEATED.reasoned_escape.
# Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
setup
gate_rec 70 green
run "$(bash_ev 'make done')"; check "a gate 70 min after a green one is BLOCKED" blocked $?
grep -q "make quick" "$HOOK_ERR" && grep -q "ONE \`make done\` for the whole batch" "$HOOK_ERR" && { echo "  ok    the message names the quick loop and the batch"; PASS=$((PASS+1)); } || { echo "  FAIL  the cadence message does not say what to do"; FAIL=$((FAIL+1)); }
run "$(bash_ev 'make done')"; check "re-issuing goes through (once per green run, no deadlock)" ok $?
teardown
setup
gate_rec 70 green
run "$(edit_ev '/diagram/rust/phases/src/ways/smooth.rs')"
run "$(bash_ev 'git commit -q -m \"wave 47\"')"
run "$(bash_ev 'make done')"; check "an engine edit and a commit do NOT reset it (the per-wave habit)" blocked $?
teardown
setup
gate_rec 70 green
run "$(bash_ev 'make done FULL=1')"; check "a FULL gate soon after a green one is refused too" blocked $?
teardown
setup
gate_rec 20 "failed: done"
run "$(bash_ev 'make done')"; check "a gate after a RED one goes through (fixing what it found)" ok $?
teardown
setup
gate_rec 240 green
run "$(bash_ev 'make done')"; check "a gate past the window goes through" ok $?
teardown
setup
gate_rec 30 green
mkdir -p "$EV_CWD/.git"; touch "$EV_CWD/.git/gate-preflight-red"
run "$(bash_ev 'make done')"; check "a gate after a RED PREFLIGHT goes through (feature 385 T103: it writes no run-log record)" ok $?
touch -d '2 hours ago' "$EV_CWD/.git/gate-preflight-red"
run "$(bash_ev 'make done')"; check "a red preflight older than the last green gate changes nothing" blocked $?
teardown
setup
gate_rec 10 green
run "$(bash_ev 'MEASURE_OK="the batch close" make done')"; check "MEASURE_OK escapes it" ok $?
run "$(bash_ev 'make -n done')"; check "a dry run is not a measurement" ok $?
run "$(bash_ev 'make quick')"; check "the quick loop is never refused" ok $?
run "$(bash_ev 'make test-file FILE=tests/x.py')"; check "...nor a test file" ok $?
teardown

echo "12b. the green gate that holds is the gated tree's own, and a reused verdict is no gate (500 T68)"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.green_gate_cadence.
# Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
setup
gate_rec 70 green done /
run "$(bash_ev 'make done')"; check "another tree's green gate holds nothing here" ok $?
teardown
setup
gate_rec 70 green
gate_rec 5 already-verified
run "$(bash_ev 'make -n done && make done')"; check "a reused verdict does not lift the hold, nor does a dry run beside the gate" blocked $?
teardown
setup
run "$(bash_ev 'make -n done FULL=1')"
run "$(bash_ev 'make FULL=1 done')"; check "a dry run is not counted in the streak" ok $?
run "$(bash_ev 'make FULL=1 done')"; check "...and FULL=1 before the goal is" blocked $?
teardown

echo "13. make perf and make test-full have no rule, so they are neither reminded nor counted (feature 449 T225)"
# Asserts EXPENSIVE_RUN_NOT_REPEATED.full_gate_calls.
setup
out=$("$HOOK" pretool <<<"$(bash_ev 'make perf LABEL=328-w51-check')" 2>"$HOOK_ERR"); rc=$?
check "an ad-hoc make perf goes through" ok $rc
[ -z "$out" ] && { echo "  ok    ...and says nothing: a reminder naming a dead command is a defect"; PASS=$((PASS+1)); } || { echo "  FAIL  make perf was reminded: $out"; FAIL=$((FAIL+1)); }
run "$(bash_ev 'make test-full')"; run "$(bash_ev 'make test-full')"; check "a second make test-full is no measurement" ok $?
teardown

echo "8. status reports the count"
setup
run "$(bash_ev 'make done FULL=1')"
o=$("$HOOK" status <<<"$(bash_ev 'x')") && seen o -q "measurements_since_reset=1" && { echo "  ok    status"; PASS=$((PASS+1)); } || { echo "  FAIL  status"; FAIL=$((FAIL+1)); }
teardown

echo
# GUARD_EDIT_OK: feature 162 - THE SUITE MUST NOT WRITE TO THE REAL CENSUS. A section that borrows
# GUARD_LOG_DIR has to hand it back; one that `unset` it silently dropped the file-level isolation and
# every later vector wrote fixture events into `make audit`'s totals. Proved rather than remembered.
if [ "${GUARD_LOG_DIR:-}" = "$GUARD_LOG_ROOT" ]; then echo "  ok    the guard log stayed isolated from the real census"; PASS=$((PASS+1));
else echo "  FAIL  GUARD_LOG_DIR was left as '${GUARD_LOG_DIR:-<unset>}' - fixture events would land in make audit"; FAIL=$((FAIL+1)); fi

echo "measure-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
