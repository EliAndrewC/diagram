#!/usr/bin/env bash
# test-spec-commit-hooks.sh - prove spec-commit-hooks still bites (467 T32): a spec-amend or spec-cycle commit that would carry a
# path outside its own feature's specs directory - another cycle's staged spec, a code file - is refused, naming the stray path and
# the commit limited to its own paths and, for the ledger, `make ledger-owed COMMIT=` (467 T42); that limited commit, the main session, any other agent and the escape
# with its reason pass. Red when the guard's refusal is removed: every expect_block then finds no decision. 477 T33: with a
# spec-cycle's edit recorded and uncommitted, the main session's broad add or commit is refused naming the path-only add (red on
# the old guard: 6 of 24 failed). 477 T48: a spec agent's Bash command, recorded before it runs, is not spent by the session's calls
# while it runs (red on the old guard: 1 of 28 failed). 477 T53: the refusal reworded - the add or commit that takes only the
# agent's files says to drop it (red on the old wording: 4 of 32 failed). 477 T54: a Bash record settled at its own call's end, so a
# command that left its file alone holds no later edit of the session's (red on the old guard: 1 of 34 failed).
# 477 T512: a spec agent's commit of its own paths is refused on a British spelling outside a quotation (red-first in the Rust
# test, guards::spec_commit_hooks::tests: 1 of 1 failed on the old guard).
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"
HOOK="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/spec-commit-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log"
C="$W/c"
mkdir -p "$C/specs/open/features/467-guard-hook-correctness" "$C/specs/open/features/470-other" "$C/rust" "$C/docs/settings" "$C/.tooling/logs/review-ledger"
for f in specs/open/features/467-guard-hook-correctness/spec.md specs/open/features/470-other/spec.md rust/a.rs .tooling/logs/review-ledger/2026-10.md; do echo base > "$C/$f"; done
git -C "$C" init -q && git -C "$C" -c user.name=t -c user.email=t@t add -A && git -C "$C" -c user.name=t -c user.email=t@t commit -qm base

run() {  # run <agent type or empty> <command> -> OUT, RC
  OUT=$(jq -nc --arg a "$1" --arg c "$2" --arg d "$C" \
    '{hook_event_name: "PreToolUse", tool_name: "Bash", cwd: $d, tool_input: {command: $c}} + (if $a == "" then {} else {agent_type: $a, agent_id: "a1"} end)' \
    | ( cd "$C" && "$HOOK" pretool 2>&1 )); RC=$?
}
expect_block() {  # <what> <agent> <command> <words>
  run "$2" "$3"
  if seen OUT -qF -- "$4" && [ "$RC" -ne 0 -o -n "$OUT" ] && seen OUT -q 'BLOCKED'; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$4' ($1), got rc=$RC: $OUT"; fi
}
expect_allow() {  # <what> <agent> <command>
  run "$2" "$3"
  if [ "$RC" -eq 0 ] && ! seen OUT -q 'BLOCKED'; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW ($1), got rc=$RC: $OUT"; fi
}

# --- two cycles' specs staged side by side
echo changed > "$C/specs/open/features/467-guard-hook-correctness/spec.md"; echo changed > "$C/specs/open/features/470-other/spec.md"
git -C "$C" add -A
expect_block 'the other cycle swept in' spec-amend "git -C $C commit -m '467: the amendment'" 'specs/open/features/470-other/spec.md'
expect_block 'the limited commit named' spec-amend "git -C $C commit -m '467: the amendment'" '-- specs/open/features/467-guard-hook-correctness/'
expect_block 'spec-cycle too' spec-cycle "git -C $C commit -m '467 T32: aligned'" 'specs/open/features/470-other/spec.md'
expect_block 'the escape bare' spec-amend "SPEC_COMMIT_OK= git -C $C commit -m '467: x'" 'SPEC_COMMIT_OK'
# 498 T21: no directory to name - a feature not in the tree, a message that opens with none - is said in words, never as a path
# Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
expect_block 'a feature with no directory' spec-amend "git -C $C commit -m '999: x'" '-- <the directory of feature 999>/'
# Asserts WHO_MAY_WRITE_WHERE.spec_commits_own_feature.
expect_block 'no feature named' spec-amend "git -C $C commit -m 'the amendment'" '-- <the directory of the feature>/'
expect_allow 'the limited commit' spec-amend "git -C $C commit -m '467: the amendment' -- specs/open/features/467-guard-hook-correctness/"
expect_allow 'the escape' spec-amend "SPEC_COMMIT_OK=\"the GM asked\" git -C $C commit -m '467: x'"
expect_allow 'the main session' '' "git -C $C commit -m '467: x'"
expect_allow 'another agent' general-purpose "git -C $C commit -m '467: x'"
expect_allow 'a read' spec-amend "git -C $C log --grep commit"
# --- the ledger goes by ledger-owed's COMMIT= (467 T42: a git commit of it takes another cycle's rows), a code file nobody's
git -C "$C" restore --staged specs/open/features/470-other/spec.md
echo changed > "$C/.tooling/logs/review-ledger/2026-10.md"; git -C "$C" add .tooling/logs/review-ledger/2026-10.md
expect_block 'the cycle and its ledger' spec-cycle "git -C $C commit -m '467 T32: aligned'" 'COMMIT="467 <task>: its ledger rows"'
expect_allow 'the cycle, its own spec' spec-cycle "git -C $C commit -m '467 T32: aligned' -- specs/open/features/467-guard-hook-correctness/spec.md"
expect_block 'spec-amend has no ledger' spec-amend "git -C $C commit -m '467: x'" '.tooling/logs/review-ledger/2026-10.md'
echo changed > "$C/rust/a.rs"; git -C "$C" add rust/a.rs
expect_block 'a code file' spec-cycle "cd $C && git commit -m '467 T32: aligned'" 'rust/a.rs'
seen_log=$(cat "$W"/log/* 2>/dev/null)
seen seen_log -q '"outside-own-feature"' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a refusal is not in the guard log"; }

# --- 477 T33: a spec-cycle in flight in the coordinator's tree; the main session's broad add or commit takes none of its edits
git -C "$C" reset -q --hard
edit() {  # <agent> <file>: the agent's Edit call, its hook seen first, then the edit itself
  jq -nc --arg a "$1" --arg f "$2" --arg d "$C" \
    '{hook_event_name: "PreToolUse", tool_name: "Edit", cwd: $d, agent_type: $a, agent_id: "c1",
      tool_input: {file_path: $f, old_string: "base", new_string: "changed"}}' | ( cd "$C" && "$HOOK" pretool >/dev/null 2>&1 )
  echo changed > "$2"
}
edit spec-cycle "$C/specs/open/features/470-other/spec.md"
# 477 T53: the add or commit that takes only the agent's files says to drop it
expect_block 'none of it yours, an add' '' "git -C $C add specs/" 'None of the changed files is yours: drop this git add.'
expect_block 'none of it yours, a commit' '' "git -C $C commit -am '477 T32: filed'" 'None of the changed files is yours: drop this git commit.'
expect_block 'the commit headline' '' "git -C $C commit -am '477 T32: filed'" "this git commit would include another agent's uncommitted edits."
expect_block 'the headline' '' "git -C $C add -A" "this git add would stage another agent's uncommitted edits, and your commit would then include them."
echo changed > "$C/specs/open/features/467-guard-hook-correctness/spec.md"
expect_block 'the broad add' '' "git -C $C add specs/" 'specs/open/features/470-other/spec.md'
expect_block 'the path-only add named' '' "cd $C && git add specs/" "add -- specs/open/features/467-guard-hook-correctness/spec.md"
expect_block 'the whole tree' '' "git -C $C add -A" 'specs/open/features/470-other/spec.md'
expect_block 'a broad commit' '' "git -C $C commit -am '477 T32: filed'" 'specs/open/features/470-other/spec.md'
expect_block 'the escape bare' '' "SWEEP_OK= git -C $C add specs/" 'SWEEP_OK'
expect_allow 'the path-only add' '' "git -C $C add -- specs/open/features/467-guard-hook-correctness/spec.md"
expect_allow 'the escape' '' "SWEEP_OK=\"the GM asked\" git -C $C add specs/"
expect_allow 'the agent itself' spec-cycle "git -C $C add specs/open/features/470-other/spec.md"
git -C "$C" -c user.name=t -c user.email=t@t commit -qm '470: the amendment' -- specs/open/features/470-other/spec.md
expect_allow 'its own commit made' '' "git -C $C add specs/"
# 477 T38: an edit thrown away uncommitted is spent at the session's next call, so the session's own later change of the file is free
git -C "$C" -c user.name=t -c user.email=t@t commit -qm 'the session' -- specs/open/features/467-guard-hook-correctness/spec.md
edit spec-cycle "$C/specs/open/features/467-guard-hook-correctness/spec.md"
git -C "$C" checkout -q -- specs/open/features/467-guard-hook-correctness/spec.md
expect_allow 'the filing call' '' "make task-add F=467 TITLE=x"
echo filed > "$C/specs/open/features/467-guard-hook-correctness/spec.md"
expect_allow 'the discarded edit' '' "git -C $C add specs/"
# 477 T48: a spec agent's Bash command is recorded before it runs; the session's call while it runs spends nothing (the
# session's own filing beside it, uncommitted)
run spec-cycle "sleep 5; echo amended > $C/specs/open/features/470-other/spec.md"
expect_allow 'the session while the command runs' '' "ls"
echo amended > "$C/specs/open/features/470-other/spec.md"
expect_block 'the command'"'"'s write, landed' '' "git -C $C add -A" 'specs/open/features/470-other/spec.md'
# 477 T54: a Bash record is settled as its own call ends - a command that left its file alone holds nothing, so the session's own
# edit of the file after it is the session's
git -C "$C" reset -q --hard
bash_call() {  # <event> <command>: the spec-cycle's Bash call t54 at that event
  jq -nc --arg e "$1" --arg c "$2" --arg d "$C" \
    '{hook_event_name: $e, tool_name: "Bash", cwd: $d, agent_type: "spec-cycle", agent_id: "c1", tool_use_id: "t54",
      tool_input: {command: $c}, tool_response: {}}' | ( cd "$C" && "$HOOK" "$1" >/dev/null 2>&1 )
}
bash_call PreToolUse "echo amended > $C/specs/open/features/467-guard-hook-correctness/spec.md"
bash_call PostToolUse "echo amended > $C/specs/open/features/467-guard-hook-correctness/spec.md"
echo filed > "$C/specs/open/features/467-guard-hook-correctness/spec.md"
expect_allow 'the session after the command' '' "ls"
expect_allow 'the session'"'"'s own edit, the command ended' '' "git -C $C add -A"
seen_log=$(cat "$W"/log/* 2>/dev/null)
seen seen_log -q '"another-agent-s-edit"' && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: a sweep refusal is not in the guard log"; }
# --- 477 T512: a spec agent's commit of its own paths carries no British spelling outside a quotation (488's pass copies failed
# lane-467's make quick); the word built here, so this file carries none bare
# Asserts HOUSE_STYLE_CORRECTED.spec_commit_read.
git -C "$C" reset -q --hard
w="neighb""our"
printf 'Records (named %s) were not opened. The source says "the %s".\n' "$w" "$w" > "$C/specs/open/features/467-guard-hook-correctness/spec.md"
git -C "$C" add specs/open/features/467-guard-hook-correctness/spec.md
expect_block 'a British spelling of its own' spec-amend "git -C $C commit -m '467: the passes copied'" "specs/open/features/467-guard-hook-correctness/spec.md:1: $w -> neighbor"
expect_allow 'its escape' spec-amend "SPEC_COMMIT_OK=\"a quoted name\" git -C $C commit -m '467: the passes copied'"
printf 'Records (named neighbors) were not opened. The source says "the %s".\n' "$w" > "$C/specs/open/features/467-guard-hook-correctness/spec.md"
git -C "$C" add specs/open/features/467-guard-hook-correctness/spec.md
expect_allow 'the quotation keeps its own' spec-amend "git -C $C commit -m '467: the passes copied'"


echo "spec-commit-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
