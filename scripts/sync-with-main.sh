#!/usr/bin/env bash
# PROCESS: UNLANDED_WORK_BACKED_UP, SYNC_IN_LOCK_BOUNDED, UNRELATED_HISTORY_REFUSED
# sync-with-main.sh - keep a session clone and main in sync: pull main's tip into the clone
# (sync-in), push the clone's committed work back (push), and refresh main's karo renders
# (render-sync). Encodes the stop-work procedure from CLAUDE.md as a script. (Renamed from its original name,
# GM 2026-07-21: name the purpose, not the culture. "Procedure", never "ritual", GM 2026-08-28: a
# ritual has religious meaning and the setting has real ones; this is a real-world process.)
#
# WHY (GM 2026-07-21): "if you're having to just remember to run the right commands in the right
# order then that seems error prone" - it was. Incidents that shaped this script, all from sessions
# hand-typing the procedure: a push raced another session because the flock was skipped; a render
# rsync ran from the wrong cwd and copied nothing; a cp with 2>/dev/null swallowed its own failure
# and the GM saw stale maps; a building-map generator run from the skill dir wrote its cwd-relative
# outputs to the wrong path, which then got committed. The DOCTRINE lives in docs/process/worktrees.md ("The
# stop-work procedure and render-sync") - this script is that doctrine made mechanical; if the two ever
# disagree, the doc wins and this script has a bug.
#
# RENDER MODEL (GM 2026-07-22): renders no longer flow clone -> main by copy. render-sync
# REGENERATES main's karo renders in place from main's own committed tip (`make render-sync`: the Rust driver, the pool index
# and the record site, feature 449 T222), so a render in main is a pure function of main's code and can never be a stale copy. The
# generation cache (.gencache/rust) makes the regen a cheap no-op when nothing a map reads
# changed. This retired the whole copy machinery: no clone-side pre-render, no rsync, no tip-guard,
# no byte-verify, and sync-in no longer pulls renders into the clone.
#
# Run from anywhere INSIDE a session clone. Subcommands:
#   sync-in         start-of-work pull from main (near-free; almost always a fast-forward)
#   push            stop-work: refuse dirty tree, locked pull+push, overlap advisory (exit 3 =
#                   the pull merged other sessions' edits into files your commits touched -
#                   rerun the relevant gate NOW and fix forward)
#   render-sync     locked, cache-short-circuited regen of main's karo renders, pool index and record site IN PLACE
#                   from main's tip (KARO_ALLOW_MAIN=1 for that one sanctioned regen-in-main)
#   done            push, then render-sync (the common full stop-work)
# NAMES MAIN: lands on main
set -euo pipefail

die() { echo "sync-with-main: $*" >&2; exit 1; }

# THE ROOT IS DERIVED, NOT HARDCODED (feature 131, 2026-08-25): main is found from the tree, wherever it is mounted, with no per-repo
# edit (GUARD_EDIT_OK: comment only - gm-assistant's split-era copy has since diverged). CLONE_MAIN stays as the test seam.
ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || die "not inside a git checkout"
# THE MAIN CHECKOUT IS THE LAYOUT RESOLVER'S ANSWER (feature 463 T071, plan D2 and step 4's unit S0): `karo-gate layout main-checkout`,
# asked in the tree, answers `/karo` for a tree under `/karo/.worktrees/` (476 T56: the old shape's clone under `.clones/`
# gone, and with it the grandparent this once answered). One gate call a run: about 20-50 ms (2026-12-01).
# THE TOOLS' SCRIPTS: the tree's own where it holds the gates, else those beside this one - another project's tree holds none (S2838).
# Exported for the merge drivers below, which git runs in a shell of its own.
TS=$ROOT/scripts; [ -d "$TS/gates" ] || TS=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
export KARO_SCRIPTS=$TS
# the running build's launcher is told the tree it answers for (S2861): run by hand or by the lane, none has, or has named another
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
[ "$TS" = "$ROOT/scripts" ] || export KARO_PROJECT_TREE=$ROOT
SYNC_GATE="$(dirname "${BASH_SOURCE[0]}")/gates/karo-gate.sh"
# PROCESS: SYNC_IN_LOCK_BOUNDED.hook_builds_no_gate
# A HOOK'S RUN BUILDS NO GATE (477 T184, T189; GUARD_EDIT_OK: the hook's path builds nothing it waits on, nothing refused is loosened):
# the edit-time stale-base sync-in passes `--hook` (clone_sync_hooks.rs, `behind`, bounded to 25 s), is logged `hook` and asks every
# gate query of the binary there is, stale or not, building none (KARO_GATE_STALE_OK, KARO_GATE_NO_BUILD; with no binary the query fails
# at once). WHY: gate queries rebuilt a stale gate behind a build slot every builder held, past a hook's timeout (2026-12-08). Set per
# command, never exported into the script: the detached render runner builds as before. A run by hand is logged `hand` and asks as
# before. THE PROMPT RUNS NONE OF THIS (494 T93): the sync dated from one clone a session, and its every-prompt run is gone.
HOOK_RUN=""; RUN_BY=hand; for a in "$@"; do [ "$a" != --hook ] || { HOOK_RUN=1; RUN_BY=""; }; done
built_only() { if [ -n "$HOOK_RUN" ]; then KARO_GATE_STALE_OK=1 KARO_GATE_NO_BUILD=1 "$@"; else "$@"; fi; }
built_only_env() { [ -z "$HOOK_RUN" ] || export KARO_GATE_STALE_OK=1 KARO_GATE_NO_BUILD=1; }   # the same, in a subshell's environment
# EACH STEP'S SECONDS ARE WRITTEN AS IT RUNS (477 T184): the hook's timed-out prompts of 2026-12-08 left no record of which step held
# them, and 477 T180 read them from other logs. `step <name>` ends the step before it (its seconds written) and starts <name> (a
# `start` line, so a run killed mid-step names the step it was in); the exit writes the end and the whole run's seconds. The log is
# beside the trees, every tree's sync-in in one file, and moved aside to `.1` past 4 MB. Never fatal: a log not written stops nothing.
SYNC_T0=${EPOCHREALTIME//[.,]/}; STEP=""; STEP_T0=$SYNC_T0; STEPS_LOG=""
secs() { printf '%d.%03d' $(($1 / 1000000)) $(($1 / 1000 % 1000)); }
step_line() {
  [ -n "$STEPS_LOG" ] || return 0
  printf '%s %s pid=%s %s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%S.%3NZ)" "$ROOT" "$$" "${HOOK_RUN:+hook}${RUN_BY}" "$1" >> "$STEPS_LOG" 2>/dev/null || :
}
step() {
  local now=${EPOCHREALTIME//[.,]/}
  [ -z "$STEP" ] || step_line "step=$STEP $(secs $((now - STEP_T0)))s"
  STEP=${1:-}; STEP_T0=$now
  [ -z "$STEP" ] || step_line "step=$STEP start"
}
steps_end() { step; step_line "end exit=$1 $(secs $((${EPOCHREALTIME//[.,]/} - SYNC_T0)))s"; }
if [ -n "${CLONE_MAIN:-}" ]; then MAIN=$CLONE_MAIN
else MAIN=$(cd "$ROOT" && built_only "$SYNC_GATE" layout main-checkout </dev/null) && [ -n "$MAIN" ] \
  || die "the layout resolver did not answer for $ROOT (scripts/gates/karo-gate.sh layout main-checkout, above)"; fi
# THE LOCK AND THE RENDER RUNNER'S FILES LIE BESIDE THE TREES, under `<main>/.worktrees/` (476 T56: moved from the old shape's
# `<main>/.clones/`, this script their last reader; the host's files moved once as it landed, while no render-sync ran)
LOCK=$MAIN/.worktrees/.sync.lock   # keep this NAME: it is the cross-session lock convention in CLAUDE.md - renaming it stops serializing against sessions still on the old name (renamed ONCE, 2026-08-28, from the "ritual" name the GM retired; a clone syncs in every turn, so the window was minutes)
# THE WAIT FOR THE LOCK IS BOUNDED AND THE RENDER RUNS IN THE BACKGROUND (2026-10-02, feature 442): render-sync held the lock 17-28 s a
# run, so a sync-in waits at most SYNC_LOCK_WAIT seconds for it - busy past that, the mirror is skipped and the tree still merges -
# and hands render-sync to one detached runner that re-renders until main's tip holds still.
# PROCESS: SYNC_IN_LOCK_BOUNDED.lock_wait_bounded
SYNC_LOCK_WAIT=${SYNC_LOCK_WAIT:-30}
# THE EDIT HOOK'S RUN WAITS AT MOST SYNC_HOOK_LOCK_WAIT (500 T70; GUARD_EDIT_OK: a shorter bound on a step, nothing refused is loosened): a GUESS knob
# (UNRESEARCHED). With SYNC_FETCH_SECS it must end inside the 25 s the hook gives the whole sync (`SYNC_BOUND_S`, clone_sync_hooks.rs): the 30 s
# alone passed that, so a busy lock ended the sync and the edit was refused as on a stale base. A test beside that constant holds the sum.
# PROCESS: SYNC_IN_LOCK_BOUNDED.lock_wait_bounded
SYNC_HOOK_LOCK_WAIT=${SYNC_HOOK_LOCK_WAIT:-5}
[ -z "$HOOK_RUN" ] || SYNC_LOCK_WAIT=$SYNC_HOOK_LOCK_WAIT
# THE EDIT HOOK'S FETCH OF GITHUB IS CUT AT SYNC_FETCH_SECS (494 T45; GUARD_EDIT_OK: a bound on a step, nothing refused is loosened): a GUESS knob
# (UNRESEARCHED) - of 290 hook fetches since 2026-12-18 the median was 0.26 s and only the two that hung passed 10 s
# PROCESS: SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded
SYNC_FETCH_SECS=${SYNC_FETCH_SECS:-10}
RENDER_RUNNING=$MAIN/.worktrees/.render-sync.running   # the runner's own lock: one background render-sync at a time
RENDER_LOG=$MAIN/.worktrees/.render-sync.log
RENDER_STATUS=$MAIN/.worktrees/.render-sync.status     # "ok <when> at <tip>" or "FAILED <when> exit <rc> at <tip>"
# The FROZEN maps in its `legacy/` are checked with it: render-sync must never rewrite an exhibit, and the
# dirty-pool warning below is what would say so (feature 161).
POOL=pool

case "$ROOT" in
  "$MAIN") die "this is MAIN, not a tree - the procedure runs from a tree under $MAIN/.worktrees/ (docs/process/worktrees.md)" ;;
  "$MAIN"/.worktrees/*) ;;   # a tree of the develop branch layout (463 T071)
  *) die "$ROOT is not a tree under $MAIN/.worktrees/ - run the procedure from one (476 T56: the old shape's session clones under $MAIN/.clones/ are gone)" ;;
esac
# (476 T56: the old shape's FORBIDDEN clone names - the repository's own and 'gm-assistant', a session's /rename that once let two
# sessions share one clone - went with the clones: a tree under .worktrees/ is named by the pool and the layout, never by a session)
cd "$ROOT"

# THE GIT SETTINGS ARE NO RUN'S CHECK (494 T93; the GM 2026-12-19: "are we checking my name and email every time? That doesn't seem like
# something we should need a hook for"): the committer's identity, the mirror's receive.denyCurrentBranch, the
# plan.md and keyed files' merge drivers and the origin address are set once, by `make git-settings` (setup-dev-env.sh --git-config) - at the container's setup and where
# a pool tree is made - in the config every tree shares. A run that STOPS asks whether one is missing and names it with that command.
# PROCESS: SYNC_IN_LOCK_BOUNDED.settings_not_checked
settings_missing() {
  local key
  for key in user.name user.email receive.denyCurrentBranch merge.plan.driver merge.keyed.driver remote.origin.url; do
    [ -n "$(git -C "$MAIN" config --get "$key" 2>/dev/null)" ] \
      || echo "sync-with-main: git setting $key is missing on $MAIN - set it: make -C $MAIN git-settings" >&2
  done
}
# THE PULLS MERGE THE REVIEW LEDGER BY ROW (461 T187): `.gitattributes` gives the review ledger's month files (.tooling/logs/review-ledger/*.md, 484 T04) git's union, which writes a row both
# sides appended in one hunk twice (2026-11-28's 65ebf1d46b, a pull of dfdb115a6d, doubled three block-review rows) - so both pulls of
# main below (sync-in's, take-tip's merge in its place, and the push's locked pull) name union's driver (git asks a driver of that name
# in its config before its built-in): the ledger by row, every other union file git's union, as the carry, the hand-in and take-main
# merge it (NO_UNION, 461 T149). Passed on the pulls alone, never set in the clone's config, so no other merge of the clone changes.
# The stale binary runs (KARO_GATE_STALE_OK, as the plan driver); where it cannot (no binary, or one older than the verb),
# git's own union writes the file, as before.
UNION_BY_ROW='KARO_GATE_STALE_OK=1 "$KARO_SCRIPTS"/gates/karo-gate.sh land --merge-union %O %A %B %P || git merge-file --union %A %O %B'
# A FEATURE'S TASKS.MD BY THE CARRY'S RULES ON THE SAME PULLS (461 T240): `.gitattributes` names every `tasks.md` the `tasks`
# driver, defined here alone, so a tick's archived boxes and the clone's newly filed ones at the same end merge (2026-11-30's sync-in
# stopped on 464's tasks.md, main's tick 5918d55993 against the clone's filing fc0eedd15d, its other files left staged); a hunk the
# rules do not settle, or no binary, falls to git's own merge, a conflict as before. Any other merge names no such driver: text.
TASKS_BY_BLOCK='KARO_GATE_STALE_OK=1 "$KARO_SCRIPTS"/gates/karo-gate.sh land --merge-tasks %O %A %B %P || git merge-file %A %O %B'
# A PULL STOPPED ON A FEATURE'S ARCHIVE ALONE IS FINISHED BY ITS RULE (464 T133): two ticks on two branches number their archive parts
# alike (main's 461 T240 and the coordinator's T92 both 093, 2026-11-30), so archive/index.json and INDEX.md conflict; a driver sees one
# file and cannot rename the part, so after a pull that stops, `land --merge-archive` keeps main's parts, renumbers the clone's after
# them, unions both indexes and commits the merge. A feature's conflicted plan.md it merges by the carry's section rule (477 T145), main
# standing as the clone: a section main archived (its marker) and the stopped side left open is dropped, the stopped side's new sections
# kept; where that rule stops it names the stop, and anything else unmerged it says, the conflict staying, as before.
MERGE_ARCHIVE='KARO_GATE_STALE_OK=1 "$KARO_SCRIPTS"/gates/karo-gate.sh land --merge-archive'
# A CLOSED TASK'S STALE STUB DROPPED AFTER EACH PULL (468 T74): the tasks driver keeps a withdrawn box withdrawn (468 T72), but plan.md
# merges as text, so the side that filed the task open brought its unfilled stub back; a driver cannot help (git runs one only where both
# sides changed the file). `land --pull-stubs <HEAD before the pull>` reads the pull's merge commit against its two parents and commits
# the stubs it drops on their own; a fast-forward or no merge does nothing, and it never fails the pull.
PULL_STUBS='KARO_GATE_STALE_OK=1 "$KARO_SCRIPTS"/gates/karo-gate.sh land --pull-stubs'

# GITHUB MAIN IS MAIN (feature 130, FR-001, research R7). The trees' `origin` is the main checkout's
# GitHub over HTTPS - the container has no SSH key, and the public repository needs no credential
# to READ; a push presents the PAT through GIT_ASKPASS (scripts/git-askpass-token.sh) from
# development-secrets.ini, never on a command line. An origin that is not GitHub's URL is said by setup-dev-env.sh --git-config, never
# re-pointed (494 T93). CLONE_GITHUB stays as the test seam.
# THE MIRROR'S `origin` IS THE GM'S, NOT OURS (GUARD_EDIT_OK: the GM asked for this, 2026-10-03). It used to be re-pointed to HTTPS too, which
# undid the GM's SSH remote on every sync, so a plain `git push`/`git pull` on the laptop asked for a
# username. The mirror is now refreshed from $GITHUB_URL by URL (mirror_refresh), straight into
# refs/remotes/origin/main, which the guards here and in clone-sync-hooks read - its remote's URL
# is never touched.
GITHUB_URL=${CLONE_GITHUB:-https://github.com/EliAndrewC/karo}
# a project that holds none of our scripts has a GitHub main of its own: its origin's, over HTTPS as ours is (S2861)
if [ -z "${CLONE_GITHUB:-}" ] && [ "$TS" != "$ROOT/scripts" ]; then
  GITHUB_URL=$(git -C "$ROOT" config --get remote.origin.url) || die "$ROOT names no origin, so its GitHub main is unknown"
  GITHUB_URL=$(sed -E 's#^(ssh://)?git@github\.com[:/]#https://github.com/#; /^https:\/\/github\.com\//s#\.git$##' <<<"$GITHUB_URL")
fi
# PROCESS: SECRET_NEVER_COMMITTED.token_through_environment
# THE TOKEN IS ASKED ONLY WHERE SOMETHING IS PUSHED (494 T93): a fetch of the public repository needs none, and the lookup is a gate
# launch (120-170 ms) every run paid.
export GIT_ASKPASS="$TS/git-askpass-token.sh" GIT_TERMINAL_PROMPT=0
push_token() {
  if [ -z "${GITHUB_TOKEN:-}" ] && [ -x "$TS/gates/karo-gate.sh" ]; then
    GITHUB_TOKEN=$(cd "$ROOT" && "$TS/gates/karo-gate.sh" github-token 2>/dev/null </dev/null || true)
    export GITHUB_TOKEN
  fi
}

# THE MIRROR IS REFRESHED FROM GITHUB MAIN, UNDER THE LOCK, FAST-FORWARD ONLY (FR-030), where the repository has no develop. It is
# nobody's workspace, so a refusal here means someone committed in main by hand - the procedure stops
# and says so rather than merging in the mirror. Render-sync follows, cache-short-circuited.
# PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
# UNDER THE STAGED TIERS THE MIRROR FOLLOWS DEVELOP (S1497, the GM 2026-12-25: "I thought our main checkout would be on develop by now,
# not main"; GUARD_EDIT_OK: the commit it stands at, nothing refused is loosened): where the repository has a `develop` (`tools_develop`), else
# it stands at GitHub main. It stands DETACHED at develop's commit, never on the branch: the tools move refs/heads/develop by a swap,
# which would leave a checkout of the branch reading as dirty. Its files are moved by the render runner alone (`mirror_follow`).
mirror_at_develop() {
  # shellcheck source=hooks/lib/tool-source.sh
  source "$(dirname "${BASH_SOURCE[0]}")/hooks/lib/tool-source.sh"
  tools_develop "$ROOT"
  [ -n "$TOOLS_WANT" ]
}

# PROCESS: SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops
mirror_stray() { # true, said on stderr, where the mirror under the staged tiers stands on a commit neither develop nor GitHub main holds
  local b
  for b in refs/heads/develop refs/remotes/origin/main; do
    git -C "$MAIN" merge-base --is-ancestor HEAD "$b" 2>/dev/null && return 1
  done
  echo "sync-with-main: mirror $MAIN carries $(git -C "$MAIN" log -1 --format='%h %s'), which neither develop nor GitHub main holds - a commit made in it by hand (a bare 'cd $MAIN' that leaked into the next command). It stays there and nothing else moves until it is taken out.
It belongs to whoever made it - do NOT move the mirror off it unless it is yours. Recovery: copy the content into THAT session's tree and commit it there, check 'git -C $MAIN status --porcelain' for untracked files, then 'git -C $MAIN checkout --detach develop'." >&2
}

# The mirror brought to develop's tip, under the lock a render holds, so never while one draws. Where it cannot be moved it stands, and
# why is said and left in MIRROR_HELD: work in its tracked files, a git command at work there (its index.lock), or git's own refusal (an untracked file in
# the way). The local branch main, which the checkout then no longer holds, goes on following GitHub's, by fast-forward alone.
# PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_moved_clean
mirror_follow() {
  local out
  MIRROR_HELD=
  mirror_at_develop || return 0
  exec 8>>"$LOCK"; flock 8
  if ! out=$(mirror_stray 2>&1); then
    if [ "$(git -C "$MAIN" rev-parse HEAD)" != "$TOOLS_WANT" ]; then
      out=$(git -C "$MAIN" --no-optional-locks status --porcelain --untracked-files=no 2>&1 | head -3)
      if [ -n "$out" ]; then MIRROR_HELD="its tracked files are changed: $(backup_last "$out")"
      elif [ -e "$(git -C "$MAIN" rev-parse --absolute-git-dir)/index.lock" ]; then MIRROR_HELD="a git command is at work in it (index.lock)"
      elif out=$(git -C "$MAIN" checkout -q --detach "$TOOLS_WANT" 2>&1 8>&-); then :
      else MIRROR_HELD="git refused the move: $(backup_last "$out")"; fi
    fi
    git -C "$MAIN" fetch -q . refs/remotes/origin/main:refs/heads/main 2>/dev/null 8>&- || :
  else MIRROR_HELD=$(printf '%s\n' "$out" | head -1); fi
  exec 8>&-
  [ -z "$MIRROR_HELD" ] || echo "sync-with-main: the mirror $MAIN did not follow develop to ${TOOLS_WANT:0:10} - $MIRROR_HELD"
}

# PROCESS: SYNC_IN_LOCK_BOUNDED.lock_wait_bounded
mirror_refresh() { # [wait-seconds] [local]: with the first, returns 75 when the lock stays busy that long (a sync-in's);
  local rc=0 refresh_from  # `local`: to the origin/main the trees share as it stands, GitHub not asked (a hook's run, 494 T45)
  # By URL, not by remote name: the mirror's `origin` is the GM's (see GITHUB_URL).
  # Under the staged tiers no file moves here and no lock is taken: the caller's render runner moves them (mirror_follow)
  if mirror_at_develop; then
    [ "${2:-}" = local ] || git -C "$MAIN" fetch -q "$GITHUB_URL" +refs/heads/main:refs/remotes/origin/main || die "cannot fetch GitHub main from $GITHUB_URL"
    # PROCESS: SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops
    ! mirror_stray || exit 1
    return 0
  fi
  # no develop any more: detached on what GitHub main holds, it takes its branch again
  if ! git -C "$MAIN" symbolic-ref -q HEAD >/dev/null && ! mirror_stray 2>/dev/null; then refresh_from='git -C "$M" checkout -q main && '; else refresh_from=; fi
  local refresh='git -C "$M" fetch -q "$U" +refs/heads/main:refs/remotes/origin/main && git -C "$M" merge -q --ff-only refs/remotes/origin/main'
  [ "${2:-}" != local ] || refresh='git -C "$M" merge -q --ff-only refs/remotes/origin/main'
  refresh=$refresh_from$refresh
  if [ -n "${1:-}" ]; then flock -E 75 -w "$1" "$LOCK" env M="$MAIN" U="$GITHUB_URL" sh -c "$refresh" || rc=$?
  else flock "$LOCK" env M="$MAIN" U="$GITHUB_URL" sh -c "$refresh" || rc=$?; fi
  [ "$rc" = 75 ] && [ -n "${1:-}" ] && return 75
  [ "$rc" = 0 ] \
    || die "mirror $MAIN cannot fast-forward to GitHub main - someone committed there by hand (main is a MIRROR, nobody's workspace). Inspect 'git -C $MAIN log origin/main..HEAD' and move that work into a clone."
  # GUARD_EDIT_OK: feature 169 - `--ff-only` DOES NOT CATCH THE COMMON CASE, and the documentation
  # said it did. It fails on DIVERGENCE; a mirror that is merely AHEAD of GitHub - one stray commit
  # on top of main's tip, nothing new to pull - satisfies it and prints "Already up to date". So on
  # 2026-08-30, twice, a session committed into the mirror and every later `sync-in` reported
  # `clone synced with GitHub main` while the mirror carried a commit GitHub did not have and every
  # clean clone in the container was refused as stale. `CLAUDE.md` has always described this as
  # stopping the next sync-in; this is the check that makes that true.
  # PROCESS: SYNC_IN_LOCK_BOUNDED.diverged_checkout_stops
  if git -C "$MAIN" rev-parse --verify -q origin/main >/dev/null 2>&1 \
     && ! git -C "$MAIN" merge-base --is-ancestor HEAD origin/main 2>/dev/null; then
    die "mirror $MAIN is AHEAD of GitHub main - it carries $(git -C "$MAIN" log -1 --format='%h %s') which GitHub does not have, so nothing was merged into this clone.
Main is a MIRROR and nobody's workspace: this is a commit made in main's tree, almost always a bare 'cd $MAIN' that leaked into the next command (docs/process/worktrees.md, 'Name the tree in the command'; GUARD_EDIT_OK: message pointer retargeted 2026-09-15, no rule changed). It blocks EVERY clean clone, not just this one.
It belongs to whoever made it - do NOT reset it unless it is yours, because the mirror's working tree may be the only copy. Recovery: format-patch or copy the content into THAT session's clone and commit it there, check 'git -C $MAIN status --porcelain' for untracked files a reset would destroy, then 'git -C $MAIN reset --hard origin/main'."
  fi
}

# WHAT A SYNC-IN ASKS OF GITHUB (494 T45, T93): the prompt syncs nothing, so GitHub is asked by the push, the landing and these two:
# - THE EDIT HOOK'S RUN (`--hook`) asks nothing in the staged coordinator's tree, which takes develop alone; in a tree that takes main it
#   asks once, at most SYNC_FETCH_SECS, and with no answer goes on with the origin/main it has, and says so.
# - A RUN BY HAND waits as long as git does, and stops where the fetch fails.
# origin/main, which every tree shares, is moved by the push itself, and the push refreshes the mirror and starts its render (`done`;
# `mirror`, the tier's direct push). A push from elsewhere is met by the landing's own fetch.
# PROCESS: SYNC_IN_LOCK_BOUNDED.hook_fetch_bounded
fetch_main() {
  local out rc=0 why
  if [ -z "$HOOK_RUN" ]; then git fetch -q origin || die "cannot fetch GitHub main from $GITHUB_URL"; return 0; fi
  out=$(timeout -k 2 "$SYNC_FETCH_SECS" git fetch -q origin 2>&1) || rc=$?
  [ "$rc" != 0 ] || return 0
  if [ "$rc" = 124 ] || [ "$rc" = 137 ]; then why="no answer in $SYNC_FETCH_SECS s, SYNC_FETCH_SECS"; else why=$(backup_last "$out"); fi
  echo "sync-with-main: NOTE - GitHub main was not fetched ($why); going on with origin/main as it stands, $(git rev-parse --short origin/main 2>/dev/null || echo none)"
}

# SYNC-IN IS THE WHOLE FLOW (feature 130, FR-030, plan design note 8): fetch GitHub main -> mirror fast-forward -> render-sync in the
# mirror -> merge into the tree. Run by hand, and by the edit hook on a clean tree behind its base; never at a prompt (494 T93).
# A NEW CLONE NO LONGER BORROWS A SIBLING'S ROLL CACHE (feature 449 T218): feature 167's seed_roll_cache copied a sibling's
# whole `.gencache` into a clone with none, to spare it re-rolling the Python hamlets; their roll store (`.gencache/rolls`) has
# not been written since that engine was deleted (2026-11-07), so the copy only spread a dead store, 6.0 GB in one clone.

# How many commits of HEAD a rewrite of main replaced, and the newest: "2 <id>", empty for none (526 T70). A rewrite that starts partway
# keeps every earlier commit, so a tree left on the old history still has a merge base with main; its replaced commits are the rows of
# the rewrite records whose two ids differ. The records are read from origin/main, since a tree on the old history lacks them.
replaced_commits() {
  local ours rows rc=0
  ours=$(git rev-list origin/main..HEAD) || return 1
  [ -n "$ours" ] || return 0
  rows=$(git grep -h -E '^ +[0-9a-f]{40} [0-9a-f]{40}$' origin/main -- ':(top).tooling/logs/history-rewrite-*') || rc=$?
  [ "$rc" -le 1 ] || return 1   # 1: no record there
  printf '%s\n' "$rows" "$ours" | awk 'NF == 2 && $1 != $2 { old[$1] = 1 } NF == 1 && $1 in old { n++; if (n == 1) newest = $1 } END { if (n) print n, newest }'
}

# A CLONE WHOSE HISTORY SHARES NO COMMIT WITH MAIN'S IS REFUSED (feature 301 FR-019; GUARD_EDIT_OK: a new refusal of a
# state that cannot occur until a history rewrite, nothing loosened). The scrub of 2026-10 rewrote main's history to drop
# the built record pages; a clone still on the old history would MERGE the two unrelated histories on its next pull and
# bring every dropped file back. So is a tree holding a commit the rewrite replaced (526 T70). The refusal names the remake that
# moves its work across: in the develop branch layout a tree is a worktree of $MAIN, so a fresh worktree from origin/main, never a clone (476 T98; the old shape's 'git clone $MAIN $ROOT.new'); its
# words are the landing's first pass's too (`rust/gate/crates/land_run/src/parity.rs`), changed together.
# PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
# PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
# PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
# PROCESS: UNRELATED_HISTORY_REFUSED.unrelated_tree_refused
# PROCESS: UNRELATED_HISTORY_REFUSED.remade_never_merged
refuse_unrelated_history() {
  local held why
  git rev-parse -q --verify HEAD >/dev/null && git rev-parse -q --verify origin/main >/dev/null || return 0
  if git merge-base HEAD origin/main >/dev/null 2>&1; then
    held=$(replaced_commits) || die "could not read whether this tree holds a commit that main's history rewrite replaced (above)"
    [ -n "$held" ] || return 0
    why="this tree is on the history that main's rewrite replaced (${held% *} of its commits, the newest ${held#* })"
  else
    why="this tree's history shares no commit with main's"
  fi
  die "$why - main's history was rewritten (feature 301's scrub, .tooling/logs/history-rewrite-301/). A pull would merge the old history back in. Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C $MAIN worktree add --detach $ROOT.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits that record does not list (git -C $ROOT log --oneline HEAD --not --remotes) and retire $ROOT - a pool tree by make builder-tree-drop TREE=$ROOT REASON=\"unrelated history\", then make builder-tree-adopt TREE=$ROOT.new"
}

# THE NEW LAYOUT'S COORDINATOR TREE TRACKS DEVELOP (463 T100): the tools build from develop and its builders start there (464 T62), and the
# coordinator files onto staging, which develop is promoted from - so after GitHub main the tree takes develop's tip too, and clone-sync
# judges it stale against develop as well as main (`clone_sync_hooks.rs`, `behind`), never refusing what this sync cannot mend. Only in
# the registry's coordinator tree: another tree takes main alone, and the guard judges it against main alone.
coordinator_tree() { [ "$(cd "$ROOT" && built_only "$SYNC_GATE" layout coordinator </dev/null 2>/dev/null)" = "$ROOT" ]; }

# PROCESS: SYNC_IN_LOCK_BOUNDED.staged_tree_takes_develop
# UNDER THE STAGED TIERS THE COORDINATOR'S TREE TAKES NO GITHUB MAIN (477 T452): it files onto staging and takes develop's tip; the
# correctness tier's promotion brings main in by its integrate. WHY: on 2026-12-13 this sync-in merged GitHub main into the tree
# (7e997e81f6), giving it an archive staging did not hold, so every later `make file-staged` stopped on 477's archive and the runner's
# handouts were refused for the tree's unfiled commits until the session moved the tree back onto staging's tip by hand. True where
# this tree is the registry's coordinator tree and develop exists (`tools_develop`, the tools' own reading); clone-sync judges that tree against develop alone (`clone_sync_hooks.rs`, `staged`).
staged_coordinator() {
  # shellcheck source=hooks/lib/tool-source.sh
  source "$(dirname "${BASH_SOURCE[0]}")/hooks/lib/tool-source.sh"
  tools_develop "$ROOT"
  [ -n "$TOOLS_WANT" ] && coordinator_tree
}

take_develop() {
  local dev
  coordinator_tree || return 0
  dev=$(git rev-parse -q --verify refs/heads/develop) || return 0
  git merge-base --is-ancestor "$dev" HEAD && return 0
  git -c merge.directoryRenames=true -c merge.union.driver="$UNION_BY_ROW" -c merge.tasks.driver="$TASKS_BY_BLOCK" \
    merge --no-edit -q "$dev" \
    || die "the coordinator's tree did not take develop's tip $(git rev-parse --short "$dev") (above) - resolve or set aside the work named, then sync-in again"
  echo "sync-with-main: the coordinator's tree took develop's tip $(git rev-parse --short "$dev")"
}

# THE STALE STUBS DROPPED AFTER EACH MERGE, NOT ONCE AFTER BOTH (S1241): `land --pull-stubs` reads HEAD's own merge against <before>, so
# asked once after main and then develop had merged, it was handed a HEAD that was no parent of the merge and dropped nothing. Each
# merge is asked with the HEAD it began from; one that moved nothing asks nothing.
drop_stubs() { # <HEAD before the merge>
  [ "$(git rev-parse HEAD)" != "$1" ] || return 0
  step pull-stubs
  ( cd "$ROOT" && built_only_env && eval "$PULL_STUBS" "$1" ) || :
}

sync_in() { # [--hook]
  # BOUNDED AND BACKGROUND, AND NO LOCK AT ALL WHEN THE MIRROR IS AT THE TIP (feature 442): a sync-in run by hand took the mirror
  # lock unbounded and rendered in the foreground, and after a landing it waited ~3 min behind that landing's own render-sync
  # (trial 441) - though the push had already brought the mirror to GitHub's tip. A foreground render by hand is `render-sync`.
  local skipped="" staged=""
  STEPS_LOG=$MAIN/.worktrees/.sync-in.steps.log
  [ "$(stat -c %s "$STEPS_LOG" 2>/dev/null || echo 0)" -le 4194304 ] || mv -f "$STEPS_LOG" "$STEPS_LOG.1" 2>/dev/null || :
  trap 'rc=$?; steps_end "$rc"; [ "$rc" = 0 ] || settings_missing' EXIT
  STEP=setup; step_line "step=setup start"   # from the script's start: the layout queries
  if staged_coordinator; then staged=1; fi
  if [ -z "$HOOK_RUN" ] || [ -z "$staged" ]; then step fetch; fetch_main; fi
  # PROCESS: UNRELATED_HISTORY_REFUSED.unrelated_tree_refused
  refuse_unrelated_history
  step mirror
  # PROCESS: SYNC_IN_LOCK_BOUNDED.no_lock_at_tip
  # PROCESS: SYNC_IN_LOCK_BOUNDED.lock_wait_bounded
  # PROCESS: SYNC_IN_LOCK_BOUNDED.render_detached
  # PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
  if mirror_at_develop; then
    mirror_refresh "" local; render_sync_background  # GitHub was asked above; the runner takes the lock and moves the mirror
  elif [ "$(git -C "$MAIN" rev-parse -q --verify HEAD 2>/dev/null)" = "$(git rev-parse -q --verify origin/main)" ]; then
    render_sync_background  # the mirror already holds GitHub main: no refresh, no lock to wait on; the render runner (never blocking)
    # is still started, so a render an earlier pass FAILED is retried and its failure reported
  elif mirror_refresh "$SYNC_LOCK_WAIT" ${HOOK_RUN:+local}; then
    render_sync_background
  else
    skipped=1
  fi
  # A SKIPPED REFRESH IS SAID, NEVER REPORTED AS DONE (464 T106: the mirror stood at 3488704400 for ~8 hours while main moved)
  [ -z "$skipped" ] || echo "sync-with-main: NOTE - the mirror lock stayed busy for ${SYNC_LOCK_WAIT}s (a push or a render-sync holds it), so the mirror $MAIN was not refreshed (it stands at $(git -C "$MAIN" rev-parse --short HEAD 2>/dev/null), GitHub main at $(git rev-parse --short origin/main 2>/dev/null)); the next push or sync-in refreshes it"
  # merge.directoryRenames: a file a clone added under a directory main renamed follows the rename instead of
  # stopping the merge (feature 329 moved the whole project; research.md R5 measured both outcomes). The global git
  # config sets it too, for the clones whose own copy of this script predates the move.
  # THE CLONE TAKES MAIN OVER ITS UNCOMMITTED SECTIONED FILES (feature 461 T30, plan D11): `git pull` stops on a file the clone holds
  # edited that main changed, and the coordinator's clone holds its plan.md, tasks.md and review ledger edited while
  # the lane pushes - so where the pull would stop on such a file, take-tip.sh (land-alone's step 7, kept) takes main piece by piece,
  # the uncommitted work kept; a conflict it cannot resolve moves nothing and is named.
  step take-main
  local take owed pre
  pre=$(git rev-parse HEAD)
  take="$(dirname "${BASH_SOURCE[0]}")/take-tip.sh"
  if [ -n "$staged" ]; then
    echo "sync-with-main: the staged tiers: the coordinator's tree takes develop, never GitHub main (promotion's integrate brings main)"
  elif owed=$(built_only "$take" --owed origin/main) || die "could not read what GitHub main changes under the clone's uncommitted edits (above)"
    [ -n "$owed" ]; then
    echo "sync-with-main: a pull would stop on the clone's uncommitted $(printf '%s ' $owed)- taking GitHub main with that work kept (take-tip.sh)"
    # through built_only (477 T188): the take's archive merge asks `layout common` and `land --merge-archive`, and its tasks driver
    # `land --merge-tasks`, each a child of take-tip's Python that inherits this environment - so the hook's take builds no gate
    GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=merge.union.driver GIT_CONFIG_VALUE_0="$UNION_BY_ROW" \
      GIT_CONFIG_KEY_1=merge.tasks.driver GIT_CONFIG_VALUE_1="$TASKS_BY_BLOCK" built_only "$take" origin/main \
      || die "the clone did not take GitHub main (above) - commit or set aside the work named, then sync-in again"
  else
    # PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
    # a hook's run merges the ref at hand, never a pull: its fetch would ask GitHub again, with no bound (494 T45)
    local from=(pull --no-rebase origin main); [ -z "$HOOK_RUN" ] || from=(merge --no-edit origin/main)
    git -c merge.directoryRenames=true -c merge.union.driver="$UNION_BY_ROW" -c merge.tasks.driver="$TASKS_BY_BLOCK" \
      "${from[@]}" || ( cd "$ROOT" && built_only_env && eval "$MERGE_ARCHIVE" )
  fi
  drop_stubs "$pre"
  step take-develop
  pre=$(git rev-parse HEAD)
  take_develop
  drop_stubs "$pre"
  step pool-index
  clone_index_refresh
  # No render pull-in anymore (GM 2026-07-22): its old rationale was that a clone's stale renders
  # would flow back into main via render-sync's copy - but render-sync no longer copies anything,
  # it REGENERATES main in place, so nothing flows clone -> main and the clone never needs main's
  # renders. A clone regenerates whatever map it iterates on; the GM browses renders in main.
  # THE SESSION-CLONE SETUP RESTORES THE TOOLING STATE (feature 451 T258): a clone with no state mirror yet - a fresh clone, a lost
  # container's replacement - takes its branch's check answers and event logs back, once, in the background (nothing waits on it).
  step state-restore
  built_only "$(dirname "${BASH_SOURCE[0]}")/state-sync.sh" restore --if-fresh || :
  date > "$(git -C "$ROOT" rev-parse --absolute-git-dir)/sync-with-main.stamp"
  if [ -n "$staged" ]; then echo "sync-with-main: clone synced with develop (git)"; else echo "sync-with-main: clone synced with GitHub main (git)"; fi
}

# THE CLONE GETS ITS OWN POOL INDEX (GM 2026-08-27). pool/index.html is derived and gitignored, and
# render-sync writes only main's - so a clone had none, and the GM could not use it as an index of
# that clone's work in progress. Refreshed at each sync-in (`make pool-index` writes it by hand) through the skill's `pool-index-if-stale`, the Rust pool walk's index (feature 449 T220,
# GUARD_EDIT_OK: a comment brought up to date, nothing loosened), which rewrites the page only when it differs, so a no-change
# run writes nothing. Never fatal: a broken index must not stop a sync.
clone_index_refresh() {
  [ -f "$ROOT/Makefile" ] || return 0
  ( cd "$ROOT" && built_only_env && make --no-print-directory pool-index-if-stale ) \
    || echo "sync-with-main: WARNING - pool index refresh failed in the clone (run: make pool-index)" >&2
}

push_cmd() {
  push_token
  # PROCESS: UNFINISHED_CARRY_LANDS_NOTHING.asked_first
  # AN UNFINISHED CARRY-OVER PUSHES NOTHING (451 T292; the land crate's unfinished.rs holds T270's landing and the one copy of the
  # check): a cherry-pick, merge, revert or rebase in progress, an unmerged path or a staged change is refused here, each line
  # ending in the command that finishes it - before the dirty-tree line below, which names no command, and which a merge standing
  # with nothing left to stage passes.
  "$TS/gates/karo-gate.sh" land --unfinished "$ROOT" >&2 || die "unfinished work in the clone (above) - finish it with the command its line gives, then push"
  [ -z "$(git status --porcelain)" ] || die "uncommitted changes - commit first (the procedure never writes your commit for you)"
  # PROCESS: UNRELATED_HISTORY_REFUSED.unrelated_tree_refused
  git fetch -q origin 2>/dev/null && refuse_unrelated_history
  # GUARD_EDIT_OK: 486 T09 (plan D7) - THE PUSH WRITES NO LEDGER ROW (it wrote the plan reviews' rows here since 385 T72): a
  # builder's plan reviews ride in its hand-in's commit (the land crate's hand_in/rows.rs), the session's are written by
  # `make file-staged` into its filing, so what is pushed is the snapshot alone; every owed pass still refuses at the checks below
  # THE CHEAP QUESTIONS FIRST (feature 405 T34, D6; landing-analysis.md): what holds the landing and the review gate's
  # occasions answer in under a second, and T12's landing met them only after `karo-gate push-checks` and the claims gate had run.
  # So the fetch, the delta, the holding rule, the review gate and the plan gate come first; nothing else moved.
  # files OUR unpushed commits touch, captured BEFORE the pull so the overlap test is honest.
  # INCOMING files = what the pull moves HEAD across - NOT a diff against post-push origin/main,
  # which contains our own commits and false-flags every push (the script's own first dogfood run
  # caught exactly that bug: a no-op pull reported our just-pushed files as overlap).
  # PROCESS: WORK_COMPARED_WITH_DEVELOP.landing_from_main
  # a push lands on main, so every check below reads its delta from main: an empty base says so (rust/gate/crates/core/src/delta_base.rs)
  export KARO_DELTA_BASE=
  local base before ours theirs overlap
  git fetch -q origin || die "cannot fetch GitHub main from $GITHUB_URL"   # the delta and the route are judged against the LATEST main
  base=$(git rev-parse origin/main)
  before=$(git rev-parse HEAD)
  ours=$(git diff --name-only "$base"...HEAD | sort -u)
  # A FEATURE IN PROGRESS LANDS NOTHING - ON EITHER ROUTE (feature 133, GM 2026-08-25: *"even though
  # we are literally working on a feature and that feature is not yet done, you still pushed back to
  # main anyway. And that is the kind of thing that I am trying to prevent with this tooling."*).
  # The active feature is DERIVED, not declared, so it cannot be evaded by not setting the pointer:
  # any specs/open/features/NNN-*/tasks.md with an open box that (a) our delta touches, or (b) .tooling/feature.json
  # names, is a feature in progress. While one exists the push is refused - DIRECT or GATED, no flag -
  # with ONE mechanical exception the GM kept: a delta consisting solely of that feature's own
  # specs/open/features/NNN-*/ directory (the spec-number claim for concurrent sessions). Nothing else rides along.
  local active="" pointer="" f
  # GUARD_EDIT_OK: feature 383 FR-006 - the Python calls from here on stay out of `karo-gate push-checks`, each for one reason: it runs
  # after the fetch (the checks above precede it) and its answer is a VALUE the shell's own branches read - the feature
  # pointer, which features are in progress, the performance flag, the remote merge's route -
  # not a pass or refusal of its own. The escape reads (`karo-gate escape reason-ok`) run only when an escape is set.
  # GUARD_EDIT_OK: feature 496 T20 - removing an operation: the pointer's old path, which nothing writes any more
  f="$ROOT/.tooling/feature.json"
  pointer=$("$TS/gates/karo-gate.sh" json-field "$f" feature_directory 2>/dev/null </dev/null | sed 's#/*$##' || true); [ "$pointer" = "-" ] && pointer=""
  # GUARD_EDIT_OK: 498 T05 - the features asked of the one lookup, in either layout: a pointer kept from before its feature moved is
  # read where it stands now, and a gate that cannot name the delta's features refuses, as the loop below fails closed
  [ -z "$pointer" ] || pointer=$("$TS/gates/karo-gate.sh" find --root "$ROOT" "$pointer" 2>/dev/null </dev/null || printf '%s' "$pointer")
  local touched=""
  if grep -q '^specs/' <<< "$ours"; then
    # PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
    # GUARD_EDIT_OK: 498 T35 - the standalone tasks' home is asked as a feature's directory is, though it has no tasks.md
    touched=$("$TS/gates/karo-gate.sh" find --holders <<< "$ours") || { printf 'sync-with-main: karo-gate find --holders failed (above), so the features this push changes are unknown\n' >&2; exit 1; }
  fi
  for f in $touched "$pointer"; do
    # feature 330 (FR-002, GUARD_EDIT_OK; plan review round 4): ANY open box still makes a feature in progress - indented,
    # unread or otherwise, as before - unless its spec's status line CLOSES it (Done, Superseded by, Withdrawn: the
    # words `karo-gate open-features` states once, Rust since feature 449 T118). The exemption fails closed: an error or no answer
    # counts as not closed.
    # PROCESS: LANDING_TAKES_FINISHED_WORK.active_task_holds
    # PROCESS: LANDING_TAKES_FINISHED_WORK.spec_claim_passes
    # GUARD_EDIT_OK: feature 405 T32 (D4; the GM 2026-10-20: "I do not want each landing to owe a lands open line") - only the
    # task being worked holds a landing: `karo-gate open-features --holding` names each started task (`make task-start`, a mark per task,
    # any worktree's - GUARD_EDIT_OK: feature 451 T254) whose edits this delta carries, while it is open and `KARO_LAND_TICKS` (set by
    # `make land`) does not name it; a task nobody has started holds nothing.
    if [ -n "$f" ] && [ -n "$("$TS/gates/karo-gate.sh" open-features --holding "$ROOT/$f" 2>/dev/null || echo fail-closed)" ]; then
      [ "$("$TS/gates/karo-gate.sh" open-features --closed-by-status "$ROOT/$f" 2>/dev/null)" = yes ] || active="$active $f"
    fi
  done
  active=$(printf '%s\n' $active | sort -u | tr '\n' ' ' | sed 's/ *$//')
  # (the closing check - a touched feature that reads closed carries its report - runs in `karo-gate push-checks`, above; feature 383)
  if [ -n "$active" ]; then
    local outside
    outside=$(printf '%s\n' "$ours" | grep -vE "^(${active// /|})/" || true)
    if [ -n "$outside" ] || [ "$(printf '%s\n' $active | wc -l)" -gt 1 ]; then
      printf '\n\033[1mREFUSED: feature %s has a task IN PROGRESS - its work lands with the task.\033[0m\n' "$active" >&2
      for f in $active; do "$TS/gates/karo-gate.sh" open-features --holding "$ROOT/$f" 2>/dev/null | sed "s|^|  $f holds: |" >&2; done  # GUARD_EDIT_OK: feature 375 D18 - name the boxes that hold it
      printf 'Neither route lands a feature in progress, and there is no flag. The one exception is a push of\n' >&2
      printf 'that feature'"'"'s own specs/ directory ALONE (the spec-number claim); this delta also touches:\n' >&2
      printf '%s\n' "$outside" | sed 's/^/  /' >&2
      printf 'Hand the task in with `make builder-done F=<n> T=<id> MSG="<subject>"` (its commit carries its tick; the lane lands it: it runs what the\nlanding owes and pushes it), or move the unrelated change to another clone. The work stays here - mid-task work is sacred.\n\n' >&2
      exit 1
    fi
    echo "sync-with-main: feature $active is in progress - this push is its specs/ directory alone (the claim), allowed"
  fi
  # pull+push as ONE locked unit: no other session can slip a push into the gap (CLAUDE.md step 2).
  # HEAD:main, NOT main (GM 2026-07-27): `git push origin main` pushes the local REF NAMED main and
  # ignores what is checked out, so a session on any other branch silently pushed a stale ref and
  # got "! [rejected] main -> main (non-fast-forward)" while `git rev-list --count origin/main..HEAD`
  # reported it 4 ahead and 0 behind - every diagnostic says fast-forward and the error names a ref
  # you never touched. `HEAD:main` pushes what you actually committed.
  # THE MANDATED REVIEWS ARE CHECKED BEFORE THE PUSH, not after (feature 127 audit, 2026-08-24).
  # A spec ships with a fidelity verdict; a re-rolled settlement map ships with its review logged. Both
  # were mandated and unenforced, and both had already been skipped in practice. Checked here
  # because this is the moment work becomes everyone else's problem.
  # PROCESS: SPEC_REVIEWED_BEFORE_BUILD.unreviewed_refused
  "$(dirname "$0")/gates/review-gate.sh" || exit 1
  # GUARD_EDIT_OK: feature 243 - AND A PLAN'S DECISIONS ARE REVIEWED BEFORE ITS TASKS ARE TICKED. review-gate
  # holds the spec; a plan is written after that verdict and nothing read it, so a narrowing reached ticked
  # tasks and main unchecked (F243/research.md R1). `make tick` asks the same question, but a box can
  # be ticked by hand, so the push is where it holds.
  # PROCESS: PLAN_REVIEWED_BEFORE_TICK.push_held
  "$(dirname "$0")/gates/plan-gate.sh" || exit 1
  # GUARD_EDIT_OK: feature 383 FR-006 (the GM 2026-10-12: "Although I agree that the combining all the different checks into
  # one is lower impact, it does still seem worth doing") - THE PUSH'S PYTHON CHECKS RUN IN ONE PROCESS, in the order this
  # block ran them, each as it runs alone and each refusing with the line it refused with here: scripts/gates/`karo-gate push-checks`
  # holds the table (duplicate defs, file scale, stale dirs, the function cap, the ledger, entry headings, research pointers,
  # partial citations, the download list, the record and glossary builds, spec-lint, the Affects line, conflict markers, the
  # green-gate stamp), every guard with its self-test first - run once per version of its code (FR-007). Why each runs HERE as
  # well as at the gate stands at its row there: a docs-, tests- or record-only delta takes the DIRECT route and runs no gate.
  # Every check the old block ran is in the table; nothing is loosened. The two escapes stay here, logged as before.
  local skip=()
  # shellcheck source=/dev/null
  . "$TS/hooks/lib/guardlog.sh" 2>/dev/null || guard_log() { :; }
  # PROCESS: CHECK_PASS_OWES_LEDGER_ROW.push_refuses
  if [ -n "${LEDGER_ROWS_OK:-}" ]; then
    if ! "$TS/gates/karo-gate.sh" escape reason-ok <<<"$LEDGER_ROWS_OK" >/dev/null; then
      guard_log sync-with-main blocked "$LEDGER_ROWS_OK" LEDGER_ROWS_OK-no-reason
      die "LEDGER_ROWS_OK needs a REASON: two words and eight characters, saying why these passes land without their rows"
    fi
    # ESCAPE RECORDED HERE: LEDGER_ROWS_OK as push
    guard_log sync-with-main escaped "$LEDGER_ROWS_OK" ledger-rows-ok
    echo "sync-with-main: ledger-row guard BYPASSED - $LEDGER_ROWS_OK" >&2
    skip+=(--skip ledger-owed)
  fi
  # PROCESS: PUSH_NEEDS_GREEN_GATE.stamp_escape
  # GUARD_EDIT_OK: feature 170 - the green-gate guard's escape records its firing and needs a reason (an environment
  # variable's VALUE is its reason, GM 2026-08-30); an escape nobody can audit is indistinguishable from the rule not existing.
  if [ -n "${GATE_STAMP_OK:-}" ]; then
    if ! "$TS/gates/karo-gate.sh" escape reason-ok <<<"$GATE_STAMP_OK" >/dev/null; then
      guard_log sync-with-main blocked "$GATE_STAMP_OK" GATE_STAMP_OK-no-reason
      die "GATE_STAMP_OK needs a REASON, not just a value: two words and eight characters, e.g. GATE_STAMP_OK=\"the gate is green on this content, the stamp predates a docs-only commit\". An escape nobody can audit is indistinguishable from the rule not existing (GM 2026-08-30, feature 170)."
    fi
    guard_log sync-with-main escaped "$GATE_STAMP_OK" gate-stamp-ok
    echo "sync-with-main: green-gate guard BYPASSED - $GATE_STAMP_OK" >&2
    skip+=(--skip "gate-stamp selftest" --skip gate-stamp)
  fi
  # GUARD_EDIT_OK: feature 375 FR-009/FR-014, moved into the runner by feature 383 (its plan review: a pass or refusal with an
  # escape, as the two above) - a touched feature that reads closed carries its report and the measurements other specs
  # carried to it; a genuinely exempt case passes CLOSE_OK="<reason>", recorded
  # PROCESS: FEATURE_CLOSES_WITH_REPORT.push_escape
  if [ -n "${CLOSE_OK:-}" ]; then
    # GUARD_EDIT_OK: S1343 - a reason under the floor is refused in words, as the two above; it was ignored without one
    if ! "$TS/gates/karo-gate.sh" escape reason-ok <<<"$CLOSE_OK" >/dev/null; then
      guard_log sync-with-main blocked "$CLOSE_OK" CLOSE_OK-no-reason
      die "CLOSE_OK needs a REASON, not just a value: two words and eight characters, saying why this feature closes without what closing owes"
    fi
    guard_log sync-with-main escaped "$CLOSE_OK" close-ok
    skip+=(--skip closing)
  fi
  # PROCESS: PUSH_NEEDS_GREEN_GATE.unstamped_refused
  "$TS/gates/karo-gate.sh" push-checks "$ROOT" "${skip[@]}" || exit 1
  # THE SEAMS AND THE ROUTE, DECIDED BEFORE THE GATES (feature 430 T04): the cohort gate is the gated route's, and the gates the
  # route owes run side by side below. The seams and the routes are explained where the route is printed, further down.
  local seams=""; [ -f "$ROOT/Makefile" ] || seams=1
  local route
  if [ -n "$seams" ] && [ -n "${CI_ROUTE:-}" ]; then route=$CI_ROUTE
  elif [ -f "$ROOT/Makefile" ]; then
    route=$( { cd "$ROOT" && make --no-print-directory ci-status ROUTE=1; } 2>/dev/null | tail -1 || true)
    # PROCESS: PAID_CI_RUN_CONDITIONS.undecided_refused
    # AN UNDECIDED ROUTE IS NOT A DIRECT ROUTE. If the dispatcher could not answer, engine code
    # could be sitting in the delta; falling through to the free push would land it ungated.
    case "$route" in DIRECT|GATED) ;; *) die "could not decide the route ('make ci-status ROUTE=1' said '${route:-nothing}') - not pushing. Run it by hand to see why." ;; esac
  else route=DIRECT; fi   # a tree with no karo skill (a fixture) has nothing to gate
  # the record gate and the claims gate are shell scripts with their own refusals, not Python checks (features 311, 316), and
  # the landing cohort's gate on the gated route (feature 386: a DIRECT delta changes no map). SIDE BY SIDE, EVERY REFUSAL
  # REPORTED (feature 430 T04, D4; the GM 2026-10-26, item 4): one after another they cost their sum - 5.7 s, 2.3 s and 8.8 s
  # measured 2026-10-26 (each timed alone, `F430/request.md`) - and the first refusal hid the rest
# PROCESS: RESEARCH_CLAIMS_CHECKED.owed_refused
  local gates=(entry-gate claims-gate) gdir g failed=()
# PROCESS: NO_KNOWN_REGRESSION_LANDS.cohort_required
  [ "$route" = GATED ] && gates+=(cohort-gate)
  gdir=$(mktemp -d); GATE_SCRATCH=$gdir   # removed by backup_on_exit too, on an interrupt or a die (feature 449 T101)
  for g in "${gates[@]}"; do ( "$TS/gates/$g.sh" > "$gdir/$g.log" 2>&1; echo $? > "$gdir/$g.rc" ) & done
  wait
  for g in "${gates[@]}"; do
    cat "$gdir/$g.log"
    [ "$(cat "$gdir/$g.rc" 2>/dev/null)" = 0 ] || failed+=("$g")
  done
  rm -rf "$gdir"
  [ "${#failed[@]}" = 0 ] || { printf 'sync-with-main: refused by %s - each refusal is above; nothing pushed\n' "${failed[*]}" >&2; exit 1; }
  # THE TEST SEAMS ARE HONORED ONLY IN A FIXTURE (feature 132, docs/process/feature-work/part-2.md - the fidelity
  # reviewer's aside): a tree with no karo skill Makefile is the only tree the tests build, and
  # on a real clone `CI_ROUTE=DIRECT` would have skipped the gated route entirely. So the seams
  # (CI_WORK_BUDGET_REVIEW, CI_ROUTE, CI_MERGE) are read only when that Makefile is absent.
  # (The Python call counts' review, `make perf-review` of feature 427 T03, ran here until feature 449 T223: its rule went with the
  # Python engine it counted (feature 444 T39), and a .PHONY name with no rule answered exit 0, so every push passed a review that
  # read nothing. The work budget's ratchet below is its successor; its recipe printed "suspended" and passed every push until
  # feature 449 T224 had it count the stages through the Rust driver and l7r-building-maps's counting build.)
  # THE WORK BUDGET'S RATCHET (feature 443 FR-006, plan D7; 444 FR-022; 449 T224): an ACCEPTED hamlet stage's counted operations may
  # not grow past its accepted figure or twice its budget, nor a pool-sheet stage's past twice its budget on any sheet; a stage
  # nothing counts is printed, never passed silently; nothing to hold on a push with no engine code. No round-arbiter accept clears
  # it - the GM's words through `make budget-change` do. CI_WORK_BUDGET_REVIEW is its fixture seam.
  if [ -n "$seams" ] && [ -n "${CI_WORK_BUDGET_REVIEW:-}" ]; then bash -c "$CI_WORK_BUDGET_REVIEW"; elif [ -f "$ROOT/Makefile" ]; then ( cd "$ROOT" && make --no-print-directory work-budget-review ROUTE="$route" ); else true; fi \
    || die "make work-budget-review refused (or failed to run) - a held stage's work above grew past its figure, or a counting run failed (its reason above); make the stage do less work, or only the GM's words through make budget-change raise it (feature 443)"
  # PROCESS: PAID_CI_RUN_CONDITIONS.route_by_delta
  # TWO ROUTES TO MAIN, CHOSEN BY THE DELTA, NEVER BY THE SESSION (feature 130, FR-002). The delta
  # is inspected against the LATEST GitHub main (fetched above). DIRECT: no karo engine code in
  # our own commits - a locked pull+push, free. GATED: engine code - it lands only when `make gated-check`'s conditions hold, a green
  # local `make done` of the merged engine content above all (FR-001a; the remote path that also ran here is deleted). There is no
  # override of the gated route. CI_ROUTE / CI_MERGE are the test seams.
  echo "sync-with-main: route $route (karo engine code in our delta -> GATED, a green local make done; otherwise DIRECT)"
  if [ "$route" = GATED ]; then
    if [ -n "$seams" ] && [ -n "${CI_MERGE:-}" ]; then bash -c "$CI_MERGE"; else ( cd "$ROOT" && make --no-print-directory gated-check ); fi \
      || die "gated route: nothing landed (the conditions refused - see above; the work stays in this clone)"
  fi
  # PROCESS: HISTORY_NEVER_REWRITTEN.rewrite_refused
  flock "$LOCK" sh -c 'pre=$(git rev-parse HEAD) && { git -c merge.union.driver="$1" -c merge.tasks.driver="$2" pull --no-rebase origin main || eval "$3"; } && { eval "$4 $pre" || :; } && git push origin HEAD:main' sh "$UNION_BY_ROW" "$TASKS_BY_BLOCK" "$MERGE_ARCHIVE" "$PULL_STUBS"
  # A HOLD THIS PUSH LANDED IS NAMED (461 T174, 468 T168): a builder's pool tree whose work origin/main now holds is named with its
  # release, one line a tree, and left held - its builder may still be running; it never fails the push (nothing held: silent)
  "$TS/gates/karo-gate.sh" builder-tree pushed >&2 || :
  # PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
  mirror_refresh
  theirs=$(git diff --name-only "$before"..HEAD | sort -u)
  date > "$(git -C "$ROOT" rev-parse --absolute-git-dir)/sync-with-main.stamp"  # post-push the clone is at main's tip = synced by definition
  # GUARD_EDIT_OK: feature 375 amendment 9, D55 - the work has landed: review-gate.sh's landing mark (glyph units due at once) ends
  # GUARD_EDIT_OK: S1336 - the tool that writes the marks clears this push's own, its feature's alone: every tree shares the git common
  # directory they are in, and removing the one file there ended whichever feature's landing had set it. The push has landed, so a
  # failure here never fails it
  # PROCESS: GLYPH_CHECK_HOURLY.landing_due
  "$TS/gates/karo-gate.sh" reviews owed --root "$ROOT" --landing-mark off >&2 || :
  overlap=$(comm -12 <(printf '%s\n' "$ours") <(printf '%s\n' "$theirs"))
  if [ -n "$overlap" ]; then
    echo "sync-with-main: PUSHED, but the pull auto-merged other sessions' edits into files your commits touched:" >&2
    printf '  %s\n' $overlap >&2
    echo "sync-with-main: rerun the relevant gate NOW and fix forward (CLAUDE.md stop-work step 3)" >&2
    # ...AND SAY THAT MAIN'S PICTURES ARE NOW STALE. `done` is push-then-render-sync, so this exit
    # skips render-sync and main keeps whatever renders it had - silently. The GM browses renders in
    # main, and on 2026-08-12 that cost a round trip: two syncs in a row hit this branch, so a map
    # whose connector had been re-routed right across the sheet still showed the old route, and the
    # GM reported the change had not happened. Regenerating from a tip whose gate has not been
    # re-run would be the wrong cure, so the exit stays - but the tip belongs in the message rather
    # than in a doc nobody re-reads (project rule: tips live in error output).
    echo "sync-with-main: NOTE - render-sync did NOT run, so main's karo renders are now STALE." >&2
    echo "sync-with-main: once the gate is green again, run:  $TS/sync-with-main.sh render-sync" >&2
    exit 3
  fi
  echo "sync-with-main: pushed clean (no overlap with incoming changes)"
}

render_sync() {
  # NO MAKEFILE, NO RENDER-SYNC (feature 131): a leftover of the split, when gm-assistant ran this same
  # script without the karo skill (GUARD_EDIT_OK: comment only - the two copies have since diverged).
  if [ ! -f "$MAIN/Makefile" ]; then echo "sync-with-main: no Makefile in $MAIN - render-sync skipped"; return 0; fi
  # REGENERATE main's karo renders IN PLACE from main's own tip (GM 2026-07-22, replacing the
  # old build-in-clone-then-rsync-copy machinery). Renders now become a pure function of main's
  # committed code - nothing is copied, so nothing can be copied stale (the fragility that copy
  # approach had: whether a clone had touched a given render was situational, so a stale copy
  # could linger in main). `make render-sync` (feature 449 T222, the Rust only) draws every live map through the generation
  # cache, which keys each map on its engine's build id and the files it read, so an unconditional post-push regen is cheap - only
  # maps whose inputs changed re-run (a warm run 0.1 s, measured 2026-11-19 by T221) - then writes the pool index and builds the
  # record's site when its stamp differs from its inputs. A map that fails stops neither the index nor the site; the target exits
  # non-zero at the end, and the runner records FAILED.
  # GUARD_EDIT_OK: comment correction only
  #
  # Under the procedure LOCK for the whole regen: main is a push-to-checkout target (updateInstead),
  # so another session's push mid-regen would rewrite the engine under us and mix tips across maps.
  # KARO_ALLOW_MAIN=1 stands the engine's main-tree guard down for this ONE sanctioned
  # regen-in-main (the Makefile's `guard`, render-sync's prerequisite). No tip-guard is needed - regenerating whatever tip main
  # currently holds is correct, and a second runner finds every map cached and skips (the cache makes redundant
  # regens ~free, which is what retires the old TIP-GUARD/last-writer-wins hazard entirely).
  # THROUGH THE MAKE TARGET, not a bare interpreter (feature 127, FR-009). This was the last
  # operation in the repo invoked outside make, and it was exempted in an early draft of the spec on
  # the grounds that render-sync is a LEGITIMATE caller. The fidelity review rejected that: legitimate
  # WORK does not imply a legitimate INVOCATION ROUTE, and compliance cost exactly this line.
  # The tree rendered is the one make runs in (cd "$MAIN"): the --skill-dir/--main-repo ARGS went with render_cache.py (T222).
  # ITS EXIT IS KEPT AND RETURNED (feature 449 T222): the runner calls `render_sync || rc=$?`, and bash ignores `set -e` inside a `||`
  # context, so a failed make here once fell through to the dirty check's 0 and the runner's status read ok over a failed render
  # (red first: test-sync-with-main.sh case Z).
  local rc=0
  (cd "$MAIN" && flock "$LOCK" env KARO_ALLOW_MAIN=1 make --no-print-directory render-sync) || rc=$?
  # The engines write only gitignored renders (a hamlet's .driver.svg and .driver.json, a sheet's picture and page), so main stays
  # clean. If any tracked pool file is left dirty, something wrote a source - surface it loudly (it would
  # also block the next session's updateInstead push), but do not auto-revert: the GM decides.
  local dirty
  dirty=$(git -C "$MAIN" status --porcelain -- "$POOL" | grep -E '^[ MARC]M ' || true)
  if [ -n "$dirty" ]; then
    echo "sync-with-main: WARNING - regen left tracked pool files dirty in main (a generator is nondeterministic):" >&2
    printf '%s\n' "$dirty" >&2
    echo "sync-with-main: investigate before the next push - main must be clean for updateInstead" >&2
  fi
  return "$rc"
}

# THE BACKGROUND RENDER (a push's and a sync-in's; see SYNC_LOCK_WAIT above). Detached from its caller - its own session, no inherited
# stdout - so the caller returns at once and one killed cannot take the render down with it. A pass that FAILED is said and tried again
# by the next of either.
# PROCESS: SYNC_IN_LOCK_BOUNDED.render_detached
render_sync_background() {
  # with no Makefile there is nothing to draw, but under the staged tiers the runner has the mirror to move
  if [ ! -f "$MAIN/Makefile" ] && ! mirror_at_develop; then echo "sync-with-main: no Makefile in $MAIN - render-sync skipped"; return 0; fi
  if grep -q '^HELD' "$RENDER_STATUS" 2>/dev/null; then
    echo "sync-with-main: WARNING - at its last look the mirror $MAIN did not follow develop ($(cat "$RENDER_STATUS")); its files and maps are older"
  elif grep -q '^FAILED' "$RENDER_STATUS" 2>/dev/null; then
    echo "sync-with-main: WARNING - the last background render-sync FAILED ($(cat "$RENDER_STATUS")), so main's renders may be stale; see $RENDER_LOG"
  fi
  setsid "$0" render-sync-runner </dev/null >>"$RENDER_LOG" 2>&1 &
  echo "sync-with-main: render-sync started in the background (log: $RENDER_LOG)"
}

# ONE RUNNER AT A TIME, AND IT CHASES THE TIP: each pass brings the mirror to develop first (mirror_follow, the staged tiers); a second start while one runs exits at once, so the running one re-checks
# the tip after each pass and goes again if a later sync, or a promotion, moved it. The one gap - a tip moved after that last check
# and before the runner lets go - is closed by the next push or sync-in.
# PROCESS: SYNC_IN_LOCK_BOUNDED.render_detached
render_sync_runner() {
  exec 9>"$RENDER_RUNNING"
  flock -n 9 || exit 0
  [ "$(stat -c %s "$RENDER_LOG" 2>/dev/null || echo 0)" -gt 1000000 ] && : > "$RENDER_LOG"
  local tip rc
  while :; do
    # PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
    mirror_follow
    tip=$(git -C "$MAIN" rev-parse --short HEAD)
    echo "== $(date -Is) render-sync at $tip"
    rc=0; render_sync || rc=$?
    if [ "$rc" != 0 ]; then echo "FAILED $(date -Is) exit $rc at $tip" > "$RENDER_STATUS"; exit "$rc"; fi
    if [ -n "$MIRROR_HELD" ]; then echo "HELD $(date -Is) at $tip: $MIRROR_HELD" > "$RENDER_STATUS"; return 0; fi
    ! mirror_at_develop || [ "$(git -C "$MAIN" rev-parse HEAD)" = "$TOOLS_WANT" ] || continue
    [ "$(git -C "$MAIN" rev-parse --short HEAD)" = "$tip" ] && break
  done
  echo "ok $(date -Is) at $tip" > "$RENDER_STATUS"
}

# UNLANDED WORK IS BACKED UP TO GITHUB AT EVERY STOP (feature 321, GM 2026-10-04; GUARD_EDIT_OK: a new step after the
# push, nothing refused is loosened). Until it lands, a clone's work existed only on the host's disk - a feature with
# open tasks cannot land, and on 2026-10-04 feature 319 held 34 commits nowhere else. So every stop (`done` or `push`,
# landed or refused) pushes HEAD to the remote-only branch backup/<clone-name>, and a branch whose tip main already
# holds is deleted: the GM's *"deleted after their contents have been merged into main, just to keep the branches that
# are visible manageable"*. At the stop only, never at sync-in: *"we shouldn't take the time to do a GitHub push like
# literally every time that we save a change"*.
#
# AN EXIT TRAP, NOT `( push_cmd ) || rc=$?`: bash ignores `set -e` inside a `||` context, so push_cmd's failed
# `flock ... git push` would fall through silently. The trap runs on every exit push_cmd takes and hands the code on
# unchanged. NOTHING HERE IS FATAL OR FORCED: a failure is one line, the backup push is fast-forward only, and a delete
# is a compare-and-delete (`--force-with-lease=<ref>:<tip judged contained>` - git's only conditional delete; it
# overwrites nothing) so a backup pushed between the fetch and the delete is kept.
backup_last() { # git's reason in one line: what the remote said and the rejection, without the boilerplate around them
  printf '%s\n' "$1" | grep -v -e '^\s*$' -e '^To ' -e 'failed to push some refs' -e '^hint:' \
    | sed -e 's/^\(error\|fatal\|remote\): *//' -e 's/^ *! *//' | paste -sd ';' | sed 's/;/; /g'
}

# EVERY BACKUP CALL TO THE REMOTE IS BOUNDED (463 T069, repair r111; GUARD_EDIT_OK: a bound on a best-effort step, nothing refused
# is loosened). check-554 (2026-12-01): test-sync-with-main.sh hung 77 minutes in the backup push below into a local bare
# repository, blocked in git-receive-pack while the container's pids cgroup stood at its limit (five suites of that run failed
# with fork's EAGAIN); a GitHub that never answers held a stop the same way, since none of these calls had a bound. SYNC_BACKUP_SECS
# is a GUESS knob (UNRESEARCHED, not measured against a slow GitHub): a backup push takes seconds, and 120 s is far past that while
# still ending a stuck stop; `timeout` signals its whole process group, so a hook the push started is ended with it.
# On no answer the reason is the bound ALONE: git's words up to the cut (a remote's message, or the killed push's own 'send-pack:
# unexpected disconnect', which raced into the line in check-601 and 2 of 6 runs of the suite's case 40 alone) are not why it failed,
# so its output is held until git ends (stdout and stderr together, as every caller reads them) and dropped on the bound's exit.
# PROCESS: UNLANDED_WORK_BACKED_UP.failure_is_one_line
backup_git() { # <git args...>: git under the bound, its output on stdout; exit 124 and the bound's line alone on no answer
  local rc out
  out=$(timeout -k 5 "${SYNC_BACKUP_SECS:-120}" git "$@" 2>&1); rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then echo "no answer in ${SYNC_BACKUP_SECS:-120} s (SYNC_BACKUP_SECS)"; return 124; fi
  [ -z "$out" ] || printf '%s\n' "$out"
  return "$rc"
}

# PROCESS: UNLANDED_WORK_BACKED_UP.deleted_once_on_main
backup_delete() { # <branch> <tip judged contained in origin/main>
  local out
  # The lease here is a compare-and-DELETE, not a force: it only adds the condition "the remote still holds the tip
  # judged contained in main". Never copy it to a push that writes a tip - repo_safety_hooks.rs refuses that, rightly.
  if out=$(backup_git push -q --force-with-lease="refs/heads/$1:$2" origin ":refs/heads/$1" 2>&1); then
    echo "sync-with-main: deleted $1 on GitHub - its work is on main"
  else
    echo "sync-with-main: $1 NOT deleted: $(backup_last "$out")" >&2
  fi
}

# PROCESS: UNLANDED_WORK_BACKED_UP.remote_branch_only
backup_step() {
  local name br tip head out b t
  # PROCESS: UNLANDED_WORK_BACKED_UP.off_in_tool_trees
  # land-tooling's worktree (SYNC_BACKUP=off): its work is the clone's own commits, backed up at the clone's stop
  [ "${SYNC_BACKUP:-}" = off ] && return 0
  push_token
  name=$(basename "$ROOT"); br=backup/$name
  if ! out=$(backup_git fetch -q --prune origin 2>&1); then
    echo "sync-with-main: backup NOT checked - cannot reach origin: $(backup_last "$out")" >&2; return 0
  fi
  git rev-parse -q --verify refs/remotes/origin/main >/dev/null || { echo "sync-with-main: backup NOT checked - origin has no main" >&2; return 0; }
  head=$(git rev-parse HEAD) || return 0
  tip=$(git rev-parse -q --verify "refs/remotes/origin/$br" || true)
  # PROCESS: UNLANDED_WORK_BACKED_UP.deleted_once_on_main
  if git merge-base --is-ancestor HEAD refs/remotes/origin/main; then
    if [ -n "$tip" ] && git merge-base --is-ancestor "$tip" refs/remotes/origin/main; then backup_delete "$br" "$tip"
    elif [ -n "$tip" ]; then echo "sync-with-main: $br on GitHub holds commits main lacks - kept (only a branch main contains is deleted)" >&2
    fi
  elif [ "$tip" = "$head" ]; then :
  elif [ -n "$tip" ] && ! git merge-base --is-ancestor "$tip" HEAD; then
    # PROCESS: UNLANDED_WORK_BACKED_UP.fast_forward_only
    echo "sync-with-main: this clone's HEAD is NOT backed up - $br on GitHub holds commits HEAD lacks (a clone rebuilt under this name?); nothing was forced. The command below merges that backup's commits into this clone's HEAD, so they land on main with this clone's work - it is the GM's decision, never run by a session unasked:" >&2
    echo "  git -C $ROOT fetch origin refs/heads/$br && git -C $ROOT merge --no-edit FETCH_HEAD && git -C $ROOT push origin HEAD:refs/heads/$br" >&2
  elif out=$(backup_git push -q --no-follow-tags origin "HEAD:refs/heads/$br" 2>&1); then
    echo "sync-with-main: backed up HEAD $(git rev-parse --short HEAD) to $br on GitHub (deleted once it lands on main)"
  else
    echo "sync-with-main: backup NOT pushed to $br: $(backup_last "$out")" >&2
  fi
  # PROCESS: UNLANDED_WORK_BACKED_UP.deleted_once_on_main
  # THE SWEEP (FR-009): every other backup/* whose tip main holds - a clone abandoned after its work landed.
  while read -r b t; do
    b=${b#refs/remotes/origin/}
    [ "$b" = "$br" ] && continue
    git merge-base --is-ancestor "$t" refs/remotes/origin/main 2>/dev/null && backup_delete "$b" "$t"
  done < <(git for-each-ref --format='%(refname) %(objectname)' refs/remotes/origin/backup/)
  return 0
}

# PROCESS: UNLANDED_WORK_BACKED_UP.backed_up_at_stop
# PROCESS: UNLANDED_WORK_BACKED_UP.failure_is_one_line
backup_on_exit() { # <the exit code the stop was leaving with>
  trap - EXIT; set +e
  [ "$1" = 0 ] || settings_missing
  [ -z "${GATE_SCRATCH:-}" ] || rm -rf "$GATE_SCRATCH"
  backup_step
  exit "$1"
}

case "${1:-}" in
  sync-in)     shift; sync_in "$@" ;;
  # PROCESS: UNLANDED_WORK_BACKED_UP.backed_up_at_stop
  push)        trap 'backup_on_exit $?' EXIT; push_cmd ;;
  # PROCESS: UNLANDED_WORK_BACKED_UP.saved_without_landing
  # THE WORK SAVED WITHOUT A LANDING (the GM 2026-11-07: "we should stop landing things until we've gotten this time down. We
  # already push to the remote branch to save our work"): HEAD to backup/<clone> on GitHub, fast-forward only, no gate run
  backup)      backup_step ;;
  # THE MIRROR ALONE (461 T232): the correctness tier's direct push of a blocking task to main runs no `done`, so it refreshes the
  # mirror by this, under the same lock and fast-forward-only rule as every push (464 T106's mirror_refresh), and starts the
  # background render `done` starts (494 T45)
  # PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
  mirror)      mirror_refresh; render_sync_background ;;
  # DEVELOP MOVED (S1497): promotion's call each time it moves develop (rust/gate/crates/lane_tier/src/snapshot/checkout.rs). The
  # runner brings the mirror to the new tip and draws its maps; nothing where there is no develop. GitHub is not asked
  # PROCESS: SYNC_IN_LOCK_BOUNDED.checkout_follows_develop
  follow)      ! mirror_at_develop || render_sync_background ;;
  render-sync) render_sync ;;
  render-sync-runner) render_sync_runner ;;
  # PROCESS: UNLANDED_WORK_BACKED_UP.backed_up_at_stop
  # GUARD_EDIT_OK: feature 405 T35 (D7) - the landing returns once its work is on main; main's renders refresh behind it
  # (render_sync_background). A hand `render-sync` stays in the foreground.
  # PROCESS: SYNC_IN_LOCK_BOUNDED.push_refreshes_checkout
  # PROCESS: SYNC_IN_LOCK_BOUNDED.render_detached
  done)        trap 'backup_on_exit $?' EXIT; push_cmd; render_sync_background ;;
  *)           die "usage: sync-with-main.sh sync-in [--hook] | push | backup | mirror | follow | render-sync | done" ;;
esac
