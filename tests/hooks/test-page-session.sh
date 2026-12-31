#!/usr/bin/env bash
# Tests for scripts/pages/page-session.sh (feature 475 T04, from 463 T85; built in the new shape by 476 T58): the tree a page's
# sessions run in, the one `karo-gate.sh page-session --take <briefs>` names (501 T97) wherever it is started, refused (exit 2) where none
# is taken, under a lock that stands until the runner has returned - and the arguments it hands the runner.
# Run: tests/hooks/test-page-session.sh   (exit 0 = all green)
#
# NOTHING HERE STARTS A PAGE SESSION: the script runs from a copy in a scratch repository whose scripts/gates/karo-gate.sh is a stub -
# it answers `page-session --take` as each case says and, asked any other `page-session`, only logs its arguments. `claude` on PATH is a stub that
# logs a call and fails (the script only asks that it exists), PATH holds no real claude, and HOME is a scratch one.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PS="$HERE/../../scripts/pages/page-session.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR
# the make target under case 16 is karo's own recipe, its tools named by the account's home, for HOME is a scratch one here
TIERS="${KARO_SCRIPTS:-$(getent passwd "$(id -u)" | cut -d: -f6)/.cache/l7r-tools/running/scripts}/make/tiers.mk"
export GIT_CONFIG_NOSYSTEM=1 HOME="$T/home"; mkdir -p "$HOME"

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          out: $(cat "$T/out" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

mkdir -p "$T/bin" "$T/nobin"
printf '#!/bin/sh\necho "claude $*" >> "%s/forbidden"\nexit 1\n' "$T" > "$T/bin/claude"; chmod +x "$T/bin/claude"
BASEPATH=/usr/bin:/bin

# a fresh world per case in the new shape: a checkout $N holding the script's copy and the resolver stub, its coordinator's tree $R
# (`$N/.worktrees/coordinator`, a worktree, where the script is started), a brief $B, and $P (`$N/.worktrees/pages`), the pages role's
# tree the stub names, made a worktree where a case needs it. The stub's answers: `page-session --take` prints $T/role and exits
# $T/role.rc, the question logged to $T/asked with its working directory; any other `page-session` logs its arguments, one a line, to
# $T/runner and exits 0. Each logs to $T/lock whether the script's lock was held as it ran, and whether the stub was handed it.
setup() {
  export KARO_SCRIPTS="$T/n/scripts"  # the stub tools, where the script takes its own from (S3176)
  rm -rf "$T/n" "$T/lock" "$T/forbidden" "$T/asked" "$T/runner" "$T/role" "$T/role.rc"
  N="$T/n"; R="$N/.worktrees/coordinator" P="$N/.worktrees/pages"; g init -q "$N"
  mkdir -p "$N/scripts/pages" "$N/scripts/gates" "$N/sub"
  cp "$PS" "$N/scripts/pages/page-session.sh"
  cat > "$N/scripts/gates/karo-gate.sh" <<EOS
#!/bin/sh
[ "\$1" = page-session ] || exit 9
held=free; flock -n "$N/.git/l7r-pages.lock" true || held=held
[ ! -e /proc/self/fd/9 ] || held="\$held handed-on"
echo "\$held" >> "$T/lock"
shift
case "\$1" in
  --take)
    echo "\$* pwd=\$(pwd -P)" >> "$T/asked"
    cat "$T/role" 2>/dev/null
    exit \$(cat "$T/role.rc" 2>/dev/null || echo 1) ;;
  *) : > "$T/runner"; for a in "\$@"; do printf '%s\n' "\$a" >> "$T/runner"; done; exit 0 ;;
esac
exit 9
EOS
  chmod +x "$N/scripts/gates/karo-gate.sh"
  echo keep > "$N/sub/f"; echo .worktrees/ > "$N/.gitignore"
  g -C "$N" add -A && g -C "$N" commit -qm base
  g -C "$N" worktree add -q --detach "$R"; g -C "$N" config user.name Test; g -C "$N" config user.email test@example.invalid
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
ok "the gate was asked for a tree for these briefs, in the tree" \
   'grep -Fx -- "--take $B $B2 pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "the lock stood from the choice to the runner's return, handed to neither" '[ "$(cat "$T/lock")" = "$(printf "held\nheld")" ]'
ok "and went with the script" 'flock -n "$N/.git/l7r-pages.lock" true'
ok "the runner is handed the pages tree, its name, its transcript directory and the briefs in order" \
   'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$B" "$B2"'
ok "no claude was run" '[ ! -e "$T/forbidden" ]'

echo "case 2: a name, a model and an effort - each passed through"
setup; pages; role "$P"; run "$B" mysession opus high
ok "exit 0" '[ "$RC" = 0 ]'
ok "the runner is handed the name and --model, --effort before the briefs" \
   'runner_is "$P" mysession "$HOME/.claude/projects/$(mangled "$P")" --model opus --effort high -- "$B"'

echo "case 2b: the tasks it works on are handed to the take as one word, ahead of a tree named"
setup; pages; role "$P"; run "$B" "" "" "" "" pages "521 T03 T04"
ok "the take is asked to claim them" 'grep -F -- "--take --tasks 521 T03 T04 --tree pages $B pwd=" "$T/asked" >/dev/null'

echo "case 3: started from the pages tree itself - the sessions run there"
setup; pages; role "$P"; (cd "$P/sub" && PATH="$T/bin:$BASEPATH" bash "$P/scripts/pages/page-session.sh" "$B") >"$T/out" 2>&1; RC=$?
ok "exit 0" '[ "$RC" = 0 ]'
ok "the gate was asked in the pages tree" 'grep -Fx -- "--take $B pwd=$(cd "$P" && pwd -P)" "$T/asked" >/dev/null'
ok "the runner is handed the pages tree" 'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$B"'

echo "case 4: a second research tree taken - its own name, its own transcripts"
setup; g -C "$N" worktree add -q --detach "${P}2"; role "${P}2"; run "$B"
ok "exit 0, the runner handed that tree under its own name" \
   '[ "$RC" = 0 ] && runner_is "${P}2" pages2 "$HOME/.claude/projects/$(mangled "${P}2")" -- "$B"'

echo "case 5: no tree taken - refused, exit 2, no session"
setup; role "" 2; run "$B"
ok "the gate refusing: exit 2, said" '[ "$RC" = 2 ] && grep -F "page-session: no tree was taken" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'
setup; role "" 0; run "$B"
ok "an empty tree with exit 0: the same" '[ "$RC" = 2 ] && grep -F "page-session: no tree was taken" "$T/out" >/dev/null && [ ! -e "$T/runner" ]'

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

# A BRIEF FILED ON STAGING OR DEVELOP (477 T144): $1 is the branch the coordinator's commit of a brief (and its checks stub beside it)
# is put on, $2 the brief's path under the tree; the coordinator's tree goes back to main's base after, as a tree that never took it
filed() {
  mkdir -p "$R/$(dirname "$2")"; echo "the brief" > "$R/$2"; echo "the checks stub" > "$R/$(dirname "$2")/checks.md"
  g -C "$R" add -A && g -C "$R" commit -qm "the brief, filed"; FILED=$(g -C "$R" rev-parse HEAD)
  g -C "$R" branch -f "$1" HEAD
}
FB=specs/open/features/999-x/briefs/c8.md
pages_log() { g -C "$P" log -1 --format=%B; }

echo "case 8: a brief filed on staging, named in the coordinator's tree, absent from the pages tree - taken in by cherry-pick -x"
setup; pages; role "$P"; filed staging "$FB"; run "$R/$FB"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the pages tree took the filing commit, its origin recorded" \
   'pages_log | grep -Fx "(cherry picked from commit $FILED)" >/dev/null && [ "$(cat "$P/$FB")" = "the brief" ]'
ok "the commit's other files came with it" '[ "$(cat "$P/specs/open/features/999-x/briefs/checks.md")" = "the checks stub" ]'
ok "it says what it took and from where" \
   'grep -F "page-session: took $(g -C "$R" rev-parse --short "$FILED") into the pages tree $P - its brief $FB was on staging, not there" "$T/out" >/dev/null'
ok "the runner is handed the pages tree's copy" 'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$P/$FB"'
ok "the pages tree is clean" '[ -z "$(g -C "$P" status --porcelain)" ]'
run "$R/$FB"
ok "a second start takes nothing again" \
   '[ "$RC" = 0 ] && [ "$(g -C "$P" rev-list --count HEAD)" = 2 ] && runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$P/$FB"'

echo "case 9: a brief on develop alone, as a then: step beside a plain brief - taken in, the prefix kept"
setup; pages; role "$P"; filed develop specs/open/features/999-x/briefs/queue.sh; chmod +x "$R/specs/open/features/999-x/briefs/queue.sh"; run "$B then:$R/specs/open/features/999-x/briefs/queue.sh"
ok "exit 0, the step's file in the pages tree" '[ "$RC" = 0 ] && [ -f "$P/specs/open/features/999-x/briefs/queue.sh" ]'
ok "the runner is handed the plain brief unchanged and the step in the pages tree" \
   'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$B" "then:$P/specs/open/features/999-x/briefs/queue.sh"'

echo "case 10: a brief in the coordinator's tree on neither branch - named unchanged, with a note"
setup; pages; role "$P"; mkdir -p "$R/specs/open/features/999-x/briefs"; echo draft > "$R/$FB"; run "$R/$FB"
ok "exit 0, the runner handed the named path" '[ "$RC" = 0 ] && runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$R/$FB"'
ok "the note says the pages tree lacks it" \
   'grep -F "page-session: NOTE - $FB is not in the pages tree $P nor added on staging or develop" "$T/out" >/dev/null'
ok "the pages tree took no commit" '[ "$(g -C "$P" rev-list --count HEAD)" = 1 ]'

echo "case 11: the filing commit conflicts in the pages tree - refused, exit 2, the pick undone, no session"
setup; pages; role "$P"; echo "pages' own" > "$P/sub/f"; g -C "$P" commit -qam "pages' own"
echo "coordinator's" > "$R/sub/f"; filed staging "$FB"; run "$R/$FB"
ok "exit 2" '[ "$RC" = 2 ]'
ok "it names the commit and the hand steps" \
   'grep -F "page-session: the pages tree $P did not take $(g -C "$R" rev-parse --short "$FILED") (above), which adds $FB on staging" "$T/out" >/dev/null'
ok "the pick is undone and the tree clean" \
   '[ -z "$(g -C "$P" status --porcelain)" ] && ! g -C "$P" rev-parse -q --verify CHERRY_PICK_HEAD >/dev/null && [ ! -e "$P/$FB" ]'
ok "the runner was not called" '[ ! -e "$T/runner" ]'

echo "case 12: the pages tree holds uncommitted work - refused, exit 2, nothing taken, no session"
setup; pages; role "$P"; filed staging "$FB"; echo "mid-session" > "$P/sub/f"; run "$R/$FB"
ok "exit 2, named" '[ "$RC" = 2 ] && grep -F "page-session: the pages tree $P holds uncommitted changes" "$T/out" >/dev/null'
ok "nothing taken, the work kept" '[ ! -e "$P/$FB" ] && [ "$(cat "$P/sub/f")" = "mid-session" ] && [ ! -e "$T/runner" ]'

echo "case 14: a brief named in the coordinator's tree whose pages copy differs - named unchanged, with a note, nothing taken"
setup; pages; role "$P"; filed staging "$FB"; g -C "$P" cherry-pick "$FILED" >/dev/null; echo "edited since" > "$R/$FB"; run "$R/$FB"
ok "exit 0, the runner handed the named path" '[ "$RC" = 0 ] && runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$R/$FB"'
ok "the note says the copies differ" 'grep -F "page-session: NOTE - the pages tree'"'"'s $FB differs from $R/$FB, so its session reads $R/$FB as named" "$T/out" >/dev/null'
ok "no commit added" '[ "$(g -C "$P" rev-list --count HEAD)" = 2 ]'

echo "case 15: a brief filed on staging and edited there in a second commit - the adding commit taken, the named path read, with a note"
setup; pages; role "$P"; filed staging "$FB"; echo "edited on staging" > "$R/$FB"; g -C "$R" commit -qam "the brief, edited"; g -C "$R" branch -f staging HEAD
run "$R/$FB"
ok "exit 0, the adding commit taken" '[ "$RC" = 0 ] && pages_log | grep -Fx "(cherry picked from commit $FILED)" >/dev/null'
ok "the runner is handed the named path, not the stale pages copy" 'runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$R/$FB"'
ok "the note says the copies differ" 'grep -F "page-session: NOTE - the pages tree'"'"'s $FB differs from $R/$FB, so its session reads $R/$FB as named" "$T/out" >/dev/null'
run "$R/$FB"
ok "a second start agrees with the first: the same path, the same note, nothing taken again" \
   '[ "$RC" = 0 ] && runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$R/$FB" && grep -F "differs from $R/$FB" "$T/out" >/dev/null && [ "$(g -C "$P" rev-list --count HEAD)" = 2 ]'

echo "case 13: a brief already in the pages tree - named unchanged, nothing taken"
setup; pages; role "$P"; mkdir -p "$P/specs/open/features/999-x/briefs"; echo here > "$P/$FB"; g -C "$P" add -A; g -C "$P" commit -qm here; run "$P/$FB"
ok "exit 0, the runner handed it, no commit added" \
   '[ "$RC" = 0 ] && runner_is "$P" pages "$HOME/.claude/projects/$(mangled "$P")" -- "$P/$FB" && [ "$(g -C "$P" rev-list --count HEAD)" = 2 ]'

echo "case 16: make file-pages files each tree the gate names idle, one failing filing not stopping the next; none idle, nothing filed (501 T97)"
setup; pages; g -C "$N" worktree add -q --detach "${P}2"
cat > "$N/scripts/gates/karo-gate.sh" <<EOS
#!/bin/sh
case "\$*" in
  "page-session --idle") cat "$T/role"; exit \$(cat "$T/role.rc") ;;
  "land --file-own") pwd -P >> "$T/runner"; case \$(pwd -P) in */pages) exit 3 ;; esac ;;
  *) exit 9 ;;
esac
EOS
file_pages() { (cd "$N" && make -s -f "$TIERS" TOOLS_AT="$N" file-pages) > "$T/out" 2>&1; RC=$?; }
role "$P
${P}2"; file_pages
ok "both filed, each in its own tree, and the first's failure kept" '[ "$RC" != 0 ] && [ "$(cat "$T/runner")" = "$P
${P}2" ]'
rm -f "$T/runner"; role "${P}2"; file_pages
ok "the idle one alone, exit 0" '[ "$RC" = 0 ] && [ "$(cat "$T/runner")" = "${P}2" ]'
rm -f "$T/runner"; role "" 2; file_pages
ok "none idle: refused, nothing filed" '[ "$RC" = 2 ] && [ ! -e "$T/runner" ]'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
