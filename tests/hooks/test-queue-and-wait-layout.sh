#!/usr/bin/env bash
# Tests for scripts/pages/pull-queue.sh and scripts/gates/verify_wait.sh in the develop branch layout (feature 463 T074, step 4 unit
# S6, plan D2 and D8; built in that layout alone by 476 T59, step 11 unit R-S6): each derives where it reads through
# `l7r-gate.sh layout <name>` (unit S0, T076) - `<checkout>/.git` the common directory, every tree `<checkout>/.worktrees/<role>`,
# the registry naming the coordinator's tree.
#   pull-queue.sh: the queue is the worktree `<checkout>/.worktrees/queue-<n>` (D8), its commits merged from its HEAD, its untracked
#   check briefs committed first, a queue with other uncommitted work refused; its answers are already in the shared store.
#   verify_wait.sh: the gate's log link `verify-gate.log` read in the git common directory, never a worktree's `.git`, which is a file.
# Run: tests/hooks/test-queue-and-wait-layout.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
PULL="$REPO/scripts/pages/pull-queue.sh"
WAIT="$REPO/scripts/gates/verify_wait.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
check() { if [ "$2" = "$3" ]; then ok "$1"; else no "$1" "(want '$2', got '$3')"; fi; }
has() { [ -e "$1" ] && echo yes || echo no; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export PULL_QUEUE_REBUILD=true VERIFY_WAIT_STEP_S=0
unset VERIFY_WAIT_S

# THE WORLD: the checkout `$T/d`, the coordinator's tree `$T/d/.worktrees/coord` named in the registry, the queues `queue-3` and
# `queue-5` beside it
D="$T/d"; C="$D/.worktrees/coord"
git init -q -b main "$D" && git -C "$D" commit -q --allow-empty -m base
echo .worktrees/ >> "$D/.git/info/exclude"
git -C "$D" worktree add -q -b coord "$C"
for n in 3 5; do git -C "$D" worktree add -q -b "queue-$n" "$D/.worktrees/queue-$n"; done
printf '{"trees": [{"tree": "%s", "feature": "463", "tasks": ["coordinator"], "since": "2026-12-01"}]}\n' "$C" \
  > "$D/.git/builder-pool.json"
Q="$D/.worktrees/queue-3"
echo q > "$Q/q.txt" && git -C "$Q" add q.txt && git -C "$Q" commit -q -m "queue work"
mkdir -p "$Q/specs/f/briefs" && echo brief > "$Q/specs/f/briefs/b1.md"
mkdir -p "$Q/specs/open/features/g/briefs" && echo brief > "$Q/specs/open/features/g/briefs/b2.md"
echo w > "$D/.worktrees/queue-5/w.txt"

echo "1. pull-queue.sh: the worktree .worktrees/queue-<n> merged into the coordinator's tree (D8)"
o=$(cd "$C" && "$PULL" 3 2>&1); rc=$?
check "exit 0" 0 "$rc"; [ "$rc" = 0 ] || echo "$o" | sed 's/^/          /'
check "the queue's commit is in the coordinator's tree" yes "$(has "$C/q.txt")"
check "the queue's untracked check brief committed and pulled" yes "$(has "$C/specs/f/briefs/b1.md")"
check "...and one of a feature in specs/open/features/ (498 T05)" yes "$(has "$C/specs/open/features/g/briefs/b2.md")"
o=$(cd "$C" && "$PULL" 4 2>&1); rc=$?
check "a queue that is not there: exit 2" 2 "$rc"
check "...naming where it looked, .worktrees/queue-4" yes "$(grep -qF "$D/.worktrees/queue-4" <<<"$o" && echo yes || echo no)"
o=$(cd "$C" && "$PULL" 5 2>&1); rc=$?
check "a queue with uncommitted work: exit 2" 2 "$rc"
check "...naming it still running" yes "$(grep -qF "$D/.worktrees/queue-5 has uncommitted work" <<<"$o" && echo yes || echo no)"

# Asserts WAIT_BOUNDED_BY_PRODUCER.verify_wait_ends.
echo "2. verify_wait.sh: the link in the common directory, read from the coordinator's worktree"
echo "gate green" > "$D/.git/verify-gate-1.log" && ln -sfn "$D/.git/verify-gate-1.log" "$D/.git/verify-gate.log"
o=$(cd "$C" && "$WAIT" 2>&1); rc=$?
check "a green log: exit 0" 0 "$rc"; [ "$rc" = 0 ] || echo "$o" | sed 's/^/          /'
echo "GATE NOT GREEN" > "$D/.git/verify-gate-2.log" && ln -sfn "$D/.git/verify-gate-2.log" "$D/.git/verify-gate.log"
(cd "$C" && "$WAIT" >/dev/null 2>&1); check "a red log: exit 1" 1 "$?"
echo "no verdict here" > "$D/.git/verify-gate-3.log" && ln -sfn "$D/.git/verify-gate-3.log" "$D/.git/verify-gate.log"
(cd "$C" && "$WAIT" >/dev/null 2>&1); check "a log with no verdict: exit 5" 5 "$?"
rm "$D/.git/verify-gate.log"
o=$(cd "$C" && "$WAIT" 2>&1); rc=$?
check "no log: exit 3" 3 "$rc"
check "...naming the link it looked for, in the common directory" yes "$(grep -qF "$D/.git/verify-gate.log" <<<"$o" && echo yes || echo no)"

echo "3. one-gate.sh: a second gate refused, its message naming the log link where review-tree.sh writes it (475 T03)"
( cd "$C" && exec -a "make done" sleep 30 ) & held=$!
for _ in $(seq 1 50); do c=$(tr '\0' ' ' < "/proc/$held/cmdline" 2>/dev/null); grep -q '^make done' <<<"$c" && break; sleep 0.05; done
o=$(cd "$C" && "$REPO/scripts/gates/one-gate.sh" 2>&1); rc=$?
kill "$held" 2>/dev/null; wait "$held" 2>/dev/null
check "a gate running in the tree: exit 1" 1 "$rc"
check "...naming the common directory's link, not the worktree's .git file" yes "$(grep -qF "($D/.git/verify-gate.log links to it)" <<<"$o" && echo yes || echo no)"

echo
echo "test-queue-and-wait-layout: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
