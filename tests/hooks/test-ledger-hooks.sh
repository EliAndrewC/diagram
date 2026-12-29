#!/usr/bin/env bash
# Tests for ledger-hooks.sh (feature 294). Run: tests/hooks/test-ledger-hooks.sh   (exit 0 = all green)
# (GUARD_EDIT_OK: the companion of a NEW guard, feature 294.) Every case drives the REAL hook with a REAL payload over a
# REAL git tree.
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/ledger-hooks.sh"
PASS=0; FAIL=0
LOGROOT=$(mktemp -d); export GUARD_LOG_DIR="$LOGROOT"
FIX=$(mktemp -d)
export KARO_LEDGER_OWED_WAIT_SECS=60  # a commit waits 1 s for the list of what is owed; these cases read its words at that commit, whatever the load
trap 'rm -rf "$LOGROOT" "$FIX"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }

git -C "$FIX" init -q 2>/dev/null
git -C "$FIX" config user.email t@t >/dev/null 2>&1
git -C "$FIX" config user.name t >/dev/null 2>&1
# the lint and the cost run inside the guard and the owed report is the tree's `karo-gate reviews ledger-owed` (feature 449 T83), so the
# fixture carries no tool of its own
mkdir -p "$FIX/.settings" "$FIX/.tooling/logs/review-ledger"
HEAD_TXT='# Ledger

## Review checks, measured (feature 294 on)

| date | check | subject | verdict | finding | class | author missed? | acted on | wall | tokens |
|---|---|---|---|---|---|---|---|---|---|
'
printf '%s' "$HEAD_TXT" > "$FIX/.tooling/logs/review-ledger/2026-10.md"
printf 'x\n' > "$FIX/other.md"
git -C "$FIX" add -A >/dev/null 2>&1
git -C "$FIX" commit -qm base >/dev/null 2>&1

run() {  # run <command> -> output, rc in RC
  OUT=$(jq -nc '{"session_id":"t","tool_name":"Bash","tool_input":{"command":$ARGS.positional[0]}}' --args -- "$1" \
        | ( cd "$FIX" && "$HOOK" pretool 2>&1 )); RC=$?
}

GOOD='| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | 412 s | 3100k in (2900k cached) / 4.2k out |'
SHORT='| 2026-10-02 | glyph-check | privy | PASS | reads | nothing | - | - | ~7 min | lots |'

echo "1. it fires on a staged ledger with a short row, and names the line"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
printf '%s%s\n' "$HEAD_TXT" "$SHORT" > "$FIX/.tooling/logs/review-ledger/2026-10.md"; git -C "$FIX" add .tooling/logs/review-ledger/2026-10.md
run "git commit -m rows"
[ "$RC" -eq 2 ] && ok "a short row blocks the commit" || no "not blocked" "(rc=$RC)"
seen OUT -q "line 7" && ok "...naming the row by line" || no "no line named" "$OUT"
seen OUT -q "make review-cost" && ok "...and the command that fills the cost" || no "no command named"
run "git -C $FIX commit -m rows"
[ "$RC" -eq 2 ] && ok "a commit through git -C is read the same" || no "git -C missed" "(rc=$RC)"
git -C "$FIX" reset -q
run "git commit -am rows"
[ "$RC" -eq 2 ] && ok "commit -am counts the modified ledger as staged" || no "-am missed" "(rc=$RC)"
grep -rq "ledger-row-short" "$LOGROOT" && ok "...recorded under its rule" || no "not recorded"
git -C "$FIX" reset -q
run "git add .tooling/logs/review-ledger/2026-10.md && git commit -m rows"
[ "$RC" -eq 2 ] && ok "an add of the ledger in the commit's own command counts it as staged (352)" || no "add-then-commit missed" "(rc=$RC)"
run "git -C $FIX add .tooling/ && git -C $FIX commit -m rows"
[ "$RC" -eq 2 ] && ok "...and an add of its directory" || no "add of .tooling/ missed" "(rc=$RC)"
run "git add other.md && git commit -m other"
[ "$RC" -eq 0 ] && ok "...but not an add of another file" || no "an add of another file blocked" "(rc=$RC)"

# a month file that is not UTF-8 is refused as unread, naming the file, never as a short row with no row named (S1676)
printf '| caf\351 |\n' > "$FIX/.tooling/logs/review-ledger/2026-10.md"; git -C "$FIX" add .tooling/logs/review-ledger/2026-10.md
run "git commit -m rows"
if [ "$RC" -eq 2 ] && seen OUT -q "could not be read" && seen OUT -q "review-ledger/2026-10.md: " && grep -rq "ledger-unreadable" "$LOGROOT"
then ok "a ledger file that cannot be read blocks the commit, named, under a log rule of its own"; else no "an unread ledger not refused as unread" "(rc=$RC) $OUT"; fi
git -C "$FIX" reset -q

echo "2. it stays quiet on correct work"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
printf '%s%s\n' "$HEAD_TXT" "$GOOD" > "$FIX/.tooling/logs/review-ledger/2026-10.md"; git -C "$FIX" add .tooling/logs/review-ledger/2026-10.md
run "git commit -m rows"
[ "$RC" -eq 0 ] && ok "a full row commits" || no "a full row was blocked" "(rc=$RC) $OUT"
git -C "$FIX" reset -q; printf '%s%s\n' "$HEAD_TXT" "$SHORT" > "$FIX/.tooling/logs/review-ledger/2026-10.md"; printf 'y\n' >> "$FIX/other.md"; git -C "$FIX" add other.md
run "git commit -m other"
[ "$RC" -eq 0 ] && ok "a commit that does not stage the ledger passes" || no "an unstaged ledger blocked" "(rc=$RC)"
run "git status"
[ "$RC" -eq 0 ] && ok "not a commit: passes" || no "git status blocked"
git -C "$FIX" add .tooling/logs/review-ledger/2026-10.md   # the short row STAGED: only an invocation may be refused now
run "grep -n 'git commit' .tooling/logs/review-ledger/2026-10.md"
[ "$RC" -eq 0 ] && ok "a mention of a commit is not one" || no "a mention blocked"
run "echo 'then git commit -m x'"
[ "$RC" -eq 0 ] && ok "a quoted commit is not one either" || no "a quoted mention blocked"

echo "3. the escape"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
git -C "$FIX" add .tooling/logs/review-ledger/2026-10.md
run 'LEDGER_LINT_OK="the row predates its transcript" git commit -m rows'
[ "$RC" -eq 0 ] && ok "the escape with a reason commits" || no "escape refused" "(rc=$RC)"
grep -rq "ledger-lint-ok" "$LOGROOT" && ok "...and is recorded" || no "escape not recorded"

echo "6. a check's pass with no row is REPORTED at any commit, never refused (feature 371)"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.commit_told.
git -C "$FIX" reset -q >/dev/null 2>&1
printf '%s\n' '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse", "agent": "a1", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}' > "$FIX/.git/check-passes.jsonl"
printf 'y\n' > "$FIX/other.md"; git -C "$FIX" add other.md
run 'git commit -m other'
[ "$RC" -eq 0 ] && ok "an unrelated commit is not refused" || no "the report refused a commit" "(rc=$RC) $OUT"
case "$OUT" in *"ledger-owed: 1 check pass"*'`make ledger-owed` lists them'*) ok "...and gives the count and the command that lists them" ;; *) no "no report" "$OUT" ;; esac
# Asserts CHECK_PASS_OWES_LEDGER_ROW.notice_once_unchanged.
run 'git commit -m other'
[ -z "$OUT" ] && ok "...once a session while it is unchanged (S139)" || no "the same count was said twice" "$OUT"
# 451 T170, S139: many owed passes are one line, their count and the commands - one commit's notice had been 7,547 characters
for i in $(seq 2 23); do printf '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse-%s", "agent": "a%s", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}\n' "$i" "$i"; done >> "$FIX/.git/check-passes.jsonl"
run 'git commit -m other'
case "$OUT" in *"ledger-owed: 23 check pass"*'`make ledger-owed` lists them'*) ok "...23 owed, a changed count: said again" ;; *) no "23 owed not summarized" "$OUT" ;; esac
case "$OUT" in *"copse"*) no "a row was printed" "$OUT" ;; *) ok "...and no row" ;; esac
[ "${#OUT}" -lt 400 ] && ok "...in under 400 characters" || no "23 owed took ${#OUT} characters" "$OUT"
head -1 "$FIX/.git/check-passes.jsonl" > "$FIX/.git/check-passes.jsonl.1" && mv "$FIX/.git/check-passes.jsonl.1" "$FIX/.git/check-passes.jsonl"
printf '%s%s\n' "$HEAD_TXT" '| 2026-10-10 | glyph-check | copse | PASS | caught nothing | nothing | - | nothing | 80 s | 244k in (199k cached) / 7.8k out |' > "$FIX/.tooling/logs/review-ledger/2026-10.md"
run 'git commit -m other'
case "$OUT" in *"ledger-owed"*) no "a pass with its row is still reported" "$OUT" ;; *) ok "a pass with its row is not reported" ;; esac
rm -f "$FIX/.git/check-passes.jsonl"

echo "7. a command that appends its rows and commits is judged on the ledger it will commit (374, 2026-10-12)"
# Asserts CHECK_PASS_OWES_LEDGER_ROW.row_complete.
# Asserts CHECK_PASS_OWES_LEDGER_ROW.commit_told.
printf '%s' "$HEAD_TXT" > "$FIX/.tooling/logs/review-ledger/2026-10.md"
printf '%s\n' '{"date": "2026-10-10", "check": "glyph-check", "subject": "copse", "agent": "a1", "wall": "80 s", "tokens": "244k in (199k cached) / 7.8k out"}' > "$FIX/.git/check-passes.jsonl"
ROW='| 2026-10-10 | glyph-check | copse | PASS | caught nothing | nothing | - | nothing | 80 s | 244k in (199k cached) / 7.8k out |'
run "make append FILE=docs/records/review-ledger.md LINE=\"$ROW\" && git add .tooling && git commit -m row"
case "$OUT" in *"ledger-owed"*) no "the row the command appends was reported owed" "$OUT" ;; *) ok "the pass whose row the same command appends is not reported" ;; esac
[ "$RC" -eq 0 ] && ok "...and a whole appended row commits" || no "a whole appended row was refused" "(rc=$RC) $OUT"
run "make append FILE=docs/records/review-ledger.md LINE=\"$SHORT\" && git add .tooling && git commit -m row"
[ "$RC" -eq 2 ] && ok "a short row the command appends is linted before it lands" || no "an appended short row passed" "(rc=$RC)"
rm -f "$FIX/.git/check-passes.jsonl"

echo
echo "passed $PASS, failed $FAIL"
[ "$FAIL" -eq 0 ]
