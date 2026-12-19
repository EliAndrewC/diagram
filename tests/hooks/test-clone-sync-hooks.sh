#!/usr/bin/env bash
# test-clone-sync-hooks.sh - exercise the pretool guards in clone-sync-hooks.sh and the
# gm-assistant refusal in sync-with-main.sh. These hooks govern EVERY session (all sessions run
# main's copy of clone-sync-hooks.sh via the absolute path in .claude/settings.json), so a bug
# here can block all editing - this suite is the regression guard. Run it from anywhere:
#   tests/hooks/test-clone-sync-hooks.sh
# It builds throwaway git repos, fake session-json files, and real/killed processes for liveness,
# drives the hooks through the CLONE_MAIN / CLONE_SESSIONS_DIR test seams, and asserts exit codes.
set -uo pipefail

HERE=$(cd "$(dirname "$0")" && pwd)
source "$HERE/cited-idents.sh"  # cited_idents <dest>: the docs/process/<IDENT>/ directories scripts/ cites, copied into a fixture (481 T07)
HOOK=$HERE/clone-sync-hooks.sh
SYNC=$HERE/../../scripts/sync-with-main.sh
# GUARD_EDIT_OK: feature 168 - clone-sync-hooks.sh now RECORDS its five refusals, so this suite
# writes into a throwaway log rather than the session's real one; otherwise `make audit`'s census
# counts fixture firings as things that happened to a session.
GUARD_LOG_ROOT=$(mktemp -d); export GUARD_LOG_DIR="$GUARD_LOG_ROOT"
trap 'rm -rf "$GUARD_LOG_ROOT"' EXIT
TMP=$(mktemp -d)
# NB: cleanup is done EXPLICITLY at the end, NOT via a `trap ... EXIT` - an EXIT trap also fires in
# the forked subshells that `&` background jobs and pipelines create, which would rm the fixtures
# mid-run (it did: standalone passed, `... | tail` wiped $TMP). A leaked /tmp dir on early abort is
# harmless.

FAILED=0
# THE SYNC PATH IS WHAT THIS SUITE DRIVES: the prompt path skips it when this is the only Claude Code session (lib/solo.py, feature
# 444 T36), which the session running this suite usually is - so every case runs as one of several, and one case below as the only
export L7R_SOLO=0
check() { # check <label> <expected-rc> <actual-rc>
  if [ "$2" = "$3" ]; then
    printf 'ok    %s (rc=%s)\n' "$1" "$3"
  else
    printf 'FAIL  %s (expected rc=%s, got rc=%s)\n      out: %s\n' "$1" "$2" "$3" "$OUT"
    FAILED=1
  fi
}
# AN `exec -a make` FIXTURE IS WAITED FOR, TO A DEADLINE, NEVER SLEPT ON (451 T115): before its exec the process is a copy of this
# suite, which the hook's live-make test and the gate lock's test both read as no make; a fixed 0.3 s went red on a slowed exec.
# The deadline, WAIT_TRIES of 0.1 s (30 s), is a GUESS only a red run pays: the exec measured a median of 0.008 s and at most
# 0.071 s at a load of 16-17 (451 T111). argv_make <pid>: until the process's argv0 reads make; the check after it is unchanged.
WAIT_TRIES=300
argv_make() { local a0; for _ in $(seq "$WAIT_TRIES"); do a0=; IFS= read -r -d '' a0 2>/dev/null < "/proc/$1/cmdline"; [ "$a0" = make ] && return 0; sleep 0.1; done; return 1; }

# ---- fixtures ---------------------------------------------------------------------------------
FMAIN=$TMP/main
git init -q "$FMAIN"
git -C "$FMAIN" config user.email t@t; git -C "$FMAIN" config user.name t
echo m0 > "$FMAIN/f"; git -C "$FMAIN" add f; git -C "$FMAIN" commit -qm m0
mkdir -p "$FMAIN/.clones/.session-clones"
MAPDIR=$FMAIN/.clones/.session-clones
SESS=$TMP/sessions; mkdir -p "$SESS"

mkclone() { git clone -q "$FMAIN" "$FMAIN/.clones/$1"; }   # a clone at main's current tip
mkclone miscellaneous
mkclone diagram-town
mkclone gm-assistant
mkclone main   # the fixture main's own basename - forbidden like /diagram's .clones/diagram

# session-json fixtures: <pid>.json carries {id, name, nameSource}
sess() { printf '{"id":"%s","name":"%s"%s}' "$2" "$3" "${4:+,\"nameSource\":\"$4\"}" > "$SESS/$1.json"; }
sess 1001 sid-me miscellaneous            # named "miscellaneous" -> canon .clones/miscellaneous
sess 1002 sid-town "Diagram (town)"       # named -> canon .clones/diagram-town
sess 1003 sid-unnamed "Auto Title" derived  # derived title -> unnamed -> canon .clones/main (main's own name)

# a LIVE process whose /proc cmdline names claude (via exec -a), and a DEAD one
# GUARD_EDIT_OK: feature 172 - THE FIXTURE'S "LIVE" PROCESS MUST OUTLIVE THE SUITE, and 300 s did not.
# On 2026-08-30 a `hooks-test` run took 304 s under load; this process exited at 300, so by the time
# the claim-backstop case ran the "live" session was genuinely dead, the guard correctly ALLOWED the
# edit, and the case reported a failure that was really a stopwatch. One run in dozens, and only ever
# under load - which is exactly when a session is least able to tell a flake from a regression.
# An hour is comfortably longer than any suite (the slowest recorded run of the whole set is 304 s)
# and short enough that a suite killed HARD, where the trap below never runs, leaves nothing
# lingering for a day.
bash -c 'exec -a claude-fake-live sleep 3600' & LIVE_PID=$!
sess "$LIVE_PID" sid-live-other "Diagram (city)"
bash -c 'exec -a claude-fake-dead sleep 300' & DEAD_PID=$!
sess "$DEAD_PID" sid-dead-other "Diagram (hamlet)"
# GUARD_EDIT_OK: feature 449 - KILL, never TERM: a TERM landing before `bash -c` reaches its exec is deferred and then dropped by the exec, so
# `sleep 300` ran its full 300 s under this `wait` (hooks-test recorded the suite at 306 s, one run in several; alone it takes 6 s).
kill -9 "$DEAD_PID" 2>/dev/null; wait "$DEAD_PID" 2>/dev/null || true

run() { # run <mode> <sid> <clonename> <file-under-clone> ; sets OUT/RC
  local fp="$FMAIN/.clones/$3/$4"
  OUT=$(printf '{"session_id":"%s","tool_input":{"file_path":"%s"}}' "$2" "$fp" \
        | CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" "$HOOK" "$1" 2>&1); RC=$?
}

# ---- pretool scenarios ------------------------------------------------------------------------
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/README.md"}}' "$FMAIN" \
      | CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "non-clone path ignored" 0 $?

run pretool sid-me miscellaneous a.txt;        check "canonical clone, clean, at tip, unclaimed" 0 "$RC"

# ---- transcript-first name resolution (GUARD_EDIT_OK: new test cases, GM 2026-08-27) -----------
# /clear mints a new session_id; the sessions json is rewritten asynchronously, the transcript's
# custom-title record is there before the first prompt. So the transcript outranks the json.
TR=$TMP/transcripts; mkdir -p "$TR"
runt() { # runt <mode> <sid> <transcript> <clonename> <file-under-clone> ; run + transcript_path
  local fp="$FMAIN/.clones/$4/$5"
  OUT=$(printf '{"session_id":"%s","transcript_path":"%s","tool_input":{"file_path":"%s"}}' "$2" "$3" "$fp" \
        | CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" "$HOOK" "$1" 2>&1); RC=$?
}
title() { printf '{"type":"custom-title","customTitle":"%s","sessionId":"%s"}\n' "$1" "$2"; }
{ title "Diagram (town)" sid-cleared; echo '{"type":"user","message":{"role":"user","content":"hi"}}'; } > "$TR/cleared.jsonl"
runt pretool sid-cleared "$TR/cleared.jsonl" diagram-town a.txt;   check "sid absent from sessions json, transcript names it -> resolves, allowed" 0 "$RC"
runt pretool sid-cleared "$TR/cleared.jsonl" miscellaneous a.txt;  check "sid absent from sessions json, transcript names another clone -> routing block" 2 "$RC"
{ title miscellaneous sid-me; title "Diagram (town)" sid-me; } > "$TR/renamed.jsonl"   # renamed twice; json says miscellaneous
runt pretool sid-me "$TR/renamed.jsonl" diagram-town a.txt;        check "transcript outranks the sessions json; LAST rename wins" 0 "$RC"
runt pretool sid-me "$TR/renamed.jsonl" miscellaneous a.txt;       check "transcript outranks the sessions json (json's own clone now blocked)" 2 "$RC"
echo '{"type":"user","message":{"role":"user","content":"custom-title mentioned in prose only"}}' > "$TR/plain.jsonl"
runt pretool sid-me "$TR/plain.jsonl" miscellaneous a.txt;         check "transcript without a rename record -> sessions json fallback" 0 "$RC"
runt pretool sid-me "$TR/missing.jsonl" miscellaneous a.txt;       check "transcript path that does not exist -> sessions json fallback" 0 "$RC"
rm -f "$MAPDIR/sid-cleared" "$MAPDIR/sid-me"

# ---- the guard log's session name (GUARD_EDIT_OK: feature 204 - the resolver exposed for main-tree and the firing log) ----
# The load-bearing case is the SUBAGENT one: its payload carries the parent's session_id and a
# transcript under <parent>/subagents/ with no rename record, and the answer must be the PARENT's
# clone - a rewrite into a different session's clone would write one session's work into another's.
# `clone-resolve.sh resolve` is deleted (feature 449 T143): `guard_log` names the session through the guard's Rust resolver
# (`l7r-gate log guard`, `l7r_base::session`), so these cases read the name the entry records - the clone's directory name, or the
# session id where nothing names it, as `guard_log` always wrote.
res() { # res <sid> <transcript> ; OUT = the session_name guard_log records
  local L; L=$(mktemp -d)
  ( export CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" GUARD_LOG_DIR="$L"
    INPUT=$(printf '{"session_id":"%s","transcript_path":"%s","cwd":"%s"}' "$1" "$2" "$FMAIN")
    . "$HERE/../../scripts/hooks/lib/guardlog.sh"; guard_log clone-sync-suite blocked resolve )
  OUT=$(sed -n 's/^  "session_name": "\(.*\)",$/\1/p' "$L"/*.json 2>/dev/null); RC=$?; rm -rf "$L"
}
printf '%s' "$FMAIN/.clones/diagram-town" > "$MAPDIR/sid-mapped"
res sid-mapped "";                            check "resolve: the claim map answers first" "diagram-town" "$OUT"
rm -f "$MAPDIR/sid-mapped"
res sid-cleared "$TR/cleared.jsonl";          check "resolve: no map entry -> the transcript's rename" "diagram-town" "$OUT"
mkdir -p "$TR/sid-me/subagents"
echo '{"type":"user","message":{"role":"user","content":"a subagent transcript, no rename record"}}' > "$TR/sid-me/subagents/abc123.jsonl"
res sid-me "$TR/sid-me/subagents/abc123.jsonl"; check "resolve: a SUBAGENT payload (parent id, own transcript) -> the PARENT's clone" "miscellaneous" "$OUT"
res sid-nobody "$TR/missing.jsonl";           check "resolve: an unresolvable id names the entry by the id" "sid-nobody" "$OUT"
rm -f "$MAPDIR/sid-me"

printf '%s' "$FMAIN/.clones/miscellaneous" > "$MAPDIR/sid-live-other"
run pretool sid-me miscellaneous a.txt;        check "canonical clone claimed by a LIVE other session -> blocked" 2 "$RC"
L7R_DISPATCHER=sid-live-other run pretool sid-me miscellaneous a.txt; check "a page session its LIVE claimant dispatched (L7R_DISPATCHER) -> allowed" 0 "$RC"
L7R_DISPATCHER=sid-someone-else run pretool sid-me miscellaneous a.txt; check "a dispatcher that is NOT the live claimant -> still blocked" 2 "$RC"
# feature 451 T62: a background job runs as `claude bg-spare`, naming no parent; the session it was parked from names its jobId as parkedJobId
printf '{"id":"sid-live-other","name":"Diagram (city)","parkedJobId":"job-me"}' > "$SESS/$LIVE_PID.json"
printf '{"id":"sid-me","name":"miscellaneous","kind":"bg","jobId":"job-me"}' > "$SESS/1001.json"
run pretool sid-me miscellaneous a.txt;        check "a background job its LIVE claimant parked (parkedJobId) -> allowed" 0 "$RC"
printf '{"id":"sid-me","name":"miscellaneous","kind":"bg","jobId":"job-other"}' > "$SESS/1001.json"
run pretool sid-me miscellaneous a.txt;        check "a background job the live claimant did NOT park -> still blocked" 2 "$RC"
sess "$LIVE_PID" sid-live-other "Diagram (city)"; sess 1001 sid-me miscellaneous
rm -f "$MAPDIR/sid-live-other"

printf '%s' "$FMAIN/.clones/miscellaneous" > "$MAPDIR/sid-dead-other"
run pretool sid-me miscellaneous a.txt;        check "canonical clone claimed by a DEAD other session -> allowed" 0 "$RC"
rm -f "$MAPDIR/sid-dead-other"

run pretool sid-me diagram-town a.txt;         check "wrong (but valid) clone, clean -> name-routing block" 2 "$RC"
case $OUT in *"git clone $FMAIN "*) : ;; *) echo "FAIL  name-routing message must name the derived main, not a literal: $OUT"; FAILED=1 ;; esac   # GUARD_EDIT_OK: the message named /gm-assistant until 2026-10-08

echo dirt > "$FMAIN/.clones/diagram-town/dirt"
run pretool sid-me diagram-town a.txt;         check "wrong clone but DIRTY -> grandfathered" 0 "$RC"
rm -f "$FMAIN/.clones/diagram-town/dirt"

run pretool sid-me gm-assistant a.txt;         check "editing forbidden gm-assistant clone -> blocked" 2 "$RC"
run pretool sid-me main a.txt;                 check "editing in the repository's own name (.clones/main) -> blocked" 2 "$RC"   # GUARD_EDIT_OK: adding a case - only the literal gm-assistant was blocked before 2026-10-08
case $OUT in *"FORBIDDEN"*) : ;; *) echo "FAIL  .clones/main must be refused as a FORBIDDEN name, not only by name-routing: $OUT"; FAILED=1 ;; esac
run pretool sid-unnamed miscellaneous a.txt;   check "unnamed session (resolves to main's own name) -> blocked" 2 "$RC"
run pretool sid-ghost miscellaneous a.txt;     check "unresolvable sid, clean, at tip, unclaimed -> allowed (fall-through)" 0 "$RC"

echo dirt > "$FMAIN/.clones/miscellaneous/dirt"
run pretool sid-me miscellaneous a.txt;        check "dirty canonical clone -> sacred, allowed" 0 "$RC"
rm -f "$FMAIN/.clones/miscellaneous/dirt"

# GUARD_EDIT_OK: feature 463 T121 - adding cases: a clone the cutover marked parked-pending refuses every edit, naming the
# coordinator's tree (the marker's JSON), dirty or not, and still refuses on a marker that does not parse
mkclone parked
PARKED_MARK=$FMAIN/.clones/parked/.git/layout-parked-pending
printf '{"since":"2026-12-02T07:00:00Z","coordinator":"%s/.worktrees/coordinator"}\n' "$FMAIN" > "$PARKED_MARK"
echo dirt > "$FMAIN/.clones/parked/dirt"
run pretool sid-me parked docs/a.md;           check "a parked clone's edit, dirty -> blocked" 2 "$RC"
case $OUT in *"is PARKED"*"Work in $FMAIN/.worktrees/coordinator, not here."*) : ;; *) echo "FAIL  the parked refusal must name the coordinator's tree: $OUT"; FAILED=1 ;; esac
echo 'not json' > "$PARKED_MARK"
run pretool sid-me parked docs/a.md;           check "a parked clone's edit, its marker unreadable as JSON -> still blocked" 2 "$RC"
case $OUT in *"the \`coordinator\` entry of $FMAIN/.git/builder-pool.json."*) : ;; *) echo "FAIL  an unparsed marker's refusal must name the registry's coordinator entry: $OUT"; FAILED=1 ;; esac
# the cutover's restore runs FROM the parked clone (463 T119), so its make run there is refused nothing
OUT=$(printf '{"session_id":"sid-me","tool_name":"Bash","tool_input":{"command":"cd %s && make layout-restore STEP=cutover"}}' "$FMAIN/.clones/parked" \
      | CLONE_MAIN="$FMAIN" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "make layout-restore STEP=cutover in a parked clone -> allowed" 0 $?
rm -rf "$FMAIN/.clones/parked"

# stale-base: a dedicated main advanced one commit past its clone
FMAIN2=$TMP/main2; git init -q "$FMAIN2"; git -C "$FMAIN2" config user.email t@t; git -C "$FMAIN2" config user.name t
echo a > "$FMAIN2/f"; git -C "$FMAIN2" add f; git -C "$FMAIN2" commit -qm a
# GUARD_EDIT_OK: feature 212 - the fixture carries a `scripts/sync-with-main.sh` that fast-forwards
# from its origin, TRACKED so the clone stays clean: the guard now runs that command itself on a
# clean clone that fell behind and lets the edit proceed, told, instead of refusing it.
mkdir -p "$FMAIN2/scripts"; printf '#!/bin/sh\ngit pull -q --ff-only origin HEAD\n' > "$FMAIN2/scripts/sync-with-main.sh"; chmod +x "$FMAIN2/scripts/sync-with-main.sh"
git -C "$FMAIN2" add scripts; git -C "$FMAIN2" commit -qm stub
mkdir -p "$FMAIN2/.clones"; git clone -q "$FMAIN2" "$FMAIN2/.clones/miscellaneous"
echo b > "$FMAIN2/f"; git -C "$FMAIN2" commit -qam b   # advance main past the clone
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FMAIN2" \
      | CLONE_MAIN="$FMAIN2" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "canonical clone behind main -> synced in, edit allowed (feature 212)" 0 $?
case $OUT in *"merged in"*) echo "ok    ...and the session is told main was merged in" ;; *) echo "FAIL  the permit did not say main was merged in: $OUT"; FAILED=1 ;; esac
[ "$(git -C "$FMAIN2/.clones/miscellaneous" rev-parse HEAD)" = "$(git -C "$FMAIN2" rev-parse HEAD)" ] && echo "ok    ...and the clone is at main's tip" || { echo "FAIL  the clone was not fast-forwarded"; FAILED=1; }
# feature 385 T30 (the round arbiter on red-gate@2026-10-18T12:36:36Z): ...but NOT under a running make - a clean clone whose gate
# runs falls behind main mid-turn, and the next tool call must neither merge main under the gate nor refuse the call
echo c > "$FMAIN2/f"; git -C "$FMAIN2" commit -qam c   # main moves again
BEFORE=$(git -C "$FMAIN2/.clones/miscellaneous" rev-parse HEAD)
(cd "$FMAIN2/.clones/miscellaneous" && exec -a make sleep 120) & GATEPID=$!
argv_make "$GATEPID"
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FMAIN2" \
      | CLONE_MAIN="$FMAIN2" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); RC=$?
kill "$GATEPID" 2>/dev/null; wait "$GATEPID" 2>/dev/null
check "a clean clone behind main with a live make -> nothing merged, nothing refused (385 T30)" 0 "$RC"
[ "$(git -C "$FMAIN2/.clones/miscellaneous" rev-parse HEAD)" = "$BEFORE" ] && [ -z "$(git -C "$FMAIN2/.clones/miscellaneous" status --porcelain)" ] && echo "ok    ...HEAD and the working tree unchanged under the run" || { echo "FAIL  main was merged under a running make"; FAILED=1; }
case $OUT in *"a make runs in it"*) echo "ok    ...and the session is told the merge waits" ;; *) echo "FAIL  no notice of the held merge: $OUT"; FAILED=1 ;; esac

# ...but a clone that is merely AHEAD of main (the normal state right after committing your own
# work, before the push back) must keep working. The equality test this replaced blocked it, which
# deadlocked every multi-commit work unit - GM-reported 2026-07-25, a feature's per-step commits.
FMAIN3=$TMP/main3; git init -q "$FMAIN3"; git -C "$FMAIN3" config user.email t@t; git -C "$FMAIN3" config user.name t
echo a > "$FMAIN3/f"; git -C "$FMAIN3" add f; git -C "$FMAIN3" commit -qm a
mkdir -p "$FMAIN3/scripts"; printf '#!/bin/sh\ngit pull -q --ff-only origin HEAD\n' > "$FMAIN3/scripts/sync-with-main.sh"; chmod +x "$FMAIN3/scripts/sync-with-main.sh"
git -C "$FMAIN3" add scripts; git -C "$FMAIN3" commit -qm stub   # GUARD_EDIT_OK: feature 212 - the same stub, so the DIVERGED case proves a sync that cannot fast-forward still refuses
mkdir -p "$FMAIN3/.clones"; git clone -q "$FMAIN3" "$FMAIN3/.clones/miscellaneous"
git -C "$FMAIN3/.clones/miscellaneous" config user.email t@t; git -C "$FMAIN3/.clones/miscellaneous" config user.name t
echo c > "$FMAIN3/.clones/miscellaneous/f"; git -C "$FMAIN3/.clones/miscellaneous" commit -qam c  # clone ahead, tree clean
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FMAIN3" \
      | CLONE_MAIN="$FMAIN3" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "canonical clone AHEAD of main, clean -> allowed" 0 $?

# a DIVERGED clone (each side has a commit the other lacks) is still stale and must block
git -C "$FMAIN3" commit -q --allow-empty -m d   # main advances too, after the clone's own commit
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FMAIN3" \
      | CLONE_MAIN="$FMAIN3" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "canonical clone diverged from main -> sync-in block" 2 $?

# GUARD_EDIT_OK: feature 468 T245 - RED FIRST: a sync-in whose MERGE stops on a conflict is aborted by the hook, the tree left as it was
# and the files that stopped it named (twice on 2026-12-05 the coordinator's tree was left mid-merge for a hand abort)
FCONF=$TMP/main-conflict; git init -q "$FCONF"; git -C "$FCONF" config user.email t@t; git -C "$FCONF" config user.name t
echo a > "$FCONF/f"; git -C "$FCONF" add f; git -C "$FCONF" commit -qm a
mkdir -p "$FCONF/scripts"; printf '#!/bin/sh\ngit -c user.name=t -c user.email=t@t pull -q --no-rebase origin HEAD\n' > "$FCONF/scripts/sync-with-main.sh"; chmod +x "$FCONF/scripts/sync-with-main.sh"
git -C "$FCONF" add scripts; git -C "$FCONF" commit -qm stub
mkdir -p "$FCONF/.clones"; git clone -q "$FCONF" "$FCONF/.clones/miscellaneous"; FCC=$FCONF/.clones/miscellaneous
git -C "$FCC" config user.email t@t; git -C "$FCC" config user.name t
echo ours > "$FCC/f"; git -C "$FCC" commit -qam ours
echo theirs > "$FCONF/f"; git -C "$FCONF" commit -qam theirs
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/a.txt"}}' "$FCC" \
      | CLONE_MAIN="$FCONF" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "a sync-in whose merge conflicts -> refused, the merge aborted (468 T245)" 2 $?
case $OUT in *"stopped on a conflict in f and was aborted"*) echo "ok    ...and the refusal names the file and the abort" ;; *) echo "FAIL  the refusal did not name the aborted merge: $OUT"; FAILED=1 ;; esac
! git -C "$FCC" rev-parse -q --verify MERGE_HEAD >/dev/null && [ -z "$(git -C "$FCC" status --porcelain)" ] && echo "ok    ...and the clone is left as it was" || { echo "FAIL  the clone was left mid-merge"; FAILED=1; }

# 463 T100: the new layout's coordinator tree tracks develop - a clean tree holding main but not develop's tip is brought to it by its
# sync, and refused, naming develop, where that sync cannot move it (a diverged tree); today's clone is judged against main alone
FMAINDEV=$TMP/main-develop; git init -q "$FMAINDEV"; git -C "$FMAINDEV" config user.email t@t; git -C "$FMAINDEV" config user.name t
echo a > "$FMAINDEV/f"; printf '.worktrees/\n' > "$FMAINDEV/.gitignore"
mkdir -p "$FMAINDEV/scripts"; printf '#!/bin/sh\ngit merge -q --ff-only refs/heads/develop\n' > "$FMAINDEV/scripts/sync-with-main.sh"; chmod +x "$FMAINDEV/scripts/sync-with-main.sh"
git -C "$FMAINDEV" add -A; git -C "$FMAINDEV" commit -qm a
CODEV=$FMAINDEV/.worktrees/coordinator; git -C "$FMAINDEV" worktree add -q --detach "$CODEV"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' "$CODEV" > "$FMAINDEV/.git/builder-pool.json"
( cd "$CODEV" && echo d > d && git add d && git -c user.email=t@t -c user.name=t commit -qm promoted && git update-ref refs/heads/develop HEAD && git checkout -q --detach HEAD~1 )
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/a.txt"}}' "$CODEV" \
      | CLONE_MAIN="$FMAINDEV" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "the coordinator's tree behind develop -> synced in, edit allowed (463 T100)" 0 $?
case $OUT in *"BEHIND develop, so develop was merged in"*) echo "ok    ...and the session is told develop was merged in" ;; *) echo "FAIL  the permit did not say develop was merged in: $OUT"; FAILED=1 ;; esac
( cd "$CODEV" && git checkout -q --detach HEAD~1 && echo e > e && git add e && git -c user.email=t@t -c user.name=t commit -qm own )
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/a.txt"}}' "$CODEV" \
      | CLONE_MAIN="$FMAINDEV" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "the coordinator's tree diverged from develop -> sync-in block (463 T100)" 2 $?
case $OUT in *"but behind develop, a stale base"*) echo "ok    ...and the refusal names develop" ;; *) echo "FAIL  the refusal did not name develop: $OUT"; FAILED=1 ;; esac

# ---- sync-with-main.sh refuses an old-shape clone ---------------------------------------------
# 476 T56 retired the old shape's FORBIDDEN clone names with the clones: a tree outside <main>/.worktrees/ is refused whole, by
# the refusal that names where the procedure runs (476 T12's repair r294: this case asserted the retired FORBIDDEN wording)
OUT=$(cd "$FMAIN/.clones/gm-assistant" && CLONE_MAIN="$FMAIN" "$SYNC" sync-in 2>&1); RC=$?
check "procedure refuses to run from .clones/gm-assistant (476 T56)" 1 "$RC"
case $OUT in *"is not a tree under $FMAIN/.worktrees/"*) : ;; *) echo "FAIL  procedure refusal does not name .worktrees/: $OUT"; FAILED=1 ;; esac

# ---- sync-with-main.sh establishes repo-local git config itself (GUARD_EDIT_OK: new test case) --
# A fresh checkout of main lacks receive.denyCurrentBranch=updateInstead and a fresh clone copies
# no committer identity; both refused the split repository's first push (2026-08-25). The procedure
# now sets them, so a bare fixture must push cleanly and end up configured. Built in the new shape (476 T12's repair r294; the
# old shape's .clones/bare was refused whole since 476 T56): the tree is a worktree under main's .worktrees/, sharing main's config,
# and main's origin is itself, so the tree's origin/main is the fixture main's own.
FMAIN5=$TMP/main5
git init -q -b main "$FMAIN5"   # the push-time guards check against origin/main, so the fixture's branch must be main
( export GIT_AUTHOR_NAME=Eli GIT_AUTHOR_EMAIL=eli@t GIT_COMMITTER_NAME=Eli GIT_COMMITTER_EMAIL=eli@t
  echo m0 > "$FMAIN5/f"; printf '.worktrees/\n' > "$FMAIN5/.gitignore"; git -C "$FMAIN5" add f .gitignore; git -C "$FMAIN5" commit -qm m0 )
git -C "$FMAIN5" remote add origin "$FMAIN5"; git -C "$FMAIN5" fetch -q origin
WT5=$FMAIN5/.worktrees/bare; git -C "$FMAIN5" worktree add -q --detach "$WT5"
cp -r "$HERE/../../scripts" "$WT5/scripts"; printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$(cd "$HERE/../.." && pwd)/scripts/gates/l7r-gate.sh" > "$WT5/scripts/gates/l7r-gate.sh"   # the fixture has no rust/, so the gate is the real one; the push runs review-gate.sh and check-duplicate-defs.py from the tree
mkdir -p "$WT5/pool/x" && echo 'def a(): return 1' > "$WT5/pool/x/a.py"   # check-duplicate-defs refuses to scan nothing
# the push's process-idents row reads every setting in scripts/ against the citation baseline, so its scripts/ rows go with the scripts
# (repair r316, as r315 for test-sync-with-main.sh; its other rows name files this fixture lacks, which the check refuses as stale)
mkdir -p "$WT5/docs/settings" && { grep -E '"file": ?"scripts/' "$HERE/../../docs/settings/process-citation-baseline.jsonl" > "$WT5/docs/settings/process-citation-baseline.jsonl" || true; }; cited_idents "$WT5"
( export GIT_AUTHOR_NAME=x GIT_AUTHOR_EMAIL=x@t GIT_COMMITTER_NAME=x GIT_COMMITTER_EMAIL=x@t
  echo c1 > "$WT5/g"; git -C "$WT5" add g scripts pool docs; git -C "$WT5" commit -qm c1 )
( cd "$WT5" && scripts/gates/l7r-gate.sh stamp --write hooks && scripts/gates/l7r-gate.sh stamp --write diagram )   # the commit changes scripts/, and a scripts/ change pushes only behind a green hooks-test stamp (GUARD_EDIT_OK: fixture follows the new gate)
[ -z "$(git -C "$FMAIN5" config --get receive.denyCurrentBranch || true)" ] || { echo "FAIL  fixture: main5 already had denyCurrentBranch"; FAILED=1; }
[ -z "$(git -C "$FMAIN5" config --local --get user.email || true)" ] || { echo "FAIL  fixture: main5 already had an identity"; FAILED=1; }
OUT=$(cd "$WT5" && HOME=$TMP CLONE_MAIN="$FMAIN5" CLONE_GITHUB="$FMAIN5" "$SYNC" push 2>&1); RC=$?   # CLONE_GITHUB: the fixture main stands in for GitHub (GUARD_EDIT_OK: feature 130 made origin = GitHub)
check "procedure push from a bare fixture (no updateInstead, no identity) succeeds" 0 "$RC"
[ "$(git -C "$FMAIN5" config --get receive.denyCurrentBranch)" = updateInstead ] || { echo "FAIL  procedure did not set updateInstead on main: $OUT"; FAILED=1; }
[ "$(git -C "$WT5" config --get user.email)" = eli@t ] || { echo "FAIL  procedure did not set the tree's identity from main's tip author: $OUT"; FAILED=1; }
[ "$(git -C "$FMAIN5" log -1 --format=%s)" = c1 ] || { echo "FAIL  push-to-checkout did not land on main5: $OUT"; FAILED=1; }

# ---- prompt-mode: the .specify/feature.json re-track guard -------------------------------------
# The pointer must stay gitignored. common.sh resolves FEATURE_DIR from it at priority 2, ABOVE the
# SPECIFY_FEATURE env var at priority 3, so a TRACKED copy merges between concurrent sessions and
# silently redirects setup-plan/setup-tasks/implement into a PEER's specs/NNN-*/ while
# CURRENT_BRANCH still reads correctly (measured on features 115/116, 2026-08-16).
# stub <clone> [body]: the clone's own scripts/sync-with-main.sh, a stub that succeeds unless given another body (467 T21)
stub() { mkdir -p "$1/scripts"; printf '#!/usr/bin/env bash\n%s\n' "${2:-exit 0}" > "$1/scripts/sync-with-main.sh"; chmod +x "$1/scripts/sync-with-main.sh"; }
FMAIN4=$TMP/main4
git init -q "$FMAIN4"
git -C "$FMAIN4" config user.email t@t; git -C "$FMAIN4" config user.name t
echo m0 > "$FMAIN4/f"; git -C "$FMAIN4" add f; git -C "$FMAIN4" commit -qm m0
mkdir -p "$FMAIN4/.clones/.session-clones"
git clone -q "$FMAIN4" "$FMAIN4/.clones/fjclone"
FJC=$FMAIN4/.clones/fjclone
git -C "$FJC" config user.email t@t; git -C "$FJC" config user.name t
mkdir -p "$FJC/.specify"
echo '{"feature_directory":"specs/999-peer"}' > "$FJC/.specify/feature.json"
git -C "$FJC" add -f .specify/feature.json; git -C "$FJC" commit -qm "track the pointer"
echo scratch > "$FJC/scratch"   # dirty: the hook refreshes only the mirror, through the stub
stub "$FJC"
printf '%s' "$FJC" > "$FMAIN4/.clones/.session-clones/sid-fj"

OUT=$(printf '{"session_id":"sid-fj"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1); RC=$?
check "tracked feature.json -> prompt still exits 0 (warn, never block)" 0 "$RC"
case $OUT in *"feature.json is TRACKED"*) printf 'ok    tracked feature.json is named in the warning\n' ;;
             *) printf 'FAIL  tracked feature.json produced no warning\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
case $OUT in *"git rm --cached"*) printf 'ok    warning carries the fix command\n' ;;
             *) printf 'FAIL  warning omits the fix command\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
# 467 T21: a fixture clone carries a sync script, so its prompt's mirror refresh succeeds - a case asserts through a refresh that
# worked, never one that FAILED for want of a script (the silent-failure notices have their own cases below)
nofail() { case $OUT in *"FAILED"*) printf 'FAIL  %s: the prompt failed a sync\n      out: %s\n' "$1" "$OUT"; FAILED=1 ;; *) printf 'ok    %s: no sync FAILED\n' "$1" ;; esac; }
nofail "the tracked feature.json case"

# a CLEAN clone with a make run going in it is mid-task too: the merge waits for the run (feature 310, 2026-10-02 - a gate
# was merged under and failed on a test file the merge rewrote). The fake run is a process named make, working in the clone.
git clone -q "$FMAIN4" "$FMAIN4/.clones/runclone"
RUNC=$FMAIN4/.clones/runclone
echo '*' >> "$RUNC/.git/info/exclude"   # the hook writes the clone's local settings, gitignored in a real clone
stub "$RUNC"   # untracked and excluded: the clone stays clean
printf '%s' "$RUNC" > "$FMAIN4/.clones/.session-clones/sid-run"
(cd "$RUNC" && exec -a make sleep 120) & RUNPID=$!
argv_make "$RUNPID"
OUT=$(printf '{"session_id":"sid-run"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1); RC=$?
kill "$RUNPID" 2>/dev/null; wait "$RUNPID" 2>/dev/null
check "a clean clone with a live make -> prompt exits 0" 0 "$RC"
case $OUT in *"has a make run going"*"clone merge skipped"*) printf 'ok    a live make in the clone skips the merge\n' ;;
             *) printf 'FAIL  a clean clone with a live make was not held from the merge\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
nofail "the live make case"
OUT=$(printf '{"session_id":"sid-run"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"make run going"*) printf 'FAIL  a clone with no run was held as if one ran\n      out: %s\n' "$OUT"; FAILED=1 ;;
             *) printf 'ok    with the run gone, the clean clone is not held\n' ;; esac
nofail "the run-gone case"
# feature 385 T30: the gate's OWN lock holds the merge too (a live gate named in <git dir>/gate.lock), HEAD unchanged
mkdir -p "$RUNC/scripts/gates"; printf '#!/usr/bin/env bash\nexec "%s" "$@"\n' "$HERE/../../scripts/gates/l7r-gate.sh" > "$RUNC/scripts/gates/l7r-gate.sh"; chmod +x "$RUNC/scripts/gates/l7r-gate.sh"
(exec -a make bash -c 'sleep 120; :' done) & GLPID=$!
argv_make "$GLPID"
printf '{"pid": %s, "t": 0}' "$GLPID" > "$RUNC/.git/gate.lock"
BEFORE=$(git -C "$RUNC" rev-parse HEAD)
OUT=$(printf '{"session_id":"sid-run"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
pkill -P "$GLPID" 2>/dev/null; kill "$GLPID" 2>/dev/null; wait "$GLPID" 2>/dev/null; rm -f "$RUNC/.git/gate.lock"
case $OUT in *"clone merge skipped"*) printf 'ok    a live gate lock holds the prompt path off the merge (385 T30)\n' ;;
             *) printf 'FAIL  the prompt path merged under a gate lock\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
[ "$(git -C "$RUNC" rev-parse HEAD)" = "$BEFORE" ] && [ -z "$(git -C "$RUNC" status --porcelain)" ] && printf 'ok    ...HEAD and the working tree unchanged under the lock\n' || { printf 'FAIL  HEAD moved under the lock\n'; FAILED=1; }

# feature 444 T36: the only session syncs nothing - no merge, no mirror refresh, no line - and HEAD stays where it was
BEFORE=$(git -C "$RUNC" rev-parse HEAD)
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1); RC=$?
check "the only session -> prompt exits 0" 0 "$RC"
case $OUT in *"clone-sync:"*) printf 'FAIL  the only session was synced\n      out: %s\n' "$OUT"; FAILED=1 ;;
             *) [ "$(git -C "$RUNC" rev-parse HEAD)" = "$BEFORE" ] && printf 'ok    the only session syncs nothing and says nothing (444 T36)\n' || { printf 'FAIL  HEAD moved for the only session\n'; FAILED=1; } ;; esac

# 461 T20 (D9): a line the landing lane owes the coordinator past its read mark is printed on the next prompt - the only session's
# too - once, and the mark moved, so a killed `make lane-wait` loses nothing and a re-armed one does not print it again
mkdir -p "$RUNC/.git/l7r-lane"
printf '%s\n' '{"event": "owed", "batch": "461-1", "line": "lane: batch 461-1 landed - 461 T01 (1 change(s), 1 run(s), 4.2 minutes)"}' > "$RUNC/.git/l7r-lane/lane.jsonl"
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in "lane: batch 461-1 landed - 461 T01 (1 change(s), 1 run(s), 4.2 minutes)") printf 'ok    an unread lane line is printed on the prompt (461 T20)\n' ;;
             *) printf 'FAIL  the unread lane line was not printed\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"lane:"*) printf 'FAIL  the lane line was printed twice\n      out: %s\n' "$OUT"; FAILED=1 ;;
             *) printf 'ok    ...once: the read mark moved past it\n' ;; esac
# 461 T152: a standing hold on the lane (make lane-hold) is named in one line at the prompt - the only session's too; 468 T107: once
# until another hold stands; a subagent's prompt, and a lane with no hold, say nothing of it
printf '{"utc": "%s", "reason": "the hand landing of T101", "who": "the tree c"}\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$RUNC/.git/l7r-lane/hold.json"
HELD="lane: the lane is HELD (0 min, by the tree c: the hand landing of T101), 0 hand-in(s) waiting under it - no runner starts until: make -C $RUNC lane-release"
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
check "a standing lane hold is named on the prompt (461 T152)" "$HELD" "$OUT"
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
check "...and not again while it is unchanged (468 T107)" "" "$OUT"
OUT=$(printf '{"session_id":"sid-run","agent_id":"a1b2"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
check "...and not on a subagent's prompt" "" "$OUT"
rm "$RUNC/.git/l7r-lane/hold.json"
OUT=$(printf '{"session_id":"sid-run"}' \
      | L7R_SOLO=1 CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
check "...nor once the hold is released" "" "$OUT"
rm -rf "$RUNC/.git/l7r-lane"

# 451 T170, 468 T107: an unchanged mid-task notice is said in full once, then not again - rendered here so the message budget check
# holds its wording (the guard's own test pins the rule). The clone's sync script is a stub that succeeds, so the mirror refresh is
# reported done; the stub, untracked, makes the clone mid-task.
git clone -q "$FMAIN4" "$FMAIN4/.clones/midclone"
MIDC=$FMAIN4/.clones/midclone
stub "$MIDC"
printf '%s' "$MIDC" > "$FMAIN4/.clones/.session-clones/sid-mid"
OUT=$(printf '{"session_id":"sid-mid"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"has uncommitted work (mid-task) - clone merge skipped; mirror refreshed. Finish"*) printf 'ok    a mid-task prompt says the notice in full first (451 T170)\n' ;;
             *) printf 'FAIL  the first mid-task prompt did not say the notice in full\n      out: %s\n' "$OUT"; FAILED=1 ;; esac
OUT=$(printf '{"session_id":"sid-mid"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"mid-task"*) printf 'FAIL  the unchanged mid-task notice was said again\n      out: %s\n' "$OUT"; FAILED=1 ;;
             *) printf 'ok    ...and the unchanged notice not again on the next prompt (468 T107)\n' ;; esac

# 494 T45: the staged coordinator's prompt says it took develop, rendered here so the message check reads the wording
FSTAGED=$TMP/main-staged; git init -q "$FSTAGED"; git -C "$FSTAGED" config user.email t@t; git -C "$FSTAGED" config user.name t
mkdir -p "$FSTAGED/docs/settings"; printf '.worktrees/\n.claude/\n' > "$FSTAGED/.gitignore"; printf '{\n  "hand-in-base": {\n    "state": "staged"\n  }\n}\n' > "$FSTAGED/docs/settings/switches.json"
stub "$FSTAGED"; git -C "$FSTAGED" add -A; git -C "$FSTAGED" commit -qm base; git -C "$FSTAGED" update-ref refs/heads/develop HEAD
git -C "$FSTAGED" worktree add -q --detach "$FSTAGED/.worktrees/coordinator"
printf '{"trees": [{"tree": "%s", "feature": "", "tasks": ["coordinator"], "since": "t"}]}\n' "$FSTAGED/.worktrees/coordinator" > "$FSTAGED/.git/builder-pool.json"
OUT=$(printf '{"session_id":"sid-staged"}' | CLONE_MAIN="$FSTAGED" CLONE_GITHUB="$FSTAGED" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"auto-synced $FSTAGED/.worktrees/coordinator with develop (git)"*) echo "ok    the staged coordinator's prompt names develop (494 T45)" ;; *) echo "FAIL  the staged coordinator's prompt did not name develop: $OUT"; FAILED=1 ;; esac

# 467 T21: A SYNC SCRIPT THAT FAILS SILENTLY IS SAID AS WHICH SILENCE (451 T268), rendered here so the message check reads every
# wording; the guard's own test pins the rule. Each of the four, in both notices: the clean clone's sync-in and, mid-task (a tracked
# file edited), the mirror refresh. The script missing, then not executable (no race: nothing replaces it while it starts), then
# run and exiting 7 with no word, then killed by a signal.
git clone -q "$FMAIN4" "$FMAIN4/.clones/failclone"
FAILC=$FMAIN4/.clones/failclone
echo '*' >> "$FAILC/.git/info/exclude"   # the script and the hook's local settings leave the clone clean
printf '%s' "$FAILC" > "$FMAIN4/.clones/.session-clones/sid-fail"
SCRIPT=scripts/sync-with-main.sh
silent() { # silent <label> <the words after the colon>; the script as the caller left it, then the same mid-task
  OUT=$(printf '{"session_id":"sid-fail"}' | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
  check "$1: the sync-in notice says so" "clone-sync: auto sync-in FAILED in $FAILC - resolve before modifying the repo: $2" "$OUT"
  echo edit >> "$FAILC/f"
  OUT=$(printf '{"session_id":"sid-fail"}' | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
  git -C "$FAILC" checkout -q -- f
  check "$1: the mirror refresh notice says so" "clone-sync: $FAILC has uncommitted work (mid-task) - clone merge skipped; mirror refresh FAILED: $2. Finish, then run scripts/sync-with-main.sh done" "$OUT"
}
silent "a missing sync script" "$SCRIPT could not be started (No such file or directory (os error 2))"
stub "$FAILC"; chmod -x "$FAILC/$SCRIPT"
silent "a sync script not executable" "$SCRIPT could not be started (Permission denied (os error 13))"
stub "$FAILC" 'exit 7'
silent "a sync script that exits 7 saying nothing" "$SCRIPT exited 7 and said nothing - run $SCRIPT by hand to see why"
stub "$FAILC" 'kill -9 $$'
silent "a sync script a signal ends" "$SCRIPT said nothing and gave no exit code (a signal ended it?) - run $SCRIPT by hand to see why"

# once per session - a warning that repeats every prompt is noise the GM learns to skip
OUT=$(printf '{"session_id":"sid-fj"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"feature.json is TRACKED"*) printf 'FAIL  warning repeated (should be once per session)\n'; FAILED=1 ;;
             *) printf 'ok    warning is once per session\n' ;; esac

# and it must stay SILENT once the pointer is properly untracked, or it is a permanent false alarm
git -C "$FJC" rm -q --cached .specify/feature.json; git -C "$FJC" commit -qm untrack
rm -f "$FMAIN4/.clones/.session-clones/sid-fj.feature-json-notice"
OUT=$(printf '{"session_id":"sid-fj"}' \
      | CLONE_MAIN="$FMAIN4" CLONE_GITHUB="$FMAIN4" CLONE_SESSIONS_DIR="$SESS" "$HOOK" prompt 2>&1)
case $OUT in *"feature.json is TRACKED"*) printf 'FAIL  warning fires on an UNTRACKED pointer\n      out: %s\n' "$OUT"; FAILED=1 ;;
             *) printf 'ok    silent when the pointer is untracked\n' ;; esac

# A STRAY COMMIT IN THE MIRROR IS NAMED AS SUCH, NOT REPORTED AS THE CLONE BEING STALE (feature 168).
# The mirror only ever fast-forwards from GitHub, so its HEAD is normally main's tip - but a bare
# `cd /diagram` that leaks into the next command commits INTO it, and then every clean clone is told
# it is stale and sent at `sync-in`, which fetches GitHub, finds nothing new and reports success.
# Happened twice on 2026-08-30. Here the mirror HAS an origin/main and its HEAD is ahead of it.
GH=$TMP/github.git; git init -q --bare "$GH"
git -C "$GH" symbolic-ref HEAD refs/heads/main   # without this the clone lands on `master` and has no origin/main
SEED=$TMP/seed; git init -q "$SEED"; git -C "$SEED" config user.email t@t; git -C "$SEED" config user.name t
echo a > "$SEED/f"; git -C "$SEED" add f; git -C "$SEED" commit -qm a
git -C "$SEED" branch -M main; git -C "$SEED" push -q "$GH" main
FSTRAY=$TMP/main-stray; git clone -q "$GH" "$FSTRAY"; git -C "$FSTRAY" config user.email t@t; git -C "$FSTRAY" config user.name t
mkdir -p "$FSTRAY/.clones"; git clone -q "$FSTRAY" "$FSTRAY/.clones/miscellaneous"
# the control FIRST, on the very same fixture: mirror at origin/main, clone at the tip
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FSTRAY" \
      | CLONE_MAIN="$FSTRAY" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); check "mirror at origin/main, clone at tip -> allowed" 0 $?
echo stray > "$FSTRAY/f"; git -C "$FSTRAY" commit -qam "stray commit made in the mirror"   # the leak
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FSTRAY" \
      | CLONE_MAIN="$FSTRAY" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); RC=$?
check "stray commit in the mirror -> blocked" 2 $RC
case "$OUT" in
  *"STRAY COMMIT"*) printf 'ok    the refusal names the stray commit rather than blaming the clone\n' ;;
  *) printf 'FAIL  a stray mirror commit was reported as a stale clone\n      out: %s\n' "$OUT"; FAILED=1 ;;
esac
case "$OUT" in
  *"NOT fix"*) printf 'ok    it says sync-in cannot fix this\n' ;;
  *) printf 'FAIL  the refusal still sends the session at sync-in, which cannot help\n      out: %s\n' "$OUT"; FAILED=1 ;;
esac
# and a clone that is genuinely stale against a CLEAN mirror still gets the ordinary refusal
git -C "$FSTRAY" reset -q --hard origin/main; git -C "$FSTRAY" commit -q --allow-empty -m real
git -C "$FSTRAY" push -q "$GH" main; git -C "$FSTRAY" fetch -q origin
OUT=$(printf '{"session_id":"sid-me","tool_input":{"file_path":"%s/.clones/miscellaneous/a.txt"}}' "$FSTRAY" \
      | CLONE_MAIN="$FSTRAY" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1); RC=$?
check "genuinely stale clone against a clean mirror -> still the sync-in block" 2 $RC
case "$OUT" in
  *"STRAY COMMIT"*) printf 'FAIL  a genuinely stale clone was reported as a stray mirror commit\n'; FAILED=1 ;;
  *"stale base"*)   printf 'ok    a genuinely stale clone still gets the sync-in refusal\n' ;;
  *) printf 'FAIL  unexpected refusal for a stale clone\n      out: %s\n' "$OUT"; FAILED=1 ;;
esac

# ---- the BEHIND-MAIN notice (GM 2026-09-05) -----------------------------------------------------
# GUARD_EDIT_OK: the companion cases for a new guard branch (constitution XVIII - a guard without one
# turns the gate red). The case it covers is the one the other two mechanisms leave open: a CLEAN
# clone that is behind is REFUSED above, and the prompt hook merges main in on every message, but a
# DIRTY clone during a long autonomous stretch gets neither - no message fires the prompt hook, and
# dirty work is sacred so nothing blocks it. It is TOLD instead, because a merge mid-diagnosis
# changes the code under test underneath the session.
BM=$TMP/behind; mkdir -p "$BM"
git init -q --bare "$BM/remote.git"; git -C "$BM/remote.git" symbolic-ref HEAD refs/heads/main
git clone -q "$BM/remote.git" "$BM/main" 2>/dev/null
git -C "$BM/main" config user.email t@t; git -C "$BM/main" config user.name t
printf '.clones/\n' > "$BM/main/.gitignore"; echo one > "$BM/main/f"
git -C "$BM/main" add -A; git -C "$BM/main" commit -qm one; git -C "$BM/main" push -q origin HEAD:main
git clone -q "$BM/remote.git" "$BM/main/.clones/work" 2>/dev/null
git -C "$BM/main/.clones/work" config user.email t@t; git -C "$BM/main/.clones/work" config user.name t
mkdir -p "$BM/main/.clones/.session-clones"
printf '%s' "$BM/main/.clones/work" > "$BM/main/.clones/.session-clones/sid-bm"
mkdir -p "$BM/main/l7r/diagram"
echo x > "$BM/main/l7r/diagram/mod.py"
git -C "$BM/main" add -A; git -C "$BM/main" commit -qm engine
git -C "$BM/main" push -q origin HEAD:main; git -C "$BM/main" fetch -q origin
git -C "$BM/main/.clones/work" fetch -q origin
echo dirty > "$BM/main/.clones/work/scratch.txt"

bm() {
  OUT=$(printf '{"session_id":"sid-bm","tool_name":"%s","tool_input":{"command":"%s"}}' "${2:-Bash}" "$1" \
        | CLONE_MAIN="$BM/main" CLONE_SESSIONS_DIR="$SESS" "$HOOK" pretool 2>&1)
  # GUARD_EDIT_OK: no CLONE_BEHIND_FETCH_AGE any more - the notice makes no network call at all, so
  # there is nothing to throttle and no seam to set. It reads the mirror's origin/main, which
  # sync-with-main refreshes on every message AND after every push.
}
bm_notice() { bm "$1" "${3:-Bash}"; case "$OUT" in *"BEHIND MAIN"*) printf 'ok    %s\n' "$2" ;; *) printf 'FAIL  %s\n      out: %s\n' "$2" "$OUT"; FAILED=1 ;; esac; }
bm_silent() { bm "$1" "${3:-Bash}"; case "$OUT" in "") printf 'ok    %s\n' "$2" ;; *) printf 'FAIL  %s (expected silence)\n      out: %s\n' "$2" "$OUT"; FAILED=1 ;; esac; }

bm_notice "make quick"                  "a test invocation on a dirty, behind clone is told"
bm_notice "make rust-test CRATE=x"      "a TARGETED test is told too - the GM asked for any type of test"
bm_notice "cd /x && make quick ALL=1"   "a target past a cd and a variable still counts"
bm_silent "grep -n 'make quick' README" "a MENTION is not an invocation"
bm_silent "make switches"               "a non-test target says nothing"
bm_silent "echo hello"                  "an unrelated command says nothing"
bm_silent "make quick" "an Edit is not a Bash command" Edit
bm "make quick"; case "$OUT" in
  *"changed file(s) are ENGINE paths"*) printf 'ok    the notice says whether the gap touches ENGINE paths\n' ;;
  *) printf 'FAIL  the notice does not distinguish an engine change\n      out: %s\n' "$OUT"; FAILED=1 ;;
esac
git -C "$BM/main/.clones/work" merge -q origin/main
bm_silent "make quick"                  "a clone that is UP TO DATE says nothing"
echo mine > "$BM/main/.clones/work/mine.txt"
git -C "$BM/main/.clones/work" add -A; git -C "$BM/main/.clones/work" commit -qm mine
bm_silent "make quick"                  "a clone merely AHEAD is not behind - the 2026-07-25 deadlock"
rm -f "$BM/main/.clones/work/scratch.txt" "$BM/main/.clones/work/mine.txt"
git -C "$BM/main/.clones/work" checkout -q -- . 2>/dev/null || true
bm_silent "make quick"                  "a CLEAN clone is left to the stale-base refusal, not told twice"

# THE TARGET LIST IS A CACHE, NOT A ROSTER (constitution Principle X clause 14). The hook carries a
# literal so it costs nothing on a hook that fires for every tool call; the TRUTH is derived here from
# the skill Makefile: a name in the hook's list that no target bears fails the crate's
# `every_test_target_named_is_a_target_of_the_makefile` (feature 449 T213; pytest's targets, whose
# derivation from recipes running pytest stood here since T052, left with it).

[ -n "${LIVE_PID:-}" ] && kill "$LIVE_PID" 2>/dev/null; true
rm -rf "$TMP"
echo "-----"
[ "$FAILED" = 0 ] && echo "all clone-sync-hook tests passed" || { echo "SOME TESTS FAILED"; exit 1; }
