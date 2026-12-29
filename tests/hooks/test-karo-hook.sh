#!/usr/bin/env bash
# test-karo-hook.sh - the hooks' shell from develop's kept build (docs/process/HOOK_AND_GUARD_BRANCH/): what `tools_shell`
# (scripts/hooks/lib/tool-refresh.sh) keeps beside a tools build, how the launcher scripts/hooks/karo-hook runs it, and THE LOCKOUT
# GUARANTEE - a kept copy that is broken in any way never blocks a call: the main checkout's copy answers, then the tree's own.
# Everything runs over a scratch repository, tools directory and home; the real launcher, dispatcher and gate launcher are copied in,
# and the guard is a stand-in. The rest of the launcher and the dispatcher is tests/hooks/test-karo-guard.sh's.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="$(cd "$HERE/../.." && pwd)"
TMP=$(cd "$(mktemp -d)" && pwd -P); trap 'rm -rf "$TMP"' EXIT
FAILED=0
is() { # label wanted got
  if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; else printf 'FAIL  %s\n      wanted [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1; fi
}
has() { case "$3" in *"$2"*) printf 'ok    %s\n' "$1" ;; *) printf 'FAIL  %s\n      wanted a part [%s]\n      got    [%s]\n' "$1" "$2" "$3"; FAILED=1 ;; esac; }
for v in $(compgen -e | grep -E '^KARO_|^CLONE_MAIN$|^SETUP_'); do unset "$v"; done
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t HOME="$TMP/home"
mkdir -p "$HOME"; cd "$TMP" || exit 1

# the repository: M its main checkout, whose dispatcher and setup are stubs that say `main`; C the coordinator's tree, whose commit
# holds the real scripts
M="$TMP/m" C="$TMP/m/.worktrees/coordinator" TOOLS="$TMP/tools"
git init -q "$M"; git -C "$M" commit -q --allow-empty -m base
git -C "$M" worktree add -q --detach "$C"
mkdir -p "$C/scripts/gates" "$C/scripts/container" "$C/research"
cp -r "$ROOT/scripts/hooks" "$C/scripts/"; cp "$ROOT/scripts/gates/karo-gate.sh" "$C/scripts/gates/"
cp "$ROOT"/scripts/{sync-with-main,land-tooling,state-sync,take-tip,git-askpass-token}.sh "$C/scripts/"
echo "echo another" > "$C/scripts/gates/another.sh"
printf '#!/bin/bash\necho "develop-setup $*"\n' > "$C/scripts/container/setup-dev-env.sh"
echo 'all:' > "$C/Makefile"; mkdir -p "$C/scripts/make"; echo 'piece:' > "$C/scripts/make/x.mk"; echo '{}' > "$C/research/blocked-domains.json"
# a program the project lists, kept as the search program is (F532.T24)
mkdir -p "$C/.settings/project"; echo 'stock = "scripts/gates/karo-gate.sh project rust/shop/stock"' > "$C/.settings/project/checks.toml"
mkdir -p "$C/.claude/agents" "$C/docs/instructions" "$C/rust"; echo agent > "$C/.claude/agents/a.md"; echo guide > "$C/docs/instructions/g.md"; echo rust > "$C/rust/r.rs"
commit() { git -C "$C" add -A && git -C "$C" commit -qm "$1" && git -C "$C" rev-parse HEAD; }
S1=$(commit scripts)
stub() { mkdir -p "${1%/*}"; printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$(cat)"; exit ${STUB_RC:-0}\n' "$2" > "$1"; chmod +x "$1"; }
stub "$M/scripts/hooks/karo-guard.sh" main; stub "$M/scripts/container/setup-dev-env.sh" main-setup
# T the tree a session works in: the real launcher, its own dispatcher a stub that says `tree`
T="$TMP/t"; stub "$T/scripts/hooks/karo-guard.sh" tree; cp "$ROOT/scripts/hooks/karo-hook" "$T/scripts/hooks/"

# a kept build: programs that say what they were asked, and the scripts of <sha> by the real tools_shell
. "$ROOT/scripts/hooks/lib/tool-refresh.sh"
exec 9> /dev/null
programs() { # <directory>
  mkdir -p "$1"
  printf '#!/usr/bin/env bash\n[ -z "${GUARD_SAID:-}" ] || cat "$GUARD_SAID" >&2\nprintf "develop %%s|%%s|%%s" "$*" "$(cat)" "$KARO_GUARD_TREE"; exit ${GUARD_RC:-0}\n' > "$1/karo-guard"
  printf '#!/usr/bin/env bash\necho "gate $* tree=$KARO_GATE_TREE build=$KARO_GATE_BUILD"\n' > "$1/karo-gate"
  printf '#!/usr/bin/env bash\necho "rust $*"\n' > "$1/karo-rust"
  chmod +x "$1"/karo-*; echo id > "$1/karo-gate.build.json"; echo "$C" > "$1/clone"
}
keep() { # <sha>: its kept build made the good one
  programs "$TOOLS/good.$1"; tools_shell "$C" "$1" "$TOOLS/good.$1" > "$TMP/kept.log" 2>&1; KEPT=$?
  ln -sfn "good.$1" "$TOOLS/good"; echo "$C" > "$TOOLS/on"
}
IN='{"tool_name": "Bash", "tool_input": {"command": "echo $HOME `x` \\ é"}}'
hook() { # <event>: the launcher called as the harness calls it, OUT, RC and ERR what came of it
  OUT=$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TOOLS" CLONE_MAIN="$M" "$T/scripts/hooks/karo-hook" "$@" 2> "$TMP/err"); RC=$?; ERR=$(cat "$TMP/err")
}

echo "1. the scripts are kept with the build, and a hook runs them"
keep "$S1"; G="$TOOLS/good.$S1"
is "tools_shell keeps them" "0|$M" "$KEPT|$(cat "$G/main-checkout" 2>/dev/null)"
is "what a guard reads is there" "yes" "$([ -x "$G/scripts/hooks/lib/writer-alive.sh" ] && [ -x "$G/scripts/gates/karo-gate.sh" ] && [ -e "$G/scripts/gates/another.sh" ] && [ -e "$G/Makefile" ] && [ -e "$G/scripts/make/x.mk" ] && [ -e "$G/research/blocked-domains.json" ] && echo yes)"
# a project's own Makefile starts these from the running build, holding no scripts/ (S2838)
is "...and the scripts the recipes start" "yes" "$(for f in sync-with-main land-tooling state-sync take-tip git-askpass-token; do [ -x "$G/scripts/$f.sh" ] || { echo "no $f"; exit; }; done; echo yes)"
hook PreToolUse
is "a hook's call: develop's guard, given the whole input and the main checkout as its tree" "develop PreToolUse|$IN|$M 0" "$OUT $RC"
GUARD_RC=2 hook PreToolUse
is "a block is its answer" "develop PreToolUse|$IN|$M 2" "$OUT $RC"
hook Idle; is "the idle check" "develop --idle-check|$IN|$M 0" "$OUT $RC"
hook Watchdog; is "the watchdog" "develop --watchdog-start|$IN|$M 0" "$OUT $RC"
hook WatchdogGuard; is "the watchdog's guard" "develop --watchdog-guard|$IN|$M 0" "$OUT $RC"
hook setup; is "the container's setup" "develop-setup --ensure" "$OUT"
is "a call that is no hook's gets the guard itself, its exit untouched" "develop --finished-run alive /x||$M 7" \
  "$(GUARD_RC=7 "$TOOLS/good/scripts/hooks/karo-guard.sh" --finished-run alive /x < /dev/null; echo " $?")"

echo "2. what the guards ask of the kept gate launcher: the programs beside it, nothing built"
gate() { env -u KARO_TOOLS_DIR "$TOOLS/good/scripts/gates/karo-gate.sh" "$@"; }
is "a verb" "gate check x tree=$C build=id" "$(gate check x)"
is "the Rust checks" "rust test" "$(gate rust test)"
is "print-fresh" "$TOOLS/good/karo-gate" "$(KARO_GATE_PRINT_FRESH=1 gate check)"
is "a clone that is gone: the main checkout" "gate check tree=$M build=id" "$(echo /gone > "$G/clone"; gate check; echo "$C" > "$G/clone")"
stub "$C/scripts/gates/karo-gate.sh" clone-launcher
is "an engine is the tree's own launcher's" "clone-launcher browser lit|" "$(gate browser lit < /dev/null)"
engine=hamlet; is "the other engine too" "clone-launcher $engine x|" "$(gate "$engine" x < /dev/null)"
is "the embedder too" "clone-launcher embed x|" "$(gate embed x < /dev/null)"
git -C "$C" checkout -q -- .
is "the guard log's entry names the main checkout" "guard-tree=$M" "$(
  printf '#!/usr/bin/env bash\necho "guard-tree=$KARO_GUARD_TREE" > "%s"\n' "$TMP/logged" > "$G/karo-gate"
  ( . "$TOOLS/good/scripts/hooks/lib/guardlog.sh"; guard_log a b c ); cat "$TMP/logged")"

echo "3. THE LOCKOUT GUARANTEE: the kept copy broken, no call is blocked by it"
D="$G/scripts/hooks/karo-kept.sh"; cp "$D" "$TMP/whole"
broken() { # <label>: every event answered by main's copy with the input whole and its own exit, and the break said
  local ev bad=
  for ev in SessionStart UserPromptSubmit PreToolUse PostToolUse PostToolUseFailure SubagentStart SubagentStop Stop; do
    hook "$ev"; [ "$OUT $RC" = "main $ev|$IN 0" ] || bad="$bad $ev:$OUT $RC"
  done
  is "$1: main's copy answers every event" "" "$bad"
  has "$1: said on stderr" "develop's scripts in $TOOLS/good/scripts failed on Stop" "$ERR"
}
printf 'if then fi ((\n' > "$D"; sh "$D" < /dev/null 2> /dev/null
is "(a syntax error exits 2, the exit that blocks)" 2 "$?"
broken "a syntax error"
has "...and said by the next command that runs the tools" "develop's scripts" "$(cat "$TOOLS/notice" 2>/dev/null)"
STUB_RC=2 hook PreToolUse; is "main's own block is still a block" "main PreToolUse|$IN 2" "$OUT $RC"
{ head -13 "$TMP/whole"; echo 'case x in ('; } > "$D"; broken "cut short"
printf 'exit 0\n' > "$D"; broken "an exit 0 of its own"
printf 'exit 2\n' > "$D"; broken "an exit 2 of its own"
printf 'kill -SEGV $$\n' > "$D"; broken "killed by a signal"
: > "$D"; broken "empty"
cp "$TMP/whole" "$D"; mv "$G/karo-guard" "$TMP/guard"
hook PreToolUse; is "its guard gone: main's copy answers" "main PreToolUse|$IN 0" "$OUT $RC"
mv "$TMP/guard" "$G/karo-guard"
GUARD_RC=101 hook PreToolUse; has "its guard crashes: main's copy answers" "main PreToolUse|$IN" "$OUT"; is "...with main's exit" 0 "$RC"
# Asserts HOOK_AND_GUARD_BRANCH.over_bound_passes.
stub "$M/scripts/hooks/karo-guard.sh" 'main past=${KARO_GUARD_PAST_BOUND:-}'
GUARD_RC=97 hook PreToolUse; has "its guard past its memory bound: main's copy is told so" "main past=1 PreToolUse|$IN" "$OUT"
GUARD_RC=101 hook PreToolUse; has "...and not of a crash" "main past= PreToolUse|$IN" "$OUT"
stub "$M/scripts/hooks/karo-guard.sh" main
printf 'exit 2\n' > "$D"; mv "$M/scripts" "$M/away"
hook PreToolUse; is "main's copy missing too: the tree's own answers" "tree PreToolUse|$IN 0" "$OUT $RC"
mv "$M/away" "$M/scripts"; cp "$TMP/whole" "$D"
echo 'if then' > "$G/scripts/container/setup-dev-env.sh"; hook setup
is "a setup with a syntax error: main's" "main-setup --ensure|$IN" "$OUT"
cp "$C/scripts/container/setup-dev-env.sh" "$G/scripts/container/"

echo "4. where the kept copy is not run"
aside() { hook PreToolUse; is "$1" "main PreToolUse|$IN 0" "$OUT $RC"; }
echo x > "$TOOLS/failed"; hook PreToolUse
is "develop's last tools build failed: the last that passed runs still" "develop PreToolUse|$IN|$M 0" "$OUT $RC"; rm "$TOOLS/failed"
chmod -x "$D"; aside "a dispatcher not executable"; chmod +x "$D"
echo /other > "$G/clone"; aside "another tree's build"; echo "$C" > "$G/clone"
echo /other > "$G/main-checkout"; aside "a build that serves another main checkout"
rm "$G/main-checkout"; aside "no scripts that passed"; echo "$M" > "$G/main-checkout"
echo /gone > "$TOOLS/on"; aside "the tools' tree gone"; echo "$C" > "$TOOLS/on"
hook PreToolUse; is "...and with all of it back, develop's" "develop PreToolUse|$IN|$M 0" "$OUT $RC"

echo "4b. a crash goes to the develop build before the live one"
# Asserts HOOK_AND_GUARD_BRANCH.crash_falls_back: red where the main checkout's copy is asked while an earlier build stands
older() { # <build> <days ago> <its guard's exit>: a kept build whose guard is another program and says its build's name
  local at="$TOOLS/good.$1"
  rm -rf "$at"; programs "$at"; cp -r "$G/scripts" "$at/"; echo "$M" > "$at/main-checkout"
  printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$(cat)"; exit %s\n' "$1" "$3" > "$at/karo-guard"
  printf '#!/usr/bin/env bash\necho "$*|$(cat)|$KARO_GUARD_TREE" >> "%s"\n' "$TMP/crash-log" > "$at/karo-gate"
  touch -d "$2 days ago" "$at"
}
crash() { : > "$TMP/crash-log"; GUARD_RC=101 hook PreToolUse; OUT=${OUT#"develop PreToolUse|$IN|$M"}; } # (less what the live stand-in said before it crashed)
older old1 3 0; older old2 2 0
programs "$TOOLS/good.same"; cp -r "$G/scripts" "$TOOLS/good.same/"; echo "$M" > "$TOOLS/good.same/main-checkout"
crash; is "the newest build with another guard answers, given the whole input" "old2 PreToolUse|$IN 0" "$OUT $RC"
has "...the crash said" "develop's guard exit 101 on PreToolUse; another copy is asked" "$ERR"
has "...and logged with its exit" \
  "develop's guard ($TOOLS/good/karo-guard) exit 101 on PreToolUse; the build before it ($TOOLS/good.old2) answered (S94)" "$(cat "$TMP/crash-log")"
has "...as the event the count reads" "log guard karo-guard develop-crashed " "$(cat "$TMP/crash-log")"
has "...with the hook's input and the main checkout" "|$IN|$M" "$(cat "$TMP/crash-log")"
is "...and nothing left behind" "" "$(ls "$TOOLS" | grep crashed)"
hook PreToolUse; is "no crash: the live build answers" "develop PreToolUse|$IN|$M 0" "$OUT $RC"
older old2 2 2; crash; is "its block is a block" "old2 PreToolUse|$IN 2" "$OUT $RC"
stub "$M/scripts/hooks/karo-guard.sh" 'main past=${KARO_GUARD_PAST_BOUND:-}'
older old2 2 97; crash; has "it passes its memory bound: main's copy is told so" "main past=1 PreToolUse|$IN" "$OUT"
stub "$M/scripts/hooks/karo-guard.sh" main
older old2 2 101; crash; has "it crashes too: main's copy answers, no third guard asked" "main PreToolUse|$IN" "$OUT"
is "...with main's exit, the crash left to main's copy to log" "0|" "$RC|$(cat "$TMP/crash-log")"
older old2 2 0; printf 'exit 2\n' > "$TOOLS/good.old2/scripts/hooks/karo-kept.sh"; crash
has "its dispatcher broken: main's copy answers" "main PreToolUse|$IN" "$OUT"; is "...and nothing is blocked" 0 "$RC"
older old2 2 0; echo /other > "$TOOLS/good.old2/main-checkout"; crash
is "one that serves another main checkout is passed over" "old1 PreToolUse|$IN 0" "$OUT $RC"
rm -rf "$TOOLS/good.old1" "$TOOLS/good.old2" "$TOOLS/good.same"
crash; is "none kept: main's copy answers" "main PreToolUse|$IN 0" "$OUT $RC"

echo "5. what tools_shell refuses to keep: the last good build's scripts stand in"
cp -r "$ROOT/scripts/hooks/." "$C/scripts/hooks/"; echo 'if then' >> "$C/scripts/hooks/lib/guardlog.sh"
S2=$(commit "a library broken"); programs "$TOOLS/good.$S2"
rm -f "$TOOLS/good"; tools_shell "$C" "$S2" "$TOOLS/good.$S2" > /dev/null 2>&1
is "with no build before it, none is kept" "1|has a syntax error in scripts/hooks/lib/guardlog.sh|no" \
  "$?|$TOOLS_SHELL_WHY|$([ -e "$TOOLS/good.$S2/main-checkout" ] || [ -e "$TOOLS/good.$S2/scripts" ] && echo yes || echo no)"
ln -sfn "good.$S1" "$TOOLS/good"; keep "$S2"
is "with one, its scripts go on" "1|$M|same" "$KEPT|$(cat "$TOOLS/good.$S2/main-checkout" 2>/dev/null)|$(cmp -s "$TMP/whole" "$TOOLS/good.$S2/scripts/hooks/karo-kept.sh" && echo same)"
git -C "$C" checkout -q "$S1" 2>/dev/null; sed -i '2i exit 2' "$C/scripts/hooks/karo-kept.sh"
S3=$(commit "a dispatcher that blocks"); rm "$TOOLS/good"; programs "$TOOLS/good.$S3"
tools_shell "$C" "$S3" "$TOOLS/good.$S3" > /dev/null 2>&1
is "a dispatcher that parses and does not answer" "failed a SessionStart call (exit 2)|no" "$TOOLS_SHELL_WHY|$([ -e "$TOOLS/good.$S3/scripts" ] && echo yes || echo no)"
git -C "$C" checkout -q "$S1" 2>/dev/null; git -C "$C" rm -rq scripts; S4=$(commit "no scripts"); programs "$TOOLS/good.$S4"
tools_shell "$C" "$S4" "$TOOLS/good.$S4" > "$TMP/none" 2>&1
is "a commit with no dispatcher keeps none, and says nothing" "0||" "$?|$TOOLS_SHELL_WHY|$(cat "$TMP/none")"

git -C "$C" checkout -q "$S1" 2>/dev/null; programs "$TOOLS/good.probe"
printf '#!/usr/bin/env bash\nfor v in HOME GUARD_LOG_DIR KARO_EVENTS_DIR MEASURE_STATE_DIR BATCH_STATE_DIR KARO_ARCHIVE_FIRST_STATE KARO_TOOLS_DIR KARO_GUARD_TREE PWD; do\n  case ${!v:-} in "$TMPDIR"/*) ;; *) echo "$v=${!v:-}" >> "%s" ;; esac\ndone\n' "$TMP/outside" > "$TOOLS/good.probe/karo-guard"
tools_shell "$C" "$S1" "$TOOLS/good.probe" > /dev/null 2>&1
is "a check's calls keep their state in its own scratch directory" "0|" "$?|$(cat "$TMP/outside" 2>/dev/null)"

echo "6. the refresh: the scripts given to a build kept without them, and a refusal said"
git -C "$C" checkout -q "$S1" 2>/dev/null
tools_first() { TOOLS_LINE=; [ -r "$1" ] && read -r TOOLS_LINE < "$1"; return 0; }
echo "$S1" > "$G/commit"; tools_shell_none "$G"; tools_refresh "$C" "$S1" > /dev/null 2>&1
is "a build kept before its scripts were" "$M" "$(cat "$TOOLS/good/main-checkout" 2>/dev/null)"
tools_shell_none "$TOOLS/good.$S2"; echo "$S2" > "$TOOLS/good.$S2/commit"; tools_refresh "$C" "$S2" > /dev/null 2>&1
has "a refusal is the tools' notice" "its hooks' shell has a syntax error in scripts/hooks/lib/guardlog.sh, so every hook runs develop's last good one" "$(cat "$TOOLS/notice" 2>/dev/null)"

echo "6b. the running build: named by one command, run by every hook and command, moved by nothing else"
# Asserts HOOK_AND_GUARD_BRANCH.running_build_named: red where a call follows develop's newest once a build is named, where the refresh or
# the pruning takes it away, or where a build that passed no promotion is named
running() { KARO_TOOLS_DIR="$TOOLS" "$ROOT/scripts/hooks/lib/tool-running.sh" "$@" 2>&1; }
at() { readlink "$TOOLS/running" 2>/dev/null; }
git -C "$C" branch -f develop "$S2"; echo "$C" > "$TOOLS/on"
for s in "$S1" "$S2"; do
  programs "$TOOLS/good.$s"; echo "$s" > "$TOOLS/good.$s/commit"
  printf '#!/usr/bin/env bash\nprintf "%s %%s|%%s" "$*" "$KARO_GUARD_TREE"; exit ${GUARD_RC:-0}\n' "${s:0:10}" > "$TOOLS/good.$s/karo-guard"
done
ln -sfn "good.$S2" "$TOOLS/good"
has "none named: said, develop's newest" "${S2:0:10}, develop's newest good build; none is named" "$(running)"
hook PreToolUse; is "...and run" "${S2:0:10} PreToolUse|$M 0" "$OUT $RC"
has "one is named" "running-build: ${S1:0:10} of " "$(running "$S1")"
is "...its commit's Rust code, agents and guides kept beside it, for another project to name" "agent guide rust" \
  "$(cat "$TOOLS/running/source/.claude/agents/a.md" "$TOOLS/running/source/docs/instructions/g.md" "$TOOLS/running/source/rust/r.rs" 2>/dev/null | paste -sd' ')"
is "...and beside no build that is not named" no "$([ -e "$TOOLS/good.$S2/source" ] && echo yes || echo no)"
has "...with the newest beside it" "newest good build: ${S2:0:10}, 1 commits on" "$(running)"
hook PreToolUse; is "a hook runs it, not the newest" "${S1:0:10} PreToolUse|$M 0" "$OUT $RC"
( . "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_good karo-guard; echo "$TOOLS_BIN"; tools_use "$C" karo-gate; echo "$TOOLS_BIN"
  tools_clone_of() { tools_common_of "$1"; TOOLS_CLONE=$C; } # (no registry stands here to name it)
  tools_check() { echo "check ${2:-none}"; }; tools_ahead() { echo waited; }; tools_which "$C" karo-gate tools wait; echo "$TOOLS_BIN" ) > "$TMP/runs"
is "the launchers run it, and wait for no newer build" "$TOOLS/good.$S1/karo-guard $TOOLS/good.$S1/karo-gate check none $TOOLS/good.$S1/karo-gate" "$(paste -sd' ' "$TMP/runs")"
tools_refresh "$C" "$S2" > /dev/null 2>&1; touch -d '9 days ago' "$TOOLS/good.$S1"
for i in 1 2 3 4; do mkdir -p "$TOOLS/good.x$i"; done
KARO_TOOLS_KEEP=2 KARO_TOOLS_TARGETS="$TMP/none.d" tools_prune "$C" "$S2"
is "develop's refresh and the pruning leave it" "good.$S1 yes" "$(at) $([ -e "$TOOLS/running/commit" ] && echo yes)"
git -C "$C" checkout -q --detach "$S2" 2>/dev/null; git -C "$C" commit -q --allow-empty -m "not promoted"; S5=$(git -C "$C" rev-parse HEAD)
programs "$TOOLS/good.$S5"
has "refused: a build not on develop" "is not on develop, so it passed no promotion" "$(running "$S5")"
has "refused: no such commit" "no build is 'nonsense'" "$(running nonsense)"
has "refused: none kept" "has no kept build" "$(running "$(git -C "$C" rev-parse "$S1^")")"
has "refused: one that does not start" "failed karo-guard --self-check" "$(GUARD_RC=1 running newest)"
is "...and nothing moved" "good.$S1" "$(at)"
mv "$TOOLS/running.log" "$TMP/log"; mkdir "$TOOLS/running.log"; running newest > /dev/null
is "a move cut short leaves the build that ran" "good.$S1" "$(at)"; rmdir "$TOOLS/running.log"; mv "$TMP/log" "$TOOLS/running.log"
rm -rf "$TOOLS/good.$S2/source"; mkdir "$TOOLS/good.$S2/source.new"; chmod a-w "$TOOLS/good.$S2/source.new" "$TOOLS/good.$S2"
has "refused: its source could not be kept" "could not be kept beside it" "$(running newest)"; is "...and nothing moved either" "good.$S1" "$(at)"
chmod u+w "$TOOLS/good.$S2/source.new" "$TOOLS/good.$S2"
running newest > /dev/null; is "...and the same command again makes it whole: moved forward" "good.$S2" "$(at)"
running back > /dev/null; is "and back" "good.$S1" "$(at)"
is "each move is a line of the log" 3 "$(wc -l < "$TOOLS/running.log")"
for b in l7r-embed karo-shop-stock; do
  for s in "$S1" "$S2"; do mkdir -p "$TOOLS/side/$b.$s"; cp "$TOOLS/good/karo-rust" "$TOOLS/side/$b.$s/$b"; echo "$C" > "$TOOLS/side/$b.$s/clone"; done
  ln -sfn "$b.$S2" "$TOOLS/side/$b"
done
running newest > /dev/null; running back > /dev/null
is "the search program is the one that build holds" "$TOOLS/side/running.l7r-embed/l7r-embed l7r-embed.$S1" \
  "$( . "$ROOT/scripts/hooks/lib/tool-source.sh"; tools_use "$C" l7r-embed; echo "$TOOLS_BIN $(readlink "$TOOLS/side/running.l7r-embed")")"
is "...and the one before it is named, which the pruning spares" "l7r-embed.$S2" "$(readlink "$TOOLS/side/before.l7r-embed")"
is "...so is a program that the project lists" "karo-shop-stock.$S1" "$(readlink "$TOOLS/side/running.karo-shop-stock")"

echo "6c. another project, with no scripts of its own: its hook settings and its small Makefile start the running build"
P="$TMP/other"; git init -q "$P"; git -C "$P" commit -q --allow-empty -m base; git -C "$P" worktree add -q --detach "$P/w"
printf 'export KARO_PROJECT_TREE := $(CURDIR)\ncheck:\n\t@%s/running/scripts/gates/karo-gate.sh check x\n' "$TOOLS" > "$P/Makefile"
other() { OUT=$(printf '%s' "$IN" | KARO_TOOLS_DIR="$TOOLS" CLAUDE_PROJECT_DIR="$1" "$TOOLS/running/scripts/hooks/karo-hook" PreToolUse 2>/dev/null); RC=$?; }
other "$P"; is "its hook: the running guard, told the project" "${S1:0:10} PreToolUse|$P 0" "$OUT $RC"
other "$P/w"; is "...from a work tree of it, its main checkout" "${S1:0:10} PreToolUse|$P 0" "$OUT $RC"
is "...and the guard's launcher, asked by our own code for a tree of it" "${S1:0:10} --only x|$P/w" "$(KARO_PROJECT_TREE="$P/w" "$TOOLS/running/scripts/hooks/karo-guard.sh" --only x < /dev/null)"
is "...or told of no project, for the tools' own" "${S1:0:10} --only x|$M" "$("$TOOLS/running/scripts/hooks/karo-guard.sh" --only x < /dev/null)"
GUARD_RC=2 other "$P"; is "...a block is a block" 2 "$RC"
other "$C"; is "the tools' own project is served as before" "${S1:0:10} PreToolUse|$M 0" "$OUT $RC"
is "its make: the running gate, answering for the project" "gate check x tree=$P build=id" "$(make -s -C "$P" check)"
own() { KARO_PROJECT_TREE="$P" "$TOOLS/running/scripts/gates/karo-gate.sh" "$@" 2>&1; }
is "its record search: the kept program, with no launcher in the project" "rust x" "$(own embed x)"
is "...and a listed program, the same" "rust x" "$(own project rust/shop/stock x)"
has "...one that is not kept, refused in words" "no karo-shop-till is kept" "$(own project rust/shop/till x)"
has "a program that is not kept is refused in words" "no l7r-browser is kept" "$(own browser x)"
has "an engine that the project does not hold is refused in words" "so there is no engine '$engine' to build" "$(own "$engine" x)"
# the scripts the recipes start, run from the running build in that project: each asks the kept gate, never a `scripts/` of the project's (S2838)
git -C "$P" worktree add -q --detach "$P/.worktrees/t"; touch "$P/.worktrees/t/dirty"
cp "$TOOLS/running/karo-gate" "$TMP/gate.was"
printf '#!/usr/bin/env bash\ncase "$1 $2" in "layout main-checkout") echo "%s" ;; *) echo "gate $*" ;; esac\n' "$P" > "$TOOLS/running/karo-gate"
OUT=$(cd "$P/.worktrees/t" && KARO_TOOLS_DIR="$TOOLS" KARO_PROJECT_TREE="$PWD" CLONE_GITHUB="$P" GITHUB_TOKEN=x timeout 60 "$TOOLS/running/scripts/sync-with-main.sh" done 2>&1)
has "...its push asks the kept gate for unfinished work" "gate land --unfinished $P/.worktrees/t" "$OUT"
cp "$TMP/gate.was" "$TOOLS/running/karo-gate"
rm -f "$TOOLS/running" "$TOOLS/running.before"

echo "7. the setup: provisioned once for each copy of it, whichever copy a session runs"
SD="$TMP/stamps"; mkdir -p "$SD"
setup() { SETUP_STAMP_DIR="$SD" SETUP_ENSURE_DRY=1 bash "$ROOT/scripts/container/setup-dev-env.sh" --ensure; }
if [ -f /run/.containerenv ] || [ -f /.dockerenv ]; then
  # the files the setup keys itself by are read from its own env_key: a second list here went stale when S1531 added one
  setup_keyed=$(sed -n "/^env_key()/,/^}/p" "$ROOT/scripts/container/setup-dev-env.sh" | grep -o "scripts/container/[a-z.-]*")
  key=$(cd "$ROOT" && cat scripts/container/setup-dev-env.sh $setup_keyed | sha256sum | cut -d' ' -f1)
  has "never provisioned" "would provision" "$(setup)"
  echo "$key" > "$SD/karo-dev-env.stamp"; is "its own key in the stamp" "" "$(setup)"
  echo other > "$SD/karo-dev-env.stamp"; has "another copy's key alone" "would provision" "$(setup)"
  echo "$key" > "$SD/karo-dev-env.keys"; is "another copy's key, this one's listed" "" "$(setup)"
  rm "$SD/karo-dev-env.stamp"; has "a stamp removed asks for a new install" "would provision" "$(setup)"
else
  echo "skip  no container: --ensure does nothing here"
fi

[ "$FAILED" -eq 0 ] && echo "all passed"
exit "$FAILED"
