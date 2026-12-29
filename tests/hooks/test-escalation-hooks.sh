#!/usr/bin/env bash
# Tests for the escalation guard (rust/guard, replayed through its link) - a review's findings do not reach the GM unfiltered (2026-09-12).
# Run: tests/hooks/test-escalation-hooks.sh   (exit 0 = all green)
#
# Every case drives the REAL hook with a REAL payload, because a grep proves a call site exists and
# not that it fires.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/task-files.sh"  # task_files, task_done: a list's open tasks as files (S1950)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/escalation-hooks.sh"
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
PASS=0; FAIL=0

# A THROWAWAY WORLD OF THE DEVELOP BRANCH LAYOUT (476 T65, step 11 unit R-X6; tests/hooks/layout-world.sh): a main checkout holding
# the git common directory, its trees under .worktrees/, the registry naming the coordinator's. The session stands in the
# coordinator's tree, so the hook's tree detection is real and its state lands in the common directory (FIXG), as it does live.
source "$HERE/layout-world.sh"
WORLD=$(mktemp -d); layout_world "$WORLD" >/dev/null 2>&1 || { echo "escalation-hooks: no layout world built in $WORLD"; exit 1; }
FIX=$LW_COORD FIXG=$LW_MAIN/.git
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR" "$WORLD"' EXIT

ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

agent() { # agent <subagent_type> <prompt> -> run the pretool hook in the fixture, print its stdout
  jq -nc '{"session_id":"t1","tool_name":"Agent","tool_input":{"subagent_type":$ARGS.positional[0],"prompt":$ARGS.positional[1]}}' --args -- "$1" "$2" \
    | ( cd "$FIX" && "$HOOK" pretool 2>/dev/null )
}
bash_call() { # a non-Agent tool must be ignored entirely
  jq -nc '{"session_id":"t1","tool_name":"Bash","tool_input":{"command":"make done"}}' \
    | ( cd "$FIX" && "$HOOK" pretool 2>/dev/null )
}
stop_call() { # run the stop hook in the fixture, return its exit code, stderr to a file
  printf '{"session_id":"t1"}' | ( cd "$FIX" && "$HOOK" stop 2>"$HOOK_ERR" );
}
armed_by() { ( cd "$FIX" && "$HOOK" state ) | awk '/^armed by/{print $3}'; }
returned() { # returned <subagent_type> <id> [spawnDepth] -> its SubagentStop, its meta beside the session's transcript (451 T183)
  mkdir -p "$FIX/tr/subagents"; printf '{"spawnDepth": %s}' "${3:-1}" > "$FIX/tr/subagents/agent-$2.meta.json"
  jq -nc --arg k "$1" --arg i "$2" --arg t "$FIX/tr.jsonl" '{session_id: "t1", agent_id: $i, agent_type: $k, transcript_path: $t}' \
    | ( cd "$FIX" && "$HOOK" SubagentStop >/dev/null 2>&1 ); }

echo "0. no lane runner's marker reaches the suite (470 T99)"
[ -z "${KARO_LANE_AGENT:-}" ] && ok "KARO_LANE_AGENT is clear" || no "KARO_LANE_AGENT=$KARO_LANE_AGENT reached the suite: every hook reads its fixture as a runner-started agent" "- fix: tests/hooks/hookrun.sh unsets it beside the *_OK escapes"
echo "1. a review dispatch ARMS the requirement, and says so for free"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
out=$(agent settlement-review "DELTA review of Inashiro")
[ "$(armed_by)" = "settlement-review" ] && ok "settlement-review arms it" || no "settlement-review did not arm it"
seen out -q additionalContext && ok "...and the dispatch carries the context, costing no round trip" || no "no additionalContext on the dispatch"
seen out -q "escalation-check" && ok "...naming the filter to dispatch" || no "the context does not name the filter"

echo "1b. a builder's own review dispatch arms nothing (451 T183: 2026-11-23's FINDINGS UNFILTERED for a builder's building-review)"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
( cd "$FIX" && "$HOOK" disarm "$FIX" >/dev/null 2>&1 )
jq -nc '{"session_id":"t1","agent_id":"b1","tool_name":"Agent","tool_input":{"subagent_type":"building-review","prompt":"go"}}' | ( cd "$FIX" && "$HOOK" pretool >/dev/null 2>&1 )
[ -z "$(armed_by)" ] && ok "a sub-agent's building-review dispatch: not armed" || no "a builder's review armed the session"
agent settlement-review "DELTA review of Inashiro" >/dev/null

echo "2. the turn cannot close while findings are unfiltered - once the review is back (451 T183)"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
stop_call; rc=$?
[ "$rc" -eq 0 ] && ok "a Stop while the review is out passes: its return wakes the session" || no "refused while the review was out" "(rc=$rc)"
returned settlement-review h1 2
stop_call; rc=$?
[ "$rc" -eq 0 ] && ok "a builder's own sub-agent of that type returning ends nothing" || no "a depth-2 return counted" "(rc=$rc)"
returned settlement-review r1
stop_call; rc=$?
[ "$rc" -ne 0 ] && ok "stop refuses with a review armed" || no "stop allowed the turn to close" "(rc=$rc)"
grep -q "FINDINGS UNFILTERED" "$HOOK_ERR" && ok "...and says what is wrong" || no "the refusal does not say what is wrong"
grep -q "process narrative" "$HOOK_ERR" && ok "...and what the filter is for" || no "the refusal does not say what the filter cuts"
stop_call; rc=$?
[ "$rc" -eq 0 ] && ok "ONCE per armed review, never a loop" || no "stop refused twice for one review" "(rc=$rc)"

echo "3. the filter DISARMS it"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
agent escalation-check "here is my draft writeup" >/dev/null
[ -z "$(armed_by)" ] && ok "an escalation-check dispatch disarms it" || no "still armed after the filter ran"
stop_call; rc=$?
[ "$rc" -eq 0 ] && ok "...and the turn may close" || no "stop still refuses after the filter" "(rc=$rc)"

echo "4. the escape works, and it is recorded"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
# Asserts GUARD_ESCAPE_STATES_REASON.prompt_excepted.
# Asserts GUARD_ESCAPE_STATES_REASON.escape_recorded.
agent settlement-review "review Sawada" >/dev/null
agent settlement-review 'review Sawada ESCALATION_OK="nothing from this pass is relayed, it is a confirmation run"' >/dev/null
[ -z "$(armed_by)" ] && ok "ESCALATION_OK in the dispatch disarms it" || no "the escape did not disarm it"
grep -rlq "escalation-ok" "$GUARD_LOG_ROOT" && ok "...and the escape is recorded with its rule" || no "the escape was not recorded"

echo "5. what must NOT arm it"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
agent source-reader "read these three pages" >/dev/null
[ -z "$(armed_by)" ] && ok "an agent whose output the session does not relay (source-reader) does not arm it" || no "source-reader armed it"
agent quote-check "check these footnotes" >/dev/null
[ -z "$(armed_by)" ] && ok "quote-check does not arm it" || no "quote-check armed it"
bash_call >/dev/null
[ -z "$(armed_by)" ] && ok "a Bash call is ignored entirely" || no "a Bash call armed it"
agent building-review "review this manor plan" >/dev/null
[ "$(armed_by)" = "building-review" ] && ok "building-review arms it too" || no "building-review did not arm it"
agent escalation-check "draft" >/dev/null

echo "6. the guard records every acting branch, per RULE (feature 168)"
# Asserts GM_ESCALATIONS_FILTERED.review_filtered.
for rule in review-dispatched filter-ran escalation-ok findings-unfiltered; do
  grep -rlq "$rule" "$GUARD_LOG_ROOT" && ok "recorded: $rule" || no "never recorded: $rule"
done

echo "7. the seams refuse outside a fixture"
( cd "$FIX" && "$HOOK" arm /karo/.worktrees/coordinator >/dev/null 2>&1 ) && no "arm took a real tree's path" || ok "arm refuses a path that is not a fixture"
( cd "$FIX" && "$HOOK" disarm /karo >/dev/null 2>&1 ) && no "disarm took the mirror" || ok "disarm refuses the mirror"

echo "7b. feature 375 FR-007: owed only for findings left open (GUARD_EDIT_OK: new cases for the disposal rule)"
# Asserts GM_ESCALATIONS_FILTERED.disposed_review_passes.
mkdir -p "$FIX/.settings" "$FIX/.tooling/logs/review-ledger"
# the rows are git-ignored here: a new ledger file not yet filed holds the Stop by a rule of its own (S2047), which would answer before this one
echo .tooling/logs/review-ledger/ >> "$FIXG/info/exclude"
LEDGER_HEAD='## Review checks, measured (feature 294 on)

| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |
|---|---|---|---|---|---|---|---|---|---|
| 2026-10-10 | glyph-check | an earlier row | PASS | - | nothing | - | - | 10 s | 1k in (1k cached) / 1.0k out |'
printf '%s\n' "$LEDGER_HEAD" > "$FIX/.tooling/logs/review-ledger/2026-10.md"
agent settlement-review "DELTA review of x" >/dev/null
printf '%s\n' '| 2026-10-11 | settlement-review | bath on ochiba | PASS | the steam arcs off center | judgment | no | fixed: arcs re-centered | 90 s | 300k in (250k cached) / 8.0k out |' >> "$FIX/.tooling/logs/review-ledger/2026-10.md"
rc=0; stop_call || rc=$?
[ "$rc" -eq 0 ] && [ -z "$(armed_by)" ] && ok "a review whose findings are all disposed owes nothing, and disarms" || no "a disposed review still owed the filter" "(rc=$rc) $(cat "$HOOK_ERR")"
printf '%s\n' "$LEDGER_HEAD" > "$FIX/.tooling/logs/review-ledger/2026-10.md"
agent settlement-review "DELTA review of x" >/dev/null
printf '%s\n' '| 2026-10-11 | settlement-review | bath on ochiba | NEEDS-WORK | the door band | judgment | yes | held for the GM | 90 s | 300k in (250k cached) / 8.0k out |' >> "$FIX/.tooling/logs/review-ledger/2026-10.md"
returned settlement-review r2
rc=0; stop_call || rc=$?
[ "$rc" -eq 2 ] && [ "$(armed_by)" = "settlement-review" ] && ok "a finding left for the GM still owes the filter" || no "an open finding was let through" "(rc=$rc)"
( cd "$FIX" && "$HOOK" disarm "$FIX" >/dev/null 2>&1 ); rm -f "$FIX/.tooling/logs/review-ledger/2026-10.md"

echo "9. a QUESTION to the GM with no review behind it is filtered too (feature 429 FR-002)"
# Asserts GM_ESCALATIONS_FILTERED.question_filtered.
TR="$FIX/../transcript.jsonl"
gm_said() { printf '{"type":"user","message":{"content":"%s"}}\n' "$1" >> "$TR"; }
filtered() { printf '{"type":"assistant","message":{"content":[{"type":"tool_use","name":"Agent","input":{"subagent_type":"escalation-check","prompt":"draft"}}]}}\n' >> "$TR"; }
final_stop() { # final_stop <last assistant message>
  jq -nc '{"session_id":"t1","transcript_path":$ARGS.positional[0],"last_assistant_message":$ARGS.positional[1]}' --args -- "$TR" "$1" \
    | ( cd "$FIX" && "$HOOK" stop 2>"$HOOK_ERR" )
}
Q417='Everything in my last message stands, including the questions waiting for you:
1. Should I switch off the settle'"'"'s 16 repair steps one at a time, as I did for the lane web?
2. For T27, should the track be drawn from where its households'"'"' ways meet it, or should the ways be laid to the track'"'"'s start?'
: > "$TR"; gm_said "work 417"
rc=0; final_stop "$Q417" || rc=$?
[ "$rc" -eq 2 ] && ok "the 2026-10-25 shape (two choices put to the GM, no filter) is refused" || no "the 10-25 shape passed" "(rc=$rc)"
grep -q "escalation-check" "$HOOK_ERR" && ok "...and the refusal names escalation-check" || no "the refusal does not name the filter"
rc=0; final_stop "$Q417" || rc=$?
[ "$rc" -eq 0 ] && ok "the same message is refused once, never a loop" || no "the same message was refused twice" "(rc=$rc)"
rc=0; final_stop 'Landed on main. To verify: `make maps-moved` prints "no pool manifest moved against HEAD".' || rc=$?
[ "$rc" -eq 0 ] && ok "a report that asks nothing passes" || no "a report was refused" "(rc=$rc)"
rc=0; final_stop '## Answers
- "should we follow the research?": yes - the record answers it, so I followed it.
> Do you want me to file it?' || rc=$?
[ "$rc" -eq 0 ] && ok "the GM's own question, quoted, and a block quote pass" || no "a quoted question was refused" "(rc=$rc)"
filtered
rc=0; final_stop "Shall I file it as feature 430?" || rc=$?
[ "$rc" -eq 0 ] && ok "an escalation-check since the GM's last message lets the question through" || no "a filtered question was refused" "(rc=$rc)"
gm_said "and one more thing"
rc=0; final_stop "Shall I file it as feature 431?" || rc=$?
[ "$rc" -eq 2 ] && ok "a filter BEFORE the GM's last message does not count" || no "an old filter let a new question through" "(rc=$rc)"
rm -f "$TR"

echo "10. an OFFER is not a question, but owes the significance test (feature 429 amendment 1)"
# Asserts GM_ESCALATIONS_FILTERED.offer_significant.
: > "$TR"; gm_said "carry on"
rc=0; final_stop 'I kept the 104 ft homestead ground. I can switch to the attested 75 ft if you would rather.' || rc=$?
[ "$rc" -eq 2 ] && ok "an offer-only message is refused once" || no "an unfiltered offer passed" "(rc=$rc)"
grep -q "OFFER UNFILTERED" "$HOOK_ERR" && grep -q "offers a decision back" "$HOOK_ERR" && ! grep -q "QUESTION UNFILTERED" "$HOOK_ERR" && ok "...the offer's refusal, not the question one" || no "the offer refusal text" "$(cat "$HOOK_ERR")"
rc=0; final_stop 'I kept the 104 ft ground; I can switch it if you would rather. Shall I file the lane fix as a new task?' || rc=$?
[ "$rc" -eq 2 ] && grep -q "QUESTION UNFILTERED" "$HOOK_ERR" && ok "a message with an ask and an offer is refused as a question" || no "ask+offer" "(rc=$rc)"
rm -f "$TR"

echo "11. a question KEPT for the GM is named in the turn's final message (feature 432 FR-002)"
# Asserts GM_REVIEW_AFTER_LANDING.said_until_answered.
mkdir -p "$FIX/specs/open/features/374-x"
: > "$TR"; printf '{"type":"user","timestamp":"2026-10-26T18:00:00.000Z","message":{"content":"clear the backlog"}}\n' >> "$TR"
filtered   # the filter ran this turn: only the naming is judged here
printf '%s\n' '{"kind": "question", "status": "kept", "question": "redraw the three sheets or record the deviation?", "kept": "2026-10-26T18:05:00Z", "source": "ask:b7"}' \
  '{"kind": "question", "status": "kept", "question": "an old kept question", "kept": "2026-10-25T10:00:00Z", "source": "ask:old"}' \
  '{"kind": "question", "status": "owed", "question": "not yet judged by escalation-check", "source": "hour:1"}' > "$FIX/specs/open/features/374-x/gm-review.jsonl"
rc=0; final_stop 'The backlog is cleared.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "QUESTIONS WAIT ON THE GM" "$HOOK_ERR" && grep -qF "374#0 (normal): redraw" "$HOOK_ERR" && ok "a question kept this turn and not named is refused" || no "an unnamed kept question passed" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q "374#1\|374#2" "$HOOK_ERR" && no "an older kept question or an owed one was named in the refusal" || ok "...naming only the one kept since the GM's last message"
rc=0; final_stop 'The backlog is cleared.' || rc=$?
[ "$rc" -eq 0 ] && ok "the same message is refused once, never a loop" || no "refused twice" "(rc=$rc)"
rc=0; final_stop 'The backlog is cleared. Yours to decide: 374#0, redraw the three sheets or record the deviation.' || rc=$?
[ "$rc" -eq 0 ] && ok "a final message naming it passes" || no "a named kept question was refused" "(rc=$rc) $(cat "$HOOK_ERR")"
printf '{"type":"assistant","message":{"content":[{"type":"text","text":"Yours to decide: 374#0, the sheets."}]}}\n' >> "$TR"
rc=0; final_stop 'Still landing T04.' || rc=$?
[ "$rc" -eq 0 ] && ok "named once since the GM's last message is enough; a later message need not repeat it" || no "the check re-demanded a named question" "(rc=$rc) $(cat "$HOOK_ERR")"
: > "$TR"; printf '{"type":"user","timestamp":"2026-10-26T18:10:00.000Z","message":{"content":"carry on"}}\n' >> "$TR"
rc=0; final_stop '- **374#0:** Should I redraw the three sheets, or record the deviation?' || rc=$?
[ "$rc" -eq 0 ] && ok "a kept question, named and asked, is no unfiltered question (escalation-check kept it)" || no "the two Stop checks refused each other" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop 'Should I also redraw the gate house?' || rc=$?
[ "$rc" -eq 2 ] && grep -q "QUESTION UNFILTERED" "$HOOK_ERR" && ok "...a new question beside it still owes the filter" || no "a new question passed" "(rc=$rc)"
rm -rf "$FIX/specs" "$TR" "$FIXG/karo-gm-questions.jsonl"

echo "12. a STATEMENT that nothing waits on the GM is no question (451 T235: 2026-11-16..25's misfirings, each a 70k-token filter run)"
# Asserts GM_ESCALATIONS_FILTERED.question_filtered.
: > "$TR"; gm_said "carry on"
for s in 'Nothing is waiting on you.' 'Nothing else is waiting on you. Page session P3'"'"'s check session is still running in the clone.' \
  'That lets you see, for example, whether plan reviews cost more in the agent'"'"'s judging, which would mean smaller sections or fewer rounds.' \
  '- **Waiting on you** is still reported, with its minutes and its share of the whole window.' \
  'That last message didn'"'"'t ask you anything. The Stop hook read it as a question to you.' \
  '- **Your waits:** 442 minutes of waiting on you.' '- **Started task:** the marker for the task being worked, which one clone holds once.'; do
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 0 ] && ok "a statement passes: ${s:0:50}" || no "a statement was refused as a question" "(rc=$rc) $s"
done
rc=0; final_stop '**Waiting on you:** the removal command from my earlier message has not been run.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "QUESTION UNFILTERED" "$HOOK_ERR" && ok "...while a decision waiting on the GM still owes the filter" || no "a waiting decision passed" "(rc=$rc)"
# 451 T272: `what's waiting on you` as one of a list of contents is no ask (the asks beside it were the Rust test's alone until 451 T282 masked the quoted line in the key: a refusal quoting a new line was a new guard message)
rc=0; final_stop '| Where things stand | this conversation | a morning handoff file in the repo: what landed, what'"'"'s open, what was measured, what'"'"'s waiting on you. Enough for a session with no memory of today. |' || rc=$?
[ "$rc" -eq 0 ] && ok "a table row listing what's waiting on you among a file's contents passes" || no "a listed content was refused as a question" "(rc=$rc)"
rc=0; final_stop 'If you agree, I'"'"'ll file it as a 451 task.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "OFFER UNFILTERED" "$HOOK_ERR" && ok "...and an offer on the GM's agreement owes it as an offer" || no "an if-you-agree offer passed" "(rc=$rc)"
rm -f "$TR"

echo "13. a report of an ask, a check's own question, a checklist's questions and a figure are no question (451 T299, T282: 2026-11-26's misfirings)"
# Asserts GM_ESCALATIONS_FILTERED.question_filtered.
: > "$TR"; gm_said "carry on"
for s in '- **The other case was not a false positive.** `for you to confirm` does ask you for a confirmation, so the hook was right to stop me this morning.' \
  '- **A check when a builder finishes, and again when I try to end a turn.** It asks: is a pool tree free, and does the queue hold a task that waits on nothing and doesn'"'"'t overlap the files of the tasks in flight?' \
  'It has six questions that a performance change answers in its plan:
1. Where does the time go?
2. Does the change remove work, or only move it?
3. What do you expect to save?' \
  '485 minutes of blocking were waiting on you, 27% of the window'"'"'s blocking.' \
  'From 17:00 to 19:43, six tasks landed. Blocking minutes, with waiting on you kept separate:'; do
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 0 ] && ok "a statement passes: ${s:0:50}" || no "a statement was refused as a question" "(rc=$rc) $s"
done
# each one's twin that puts something to the GM (the refusal's quoted line is masked in its message's key, so these are no new messages: 451 T282)
for s in '**The two-builders rule is marked provisional, for you to confirm.**' 'The review asks: are the wider banks acceptable to you?' \
  'Two questions for you:
1. Where do I draw the ford?
2. What do you expect to save?' \
  '485 minutes of blocking were waiting on you: the budget'"'"'s words.' 'What needs your word: whether round two runs under two-tier checking' \
  'Do you accept the wider banks as a convention, or should they be drawn true size?'; do
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 2 ] && grep -q "QUESTION UNFILTERED" "$HOOK_ERR" && ok "its twin still owes the filter: ${s:0:50}" || no "an ask passed" "(rc=$rc) $s"
done
grep -q "say nothing of this to him" "$HOOK_ERR" && ok "...and the refusal says a line that puts nothing to him is no word to him" || no "the refusal does not say how a false firing ends" "$(cat "$HOOK_ERR")"
rc=0; final_stop 'If you'"'"'d rather it be plain `karo-backlog`, that'"'"'s a one-line change.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "OFFER UNFILTERED" "$HOOK_ERR" && grep -q "say nothing of this to him" "$HOOK_ERR" && ok "an offer, routine or not, owes it as an offer, and is told the same" || no "an offer passed" "(rc=$rc)"
rm -f "$TR"

echo "14. a DEFERRED ONE-OFF is held until it is on the owed list, and an open item is named once an interval (461 T143: 2026-11-28's dropped promises)"
# Asserts GM_ESCALATIONS_FILTERED.one_off_owed.
# GUARD_EDIT_OK: feature 461 T143 - new cases for the promise check and the owed list
# through the shim, as every case is: it names this tree's binary by the real home, which a direct call under hooks-test's moved HOME does not
owe_cmd() { ( cd "$FIX" && "$HOOK" "$@" 2>&1 ); }
ran() { jq -nc '{type:"assistant",message:{content:[{type:"tool_use",name:"Bash",id:$ARGS.positional[0],input:{command:$ARGS.positional[1]}}]}}' --args -- "$1" "$2" >> "$TR"
  jq -nc '{type:"user",message:{content:[{type:"tool_result",tool_use_id:$ARGS.positional[0],is_error:($ARGS.positional[1]=="failed")}]}}' --args -- "$1" "$3" >> "$TR"; }
prompt_call() { printf '{"session_id":"t1","prompt":"go"}' | ( cd "$FIX" && "$HOOK" prompt 2>/dev/null ); }
turn_starts() { printf '{"type":"user","timestamp":"%s","message":{"content":"<task-notification>"}}\n' "$1" >> "$TR"; }
said_mid() { jq -nc '{type:"assistant",message:{content:[{type:"text",text:$ARGS.positional[0]}]}}' --args -- "$1" >> "$TR"; }
export KARO_OWED_NOW=1000000   # 1970-01-12T13:46:40Z
export KARO_PROMPT_READS=now   # the readings behind the prompt's lines made in it, so each case reads its own state
: > "$TR"; turn_starts "1970-01-12T13:46:40.000Z"
said_mid "T117 isn't on main yet. It rides in r9's hand-in, so I'll tag it once that lands."
rc=0; final_stop 'Briefed the repair.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "PROMISED FOR LATER, NOT OWED" "$HOOK_ERR" && grep -q "I'll tag it once that lands" "$HOOK_ERR" && ok "a one-off put off MID-TURN is held at the Stop, its line quoted" || no "a deferred one-off passed" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q 'make owe NOTE=' "$HOOK_ERR" && grep -q 'make stop-pass RULE=owed' "$HOOK_ERR" && ok "...naming the command and the escape's" || no "the refusal names no command" "$(cat "$HOOK_ERR")"
printf '{"type":"user","isMeta":true,"timestamp":"1970-01-12T13:50:00.000Z","message":{"content":"Stop hook feedback: held"}}\n' >> "$TR"
rc=0; final_stop 'Briefed the repair.' || rc=$?
[ "$rc" -eq 2 ] && ok "held again after the hook's own feedback: the same turn, never once a message" || no "the feedback record hid the promise" "(rc=$rc)"
out=$(owe_cmd owe "$FIX" "tag T117 [bugfix]" "r9's hand-in lands")
seen out -q "owed #1: tag T117" && [ -s "$FIXG/karo-owed.jsonl" ] && ok "make owe writes it into the repository's git common directory" || no "make owe" "$out"
rc=0; final_stop 'Briefed the repair.' || rc=$?
[ "$rc" -eq 0 ] && ok "owed this turn, the Stop passes" || no "an owed promise was still held" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(prompt_call); [ "$out" = 'owed: 1 open, none due - `make owed`' ] && ok "with none due, every prompt carries one short count, holding nothing (468 T106)" || no "the prompt's note" "$out"
jq -nc '{"ask:lane-477-T241":{kind:"ask",t:974741},"reversal:/b/a.rs":{kind:"reversal",by:"a1",sid:"s",t:1}}' > "$FIXG/arbiter-owed.json"
out=$(prompt_call); want=$(printf 'owed: 1 open, none due - `make owed`\nARBITER OWED - rule each: make arbiter-bundle TRIGGER="<it>", dispatch `round-arbiter` on its MANIFEST:\n  ask:lane-477-T241 (7h)')
[ "$out" = "$want" ] && ok "an owed arbiter trigger is named on the prompt with its age, a builder's own reversal left out (477 T276)" || no "the arbiter's owed trigger not named" "$out"
out=$(prompt_call); [ "$out" = 'owed: 1 open, none due - `make owed`' ] && ok "...and once while no trigger is added or ruled (S139)" || no "the arbiter's owed trigger said again unchanged" "$out"
( unset KARO_PROMPT_READS; rm -f "$FIXG/karo-prompt-reads.json"; prompt_call > "$FIX/../first"
  for _ in $(seq 200); do [ -e "$FIXG/karo-prompt-reads.json" ] && break; sleep 0.05; done; prompt_call > "$FIX/../second" )
[ "$(cat "$FIX/../first")" = 'owed: 1 open, none due - `make owed`' ] && [ "$(cat "$FIX/../second")" = "$want" ] &&
  ok "a prompt waits for no git run: it starts the readings beside itself, and the next prompt names what they found (S1549)" || no "the prompt's readings" "$(cat "$FIX/../first" "$FIX/../second")"
rm -f "$FIXG/arbiter-owed.json"
: > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"; said_mid "I'll file the deadlock as a bug afterwards."; ran f1 "make task-add F=461 TITLE=deadlock" failed
rc=0; final_stop 'Carried on.' || rc=$?
[ "$rc" -eq 2 ] && ok "a filing put off, tried and REFUSED in the same turn is still held" || no "a refused filing released the promise" "(rc=$rc)"
ran f2 "make task-add F=461 TITLE=deadlock" ok
rc=0; final_stop 'Filed as T150.' || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "filed-in-turn" "$GUARD_LOG_ROOT" && ok "...and filed in the same turn it owes nothing, no escape needed, recorded" || no "a filing done in its turn was held" "(rc=$rc) $(cat "$HOOK_ERR")"
: > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"
rc=0; final_stop "**Still to do:**
- File the T82 bundle gap." || rc=$?
[ "$rc" -eq 2 ] && grep -q "File the T82 bundle gap" "$HOOK_ERR" && ok "a to-do list's bare filing is held: deferred work with no I'll" || no "the Still to do list passed" "(rc=$rc)"
: > "$TR"; turn_starts "1970-01-12T13:46:39.000Z"   # a turn the one item owed above was written in
rc=0; final_stop "**Still to do:**
- File the T82 bundle gap.
- Add the line to the list." || rc=$?
[ "$rc" -eq 2 ] && grep -q "puts 2 one-off(s) off and the owed list holds 1 written this turn" "$HOOK_ERR" && ok "one owed item a deferred line: one written this turn does not answer for two put off" || no "the count of owed items" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "**Still to do:**
- Land T572's measurement.
- Re-hand T82 once T125 is in." || rc=$?
[ "$rc" -eq 0 ] && ok "...and a to-do list of next steps passes" || no "a next-step list was held" "(rc=$rc) $(cat "$HOOK_ERR")"
for s in "When T125 lands I'll restart the lane." "I'll brief T129 next." "Once it lands, I'll brief T559 and T565 together on the two free trees." "I'll write that ledger row and re-run T122's hand-in myself as soon as the hand landing finishes."; do
  : > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 0 ] && ok "the next step of the work in hand passes: ${s:0:50}" || no "a next-step line was held" "(rc=$rc) $s"
done
: > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"
rc=0; final_stop "**When it lands:**
- 461's ticks reopen.
- I'll file the deadlock that made this a hand job." || rc=$?
[ "$rc" -eq 2 ] && grep -q "NOT OWED" "$HOOK_ERR" && ok "a list item put off by its lead-in is held; an item owed in an EARLIER turn does not answer for it" || no "the lead-in case" "(rc=$rc)"
owed_line="I'll file the deadlock as a bug afterwards."
rc=0; final_stop "$owed_line
OWED_OK: filed it this turn already" || rc=$?
[ "$rc" -eq 2 ] && grep -q "NOT OWED" "$HOOK_ERR" && grep -q "ARE READ NO MORE" "$HOOK_ERR" && ok "a line OWED_OK is no escape, and is told so" || no "the retired escape" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd stop-pass "$FIX" owed "done"); seen out -q "two words or more" && ok "make stop-pass refuses a reason of one word" || no "a bare stop-pass" "$out"
owe_cmd stop-pass "$FIX" owed "filed it this turn" > /dev/null
rc=0; final_stop "$owed_line" || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "stop-pass" "$GUARD_LOG_ROOT" && ok "...and with a reason passes the hold, recorded" || no "the owed pass" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "I'll file the other deadlock as a bug afterwards." || rc=$?
[ "$rc" -eq 2 ] && ok "...and no hold over other lines" || no "a pass stood for other lines" "(rc=$rc)"
rc=0; jq -nc '{"session_id":"t1","agent_id":"a1","transcript_path":$ARGS.positional[0],"last_assistant_message":"I'"'"'ll file the gap afterwards. From now on, I check."}' --args -- "$TR" | ( cd "$FIX" && "$HOOK" stop 2>"$HOOK_ERR" ) || rc=$?
[ "$rc" -eq 0 ] && ok "a subagent's message is never read" || no "a subagent was held" "(rc=$rc)"
export KARO_OWED_NOW=1003600
rc=0; final_stop 'Waiting on the lane.' || rc=$?
[ "$rc" -eq 0 ] && ok "an item whose when names an event holds no Stop, however long it waits (468 T106)" || no "an event item held the Stop" "(rc=$rc) $(cat "$HOOK_ERR")"
owe_cmd owe "$FIX" "the three-week check" "1970-01-12" >/dev/null
out=$(prompt_call); seen out -q "OWED, DUE" && seen out -q "#2 the three-week check (when: 1970-01-12" && ! seen out -q "#1 tag" && seen out -q "2 open - \`make owed\`" && ok "a dated item at its date is named at every prompt, the event one not" || no "the prompt's due note" "$out"
rc=0; final_stop 'Waiting on the lane.' || rc=$?
[ "$rc" -eq 0 ] && ok "a due item under an hour old holds no Stop" || no "held before the interval" "(rc=$rc) $(cat "$HOOK_ERR")"
export KARO_OWED_NOW=1007200
rc=0; final_stop 'Waiting on the lane.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "OWED, DUE" "$HOOK_ERR" && grep -q "#2 the three-week check (when: 1970-01-12; owed 1970-01-12T14:46:40Z)" "$HOOK_ERR" && ! grep -q "#1 tag" "$HOOK_ERR" && ok "past the interval a due item holds the Stop, named with its trigger" || no "an hour-old due item passed" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q "make owed-done ID=<n>" "$HOOK_ERR" && grep -q "make owed" "$HOOK_ERR" && ok "...with the two commands" || no "the commands" "$(cat "$HOOK_ERR")"
rc=0; final_stop 'Waiting on the lane.' || rc=$?
[ "$rc" -eq 0 ] && ok "...and ONCE an interval, never every Stop of a long wait" || no "named twice within the interval" "(rc=$rc)"
out=$(owe_cmd owed "$FIX"); seen out -q "#1 tag T117" && ok "make owed lists it" || no "make owed" "$out"
out=$(owe_cmd owed-done "$FIX" 1 "tagged"); seen out -q "closed #1" && ok "make owed-done closes it" || no "make owed-done" "$out"
owe_cmd owed-done "$FIX" 2 "measured" >/dev/null
export KARO_OWED_NOW=2000000
rc=0; final_stop 'Waiting on the lane.' || rc=$?
[ "$rc" -eq 0 ] && ok "a closed item holds nothing" || no "a closed item held" "(rc=$rc)"
out=$(owe_cmd owed "$FIX"); seen out -q "nothing is owed" && ok "...and the list is empty" || no "make owed after the close" "$out"
# 468 T142: #140's WHEN said 2026-12-04 and its Stop was held at 2026-12-04T04:08:25Z, 23:08 on the 3rd by the GM's clock (UTC-5)
owe_cmd owe "$FIX" "the tick-route count" "1970-01-24" >/dev/null   # #3, written at 2000000, 1970-01-24T03:33:20Z
out=$(prompt_call); [ "$out" = 'owed: 1 open, none due - `make owed`' ] && ok "a dated WHEN is the GM's date: at 03:33Z, 22:33 the day before by his clock, it is not due (468 T142)" || no "due by the UTC date" "$out"
export KARO_OWED_NOW=2018000   # 1970-01-24T08:33:20Z, 00:33 on the 24th by his clock... written over 5 h ago
TRD="$FIX/../transcript/subagents"; mkdir -p "$TRD"
jq -nc '{agentType:"general-purpose",description:"Measure tick routes to main",spawnDepth:1}' > "$TRD/agent-ag142.meta.json"
jq -nc '{type:"user",message:{content:"Read-only, for owed #3: count the ticks by their route."}}' > "$TRD/agent-ag142.jsonl"
: > "$TR"; turn_starts "1970-01-24T08:33:00.000Z"
jq -nc '{type:"user",message:{content:[{type:"tool_result",content:"launched"}]},toolUseResult:{status:"async_launched",agentId:"ag142"}}' >> "$TR"
rc=0; final_stop 'Measuring the routes.' || rc=$?
[ "$rc" -eq 0 ] && ok "a due item whose work a running agent of the session holds (its prompt names #3) passes the Stop (468 T142)" || no "held while its agent ran" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(jq -nc '{session_id:"t1",prompt:"go",transcript_path:$ARGS.positional[0]}' --args -- "$TR" | ( cd "$FIX" && "$HOOK" prompt 2>/dev/null ))
[ "$out" = 'owed: 1 open, none due - `make owed`' ] && ok "...and the prompt's line does not name it as due while that agent runs" || no "named due while in hand" "$out"
printf '{"type":"user","message":{"content":"<task-notification><task-id>ag142</task-id><status>completed</status></task-notification>"}}\n' >> "$TR"
rc=0; final_stop 'Measured.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "#3 the tick-route count" "$HOOK_ERR" && ok "...and once that agent has ended, the due item holds the Stop" || no "not held after its agent ended" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q "names #<n>" "$HOOK_ERR" && ok "...its message saying how an agent's work holds an item" || no "the message names no in-flight pass" "$(cat "$HOOK_ERR")"
owe_cmd owed-done "$FIX" 3 "counted" >/dev/null; rm -rf "$FIX/../transcript"

echo "14b. NEWS FOR THE GM closes by their answer, and says why a telling did not count (S2388)"
# Asserts GM_ESCALATIONS_FILTERED.gm_news_kept.
OWED="$FIXG/karo-owed.jsonl"; KEPT="$(cat "$OWED")"
jq -nc '{utc:"1970-01-24T06:20:00Z",at:2010000,note:"news for the GM: The split is built. Keep it whatever the figures show?",when:"1970-01-24T06:20:00Z",state:"open",reminded:0,gm:"The split is built. Keep it whatever the figures show?"}' >> "$OWED"
: > "$TR"; turn_starts "1970-01-24T08:33:00.000Z"
rc=0; final_stop 'The split is built, whatever the figures show.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "told at 1970-01-24T08:33:20Z without its question" "$HOOK_ERR" && ok "news told without its question holds the Stop and says so" || no "the unasked question" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd owed-done "$FIX" 4 "told them" 2>&1) || true; seen out -q "no NOTE= closes it" && ok "...and no note closes it" || no "a note on news" "$out"
out=$(owe_cmd owed-done "$FIX" 4 "" "yes, keep it" 2>&1) || true; seen out -q 'holds ANSWERED="yes, keep it"' && ok "...nor words that the GM never wrote" || no "words not found" "$out"
mkdir -p "$FIXG/karo-lane"; jq -nc '{type:"user",timestamp:"1970-01-24T08:40:00.000Z",origin:{kind:"human"},message:{content:"Yes, keep it."}}' > "$FIXG/said.jsonl"
jq -nc '{files:{($ARGS.positional[0]):1}}' --args -- "$FIXG/said.jsonl" > "$FIXG/karo-lane/turns.json"
out=$(owe_cmd owed-done "$FIX" 4 "" "yes, keep it" 2>&1) || true; seen out -q "closed #4" && ok "...and the words they did write close it" || no "the GM's answer" "$out"
rm -f "$FIXG/karo-lane/turns.json" "$FIXG/said.jsonl"; printf '%s\n' "$KEPT" > "$OWED"

echo "15. a STANDING CHANGE in how the session works is held until escalation-check has ruled it (461 T143)"
# Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
export KARO_OWED_NOW=3000000   # 1970-02-04T17:20:00Z
: > "$TR"; turn_starts "1970-02-04T17:20:00.000Z"
for s in "From now on the cache lives on the host and survives a rebuild." "I'll point the installer at the wheel, so the crate finds the library where it always has."; do
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 0 ] && ok "no promise of the session's own passes: ${s:0:50}" || no "a statement was held as a promise" "(rc=$rc) $s"
done
P="**What I'll change, starting now:**
- A spec or plan amendment goes to an agent."
rc=0; final_stop "$P" || rc=$?
[ "$rc" -eq 2 ] && grep -q "STANDING PROMISE, NOT RULED" "$HOOK_ERR" && grep -q "What I'll change, starting now" "$HOOK_ERR" && ok "a standing change is held, its line quoted" || no "a standing change passed" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q "MODE: PROMISE" "$HOOK_ERR" && grep -q "make promise-ruled RULING=" "$HOOK_ERR" && grep -q "PROMISE_OK: <reason: 2+ words, 8+ characters>" "$HOOK_ERR" && ok "...naming the mode, the command and the escape" || no "the refusal" "$(cat "$HOOK_ERR")"
out=$(owe_cmd promise-ruled "$FIX" EXTEND "amendments go to an agent" "set_down_hooks.rs")
rc=0; final_stop "$P" || rc=$?
[ "$rc" -eq 2 ] && grep -q "STANDING PROMISE, RULED WITHOUT ITS CHECK" "$HOOK_ERR" && ok "a ruling with no escalation-check dispatched this turn is not the filter's, and the refusal names the missing dispatch (477 T559)" || no "a hand ruling passed, or was called not ruled" "(rc=$rc) $out $(cat "$HOOK_ERR")"
filtered
rc=0; final_stop "$P" || rc=$?
[ "$rc" -eq 0 ] && ok "the filter dispatched and its ruling recorded: the Stop passes" || no "a ruled promise was held" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd promise-ruled "$FIX" NOT-ENFORCED "amendments go to an agent")
rc=0; final_stop "$P" || rc=$?
[ "$rc" -eq 2 ] && grep -q "PROMISE NOT ENFORCED, AND NOT SAID SO" "$HOOK_ERR" && grep -q "an intention and no guarantee" "$HOOK_ERR" && ok "ruled NOT ENFORCED, the message must say so" || no "an unsaid NOT ENFORCED passed" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "$P
This is an intention and no guarantee: nothing holds me to it." || rc=$?
[ "$rc" -eq 0 ] && ok "...and saying it is an intention and no guarantee passes" || no "the plain words were refused" "(rc=$rc) $(cat "$HOOK_ERR")"
: > "$TR"; turn_starts "1970-02-04T17:20:01.000Z"
rc=0; final_stop "Going forward I'll read only the verdicts.
PROMISE_OK: the brief's own rule, restated" || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "PROMISE_OK" "$GUARD_LOG_ROOT" && ok "PROMISE_OK with a reason passes, recorded" || no "the promise escape" "(rc=$rc)"
rc=0; final_stop "Going forward I'll read only the verdicts.
PROMISE_OK: no" || rc=$?
[ "$rc" -eq 2 ] && grep -q "PROMISE_OK WITH NO REASON" "$HOOK_ERR" && ok "...and with one word is held" || no "a one-word PROMISE_OK passed" "(rc=$rc)"
out=$(owe_cmd promise-ruled "$FIX" FILE "read only the verdicts"); seen out -q "names its guard or its task" && ok "a FILE ruling names its task" || no "an unnamed FILE ruling" "$out"
grep -rlq '"ruled-extend"' "$GUARD_LOG_ROOT" && grep -rlq '"ruled-not-enforced"' "$GUARD_LOG_ROOT" && grep -rlq '"detected"' "$GUARD_LOG_ROOT" && ok "each detection and each ruling is on the guard log, which make audit counts" || no "the rulings were not recorded"
echo "15b. the filter runs async: the Stop passes while it is out, and its return - a new turn - still owes the ruling (461 T143)"
# Asserts GM_ESCALATIONS_FILTERED.standing_change_ruled.
: > "$TR"; turn_starts "1970-02-04T17:30:00.000Z"
rc=0; final_stop "From now on, I check the lane hourly." || rc=$?
[ "$rc" -eq 2 ] && ok "the promise is held" || no "a standing change passed" "(rc=$rc)"
agent escalation-check "MODE: PROMISE" >/dev/null; filtered
rc=0; final_stop "From now on, I check the lane hourly." || rc=$?
[ "$rc" -eq 0 ] && ok "the filter dispatched and out: the Stop passes, its return wakes the session" || no "held while the check was out" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; KARO_OWED_NOW=3000600 final_stop "From now on, I check the lane hourly." || rc=$?
[ "$rc" -eq 2 ] && grep -q "ITS CHECK NOT BACK" "$HOOK_ERR" && grep -q "over 10 minutes ago" "$HOOK_ERR" && ok "a check out past ten minutes is waited for no longer: held, saying it did not return" || no "a lost check passed for ever" "(rc=$rc) $(cat "$HOOK_ERR")"
returned escalation-check c1; turn_starts "1970-02-04T17:35:00.000Z"
rc=0; final_stop "The check is back." || rc=$?
[ "$rc" -eq 2 ] && grep -q "NOT RULED" "$HOOK_ERR" && grep -q "I check the lane hourly" "$HOOK_ERR" && ok "back, in a new turn that no longer says it: held until its ruling is recorded, the promise quoted" || no "the promise was dropped at the check's return" "(rc=$rc)"
KARO_OWED_NOW=3001000 owe_cmd promise-ruled "$FIX" ALREADY-ENFORCED "check the lane hourly" "pool_idle_hooks.rs" >/dev/null
rc=0; final_stop "The check is back." || rc=$?
[ "$rc" -eq 0 ] && ok "ruled, the Stop passes" || no "a ruled promise was held" "(rc=$rc) $(cat "$HOOK_ERR")"
unset KARO_OWED_NOW
rm -f "$TR" "$FIXG/karo-owed.jsonl" "$FIXG/karo-promises.jsonl"

echo "16. an HOUR RANGE for the work left is held unless the remaining pieces are listed (470 T123: a week of '6 to 12 hours' that missed 463's unfiled steps)"
# Asserts ESTIMATE_LISTS_WHAT_REMAINS.hour_range_held.
# Asserts ESTIMATE_LISTS_WHAT_REMAINS.remaining_pieces_listed.
# Asserts ESTIMATE_LISTS_WHAT_REMAINS.time_left_only.
: > "$TR"; turn_starts "1970-02-04T18:00:00.000Z"
rc=0; final_stop "463 is about 6 to 12 hours from done." || rc=$?
[ "$rc" -eq 2 ] && grep -q "AN HOUR RANGE, NO LIST OF WHAT REMAINS" "$HOOK_ERR" && grep -q "6 to 12 hours from done" "$HOOK_ERR" && ok "an hour range for the work left with no list is held, its line quoted" || no "an unlisted estimate passed" "(rc=$rc) $(cat "$HOOK_ERR")"
grep -q "no task box covers" "$HOOK_ERR" && grep -q "ESTIMATE_OK: <reason: 2+ words, 8+ characters>" "$HOOK_ERR" && ok "...naming the unfiled steps and the escape" || no "the refusal" "$(cat "$HOOK_ERR")"
rc=0; final_stop "Roughly 6-12 hours of work remaining:
- step 9's last unit (T150)
- step 11, ~68 units no task box covers yet" || rc=$?
[ "$rc" -eq 0 ] && ok "...and with the remaining pieces listed under it, it passes" || no "a listed estimate was held" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "463 is about 6 to 12 hours from done.
ESTIMATE_OK: the GM asked for the range alone" || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "ESTIMATE_OK" "$GUARD_LOG_ROOT" && ok "ESTIMATE_OK with a reason passes, recorded" || no "the estimate escape" "(rc=$rc)"
for s in "The gate took 2 to 3 hours until it finished." "Each landing runs 1 to 2 hours."; do
  rc=0; final_stop "$s" || rc=$?
  [ "$rc" -eq 0 ] && ok "no estimate of the work left passes: ${s:0:40}" || no "a statement was held as an estimate" "(rc=$rc) $s"
done
rm -f "$TR"

echo "17. a final message that says work is under way is held while nothing of the session runs (489 T55: 2026-12-18 14:26Z, only an idle watchdog)"
: > "$TR"; turn_starts "1970-02-04T18:00:00.000Z"
listed_stop() { # listed_stop <last assistant message> <background_tasks json>
  jq -nc '{"session_id":"t1","transcript_path":$ARGS.positional[0],"last_assistant_message":$ARGS.positional[1],"background_tasks":($ARGS.positional[2]|fromjson)}' --args -- "$TR" "$1" "$2" \
    | ( cd "$FIX" && "$HOOK" stop 2>"$HOOK_ERR" )
}
UNDERWAY="I'm checking that now and will report the figures once it closes."
rc=0; listed_stop "$UNDERWAY" '[]' || rc=$?
[ "$rc" -eq 2 ] && grep -q "WORK SAID TO BE UNDER WAY, NOTHING RUNNING" "$HOOK_ERR" && grep -q "once it closes" "$HOOK_ERR" && ok "work said to be under way with nothing running is held, its line quoted" || no "a promise of work passed" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; listed_stop "$UNDERWAY" '[{"id":"b1","type":"shell","command":"make watchdog"}]' || rc=$?
[ "$rc" -eq 2 ] && ok "...and with only a watchdog running" || no "a watchdog passed it" "(rc=$rc)"
rc=0; listed_stop "$UNDERWAY" '[{"id":"a1","type":"subagent"}]' || rc=$?
[ "$rc" -eq 0 ] && ok "...and with an agent running, it passes" || no "work that runs was held" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; listed_stop "$UNDERWAY
UNDERWAY_OK: a cron of this session wakes it" '[]' || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "UNDERWAY_OK" "$GUARD_LOG_ROOT" && ok "UNDERWAY_OK with a reason passes, recorded" || no "the escape" "(rc=$rc)"
rc=0; listed_stop "$UNDERWAY
UNDERWAY_OK:" '[]' || rc=$?
[ "$rc" -eq 2 ] && grep -q "UNDERWAY_OK WITH NO REASON" "$HOOK_ERR" && ok "...and with none is held" || no "a bare escape passed" "(rc=$rc)"
rm -f "$TR"

echo "18. a STEP put off until a task LANDS is held until its landing is owed (489 T54: 2026-12-18's 35 minutes asleep past 490 T54's landing)"
# GUARD_EDIT_OK: feature 489 T54 - new cases for the landing-wait rule
: > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"
wait54="I'm still waiting on 490 T54, the close-out workflow fix, before resuming trial 1's close-out."
rc=0; final_stop "$wait54" || rc=$?
[ "$rc" -eq 2 ] && grep -q "A STEP WAITS ON A LANDING" "$HOOK_ERR" && grep -qF 'make owe NOTE="<the step>" WHEN="landed:490 T54"' "$HOOK_ERR" && ok "a step waiting on a task's landing is held, its make owe named" || no "a landing's wait passed" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; out=$(owe_cmd owe "$FIX" "tick 490 T53" "490 T51 landed") || rc=$?
[ "$rc" -eq 2 ] && seen out -qF 'WHEN="landed:490 T51"' && ok "make owe refuses a landing said in words, its condition named" || no "a landing in words was owed" "(rc=$rc) $out"
out=$(owe_cmd owe "$FIX" "resume the close-out" "landed:490 T54")
rc=0; final_stop "$wait54" || rc=$?
[ "$rc" -eq 0 ] && ok "...and once the landing is owed the Stop passes" || no "an owed landing was still held" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "I'm waiting on 490 T51.
LANDING_OK:" || rc=$?
[ "$rc" -eq 2 ] && grep -q "LANDING_OK WITH NO REASON" "$HOOK_ERR" && ok "LANDING_OK with no reason is held" || no "a bare LANDING_OK passed" "(rc=$rc)"
rc=0; final_stop "I'm waiting on 490 T51.
LANDING_OK: the runner goes on from it" || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "LANDING_OK" "$GUARD_LOG_ROOT" && ok "...and with one passes, recorded" || no "the landing escape" "(rc=$rc)"

echo "18b. a task HELD FOR THE GM whose waits have landed is named to the session once (501 T17: 495 T43, two days untold)"
# GUARD_EDIT_OK: feature 501 T17 - new cases for the ready-for-the-GM rule
mkdir -p "$FIX/specs/open/features/495-x"
printf -- '- [x] T42 the lists\n- [ ] T43 (waits: T42 lands) HELD FOR THE GM: his review of the lists\n' > "$FIX/specs/open/features/495-x/tasks.md" && task_files "$FIX/specs/open/features/495-x"
printf '%s\n' '{"kind": "question", "status": "kept", "question": "the question lists are ready for his review (495 T43)", "source": "x"}' > "$FIX/specs/open/features/495-x/gm-review.jsonl"
: > "$TR"
rc=0; final_stop "Landed 495 T42." || rc=$?
first=$(cat "$HOOK_ERR")
rc2=0; final_stop "Landed 495 T42." || rc2=$?
[ "$rc" -eq 2 ] && seen first -q "READY FOR THE GM" && seen first -qF "495 T43 (495#0)" && seen first -qF "make gm-answered ID=495#0" && ! grep -q "READY FOR THE GM" "$HOOK_ERR" && ok "a GM-held task whose wait landed is named once, its question and make gm-answered with it" || no "a ready GM-held task went untold or was told twice" "(rc=$rc rc2=$rc2) $first $(cat "$HOOK_ERR")"
rm -rf "$FIX/specs/open/features/495-x" "$TR" "$FIXG/karo-gm-questions.jsonl"

echo "19. a FILING waits on nothing: make owe refuses one put off, and a Stop on unfiled filings is held (494 T51: 2026-12-19's fifteen minutes of held filings)"
# GUARD_EDIT_OK: feature 494 T51 - new cases for the filing refusal and the unfiled Stop rule
# Asserts COORDINATOR_KEPT_AWAKE.wait_for_conditions.
rc=0; out=$(owe_cmd owe "$FIX" "the runner resumed 496 T21 past its hold" "2026-12-19T02:05" "with no promotion check running: make task-add F=494 KIND=mechanism/tooling") || rc=$?
[ "$rc" -eq 2 ] && seen out -qxF "  make task-add F=494 KIND=mechanism/tooling" && ok "a filing put off is refused, its command named" || no "a filing was owed" "(rc=$rc) $out"
rc=0; out=$(owe_cmd owe "$FIX" "" "2026-12-19T02:05" "make task-add F=494" "its title waits on the GM") || rc=$?
[ "$rc" -eq 0 ] && grep -rlq "FILING_WAITS_OK" "$GUARD_LOG_ROOT" && ok "...and with FILING_WAITS_OK's reason is owed, recorded" || no "the filing escape" "(rc=$rc) $out"
# the Makefile's own call, run in a repository of its own whose guard is a stand-in that prints its arguments: WHAT= reaches it as written, a
# `$(cat ...)` in it unread. Never in this tree with a stand-in tools directory: make's first step points one at the coordinator's tree, so from
# any other the real guard answered and the case wrote its item to the real owed list (526 T43)
REPO=$(cd "$HERE/../.." && pwd); mkdir -p "$WORLD/own/scripts/hooks"; git -C "$WORLD/own" init -q
printf '#!/bin/sh\nprintf "%%s\\n" "$@"\n' > "$WORLD/own/scripts/hooks/karo-guard.sh"; chmod +x "$WORLD/own/scripts/hooks/karo-guard.sh"
out=$(env -u MAKEFLAGS make -s -C "$WORLD/own" -f "$REPO/Makefile" owe WHAT='make task-add TITLE="$(cat /j/t.txt)"' NOTE=n WHEN=later FILING_WAITS_OK="two words" 2>&1) || true
[ "$(tail -n 4 <<< "$out")" = 'n
later
make task-add TITLE="$(cat /j/t.txt)"
two words' ] && ok "make owe hands on WHAT= as written" || no "make owe lost WHAT=" "$out"
gitc() { git -C "$FIX" -c user.name=t -c user.email=t@t "$@"; }
mkdir -p "$FIX/.settings" "$FIX/specs/open/features/494-x"; mkdir -p "$FIX/.settings" && : > "$FIX/.settings/switches.toml"
echo "- [ ] T01 one" > "$FIX/specs/open/features/494-x/tasks.md" && task_files "$FIX/specs/open/features/494-x"; gitc add .settings specs; gitc commit -qm "base"; gitc branch staging
: > "$TR"; turn_starts "1970-01-12T13:46:41.000Z"
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 0 ] && ok "a tree whose filings staging holds passes" || no "a filed tree was held" "(rc=$rc) $(cat "$HOOK_ERR")"
for i in 2 3 4; do echo "- [ ] T0$i more" >> "$FIX/specs/open/features/494-x/tasks.md" && task_files "$FIX/specs/open/features/494-x" add; gitc add specs; gitc commit -qam "494 T0$i: its line"; done
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 2 ] && grep -q "FILINGS NOT FILED" "$HOOK_ERR" && grep -q "make file-staged COMMITTED=1" "$HOOK_ERR" && ok "commits staging lacks hold the Stop, the filing named" || no "unfiled commits passed" "(rc=$rc) $(cat "$HOOK_ERR")"
echo "a note" >> "$FIX/specs/open/features/494-x/tasks/F494.T04.md"
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 2 ] && grep -qF 'make file-staged MSG="<subject>"' "$HOOK_ERR" && ok "...and a kept file's edit" || no "an unfiled edit passed" "(rc=$rc) $(cat "$HOOK_ERR")"
# GUARD_EDIT_OK: S2047 - a new task's file, not yet added, holds the Stop, its filing naming it
echo "a new task" > "$FIX/specs/open/features/494-x/tasks/F494.T05.md"
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 2 ] && grep -qF 'FILES="specs/open/features/494-x/tasks/F494.T05.md"' "$HOOK_ERR" && ok "...and a new task's file, named in the filing (S2047)" || no "a new task's file passed" "(rc=$rc) $(cat "$HOOK_ERR")"
rm "$FIX/specs/open/features/494-x/tasks/F494.T05.md"
rc=0; listed_stop "Done." '[{"id":"b1","type":"shell","command":"make file-staged MSG=x"}]' || rc=$?
[ "$rc" -eq 0 ] && ok "...while a running filing passes it" || no "a running filing was held" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "Done." || rc=$?
owe_cmd stop-pass "$FIX" unfiled "the GM reads it first" > /dev/null
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 0 ] && ok "make stop-pass RULE=unfiled passes the filings it named" || no "the unfiled pass" "(rc=$rc) $(cat "$HOOK_ERR")"
# GUARD_EDIT_OK: feature 499 T82 - a tree left behind staging by an uncommitted file of its own, the file and its filing named
gitc commit -qam "494 T04: a note"; H=$(gitc rev-parse HEAD); B=$(gitc rev-parse staging)
gitc checkout -q --detach "$B"; echo x > "$FIX/other.md"; gitc add other.md; gitc commit -qm "another hand-in"; gitc cherry-pick "$B..$H" >/dev/null
mkdir -p "$FIX/specs/open/features/500-y"; echo "a note" > "$FIX/specs/open/features/500-y/notes.txt"; gitc add specs; gitc commit -qm "a note"
gitc branch -f staging HEAD; gitc checkout -q --detach "$H"; mkdir -p "$FIX/specs/open/features/500-y"; echo "a note" > "$FIX/specs/open/features/500-y/notes.txt"
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 2 ] && grep -q "the tree is behind staging" "$HOOK_ERR" && grep -qF 'FILES="specs/open/features/500-y/notes.txt"' "$HOOK_ERR" && ok "a tree left behind names the file that holds it and its filing (499 T82)" || no "a tree left behind passed" "(rc=$rc) $(cat "$HOOK_ERR")"

echo "7b. a lapse admitted to the GM with nothing that mends it (526 T43)"
# Asserts GM_ESCALATIONS_FILTERED.lapse_mended.
# a stand-in for the small model: the first read finds the problem named in $LAPSE_ANSWER unanswered, each later one says it stands
BIN=$WORLD/lapse; mkdir -p "$BIN"; cat > "$BIN/claude" <<'EOF'
#!/bin/sh
case "$*" in
  *'"problems"'*) r='{"problems":[{"sentence":"That was too slow on my part.","answer":"'$LAPSE_ANSWER'"}]}' ;;
  *) r='{"verdict":"HOLD","whose":"session"}' ;;
esac
jq -nc '{result:$ARGS.positional[0]}' --args -- "$r"
EOF
chmod +x "$BIN/claude"
printf '{"type":"user","origin":{"kind":"human"},"message":{"content":"how is it going?"}}\n' > "$BIN/tr.jsonl"
lapse() { # lapse <session> <the answer the model finds>
  jq -nc '{session_id:$ARGS.positional[0],cwd:$ARGS.positional[1],transcript_path:$ARGS.positional[2],background_tasks:[{id:"b1"}],last_assistant_message:"It waited 20 minutes. That was too slow on my part."}' --args -- "$1" "$FIX" "$BIN/tr.jsonl" \
    | ( cd "$FIX" && env -u KARO_LANE_AGENT -u CLAUDE_CODE_CHILD_SESSION CLAUDE_CODE_ENTRYPOINT=cli PATH="$BIN:$PATH" LAPSE_ANSWER="$2" "$HOOK" lapse 2>"$HOOK_ERR" >/dev/null ); }
rc=0; lapse lapse-1 none || rc=$?
[ "$rc" -eq 2 ] && grep -q "NO FIX NAMED" "$HOOK_ERR" && grep -q "  That was too slow on my part" "$HOOK_ERR" && ok "a lapse with nothing that mends it wakes the session with its sentence" || no "an admitted lapse passed" "(rc=$rc) $(cat "$HOOK_ERR")"
lapse lapse-1 none; grep -q "NO FIX NAMED" "$HOOK_ERR" && no "the same message was held twice" || ok "...once a message"
lapse lapse-2 "filed as T9"; grep -q "NO FIX NAMED" "$HOOK_ERR" && no "a lapse with its task named was held" "$(cat "$HOOK_ERR")" || ok "...and a lapse with its task named passes"

echo "7c. a correction of the GM's with no question of our lists named for it (S1784)"
# Asserts GM_ESCALATIONS_FILTERED.correction_names_question.
cat > "$BIN/claude" <<'EOF'
#!/bin/sh
case "$*" in
  *'"problems"'*) r='{"problems":[]}' ;;
  *'"again"'*) r='{"why":"new","again":"none"}' ;;
  *) r='{"work":"the filing","wrong":"its kind","words":"Why was it filed as docs?","verdict":"HOLD"}' ;;
esac
jq -nc '{result:$ARGS.positional[0]}' --args -- "$r"
EOF
printf '{"type":"user","origin":{"kind":"human"},"message":{"content":"Why was it filed as docs?"}}\n' > "$BIN/tr.jsonl"
mkdir -p "$FIX/docs/process/question-lists"; printf '# Hooks\n\n## 2. Is it right?\n' > "$FIX/docs/process/question-lists/hooks.md"
rc=0; lapse miss-1 none || rc=$?
[ "$rc" -eq 0 ] && [ ! -s "$HOOK_ERR" ] && ok "a correction of the GM's wakes nobody" || no "a correction woke the session" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd question-misses "$FIX"); seen out -q '#1 the filing: "Why was it filed as docs?"' && ok "...and is kept with his words" || no "a correction left no row" "$out"
# the tree section 19 left behind is let pass by name, so that this Stop is judged by the correction alone
owe_cmd stop-pass "$FIX" unfiled "left by section 19" > /dev/null
rc=0; final_stop "Done." || rc=$?
[ "$rc" -eq 0 ] && ok "...the next Stop passes while no question is named" || no "an unanswered miss held the Stop" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd question-miss "$FIX" 1 hooks 7 "it asks of the hook alone" "" "" ""); seen out -q "is no question of" && ok "...a question that is not there is refused" || no "a question that is not there was taken" "$out"
owe_cmd question-miss "$FIX" 1 hooks 2 "it asks of the hook alone" "" "" "" > /dev/null
out=$(owe_cmd question-day "$FIX" 2026-01-01T00:00:00Z ""); [ -f "$out" ] && grep -q "list=hooks q=2" "$out" && ok "...and the day's page names the question" || no "the day left no page" "$out"
out=$(prompt_call); seen out -q "What the GM corrected of late" && ok "...whose path the next prompt gives the session" || no "the page was not told of" "$out"
out=$(prompt_call); seen out -q "What the GM corrected of late" && no "the page was told of twice" "$out" || ok "...once"

echo "7d. a complaint of the GM's is not called done before its test passes (S1842)"
# Asserts GM_ESCALATIONS_FILTERED.complaint_proved.
cat > "$BIN/claude" <<'EOS'
#!/bin/sh
case "$*" in
  *'"problems"'*) r='{"problems":[]}' ;;
  *'"complains"'*) r='{"complains":"the lines","words":"still super chatty","called":"chatty, chattiness","gone":"no line with no news","same":"none","verdict":"HOLD"}' ;;
  *) r='{"work":"none","wrong":"none","words":"none","verdict":"PASS"}' ;;
esac
jq -nc '{result:$ARGS.positional[0]}' --args -- "$r"
EOS
printf '{"type":"user","origin":{"kind":"human"},"message":{"content":"This is still super chatty."}}\n' > "$BIN/tr.jsonl"
rc=0; lapse complaint-1 none || rc=$?
[ "$rc" -eq 0 ] && [ ! -s "$HOOK_ERR" ] && ok "a complaint of the GM's wakes nobody" || no "a complaint woke the session" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd complaints "$FIX"); seen out -q '#1 open since .*"still super chatty"' && ok "...and is on record in their words" || no "a complaint left no row" "$out"
rc=0; final_stop "The chattiness is fixed." || rc=$?
[ "$rc" -eq 2 ] && grep -q "COMPLAINT NOT PROVED DONE" "$HOOK_ERR" && ok "...a message that calls it done is refused" || no "an open complaint was called done" "(rc=$rc) $(cat "$HOOK_ERR")"
rc=0; final_stop "The chattiness is not fixed yet." || rc=$?
[ "$rc" -eq 0 ] && ok "...and one that says how it stands passes" || no "a true word on a complaint was refused" "(rc=$rc) $(cat "$HOOK_ERR")"
out=$(owe_cmd complaint-sources "$FIX" ID=1 "SOURCES=notices=9 S7"); seen out -q "is for one that is tried" && ok "...no fix is chosen before its number stands" || no "a fix was chosen with no number" "$out"
owe_cmd complaint-verdict "$FIX" ID=1 VERDICT=DROPPED "WHY=the GM said to leave it" > /dev/null
rc=0; final_stop "So the chattiness is gone." || rc=$?
[ "$rc" -eq 0 ] && ok "...nor is one the GM dropped held" || no "a dropped complaint held the Stop" "(rc=$rc) $(cat "$HOOK_ERR")"

echo "7z. a turn that the GM did not start opens with the line on what to tell them (S153)"
# Asserts GM_ESCALATIONS_FILTERED.unasked_turn_quiet.
# the owed list of the sections above is set aside, so that the line is judged alone
rm -f "$FIXG/karo-owed.jsonl"
TURNS=$(mktemp); printf '{"type":"system","subtype":"turn_duration"}\n' > "$TURNS"
prompted() { # prompted <prompt> -> what the prompt hook prints over a transcript whose last turn has ended
  jq -nc '{session_id:"t1",prompt:$ARGS.positional[0],transcript_path:$ARGS.positional[1]}' --args -- "$1" "$TURNS" \
    | ( cd "$FIX" && env -u KARO_LANE_AGENT "$HOOK" UserPromptSubmit 2>/dev/null ); }
out=$(prompted "<task-notification><task-id>b1</task-id>")
seen out -q "The GM did not start this turn" && ok "a job's end says it" || no "a job's end said nothing" "$out"
out=$(prompted "how is it going?")
seen out -q "The GM did not start this turn" && no "the GM's own prompt was given it" "$out" || ok "...and the GM's own prompt does not"
# S1832: a hook's wake says on the screen what came, and the session is asked for its one line on it
# Asserts GM_ESCALATIONS_FILTERED.wake_said.
WAKE=$(printf '%s\n' "<task-notification>" "<summary>Stop hook feedback</summary>" "</task-notification>" "<system-reminder>" \
  'Stop hook blocking error from command "Stop": watchdog: a builder tree is free' "</system-reminder>")
out=$(prompted "$WAKE")
[ "$(jq -r .systemMessage <<< "$out")" = "Woken: a builder tree is free" ] && ok "a hook's wake shows the GM what came" || no "a hook's wake shows nothing" "$out"
seen out -q "then end with one line on it" && ok "...and asks the session whether it was needed" || no "no verdict is asked for" "$out"
out=$(prompted "Go on")
[ -z "$out" ] && ok "...and the GM's prompt after it lists nothing as held" || no "the GM's prompt was told of held texts" "$out"
# Asserts GM_REVIEW_AFTER_LANDING.whole_list_on_return.
# Asserts GM_REVIEW_AFTER_LANDING.answer_closes.
printf '%s\n' '{"utc": "2026-12-01T00:00:00Z", "id": "Q1", "event": "asked", "question": "which wall is his?", "source": "s", "level": "normal", "about": "S77", "waits": "S78"}' \
  '{"utc": "2026-12-01T00:00:00Z", "id": "Q1", "event": "kept", "reason": "his"}' \
  '{"utc": "2026-12-01T00:00:00Z", "id": "Q2", "event": "asked", "question": "the gate was made wider", "source": "s", "level": "know", "about": "", "waits": ""}' > "$FIXG/karo-gm-questions.jsonl"
out=$(prompted "I'm back. S77 looks fine.")
seen out -q "THE GM IS BACK" && seen out -qF "Q1 (normal; waits on it: S78): which wall is his?" && seen out -q "Q2 (know)" && seen out -q "HIS MESSAGE MAY ANSWER Q1" && ok "his return hands the session the whole open list, and the question he may have answered" || no "his return was handed no list" "$out"
rc=0; final_stop 'All of it landed.' || rc=$?
[ "$rc" -eq 2 ] && grep -q "QUESTIONS WAIT ON THE GM" "$HOOK_ERR" && grep -q "HIS MESSAGE MAY ANSWER Q1. Close each" "$HOOK_ERR" && ! grep -q "Q2" "$HOOK_ERR" && ok "...and an answer to him that leaves them out is refused, but not for the know one" || no "an answer without the list passed" "(rc=$rc) $(cat "$HOOK_ERR")"
rm -f "$FIXG/karo-gm-questions.jsonl"
rm -f "$TURNS"

echo "8. outside a work tree the hook does nothing"
OUT=$(mktemp -d)
rc=0; printf '{"session_id":"t1"}' | ( cd "$OUT" && "$HOOK" stop 2>/dev/null ) || rc=$?
[ "$rc" -eq 0 ] && ok "stop is silent outside a git tree" || no "stop fired outside a git tree" "(rc=$rc)"
rm -rf "$OUT"

echo
echo "escalation-hooks: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
