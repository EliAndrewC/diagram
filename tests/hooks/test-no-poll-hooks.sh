#!/usr/bin/env bash
# Tests for no-poll-hooks.sh. Feeds the hook a PreToolUse payload for a Bash command and asserts
# whether it blocks. Run: tests/hooks/test-no-poll-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# feature 449 T009: the guard is Rust - the link `no-poll-hooks.sh` beside this suite runs `karo-guard --only no-poll-hooks`
HOOK="$HERE/no-poll-hooks.sh"
# GUARD_EDIT_OK: feature 164 - this guard RECORDS its firings now (feature 162's log), so the suite
# must write its fixtures to a throwaway directory. Without it the suite pollutes `make audit`, whose
# whole purpose is to price a guard from real firings: 24 fixture entries appeared there the first
# time these conversions ran their suites.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR"' EXIT

PASS=0; FAIL=0

run() {  # feed a Bash command through the hook, return its exit code
  jq -nc '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}

check() { # label, expected(ok|blocked), command
  run "$3" >/dev/null; local rc=$?
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; [ -s "$HOOK_ERR" ] && sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

rewritten() { # label, command, the text the corrected command must contain
  out=$(run "$2" 2>/dev/null)
  got=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
  case "$got" in
    *"$3"*) echo "  ok      $1  ->  $got"; PASS=$((PASS+1)) ;;
    *) echo "  FAIL    $1 was not corrected (got '${got:-<nothing>}', wanted '$3')"; FAIL=$((FAIL+1)) ;;
  esac
}
bgrun() {  # feed a Bash command with run_in_background set, return the exit code
  jq -nc '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0],"run_in_background":($ARGS.positional[1]=="1")}}' --args -- "$1" "$2" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}
bgcheck() { # label, expected, command, background(1|0)
  bgrun "$3" "$4" >/dev/null; local rc=$?
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; FAIL=$((FAIL+1))
  fi
}
backgrounded() { # label, command
  local out; out=$(bgrun "$2" 0 2>/dev/null); local rc=$?
  local flag; flag=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.run_in_background // empty' 2>/dev/null)
  if [ "$rc" -eq 0 ] && [ "$flag" = "true" ] && seen out -qi "backgrounded"; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (rc=$rc, run_in_background='${flag:-<unset>}')"; FAIL=$((FAIL+1))
  fi
}
bgrewritten() { # label, command, background(1|0), the text the corrected command must contain
  local out; out=$(bgrun "$2" "$3" 2>/dev/null)
  local got; got=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
  case "$got" in
    *"$4"*) echo "  ok      $1"; PASS=$((PASS+1)) ;;
    *) echo "  FAIL    $1 (got '${got:-<nothing>}', wanted '$4')"; FAIL=$((FAIL+1)) ;;
  esac
}
untouched() { # label, command, background(1|0) - permitted with NO rewrite at all
  local out; out=$(bgrun "$2" "$3" 2>/dev/null); local rc=$?
  if [ "$rc" -eq 0 ] && ! seen out -q updatedInput; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (rc=$rc, out='${out:-<nothing>}')"; FAIL=$((FAIL+1))
  fi
}
ceiled_only() { # label, command, background(1|0)
  local out; out=$(bgrun "$2" "$3" 2>/dev/null)
  local got; got=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null | sed -E 's/ (\|\||&&) \{ \[ "(\$SECONDS|\$\(\( \$\(date \+%s\) - \$\{KARO_WAIT_T0:=\$\(date \+%s\)\} \)\))" -(ge|lt) [0-9]+ \] (&&|\|\|) \{ echo "WAIT TIMED OUT[^"]*"; exit 4; \}; \}//g')
  if [ "$got" = "$2" ] && seen out -q "WAIT TIMED OUT"; then echo "  ok      $1"; PASS=$((PASS+1));
  else echo "  FAIL    $1 (got '${got:-<nothing>}')"; FAIL=$((FAIL+1)); fi
}
alive() { # label, expected(alive|dead), args...
  local lbl="$1" want="$2"; shift 2
  "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$@" >/dev/null 2>&1; local rc=$?
  if { [ "$want" = alive ] && [ "$rc" -eq 0 ]; } || { [ "$want" = dead ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $lbl"; PASS=$((PASS+1))
  else
    echo "  FAIL    $lbl (expected $want, rc=$rc)"; FAIL=$((FAIL+1))
  fi
}
run_bg() {  # a backgrounded command through the hook; stdout is the rewrite, stderr in $HOOK_ERR
  jq -nc '{"session_id":"t1","tool_name":"Bash","cwd":"/","tool_input":{"command":$ARGS.positional[0],"run_in_background":true}}' --args -- "$1" \
    | "$HOOK" pretool 2>"$HOOK_ERR"
}
bg_case() {  # label, expected (cron|pass), command
  run_bg "$3" >/dev/null; local rc=$?
  if { [ "$2" = cron ] && [ "$rc" -eq 2 ] && grep -q 'CronCreate(cron="' "$HOOK_ERR"; } || { [ "$2" = pass ] && [ "$rc" -eq 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

case_1() {
echo "1. the exact 2026-07-25 bug and its relatives are blocked"
# Asserts NO_POLLING.busy_waits.
# Asserts NO_POLLING.disguised_sleeps.
check "the real one: pgrep-self-match poll loop" blocked \
  'for i in $(seq 1 80); do if ! pgrep -f "make done" >/dev/null 2>&1; then break; fi; command sleep 5; done; tail -18 /tmp/out'
# GUARD_EDIT_OK: feature 164 - a STANDALONE self-matching pattern is now CORRECTED rather than
# refused (GM 2026-08-30), so these two vectors move from "blocked" to "rewritten, with the bracket".
# The loop above KEEPS its block, and that ordering is the point: the correction runs last, after the
# busy-wait refusals, because when it ran first it rewrote the original 2026-07-25 command and let
# the 10.9-minute busy-wait through. This suite caught that.
rewritten "bare literal pattern is bracketed" 'pgrep -f "resvg --width"' '[r]esvg --width'
# GUARD_EDIT_OK: 2026-09-28 (GM: "Yes please") - a MAKE-RUN wait is scoped to the asking tree, not bracketed: a
# bracketed "[m]ake done" still matched other clones' gates and held a waiter six hours past its own failed gate
rewritten "a make-run wait is scoped to this tree" 'pgrep -f "make done"' 'karo-gate.sh own-make done'
rewritten "...bracketed already, scoped all the same" "until ! pgrep -f '[m]ake done' >/dev/null; do sleep 5; done  # POLL_OK: a detached gate" 'karo-gate.sh own-make done'
rewritten "...the flags kept apart from the pattern" 'pgrep -af "make page-check"' 'karo-gate.sh own-make page-check'
rewritten "pkill literal pattern is bracketed" 'pkill -f "cherryd"' '[c]herryd'
# GUARD_EDIT_OK: feature 212 - a FOREGROUND file-watching wait is BACKGROUNDED now (section 5b), so
# the busy-wait vector here waits on something that is not a file
check "while + sleep busy-wait" blocked 'while ! nc -z localhost 8080; do sleep 2; done'
check "until + sleep busy-wait" blocked 'until curl -s localhost:8080 >/dev/null; do sleep 3; done'
check "for + sleep busy-wait" blocked 'for i in 1 2 3; do sleep 10; done'
check "command sleep (foreground-sleep guard bypass)" blocked 'command sleep 30'
check "/bin/sleep bypass" blocked '/bin/sleep 20'
check "env sleep bypass" blocked 'env sleep 15'
check "backslash-escaped sleep bypass" blocked '\sleep 12'

}

case_2() {
echo "2. the block explains the fault and the alternative"
# Asserts NO_POLLING.busy_waits.
# GUARD_EDIT_OK: feature 164 - the self-match is CORRECTED now, so its explanation travels as the
# rewrite's own context rather than as a refusal. The busy-wait block below still owes its message.
SELF=$(run 'pgrep -f "cherryd"' 2>/dev/null)
seen SELF -q "a literal one finds its own shell" && { echo "  ok      the correction names the self-match fault"; PASS=$((PASS+1)); } || { echo "  FAIL    self-match not explained"; FAIL=$((FAIL+1)); }
seen SELF -q "was bracketed for you" && { echo "  ok      ...and says it was corrected for you (451 T170: the history behind it is the code's comment)"; PASS=$((PASS+1)); } || { echo "  FAIL    the correction does not say it was made"; FAIL=$((FAIL+1)); }
run 'while :; do sleep 5; done' >/dev/null
grep -q "completion notice wakes you" "$HOOK_ERR" && { echo "  ok      a real busy-wait still points at the notification"; PASS=$((PASS+1)); } || { echo "  FAIL    no alternative offered"; FAIL=$((FAIL+1)); }
run 'while :; do sleep 5; done' >/dev/null
grep -q "POLL_OK" "$HOOK_ERR" && { echo "  ok      documents the escape hatch"; PASS=$((PASS+1)); } || { echo "  FAIL    escape hatch not documented"; FAIL=$((FAIL+1)); }

# GUARD_EDIT_OK: feature 164 - A MENTION IS NOT AN INVOCATION. This guard refused four pieces of
# correct work in one session, every one of them a DOCUMENT about the guard: the command writing its
# own specification, a plan quoting the shapes, a set of test vectors, and the script that moved this
# very branch. `hookmatch.py sanitize` blanks heredoc bodies and quoted strings before the patterns
# run, so text that TALKS about a busy-wait passes and one that RUNS it does not.
}

case_2b() {
echo "2b. a MENTION is not an invocation (feature 164)"
check "a heredoc writing prose about a busy-wait" ok 'python3 - <<PY
print("a loop containing sleep 5 is a busy-wait; do not write one")
PY'
check "a heredoc naming the self-match shape" ok 'python3 - <<PY
text = "pgrep -f \"make done\" matches its own shell"
print(text)
PY'
check "a grep for the forbidden shape in the docs" ok 'grep -rn "while true; do sleep" docs/'
check "a commit message describing the fix" ok 'git commit -m "no-poll: a loop with sleep is refused, a literal pgrep -f is corrected"'
check "...but a REAL busy-wait beside a heredoc is still blocked" blocked 'python3 - <<PY
print("hello")
PY
while :; do sleep 5; done'

# GUARD_EDIT_OK: feature 165 - THE ONE WAIT THAT IS NOT A BUSY-WAIT (the GM ruling, 2026-08-30). A
# BACKGROUNDED loop watching a FILE is the harness own documented shape for a single completion
# notification, and the only way to wait on a run detached with `setsid --fork`. The boundary is
# CLOSED and narrower than the ruling words, because the GM was offered "permit whenever
# backgrounded" and declined it as usable for a general bypass - so these vectors carry the
# discriminating cases `spec-fidelity` demanded, not just the happy one.
}

case_5() {
echo "5. the detached-run wait, and nothing wider (feature 165)"
# Asserts NO_POLLING.periodic_reports.
bgcheck "a backgrounded watch on a log file" ok "until grep -q 'gate green' /tmp/gate.log; do sleep 10; done" 1
bgcheck "a backgrounded file test" ok "until [ -s /tmp/gate.log ]; do sleep 5; done" 1
# GUARD_EDIT_OK: feature 212 - the qualifier reads the permitted shape the way the record writes it
# (a `|` inside the quoted regex, a `$S/` path, a `2>/dev/null`, `[ -s f ] && grep`): seven of the
# eight real backgrounded waits in the record were refused by the raw reading. The boundary is the
# GM's from feature 165, unchanged - a substitution inside quotes, an output file, a network or a
# process wait all still fail it, and the every-part rule is TIGHTER than the whole-condition search.
bgcheck "the corpus shape: a | inside the quoted regex" ok 'until grep -qE "gate green|GATE FAILED|EXIT=" /tmp/161-done2.log; do sleep 5; done; tail -3 /tmp/161-done2.log' 1
bgcheck "the corpus shape: a variable in front of the path" ok 'until grep -qE "[0-9]+ (passed|failed|error)" $S/test-full.log; do sleep 5; done' 1
bgcheck "the corpus shape: stderr discarded" ok 'until grep -q DONE-BASELINE /tmp/x/baseline.log 2>/dev/null; do sleep 10; done; echo BASELINE-COMPLETE' 1
bgcheck "the corpus shape: a file test AND a grep" ok 'until [ -s /tmp/t/b.output ] && grep -qE "^real|passed|failed" /tmp/t/b.output; do sleep 5; done' 1
bgcheck "a quoted path is still a path" ok 'until grep -q "gate green" "$S/gate.log"; do sleep 10; done' 1
bgcheck "a substitution INSIDE quotes still disqualifies" blocked 'until grep -q "$(curl -s https://h/x)" /tmp/f; do sleep 5; done' 1
bgcheck "a file test AND a network call (every part must qualify)" blocked 'until [ -f x ] && curl -sf https://h; do sleep 5; done' 1
bgcheck "a backtick in the condition" blocked 'until grep -q x `cat f`; do sleep 5; done' 1
# GUARD_EDIT_OK: feature 212 - THE FOREGROUND FORM IS BACKGROUNDED, NOT REFUSED (GM 2026-09-07): the
# permitted shape is this command with run_in_background set, so the hook sets it and says so.
backgrounded "the SAME watch in the foreground is backgrounded and told" "until grep -q 'gate green' /tmp/gate.log; do sleep 10; done"
backgrounded "...with what follows the loop kept" "until grep -q x /tmp/a.log; do sleep 5; done; tail /tmp/a.log"
backgrounded "the file-test form, foreground" 'while [ ! -f /tmp/done ]; do sleep 2; done'
bgcheck "a foreground NETWORK wait is still refused" blocked "until curl -sf https://host/x; do sleep 5; done" 0
bgcheck "a foreground PROCESS wait is still refused" blocked "until pgrep -f '[m]ake done'; do sleep 5; done" 0
bgcheck "a backgrounded NETWORK wait" blocked "until curl -sf https://host/x; do sleep 5; done" 1
bgcheck "...even with an output redirect (a redirect is not a file read)" blocked "until curl -sf https://host/x > /tmp/out; do sleep 5; done" 1
bgcheck "a backgrounded PROCESS check through a pipe" blocked "until ps aux | grep -q make; do sleep 5; done" 1  # pipe-ok: a guard's payload, never run here
bgcheck "a command substitution in the condition" blocked "until [ -n \"\$(pgrep -f make)\" ]; do sleep 5; done" 1
bgcheck "an output redirect on an otherwise real file watch" blocked "until grep -q x /tmp/a.log >/dev/null; do sleep 5; done" 1
bgcheck "a disguised bare sleep, backgrounded" blocked "command sleep 30" 1

}

case_3() {
echo "3. legitimate commands are NOT blocked (no false positives)"
# Asserts NO_POLLING.every_session.
# Asserts NO_POLLING.file_waits.
check "the gate itself" ok 'make done'
check "pytest" ok 'python3 -m pytest test_settlement.py -n auto'
check "a loop with no sleep" ok 'while read -r line; do echo "$line"; done < /tmp/f'
check "a for loop over maps, regenerating each" ok 'for g in a b c; do python3 $g.gen.py && python3 -m check_village $g.json; done'
check "pgrep with the bracket trick" ok "pgrep -f '[m]ake done'"
check "pgrep -f on a variable pattern" ok 'pgrep -f "$PATTERN"'
check "pgrep without -f (matches process NAME, not the command line)" ok 'pgrep resvg'
check "running a script that happens to sleep internally" ok 'tests/hooks/test-clone-sync-hooks.sh'
check "timeout wrapping a real command" ok 'timeout 60 ./slow-thing.sh'
check "git" ok 'git log --oneline -1'
check "a word merely containing sleep" ok 'grep -rn "sleepy" .'
check "the word sleep inside a string, not invoked" ok 'echo "do not sleep 5 here"'

}

case_4() {
echo "4. the escape hatch works for genuine external waits"
# Asserts NO_POLLING.escape_still_corrects.
check "POLL_OK allows a real port wait" ok '# POLL_OK: waiting for the dev server port to open
until curl -s localhost:8080 >/dev/null; do sleep 2; done'
check "POLL_OK allows a bare sleep bypass" ok 'command sleep 5  # POLL_OK: external deploy settling'
# the wait `make page-session` prints (the runner's `WAIT`, rust/gate/crates/pages/src/runner.rs since feature 449 T137) passes as
# printed (feature 412: it was refused)
PS_WAIT=$(grep -o "POLL_OK='a detached page-session queue[^\"]*" "$HERE/../../rust/gate/crates/pages/src/runner.rs" | sed 's/{run_log}/\/tmp\/run-x.log/g')
[ -n "$PS_WAIT" ] && { echo "  ok      the page-session runner prints its wait with the escape"; PASS=$((PASS+1)); } || { echo "  FAIL    the page-session runner's printed wait carries no POLL_OK - the guard refuses it as printed"; FAIL=$((FAIL+1)); }
check "the page-session runner's printed wait is allowed" ok "$PS_WAIT"
# GUARD_EDIT_OK: a check for the 2026-09-27 prefilter in guardlog.sh's escape_or_refuse, which skips the
# python when the token is not in the raw payload. A JSON encoder MAY write the token's letters as \u escapes;
# the prefilter must then fall through to the full check, which decodes them and still honors the escape.
# The payload is built with chr(92) for the backslash so no layer between here and the hook can decode the
# escape early (a first draft typed it literally and an upstream JSON decode turned it back into `_`).
U_PAYLOAD=$(jq -nc '{"session_id": "t1", "tool_name": "Bash", "tool_input": {"command": "until nc -z localhost 8080; do sleep 2; done  # POLL_OK: waiting for the dev server port"}}' | sed 's/POLL_OK/POLL\\u005fOK/')
case "$U_PAYLOAD" in *POLL_OK*) echo "  FAIL    the fixture lost its \\u escape"; FAIL=$((FAIL+1)) ;; esac
printf '%s' "$U_PAYLOAD" \
  | "$HOOK" pretool >/dev/null 2>"$HOOK_ERR" \
  && { echo "  ok      an escape spelled with a \\u escape in the JSON is still honored"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the prefilter dropped an escape whose token the payload \\u-encoded"; FAIL=$((FAIL+1)); }

# GUARD_EDIT_OK: GM 2026-09-08 - THE ESCAPE DOES NOT SKIP THE SELF-MATCH CORRECTION. The real one: a
# waiter on a detached `make page-check`, escaped with POLL_OK because it read the run's log, whose
# exit condition ALSO asked `! pgrep -f "make page-check"` - which matched the waiter's own shell, so
# the loop ran for hours on a gate that had finished in 7 s. The escape used to exit before the
# correction ran. Now the wait is permitted AND the pattern is bracketed, and both are recorded.
}

case_4b() {
echo "4b. an escaped wait still gets the self-match correction"
ESCAPED_SELF='POLL_OK="waits on the detached page-check gate writing its log"; L=/tmp/pc.log; until grep -qE "passed|failed" $L 2>/dev/null && ! pgrep -f "make page-check" >/dev/null; do sleep 5; done; tail -6 $L'
rewritten "the 2026-09-08 waiter: escaped AND corrected (scoped since 2026-09-28)" "$ESCAPED_SELF" 'karo-gate.sh own-make page-check'
# GUARD_EDIT_OK: 2026-09-08 - both entries land: the escape (rule poll-ok) and the rewrite
if grep -rlq 'poll-ok' "$GUARD_LOG_ROOT" && grep -rlq 'escaped-self-match' "$GUARD_LOG_ROOT"; then
  echo "  ok      the escaped-and-corrected wait records both the escape and the rewrite"; PASS=$((PASS+1))
else
  echo "  FAIL    the escaped-and-corrected wait did not record both entries"; FAIL=$((FAIL+1))
fi
check "an escaped wait with a bracketed pattern is untouched" ok 'until ! pgrep -f "[c]herryd" >/dev/null; do sleep 5; done  # POLL_OK: a daemon another session started'
# 451 T170: an escaped wait with a literal pattern that names no make run is bracketed, and its notice (ESCAPED_BRACKET) says
# what was done and why - rendered here so the message budget check holds that wording
ESC_LIT='until ! pgrep -f "cherryd" >/dev/null; do sleep 5; done  # POLL_OK: a daemon another session started'
rewritten "an escaped wait with a literal pattern is bracketed" "$ESC_LIT" '[c]herryd'
o=$(run "$ESC_LIT" 2>/dev/null) && seen o -q "POLL_OK permitted this wait, and its process-match pattern was bracketed" && { echo "  ok      ...and the notice says the escaped wait was bracketed"; PASS=$((PASS+1)); } || { echo "  FAIL    the escaped bracket's notice is missing"; FAIL=$((FAIL+1)); }
rewritten "two literal patterns are BOTH bracketed" 'pgrep -f "cherryd"; pgrep -f "resvg"' '[r]esvg'
rewritten "...and the first of them too" 'pgrep -f "cherryd"; pgrep -f "resvg"' '[c]herryd'
rewritten "two make-run waits are BOTH scoped" 'pgrep -f "make done"; pgrep -f "make quick"' 'karo-gate.sh own-make quick'
rewritten "...and the first of them too" 'pgrep -f "make done"; pgrep -f "make quick"' 'karo-gate.sh own-make done'
rewritten "a kill is not a wait: pkill is bracketed, not scoped" 'pkill -f "make done"' 'pkill -f "[m]ake done"'
SCOPED=$(run 'pgrep -f "make done"' 2>/dev/null)
seen SCOPED -q "scoped to this working tree" && { echo "  ok      the scoping says why"; PASS=$((PASS+1)); } || { echo "  FAIL    the scoping is not explained"; FAIL=$((FAIL+1)); }
grep -rlq 'self-match-scoped' "$GUARD_LOG_ROOT" && { echo "  ok      the scoping is recorded under its own rule slug"; PASS=$((PASS+1)); } || { echo "  FAIL    no self-match-scoped entry"; FAIL=$((FAIL+1)); }

}

case_4c() {
echo "4c. karo-gate own-make counts only this tree's runs"
OWN="$HERE/../../scripts/gates/karo-gate.sh own-make"
PROBE_A=$(mktemp -d); PROBE_B=$(mktemp -d); git -C "$PROBE_B" init -q
( cd "$PROBE_A" && exec -a "make own-make-probe-target" sleep 30 ) & PROBE_PID=$!
command sleep 0.3  # POLL_OK: let the probe process start before asking about it
( cd "$PROBE_B" && $OWN own-make-probe-target ) && { echo "  FAIL    another tree's run was counted"; FAIL=$((FAIL+1)); } || { echo "  ok      another tree's run is not counted"; PASS=$((PASS+1)); }
( cd "$PROBE_A" && $OWN own-make-probe-target ) && { echo "  ok      this tree's own run is counted"; PASS=$((PASS+1)); } || { echo "  FAIL    this tree's own run was missed"; FAIL=$((FAIL+1)); }
kill "$PROBE_PID" 2>/dev/null; wait "$PROBE_PID" 2>/dev/null
( cd "$PROBE_A" && $OWN own-make-probe-target ) && { echo "  FAIL    a finished run still counts"; FAIL=$((FAIL+1)); } || { echo "  ok      a finished run no longer counts"; PASS=$((PASS+1)); }
rm -rf "$PROBE_A" "$PROBE_B"

# GUARD_EDIT_OK: feature 227 (GM 2026-09-12) - THE WAIT GETS A PROOF OF LIFE, and the shape that already
# carries one stops being refused. The incident: a detached `make placement-stages` finished its work and was
# then killed before it could flush stdout - by the kernel's OOM killer, 36 firings in this container - and
# the waiter sat on a pattern that was never going to be printed. The GM: *"the hook should add the second
# proof of life check to what is being waited for"*, because *"simply telling you to set a watch properly next
# time is bad engineering practice."*
}

case_6() {
echo "6. the proof of life (feature 227)"
# Asserts WAIT_BOUNDED_BY_PRODUCER.proof_of_life.
# Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
# Asserts NO_POLLING.file_waits.
bgrewritten "a backgrounded log watch gains the liveness clause" \
  'until grep -qE "^wrote |Error|Traceback" /tmp/stages.log; do sleep 15; done; tail -5 /tmp/stages.log' 1 'writer-alive.sh "/tmp/stages.log"'
bgrewritten "...an UNTIL loop gets it ORed as a false that exits 3, so the wait ends when the writer is gone" \
  'until grep -q DONE /tmp/a.log; do sleep 5; done' 1 '|| { '
# feature 250, 2026-09-26: a gone writer used to end only the LOOP, and `...; done; echo ticked` then printed a
# success for a wait that had not succeeded. It must end the whole command, non-zero, so nothing after runs.
NP_DEAD=$(mktemp); touch -d "2 hours ago" "$NP_DEAD"
for np_shape in "until grep -q DONE $NP_DEAD; do sleep 1; done; echo FALSE-SUCCESS" "while [ ! -s $NP_DEAD ]; do sleep 1; done; echo FALSE-SUCCESS"; do
  np_cmd=$(bgrun "$np_shape" 1 2>/dev/null | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
  np_out=$(timeout 20 bash -c "$np_cmd" 2>/dev/null); np_rc=$?
  if [ "$np_rc" -eq 3 ] && ! seen np_out -q FALSE-SUCCESS; then echo "  ok      a dead writer ends the whole wait with status 3 - nothing after the loop runs (${np_shape%% *})"; PASS=$((PASS+1));
  else echo "  FAIL    a dead writer let the command go on (${np_shape%% *}: rc=$np_rc, out='$np_out', cmd='$np_cmd')"; FAIL=$((FAIL+1)); fi
done
rm -f "$NP_DEAD"
bgrewritten "...a WHILE loop gets it ANDed, for the same reason in the other direction" \
  'while [ ! -s /tmp/a.log ]; do sleep 5; done' 1 '&& '
bgrewritten "the variable form names the variable, which expands when the loop runs" \
  'until grep -qE "passed|failed" $S/gate.log; do sleep 10; done' 1 'writer-alive.sh "$S/gate.log"'
bgrewritten "a foreground one is backgrounded AND proofed in one rewrite" \
  'until grep -q x /tmp/a.log; do sleep 5; done' 0 'writer-alive.sh'
# THE SHAPE THIS GUARD SHOULD BE PRODUCING WAS THE SHAPE IT REFUSED. Measured 2026-09-12: this exact command,
# a log watch that also asks whether the producer is alive, was BLOCKED as a busy-wait, because every part of
# a condition had to be one of the three file forms. A liveness clause can only end the loop sooner.
# GUARD_EDIT_OK: 2026-09-30 (GM: "Yes, please go ahead") - these three were permitted UNCHANGED; since every wait gets its
# ceiling they are permitted with the ceiling ONLY - nothing else of the command is touched (the proof is not re-added).
ceiled_only "a wait that already asks whether its producer is alive gains the ceiling and nothing else" \
  'until grep -q "^EXIT=" $S/maps.log || ! pgrep -f "ma[p]s227b" > /dev/null; do sleep 15; done; tail -6 $S/maps.log' 1
ceiled_only "...the same, through the helper itself (idempotent: the hook does not re-proof its own rewrite)" \
  'until grep -q DONE /tmp/a.log || ! /karo/scripts/hooks/lib/writer-alive.sh "/tmp/a.log"; do sleep 5; done' 1
ceiled_only "...and the kill -0 form" 'until grep -q DONE /tmp/a.log || ! kill -0 $PID; do sleep 5; done' 1
untouched "...and a wait that carries its ceiling already is left alone" \
  'until grep -q DONE /tmp/a.log || ! kill -0 $PID || { [ "$SECONDS" -ge 5400 ] && { echo "WAIT TIMED OUT x"; exit 4; }; }; do sleep 5; done' 1
# GUARD_EDIT_OK: feature 227 - the log's whole name may be a VARIABLE (`grep -qE "pat" $G`), which the path operand
# did not admit; caught by the guard refusing a correct waiter on a detached gate's log on 2026-09-12.
bgrewritten "a log named entirely by a variable is a file wait, and is proofed" \
  'until grep -qE "passed|failed" $G; do sleep 20; done' 1 'writer-alive.sh "$G"'
bgcheck "...but a grep with nothing to read (stdin) is not a file wait" blocked 'until grep -q $PAT; do sleep 5; done' 1
bgcheck "a loop with ONLY a liveness test is still a process wait, and refused" blocked \
  'until ! pgrep -f "[m]ake done"; do sleep 5; done' 1
bgcheck "a liveness test beside a NETWORK call is still refused" blocked \
  'until curl -sf https://h/x || ! pgrep -f "[m]ake done"; do sleep 5; done' 1

# GUARD_EDIT_OK: 2026-09-30 (GM: "Yes, please go ahead") - THE FOUR HOURS OF 2026-09-30, each shape that caused them.
}

case_7() {
echo "7. a wait that finds itself is refused, a make wait with a path is scoped, and every wait ends"
# Asserts WAIT_BOUNDED_BY_PRODUCER.no_self_match.
# Asserts WAIT_BOUNDED_BY_PRODUCER.wait_ceiling.
# Asserts NO_POLLING.make_waits_scoped.
# Asserts NO_POLLING.patterns_bracketed.
check "a launch-and-wait whose pattern matches the launch is refused (bracketed or not)" blocked \
  'nohup resvg --width 10 a.svg > /tmp/r.log 2>&1 & until ! pgrep -f "[r]esvg --width" >/dev/null; do sleep 5; done  # POLL_OK: a detached render'
check "...and so is a pkill whose pattern names a file the same command reads (it killed its own shell)" blocked \
  'pkill -f "miz4.log"; tail -3 /tmp/miz4.log'
check "a pattern that does not match its own command is not refused" ok 'pgrep -fa "[c]herryd"; echo done'
# (feature 451 T15: the launch itself is now refused as a run the harness cannot track, so the case carries DETACH_OK to reach the
# scoping it pins)
rewritten "the real one: a make wait with a PATH in its target is scoped, so the launching shell cannot count" \
  'DETACH_OK="the 2026-09-30 detached roll, kept to pin its scoping" setsid nohup make map GEN=pool/hamlets/mizuguchi/mizuguchi.gen.py > /tmp/m.log 2>&1 & sleep 5; until ! pgrep -f "[m]ake map GEN=pool/hamlets/mizuguchi" > /dev/null; do sleep 10; done  # POLL_OK: a detached roll' \
  'karo-gate.sh own-make map GEN=pool/hamlets/mizuguchi'
NP_NEVER=$(mktemp)
np_cmd=$(bgrun "until grep -q NEVER-WRITTEN $NP_NEVER; do sleep 1; done; echo FALSE-SUCCESS" 1 2>/dev/null | jq -r '.hookSpecificOutput.updatedInput.command // empty' 2>/dev/null)
np_out=$(exec 9>>"$NP_NEVER"; KARO_WAIT_T0=1 timeout 20 sh -c "$np_cmd" 2>/dev/null); np_rc=$?
if [ "$np_rc" -eq 4 ] && seen np_out -q "WAIT TIMED OUT" && ! seen np_out -q FALSE-SUCCESS; then
  echo "  ok      past the ceiling the wait ends with status 4 and says so - nothing after the loop runs"; PASS=$((PASS+1))
else echo "  FAIL    the ceiling did not end the wait (rc=$np_rc, out='$np_out', cmd='$np_cmd')"; FAIL=$((FAIL+1)); fi
rm -f "$NP_NEVER"
PROBE_C=$(mktemp -d)
( cd "$PROBE_C" && exec -a "bash -c make own-make-shell-probe & until" sleep 30 ) & NP_SHELL=$!
sleep 0.5
( cd "$PROBE_C" && "$HERE/../../scripts/gates/karo-gate.sh" own-make own-make-shell-probe ) && { echo "  FAIL    a shell that only names the make run was counted as the run"; FAIL=$((FAIL+1)); } || { echo "  ok      a shell that only names the make run is not the run"; PASS=$((PASS+1)); }
kill "$NP_SHELL" 2>/dev/null; wait "$NP_SHELL" 2>/dev/null; rm -rf "$PROBE_C"

}

case_6b() {
echo "6b. writer-alive.sh answers from the file, not from a pattern"
WA_DIR=$(mktemp -d)
alive "nothing named: no claim either way" alive
alive "a file that does not exist yet: the producer is starting" alive "$WA_DIR/not-yet.log"
: > "$WA_DIR/fresh.log"
alive "a file just written: alive on the staleness belt" alive "$WA_DIR/fresh.log"
touch -d "2 hours ago" "$WA_DIR/fresh.log"
alive "...unheld and long unwritten: the producer is gone" dead "$WA_DIR/fresh.log"
# 451 T61: A QUIET LOG OVER A LIVE RUN. A run that appends a line between its steps (`for c in a b; do make $c > $c.log; echo
# "$c rc=$?" >> sum.txt; done`) holds the summary open only for each echo, so between steps nothing holds it and it ages past the
# belt: the helper called it gone (2026-11-21, T55's builder: `until grep -q ^total seq.times` ended at 55 s, exit 3, while the run
# ran; 8 of the 11 firings found on disk were the same false "gone"). The run's own process WRITES the file, on its command line or
# in the script it runs; a waiter or a reader naming it is no proof of anything.
# a forked child carries this suite's command line until it execs: each is read once its own line names what it must
wa_settle() { local i; for i in $(seq 100); do grep -q "$2" "/proc/$1/cmdline" 2>/dev/null && return 0; sleep 0.05; done; }
bash -c "sleep 30; echo x >> '$WA_DIR/fresh.log'" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" fresh.log
alive "a live run that writes it, quiet between its steps: alive" alive "$WA_DIR/fresh.log"
kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null
touch -d "2 hours ago" "$WA_DIR/fresh.log"
printf 'sleep 30\necho step >> %s/fresh.log\n' "$WA_DIR" > "$WA_DIR/steps.sh"
bash "$WA_DIR/steps.sh" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" steps.sh
alive "a live script whose text writes it: alive" alive "$WA_DIR/fresh.log"
kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null
# 451 T71: A COMMAND THAT OPENS WITH ITS ASSIGNMENT. The harness runs a command as `eval '<command>'`, so in `B=<dir>; ... | tee -a
# $B/phases.log` the assignment follows a quote: T151 part B's call, moved to the background by the harness at 180 s, read gone while
# it ran (2026-11-18, `bcmk2v816`, exit 3, 207 s quiet), since the walk read no `B` and its target held a `$`.
bash -c "source /dev/null && eval 'B=$WA_DIR; sleep 30; echo \"pointers rc=0\" | tee -a \$B/fresh.log'" </dev/null >/dev/null 2>&1 & WA_RUN=$!
wa_settle "$WA_RUN" fresh.log
alive "a live call whose command opens with its assignment and tees into it: alive" alive "$WA_DIR/fresh.log"
# The call is ended SHELL FIRST, its sleep after (451 T139): with the sleep killed first (`pkill -P` then `kill`), a shell that ran on
# between the two forked its `echo | tee -a fresh.log`, and that tee outlived `wait $WA_RUN` to write or hold fresh.log after the
# next case's touch - "expected dead, rc=0" under load (2026-11-22 at T118's closing run, 2026-11-27 in a batch gate; 3 of 3 red on a
# copy with the tee slowed 2 s and the second kill 0.5 s late, 0 of 3 with the order below under the same delays, measured
# 2026-11-27). A shell killed while its sleep still runs forks nothing more; the sleep's pid is read before, since `pkill -P` finds
# no child of a dead shell.
WA_KIDS=$(pgrep -P "$WA_RUN" 2>/dev/null); kill "$WA_RUN" 2>/dev/null; wait "$WA_RUN" 2>/dev/null; kill $WA_KIDS 2>/dev/null
bash -c "until grep -q NEVER-T61 '$WA_DIR/fresh.log'; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_W1=$!
bash -c "while ! grep -q NEVER-T61 '$WA_DIR/fresh.log'; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_W2=$!
wa_settle "$WA_W1" NEVER-T61; wa_settle "$WA_W2" NEVER-T61
# Quiet again, touched after the waiters settled (451 T97: the call above once ran its `tee` before this touch, 7 of 20 trials,
# measured 2026-11-21, /tmp/t97/race.sh; since 451 T139 that call forks no tee at its end, and the touch stays here all the same).
touch -d "2 hours ago" "$WA_DIR/fresh.log"
alive "two waiters on one quiet file and no run: still gone" dead "$WA_DIR/fresh.log"
kill "$WA_W1" "$WA_W2" 2>/dev/null; wait "$WA_W1" "$WA_W2" 2>/dev/null
# 451 T61: A READER IS NO RUN EITHER. The Monitor tool's `tail -f f | grep` holds the file open READ-ONLY, which `fuser` counted as a
# writer (measured 2026-11-21: `fuser -s f` exited 0 over `tail -f f | grep X`, the file two hours unwritten), and a file-test wait
# (`until [ -s f ]`) greps nothing, so no waiter test sets it aside - while the shell around each names the file. Only a descriptor
# open for WRITING, or a live process whose text writes the file, is life; each reader held a dead run's wait to its ceiling.
: > "$WA_DIR/quiet.log"; touch -d "2 hours ago" "$WA_DIR/quiet.log"
( exec 8<"$WA_DIR/quiet.log"; "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/quiet.log" >/dev/null 2>&1 ) && \
  { echo "  FAIL    a descriptor held only for reading: gone (read alive)"; FAIL=$((FAIL+1)); } || \
  { echo "  ok      a descriptor held only for reading: gone"; PASS=$((PASS+1)); }
bash -c "tail -f '$WA_DIR/quiet.log' | grep --line-buffered NEVER-T61" </dev/null >/dev/null 2>&1 & WA_R1=$!
bash -c "until [ -s '$WA_DIR/quiet.log' ]; do sleep 3; done" </dev/null >/dev/null 2>&1 & WA_R2=$!
wa_settle "$WA_R1" quiet.log; wa_settle "$WA_R2" quiet.log
for i in $(seq 100); do fuser -s "$WA_DIR/quiet.log" 2>/dev/null && break; sleep 0.05; done  # the tail has opened it
alive "a Monitor's tail -f and a file-test wait on a quiet file, and no run: still gone" dead "$WA_DIR/quiet.log"
pkill -P "$WA_R1" 2>/dev/null; kill "$WA_R1" "$WA_R2" 2>/dev/null; wait "$WA_R1" "$WA_R2" 2>/dev/null
# 451 T71: a waiter and a reader whose command opens with its assignment (T178's own wait, `S=<dir>; until grep -q ... $S/phases.log`)
# read that assignment too, and still write nothing
bash -c "source /dev/null && eval 'S=$WA_DIR; until grep -q NEVER-T71 \$S/quiet.log; do sleep 3; done; tail -1 \$S/quiet.log'" </dev/null >/dev/null 2>&1 & WA_R3=$!
bash -c "source /dev/null && eval 'S=$WA_DIR; tail -f \$S/quiet.log | grep --line-buffered NEVER-T71'" </dev/null >/dev/null 2>&1 & WA_R4=$!
wa_settle "$WA_R3" quiet.log; wa_settle "$WA_R4" quiet.log
for i in $(seq 100); do fuser -s "$WA_DIR/quiet.log" 2>/dev/null && break; sleep 0.05; done  # the tail has opened it
alive "a waiter and a reader opening with their assignment, and no run: still gone" dead "$WA_DIR/quiet.log"
pkill -P "$WA_R3" 2>/dev/null; pkill -P "$WA_R4" 2>/dev/null; kill "$WA_R3" "$WA_R4" 2>/dev/null; wait "$WA_R3" "$WA_R4" 2>/dev/null
# the helper asks its own tree's wrapper by a clean path (451 T61): called as `lib/../karo-guard.sh`, the wrapper took `..` for its
# tree's name, built into ~/.cache once and never rebuilt, and every answer came from that stale binary - the two alive cases above
# passed on it while the walk's source had changed
WA_CALL=$(bash -x "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/quiet.log" 2>&1 >/dev/null | grep -- '--finished-run alive' | head -1)
case "$WA_CALL" in
  *karo-guard.sh*) case "$WA_CALL" in */../*|*/./*) echo "  FAIL    the helper asks the wrapper by a clean path (got: $WA_CALL)"; FAIL=$((FAIL+1)) ;;
                    *) echo "  ok      the helper asks the wrapper by a clean path"; PASS=$((PASS+1)) ;; esac ;;
  *) echo "  FAIL    the helper asks the wrapper on a quiet unheld file (no call traced)"; FAIL=$((FAIL+1)) ;;
esac
# a process holding it open says ALIVE even when the file has not been written for ages - this is the branch
# that answers for every detached run in this repository, since `cmd > log` holds that descriptor throughout
( exec 9>>"$WA_DIR/fresh.log"; "$HERE/../../scripts/hooks/lib/writer-alive.sh" "$WA_DIR/fresh.log" >/dev/null 2>&1 ) && \
  { echo "  ok      a process holding it open: alive"; PASS=$((PASS+1)); } || \
  { echo "  FAIL    a process holding it open should read alive"; FAIL=$((FAIL+1)); }
rm -rf "$WA_DIR"

# GUARD_EDIT_OK: feature 295 items 5-7 - the periodic-report refusal, clauses fitted to their quoting, the sleep in the loop
echo "--- feature 295: a periodic report is steered to CronCreate; an event-driven wait is not ---"
P_DIR=$(mktemp -d)
printf 'N=${1:-3600}\nuntil [ "$SECONDS" -ge "$N" ]; do sleep 60; done\necho report\n' > "$P_DIR/watch4.sh"
bg_case "the 292 watcher, replayed: POLL_OK names an hourly report" cron \
  "POLL_OK='hourly progress report on three detached page-session queues' bash $P_DIR/watch4.sh 3600"
grep -qE 'CronCreate\(cron="[0-9]+ \* \* \* \*", recurring=true, prompt="hourly progress report' "$HOOK_ERR" \
  && { echo "  ok      ...the refusal is the exact hourly call, its prompt seeded from the reason"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the hourly CronCreate call is not in the refusal"; FAIL=$((FAIL+1)); }
bg_case "a script whose loop ends on elapsed time alone, no reason given" cron "bash $P_DIR/watch4.sh 3600"
bg_case "an inline loop on \$SECONDS" cron 'until [ $SECONDS -ge 1800 ]; do sleep 60; done; echo report'
grep -q 'cron="\*/30 \* \* \* \*"' "$HOOK_ERR" && { echo "  ok      ...a half-hour period is */30"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the half-hour period was not */30"; FAIL=$((FAIL+1)); }
bg_case "an endless report loop" cron 'while true; do date >> /tmp/r; sleep 900; done'
bg_case "an endless loop that breaks on a log line is a wait, not a report" pass \
  'POLL_OK="the detached run" while true; do grep -q DONE /tmp/x.log && break; sleep 30; done'
bg_case "the 291 waiter, replayed: a file wait is untouched by this rule" pass \
  'POLL_OK="the detached make maps run the harness does not track"; S=/tmp; until grep -q "^MAPS-EXIT" $S/maps.log; do sleep 20; done; tail -12 $S/maps.log'
bg_case "the 293 stall watcher (a result file, or 20 min of silence) is event-driven" pass \
  'POLL_OK="a detached headless claude session - finish or stall"; until [ -s /tmp/r.json ] || [ $(( $(date +%s) - $(stat -c %Y /tmp/t) )) -gt 1200 ]; do sleep 60; done'
bg_case "CRON_OK with a reason lets a periodic report through" pass \
  "CRON_OK='the GM asked for a watcher here' POLL_OK='hourly progress report' bash $P_DIR/watch4.sh 3600"
run_bg "bash $P_DIR/watch4.sh 3600 # CRON_OK" >/dev/null
[ $? -eq 2 ] && grep -q 'CRON_OK with no reason' "$HOOK_ERR" && { echo "  ok      a bare CRON_OK is refused for its missing reason"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a bare CRON_OK was not refused for its missing reason"; FAIL=$((FAIL+1)); }
# GUARD_EDIT_OK: 467 T24 - a bounded loop that runs this very suite 30 times is no report: it read the suite's text and took the
# $SECONDS loops inside its single-quoted fixtures for the script's own (observed 2026-11-27, 451 T139's builder). Run from the
# repository's root, where the script's relative path is read, as the builder ran it; the command is untouched.
T24_CMD='for i in $(seq 30); do s=$(date +%s); bash tests/hooks/test-no-poll-hooks.sh > out 2>&1; rc=$?; echo "run $i rc=$rc ..." >> log; done'
jq -nc --arg d "$(cd "$HERE/../.." && pwd)" '{"session_id":"t1","tool_name":"Bash","cwd":$d,"tool_input":{"command":$ARGS.positional[0],"run_in_background":true}}' \
  --args -- "$T24_CMD" | "$HOOK" pretool >/dev/null 2>"$HOOK_ERR"
[ $? -eq 0 ] && { echo "  ok      a bounded loop running this suite 30 times is no periodic report (467 T24)"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    a bounded loop running this suite 30 times was refused (467 T24)"; sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1)); }
# ...while a script that IS a watcher, its loop in its own code, is still one
printf 'while true; do date; sleep 600; done\n' > "$P_DIR/watch5.sh"
bg_case "a script whose own loop reports every 10 minutes is still a periodic report" cron "bash $P_DIR/watch5.sh"
rm -rf "$P_DIR"

echo "--- feature 295: an inserted clause fits the quoting it lands in; a sleep outside every loop is no busy-wait ---"
Q_CMD='setsid --fork bash -c "L=/tmp/q295.log; until grep -q X \$L; do sleep 5; done" </dev/null >/dev/null 2>&1'
Q_OUT=$(run_bg "POLL_OK=\"feature 295 quoting case\" $Q_CMD" | jq -r '.hookSpecificOutput.updatedInput.command // empty')
seen Q_OUT -q 'WAIT TIMED OUT' && bash -n <(printf '%s\n' "$Q_OUT") 2>/dev/null \
  && { echo "  ok      a wait inside bash -c \"...\" gains its ceiling and still parses"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the ceiling inside double quotes broke the command: $Q_OUT"; FAIL=$((FAIL+1)); }
# ...and so does its proof of life, escaped for the double quotes: a unit test of `karo_base::wait::proof_of_life` now
# (`rust/guard/shared/base/src/wait/tests.rs`), since the case asked `hm_shape.py proof` by path, which feature 449 T129 deleted
# a string a shell runs from its `-c` is judged from its first word on, and a quoted mention is not (S2070)
# Asserts NO_POLLING.every_session.
check "a sleeping loop directly behind bash -c's opening quote" blocked 'bash -c "until false; do sleep 5; done"'
check "...and in single quotes" blocked "bash -c 'until false; do sleep 5; done'"
check "...and in a subshell" blocked '(until false; do sleep 5; done)'
check "the same loop quoted in a commit message" ok "git commit -m 'until false; do sleep 5; done'"
# its patterns are names, not the letters X and Y: `[X]` holds the X it matches, so one letter is refused (`wait/tests.rs`)
check "the R7 command: a sleep before a for loop, none inside it" ok \
  'pkill -f cherryd ; sleep 1; cd /tmp; for p in $(pgrep -f resvg); do echo "$p"; done'
check "a sleep inside the loop's body still is one" blocked 'for p in 1 2; do echo "$p"; sleep 1; done'
check "...and inside a nested loop, after a done that only echoes" blocked 'while x; do echo done; sleep 1; done'

}

case_8() {
echo "8. a make or cargo run the harness cannot track is refused, naming run_in_background (feature 451 T15, D12)"
# Asserts NO_POLLING.untracked_runs.
check "R4's run: a make detached by a lone & with no wait" blocked \
  '(make static > /tmp/t225-static.log 2>&1; echo END >> /tmp/t225-static.log) & sleep 1'
grep -q 'run_in_background: true; its completion notice wakes you' "$HOOK_ERR" \
  && { echo "  ok      ...the refusal names run_in_background"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the refusal does not name run_in_background"; FAIL=$((FAIL+1)); }
check "nohup make" blocked 'nohup make rust-test'
check "a disowned make, whatever wait follows" blocked 'make static & disown; wait'
check "a make whose & a wait covers" ok 'make static > /tmp/s.log 2>&1 & wait $!'
check "a mention in a commit message" ok 'git commit -m "make static & disown"'
check "a background job that is no make" ok 'sleep 5 & echo hi'
check "DETACH_OK with a reason" ok 'make static &  # DETACH_OK: a probe of the guard here'
grep -rqs '"detach-ok"' "$GUARD_LOG_ROOT" \
  && { echo "  ok      ...and the escape is recorded in the guard log"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the DETACH_OK escape was not recorded"; FAIL=$((FAIL+1)); }
check "a bare DETACH_OK" blocked 'make static &  # DETACH_OK'
}

agent_check() { # label, expected(ok|blocked), command - from a subagent, its payload carrying an agent_id
  jq -nc '{"session_id":"t1","agent_id":"a1b2c3","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "$3" \
    | "$HOOK" pretool >/dev/null 2>"$HOOK_ERR"; local rc=$?
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else
    echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR"; FAIL=$((FAIL+1))
  fi
}

case_9() {
echo "9. a main-session wait slower than its check is refused, naming the 60 s form (feature 451 T16, D13)"
# Asserts NO_POLLING.slow_waits.
# R5's wait, verbatim from the main session's transcript
R5='POLL_OK="the resumed T227 agent'"'"'s report"; f=/tmp/claude-1000/-karo/c6fd72d1-ab6c-4736-b723-0697a1f5ca51/tasks/a32196d5562b60215.output; s=$(stat -c %s $f); while true; do sleep 60; n=$(stat -c %s $f); if [ "$n" = "$s" ]; then sleep 420; m=$(stat -c %s $f); [ "$m" = "$n" ] && break; s=$m; else s=$n; fi; done; echo "agent output idle"'
check "R5's wait: checked every 60 s, then 420 s more" blocked "$R5"
grep -q 'every sleep at 60 s or less' "$HOOK_ERR" && grep -q 'then sleep 60; m=' "$HOOK_ERR" && grep -q 'SLOW_POLL_OK' "$HOOK_ERR" \
  && { echo "  ok      ...the refusal names the 60 s form and the escape"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the refusal does not name the 60 s form"; FAIL=$((FAIL+1)); }
check "the same wait at 60 s throughout" ok "${R5/sleep 420/sleep 60}"
check "a file wait sleeping 480 s" blocked 'until grep -q DONE /tmp/a.log; do sleep 480; done'
bgcheck "...backgrounded" blocked 'until grep -q DONE /tmp/a.log; do sleep 8m; done' 1
agent_check "a subagent's wait sleeping 480 s" ok 'until grep -q DONE /tmp/a.log; do sleep 480; done'
agent_check "...and R5's, from a subagent" ok "$R5"
check "SLOW_POLL_OK with a reason" ok 'until grep -q DONE /tmp/a.log; do sleep 480; done  # SLOW_POLL_OK: the producer writes hourly'
grep -rqs '"slow-poll-ok"' "$GUARD_LOG_ROOT" \
  && { echo "  ok      ...and the escape is recorded in the guard log"; PASS=$((PASS+1)); } \
  || { echo "  FAIL    the SLOW_POLL_OK escape was not recorded"; FAIL=$((FAIL+1)); }
check "a bare SLOW_POLL_OK" blocked 'until grep -q DONE /tmp/a.log; do sleep 480; done  # SLOW_POLL_OK'
OWN=$(run 'until grep -q DONE /tmp/a.log; do sleep 30; done' 2>/dev/null | jq -r '.hookSpecificOutput.updatedInput.command // empty')
untouched "the guard's own file-wait rewrite, run again, passes as it stands" "$OWN" 1
# GUARD_EDIT_OK: feature 477 T397 - the conditional waiter, run in the foreground, is backgrounded and told
backgrounded "a foreground make wait-for is backgrounded and told (477 T397)" 'make wait-for COND="on-develop:483 T38,T39"'
untouched "...and make owe on a condition, which waits on nothing" 'make owe NOTE="brief 483 T38" WHEN="landed:483 T38"' 0
untouched "...make owe on a date returns at once, left alone" 'make owe NOTE=x WHEN=2026-12-13' 0
check "SLOW_POLL_OK is no POLL_OK: a busy-wait stays refused" blocked 'while ! nc -z localhost 8080; do sleep 2; done  # SLOW_POLL_OK: a slow port here'
}

# GUARD_EDIT_OK: feature 383 amendment 4 (plan D28) - the sections as cases, run in parallel parts (tests/hooks/parts.sh)
part_env() { HOOK_ERR="$T/hook-err"; : > "$HOOK_ERR"; GUARD_LOG_ROOT=$GUARD_LOG_DIR; mkdir -p "$GUARD_LOG_ROOT"; }  # each part its own captured stderr and guard log
CASES=(case_1 case_2 case_2b case_5 case_3 case_4 case_4b case_4c case_6 case_7 case_6b case_8 case_9)
declare -A WEIGHT=()
# shellcheck source=/dev/null
source "$HERE/parts.sh"
run_parts ${NOPOLL_PARTS:-6}

echo
echo "no-poll-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
