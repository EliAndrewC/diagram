#!/usr/bin/env bash
# test-finished-run-hooks.sh - prove a finished run is surfaced once, and never mistaken for a running one.
# (GUARD_EDIT_OK: the companion of a NEW guard, feature 170 - rust/guard/guide/04-writing-a-guard.md.)
set -uo pipefail
source "$(dirname "${BASH_SOURCE[0]}")/seen.sh"  # seen VAR <grep args>: a run's text grepped from a here-string, never a pipe (451 T253)
source "$(dirname "${BASH_SOURCE[0]}")/makefile.sh"  # makefile_text, makefile_copy: the Makefile with its pieces (S1813)
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOOK="$HERE/finished-run-hooks.sh"
PASS=0; FAIL=0
T=$(mktemp -d)
trap 'endruns "$T/co/.worktrees/b1"; endruns "$T/co/.worktrees/b2"; endruns "$T/co/.worktrees/b12"; rm -rf "$T"' EXIT
# GUARD_EDIT_OK: a per-run token, so the pkill cleanups below never reach another tree's concurrent run of this suite
NEVER="NEVER_APPEARS_${T##*/}"
export GUARD_LOG_DIR="$T/guard-log"

# the develop branch layout's world (476 T66): the checkout N holds the common directory CM, where the run records are; the
# coordinator's tree COORD stands under its .worktrees/, the registry naming it so, and its own git directory holds its mark
N=$T/co; CM=$N/.git; COORD=$N/.worktrees/coordinator
LOG=$CM/l7r-records/run-log
git init -q "$N" && git -C "$N" -c user.name=t -c user.email=t@t commit -q --allow-empty -m base
printf '.worktrees/\n' >> "$CM/info/exclude"
tree() { git -C "$N" worktree add -q --detach "$1"; }  # tree <path>: a linked worktree of N, its .git a file
tree "$COORD"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": ""}]}\n' "$COORD" > "$CM/builder-pool.json"
gitdir() { git -C "$1" rev-parse --absolute-git-dir; }  # a tree's own git directory
mkdir -p "$LOG"

rec() { # rec <name> <utc> <target> <result> <seconds>
  printf '{"utc":"%s","target":"%s","scope":"reference","seconds":%s,"result":"%s","commit":"abc1234"}' \
    "$2" "$3" "$5" "$4" > "$LOG/$1.json"
  # GUARD_EDIT_OK: 462 T598 - the gate names its run in the tree's git dir (`l7r-gate log run`), and the hook reads only that
  printf '%s' "$LOG/$1.json" > "$(gitdir "$COORD")/last-run-record"
}
say() { printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" "$1" 2>&1; }
check() { if [ "$2" = "$3" ]; then printf 'ok    %s\n' "$1"; PASS=$((PASS+1));
          else printf 'FAIL  %s (expected %s, got %s)\n' "$1" "$2" "$3"; FAIL=$((FAIL+1)); fi; }
has() { case "$1" in *"$2"*) echo yes ;; *) echo no ;; esac; }
# GUARD_EDIT_OK: 462 T173 - A FIXTURE RUN LIVES UNTIL THE SUITE ENDS IT. Each live run was `sleep 12`, so every check of a section had to
# finish inside 12 s of its start: a Stop call slowed 13 s (a guard rebuild's wait, or load) failed section 6's five refusal cases
# exactly, the run gone before they asked, measured 2026-11-27. RUN_S (600 s, a GUESS no green run waits out) outlives any slow call;
# endruns ends a tree's runs and their children (a killed make leaves its sleep), and the EXIT trap ends what a red run left.
RUN_S=600
endone() { [ -n "$1" ] && pkill -P "$1" 2>/dev/null; [ -n "$1" ] && kill "$1" 2>/dev/null; }
endruns() { local p; for p in $("$HOOK" live "$1" 2>/dev/null | cut -d' ' -f1); do endone "$p"; done; }
# GUARD_EDIT_OK: feature 383 amendment 4 (plan D28) - a fixed settle sleep after starting or stopping a fixture's process
# became a READINESS POLL: the condition the next check needs, asked every 0.05 s. The suite was 39 s of wall for 5 s of work;
# the hook's own intervals are untouched.
# A STATE THAT NEVER COMES IS A FAILURE, NOT A CHECK RUN UNREADY (451 T115): at its 1 s (or 2 s) deadline settle returned 0 and the
# check after it ran anyway, red on a slowed start and green on a waiter that never started. Its deadline is SETTLE_S (30 s, a
# GUESS only a red run pays), one for every call, and at it settle fails, naming the condition.
SETTLE_S=30
settle() { local i; for ((i = 0; i < SETTLE_S * 20; i++)); do eval "$1" && return 0; sleep 0.05; done
  printf 'FAIL  settle: never held in %s s: %s\n' "$SETTLE_S" "$1"; FAIL=$((FAIL+1)); return 1; }

echo "1. nothing to say when there is no run at all"
# Asserts FINISHED_RUN_REPORTED.own_tree_run.
check "no run-log, silent" "" "$(say prompt)"

echo "2. THE REPORTED DEFECT: a run that failed hours ago is surfaced, with its age"
# Asserts FINISHED_RUN_REPORTED.told_once.
rec 20260830T000000 "$(date -u -d '4 hours ago' +%Y-%m-%dT%H:%M:%SZ)" done failed 212
OUT=$(say prompt)
check "a failed run four hours old is surfaced" yes "$(has "$OUT" 'finished-run:')"
check "...and says it is NOT still running" yes "$(has "$OUT" 'NOT still running')"
check "...and names the result" yes "$(has "$OUT" failed)"
check "...and gives the age in hours" yes "$(has "$OUT" '4 h')"

echo "3. surfaced ONCE - a session is not nagged about a run it has been told about"
# Asserts FINISHED_RUN_REPORTED.told_once.
check "the same run is not surfaced again" "" "$(say prompt)"
check "...nor at turn end" "" "$(say stop)"

echo "4. a NEW run is surfaced again, and a green one reads differently"
# Asserts FINISHED_RUN_REPORTED.told_once.
rec 20260830T120000 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" done green 47
OUT=$(say stop)
check "a turn's end says it as added context, which the model reads" yes "$(has "$OUT" '"additionalContext"')"
check "a new finished run is surfaced" yes "$(has "$OUT" 'finished-run:')"
check "...a green one still says it is not running" yes "$(has "$OUT" 'NOT still running')"
check "...and once told, the turn may end" "" "$(say stop)"
# 451 T174: a second green run at a prompt, rendered for the budget check
rec 20260830T121000 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" quick green 12
check "...and at a prompt a green one says it is not running" yes "$(has "$(say prompt)" 'green (12s). It is NOT still running.')"

echo "5. it reports, it never blocks"
# Asserts FINISHED_RUN_REPORTED.report_only.
rec 20260830T122000 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" done failed 90
say stop >/dev/null; check "stop exits 0 even with a red run" 0 "$?"

echo "6. outside a working tree it says nothing"
# Asserts FINISHED_RUN_REPORTED.own_tree_run.
check "no tree, silent" "" "$(printf '{"session_id":"t","cwd":"/nonexistent"}' | "$HOOK" prompt 2>&1)"

echo "7. it records, with a rule slug (feature 168)"
# Asserts FINISHED_RUN_REPORTED.told_once.
rec 20260830T130000 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" test-full failed 900
say prompt >/dev/null
rules=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the report records as finished-not-running" yes "$(has "$rules" "'reminded', 'finished-not-running'")"

echo "7b. a background make of any target is said once it has ended, and each recorded run since the last report (522 T53)"
# Asserts FINISHED_RUN_REPORTED.told_once.
# GUARD_EDIT_OK: 522 T53 - the cases that render the guard's new lines
LG=$T/bg.log
launch() { # launch <task id> <command>: the PostToolUse of a call the harness sent to the background
  jq -nc --arg cwd "$COORD" --arg id "$1" --arg c "$2" \
    '{session_id: "t", cwd: $cwd, tool_name: "Bash", tool_input: {command: $c}, tool_response: {backgroundTaskId: $id}}' | "$HOOK" PostToolUse 2>&1; }
printf 'make: *** [Makefile:3: static] Error 2\n' > "$LG"
check "a launch says nothing" "" "$(launch b1 "make static > $LG 2>&1")"
OUT=$(say prompt)
check "a run that failed is said with make's own error" yes "$(has "$OUT" 'and it failed: make: *** [Makefile:3: static] Error 2')"
check "...once" "" "$(say prompt)"
printf 'fine\n' > "$LG"; launch b2 "make quick > $LG 2>&1"
check "one with no error in its output claims no green" yes "$(has "$(say prompt)" 'no make error in its output')"
launch b3 "make quick > $LG 2>&1"; launch b4 "make static > $LG 2>&1"
check "one whose log was written over has no known result" yes "$(has "$(say prompt)" 'a later command wrote over its log')"
launch b5 "make quick"
check "one that left no output has none either" yes "$(has "$(say prompt)" 'no output of it is left')"
rec 20260830T140000 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" done failed 31; FIRST=$(cat "$(gitdir "$COORD")/last-run-record")
rec 20260830T140100 "$(date -u +%Y-%m-%dT%H:%M:%SZ)" done green 47
printf '%s\n%s' "$FIRST" "$LOG/20260830T140100.json" > "$(gitdir "$COORD")/last-run-record"
OUT=$(say prompt)
check "of two recorded runs the newer is said first" yes "$(has "$(head -1 <<<"$OUT")" green)"
check "...and the older as superseded" yes "$(has "$OUT" '`make done`, an earlier run, finished')"

# GUARD_EDIT_OK: GM 2026-09-12 - THE SECOND RULE: a run still GOING must not be abandoned. The first rule
# reports a run that finished and was never read; this is its mirror image, and it happened the same
# afternoon - a detached `make done` failed 58 s after the turn ended on "the gate is running" and sat
# unread for 52 minutes. Detection is by CWD out of /proc, never by a process pattern, so nothing here can
# match its own command line.
echo "6. a run STILL GOING holds the turn (GM 2026-09-12)"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
# Asserts LIVE_RUN_NOT_ABANDONED.runs_by_tree.
# Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
LV=$N/.worktrees/b1; tree "$LV"; LVG=$(gitdir "$LV")  # a pool tree; its told marker in its own git directory
check "a tree with no make running reports nothing live" "" "$("$HOOK" live "$LV")"

cat > "$LV/Makefile" <<MK
done:
	@sleep $RUN_S
MK
( cd "$LV" && make done >/dev/null 2>&1 & ) ; settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "a live make in the tree is found, with its target" yes "$(has "$("$HOOK" live "$LV")" done)"

lstop() { printf '{"session_id":"t","cwd":"%s"%s}' "$LV" "${1:-}" | "$HOOK" stop >/dev/null 2>"$T/fr.err"; }
lstop; check "stop refuses a turn that would close over a live run" 2 "$?"
check "...and says so" yes "$(has "$(cat "$T/fr.err")" 'IS STILL RUNNING; nothing will wake')"
check "...and what to do about it" yes "$(has "$(cat "$T/fr.err")" 'report what it said')"
lstop; check "ONCE per run, never a loop" 0 "$?"

# NO TOKEN ESCAPE EXISTS, and this is the test that established why: a Stop payload carries no command, so
# there is nowhere to put one. The once-per-run release is the only way through, and it is enough.
rm -f "$LVG/live-run.told"
lstop ',"tool_input":{"command":"true RUN_OK=the GM asked something else"}'
check "a token in a command cannot escape a Stop hook (it never sees one)" 2 "$?"
lstop; check "...and the second attempt closes the turn, which IS the release" 0 "$?"
# Asserts FINISHED_RUN_REPORTED.told_once.
printf '{"utc":"%s","target":"done","seconds":212,"result":"failed"}' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$LOG/20260830T140000.json"
printf '%s' "$LOG/20260830T140000.json" > "$LVG/last-run-record"; rm -f "$LVG/live-run.told"
lstop; check "a refused turn's end says the finished run beside the live one" yes "$(has "$(cat "$T/fr.err")" 'Another run, `make done`, finished ')"
check "...and marks it told" 20260830T140000.json "$(cat "$LVG/finished-run.seen")"
RULES=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the refusal is recorded with its own rule" yes "$(has "$RULES" "'blocked', 'run-still-going'")"

# GUARD_EDIT_OK: feature 246 (GM 2026-09-13) - THE SECOND QUESTION: is anyone WAITING for the live run? In its first
# day the rule refused 18 turn-ends on 13 runs, 5 of them repeats on a run it had already refused, every one in the
# measuring session on a run the harness was tracking with a waiter loop armed besides. So a run with an ancestor
# named `claude` (the harness; a background-mode command) and a run with a loop on its log are let through with one
# line each, the refusal keys on the ROOT make so a phase child refuses nothing new, and only a detached run nobody
# watches is refused. Every case drives a REAL process; nothing here is a pattern over a command line.
echo "6b. a run the HARNESS tracks is let through: an ancestor named claude (feature 246)"
# Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
# Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'; rm -f "$LVG/live-run.told"
cat > "$LV/Makefile" <<MK
done:
	@sleep $RUN_S
quick:
	@\$(MAKE) --no-print-directory p1; \$(MAKE) --no-print-directory p2
p1:
	@sleep $RUN_S
p2:
	@sleep $RUN_S
MK
mkdir -p "$T/tasks"; cp "$(command -v bash)" "$T/claude"
# THE FIXTURES DETACH FOR REAL, AND THE STAND-IN HARNESS STAYS ALIVE - two shell facts the first run of this section
# got wrong: a process is reparented to init only when its PARENT exits (so every fixture is started inside a
# subshell that exits at once; started bare, its parent is this suite, whose ancestor is the REAL harness, and the
# judge reports it tracked - correctly); and `bash -c "... && make x"` execs INTO its last command, so the
# `claude`-named shell vanished and left the make with no ancestor at all - the trailing `; :` keeps it a parent.
( "$T/claude" -c "cd $LV && make done; :" > "$T/tasks/t1.output" 2>&1 & ) ; settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "the judge sees the run as tracked" yes "$(has "$("$HOOK" judge "$LV")" ' done tracked ')"
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$LV" | "$HOOK" stop 2>"$T/fr.err"); RC=$?
check "stop lets a tracked run through" 0 "$RC"
check "...and says nothing of it (468 T131: it asks nothing; the pass is only recorded)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
check "...and no refusal text" no "$(has "$(cat "$T/fr.err")" 'STILL GOING')"
endruns "$LV"; pkill -f "$T/claude" 2>/dev/null; settle '[ -z "$("$HOOK" live "$LV")" ]'

echo "6c. a detached run with a WAITER on its log is let through; one on another file is not"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
# Asserts LIVE_RUN_NOT_ABANDONED.watched_passes.
# Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
# Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
rm -f "$LVG/live-run.told"
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/run.log" 2>&1 & )
settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "detached and unwatched: the judge says so, naming the log" yes "$(has "$("$HOOK" judge "$LV")" " unwatched $T/run.log")"
setsid nohup bash -c "until grep -q $NEVER $T/other.log 2>/dev/null; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'pgrep -f "grep -q $NEVER $T/other.log" >/dev/null'
lstop; check "a waiter on a DIFFERENT file does not count: refused" 2 "$?"
check "...and the refusal prescribes a wait on the process, then the run's OWN log" yes "$(has "$(cat "$T/fr.err")" "/dev/null; tail -20 $T/run.log")"
setsid nohup bash -c "until grep -q $NEVER $T/run.log; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'pgrep -f "grep -q $NEVER $T/run.log" >/dev/null'
rm -f "$LVG/live-run.told"
check "the judge sees the run as watched, with its waiter" yes "$(has "$("$HOOK" judge "$LV")" " done watched ")"
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$LV" | "$HOOK" stop 2>"$T/fr.err"); RC=$?
check "stop lets a watched run through" 0 "$RC"
check "...and says nothing of it (468 T131)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
pkill -f "$NEVER" 2>/dev/null; endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ] && ! pgrep -f "$NEVER" >/dev/null'

echo "6d. ONCE PER ROOT RUN: a phase child appearing does not refuse again (the R1 shape)"
# Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
rm -f "$LVG/live-run.told"
( setsid nohup bash -c "cd $LV && exec make quick" </dev/null > "$T/phases.log" 2>&1 & )
# GUARD_EDIT_OK: S1456 - THE SUITE ENDS p1, NEVER THE CLOCK. p1 was `sleep 3` and any live make ended the wait, so on a loaded machine
# p2 could be live before FIRST was read and the set never changed again (30 s, 2 cases red, 2026-12-25). Each phase is waited for by name.
settle 'o=$("$HOOK" live "$LV") && seen o -qw p1'
check "the two-phase run shows ONE root (the child speaks through it)" 1 "$("$HOOK" judge "$LV" | wc -l)"
FIRST=$("$HOOK" live "$LV" | tr '\n' ' ')
lstop; check "refused once, with p1 live" 2 "$?"
endone "$("$HOOK" live "$LV" | grep -w p1 | cut -d' ' -f1)"; settle 'o=$("$HOOK" live "$LV") && seen o -qw p2'
SECOND=$("$HOOK" live "$LV" | tr '\n' ' ')
check "the live set has CHANGED (p2 is the child now)" no "$([ "$FIRST" = "$SECOND" ] && echo yes || echo no)"
check "...and the same root does NOT refuse again" 0 "$(lstop; echo $?)"
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'
RULES3=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the tracked pass records with its own rule" yes "$(has "$RULES3" "'permitted', 'tracked-run'")"
check "the watched pass records with its own rule" yes "$(has "$RULES3" "'permitted', 'waiter-armed'")"

# GUARD_EDIT_OK: feature 295 item 1 - the two shapes feature 291's landing was refused over (research R1), live
echo "6g. a waiter naming the log through a VARIABLE, and a chain watched on its LAST file, are watched"
# Asserts LIVE_RUN_NOT_ABANDONED.watched_passes.
rm -f "$LVG/live-run.told"
mkdir -p "$T/v"
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/v/maps.log" 2>&1 & )
setsid nohup bash -c "S=$T/v; until grep -q $NEVER \$S/maps.log; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'o=$("$HOOK" live "$LV") && seen o -q done && pgrep -f "maps.log; do sleep" >/dev/null'
check "S=<dir>; ... \$S/maps.log: the judge sees the run as watched" yes "$(has "$("$HOOK" judge "$LV")" " done watched ")"
lstop; check "...and the turn closes" 0 "$?"
pkill -f "$NEVER" 2>/dev/null; endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ] && ! pgrep -f "$NEVER" >/dev/null'
rm -f "$LVG/live-run.told" "$T/v/b.log"
( setsid nohup bash -c "cd $LV && make done > $T/v/a.log 2>&1; make done > $T/v/b.log 2>&1; echo $NEVER-DONE >> $T/v/b.log" </dev/null >/dev/null 2>&1 & )
setsid nohup bash -c "until grep -q $NEVER-DONE $T/v/b.log 2>/dev/null; do sleep 3; done" </dev/null >/dev/null 2>&1 &
settle 'o=$("$HOOK" live "$LV") && seen o -q done && pgrep -f "$NEVER-DONE $T/v/b.log" >/dev/null'
check "a chain's first make, its waiter on the chain's last log (not there yet): watched" yes "$(has "$("$HOOK" judge "$LV")" " done watched ")"
lstop; check "...and the turn closes" 0 "$?"
pkill -f "$NEVER" 2>/dev/null; endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ] && ! pgrep -f "$NEVER" >/dev/null'
rm -f "$LVG/live-run.told"

# GUARD_EDIT_OK: 2026-09-26 - A RUN BELONGS TO ITS NEAREST WORKING TREE. Ownership was `cwd.startswith(clone)`, so a
# session whose cwd was the mirror (/diagram) saw every run in every clone under /diagram/.clones/ as its own and was
# refused over other sessions' gates; and `x` owned the runs of a sibling `x2`. Real processes again.
# (476 T66: the develop branch layout's nesting - every tree under the main checkout's .worktrees/ - in place of a clone under
# a clone's .clones/)
echo "6e. another session's run is not this session's: a tree nested under the checkout, prefix sibling"
# Asserts LIVE_RUN_NOT_ABANDONED.runs_by_tree.
NEST=$N/.worktrees/b2; tree "$NEST"; printf 'done:\n\t@sleep %s\n' "$RUN_S" > "$NEST/Makefile"
SIB=${LV}2; tree "$SIB"; printf 'done:\n\t@sleep %s\n' "$RUN_S" > "$SIB/Makefile"
( setsid nohup bash -c "cd $NEST && exec make done" </dev/null >"$T/nest.log" 2>&1 & )
( setsid nohup bash -c "cd $SIB && exec make done" </dev/null >"$T/sib.log" 2>&1 & )
settle 'o=$("$HOOK" live "$NEST") && seen o -q done && o=$("$HOOK" live "$SIB") && seen o -q done'
check "a run in a tree NESTED under the main checkout is not live there" "" "$("$HOOK" live "$N")"
check "...nor judged there" "" "$("$HOOK" judge "$N")"
check "...but is live in its own tree" yes "$(has "$("$HOOK" live "$NEST")" done)"
check "a run in a PREFIX sibling (b1 vs b12) is not live here" "" "$("$HOOK" live "$LV" | grep -c . | grep -v '^0$')"
check "...nor judged here" "" "$("$HOOK" judge "$LV")"
rm -f "$LVG/live-run.told"; lstop; check "stop lets the turn close over other sessions' runs" 0 "$?"
endruns "$NEST"; endruns "$SIB"; settle '[ -z "$("$HOOK" live "$NEST")$("$HOOK" live "$SIB")" ]'

# GUARD_EDIT_OK: 2026-09-26 - ONCE PER ROOT AS A SET. The told marker was compared for equality, so when one of two
# refused runs finished the turn was refused again over the one it had already named.
echo "6f. told about two runs, one finishes: the other does not refuse again"
# Asserts LIVE_RUN_NOT_ABANDONED.once_per_root.
# Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
rm -f "$LVG/live-run.told"
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/a.log" 2>&1 & )
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/b.log" 2>&1 & )
settle '[ "$("$HOOK" live "$LV" | wc -l)" -eq 2 ]'
lstop; check "two unwatched runs: refused once" 2 "$?"
check "...naming each run's own log" yes "$(has "$(cat "$T/fr.err")" "$T/b.log")"
endone "$("$HOOK" live "$LV" | head -1 | cut -d' ' -f1)"; settle '[ "$("$HOOK" live "$LV" | wc -l)" -eq 1 ]'
check "one of them is gone" 1 "$("$HOOK" live "$LV" | wc -l)"
lstop; check "...and the survivor, already told, lets the turn close" 0 "$?"
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'

# GUARD_EDIT_OK: GM 2026-09-12 - THE THIRD RULE: a waiter spinning on a DEAD PRODUCER. The GM found three in
# their own status line, re-grepping every 15 s for EIGHT HOURS on logs from the OOM-killed runs of that
# morning - the same incident that produced the proof-of-life clause, whose waiters predate it. Two census
# attempts by this session missed them: at any instant the visible process is the loop's own 15 s `sleep`, so
# filtering by process AGE cannot see the loop and filtering by NAME sees only `sleep`.
echo "7. a waiter spinning on a dead producer is reported (GM 2026-09-12)"
# Asserts WAIT_BOUNDED_BY_PRODUCER.dead_waiter_reported.
# Asserts WAIT_BOUNDED_BY_PRODUCER.writer_alive.
DEAD=$T/deadlog.txt; echo stub > "$DEAD"; touch -d "2 hours ago" "$DEAD"
check "no waiter, nothing reported" "" "$("$HOOK" stale "$COORD")"
( cd "$COORD" && setsid nohup bash -c "until grep -q $NEVER $DEAD; do sleep 3; done" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $DEAD;" >/dev/null'
check "the spinning waiter is found, with the file it watches" yes "$(has "$("$HOOK" stale "$COORD")" "$DEAD")"
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" stop 2>&1)
check "...and it is reported at turn end" yes "$(has "$OUT" 'SPINNING ON A DEAD PRODUCER')"
check "...with what to do about it" yes "$(has "$OUT" 'DOES have, then: kill ')"
check "it REPORTS rather than blocks (the loop is harmless; not knowing is not)" 0 "$(printf '{"session_id":"t","cwd":"%s"}' "$COORD" | "$HOOK" stop >/dev/null 2>&1; echo $?)"
# a waiter whose producer is ALIVE must not be reported
LIVEF=$T/livelog.txt; : > "$LIVEF"
( cd "$COORD" && setsid nohup bash -c "exec 9>>$LIVEF; until grep -q $NEVER $LIVEF; do sleep 3; done" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $LIVEF;" >/dev/null'
check "a waiter whose file is still held open is NOT reported" no "$(has "$("$HOOK" stale "$COORD")" "$LIVEF")"
# GUARD_EDIT_OK: 2026-09-26 - a waiter in ANOTHER working tree is never this session's to report (the remedy says to
# kill it by pid, and concurrent sessions each run their own).
OTHER=$N/.worktrees/b3; tree "$OTHER"; DEAD2=$T/deadlog2.txt; echo stub > "$DEAD2"
( cd "$OTHER" && setsid nohup bash -c "until grep -q $NEVER $DEAD2; do sleep 3; done" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $DEAD2;" >/dev/null'
check "another tree's dead-producer waiter is not reported for this tree" no "$(has "$("$HOOK" stale "$COORD")" "$DEAD2")"
check "...while this tree's own still is" yes "$(has "$("$HOOK" stale "$COORD")" "$DEAD")"
# GUARD_EDIT_OK: 2026-10-02, fixing a guard that fires on correct work - THE HARNESS'S OWN SHAPE. Claude Code runs every
# Bash command as `source <shell snapshot> && eval '<command>'`, and the census took the FIRST existing path as the file
# watched: the snapshot, old and held by nobody, so every live waiter was a "dead producer" - 727 of the 728 reports of
# September, each telling the session to kill a loop that was working. The proof-of-life helper `no-poll` writes into a
# loop (`writer-alive.sh`) is the same trap. Neither is a file anything watches.
SNAPD=$T/shell-snapshots; mkdir -p "$SNAPD"; SNAP=$SNAPD/snapshot-bash-1.sh; echo ': snapshot' > "$SNAP"; touch -d "3 hours ago" "$SNAP"
LIVEH=$T/livelog-harness.txt; : > "$LIVEH"
( cd "$COORD" && setsid nohup bash -c "source $SNAP && eval 'exec 9>>$LIVEH; until grep -q $NEVER $LIVEH || ! $(dirname "$HOOK")/../../scripts/hooks/lib/writer-alive.sh $LIVEH; do sleep 3; done'" </dev/null >/dev/null 2>&1 & )
DEADH=$T/deadlog-harness.txt; echo stub > "$DEADH"; touch -d "2 hours ago" "$DEADH"
( cd "$COORD" && setsid nohup bash -c "source $SNAP && eval 'until grep -q $NEVER $DEADH; do sleep 3; done'" </dev/null >/dev/null 2>&1 & )
# 451 T61: writer-alive.sh now asks whether a live run names the file - and a second waiter on the same dead log names it too, so
# the walk that sets waiters aside is what keeps both reported (a waiter counted as the run would keep each alive for the other)
( cd "$COORD" && setsid nohup bash -c "source $SNAP && eval 'while ! grep -q $NEVER $DEADH; do sleep 3; done'" </dev/null >/dev/null 2>&1 & )
settle 'pgrep -f "grep -q $NEVER $DEADH;" >/dev/null && pgrep -f "while ! grep -q $NEVER $DEADH;" >/dev/null && pgrep -f "grep -q $NEVER $LIVEH" >/dev/null'
STALE_NOW=$("$HOOK" stale "$COORD")
check "a harness-shaped waiter on a live log is NOT reported for its snapshot" no "$(has "$STALE_NOW" "$SNAP")"
check "...nor for the proof-of-life helper" no "$(has "$STALE_NOW" "writer-alive.sh")"
check "...nor at all" no "$(has "$STALE_NOW" "$LIVEH")"
check "a harness-shaped waiter on a DEAD log is reported, naming the log" yes "$(has "$STALE_NOW" "$DEADH")"
check "...and the second waiter on it too: neither is the other's run (451 T61)" yes \
  "$([ "$(printf '%s\n' "$STALE_NOW" | grep -c -- "$DEADH")" -eq 2 ] && echo yes || echo no)"
# GUARD_EDIT_OK: scoped to the fixture's tree - unscoped, this cleanup killed EVERY dead-producer waiter on the machine,
# other sessions' included (found 2026-09-26, when the unscoped census here reported a real session's loop).
for p in $("$HOOK" stale "$COORD" | cut -d' ' -f1); do kill -TERM "$p" 2>/dev/null; done
pkill -f "$NEVER" 2>/dev/null
RULES2=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the report records with its own rule" yes "$(has "$RULES2" "waiter-on-a-dead-producer")"

echo "9. a verify gate's refusal names make verify-wait (feature 385: the loop matched the preflight's quick line)"
# Asserts LIVE_RUN_NOT_ABANDONED.wait_named.
# GUARD_EDIT_OK: feature 385 - a new case for the verify-gate branch of the refusal; nothing existing loosened
rm -f "$LVG/live-run.told"
( setsid nohup bash -c "cd $LV && exec make done" </dev/null > "$T/verify-gate-1.log" 2>&1 & )
settle 'o=$("$HOOK" judge "$LV") && seen o -q "unwatched $T/verify-gate-1.log"'
lstop; check "a detached verify gate: refused" 2 "$?"
check "...and the refusal names make verify-wait, not a loop" yes "$(has "$(cat "$T/fr.err")" 'make verify-wait')"
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'

echo "9b. a routine job detached on purpose is let through, its pass logged (the GM 2026-12-24)"
# Asserts LIVE_RUN_NOT_ABANDONED.unwatched_refused.
# Asserts LIVE_RUN_NOT_ABANDONED.pass_silent.
# GUARD_EDIT_OK: the GM 2026-12-24 - only a run that ends in a verdict is held; the runs above are named for such targets
rm -f "$LVG/live-run.told"
printf 'task-add:\n\t@sleep %s\n' "$RUN_S" >> "$LV/Makefile"
( setsid nohup bash -c "cd $LV && exec make task-add" </dev/null > "$T/task-add.log" 2>&1 & )
settle 'o=$("$HOOK" live "$LV") && seen o -q task-add'
OUT=$(printf '{"session_id":"t","cwd":"%s"}' "$LV" | "$HOOK" stop 2>&1); RC=$?
check "a detached make task-add: the turn closes" 0 "$RC"
check "...in silence" "" "$OUT"
RULES4=$(jq -rs 'map("(" + ("\u0027" + .event + "\u0027, \u0027" + (.rule // "None") + "\u0027") + ")") | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "...its pass logged with its own rule" yes "$(has "$RULES4" "'permitted', 'no-verdict'")"
LISTED=$(sed -n '/^pub(crate) const VERDICT_RUNS/,/^];/s/^ *"\(.*\)",$/\1/p' "$HERE/../../rust/guard/run_state/src/guards/finished_run_hooks/runs.rs")
check "the list of held targets is read" yes "$(has "$LISTED" 'rust-test')"
check "...and each is a target of the Makefile, so none falls off it renamed" "" "$(for t in $LISTED; do grep -q "^$t:" <(makefile_text "$HERE/../..") || echo "$t"; done)"
endruns "$LV"; settle '[ -z "$("$HOOK" live "$LV")" ]'

echo "10. a harness named by its version tracks its run; a still-running builder's run waits on the builder (451 T85)"
# Asserts LIVE_RUN_NOT_ABANDONED.tracked_passes.
# Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
# GUARD_EDIT_OK: 451 T85 - new cases, nothing existing loosened. A background session's harness is named by its version (comm
# `2.1.325`, argv0 `claude bg-spare`, measured 2026-11-21), so `comm == claude` read every run it held as detached; and a run a
# builder started is the builder's to wait on while it runs, its starter read from the event log's launch line for its task.
rm -f "$LVG/live-run.told"
mkdir -p "$T/v" "$T/ev" "$T/tmp/-diagram/s/tasks"; cp "$(command -v bash)" "$T/v/2.1.325"
TO="$T/tmp/-diagram/s/tasks/bt85.output"
( exec -a "claude bg-spare" "$T/v/2.1.325" -c "bash -c 'cd $LV && make done; :' > $TO 2>&1; :" </dev/null >/dev/null 2>&1 & )
settle 'o=$("$HOOK" live "$LV") && seen o -q done'
check "a harness named by its version: the judge sees its run as tracked" yes "$(has "$("$HOOK" judge "$LV")" ' done tracked ')"
TR="$T/session.jsonl"; : > "$TR"
vstop() { printf '{"session_id":"t","cwd":"%s","transcript_path":"%s"}' "$LV" "$TR" | L7R_EVENTS_DIR="$T/ev" "$HOOK" stop 2>"$T/fr.err"; }
vstop >/dev/null; check "...and a stop lets it through" 0 "$?"
printf '{"t":"T","sid":"t","ev":"PostToolUse","tool":"Bash","id":"u","by":"abuild","ms":4,"bg":"bt85"}\n' > "$T/ev/451-x.jsonl"
printf '{"toolUseResult": {"agentId": "abuild"}}\n' > "$TR"
OUT=$(vstop); RC=$?
check "a run its still-running builder started lets the turn close" 0 "$RC"
check "...saying nothing of it (468 T131)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
printf '%s\n' '{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>abuild</task-id>\n<summary>Agent \"T85\" completed</summary>\n</task-notification>"}}' >> "$TR"
vstop >/dev/null; check "...and once its builder has stopped, the run is refused" 2 "$?"
check "...naming its output" yes "$(has "$(cat "$T/fr.err")" "/dev/null; tail -20 $TO")"
RULES3=$(jq -rs 'map(.event + "/" + (.rule // "None")) | join(" ")' "$GUARD_LOG_DIR"/*.json 2>/dev/null)
check "the builder's run let through is recorded with its own rule" yes "$(has "$RULES3" "permitted/builder-running")"
endruns "$LV"; pkill -f "$TO" 2>/dev/null; settle '[ -z "$("$HOOK" live "$LV")" ]'

echo "11. a run is its starter's to wait on: another session's, a builder's own sub-agent's; an unchanged refusal said once (451 T171)"
# Asserts LIVE_RUN_NOT_ABANDONED.starter_waits.
# GUARD_EDIT_OK: 451 T171 - new cases, nothing existing loosened. A launch line whose sid is another session's is that session's run;
# one a builder's own sub-agent made waits on the sub-agent while it runs (its meta's parentAgentId, its dispatcher's own transcript);
# and the same refusal again is said in one line.
rm -f "$LVG/live-run.told"
( exec -a "claude bg-spare" "$T/v/2.1.325" -c "bash -c 'cd $LV && make done; :' > $TO 2>&1; :" </dev/null >/dev/null 2>&1 & )
settle 'o=$("$HOOK" live "$LV") && seen o -q done'
: > "$TR"
printf '{"t":"T","sid":"page","ev":"PostToolUse","tool":"Bash","id":"u","by":"apage","ms":4,"bg":"bt85"}\n' > "$T/ev/451-x.jsonl"
OUT=$(vstop); RC=$?
check "another session's run lets this session's turn close" 0 "$RC"
check "...saying nothing of it (468 T131)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
printf '{"t":"T","sid":"t","ev":"PostToolUse","tool":"Bash","id":"u","by":"asub","ms":4,"bg":"bt85"}\n' > "$T/ev/451-x.jsonl"
printf '{"toolUseResult": {"agentId": "abuild"}}\n' > "$TR"
SUB="$T/session/subagents"; mkdir -p "$SUB"
printf '{"agentId":"abuild","toolUseResult":{"agentId":"asub"}}\n' > "$SUB/agent-abuild.jsonl"
printf '{"spawnDepth": 2, "parentAgentId": "abuild"}\n' > "$SUB/agent-asub.meta.json"
OUT=$(vstop); RC=$?
check "a run a builder's own sub-agent started lets the turn close while it runs" 0 "$RC"
check "...saying nothing of it (468 T131)" yes "$([ -z "$OUT" ] && echo yes || echo no)"
printf '%s\n' '{"type":"user","message":{"role":"user","content":"<task-notification>\n<task-id>asub</task-id>\n<summary>Agent \"review\" completed</summary>\n</task-notification>"}}' >> "$SUB/agent-abuild.jsonl"
vstop >/dev/null; check "...and once it has stopped, the run is refused" 2 "$?"
check "...in full" yes "$(has "$(cat "$T/fr.err")" "/dev/null; tail -20 $TO")"
rm -f "$LVG/live-run.told"
vstop >/dev/null; check "the same refusal again (told cleared) is still a refusal" 2 "$?"
check "...said in one line" yes "$(grep -qx 'still: A MAKE RUN THIS SESSION STARTED IS STILL - unchanged since [0-2][0-9]:[0-5][0-9]' "$T/fr.err" && echo yes)"
endruns "$LV"; pkill -f "$TO" 2>/dev/null; settle '[ -z "$("$HOOK" live "$LV")" ]'

echo "-----"
printf 'test-finished-run-hooks: passed %s, failed %s\n' "$PASS" "$FAIL"
[ "$FAIL" = 0 ] || exit 1
