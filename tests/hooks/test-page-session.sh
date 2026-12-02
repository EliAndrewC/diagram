#!/usr/bin/env bash
# Tests for scripts/pages/page-session.sh (feature 475 T04, from 463 T85): the tree a page's sessions run in, read from
# `l7r-gate.sh layout shape` and `layout role-tree pages` (463 T073, plan D8), in both shapes - the clone shape runs them in the tree
# it is started from; the develop branch layout in the pages role's worktree, refused (exit 2) while that tree is not made - and the
# arguments it hands the runner.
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

# a fresh scratch repository $R per case holding the script's copy and the resolver stub, a brief $B, and $P, a directory the stub
# may name as the pages role's tree. The stub's answers: `layout shape` prints $T/shape and exits $T/shape.rc; `layout role-tree
# pages` prints $T/role and exits $T/role.rc; `page-session` logs its arguments, one a line, to $T/runner and exits 0. Each layout
# question is logged to $T/asked with its working directory.
setup() {
  rm -rf "$T/r" "$T/p" "$T/forbidden" "$T/asked" "$T/runner" "$T/shape" "$T/shape.rc" "$T/role" "$T/role.rc"
  R="$T/r" P="$T/p"; g init -q "$R"
  mkdir -p "$R/scripts/pages" "$R/scripts/gates" "$R/sub"
  cp "$PS" "$R/scripts/pages/page-session.sh"
  cat > "$R/scripts/gates/l7r-gate.sh" <<EOF
#!/bin/sh
case "\$1" in
  layout)
    echo "\$* pwd=\$(pwd -P)" >> "$T/asked"
    case "\$2" in shape) f=shape ;; role-tree) f=role ;; *) exit 9 ;; esac
    [ -f "$T/\$f" ] && cat "$T/\$f"
    exit \$(cat "$T/\$f.rc" 2>/dev/null || echo 1) ;;
  page-session) shift; : > "$T/runner"; for a in "\$@"; do printf '%s\n' "\$a" >> "$T/runner"; done; exit 0 ;;
esac
exit 9
EOF
  chmod +x "$R/scripts/gates/l7r-gate.sh"
  echo keep > "$R/sub/f"
  g -C "$R" add -A && g -C "$R" commit -qm base
  B="$T/brief-write.md"; echo "a brief" > "$B"; B2="$T/brief-check.md"; echo "another" > "$B2"
}
shape() { printf '%s\n' "$1" > "$T/shape"; echo "${2:-0}" > "$T/shape.rc"; }
role() { printf '%s\n' "$1" > "$T/role"; echo "${2:-0}" > "$T/role.rc"; }
# run from a subdirectory of the scratch repository with the stub claude on PATH; the arguments are the script's own
run() { (cd "$R/sub" && PATH="$T/bin:$BASEPATH" bash "$R/scripts/pages/page-session.sh" "$@") >"$T/out" 2>&1; RC=$?; }
mangled() { printf '%s' "$1" | sed 's#[/.]#-#g'; }
runner_is() { [ "$(cat "$T/runner" 2>/dev/null)" = "$(printf '%s\n' "$@")" ]; }

echo "case 1: the clone shape - the sessions run in the tree it is started from, named like it"
setup; shape clone; run "$B $B2"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout shape, in the tree" 'grep -Fx "layout shape pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "the pages role was not asked" '! grep -F "role-tree" "$T/asked" >/dev/null'
ok "the runner is handed the tree, its name, its transcript directory and the briefs in order" \
   'runner_is "$R" r "$HOME/.claude/projects/$(mangled "$R")" -- "$B" "$B2"'
ok "no claude was run" '[ ! -e "$T/forbidden" ]'

echo "case 2: the clone shape with a name, a model and an effort - each passed through"
setup; shape clone; run "$B" mysession opus high
ok "exit 0" '[ "$RC" = 0 ]'
ok "the runner is handed the name and --model, --effort before the briefs" \
   'runner_is "$R" mysession "$HOME/.claude/projects/$(mangled "$R")" --model opus --effort high -- "$B"'

echo "case 3: the develop branch layout - the sessions run in the pages role's tree, named like it"
setup; shape layout; mkdir -p "$P"; g init -q "$P"; role "$P"; run "$B"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout role-tree pages, in the tree" \
   'grep -Fx "layout role-tree pages pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "the runner is handed the pages tree, named like it" 'runner_is "$P" p "$HOME/.claude/projects/$(mangled "$P")" -- "$B"'

echo "case 4: the develop branch layout with the pages tree not made - refused, exit 2, no session"
setup; shape layout; role "$P"; run "$B"
ok "exit 2" '[ "$RC" = 2 ]'
ok "it says the tree is not made, and how to make it" \
   'grep -F "page-session: the page sessions'"'"' tree $P is not made yet (feature 463 step 7); make it as a worktree of the pages role" "$T/out" >/dev/null'
ok "the runner was not called" '[ ! -e "$T/runner" ]'
mkdir -p "$P"; run "$B"
ok "a directory with no .git is refused the same way" '[ "$RC" = 2 ] && [ ! -e "$T/runner" ] && grep -F "is not made yet" "$T/out" >/dev/null'

echo "case 5: the resolver fails - refused, exit 2, no session"
setup; shape "" 1; run "$B"
ok "layout shape failing: exit 2, named" '[ "$RC" = 2 ] && grep -F "page-session: l7r-gate layout shape failed" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
setup; shape layout; role "" 1; run "$B"
ok "layout role-tree pages failing: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "page-session: l7r-gate layout role-tree pages failed" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
setup; shape layout; role "" 0; run "$B"
ok "an empty pages tree with exit 0: exit 2, named" \
   '[ "$RC" = 2 ] && grep -F "layout role-tree pages failed" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'

echo "case 6: the arguments refused before any session"
setup; shape clone; run ""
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
setup; shape clone; echo '{"judge":{}}' > "$T/agents.json"; run "$B" "" "" "" "$T/agents.json"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the runner is handed --agents and the file's JSON" \
   'runner_is "$R" r "$HOME/.claude/projects/$(mangled "$R")" --agents "{\"judge\":{}}" -- "$B"'
ok "no claude was run" '[ ! -e "$T/forbidden" ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
