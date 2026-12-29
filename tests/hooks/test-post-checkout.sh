#!/usr/bin/env bash
# Tests for scripts/git-hooks/post-checkout (S1981): what a checkout of the coordinator's tree or a paperwork tree leaves that `staging`
# lacks, kept as a ref and named; run through the relative `core.hooksPath` in real linked worktrees, as the common config sets it.
# Run: tests/hooks/test-post-checkout.sh   (exit 0 = all green)
# Asserts COMMITS_TAKE_TURNS_IN_A_TREE.left_commit_kept.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/../../scripts/git-hooks/post-checkout"
PASS=0; FAIL=0
T=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
export GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL=/dev/null

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          err: $(cat "$T/err" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=T -c user.email=t@example.invalid -c init.defaultBranch=main "$@"; }
R=$T/r; C=$R/.worktrees/coordinator
at() { git -C "$R" update-ref "$1" "$2"; }
tree() { g -C "$R" worktree add -q --detach "$R/.worktrees/$1" refs/heads/staging 2>"$T/err"; }
setup() {
  rm -rf "$R"; g init -q "$R"
  mkdir -p "$R/scripts/git-hooks"; cp "$HOOK" "$R/scripts/git-hooks/post-checkout"; chmod +x "$R/scripts/git-hooks/post-checkout"
  g -C "$R" add -A; g -C "$R" commit -q -m base; at refs/heads/staging HEAD
  g -C "$R" config core.hooksPath scripts/git-hooks
  tree coordinator
}
# made <tree> <file>: a commit of <file> there, its id in SHA
made() { echo "$2" > "$1/$2"; g -C "$1" add -- "$2"; g -C "$1" commit -q -m "wrote $2"; SHA=$(git -C "$1" rev-parse HEAD); }
back() { g -C "${1:-$C}" checkout -q --detach refs/heads/staging 2>"$T/err"; RC=$?; }
refs() { git -C "$R" for-each-ref --format='%(refname)' refs/karo/left; }

echo "case 1: two hand commits left by a quiet checkout are kept and named"
setup; ok "a new tree's first checkout says nothing" '[ ! -s "$T/err" ]'
made "$C" one; A=$SHA; made "$C" two; B=$SHA; back
ok "the checkout went through" '[ "$RC" = 0 ] && [ "$(git -C "$C" rev-parse HEAD)" = "$(git -C "$R" rev-parse refs/heads/staging)" ]'
ok "both stand on refs" '[ "$(refs | sort)" = "$(printf "refs/karo/left/%s\n" "$A" "$B" | sort)" ]'
ok "both are named" 'grep -qF "$A (wrote one)" "$T/err" && grep -qF "$B (wrote two)" "$T/err" && grep -q "left 2 commit(s)" "$T/err"'

echo "case 2: a tool's kept commit above a hand's does not hide the hand's, as on 2026-12-26 at 10:28"
setup; made "$C" one; A=$SHA; made "$C" two; at "refs/karo/unfiled/$SHA" "$SHA"; back
ok "the hand's alone is kept" '[ "$(refs)" = "refs/karo/left/$A" ]'

echo "case 3: nothing kept where nothing is lost"
setup; made "$C" one; at refs/heads/task/x "$SHA"; back
ok "a commit a task's branch holds" '[ "$RC" = 0 ] && [ -z "$(refs)" ] && [ ! -s "$T/err" ]'
setup; made "$C" one; A=$SHA; tree b1; made "$R/.worktrees/b1" two; g -C "$R/.worktrees/b1" cherry-pick "$A" >/dev/null
at refs/heads/staging "$(git -C "$R/.worktrees/b1" rev-parse HEAD)"; back
ok "a change staging holds under another id" '[ "$RC" = 0 ] && [ -z "$(refs)" ]'
setup; tree b1; made "$R/.worktrees/b1" one; g -C "$C" checkout -q --detach "$SHA" 2>"$T/err"
ok "a move onward from staging" '[ -z "$(refs)" ] && [ ! -s "$T/err" ]'
echo changed > "$C/one"; g -C "$C" checkout -q -- one 2>"$T/err"
ok "a checkout of files" '[ -z "$(refs)" ] && [ ! -s "$T/err" ]'

echo "case 4: which trees"
setup; tree b1; made "$R/.worktrees/b1" one; back "$R/.worktrees/b1"
ok "a builder's tree is passed over" '[ -z "$(refs)" ]'
tree paperwork-x; P=$R/.worktrees/paperwork-x; echo '{}' > "$(git -C "$P" rev-parse --absolute-git-dir)/karo-paperwork"
made "$P" two; back "$P"
ok "a marked paperwork tree is kept for" '[ "$(refs)" = "refs/karo/left/$SHA" ]'
setup; made "$C" one; git -C "$R" update-ref -d refs/heads/staging; g -C "$C" checkout -q --detach refs/heads/main 2>"$T/err"; RC=$?
ok "a repository with no staging keeps nothing" '[ "$RC" = 0 ] && [ -z "$(refs)" ]'

echo "post-checkout: $PASS ok, $FAIL failed"
[ "$FAIL" = 0 ]
