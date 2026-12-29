#!/bin/bash
# Tests for the agent-prefix guard (rust/guard, replayed through its link) - a large block repeated from an earlier dispatch of its type is refused wherever it sits, and a
# fan-out of one type launches its first alone (feature 383 amendment 6: FR-034 as corrected, FR-039; plans D41, D42).
# Run: tests/hooks/test-agent-prefix-hooks.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 383 amendment 6 - the guard's companion suite; reopened: a block placed first is refused too.
#
# Every case drives the REAL hook with a REAL payload against a fixture repository. The decider's clock is KARO_AGENT_NOW: each
# dispatch here is a minute after the last unless a case sets it, so only the fan-out cases sit inside the fan-out window.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="${AGENT_PREFIX_HOOK:-$HERE/agent-prefix-hooks.sh}"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
FIX="$T/clone"; mkdir -p "$FIX"; git -C "$FIX" init -q 2>/dev/null
NOW=1000000

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
SHARED=$(for i in $(seq 0 129); do echo "Context line $i: what every check of this kind needs to know about the record."; done)
dispatch() { # dispatch <session> <type> <prompt> [<seconds after the last>] -> rc in $T/rc, stderr in $T/err
  NOW=$((NOW + ${4:-60}))
  jq -nc '{"session_id":$ARGS.positional[0],"cwd":$ARGS.positional[3],"tool_name":"Agent","tool_input":{"subagent_type":$ARGS.positional[1],"prompt":$ARGS.positional[2],"description":"x"}}' --args -- "$1" "$2" "$3" "$FIX" \
    | ( cd "$FIX" && KARO_AGENT_NOW="$NOW" "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"
}
rc() { cat "$T/rc"; }
logged() { grep -rlq "$1" "$GUARD_LOG_ROOT" 2>/dev/null; }

echo "1. a repeated block is refused wherever it sits"
# Asserts AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused.
# Asserts AGENT_SHARED_PROMPT_IN_FILE.shared_text_in_agent_file.
dispatch s1 modal-form "Judge the byre's pop-up.
$SHARED"
[ "$(rc)" -eq 0 ] && ok "the first dispatch passes (nothing earlier to share with)" || no "the first was refused" "(rc=$(rc))"
dispatch s1 modal-form "Judge the well's pop-up.
$SHARED"
[ "$(rc)" -eq 2 ] && ok "the GM's shape - a short unique sentence, then the same block - is refused" || no "it was allowed" "(rc=$(rc))"
grep -q ".claude/agents" "$T/err" && ok "...the refusal names the agent-file fix" || no "the agent file is not named" "$(cat "$T/err")"
grep -qi "START of the prompt\|put the shared text first\|shared text FIRST" "$T/err" && no "...it still says to put the shared text first" || ok "...and never says to put it first (research R16)"
logged repeated-block && ok "...recorded" || no "not recorded"
dispatch s1 modal-form "$SHARED
Judge the well's pop-up."
[ "$(rc)" -eq 2 ] && ok "the same block FIRST is refused too - a launch prompt has no cache breakpoint" || no "a block placed first was allowed" "(rc=$(rc))"

echo "2. what passes"
# Asserts AGENT_SHARED_PROMPT_IN_FILE.identical_prompt_passes.
# Asserts AGENT_SHARED_PROMPT_IN_FILE.prompts_compared.
# Asserts AGENT_SHARED_PROMPT_IN_FILE.escape_with_reason.
dispatch s1 modal-form "Judge the byre's pop-up.
$SHARED"
[ "$(rc)" -eq 0 ] && ok "a prompt identical to an earlier one as a whole passes (the cache reuses that)" || no "an identical prompt was refused" "(rc=$(rc))"
dispatch s1 modal-research "Judge the well's pop-up.
$SHARED"
[ "$(rc)" -eq 0 ] && ok "another agent type: no comparison across types (its fix is its own file)" || no "refused across types" "(rc=$(rc))"
dispatch s2 modal-form "Judge the barn's pop-up.
$SHARED"
[ "$(rc)" -eq 0 ] && ok "another session's dispatches are not compared" || no "refused across sessions" "(rc=$(rc))"
dispatch s1 modal-form "Read /tmp/karo-check/x/MANIFEST.md and rule on it."
[ "$(rc)" -eq 0 ] && ok "a short prompt with nothing repeated passes" || no "refused" "(rc=$(rc))"
dispatch s1 modal-form "Judge the shed's pop-up. AGENT_PREFIX_OK: a seeded measurement run
$SHARED"
[ "$(rc)" -eq 0 ] && ok "the escape, with a reason, passes" || no "the escape was refused" "(rc=$(rc))"
logged "modal-form: a seeded measurement run" && ok "...and is recorded with its reason" || no "the escape is not recorded"
dispatch s1 modal-form "Judge the byre again. AGENT_PREFIX_OK
$SHARED"
[ "$(rc)" -eq 2 ] && ok "a bare escape with no reason does not" || no "a bare escape passed" "(rc=$(rc))"

echo "3. every repeated run is judged, not the longest alone"
# Asserts AGENT_SHARED_PROMPT_IN_FILE.repeated_block_refused.
B=$(for i in $(seq 0 59); do echo "Block B line $i: the standing rules every dispatch of this check carries along."; done)
C=$(for i in $(seq 0 34); do echo "Block C line $i: a second shared context, after the unit this time."; done)
dispatch s3 record-format "$C
$B"
dispatch s3 record-format "Judge question 0087 alone.
$C"
[ "$(rc)" -eq 2 ] && grep -q "Block C line 0" "$T/err" && ok "a shorter repeated block is refused on its own" || no "it was allowed" "(rc=$(rc)) $(head -3 "$T/err")"

echo "4. a 4th launch of one type within seconds goes through the check-wave workflow (amendment 7)"
# Asserts AGENT_WAVE_THROUGH_WORKFLOW.wave_through_check_wave.
# Asserts AGENT_WAVE_THROUGH_WORKFLOW.fourth_launch_refused.
# Asserts AGENT_WAVE_THROUGH_WORKFLOW.wave_ok_with_reason.
# Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
# Asserts AGENT_WAVE_THROUGH_WORKFLOW.headless_wave_passes.
for n in 1 2 3; do dispatch s4 quote-check "Read /tmp/karo-check/q$n/MANIFEST.md and rule on it." 1; done
[ "$(rc)" -eq 0 ] && ok "three quote-checks a second apart go by hand (the stagger is gone: the 2nd and 3rd pass)" || no "the 3rd was refused" "(rc=$(rc)) $(head -3 "$T/err")"
dispatch s4 quote-check "Read /tmp/karo-check/q4/MANIFEST.md and rule on it." 1
[ "$(rc)" -eq 2 ] && grep -q 'name: "check-wave"' "$T/err" && grep -q 'agentType: "quote-check"' "$T/err" && ok "the 4th is refused, naming the check-wave call for its type" || no "the 4th went" "(rc=$(rc)) $(head -3 "$T/err")"
logged wave && ok "...recorded" || no "the wave refusal is not recorded"
for n in 1 2 3 4; do KARO_DISPATCHER=d1 dispatch s7 quote-check "Read /tmp/karo-check/h$n/MANIFEST.md and rule on it." 1; done
[ "$(rc)" -eq 0 ] && logged "headless page session's quote-check wave" && ok "a headless session's 4th same-check launch passes, logged (390)" || no "the headless session's wave was refused" "(rc=$(rc)) $(head -4 "$T/err")"
for n in 1 2 3 4; do dispatch s5 spec-fidelity "Review round $n of feature 9$n." 1; done
[ "$(rc)" -eq 2 ] && grep -q "not one of check-wave's authorized jobs" "$T/err" && ! grep -q 'name: "check-wave"' "$T/err" && ok "a type check-wave will not take is told WAVE_OK is its way, not check-wave" || no "the refusal offered a closed route" "(rc=$(rc)) $(head -4 "$T/err")"
dispatch s4 record-format "Read /tmp/karo-check/r1/MANIFEST.md and rule on it." 1
[ "$(rc)" -eq 0 ] && ok "another type is its own count" || no "another type was refused" "(rc=$(rc))"
for n in 1 2 3; do dispatch s8 quote-check "Read /tmp/karo-check/w$n/MANIFEST.md and rule on it." 1; done  # a wave of its own: s4's three have left the window
dispatch s8 quote-check "Read /tmp/karo-check/w4/MANIFEST.md and rule on it. WAVE_OK: a seeded measurement batch" 1
[ "$(rc)" -eq 0 ] && ok "WAVE_OK with a reason passes" || no "the escape was refused" "(rc=$(rc))"
logged wave-ok && logged "a seeded measurement batch" && ok "...recorded with its reason" || no "the wave let through is not recorded"
NOW=$((NOW + 1)); jq -nc '{"session_id":"s8","cwd":$ARGS.positional[0],"tool_name":"Agent","tool_input":{"subagent_type":"quote-check","prompt":"Read /tmp/karo-check/q6/MANIFEST.md and rule on it.","description":"x"}}' --args -- "$FIX" \
  | ( cd "$FIX" && KARO_AGENT_NOW="$NOW" KARO_WAVE_UNIT=1 "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"
[ "$(rc)" -eq 0 ] && ok "a check-wave unit the Workflow guard feeds through is not counted as a hand launch" || no "a wave unit was refused as a wave" "(rc=$(rc))"
dispatch s8 quote-check "Read /tmp/karo-check/q7/MANIFEST.md and rule on it." 30
[ "$(rc)" -eq 0 ] && ok "past the window, a launch goes by hand again" || no "refused past the window" "(rc=$(rc))"

echo "-----"
if [ "$FAIL" -eq 0 ]; then echo "all agent-prefix-hook tests passed ($PASS)"; exit 0; fi
echo "SOME TESTS FAILED ($FAIL of $((PASS+FAIL)))"; exit 1
