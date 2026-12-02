#!/usr/bin/env bash
# Tests for scripts/records-move.sh (feature 475 T04, from 463 T85): the one-time move of the run records into the store under the
# git common directory, that directory read from `l7r-gate.sh layout common` (463 T073, D2) in both shapes - a clone's own .git, or
# a shared one elsewhere (the develop branch layout's /diagram/.git) - and refused, exit 2, when the resolver gives none.
# Run: tests/hooks/test-records-move.sh   (exit 0 = all green)
#
# NOTHING HERE TOUCHES THE REAL RECORDS: the script runs from a copy in a scratch repository, whose scripts/gates/l7r-gate.sh is a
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

# a fresh scratch repository $R per case, holding the script's copy, the resolver stub and tracked records under dev/<log>/: two in
# run-log (one in a month folder), one in bypass-log, perf-log and cohort-log each, and each log's CLAUDE.md, which is not a record.
# The stub's answer is $T/answer (its output) and $T/rc (its exit); each call is logged to $T/asked with its working directory.
setup() {
  rm -rf "$T/r" "$T/common" "$T/asked" "$T/answer" "$T/rc"
  R="$T/r"; g init -q "$R"
  mkdir -p "$R/scripts/gates" "$R/sub"
  cp "$MOVE" "$R/scripts/records-move.sh"
  cat > "$R/scripts/gates/l7r-gate.sh" <<EOF
#!/bin/sh
echo "\$* pwd=\$(pwd -P)" >> "$T/asked"
[ -f "$T/answer" ] && cat "$T/answer"
exit \$(cat "$T/rc" 2>/dev/null || echo 1)
EOF
  chmod +x "$R/scripts/gates/l7r-gate.sh"
  for log in bypass-log run-log perf-log cohort-log; do
    mkdir -p "$R/dev/$log"; echo "doc" > "$R/dev/$log/CLAUDE.md"; echo "$log one" > "$R/dev/$log/one.jsonl"
  done
  mkdir -p "$R/dev/run-log/2026-11"; echo "run two" > "$R/dev/run-log/2026-11/two.jsonl"
  echo keep > "$R/sub/f"
  g -C "$R" add -A && g -C "$R" commit -qm base
}
answer() { printf '%s\n' "$1" > "$T/answer"; echo "${2:-0}" > "$T/rc"; }
# run from a subdirectory of the scratch repository: the script finds its tree by git, as `make records-move` runs it
run() { (cd "$R/sub" && bash "$R/scripts/records-move.sh") >"$T/out" 2>&1; RC=$?; }
n() { find "$1" -type f 2>/dev/null | wc -l | tr -d ' '; }

echo "case 1: the clone shape - the resolver names the clone's own .git; every tracked record is copied into its store"
setup; answer "$R/.git"; run; S="$R/.git/l7r-records"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the resolver was asked layout common, in the tree" 'grep -Fx "layout common pwd=$(cd "$R" && pwd -P)" "$T/asked" >/dev/null'
ok "run-log's two records are in the store, the month folder kept" \
   '[ "$(cat "$S/run-log/one.jsonl")" = "run-log one" ] && [ "$(cat "$S/run-log/2026-11/two.jsonl")" = "run two" ]'
ok "bypass-log, perf-log and cohort-log each hold their record" \
   '[ -f "$S/bypass-log/one.jsonl" ] && [ -f "$S/perf-log/one.jsonl" ] && [ -f "$S/cohort-log/one.jsonl" ]'
ok "no CLAUDE.md is copied" '[ -z "$(find "$S" -name CLAUDE.md)" ]'
ok "the counts are said per log: run-log 2 read, 2 copied, 0 already there" \
   'grep -F "records-move: run-log: 2 read (from HEAD and the tree), 2 copied, 0 already in the store - $S/run-log" "$T/out" >/dev/null'
ok "the tree's dev/ is left as it was" '[ "$(n "$R/dev")" = 9 ] && [ -z "$(g -C "$R" status --porcelain)" ]'

echo "case 2: a second run copies nothing"
run
ok "exit 0" '[ "$RC" = 0 ]'
ok "run-log: 0 copied, 2 already in the store" 'grep -F "run-log: 2 read (from HEAD and the tree), 0 copied, 2 already in the store" "$T/out" >/dev/null'
ok "the store holds the same five records" '[ "$(n "$S")" = 5 ]'

echo "case 3: the develop branch layout's shape - a shared common directory outside the tree; the tree's .git is not written"
setup; mkdir -p "$T/common"; answer "$T/common"; run; S="$T/common/l7r-records"
ok "exit 0" '[ "$RC" = 0 ]'
ok "the shared store holds the five records" '[ "$(n "$S")" = 5 ] && [ -f "$S/run-log/2026-11/two.jsonl" ]'
ok "no store under the tree's own .git" '[ ! -e "$R/.git/l7r-records" ]'

echo "case 4: a log's directory removed by a later commit - its records read from that commit's parent"
setup; g -C "$R" rm -rq dev/bypass-log && g -C "$R" commit -qm "remove bypass-log"
answer "$R/.git"; run; S="$R/.git/l7r-records"
ok "exit 0" '[ "$RC" = 0 ]'
ok "bypass-log's record is in the store" '[ "$(cat "$S/bypass-log/one.jsonl")" = "bypass-log one" ]'
ok "it says the parent of the removing commit" \
   'grep -E "records-move: bypass-log: 1 read \(from [0-9a-f]+\^ and the tree\), 1 copied" "$T/out" >/dev/null && grep -F "from $(g -C "$R" rev-parse HEAD)^" "$T/out" >/dev/null'

echo "case 5: a record in the working tree, never committed, is copied too; a record already in the store is kept"
setup; answer "$R/.git"; S="$R/.git/l7r-records"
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
ok "no store was made" '[ ! -e "$R/.git/l7r-records" ] && [ ! -e "$R/sub/l7r-records" ] && [ ! -e "/l7r-records" ]'

echo "case 7: an empty answer with exit 0 (a binary built before 463 T073) - refused, exit 2"
setup; answer "" 0; run
ok "exit 2" '[ "$RC" = 2 ]'
ok "it names the resolver" 'grep -F "gave no git common directory" "$T/out" >/dev/null'
ok "no store was made" '[ ! -e "$R/.git/l7r-records" ]'

echo "case 8: outside any git checkout - refused, exit 2"
mkdir -p "$T/nogit"; (cd "$T/nogit" && GIT_CEILING_DIRECTORIES="$T" bash "$R/scripts/records-move.sh") >"$T/out" 2>&1; RC=$?
ok "exit 2" '[ "$RC" = 2 ]'
ok "it says so" 'grep -F "records-move: not inside a git checkout" "$T/out" >/dev/null'

echo
echo "$PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
