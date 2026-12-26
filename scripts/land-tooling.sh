#!/bin/bash
# land-tooling.sh FILE... - land a clone's TOOLING on main by itself, mid-feature (feature 379 amendment 1, the GM 2026-10-10).
# GUARD_EDIT_OK: feature 379 amendment 1 - a new landing route for tooling alone; the open-task refusal is not touched.
#
# THE FAILURE IT CLOSES. A feature with open tasks lands nothing but its spec (feature 133), so a guard fix a session made
# mid-feature waited in its clone until the whole feature closed - hours - while hooks run from the mirror: every other
# session hit the same misfire, and fixes were copied by hand between clones (2026-10-10: the backlog's "accept" deadlock,
# 374's modal-research mapping ported into the research clone).
#
# HOW (plan D8, D9). Never a flag on the open-task refusal - "there is no flag" (GM 2026-08-25). Instead a NEW commit on top
# of the latest main holding only FILES' changes since the clone's merge base with main, built in a detached worktree, the role tree
# .worktrees/tooling, and landed by sync-with-main.sh run from there, so every push check runs unchanged. The clone's
# own history is untouched; its next merge of main meets identical hunks. FILES is required: a file lands whole, and
# mid-feature a doc or Makefile edit may describe work that has not landed.
#
# Test seams (tests/hooks/test-land-tooling.sh): LAND_TOOLING_CHECKS, LAND_TOOLING_LEDGER, LAND_TOOLING_LINT, LAND_TOOLING_TEST (how one landed test file runs) and
# LAND_TOOLING_PUSH replace the checks, the landed tests' runner and the push.
# LAND_TOOLING_COMMIT=<sha> is no seam but a mode (468 T46): it lands that one commit's change to FILES, not the clone's, and leaves
# the clone untouched - a [blocking] tooling hand-in's route (`rust/gate/crates/land_hand_in/src/hand_in/direct.rs`).
set -uo pipefail

die() { LT_OUTCOME="failed: ${1:0:160}"; printf 'land-tooling: %s\n' "$*" >&2; exit "${2:-1}"; }
# GUARD_EDIT_OK: feature 385 T79 (plan D98; the round arbiter on hour:385-approach-checklist@25) - EACH RUN LEAVES ITS RECORD, from
# the exit trap so a run that dies early leaves one too: `make tick` refuses a NOTE saying "landed" while the task's last run failed
# or a file it named still differs from main (T72 was ticked "landed" at 00:49 over a failed landing).
LT_OUTCOME="died"; LT_FILES="$*"
LT_GATE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/gates/l7r-gate.sh"
lt_record() {
  local gd task
  gd=$(cd "${ROOT:-.}" && "$LT_GATE" layout common </dev/null 2>/dev/null) || return 0
  "$LT_GATE" log land-tooling "$gd" "$LT_FILES" "$LT_OUTCOME" >/dev/null 2>&1 || :
}
trap lt_record EXIT
# FR-005: the proposal's scripts/, tests/ and agent instruction files, plus the wiring a scripts/ fix needs to take effect.
# GUARD_EDIT_OK: fixing a route that refused correct work - the review ledger too: the push checks every logged check pass
# against the LEDGER it lands, and the pass log is the clone's, so a session that had run checks could never land tooling
# without its rows (368, 2026-10-11: 168 passes owed against main's ledger). The ledger is append-only and merges by union.
# GUARD_EDIT_OK: feature 444 amendment 11 - THE GUARD INVENTORIES LAND WITH THEIR GUARDS: `rust/gate/crates/checks/src/checks/documents/citation_inventory.rs` reads
# docs/guidance/research/research-doctrine.md's rule table (in its parts research-doctrine/part-<n>.md since 484 T37) and each guard's rule stands in the decision.md of its ident under docs/process/ (481 T18; docs/process/guards/CLAUDE.md is their index), so a guard retired alone (the GM 2026-11-07: "you can
# remove that hook that blocks you") failed the worktree's checks with its rows left behind.
# GUARD_EDIT_OK: 468 T07 - AN IGNORE FILE IS TOOLING: it changes no tracked file, so it cannot break the engine or a gate; the cargo
# cache's ignore line (2026-11-28) was refused as not tooling and waited for a normal push.
tooling() { case "$1" in scripts/*|tests/*|.claude/agents/*|.claude/skills/*|.claude/workflows/*|CLAUDE.md|*/CLAUDE.md|Makefile|.claude/settings.json|docs/generated/make-targets.html|.tooling/logs/review-ledger|.tooling/logs/review-ledger/*|docs/process/[[:upper:]]*/*|rust/guard/guide/*|docs/guidance/research/research-doctrine.md|docs/guidance/research/research-doctrine/*|.gitignore|*/.gitignore) return 0 ;; *) return 1 ;; esac; }

ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || die "not inside a git checkout"
# THE PATHS ARE THE LAYOUT RESOLVER'S (feature 463 T071, plan D2 and step 4's unit S0; `l7r-gate layout <name>`, asked in the tree):
# the landing runs only in the COORDINATOR'S TREE - the registry's `/diagram/.worktrees/coordinator` (476 T56: the old shape's session
# clone gone) - and never in the main checkout, the mirror; a builder's or the lane's tree is neither. Its log and steps live in the
# git COMMON directory (`/diagram/.git`; in a worktree `.git` is a file), its worktree is the ROLE TREE `tooling`
# (`/diagram/.worktrees/tooling`).
lay() { (cd "$ROOT" && "$LT_GATE" layout "$@" </dev/null) || die "the layout resolver did not answer for $ROOT (l7r-gate layout $*, above)"; }
COORD=$(lay coordinator) && MIRROR=$(lay main-checkout) && COMMON=$(lay common) && WT=$(lay role-tree tooling) || exit 1
{ [ "$ROOT" = "$COORD" ] && [ "$ROOT" != "$MIRROR" ]; } \
  || die "$ROOT is not the coordinator's tree ($COORD) - land tooling from there"
# GUARD_EDIT_OK: feature 383 amendment 2, FR-017 (the GM 2026-10-13: "figure out where the rest of the 100 or so seconds goes")
# - EACH STEP IS TIMED: its seconds go to the log and, one JSON line per landing, to <git dir>/land-tooling-steps.jsonl, so
# where a landing's time went is read, never guessed. Nothing is printed to the terminal.
log="$COMMON/land-tooling.log"
: > "$log"
steps_t=${EPOCHREALTIME/,/.}; steps_json=""
step() { # <name>: the time since the last step, under that name
  local now=${EPOCHREALTIME/,/.}
  local s; s=$(awk -v a="$steps_t" -v b="$now" 'BEGIN { printf "%.2f", b - a }')
  printf 'land-tooling: step %s %s s\n' "$1" "$s" >> "$log"
  steps_json="$steps_json${steps_json:+, }\"$1\": $s"; steps_t=$now
}
steps_done() { # <outcome>
  printf '{"at": "%s", "outcome": "%s", "load": "%s", "steps": {%s}}\n' "$(date -u +%FT%TZ)" "$1" "$(cut -d' ' -f1 /proc/loadavg 2>/dev/null)" "$steps_json" >> "$COMMON/land-tooling-steps.jsonl"
}
# PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.asked_first
# AN UNFINISHED CARRY-OVER LANDS NOTHING (451 T292; the land crate's unfinished.rs, the one copy of the check): a cherry-pick, merge,
# revert or rebase in progress, an unmerged path or a staged change in the clone is refused first, with the command that finishes it
"$LT_GATE" land --unfinished "$ROOT" >&2 || die "unfinished work in the clone (above) - finish it with the command its line gives, then land" 2
git -C "$ROOT" fetch -q origin 2>/dev/null || true
# feature 385 T91's lint first, in the clone (`python3 -m ruff check` on the .py files given), deleted by 449 T247
# (`ask:449-T247-python-starts`): no Python is started for a landing, and no tracked .py file is left outside specs/ to land
base=$(git -C "$ROOT" merge-base HEAD origin/main) || die "no merge base with origin/main"
# GUARD_EDIT_OK: feature 468 T46 - ONE COMMIT LANDED, NOT THE CLONE (the GM 2026-12-02, port-talk's forty-seventh entry: "Why did you
# not fix it directly through the bypass overide the frist time"): LAND_TOOLING_COMMIT=<sha> lands that commit's own change to FILES
# (its parent to it) - a [blocking] hand-in's on staging, which the clone's HEAD does not hold (`make builder-done` asks it,
# `rust/gate/crates/land_hand_in/src/hand_in/direct.rs`). Every check below runs as before; what reads or writes the CLONE is left out:
# its plan rows' commit, the uncommitted check, the merge of main on a failed apply (a commit that does not apply onto main is
# refused - the correctness tier lands it) and the merge back. Its message never opens "Tooling from <clone>,", so merge_main
# never takes the clone's side of a file this landing changed.
SRC=HEAD
if [ -n "${LAND_TOOLING_COMMIT:-}" ]; then
  SRC=$(git -C "$ROOT" rev-parse -q --verify "${LAND_TOOLING_COMMIT}^{commit}") || die "LAND_TOOLING_COMMIT=$LAND_TOOLING_COMMIT names no commit in $ROOT" 2
  base=$(git -C "$ROOT" rev-parse -q --verify "$SRC^") || die "LAND_TOOLING_COMMIT=$LAND_TOOLING_COMMIT has no parent to take its change from" 2
fi

if [ "$#" -eq 0 ]; then
  eligible=$(git -C "$ROOT" diff --name-only "$base" "$SRC" | while read -r f; do tooling "$f" && printf '%s ' "$f"; done)
  [ -n "$eligible" ] || die "this clone's commits change no tooling path - nothing to land" 2
  printf 'land-tooling: name the files to land - each lands WHOLE, so leave out any that describe work not yet landed.\n' >&2
  printf 'The tooling this clone changed:\n  make land-tooling FILES="%s"\n' "${eligible% }" >&2
  exit 2
fi
# GUARD_EDIT_OK: feature 385 T72 (plan D92) - A PLAN REVIEW'S ROW IS WRITTEN HERE: its agent recorded the verdict with `make
# plan-verdict`, so where it was recorded is known; 81 such rows were written by hand on 2026-10-18 and two landings refused for one.
# Any other owed pass still refuses below, as before.
[ "$SRC" != HEAD ] || ( cd "$ROOT" && eval "${LAND_TOOLING_PLAN_ROWS:-scripts/gates/l7r-gate.sh reviews ledger-owed --write-plan-reviews --ledger .tooling/logs/review-ledger}" ) >&2 || :
if [ "$SRC" = HEAD ] && git -C "$ROOT" rev-parse -q --verify HEAD >/dev/null && [ -n "$(git -C "$ROOT" status --porcelain -- .tooling/logs/review-ledger 2>/dev/null)" ]; then  # T72: a fresh repo has no HEAD to diff
  git -C "$ROOT" add -- .tooling/logs/review-ledger  # a month file the write started is untracked (484 T04)
  git -C "$ROOT" commit -q -m "the plan reviews' ledger rows, written at landing (feature 385 T72)" -- .tooling/logs/review-ledger || die "the plan reviews' ledger rows could not be committed"
fi
# GUARD_EDIT_OK: feature 383, the GM 2026-10-13 ("those are on disk, so it definitely can see them, right?") - THE LEDGER COMES
# WITH ITS PASSES, unasked: a session that named only its scripts had the push refuse its own review passes against main's
# ledger, and then escaped it with LEDGER_ROWS_OK. When the clone's commits change the ledger, it lands beside FILES.
if ! grep -qx '.tooling/logs/review-ledger' <<< "$(printf '%s\n' "$@")" && ! git -C "$ROOT" diff --quiet "$base" "$SRC" -- .tooling/logs/review-ledger 2>/dev/null; then
  set -- "$@" .tooling/logs/review-ledger
  printf 'land-tooling: .tooling/logs/review-ledger lands too - the push answers this clone'"'"'s check passes from it\n' >&2
fi
# GUARD_EDIT_OK: feature 385 T46 (the round arbiter's fix on hour:385-approach-checklist@17) - A LANDED MAKEFILE BRINGS ITS PAGE: the
# worktree regenerates main's make-targets page, but the clone's own copy stayed stale, and the clone's next push refused it. So a
# Makefile in FILES lands only with the clone's page current, and that page lands beside it.
if grep -qxE 'Makefile|scripts/make/[^/]+\.mk' <<< "$(printf '%s\n' "$@")"; then
  ( cd "$ROOT" && eval "${LAND_TOOLING_DOCS_CHECK:-scripts/gates/l7r-gate.sh make-docs . --check}" ) >/dev/null 2>&1 \
    || die "docs/generated/make-targets.html is stale against the clone's Makefile - run \`make docs\`, commit the page, and land again"
  if ! grep -qx 'docs/generated/make-targets.html' <<< "$(printf '%s\n' "$@")" && ! git -C "$ROOT" diff --quiet "$base" "$SRC" -- docs/generated/make-targets.html 2>/dev/null; then
    set -- "$@" docs/generated/make-targets.html
    printf 'land-tooling: docs/generated/make-targets.html lands too - the page generated from the Makefile\n' >&2
  "$(dirname "${BASH_SOURCE[0]}")/gates/l7r-gate.sh" log usage --tool land-tooling-docs --kind step --outcome changed 2>/dev/null || true  # feature 406 T03 (D162); 449 T129
  fi
fi
for f in "$@"; do
  tooling "$f" || die "$f is not tooling (scripts/, tests/, .claude/agents/, .claude/skills/, .claude/workflows/, a CLAUDE.md, the Makefile, .claude/settings.json, docs/generated/make-targets.html, an ident directory's file (docs/process/<IDENT>/*), rust/guard/guide/*, docs/guidance/research/research-doctrine.md, a .gitignore) - it lands with its feature"
done
[ "$SRC" != HEAD ] || git -C "$ROOT" diff --quiet HEAD -- "$@" || die "uncommitted changes in FILES - commit them first; only committed work lands"
# GUARD_EDIT_OK: feature 385 T53 (the round arbiter's fix on hour:385-approach-checklist@19) - OWED LEDGER ROWS ARE REFUSED FIRST: the
# push refused them only after about 35 s of checks, three times in one hour. Asked of the ledger as committed - what lands - and
# waived by LEDGER_ROWS_OK, as the push's own check is
# PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
if [ -z "${LEDGER_ROWS_OK:-}" ]; then
  committed=$(mktemp)
  # the month files as committed, joined (484 T04)
  for f in $(git -C "$ROOT" ls-tree --name-only "$SRC" -- .tooling/logs/review-ledger/ 2>/dev/null); do
    case "${f##*/}" in 20*.md) git -C "$ROOT" show "$SRC:$f" ;; esac
  done > "$committed" 2>/dev/null || :
  if ! ( cd "$ROOT" && eval "${LAND_TOOLING_LEDGER:-scripts/gates/l7r-gate.sh reviews ledger-owed --refuse --ledger}" "$committed" ) >&2; then
    rm -f "$committed"
    die "check passes owe ledger rows (above) - write them (make ledger-owed WRITE=\"<where you recorded what you did>\"), commit, and land again"
  fi
  rm -f "$committed"
fi
patch=$(mktemp)
git -C "$ROOT" diff --binary "$base" "$SRC" -- "$@" > "$patch"
[ -s "$patch" ] || { rm -f "$patch"; die "FILES carry no change since main - nothing to land"; }

[ -e "$WT" ] && die "$WT exists (a run that did not finish?) - remove it: git -C $ROOT worktree remove --force $WT"
step prepare
git -C "$ROOT" worktree add -q --detach "$WT" origin/main || die "cannot add the worktree at $WT"
step worktree
cleanup() { git -C "$ROOT" worktree remove --force "$WT" 2>/dev/null; rm -f "$patch"; }
LT_FILES="$*"
trap 'cleanup; lt_record' EXIT

# GUARD_EDIT_OK: feature 385 T24 (plan D46) - A STALE BASE IS MERGED, NOT REFUSED: measured 2026-10-18, three of three tooling
# landings were refused here because the ledger and the make-targets page moved on main, and each landed unchanged after a
# `sync-in`. So on a failed apply the clone merges origin/main (a merge commit, never a rebase), the patch is taken again from
# the new merge base, and it is applied once more; only a merge that conflicts, or a second failed apply, refuses.
# MAIN MERGED INTO THE CLONE, A CONFLICT WITH ITS OWN LANDING RESOLVED (the GM, 2026-10-30: "just implement those effects rather
# than filing it for later"). Feature 444 T17 landed tooling five times mid-task, and each later landing of a file edited again
# conflicted with the clone's own earlier landing of it: main's copy and the clone's had diverged from their base, though only this
# clone had touched the file. A conflicted file whose LAST commit on main is this clone's own landing ("Tooling from <clone>,") was
# changed by no other session since, so the clone's side is the whole truth and is kept; a conflict in any other file refuses, as
# before - another session's change is never overwritten. Returns 1 on such a conflict, the merge aborted.
merge_main() {
  git -C "$ROOT" merge -q --no-edit origin/main >/dev/null 2>&1 && return 0
  # stopped on a feature's archive alone (two ticks' parts numbered alike): finished by the archive's rule (464 T133)
  ( cd "$ROOT" && L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-archive ) && return 0
  local own="" other="" f
  for f in $(git -C "$ROOT" diff --name-only --diff-filter=U); do
    case "$(git -C "$ROOT" log -1 --format=%s origin/main -- "$f")" in "Tooling from $(basename "$ROOT"),"*) own="$own $f" ;; *) other="$other $f" ;; esac
  done
  if [ -n "$other" ] || [ -z "$own" ]; then
    git -C "$ROOT" merge --abort 2>/dev/null
    return 1
  fi
  # shellcheck disable=SC2086 - the list is paths git named, one word each
  git -C "$ROOT" checkout --ours -- $own && git -C "$ROOT" add -- $own && git -C "$ROOT" commit -q --no-edit >/dev/null || { git -C "$ROOT" merge --abort 2>/dev/null; return 1; }
  printf 'land-tooling: merged origin/main, keeping the clone'"'"'s side of its own earlier landing:%s\n' "$own" >&2
}

if ! git -C "$WT" apply --index "$patch" 2>/dev/null; then
  # GUARD_EDIT_OK: feature 385 T30 - never merged under a running gate (the round arbiter on red-gate@2026-10-18T12:36:36Z)
  if [ -x "$ROOT/scripts/gates/l7r-gate.sh" ] && "$ROOT/scripts/gates/l7r-gate.sh" lock held "$(git -C "$ROOT" rev-parse --absolute-git-dir)"; then
    die "FILES do not apply onto the latest main, and a gate is running in this clone - nothing is merged under it; run this again when it ends"
  fi
  [ "$SRC" = HEAD ] || die "the commit's FILES do not apply onto the latest main - nothing landed, the clone untouched; the correctness tier lands it"
  if ! merge_main; then
    die "FILES do not apply cleanly onto the latest main, and merging main into the clone conflicts with another session's change - run scripts/sync-with-main.sh sync-in, resolve the conflict, commit, then run this again"
  fi
  printf 'land-tooling: main had moved under FILES - merged origin/main into the clone and took the patch again\n' >&2
  "$(dirname "${BASH_SOURCE[0]}")/gates/l7r-gate.sh" log usage --tool land-tooling-merge --kind step --outcome changed 2>/dev/null || true  # feature 406 T03 (D162); 449 T129
  base=$(git -C "$ROOT" merge-base HEAD origin/main) || die "no merge base with origin/main"
  git -C "$ROOT" diff --binary "$base" HEAD -- "$@" > "$patch"
  [ -s "$patch" ] || die "FILES carry no change since main - nothing to land (main already has them)"
  git -C "$WT" reset -q --hard
  git -C "$WT" apply --index "$patch" 2>&1 | sed 's/^/  /' >&2
  [ "${PIPESTATUS[0]}" -eq 0 ] || die "FILES do not apply cleanly onto the latest main even after merging it - run scripts/sync-with-main.sh sync-in, then run this again"
fi
case " $* " in *" Makefile "*|*" scripts/make/"*.mk" "*) ( cd "$WT" && make -s docs >/dev/null 2>&1 ) && git -C "$WT" add docs/generated/make-targets.html 2>/dev/null ;; esac
subjects=$(git -C "$ROOT" log --format='- %s' "$base".."$SRC" -- "$@" | head -20)
msg=$(printf 'Tooling from %s, landed alone mid-feature (make land-tooling, feature 379)\n\n%s\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n' "$(basename "$ROOT")" "$subjects")
[ "$SRC" = HEAD ] || msg=$(printf 'Tooling from a [blocking] hand-in, landed at once by land-tooling'"'"'s route (make builder-done, feature 468 T46)\n\n%s\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n' "$subjects")
git -C "$WT" commit -q -m "$msg" || die "nothing to commit in the worktree"
step patch
# every test it lands runs here: one needing work not yet landed fails in the worktree, never on main (FR-005)
# GUARD_EDIT_OK: feature 383 amendment 2, plan D21 + D22 (the GM 2026-10-13: "see what can be done there") - TWO CHECKS, EACH
# TIMED, SIDE BY SIDE, EACH TEST ONCE. The guard suites and the tooling tests share no write (the pass store is the tooling
# run's, the suites' stamps theirs), so they run at the same time; and hooks-test leaves tests/tooling/ to the tooling run,
# which reuses the clone's passes - 57 files ran twice before, once without reuse (research R7). Both must pass; each one's
# output and seconds land in the landing's log. LAND_TOOLING_CHECKS, the suite's seam, stands for both;
# LAND_TOOLING_GUARDS and LAND_TOOLING_TOOLING for one each.
guards=${LAND_TOOLING_GUARDS:-${LAND_TOOLING_CHECKS:-make hooks-test}}
# GUARD_EDIT_OK: feature 449 T213 - pytest left with its targets: the tooling tree's last test went to Rust (T133) and `make test-file`
# is gone, so the default tooling run is `true` and a landed `tests/*test_*.py` has no default runner (only the suite's seam gives one)
tooling_tests=${LAND_TOOLING_TOOLING:-${LAND_TOOLING_CHECKS:-true}}
run_test=${LAND_TOOLING_TEST:-}
# feature 385 T52's `ruff check` of the landed .py files left with them (449 T247, `ask:449-T247-python-starts`): the lint step
# is the suite's seam alone (LAND_TOOLING_LINT), `true` by default
lint=${LAND_TOOLING_LINT:-true}
[ -z "$run_test" ] || for f in "$@"; do case "$f" in tests/tooling/*|tests/hooks/*) ;; tests/*test_*.py) [ -f "$WT/$f" ] && tooling_tests="$tooling_tests && $run_test\"$f\"" ;; esac; done
# GUARD_EDIT_OK: feature 374 batch 4 - THE CHECKS RUN WITHOUT THE CALLER'S ESCAPES: a LEDGER_ROWS_OK meant for the push reached
# the hook suites, where it waived the very refusals they test, and ten sync-with-main cases failed (twice, 2026-10-12). The
# push below keeps them.
unset_escapes=$(env | sed -n 's/^\([A-Z][A-Z_]*_OK\)=.*/-u \1/p' | tr '\n' ' ')
# GUARD_EDIT_OK: feature 383 amendment 1 (the GM 2026-10-13: "skip suites the clone already passed") - the tooling tests reuse
# each test file's pass the clone recorded on identical inputs (tests/tooling/_test_deps.py); the guard suites already do
check() { # <step name> <command>: run in the worktree without the escapes, to <log>.<name>, its exit and seconds beside it
  local t0=${EPOCHREALTIME/,/.} rc
  # shellcheck disable=SC2086 # one word per `-u NAME`
  ( cd "$WT" && env $unset_escapes L7R_TEST_DEPS=reuse bash -c "$2" ) > "$log.$1" 2>&1; rc=$?
  awk -v a="$t0" -v b="${EPOCHREALTIME/,/.}" 'BEGIN { printf "%.2f", b - a }' > "$log.$1.s"
  echo "$rc" > "$log.$1.rc"
}
# LINT FIRST, ALONE (feature 385 T67, plan D86): it takes 0.05 s, and T65's landing waited 122 s on the tests before its lint said
# one test file would be reformatted. A lint failure stops here, the other two never started; a clean lint runs them in parallel.
check lint "$lint"
ran=lint
if [ "$(cat "$log.lint.rc")" = 0 ]; then
  # THE SUITES RUN DEVELOP'S KEPT GUARD AND GATE, and none is compiled for a landing (the GM, 2026-12-24): what lands here is no Rust source, so a
  # guard of the worktree's own would be main's. The worktree's launcher takes that kept copy itself; one from before 2026-12-24, which
  # main may still hold, builds unless its target holds a guard newer than the sources, so a copy is laid there (a copy, never a link: the
  # launcher's time is set on it, and one kept program may be shared by several builds). THE KEPT BUILD OF THE WORKTREE'S OWN TOOL
  # SOURCES GOES FIRST, where there is one: its suites were written with it. Develop's newest over a main three days behind it had 11 of
  # the first 30 suites red, on wording and rules main had not taken (2026-12-24)
  # PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
  kept=${L7R_TOOLS_DIR:-$HOME/.cache/l7r-tools}/good/l7r-guard target=${L7R_GUARD_TARGET:-$HOME/.cache/l7r-cargo-target/${WT##*/}}
  if [ -z "${LAND_TOOLING_CHECKS:-}" ] && [ -x "$WT/scripts/hooks/l7r-guard.sh" ]; then
    own=$(bash "$ROOT/scripts/hooks/lib/tool-source.sh" kept-at "$WT" l7r-guard HEAD 2>/dev/null) && [ -x "$own" ] && kept=$own
    [ -x "$kept" ] && mkdir -p "$target" && cp "$kept" "$target/l7r-guard.good.new" && touch "$target/l7r-guard.good.new" \
      && mv -f "$target/l7r-guard.good.new" "$target/l7r-guard.good" || die "develop's kept guard is not at $kept, and none is compiled here - its refresh makes it (its log: ${kept%/good/*}/build.log)"
    # and its gate, by its own folder, which a launcher of any age runs as the run's fresh one
    [ ! -x "${kept%/*}/l7r-gate" ] || export L7R_GATE_FRESH="$(realpath "${kept%/*}")/l7r-gate"
  fi
  check guard-suites "$guards" & check tooling-tests "$tooling_tests" & wait
  ran="guard-suites tooling-tests lint"
fi
failed=""
for j in $ran; do
  s=$(cat "$log.$j.s"); rc=$(cat "$log.$j.rc")
  { printf -- '--- %s: exit %s\n' "$j" "$rc"; cat "$log.$j"; printf 'land-tooling: step %s %s s\n' "$j" "$s"; } >> "$log"
  steps_json="$steps_json${steps_json:+, }\"$j\": $s"
  [ "$rc" = 0 ] || failed="$failed $j"
  rm -f "$log.$j" "$log.$j.s" "$log.$j.rc"
done
step checks
if [ -n "$failed" ]; then
  steps_done "checks-failed:${failed# }"
  tail -25 "$log" >&2
  die "the checks failed in the worktree (${failed# }; full log: $log) - fix in the clone, commit, run this again"
fi
push=${LAND_TOOLING_PUSH:-scripts/sync-with-main.sh done}
# PROCESS: UNLANDED_WORK_BACKED_UP.off_in_tool_trees
# SYNC_BACKUP=off: the worktree is not a clone - its work is the clone's own commits, backed up at the clone's own stop. Backed
# up under the fixed name backup/<clone>-tooling, a refused landing left a tip no later landing contained, and every one
# after it warned "HEAD is NOT backed up" (2026-10-11)
( cd "$WT" && SYNC_BACKUP=off bash -c "$push" ) >> "$log" 2>&1
rc=$?
step push; steps_done "push-exit-$rc"
# a refusal's reason is above the push's last lines: six lines showed the backup notice and hid the ledger's refusal
if [ "$rc" -eq 0 ] || [ "$rc" -eq 3 ]; then tail -6 "$log"; else tail -25 "$log" >&2; fi
[ "$rc" -eq 0 ] || [ "$rc" -eq 3 ] || die "the push failed (exit $rc; log: $log) - nothing landed"
LT_OUTCOME="landed"
# ...AND MAIN MERGED BACK AT ONCE (the GM, 2026-10-30): the landing is fresh, so main's copy of each landed file and the clone's are
# the same change and merge cleanly now - a later edit then builds on main's copy and never conflicts with it
git -C "$ROOT" fetch -q origin main 2>/dev/null
if [ "$SRC" != HEAD ]; then
  printf 'land-tooling: landed %s on main from %s; the clone is left as it was.\n' "$*" "$(git -C "$ROOT" rev-parse --short "$SRC")"
elif merge_main; then
  printf 'land-tooling: landed %s on main, and merged main back into the clone.\n' "$*"
else
  printf 'land-tooling: landed %s on main. Merging main back conflicts with another session'"'"'s change - run scripts/sync-with-main.sh sync-in.\n' "$*"
fi
