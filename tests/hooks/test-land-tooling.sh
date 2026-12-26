#!/usr/bin/env bash
# Tests for scripts/land-tooling.sh - the coordinator's tooling lands on main alone, mid-feature (feature 379 amendment 1, SC-003).
# Run: tests/hooks/test-land-tooling.sh   (exit 0 = all green)
#
# Real git repos: an origin, a checkout whose coordinator's tree under .worktrees/ (the registry naming it, 476 T62) holds engine
# work AND a guard fix, and another session moving main
# meanwhile. The checks and the push are replaced through the script's own seams (a push is `git push`, as sync-with-main's).
set -uo pipefail
# the suite's own runs start clean: the lane's make land (once 451 T88's land-alone's) exports SYNC_BACKUP=off and
# L7R_LAND_ALONE=1, which every scratch run here would otherwise inherit (cases 10-11 then saw no backup)
unset SYNC_BACKUP L7R_LAND_ALONE
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
LAND="$HERE/../../scripts/land-tooling.sh"
PASS=0; FAIL=0
T=$(mktemp -d)
trap 'rm -rf "$T"' EXIT
export GIT_AUTHOR_NAME=t GIT_AUTHOR_EMAIL=t@t GIT_COMMITTER_NAME=t GIT_COMMITTER_EMAIL=t@t
export LAND_TOOLING_CHECKS=true LAND_TOOLING_PUSH="git push -q origin HEAD:main" LAND_TOOLING_LEDGER=true

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; FAIL=$((FAIL+1)); fi; }
# (an assertion pipes into `grep PATTERN >/dev/null`, never `grep -q`: under `pipefail` a `grep -q` that exits on its first match
# can kill the writer with SIGPIPE, and the pipeline fails though the line is there - "the clone holds a merge" failed so, now
# and then, inside a land-tooling run, feature 387)

# origin with main; a checkout $N of it, the coordinator's tree C at $N/.worktrees/coordinator (detached, as the pool's is) named by the
# registry (as the pool writes it, pretty) and a builder's tree beside it, with an engine commit and a tooling commit in C; main moved
# by another session. G is the common directory, which holds the landing's log and records.
setup() {
  rm -rf "$T/o.git" "$T/n" "$T/seed"
  git init -q --bare "$T/o.git"; git -C "$T/o.git" symbolic-ref HEAD refs/heads/main
  git init -q -b main "$T/seed"
  mkdir -p "$T/seed/scripts" "$T/seed/l7r"
  printf 'one\ntwo\n' > "$T/seed/scripts/a.sh"; printf 'x\n' > "$T/seed/scripts/b.sh"; printf 'e = 1\n' > "$T/seed/l7r/e.py"
  git -C "$T/seed" add -A; git -C "$T/seed" commit -qm base; git -C "$T/seed" push -q "$T/o.git" main
  git clone -q "$T/o.git" "$T/n"; N=$(cd "$T/n" && pwd -P); G="$N/.git"; printf '.worktrees/\n' >> "$G/info/exclude"
  C="$N/.worktrees/coordinator"; git -C "$N" worktree add -q --detach "$C" origin/main
  git -C "$N" worktree add -q --detach "$N/.worktrees/b1" origin/main
  printf '{\n  "trees": [\n    {\n      "tree": "%s",\n      "feature": "",\n      "tasks": [\n        "coordinator"\n      ],\n      "since": "t"\n    }\n  ]\n}\n' "$C" > "$G/builder-pool.json"
  printf 'e = 2\n' > "$C/l7r/e.py"; git -C "$C" commit -qam "engine work"
  printf 'one\nTWO\n' > "$C/scripts/a.sh"; git -C "$C" commit -qam "a guard fix"
  printf 'other\n' > "$T/seed/other.txt"; git -C "$T/seed" add -A; git -C "$T/seed" commit -qm "another session"; git -C "$T/seed" push -q "$T/o.git" main
}
land() { ( cd "$C" && "$LAND" "$@" ) >"$T/out" 2>&1; }
on_main() { git -C "$T/o.git" show "main:$1" 2>/dev/null; }

echo "1. it asks for the files, naming the compliant command, and refuses what is not tooling"
setup
land; rc=$?
ok "no FILES: exit 2" '[ "$rc" -eq 2 ]'
ok "no FILES: the command lists the tooling changed, not the engine" 'grep -q "FILES=\"scripts/a.sh\"" "$T/out" && ! grep -q "l7r/e.py\"" "$T/out"'
land scripts/a.sh l7r/e.py; rc=$?
ok "an engine path is refused, named" '[ "$rc" -ne 0 ] && grep -q "l7r/e.py is not tooling" "$T/out" && [ "$(on_main l7r/e.py)" = "e = 1" ]'
printf 'dirty\n' >> "$C/scripts/a.sh"; land scripts/a.sh; rc=$?
ok "uncommitted changes in FILES are refused" '[ "$rc" -ne 0 ] && grep -q "uncommitted" "$T/out"'
git -C "$C" checkout -q -- scripts/a.sh
# GUARD_EDIT_OK: feature 383 amendment 7 - a saved workflow (.claude/workflows/) is tooling, as an agent file is
mkdir -p "$C/.claude/workflows"; printf 'export const meta = {}\n' > "$C/.claude/workflows/w.js"; git -C "$C" add -A; git -C "$C" commit -qm "a saved workflow"
land; ok "a saved workflow is offered as tooling" 'grep -q ".claude/workflows/w.js" "$T/out"'
# 484 T10: the ident directories moved to docs/process/, the audit register beside them in docs/process/audits/ - an ident's
# file is tooling, an audit entry is not, as under dev/
mkdir -p "$C/docs/process/SOME_RULE" "$C/docs/process/audits"; printf 'd\n' > "$C/docs/process/SOME_RULE/decision.md"; printf 'a\n' > "$C/docs/process/audits/x.md"
git -C "$C" add -A; git -C "$C" commit -qm "an ident and an audit entry"
land; ok "an ident's file is offered as tooling, an audit entry is not" 'grep -q "docs/process/SOME_RULE/decision.md" "$T/out" && ! grep -q "docs/process/audits/x.md" "$T/out"'
# 468 T07: an ignore file is tooling - it changes no tracked file, so cannot break the engine or a gate (2026-11-28: the cargo
# cache's ignore line waited for a normal push, refused as "not tooling")
printf 'target/\n' > "$C/.gitignore"; mkdir -p "$C/rust"; printf 'out/\n' > "$C/rust/.gitignore"; git -C "$C" add -A; git -C "$C" commit -qm "an ignore line"
land; ok "an ignore file is offered as tooling (468 T07)" 'grep "FILES=\".* \.gitignore .*rust/\.gitignore\|FILES=\".*\.gitignore.*rust/\.gitignore" "$T/out" >/dev/null'
land .gitignore rust/.gitignore; rc=$?
ok "an ignore file lands alone (468 T07)" '[ "$rc" -eq 0 ] && [ "$(on_main .gitignore)" = "target/" ] && [ "$(on_main rust/.gitignore)" = "out/" ] && [ "$(on_main l7r/e.py)" = "e = 1" ]'
setup  # section 2 counts the tree's commits from a fresh setup

echo "1b. a Makefile lands only with the tree's make-targets page current, and the page lands beside it (385 T46)"
setup
mkdir -p "$C/docs/generated"; printf 'all:\n' > "$C/Makefile"; printf 'page v1\n' > "$C/docs/generated/make-targets.html"; git -C "$C" add -A; git -C "$C" commit -qm "a target"
LAND_TOOLING_DOCS_CHECK=false land Makefile; rc=$?
ok "a stale page refuses the landing, naming make docs" '[ "$rc" -ne 0 ] && grep "make docs" "$T/out" >/dev/null && [ -z "$(on_main Makefile)" ]'
LAND_TOOLING_DOCS_CHECK=true land Makefile; rc=$?
ok "a current page lands beside the Makefile" '[ "$rc" -eq 0 ] && grep "docs/generated/make-targets.html lands too" "$T/out" >/dev/null && [ "$(on_main docs/generated/make-targets.html)" = "page v1" ]'
# S1813: a target's text stands in a file the Makefile includes, so that file brings the page too
mkdir -p "$C/scripts/make"; printf 'more:\n' > "$C/scripts/make/x.mk"; printf 'page v2\n' > "$C/docs/generated/make-targets.html"; git -C "$C" add -A; git -C "$C" commit -qm "a piece"
LAND_TOOLING_DOCS_CHECK=false land scripts/make/x.mk; rc=$?
ok "a stale page refuses a piece of the Makefile too" '[ "$rc" -ne 0 ] && grep "make docs" "$T/out" >/dev/null'
LAND_TOOLING_DOCS_CHECK=true land scripts/make/x.mk; rc=$?
ok "a current page lands beside the piece" '[ "$rc" -eq 0 ] && [ "$(on_main docs/generated/make-targets.html)" = "page v2" ]'
setup

echo "1c. the lint step (the LAND_TOOLING_LINT seam since 449 T247 deleted its ruff) stops a failed landing first (385 T52)"
setup
printf 'x = 1\n' > "$C/scripts/c.py"; git -C "$C" add -A; git -C "$C" commit -qm "a script"
LAND_TOOLING_LINT=false land scripts/c.py; rc=$?
ok "a lint failure lands nothing" '[ "$rc" -ne 0 ] && [ -z "$(on_main scripts/c.py)" ]'
LAND_TOOLING_LINT=true land scripts/c.py; rc=$?
ok "a clean file lands" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/c.py)" = "x = 1" ]'
ok "the lint step is timed in the log" 'grep "^land-tooling: step lint [0-9.]* s$" "$G/land-tooling.log" >/dev/null'
printf 'y = 1\n' > "$C/scripts/e.py"; git -C "$C" add -A; git -C "$C" commit -qm "another script"
LAND_TOOLING_LINT=false LAND_TOOLING_TOOLING="touch $T/tests-ran" LAND_TOOLING_GUARDS="touch $T/guards-ran" land scripts/e.py; rc=$?
ok "a lint failure stops before the tests and the guard suites start (385 T67)" '[ "$rc" -ne 0 ] && [ ! -e "$T/tests-ran" ] && [ ! -e "$T/guards-ran" ]'
ok "...and the run leaves its record, failed, for make tick (385 T79)" 'tail -1 "$G/land-tooling.jsonl" | jq -e ".outcome | startswith(\"failed: \")" >/dev/null && grep -q "scripts/e.py" <<< "$(tail -1 "$G/land-tooling.jsonl")"'
LAND_TOOLING_LINT=true land scripts/e.py; rc=$?
ok "...and a landed run records landed" '[ "$rc" -eq 0 ] && tail -1 "$G/land-tooling.jsonl" | jq -e ".outcome == \"landed\"" >/dev/null'
printf 'z = (\n' > "$C/scripts/f.py"; git -C "$C" add -A; git -C "$C" commit -qm "a script that does not parse"
( cd "$C" && env -u LAND_TOOLING_LINT "$LAND" scripts/f.py ) >"$T/out" 2>&1; rc=$?
ok "a .py file is not linted by default: no Python is started for a landing (449 T247, ask:449-T247-python-starts)" '[ "$rc" -eq 0 ] && [ -n "$(on_main scripts/f.py)" ]'
setup

echo "1d. owed ledger rows are refused before any check runs (385 T53)"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.push_refuses.
setup
LAND_TOOLING_LEDGER="echo owed-row-here >&2; false" LAND_TOOLING_CHECKS="touch $T/checks-ran" land scripts/a.sh; rc=$?
ok "an owed pass refuses at once, naming the rows and the command" '[ "$rc" -ne 0 ] && grep "owed-row-here" "$T/out" >/dev/null && grep "make ledger-owed WRITE" "$T/out" >/dev/null'
ok "...before any check ran, and nothing landed" '[ ! -e "$T/checks-ran" ] && [ "$(on_main scripts/a.sh | tail -1)" = "two" ]'
LEDGER_ROWS_OK="a fixture's waiver" LAND_TOOLING_LEDGER="false" land scripts/a.sh; rc=$?
ok "LEDGER_ROWS_OK waives it, as it waives the push's" '[ "$rc" -eq 0 ]'
setup

echo "1e. LAND_TOOLING_COMMIT lands ONE commit's change, not the tree's HEAD - a [blocking] hand-in's on staging (468 T46)"
setup
git -C "$C" branch -q staging HEAD~2
git -C "$C" worktree add -q "$T/st" staging
printf 'x fixed\n' > "$T/st/scripts/b.sh"; git -C "$T/st" commit -qam "468 T99: the blocking fix"
fix=$(git -C "$T/st" rev-parse HEAD); head=$(git -C "$C" rev-parse HEAD)
LAND_TOOLING_COMMIT=$fix land scripts/b.sh; rc=$?
ok "the commit's change lands on main, the tree's HEAD never holding it" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/b.sh)" = "x fixed" ] && [ "$(on_main scripts/a.sh | tail -1)" = "two" ] && [ "$(on_main l7r/e.py)" = "e = 1" ]'
ok "...main's commit names the commit's subject" 'git -C "$T/o.git" log -1 --format=%B main | grep "468 T99: the blocking fix" >/dev/null'
ok "...and the tree is left as it was: no merge back, no commit" '[ "$(git -C "$C" rev-parse HEAD)" = "$head" ] && ! grep "merged main back" "$T/out" >/dev/null'
printf 'e = 3\n' > "$T/st/l7r/e.py"; printf 'x again\n' > "$T/st/scripts/b.sh"; git -C "$T/st" commit -qam "engine and tooling"
LAND_TOOLING_COMMIT=$(git -C "$T/st" rev-parse HEAD) land scripts/b.sh l7r/e.py; rc=$?
ok "an engine path in the commit's FILES is refused, as at every landing" '[ "$rc" -ne 0 ] && grep "l7r/e.py is not tooling" "$T/out" >/dev/null && [ "$(on_main scripts/b.sh)" = "x fixed" ]'
printf 'clash\n' > "$T/st/scripts/a.sh"; git -C "$T/st" commit -qam "a fix main cannot take"
git -C "$T/seed" pull -q --no-rebase "$T/o.git" main; printf 'main moved\n' > "$T/seed/scripts/a.sh"; git -C "$T/seed" commit -qam "main moved"; git -C "$T/seed" push -q "$T/o.git" main
LAND_TOOLING_COMMIT=$(git -C "$T/st" rev-parse HEAD) land scripts/a.sh; rc=$?
ok "a commit that does not apply onto main is refused, the tree never merged" '[ "$rc" -ne 0 ] && grep "do not apply onto the latest main - nothing landed, the clone untouched" "$T/out" >/dev/null && [ "$(git -C "$C" rev-parse HEAD)" = "$head" ]'
LAND_TOOLING_COMMIT=nosuchcommit land scripts/a.sh; rc=$?
ok "a commit that does not exist is refused" '[ "$rc" -ne 0 ] && grep "nosuchcommit" "$T/out" >/dev/null'
git -C "$C" worktree remove --force "$T/st"
setup

echo "2. the tooling lands alone, on top of main, and the tree merges main cleanly (SC-003)"
land scripts/a.sh; rc=$?
ok "landed" '[ "$rc" -eq 0 ] && grep -q "landed scripts/a.sh" "$T/out"'
ok "main carries the guard fix" '[ "$(on_main scripts/a.sh | tail -1)" = "TWO" ]'
ok "main carries none of the engine work" '[ "$(on_main l7r/e.py)" = "e = 1" ]'
ok "main keeps the other session's work" '[ "$(on_main other.txt)" = "other" ]'
ok "the worktree is gone" '[ ! -e "$N/.worktrees/tooling" ] && ! git -C "$N" worktree list | grep "/.worktrees/tooling" >/dev/null'
ok "each step is timed in the log (383 amendment 2, FR-017)" 'for s in prepare worktree patch guard-suites tooling-tests checks push; do grep -q "^land-tooling: step $s [0-9.]* s$" "$G/land-tooling.log" || exit 1; done'
ok "...and the landing's steps are one JSON line" 'tail -1 "$G/land-tooling-steps.jsonl" | jq -e ".outcome == \"push-exit-0\" and (.steps | keys) == [\"checks\", \"guard-suites\", \"lint\", \"patch\", \"prepare\", \"push\", \"tooling-tests\", \"worktree\"]" >/dev/null'
ok "the tree keeps its own commits and has merged main back (the GM 2026-10-30)" 'git -C "$C" merge-base --is-ancestor "a guard fix" HEAD 2>/dev/null || grep -qx "a guard fix" <<< "$(git -C "$C" log --format=%s)"; git -C "$C" merge-base --is-ancestor origin/main HEAD && grep -q "merged main back into the clone" "$T/out"'
git -C "$C" pull -q --no-rebase --no-edit origin main >"$T/out" 2>&1; rc=$?
ok "the tree's next merge of main is clean" '[ "$rc" -eq 0 ] && [ "$(cat "$C/l7r/e.py")" = "e = 2" ]'

echo "2a. a file landed, edited again and landed again lands without a hand merge (the GM 2026-10-30; was feature 385 T122's refusal)"
setup
printf 'v1\n' > "$C/scripts/new.sh"; git -C "$C" add -A; git -C "$C" commit -qm "new tool"
land scripts/new.sh
printf 'v2\n' > "$C/scripts/new.sh"; git -C "$C" commit -qam "new tool, again"
land scripts/new.sh; rc=$?
ok "landed again, its second edit on main" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/new.sh)" = "v2" ] && ! git -C "$C" rev-parse -q --verify MERGE_HEAD >/dev/null'
echo "2a2. a conflict with the tree's own earlier landing (the merge back skipped) is resolved to the tree's side"
setup
printf 'v1\n' > "$C/scripts/new.sh"; git -C "$C" add -A; git -C "$C" commit -qm "new tool"
land scripts/new.sh
git -C "$C" reset -q --hard HEAD~1 2>/dev/null; grep -q "new tool" <<< "$(git -C "$C" log --format=%s -1)" || git -C "$C" reset -q --hard "$(git -C "$C" log --format=%H --grep='^new tool$' -1)"
printf 'v3\n' > "$C/scripts/new.sh"; git -C "$C" commit -qam "new tool, a third time"
land scripts/new.sh; rc=$?
ok "landed, the tree's side kept and named" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/new.sh)" = "v3" ] && grep -q "keeping the clone.s side of its own earlier landing: scripts/new.sh" "$T/out"'

echo "2b. the guard suites and the tooling tests run side by side, each timed; a failing one is named (383 amendment 2, D22)"
# THE OVERLAP IS MET, NOT TIMED (feature 451 T20, T35's land-tooling half): each job marks its start and waits, up to 20 s, for the
# other's mark; both saw the other only if they ran side by side, and run one after the other the first never does. Load cannot break it.
# A bound on the checks step's seconds can: the old `.checks < 1.8` with two `sleep 1` jobs failed 3 of 3 under load, and
# `.checks < guard-suites + tooling-tests - 0.5` with two `sleep 2` jobs failed at least 2 of 3 in each of two tries, measured 2026-11-20 (case 2b alone at nice 10 beside 44 busy loops).
setup
F="$T/overlap"; rm -rf "$F"; mkdir -p "$F"
meet() { printf 'touch %s/%s; i=0; while [ ! -e %s/%s ] && [ $i -lt 200 ]; do sleep 0.1; i=$((i+1)); done; [ -e %s/%s ] && touch %s/%s.saw; true' "$F" "$1" "$F" "$2" "$F" "$2" "$F" "$1"; }
LAND_TOOLING_CHECKS= LAND_TOOLING_GUARDS="$(meet guards tooling)" LAND_TOOLING_TOOLING="$(meet tooling guards)" land scripts/a.sh; rc=$?
ok "landed with both jobs" '[ "$rc" -eq 0 ]'
ok "they overlapped: each job saw the other start before it ended" '[ -e "$F/guards.saw" ] && [ -e "$F/tooling.saw" ]'
ok "...and each job and the checks step are timed" 'tail -1 "$G/land-tooling-steps.jsonl" | jq -e ".steps | (.[\"guard-suites\"] | type == \"number\") and (.[\"tooling-tests\"] | type == \"number\") and (.checks | type == \"number\")" >/dev/null'
setup
LAND_TOOLING_CHECKS= LAND_TOOLING_GUARDS='echo guard-out; exit 1' LAND_TOOLING_TOOLING='true' land scripts/a.sh; rc=$?
ok "a failing job is named and lands nothing" '[ "$rc" -ne 0 ] && grep -q "checks failed in the worktree (guard-suites" "$T/out" && grep -q guard-out "$G/land-tooling.log" && [ "$(on_main scripts/a.sh | tail -1)" = "two" ]'
ok "...and leaves no job file behind" '! ls "$G/" | grep "land-tooling.log\\." >/dev/null'
# feature 449 T133, T213: tests/tooling/ holds no test_*.py once its last test went to Rust, and pytest and `make test-file` are gone;
# the default tooling run is `true`, so a landing does not fail on an empty tree (the fixture has no tests/tooling/ at all)
setup
( cd "$C" && env -u LAND_TOOLING_CHECKS -u LAND_TOOLING_TOOLING LAND_TOOLING_GUARDS=true "$LAND" scripts/a.sh ) >"$T/out" 2>&1; rc=$?
ok "with no tooling test the default tooling run passes and the landing lands (449 T133)" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/a.sh | tail -1)" = "TWO" ] && [ "$(cat "$G/land-tooling.log.tooling-tests.rc" 2>/dev/null || echo 0)" = 0 ]'

echo "3. a change that does not apply cleanly onto main, and a failed check, land nothing"
setup
printf 'y\n' > "$C/scripts/b.sh"; git -C "$C" commit -qam "b here"
printf 'z\n' > "$T/seed/scripts/b.sh"; git -C "$T/seed" commit -qam "b there"; git -C "$T/seed" push -q "$T/o.git" main
land scripts/b.sh; rc=$?
ok "a conflicting change is refused" '[ "$rc" -ne 0 ] && grep -q "do not apply cleanly" "$T/out" && [ "$(on_main scripts/b.sh)" = "z" ]'
ok "...the merge it tried is aborted, the tree as it was (385 T24)" '! git -C "$C" rev-parse -q --verify MERGE_HEAD >/dev/null && [ "$(git -C "$C" log -1 --format=%s)" = "b here" ]'
ok "and its worktree is gone" '[ ! -e "$N/.worktrees/tooling" ]'
# THE SUITES RUN DEVELOP'S KEPT GUARD, none compiled (the GM, 2026-12-24): main's launcher, whatever its age, finds it in its target, newer
# than every source; with none kept the landing is refused and nothing compiles
setup; K="$T/home/.cache/l7r-tools/good"; mkdir -p "$C/scripts/hooks" "$K"; printf '#!/bin/sh\ntouch "%s/compiled"\n' "$T" > "$C/scripts/hooks/l7r-guard.sh"; chmod +x "$C/scripts/hooks/l7r-guard.sh"
git -C "$C" add -A; git -C "$C" commit -qm "a launcher"
kept_land() { ( cd "$C" && env -u LAND_TOOLING_CHECKS -u L7R_TOOLS_DIR HOME="$T/home" L7R_GUARD_TARGET="$T/gt" LAND_TOOLING_GUARDS="cat $T/gt/l7r-guard.good > $T/ran; echo \$L7R_GATE_FRESH >> $T/ran" "$LAND" scripts/hooks/l7r-guard.sh ) >"$T/out" 2>&1; }
kept_land; rc=$?
ok "no guard kept: refused, nothing landed" '[ "$rc" -ne 0 ] && grep -q "kept guard is not at $K/l7r-guard" "$T/out" && ! on_main scripts/hooks/l7r-guard.sh'
echo "the kept guard" | tee "$K/l7r-guard" > "$K/l7r-gate"; chmod +x "$K"/l7r-*; touch -d '-2 days' "$K/l7r-guard"; kept_land; rc=$?
ok "a guard kept: the suites' own copy of it, landed" '[ "$rc" -eq 0 ] && [ "$(cat "$T/ran")" = "the kept guard
$(cd "$K" && pwd -P)/l7r-gate" ]'
ok "it is newer than the sources, the kept one's time left alone, and no launcher was asked to build" '[ -n "$(find "$T/gt/l7r-guard.good" -mmin -60)" ] && [ -z "$(find "$K/l7r-guard" -mmin -60)" ] && [ ! -e "$T/compiled" ]'
setup; mkdir -p "$C/scripts/hooks/lib" "$T/own"; printf '#!/bin/sh\n' > "$C/scripts/hooks/l7r-guard.sh"; echo "main's own" | tee "$T/own/l7r-guard" > "$T/own/l7r-gate"; chmod +x "$T"/own/* "$C/scripts/hooks/l7r-guard.sh"
printf '[ "$1 $3 $4" = "kept-at l7r-guard HEAD" ] && echo "%s/own/l7r-guard"\n' "$T" > "$C/scripts/hooks/lib/tool-source.sh"
git -C "$C" add -A; git -C "$C" commit -qm "a launcher"; kept_land; rc=$?
ok "a kept guard of the landed tree's own sources: that one, before develop's newest" '[ "$rc" -eq 0 ] && [ "$(head -n 1 "$T/ran")" = "main'"'"'s own" ] && grep -qx ".*/own/l7r-gate" "$T/ran"'
setup
LAND_TOOLING_CHECKS=false land scripts/a.sh; rc=$?
ok "a failed check lands nothing" '[ "$rc" -ne 0 ] && grep -q "checks failed" "$T/out" && [ "$(on_main scripts/a.sh | tail -1)" = "two" ]'

echo "3c. a stale base that merges cleanly lands on the first try (feature 385 T24: three landings refused in one day for this)"
setup
printf '1\n2\n3\n' > "$T/seed/scripts/c.sh"; git -C "$T/seed" add -A; git -C "$T/seed" commit -qm "c"; git -C "$T/seed" push -q "$T/o.git" main
git -C "$C" pull -q --no-rebase --no-edit origin main
printf '1\n2\nTHREE\n' > "$C/scripts/c.sh"; git -C "$C" commit -qam "c here, line 3"
printf 'ONE\n2\n3\n' > "$T/seed/scripts/c.sh"; git -C "$T/seed" commit -qam "c there, line 1"; git -C "$T/seed" push -q "$T/o.git" main
land scripts/c.sh; rc=$?
ok "the patch's context moved on main, the merge is clean: landed" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/c.sh)" = "$(printf "ONE\n2\nTHREE")" ]'
ok "...saying it merged main in" 'grep -q "merged origin/main into the clone" "$T/out"'
ok "...and the tree holds a merge, never a rewrite" '[ "$(git -C "$C" log -1 --format=%P | wc -w)" -eq 2 ] && git -C "$C" log --format=%s | grep "c here, line 3" >/dev/null'
# feature 385 T30: ...but never under a running gate - the merge is refused and the tree left as it was
setup
printf '1\n2\n3\n' > "$T/seed/scripts/c.sh"; git -C "$T/seed" add -A; git -C "$T/seed" commit -qm "c"; git -C "$T/seed" push -q "$T/o.git" main
git -C "$C" pull -q --no-rebase --no-edit origin main
printf '1\n2\nTHREE\n' > "$C/scripts/c.sh"; git -C "$C" commit -qam "c here, line 3"
printf 'ONE\n2\n3\n' > "$T/seed/scripts/c.sh"; git -C "$T/seed" commit -qam "c there, line 1"; git -C "$T/seed" push -q "$T/o.git" main
mkdir -p "$C/scripts/gates"; printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$HERE/../../scripts/gates/l7r-gate.sh" > "$C/scripts/gates/l7r-gate.sh"; chmod +x "$C/scripts/gates/l7r-gate.sh"; git -C "$C" add scripts/gates; git -C "$C" commit -qm "the lock"
(exec -a make bash -c 'sleep 120; :' done) & GL=$!
# its argv waited for, to a deadline, never slept on (451 T115): before its exec the process is a copy of this suite, which the gate
# lock's test reads as no gate, and a fixed 0.3 s went red on a slowed exec. WAIT_TRIES of 0.1 s (30 s) is a GUESS only a red run
# pays (the exec measured at most 0.071 s at a load of 16-17, 451 T111); the check after it is unchanged.
WAIT_TRIES=300
for _ in $(seq "$WAIT_TRIES"); do a0=; IFS= read -r -d '' a0 2>/dev/null < "/proc/$GL/cmdline"; [ "$a0" = make ] && break; sleep 0.1; done
printf '{"pid": %s, "t": 0}' "$GL" > "$(git -C "$C" rev-parse --absolute-git-dir)/gate.lock"
BEFORE=$(git -C "$C" rev-parse HEAD)
land scripts/c.sh; rc=$?
# its `sleep 120` too, which a kill of the shell alone left running for two minutes (451 T115)
pkill -P "$GL" 2>/dev/null; kill "$GL" 2>/dev/null; wait "$GL" 2>/dev/null
ok "a stale patch under a running gate is refused, nothing merged (385 T30)" '[ "$rc" -ne 0 ] && grep "a gate is running in this clone" "$T/out" >/dev/null && [ "$(git -C "$C" rev-parse HEAD)" = "$BEFORE" ]'

echo "3b. a landed test is run, and one needing the tree's unlanded engine work is refused"
setup
mkdir -p "$C/tests"
printf 'import pathlib, sys\nsys.exit(0 if pathlib.Path("l7r/e.py").read_text() == "e = 2\\n" else 1)\n' > "$C/tests/test_e.py"
git -C "$C" add tests; git -C "$C" commit -qm "the engine work's test"
LAND_TOOLING_TEST="python3 " land tests/test_e.py; rc=$?
ok "a test failing without the held engine work is refused" '[ "$rc" -ne 0 ] && grep -q "checks failed" "$T/out" && [ -z "$(on_main tests/test_e.py)" ]'
printf 'import sys\n\nsys.exit(0)\n' > "$C/tests/test_ok.py"; git -C "$C" add tests; git -C "$C" commit -qm "a test standing alone"
LAND_TOOLING_TEST="python3 " land tests/test_ok.py; rc=$?
ok "a test standing alone lands" '[ "$rc" -eq 0 ] && [ -n "$(on_main tests/test_ok.py)" ]'

echo "4. the review ledger lands with the tooling (the push checks the tree's passes against the ledger it lands - 368, 2026-10-11)"
setup
mkdir -p "$C/.tooling/logs/review-ledger"; printf '| row |\n' > "$C/.tooling/logs/review-ledger/2026-10.md"; git -C "$C" add docs; git -C "$C" commit -qm "the checks' rows"
land scripts/a.sh .tooling/logs/review-ledger/2026-10.md; rc=$?
ok "the ledger's rows land beside the guard fix" '[ "$rc" -eq 0 ] && [ "$(on_main .tooling/logs/review-ledger/2026-10.md)" = "| row |" ]'
# GUARD_EDIT_OK: feature 383 (the GM 2026-10-13) - and unnamed: a clone that changed its ledger lands it with any FILES
setup
mkdir -p "$C/.tooling/logs/review-ledger"; printf '| row 2 |\n' > "$C/.tooling/logs/review-ledger/2026-10.md"; git -C "$C" add docs; git -C "$C" commit -qm "the checks' rows"
land scripts/a.sh; rc=$?
ok "the ledger lands unnamed when the tree changed it" '[ "$rc" -eq 0 ] && [ "$(on_main .tooling/logs/review-ledger/2026-10.md)" = "| row 2 |" ]'
ok "...and says so" 'grep -q ".tooling/logs/review-ledger lands too" "$T/out"'

echo "5. the citation-rule inventory's parts land with the tooling (484 T37: the doctrine's rule table sits in research-doctrine/part-<n>.md)"
setup
mkdir -p "$C/docs/guidance/research/research-doctrine"; printf '| 1 | row |\n' > "$C/docs/guidance/research/research-doctrine/part-2.md"; git -C "$C" add docs; git -C "$C" commit -qm "the inventory's row"
land scripts/a.sh docs/guidance/research/research-doctrine/part-2.md; rc=$?
ok "a part of the doctrine lands beside the guard fix" '[ "$rc" -eq 0 ] && [ "$(on_main docs/guidance/research/research-doctrine/part-2.md)" = "| 1 | row |" ]'

echo "6. the push runs with the backup off: the tooling worktree is no session's tree (a stale backup/<clone>-tooling, 2026-10-11)"
# Asserts UNLANDED_WORK_BACKED_UP.off_in_tool_trees.
setup
LAND_TOOLING_PUSH='echo "backup=${SYNC_BACKUP:-on}" >&2; exit 1' land scripts/a.sh; rc=$?
ok "the push saw SYNC_BACKUP=off, and a refusal's reason is shown" '[ "$rc" -ne 0 ] && grep -q "backup=off" "$T/out"'

echo "7. the checks run without the caller's escapes, the push with them (a LEDGER_ROWS_OK waived the suites' refusals, 2026-10-12)"
setup
LEDGER_ROWS_OK="for the push" LAND_TOOLING_CHECKS='[ -z "${LEDGER_ROWS_OK:-}" ]' LAND_TOOLING_PUSH='echo "push=${LEDGER_ROWS_OK:-none}" >&2; exit 1' land scripts/a.sh; rc=$?
ok "the checks saw no escape, the push saw it" '[ "$rc" -ne 0 ] && grep -q "push=for the push" "$T/out"'

echo "8. an unfinished carry-over in the tree lands nothing, and its refusal gives the command (451 T292)"
# Asserts UNFINISHED_CARRY_LANDS_NOTHING.asked_first.
# red first (2026-11-26): without the check, T270's state - a cherry-pick stopped, its code staged - landed scripts/a.sh from HEAD
setup
tip=$(git -C "$C" rev-parse HEAD); git -C "$C" checkout -qb builder HEAD~1; printf 'x\nbuilder\n' > "$C/scripts/b.sh"; printf 'c\n' > "$C/scripts/c.sh"; git -C "$C" add -A; git -C "$C" commit -qm "a builder's"; git -C "$C" checkout -q --detach "$tip"
printf 'x\nmine\n' > "$C/scripts/b.sh"; git -C "$C" commit -qam "the tree's"
git -C "$C" cherry-pick builder >/dev/null 2>&1
land scripts/a.sh; rc=$?
ok "a stopped cherry-pick is refused, nothing landed" '[ "$rc" -eq 2 ] && [ "$(on_main scripts/a.sh)" = "$(printf "one\ntwo")" ]'
ok "...with the command that finishes it" 'grep "unfinished: a cherry-pick is in progress in" "$T/out" | grep "resolve 1 unmerged path(s) (scripts/b.sh)" | grep -e "-c core.editor=true cherry-pick --continue" >/dev/null'
git -C "$C" cherry-pick --abort
land scripts/a.sh; rc=$?
ok "taken back, the tooling lands" '[ "$rc" -eq 0 ] && [ "$(on_main scripts/a.sh)" = "$(printf "one\nTWO")" ]'

echo "5. the paths are the resolver's (feature 463 T071): the log in the common directory, the role tree .worktrees/tooling; only the coordinator's tree lands"
setup
land scripts/a.sh; rc=$?
ok "the coordinator's tree lands its tooling" '[ "$rc" -eq 0 ] && grep -q "landed scripts/a.sh" "$T/out" && [ "$(on_main scripts/a.sh | tail -1)" = "TWO" ] && [ "$(on_main l7r/e.py)" = "e = 1" ]'
ok "the log and the steps are the common directory's" 'grep -q "^land-tooling: step push " "$G/land-tooling.log" && tail -1 "$G/land-tooling-steps.jsonl" | grep "push-exit-0" >/dev/null'
ok "its worktree was the role tree .worktrees/tooling, and is gone" '[ ! -e "$N/.worktrees/tooling" ] && ! git -C "$N" worktree list | grep "/.worktrees/tooling" >/dev/null && ! ls -d "$N/.worktrees/coordinator-tooling" 2>/dev/null'
( cd "$N" && "$LAND" scripts/a.sh ) >"$T/out" 2>&1; rc=$?
ok "the main checkout (the mirror) is refused" '[ "$rc" -ne 0 ] && grep "is not the coordinator.s tree" "$T/out" >/dev/null'
setup
( cd "$N/.worktrees/b1" && "$LAND" scripts/a.sh ) >"$T/out" 2>&1; rc=$?
ok "a builder's tree is refused, naming the coordinator's tree, nothing landed (463 T071)" '[ "$rc" -ne 0 ] && grep "is not the coordinator.s tree ($C)" "$T/out" >/dev/null && [ "$(on_main scripts/a.sh)" = "$(printf "one\ntwo")" ]'

echo
echo "land-tooling: $PASS passed, $FAIL failed"
[ "$FAIL" -eq 0 ]
