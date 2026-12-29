#!/usr/bin/env bash
# Tests for the guard-file guard, rust/guard, replayed through its link (feature 127, layer 3).
# Run: tests/hooks/test-guard-file-hooks.sh   (exit 0 = all green)
#
# TWO DIRECTIONS (FR-015 + FR-016). Section 2 carries the case the fidelity review put here: an edit
# to a review-subagent definition must NOT be intercepted. It was in the first draft of the spec and
# was removed as unrequested - editing an agent cannot start an expensive run, so a prompt there
# guards nothing and obstructs this project's own procedure for improving review subagents.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/guard-file-hooks.sh"
# GUARD_EDIT_OK: feature 164 - this guard RECORDS its firings now (feature 162's log), so the suite
# must write its fixtures to a throwaway directory. Without it the suite pollutes `make audit`, whose
# whole purpose is to price a guard from real firings: 24 fixture entries appeared there the first
# time these conversions ran their suites.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
# GUARD_EDIT_OK: 2026-09-26 - stderr is captured in a file of THIS run's own, not a fixed /tmp path that every
# concurrent hooks-test (one per session's gate) rewrote under the others (it failed the batching suite's greps).
HOOK_ERR=$(mktemp)
trap 'rm -rf "$GUARD_LOG_ROOT" "$HOOK_ERR"' EXIT

ROOT="$(cd "$HERE/../.." && pwd)"
PASS=0; FAIL=0
# GUARD_EDIT_OK: feature 399 - sections 1-7 run against this clone's own Makefile, so a live `make guard-edit` permit the
# session holds (an hour) let the edit through and failed the suite on correct work (2026-10-19). Its clock is set past
# any live permit; section 8, which tests permits, sets its own clock on each call.
export KARO_PERMIT_NOW=$(( $(date +%s) + 7200 ))

ev() { jq -nc '{"session_id":"g","tool_name":$ARGS.positional[2],"tool_input":{"file_path":$ARGS.positional[0],"new_string":$ARGS.positional[1]}}' --args -- "$1" "$2" "${3:-Edit}"; }
run() { ev "$1" "${2:-x}" "${3:-Edit}" | "$HOOK" pretool >/dev/null 2>"$HOOK_ERR"; echo $?; }

check() { local rc; rc=$(run "$2" "${3:-x}" "${4:-Edit}")
  if { [ "$1" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$1" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1: $(basename "$2")"; PASS=$((PASS+1))
  else echo "  FAIL    expected $1 for $2 (rc=$rc)"; FAIL=$((FAIL+1)); fi; }

echo "1. IT FIRES on the files that ARE guards (FR-015)"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
# Asserts GUARD_EDIT_STATES_REASON.files_held.
check blocked "/w/Makefile"  # not this tree's: in a builder's it is asked at the hand-in (S2541)
check blocked "$ROOT/scripts/hooks/gate-hooks.sh"
check blocked "$ROOT/scripts/hooks/make-only-hooks.sh"
check blocked "$ROOT/scripts/hooks/guard-file-hooks.sh"
check blocked "$ROOT/.claude/settings.json"
check blocked "$ROOT/.claude/settings.json" "x" "Write"
check blocked "$ROOT/.settings/switches.toml"
check blocked "$ROOT/.settings/switches.toml"
check blocked "$ROOT/.settings/switches.toml" "x" "Write"
check blocked "$ROOT/rust/gate/crates/trials/work-budget.json"  # feature 443 T03: the work budgets, written by make budget-set / budget-change
check blocked "$ROOT/rust/gate/crates/trials/work-budget.json" "x" "Write"
# a tree that is no builder's, since a builder's own sources are asked their reason at its hand-in alone (S2220)
HELD=/karo/.worktrees/coordinator
# Asserts GUARD_EDIT_STATES_REASON.builders_source_at_hand_in.
check ok "/karo/.worktrees/b6/rust/guard/src/main.rs"
check ok "/w/.worktrees/b6/scripts/make/a.mk"
check blocked "/karo/.worktrees/b6/scripts/hooks/karo-guard.sh"
# feature 449 T229 - the guards' own sources (the port moved what a guard refuses into rust/guard/src/ and the dispatcher script)
check blocked "$HELD/rust/guard/command_rules/src/guards/make_only_hooks.rs"
check blocked "$HELD/rust/guard/command_rules/src/guards/make_only_hooks.rs" "x" "Write"
check blocked "$HELD/rust/guard/shared/tree_walk/src/tree.rs"
check blocked "$HELD/rust/guard/src/main.rs"
check blocked "$HELD/rust/guard/Cargo.toml"
check blocked "$HELD/rust/guard/src/agent_model_rule.txt"  # the data files a guard reads are guard sources too
check blocked "$HELD/rust/guard/src/guards/house_style_words.tsv"
check blocked "$ROOT/scripts/hooks/karo-guard.sh"
check blocked "$ROOT/scripts/hooks/karo-guard.sh" "x" "Write"
check blocked "$ROOT/scripts/hooks/karo-hook"  # feature 451 T169: the hook entries' launcher, which chooses the dispatcher
check blocked "$ROOT/scripts/hooks/karo-hook" "x" "Write"

echo
echo "2. IT STAYS QUIET on everything else (FR-016)"
# Asserts GUARD_EDIT_STATES_REASON.files_held.
check ok "$ROOT/.claude/agents/frontend-review.md"
check ok "$ROOT/.claude/agents/spec-fidelity.md"
check ok "$ROOT/tests/hooks/test-gate-hooks.sh"
check ok "$ROOT/tests/hooks/test-make-only-hooks.sh"
check ok "$ROOT/rust/guard/command_rules/src/guards/make_only_hooks/tests.rs"  # T229: the guards' test files stay ordinary
check ok "$ROOT/rust/guard/shared/tree_walk/src/tests/tree.rs"
check ok "$ROOT/rust/guard/src/guards/tests.rs"
check ok "$ROOT/map-data/hamletgen/ways.py"
check ok "$ROOT/tests/test_invocation.py"
check ok "$ROOT/CLAUDE.md"
check ok "$ROOT/specs/open/features/127-gated-make-commands/spec.md"

echo
echo "3. THE ESCAPE WORKS, and puts the intent in the diff"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
check ok "$ROOT/scripts/hooks/make-only-hooks.sh" "GUARD_EDIT_OK - adding a verdict for a new operation"
check ok "$ROOT/scripts/hooks/gate-hooks.sh" "GUARD_EDIT_OK - it was firing on correct work"
rc=$(run "$ROOT/scripts/hooks/gate-hooks.sh" "GUARD_EDIT_OK: why")
if [ "$rc" -ne 0 ] && grep -q "GUARD_EDIT_OK with no reason given" "$HOOK_ERR"; then
  echo "  ok      a marker with no reason is refused, and told so"; PASS=$((PASS+1))
else echo "  FAIL    a marker with no reason: rc=$rc, $(cat "$HOOK_ERR")"; FAIL=$((FAIL+1)); fi

echo
echo "4. THE REFUSAL TELLS YOU WHAT TO DO"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
rc=$(run "$ROOT/scripts/hooks/make-only-hooks.sh")
if [ "$rc" -ne 0 ] && grep -q "GUARD_EDIT_OK" "$HOOK_ERR" && grep -q "not one stopped from blocking" "$HOOK_ERR"; then
  echo "  ok      names the escape and distinguishes legitimate edits"; PASS=$((PASS+1))
else echo "  FAIL    refusal did not carry the escape or the categories"; FAIL=$((FAIL+1)); fi

# GUARD_EDIT_OK: feature 212 - a recipe comment that would RUN is refused on any Makefile, by any
# route, marker or no marker (the GM's relayed ruling after feature 207's 914-level recursion).
echo
echo "5. A RECIPE COMMENT THAT WOULD RUN IS REFUSED (feature 212)"
# Asserts RECIPE_COMMENT_NEVER_RUNS.comment_runs_nothing.
# Asserts RECIPE_COMMENT_NEVER_RUNS.no_escape.
# Asserts RECIPE_COMMENT_NEVER_RUNS.safe_forms_pass.
TAB=$(printf '\t')
# Against a Makefile below the root: every Makefile is checked for hazards, and only the root one also takes no marker (section 8).
hazard() { # label, expected, new_string (Edit)
  local rc; rc=$(run "$ROOT/specs/open/features/001-x/Makefile" "$3" Edit)
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then
    echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR" | head -3; FAIL=$((FAIL+1)); fi
}
hazard "the 207 shape: a backtick in a : \"...\" comment, WITH the marker" blocked "${TAB}: \"GUARD_EDIT_OK: feature 207 - \`make test-full\` is the gate's test phase\" ; \\"
hazard "an @-prefixed comment with a backtick" blocked "${TAB}@: \"see \`make help\`\""
hazard "a \$\$( substitution in the comment" blocked "${TAB}: \"GUARD_EDIT_OK: the key is \$\$(git rev-parse HEAD) here\""
hazard "the same comment without backticks passes" ok "${TAB}: \"GUARD_EDIT_OK: feature 207 - make test-full is the gate's test phase\" ; \\"
hazard "an escaped backtick passes" ok "${TAB}: \"GUARD_EDIT_OK: the target is \\\`make done\\\`\""
hazard "the Makefile's own escaped \\\$\$(MAKE) mention passes" ok "${TAB}: \"GUARD_EDIT_OK: make runs \\\$\$(MAKE) sub-invocations even under -n\" ; \\"
hazard "a single-quoted comment cannot substitute" ok "${TAB}: 'GUARD_EDIT_OK: \`make done\` in single quotes is inert'"
hazard "a backtick in a make COMMENT line (#) is not a recipe" ok "# GUARD_EDIT_OK: \`make done\` is fine in a hash comment"
hazard "a backtick in a recipe COMMAND is the session's business" ok "${TAB}@echo \"GUARD_EDIT_OK: \$\$(date) runs on purpose\""
RC=$(ev "$ROOT/other/Makefile" "${TAB}: \"a \`backtick\` comment\"" Write | "$HOOK" pretool >/dev/null 2>&1; echo $?)
[ "$RC" -ne 0 ] && { echo "  ok      any Makefile, by Write too"; PASS=$((PASS+1)); } || { echo "  FAIL    a Write to another Makefile was not checked"; FAIL=$((FAIL+1)); }
run "$ROOT/Makefile" "${TAB}: \"\`x\`\"" Edit >/dev/null
grep -q "There is no escape token" "$HOOK_ERR" && { echo "  ok      the refusal says there is no escape and how to write it"; PASS=$((PASS+1)); } || { echo "  FAIL    the refusal is unhelpful"; FAIL=$((FAIL+1)); }

echo
echo
echo "6. THE ROSTER OF ROLLED HAMLETS IS A GUARD (feature 217), with its own Read-time context"
# Asserts GUARD_EDIT_STATES_REASON.files_held.
# Asserts GUARD_EDIT_STATES_REASON.told_on_read.
ROSTER="$ROOT/tests/rolls.py"
check blocked "$ROSTER"
check blocked "$ROSTER" "x" "Write"
check ok "$ROSTER" "GUARD_EDIT_OK: adding a roll row to the roster"
check ok "$ROOT/tests/test_rolls.py"   # the roster's TEST is ordinary source
ctx=$(ev "$ROSTER" "" "Read" | "$HOOK" pretool 2>/dev/null)
if ! seen ctx -q "roll-audit" && seen ctx -q "docs/process/TEST_COST_EARNED/" && seen ctx -q "tests/soak/"; then
  echo "  ok      the Read of the roster names the doctrine and the exits, and no deleted command (feature 449 T225)"; PASS=$((PASS+1))
else echo "  FAIL    the roster's Read-time context is missing the doctrine or the command: $ctx"; FAIL=$((FAIL+1)); fi
# 451 T174: a guard file that is neither the Makefile nor the roster, since the Makefile takes its own context and so this case never
# rendered the generic one, which sessions read most (153 times over the coordinator's builders, observed 2026-11-23)
ctx=$(ev "$ROOT/scripts/hooks/make-only-hooks.sh" "" "Read" | "$HOOK" pretool 2>/dev/null)
if seen ctx -q "GUARD_EDIT_OK" && seen ctx -q 'make guard-edit FILE=' \
   && ! seen ctx -qi "scripts/make/\|roll-audit\|ROSTER"; then
  echo "  ok      another guard's Read keeps the generic context"; PASS=$((PASS+1))
else echo "  FAIL    the generic Read context changed: $ctx"; FAIL=$((FAIL+1)); fi
# GUARD_EDIT_OK: feature 329 - the project Makefile is the one at the repository root; a Makefile below it is not the guard
ctx=$(ev "$ROOT/specs/open/features/001-x/Makefile" "" "Read" | "$HOOK" pretool 2>/dev/null)
if [ -z "$ctx" ]; then echo "  ok      a Makefile below the root is not the guard file"; PASS=$((PASS+1))
else echo "  FAIL    a Makefile below the root was treated as the guard file: $ctx"; FAIL=$((FAIL+1)); fi

echo
# GUARD_EDIT_OK: 2026-09-26 - the Read reminder was RECORDED on every Read, guard file or not (4,662 of 4,681 entries
# in two weeks were ordinary files that got no reminder). It records only when it said something.
echo "7. A READ IS RECORDED ONLY WHEN IT WAS REMINDED"
# Asserts GUARD_EDIT_STATES_REASON.told_on_read.
rm -rf "$GUARD_LOG_ROOT"/*
ctx=$(ev "$ROOT/map-data/settlement/hamletgen.py" "" "Read" | "$HOOK" pretool 2>/dev/null)
n=$(grep -rl read-reminder "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)
if [ -z "$ctx" ] && [ "$n" -eq 0 ]; then echo "  ok      an ordinary Read says nothing and records nothing"; PASS=$((PASS+1))
else echo "  FAIL    an ordinary Read said '$ctx' or recorded $n entries"; FAIL=$((FAIL+1)); fi
ev "$ROOT/scripts/hooks/gate-hooks.sh" "" "Read" | "$HOOK" pretool >/dev/null 2>&1
n=$(grep -rl read-reminder "$GUARD_LOG_ROOT" 2>/dev/null | wc -l)
if [ "$n" -eq 1 ]; then echo "  ok      a guard file's Read records its reminder"; PASS=$((PASS+1))
else echo "  FAIL    a guard file's Read recorded $n entries, not 1"; FAIL=$((FAIL+1)); fi

echo
echo "8. A GUARD FILE'S REASON OUTSIDE THE FILE: make guard-edit's permit (feature 170 amendment 1)"
# Asserts GUARD_EDIT_STATES_REASON.permit_an_hour.
# Asserts GUARD_EDIT_STATES_REASON.makefile_permit_only.
FIX=$(mktemp -d); git -C "$FIX" init -q; mkdir -p "$FIX/scripts/hooks"; : >"$FIX/Makefile"; : >"$FIX/scripts/hooks/x-hooks.sh"
# the fixture stands for a project tree: under the temp directory a guard file's name is scratch, held only in one (451 T87)
export CLONE_MAIN="$FIX"
ev2() { jq -nc '{"session_id":"g","tool_name":"Edit","tool_input":{"file_path":$ARGS.positional[0],"old_string":$ARGS.positional[1],"new_string":$ARGS.positional[2]}}' --args -- "$1" "$2" "$3"; }
case8() { # label, expected, file, old_string, new_string [, clock]
  local rc; rc=$(ev2 "$3" "$4" "$5" | KARO_PERMIT_NOW="${6:-}" "$HOOK" pretool >/dev/null 2>"$HOOK_ERR"; echo $?)
  if { [ "$2" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$2" = blocked ] && [ "$rc" -ne 0 ]; }; then echo "  ok      $1"; PASS=$((PASS+1))
  else echo "  FAIL    $1 (expected $2, rc=$rc)"; sed 's/^/          /' "$HOOK_ERR" | head -3; FAIL=$((FAIL+1)); fi; }
T0=1000000000
mkdir -p "$FIX/rust/guard/src/guards"; : >"$FIX/rust/guard/src/guards/a_hooks.rs"
case8 "T229: no permit, a guard source is refused" blocked "$FIX/rust/guard/src/guards/a_hooks.rs" "a" "b" "$T0"
KARO_PERMIT_NOW=$T0 "$HOOK" permit grant "$FIX/rust/guard/src/guards/a_hooks.rs" "T229 test of a guard source" >/dev/null 2>&1 \
  && { echo "  ok      make guard-edit grants a guard source"; PASS=$((PASS+1)); } || { echo "  FAIL    make guard-edit refused a guard source"; FAIL=$((FAIL+1)); }
case8 "T229: a live permit: the guard source edit is accepted" ok "$FIX/rust/guard/src/guards/a_hooks.rs" "a" "b" "$((T0 + 60))"
case8 "no permit: the root Makefile is refused" blocked "$FIX/Makefile" "a" "b" "$T0"
grep -q 'make guard-edit FILE=' "$HOOK_ERR" && { echo "  ok      the refusal names make guard-edit"; PASS=$((PASS+1)); } || { echo "  FAIL    the refusal does not name make guard-edit"; FAIL=$((FAIL+1)); }
KARO_PERMIT_NOW=$T0 "$HOOK" permit grant "$FIX/Makefile" "x" >/dev/null 2>&1 && { echo "  FAIL    a one-word reason was granted"; FAIL=$((FAIL+1)); } || { echo "  ok      a short reason is not granted"; PASS=$((PASS+1)); }
"$HOOK" permit grant "$FIX/README.md" "documenting the fixture" >/dev/null 2>&1 && { echo "  FAIL    a non-guard file was granted"; FAIL=$((FAIL+1)); } || { echo "  ok      a non-guard file is not granted"; PASS=$((PASS+1)); }
KARO_PERMIT_NOW=$T0 "$HOOK" permit grant "$FIX/Makefile" "adding a target for a new operation" >/dev/null
rm -rf "$GUARD_LOG_ROOT"/*
case8 "a live permit: the same edit is accepted" ok "$FIX/Makefile" "a" "b" "$((T0 + 60))"
[ -n "$(grep -rl guard-permit "$GUARD_LOG_ROOT" 2>/dev/null | xargs -r grep -l "adding a target for a new operation")" ] \
  && { echo "  ok      it is recorded as a guard-permit escape with the permit's reason"; PASS=$((PASS+1)); } || { echo "  FAIL    the permit's escape was not recorded with its reason"; FAIL=$((FAIL+1)); }
case8 "a permit for another file does not stand in" blocked "$FIX/scripts/hooks/x-hooks.sh" "a" "b" "$((T0 + 60))"
case8 "an expired permit is refused" blocked "$FIX/Makefile" "a" "b" "$((T0 + 3601))"
case8 "a marker added to the root Makefile is refused, permit or not" blocked "$FIX/Makefile" "a" "# GUARD_EDIT_OK: a reason given in the file" "$((T0 + 60))"
grep -q 'take none' "$HOOK_ERR" && { echo "  ok      that refusal says why and names the command"; PASS=$((PASS+1)); } || { echo "  FAIL    the marker refusal is unhelpful"; FAIL=$((FAIL+1)); }
# S1813: a file the Makefile includes is held as the Makefile is
mkdir -p "$FIX/scripts/make"; : >"$FIX/scripts/make/x.mk"
case8 "no permit: a piece of the Makefile is refused" blocked "$FIX/scripts/make/x.mk" "a" "b" "$T0"
# a grant is asked of develop's guard, which may not know the rule this tree changes: the tree's own is asked by name
KARO_GUARD_OWN_BUILD=1 KARO_PERMIT_NOW=$T0 "$HOOK" permit grant "$FIX/scripts/make/x.mk" "adding a target to a piece" >/dev/null 2>&1
case8 "a live permit: the piece's edit is accepted" ok "$FIX/scripts/make/x.mk" "a" "b" "$((T0 + 60))"
case8 "a marker added to a piece is refused, permit or not" blocked "$FIX/scripts/make/x.mk" "a" "# GUARD_EDIT_OK: a reason given in the file" "$((T0 + 60))"
case8 "an edit keeping a marker it replaces is not refused for it" ok "$FIX/Makefile" "# GUARD_EDIT_OK: old reason here" "# GUARD_EDIT_OK: old reason here, reworded" "$((T0 + 60))"
case8 "another guard file still takes the in-file marker" ok "$FIX/scripts/hooks/x-hooks.sh" "a" "# GUARD_EDIT_OK: a reason given in the file" "$T0"
# Asserts GUARD_EDIT_STATES_REASON.reason_stated.
case8 "a marker the replaced text already held is no reason for this edit" blocked "$FIX/scripts/hooks/x-hooks.sh" "# GUARD_EDIT_OK: an earlier reason" "# GUARD_EDIT_OK: an earlier reason
b" "$T0"
ctx=$(ev "$FIX/Makefile" "" "Read" | "$HOOK" pretool 2>/dev/null)
seen ctx -q "make guard-edit FILE=<this file>" && { echo "  ok      the root Makefile's Read names make guard-edit"; PASS=$((PASS+1)); } || { echo "  FAIL    the root Makefile's Read context: $ctx"; FAIL=$((FAIL+1)); }

echo
echo "9. A GUARD FILE'S NAME IN SCRATCH IS NO GUARD FILE (451 T87): under /tmp or \$TMPDIR, outside every project tree"
# Asserts GUARD_EDIT_STATES_REASON.scratch_free.
SCR=$(mktemp -d); mkdir -p "$SCR/.settings" "$SCR/rust/guard/src/guards"; ln -s "$FIX" "$SCR/link"
check ok "$SCR/Makefile"
check ok "$SCR/rust/gate/crates/trials/work-budget.json" "x" "Write"
check ok "$SCR/rust/guard/src/guards/a_hooks.rs"
check blocked "$SCR/link/Makefile"
check blocked "/Makefile"
# ...but a git worktree there of a project repository is a project tree, its commits reaching the repository (review round 2)
git -C "$FIX" -c user.name=t -c user.email=t@t commit -q --allow-empty -m x
git -C "$FIX" worktree add -q --detach "$SCR/wt" 2>/dev/null
check blocked "$SCR/wt/Makefile"
check blocked "$SCR/wt/scripts/hooks/x-hooks.sh"
git -C "$SCR" init -q; git -C "$SCR" -c user.name=t -c user.email=t@t commit -q --allow-empty -m x
git -C "$SCR" worktree add -q --detach "$SCR/own" 2>/dev/null
check ok "$SCR/own/Makefile"

echo
echo "10. A GUARD FILE A SCRIPT CHANGED IS TOLD AFTER THE COMMAND (S1399): its path is built where no reading of the command follows it"
# Asserts GUARD_EDIT_STATES_REASON.script_judged_after.
bash_ev() { jq -nc '{"session_id":"g","tool_name":"Bash","tool_use_id":$ARGS.positional[0],"cwd":$ARGS.positional[1],"tool_input":{"command":$ARGS.positional[2]}}' --args -- "$1" "$FIX" "$2"; }
# scripted <expected> <id> <command>: the call judged, run and judged again
scripted() { local rc; bash_ev "$2" "$3" | "$HOOK" PreToolUse >/dev/null 2>&1; sleep 0.05; (cd "$FIX" && bash -c "$3")
  bash_ev "$2" "$3" | "$HOOK" PostToolUse >/dev/null 2>"$HOOK_ERR"; rc=$?
  if { [ "$1" = ok ] && [ "$rc" -eq 0 ]; } || { [ "$1" = blocked ] && [ "$rc" -eq 2 ]; }; then echo "  ok      $1: $3"; PASS=$((PASS+1))
  else echo "  FAIL    expected $1 for $3 (rc=$rc)"; FAIL=$((FAIL+1)); fi; }
printf 'H=scripts/hooks/\necho "$1" >>"${H}y-hooks.sh"\n' >"$SCR/edit.sh"
scripted blocked toolu_gf1 "bash $SCR/edit.sh a"
grep -q 'scripts/hooks/y-hooks.sh' "$HOOK_ERR" && { echo "  ok      the message names the file"; PASS=$((PASS+1)); } || { echo "  FAIL    the message names no file"; FAIL=$((FAIL+1)); }
scripted ok toolu_gf2 "bash $SCR/edit.sh b  # GUARD_EDIT_OK: the fixture gains a line"
printf 'H=scripts/hooks/\nfor n in 1 2 3 4 5 6 7 8 9 10 11 12; do echo x >>"${H}z$n-hooks.sh"; done\n' >"$SCR/many.sh"
scripted blocked toolu_gf4 "bash $SCR/many.sh"
grep -q '^    git -C .* status --short' "$HOOK_ERR" && { echo "  ok      past five files the message says how to list the rest"; PASS=$((PASS+1)); } || { echo "  FAIL    the rest of the files cannot be found"; FAIL=$((FAIL+1)); }
# S1918: a sweep whose files a search lists names no guard file
scripted blocked toolu_gf5 'F=$(grep -rl "^a$" scripts); sed -i "s/^a$/c/" $F'
scripted ok toolu_gf6 'echo a >notes.md; F=$(grep -l "^a$" notes.md); sed -i "s/^a$/c/" $F'
scripted ok toolu_gf3 "bash -c 'echo x >notes.md'"
rm -rf "$FIX" "$SCR"
unset CLONE_MAIN

echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
