#!/usr/bin/env bash
# test-no-branch-hooks.sh - prove no-branch-hooks.sh still bites, and still lets the legitimate
# cases through. A guard nobody tests is a guard that quietly stops guarding (the same reasoning
# that put a --selftest in check-duplicate-defs.py).
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/no-branch-hooks.sh"
pass=0 fail=0
# GUARD_EDIT_OK: feature 168 - fixtures never reach the real firing log (see feature 162 T16).
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT

run() {  # run <command-string> -> sets RC
  printf '{"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | "$HOOK" pretool >/dev/null 2>&1
  RC=$?
}

expect_block() {
  run "$1"
  if [ "$RC" -eq 2 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK, got rc=$RC for: $1"; fi
}
expect_allow() {
  run "$1"
  if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi
}

# --- blocked: every spelling of "make a branch"
# Asserts NO_LOCAL_BRANCHES.hand_branch_refused.
expect_block 'git checkout -b 017-new-feature'
expect_block 'git checkout -B 017-new-feature'
expect_block 'git switch -c 017-new-feature'
expect_block 'git switch -C 017-new-feature'
expect_block 'git switch --create 017-new-feature'
expect_block 'cd /gm-assistant/.worktrees/x && git checkout -b foo && echo done'
# 524 T09: a form past checkout and switch, a text a shell runs, and a command that only names the other repository
expect_block 'git branch 017-new-feature'
expect_block 'git worktree add -b 017-new-feature /tmp/w'
expect_block 'bash -c "git checkout -b 017-new-feature"'
expect_block 'ls /host-l7r-repo && git checkout -b 017-new-feature'

# --- allowed: everything that is not branch CREATION
# Asserts NO_LOCAL_BRANCHES.creation_alone.
expect_allow 'git checkout main'
expect_allow 'git switch main'
expect_allow 'git branch -d 016-old-feature'
expect_allow 'git branch --list'
expect_allow 'git checkout -- somefile.py'
expect_allow 'git log --oneline -5'

# --- allowed: the remote-only backup branch sync-with-main.sh pushes and deletes (feature 321) - no local branch
# Asserts NO_LOCAL_BRANCHES.creation_alone.
# Asserts UNLANDED_WORK_BACKED_UP.guards_pass_it.
# GUARD_EDIT_OK: feature 321 FR-005 - test cases only, the guard is unchanged
expect_allow 'git -C /diagram/.worktrees/x push origin HEAD:refs/heads/backup/x'
expect_allow 'git -C /diagram/.worktrees/x push origin --delete backup/x'
expect_allow 'git -C /diagram/.worktrees/x push origin :refs/heads/backup/x'

# --- the lane's two branches are the tools' (feature 461 T132): a hand move refused, a mention, a read and a detached checkout not
expect_block 'git branch -D staging'
expect_block 'git -C /diagram/.worktrees/x update-ref refs/heads/develop abc123'
expect_block 'git switch develop'
expect_block 'git push origin HEAD:refs/heads/staging'
expect_allow 'git log --oneline staging'
expect_allow 'git checkout --detach develop'
expect_allow 'git commit -m "never git branch -D staging by hand"'
expect_allow 'make tiers-init'

# --- a hand repair under NO_BRANCH_OK keeps the ref's tip (feature 464 T35): the incident's shape, a commit made on the old tip
# swapped over a hand-in's, refused; a move forward, or one NO_BRANCH_REWIND_OK names, not
LANE="$GUARD_LOG_ROOT/lane"; export GIT_AUTHOR_DATE=2026-01-01T00:00:00Z GIT_COMMITTER_DATE=2026-01-01T00:00:00Z; g() { git -c user.name=t -c user.email=t@t -C "$LANE" "$@"; }
git init -q "$LANE"; t=$(g mktree </dev/null); a=$(g commit-tree "$t" -m a); b=$(g commit-tree "$t" -p "$a" -m b)
c=$(g commit-tree "$t" -p "$a" -m c); d=$(g commit-tree "$t" -p "$b" -m d); g update-ref refs/heads/staging "$b"
expect_block "NO_BRANCH_OK=\"dedupe the staged commit\" git -C $LANE update-ref refs/heads/staging $c $b"
expect_block "NO_BRANCH_OK=\"repair by name\" git -C $LANE update-ref refs/heads/staging \$NEW"
expect_allow "NO_BRANCH_OK=\"forward repair here\" git -C $LANE update-ref refs/heads/staging $d $b"
expect_allow "NO_BRANCH_OK=\"drop a bad commit\" NO_BRANCH_REWIND_OK=\"the GM asked it\" git -C $LANE update-ref refs/heads/staging $c"
# the tier review of lane-21 (f26, f27): a repository the guard cannot read, and a delete of a tip, are refused
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C \"\$CLONE\" update-ref refs/heads/staging $c"
expect_block "NO_BRANCH_OK=\"delete it now\" git -C $LANE update-ref -d refs/heads/staging"
expect_allow "NO_BRANCH_OK=\"delete nothing here\" git -C $LANE update-ref -d refs/heads/develop"
# 464 T52: a git branch that writes staging, and an update-ref --stdin naming it, are judged too
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE branch -f staging $c"
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE branch -D staging"
expect_block "printf 'update refs/heads/staging $c\\n' | git -C $LANE update-ref --stdin"
expect_block "printf 'update refs/heads/staging $c\\n' | git -C $LANE update-ref --stdin  # NO_BRANCH_OK: a hand repair"
expect_allow "NO_BRANCH_OK=\"a hand repair\" git -C $LANE branch -c staging copy"
# 464 T70: a move of a tip carries the <old> git swaps on, a git branch move (which takes none) refused for it
expect_block "NO_BRANCH_OK=\"forward repair here\" git -C $LANE update-ref refs/heads/staging $d"
expect_block "NO_BRANCH_OK=\"forward repair here\" git -C $LANE branch -f staging $d"
# 464 T125: checkout -B, switch -C and a forced local push are judged as git branch -f is; a plain local push git checks itself
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE checkout -B staging $c"
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE switch -C staging $c"
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE push . +$c:staging"
expect_block "NO_BRANCH_OK=\"a hand repair\" git -C $LANE push . :staging"
expect_allow "NO_BRANCH_OK=\"a hand repair\" git -C $LANE push . $d:staging"
# --- 464 T125: a mover named in another command's quoted argument is a mention (464 T123's make task-add TITLE)
# Asserts NO_LOCAL_BRANCHES.mention_passes.
expect_allow 'make task-add F=464 TITLE="the descent check misses git checkout -B and git switch -C"'
expect_allow "echo 'git switch -c x'"
# --- 464 T54: ~ and $HOME read as the home
expect_block "cd ~ && git -C $(realpath --relative-to="$HOME" "$LANE") update-ref refs/heads/staging $c  # NO_BRANCH_OK: a hand repair"

# --- 463 T157: a task/ branch is a handout's, made by make builder-tree alone: a hand-made one refused, the tools and a mention not
# Asserts NO_LOCAL_BRANCHES.task_branch_by_handout.
# Asserts NO_LOCAL_BRANCHES.creation_alone.
# Asserts NO_LOCAL_BRANCHES.mention_passes.
expect_block 'git checkout -b task/463-T157'
expect_block 'git switch -c task/463-T157+T158'
expect_block 'git branch task/463-T157'
expect_block 'git -C /diagram/.worktrees/b2 branch -f refs/heads/task/463-T157 HEAD'
expect_block 'git worktree add -b task/463-T157 /tmp/w HEAD'
# 463 T160: an option that does not change what is made leaves the first name the branch made
expect_block 'git branch --track task/463-T157 origin/main'
expect_block 'git branch -q task/463-T157'
expect_allow 'make builder-tree'
expect_allow 'make builder-done T=T157 F=463 MSG="its commit kept on task/463-T157"'
expect_allow 'make task-add F=463 TITLE="git branch task/463-T157 by hand"'
expect_allow 'git log --oneline task/463-T157'
expect_allow 'git branch -D task/463-T157'
expect_allow 'git branch task/463-T157 HEAD  # NO_BRANCH_OK: a hand repair of a handout'

# --- allowed: the visible escape hatch, and other repos
# Asserts NO_LOCAL_BRANCHES.escape_with_reason.
# Asserts NO_LOCAL_BRANCHES.other_repository_passes.
expect_allow 'git checkout -b bisect-tmp   # NO_BRANCH_OK throwaway bisect'
expect_allow 'git -C /host-l7r-repo checkout -b whatever'

# --- allowed: wrong mode, or no command at all
printf '{"tool_input":{"command":"git checkout -b x"}}' | "$HOOK" posttool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: posttool mode should be a no-op"; }
printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-no-branch-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
