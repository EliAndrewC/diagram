#!/usr/bin/env bash
# test-builder-brief-hooks.sh - prove builder-brief-hooks still bites (feature 451 T334): a builder's dispatch - an ad-hoc agent
# whose prompt names a pool tree - is refused without the BUILDER-BRIEF line `make builder-brief` prints, with a marker whose tree the
# pool does not hold for its task, of an unknown kind or past three jobs, or a measurement that orders a source edit; each refusal
# prints the command. A check agent, the claims round, a mention and a reasoned escape pass. Red when the guard's branch is removed:
# every expect_block then exits 0.
# The world is built in the new shape (476 T68): a checkout, the coordinator's tree under its `.worktrees/`, the one registry in its
# common directory naming the coordinator and the pool's trees; the hook runs from the coordinator's tree, the main checkout the
# layout resolver's answer (no CLONE_MAIN).
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/builder-brief-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
unset CLONE_MAIN
mkdir -p "$W/h"
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }
N="$W/n"; D="$N/.worktrees"; K="$D/coordinator"
g init -q "$N" && echo .worktrees/ > "$N/.gitignore" && g -C "$N" add -A && g -C "$N" commit -qm base && g -C "$N" worktree add -q --detach "$K"
T="$D/b1"
# the checkout's pool: the coordinator's tree, one tree held by 451 T334, one free, one held by a bundle (451 T299 and T282, one builder)
B="$D/b3"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}, {"tree": "%s", "feature": "451", "tasks": ["T334"], "since": ""}, {"tree": "%s", "feature": "", "tasks": [], "since": ""}, {"tree": "%s", "feature": "451", "tasks": ["T299", "T282"], "since": ""}]}\n' "$K" "$T" "$D/b2" "$B" > "$N/.git/builder-pool.json"

run() {  # run <subagent_type> <prompt> -> sets RC and OUT
  OUT=$(jq -nc '{cwd: $ARGS.positional[0], tool_name: "Agent", tool_input: {subagent_type: $ARGS.positional[1], prompt: $ARGS.positional[2]}}' --args -- "$K" "$1" "$2" \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_block() {  # <type> <prompt> <words the refusal holds>
  run "$1" "$2"
  if [ "$RC" -eq 2 ] && grep -qF -- "$3" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$3', got rc=$RC for: $2"; fi
}
expect_allow() {
  run "$1" "$2"
  if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $2"; fi
}
M="BUILDER-BRIEF 451 T334"

# --- blocked: a builder with no marker (2026-11-26's form), under each ad-hoc type that can build
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
BRIEF="Build feature 451 task T334 in the pool worktree $T (work ONLY there). Another builder is in $D/b2."
expect_block '' "$BRIEF" 'make builder-brief T=T334 F=451 KIND=fix|measurement|build-half|closing-half'
expect_block general-purpose "$BRIEF" 'has no BUILDER-BRIEF line'
expect_block claude "$BRIEF" 'make builder-brief T=T334 F=451'
# --- blocked: the marker and the escape only MENTIONED, as this task's own brief did
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
expect_block '' "$BRIEF The block opens \`BUILDER-BRIEF <feature> <task> KIND=<kind> JOBS=<n> TREE=<path>\`; escape BUILDER_BRIEF_OK=\"<reason: 2+ words, 8+ characters>\" in the prompt." 'has no BUILDER-BRIEF line'
# --- blocked: a marker the pool does not bear out, an unknown kind, too many jobs
# Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
expect_block '' "$M KIND=fix JOBS=1 TREE=$D/b2"$'\n'"Work in $D/b2." 'is not held by 451 T334 in the pool (held by free)'
expect_block '' "BUILDER-BRIEF 451 T335 KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T." 'make builder-brief T=T335 F=451 KIND=fix'
expect_block '' "$M KIND=fix JOBS=1 TREE=/elsewhere/tree" 'not a pool tree'
expect_block '' "$M KIND=mechanism-build JOBS=1 TREE=$T" 'is no builder'"'"'s kind'
expect_block '' "$M KIND=fix JOBS=4 TREE=$T" 'a brief holds at most 3 jobs'
# --- blocked: a bundle's tree with no marker (the command named with both tasks), and a marker naming a task its hold lacks
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
# Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
expect_block '' "Build 451 T299 and T282 as one bundle in $B." 'make builder-brief T=T299,T282 F=451 KIND='
expect_block '' "BUILDER-BRIEF 451 T299,T300 KIND=fix JOBS=2 TREE=$B" 'is not held by 451 T299,T300 in the pool (held by 451 T299,T282)'
# --- blocked: a measurement that orders a source edit; the escape with no reason
# Asserts BUILDER_BRIEF_FROM_TOOLING.measurement_edits_nothing.
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
expect_block '' "$M KIND=measurement JOBS=1 TREE=$T"$'\n'"Job 1, the measurement."$'\n'"Job 2, only if job 1 shows a safe rule: build it in the callers, red-first." 'make builder-brief T=T334 F=451 KIND=fix'
expect_block '' "$BRIEF"$'\n'"BUILDER_BRIEF_OK:" 'BUILDER_BRIEF_OK with no reason'
# --- blocked (468 T242): a brief line that asks its builder to build on another task's commit, moving its tree's HEAD
# Asserts BUILDER_BRIEF_FROM_TOOLING.no_build_on.
expect_block builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"T240 is handed in, not landed: build on their commits." 'make builder-done carries staging'"'"'s tip forward itself'
# --- blocked (477 T71): a note under the block, after its REPORT line, that asks its builder for a coverage run
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
COV="$M KIND=closing-half JOBS=1 TREE=$T"$'\n'"CHECKS, first tier only: coverage: the landing tier's (a batch gate's coverage repair: \`make crate-checks\`)."$'\n'"REPORT to x.md"
expect_block builder "$COV"$'\n'"From your summary: prove 100% coverage of the new module." 'the landing tier measures it'
expect_allow builder "$COV"
expect_allow builder "$COV"$'\n'"The CHECKS line names \`make crate-checks\` for a coverage repair."
expect_allow builder "$COV"$'\n'"Prove 100% coverage."$'\n'"COVERAGE_ASK_OK: the GM asked this run"
# --- blocked (477 T75): the same ask written above the block's marker
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
expect_block builder "From your summary: prove 100% coverage of the new module."$'\n'"$COV" 'the landing tier measures it'
# --- allowed (477 T94): a check's name holding the word, and a note telling what the guard refuses
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
expect_allow builder "$COV"$'\n'"Its siblings, check-process-coverage and check-process-idents, say nothing to check there."
expect_allow builder "$COV"$'\n'"The guard refuses a note in a builder brief that asks the builder to run coverage."
# --- blocked (477 T97): a genuine ask told in the third person, no refusal named in its sentence
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
expect_block builder "$COV"$'\n'"The GM asks the builder to run coverage before the hand-in." 'the landing tier measures it'
# a negation excuses the words it governs and no others (500 T88)
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
expect_block builder "$COV"$'\n'"Run coverage before you hand in, do not skip it." 'the landing tier measures it'
expect_allow builder "$COV"$'\n'"Run the tests and do not run coverage."
# --- blocked (451 T353): a builder's brief written by hand - the block's STOP POINT line, no marker - into the coordinator's tree, or naming no tree
# Asserts BUILDER_BRIEF_FROM_TOOLING.block_required.
expect_block '' "Fix 451 T240 in $K, the coordinator's tree."$'\n'"STOP POINT (fix): red-first, then the plan section." 'make builder-brief T=<task> F=<feature> KIND='
expect_block general-purpose "Build 451 T237."$'\n'"  STOP POINT: stop at the plan review." 'a STOP POINT line and no BUILDER-BRIEF line'

# --- blocked (470 T107): the block's marker borne out, but the builder sent as another type than the builder agent
# Asserts BUILDER_BRIEF_FROM_TOOLING.builder_agent.
expect_block '' "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only." '451 T334'"'"'s builder is sent with no subagent_type'
expect_block general-purpose "$M KIND=fix JOBS=1 TREE=$T" 'Send the same prompt with subagent_type "builder" and no model.'
expect_block claude "$M KIND=fix JOBS=1 TREE=$T" 'sent as subagent_type "claude", so it loads the root CLAUDE.md'
# --- allowed: the block's marker, borne out by the pool, for each kind, on the builder agent
# Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
for k in fix measurement build-half closing-half; do
  expect_allow builder "$M KIND=$k JOBS=1 TREE=$T"$'\n'"Blocks: none"$'\n'"Work in $T only. Job 1: measure the seven crates."
done
expect_allow builder "the task's own text first"$'\n'"  $M KIND=fix JOBS=3 TREE=$T"$'\n'"Job 2: fix the reader."
# --- allowed: a bundle's marker naming both tasks of the tree held for it
# Asserts BUILDER_BRIEF_FROM_TOOLING.marker_borne_out.
expect_allow builder "BUILDER-BRIEF 451 T299,T282 KIND=fix JOBS=2 TREE=$B"$'\n'"Work in $B only."
# --- allowed: a check, the claims round, a dispatch naming no pool tree, a longer name, the escape with its reason
# Asserts BUILDER_BRIEF_FROM_TOOLING.builders_only.
expect_allow spec-fidelity "Review the plan delta; the builder's tree is $T."
expect_allow impl-drift "$BRIEF"
expect_allow Explore "$BRIEF"
expect_allow '' "Run the claims round for feature 451 T334; the builder's tree is $T."
expect_allow '' "Read $K/docs/guidance/maps/usage.md and $T-land/x and report."
expect_allow '' "Summarize docs/guidance/maps/usage.md"
expect_allow '' "Read $K and report: a builder's STOP POINT is its plan review."
expect_allow impl-drift "Fix it in $K."$'\n'"STOP POINT (fix): red-first."
expect_allow '' "Fix it in $K."$'\n'"STOP POINT (fix): red-first."$'\n'"BUILDER_BRIEF_OK: a repair staged in the coordinator's tree"
expect_allow '' "Read the build log under $T and report its last line."$'\n'"BUILDER_BRIEF_OK: a reader of one log"
# --- 470 T15: a brief sent by SendMessage to a builder that has reported - refused while builder-reuse is fresh (the default, no
# record), held to its marker when warm; a message with no marker passes either way
# Asserts BUILDER_BRIEF_FROM_TOOLING.reuse_by_knob.
send() {  # send <message> -> sets RC and OUT
  OUT=$(jq -nc '{cwd: $ARGS.positional[0], tool_name: "SendMessage", tool_input: {to: "a1", summary: "next", message: $ARGS.positional[1]}}' --args -- "$K" "$1" \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_send() {  # <rc> <message> [<words the refusal holds>]
  send "$2"
  if [ "$RC" -eq "$1" ] && grep -qF -- "${3:-}" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected rc=$1 '${3:-}', got rc=$RC for SendMessage: $2"; fi
}
SENT="$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only."
expect_send 2 "$SENT" "builder-reuse is"$'\n'"fresh (make tiers)"
expect_send 2 "$SENT" 'make builder-brief T=T334 F=451 KIND=fix printed it'
expect_send 0 "What did the gate print?"
expect_send 0 "$SENT"$'\n'"BUILDER_BRIEF_OK: the brief quoted back"
mkdir -p "$K/.settings"
mkdir -p "$K/.settings" && printf '[builder-reuse]\nstate = "warm"\nwhy = "a suite case"\nwho = "t"\nutc = ""\n' > "$K/.settings/switches.toml"
expect_send 0 "$SENT"
expect_send 2 "$M KIND=fix JOBS=1 TREE=/elsewhere/tree" 'not a pool tree'
rm -f "$K/.settings/switches.toml"

# --- blocked (477 T611): a marker borne out by the pool, its tree one the lane's runner launched a builder into that still lives
# (485 T126, 2026-12-16); the builder this suite's own child, killed after. GUARD_EDIT_OK: 477 T611 - the runner-works-tree case
# Asserts BUILDER_BRIEF_FROM_TOOLING.one_builder_a_tree.
KARO_LANE_AGENT=run-451-T334 sleep 300 & SP=$!
mkdir -p "$N/.git/karo-lane/agents"
printf '{"utc": "2026-12-16T08:44:47Z", "tree": "%s", "pid": %s, "marker": "run-451-T334", "agent_log": "/l/run-451-T334.log"}\n' "$T" "$SP" > "$N/.git/karo-lane/agents/launched.jsonl"
expect_block builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only." "builder run-451-T334 (pid $SP, launched 2026-12-16T08:44:47Z) works in $T"
kill "$SP"; wait "$SP" 2>/dev/null
expect_allow builder "$M KIND=fix JOBS=1 TREE=$T"$'\n'"Work in $T only."

# --- the rule the refusal states, in the recipe (489 T69): make builder-checks runs no coverage unless BUILDER_COVER=1 asks it, and
# each expansion is whole shell (a comma in $(if)'s first branch once let the other branch's words through)
# Asserts COVERAGE_FLOOR_FULL.landing_tier_only.
R="$(cd "$(dirname "$0")/../.." && pwd)"
for c in ":0" "BUILDER_COVER=0:0" "BUILDER_COVER=1:1"; do
  said=$(env -u MAKEFLAGS -u MAKELEVEL -u BUILDER_COVER make -s -n -C "$R" builder-checks CRATE=rust/guard ${c%:*} 2>&1)
  if [ "$(grep -c 'rust cover' <<< "$said")" = "${c#*:}" ] && bash -n <<< "$said" 2>/dev/null; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: builder-checks ${c%:*}: expected ${c#*:} coverage step(s), whole shell"; fi
done

printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-builder-brief-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
