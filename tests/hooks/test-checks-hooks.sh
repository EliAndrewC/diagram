#!/usr/bin/env bash
# Tests for checks-hooks.sh with the two guards that read its state - decide, then freeze (feature 375, FR-003(b)(c)).
# Run: make hooks-test SUITE=checks-hooks   (exit 0 = all green)
# GUARD_EDIT_OK: feature 375 - a NEW hook's companion suite.
#
# The whole round through the REAL hooks, in a throwaway clone: a quote-check dispatched on 0105 (checks-hooks.sh pretool records
# it), launched (checks-hooks.sh launched pairs the agent id), an Edit to 0105 refused while it runs (record-edit-hooks.sh), the
# same check refused again while it runs, the return (checks-hooks.sh returned keeps its EDIT block), the proposed edit
# admitted and another refused, `make apply-edits` admitted only for the round's reply.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
source "$(dirname "${BASH_SOURCE[0]}")/under-make.sh"  # under_make: an operation that asks for make, run under one (S2159)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
H="$HERE"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
T=$(mktemp -d); trap 'rm -rf "$GUARD_LOG_ROOT" "$T"' EXIT
export KARO_RECORD_PLACES_DIR="$T/places"  # its own turns, never the machine's (511 T04)
PASS=0; FAIL=0
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

C="$T/clone"
git init -q "$C"
mkdir -p "$C/.tooling" "$C/research/questions" "$T/b"
printf '{"feature_directory": "specs/open/features/999-x"}\n' > "$C/.tooling/feature.json"
PAGE="$C/research/questions/0105-baths-furo.drawing.html"
printf '<p>about 10 by 8 ft</p>\n' > "$PAGE"
printf 'owed-checks: quote-check\nunit: quote-check:0105.drawing#bath abc\n' > "$T/b/MANIFEST.md"
REPLY="$T/reply.txt"
printf 'quote-check: 0105 - 1\n\nEDIT research/questions/0105-baths-furo.drawing.html\n<<<\nabout 10 by 8 ft\n===\nabout 10 by 8 feet\n>>>\n' > "$REPLY"

agent() { # agent <tool_use_id> -> the PreToolUse payload of a quote-check on the bundle
  python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":sys.argv[2],"tool_input":{"subagent_type":"quote-check","prompt":"Read "+sys.argv[3]}}))' "$C" "$1" "$T/b/MANIFEST.md"
}
edit() { # edit <old> <new> -> rc of record-edit-hooks.sh pretool
  python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Edit","tool_input":{"file_path":sys.argv[2],"old_string":sys.argv[3],"new_string":sys.argv[4]}}))' "$C" "$PAGE" "$1" "$2" \
    | "$H/record-edit-hooks.sh" pretool >/dev/null 2>"$T/err"
}
bash_call() { python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Bash","tool_input":{"command":sys.argv[2]}}))' "$C" "$1" \
    | "$H/record-edit-hooks.sh" pretool-bash >/dev/null 2>"$T/err"; }

echo "checks-hooks:"
# --- a page's round: frozen, its own edits alone, no check twice
# Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen.
# Asserts CHECKS_DECIDE_THEN_FREEZE.round_edits_alone.
# Asserts CHECKS_DECIDE_THEN_FREEZE.round_not_resent.
agent t1 | "$H/checks-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 0 ] && ok "the first quote-check on 0105 is dispatched" || no "first dispatch" "rc=$rc $(cat "$T/err")"
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t1","tool_input":{},"tool_response":{"status":"async_launched","agentId":"ag1"}}))' "$C" | "$H/checks-hooks.sh" launched; rc=$?
[ "$rc" = 0 ] && ok "its launch is recorded, exit 0" || no "launched" "rc=$rc"
edit "about 10 by 8 ft" "about 10 by 8 feet"; rc=$?
[ "$rc" = 2 ] && grep -q "frozen while its checks run" "$T/err" && ok "IT FIRES: an Edit to 0105 while its check runs is refused" || no "the frozen edit went through" "rc=$rc"
agent t2 | "$H/checks-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "already in q:0105's round" "$T/err" && ok "IT FIRES: the same check re-dispatched while it runs is refused" || no "re-dispatch allowed" "rc=$rc"
bash_call "make apply-edits FROM=$REPLY"; rc=$?
[ "$rc" = 2 ] && ok "IT FIRES: make apply-edits while the check runs is refused" || no "apply-edits allowed while running" "rc=$rc"
bash_call "R=$REPLY; make apply-edits FROM=\$R"; rc=$?
[ "$rc" = 2 ] && grep -q "frozen while its checks run" "$T/err" && ok "IT FIRES: the same reply named through a variable is refused" || no "a reply named through a variable went in" "rc=$rc"
bash_call "make apply-edits FROM=\$(ls)"; rc=$?
[ "$rc" = 2 ] && grep -q "cannot be read before this command runs" "$T/err" && ok "IT FIRES: a reply that cannot be read is refused while a round is open" || no "an unread reply went in" "rc=$rc"
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"agent_id":"ag1","agent_type":"quote-check","last_assistant_message":open(sys.argv[2]).read()}))' "$C" "$REPLY" | "$H/checks-hooks.sh" returned
edit "about 10 by 8 ft" "about 10 by 8 feet"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: the returned check's own edit goes in" || no "the proposed edit was refused" "rc=$rc $(cat "$T/err")"
edit "about 10 by 8 ft" "about 12 by 9 ft"; rc=$?
[ "$rc" = 2 ] && grep -q "none of the 1 edit(s) they proposed" "$T/err" && ok "IT FIRES: another replacement at the proposed place is refused" || no "a different edit went through" "rc=$rc"
bash_call "make apply-edits FROM=$REPLY"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: make apply-edits on the round's own reply" || no "apply-edits refused" "rc=$rc $(cat "$T/err")"
# --- a check closed by hand
# Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen.
# Asserts CHECKS_DECIDE_THEN_FREEZE.silent_check_closed.
# the command the freeze names, for a check that went silent, closes it (the advisor's note: a refusal must name a command that runs)
agent t5 | "$H/checks-hooks.sh" pretool >/dev/null 2>&1
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t5","tool_input":{},"tool_response":{"status":"async_launched","agentId":"ag5"}}))' "$C" | "$H/checks-hooks.sh" launched
edit "about 10 by 8 feet" "about 10 by 8 ft"; rc=$?
[ "$rc" = 2 ] && ok "a new round freezes the page again" || no "not frozen" "rc=$rc"
out="$( cd "$C" && under_make "$HERE/../../scripts/gates/karo-gate.sh" checks-close q:0105 "the agent died silently" )"  # what `make check-closed` runs
edit "about 10 by 8 feet" "about 10 by 8 ft"; rc=$?
[ "$rc" = 2 ] && seen out -q "0 silent dispatch(es)" && ok "make check-closed leaves a LIVE check alone (only a silent one closes)" || no "check-closed closed a live check" "rc=$rc $out"
# a check the session STOPPED itself (TaskStop) never returns: AGENT= closes it though it is not silent (374, arbiter hour 4)
out="$( cd "$C" && under_make "$HERE/../../scripts/gates/karo-gate.sh" checks-close q:0105 "the session stopped it" ag9 )"
seen out -q "0 silent dispatch(es)" && ok "AGENT= closes only the agent it names" || no "AGENT= closed another agent's check" "$out"
out="$( cd "$C" && under_make "$HERE/../../scripts/gates/karo-gate.sh" checks-close q:0105 "the session stopped it" ag5 )"
again="$( cd "$C" && under_make "$HERE/../../scripts/gates/karo-gate.sh" checks-close q:0105 "nothing left running now" )"
seen out -q "1 silent dispatch(es)" && ! seen again -q "still running" && ok "make check-closed AGENT= closes the check the session stopped: nothing is left running on its page" || no "the stopped check still counts as running" "$out / $again"
# --- what the freeze leaves alone, and its log line
# Asserts CHECKS_DECIDE_THEN_FREEZE.page_frozen.
bash_call "make quick"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: an unrelated command" || no "make quick refused" "rc=$rc"
"$H/checks-hooks.sh" bogus >/dev/null 2>&1; rc=$?
[ "$rc" = 64 ] && ok "an unknown mode is a usage error" || no "usage" "rc=$rc"
grep -rq "frozen-while-checked" "$GUARD_LOG_ROOT" && ok "the refusal is recorded in the firing log" || no "not logged"

# --- decide first
# Asserts CHECKS_DECIDE_THEN_FREEZE.decided_first.
# FR-003(a) DECIDE FIRST: a task whose plan section has no verdict yet holds its checks
mkdir -p "$C/specs/open/features/999-x"
printf -- '- [ ] T01 the bath\n' > "$C/specs/open/features/999-x/tasks.md" && task_files "$C/specs/open/features/999-x"
printf '# plan\n' > "$C/specs/open/features/999-x/plan.md"
printf '\n### T01 the bath\n\n- 10 x 8 ft\n' >> "$C/specs/open/features/999-x/tasks/F999.T01.md"  # a task's section stands in its own file
printf 'owed-checks: record-format\nunit: record-format:0200 abc\n' > "$T/b/MANIFEST.md"
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t9","tool_input":{"subagent_type":"record-format","prompt":"999 T01: Read "+sys.argv[2]}}))' "$C" "$T/b/MANIFEST.md" \
  | "$H/check-bundle-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "decide first" "$T/err" && grep -q "make decide F=999 T=T01" "$T/err" && ok "IT FIRES: a check before its task's decisions are ruled on, with the command" || no "decide-first did not fire" "rc=$rc $(cat "$T/err")"
grep -q "record-format on $T/b/MANIFEST.md: " "$T/err" && ok "the decide-first refusal names its check and bundle (feature 385 T22: four identical lines read as three checks)" || no "the refusal names no check" "$(cat "$T/err")"
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t10","tool_input":{"subagent_type":"record-format","prompt":"999 T01: Read "+sys.argv[2]+" DECIDE_OK=\"the GM asked for this check\""}}))' "$C" "$T/b/MANIFEST.md" \
  | "$H/check-bundle-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: DECIDE_OK with a reason" || no "the escape did not pass" "rc=$rc $(cat "$T/err")"
# feature 430 T07 (D7; research R2): the claims TRIAGE runs beside the plan review - decide-first holds impl-drift, not the triage
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t11","tool_input":{"subagent_type":"impl-drift","prompt":"999 T01: Read "+sys.argv[2]}}))' "$C" "$T/b/MANIFEST.md" \
  | "$H/check-bundle-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "decide first" "$T/err" && ok "IT FIRES: impl-drift waits for the task's decisions" || no "impl-drift was let through undecided" "rc=$rc $(cat "$T/err")"
python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"tool_name":"Agent","tool_use_id":"t12","tool_input":{"subagent_type":"claims-triage","prompt":"999 T01: Read "+sys.argv[2]}}))' "$C" "$T/b/MANIFEST.md" \
  | "$H/check-bundle-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: a claims triage beside the plan review (feature 430 T07)" || no "the claims triage was held by decide-first" "rc=$rc $(cat "$T/err")"

# --- a reversal holds the builder who made it
# 449 arbiter fix (451's rulings on reversal:<file>, 2026-11-22): a put-back holds only the dispatches of the builder whose Edit made it
R="$T/rclone"; git init -q "$R"; mkdir -p "$R/.tooling" "$R/research/questions"
printf '{"feature_directory": "specs/open/features/999-x"}\n' > "$R/.tooling/feature.json"
cp "$PAGE" "$R/research/questions/"
printf 'owed-checks: quote-check\nunit: quote-check:0105.drawing#bath abc\n' > "$T/b/MANIFEST.md"
printf '{"reversal:/f": {"kind": "reversal", "unit": "/f", "feature": "999-x", "sid": "s1", "by": "b1"}}' > "$R/.git/arbiter-owed.json"
by() { # by <tool_use_id> <agent_id> -> a quote-check dispatched by that builder in the reversal's clone
  python3 -c 'import json,sys; print(json.dumps({"cwd":sys.argv[1],"session_id":"s1","agent_id":sys.argv[3],"tool_name":"Agent","tool_use_id":sys.argv[2],"tool_input":{"subagent_type":"quote-check","prompt":"Read "+sys.argv[4]}}))' "$R" "$1" "$2" "$T/b/MANIFEST.md"
}
by r1 b2 | "$H/checks-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 0 ] && ok "STAYS QUIET: another builder's check dispatch passes a reversal it never made" || no "another builder was held by the reversal" "rc=$rc $(cat "$T/err")"
by r2 b1 | "$H/checks-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "reversal:/f" "$T/err" && ok "IT FIRES: the builder whose Edit put the text back is held for the ruling" || no "the reversal's own builder went through" "rc=$rc $(cat "$T/err")"

# --- a refusal no escape passes offers none (S1310)
# Asserts CHECKS_DECIDE_THEN_FREEZE.plan_text_held.
# Asserts CHECKS_DECIDE_THEN_FREEZE.held_text_restored.
P="$T/pclone"; git init -q "$P"; D="$P/specs/open/features/999-x"; mkdir -p "$P/.tooling" "$D"
printf '{"feature_directory": "specs/open/features/999-x"}\n' > "$P/.tooling/feature.json"
printf '# plan\n\n## T01 the bath\n\nheld body\n' > "$D/plan.md"
jq -nc --argjson now "$(date +%s)" '{plan_holds: {h: {feature: "999-x", task: "T01", t: $now, state: "running", aid: "ag"}}}' > "$P/.git/plan-holds.json"
jq -nc --arg c "$P" --arg f "$D/plan.md" '{cwd: $c, tool_name: "Edit", tool_use_id: "p1", tool_input: {file_path: $f, old_string: "held body", new_string: "new body FREEZE_OK=\"the round is over\""}}' \
  | "$H/record-edit-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "an edit now voids its verdict" "$T/err" && ! grep -q "(escape" "$T/err" && ok "IT FIRES: a write to a plan section under review, FREEZE_OK or not, and no escape is offered" || no "the held section's refusal" "rc=$rc $(cat "$T/err")"
printf '# plan\n\n## T01 the bath\n\nchanged body\n' > "$D/plan.md"
jq -nc --arg c "$P" '{cwd: $c, hook_event_name: "PostToolUse", tool_name: "Bash", tool_use_id: "p1", tool_input: {command: "true"}, tool_response: {}}' \
  | "$H/checks-hooks.sh" after >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "is written back" "$T/err" && ! grep -q "(escape" "$T/err" && ok "IT FIRES: the held text is written back, and no escape is offered" || no "the write-back's message" "rc=$rc $(cat "$T/err")"
# Asserts ROUND_ARBITER_RULES_AT_TRIPWIRE.ruling_binds.
printf '{"trigger": "ask:done", "ruling": "accept"}\n' > "$D/arbiter.jsonl"
printf 'trigger: ask:done\n' > "$T/b/arb-MANIFEST.md"
jq -nc --arg c "$P" --arg m "$T/b/arb-MANIFEST.md" '{cwd: $c, tool_name: "Agent", tool_use_id: "p2", tool_input: {subagent_type: "round-arbiter", prompt: ("Read " + $m)}}' \
  | "$H/checks-hooks.sh" pretool >/dev/null 2>"$T/err"; rc=$?
[ "$rc" = 2 ] && grep -q "is already ruled" "$T/err" && ! grep -q "(escape" "$T/err" && ok "IT FIRES: a second arbiter on a ruled trigger, and no escape is offered" || no "the ruled trigger's refusal" "rc=$rc $(cat "$T/err")"

echo
echo "checks-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
