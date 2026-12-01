#!/bin/bash
# pull-queue.sh - bring a finished queue's commits back into this clone, and rebuild what is generated (feature 265 FR-010).
#
#   scripts/pages/pull-queue.sh <n>
#
# A local `git pull` from the queue's tree - `.clones/<the clone>-<n>` today, `.worktrees/queue-<n>` in the develop branch
# layout (feature 463 T074) - never a push. The pages this feature regenerates are then
# REBUILT, always, never merged by hand (plan review): a conflict in one of them takes this side and is rebuilt; a
# conflict anywhere else stops here for a person; and whether or not the merge was clean, `make glossary` and `make
# record` run after it and whatever they change is committed (since feature 301 `make record` builds the site, which is
# never committed, and `make citations` is only another name for it).
set -euo pipefail

N=${1:-}
[ -n "$N" ] || { echo "usage: pull-queue.sh <n>" >&2; exit 2; }
ROOT=$(git rev-parse --show-toplevel)
# WHERE THE QUEUE IS, the layout resolver's answer (feature 463 T074, plan D2 and D8; `l7r-gate.sh layout`, T076): today the clone
# `<clone>-<n>` beside the session clone, in the develop branch layout the worktree `<checkout>/.worktrees/queue-<n>`, whose `.git`
# is a file - so the test is that a tree stands there, never that its `.git` is a directory.
LAYOUT="$(dirname "${BASH_SOURCE[0]}")/../gates/l7r-gate.sh"
if [ "$("$LAYOUT" layout shape)" = layout ]; then ROLE="queue-$N"; else ROLE="$N"; fi
Q=$("$LAYOUT" layout role-tree "$ROLE")
[ -e "$Q/.git" ] || { echo "pull-queue: no queue tree at $Q" >&2; exit 2; }
# the check briefs a queue's write session generates are left untracked by the sessions that run them (queue 2 of
# feature 265, the first pull-back); they are the queue's record, so a finished queue's are committed here
# (-uall: without it a new untracked directory is listed as `?? specs/`, never as the brief inside it)
if [ -n "$(git -C "$Q" status --porcelain)" ] && [ -z "$(git -C "$Q" status --porcelain -uall | grep -v '^?? specs/[^/]*/briefs/')" ]; then
  git -C "$Q" add specs && git -C "$Q" commit -q -m "queue $N: the check briefs its sessions ran"
fi
[ -z "$(git -C "$Q" status --porcelain)" ] || { echo "pull-queue: $Q has uncommitted work - its queue is still running" >&2; exit 2; }
[ -z "$(git -C "$ROOT" status --porcelain)" ] || { echo "pull-queue: commit this clone's work first" >&2; exit 2; }

# THE QUEUE'S ANSWERS COME BACK TOO (feature 319, 2026-10-05). A record check's answer lives in the clone's git dir
# (`.git/record-checks/<unit>.json`, rust/gate/crates/owed/src/record/owed.rs `store`), which a pull never carries: three queues' worth
# of answered quote-checks came back owed. Before the pull, each of the queue's records is merged in - a unit this
# clone never answered is copied, one both answered keeps every fingerprint either answered and the newer record.
# (feature 449 T87: the merge is `l7r-gate record merge-answers`, one writer of the answer store, by atomic rename.)
# A queue WORKTREE shares this tree's git common directory, and so its answer store: nothing to merge (463 T074, D8).
if [ "$(cd "$Q" && "$LAYOUT" layout common)" != "$("$LAYOUT" layout common)" ]; then
  "$LAYOUT" record merge-answers "$Q" "$ROOT"
fi
# the files this feature regenerates - rebuilt below, so either side of a conflict in them will do
GENERATED='(^|/)research/[^/]+\.html$|(^|/)research/site/|(^|/)research/SOURCES\.html$|(^|/)assets/glossary\.(json|js)$|(^|/)research/assets/glossary'
# the run and bypass logs are NOT in it: nothing rebuilds them, so taking one side would lose the other's entry
# (plan review round 2) - a conflict in one stops for a person like any hand-written file
if ! git -C "$ROOT" pull -q --no-rebase --no-edit "$Q" HEAD; then
  # the generated side first, always - so a stop below leaves only the hand-written files for a person (queue 1 of
  # feature 265 stopped on tasks.md with the four generated files still carrying their markers)
  git -C "$ROOT" diff --name-only --diff-filter=U | grep -E "$GENERATED" | while read -r f; do git -C "$ROOT" checkout -q --ours -- "$f"; git -C "$ROOT" add -- "$f"; done || true  # no generated conflict: grep finds nothing
  others=$(git -C "$ROOT" diff --name-only --diff-filter=U || true)
  if [ -n "$others" ]; then
    echo "pull-queue: conflicts outside the generated pages - resolve these by hand, commit, then re-run pull-queue.sh $N for the rebuild:" >&2
    printf '  %s\n' $others >&2
    exit 1
  fi
  git -C "$ROOT" commit -q --no-edit
fi
# PULL_QUEUE_REBUILD replaces the two targets in the tests, which have no Makefile
if [ -n "${PULL_QUEUE_REBUILD:-}" ]; then ( cd "$ROOT" && eval "$PULL_QUEUE_REBUILD" ); else
  ( cd "$ROOT" && make glossary >/dev/null && make record >/dev/null ); fi
if [ -n "$(git -C "$ROOT" status --porcelain)" ]; then
  git -C "$ROOT" add -A && git -C "$ROOT" commit -q -m "queue $N pulled back: the generated pages rebuilt"
fi
echo "pull-queue: queue $N is in $(basename "$ROOT") at $(git -C "$ROOT" log --oneline -1)"
