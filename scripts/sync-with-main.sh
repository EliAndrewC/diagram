#!/usr/bin/env bash
# PROCESS: LANDING_TAKES_FINISHED_WORK, UNLANDED_WORK_BACKED_UP, SYNC_IN_LOCK_BOUNDED, UNRELATED_HISTORY_REFUSED
# sync-with-main.sh - keep a session clone and main in sync: pull main's tip into the clone
# (sync-in), push the clone's committed work back (push), and refresh main's diagram renders
# (render-sync). Encodes the stop-work procedure from CLAUDE.md as a script. (Renamed from its original name,
# GM 2026-07-21: name the purpose, not the culture. "Procedure", never "ritual", GM 2026-08-28: a
# ritual has religious meaning and the setting has real ones; this is a real-world process.)
#
# WHY (GM 2026-07-21): "if you're having to just remember to run the right commands in the right
# order then that seems error prone" - it was. Incidents that shaped this script, all from sessions
# hand-typing the procedure: a push raced another session because the flock was skipped; a render
# rsync ran from the wrong cwd and copied nothing; a cp with 2>/dev/null swallowed its own failure
# and the GM saw stale maps; a Mode A generator run from the skill dir wrote its cwd-relative
# outputs to the wrong path, which then got committed. The DOCTRINE lives in docs/process/worktrees.md ("The
# stop-work procedure and render-sync") - this script is that doctrine made mechanical; if the two ever
# disagree, the doc wins and this script has a bug.
#
# RENDER MODEL (GM 2026-07-22): renders no longer flow clone -> main by copy. render-sync
# REGENERATES main's diagram renders in place from main's own committed tip (`make render-sync`: the Rust driver, the pool index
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
#   render-sync     locked, cache-short-circuited regen of main's diagram renders, pool index and record site IN PLACE
#                   from main's tip (DIAGRAM_ALLOW_MAIN=1 for that one sanctioned regen-in-main)
#   done            push, then render-sync (the common full stop-work)
set -euo pipefail

die() { echo "sync-with-main: $*" >&2; exit 1; }

# THE ROOT IS DERIVED, NOT HARDCODED (feature 131, 2026-08-25): main is found from the tree, wherever it is mounted, with no per-repo
# edit (GUARD_EDIT_OK: comment only - gm-assistant's split-era copy has since diverged). CLONE_MAIN stays as the test seam.
ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || die "not inside a git checkout"
# THE MAIN CHECKOUT IS THE LAYOUT RESOLVER'S ANSWER (feature 463 T071, plan D2 and step 4's unit S0): `l7r-gate layout main-checkout`,
# asked in the tree, answers `/diagram` for a tree under `/diagram/.worktrees/` (476 T56: the old shape's clone under `.clones/`
# gone, and with it the grandparent this once answered). One gate call on every prompt: about 20-50 ms (2026-12-01).
SYNC_GATE="$(dirname "${BASH_SOURCE[0]}")/gates/l7r-gate.sh"
# THE PROMPT HOOK'S RUN BUILDS NO GATE (477 T184; GUARD_EDIT_OK: the hook's path builds nothing it waits on, nothing refused is
# loosened): a hook's run is told by its flag - the prompt hook's `--background-render` (clone_sync_hooks.rs `sync_script`), and the
# edit-time stale-base sync-in's `--hook` (its `within` call, bounded to 25 s; 477 T189: it passed none, so its runs were logged as
# `hand` and asked the gate in the build-capable form), which marks the run as a hook's and changes nothing about rendering. A
# hook's run is logged `hook` and asks every gate query of the binary there is, stale or not, building none (L7R_GATE_STALE_OK,
# L7R_GATE_NO_BUILD; with no binary the query fails at once) - as the hook's own queries do (477 T180, `ask_gate_built`). WHY: take_develop's `layout coordinator`, the pool index's fallback and
# state-sync's layout queries rebuilt a stale gate behind a build slot every builder held, past the hook's 60 s timeout (2026-12-08
# 12:43:58Z and 12:44:58Z). Set per command, never exported into the script: the detached render runner builds as before. A run by
# hand (neither flag) is logged `hand` and asks as before, a stale gate rebuilt where it is asked.
HOOK_RUN=""; PROMPT_RUN=""; RUN_BY=hand; for a in "$@"; do case "$a" in --background-render|--hook) HOOK_RUN=1; RUN_BY="" ;; esac; [ "$a" != --background-render ] || PROMPT_RUN=1; done
built_only() { if [ -n "$HOOK_RUN" ]; then L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1 "$@"; else "$@"; fi; }
built_only_env() { [ -z "$HOOK_RUN" ] || export L7R_GATE_STALE_OK=1 L7R_GATE_NO_BUILD=1; }   # the same, in a subshell's environment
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
  || die "the layout resolver did not answer for $ROOT (scripts/gates/l7r-gate.sh layout main-checkout, above)"; fi
# THE LOCK AND THE RENDER RUNNER'S FILES LIE BESIDE THE TREES, under `<main>/.worktrees/` (476 T56: moved from the old shape's
# `<main>/.clones/`, this script their last reader; the host's files moved once as it landed, while no render-sync ran)
LOCK=$MAIN/.worktrees/.sync.lock   # keep this NAME: it is the cross-session lock convention in CLAUDE.md - renaming it stops serializing against sessions still on the old name (renamed ONCE, 2026-08-28, from the "ritual" name the GM retired; a clone syncs in every turn, so the window was minutes)
# THE PROMPT HOOK WAITS A BOUNDED TIME AND RENDERS IN THE BACKGROUND (2026-10-02; GUARD_EDIT_OK: the hook's own path
# gains a wait ceiling and a detached render, nothing refused is loosened). The hook runs sync-in on every message under
# a 60 s timeout, and render-sync held the lock 17-28 s per run (four sheets re-ran every time), so three sessions
# queued behind one another past 60 s and Claude Code killed the hook. `--background-render` (the hook's flag) waits at
# most SYNC_LOCK_WAIT seconds for the lock - busy past that, the mirror is skipped this turn and the clone still merges
# from GitHub - and hands render-sync to one detached runner that re-renders until main's tip holds still.
SYNC_LOCK_WAIT=${SYNC_LOCK_WAIT:-30}
# THE EDIT HOOK'S FETCH OF GITHUB IS CUT AT SYNC_FETCH_SECS (494 T45; GUARD_EDIT_OK: a bound on a step, nothing refused is loosened): a GUESS knob
# (UNRESEARCHED) - of 290 hook fetches since 2026-12-18 the median was 0.26 s and only the two that hung passed 10 s
# PROCESS: SYNC_IN_LOCK_BOUNDED
SYNC_FETCH_SECS=${SYNC_FETCH_SECS:-10}
RENDER_RUNNING=$MAIN/.worktrees/.render-sync.running   # the runner's own lock: one background render-sync at a time
RENDER_LOG=$MAIN/.worktrees/.render-sync.log
RENDER_STATUS=$MAIN/.worktrees/.render-sync.status     # "ok <when> at <tip>" or "FAILED <when> exit <rc> at <tip>"
POOL=pool
# The FROZEN tree is checked alongside it: render-sync must never rewrite an exhibit, and the
# dirty-pool warning below is what would say so (feature 161).
LEGACY_POOL=legacy-hand-authored-pool

case "$ROOT" in
  "$MAIN") die "this is MAIN, not a tree - the procedure runs from a tree under $MAIN/.worktrees/ (docs/process/worktrees.md)" ;;
  "$MAIN"/.worktrees/*) ;;   # a tree of the develop branch layout (463 T071)
  *) die "$ROOT is not a tree under $MAIN/.worktrees/ - run the procedure from one (476 T56: the old shape's session clones under $MAIN/.clones/ are gone)" ;;
esac
# (476 T56: the old shape's FORBIDDEN clone names - the repository's own and 'gm-assistant', a session's /rename that once let two
# sessions share one clone - went with the clones: a tree under .worktrees/ is named by the pool and the layout, never by a session)
cd "$ROOT"

# REPO-LOCAL GIT CONFIG IS ESTABLISHED HERE, NOT BY HAND (GM 2026-08-25: "could they be done
# automatically?"). Two settings used to be one-time manual steps that a fresh checkout silently
# lacked - the split repository's first push was refused for both: main needs
# receive.denyCurrentBranch=updateInstead (the push-to-checkout this script relies on), and a fresh
# clone copies no user.name/user.email, so its first commit fails with "Author identity unknown".
# Neither is a write to main's TREE, so the procedure may set them; the identity is derived from the
# author of main's tip commit, which in this project is always the GM. Idempotent, and it says what
# it set so a surprising identity is visible rather than silent.
ensure_git_config() {
  if [ "$(git -C "$MAIN" config --get receive.denyCurrentBranch || true)" != updateInstead ]; then
    git -C "$MAIN" config receive.denyCurrentBranch updateInstead
    echo "sync-with-main: set receive.denyCurrentBranch=updateInstead on $MAIN (one-time, now automatic)"
  fi
  # THE IDENTITY COMES FROM THE GM'S SHARED ~/.claude/gitconfig (GM 2026-08-27, feature 133 T51),
  # included from ~/.gitconfig - written here as a backstop so a container that never re-ran
  # setup-dev-env.sh still picks it up on its next sync-in. Deriving it from main's tip author was
  # a loop: whatever address the last commit carried became the next commit's, forever. The tip
  # author is now only the fallback for a container with no shared identity at all.
  if [ -f "$HOME/.claude/gitconfig" ] && ! grep -qs 'claude/gitconfig' "$HOME/.gitconfig" 2>/dev/null; then
    printf '[include]\n\tpath = ~/.claude/gitconfig\n' >> "$HOME/.gitconfig"
    echo "sync-with-main: ~/.gitconfig now includes ~/.claude/gitconfig (the GM's shared identity)"
  fi
  local tree name email gname gemail
  # read the shared file itself: `git config --global --get` reads ~/.gitconfig alone and does not follow its include
  gname=$(git config --file "$HOME/.claude/gitconfig" --get user.name 2>/dev/null || true); gemail=$(git config --file "$HOME/.claude/gitconfig" --get user.email 2>/dev/null || true)
  for tree in "$MAIN" "$ROOT"; do
    if [ -n "$gemail" ]; then
      if [ "$(git -C "$tree" config --get user.email || true)" != "$gemail" ] || [ "$(git -C "$tree" config --get user.name || true)" != "$gname" ]; then
        git -C "$tree" config user.name "$gname" && git -C "$tree" config user.email "$gemail"
        echo "sync-with-main: set committer identity on $tree to '$gname <$gemail>' (from ~/.claude/gitconfig)"
      fi
    elif [ -z "$(git -C "$tree" config --get user.email || true)" ]; then
      name=$(git -C "$MAIN" log -1 --format=%an) && email=$(git -C "$MAIN" log -1 --format=%ae)
      [ -n "$email" ] || die "cannot derive a committer identity: $MAIN has no commits"
      git -C "$tree" config user.name "$name" && git -C "$tree" config user.email "$email"
      echo "sync-with-main: set committer identity on $tree to '$name <$email>' (from main's tip author - no ~/.claude/gitconfig found)"
    fi
  done
  # THE PLAN REVIEW RECORD'S MERGE DRIVER (451 T256): `.gitattributes` names `merge=plan-review` for specs/*/plan-review.json, but a
  # driver's command is local git config, which no clone carries; set on the session clone, whose worktrees share its config. The stale
  # binary runs (L7R_GATE_STALE_OK): mid-pick a Rust source may hold conflict markers, and a rebuild then would fail the merge.
  local driver='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh plan merge-record %O %A %B'
  if [ "$(git -C "$ROOT" config --get merge.plan-review.driver || true)" != "$driver" ]; then
    git -C "$ROOT" config merge.plan-review.name "plan-review.json, three-way, both sides' verdicts kept (451 T256)"
    git -C "$ROOT" config merge.plan-review.driver "$driver"
    echo "sync-with-main: set the plan-review.json merge driver on $ROOT (451 T256)"
  fi
}
ensure_git_config
# THE PULLS MERGE THE REVIEW LEDGER BY ROW (461 T187): `.gitattributes` gives the review ledger's month files (docs/records/review-ledger/*.md, 484 T04) git's union, which writes a row both
# sides appended in one hunk twice (2026-11-28's 65ebf1d46b, a pull of dfdb115a6d, doubled three block-review rows) - so both pulls of
# main below (sync-in's, take-tip's merge in its place, and the push's locked pull) name union's driver (git asks a driver of that name
# in its config before its built-in): the ledger by row, every other union file git's union, as the carry, the hand-in and take-main
# merge it (NO_UNION, 461 T149). Passed on the pulls alone, never set in the clone's config, so no other merge of the clone changes.
# The stale binary runs (L7R_GATE_STALE_OK, as the plan-review driver above); where it cannot (no binary, or one older than the verb),
# git's own union writes the file, as before.
UNION_BY_ROW='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-union %O %A %B %P || git merge-file --union %A %O %B'
# A FEATURE'S TASKS.MD BY THE CARRY'S RULES ON THE SAME PULLS (461 T240): `.gitattributes` names every `specs/*/tasks.md` the `tasks`
# driver, defined here alone, so a tick's archived boxes and the clone's newly filed ones at the same end merge (2026-11-30's sync-in
# stopped on 464's tasks.md, main's tick 5918d55993 against the clone's filing fc0eedd15d, its other files left staged); a hunk the
# rules do not settle, or no binary, falls to git's own merge, a conflict as before. Any other merge names no such driver: text.
TASKS_BY_BLOCK='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-tasks %O %A %B %P || git merge-file %A %O %B'
# A PULL STOPPED ON A FEATURE'S ARCHIVE ALONE IS FINISHED BY ITS RULE (464 T133): two ticks on two branches number their archive parts
# alike (main's 461 T240 and the coordinator's T92 both 093, 2026-11-30), so archive/index.json and INDEX.md conflict; a driver sees one
# file and cannot rename the part, so after a pull that stops, `land --merge-archive` keeps main's parts, renumbers the clone's after
# them, unions both indexes and commits the merge. A feature's conflicted plan.md it merges by the carry's section rule (477 T145), main
# standing as the clone: a section main archived (its marker) and the stopped side left open is dropped, the stopped side's new sections
# kept; where that rule stops it names the stop, and anything else unmerged it says, the conflict staying, as before.
MERGE_ARCHIVE='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --merge-archive'
# A CLOSED TASK'S STALE STUB DROPPED AFTER EACH PULL (468 T74): the tasks driver keeps a withdrawn box withdrawn (468 T72), but plan.md
# merges as text, so the side that filed the task open brought its unfilled stub back; a driver cannot help (git runs one only where both
# sides changed the file). `land --pull-stubs <HEAD before the pull>` reads the pull's merge commit against its two parents and commits
# the stubs it drops on their own; a fast-forward or no merge does nothing, and it never fails the pull.
PULL_STUBS='L7R_GATE_STALE_OK=1 scripts/gates/l7r-gate.sh land --pull-stubs'

# GITHUB MAIN IS MAIN (feature 130, FR-001, research R7). The trees' `origin` is the main checkout's
# GitHub over HTTPS - the container has no SSH key, and the public repository needs no credential
# to READ; a push presents the PAT through GIT_ASKPASS (scripts/git-askpass-token.sh) from
# development-secrets.ini, never on a command line. One that is not GitHub's URL is said, never re-pointed
# (476 T56: the old shape's clone, whose own origin was re-pointed here, is gone). CLONE_GITHUB stays as the test seam.
# THE MIRROR'S `origin` IS THE GM'S, NOT OURS (GUARD_EDIT_OK: the GM asked for this, 2026-10-03). It used to be re-pointed to HTTPS too, which
# undid the GM's SSH remote on every sync, so a plain `git push`/`git pull` on the laptop asked for a
# username. The mirror is now refreshed from $GITHUB_URL by URL (mirror_refresh), straight into
# refs/remotes/origin/main, which the guards here and in clone-sync-hooks.sh read - its remote's URL
# is never touched.
GITHUB_URL=${CLONE_GITHUB:-https://github.com/EliAndrewC/diagram}
ensure_github_origin() {
  local tree url
  for tree in "$ROOT"; do
    url=$(git -C "$tree" remote get-url origin 2>/dev/null || true)
    if [ "$url" != "$GITHUB_URL" ]; then
      # THE NEW LAYOUT SHARES ONE CONFIG (463 T071): every tree is a worktree of `/diagram`'s repository, so a `remote set-url` here
      # would re-point the mirror's origin - the GM's, never ours (above) - and a worktree's own `remote.origin.url` does not
      # override it (git reads the remote's url as a list, the shared value first; tried 2026-12-01 while building 463 T071). So
      # it is left as it is and said (476 T56: the old shape's own origin, re-pointed here, gone with its clone)
      echo "sync-with-main: NOTE - origin of $tree is '${url:-none}', not $GITHUB_URL; in the new layout it is the main checkout's own (the GM's), so it is left as it is (463 T071)" >&2
    fi
  done
  export GIT_ASKPASS="$ROOT/scripts/git-askpass-token.sh" GIT_TERMINAL_PROMPT=0
  if [ -z "${GITHUB_TOKEN:-}" ] && [ -x "$ROOT/scripts/gates/l7r-gate.sh" ]; then
    GITHUB_TOKEN=$(cd "$ROOT" && built_only scripts/gates/l7r-gate.sh github-token 2>/dev/null </dev/null || true)
    export GITHUB_TOKEN
  fi
}
ensure_github_origin

# THE MIRROR IS REFRESHED FROM GITHUB MAIN, UNDER THE LOCK, FAST-FORWARD ONLY (FR-030). It is
# nobody's workspace, so a refusal here means someone committed in main by hand - the procedure stops
# and says so rather than merging in the mirror. Render-sync follows, cache-short-circuited.
mirror_refresh() { # [wait-seconds] [local]: with the first, returns 75 when the lock stays busy that long (the prompt hook's path);
  local rc=0       # `local`: to the origin/main the trees share as it stands, GitHub not asked (a hook's run, 494 T45)
  # By URL, not by remote name: the mirror's `origin` is the GM's (see ensure_github_origin).
  local refresh='git -C "$M" fetch -q "$U" +refs/heads/main:refs/remotes/origin/main && git -C "$M" merge -q --ff-only refs/remotes/origin/main'
  [ "${2:-}" != local ] || refresh='git -C "$M" merge -q --ff-only refs/remotes/origin/main'
  if [ -n "${1:-}" ]; then flock -E 75 -w "$1" "$LOCK" env M="$MAIN" U="$GITHUB_URL" sh -c "$refresh" || rc=$?
  else flock "$LOCK" env M="$MAIN" U="$GITHUB_URL" sh -c "$refresh" || rc=$?; fi
  [ "$rc" = 75 ] && [ -n "${1:-}" ] && return 75
  # The mirror's own artifacts follow the project to the root after the fast-forward that moved it (feature 329,
  # FR-008): render-sync's renders, the pool index, the built record site. Idempotent and quiet when nothing is left.
  [ "$rc" = 0 ] && "$(dirname "${BASH_SOURCE[0]}")/reviews/layout_carry.sh" "$MAIN"
  [ "$rc" = 0 ] \
    || die "mirror $MAIN cannot fast-forward to GitHub main - someone committed there by hand (main is a MIRROR, nobody's workspace). Inspect 'git -C $MAIN log origin/main..HEAD' and move that work into a clone."
  # GUARD_EDIT_OK: feature 169 - `--ff-only` DOES NOT CATCH THE COMMON CASE, and the documentation
  # said it did. It fails on DIVERGENCE; a mirror that is merely AHEAD of GitHub - one stray commit
  # on top of main's tip, nothing new to pull - satisfies it and prints "Already up to date". So on
  # 2026-08-30, twice, a session committed into the mirror and every later `sync-in` reported
  # `clone synced with GitHub main` while the mirror carried a commit GitHub did not have and every
  # clean clone in the container was refused as stale. `CLAUDE.md` has always described this as
  # stopping the next sync-in; this is the check that makes that true.
  if git -C "$MAIN" rev-parse --verify -q origin/main >/dev/null 2>&1 \
     && ! git -C "$MAIN" merge-base --is-ancestor HEAD origin/main 2>/dev/null; then
    die "mirror $MAIN is AHEAD of GitHub main - it carries $(git -C "$MAIN" log -1 --format='%h %s') which GitHub does not have, so nothing was merged into this clone.
Main is a MIRROR and nobody's workspace: this is a commit made in main's tree, almost always a bare 'cd $MAIN' that leaked into the next command (docs/process/worktrees.md, 'Name the tree in the command'; GUARD_EDIT_OK: message pointer retargeted 2026-09-15, no rule changed). It blocks EVERY clean clone, not just this one.
It belongs to whoever made it - do NOT reset it unless it is yours, because the mirror's working tree may be the only copy. Recovery: format-patch or copy the content into THAT session's clone and commit it there, check 'git -C $MAIN status --porcelain' for untracked files a reset would destroy, then 'git -C $MAIN reset --hard origin/main'."
  fi
}

# WHAT A SYNC-IN ASKS OF GITHUB (494 T45; the GM 2026-12-19: "Why are we doing a git fetch on a user prompt submit? That seems
# inefficient"). Two prompts of 2026-12-18 were held in an unbounded `git fetch` past the hook's 60 s (23:41:46Z, 59.2 s; 00:52:34Z,
# never ended). So:
# - A PROMPT'S RUN ASKS NOTHING, IN ANY TREE, and nor does the edit hook's in the staged coordinator's, which takes develop alone:
#   origin/main, which every tree shares, is moved by the push itself (no fetch had moved it since 2026-12-02). What leaned on the prompt's fetch has it from the push: the
#   mirror and its render (`done`; `mirror`, the tier's direct push), the unrelated-history refusal (`push`, and the landing's first pass,
#   parity.rs). A push from elsewhere is met by the landing's own fetch. The mirror still follows origin/main here, from the ref at hand.
# - THE EDIT HOOK'S RUN (`--hook`) in a tree that takes main asks once, at most SYNC_FETCH_SECS; with no answer it goes on with the origin/main it has, and says so.
# - A RUN BY HAND waits as long as git does, and stops where the fetch fails.
fetch_main() {
  local out rc=0 why
  if [ -z "$HOOK_RUN" ]; then git fetch -q origin || die "cannot fetch GitHub main from $GITHUB_URL"; return 0; fi
  out=$(timeout -k 2 "$SYNC_FETCH_SECS" git fetch -q origin 2>&1) || rc=$?
  [ "$rc" != 0 ] || return 0
  if [ "$rc" = 124 ] || [ "$rc" = 137 ]; then why="no answer in $SYNC_FETCH_SECS s, SYNC_FETCH_SECS"; else why=$(backup_last "$out"); fi
  echo "sync-with-main: NOTE - GitHub main was not fetched ($why); going on with origin/main as it stands, $(git rev-parse --short origin/main 2>/dev/null || echo none)"
}

# SYNC-IN IS THE WHOLE FLOW (feature 130, FR-030, plan design note 8): fetch GitHub main -> mirror
# fast-forward -> render-sync in the mirror -> [clean clone only] merge into the clone. The prompt
# hook runs the mirror half on EVERY turn, dirty clone or not - mid-task work is sacred, the mirror
# is not anyone's work - and the clone half only when the clone is clean.
# A NEW CLONE NO LONGER BORROWS A SIBLING'S ROLL CACHE (feature 449 T218): feature 167's seed_roll_cache copied a sibling's
# whole `.gencache` into a clone with none, to spare it re-rolling the Python hamlets; their roll store (`.gencache/rolls`) has
# not been written since that engine was deleted (2026-11-07), so the copy only spread a dead store, 6.0 GB in one clone.

# A CLONE WHOSE HISTORY SHARES NO COMMIT WITH MAIN'S IS REFUSED (feature 301 FR-019; GUARD_EDIT_OK: a new refusal of a
# state that cannot occur until a history rewrite, nothing loosened). The scrub of 2026-10 rewrote main's history to drop
# the built record pages; a clone still on the old history would MERGE the two unrelated histories on its next pull and
# bring every dropped file back. The refusal names the remake that moves its work across: in the develop branch layout a tree is a
# worktree of $MAIN, so a fresh worktree from origin/main, never a clone (476 T98; the old shape's 'git clone $MAIN $ROOT.new'); its
# words are the landing's first pass's too (`rust/gate/crates/land/src/land/parity.rs`), changed together.
# PROCESS: BUILDER_TREES_FROM_POOL.made_by_pool
# PROCESS: BUILDER_TREES_FROM_POOL.removed_by_pool
# PROCESS: WHO_MAY_WRITE_WHERE.pool_trees
refuse_unrelated_history() {
  git rev-parse -q --verify HEAD >/dev/null && git rev-parse -q --verify origin/main >/dev/null || return 0
  git merge-base HEAD origin/main >/dev/null 2>&1 && return 0
  die "this tree's history shares no commit with main's - main's history was rewritten (feature 301's scrub, docs/records/history-rewrite-301/). A pull would merge the old history back in. Remake it as a fresh worktree from origin/main, never a clone (docs/process/worktrees.md):
  git -C $MAIN worktree add --detach $ROOT.new origin/main  # BUILDER_TREE_OK: unrelated history remade
then cherry-pick into it any unpushed commits (git -C $ROOT log --oneline HEAD --not --remotes) and retire $ROOT - a pool tree by make builder-tree-drop TREE=$ROOT REASON=\"unrelated history\", then make builder-tree-adopt TREE=$ROOT.new"
}

# THE NEW LAYOUT'S COORDINATOR TREE TRACKS DEVELOP (463 T100): the tools build from develop and its builders start there (464 T62), and the
# coordinator files onto staging, which develop is promoted from - so after GitHub main the tree takes develop's tip too, and clone-sync
# judges it stale against develop as well as main (`clone_sync_hooks.rs`, `behind`), never refusing what this sync cannot mend. Only in
# the registry's coordinator tree: another tree takes main alone, and the guard judges it against main alone.
coordinator_tree() { [ "$(cd "$ROOT" && built_only "$SYNC_GATE" layout coordinator </dev/null 2>/dev/null)" = "$ROOT" ]; }

# UNDER THE STAGED TIERS THE COORDINATOR'S TREE TAKES NO GITHUB MAIN (477 T452): it files onto staging and takes develop's tip; the
# correctness tier's promotion brings main in by its integrate. WHY: on 2026-12-13 this sync-in merged GitHub main into the tree
# (7e997e81f6), giving it an archive staging did not hold, so every later `make file-staged` stopped on 477's archive and the runner's
# handouts were refused for the tree's unfiled commits until the session moved the tree back onto staging's tip by hand. True where
# this tree is the registry's coordinator tree, its record (`docs/settings/switches.json`) holds `hand-in-base` `staged` and develop
# exists (`tools_develop`, the tools' own reading); clone-sync judges that tree against develop alone (`clone_sync_hooks.rs`, `staged`).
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

sync_in() { # [--mirror-only] [--background-render] [--hook]
  # BOUNDED AND BACKGROUND, AND NO LOCK AT ALL WHEN THE MIRROR IS AT THE TIP (feature 442): a sync-in run by hand took the mirror
  # lock unbounded and rendered in the foreground, and after a landing it waited ~3 min behind that landing's own render-sync
  # (trial 441) - though the push had already brought the mirror to GitHub's tip. A foreground render by hand is `render-sync`.
  local mirror_only="" a skipped="" staged=""
  for a in "$@"; do case "$a" in --mirror-only) mirror_only=1 ;; --background-render|--hook) : ;; esac; done
  STEPS_LOG=$MAIN/.worktrees/.sync-in.steps.log
  [ "$(stat -c %s "$STEPS_LOG" 2>/dev/null || echo 0)" -le 4194304 ] || mv -f "$STEPS_LOG" "$STEPS_LOG.1" 2>/dev/null || :
  trap 'steps_end $?' EXIT
  STEP=setup; step_line "step=setup start"   # from the script's start: the layout query, the token, the git config
  if staged_coordinator; then staged=1; fi
  if [ -z "$HOOK_RUN" ] || [ -z "$staged$PROMPT_RUN" ]; then step fetch; fetch_main; fi
  refuse_unrelated_history
  step mirror
  if [ "$(git -C "$MAIN" rev-parse -q --verify HEAD 2>/dev/null)" = "$(git rev-parse -q --verify origin/main)" ]; then
    render_sync_background  # the mirror already holds GitHub main: no refresh, no lock to wait on; the render runner (never blocking)
    # is still started, so a render an earlier pass FAILED is retried and its failure reported
  elif mirror_refresh "$SYNC_LOCK_WAIT" ${HOOK_RUN:+local}; then
    render_sync_background
  else
    skipped=1
  fi
  # A SKIPPED REFRESH IS SAID, NEVER REPORTED AS DONE (464 T106: the mirror stood at 3488704400 for ~8 hours while main moved, and the
  # prompt hook's mid-task line said "mirror refreshed"): the NOTE is the last line, and the mirror-only form exits 75 with it, so the
  # hook's notice reads "mirror refresh FAILED: <the NOTE>"; a whole sync-in goes on to merge the clone, the NOTE kept by the hook
  local note="sync-with-main: NOTE - the mirror lock stayed busy for ${SYNC_LOCK_WAIT}s (a push or a render-sync holds it), so the mirror $MAIN was not refreshed this turn (it stands at $(git -C "$MAIN" rev-parse --short HEAD 2>/dev/null), GitHub main at $(git rev-parse --short origin/main 2>/dev/null)); the next message retries"
  if [ -n "$mirror_only" ]; then
    step pool-index
    clone_index_refresh
    [ -z "$skipped" ] || { echo "$note"; return 75; }
    echo "sync-with-main: mirror refreshed (clone left alone - mid-task)"; return 0
  fi
  [ -z "$skipped" ] || echo "$note"
  # merge.directoryRenames: a file a clone added under a directory main renamed follows the rename instead of
  # stopping the merge (feature 329 moved the whole project; research.md R5 measured both outcomes). The global git
  # config sets it too, for the clones whose own copy of this script predates the move.
  # THE CLONE TAKES MAIN OVER ITS UNCOMMITTED SECTIONED FILES (feature 461 T30, plan D11): `git pull` stops on a file the clone holds
  # edited that main changed, and the coordinator's clone holds its plan.md, tasks.md, plan-review.json and review ledger edited while
  # the lane pushes - so where the pull would stop on such a file, take-tip.sh (land-alone's step 7, kept) takes main piece by piece,
  # the uncommitted work kept; a conflict it cannot resolve moves nothing and is named.
  step take-main
  local take owed pre
  pre=$(git rev-parse HEAD)
  take="$(dirname "${BASH_SOURCE[0]}")/take-tip.sh"
  if [ -n "$staged" ]; then
    echo "sync-with-main: the staged tiers: the coordinator's tree takes develop, never GitHub main (promotion's integrate brings main)"
  elif owed=$("$take" --owed origin/main) || die "could not read what GitHub main changes under the clone's uncommitted edits (above)"
    [ -n "$owed" ]; then
    echo "sync-with-main: a pull would stop on the clone's uncommitted $(printf '%s ' $owed)- taking GitHub main with that work kept (take-tip.sh)"
    # through built_only (477 T188): the take's archive merge asks `layout common` and `land --merge-archive`, and its tasks driver
    # `land --merge-tasks`, each a child of take-tip's Python that inherits this environment - so the hook's take builds no gate
    GIT_CONFIG_COUNT=2 GIT_CONFIG_KEY_0=merge.union.driver GIT_CONFIG_VALUE_0="$UNION_BY_ROW" \
      GIT_CONFIG_KEY_1=merge.tasks.driver GIT_CONFIG_VALUE_1="$TASKS_BY_BLOCK" built_only "$take" origin/main \
      || die "the clone did not take GitHub main (above) - commit or set aside the work named, then sync-in again"
  else
    # a hook's run merges the ref at hand, never a pull: its fetch would ask GitHub again, with no bound (494 T45)
    local from=(pull --no-rebase origin main); [ -z "$HOOK_RUN" ] || from=(merge --no-edit origin/main)
    git -c merge.directoryRenames=true -c merge.union.driver="$UNION_BY_ROW" -c merge.tasks.driver="$TASKS_BY_BLOCK" \
      "${from[@]}" || ( cd "$ROOT" && built_only_env && eval "$MERGE_ARCHIVE" )
  fi
  step take-develop
  take_develop
  step pull-stubs
  ( cd "$ROOT" && built_only_env && eval "$PULL_STUBS" "$pre" ) || :
  step layout-carry
  "$(dirname "${BASH_SOURCE[0]}")/reviews/layout_carry.sh" "$ROOT"   # this clone's artifacts follow the move (FR-008)
  step pool-index
  clone_index_refresh
  step page
  clone_page_refresh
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
# that clone's work in progress. Refreshed on BOTH sync-in branches (a dirty, mid-task clone is
# exactly where a WIP index matters) through the skill's `pool-index-if-stale`, the Rust pool walk's index (feature 449 T220,
# GUARD_EDIT_OK: a comment brought up to date, nothing loosened), which rewrites the page only when it differs, so a no-change
# turn writes nothing. Never fatal: a broken index must not stop a sync.
clone_index_refresh() {
  [ -f "$ROOT/Makefile" ] || return 0
  ( cd "$ROOT" && built_only_env && make --no-print-directory pool-index-if-stale ) \
    || echo "sync-with-main: WARNING - pool index refresh failed in the clone (run: make pool-index)" >&2
}

# THE CLONE'S PLACEMENT PAGE FOLLOWS THE CLASS REGISTRY (feature 278, FR-013; GUARD_EDIT_OK: a new operation, nothing
# loosened). The page is gitignored and re-plated at landing, on main, so a clone that merged a new class kept its old
# page and went red on `test_every_clickable_class_is_named_somewhere_on_the_committed_page` until someone re-plated
# by hand. After a merge only (a mid-task clone merged nothing), and only when the page's class stamp differs - the
# common sync costs one hash. Never fatal: a failed re-plate must not stop a sync, and the test still says what is wrong.
clone_page_refresh() {
  [ -f "$ROOT/Makefile" ] || return 0
  ( cd "$ROOT" && make --no-print-directory placement-stages-if-classes ) \
    || echo "sync-with-main: WARNING - placement page re-plate failed in the clone (run: make placement-stages)" >&2
}

push_cmd() {
  # AN UNFINISHED CARRY-OVER PUSHES NOTHING (451 T292; the land crate's unfinished.rs holds T270's landing and the one copy of the
  # check): a cherry-pick, merge, revert or rebase in progress, an unmerged path or a staged change is refused here, each line
  # ending in the command that finishes it - before the dirty-tree line below, which names no command, and which a merge standing
  # with nothing left to stage passes.
  "$ROOT/scripts/gates/l7r-gate.sh" land --unfinished "$ROOT" >&2 || die "unfinished work in the clone (above) - finish it with the command its line gives, then push"
  [ -z "$(git status --porcelain)" ] || die "uncommitted changes - commit first (the procedure never writes your commit for you)"
  git fetch -q origin 2>/dev/null && refuse_unrelated_history
  # GUARD_EDIT_OK: 486 T09 (plan D7) - THE PUSH WRITES NO LEDGER ROW (it wrote the plan reviews' rows here since 385 T72): a
  # builder's plan reviews ride in its hand-in's commit (the land crate's hand_in/rows.rs), the session's are written by
  # `make file-staged` into its filing, so what is pushed is the snapshot alone; every owed pass still refuses at the checks below
  # THE CHEAP QUESTIONS FIRST (feature 405 T34, D6; landing-analysis.md): what holds the landing and the review gate's
  # occasions answer in under a second, and T12's landing met them only after `l7r-gate push-checks` and the claims gate had run.
  # So the fetch, the delta, the holding rule, the review gate and the plan gate come first; nothing else moved.
  # files OUR unpushed commits touch, captured BEFORE the pull so the overlap test is honest.
  # INCOMING files = what the pull moves HEAD across - NOT a diff against post-push origin/main,
  # which contains our own commits and false-flags every push (the script's own first dogfood run
  # caught exactly that bug: a no-op pull reported our just-pushed files as overlap).
  local base before ours theirs overlap
  git fetch -q origin || die "cannot fetch GitHub main from $GITHUB_URL"   # the delta and the route are judged against the LATEST main
  base=$(git rev-parse origin/main)
  before=$(git rev-parse HEAD)
  ours=$(git diff --name-only "$base"...HEAD | sort -u)
  # A FEATURE IN PROGRESS LANDS NOTHING - ON EITHER ROUTE (feature 133, GM 2026-08-25: *"even though
  # we are literally working on a feature and that feature is not yet done, you still pushed back to
  # main anyway. And that is the kind of thing that I am trying to prevent with this tooling."*).
  # The active feature is DERIVED, not declared, so it cannot be evaded by not setting the pointer:
  # any specs/NNN-*/tasks.md with an open box that (a) our delta touches, or (b) .tooling/feature.json
  # names, is a feature in progress. While one exists the push is refused - DIRECT or GATED, no flag -
  # with ONE mechanical exception the GM kept: a delta consisting solely of that feature's own
  # specs/NNN-*/ directory (the spec-number claim for concurrent sessions). Nothing else rides along.
  local active="" pointer="" f
  # GUARD_EDIT_OK: feature 383 FR-006 - the Python calls from here on stay out of `l7r-gate push-checks`, each for one reason: it runs
  # after the fetch (the checks above precede it) and its answer is a VALUE the shell's own branches read - the feature
  # pointer, which features are in progress, the performance flag, the remote merge's route -
  # not a pass or refusal of its own. The escape reads (`l7r-gate escape reason-ok`) run only when an escape is set.
  # (the pointer stands where `l7r_base::tooling_home` says: the new path, else the old one until 496 T20)
  f="$ROOT/.tooling/feature.json"; [ -e "$f" ] || f="$ROOT/.specify/feature.json"
  pointer=$("$ROOT/scripts/gates/l7r-gate.sh" json-field "$f" feature_directory 2>/dev/null </dev/null | sed 's#/*$##' || true); [ "$pointer" = "-" ] && pointer=""
  for f in $(printf '%s\n' "$ours" | grep -oE '^specs/[^/]+' | sort -u) "$pointer"; do
    # feature 330 (FR-002, GUARD_EDIT_OK; plan review round 4): ANY open box still makes a feature in progress - indented,
    # unread or otherwise, as before - unless its spec's status line CLOSES it (Done, Superseded by, Withdrawn: the
    # words `l7r-gate open-features` states once, Rust since feature 449 T118). The exemption fails closed: an error or no answer
    # counts as not closed.
    # GUARD_EDIT_OK: feature 405 T32 (D4; the GM 2026-10-20: "I do not want each landing to owe a lands open line") - only the
    # task being worked holds a landing: `l7r-gate open-features --holding` names each started task (`make task-start`, a mark per task,
    # any worktree's - GUARD_EDIT_OK: feature 451 T254) whose edits this delta carries, while it is open and `L7R_LAND_TICKS` (set by
    # `make land`) does not name it; a task nobody has started holds nothing.
    if [ -n "$f" ] && [ -f "$ROOT/$f/tasks.md" ] && [ -n "$("$ROOT/scripts/gates/l7r-gate.sh" open-features --holding "$ROOT/$f" 2>/dev/null || echo fail-closed)" ]; then
      [ "$("$ROOT/scripts/gates/l7r-gate.sh" open-features --closed-by-status "$ROOT/$f" 2>/dev/null)" = yes ] || active="$active $f"
    fi
  done
  active=$(printf '%s\n' $active | sort -u | tr '\n' ' ' | sed 's/ *$//')
  # (the closing check - a touched feature that reads closed carries its report - runs in `l7r-gate push-checks`, above; feature 383)
  if [ -n "$active" ]; then
    local outside
    outside=$(printf '%s\n' "$ours" | grep -vE "^(${active// /|})/" || true)
    if [ -n "$outside" ] || [ "$(printf '%s\n' $active | wc -l)" -gt 1 ]; then
      printf '\n\033[1mREFUSED: feature %s has a task IN PROGRESS - its work lands with the task.\033[0m\n' "$active" >&2
      for f in $active; do "$ROOT/scripts/gates/l7r-gate.sh" open-features --holding "$ROOT/$f" 2>/dev/null | sed "s|^|  $f holds: |" >&2; done  # GUARD_EDIT_OK: feature 375 D18 - name the boxes that hold it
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
  # A spec ships with a fidelity verdict; a re-rolled Mode B map ships with its review logged. Both
  # were constitutional and unenforced, and both had already been skipped in practice. Checked here
  # because this is the moment work becomes everyone else's problem.
  "$(dirname "$0")/gates/review-gate.sh" || exit 1
  # GUARD_EDIT_OK: feature 243 - AND A PLAN'S DECISIONS ARE REVIEWED BEFORE ITS TASKS ARE TICKED. review-gate
  # holds the spec; a plan is written after that verdict and nothing read it, so a narrowing reached ticked
  # tasks and main unchecked (specs/243-*/research.md R1). `make tick` asks the same question, but a box can
  # be ticked by hand, so the push is where it holds.
  # PROCESS: PLAN_REVIEWED_BEFORE_TICK.push_held
  "$(dirname "$0")/gates/plan-gate.sh" || exit 1
  # GUARD_EDIT_OK: feature 383 FR-006 (the GM 2026-10-12: "Although I agree that the combining all the different checks into
  # one is lower impact, it does still seem worth doing") - THE PUSH'S PYTHON CHECKS RUN IN ONE PROCESS, in the order this
  # block ran them, each as it runs alone and each refusing with the line it refused with here: scripts/gates/`l7r-gate push-checks`
  # holds the table (duplicate defs, file scale, stale dirs, the function cap, the ledger, entry headings, research pointers,
  # partial citations, the download list, the record and glossary builds, spec-lint, the Affects line, conflict markers, the
  # green-gate stamp), every guard with its self-test first - run once per version of its code (FR-007). Why each runs HERE as
  # well as at the gate stands at its row there: a docs-, tests- or record-only delta takes the DIRECT route and runs no gate.
  # Every check the old block ran is in the table; nothing is loosened. The two escapes stay here, logged as before.
  local skip=()
  # shellcheck source=/dev/null
  . "$ROOT/scripts/hooks/lib/guardlog.sh" 2>/dev/null || guard_log() { :; }
  if [ -n "${LEDGER_ROWS_OK:-}" ]; then
    if ! "$ROOT/scripts/gates/l7r-gate.sh" escape reason-ok <<<"$LEDGER_ROWS_OK" >/dev/null; then
      guard_log sync-with-main blocked "$LEDGER_ROWS_OK" LEDGER_ROWS_OK-no-reason
      die "LEDGER_ROWS_OK needs a REASON: two words and eight characters, saying why these passes land without their rows"
    fi
    guard_log sync-with-main escaped "$LEDGER_ROWS_OK" ledger-rows-ok
    echo "sync-with-main: ledger-row guard BYPASSED - $LEDGER_ROWS_OK" >&2
    skip+=(--skip ledger-owed)
  fi
  # GUARD_EDIT_OK: feature 170 - the green-gate guard's escape records its firing and needs a reason (an environment
  # variable's VALUE is its reason, GM 2026-08-30); an escape nobody can audit is indistinguishable from the rule not existing.
  if [ -n "${GATE_STAMP_OK:-}" ]; then
    if ! "$ROOT/scripts/gates/l7r-gate.sh" escape reason-ok <<<"$GATE_STAMP_OK" >/dev/null; then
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
  if [ -n "${CLOSE_OK:-}" ] && "$ROOT/scripts/gates/l7r-gate.sh" escape reason-ok <<<"$CLOSE_OK" >/dev/null 2>&1; then
    guard_log sync-with-main escaped "$CLOSE_OK" close-ok
    skip+=(--skip closing)
  fi
  "$ROOT/scripts/gates/l7r-gate.sh" push-checks "$ROOT" "${skip[@]}" || exit 1
  # THE SEAMS AND THE ROUTE, DECIDED BEFORE THE GATES (feature 430 T04): the cohort gate is the gated route's, and the gates the
  # route owes run side by side below. The seams and the routes are explained where the route is printed, further down.
  local seams=""; [ -f "$ROOT/Makefile" ] || seams=1
  local route
  if [ -n "$seams" ] && [ -n "${CI_ROUTE:-}" ]; then route=$CI_ROUTE
  elif [ -f "$ROOT/Makefile" ]; then
    route=$( { cd "$ROOT" && make --no-print-directory ci-status ROUTE=1; } 2>/dev/null | tail -1 || true)
    # AN UNDECIDED ROUTE IS NOT A DIRECT ROUTE. If the dispatcher could not answer, engine code
    # could be sitting in the delta; falling through to the free push would land it ungated.
    case "$route" in DIRECT|GATED) ;; *) die "could not decide the route ('make ci-status ROUTE=1' said '${route:-nothing}') - not pushing. Run it by hand to see why." ;; esac
  else route=DIRECT; fi   # a tree with no diagram skill (a fixture) has nothing to gate
  # the record gate and the claims gate are shell scripts with their own refusals, not Python checks (features 311, 316), and
  # the landing cohort's gate on the gated route (feature 386: a DIRECT delta changes no map). SIDE BY SIDE, EVERY REFUSAL
  # REPORTED (feature 430 T04, D4; the GM 2026-10-26, item 4): one after another they cost their sum - 5.7 s, 2.3 s and 8.8 s
  # measured 2026-10-26 (each timed alone, `specs/430-faster-landings/request.md`) - and the first refusal hid the rest
  local gates=(entry-gate claims-gate) gdir g failed=()
  [ "$route" = GATED ] && gates+=(cohort-gate)
  gdir=$(mktemp -d); GATE_SCRATCH=$gdir   # removed by backup_on_exit too, on an interrupt or a die (feature 449 T101)
  for g in "${gates[@]}"; do ( "$ROOT/scripts/gates/$g.sh" > "$gdir/$g.log" 2>&1; echo $? > "$gdir/$g.rc" ) & done
  wait
  for g in "${gates[@]}"; do
    cat "$gdir/$g.log"
    [ "$(cat "$gdir/$g.rc" 2>/dev/null)" = 0 ] || failed+=("$g")
  done
  rm -rf "$gdir"
  [ "${#failed[@]}" = 0 ] || { printf 'sync-with-main: refused by %s - each refusal is above; nothing pushed\n' "${failed[*]}" >&2; exit 1; }
  # THE TEST SEAMS ARE HONORED ONLY IN A FIXTURE (feature 132, Principle XIV - the fidelity
  # reviewer's aside): a tree with no diagram skill Makefile is the only tree the tests build, and
  # on a real clone `CI_ROUTE=DIRECT` would have skipped the gated route entirely. So the seams
  # (CI_WORK_BUDGET_REVIEW, CI_ROUTE, CI_MERGE) are read only when that Makefile is absent.
  # (The Python call counts' review, `make perf-review` of feature 427 T03, ran here until feature 449 T223: its rule went with the
  # Python engine it counted (feature 444 T39), and a .PHONY name with no rule answered exit 0, so every push passed a review that
  # read nothing. The work budget's ratchet below is its successor; its recipe printed "suspended" and passed every push until
  # feature 449 T224 had it count the stages through the Rust driver and l7r-mode-a's counting build.)
  # THE WORK BUDGET'S RATCHET (feature 443 FR-006, plan D7; 444 FR-022; 449 T224): an ACCEPTED hamlet stage's counted operations may
  # not grow past its accepted figure or twice its budget, nor a pool-sheet stage's past twice its budget on any sheet; a stage
  # nothing counts is printed, never passed silently; nothing to hold on a push with no engine code. No round-arbiter accept clears
  # it - the GM's words through `make budget-change` do. CI_WORK_BUDGET_REVIEW is its fixture seam.
  if [ -n "$seams" ] && [ -n "${CI_WORK_BUDGET_REVIEW:-}" ]; then bash -c "$CI_WORK_BUDGET_REVIEW"; elif [ -f "$ROOT/Makefile" ]; then ( cd "$ROOT" && make --no-print-directory work-budget-review ROUTE="$route" ); else true; fi \
    || die "make work-budget-review refused (or failed to run) - a held stage's work above grew past its figure, or a counting run failed (its reason above); make the stage do less work, or only the GM's words through make budget-change raise it (feature 443)"
  # TWO ROUTES TO MAIN, CHOSEN BY THE DELTA, NEVER BY THE SESSION (feature 130, FR-002). The delta
  # is inspected against the LATEST GitHub main (fetched above). DIRECT: no diagram engine code in
  # our own commits - a locked pull+push, free. GATED: engine code - it lands only when `make gated-check`'s conditions hold, a green
  # local `make done` of the merged engine content above all (FR-001a; the remote path that also ran here is deleted). There is no
  # override of the gated route. CI_ROUTE / CI_MERGE are the test seams.
  echo "sync-with-main: route $route (diagram engine code in our delta -> GATED, a green local make done; otherwise DIRECT)"
  if [ "$route" = GATED ]; then
    if [ -n "$seams" ] && [ -n "${CI_MERGE:-}" ]; then bash -c "$CI_MERGE"; else ( cd "$ROOT" && make --no-print-directory gated-check ); fi \
      || die "gated route: nothing landed (the conditions refused - see above; the work stays in this clone)"
  fi
  flock "$LOCK" sh -c 'pre=$(git rev-parse HEAD) && { git -c merge.union.driver="$1" -c merge.tasks.driver="$2" pull --no-rebase origin main || eval "$3"; } && { eval "$4 $pre" || :; } && git push origin HEAD:main' sh "$UNION_BY_ROW" "$TASKS_BY_BLOCK" "$MERGE_ARCHIVE" "$PULL_STUBS"
  # A HOLD THIS PUSH LANDED IS NAMED (461 T174, 468 T168): a builder's pool tree whose work origin/main now holds is named with its
  # release, one line a tree, and left held - its builder may still be running; it never fails the push (nothing held: silent)
  "$ROOT/scripts/gates/l7r-gate.sh" builder-tree pushed >&2 || :
  mirror_refresh
  theirs=$(git diff --name-only "$before"..HEAD | sort -u)
  date > "$(git -C "$ROOT" rev-parse --absolute-git-dir)/sync-with-main.stamp"  # post-push the clone is at main's tip = synced by definition
  # GUARD_EDIT_OK: feature 375 amendment 9, D55 - the work has landed: review-gate.sh's landing mark (glyph units due at once) ends
  # in the git COMMON directory, where `reviews::gitdir` writes it (476 T56: a tree's own git directory held none, so the mark outlived
  # the landing in the develop branch layout, where every tree's `.git` is a file)
  rm -f "$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)/glyph-landing"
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
    echo "sync-with-main: NOTE - render-sync did NOT run, so main's diagram renders are now STALE." >&2
    echo "sync-with-main: once the gate is green again, run:  scripts/sync-with-main.sh render-sync" >&2
    exit 3
  fi
  echo "sync-with-main: pushed clean (no overlap with incoming changes)"
}

render_sync() {
  # NO MAKEFILE, NO RENDER-SYNC (feature 131): a leftover of the split, when gm-assistant ran this same
  # script without the diagram skill (GUARD_EDIT_OK: comment only - the two copies have since diverged).
  if [ ! -f "$MAIN/Makefile" ]; then echo "sync-with-main: no Makefile in $MAIN - render-sync skipped"; return 0; fi
  # REGENERATE main's diagram renders IN PLACE from main's own tip (GM 2026-07-22, replacing the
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
  # DIAGRAM_ALLOW_MAIN=1 stands the engine's main-tree guard down for this ONE sanctioned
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
  (cd "$MAIN" && flock "$LOCK" env DIAGRAM_ALLOW_MAIN=1 make --no-print-directory render-sync) || rc=$?
  # The engines write only gitignored renders (a hamlet's .driver.svg and .driver.json, a sheet's picture and page), so main stays
  # clean. If any tracked pool file is left dirty, something wrote a source - surface it loudly (it would
  # also block the next session's updateInstead push), but do not auto-revert: the GM decides.
  local dirty
  dirty=$(git -C "$MAIN" status --porcelain -- "$POOL" "$LEGACY_POOL" | grep -E '^[ MARC]M ' || true)
  if [ -n "$dirty" ]; then
    echo "sync-with-main: WARNING - regen left tracked pool files dirty in main (a generator is nondeterministic):" >&2
    printf '%s\n' "$dirty" >&2
    echo "sync-with-main: investigate before the next push - main must be clean for updateInstead" >&2
  fi
  return "$rc"
}

# THE BACKGROUND RENDER (the prompt hook's path; see SYNC_LOCK_WAIT above). Detached from the hook - its own session,
# no inherited stdout - so the hook's `$(...)` returns at once and a killed hook cannot take the render down with it.
render_sync_background() {
  if [ ! -f "$MAIN/Makefile" ]; then echo "sync-with-main: no Makefile in $MAIN - render-sync skipped"; return 0; fi
  if grep -q '^FAILED' "$RENDER_STATUS" 2>/dev/null; then
    echo "sync-with-main: WARNING - the last background render-sync FAILED ($(cat "$RENDER_STATUS")), so main's renders may be stale; see $RENDER_LOG"
  fi
  setsid "$0" render-sync-runner </dev/null >>"$RENDER_LOG" 2>&1 &
  echo "sync-with-main: render-sync started in the background (log: $RENDER_LOG)"
}

# ONE RUNNER AT A TIME, AND IT CHASES THE TIP: a second start while one runs exits at once, so the running one re-checks
# main's tip after each pass and goes again if a later sync moved it. The one gap - a tip moved after that last check
# and before the runner lets go - is closed by the next message of any session.
render_sync_runner() {
  exec 9>"$RENDER_RUNNING"
  flock -n 9 || exit 0
  [ "$(stat -c %s "$RENDER_LOG" 2>/dev/null || echo 0)" -gt 1000000 ] && : > "$RENDER_LOG"
  local tip rc
  while :; do
    tip=$(git -C "$MAIN" rev-parse --short HEAD)
    echo "== $(date -Is) render-sync at $tip"
    rc=0; render_sync || rc=$?
    if [ "$rc" != 0 ]; then echo "FAILED $(date -Is) exit $rc at $tip" > "$RENDER_STATUS"; exit "$rc"; fi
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
backup_git() { # <git args...>: git under the bound, its output on stdout; exit 124 and the bound's line alone on no answer
  local rc out
  out=$(timeout -k 5 "${SYNC_BACKUP_SECS:-120}" git "$@" 2>&1); rc=$?
  if [ "$rc" -eq 124 ] || [ "$rc" -eq 137 ]; then echo "no answer in ${SYNC_BACKUP_SECS:-120} s (SYNC_BACKUP_SECS)"; return 124; fi
  [ -z "$out" ] || printf '%s\n' "$out"
  return "$rc"
}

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

backup_step() {
  local name br tip head out b t
  # land-tooling's worktree (SYNC_BACKUP=off): its work is the clone's own commits, backed up at the clone's stop
  [ "${SYNC_BACKUP:-}" = off ] && return 0
  name=$(basename "$ROOT"); br=backup/$name
  if ! out=$(backup_git fetch -q --prune origin 2>&1); then
    echo "sync-with-main: backup NOT checked - cannot reach origin: $(backup_last "$out")" >&2; return 0
  fi
  git rev-parse -q --verify refs/remotes/origin/main >/dev/null || { echo "sync-with-main: backup NOT checked - origin has no main" >&2; return 0; }
  head=$(git rev-parse HEAD) || return 0
  tip=$(git rev-parse -q --verify "refs/remotes/origin/$br" || true)
  if git merge-base --is-ancestor HEAD refs/remotes/origin/main; then
    if [ -n "$tip" ] && git merge-base --is-ancestor "$tip" refs/remotes/origin/main; then backup_delete "$br" "$tip"
    elif [ -n "$tip" ]; then echo "sync-with-main: $br on GitHub holds commits main lacks - kept (only a branch main contains is deleted)" >&2
    fi
  elif [ "$tip" = "$head" ]; then :
  elif [ -n "$tip" ] && ! git merge-base --is-ancestor "$tip" HEAD; then
    echo "sync-with-main: this clone's HEAD is NOT backed up - $br on GitHub holds commits HEAD lacks (a clone rebuilt under this name?); nothing was forced. The command below merges that backup's commits into this clone's HEAD, so they land on main with this clone's work - it is the GM's decision, never run by a session unasked:" >&2
    echo "  git -C $ROOT fetch origin refs/heads/$br && git -C $ROOT merge --no-edit FETCH_HEAD && git -C $ROOT push origin HEAD:refs/heads/$br" >&2
  elif out=$(backup_git push -q --no-follow-tags origin "HEAD:refs/heads/$br" 2>&1); then
    echo "sync-with-main: backed up HEAD $(git rev-parse --short HEAD) to $br on GitHub (deleted once it lands on main)"
  else
    echo "sync-with-main: backup NOT pushed to $br: $(backup_last "$out")" >&2
  fi
  # THE SWEEP (FR-009): every other backup/* whose tip main holds - a clone abandoned after its work landed.
  while read -r b t; do
    b=${b#refs/remotes/origin/}
    [ "$b" = "$br" ] && continue
    git merge-base --is-ancestor "$t" refs/remotes/origin/main 2>/dev/null && backup_delete "$b" "$t"
  done < <(git for-each-ref --format='%(refname) %(objectname)' refs/remotes/origin/backup/)
  return 0
}

backup_on_exit() { # <the exit code the stop was leaving with>
  trap - EXIT; set +e
  [ -z "${GATE_SCRATCH:-}" ] || rm -rf "$GATE_SCRATCH"
  backup_step
  exit "$1"
}

case "${1:-}" in
  sync-in)     shift; sync_in "$@" ;;
  push)        trap 'backup_on_exit $?' EXIT; push_cmd ;;
  # THE WORK SAVED WITHOUT A LANDING (the GM 2026-11-07: "we should stop landing things until we've gotten this time down. We
  # already push to the remote branch to save our work"): HEAD to backup/<clone> on GitHub, fast-forward only, no gate run
  backup)      ensure_github_origin; backup_step ;;
  # THE MIRROR ALONE (461 T232): the correctness tier's direct push of a blocking task to main runs no `done`, so it refreshes the
  # mirror by this, under the same lock and fast-forward-only rule as every push (464 T106's mirror_refresh), and starts the
  # background render `done` starts (494 T45: only the next prompt drew what such a push landed)
  mirror)      mirror_refresh; render_sync_background ;;
  render-sync) render_sync ;;
  render-sync-runner) render_sync_runner ;;
  # GUARD_EDIT_OK: feature 405 T35 (D7) - the landing returns once its work is on main; main's renders refresh behind it
  # (render_sync_background: the prompt hook's lock and log). A hand `render-sync` stays in the foreground.
  done)        trap 'backup_on_exit $?' EXIT; push_cmd; render_sync_background ;;
  *)           die "usage: sync-with-main.sh sync-in [--mirror-only] [--background-render] [--hook] | push | backup | mirror | render-sync | done" ;;
esac
