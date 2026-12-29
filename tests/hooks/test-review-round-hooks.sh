#!/usr/bin/env bash
# Tests for the review-round guard (rust/guard, replayed through its link) - a spec-fidelity round after the first reads the diff (feature 249).
# Run: tests/hooks/test-review-round-hooks.sh   (exit 0 = all green)
# GUARD_EDIT_OK: feature 249 - a NEW guard's companion suite.
#
# Every case drives the REAL hook with a REAL payload against a fixture clone, because a grep proves a
# call site exists and not that it fires.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
source "$(dirname "${BASH_SOURCE[0]}")/under-make.sh"  # under_make: an operation that asks for make, run under one (S2159)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/review-round-hooks.sh"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
PASS=0; FAIL=0

T=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
FIX="$T/clone"; mkdir -p "$FIX/specs/open/features/301-fixture" "$FIX/specs/open/features/302-history"
git -C "$FIX" init -q 2>/dev/null
cat > "$FIX/specs/open/features/301-fixture/spec.md" <<'EOF'
# Feature 301 - fixture

## Functional requirements

**FR-001 - the first requirement.** It stands.

## Review history

(none yet)
EOF
cp "$FIX/specs/open/features/301-fixture/spec.md" "$FIX/specs/open/features/302-history/spec.md"
cat >> "$FIX/specs/open/features/302-history/spec.md" <<'EOF'
- **Round 1 (2026-09-14), `spec-fidelity`: CHANGES REQUIRED**, one item, applied: FR-001 restated.
EOF
# the session transcript path the payload carries; its subagents dir holds two spec-fidelity transcripts
TP="$T/sess.jsonl"; SUB="$T/sess/subagents"; mkdir -p "$SUB"
transcript() { # transcript <file> <prompt> <final text>
  jq -nc --arg prompt "$2" --arg final "$3" '{"type": "user", "message": {"role": "user", "content": $prompt}}, {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "tool_use", "name": "Read"}]}}, {"type": "assistant", "message": {"role": "assistant", "content": [{"type": "text", "text": $final}]}}' > "$1"
}
transcript "$SUB/agent-1.jsonl" "MODE 2 review of specs/open/features/301-fixture" "## review\n\n1. FR-001 is vague and was ruled FAITHFUL nowhere.\n\n**CHANGES REQUIRED**"
touch -d '2026-01-01' "$SUB/agent-1.jsonl"

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

agent() { # agent <subagent_type> <prompt> [transcript_path] -> the hook's stdout; rc via rc(), stderr in $T/err
  # GUARD_EDIT_OK: feature 249 - the rc goes through a file because callers capture stdout in a subshell
  jq -nc '{"session_id":"t-review-round","cwd":$ARGS.positional[2],"transcript_path":$ARGS.positional[3],"tool_name":"Agent","tool_input":{"subagent_type":$ARGS.positional[0],"prompt":$ARGS.positional[1],"description":"x"}}' --args -- "$1" "$2" "$FIX" "${3:-$TP}" \
    | ( cd "$FIX" && "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"
}
rc() { cat "$T/rc"; }
logged() { grep -rlq "\"rule\": *\"$1\"" "$GUARD_LOG_ROOT" 2>/dev/null || grep -rlq "$1" "$GUARD_LOG_ROOT" 2>/dev/null; }
state() { "$HOOK" state "$FIX" "$1"; }
prompt_of() { jq -r '.["hookSpecificOutput"]["updatedInput"]["prompt"]'; }

echo "1. what passes untouched"
# Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
out=$(printf '{"session_id":"t-review-round","tool_name":"Bash","tool_input":{"command":"make done"}}' | ( cd "$FIX" && "$HOOK" pretool 2>/dev/null )); rc=$?
[ "$rc" -eq 0 ] && [ -z "$out" ] && ok "a Bash call is ignored" || no "a Bash call was not ignored" "(rc=$rc out=${out:0:40})"
out=$(agent settlement-review "review Inashiro, see specs/open/features/301-fixture")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "another agent type is ignored" || no "settlement-review was touched"
out=$(agent spec-fidelity "MODE 4: PLAN REVIEW of specs/open/features/301-fixture - read the whole plan.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "a MODE 4 plan review passes untouched" || no "MODE 4 was touched" "(out=${out:0:60})"
logged other-mode && ok "...recorded permitted/other-mode" || no "other-mode not recorded"
[ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "...and took no snapshot" || no "MODE 4 took a snapshot" "($(state 301-fixture))"
out=$(agent spec-fidelity "MODE 1: EXCEPTION CHECK on specs/open/features/301-fixture - am I carving out a case?")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && [ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "a MODE 1 exception check passes untouched, no snapshot" || no "MODE 1 was touched or snapshotted"
out=$(agent spec-fidelity-verify "MODE 4: PLAN REVIEW of specs/open/features/301-fixture - read the whole plan.md")
[ "$(rc)" -eq 0 ] && [[ $out == *"gives no verdict on a plan review"* ]] && [ "$(printf '%s' "$out" | jq -r '.hookSpecificOutput.updatedInput.subagent_type // ""')" = spec-fidelity ] && ok "a plan review sent to the twin goes to spec-fidelity, and says so" || no "a plan review started the twin" "(${out:0:200})"
out=$(agent spec-fidelity-verify "MODE 1: EXCEPTION CHECK on specs/open/features/301-fixture - am I carving out a case?")
[ "$(rc)" -eq 0 ] && [[ $out == *"gives no verdict on an exception check"* ]] && [ "$(state 301-fixture)" = "round=0 snapshot=no" ] && ok "...as does an exception check, no snapshot taken" || no "an exception check started the twin" "(${out:0:200})"
out=$(agent spec-fidelity "MODE 2 review of specs/open/features/999-nowhere")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "a feature the clone does not hold passes untouched" || no "a missing feature was touched"
logged no-feature && ok "...recorded permitted/no-feature" || no "no-feature not recorded"

echo "2. the first dispatch takes the snapshot silently"
# Asserts LATER_ROUND_READS_DIFF.snapshot_base.
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture against request.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "the first spec review is silent" || no "the first spec review emitted something" "(out=${out:0:60})"
[ "$(state 301-fixture)" = "round=1 snapshot=yes" ] && ok "...and left a snapshot at round 1" || no "no snapshot after the first dispatch" "($(state 301-fixture))"
logged first-round && ok "...recorded permitted/first-round" || no "first-round not recorded"
[ -d "$FIX/.git/review-round/301-fixture/snapshot" ] && ok "...under the clone's .git" || no "the state is not under .git"

echo "3. the second dispatch is REWRITTEN into MODE 3 with the verdict and the diff"
# Asserts LATER_ROUND_READS_DIFF.later_round_rewritten.
# a NEWER review of another feature that only MENTIONS this one (2026-10-24: 412's round 1 named 413's directory as context,
# and 413's next round was handed 412's verdict) is never this feature's previous verdict
transcript "$SUB/agent-0.jsonl" "MODE 2 review of specs/open/features/303-other; its sibling is specs/open/features/301-fixture" "SIBLING-VERDICT for 303.\n\n**CHANGES REQUIRED**"
touch -d '2026-06-01' "$SUB/agent-0.jsonl"
printf '\n**FR-002 - the second requirement.** Added after round 1.\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
ORIG="MODE 3 round 2 of specs/open/features/301-fixture. Confirm the item; note the plan review question and any exception in plan.md; check every FR has an SC."
out=$(agent spec-fidelity "$ORIG")
[ "$(rc)" -eq 0 ] && ok "the dispatch is allowed" || no "the dispatch was refused" "(rc=$(rc))"
printf '%s' "$out" | jq empty 2>/dev/null && ok "...with valid JSON on stdout" || no "stdout is not valid JSON" "(${out:0:80})"
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
case "$P" in "MODE 3 (VERIFY) - round 2 of feature 301-fixture"*) ok "...the prompt opens with the MODE 3 preamble naming round 2";; *) no "the preamble is missing or names the wrong round" "(${P:0:80})";; esac
seen P -q '^+\*\*FR-002' && ok "...carrying the diff of the change" || no "the diff does not show FR-002 added"
seen P -q 'FR-001 is vague' && ok "...and the previous verdict verbatim from the transcript" || no "the previous verdict is not in the preamble"
seen P -q 'SIBLING-VERDICT' && no "a sibling feature's review was taken as this feature's verdict" || ok "...never a newer review of another feature that only mentions it"
seen P -q 'VERBATIM from the reviewer' && ok "...marked as the reviewer's own words" || no "the verdict is not marked verbatim"
tail_ok=$(case "$P" in *"=== The session's prompt follows ==="$'\n'"$ORIG") echo yes ;; *) echo no ;; esac)
[ "$tail_ok" = yes ] && ok "...and ends with the session's prompt unchanged" || no "the session's prompt was altered or lost"
seen out -q '"additionalContext"' && ok "...with a context line saying so" || no "no additionalContext on the rewrite"
logged mode-3-preamble && ok "...recorded rewrote/mode-3-preamble" || no "mode-3-preamble not recorded"
[ "$(state 301-fixture)" = "round=2 snapshot=yes" ] && ok "...state advanced to round 2" || no "state did not advance" "($(state 301-fixture))"
seen P -q 'plan review' && ok "the MODE 3 prompt that mentions plan review, exception and plan.md was still rewritten (round 2's own shape)" || no "the mention-words case did not carry through"

echo "4. the snapshot advances: a third dispatch diffs against the second, not the first"
# Asserts LATER_ROUND_READS_DIFF.snapshot_base.
printf '\n**FR-003 - the third.**\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 3 round 3 of specs/open/features/301-fixture")
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
seen P -q '^+\*\*FR-003' && ok "the third dispatch shows FR-003" || no "FR-003 missing from the diff"
seen P -q '^+\*\*FR-002' && no "FR-002 is still in the diff - the snapshot did not advance" || ok "...and not FR-002: the snapshot advanced"
[ "$(state 301-fixture)" = "round=3 snapshot=yes" ] && ok "...round 3" || no "round did not advance to 3" "($(state 301-fixture))"

echo "5. a recovered FAITHFUL starts a new pass at round 1"
# Asserts LATER_ROUND_READS_DIFF.pass_restarted.
transcript "$SUB/agent-2.jsonl" "MODE 3 round 3 of specs/open/features/301-fixture" "Items confirmed; CHANGES REQUIRED nowhere remains.\n\n## FAITHFUL\n\nAside: none."
printf '\n**FR-004 - an amendment after acceptance.**\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 3 amendment review of specs/open/features/301-fixture")
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
case "$P" in "MODE 3 (VERIFY) - round 1 of feature 301-fixture"*) ok "the round restarts at 1 after a FAITHFUL" ;; *) no "the round did not restart" "(${P:0:70})";; esac
seen P -q 'NEW PASS' && ok "...and the preamble says it is a new pass" || no "no new-pass line"
seen P -q 'Aside: none' && ok "...with the FAITHFUL verdict verbatim (the last verdict word decides)" || no "the FAITHFUL transcript was not the one recovered"
# GUARD_EDIT_OK: feature 250 D20 - the explicit verdict line wins over a later mention of another verdict word
V=$("$HOOK" verdict-of "$(printf '%b' '**Verdict: CHANGES REQUIRED.** Three items.\n\nThat line does not contain "FAITHFUL", so the gate refuses.')")
[ "$V" = "CHANGES REQUIRED" ] && ok "an explicit Verdict line wins over a later mention of FAITHFUL" || no "the verdict was misread" "(got $V)"

echo "6. no transcript answers: the Review history is the fallback, marked as the session's summary"
# Asserts LATER_ROUND_READS_DIFF.verdict_recovered.
agent spec-fidelity "MODE 2 review of specs/open/features/302-history" "$T/other.jsonl" >/dev/null   # first sight, with history
logged history-without-snapshot && ok "a spec with history and no snapshot is told (reminded/history-without-snapshot)" || no "history-without-snapshot not recorded"
out=$(agent spec-fidelity "MODE 2 review of specs/open/features/302-history" "$T/other.jsonl")
seen out -q 'no earlier' && no "the second dispatch still says no snapshot" || ok "...once only: the snapshot now exists"
printf '\nmore\n' >> "$FIX/specs/open/features/302-history/spec.md"
out=$(agent spec-fidelity "MODE 3 round 2 of specs/open/features/302-history" "$T/other.jsonl")
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
seen P -q "as the SESSION recorded it" && ok "the fallback is marked as the session's summary" || no "the fallback is not marked" "(${P:0:200})"
seen P -q 'FR-001 restated' && ok "...and carries the history entry" || no "the history entry is missing"

echo "7. the first dispatch on a spec WITH history carries the context line"
# Asserts LATER_ROUND_READS_DIFF.snapshot_base.
out=$(agent spec-fidelity "MODE 2 review of specs/open/features/302-history" "$T/third.jsonl")
rm -rf "$FIX/.git/review-round/302-history"
out=$(agent spec-fidelity "MODE 2 review of specs/open/features/302-history" "$T/third.jsonl")
seen out -q 'no earlier snapshot' && ok "...the line names the missing snapshot" || no "the context line is missing" "(${out:0:80})"
seen out -q '"updatedInput"' && no "the history-without-snapshot case rewrote the prompt" || ok "...and does not rewrite"

echo "8. the escape"
# Asserts LATER_ROUND_READS_DIFF.full_read_escapes.
out=$(agent spec-fidelity 'MODE 3 of specs/open/features/301-fixture REVIEW_ROUND_OK="the spec was restructured, read it whole"')
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "REVIEW_ROUND_OK with a reason passes the dispatch untouched" || no "the escape did not pass untouched" "(rc=$(rc) out=${out:0:60})"
logged review-round-ok && ok "...recorded escaped/review-round-ok" || no "the escape was not recorded"
printf '\n**FR-005**\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
seen P -q '^+\*\*FR-004' && no "the escape did not refresh the snapshot" || ok "...and refreshed the snapshot (FR-004 no longer in the next diff)"
out=$(agent spec-fidelity 'MODE 3 of specs/open/features/301-fixture REVIEW_ROUND_OK')
[ "$(rc)" -ne 0 ] && ok "a bare REVIEW_ROUND_OK is refused" || no "a bare token was allowed"
grep -q 'no reason' "$T/err" && ok "...saying it needs a reason" || no "the refusal does not ask for a reason"
logged REVIEW_ROUND_OK-no-reason && ok "...recorded blocked/REVIEW_ROUND_OK-no-reason" || no "the no-reason refusal was not recorded"

# GUARD_EDIT_OK: feature 251 - two new cases for the routing the guard gained (a rewritten round goes to the
# medium-effort twin; a hand dispatch of the twin is a round of the same review); no existing case changes.
echo "9. a rewritten round is ROUTED to spec-fidelity-verify, and a hand dispatch of the twin is the same review"
# Asserts LATER_ROUND_READS_DIFF.routed_to_verify.
type_of() { jq -r '.hookSpecificOutput.updatedInput.subagent_type // ""'; }
printf '\n**FR-006**\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(printf '%s' "$out" | type_of 2>/dev/null)" = "spec-fidelity-verify" ] && ok "a rewritten spec-fidelity round carries the twin's subagent_type" || no "the rewrite did not route to the twin" "(${out:0:120})"
printf '%s' "$out" | jq -e '.hookSpecificOutput.updatedInput.description == "x"' >/dev/null && ok "...with every other field of the dispatch kept" || no "the rewrite dropped a field of the dispatch"
seen out -q 'ROUTED to' && ok "...and the context line says it was routed" || no "the context line does not mention the routing"
printf '\n**FR-007**\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity-verify "Round N of specs/open/features/301-fixture, dispatched by hand")
P=$(printf '%s' "$out" | prompt_of 2>/dev/null)
seen P -q '^+\*\*FR-007' && ok "a HAND dispatch of the twin gets the preamble and the diff" || no "the twin's own dispatch was not rewritten" "(${out:0:120})"
seen P -q '^+\*\*FR-006' && no "the twin's diff reaches back past the previous round" || ok "...diffed against the previous round's snapshot"
[ "$(printf '%s' "$out" | type_of 2>/dev/null)" = "spec-fidelity-verify" ] && ok "...and stays the twin" || no "the twin's type was changed"
grep -q 'FR-007' "$FIX/.git/review-round/301-fixture/snapshot/spec.md" && ok "...and the snapshot was refreshed, so the round after it has something to diff against" || no "the twin's dispatch did not refresh the snapshot"
out=$(agent settlement-review "look at specs/open/features/301-fixture")
[ -z "$out" ] && ok "any other agent still passes untouched" || no "an unrelated agent was rewritten"

# GUARD_EDIT_OK: feature 253 - new cases for the operation the guard gained (the old value is looked for before
# a later round is spent); no existing case changes.
echo "10. a criterion left behind its rewritten requirement: the round is refused before it is spent; a dropped word alone is told"
# Asserts LATER_ROUND_READS_DIFF.spent_when_sent.
# Asserts STALE_TERMS_SEARCHED.searched_before_sent.
# Asserts STALE_TERMS_SEARCHED.reason_passes.
# GUARD_EDIT_OK: feature 253 - the fixture spec ends in its Review history, which the search rightly skips, so
# the new lines open a section of their own.
printf '\n## More requirements\n\n| `gizmo` | sonnet | high |\n\n**FR-009** `gizmo` runs on Sonnet at high effort.\n\n**SC-009** (FR-009) a run at high effort is seen.\n' >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(rc)" -eq 0 ] && ok "lines only ADDED carry no old value: the round goes through (and the snapshot now holds them)" || no "an append was refused" "(rc=$(rc))"
sed -i 's/| `gizmo` | sonnet | high |/| `gizmo` | opus | high |/' "$FIX/specs/open/features/301-fixture/spec.md"
# GUARD_EDIT_OK: S1430 - a dropped word alone no longer refuses, so this case tells it and the refusal's own case is a criterion
# A builder's tree asks develop's kept gate, which may be older than the guard here, so a stand-in gives the search's answers: the number
# of candidates and of criteria, then the list. The search's own tests hold that it prints them so (stale_terms/tests.rs).
answers() { mkdir -p "$T/$1/tool"; printf '#!/bin/bash\nprintf "%%s\\n" "%s" "%s"\n' "$2" "$3" | tee "$T/$1/tool/karo-gate" > "$T/$1/tool/karo-gate-rest"; chmod +x "$T/$1/tool/"*; }
answers told "1 0" "spec.md:9 gizmo still with sonnet"
answers held "1 1" "spec.md:11 SC-009 cites FR-009"
out=$(KARO_GATE_TARGET="$T/told" KARO_GATE_CARGO=/bin/false agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
said=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.additionalContext')
[ "$(rc)" -eq 0 ] && [[ $said == *"has 1 line(s) that may still carry an old value"*"make stale-terms F=301 AGAINST="* ]] && ok "the table moved to opus and FR-009 still says Sonnet: the round goes out and is told" || no "a dropped word was not told" "(rc=$(rc) ${said:0:200})"
logged mode-3-preamble-stale-told && ok "...recorded under a word of its own" || no "the told round was not recorded"
sed -i 's/runs on Sonnet at high effort/runs on Opus at low effort/' "$FIX/specs/open/features/301-fixture/spec.md"
before=$(state 301-fixture)
out=$(KARO_GATE_TARGET="$T/held" KARO_GATE_CARGO=/bin/false agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(rc)" -eq 2 ] && [ -z "$out" ] && ok "FR-009 is rewritten and SC-009 still says high effort: the dispatch is REFUSED" || no "a criterion left behind was dispatched to a reviewer" "(rc=$(rc))"
grep -q 'spec.md:[0-9]' "$T/err" && grep -q 'SC-009' "$T/err" && grep -q 'FR-009' "$T/err" && ok "...naming the line, the criterion and the requirement" || no "the refusal does not name the candidate"
grep -q 'STALE_TERMS_OK' "$T/err" && grep -q 'then dispatch again' "$T/err" && ok "...and both ways on" || no "the refusal does not say what to do"
[ "$(state 301-fixture)" = "$before" ] && grep -q 'Sonnet at high' "$FIX/.git/review-round/301-fixture/snapshot/spec.md" && ok "...with no round counted and the snapshot unmoved" || no "a refused dispatch moved the state"
logged stale-terms && ok "...recorded blocked/stale-terms" || no "stale-terms not recorded"
out=$(agent spec-fidelity 'MODE 3 of specs/open/features/301-fixture STALE_TERMS_OK')
[ "$(rc)" -eq 2 ] && ok "a bare STALE_TERMS_OK is refused" || no "a bare token was allowed"
out=$(agent spec-fidelity 'MODE 3 of specs/open/features/301-fixture STALE_TERMS_OK="SC-009 measures the proposal, not the landing"')
[ "$(rc)" -eq 0 ] && [ "$(printf '%s' "$out" | type_of 2>/dev/null)" = "spec-fidelity-verify" ] && ok "with a reason the round is rewritten and routed as ever" || no "the escape did not pass" "(rc=$(rc))"
logged mode-3-preamble-stale-ok && ok "...and the escape is recorded with its reason" || no "the escape was not recorded"
out=$(agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(rc)" -eq 0 ] && ok "the next round, with nothing replaced since, is untouched by the search" || no "a clean round was refused" "(rc=$(rc))"

# GUARD_EDIT_OK: 526 T57 - a new case for the notice the guard gained (a search that did not run is said)
echo "11. the search itself fails: the round goes out, and its dispatch says it was not searched"
# Asserts STALE_TERMS_SEARCHED.searched_before_sent.
# the real launcher runs the build it finds under KARO_GATE_TARGET, so one that refuses its arguments stands in for the gate
mkdir -p "$T/broken/tool"
printf '#!/bin/bash\necho "stale-terms: usage" >&2\nexit 2\n' | tee "$T/broken/tool/karo-gate" > "$T/broken/tool/karo-gate-rest"
chmod +x "$T/broken/tool/"*
out=$(KARO_GATE_TARGET="$T/broken" KARO_GATE_CARGO=/bin/false agent spec-fidelity "MODE 3 of specs/open/features/301-fixture")
[ "$(rc)" -eq 0 ] && [ "$(printf '%s' "$out" | type_of 2>/dev/null)" = "spec-fidelity-verify" ] && ok "the round is rewritten and routed as ever" || no "a failed search held the round" "(rc=$(rc))"
said=$(printf '%s' "$out" | jq -r '.hookSpecificOutput.additionalContext')
[[ $said == *"NOT searched"*"exit 2: stale-terms: usage"*"make stale-terms F=301 AGAINST="* ]] && ok "...told that it was not searched, why, and the command by hand" || no "the failed search went out unsaid" "(${said:0:200})"
logged mode-3-preamble-unsearched && ok "...and recorded under a word of its own" || no "the unsearched round was not recorded"

# GUARD_EDIT_OK: feature 266 - a new case for the rule the guard gained (a NOT-REVIEWABLE first reading is not a round)
echo "8. a first reading that came back NOT-REVIEWABLE: the next dispatch is a first reading, not a later round"
# Asserts LATER_ROUND_READS_DIFF.pass_restarted.
mkdir -p "$FIX/specs/open/features/302-fixture"
printf '# Feature 302\n\n**FR-001 - one requirement.**\n' > "$FIX/specs/open/features/302-fixture/spec.md"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/302-fixture against request.md")
[ "$(state 302-fixture)" = "round=1 snapshot=yes" ] && ok "the first dispatch took the snapshot at round 1" || no "no first snapshot" "($(state 302-fixture))"
transcript "$SUB/agent-9.jsonl" "MODE 2 review of specs/open/features/302-fixture" "Two figures carry no label, so I read no substance.\n\n**Verdict: NOT-REVIEWABLE.**"
printf '\n**FR-001 - one requirement, labeled.**\n' >> "$FIX/specs/open/features/302-fixture/spec.md"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/302-fixture against request.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "...the next dispatch passes through untouched, a first reading" || no "it was rewritten into a later round" "(out=${out:0:60})"
[ "$(state 302-fixture)" = "round=1 snapshot=yes" ] && ok "...still round 1" || no "a round was counted" "($(state 302-fixture))"
logged first-reading-after-not-reviewable && ok "...recorded permitted/first-reading-after-not-reviewable" || no "the rule was not recorded"

# GUARD_EDIT_OK: feature 295 item 2 - the session's own MODE line decides; the 2026-09-30 exception check, replayed
echo "9. an exception check named on the dispatch's MODE line passes untouched, even with a snapshot (feature 295)"
# Asserts LATER_ROUND_READS_DIFF.mode_told_apart.
B9=$(state 301-fixture)
out=$(agent spec-fidelity "MODE: a proposed EXCEPTION during implementation (docs/process/feature-work/part-1.md), feature 301 (specs/open/features/301-fixture/). Rule on it: FAITHFUL or NOT FAITHFUL.")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "the 2026-09-30 exception shape passes untouched (not rewritten, not routed)" || no "the exception check was rewritten" "(out=${out:0:60})"
[ "$(state 301-fixture)" = "$B9" ] && ok "...and the review's round and snapshot are unchanged" || no "the exception check moved the round" "($(state 301-fixture))"
out=$(agent spec-fidelity "MODE - plan decisions for specs/open/features/301-fixture, read plan.md")
[ "$(rc)" -eq 0 ] && [ -z "$out" ] && ok "a MODE line naming a plan review passes untouched" || no "the mode-line plan review was rewritten"
OTHER9=$(grep -rl '"rule": *"other-mode"' "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)
out=$(agent spec-fidelity "MODE 3 round 2 of specs/open/features/301-fixture.
MODE: the earlier exception was ruled FAITHFUL; confirm the items.")
[ "$(grep -rl '"rule": *"other-mode"' "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)" = "$OTHER9" ] && ok "MODE 2/3 anywhere still wins over a MODE line naming an exception" || no "MODE 3 lost to the mode line"

# GUARD_EDIT_OK: feature 379 amendment 2 (the GM 2026-10-10) - past five rounds a spec review goes to the round arbiter, not the GM
echo "10. a spec review's sixth round waits for the round arbiter (feature 379, FR-007)"
# Asserts LATER_ROUND_READS_DIFF.pass_restarted.
mkdir -p "$FIX/.tooling"; printf '{"feature_directory": "specs/open/features/301-fixture"}' > "$FIX/.tooling/feature.json"
SR="$FIX/.git/review-round/301-fixture/round"
transcript "$SUB/agent-10.jsonl" "MODE 3 of specs/open/features/301-fixture" "## round\n\n1. still vague.\n\n**CHANGES REQUIRED**"
touch -d '2030-01-01' "$SUB/agent-10.jsonl"
echo 5 > "$SR"; echo 1 > "$FIX/.git/review-round/301-fixture/pass"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the next round")
[ "$(rc)" -eq 2 ] && grep -q "make arbiter-bundle" "$T/err" && grep -q "round 6" "$T/err" && ok "round 6 is refused, naming the arbiter bundle" || no "round 6 was not held" "(rc=$(rc)) $(head -c 200 "$T/err")"
[ "$(cat "$SR")" = 5 ] && ok "...spending nothing (the round stays 5)" || no "the held round was counted" "($(cat "$SR"))"
logged spec-round-cap && ok "...recorded blocked/spec-round-cap" || no "spec-round-cap not recorded"
grep -q 'round:spec-fidelity|301-fixture#1@6' "$FIX/.git/arbiter-owed.json" && ok "...and the trigger is owed" || no "no owed trigger"
printf '%s\n' '{"trigger": "round:spec-fidelity|301-fixture#1@6", "kind": "round", "ruling": "continue", "why": "w", "utc": "t"}' > "$FIX/specs/open/features/301-fixture/arbiter.jsonl"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the next round")
[ "$(rc)" -eq 0 ] && [ "$(cat "$SR")" = 6 ] && ok "a continue ruling lets exactly round 6 through" || no "continue did not lift the cap" "(rc=$(rc) round=$(cat "$SR"))"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the next round")
[ "$(rc)" -eq 2 ] && [ "$(cat "$SR")" = 6 ] && ok "...and round 7 waits for its own ruling" || no "round 7 passed on round 6's ruling" "(rc=$(rc))"
out=$(agent spec-fidelity 'MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture. ARBITER_OK="the arbiter bundle cannot be built in this fixture"')
[ "$(rc)" -eq 0 ] && [ "$(cat "$SR")" = 7 ] && ok "ARBITER_OK with a reason passes, recorded" || no "the escape did not pass" "(rc=$(rc))"
printf '%s\n' '{"trigger": "round:spec-fidelity|301-fixture#1@8", "kind": "round", "ruling": "accept", "why": "w", "utc": "t"}' >> "$FIX/specs/open/features/301-fixture/arbiter.jsonl"
# an accept ACCEPTS the spec, as FAITHFUL does: the next dispatch is an amendment's new pass, from round 1 (plan review round 2)
echo "amended after the ruling" >> "$FIX/specs/open/features/301-fixture/spec.md"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the amendment")
[ "$(rc)" -eq 0 ] && [ "$(cat "$SR")" = 1 ] && [ "$(cat "$FIX/.git/review-round/301-fixture/pass")" = 2 ] && ok "after the arbiter's accept the amendment starts pass 2 at round 1" || no "the amendment did not start a new pass" "(rc=$(rc) round=$(cat "$SR")) $(head -c 200 "$T/err")"
# rulings are PER PASS - pass 1's accept neither closes nor lifts pass 2's cap
echo 5 > "$SR"
out=$(agent spec-fidelity "MODE 2: SPECIFICATION REVIEW of specs/open/features/301-fixture, the amendment's sixth round")
[ "$(rc)" -eq 2 ] && grep -q "make arbiter-bundle" "$T/err" && grep -q 'round:spec-fidelity|301-fixture#2@6' "$FIX/.git/arbiter-owed.json" && ok "a later pass's sixth round owes its own ruling (pass 1's accept does not carry over)" || no "pass 1's ruling carried over" "(rc=$(rc)) $(head -c 200 "$T/err")"
# a REVIEW_ROUND_OK full re-read after a FAITHFUL round is an amendment's round 1 too (feature 379 amendment 3's own first round
# counted as round 4 of the finished pass)
transcript "$SUB/agent-11.jsonl" "MODE 3 of specs/open/features/301-fixture" "## round\n\nall resolved.\n\n**FAITHFUL**"
touch -d '2031-01-01' "$SUB/agent-11.jsonl"; echo 3 > "$SR"
out=$(agent spec-fidelity 'MODE 2 of specs/open/features/301-fixture REVIEW_ROUND_OK="an amendment adds requirements - read them whole"')
[ "$(rc)" -eq 0 ] && [ "$(cat "$SR")" = 1 ] && [ "$(cat "$FIX/.git/review-round/301-fixture/pass")" = 3 ] && ok "a full re-read after FAITHFUL starts a new pass at round 1" || no "the escape kept the old round" "(round=$(cat "$SR") pass=$(cat "$FIX/.git/review-round/301-fixture/pass"))"


# GUARD_EDIT_OK: feature 449 T045 - moved from tests/tooling/test_plan_round_cap.py, driving the real hm_arbiter.py and plan_gate.py
echo "11. a plan review's round after two that blocked waits for the round arbiter"
PC="$T/plan-clone"; mkdir -p "$PC/specs/open/features/385-x" "$PC/.tooling"; git -C "$PC" init -q 2>/dev/null
printf -- '- [ ] T14 the work\n' > "$PC/specs/open/features/385-x/tasks.md" && task_files "$PC/specs/open/features/385-x"
printf '{"feature_directory": "specs/open/features/385-x"}' > "$PC/.tooling/feature.json"
mkdir -p "$PC/.git/karo-plan-reviews"
planned() { jq -nc '{"block_reviews": [range($ARGS.positional[0]|tonumber) | {"verdict": "BLOCKED", "blocks": ["### T14 Decisions"]}]}' --args -- "$1" > "$PC/.git/karo-plan-reviews/385-x.json"; }
pagent() { jq -nc '{"session_id":"t-rr-plan","cwd":$ARGS.positional[1],"tool_name":"Agent","tool_input":{"subagent_type":"spec-fidelity","prompt":$ARGS.positional[0]}}' --args -- "$1" "$PC" | ( cd "$PC" && "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"; }
planned 1; out=$(pagent "MODE 4: PLAN REVIEW of 2 block(s)")
[ "$(rc)" -eq 0 ] && ok "round 2 passes" || no "round 2 was held" "(rc=$(rc))"
planned 2; out=$(pagent "MODE 4: PLAN REVIEW of 2 block(s)")
[ "$(rc)" -eq 2 ] && grep -q "BLOCKED: round 3 of T14's plan review" "$T/err" && grep -q 'round:spec-fidelity|plan:385-x#T14@3' "$PC/.git/arbiter-owed.json" && ok "round 3 is refused and its trigger owed" || no "round 3 was not held" "(rc=$(rc)) $(head -2 "$T/err")"
out=$(pagent 'MODE 4: PLAN REVIEW ARBITER_OK="the arbiter ruled in the session"')
[ "$(rc)" -eq 0 ] && ok "ARBITER_OK with a reason passes" || no "the escape was refused" "(rc=$(rc))"
printf '%s\n' '{"trigger": "round:spec-fidelity|plan:385-x#T14@3", "kind": "round", "ruling": "continue", "why": "converging", "utc": "t"}' > "$PC/specs/open/features/385-x/arbiter.jsonl"
out=$(pagent "MODE 4: PLAN REVIEW of 2 block(s)")
[ "$(rc)" -eq 0 ] && ok "a continue lifts the cap by one round" || no "the continue did not lift it" "(rc=$(rc))"
# a section put back to a text already judged goes to the arbiter whatever was ruled on it (S132)
# Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
jq -nc '{"block_reviews": [("a", "b", "a") | {"verdict": "CLEAR", "blocks": ["### T14 Decisions"], "text_sha256": .}]}' > "$PC/.git/karo-plan-reviews/385-x.json"
out=$(pagent "MODE 4: PLAN REVIEW of 2 block(s)")
[ "$(rc)" -eq 2 ] && grep -q "BLOCKED: round 4 of T14's plan review, its text back to one an earlier round judged" "$T/err" && ok "round 4 of a section put back to a judged text is refused" || no "round 4 of a section put back was not held" "(rc=$(rc)) $(head -2 "$T/err")"
planned 4
rm "$PC/.tooling/feature.json"; out=$(pagent "MODE 4: PLAN REVIEW of 2 block(s)")
[ "$(rc)" -eq 0 ] && ok "no active task: nothing to count" || no "held with no active task" "(rc=$(rc))"

# 451 T240: 449 T432's sequence through the REAL recorder - `make decide`'s section review records by TASK=, which wrote no
# block_reviews row for a BLOCKED verdict, so two BLOCKED rounds counted none and the third dispatch went unheld
echo "12. a section review's two BLOCKED verdicts, recorded by the plan tool, hold its third dispatch"
GATE="$HERE/../../scripts/gates/karo-gate.sh"
SC="$T/section-clone"; mkdir -p "$SC/specs/open/features/386-y" "$SC/specs/open/features/387-z" "$SC/.tooling"; git -C "$SC" init -q 2>/dev/null
printf '# plan\n\n## T14 the toe\n\n- the wet toe on the fan (GUESS)\n\n## T15 the wells\n\n- a well\n' > "$SC/specs/open/features/386-y/plan.md"
printf -- '- [ ] T14 the toe\n- [ ] T15 the wells\n' > "$SC/specs/open/features/386-y/tasks.md" && task_files "$SC/specs/open/features/386-y"
printf '\n### T14 the toe\n\n- the wet toe on the fan (GUESS)\n' >> "$SC/specs/open/features/386-y/tasks/F386.T14.md" # a task's section stands in its own file
printf -- '- [ ] T01 elsewhere\n' > "$SC/specs/open/features/387-z/tasks.md" && task_files "$SC/specs/open/features/387-z"
printf '{"feature_directory": "specs/open/features/386-y"}' > "$SC/.tooling/feature.json"
printf '{"feature": "386-y", "task": "T14"}' > "$SC/.git/active-task"
SECTION="MODE 4: PLAN REVIEW of one task's section - feature 386-y, task T14 (a decision preflight, feature 375 FR-003a), on its bundle: read $T/plan-386-y-T14/MANIFEST.md and the files beside it, and nothing in the repository."
sagent() { jq -nc '{"session_id":"t-rr-section","cwd":$ARGS.positional[1],"tool_name":"Agent","tool_input":{"subagent_type":"spec-fidelity","prompt":$ARGS.positional[0]}}' --args -- "$1" "$SC" | ( cd "$SC" && "$HOOK" pretool 2>"$T/err" ); echo $? > "$T/rc"; }
blocked_verdict() { # what the reviewer records: the section's digest, a NOT LEGITIMATE narrowing ($1 its id)
  sha=$( cd "$SC" && "$GATE" plan section-sha 386-y T14 | tr -d '[:space:]' )
  jq -nc --arg sha "$sha" --arg id "$1" '{"section_sha256": $sha, "decisions": [{"id": $id, "summary": "the toe left unmeasured", "class": "narrowing", "ruling": "NOT LEGITIMATE", "asks_more": true, "why": "w"}]}' > "$T/verdict.json"
  ( cd "$SC" && under_make "$GATE" plan record-task 386-y T14 "$T/verdict.json" --as spec-fidelity ) >/dev/null 2>"$T/rec-err" || no "the plan tool refused the verdict" "$(head -c 200 "$T/rec-err")"
}
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "round 1 is dispatched" || no "round 1 was held" "(rc=$(rc))"
blocked_verdict D1
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "round 2 is dispatched (round 1 BLOCKED)" || no "round 2 was held" "(rc=$(rc))"
# ...a NOT-REVIEWABLE return records nothing, and is no round (ask:449-T432-plan-round3)
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "a dispatch after a return that recorded nothing is still round 2" || no "an unrecorded return was counted" "(rc=$(rc))"
blocked_verdict D2
sagent "$SECTION"
[ "$(rc)" -eq 2 ] && grep -q "BLOCKED: round 3 of T14's plan review" "$T/err" && grep -q 'make arbiter-bundle TRIGGER="round:spec-fidelity|plan:386-y#T14@3' "$T/err" && grep -q 'round:spec-fidelity|plan:386-y#T14@3' "$SC/.git/arbiter-owed.json" && ok "the third dispatch is refused, naming make arbiter-bundle and its trigger" || no "the third section round was not held" "(rc=$(rc)) $(head -3 "$T/err")"
# the subject is the task the dispatch reviews, whatever the active task names (a coordinating session's dispatch, 451 T227's kind)
printf '{"feature_directory": "specs/open/features/387-z"}' > "$SC/.tooling/feature.json"; printf '{"feature": "387-z", "task": "T01"}' > "$SC/.git/active-task"
sagent "$SECTION"
[ "$(rc)" -eq 2 ] && grep -q 'plan:386-y#T14@3' "$T/err" && ok "...held under another active feature, keyed by the section it names" || no "the held round followed the active task" "(rc=$(rc)) $(head -2 "$T/err")"
DELTA="MODE 4: PLAN REVIEW of 1 changed block(s) of feature 386-y's plan (feature 375 FR-043), on their bundle: read $T/plan-386-y-blocks-T14-0123abcd/MANIFEST.md and the files beside it, and nothing in the repository."
sagent "$DELTA"
[ "$(rc)" -eq 2 ] && grep -q 'plan:386-y#T14@3' "$T/err" && ok "...and a block review of its blocks, keyed by the feature and tasks its bundle names" || no "the block review's round followed the active task" "(rc=$(rc)) $(head -2 "$T/err")"
printf '%s\n' '{"trigger": "round:spec-fidelity|plan:386-y#T14@3", "kind": "round", "ruling": "continue", "why": "converging", "utc": "t"}' > "$SC/specs/open/features/386-y/arbiter.jsonl"
sagent "$SECTION"; [ "$(rc)" -eq 0 ] && ok "the arbiter's continue releases round 3" || no "the ruling did not release it" "(rc=$(rc)) $(head -2 "$T/err")"
# the review of a process rule alone is held by its own rounds, under a trigger that the ruling above does not lift (S2017)
# Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.round_capped.
RREC="$SC/.git/karo-plan-reviews/386-y.json"
jq -c '.rule_rounds = [("a", "b") | {"task": "T14", "by": "spec-fidelity", "answers_sha256": ., "blocked": ["Reasons"], "alone": true}]' "$RREC" > "$T/rrec" && cp "$T/rrec" "$RREC"
sagent "${SECTION/a decision preflight, feature 375 FR-003a/its process rule alone, 529 FR-010}"
[ "$(rc)" -eq 2 ] && grep -q "BLOCKED: round 3 of the review of T14's process rule" "$T/err" && grep -q 'plan:386-y#T14-rule@3' "$T/err" && ok "the third review of a rule alone is refused, under its own trigger" || no "the third review of a rule alone was not held" "(rc=$(rc)) $(head -2 "$T/err")"

echo
echo "test-review-round-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
