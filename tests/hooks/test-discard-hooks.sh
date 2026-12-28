#!/usr/bin/env bash
# test-discard-hooks.sh - prove discard-hooks.sh blocks a checkout/restore that would discard
# uncommitted work, and lets every harmless spelling through. Runs in a throwaway git repo so it
# can make a file genuinely dirty.
set -u
HOOK="$(cd "$(dirname "$0")" && pwd)/discard-hooks.sh"
pass=0 fail=0
# GUARD_EDIT_OK: feature 168 - this guard records its firings now, so the suite writes its fixtures to
# a throwaway log. A census polluted by its own tests answers nothing, and that has happened once (24
# entries, feature 162 T16).
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT

TMP=$(mktemp -d)
# one trap for both: a second `trap ... EXIT` replaces the first, which left the guard log behind (feature 449 T101)
trap 'rm -rf "$GUARD_LOG_ROOT" "$TMP"' EXIT
git -C "$TMP" init -q
git -C "$TMP" -c user.email=t@t -c user.name=t commit -q --allow-empty -m init
printf 'a\n' > "$TMP/dirty.py"; printf 'b\n' > "$TMP/clean.py"; mkdir -p "$TMP/sub"; printf 'c\n' > "$TMP/sub/deep.py"
git -C "$TMP" add . && git -C "$TMP" -c user.email=t@t -c user.name=t commit -q -m files
printf 'changed\n' >> "$TMP/dirty.py"; printf 'changed\n' >> "$TMP/sub/deep.py"

run() {  # run <command-string> -> sets RC; the hook sees $TMP as its cwd
  printf '{"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | (cd "$TMP" && "$HOOK" pretool >/dev/null 2>&1)
  RC=$?
}
expect_block() { run "$1"; if [ "$RC" -eq 2 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK, got rc=$RC for: $1"; fi; }
expect_allow() { run "$1"; if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi; }

# GUARD_EDIT_OK: feature 165 - A MERGE OWN CONFLICT-RESOLUTION VERB IS NOT A DISCARD (the GM ruling,
# 2026-08-30, on measured evidence: one of this guard five recorded firings was a `git checkout
# --ours` mid-merge). These vectors build a REAL conflict in a second throwaway repo, because the
# whole rule turns on `MERGE_HEAD` existing, and a fixture that fakes that proves nothing.
MRG=$(mktemp -d)
git -C "$MRG" init -q -b main
git -C "$MRG" config user.email t@t; git -C "$MRG" config user.name t
printf 'base\n' > "$MRG/f.txt"; printf 'base\n' > "$MRG/mine.txt"
git -C "$MRG" add -A; git -C "$MRG" commit -qm base
git -C "$MRG" checkout -q -b side; printf 'theirs\n' > "$MRG/f.txt"; git -C "$MRG" commit -qam side
git -C "$MRG" checkout -q main; printf 'ours\n' > "$MRG/f.txt"; git -C "$MRG" commit -qam main
printf 'my own uncommitted edit\n' >> "$MRG/mine.txt"

mrun() {  # the same shape as run(), against the merge fixture
  printf '{"tool_input":{"command":%s}}' "$(jq -nc '$ARGS.positional[0]' --args -- "$1")" \
    | (cd "$MRG" && "$HOOK" pretool >/dev/null 2>&1)
  RC=$?
}
mblock() { mrun "$1"; if [ "$RC" -eq 2 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected BLOCK, got rc=$RC for: $1"; fi; }
mallow() { mrun "$1"; if [ "$RC" -eq 0 ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL: expected ALLOW, got rc=$RC for: $1"; fi; }

# --- a merge's own sides
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.merge_side_passes.
# OUTSIDE a merge the flags mean something else and are refused exactly as before
mblock 'git checkout --ours -- mine.txt'
git -C "$MRG" merge side >/dev/null 2>&1 || true
[ -f "$MRG/.git/MERGE_HEAD" ] || { echo "FAIL: the merge fixture did not conflict"; fail=$((fail+1)); }
# ...and INSIDE one, picking a side is resolution, not a discard
mallow 'git checkout --ours -- f.txt'
mallow 'git checkout --theirs -- f.txt'
mallow 'git restore --ours f.txt'
# ...but only of a file in conflict: `.` reaches mine.txt too, and git writes the staged copy over its edit (519 T70)
mblock 'git checkout --ours .'
mblock 'git restore --theirs mine.txt'
# ...while a plain discard of the session own work is refused, merge or no merge
mblock 'git checkout -- mine.txt'
# ...and a cherry-pick's conflict, which leaves no MERGE_HEAD, is settled the same way (S141)
git -C "$MRG" reset -q --hard; git -C "$MRG" cherry-pick -n side >/dev/null 2>&1 || true
[ ! -f "$MRG/.git/MERGE_HEAD" ] || { echo "FAIL: the cherry-pick fixture is a merge"; fail=$((fail+1)); }
mallow 'git checkout --ours -- f.txt'
mblock 'git checkout HEAD -- f.txt'
rm -rf "$MRG"

# --- blocked: every spelling that discards a MODIFIED file
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.discard_refused.
expect_block 'git checkout -- dirty.py'
expect_block 'git checkout dirty.py'
expect_block 'git checkout HEAD -- dirty.py'
expect_block 'git restore dirty.py'
expect_block 'git restore --worktree dirty.py'
expect_block 'git checkout -- .'
expect_block 'git restore .'
expect_block "git -C $TMP checkout -- sub/deep.py"
expect_block 'echo measuring; git checkout -- dirty.py 2>/dev/null; echo "(checkout would discard my diff - NOT run)"'
expect_block 'git checkout -- clean.py dirty.py'
# 519 T62 and T89: any line, a subshell, after a cd, a forced switch, a bare name, git's own options, a heredoc a shell runs
git -C "$TMP" branch side
printf 'c\n' > "$TMP/Makefile"; git -C "$TMP" add Makefile
git -C "$TMP" -c user.email=t@t -c user.name=t commit -q -m makefile Makefile; printf 'd\n' >> "$TMP/Makefile"
expect_block $'git status\ngit checkout -- dirty.py'
expect_block '(git checkout -- dirty.py)'
expect_block 'cd sub && git checkout -- ../dirty.py'
expect_block 'git checkout -f side'
expect_block 'git checkout Makefile'
expect_block "cd / && cd $TMP && git checkout -- dirty.py"
expect_block 'git -c k=v checkout -- dirty.py'
expect_block 'git --no-pager checkout -- dirty.py'
expect_block 'git --no-pager restore dirty.py'
expect_block $'bash <<\'S\'\ngit checkout -- dirty.py\nS'

# --- allowed: nothing is lost
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.lossless_passes.
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason.
expect_allow 'git checkout -- clean.py'
expect_allow 'git restore clean.py'
expect_allow 'git checkout main'
expect_allow 'git checkout -b feature-x'
expect_allow 'git restore --staged dirty.py'
expect_allow 'git status --short'
expect_allow 'git diff -- dirty.py'
expect_allow 'grep -n "git checkout -- ways.py" docs/process/iteration-loop.md'
expect_allow 'echo git checkout -- dirty.py'
expect_allow 'git commit -m "a note; git checkout -- dirty.py"'
expect_allow $'git commit -F - <<\'M\'\ngit checkout -- dirty.py\nM'
expect_allow $'cat > s.sh <<\'S\'\ncd /elsewhere\ngit checkout HEAD -- dirty.py\nS'
printf 'staged\n' >> "$TMP/clean.py"; git -C "$TMP" add clean.py
expect_allow 'git checkout -- clean.py'
expect_block 'git checkout HEAD -- clean.py'
git -C "$TMP" reset -q clean.py; git -C "$TMP" checkout -q -- clean.py
rm "$TMP/clean.py"
expect_allow 'git checkout -- clean.py'
git -C "$TMP" checkout -q -- clean.py
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.generated_list_passes.
mkdir -p "$TMP/docs/process/ANY_RULE"
for f in refs.json ident.json; do printf '{}\n' > "$TMP/docs/process/ANY_RULE/$f"; done
git -C "$TMP" add docs; git -C "$TMP" -c user.email=t@t -c user.name=t commit -q -m rule docs
for f in refs.json ident.json; do printf '[]\n' > "$TMP/docs/process/ANY_RULE/$f"; done
expect_allow 'git checkout -- docs/process/ANY_RULE/refs.json'
expect_block 'git checkout -- docs/process/ANY_RULE/ident.json'
expect_allow 'git checkout -- dirty.py   # DISCARD_OK reverting the experiment on purpose'

# --- 467 T05: a worktree removal deletes the tree's modified AND untracked files (found 2026-11-21: a forced removal of
# /tmp/t114/wt, holding changed and new files, ran with no DISCARD_OK asked). Real worktrees under the new layout's .worktrees/.
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.tree_removal_refused.
# Asserts UNCOMMITTED_WORK_NOT_DISCARDED.escape_with_reason.
printf '.worktrees/\n' > "$TMP/.git/info/exclude"
for n in held clean; do git -C "$TMP" worktree add -q --detach ".worktrees/$n"; done
printf 'probe\n' > "$TMP/.worktrees/held/probe.rs"
expect_block 'git worktree remove --force .worktrees/held'
expect_block 'git worktree remove .worktrees/held'
expect_block "git -C $TMP worktree remove -f -f $TMP/.worktrees/held"
expect_block 'git --no-pager worktree remove --force .worktrees/held' # 519 T96
expect_allow $'cat > s.sh <<\'S\'\ngit worktree remove --force .worktrees/held\nS'
expect_allow 'git worktree remove --force .worktrees/clean'
expect_allow 'git worktree remove --force .worktrees/held   # DISCARD_OK the probe is copied out already'
expect_allow 'git worktree list'

# --- a helper of the coordinating session's desk deletes nothing but its own scratch, and no reason lets it by (S1925: 28 GB of kept scratch
# was deleted by one on 2026-12-26). The guard runs nothing, so no path here is touched.
# Asserts COORDINATOR_KEPT_AWAKE.desk_deletes_nothing.
export L7R_LANE_AGENT=session-desk
expect_block 'rm -r /diagram/.git/l7r-tmp-kept/top   # DISCARD_OK it frees the disk'
expect_allow 'rm -r /tmp/desk-look'
expect_block 'rm -rf /tmp/desk-*'
unset L7R_LANE_AGENT
expect_allow 'rm -r /diagram/.git/l7r-tmp-kept/top'

# --- allowed: wrong mode, or no command at all
printf '{"tool_input":{"command":"git checkout -- dirty.py"}}' | (cd "$TMP" && "$HOOK" posttool >/dev/null 2>&1)
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: posttool mode should be a no-op"; }
printf '{}' | "$HOOK" pretool >/dev/null 2>&1
[ $? -eq 0 ] && pass=$((pass+1)) || { fail=$((fail+1)); echo "FAIL: empty input should be a no-op"; }

echo "test-discard-hooks: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
