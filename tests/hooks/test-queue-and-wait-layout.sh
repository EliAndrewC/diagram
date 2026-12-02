#!/usr/bin/env bash
# Tests for scripts/pages/pull-queue.sh and scripts/gates/verify_wait.sh in both layouts (feature 463 T074, step 4 unit S6, plan D2
# and D8): each derives where it reads through `l7r-gate.sh layout <name>` (unit S0, T076), so today's clone shape behaves as before
# and the develop branch layout - `/diagram/.git` the common directory, every tree `<checkout>/.worktrees/<role>`, the registry
# naming the coordinator's tree - resolves too.
#   pull-queue.sh: the queue is `<clone>-<n>` beside the clone today, the worktree `<checkout>/.worktrees/queue-<n>` in the new layout
#   (D8), its commits merged from its HEAD; the check answers merged from a queue clone's store, never from a worktree's, which shares
#   this tree's store already.
#   verify_wait.sh: the gate's log link `verify-gate.log` read in the git common directory (`<clone>/.git` today), never a worktree's
#   `.git`, which is a file.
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
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export PULL_QUEUE_REBUILD=true VERIFY_WAIT_STEP_S=0
unset VERIFY_WAIT_S

# TODAY'S SHAPE: the session clone `$T/c/s`, its queue clone `$T/c/s-3` beside it
mkdir -p "$T/c"
git init -q -b main "$T/c/s" && git -C "$T/c/s" commit -q --allow-empty -m base
git clone -q "$T/c/s" "$T/c/s-3"
echo q > "$T/c/s-3/q.txt" && git -C "$T/c/s-3" add q.txt && git -C "$T/c/s-3" commit -q -m "queue work"
mkdir -p "$T/c/s-3/.git/record-checks" && echo '{"fingerprint": "f1", "answered": ["f1"]}' > "$T/c/s-3/.git/record-checks/u1.json"

# THE NEW LAYOUT: the checkout `$T/d`, the coordinator's tree `$T/d/.worktrees/coord` named in the registry, the queue `queue-3`
git init -q -b main "$T/d" && git -C "$T/d" commit -q --allow-empty -m base
echo .worktrees/ >> "$T/d/.git/info/exclude"
git -C "$T/d" worktree add -q -b coord "$T/d/.worktrees/coord"
git -C "$T/d" worktree add -q -b queue-3 "$T/d/.worktrees/queue-3"
printf '{"trees": [{"tree": "%s", "feature": "463", "tasks": ["coordinator"], "since": "2026-12-01"}]}\n' "$T/d/.worktrees/coord" \
  > "$T/d/.git/builder-pool.json"
echo q > "$T/d/.worktrees/queue-3/q.txt" && git -C "$T/d/.worktrees/queue-3" add q.txt && git -C "$T/d/.worktrees/queue-3" commit -q -m "queue work"

echo "1. pull-queue.sh, today's shape: the queue clone beside the clone pulled, its answers merged"
o=$(cd "$T/c/s" && "$PULL" 3 2>&1); rc=$?
check "exit 0" 0 "$rc"
check "the queue's commit is in the clone" yes "$([ -f "$T/c/s/q.txt" ] && echo yes || echo no)"
check "the queue's answer is in the clone's store" yes "$([ -f "$T/c/s/.git/record-checks/u1.json" ] && echo yes || echo no)"
o=$(cd "$T/c/s" && "$PULL" 4 2>&1); rc=$?
check "a queue that is not there: exit 2" 2 "$rc"
check "...naming where it looked, beside the clone" yes "$(grep -qF "$T/c/s-4" <<<"$o" && echo yes || echo no)"

echo "2. pull-queue.sh, the new layout: the worktree .worktrees/queue-<n> merged into the coordinator's tree (D8)"
o=$(cd "$T/d/.worktrees/coord" && "$PULL" 3 2>&1); rc=$?
check "exit 0" 0 "$rc" ; [ "$rc" = 0 ] || echo "$o" | sed 's/^/          /'
check "the queue's commit is in the coordinator's tree" yes "$([ -f "$T/d/.worktrees/coord/q.txt" ] && echo yes || echo no)"
o=$(cd "$T/d/.worktrees/coord" && "$PULL" 4 2>&1); rc=$?
check "a queue that is not there: exit 2" 2 "$rc"
check "...naming where it looked, .worktrees/queue-4" yes "$(grep -qF "$T/d/.worktrees/queue-4" <<<"$o" && echo yes || echo no)"

echo "3. verify_wait.sh, today's shape: the log the clone's .git/verify-gate.log links to"
echo "gate green" > "$T/c/s/.git/verify-gate-1.log" && ln -sfn "$T/c/s/.git/verify-gate-1.log" "$T/c/s/.git/verify-gate.log"
(cd "$T/c/s" && "$WAIT" >/dev/null 2>&1); check "a green log: exit 0" 0 "$?"
echo "GATE FAILED" > "$T/c/s/.git/verify-gate-2.log" && ln -sfn "$T/c/s/.git/verify-gate-2.log" "$T/c/s/.git/verify-gate.log"
(cd "$T/c/s" && "$WAIT" >/dev/null 2>&1); check "a red log: exit 1" 1 "$?"
rm "$T/c/s/.git/verify-gate.log"
o=$(cd "$T/c/s" && "$WAIT" 2>&1); rc=$?
check "no log: exit 3" 3 "$rc"
check "...naming the link it looked for" yes "$(grep -qF "$T/c/s/.git/verify-gate.log" <<<"$o" && echo yes || echo no)"

echo "4. verify_wait.sh, the new layout: the link in the common directory, read from the coordinator's worktree"
echo "gate green" > "$T/d/.git/verify-gate-1.log" && ln -sfn "$T/d/.git/verify-gate-1.log" "$T/d/.git/verify-gate.log"
o=$(cd "$T/d/.worktrees/coord" && "$WAIT" 2>&1); rc=$?
check "a green log: exit 0" 0 "$rc"; [ "$rc" = 0 ] || echo "$o" | sed 's/^/          /'
echo "GATE NOT GREEN" > "$T/d/.git/verify-gate-2.log" && ln -sfn "$T/d/.git/verify-gate-2.log" "$T/d/.git/verify-gate.log"
(cd "$T/d/.worktrees/coord" && "$WAIT" >/dev/null 2>&1); check "a red log: exit 1" 1 "$?"

echo "5. one-gate.sh, the new layout: a second gate refused, its message naming the log link where review-tree.sh writes it (475 T03)"
( cd "$T/d/.worktrees/coord" && exec -a "make done" sleep 30 ) & held=$!
for _ in $(seq 1 50); do c=$(tr '\0' ' ' < "/proc/$held/cmdline" 2>/dev/null); grep -q '^make done' <<<"$c" && break; sleep 0.05; done
o=$(cd "$T/d/.worktrees/coord" && "$REPO/scripts/gates/one-gate.sh" 2>&1); rc=$?
kill "$held" 2>/dev/null; wait "$held" 2>/dev/null
check "a gate running in the tree: exit 1" 1 "$rc"
check "...naming the common directory's link, not the worktree's .git file" yes "$(grep -qF "($T/d/.git/verify-gate.log links to it)" <<<"$o" && echo yes || echo no)"

echo
echo "test-queue-and-wait-layout: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
