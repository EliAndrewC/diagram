#!/usr/bin/env bash
# test-builder-pool-hooks.sh - prove builder-pool-hooks still bites (feature 451 T285): a worktree made by hand under the checkout's
# `.worktrees/`, and the removal of a pool tree or its build cache, are refused with the pool's command; the tooling's own commands, a
# scratch worktree and a mention pass; a kill of a live lane runner is refused naming make lane-stop NOW=1 (464 T89). Red when the guard is deleted: every expect_block then exits 0.
# The world is built in the new shape (476 T68): a checkout, the coordinator's tree under its `.worktrees/`, the one registry in its
# common directory naming the coordinator, a builder's tree and the lane's; the hook runs from the coordinator's tree, the main
# checkout the layout resolver's answer (no CLONE_MAIN).
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/builder-pool-hooks.sh"
pass=0 fail=0
W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
export GUARD_LOG_DIR="$W/log" HOME="$W/h"
unset CLONE_MAIN
mkdir -p "$W/h"
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }
N="$W/n"; D="$N/.worktrees"; K="$D/coordinator"
g init -q "$N" && echo .worktrees/ > "$N/.gitignore" && g -C "$N" add -A && g -C "$N" commit -qm base && g -C "$N" worktree add -q --detach "$K"
# the checkout's one registry: the coordinator's tree, one builder's tree (free) and the lane's (461 T13's reserved holder `lane`)
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}, {"tree": "%s", "feature": "", "tasks": [], "since": ""}, {"tree": "%s", "feature": "", "tasks": ["lane"], "since": ""}]}\n' "$K" "$D/b1" "$D/land" > "$N/.git/builder-pool.json"

run() {  # run <command-string> -> sets RC and OUT
  OUT=$(printf '{"cwd":%s,"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$K")" "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | "$HOOK" pretool 2>&1)
  RC=$?
}
expect_block() {  # <command> <words the refusal holds>
  run "$1"
  if [ "$RC" -eq 2 ] && grep -qF -- "$2" <<< "$OUT"; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK naming '$2', got rc=$RC for: $1"; fi
}
expect_allow() {
  run "$1"
  if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi
}

# --- blocked: a builder's tree made by hand (2026-11-26's form), under any name, the landing tree's included
# Asserts BUILDER_TREES_FROM_POOL.made_by_pool and WHO_MAY_WRITE_WHERE.pool_trees.
expect_block "git -C $K worktree add --detach $D/b7 HEAD" 'make builder-tree T=<task>'
expect_block "git worktree add -q --detach $D/land HEAD" 'make builder-tree T=<task>'
expect_block "cd $K && git worktree add ../b7" 'make builder-tree T=<task>'
# --- blocked: a pool tree, or its build cache, removed or moved by hand
# Asserts BUILDER_TREES_FROM_POOL.removed_by_pool and WHO_MAY_WRITE_WHERE.pool_trees.
expect_block "git -C $K worktree remove --force $D/b1" 'make builder-tree-drop TREE=<path> REASON='
expect_block "git -C $K worktree move $D/b1 $D/b2" 'make builder-tree-release T=<task>'
expect_block 'rm -rf ~/.cache/l7r-cargo-target/b1' 'make builder-tree-drop TREE=<path> REASON='
expect_block "git -C $K worktree remove --force $D/b1 && rm -rf $W/h/.cache/l7r-cargo-target/b1" 'make builder-tree-drop'
expect_block "git worktree add $D/x  # BUILDER_TREE_OK" 'with no reason'
# --- blocked: the lane's tree and its warm cache (461 T45), which the builders' reading of the pool leaves out
# Asserts BUILDER_TREES_FROM_POOL.removed_by_pool and WHO_MAY_WRITE_WHERE.pool_trees.
expect_block "git -C $K worktree remove --force $D/land" 'make builder-tree-drop TREE=<path> REASON='
expect_block 'rm -rf ~/.cache/l7r-cargo-target/land' 'make builder-tree-drop TREE=<path> REASON='

# --- allowed: the pool's and the landing's own commands (their git calls are inside the tools), scratch, a tree and a cache no
# registry names (b9), a mention
expect_allow 'make builder-tree T=T285 F=451'
expect_allow 'make land F=451 T=T285 NOTE="verified"'
expect_allow 'make builder-tree-drop TREE=/x REASON="the pool shrinks"'
expect_allow 'git worktree add --detach /tmp/t285-scratch/wt HEAD'
expect_allow "git -C $K worktree remove --force $D/b9"
expect_allow 'rm -rf ~/.cache/l7r-cargo-target/b9'
expect_allow "git log --grep 'git worktree add $D/x'"
expect_allow "git worktree add $D/x  # BUILDER_TREE_OK: a fixture for a suite"
# --- 464 T89: a kill of a live lane runner refused naming make lane-stop NOW=1, on a /proc of the lane's runner (100), the
# correctness tier's (200) and its make land gate (300)
# Asserts LANE_STOPPED_BY_COMMAND.kill_refused and LANE_STOPPED_BY_COMMAND.gate_pattern.
P="$W/proc"; export BUILDER_POOL_PROC="$P"
mkdir -p "$P/100" "$P/200" "$P/300"
printf '/t/karo-gate\0lane\0--work\0/c/.git\0' > "$P/100/cmdline"; echo karo-gate > "$P/100/comm"
printf '/t/karo-gate\0lane\0--work\0--tier\0check\0/c/.git\0' > "$P/200/cmdline"; echo karo-gate > "$P/200/comm"
printf 'make\0land\0' > "$P/300/cmdline"; echo make > "$P/300/comm"
expect_block 'kill 100' 'make lane-stop NOW=1'
expect_block 'kill -9 200' 'make lane-stop NOW=1'
expect_block "pkill -f 'lane --work'" 'make lane-stop NOW=1'
# 523 T92: a kill's options read as its program reads them - the group's `-<pgid>`, a pattern not written last, and a harmless held one
expect_block 'kill -9 -100' 'make lane-stop NOW=1'
expect_block "pkill -f 'lane --work' -u root" 'make lane-stop NOW=1'
expect_block "killall -r 'karo-gate.*'" 'make lane-stop NOW=1'
expect_allow 'pkill -P $$'
expect_allow 'pkill -0 karo-gate'
expect_block 'kill 100  # LANE_KILL_OK' 'with no reason'
expect_allow 'kill 300'
# 501 T77: a pattern reaching the gate under the runner (400, its text holding `feed`) refused, as another session's ended lane-648's
mkdir -p "$P/400"; printf '/bin/sh\0-c\0: they feed the breakdown\0' > "$P/400/cmdline"; echo sh > "$P/400/comm"; echo '400 (sh) S 100 1 1 0' > "$P/400/stat"
expect_block "pkill -f 'paid|fee'" "the lane's running gate (pid 400"
expect_block "killall -s KILL sh" "the lane's running gate (pid 400"
expect_block "pkill -P 100 sh" "the lane's running gate (pid 400"
expect_allow 'pkill -f wages-paid'
expect_allow 'kill -0 100'
expect_allow 'echo kill 100'
expect_allow 'make lane-stop NOW=1'
expect_allow 'kill 100  # LANE_KILL_OK: a fixture for a suite'
# --- 511 T37: a kill whose target can be 1 or -1, which would stop the whole container (2026-12-23), refused with the safe form; a
# string here is judged, never run
# Asserts CONTAINER_KILL_REFUSED.fallback_target.
expect_block "pkill -P \$(pgrep -f 'x y' || echo 1)" 'kill only a pid you found'
expect_allow "p=\$(pgrep -f 'x y') && [ -n \"\$p\" ] && kill \$p"
# --- 511 T71: a kill reaching the sleep that keeps the container running, by name or by pid
# Asserts CONTAINER_KILL_REFUSED.keep_alive.
mkdir -p "$P/1" "$P/7"
printf "tini\\0--\\0sleep\\0infinity\\0" > "$P/1/cmdline"; echo tini > "$P/1/comm"; echo "1 (tini) S 0 1 1 0" > "$P/1/stat"
printf "sleep\\0infinity\\0" > "$P/7/cmdline"; echo sleep > "$P/7/comm"; echo "7 (sleep) S 1 7 7 0" > "$P/7/stat"
expect_block "pkill sleep" "this kill reaches pid 7 (sleep infinity)"
expect_block "kill 7" "this kill reaches pid 7 (sleep infinity)"
expect_allow "pkill -f 'sleep 300'"
unset BUILDER_POOL_PROC

printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-builder-pool-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
