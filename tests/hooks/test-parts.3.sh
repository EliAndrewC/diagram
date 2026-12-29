#!/usr/bin/env bash
# test-parts.3.sh - the third shard of parts.sh's suite (feature 451 T281): THE RENDERED GUARD MESSAGES, A TREE AT A TIME. The real
# `make hooks-test` and `make guard-messages` recipes run in a fixture repository of stub guards with a second worktree beside its
# main one, as two builders' trees sit beside each other under the checkout's `.worktrees/` (where they stand is no matter here: each
# tree's store is its own git directory's). The store of rendered messages lay in the git COMMON directory,
# so (a) one tree's run replaced another's renderings - `make guard-messages` then said nothing was owed for the wording that tree's
# own red hooks-test had just named - and (b) a tree's check went red on the wordings of a guard only the other tree holds (both seen
# 2026-11-26, both reproduced here on the code before the fix). The suites' stamps STAY shared (a fresh worktree reran 5 suites of 46
# where it had rerun all: 83 s against 151 s, 2026-10-12), so two more cases hold the fix to them: a fresh tree still skips every suite
# and ends with its store filled, and a tree skipping on another tree's stamp reads the rendering at THAT key, never its own stale one.
set -u
# run always as under a lane fix-up's attempt that keeps hooks, its red attempt the same (470 T117): the fixture's recipes must not see it
export KARO_LANE_ATTEMPT=lane-1-1 KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks"
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
pass=0 fail=0
check() { if eval "$2"; then pass=$((pass + 1)); else fail=$((fail + 1)); echo "FAIL: $1"; fi; }
D=$(mktemp -d)
trap 'rm -rf "$D"' EXIT
A="$D/a"; B="$D/b"
GATES="review-gate entry-gate claims-gate cohort-gate plan-gate static-run review-tree karo-gate"
OTHERS="sync-with-main land-tooling state-sync"
mkdir -p "$A/scripts/hooks" "$A/scripts/gates" "$A/tests/hooks" "$A/.settings" "$A/.tooling/logs"
git -C "$A" init -q -b main
stub() { printf '#!/bin/sh\nexit 0\n' > "$1"; chmod +x "$1"; }
for g in $GATES; do stub "$A/scripts/gates/$g.sh"; done
for g in $OTHERS; do stub "$A/scripts/$g.sh"; done
stub "$A/tests/hooks/parts.sh"; stub "$A/scripts/hooks/fx-hooks.sh"
# the guard's binary is the real one, asked in the FIXTURE's tree (a suite's key is its own files' there); the gate's launcher does nothing
BIN=$(KARO_GUARD_PRINT_FRESH=1 "$ROOT/scripts/hooks/karo-guard.sh" < /dev/null 2> "$D/guard-fresh")
# no fresh binary, no fixture (451 T449): a wrapper exec'ing an empty path failed 14 cases for a cause none named
[ -n "$BIN" ] || { echo "hooks-test: the guard does not build - $(head -1 "$D/guard-fresh")" >&2; exit 1; }
printf '#!/bin/sh\n[ -z "$KARO_GUARD_PRINT_FRESH" ] || exec env -u KARO_SUITE_OTHER "%s/scripts/hooks/karo-guard.sh" "$@"\nKARO_GUARD_TREE=$(cd "$(dirname "$0")/../.." && pwd) exec "%s" "$@"\n' "$ROOT" "$BIN" > "$A/scripts/hooks/karo-guard.sh"
chmod +x "$A/scripts/hooks/karo-guard.sh"
# (KARO_SUITE_OTHER unset there: a kept guard older than the real tree would leave the stamps this file is about unwritten)
cp "$HERE/hookrun.sh" "$A/tests/hooks/"
# a stub guard's suite: it counts its run in its tree and renders one refusal, the wording its own
suite() { # <tree> <guard, as its messages name it> <wording>
  cat > "$1/tests/hooks/test-$2.sh" <<EOF
#!/bin/sh
echo ran >> "\$(dirname "\$0")/../../runs-$2"
mkdir -p "\$KARO_MESSAGE_CORPUS"
printf '{"guard":"$2","event":"PreToolUse","kind":"refuse","text":"$3"}\n' >> "\$KARO_MESSAGE_CORPUS/messages.jsonl"
EOF
  chmod +x "$1/tests/hooks/test-$2.sh"
}
for g in $GATES $OTHERS karo-guard parts; do suite "$A" "$g" "the wording of $g"; done
suite "$A" fx-hooks "the old wording of fx"
printf 'runs-*\n' > "$A/.gitignore"
printf 'key\tverdict\tchars\tguard\tkind\tby\tover\thead\n' > "$A/.tooling/logs/guard-messages.tsv"
# the user-level self-test is not this fixture's: stamped as run, at the key the recipe computes
uk=$(cat "$HOME/.claude/hooks/test-missing-program-hook.sh" "$HOME/.claude/hooks/missing-program-hook.sh" 2>/dev/null | sha256sum | cut -c1-16)
mkdir -p "$A/.git/hooks-test" && printf '%s' "$uk" > "$A/.git/hooks-test/missing-program-hook"
# the recipes, as a session's shell runs them: none of the outer run's make state, never every suite forced, and never the outer run's
# HOOKS_OWN - a `make hooks-test HOOKS_OWN=<rev>` exports it to every recipe, and the fixture has no such rev (464 T116: 8 passed, 16 failed) -
# nor the lane's attempt (470 T117): a fix-up's `make land` that keeps hooks exports KARO_LANE_ATTEMPT and KARO_KEPT_ACROSS to every
# suite, the fixture's first runs marked its suites green at that attempt and its later runs held them there unrun, so the changed
# wordings were never rendered (lane-168's fix-up r218, 2026-12-05 02:16Z: 10 failed, green alone). This suite runs under both (above).
# Nor the outer run's SUITE (484 T12): a `make hooks-test SUITE=<name>` leaves `SUITE=parts.3` in this shard's environment, and the
# fixture's `make guard-messages` then asked for that suite in a tree that has none (2 of 49 failed, green run alone).
mk() { ( cd "$1" && env -u MAKEFLAGS -u MAKELEVEL -u MFLAGS -u SUITE -u HOOKS_ALL -u HOOKS_OWN -u HOOKS_NAMED -u KARO_LANE_ATTEMPT -u KARO_KEPT_ACROSS make --no-print-directory -f "$ROOT/Makefile" "${@:2}" 2>&1 ); }
runs() { if [ -f "$1/runs-$2" ]; then wc -l < "$1/runs-$2"; else echo 0; fi; }
owed() { printf '%s\n' "$1" | grep -c "NOT REVIEWED: $2 "; }

# the main tree's first run renders every suite; each wording is then recorded reviewed (the list-growing messages' worst cases too)
out=$(mk "$A" hooks-test)
check "the fixture's first run is red on its unreviewed wordings alone" 'case $out in *"hooks-test FAILED: guard-messages"*) true ;; *) false ;; esac'
for k in $(printf '%s\n' "$out" | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p'); do
  mk "$A" guard-messages KEY="$k" VERDICT=PASS BY=fixture > /dev/null
done
git -C "$A" add -A; git -C "$A" -c user.name=t -c user.email=t@t commit -qm base
out=$(mk "$A" hooks-test)
check "reviewed, the main tree's run is green and skips every suite" 'case $out in *"0 guard suites green, 15 unchanged"*) true ;; *) echo "$out"; false ;; esac'
# a variable the recipe does not read, meant to pick a suite, runs none (HOOKS_ONLY= ran all 96)
# Asserts HOOK_SUITES_RUN_BY_CHANGE.unread_variable_refused.
for v in HOOKS_ONLY=fx-hooks GUARD=fx-hooks; do
  rc=0; out=$(mk "$A" hooks-test "$v") || rc=$?
  check "hooks-test refuses ${v%%=*}=, no suite run" '[ "$rc" != 0 ] && case $out in *"it does not read ${v%%=*}=,"*"SUITE=<guard>"*) case $out in *"guard suites green"*) false ;; esac ;; *) echo "$out"; false ;; esac'
done
out=$(mk "$A" hooks-test HOOKS_JOBS=2 LAST_RUN_OK="a reason")
check "... and takes one it reads, and an escape" 'case $out in *"0 guard suites green, 15 unchanged"*) true ;; *) echo "$out"; false ;; esac'
printf 'over:\n\t@$(MAKE) --no-print-directory -f "$(REAL)" hooks-test\n' > "$D/over.mk"
over() { ( cd "$A" && env -u MAKEFLAGS -u MAKELEVEL -u MFLAGS -u SUITE -u HOOKS_ALL -u HOOKS_OWN -u HOOKS_NAMED -u KARO_LANE_ATTEMPT -u KARO_KEPT_ACROSS make --no-print-directory -f "$D/over.mk" over REAL="$ROOT/Makefile" "$@" 2>&1 ); }
out=$(over CRATE=x)
check "... and under another make, that make's own variables" 'case $out in *"0 guard suites green, 15 unchanged"*) true ;; *) echo "$out"; false ;; esac'
rc=0; out=$(over HOOKS_ONLY=x) || rc=$?
check "... but no HOOKS_ name it does not read" '[ "$rc" != 0 ] && case $out in *"it does not read HOOKS_ONLY=,"*) true ;; *) echo "$out"; false ;; esac'
count=$(mk "$A" guard-messages | sed -n 's/^guard-messages: \([0-9]*\) wordings, each reviewed.*/\1/p')
check "its store holds every wording" '[ "${count:-0}" -ge 14 ]'

# A FRESH TREE STILL SKIPS EVERY SUITE (the shared stamps, commit d7456c4c8d), and its store is filled all the same
git -C "$A" worktree add -q --detach "$B" HEAD
out=$(mk "$B" hooks-test)
check "a fresh worktree of the same content runs no suite" 'case $out in *"0 guard suites green, 15 unchanged"*) true ;; *) echo "$out"; false ;; esac'
check "... none at all" '[ -z "$(ls "$B" | grep "^runs-")" ]'
check "... and its own store holds every wording" '[ "$(mk "$B" guard-messages | sed -n "s/^guard-messages: \([0-9]*\) wordings, each reviewed.*/\1/p")" = "$count" ]'

# feature 526 T03: BESIDE A SUITE KEPT ACROSS A FIX-UP THE RUN STAMPS FOR ITS OWN ATTEMPT ALONE. A third tree's suites are green at
# attempt lane-1-1; its fix-up moves one suite's key; attempt lane-1-2 keeps that suite unrun, and its stamp is that attempt's, so a run
# told of no attempt runs the suite and stamps for every reader. The gate's launcher here records what it is asked.
C="$D/c"; git -C "$A" worktree add -q --detach "$C" HEAD
stamps() { grep '^stamp --write' "$D/stamp-calls"; : > "$D/stamp-calls"; }
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/stamp-calls"\n[ "$2" != --key ] || echo k0\nexit 0\n' "$D" > "$C/scripts/gates/karo-gate.sh"
mk "$C" hooks-test KARO_LANE_ATTEMPT=lane-1-1 > /dev/null
check "an attempt that keeps no suite stamps the hooks area for every reader" '[ "$(stamps)" = "stamp --write hooks k0" ]'
printf '# the fix-up\n' >> "$C/tests/hooks/test-state-sync.sh"
out=$(mk "$C" hooks-test KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks")
check "a suite kept across the fix-up is not run, and the area is stamped for that attempt alone" '[ "$(runs "$C" state-sync)" = 0 ] && [ "$(stamps)" = "stamp --write hooks k0 --this-attempt" ] && case $out in *"stamped for attempt lane-1-2 alone, 1 kept across a fix-up"*) true ;; *) echo "$out"; false ;; esac'
mk "$C" hooks-test > /dev/null
check "the next gate runs the kept suite and stamps for every reader" '[ "$(runs "$C" state-sync)" = 1 ] && [ "$(stamps)" = "stamp --write hooks k0" ]'
printf '# another fix-up\n' >> "$C/tests/hooks/test-state-sync.sh"
out=$(mk "$C" hooks-test KARO_KEPT_ACROSS="abc1234 lane-1-1 hooks")
check "with no attempt named nothing is stamped, and the run says so" 'case $out in *"no hooks stamp written: 1 kept across a fix-up"*) true ;; *) echo "$out"; false ;; esac && [ -z "$(stamps)" ]'

# standalone S9: SO DOES `make done`, whose stamps and green record vouch for the crate checks a fix-up kept unrun. The real recipe runs
# with every sub-make a no-op and the launcher above, which answers `state verified-done` and `state kept-for` as `verified` says.
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/stamp-calls"\ncase "$1 $2" in "state verified-done") [ -e "%s/verified" ] ;; "state kept-for") cat "%s/verified" ;; esac\n' "$D" "$D" "$D" > "$C/scripts/gates/karo-gate.sh"
greens() { grep -E '^(stamp --write|state write)' "$D/stamp-calls" | tr '\n' ';'; : > "$D/stamp-calls"; }
gate() { : > "$D/stamp-calls"; mk "$C" done MAKE=true IDLE_CTX=0 "$@"; }
out=$(gate KARO_LANE_ATTEMPT=lane-1-1); got=$(greens)
check "a make done told to keep nothing is green for every reader" '[ "$got" = "stamp --write karo;stamp --write page;state write green-local done;" ] || { echo "$got $out"; false; }'
out=$(gate KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 test"); got=$(greens)
check "a make done told to keep crate checks across a fix-up is green for its own attempt alone" '[ "$got" = "stamp --write karo --this-attempt;stamp --write page --this-attempt;state write green-local done --this-attempt;" ] || { echo "$got $out"; false; }'
echo --this-attempt > "$D/verified"
out=$(gate KARO_LANE_ATTEMPT=lane-1-2); got=$(greens)
check "a make done standing on an attempt's green renews it for that attempt alone" '[ "$got" = "stamp --write karo --this-attempt;state write green-local done reused;" ] || { echo "$got $out"; false; }'
: > "$D/verified"
out=$(gate KARO_LANE_ATTEMPT=lane-1-2 KARO_KEPT_ACROSS="abc1234 lane-1-1 test"); got=$(greens)
check "... and one standing on a whole green renews it for every reader" '[ "$got" = "stamp --write karo;state write green-local done reused;" ] || { echo "$got $out"; false; }'
# F532.T67: THE PORT IS ANSWERED BY THE PROJECT'S OWN PROGRAM. One that gives no answer is said, and never read as rust-only: the reference step
# was then skipped with a word that the switch stood there. The seed roll, which only an answer of integrated leaves out, runs too.
rm "$D/verified"
port() { printf '#!/bin/sh\ncase "$1 $2 $3" in "switches state port") %s ;; "state verified-done "*) exit 1 ;; esac\n' "$1" > "$C/scripts/gates/karo-gate.sh"; gate; }
out=$(port 'echo rust-only')
check "a make done rolls the seeds and skips its reference step at rust-only" 'case $out in *"reference step SKIPPED"*"== seeds =="*) true ;; *) echo "$out"; false ;; esac'
out=$(port 'echo integrated')
check "... and at integrated the reverse" 'case $out in *"reference step SKIPPED"*|*"== seeds =="*) echo "$out"; false ;; *) true ;; esac'
out=$(port 'exit 2')
check "a make done whose port switch gives no answer says so and skips nothing" 'case $out in *"reference step SKIPPED"*) echo "$out"; false ;; *"the port switch gave no answer"*"== seeds =="*) true ;; *) echo "$out"; false ;; esac'
git -C "$A" worktree remove --force "$C"

# EFFECT (a): B changes a wording and its run names it; A, the old wording, runs; B's wording is still owed
suite "$B" fx-hooks "a NEW wording of fx, written in the linked tree"
out=$(mk "$B" hooks-test)
check "the changed wording fails its tree's run" '[ "$(owed "$out" fx-hooks)" = 1 ]'
out=$(mk "$A" hooks-test)
check "the other tree, at the old wording, skips the suite at its own kept key and is green (451 T304; it reran on B's stamp before)" '[ "$(runs "$A" fx-hooks)" = 1 ] && case $out in *"hooks area stamped"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$B" guard-messages)
check "(a) another tree's run leaves this tree's unreviewed wording owed" '[ "$(owed "$out" fx-hooks)" = 1 ]'

# EFFECT (b): B gains a guard A does not hold; A's check never reads it. With it, in ONE run of A: a rendering left in A's store by
# a guard A does not hold (the main tree's store is where every tree's lay before T281) goes, and A, brought to B's wording, SKIPS
# the suite on B's stamp and reads the rendering at that stamp's key - its own last rendering is the old wording's.
stub "$B/scripts/hooks/only-b-hooks.sh"; suite "$B" only-b-hooks "the wording of a guard only the linked tree holds"
out=$(mk "$B" hooks-test)
check "the tree holding the new guard owes its wording" '[ "$(owed "$out" only-b-hooks)" = 1 ] && [ "$(owed "$out" fx-hooks)" = 1 ]'
out=$(mk "$A" guard-messages)
check "(b) a tree is not judged on a guard only another tree holds" '[ "$(owed "$out" only-b-hooks)" = 0 ]'
cp "$B/tests/hooks/test-fx-hooks.sh" "$A/tests/hooks/test-fx-hooks.sh"
mkdir -p "$A/.git/hooks-test/messages"
printf '{"guard":"gone-hooks","event":"PreToolUse","kind":"refuse","text":"the wording of a guard this tree does not hold"}\n' > "$A/.git/hooks-test/messages/gone-hooks.sh.jsonl"
before=$(runs "$A" fx-hooks)
out=$(mk "$A" hooks-test)
check "a suite another tree stamped at this tree's content is skipped" '[ "$(runs "$A" fx-hooks)" = "$before" ]'
check "... and its rendering at that stamp's key is the one judged, not the tree's stale one" '[ "$(owed "$out" fx-hooks)" = 1 ]'
check "(b) the run is not judged on another tree's guard" '[ "$(owed "$out" only-b-hooks)" = 0 ]'
check "a rendering of a guard the tree does not hold is not judged, and goes" '[ "$(owed "$out" gone-hooks)" = 0 ] && [ ! -e "$A/.git/hooks-test/messages/gone-hooks.sh.jsonl" ]'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content.
# feature 451 T304: TWO TREES OF DIFFERENT CONTENT KEEP EACH OTHER'S STAMPS. A suite's stamp held ONE key, so a tree's green run at its
# content replaced the key another tree's content had gone green at, and the trees, run in turn, reran each other's suites (60 of 63
# stamps rewritten within an hour with three builders live, 2026-11-26). B's state-sync suite now differs from A's by a comment alone:
# B reruns it once, then neither tree reruns it, whichever ran last.
printf '# a comment only the linked tree holds\n' >> "$B/tests/hooks/test-state-sync.sh"
a0=$(runs "$A" state-sync); b0=$(runs "$B" state-sync)
mk "$B" hooks-test > /dev/null
check "the tree whose suite changed reruns it once" '[ "$(runs "$B" state-sync)" = $((b0 + 1)) ]'
mk "$A" hooks-test > /dev/null
check "the other tree, unchanged, does not rerun it for that tree's stamp" '[ "$(runs "$A" state-sync)" = "$a0" ]'
mk "$B" hooks-test > /dev/null
check "... nor the first tree, for the other's run between" '[ "$(runs "$B" state-sync)" = $((b0 + 1)) ]'

# feature 451 T414: A RED SUITE'S LOG OUTLIVES THE RUN, in the COMMON git directory (a linked tree's failure under the main tree's .git),
# named by the run's FAIL line and handed to the event line's writer; the run's green suites keep none. The gate's launcher here records
# what it is asked, so the Phase call's spans are read as they left the recipe.
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> "%s/gate-calls"\nexit 0\n' "$D" > "$B/scripts/gates/karo-gate.sh"
printf '#!/bin/sh\necho "case 7: the state-sync case FAILED"\nexit 1\n' > "$B/tests/hooks/test-fx-hooks.sh"
out=$(mk "$B" hooks-test)
kept=$(printf '%s\n' "$out" | sed 's/\x1b\[[0-9;]*m//g' | sed -n 's/^HOOK TESTS FAILED: fx-hooks\.sh (whole log kept: \(.*\))$/\1/p')
check "the FAIL line names the kept log, in the common git directory" 'case $kept in "$A/.git/karo-hooks-failed/"*-fx-hooks.sh-p*.log) true ;; *) echo "$out"; false ;; esac'
check "the kept log holds the suite's whole log" '[ -f "$kept" ] && grep -q "case 7: the state-sync case FAILED" "$kept"'
check "only the red suite's log is kept" '[ "$(ls "$A/.git/karo-hooks-failed" | wc -l)" -eq 1 ]'
check "the event line's span carries the kept log" 'grep -qx "suite:[0-9.]*:[0-9.]*:1:fx-hooks.sh:karo-hooks-failed/${kept##*/}" <<<"$(grep "event-log phase" "$D/gate-calls" | tr " " "\n")"'

# feature 451 T449: NO FRESH GUARD BINARY, NO FIXTURE RUN - the recipe stops on the build's reason, the line print-fresh writes, and
# runs no suite (on 2026-11-27 they ran, and failed for a cause none named)
printf '#!/bin/sh\n[ -z "$KARO_GUARD_PRINT_FRESH" ] || { echo "error: linking with \\`cc\\` failed: exit status: 1" >&2; exit 1; }\nexec "%s" "$@"\n' "$BIN" > "$B/scripts/hooks/karo-guard.sh"
s0=$(runs "$B" state-sync)
out=$(mk "$B" hooks-test)
check "no fresh guard: the run stops on the build's first error" 'case $out in *"hooks-test: the guard does not build - error: linking with \`cc\` failed: exit status: 1"*) true ;; *) echo "$out"; false ;; esac'
check "... and runs no suite" '[ "$(runs "$B" state-sync)" = "$s0" ]'

# feature 470 T09: ONE GUARD'S SUITE, ITS WORDINGS JUDGED ALONE - the first tier's message check. Only `make hooks-test` filled the
# store, a run the first tier forbids, so a builder's changed wording met its review at the landing tier (467 T21, T22, T32, T51 on
# 2026-12-01). `make guard-messages SUITE=<guard>` runs that suite through hookrun.sh into the tree's store and judges its wordings
# alone: a stale or another guard's rendering in the store is not this builder's. A wording no review has read is named and is no red
# (S2277): validation reviews it. This would catch one that turned a builder's run red again, or a failed review let through as such. A (the main tree; B's launcher was broken above).
suite "$A" fx-hooks "a wording only the one suite run renders"
printf '{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"an unreviewed wording another guard left in the store"}\n' > "$A/.git/hooks-test/messages/state-sync.sh.jsonl"
f0=$(runs "$A" fx-hooks); s0=$(runs "$A" state-sync)
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "SUITE= runs that guard's suite once, and no other" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] && [ "$(runs "$A" state-sync)" = "$s0" ]'
# Asserts GUARD_MESSAGE_TERSE.review_owed.
check "... its new wording is named, and is no red of the run" '[ "$(owed "$out" fx-hooks)" = 1 ] && [ "$rc" = 0 ] && case $out in *"| a wording only the one suite run renders"*) true ;; *) false ;; esac'
check "... left to validation, with no review asked here" 'case $out in *"message-check"*) echo "$out"; false ;; *"validation reviews each wording"*) true ;; *) echo "$out"; false ;; esac'
check "... in the tree's store, where a verdict is recorded from" 'grep -q "a wording only the one suite run renders" "$A/.git/hooks-test/messages/fx-hooks.sh.jsonl"'
check "... judged alone: another guard's stored wording is not its" '[ "$(owed "$out" state-sync)" = 0 ]'
k=$(printf '%s\n' "$out" | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p' | head -1)
mk "$A" guard-messages KEY="$k" VERDICT=FAIL BY=fixture > /dev/null
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "a wording that failed its review is still a red, with the suite's own bundle named" '[ "$rc" != 0 ] && case $out in *"FAILED ITS REVIEW: fx-hooks"*"make guard-messages SUITE=fx-hooks BUNDLE=1"*) true ;; *) echo "$out"; false ;; esac'
mk "$A" guard-messages KEY="$k" VERDICT=PASS BY=fixture > /dev/null
out=$(mk "$A" guard-messages SUITE=test-fx-hooks.sh); rc=$?
check "reviewed, the suite's run is green (its file name taken as well as its guard's)" '[ "$rc" = 0 ] && case $out in *"1 wordings, each reviewed"*) true ;; *) echo "$out"; false ;; esac'
f1=$(runs "$A" fx-hooks); mk "$A" hooks-test > /dev/null
check "... and stamped at its real key: the full run skips it" '[ "$(runs "$A" fx-hooks)" = "$f1" ]'
# what the run waits on is said while it waits, not at its end (S123): the suite here is in line for a compiler place, then runs
cp "$A/tests/hooks/test-fx-hooks.sh" "$D/fx-suite"
sed '2a w=$KARO_SUITE_WAITS/$$-1; echo "1 b9 (pid 1): cargo test fx_cases" > "$w"; till "cargo test fx_cases"; echo 2 >> "$w"; echo "a case of fx"; till "last line: a case of fx"' "$D/fx-suite" \
  | sed "2a till() { n=0; until grep -q \"\$1\" '$D/said' || [ \$n -ge 300 ]; do sleep 0.1; n=\$((n + 1)); done; }" > "$A/tests/hooks/test-fx-hooks.sh"
(export HOOKS_PROGRESS_S=0.1; mk "$A" guard-messages SUITE=fx-hooks) > "$D/said"; out=$(cat "$D/said")
check "a run says at once what it is about to do" 'case $out in "guard-messages: the guard is made ready, then the suite of fx-hooks runs"*) true ;; *) echo "$out"; false ;; esac'
check "... that its suite waits for a compiler place, and for which build" 'case $out in *"guard-messages: test-fx-hooks.sh, "*" s so far: waiting for a compiler place behind other builds, for b9 (pid 1): cargo test fx_cases"*) true ;; *) echo "$out"; false ;; esac'
check "... and then the last line of its log" 'case $out in *" s so far: running, its last line: a case of fx"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-suite" "$A/tests/hooks/test-fx-hooks.sh"
# a run in the background holds a stdin that never ends: no step of the target reads it (527 T36), shown by a launcher that would
cp "$A/scripts/hooks/karo-guard.sh" "$D/launcher"; mkfifo "$D/open"; exec 9<> "$D/open"
sed '1a cat > /dev/null' "$D/launcher" > "$A/scripts/hooks/karo-guard.sh"
( export ROOT; export -f mk; timeout 60 bash -c 'mk "$1" guard-messages' mk "$A" <&9 > /dev/null 2>&1 ); rc=$?
check "guard-messages ends under a stdin held open" '[ "$rc" != 124 ]'
exec 9>&-; cp "$D/launcher" "$A/scripts/hooks/karo-guard.sh"
# a split suite: every shard runs, each shard's wording judged
stub "$A/scripts/hooks/sx-hooks.sh"; suite "$A" sx-hooks.1 "the wording of the first shard"; suite "$A" sx-hooks.2 "the wording of the second shard"
out=$(mk "$A" guard-messages SUITE=sx-hooks.sh)
check "a split suite's every shard runs and is judged" '[ "$(runs "$A" sx-hooks.1)" = 1 ] && [ "$(runs "$A" sx-hooks.2)" = 1 ] && [ "$(printf "%s\n" "$out" | grep -c "NOT REVIEWED: sx-hooks\.[12] ")" = 2 ]'
check "... and it is stamped at its key with its shards, that key asked again as it went green (524 T92)" 'grep -q "^[0-9a-f]* test-sx-hooks.1.sh test-sx-hooks.2.sh$" "$A/.git/hooks-test/sx-hooks.sh"'
out=$(mk "$A" hooks-test SUITE=sx-hooks.1)
check "... and a shard asked for by itself is green, no file said to have changed under it" 'case $out in *"changed while it ran"*) echo "$out"; false ;; *"test-sx-hooks.1.sh green"*) true ;; *) echo "$out"; false ;; esac'
stub "$A/scripts/hooks/nr-hooks.sh"; suite "$A" nr-hooks "a wording never run here"
out=$(mk "$A" guard-messages SUITE=nr-hooks BUNDLE=1); rc=$?
check "a bundle of a suite not yet run here is refused with the run to make first" '[ "$rc" != 0 ] && [ "$(runs "$A" nr-hooks)" = 0 ] && case $out in *"fix: make guard-messages SUITE=nr-hooks (BUNDLE=1 after it)"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$A" guard-messages SUITE=no-such-hooks); rc=$?
check "a guard with no suite is refused with its fix" '[ "$rc" != 0 ] && case $out in *"no tests/hooks/test-no-such-hooks.sh"*"fix:"*) true ;; *) echo "$out"; false ;; esac'
# feature 477 T128: A GUARD'S WORDINGS AS EVERY SUITE RENDERS THEM. SUITE=<guard> read <guard>.sh.jsonl alone, but another suite renders a
# guard's wordings too (test-checks-hooks.sh renders check-bundle-hooks' and record-edit-hooks' refusals): 7 such wordings owed a review
# only the whole-store check named, and PRUNE=1 could drop a row only another suite renders. Now every other suite's renderings OF THAT
# GUARD are judged beside its own - the tree store's file, or, for a suite the store lacks, its newest keyed rendering - never another
# guard's. Here zz-hooks, no suite of the tree's store, renders fx-hooks' first wording, recorded PASS; a row nothing renders is dropped.
R="$A/.git/hooks-test/rendered"; M="$A/.git/hooks-test/messages"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"an older keyed wording of fx, superseded"}\n' > "$R/zz-hooks.sh@0000000000000001.jsonl"
touch -d '1 hour ago' "$R/zz-hooks.sh@0000000000000001.jsonl"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"the old wording of fx"}\n{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"a state-sync wording zz renders"}\n' >"$R/zz-hooks.sh@0000000000000002.jsonl"
printf 'deadbeefdeadbeef\tPASS\t9\tfx-hooks\trefuse\tfixture\t\ta wording no suite renders\n' >> "$A/.tooling/logs/guard-messages.tsv"
out=$(mk "$A" guard-messages SUITE=fx-hooks PRUNE=1); rc=$?
check "PRUNE=1 keeps a guard's recorded wording another suite renders (its newest keyed rendering)" '[ "$rc" = 0 ] && grep -q "	fx-hooks	refuse	fixture		the old wording of fx$" "$A/.tooling/logs/guard-messages.tsv" || { echo "$out"; false; }'
check "... and drops the row no suite renders" '! grep -q "^deadbeefdeadbeef" "$A/.tooling/logs/guard-messages.tsv"'
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "... and outside PRUNE=1 neither rendering of a suite this tree lacks is judged (477 T137: no key of it here)" '[ "$rc" = 0 ] && case $out in *"1 wordings, each reviewed"*) true ;; *) echo "$out"; false ;; esac'
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"notice","text":"a wording of fx only another suite renders"}\n{"guard":"state-sync","event":"PreToolUse","kind":"refuse","text":"an unreviewed state-sync wording in that suite"}\n' > "$M/yy-hooks.sh.jsonl"
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "SUITE= names a guard's wording another suite in the tree's store renders" '[ "$rc" = 0 ] && [ "$(printf "%s\n" "$out" | grep -c "NOT REVIEWED: fx-hooks notice")" = 1 ] || { echo "$out"; false; }'
check "... never that suite's renderings of another guard" '[ "$(owed "$out" state-sync)" = 0 ]'
rm -f "$M/yy-hooks.sh.jsonl"
# feature 477 T137: ONLY A RENDERING AT THIS TREE'S KEY IS JUDGED. T128 judged a suite the store lacks on its NEWEST keyed rendering,
# its key not computed, so another tree's content stood for this one's: ba4d3d828f's builder was judged on checks-hooks' and
# workflow-hooks' old wordings until it ran those suites here. Now that suite's key at this tree's content picks its rendering; with
# none at it, the suite is named with its run here and nothing of it is owed or cleared. Here state-sync, out of the store, renders
# fx-hooks' wordings: a rendering at another tree's key alone, then a newer one there beside one at this tree's key.
ssk=$(cd "$A" && scripts/hooks/karo-guard.sh deps --keys state-sync.sh | awk '{ print $2 }')
mv "$M/state-sync.sh.jsonl" "$D/ss-store"; mv "$R/state-sync.sh@$ssk.jsonl" "$D/ss-keyed"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"refuse","text":"a wording of fx at another tree'"'"'s content"}\n' > "$R/state-sync.sh@ffffffffffffffff.jsonl"
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "SUITE= owes nothing on another suite's rendering at a key not this tree's" '[ "$(owed "$out" fx-hooks)" = 0 ] || { echo "$out"; false; }'
check "... and is no red for it, nor asks that suite's run (S2277)" '[ "$rc" = 0 ] && case $out in *"SUITE=state-sync"*) echo "$out"; false ;; *) true ;; esac'
bundled=$(mk "$A" guard-messages SUITE=fx-hooks BUNDLE=1); rc=$?
check "... but a bundle names that suite with its run here, and fails" '[ "$rc" != 0 ] && case $bundled in *"fix: make guard-messages SUITE=state-sync"*) true ;; *) echo "$bundled"; false ;; esac'
check "... and judges nothing of it" 'case $out in *"at another tree"*) echo "$out"; false ;; *) true ;; esac'
out=$(mk "$A" guard-messages SUITE=fx-hooks PRUNE=1); rc=$?
check "PRUNE=1 owes nothing on it either" '[ "$rc" = 0 ] || { echo "$out"; false; }'
cp "$D/ss-keyed" "$R/state-sync.sh@$ssk.jsonl"
printf '{"guard":"fx-hooks","event":"PreToolUse","kind":"notice","text":"a wording of fx at this tree'"'"'s content"}\n' >> "$R/state-sync.sh@$ssk.jsonl"
touch "$R/state-sync.sh@ffffffffffffffff.jsonl"
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "its rendering at this tree's key is judged, the newer one at another tree's not" '[ "$rc" = 0 ] && [ "$(owed "$out" fx-hooks)" = 1 ] && case $out in *"| a wording of fx at this tree"*) true ;; *) echo "$out"; false ;; esac'
mv "$D/ss-store" "$M/state-sync.sh.jsonl"; mv "$D/ss-keyed" "$R/state-sync.sh@$ssk.jsonl"; rm -f "$R/state-sync.sh@ffffffffffffffff.jsonl"
# Asserts HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier.
# 477 T84: A GREEN STAMPED OUTSIDE THE CORRECTNESS TIER IS NOT GREEN INSIDE IT. From check-1595 (2026-12-07 10:54Z) the tier held
# test-karo-guard.sh "unchanged since it last went green" on a key a pool tree's run had stamped, while the tier's own runs of that key
# had been red since check-1591 (477 T73), so a red seen only in the tier stayed hidden. A tier run (HOOKS_OWN) skips a suite only at
# a key a tier run stamped green; a tier stamp still counts for every other run. fx-hooks, changed since HEAD, is green-stamped above
# by guard-messages SUITE= and the full run alone.
f0=$(runs "$A" fx-hooks); s0=$(runs "$A" state-sync)
out=$(mk "$A" hooks-test HOOKS_OWN=HEAD)
check "the tier runs a changed suite whose only green stamp is from outside the tier" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] || { echo "$out"; false; }'
check "... while a suite whose hook did not change, which it never runs, still stands on that stamp (464 T65's hooks stamp)" '[ "$(runs "$A" state-sync)" = "$s0" ] && case $out in *" 1 guard suites green, 14 unchanged since"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$A" hooks-test HOOKS_OWN=HEAD)
check "... and holds it on its own green at that key" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] || { echo "$out"; false; }'
# 499 T04: A SUITE THE TIER NAMES RUNS THOUGH ITS HOOK DID NOT CHANGE. check-3378 (2026-12-20) was red in sync-with-main.sh's suite
# over a stale list an earlier close-out wrote, and its bisection's prefixes ran that suite only where 496 T20 changed the script, so
# T20 was ejected; the tier's prefix runs now name the red suites (HOOKS_NAMED, comma-separated), each run where its hook is unchanged.
out=$(mk "$A" hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=state-sync.sh,no-such-guard.sh)
check "a suite HOOKS_NAMED names runs in a tier run though its hook did not change" '[ "$(runs "$A" state-sync)" = $((s0 + 1)) ] || { echo "$out"; false; }'
check "... beside the changed suite, held on its own green as before" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ] || { echo "$out"; false; }'
# 501 T60: named again at the key it was just stamped green at, it runs again: a stamp says nothing of the host state a suite may read
mk "$A" hooks-test HOOKS_OWN=HEAD HOOKS_NAMED=state-sync.sh > /dev/null
check "... and runs again when named again, its own green stamp at that key standing for nothing" '[ "$(runs "$A" state-sync)" = $((s0 + 2)) ]'
s0=$(runs "$A" state-sync)
mk "$A" hooks-test > /dev/null
check "... which every other run counts as green too" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ]'
# Asserts HOOK_SUITES_RUN_BY_CHANGE.affected_alone.
# 477 T182: `make hooks-test SUITE=<guard>` RUNS THAT ONE SUITE. hooks-test took no SUITE=, so 484 T28's builder, briefed to run it,
# got "0 guard suites green, 15 unchanged" and nothing run; now it runs that guard's suite (every shard) even at a stamped key, and no other.
out=$(mk "$A" hooks-test SUITE=fx-hooks)
check "hooks-test SUITE= runs that suite, green at its stamped key or not" '[ "$(runs "$A" fx-hooks)" = $((f0 + 2)) ] && case $out in *"hooks-test: test-fx-hooks.sh green"*) true ;; *) echo "$out"; false ;; esac'
check "... and no other" '[ "$(runs "$A" state-sync)" = "$s0" ]'
out=$(mk "$A" hooks-test SUITE=no-such-hooks); rc=$?
check "... and refuses a guard with no suite, naming the form" '[ "$rc" != 0 ] && case $out in *"hooks-test: no tests/hooks/test-no-such-hooks.sh"*"fix: SUITE=<a guard"*) true ;; *) echo "$out"; false ;; esac'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content.
# Asserts PUSH_NEEDS_GREEN_GATE.stamped_on_green.
# 524 T92: A FILE EDITED WHILE THE SUITES RUN IS STAMPED GREEN BY NEITHER STAMP. The suites were keyed as the run started and the hook
# paths hashed as it ended, so an edit in between was stamped with no suite run on it. fx-hooks' suite here appends to the file that
# `edit-fx` names as it runs; the gate's launcher answers `stamp` as the real one does, its key every script's content.
printf '#!/bin/sh\ncd "$(dirname "$0")/../.." || exit 1\nk=$(cat scripts/*.sh scripts/*/*.sh tests/hooks/*.sh | sha256sum | cut -c1-16)\ncase "$1 $2" in "stamp --key") echo "$k" ;; "stamp --write") [ "$#" -lt 4 ] || [ "$4" = "$k" ] || exit 1; echo "$k" > .git/area-stamp ;; esac\nexit 0\n' > "$A/scripts/gates/karo-gate.sh"
suite "$A" fx-hooks "the old wording of fx"
for k in $(mk "$A" hooks-test | sed -n 's/^GUARD MESSAGE .*, key \([0-9a-f]\{16\}\),.*/\1/p'); do mk "$A" guard-messages KEY="$k" VERDICT=PASS BY=fixture > /dev/null; done
printf 'r="$(dirname "$0")/../.."; [ ! -f "$r/edit-fx" ] || echo "# edited" >> "$r/$(cat "$r/edit-fx")"\n' >> "$A/tests/hooks/test-fx-hooks.sh"
cp "$A/scripts/hooks/fx-hooks.sh" "$D/fx-kept"; cp "$A/scripts/state-sync.sh" "$D/sync-kept"; rm -f "$A/.git/area-stamp"
echo scripts/state-sync.sh > "$A/edit-fx"
out=$(mk "$A" hooks-test)
check "a hook edited after its suite was decided leaves the hooks area unstamped, and says so" '[ ! -e "$A/.git/area-stamp" ] && case $out in *"no hooks stamp written: a hook path changed while the suites ran"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/sync-kept" "$A/scripts/state-sync.sh"; echo scripts/hooks/fx-hooks.sh > "$A/edit-fx"
echo "# this run's own content" >> "$A/scripts/hooks/fx-hooks.sh"; cp "$A/scripts/hooks/fx-hooks.sh" "$D/fx-kept"
out=$(mk "$A" hooks-test); f0=$(runs "$A" fx-hooks)
check "a hook edited while its own suite runs leaves the area unstamped too" '[ ! -e "$A/.git/area-stamp" ] && case $out in *"no hooks stamp written"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-kept" "$A/scripts/hooks/fx-hooks.sh"; rm "$A/edit-fx"
out=$(mk "$A" hooks-test)
check "... and its suite runs again once the edit is put back, never skipped as green" '[ "$(runs "$A" fx-hooks)" = $((f0 + 1)) ]'
check "a run whose files held still stamps the area" '[ -s "$A/.git/area-stamp" ] && case $out in *"(hooks area stamped)"*) true ;; *) echo "$out"; false ;; esac'
echo scripts/hooks/fx-hooks.sh > "$A/edit-fx"
out=$(mk "$A" hooks-test SUITE=fx-hooks)
check "a run of the one suite stamps nothing either, and says so" 'case $out in *"changed while it ran, so nothing is stamped"*) true ;; *) echo "$out"; false ;; esac'
cp "$D/fx-kept" "$A/scripts/hooks/fx-hooks.sh"; rm "$A/edit-fx"

# repair r599 (batch lane-567): A SKIPPED SUITE'S RENDERING IS TAKEN WHEN THE SKIP IS DECIDED. The run checked a skipped suite's keyed
# rendering was there, then read it only after the fan-out, minutes on; another tree's green run in between wrote its own rendering of
# that suite and removed the oldest past the bound (hookrun.sh, stamp_keep), and gather failed "no rendering at its stamp's key is
# left" (shell-check-hooks and source-block-hooks, lane-567-2, 2026-12-17). Here land-tooling's suite, its wording the same, changes
# so it runs, and its run removes state-sync's keyed renderings as that other tree's run did; state-sync is skipped at its stamp.
s0=$(runs "$A" state-sync)
printf '#!/bin/sh\nrm -f "$(dirname "$0")/../../.git/hooks-test/rendered/state-sync.sh@"*\necho ran >> "$(dirname "$0")/../../runs-land-tooling"\nmkdir -p "$KARO_MESSAGE_CORPUS"\nprintf '"'"'{"guard":"land-tooling","event":"PreToolUse","kind":"refuse","text":"the wording of land-tooling"}\\n'"'"' >> "$KARO_MESSAGE_CORPUS/messages.jsonl"\n' > "$A/tests/hooks/test-land-tooling.sh"
out=$(mk "$A" hooks-test)
check "a rendering removed by another run during the fan-out does not fail the skipped suite's gather" '[ "$(runs "$A" state-sync)" = "$s0" ] && [ "$(runs "$A" land-tooling)" -ge 2 ] && case $out in *"no rendering at its stamp"*|*"guard-messages-store"*) echo "$out"; false ;; *) true ;; esac'
check "... and the skipped suite's wording is still in the tree's store" 'grep -q "the wording of state-sync" "$A/.git/hooks-test/messages/state-sync.sh.jsonl"'

# Asserts HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused.
# 496 T31: A ROSTER NAME THAT IS NO FILE RUNS ITS SUITE. The loop passed over every roster path the tree lacks (475 T03), and so each name
# that stands for a suite alone: test-verify-wait-layout.sh (then test-queue-and-wait-layout.sh) last ran on 2026-12-02, test-makefile-layout.sh never. And a suite no name
# runs is refused by the run itself, its other suites run all the same.
suite "$A" makefile-layout "the wording of a suite whose name is no file"; suite "$A" stray "the wording of a suite no name runs"
out=$(mk "$A" hooks-test)
check "a roster name that is no file runs its suite" '[ "$(runs "$A" makefile-layout)" = 1 ]'
check "a suite on no roster fails the run, named" '[ "$(runs "$A" stray)" = 0 ] && case $out in *"SUITE ON NO ROSTER: test-stray.sh"*"hooks-test FAILED:"*"suite-on-no-roster"*) true ;; *) echo "$out"; false ;; esac'
rm "$A/tests/hooks/test-stray.sh"

# A LIGHT TREE RUNS ITS SUITE AS A BUILDER TREE DOES (500 T18, the GM 2026-12-21): 500 T09 had skipped it there, its messages left to
# the landing tier; the suite now runs on develop's kept guard (test-karo-gate.11.sh holds the shim to it, no cargo run)
git -C "$A" worktree add -q --detach "$D/light9" HEAD
out=$(mk "$D/light9" guard-messages SUITE=fx-hooks)
check "a light tree's SUITE= runs its suite once, nothing skipped" '[ "$(runs "$D/light9" fx-hooks)" = 1 ] && case $out in *"a light tree"*) echo "$out"; false ;; *"fx-hooks"*"green"*) true ;; *) echo "$out"; false ;; esac'

printf '#!/bin/sh\necho "case 3: FAILED"\nexit 1\n' > "$A/tests/hooks/test-fx-hooks.sh"
out=$(mk "$A" guard-messages SUITE=fx-hooks); rc=$?
check "a red suite fails the run with its log, nothing judged" '[ "$rc" != 0 ] && case $out in *"case 3: FAILED"*) true ;; *) echo "$out"; false ;; esac'
out=$(mk "$A" hooks-test SUITE=fx-hooks); rc=$?
check "hooks-test SUITE= fails on that suite red, with its log" '[ "$rc" != 0 ] && case $out in *"case 3: FAILED"*"hooks-test: test-fx-hooks.sh is red"*) true ;; *) echo "$out"; false ;; esac'

# 501 T77: THE RECIPE'S SHELL ENDED MID-RUN STILL PRINTS ITS SUMMARY - lane-648's (2026-12-22) was ended by another session's pkill, and
# make said only Terminated with five suites red. One suite here ends the fixture's own recipe shell (the parent of the nearest xargs
# above it) and is red; another ends its own runner, so it has no verdict. Each finds
# its process by the fixture's own path in the command line, never one of the run this suite is itself part of (a suite's user namespace
# cannot read another process's cwd).
above() { printf '#!/bin/sh\np=$$\nwhile [ "$p" -gt 1 ]; do case $(tr "\\0" " " < "/proc/$p/cmdline") in %s) break ;; esac; p=$(sed "s/.*) //" "/proc/$p/stat" | cut -d" " -f2); done\n[ "$p" -gt 1 ] || exit 3\n' "$1"; }
fxrun="$(cd "$A" && pwd -P)/tests/hooks/hookrun.sh --swept"
{ above "\"xargs \"*\"$fxrun\"*"; printf 'q=$(sed "s/.*) //" "/proc/$p/stat" | cut -d" " -f2)\n[ "$q" -gt 1 ] && kill -TERM "$q"\necho "case 9: red as the run is ended"\nexit 1\n'; } > "$A/tests/hooks/test-fx-hooks.sh"
{ above "*\"$fxrun\"*"; printf 'kill -TERM "$p"\nsleep 5\n'; } > "$A/tests/hooks/test-state-sync.sh"
out=$(mk "$A" hooks-test | sed 's/\x1b\[[0-9;]*m//g'; exit "${PIPESTATUS[0]}"); rc=$?
check "a signal to the recipe leaves the run red with its red suite named by its log" '[ "$rc" != 0 ] && case $out in *"HOOK TESTS FAILED: fx-hooks.sh (whole log kept: "*"case 9: red as the run is ended"*) true ;; *) echo "$out"; false ;; esac'
check "... and says so, naming the suite with no verdict" 'case $out in *"hooks-test was ended by a signal: every red suite so far is above; with no verdict: state-sync.sh"*"hooks-test FAILED: fx-hooks.sh ended-by-signal"*) true ;; *) echo "$out"; false ;; esac'

echo "parts.3: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
