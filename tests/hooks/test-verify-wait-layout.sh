#!/usr/bin/env bash
# Tests for scripts/gates/verify_wait.sh in the develop branch layout (feature 463 T074, step 4 unit S6, plan D2; built in that layout
# alone by 476 T59, step 11 unit R-S6): it derives where it reads through `karo-gate.sh layout <name>` (unit S0, T076) -
# `<checkout>/.git` the common directory, every tree `<checkout>/.worktrees/<role>`, the registry naming the coordinator's tree.
# The gate's log link `verify-gate.log` read in the git common directory, never a worktree's `.git`, which is a file.
# Run: tests/hooks/test-verify-wait-layout.sh   (exit 0 = all green)
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO="$(cd "$HERE/../.." && pwd)"
WAIT="$REPO/scripts/gates/verify_wait.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
check() { if [ "$2" = "$3" ]; then ok "$1"; else no "$1" "(want '$2', got '$3')"; fi; }
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export VERIFY_WAIT_STEP_S=0
unset VERIFY_WAIT_S

# THE WORLD: the checkout `$T/d`, the coordinator's tree `$T/d/.worktrees/coord` named in the registry
D="$T/d"; C="$D/.worktrees/coord"
git init -q -b main "$D" && git -C "$D" commit -q --allow-empty -m base
echo .worktrees/ >> "$D/.git/info/exclude"
git -C "$D" worktree add -q -b coord "$C"
printf '{"trees": [{"tree": "%s", "feature": "463", "tasks": ["coordinator"], "since": "2026-12-01"}]}\n' "$C" \
  > "$D/.git/builder-pool.json"

# Asserts WAIT_BOUNDED_BY_PRODUCER.verify_wait_ends.
echo "verify_wait.sh: the link in the common directory, read from the coordinator's worktree"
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

echo
echo "test-verify-wait-layout: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
