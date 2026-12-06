#!/usr/bin/env bash
# Tests for scripts/records-move.sh (feature 475 T04, from 463 T85; built in the new shape by 476 T58): the one-time move of the run
# records into the store under the git common directory, that directory read from `l7r-gate.sh layout common` (463 T073, D2) - the
# checkout's .git, which every tree under .worktrees/ shares - and refused, exit 2, when the resolver gives none.
# Run: tests/hooks/test-records-move.sh   (exit 0 = all green)
#
# NOTHING HERE TOUCHES THE REAL RECORDS: the script runs from a copy in a scratch checkout's tree, whose scripts/gates/l7r-gate.sh is a
# stub answering `layout common` as each case says (a directory under the scratch root), so the store it writes is a scratch one.
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
MOVE="$HERE/../../scripts/records-move.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
unset GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE GIT_COMMON_DIR
export GIT_CONFIG_NOSYSTEM=1

ok() { if eval "$2"; then echo "  ok      $1"; PASS=$((PASS+1)); else echo "  FAIL    $1"; echo "          out: $(cat "$T/out" 2>/dev/null)"; FAIL=$((FAIL+1)); fi; }
g() { git -c user.name=Test -c user.email=test@example.invalid -c init.defaultBranch=main -c commit.gpgsign=false "$@"; }

# a fresh world per case in the new shape: a checkout $N holding the script's copy, the resolver stub and tracked records under
# dev/<log>/ - two in run-log (one in a month folder), one in bypass-log, perf-log and cohort-log each, and each log's CLAUDE.md,
# which is not a record - and its coordinator's tree $R (`$N/.worktrees/coordinator`, a worktree, where the script runs); the store
# is $S, under the common directory $N/.git. The stub's answer is $T/answer (its output) and $T/rc (its exit); each call is logged
# to $T/asked with its working directory.
setup() {
  rm -rf "$T/n" "$T/asked" "$T/answer" "$T/rc"
  N="$T/n"; R="$N/.worktrees/coordinator"; S="$N/.git/l7r-records"; g init -q "$N"
  mkdir -p "$N/scripts/gates" "$N/sub"
  cp "$MOVE" "$N/scripts/records-move.sh"
  cat > "$N/scripts/gates/l7r-gate.sh" <<EOS
#!/bin/sh
echo "\$* pwd=\$(pwd -P)" >> "$T/asked"
[ -f "$T/answer" ] && cat "$T/answer"
exit \$(cat "$T/rc" 2>/dev/null || echo 1)
EOS
  chmod +x "$N/scripts/gates/l7r-gate.sh"
  for log in bypass-log run-log perf-log cohort-log; do
    mkdir -p "$N/dev/$log"; echo "doc" > "$N/dev/$log/CLAUDE.md"; echo "$log one" > "$N/dev/$log/one.jsonl"
  done
  mkdir -p "$N/dev/run-log/2026-11"; echo "run two" > "$N/dev/run-log/2026-11/two.jsonl"
  echo keep > "$N/sub/f"; echo .worktrees/ > "$N/.gitignore"
  g -C "$N" add -A && g -C "$N" commit -qm base
  g -C "$N" worktree add -q --detach "$R"
}
answer() { printf '%s\n' "$1" > "$T/answer"; echo "${2:-0}" > "$T/rc"; }
# run from a subdirectory of a tree (the coordinator's, or the one named): the script finds its tree by git, as `make records-move` runs it
run() { local t=${1:-$R}; (cd "$t/sub" && bash "$t/scripts/records-move.sh") >"$T/out" 2>&1; RC=$?; }
n() { find "$1" -type f 2>/dev/null | wc -l | tr -d ' '; }

echo "case 1: the resolver names the common directory; every tracked record is copied into its store"
setup; answer "$N/.git"; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout common, in the tree" 'grep -Fx "layout common pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "run-log's two records are in the store, the month folder kept" \
   '[ "$(cat "$S/run-log/one.jsonl")" = "run-log one" ] && [ "$(cat "$S/run-log/2026-11/two.jsonl")" = "run two" ]'
ok "bypass-log, perf-log and cohort-log each hold their record" \
   '[ -f "$S/bypass-log/one.jsonl" ] && [ -f "$S/perf-log/one.jsonl" ] && [ -f "$S/cohort-log/one.jsonl" ]'
ok "no CLAUDE.md is copied" '[ -z "$(find "$S" -name CLAUDE.md)" ]'
ok "the counts are said per log: run-log 2 read, 2 copied, 0 already there" \
   'grep -F "records-move: run-log: 2 read (from HEAD and the tree), 2 copied, 0 already in the store - $S/run-log" "$T/out" >/dev/null'
ok "no store under the tree's own git directory" '[ ! -e "$N/.git/worktrees/coordinator/l7r-records" ]'
ok "the tree's dev/ is left as it was" '[ "$(n "$R/dev")" = 9 ] && [ -z "$(g -C "$R" status --porcelain)" ]'

echo "case 2: a second run copies nothing"
run
ok "exit 0" '[ "$RC" = 0 ]'
ok "run-log: 0 copied, 2 already in the store" 'grep -F "run-log: 2 read (from HEAD and the tree), 0 copied, 2 already in the store" "$T/out" >/dev/null'
ok "the store holds the same five records" '[ "$(n "$S")" = 5 ]'

echo "case 3: a run from another tree (a pool tree) finds the same store - nothing copied again"
g -C "$N" worktree add -q --detach "$N/.worktrees/b1"; run "$N/.worktrees/b1"
ok "exit 0" '[ "$RC" = 0 ]'
ok "run-log: 0 copied, 2 already in the store" 'grep -F "run-log: 2 read (from HEAD and the tree), 0 copied, 2 already in the store - $S/run-log" "$T/out" >/dev/null'
ok "the store holds the same five records" '[ "$(n "$S")" = 5 ]'

echo "case 4: a log's directory removed by a later commit - its records read from that commit's parent"
setup; g -C "$R" rm -rq dev/bypass-log && g -C "$R" commit -qm "remove bypass-log"
answer "$N/.git"; run
ok "exit 0" '[ "$RC" = 0 ]'
ok "bypass-log's record is in the store" '[ "$(cat "$S/bypass-log/one.jsonl")" = "bypass-log one" ]'
ok "it says the parent of the removing commit" \
   'grep -E "records-move: bypass-log: 1 read \(from [0-9a-f]+\^ and the tree\), 1 copied" "$T/out" >/dev/null && grep -F "from $(g -C "$R" rev-parse HEAD)^" "$T/out" >/dev/null'

echo "case 5: a record in the working tree, never committed, is copied too; a record already in the store is kept"
setup; answer "$N/.git"
echo "older binary" > "$R/dev/perf-log/untracked.jsonl"
mkdir -p "$S/run-log"; echo "already here" > "$S/run-log/one.jsonl"
run
ok "exit 0" '[ "$RC" = 0 ]'
ok "the working tree's record is in the store" '[ "$(cat "$S/perf-log/untracked.jsonl")" = "older binary" ]'
ok "perf-log: 2 read, 2 copied" 'grep -F "perf-log: 2 read (from HEAD and the tree), 2 copied, 0 already" "$T/out" >/dev/null'
ok "the record already in the store is not overwritten" '[ "$(cat "$S/run-log/one.jsonl")" = "already here" ]'
ok "run-log: 1 copied, 1 already in the store" 'grep -F "run-log: 2 read (from HEAD and the tree), 1 copied, 1 already in the store" "$T/out" >/dev/null'

echo "case 6: the resolver fails (exit 1, no binary) - refused, exit 2, nothing written"
setup; answer "" 1; run
ok "exit 2" '[ "$RC" = 2 ]'
ok "it names the resolver" 'grep -F "records-move: l7r-gate layout common gave no git common directory" "$T/out" >/dev/null'
ok "no store was made" '[ ! -e "$S" ] && [ ! -e "$R/sub/l7r-records" ] && [ ! -e "/l7r-records" ]'

echo "case 7: an empty answer with exit 0 (a binary built before 463 T073) - refused, exit 2"
setup; answer "" 0; run
ok "exit 2" '[ "$RC" = 2 ]'
ok "it names the resolver" 'grep -F "gave no git common directory" "$T/out" >/dev/null'
ok "no store was made" '[ ! -e "$S" ]'

echo "case 8: outside any git checkout - refused, exit 2"
mkdir -p "$T/nogit"; (cd "$T/nogit" && GIT_CEILING_DIRECTORIES="$T" bash "$R/scripts/records-move.sh") >"$T/out" 2>&1; RC=$?
ok "exit 2" '[ "$RC" = 2 ]'
ok "it says so" 'grep -F "records-move: not inside a git checkout" "$T/out" >/dev/null'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
