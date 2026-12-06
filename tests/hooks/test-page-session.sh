#!/usr/bin/env bash
# Tests for scripts/pages/page-session.sh (feature 475 T04, from 463 T85; built in the new shape by 476 T58): the tree a page's
# sessions run in, the pages role's worktree read from `l7r-gate.sh layout role-tree pages` (463 T073, plan D8) wherever it is
# started, refused (exit 2) while that tree is not made, the shape never asked - and the arguments it hands the runner.
# Run: tests/hooks/test-page-session.sh   (exit 0 = all green)
#
# NOTHING HERE STARTS A PAGE SESSION: the script runs from a copy in a scratch repository whose scripts/gates/l7r-gate.sh is a stub -
# it answers the layout questions as each case says and, asked `page-session`, only logs its arguments. `claude` on PATH is a stub that
# logs a call and fails (the script only asks that it exists), PATH holds no real claude, and HOME is a scratch one.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PS="$HERE/../../scripts/pages/page-session.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR
export GIT_CONFIG_NOSYSTEM=1 HOME="$T/home"; mkdir -p "$HOME"

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          out: $(cat "$T/out" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

mkdir -p "$T/bin" "$T/nobin"
printf '#!/bin/sh\necho "claude $*" >> "%s/forbidden"\nexit 1\n' "$T" > "$T/bin/claude"; chmod +x "$T/bin/claude"
BASEPATH=/usr/bin:/bin

# a fresh world per case in the new shape: a checkout $N holding the script's copy and the resolver stub, its coordinator's tree $R
# (`$N/.worktrees/coordinator`, a worktree, where the script is started), a brief $B, and $P (`$N/.worktrees/pages`), the pages role's
# tree the stub names, made a worktree where a case needs it. The stub's answers: `layout role-tree pages` prints $T/role and exits
# $T/role.rc; `layout shape` exits 9 (the script no longer asks it); `page-session` logs its arguments, one a line, to $T/runner and
# exits 0. Each layout question is logged to $T/asked with its working directory.
setup() {
  rm -rf "$T/n" "$T/forbidden" "$T/asked" "$T/runner" "$T/role" "$T/role.rc"
  N="$T/n"; R="$N/.worktrees/coordinator" P="$N/.worktrees/pages"; g init -q "$N"
  mkdir -p "$N/scripts/pages" "$N/scripts/gates" "$N/sub"
  cp "$PS" "$N/scripts/pages/page-session.sh"
  cat > "$N/scripts/gates/l7r-gate.sh" <<EOS
#!/bin/sh
case "\$1" in
  layout)
    echo "\$* pwd=\$(pwd -P)" >> "$T/asked"
    case "\$2" in role-tree) f=role ;; *) exit 9 ;; esac
    [ -f "$T/\$f" ] && cat "$T/\$f"
    exit \$(cat "$T/\$f.rc" 2>/dev/null || echo 1) ;;
  page-session) shift; : > "$T/runner"; for a in "\$@"; do printf '%s\n' "\$a" >> "$T/runner"; done; exit 0 ;;
esac
exit 9
EOS
  chmod +x "$N/scripts/gates/l7r-gate.sh"
  echo keep > "$N/sub/f"; echo .worktrees/ > "$N/.gitignore"
  g -C "$N" add -A && g -C "$N" commit -qm base
  g -C "$N" worktree add -q --detach "$R"
  B="$T/brief-write.md"; echo "a brief" > "$B"; B2="$T/brief-check.md"; echo "another" > "$B2"
}
role() { printf '%s\n' "$1" > "$T/role"; echo "${2:-0}" > "$T/role.rc"; }
pages() { g -C "$N" worktree add -q --detach "$P"; }
# run from a subdirectory of the coordinator's tree with the stub claude on PATH; the arguments are the script's own
run() { (cd "$R/sub" && PATH="$T/bin:$BASEPATH" bash "$R/scripts/pages/page-session.sh" "$@") >"$T/out" 2>&1; RC=$?; }
mangled() { printf '%s' "$1" | sed 's#[/.]#-#g'; }
runner_is() { [ "$(cat "$T/runner" 2>/dev/null)" = "$(printf '%s\n' "$@")" ]; }

echo "case 1: the sessions run in the pages role's tree, named like it, from the coordinator's tree"
setup; pages; role "$P"; run "$B $B2"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout role-tree pages, in the tree" \
   'grep -Fx "layout role-tree pages pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "the shape was not asked" '! grep -F "layout shape" "$T/asked" >/dev/null'
ok "the runner is handed the pages tree, its name, its transcript directory and the briefs in order" \
   'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$B" "$B2"'
ok "no claude was run" '[ ! -e "$T/forbidden" ]'

echo "case 2: a name, a model and an effort - each passed through"
setup; pages; role "$P"; run "$B" mysession opus high
ok "exit 0" '[ "$RC" = 0 ]'
ok "the runner is handed the name and --model, --effort before the briefs" \
   'runner_is "$P" mysession "$HOME/.claude/projects/$(mangled "$P")" --model opus --effort high -- "$B"'

echo "case 3: started from the pages tree itself - the sessions run there"
setup; pages; role "$P"; (cd "$P/sub" && PATH="$T/bin:$BASEPATH" bash "$P/scripts/pages/page-session.sh" "$B") >"$T/out" 2>&1; RC=$?
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked in the pages tree" 'grep -Fx "layout role-tree pages pwd=$(cd "$P" && pwd -P)" "$T/asked" >/dev/null'
ok "the runner is handed the pages tree" 'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$B"'

echo "case 4: the pages tree not made - refused, exit 2, no session"
setup; role "$P"; run "$B"
ok "exit 2" '[ "$RC" = 2 ]'
ok "it says the tree is not made, and how to make it" \
   'grep -F "page-session: the page sessions'"'"' tree $P is not made yet (feature 463 step 7); make it as a worktree of the pages role" "$T/out" >/dev/null'
ok "the runner was not called" '[ ! -e "$T/runner" ]'
mkdir -p "$P"; run "$B"
ok "a directory with no .git is refused the same way" '[ "$RC" = 2 ] && [ ! -e "$T/runner" ] && grep -F "is not made yet" "$T/out" >/dev/null'

echo "case 5: the resolver fails - refused, exit 2, no session"
setup; role "" 1; run "$B"
ok "layout role-tree pages failing: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "page-session: l7r-gate layout role-tree pages failed" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
setup; role "" 0; run "$B"
ok "an empty pages tree with exit 0: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "layout role-tree pages failed" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'

echo "case 6: the arguments refused before any session"
setup; pages; role "$P"; run ""
ok "no brief: exit 2, it says BRIEF= is required" '[ "$RC" = 2 ] && grep -F "BRIEF=<file>" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
run "$B $T/no-such-brief.md"
ok "a brief that is not there: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "page-session: no brief or step at $T/no-such-brief.md" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
run "$B" "" "" "" "$T/no-agents.json"
ok "an agents file that is not there: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "page-session: no agents file at $T/no-agents.json" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
(cd "$R/sub" && PATH="$T/nobin:$BASEPATH" bash "$R/scripts/pages/page-session.sh" "$B") >"$T/out" 2>&1; RC=$?
ok "no claude on PATH: exit 2, named" '[ "$RC" = 2 ] && grep -F "page-session: no claude on PATH" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'

echo "case 7: an agents file is passed as --agents with its contents"
setup; pages; role "$P"; echo '{"judge":{}}' > "$T/agents.json"; run "$B" "" "" "" "$T/agents.json"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the runner is handed --agents and the file's JSON" \
   'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" --agents "{\"judge\":{}}" -- "$B"'
ok "no claude was run" '[ ! -e "$T/forbidden" ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
