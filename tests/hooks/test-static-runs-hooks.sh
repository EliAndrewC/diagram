#!/usr/bin/env bash
# Tests for static-runs-hooks (feature 451 T14, FR-007, plan D11): a task's third `make static` since its last landing that went out,
# or since its first start, is refused naming the crate-scoped checks; STATIC_OK="<reason>" escapes, recorded. `make closing-checks`
# is one run of it; a decide before the closing checks is told the closing step's order, and a foreground closing check is refused,
# FOREGROUND_OK="<reason>" escaping it, recorded (feature 451 T55); a closing run with no `T=` of its own is refused (451 T451).
# Run: tests/hooks/test-static-runs-hooks.sh   (exit 0 = all green)
#
# Every case drives the REAL guard (through the shim, `karo-guard --only static-runs-hooks PreToolUse`) with a REAL payload against a
# fixture clone: its `.git/task-starts.jsonl` and its feature's event log, the lines the event log writer and `make land` write.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/static-runs-hooks.sh"
PASS=0; FAIL=0
T=$(mktemp -d); export GUARD_LOG_DIR="$T/guard-log"
unset KARO_EVENTS_DIR KARO_FEATURE_DIRECTORY SPECIFY_FEATURE
trap 'rm -rf "$T"' EXIT

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

C="$T/clone"; F=451-x; LOG="$C/.git/karo-events/$F.jsonl"
mkdir -p "$C/.git/karo-events" "$C/specs/open/features/$F" "$C/.tooling"
printf '{"feature_directory": "specs/open/features/%s"}\n' "$F" > "$C/.tooling/feature.json"

starts() { : > "$C/.git/task-starts.jsonl"; for s in "$@"; do printf '{"feature": "%s", "task": "%s", "utc": "%s"}\n' "$F" "${s%@*}" "${s#*@}" >> "$C/.git/task-starts.jsonl"; done; }
fresh() { : > "$LOG"; }
ran() {  # ran <id> <time> [task]: a make static call that ran
  printf '{"t":"%s","ev":"PreToolUse","tool":"Bash","id":"%s","make":"static","task":"%s"}\n' "$2" "$1" "${3:-T06}" >> "$LOG"
  printf '{"t":"%s","ev":"PostToolUse","tool":"Bash","id":"%s","make":"static","task":"%s"}\n' "$2" "$1" "${3:-T06}" >> "$LOG"
}
landing() {  # landing <time> <landed> <code> <tasks json>: make land's end line
  printf '{"ev":"Phase","src":"land","step":"end","t":"%s","code":%s,"make":"land","tasks":%s,"landed":%s}\n' "$1" "$3" "$4" "$2" >> "$LOG"
}
run() {  # run <command>: OUT and RC, the call backgrounded as a closing check must be (T55)
  OUT=$(jq -nc '{"hook_event_name":"PreToolUse","session_id":"t","tool_name":"Bash","tool_use_id":"toolu_now","cwd":$ARGS.positional[1],"tool_input":{"command":$ARGS.positional[0],"run_in_background":true}}' --args -- "$1" "$C" \
        | "$HOOK" pretool 2>&1); RC=$?
}
runfg() {  # runfg <command>: the same call in the foreground
  OUT=$(jq -nc '{"hook_event_name":"PreToolUse","session_id":"t","tool_name":"Bash","tool_use_id":"toolu_now","cwd":$ARGS.positional[1],"tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" "$C" \
        | "$HOOK" pretool 2>&1); RC=$?
}

echo "1. the third run since the task's first start is refused, naming the crate-scoped checks"
# Asserts STATIC_RUNS_PER_TASK.third_run_refused.
starts T06@2026-11-20T10:00:00Z; fresh
ran a 2026-11-20T10:01:00.000Z
run "make static"
[ "$RC" -eq 0 ] && ok "one run before: the second passes" || no "the second run refused" "(rc=$RC: $OUT)"
ran b 2026-11-20T10:02:00.000Z
run "make static"
[ "$RC" -eq 2 ] && seen OUT -q 'T06 of 451-x has run `make static` 2 times' && ok "two runs before: the third is refused" || no "the third passed" "(rc=$RC: $OUT)"
seen OUT -q 'make quick' && seen OUT -q 'STATIC_OK="<reason: 2+ words, 8+ characters>"' && ok "...naming the edit loop (no crate in this delta) and the escape" || no "the refusal names no check" "($OUT)"
[ -n "$(ls "$GUARD_LOG_DIR" 2>/dev/null)" ] && ok "...and the firing is logged" || no "no guard-log record"
run "make rust-test CRATE=rust/guard && make static"
[ "$RC" -eq 2 ] && ok "a make static after another target is read" || no "the second target passed" "(rc=$RC)"

echo "2. a landing that went out starts the count again, whatever its exit code; a refused one does not"
# Asserts STATIC_RUNS_PER_TASK.count_from_landing.
fresh; ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
landing 2026-11-20T10:03:00.000Z true 3 '["T06"]'
run "make static"
[ "$RC" -eq 0 ] && ok "after an exit-3 landing whose push went out (landed true): passes" || no "an exit-3 landing did not count" "(rc=$RC: $OUT)"
fresh; ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
landing 2026-11-20T10:03:00.000Z true 0 '["T18","T06","T30"]'
run "make static"
[ "$RC" -eq 0 ] && ok "after a batch landing naming the task second: passes" || no "a batch landing did not count" "(rc=$RC)"
fresh; ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
landing 2026-11-20T10:03:00.000Z false 0 '["T06"]'
run "make static"
[ "$RC" -eq 2 ] && ok "after a refused landing (landed false, exit 0): refused" || no "a refused landing reset the count" "(rc=$RC)"
landing 2026-11-20T10:04:00.000Z false 1 '["T06"]'
run "make static"
[ "$RC" -eq 2 ] && ok "after a refused landing (landed false, exit 1): refused" || no "a failed landing reset the count" "(rc=$RC)"

echo "3. a later task-start resets nothing; a run before the first start is not counted"
# Asserts STATIC_RUNS_PER_TASK.count_from_landing.
starts T06@2026-11-20T10:00:00Z T06@2026-11-20T10:03:00Z; fresh
ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
run "make static"
[ "$RC" -eq 2 ] && ok "two runs, a second task-start, a third: refused" || no "a second task-start reset the count" "(rc=$RC)"
starts T06@2026-11-20T10:00:00Z; fresh
ran old 2026-11-20T09:59:00.000Z; ran a 2026-11-20T10:01:00.000Z
run "make static"
[ "$RC" -eq 0 ] && ok "a run before the first start is not counted" || no "a run before the start counted" "(rc=$RC)"

echo "4. only the task's runs that ran count"
# Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
fresh; ran a 2026-11-20T10:01:00.000Z; ran x 2026-11-20T10:01:30.000Z T07
printf '{"t":"2026-11-20T10:02:00.000Z","ev":"PreToolUse","tool":"Bash","id":"refused","make":"static","task":"T06"}\n' >> "$LOG"
run "make static"
[ "$RC" -eq 0 ] && ok "another task's run and a call refused by another guard are not counted" || no "they counted" "(rc=$RC)"

echo "5. the escape"
# Asserts STATIC_RUNS_PER_TASK.third_run_refused.
fresh; ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
before=$(ls "$GUARD_LOG_DIR" | wc -l)
run 'STATIC_OK="the landing gate needs it" make static'
[ "$RC" -eq 0 ] && ok "STATIC_OK with a reason passes" || no "the escape was refused" "(rc=$RC: $OUT)"
[ "$(ls "$GUARD_LOG_DIR" | wc -l)" -gt "$before" ] && grep -lq 'the landing gate needs it' "$GUARD_LOG_DIR"/* && ok "...and is recorded" || no "the escape left no record"
run "make static STATIC_OK"
[ "$RC" -eq 2 ] && seen OUT -q 'STATIC_OK with no reason' && ok "a bare STATIC_OK is refused" || no "a bare escape passed" "(rc=$RC)"

echo "6. a mention is not a run; a call with no task passes"
# Asserts STATIC_RUNS_PER_TASK.whole_task_counted.
for cmd in "grep static Makefile" "echo 'make static'" "make quick"; do
  run "$cmd"; [ "$RC" -eq 0 ] || no "'$cmd' refused" "(rc=$RC)"
done
ok "a mention or another target passes"
starts; fresh; ran a 2026-11-20T10:01:00.000Z; ran b 2026-11-20T10:02:00.000Z
rm -f "$C/.git/task-starts.jsonl"
run "make static"
[ "$RC" -eq 0 ] && ok "a call whose line carries no task passes" || no "a call with no task refused" "(rc=$RC)"

echo "7. make closing-checks is one run of make static (feature 451 T55)"
# Asserts STATIC_RUNS_PER_TASK.reached_runs_counted.
starts T06@2026-11-20T10:00:00Z; fresh
ran a 2026-11-20T10:01:00.000Z
printf '{"t":"2026-11-20T10:02:00.000Z","ev":"PreToolUse","tool":"Bash","id":"c","make":"closing-checks","task":"T06","own_t":true}\n{"t":"2026-11-20T10:02:00.000Z","ev":"PostToolUse","tool":"Bash","id":"c","make":"closing-checks","task":"T06","bg":"b1"}\n' >> "$LOG"
# a start with its own T= (`own_t`) that died before make static (451 T286: at the disk floor) wrote no launch line: no run
run "make static"
[ "$RC" -eq 0 ] && ok "a closing-checks start that never reached make static: no run" || no "a dead closing-checks start was counted" "(rc=$RC)"
# the line closing-checks.sh writes as it launches make static, as `karo-gate measure event-log phase` writes it
printf '{"ev":"Phase","src":"closing-checks","step":"static-started","t0":"2026-11-20T10:02:01.000Z","t1":"2026-11-20T10:02:01.000Z","t":"2026-11-20T10:02:01.000Z","code":0,"make":"closing-checks","clone":"/c","task":"T06"}\n' >> "$LOG"
run "make static"
[ "$RC" -eq 2 ] && ok "a static run and a closing-checks run, then a third: refused" || no "a closing-checks run was not counted" "(rc=$RC)"
run "make closing-checks T=T06"
[ "$RC" -eq 2 ] && seen OUT -q 'make closing-checks' && ok "a third run as closing-checks: refused, naming it" || no "a closing-checks call past the knob passed" "(rc=$RC)"

echo "8. the closing step's order at make decide: a notice, never a refusal"
# Asserts STATIC_RUNS_PER_TASK.closing_order_told.
fresh
printf '{"t":"2026-11-20T10:01:00.000Z","ev":"PostToolUse","tool":"Edit","id":"e","sid":"t","path":"%s/rust/guard/src/x.rs"}\n' "$C" >> "$LOG"
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && seen OUT -q 'additionalContext' && seen OUT -q 'make closing-checks' && ok "a decide after a code edit, no closing-checks since: told the order" || no "no order notice" "(rc=$RC: $OUT)"
printf '{"t":"2026-11-20T10:02:00.000Z","ev":"PreToolUse","tool":"Bash","id":"c2","sid":"t","make":"closing-checks"}\n{"t":"2026-11-20T10:02:00.000Z","ev":"PostToolUse","tool":"Bash","id":"c2","sid":"t","make":"closing-checks","bg":"b2"}\n' >> "$LOG"
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "...silent once closing-checks has started since" || no "a notice after closing-checks started" "(rc=$RC: $OUT)"
fresh  # feature 451 T308: a builder (a caller with an agent_id) is told the first tier's run, and its start silences the notice
runby() {  # runby <command>: the same backgrounded call made by the builder a1
  OUT=$(jq -nc '{"hook_event_name":"PreToolUse","session_id":"t","agent_id":"a1","transcript_path":($ARGS.positional[1] + "/s.jsonl"),"tool_name":"Bash","tool_use_id":"toolu_now","cwd":$ARGS.positional[1],"tool_input":{"command":$ARGS.positional[0],"run_in_background":true}}' --args -- "$1" "$C" \
        | "$HOOK" pretool 2>&1); RC=$?
}
printf '{"t":"2026-11-20T10:01:00.000Z","ev":"PostToolUse","tool":"Edit","id":"e","sid":"t","by":"a1","path":"%s/rust/guard/src/x.rs"}\n' "$C" >> "$LOG"
runby "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && seen OUT -q 'additionalContext' && seen OUT -q 'make builder-checks CRATE=' && ok "a builder's decide after its code edit: told the first tier's run" || no "no first-tier order notice" "(rc=$RC: $OUT)"
printf '{"t":"2026-11-20T10:02:00.000Z","ev":"PreToolUse","tool":"Bash","id":"c3","sid":"t","by":"a1","make":"builder-checks"}\n{"t":"2026-11-20T10:02:00.000Z","ev":"PostToolUse","tool":"Bash","id":"c3","sid":"t","by":"a1","make":"builder-checks","bg":"b3"}\n' >> "$LOG"
runby "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "...silent once its builder-checks has started since" || no "a notice after builder-checks started" "(rc=$RC: $OUT)"
fresh  # feature 451 T308: the main session with work carried for a batch landing is told the landing, and nothing while one runs
printf '{"t":"2026-11-27T01:00:00.000Z","ev":"PreToolUse","tool":"Bash","id":"k1","sid":"t","make":"carry"}\n{"t":"2026-11-27T01:00:05.000Z","ev":"PostToolUse","tool":"Bash","id":"k1","sid":"t","make":"carry"}\n' >> "$LOG"
printf '{"t":"2026-11-27T01:10:00.000Z","ev":"PostToolUse","tool":"Edit","id":"e","sid":"t","path":"%s/rust/guard/src/x.rs"}\n' "$C" >> "$LOG"
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && seen OUT -q 'additionalContext' && seen OUT -q 'the batch gate is its check' && seen OUT -q 'make lane-start' && ! seen OUT -q 'make land F=' && ! seen OUT -q 'closing-checks' && ok "the main session's decide with a batch staged: told the landing, not the closing checks" || no "no batch-landing order notice" "(rc=$RC: $OUT)"
printf '{"t":"2026-11-27T01:11:00.000Z","ev":"PreToolUse","tool":"Bash","id":"k2","sid":"t","make":"land"}\n{"t":"2026-11-27T01:11:01.000Z","ev":"PostToolUse","tool":"Bash","id":"k2","sid":"t","make":"land","bg":"b4"}\n' >> "$LOG"
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "...silent while a landing started since runs" || no "a notice while the landing runs" "(rc=$RC: $OUT)"
fresh  # feature 451 T64: a code edit its task's landing went out after is landed, never told again
printf '{"t":"2026-11-20T15:48:51.173Z","ev":"PostToolUse","tool":"Edit","id":"e","sid":"t","path":"%s/Makefile","task":"T12"}\n' "$C" >> "$LOG"
landing 2026-11-20T15:55:22.200Z false 0 '["T12"]'
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && seen OUT -q 'additionalContext' && ok "a code edit whose landing was refused: still told" || no "a refused landing landed the edit" "(rc=$RC: $OUT)"
landing 2026-11-20T15:55:23.200Z true 0 '["T12","T17"]'
run "make decide F=451 T=T06"
[ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "...silent once its task's landing went out after it" || no "a notice for an edit already landed" "(rc=$RC: $OUT)"

echo "9. a foreground closing check is refused, naming the background; FOREGROUND_OK escapes it (feature 451 T55)"
# Asserts STATIC_RUNS_PER_TASK.foreground_closing_refused.
starts T06@2026-11-20T10:00:00Z; fresh
for cmd in "make static" "make hooks-test" "make closing-checks T=T06"; do
  before=$(grep -l 'closing-check-foreground' "$GUARD_LOG_DIR"/* 2>/dev/null | wc -l)
  runfg "$cmd"
  [ "$RC" -eq 2 ] && seen OUT -q 'run_in_background: true' && seen OUT -q 'FOREGROUND_OK="<reason: 2+ words, 8+ characters>"' \
    && ok "a foreground '$cmd': refused, naming run_in_background and the escape" || no "a foreground '$cmd' passed" "(rc=$RC: $OUT)"
  [ "$(grep -l 'closing-check-foreground' "$GUARD_LOG_DIR"/* 2>/dev/null | wc -l)" -gt "$before" ] && grep -l 'closing-check-foreground' "$GUARD_LOG_DIR"/* | xargs grep -lq '"blocked"' \
    && ok "...and recorded blocked" || no "the refusal left no blocked record"
  run "$cmd"
  [ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "...backgrounded, it passes silently" || no "a backgrounded '$cmd' was stopped" "(rc=$RC: $OUT)"
done
runfg 'FOREGROUND_OK="the next edit needs it" make static'
[ "$RC" -eq 0 ] && grep -lq 'the next edit needs it' "$GUARD_LOG_DIR"/* && ok "FOREGROUND_OK with a reason passes, recorded" || no "the escape was refused or unrecorded" "(rc=$RC: $OUT)"
runfg "make hooks-test FOREGROUND_OK"
[ "$RC" -eq 2 ] && seen OUT -q 'FOREGROUND_OK with no reason' && ok "a bare FOREGROUND_OK is refused" || no "a bare escape passed" "(rc=$RC)"
for cmd in "make closing-checks && make decide F=451 T=T06" "make decide F=451 T=T06 && make static"; do
  runfg "$cmd"
  [ "$RC" -eq 2 ] && seen OUT -q 'run_in_background: true' && ok "a foreground '$cmd': refused, the decide in the chain no cover" \
    || no "a foreground closing check chained with a decide passed" "(rc=$RC: $OUT)"
done
runfg 'STATIC_OK="the closing run of the task" make closing-checks'
[ "$RC" -eq 2 ] && seen OUT -q 'run_in_background: true' && ok "STATIC_OK does not stand the foreground rule aside" || no "STATIC_OK escaped the foreground rule" "(rc=$RC)"
for cmd in "echo 'make static'" "make quick"; do
  runfg "$cmd"; [ "$RC" -eq 0 ] || no "a foreground '$cmd' refused" "(rc=$RC)"
done
ok "a mention or another target passes in the foreground"

echo "10. a bare make closing-checks is refused, naming the caller's own closing run (feature 451 T451)"
# Asserts STATIC_RUNS_PER_TASK.bare_closing_refused.
starts T06@2026-11-20T10:00:00Z; fresh
run "make closing-checks"
[ "$RC" -eq 2 ] && seen OUT -q 'no `T=` of its own' && seen OUT -q 'make closing-checks T=T06 F=451' && ok "a bare closing run: refused, naming its T= form" || no "a bare closing run passed" "(rc=$RC: $OUT)"
grep -l 'closing-checks-bare' "$GUARD_LOG_DIR"/* 2>/dev/null | xargs -r grep -lq '"blocked"' && ok "...and recorded blocked" || no "the bare refusal left no blocked record"
run 'CLOSING_BARE_OK="its task is misread here" make closing-checks'
[ "$RC" -eq 0 ] && grep -lq 'its task is misread here' "$GUARD_LOG_DIR"/* && ok "CLOSING_BARE_OK with a reason passes, recorded" || no "the bare escape was refused or unrecorded" "(rc=$RC: $OUT)"
run "make closing-checks CLOSING_BARE_OK"
[ "$RC" -eq 2 ] && seen OUT -q 'CLOSING_BARE_OK' && ok "a bare CLOSING_BARE_OK is refused" || no "an escape with no reason passed" "(rc=$RC)"
for cmd in "make closing-checks T=T06" 'make closing-checks T="T06,T07" F=451'; do
  run "$cmd"; [ "$RC" -eq 0 ] && [ -z "$OUT" ] && ok "'$cmd' passes" || no "'$cmd' was stopped" "(rc=$RC: $OUT)"
done

echo
echo "static-runs-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
