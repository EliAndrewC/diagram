#!/usr/bin/env bash
# Tests for scripts/state-sync.sh (`make state-push`, `make state-restore`, feature 451 T258): a checkout's check answers
# (<common .git>/record-checks) and event logs (<common .git>/l7r-events) committed into a bare mirror under the common .git and pushed
# to the tooling-state repository on the branch named for its coordinator's tree, the logs as fixed-size segments so an append
# changes one small file; a restore merging both back - an answer by its record's utc (`l7r-gate record merge-answers`), a log by
# the lines it lacks - and never overwriting a newer local answer; a failed push said in one line, logged, and exiting 0 so no
# landing is refused.
# Run: tests/hooks/test-state-sync.sh   (exit 0 = all green)
#
# THE REMOTE IS A LOCAL BARE FIXTURE, ALWAYS (STATE_REMOTE), and git is held to the file transport (GIT_ALLOW_PROTOCOL=file), so no
# case can reach the real repository; every answer and log line here is made up. The gate is the repository's own (merge-answers).
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
REPO="$(cd "$HERE/../.." && pwd)"
SYNC="$REPO/scripts/state-sync.sh"
PASS=0; FAIL=0
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
ok() { echo "  ok      $1"; PASS=$((PASS+1)); }
no() { echo "  FAIL    $1 ${2:-}"; FAIL=$((FAIL+1)); }
seen() { local text=$1; shift; grep -q "$@" <<< "$text"; }  # a here-string, never a pipe under pipefail (451 T253)
export GIT_ALLOW_PROTOCOL=file GIT_TERMINAL_PROMPT=0
unset GITHUB_TOKEN GIT_DIR GIT_WORK_TREE GIT_INDEX_FILE
export STATE_REMOTE="$T/remote.git" STATE_SEGMENT=200
git init -q --bare "$STATE_REMOTE"
rgit() { git --git-dir="$STATE_REMOTE" "$@"; }

clone() { # <dir>: a fixture checkout with one commit, its state's directories under its .git
  mkdir -p "$1" && git -C "$1" init -q && git -C "$1" -c user.name=t -c user.email=t@t commit -q --allow-empty -m init
  mkdir -p "$1/.git/record-checks" "$1/.git/l7r-events"
}
# EVERY WORLD IS THE DEVELOP BRANCH LAYOUT (476 T61, step 11 unit R-X2): a main checkout holding the common directory, its trees under
# .worktrees/, the registry naming the coordinator's (463 plan D3) - so its state is <checkout>/.git's and its branch `coordinator`
CO=.worktrees/coordinator
world() { # <checkout>: the new shape's fixture, a coordinator's tree and a builder's; no origin
  clone "$1" && git -C "$1" worktree add -q --detach "$1/$CO" && git -C "$1" worktree add -q --detach "$1/.worktrees/b1"
  printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$1/$CO" > "$1/.git/builder-pool.json"
}
layout_repo() { world "$1" && git -C "$1" remote add origin https://github.com/EliAndrewC/diagram; }  # <checkout>: GitHub main's
answer() { # <clone> <unit> <utc> <fingerprint> <result>
  printf '{\n  "answered": [\n    "%s"\n  ],\n  "fingerprint": "%s",\n  "result": "%s",\n  "utc": "%s"\n}\n' "$4" "$4" "$5" "$3" > "$1/.git/record-checks/$2.json"
}
lines() { # <clone> <log> <first> <last>: made-up event lines, 40 bytes each
  local i; for i in $(seq "$3" "$4"); do printf '{"t": %04d, "ev": "made-up-line-%04d"}\n' "$i" "$i" >> "$1/.git/l7r-events/$2"; done
}
run() { ( cd "$1" && shift && bash "$SYNC" "$@" ) 2>&1; }
# A BACKGROUND RUN IS WAITED FOR BY ITS CONDITION, NEVER BY A COUNT OF SLEEPS (feature 451 T314): a detached push or a fresh clone's
# restore ends when the machine lets it, and a wait of 100 short sleeps (about 11 s) ran out under a landing gate's load (2026-11-26
# 18:27 UTC, the suite 94.7 s where it takes 4 to 6 s alone), silently, so the case after it went red on good work. The wait ends the
# moment the condition holds; WAIT seconds is only how long a run that never ends is given, a GUESS knob (STATE_SYNC_WAIT): 120 s is
# about 11 times the bound that ran out and 300 times the slowest background run alone (0.4 s). Past it the wait itself is a FAIL
# that says what it waited for, so a wait that ran out never ends green.
WAIT=${STATE_SYNC_WAIT:-120}
await() { # <what it waits for> <condition...>: 0 once the condition holds; past WAIT seconds a FAIL naming what never came, and 1
  local what=$1 end=$((SECONDS + WAIT)); shift
  until "$@"; do
    [ "$SECONDS" -lt "$end" ] || { no "waited $WAIT s for $what, which never came"; return 1; }
    sleep 0.1
  done
}
# THE LOCK IS PROBED LAST, after the sign that the run has taken and used it: the probe holds the lock for an instant, and a detached
# push that met it there would be skipped by its own `flock -n`, logging nothing - the wait would then never end (T314).
idle() { flock -n "$1/.git/tooling-state.lock" true 2>/dev/null; }  # <clone>: no run holds its lock
failed_twice() { [ "$(grep -c '"outcome": "failed' "$A/.git/tooling-state.log")" -ge 2 ] && idle "$A"; }
carried() { seen "$(rgit show 'coordinator:record-checks/record-format%3A0007.json' 2>&1)" '"fa"'; }
restored() { [ -f "$F/.git/record-checks/source-reader%3A0004.json" ] && idle "$F"; }

A="$T/a/diagram"; layout_repo "$A"
answer "$A" "quote-check%3A0001" 2026-11-20T00:00:00Z f1 PASS
answer "$A" "intro-check%3A0002" 2026-11-20T00:00:00Z f2 FAIL
lines "$A" 451-x.jsonl 1 12
echo half > "$A/.git/record-checks/quote-check%3A0001.json.tmp"
echo half > "$A/.git/l7r-events/451-x.jsonl.tmp"

echo "1. a push commits the answers and the logs to the branch named for the coordinator's tree"
# Asserts SECRET_NEVER_COMMITTED.token_through_environment.
OUT=$(run "$A/$CO" push); RC=$?
[ "$RC" = 0 ] && seen "$OUT" 'state-push: pushed' && ok "the push says pushed, exit 0" || no "the push says pushed" "rc=$RC $OUT"
[ "$(rgit show 'coordinator:record-checks/quote-check%3A0001.json' 2>/dev/null)" = "$(cat "$A/.git/record-checks/quote-check%3A0001.json")" ] && ok "an answer is on the branch coordinator as written" || no "an answer is on the branch coordinator"
TREE=$(rgit ls-tree -r --name-only coordinator 2>/dev/null)
N=$(grep -c '^l7r-events/451-x.jsonl/' <<< "$TREE")
[ "$N" = 3 ] && ok "a 480-byte log is 3 segments of at most 200 bytes" || no "the log is segmented" "$N: $TREE"
[ "$(for s in $(grep '^l7r-events/451-x.jsonl/' <<< "$TREE"); do rgit show "coordinator:$s"; done)" = "$(cat "$A/.git/l7r-events/451-x.jsonl")" ] && ok "the segments in order are the log" || no "the segments in order are the log"
seen "$TREE" '\.tmp' && no "a half-written .tmp file was pushed" "$TREE" || ok "no .tmp file is pushed"
[ -d "$A/.git/tooling-state.git" ] && ! grep -q 'x-access-token\|token' "$A/.git/tooling-state.git/config" && ok "the mirror is under the common .git, no credential in its config" || no "the mirror's config"
seen "$(tail -1 "$A/.git/tooling-state.log")" '"action": "push".*"outcome": "pushed' && ok "the run is logged" || no "the run is logged" "$(tail -1 "$A/.git/tooling-state.log" 2>&1)"
seen "$(tail -1 "$A/.git/tooling-state.log")" '"tree": "coordinator", "branch": "coordinator"' && ! seen "$(tail -1 "$A/.git/tooling-state.log")" '"clone"' && ok "the log line names the coordinator's tree, no clone field (476 T90)" || no "the log line names the coordinator's tree" "$(tail -1 "$A/.git/tooling-state.log" 2>&1)"
seen "$(run "$A/$CO" 2>&1)" 'restore \[--if-fresh\] \[<branch>\]' && ok "the usage names a branch, not a clone (476 T90)" || no "the usage names a branch" "$(run "$A/$CO" 2>&1)"
[ -e "$A/.git/tooling-state.stage" ] && no "the staging copy is left on disk" || ok "the staging copy is removed"

echo "2. nothing changed: nothing pushed"
TIP=$(rgit rev-parse coordinator)
OUT=$(run "$A/$CO" push)
seen "$OUT" 'state-push: unchanged' && [ "$(rgit rev-parse coordinator)" = "$TIP" ] && ok "an unchanged state pushes nothing" || no "an unchanged state pushes nothing" "$OUT"

echo "3. an append changes the last segment only"
FIRST=$(rgit rev-parse 'coordinator:l7r-events/451-x.jsonl/0000')
lines "$A" 451-x.jsonl 13 14
answer "$A" "intro-check%3A0002" 2026-11-21T00:00:00Z f3 PASS
OUT=$(run "$A/$CO" push)
[ "$(rgit rev-parse 'coordinator:l7r-events/451-x.jsonl/0000')" = "$FIRST" ] && [ "$(rgit diff --name-only "$TIP" coordinator | tr '\n' ' ')" = 'l7r-events/451-x.jsonl/0002 record-checks/intro-check%3A0002.json ' ] && ok "the push carries the last segment and the changed answer" || no "the push carries the last segment and the changed answer" "$(rgit diff --name-only "$TIP" coordinator)"
rgit merge-base --is-ancestor "$TIP" coordinator && ok "the branch moved forward, its history kept" || no "the branch moved forward"

echo "4. a lost container's replacement: the same coordinator's tree name, restored"
B="$T/b/diagram"; layout_repo "$B"
OUT=$(run "$B/$CO" restore); RC=$?
[ "$RC" = 0 ] && seen "$OUT" 'state-restore: .*2 answers' && ok "the restore says what it brought" || no "the restore says what it brought" "rc=$RC $OUT"
cmp -s "$A/.git/l7r-events/451-x.jsonl" "$B/.git/l7r-events/451-x.jsonl" && ok "the log is back, whole" || no "the log is back"
seen "$OUT" 'No such file' && no "a log the store lacked printed the shell's redirect error (463 T98)" "$OUT" || ok "a log the store lacks is restored without a stray 'No such file or directory' (463 T98)"
cmp -s "$A/.git/record-checks/intro-check%3A0002.json" "$B/.git/record-checks/intro-check%3A0002.json" && ok "the answers are back" || no "the answers are back"

echo "5. a restore never overwrites what is newer here"
answer "$B" "quote-check%3A0001" 2026-11-25T00:00:00Z f9 FAIL    # newer here than the pushed record
answer "$B" "intro-check%3A0002" 2026-11-01T00:00:00Z f0 FAIL    # older here
answer "$B" "modal-form%3A0003" 2026-11-25T00:00:00Z f5 PASS     # only here
lines "$B" 451-x.jsonl 15 15                                      # a line only here
sed -i '3d' "$B/.git/l7r-events/451-x.jsonl"                      # and a pushed line this log lacks
lines "$B" 449-y.jsonl 1 2                                        # a log only here
OUT=$(run "$B/$CO" restore)
Q=$(cat "$B/.git/record-checks/quote-check%3A0001.json")
seen "$Q" '"result": "FAIL"' && seen "$Q" '"utc": "2026-11-25' && seen "$Q" '"f1"' && seen "$Q" '"f9"' && ok "the newer local record stands, with every fingerprint either answered" || no "the newer local record stands" "$Q"
I=$(cat "$B/.git/record-checks/intro-check%3A0002.json")
seen "$I" '"result": "PASS"' && seen "$I" '"utc": "2026-11-21' && ok "an older local record takes the pushed one" || no "an older local record takes the pushed one" "$I"
[ -f "$B/.git/record-checks/modal-form%3A0003.json" ] && [ -f "$B/.git/l7r-events/449-y.jsonl" ] && ok "what is only here stays" || no "what is only here stays"
L="$B/.git/l7r-events/451-x.jsonl"
[ "$(wc -l < "$L")" = 15 ] && [ "$(sort "$L" | uniq -d | wc -l)" = 0 ] && grep -q 'made-up-line-0003' "$L" && grep -q 'made-up-line-0015' "$L" && ok "the log gains the line it lacked, keeps its own, repeats none" || no "the log merges by line" "$(wc -l < "$L")"
BEFORE=$(cat "$L" "$B"/.git/record-checks/*.json | sha256sum)
run "$B/$CO" restore >/dev/null
[ "$(cat "$L" "$B"/.git/record-checks/*.json | sha256sum)" = "$BEFORE" ] && ok "a second restore changes nothing" || no "a second restore changes nothing"

echo "6. the replacement's first push is a fast-forward of the lost container's branch"
TIP=$(rgit rev-parse coordinator)
OUT=$(run "$B/$CO" push)
seen "$OUT" 'state-push: pushed' && rgit merge-base --is-ancestor "$TIP" coordinator && ok "pushed on top of the old history, no force" || no "pushed on top of the old history" "$OUT"
seen "$(rgit show 'coordinator:record-checks/modal-form%3A0003.json' 2>&1)" '"f5"' && ok "its new answer is on the branch" || no "its new answer is on the branch"

echo "7. two containers on one branch: the later push merges the other's state first"
answer "$A" "source-reader%3A0004" 2026-11-26T00:00:00Z f6 PASS
lines "$A" 451-x.jsonl 16 16
TIP=$(rgit rev-parse coordinator)
OUT=$(run "$A/$CO" push)
seen "$OUT" 'state-push: pushed' && rgit merge-base --is-ancestor "$TIP" coordinator && ok "a push the remote refused is merged and pushed, nothing forced" || no "a refused push is merged and pushed" "$OUT"
[ -f "$A/.git/record-checks/modal-form%3A0003.json" ] && seen "$(rgit show 'coordinator:record-checks/source-reader%3A0004.json' 2>&1)" '"f6"' && seen "$(rgit show 'coordinator:record-checks/modal-form%3A0003.json' 2>&1)" '"f5"' && ok "both containers' answers are on the branch and here" || no "both containers' answers are kept"

echo "8. a fresh checkout's first push restores first, so it removes nothing from its branch"
C2="$T/c/diagram"; layout_repo "$C2"
answer "$C2" "glyph-check%3A0005" 2026-11-26T00:00:00Z f7 PASS
OUT=$(run "$C2/$CO" push)
seen "$(rgit ls-tree -r --name-only coordinator)" 'source-reader%3A0004' && seen "$(rgit ls-tree -r --name-only coordinator)" 'glyph-check%3A0005' && [ -f "$C2/.git/record-checks/source-reader%3A0004.json" ] && ok "the branch keeps every answer and the checkout has them" || no "a fresh checkout's push keeps the branch's answers" "$OUT"

echo "9. another branch's state, by name (an old clone's, kept on the remote since the cutover); a repository with no branch coordinator"
R9="$T/remote9.git"; git init -q --bare "$R9" && git --git-dir="$R9" fetch -q "$STATE_REMOTE" refs/heads/coordinator:refs/heads/diagram-backlog
D="$T/d/diagram"; layout_repo "$D"
OUT=$(STATE_REMOTE=$R9 run "$D/$CO" restore); RC=$?
[ "$RC" = 0 ] && seen "$OUT" 'holds no branch coordinator' && ok "no branch for this checkout: said, exit 0" || no "no branch for this checkout" "rc=$RC $OUT"
seen "$OUT" 'it holds: diagram-backlog' && seen "$OUT" 'make state-restore FROM=diagram-backlog' && ok "and it lists the branches the repository holds, with the FROM= form (474 T10)" || no "the no-branch message lists the branches and the FROM= form" "$OUT"
OUT=$(STATE_REMOTE=$R9 run "$D/$CO" restore diagram-backlog)
[ -f "$D/.git/record-checks/source-reader%3A0004.json" ] && [ -f "$D/.git/l7r-events/451-x.jsonl" ] && ok "restore <branch> brings that branch's state" || no "restore <branch> brings that branch's state" "$OUT"
OUT=$(STATE_REMOTE=$R9 run "$D/$CO" push)
[ "$(git --git-dir="$R9" rev-parse -q --verify coordinator)" ] && ok "and this checkout pushes to its own branch, coordinator" || no "this checkout pushes to its own branch" "$OUT"

echo "10. a failed push refuses nothing: one line, logged, exit 0"
answer "$A" "record-format%3A0007" 2026-11-26T00:00:00Z fa PASS
OUT=$(STATE_REMOTE="$T/gone.git" run "$A/$CO" push); RC=$?
[ "$RC" = 0 ] && [ "$(grep -c . <<< "$OUT")" = 1 ] && seen "$OUT" 'state-push: FAILED' && ok "a push that cannot reach its remote exits 0 with one line" || no "a failed push exits 0 with one line" "rc=$RC $OUT"
seen "$(tail -1 "$A/.git/tooling-state.log")" '"outcome": "failed' && ok "the failure is logged" || no "the failure is logged"
OUT=$(STATE_REMOTE="$T/gone.git" run "$A/$CO" push --detach); RC=$?
[ "$RC" = 0 ] && seen "$OUT" 'the last push FAILED' && seen "$OUT" 'in the background' && ok "a detached push returns at once and says the last one failed" || no "a detached push says the last failure" "rc=$RC $OUT"
await "the failed detached push to log its failure and free the lock" failed_twice  # or the next push is skipped by the lock
OUT=$(run "$A/$CO" push --detach)
await "the next detached push to put record-format%3A0007 on the branch coordinator" carried
carried && ok "the next detached push carries what the failed one could not" || no "the next detached push carries it" "$OUT"
OUT=$(STATE_REMOTE="$T/gone.git" run "$D/$CO" restore); RC=$?
[ "$RC" = 1 ] && seen "$OUT" 'state-restore: FAILED' && ok "a restore that cannot reach its remote says so, exit 1" || no "a failed restore says so" "rc=$RC $OUT"

echo "11. no remote named and the checkout is not GitHub main's: nothing is contacted"
E="$T/e/diagram"; world "$E"
OUT=$(unset STATE_REMOTE; run "$E/$CO" push); RC=$?
[ "$RC" = 0 ] && seen "$OUT" 'skipped' && [ ! -e "$E/.git/tooling-state.git" ] && ok "a push from a checkout of anything else is skipped" || no "a push from a checkout of anything else is skipped" "rc=$RC $OUT"
OUT=$(unset STATE_REMOTE; run "$E/$CO" restore --if-fresh); RC=$?
[ "$RC" = 0 ] && [ ! -e "$E/.git/tooling-state.git" ] && ok "and so is a restore" || no "a restore is skipped" "rc=$RC $OUT"

echo "12. sync-in's setup: a fresh checkout restores once, in the background"
F="$T/f/diagram"; layout_repo "$F"
OUT=$(run "$F/$CO" restore --if-fresh); RC=$?
await "the background restore to bring source-reader%3A0004 and free the lock" restored
[ "$RC" = 0 ] && [ -f "$F/.git/record-checks/source-reader%3A0004.json" ] && ok "a checkout with no mirror restores its branch" || no "a checkout with no mirror restores" "rc=$RC $OUT"
N=$(grep -c . "$F/.git/tooling-state.log")
OUT=$(run "$F/$CO" restore --if-fresh)
[ -z "$OUT" ] && [ "$(grep -c . "$F/.git/tooling-state.log")" = "$N" ] && ok "a checkout that has its mirror does not restore again" || no "a second --if-fresh does nothing" "$OUT"

echo "13. a log file past the segment size's ceiling for one file is never one blob"
BIG=$(rgit ls-tree -r -l coordinator | awk '$4 > 200 && $5 ~ /^l7r-events/' | wc -l)
[ "$BIG" = 0 ] && ok "no log segment on the branch is over the segment size" || no "a log segment is over the segment size" "$BIG"

echo "14. the landings run it, and their exit is their own"
MK=$(makefile_text "$REPO")
seen "$(grep -A8 '^land:  ' <<< "$MK")" 'state-sync.sh" push --detach' && seen "$(grep -A3 '^land-tooling:' <<< "$MK")" 'state-sync.sh" push --detach' && ok "make land and make land-tooling push the state after their own push" || no "make land and make land-tooling push the state"
seen "$(grep -A3 '^state-restore:' <<< "$MK")" 'state-sync.sh" restore' && ok "make state-restore restores" || no "make state-restore restores"
seen "$(cat "$REPO/scripts/sync-with-main.sh")" 'state-sync.sh" restore --if-fresh' && ok "sync-in restores a fresh clone" || no "sync-in restores a fresh clone"

echo "15. a wait on a background run ends on its condition, and one that never comes says what it waited for"
echo x > "$T/late"; ( sleep 0.3; rm "$T/late" ) &
OUT=$(await "the file to go" test ! -e "$T/late"); RC=$?
[ "$RC" = 0 ] && [ -z "$OUT" ] && [ ! -e "$T/late" ] && ok "a condition that comes late is waited for, nothing said" || no "a late condition is waited for" "rc=$RC $OUT"
OUT=$(WAIT=0 await "a file nobody writes" test -e "$T/never"); RC=$?
[ "$RC" = 1 ] && seen "$OUT" 'FAIL    waited 0 s for a file nobody writes, which never came' && ok "a condition that never comes ends the wait as a FAIL, saying what it waited for" || no "a wait that runs out says what it waited for" "rc=$RC $OUT"

echo "16. the run records (<common .git>/l7r-records, 462 T595) are pushed and restored, a file the local store lacks added"
R="$T/r/diagram"; layout_repo "$R"
mkdir -p "$R/.git/l7r-records/run-log/2026-11" "$R/.git/l7r-records/bypass-log/2026-11"
echo '{"target": "done"}' > "$R/.git/l7r-records/run-log/2026-11/a.json"
echo '{"why": "pushed"}' > "$R/.git/l7r-records/bypass-log/2026-11/b.json"
echo half > "$R/.git/l7r-records/run-log/2026-11/c.json.tmp"
OUT=$(run "$R/$CO" push)
TREE=$(rgit ls-tree -r --name-only coordinator 2>/dev/null)
seen "$TREE" '^l7r-records/run-log/2026-11/a.json$' && seen "$TREE" '^l7r-records/bypass-log/2026-11/b.json$' && ok "a push carries every record, in its month folder" || no "a push carries the records" "$OUT $TREE"
seen "$TREE" 'c.json.tmp' && no "a half-written record was pushed" || ok "no half-written record is pushed"
R2="$T/s/diagram"; layout_repo "$R2"
mkdir -p "$R2/.git/l7r-records/bypass-log/2026-11" "$R2/.git/l7r-records/perf-log"
echo '{"why": "kept here"}' > "$R2/.git/l7r-records/bypass-log/2026-11/b.json"   # the same name, other bytes: kept
echo 'only here' > "$R2/.git/l7r-records/perf-log/p.txt"
OUT=$(run "$R2/$CO" restore); RC=$?
[ "$RC" = 0 ] && seen "$OUT" '1 record' && cmp -s "$R/.git/l7r-records/run-log/2026-11/a.json" "$R2/.git/l7r-records/run-log/2026-11/a.json" && ok "a restore adds the record the store lacks, and says how many" || no "a restore adds the missing record" "rc=$RC $OUT"
seen "$(cat "$R2/.git/l7r-records/bypass-log/2026-11/b.json")" 'kept here' && [ -f "$R2/.git/l7r-records/perf-log/p.txt" ] && ok "a record already here is never overwritten, and none is removed" || no "the local records stand"
OUT=$(run "$R2/$CO" restore)
seen "$OUT" '0 records' && ok "a second restore adds nothing" || no "a second restore adds nothing" "$OUT"

echo "17. the develop branch layout (463 T072, plan D2; T87): the common directory the resolver names, the branch the coordinator's, /diagram's config untouched"
N="$T/n/diagram"; layout_repo "$N"
[ "$(cd "$N/.worktrees/b1" && "$REPO/scripts/gates/l7r-gate.sh" layout shape 2>&1)" = layout ] && ok "the fixture is the new shape (the resolver says layout)" || no "the fixture is the new shape"
CFG=$(cat "$N/.git/config")
answer "$N" "quote-check%3A0011" 2026-12-01T00:00:00Z fb PASS
lines "$N" 463-z.jsonl 1 2
OUT=$(run "$N/.worktrees/b1" push)
seen "$(rgit show 'coordinator:record-checks/quote-check%3A0011.json' 2>&1)" '"fb"' && seen "$(rgit ls-tree -r --name-only coordinator 2>&1)" '^l7r-events/463-z.jsonl/' && ok "a builder's tree pushes the common directory's state, on the branch coordinator (the coordinator's role)" || no "a builder's tree pushes /diagram/.git's state on the branch coordinator" "$OUT"
answer "$N" "intro-check%3A0012" 2026-12-01T00:00:00Z fc PASS
OUT=$(run "$N/.worktrees/coordinator" push)
seen "$(rgit show 'coordinator:record-checks/intro-check%3A0012.json' 2>&1)" '"fc"' && ! rgit rev-parse -q --verify diagram >/dev/null && ! rgit rev-parse -q --verify b1 >/dev/null && ok "the coordinator's tree pushes the same branch; no branch is named for the checkout (diagram, a forbidden session name) or a builder's tree" || no "the coordinator's tree pushes the branch coordinator, and no branch diagram or b1" "$OUT"
[ -d "$N/.git/tooling-state.git" ] && [ ! -e "$N/.worktrees/coordinator/tooling-state.git" ] && ok "the mirror is under /diagram/.git" || no "the mirror is under /diagram/.git"
[ "$(cat "$N/.git/config")" = "$CFG" ] && ! ls "$N"/.git/config.worktree "$N"/.git/worktrees/*/config.worktree >/dev/null 2>&1 && ok "/diagram's config, its origin among it, is unchanged and no tree's config is written" || no "the pushes changed a config" "$(cat "$N/.git/config")"
N2="$T/n2/diagram"; layout_repo "$N2"
OUT=$(run "$N2/.worktrees/coordinator" restore)
[ -f "$N2/.git/record-checks/quote-check%3A0011.json" ] && [ -f "$N2/.git/l7r-events/463-z.jsonl" ] && ok "a restore from the coordinator's tree, with no name, reads the branch coordinator into /diagram/.git" || no "a restore lands in /diagram/.git from the branch coordinator" "$OUT"
grep -q 'gates/l7r-gate.sh" layout common' "$SYNC" && ! grep -q 'rev-parse.*--git-common-dir' "$SYNC" && ok "the common directory is the resolver's, asked, never derived" || no "state-sync derives the common directory itself"
# shellcheck disable=SC2016  # the script's own text, matched literally
grep -q 'basename "$("$HERE/gates/l7r-gate.sh" layout coordinator' "$SYNC" && ok "the branch is the resolver's coordinator tree's name, asked, never built" || no "state-sync names its branch some other way than layout coordinator's basename"

echo "18. the cutover's carry (463 T87, migration.md step 8): the old clone's branch carried onto coordinator, its history kept, never rewritten"
# the old clone's branch as the old shape left it: its mirror's commit of its answers, on the remote under the clone's name (a
# fixture - no world of the old shape is run)
O="$T/o"; mkdir -p "$O/.git/record-checks" && answer "$O" "quote-check%3A0021" 2026-11-30T00:00:00Z fo PASS
og() { git --git-dir="$O/tooling-state.git" --work-tree="$O/.git" -c user.name=t -c user.email=t@t "$@"; }
git init -q --bare "$O/tooling-state.git" && og add -A -- record-checks && og update-ref refs/heads/diagram-backlog "$(og commit-tree "$(og write-tree)" -m 'diagram-backlog: the tooling state')" && og push -q "$STATE_REMOTE" diagram-backlog
OLD=$(rgit rev-parse -q --verify diagram-backlog)
[ -n "$OLD" ] && ok "the old clone's branch, diagram-backlog, stands on the remote" || no "the fixture's branch diagram-backlog"
# step 8: the clone's git directory moves into the main checkout's, its mirror among it, and the new shape's registry is written
M8="$T/m8/diagram"; layout_repo "$M8"
cp -a "$O/tooling-state.git" "$M8/.git/tooling-state.git" && cp -a "$O/.git/record-checks/." "$M8/.git/record-checks/"
# the carry, as migration.md's step 8 writes it: the old branch's tip becomes coordinator's start, refused where coordinator stands
git --git-dir="$M8/.git/tooling-state.git" branch coordinator diagram-backlog >/dev/null 2>&1 && ok "the carry makes coordinator at the old branch's tip" || no "the carry's git branch"
answer "$M8" "intro-check%3A0022" 2026-12-01T00:00:00Z fn PASS
OUT=$(run "$M8/.worktrees/coordinator" push)
rgit merge-base --is-ancestor "$OLD" coordinator 2>/dev/null && seen "$(rgit show 'coordinator:record-checks/intro-check%3A0022.json' 2>&1)" '"fn"' && ok "the first push in the new layout carries the old branch's history under coordinator, the new answer on top" || no "coordinator holds the old branch's history and the new answer" "$OUT"
[ "$(rgit rev-parse -q --verify diagram-backlog)" = "$OLD" ] && ok "the old branch is left as it stood, readable by restore diagram-backlog" || no "the old branch moved"

echo "19. the askpass helper finds the credential file through the layout (463 T86)"
# Asserts SECRET_NEVER_COMMITTED.token_through_environment.
# THE ASKPASS HELPER FINDS THE CREDENTIAL FILE THROUGH THE LAYOUT (feature 463 T86): with no token in the environment, git's askpass
# (scripts/git-askpass-token.sh, the helper this script and sync-with-main.sh hand git) answers from the github-credentials store of
# the tree's own git directory, else of the common one `l7r-gate.sh layout common` names - /diagram/.git in the new layout, where a
# worktree's own git directory holds none. Every credential here is a made-up dummy; the real file is never read.
ASK="$REPO/scripts/git-askpass-token.sh"
K="$T/askpass"; mkdir -p "$K" && git -C "$K" init -q main && git -C "$K/main" -c user.name=t -c user.email=t@t commit -q --allow-empty -m init
git -C "$K/main" worktree add -q "$K/wt" 2>/dev/null
ask() { ( cd "$1" && unset GITHUB_TOKEN && bash "$ASK" "$2" ) 2>/dev/null; }  # <tree> <git's prompt>: the answer on stdout
OUT=$(cd "$K/wt" && GITHUB_TOKEN=dummy-env-token bash "$ASK" "Password for 'https://x-access-token@github.com': " 2>&1)
[ "$OUT" = dummy-env-token ] && ok "askpass: a token in the environment answers, as before" || no "askpass answers the environment's token" "$OUT"
ask "$K/wt" "Password: " > /dev/null; RC=$?
[ "$RC" != 0 ] && [ -z "$(ask "$K/wt" "Password: ")" ] && ok "askpass: no token and no credential file - it fails, answering nothing" || no "askpass with nothing to answer fails" "rc=$RC"
( umask 077; printf 'https://dummy-user:dummy%%2Fcommon-tok@github.com\n' > "$K/main/.git/github-credentials" )
OUT=$(ask "$K/wt" "Password for 'https://dummy-user@github.com': ")
[ "$OUT" = dummy/common-tok ] && ok "askpass: a worktree with no file of its own answers from the common git directory's, decoded" || no "askpass reads the common directory's credential file" "$OUT"
OUT=$(ask "$K/wt" "Username for 'https://github.com': ")
[ "$OUT" = dummy-user ] && ok "askpass: the username comes from the same file" || no "askpass answers the file's username" "$OUT"
( umask 077; printf 'https://own-user:dummy-own-tok@github.com\n' > "$(git -C "$K/wt" rev-parse --absolute-git-dir)/github-credentials" )
OUT=$(ask "$K/wt" "Password: ")
[ "$OUT" = dummy-own-tok ] && ok "askpass: the tree's own git directory's file comes first" || no "askpass prefers the tree's own file" "$OUT"
OUT=$(cd "$K/wt" && GITHUB_TOKEN='' GIT_DIR="$K/main/.git/some-bare.git" bash "$ASK" "Password: " 2>/dev/null)
[ "$OUT" = dummy-own-tok ] && ok "askpass: a git run on another --git-dir (state-sync's mirror) still finds the tree's file" || no "askpass ignores an inherited GIT_DIR" "$OUT"
( umask 077; printf 'https://dummy-user:dummy-layout-tok@github.com\n' > "$N/.git/github-credentials" )
OUT=$(ask "$N/.worktrees/b1" "Password: ")
[ "$OUT" = dummy-layout-tok ] && ok "askpass: in the new layout a .worktrees tree answers from /diagram/.git's file" || no "askpass in the new layout reads /diagram/.git's file" "$OUT"

echo
echo "state-sync: $PASS passed, $FAIL failed"
[ "$FAIL" = 0 ]
