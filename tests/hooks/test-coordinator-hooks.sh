#!/usr/bin/env bash
# test-coordinator-hooks.sh - prove coordinator-hooks still bites (feature 461 T129): the MAIN session, in a clone with a builder
# pool, is refused COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes, a write of specs/open/features/<feature>/spec.md or plan.md, naming the spec-cycle dispatch, COORDINATOR_ONLY_ORCHESTRATES.code_writes, a write under rust/ or
# scripts/, naming make builder-brief, COORDINATOR_ONLY_ORCHESTRATES.carries, make carry in its clone without CARRY_HERE_OK, and (461 T255) an Edit or Write of any
# other file but tasks.md, request.md, the reviewer notes and the ledger, and a script over the lane's logs; a shell write is
# judged as an Edit is; (477 T273) a small Edit of a .md doc passes, told its make file-staged filing. Never refused: request.md, tasks.md, the reviewer notes, the review ledger, scratch, a pool tree's
# files, every call of a subagent, a clone with no pool. Each escape passes with a reason of two words, is refused bare, and is in the guard log.
# Red when the guard's refusals are removed: every `blocked` case then exits 0.
# Run: tests/hooks/test-coordinator-hooks.sh   (exit 0 = all green)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/main-session.sh"  # what the session above exported, cleared (S2850)
HOOK="$(cd "$(dirname "$0")" && pwd)/coordinator-hooks.sh"
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
W=$(cd "$W" && pwd -P)
export GUARD_LOG_DIR="$W/log" KARO_PERMIT_NOW=1000
C="$W/c"; T="$W/c-t1"
mkdir -p "$C/.git" "$C/specs/open/features/461-lane" "$C/specs/open/features/449-rust-codebase" "$C/rust/guard/src" "$C/scripts" "$C/.settings" "$C/.tooling/logs/review-ledger" "$T/rust/guard/src" "$W/scratch"
export COORDINATOR_ROOT="$C"
for f in specs/open/features/461-lane/spec.md specs/open/features/461-lane/plan.md specs/open/features/461-lane/request.md specs/open/features/461-lane/tasks.md rust/guard/src/lib.rs scripts/x.sh; do echo x > "$C/$f"; done
pool() { printf '{"trees": [{"tree": "%s", "feature": "461", "tasks": ["T1"], "since": ""}]}\n' "$T" > "$C/.git/builder-pool.json"; }
pool
ERR="$W/err"; PASS=0; FAIL=0

edit_ev() { jq -nc --arg t "${2:-Edit}" --arg f "$1" --arg c "$C" --arg a "${3:-}" '{tool_name: $t, cwd: $c, tool_input: {file_path: $f, old_string: "x", new_string: "y", content: "y"}} + (if $a == "" then {} else {agent_id: $a} end)'; }
bash_ev() { jq -nc --arg x "$1" --arg c "${2:-$C}" --arg a "${3:-}" '{tool_name: "Bash", cwd: $c, tool_input: {command: $x}} + (if $a == "" then {} else {agent_id: $a} end)'; }
check() { # label expected payload [words the refusal holds]
  local rc; printf '%s' "$3" | "$HOOK" pretool >/dev/null 2>"$ERR"; rc=$?
  if [ "$2" = ok ] && [ "$rc" -eq 0 ]; then echo "  ok      $1"; PASS=$((PASS+1))
  elif [ "$2" = blocked ] && [ "$rc" -ne 0 ] && grep -qF -- "${4:-BLOCKED}" "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2${4:+ naming '$4'}, rc=$rc): $(head -c 300 "$ERR")"; FAIL=$((FAIL+1)); fi
}

echo "1. COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes THE MAIN SESSION'S WRITE OF A SPEC OR A PLAN"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes.
check "Edit of spec.md"                  blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'subagent_type: "spec-cycle", run_in_background: true, prompt: "TREE='
check "Edit of plan.md"                  blocked "$(edit_ev "$C/specs/open/features/461-lane/plan.md")" 'BLOCKED: specs/open/features/461-lane/plan.md'
check "Write of a new feature's spec.md" blocked "$(edit_ev "$C/specs/open/features/463-new/spec.md" Write)" 'FEATURE=463'
check "the Edit refusal names the permit" blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'COORDINATOR_EDIT_OK="<why: 2+ words, 8+ characters>" true'
check "sed -i on plan.md"                blocked "$(bash_ev "sed -i 's/a/b/' specs/open/features/461-lane/plan.md")" 'before the command'
check "a heredoc append to spec.md"      blocked "$(bash_ev $'cat >> specs/open/features/461-lane/spec.md <<\'EOF\'\n## Amendment\nEOF')" 'spec-cycle'
check "a python edit of plan.md"         blocked "$(bash_ev $'python3 - <<\'PY\'\np=\'specs/open/features/461-lane/plan.md\'\ns=open(p).read()\nopen(p,\'w\').write(s)\nPY')" 'specs/open/features/461-lane/plan.md'
check "the refusal names a first spec and the Review history line as the agent's" blocked "$(bash_ev "echo '- 2026-11-28, round 2: FAITHFUL.' >> specs/open/features/461-lane/spec.md")" "a new feature's first spec and each Review history line"
check "the dispatch it names carries the tree" blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" "prompt: \"TREE=$C FEATURE=461 "
check "a merge's conflicted file is named as needing no escape" blocked "$(bash_ev $'python3 - <<\'PY\'\np=\'specs/open/features/461-lane/plan.md\'\ns=open(p).read().replace(\'=======\',\'\')\nopen(p,\'w\').write(s)\nPY')" 'a file a merge left conflicted passes without it'

echo
echo "2. COORDINATOR_ONLY_ORCHESTRATES.code_writes THE MAIN SESSION'S WRITE OF CODE"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.code_writes.
check "Edit under rust/"                 blocked "$(edit_ev "$C/rust/guard/src/lib.rs")" 'make builder-brief T=<task> F=<feature> KIND=fix'
check "Write under scripts/"             blocked "$(edit_ev "$C/scripts/new.sh" Write)" "the coordinating session's own code changes go to a builder"
check "a redirect under rust/, after a cd" blocked "$(bash_ev 'cd rust/guard && echo x > src/lib.rs')" 'BLOCKED: rust/guard/src/lib.rs'
check "cp into scripts/"                 blocked "$(bash_ev "cp $W/scratch/x.sh scripts/x.sh")" 'BLOCKED: scripts/x.sh'
check "a python edit of a rust file"     blocked "$(bash_ev $'python3 - <<\'PY\'\np=\'rust/guard/src/lib.rs\'\nopen(p,\'w\').write(\'y\')\nPY')" 'rust/guard/src/lib.rs'

echo
echo "3. COORDINATOR_ONLY_ORCHESTRATES.carries make carry IN THE CLONE"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.carries.
check "make carry"                       blocked "$(bash_ev 'make carry FROM=/x COMMIT=abc')" 'CARRY_HERE_OK="<why: 2+ words, 8+ characters>" make carry'
check "make -C <clone> carry from a tree" blocked "$(bash_ev "make -C $C carry FROM=/x" "$T")" 'BLOCKED: make carry'
check "make carry in a pool tree"        ok "$(bash_ev "cd $T && make carry FROM=/x")"
check "a mention of carry"               ok "$(bash_ev 'grep -n carry Makefile')"
check "make builder-done"                ok "$(bash_ev 'make builder-done T=T1 F=461 MSG="carry it"')"

echo
echo "4. NEVER REFUSED"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.log_scripts.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.other_writes.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits.
check "Edit of request.md"               ok "$(edit_ev "$C/specs/open/features/461-lane/request.md")"
check "Edit of tasks.md (a tag by hand)" ok "$(edit_ev "$C/specs/open/features/461-lane/tasks.md")"
check "Edit of the reviewer notes"       ok "$(edit_ev "$C/docs/process/reviewer-notes.md")"
check "Edit of the review ledger"        ok "$(edit_ev "$C/.tooling/logs/review-ledger/2026-10.md")"
check "Write in the clone's git dir"     ok "$(edit_ev "$C/.git/karo-reports/461-T1.md" Write)"
check "Write in scratch"                 ok "$(edit_ev "$W/scratch/rust/x.rs" Write)"
check "Edit in a pool tree"              ok "$(edit_ev "$T/rust/guard/src/lib.rs")"
check "a heredoc append to request.md"   ok "$(bash_ev $'cat >> specs/open/features/461-lane/request.md <<\'EOF\'\n## The GM\n> edit rust/x.rs and plan.md\nEOF')"
check "a python edit of tasks.md"        ok "$(bash_ev $'python3 - <<\'PY\'\np=\'specs/open/features/461-lane/tasks.md\'\nopen(p,\'w\').write(\'y\')\nPY')"
check "an append to the reviewer notes" ok "$(bash_ev 'echo note >> docs/process/reviewer-notes.md')"
check "a git discard of a dev/ file"     ok "$(bash_ev 'git checkout -- .tooling/logs/guard-messages.tsv')"
check "make task-add"                    ok "$(bash_ev 'make task-add F=461 TITLE="a guard, rust/guard/src"')"
check "make ledger-owed"                 ok "$(bash_ev 'make ledger-owed F=461')"
check "a build under rust/"              ok "$(bash_ev 'cd rust && cargo build 2> /tmp/t129-build.log')"
check "a read of plan.md"                ok "$(bash_ev 'grep -n D13 specs/open/features/461-lane/plan.md')"

check "a one-line read of the pool's log" ok "$(bash_ev 'grep T1 .git/builder-pool.log | tail -3')"
check "make task-time"                   ok "$(bash_ev 'make task-time SINCE=24h')"
check "a one-line read among git calls"  ok "$(bash_ev "git fetch -q origin; git rev-list --count origin/main..develop; tail -n 3 .git/karo-lane/lane.jsonl; git status --short | grep -v x | head -4")"
check "a filing naming a log"            ok "$(bash_ev 'make task-add F=461 TITLE="a python3 over .git/karo-events | sort | uniq"')"

echo
echo "4b. COORDINATOR_ONLY_ORCHESTRATES.other_writes ANY OTHER FILE OF THE CLONE, AND A SCRIPT OVER THE LOGS (461 T255)"
check "Write of a docs/process/audits entry"      blocked "$(edit_ev "$C/docs/process/audits/lane-end-carry-tries.md" Write)" 'make builder-brief T=<task> F=<feature> KIND=fix'
check "Edit of plan-done.md"             blocked "$(edit_ev "$C/specs/open/features/461-lane/plan-done.md")" 'BLOCKED: specs/open/features/461-lane/plan-done.md - a generated file, so not the session'"'"'s small doc edit.'
check "Edit of the Makefile"             blocked "$(edit_ev "$C/Makefile")" 'a sync merge, a stale done ref.'
check "the refusal names the kept files" blocked "$(edit_ev "$C/.gitignore")" 'a feature'"'"'s tasks.md and request.md, docs/process/reviewer-notes.md, docs/process/coverage.jsonl, .tooling/logs/review-ledger/, .settings/status-line.jinja, a conversion'"'"'s citation-trials figures and a small Edit of a .md doc'
check "S1872 a queue.txt, which nothing reads" blocked "$(edit_ev "$C/specs/open/features/449-rust-codebase/queue.txt")" "tasks.md and request.md"
check "483 T64 a conversion's run figures, the session's"  ok "$(edit_ev "$C/docs/process/CLOSE_OUT_RUN_BY_SCRIPT/measurements/2026-12-15/citation-trials/NO_POLLING.md" Write)"
check "502 T02 the status line's format, the session's to edit" ok "$(edit_ev "$C/.settings/status-line.jinja" Write)"
check "a shell append to another note"   blocked "$(bash_ev 'echo note >> specs/open/features/449-rust-codebase/port-talk-handoff.md')" 'BLOCKED: specs/open/features/449-rust-codebase/port-talk-handoff.md - a shell write'
check "COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits a small Edit of a note (477 T273)" ok "$(edit_ev "$C/specs/open/features/449-rust-codebase/port-talk-handoff.md")"
check "COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits a Write of a doc: the direct route first" blocked "$(edit_ev "$C/docs/process/audits/x.md" Write)" 'the Edit tool, at most 6 lines and 1200 bytes a side, no quotation changed or added, then  make file-staged MSG="<subject>" FILES="docs/process/audits/x.md"'
check "COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits an Edit adding a quotation (477 T306)" blocked "$(edit_ev "$C/docs/process/audits/x.md" | jq -c '.tool_input.new_string = "the GM: \"new words\""')" 'BLOCKED: docs/process/audits/x.md - it adds a quotation, so not the session'"'"'s small doc edit.'
check "a heredoc into docs/process/audits (T260)" blocked "$(bash_ev $'cat > docs/process/audits/x.md <<\'EOF\'\n# x\nEOF')" 'before the command'
check "a loop over the lane's attempts"  blocked "$(bash_ev 'git fetch -q; for f in .git/karo-lane/attempts/*.log; do tail -1 $f; done')" 'KIND=measurement'
check "a python script over the events"  blocked "$(bash_ev $'python3 - <<\'PY\'\nprint(sum(1 for l in open(\'.git/karo-events/461.jsonl\')))\nPY')" 'KIND=measurement'
check "a tally over the pool's log"      blocked "$(bash_ev 'grep hand-in .git/builder-pool.log | cut -d" " -f2 | sort | uniq -c')" 'model: "sonnet"'
check "jq over the lane's log"           blocked "$(bash_ev "jq -s length .git/karo-lane/lane.jsonl")" 'BLOCKED: a script over the lane'"'"'s logs'
KARO_PERMIT_NOW=100 check "the escape passes the script (its permit long past by section 6)"     ok "$(bash_ev 'COORDINATOR_EDIT_OK="a figure checked twice" jq -s length .git/karo-lane/lane.jsonl')"
check "a subagent's script passes"       ok "$(bash_ev "jq -s length .git/karo-lane/lane.jsonl" "$C" a5dd43c87068bca07)"

echo
echo "5. A SUBAGENT'S EVERY CALL PASSES"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.main_session_alone.
check "a builder's Edit under rust/"     ok "$(edit_ev "$C/rust/guard/src/lib.rs" Edit a5dd43c87068bca07)"
check "an agent's Edit of spec.md"       ok "$(edit_ev "$C/specs/open/features/461-lane/spec.md" Edit a5dd43c87068bca07)"
check "an agent's sed on plan.md"        ok "$(bash_ev "sed -i 's/a/b/' specs/open/features/461-lane/plan.md" "$C" a5dd43c87068bca07)"
check "an agent's make carry"            ok "$(bash_ev 'make carry FROM=/x' "$C" a5dd43c87068bca07)"

echo
echo "6. THE ESCAPES: a reason of two words passes and is recorded, a bare token is refused"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.escapes_separate.
check "CARRY_HERE_OK bare"               blocked "$(bash_ev 'CARRY_HERE_OK=1 make carry FROM=/x')" 'CARRY_HERE_OK with no reason given'
check "CARRY_HERE_OK with a reason"      ok "$(bash_ev 'CARRY_HERE_OK="the lane stopped on it" make carry FROM=/x')"
check "COORDINATOR_EDIT_OK bare"         blocked "$(bash_ev "COORDINATOR_EDIT_OK=x sed -i 's/a/b/' specs/open/features/461-lane/plan.md")" 'COORDINATOR_EDIT_OK with no reason given'
check "no permit yet: the Edit is refused" blocked "$(edit_ev "$C/rust/guard/src/lib.rs")"
check "COORDINATOR_EDIT_OK in the command" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' specs/open/features/461-lane/plan.md")"
check "the permit: an Edit within ten minutes" ok "$(edit_ev "$C/rust/guard/src/lib.rs")"
KARO_PERMIT_NOW=1600 check "the permit ended: refused again" blocked "$(edit_ev "$C/rust/guard/src/lib.rs")"
KARO_PERMIT_NOW=5000 check "the reason stated alone" ok "$(bash_ev 'COORDINATOR_EDIT_OK="a guard locked me out" true')"
KARO_PERMIT_NOW=5001 check "the permit it opened" ok "$(edit_ev "$C/specs/open/features/461-lane/spec.md")"
KARO_PERMIT_NOW=5001 check "the edit's reason does not carry" blocked "$(bash_ev 'COORDINATOR_EDIT_OK="two words" make carry FROM=/x')" 'BLOCKED: make carry'
logged() { cat "$GUARD_LOG_DIR"/*.json | jq -es --arg e "$1" --arg r "$2" --arg d "$3" 'any(.[]; .guard == "coordinator" and .event == $e and .rule == $r and (.detail | contains($d)))' >/dev/null; }
while IFS='|' read -r ev rule detail; do
  if logged "$ev" "$rule" "$detail"; then echo "  ok      the guard log holds $ev $rule ($detail)"; PASS=$((PASS+1))
  else echo "  FAIL    the guard log holds no $ev $rule ($detail)"; FAIL=$((FAIL+1)); fi
done <<'ROWS'
escaped|carry-here-ok|the lane stopped on it
escaped|coordinator-edit-ok|one typo fixed
passed|coordinator-edit-ok-unheld|a guard locked me out
escaped|coordinator-permit|rust/guard/src/lib.rs: one typo fixed
blocked|CARRY_HERE_OK-no-reason|make carry
blocked|COORDINATOR_EDIT_OK-no-reason|sed -i
blocked|spec|specs/open/features/461-lane/spec.md
blocked|code|rust/guard/src/lib.rs
blocked|other|docs/process/audits/lane-end-carry-tries.md
blocked|logs|jq -s length
blocked|carry|make carry FROM=/x
ROWS
# 483 T65: a reason no rule held the call for is no escape
if logged escaped coordinator-edit-ok "a guard locked me out"; then echo "  FAIL    a permit's opening is logged as an escape"; FAIL=$((FAIL+1)); else echo "  ok      a permit's opening is no escape in the guard log"; PASS=$((PASS+1)); fi

echo
echo "7. A CLONE WITH NO POOL: nobody to hand the work to"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.pool_required.
rm -f "$C/.git/builder-pool.json"
check "Edit under rust/"                 ok "$(edit_ev "$C/rust/guard/src/lib.rs")"
check "Edit of spec.md"                  ok "$(edit_ev "$C/specs/open/features/461-lane/spec.md")"
check "make carry"                       ok "$(bash_ev 'make carry FROM=/x')"
pool
check "the pool back: refused again"     blocked "$(edit_ev "$C/rust/guard/src/lib.rs")"

echo
echo "8. LIVE IN THE FULL CHAIN: every guard of the dispatcher on the same call (karo-guard PreToolUse, no --only)"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.code_writes.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.edit_permit.
# Asserts COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes.
CHAIN="$(dirname "$HOOK")/../../scripts/hooks/karo-guard.sh"
PERMIT="$C/.git/karo-coordinator-permit.json"
chain() { # label expected payload [words the refusal holds]
  local rc; printf '%s' "$3" | "$CHAIN" PreToolUse >/dev/null 2>"$ERR"; rc=$?
  if [ "$2" = ok ] && [ "$rc" -eq 0 ] && ! grep -qF BLOCKED "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  elif [ "$2" = blocked ] && [ "$rc" -eq 2 ] && grep -qF -- "$4" "$ERR"; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2${4:+ naming '$4'}, rc=$rc): $(head -c 300 "$ERR")"; FAIL=$((FAIL+1)); fi
}
: > "$PERMIT"
chain "COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes an Edit of spec.md"             blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'BLOCKED: specs/open/features/461-lane/spec.md - a spec or plan is drafted by an agent'
chain "COORDINATOR_ONLY_ORCHESTRATES.spec_and_plan_writes a heredoc append to plan.md"    blocked "$(bash_ev $'cat >> specs/open/features/461-lane/plan.md <<\'EOF\'\n### D99\nEOF')" 'BLOCKED: specs/open/features/461-lane/plan.md'
chain "COORDINATOR_ONLY_ORCHESTRATES.code_writes an Edit under scripts/"         blocked "$(edit_ev "$C/scripts/x.sh")" "BLOCKED: scripts/x.sh - the coordinating session's own code changes go to a builder"
chain "COORDINATOR_ONLY_ORCHESTRATES.code_writes sed -i under scripts/"          blocked "$(bash_ev "sed -i 's/a/b/' scripts/x.sh")" 'BLOCKED: scripts/x.sh'
chain "COORDINATOR_ONLY_ORCHESTRATES.other_writes a Write of a docs/process/audits entry" blocked "$(edit_ev "$C/docs/process/audits/x.md" Write)" 'BLOCKED: docs/process/audits/x.md - a whole-file Write'
chain "COORDINATOR_ONLY_ORCHESTRATES.small_doc_edits a small Edit of CLAUDE.md"      ok "$(edit_ev "$C/CLAUDE.md")"
chain "COORDINATOR_ONLY_ORCHESTRATES.log_scripts a script over the pool's log"   blocked "$(bash_ev "awk '{n++} END {print n}' .git/builder-pool.log")" 'BLOCKED: a script over the lane'"'"'s logs'
chain "COORDINATOR_ONLY_ORCHESTRATES.carries make carry"                     blocked "$(bash_ev 'make carry FROM=/x COMMIT=abc')" "BLOCKED: make carry in the coordinating session's clone"
chain "CARRY_HERE_OK with a reason"        ok "$(bash_ev 'CARRY_HERE_OK="the lane stopped on it" make carry FROM=/x')"
chain "CARRY_HERE_OK bare"                 blocked "$(bash_ev 'CARRY_HERE_OK=1 make carry FROM=/x')" 'CARRY_HERE_OK with no reason given'
chain "COORDINATOR_EDIT_OK in the command, a spec" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' specs/open/features/461-lane/plan.md")"
chain "COORDINATOR_EDIT_OK in the command, code" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' scripts/x.sh")"
chain "COORDINATOR_EDIT_OK bare"           blocked "$(bash_ev 'COORDINATOR_EDIT_OK=x true')" 'COORDINATOR_EDIT_OK with no reason given'
# a MENTION of the permit command opens no permit - a note quoting it, a search for it: the one escape that outlives its command
: > "$PERMIT"
chain "a request.md note quoting the permit command" ok "$(bash_ev $'cat >> specs/open/features/461-lane/request.md <<\'EOF\'\nrun COORDINATOR_EDIT_OK="two words here" true\nEOF')"
chain "a search for the permit command"    ok "$(bash_ev 'grep -rn "COORDINATOR_EDIT_OK=\"two words here\" true" specs')"
chain "an echo of it in quotes"            ok "$(bash_ev "echo 'COORDINATOR_EDIT_OK=\"two words here\" true'")"
if [ -s "$PERMIT" ]; then echo "  FAIL    a mention opened a permit"; FAIL=$((FAIL+1)); else echo "  ok      no mention opened a permit"; PASS=$((PASS+1)); fi
chain "so the Edit is still refused"       blocked "$(edit_ev "$C/specs/open/features/461-lane/spec.md")" 'COORDINATOR_EDIT_OK="<why: 2+ words, 8+ characters>" true'
# the permit command as the refusal prints it: through make-only, shell-check and the rest, and the permit open after it
KARO_PERMIT_NOW=9000 chain "the permit command"             ok "$(bash_ev 'COORDINATOR_EDIT_OK="a conflict to repair" true')"
KARO_PERMIT_NOW=9001 chain "the permit: an Edit of spec.md"  ok "$(edit_ev "$C/specs/open/features/461-lane/spec.md")"
KARO_PERMIT_NOW=9001 chain "the permit: an Edit under scripts/" ok "$(edit_ev "$C/scripts/x.sh")"
KARO_PERMIT_NOW=9001 chain "the permit is the Edit tool's: a shell write states its own reason" blocked "$(bash_ev "sed -i 's/a/b/' scripts/x.sh")" 'before the command'
KARO_PERMIT_NOW=9600 chain "the permit ended"               blocked "$(edit_ev "$C/scripts/x.sh")" 'BLOCKED: scripts/x.sh'
if logged escaped coordinator-permit "specs/open/features/461-lane/spec.md: a conflict to repair"; then echo "  ok      the chain's permit is in the guard log"; PASS=$((PASS+1)); else echo "  FAIL    the chain's permit is not in the guard log"; FAIL=$((FAIL+1)); fi

echo
echo "9. COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits A SUBAGENT DISPATCHED WITH NO BUILDER-BRIEF LINE (470 T13): its Edit or Write of the coordinator's tree"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.unbriefed_edits.
: > "$PERMIT"
AID=a5dd43c87068bca07
brief() { mkdir -p "$W/sess/subagents"; jq -nc --arg t "$1" '{type: "user", message: {role: "user", content: $t}}' > "$W/sess/subagents/agent-$AID.jsonl"; }
sub_ev() { edit_ev "$1" "${2:-Edit}" "$AID" | jq -c --arg s "$W/sess.jsonl" --arg k "${3:-general-purpose}" '. + {transcript_path: $s, agent_type: $k}'; }
brief "Fix the barracks Guesses tab in $C, then commit."
check "a hand-briefed builder's Edit under rust/" blocked "$(sub_ev "$C/rust/guard/src/lib.rs")" 'this subagent was dispatched with no BUILDER-BRIEF line'
check "its Write of a doc"                 blocked "$(sub_ev "$C/docs/x.md" Write)" 'make builder-brief T=<task> F=<feature> KIND=fix'
check "its Edit of tasks.md (kept)"        ok "$(sub_ev "$C/specs/open/features/461-lane/tasks.md")"
check "its Edit in a pool tree"            ok "$(sub_ev "$T/rust/guard/src/lib.rs")"
check "its Write of a report under the git directory" ok "$(sub_ev "$C/.git/karo-reports/461-T1.md" Write)"
mkdir -p "$C/.claude/agents"; echo x > "$C/.claude/agents/spec-amend.md"
check "a defined agent's Edit of a spec"   ok "$(sub_ev "$C/specs/open/features/461-lane/spec.md" Edit spec-amend)"
brief "BUILDER-BRIEF 461 T1 KIND=fix JOBS=1 TREE=$T"
check "a briefed builder's Edit"           ok "$(sub_ev "$C/rust/guard/src/lib.rs")"
brief $'Sweep the docs.\nBUILDER_BRIEF_OK: a docs sweep, no task'
check "a dispatch that escaped builder-brief" ok "$(sub_ev "$C/docs/x.md")"
if logged escaped builder-brief-ok "docs/x.md: a docs sweep, no task"; then echo "  ok      the escape is in the guard log"; PASS=$((PASS+1)); else echo "  FAIL    the escape is not in the guard log"; FAIL=$((FAIL+1)); fi
rm -rf "$W/sess"
check "a subagent whose brief cannot be read" ok "$(sub_ev "$C/rust/guard/src/lib.rs")"

echo
echo "10. COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads THE MAIN SESSION'S READ OF A SCRATCHPAD FILE (470 T102): re-attached whole after every compaction"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.scratchpad_reads.
PAD=/tmp/claude-1000/-karo/c6fd72d1/scratchpad
read_ev() { jq -nc --arg f "$1" --arg c "$C" --arg a "${2:-}" '{tool_name: "Read", cwd: $c, tool_input: {file_path: $f}} + (if $a == "" then {} else {agent_id: $a} end)'; }
SPERMIT="$C/.git/karo-scratch-read-permit.json"; rm -f "$SPERMIT"
check "a Read of a scratchpad file"        blocked "$(read_ev "$PAD/handover-12-03.md")" "BLOCKED: a Read of $PAD/handover-12-03.md"
check "it names the Bash read"             blocked "$(read_ev "$PAD/handover-12-03.md")" "cat $PAD/handover-12-03.md"
check "a part read names its lines"        blocked "$(read_ev "$PAD/b.txt" | jq -c '.tool_input += {offset: 40, limit: 20}')" "sed -n '40,59p' $PAD/b.txt"
check "it names the escape"                blocked "$(read_ev "$PAD/x.md")" 'SCRATCH_READ_OK="<why: 2+ words, 8+ characters>" true'
check "a builder reads its brief"          ok "$(read_ev "$PAD/briefs/470-T1.txt" a5dd43c87068bca07)"
check "a Read of the clone's tasks.md"     ok "$(read_ev "$C/specs/open/features/461-lane/tasks.md")"
check "a Read of a task's output"          ok "$(read_ev /tmp/claude-1000/-karo/c6fd72d1/tasks/b1.output)"
check "cat through Bash"                   ok "$(bash_ev "cat $PAD/x.md")"
check "SCRATCH_READ_OK bare"               blocked "$(bash_ev 'SCRATCH_READ_OK=x true')" 'SCRATCH_READ_OK with no reason given'
KARO_PERMIT_NOW=20000 check "SCRATCH_READ_OK with a reason" ok "$(bash_ev 'SCRATCH_READ_OK="an image to view" true')"
KARO_PERMIT_NOW=20001 check "the permit: a Read"  ok "$(read_ev "$PAD/x.png")"
KARO_PERMIT_NOW=20700 check "the permit ended"    blocked "$(read_ev "$PAD/x.png")" 'BLOCKED: a Read of'
KARO_PERMIT_NOW=20700 chain "in the full chain"   blocked "$(read_ev "$PAD/x.md")" "cat $PAD/x.md"
KARO_PERMIT_NOW=21000 chain "the permit command in the full chain" ok "$(bash_ev 'SCRATCH_READ_OK="an image to view" true')"
KARO_PERMIT_NOW=21001 chain "its Read in the full chain" ok "$(read_ev "$PAD/x.png")"
for row in "passed|scratch-read-ok|an image to view" "escaped|scratch-permit|$PAD/x.png: an image to view" "blocked|scratch|$PAD/handover-12-03.md" "blocked|SCRATCH_READ_OK-no-reason|SCRATCH_READ_OK=x"; do
  IFS='|' read -r ev rule detail <<<"$row"
  if logged "$ev" "$rule" "$detail"; then echo "  ok      the guard log holds $ev $rule ($detail)"; PASS=$((PASS+1))
  else echo "  FAIL    the guard log holds no $ev $rule ($detail)"; FAIL=$((FAIL+1)); fi
done

echo
echo "11. COORDINATOR_ONLY_ORCHESTRATES.archive_merge AN ARCHIVE WRITTEN WHILE A MERGE IS IN PROGRESS (477 T451): no escape passes it"
# Asserts COORDINATOR_ONLY_ORCHESTRATES.archive_merge.
A="specs/open/features/461-lane/archive/plan-01.md"; mkdir -p "$C/specs/open/features/461-lane/archive"; echo x > "$C/$A"
echo abc > "$C/.git/MERGE_HEAD"
check "an escaped write of an archive part in a merge" blocked "$(bash_ev "COORDINATOR_EDIT_OK=\"merging the archive\" sed -i 's/a/b/' $A")" 'git merge --abort, then make archive-split F=461'
check "an Edit of an archive part in a merge" blocked "$(edit_ev "$C/$A")" "BLOCKED: $A - a merge is in progress"
rm -f "$C/.git/MERGE_HEAD"
check "no merge: the escape passes it" ok "$(bash_ev "COORDINATOR_EDIT_OK=\"one typo fixed\" sed -i 's/a/b/' $A")"

echo
echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
