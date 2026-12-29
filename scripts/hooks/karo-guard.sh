#!/usr/bin/env bash
# karo-guard.sh <event> - the one hook entry for the Rust guards (feature 449 T004, plan D7).
#
# WHY ONE BINARY BEHIND A WRAPPER (research R1-R2, `m:hooks-bash`): a Bash call ran 26 shell guards and 29 Python starts, 1,045 ms
# of CPU summed, to read one JSON input 26 times. `karo-guard` reads it once and runs every guard's check in one process.
#
# WHOSE BINARY: develop's, compiled in one place (`tools_which`, lib/tool-source.sh), for every hook's call and every tree but the ones
# that try a change: a builder's for a command only its code has, one that asks by KARO_GUARD_OWN_BUILD=1, and a tree with no shared tools (a
# suite's fixture). Those run the binary built from the sources beside this script, when they are newer. The rest of this header is theirs.
#
# WHY THE LAST GOOD BINARY (D7; the plan review of 2026-11-07): one binary is every guard, so a broken build must not turn them all
# off. Each build that passes `karo-guard --self-check` is copied to `karo-guard.good`, and that copy is the one that runs: a build that
# fails to compile, or compiles and fails its self-check, leaves the previous guards standing. It is not retried until the sources
# change again (`guard.failed` stamps the attempt), so a broken tree costs one build, not one a call.
#
# ONLY WITH NONE EVER BUILT does the call go through, with a notice and a guard-log line (`failed-open`): what a guard does today
# when its Python cannot start (`m:python-dead-fails-open` - repo-safety lets a force push to main through), and Claude Code's rule
# for a crashing hook (exit 2 alone blocks).
#
# Test seams: KARO_GUARD_TARGET (the cargo target directory), KARO_GUARD_CARGO (the cargo to build with), KARO_GUARD_BUILD_SECS (how
# long a call waits for its build; set, it is the wait whoever calls), KARO_GUARD_STALE_SECS (how long a HOOK's call waits beside a good
# binary, 462 T573), KARO_GUARD_DETACHED_SECS (the detached build's own ceiling).
set -uo pipefail
EVENT=${1:-}
# the hook's mark (462 T573, at `build` below) is read here and goes no further: the guard binary and what it starts - a watchdog, the
# idle tests' suites - are no hook's call, and a suite that inherited it would run the old binary beside a guard just edited
HOOK=${KARO_GUARD_HOOK:-}; unset KARO_GUARD_HOOK
# a suite's call of one guard, which no hook makes: the programs a project lists are then asked for this tree's own code (`listed::start_in_hook`)
[ -n "$HOOK" ] || [ "$EVENT" != --only ] || export KARO_LISTED_SUITE=1
# the paths by expansion, not by `$(cd ...)`: each subshell was a fork on every call, 7.7 ms of the wrapper's 8.6 (100 calls, 2026-11-07)
HERE=${BASH_SOURCE[0]%/*}
case "$HERE" in */..*|[!/]*) HERE="$(cd "$HERE" && pwd)" ;; esac  # settings call it by its absolute path; a relative call, or one through `..` (451 T61: writer-alive.sh reached it as lib/../, read `..` as the tree and ran a stale build), resolves
TREE=${HERE%/scripts/hooks}
# PROCESS: HOOK_AND_GUARD_BRANCH.shell_from_develop
# THE COPY KEPT WITH DEVELOP'S TOOLS BUILD (`tools_shell`, lib/tool-refresh.sh): `main-checkout` beside `scripts/` names the main
# checkout it serves. It runs the guard it was built with and never builds one. Its callers are the scripts and loops a guard starts by
# their kept paths (lib/writer-alive.sh, the watchdog's loop); a hook's call takes karo-kept.sh instead.
if [ -r "$TREE/main-checkout" ]; then
  read -r KARO_GUARD_TREE < "$TREE/main-checkout"; export KARO_GUARD_TREE
  # another project's tree, where its hooks or our own code name one, as in karo-kept.sh
  [ -z "${KARO_PROJECT_TREE:-}" ] || KARO_GUARD_TREE=$KARO_PROJECT_TREE
  exec "$TREE/karo-guard" "$@"
fi
TARGET=${KARO_GUARD_TARGET:-$HOME/.cache/l7r-cargo-target/${TREE##*/}}
GOOD="$TARGET/karo-guard.good" CHEAP= PROFILE=tool OUT=tool
# a builder's own guard, the cheap profile's (below, where it is stale): the detached build is told so, a run's fresh guard named so
[ -z "${KARO_GUARD_CHEAP:-}" ] && [ "${KARO_GUARD_FRESH:-}" != "$TARGET/karo-guard.cheap" ] || CHEAP=1; unset KARO_GUARD_CHEAP
# (its failure stamped apart: `guard.failed` would hold every other call of the tree on its last own guard, however old)
cheap() { CHEAP=1 PROFILE=dev OUT=debug GOOD="$TARGET/karo-guard.cheap" FAILED="$TARGET/guard.cheap-failed"; }
FAILED="$TARGET/guard.failed"
[ -z "$CHEAP" ] || cheap
HEALED="$TARGET/guard.healed"  # a link failure's heal tried (451 T449), cleared by a good build
LOG="$TARGET/build.log"
# GUARD_EDIT_OK: S1845 - the files a program compiles in from outside its crates, listed; no refusal changed
SOURCES=("$TREE/rust/guard" "$TREE/rust/Cargo.toml" "$TREE/rust/Cargo.lock" "$TREE/.cargo/config.toml")
# the container setup's stamp (scripts/container/setup-dev-env.sh --ensure writes it when provisioning ENDS; SETUP_STAMP_DIR is its seam)
PROVISIONED="${SETUP_STAMP_DIR:-$HOME/.cache}/karo-dev-env.stamp"

# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
# PROCESS: HOOK_AND_GUARD_BRANCH.crash_falls_back
# PROCESS: HOOK_AND_GUARD_BRANCH.failed_build_falls_back
# THE TOOLS FROM DEVELOP (feature 464 T62; `lib/tool-source.sh`'s header): a call runs develop's kept guard and builds nothing, but where
# `tools_which` says the tree's own. <ask>, what kind of call this is:
# - `hook`: develop's in any tree, and never a compile. Not a print-fresh call or one that sets its build limit (a suite's).
# - `state`: a command on the state the hooks read and write runs the hooks' guard, develop's, in any tree (477 T357, T361): the owed
#   list (`--escalation`), `permit grant`, `--builder-status`, `--agent-stall`, `--finished-run` and the sweeps by hand.
# - `own`: KARO_GUARD_OWN_BUILD=1, as `KARO_GATE_OWN_BUILD=1` for the gate: this tree's own, the build waited for, said and logged.
#   A builder's way to try the guard they are changing. No hook's call takes it.
# A FAILED BUILD OF DEVELOP'S CHANGES NOTHING HERE: `good` is the last build that passed, and it goes on. Until 2026-12-24 such a failure
# sent every hook to main's own guard, which compiled.
# A CRASH of develop's guard - any exit but 0, a pass, and 2, a block: a panic's 101, a signal's 128+n, an exec failure's 126 - is said
# and logged, and another kept guard answers the same input (`spare`, below; 477 T45). So a hook's input is read first and the guard runs
# as a child, not by `exec`. READ FROM FD 0 BY `cat`, NEVER `$(< /dev/stdin)` (477 T76): the harness hands a hook its input on a
# socket, and opening /dev/stdin on a socket fails (ENXIO), so for a day every hook gave develop's guard an empty input and passed.
# NOT CAUGHT: a guard that blocks wrongly with exit 2, or one that hangs (the harness's timeout ends the hook, a non-blocking error).
OWN=; [ -n "$HOOK" ] || OWN=${KARO_GUARD_OWN_BUILD:-}
[ -z "$OWN" ] || [ -n "${KARO_GUARD_BUILD_SECS:-}" ] || KARO_GUARD_BUILD_SECS=600  # PROCESS: NONE
ask=${OWN:+own}
if [ -z "${KARO_GUARD_PRINT_FRESH:-}${KARO_GUARD_BUILD_SECS:-}" ]; then
  if [ -n "$HOOK" ]; then ask=hook
  else
    case "$EVENT:${2:-}" in
      --escalation:* | permit:grant | --builder-status:* | --agent-stall:* | --finished-run:* | \
        --scratch-sweep:now | --scratch-sweep:dry | --scratch-sweep:cache | --scratch-sweep:cache-dry | --scratch-sweep:audit | \
        --scratch-sweep:hourly) ask=state ;;
    esac
  fi
fi
# through <note>: the call goes on unguarded, and its reader is told
through() {
  case "$EVENT" in
    PreToolUse|PostToolUse|UserPromptSubmit|SessionStart|SubagentStart|PostToolUseFailure)
      printf '{"hookSpecificOutput": {"hookEventName": "%s", "additionalContext": "%s"}}\n' "$EVENT" "$1" ;;
    *) printf '%s\n' "$1" >&2; exit 1 ;;
  esac
  exit 0
}
# PROCESS: HOOK_AND_GUARD_BRANCH.over_bound_passes
# past_bound: a guard that ended at its memory bound (exit 97, `OVER` in rust/guard/shared/os/src/bounded.rs) is asked again through no other copy:
# on 2026-12-26 the second, given the same input, took 6.4 GB after the first's 5.2 (S1833). $INPUT is the hook's input, for the log
past_bound() {
  local said="the guard passed its memory bound on $EVENT, and no other copy was asked (S1833)"
  . "$HERE/lib/guardlog.sh"
  _guard_log_write karo-guard past-bound "$said" past-bound > /dev/null 2>&1 \
    || { . "$HERE/lib/failed-open-log.sh"; failed_open_log "$said" "$TREE" > /dev/null 2>&1; } || true
  through "karo-guard: the guards passed their memory bound reading this $EVENT call, so it went through unguarded, logged as past-bound. It is a fault in a guard's reading: file it with \`make task-add\`, naming the call. A long script goes in a file by the Write tool."
}
# the kept dispatcher's guard ended so already (scripts/hooks/karo-hook)
past=${KARO_GUARD_PAST_BOUND:-}; unset KARO_GUARD_PAST_BOUND
if [ -n "$past" ]; then INPUT=$(cat); past_bound; fi
# a call with a target or cargo of its own and no `KARO_TOOLS_DIR` is a test's fixture; the suites' shim names this tree's own and the real cargo
SEAM= TOOLS_WHICH=own CRASHED=
if [ -z "${KARO_TOOLS_DIR:-}" ]; then
  case ${KARO_GUARD_TARGET:-} in ''|*/.cache/l7r-cargo-target/"${TREE##*/}") ;; *) SEAM=1 ;; esac
  case ${KARO_GUARD_CARGO:-} in ''|*/.cargo/bin/cargo) ;; *) SEAM=1 ;; esac
fi
# spare: GOOD, the guard that answers in place of develop's that crashed or is not there: the kept build nearest this tree's HEAD (main's,
# for the main checkout), this tree's own last good one, then the other kept ones, newest first - never the crashed program again
spare() {
  local b kept=
  ! tools_nearest "$TREE" karo-guard || kept=$TOOLS/good.$TOOLS_SHA/karo-guard
  while IFS= read -r b; do
    [ -n "$b" ] && [ -x "$b" ] || continue
    [ -z "$CRASHED" ] || ! cmp -s "$b" "$CRASHED" || continue
    GOOD=$b; return 0
  done < <(printf '%s\n' "$kept" "$GOOD"; ls -1dt "$TOOLS"/good.*/karo-guard 2>/dev/null)
  GOOD=$TOOLS/good/none
}
# (the detached build of `build` below has its answer: the call that started it asked)
if [ -z "$SEAM${KARO_GUARD_DETACHED:-}" ] && [ -r "$HERE/lib/tool-source.sh" ] && . "$HERE/lib/tool-source.sh"; then
  tools_cargo; tools_at "$TOOLS_REAL"
  case $ask in hook|state)
    if tools_good karo-guard; then
      if [ "$ask" = hook ]; then
        INPUT=$(cat)
        KARO_GUARD_TREE="$TREE" "$TOOLS_BIN" "$@" <<< "$INPUT"
      else KARO_GUARD_TREE="$TREE" "$TOOLS_BIN" "$@"; fi  # its stdin left alone: a make step's may be a terminal, and the commands read none
      rc=$?
      # a hook's guard answers 0 or 2 alone; a command refuses with 1 or 2
      case $ask:$rc in hook:0|hook:2) exit "$rc" ;; hook:97) past_bound ;; state:101) ;; state:*) [ "$rc" -ge 126 ] || exit "$rc" ;; esac
      CRASHED=$TOOLS_BIN
      if [ "$ask" = hook ]; then
        exec 0<<< "$INPUT"
        . "$HERE/lib/guardlog.sh"
        _guard_log_write karo-guard develop-crashed "develop's guard ($CRASHED) exit $rc on $EVENT; another kept guard answered (477 T45)" \
          develop-crashed > /dev/null 2>&1 || true
      fi
      echo "karo-guard: develop's guard exit $rc on $EVENT; another guard answers in its place (477 T45)" >&2
    fi ;;
  esac
  tools_which "$TREE" karo-guard "$ask"
  [ -z "$CRASHED" ] || TOOLS_WHICH=kept  # another guard answers for it, compiled by no call, wherever the tree stands
  if [ "$TOOLS_WHICH" = kept ]; then
    if [ -n "$CRASHED" ] || { [ "$ask" = hook ] && [ -z "$TOOLS_BIN" ]; }; then spare
    elif [ -n "$TOOLS_BIN" ] || tools_kept_wait karo-guard; then
      # the run's own fresh guard (`make hooks-test`), as karo-gate.sh's
      case ${KARO_GUARD_FRESH:-} in "$TOOLS"/good*/karo-guard) [ ! -x "$KARO_GUARD_FRESH" ] || TOOLS_BIN=$KARO_GUARD_FRESH ;; esac
      tools_first "${TOOLS_BIN%/*}/commit"; sha=$TOOLS_LINE
      [ -z "${KARO_SUITE_OTHER:-}" ] || tools_unedited "$TREE" "$sha" "${SOURCES[@]}" || : > "$KARO_SUITE_OTHER"
      [ -n "$ask${KARO_GUARD_PRINT_FRESH:-}" ] || ! tools_left "$TREE" karo-guard "$@" || exit 0  # promotion's check tree compiles nothing
      if [ -n "${KARO_GUARD_PRINT_FRESH:-}" ]; then
        [ ! -x "$TOOLS/good.$sha/karo-guard" ] || TOOLS_BIN=$TOOLS/good.$sha/karo-guard
        printf '%s\n' "$TOOLS_BIN"; exit 0
      fi
      if [ -n "${KARO_TEST_DEP_LOG:-}" ] && [ -n "${KARO_GUARD_FRESH:-}" ]; then
        for p in "${SOURCES[@]}"; do printf '%s\tc-tree\t%s\n' "${KARO_TEST_DEP_FILE:-}" "$p"; done >> "$KARO_TEST_DEP_LOG"
      fi
      export KARO_GUARD_TREE="$TREE"
      exec "$TOOLS_BIN" "$@"
    else tools_no_compile "$TREE" karo-guard; exit 1; fi
  elif [ -n "$TOOLS_ASKED" ]; then
    echo "karo-guard: KARO_GUARD_OWN_BUILD=1: ${TREE##*/} builds and runs its own guard, not develop's kept copy; logged as own-build in the guard log" >&2
    ( INPUT=; . "$HERE/lib/guardlog.sh"; guard_log karo-guard own-build "KARO_GUARD_OWN_BUILD=1 in $TREE: $*" own-build )
  fi
fi

# newer <stamp>: true when a source is newer than <stamp>, or <stamp> is missing; a directory counts, so a file added or removed is a
# change too. ONE `find -newer -print -quit` (451 T439): bash's `-nt` over a globstar walk was chosen to save find's fork when the walk
# was small, but at 449 paths it cost 8.8 ms a call in place and find 4.7 (20 and 40 runs, load 23, 2026-11-27,
# F451/measurements/2026-11-27/hook-floor/results.md) - every hook call pays it. Only the sources that exist are named (`.cargo/config.toml`
# may be absent, and find fails on a missing start path). A find that fails falls back to the walk, never to "fresh". No kept stamp
# replaces the walk: an edit moves only its file's time, so any stamp must still look at every file - or trust a signal that an edit
# made through Bash, a git fast-forward or another session never gives.
# A source put back at a time from before the build is made new and seen (`lib/put-back.sh`, S1880)
shopt -s globstar nullglob
newer() {
  [ -e "$1" ] || return 0
  local f src=()
  for f in "${SOURCES[@]}"; do [ -e "$f" ] && src+=("$f"); done
  if [ -r "$HERE/lib/put-back.sh" ] && . "$HERE/lib/put-back.sh"; then sources_moved "$TREE" "$1" "${src[@]}"; f=$?; [ "$f" -gt 1 ] || return "$f"; fi
  for f in "${SOURCES[@]}" "$TREE"/rust/guard/**; do [ "$f" -nt "$1" ] && return 0; done
  return 1
}

# stale: the good binary is older than the sources, and no build since the last change has failed - a failure that began before the
# container's setup last ended not counted (467 T27): a fresh container's first hook builds while SessionStart's setup entry is still
# installing the toolchain, so the build fails for want of cargo or rust-lld and was stamped failed; the sources then never moved, and
# every call went through unguarded (2026-11-28 13:16Z to 13:19Z, 32 failed-open entries, until a hand `rm guard.failed`). One stat,
# asked only where a failure is stamped; a build that fails after setup ended is stamped after the stamp, so it is tried once, not a call
failed_since() { [ -e "$FAILED" ] && ! newer "$FAILED" && ! [ "$PROVISIONED" -nt "$FAILED" ]; }
# A SUITE'S FIXTURE WITH NO CRATE OF ITS OWN BUILDS NOTHING: it holds a copy of these scripts and is handed its real tree's target. It runs the newest
# of that tree's own guards and the kept one. A build could only fail there: `test-pair-hooks.sh` began one of the tool profile, 71.5 s, once
# a builder's tree built no guard, and its `guard.failed` sent the tree's own calls through unguarded (2026-12-24)
crateless=
case $TARGET in */.cache/l7r-cargo-target/*) [ -e "$TREE/rust/Cargo.toml" ] || crateless=${KARO_TOOLS_DIR:-${TARGET%/l7r-cargo-target/*}/l7r-tools}/good/karo-guard ;; esac
[ -z "$crateless" ] || for f in "$TARGET/karo-guard.cheap" "$crateless"; do [ ! -x "$f" ] || [ ! "$f" -nt "$GOOD" ] || GOOD=$f; done
# (nor is a tree that runs develop's kept guard ever stale: it is here for a spare one alone)
stale() { [ "$TOOLS_WHICH" != kept ] && [ -z "$crateless" ] && newer "$GOOD" && ! failed_since; }
# a failed build stamped in a builder's target, by an older wrapper or a fixture, holds back no kept guard
failed_builder() {
  [ "$TOOLS_WHICH" != kept ] && [ -z "$crateless" ] && failed_since && newer "$GOOD" && [ -r "$HERE/lib/tool-source.sh" ] && . "$HERE/lib/tool-source.sh" && tools_builder_tree "$TREE"
}

# BOUNDED, AND NEVER WAITED ON (T004, measured 2026-11-07): a clone's first build took 5.7 s idle and 19.1 s with every core busy,
# past the 10 s most hook entries allow - and a hook killed by its timeout stamps nothing and logs nothing, so every call would go
# through unguarded with no record. The call waits for its build at most KARO_GUARD_BUILD_SECS (45 s; a hook's call beside a good binary
# not at all, 462 T573 below), inside the entry's timeout. A call that
# finds another building does not wait for the lock either (waiting is the same silent kill): it runs what is there.
#
# PAST THE LIMIT THE BUILD IS LEFT TO FINISH, NOT CUT (feature 451 T452): until T452 the limit was `timeout`'s SIGTERM to cargo, and a
# build cut mid-write broke the next link 16 of 31 times on rust/guard (T336, docs/process/POOL_TREE_PREWARMED/measurements/2026-11-26/prewarm-link/) - the likely
# writer of 2026-11-27's bad libkaro_guard rlib, 49 minutes of every hook on an old binary (T449). Now the build runs in a session of its
# own (`setsid`: a hook's process group killed, or the session ending, leaves it running), its stdin /dev/null and its output in
# build.log, holding guard.lock - taken by the call and handed down, so no second call starts another - and the call stops WAITING at
# the limit and runs the last good binary, as it did. The build writes its result when it ends: the good binary's copy and self-check,
# or guard.failed, each stamped with the build's START time, so a source edited while it ran is newer than what it built and the next
# call builds again. It is cut where its run is gone (`run_watch`, below) and where it is HUNG, unstamped as any build at a limit was: one that has written no file for
# KARO_GUARD_DETACHED_SECS (600 s, a GUESS knob) while its cargo runs (`cargo_run`, below).
#
# A NEVER-BUILT GUARD BEFORE A MAKE STEP (451 T286): hooks run the mirror's copy of this script, so a tree's own binary is first built
# by its own `make` - the disk floor of `make done` and `make land` (`DISK_FLOOR`) - and with none ever built that
# call's only answer is exit 1: a fresh tree's first closing checks died there twice at load 56 (2026-11-26), the cold build past 45 s.
# KARO_GUARD_COLD_SECS, which only such a caller sets (no hook entry: its harness timeout is the bound above), gives a call with NO good
# binary that bound in seconds for the whole of it - waiting for another call's build, then building - so it builds instead of dying.
# With a good binary, stale or not, the seam changes nothing: the last good one runs at once as before.
#
# A HOOK'S CALL BESIDE A GOOD BINARY DOES NOT WAIT (462 T573; the GM 2026-11-28: "Waiting 45 seconds for a 63-second compilation seems
# like the worst of both worlds"): the 45 s was a KILL limit under the harness's 60 s, and when T452 made it "stop waiting" nobody
# re-derived it - a hook's call waited 45 s for a 67.9 s build (the mirror's, 2026-11-28 ~15:47Z, a prompt held that long) and then ran
# the last good binary, as it could have at once. The wait buys one thing, the new guards on THIS call instead of the next, and every
# other call made while a build runs already goes without it (the lock is never waited on). So a call that `scripts/hooks/karo-hook`
# marks (KARO_GUARD_HOOK=1), with a good binary to run, waits KARO_GUARD_STALE_SECS: 0, a GUESS knob. Its measurement
# (F462/measurements/2026-11-28/t573-guard-wait/results.md): a warm build after ONE comment line took 0.9 to 17.3 s, median 7.0 (12 runs,
# load 28-37), four restored files 24.6 s; a hook's build is the mirror's after a fast-forward, a landing's files, and the one on record
# took 67.7 s (five other trees' last builds 17.5 to 49.7 s) - no wait of a few seconds covers these. Raise it only where most of a hook's
# builds would end inside it.
# A HOOK'S CALL WITH NO GOOD BINARY DOES NOT WAIT EITHER (467 T27): hooks run the mirror's copy (`karo-hook`), so the one hook that meets
# no good binary is a fresh container's - its ~/.cache, and every build in it, wiped (the guard log's one such hook entry, 2026-11-28
# 13:16Z; the other no-binary entries, pool trees' and fixtures', were make steps and suites). It waited 45 s for a build from nothing
# that takes 36.7 s at load 2 to 10 (2026-11-28) and passed 45 s at load 56 (451 T286), with the toolchain often still being installed
# beside it by setup's own entry - and every other call made meanwhile went through unguarded anyway (the lock is never waited on), so
# the wait bought the guards on one call at most, the case 462 T573 already priced at no wait. It goes through at once, with D7's
# notice saying the build runs, and the call after it ends runs the guards; the entries' timeouts stay as they are (no hook waits).
# Kept as it was: a call that sets KARO_GUARD_BUILD_SECS (hooks-test's 600 s, land-tooling's
# 300 s, the handout's), a print-fresh call, and every call no hook made - a `make` target or a suite run by hand reaches this file
# unmarked and still waits for the guard it just edited, where a short wait would hand it the old binary without a word.
build() {
  ! declare -F tools_no_compile > /dev/null || ! tools_no_compile "$TREE" karo-guard || return 0
  local secs=${KARO_GUARD_BUILD_SECS:-45} lock=-n began=${EPOCHREALTIME/,/.} wait
  if [ -n "$HOOK" ] && [ -z "${KARO_GUARD_BUILD_SECS:-}${KARO_GUARD_PRINT_FRESH:-}" ]; then secs=${KARO_GUARD_STALE_SECS:-0}; fi
  if [ -n "${KARO_GUARD_COLD_SECS:-}" ] && [ ! -x "$GOOD" ]; then
    secs=$KARO_GUARD_COLD_SECS lock="-w $KARO_GUARD_COLD_SECS"
    echo "karo-guard: no guard binary has been built in $TREE yet; building it first (up to $secs s; its log $LOG)" >&2
  fi
  run_named
  exec 9> "$TARGET/guard.lock"
  flock $lock 9 && stale || { exec 9>&-; return 0; }  # another call is building, or built it since this one looked
  : > "$LOG"  # truncated under the lock: a second call never truncates the log of the build it skipped
  # the build, detached, inherits fd 9 and so the lock; this call lets its own copy go and waits on the lock for what is left of its limit
  KARO_GUARD_DETACHED=$secs KARO_GUARD_WHY=${why:-} KARO_GUARD_CHEAP=$CHEAP KARO_GUARD_RUN=${KARO_GUARD_RUN:-${SUITE_BY:-}} setsid bash "$HERE/${BASH_SOURCE[0]##*/}" < /dev/null >> "$LOG" 2>&1 &
  exec 9>&-
  wait=$secs
  # what the wait for the lock left of a cold call's bound (451 T286); a hook's call never waited, so its limit stands whole
  [ "$lock" = -n ] || wait=$(awk -v s="$secs" -v a="$began" -v b="${EPOCHREALTIME/,/.}" 'BEGIN { l = s - (b - a); print (l > 0.1) ? l : 0.1 }')
  flock -w "$wait" "$TARGET/guard.lock" true 2>/dev/null || detached=1
  [ -z "${detached:-}" ] || echo "karo-guard: the build passed this call's $secs s limit; it carries on detached (pid $!), and the next call after it ends runs what it built (feature 451 T452)" >> "$LOG"
}

# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.hung_build_cut
# GUARD_EDIT_OK: 527 T73 - the ceiling counts a build that stands still, never one that waits its turn; no guard weakened
# cargo_run: the build, cut only where it is hung. THE CLOCK STARTS WITH CARGO, which starts on its first compiler token, and starts over
# at each file written under the profile's directory: a wait for the store, a slot or a token is no hang, and a slow build
# writes as it goes. WHY: one clock over the waits and the build together cut 13 of 32 builds from 03:00Z to 06:10Z on 2026-12-25, each
# cut crate begun again by the next call. FILES, NOT CPU: a compiler that loops uses CPU for ever and would hold its token for ever.
# NOT CAUGHT: a hang while another build writes in the same directory, until that build ends. Exits 124 where it cut. What cargo compiled
# goes to its caller's <json>, a heal's second run after the first's, with cargo's reason for each crate (`cargo_log_apart`, S1750); the
# diagnostics are still rendered to the log (499 T62), when cargo ends. A build killed whole leaves them in guard.cargo.err
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.builder_build_cheap
# A BUILDER'S OWN GUARD IS MADE FROM ITS TREE'S TEST BUILD (S160, as S134 has the gate's programs): `--examples`, of which the guard has none,
# makes cargo count the dev-dependencies' features (`testkit`), the set the tests compiled every guard crate with. Without it the family is
# compiled again. Which of the two runs, a test or the guard: `rust/guard/shared/text/src/env.rs`
cargo_run() {
  local pid watch rc cut="$TARGET/guard.cut" err="$TARGET/guard.cargo.err"
  rm -f "$cut"
  # `timeout` is no limit here, 30 days: it hands the watcher's signal on to cargo and its compilers, as it did at the ceiling. Never
  # `timeout 0`: this machine's (uutils 0.10.0) then takes the signal and does nothing
  # with what the tests' compiles have, so that a library holds no path of its tree and one another tree compiled is served (S1947)
  env "${SHARED_CACHE[@]}" CARGO_LOG="$CARGO_WHY" CARGO_TARGET_DIR="$TARGET" timeout 30d "$cargo" build --profile "$PROFILE" --quiet --message-format=json-render-diagnostics --manifest-path "$TREE/rust/Cargo.toml" -p karo_guard ${CHEAP:+--bin karo-guard --examples} >> "$json" 2> "$err" 9>&- &
  pid=$!
  hung_watch "$pid" "$secs" "$cut" &
  watch=$!
  wait "$pid"; rc=$?
  kill "$watch" 2>/dev/null; wait "$watch" 2>/dev/null
  cargo_log_apart "$err" "$json"; cat "$err" >&2; rm -f "$err"
  [ "$rc" -eq 0 ] || [ ! -e "$cut" ] || rc=124
  return "$rc"
}

# looks <seconds> <longest>: a watcher's pace over that time - the seconds between two looks, a twentieth of it but no longer than
# <longest>, and how many looks make it up. A WATCHER COUNTS LOOKS, NOT THE CLOCK (GUARD_EDIT_OK: S1799 - a hung build is cut later,
# never sooner; no guard weakened): each look is at least its pace after the one before, so a build is cut no sooner than the time asked
# after the last look that saw it write (`run_watch`: at most one look sooner, its first gone look counted), and a stretch in which the
# machine stood still is one look, not the whole limit. WHY: by the clock, one such stretch cuts a build that was writing (2.2 s between
# two looks of 0.1 s, 2.8 s between two writes of 0.2 s, at load 130, 2026-12-25)
looks() { awk -v s="$1" -v m="$2" 'BEGIN { t = s / 20; t = (t > m) ? m : (t < 0.1) ? 0.1 : t; print t, int(s / t + 0.999) }'; }

# hung_watch <pid> <seconds> <cut>: ends <pid> once nothing under the profile's directory was written for that long, <cut> made first
hung_watch() {
  local pid=$1 secs=$2 cut=$3 mark="$TARGET/guard.progress" tick most quiet=0 f
  # the lock, the slot and the token are the build's: a copy held here, or by a `sleep` left over, would keep them past its end
  for f in /proc/"$BASHPID"/fd/*; do f=${f##*/}; case $f in 0|1|2|255) ;; *) eval "exec $f>&-" ;; esac; done
  # PROCESS: GUESS - a look twenty times in the limit, 15 s apart at most
  read -r tick most <<< "$(looks "$secs" 15)"
  touch "$mark"
  while sleep "$tick"; kill -0 "$pid" 2>/dev/null; do
    if [ -n "$(find "$TARGET/$OUT" -newer "$mark" -print -quit 2>/dev/null)" ]; then
      touch "$mark"; quiet=0
    elif quiet=$((quiet+1)); [ "$quiet" -ge "$most" ]; then
      : > "$cut"; kill -TERM "$pid" 2>/dev/null; return 0
    fi
  done
}

# A BUILD ENDS WITH THE RUN IT WAS MADE FOR (GUARD_EDIT_OK: 527 T01 - a build is ended, no guard decision changed): a run of the suites
# names itself, KARO_GUARD_RUN its pid, and a suite run by hand is found by `suite_kept` (SUITE_BY). `build` writes the newest such run,
# its pid and start, in guard.run, and the detached build watches it: once it has been gone for KARO_GUARD_RUN_GONE_SECS the build ends,
# still in line for a compiler token or compiling. WHY: 522 T33's build in b11 stood in that line 22 minutes after its run was dead
# (2026-12-24). NOT AT ONCE: a builder's make is cut at about 170 s and asked again, and ended at once each call would start again at the
# back of the line. A call that names no run takes guard.run away, and the build finishes as T452 has it. A compile cut mid-write that
# breaks the next link is healed there (T449).
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.build_ends_with_run
# run_id <pid>[.<start>]: that process's <pid>.<start>, nothing where it is gone
run_id() {
  local pid=${1%%.*} s a
  read -r s 2>/dev/null < "/proc/$pid/stat" || return 0
  read -r -a a <<< "${s##*) }"; printf '%s.%s\n' "$pid" "${a[19]}"
}
# run_named: guard.run as this call has it
run_named() {
  local run=${KARO_GUARD_RUN:-${SUITE_BY:-}}
  if [ -n "$run" ]; then run_id "$run" > "$TARGET/guard.run"; elif [ -e "$TARGET/guard.run" ]; then rm -f "$TARGET/guard.run"; fi
}
# run_watch: in a build's own session alone, whose every process it ends (cargo too, which `timeout` puts in a group of its own)
run_watch() {
  # PROCESS: GUESS - two minutes, the time in which a call made again takes the build over
  local secs=${KARO_GUARD_RUN_GONE_SECS:-120} tick most gone=0 run f
  for f in /proc/"$BASHPID"/fd/*; do f=${f##*/}; case $f in 0|1|2|255) ;; *) eval "exec $f>&-" ;; esac; done
  [ "$(ps -o sid= -p $$ | tr -d ' ')" = "$$" ] || return 0
  read -r tick most <<< "$(looks "$secs" 5)"
  while sleep "$tick"; do
    [ -e "$TARGET/guard.run" ] || return 0
    run=; read -r run 2>/dev/null < "$TARGET/guard.run"
    if [ -n "$run" ] && [ "$(run_id "$run")" = "$run" ]; then gone=0; continue; fi
    gone=$((gone+1)); [ "$gone" -ge "$most" ] || continue
    echo "karo-guard: the build was ended: the run it was made for has been gone for $secs s (527 T01); the next call builds again" >> "$LOG"
    pkill -TERM -s "$$"; return 0
  done
}

# the detached build (feature 451 T452): its whole run, the lock already held on fd 9; `hook` is the limit its call waited
detached_build() {
  local hook=$1 cargo=${KARO_GUARD_CARGO:-} secs=${KARO_GUARD_DETACHED_SECS:-600} started="$TARGET/guard.started" f
  [ -n "$cargo" ] || { [ -x "$HOME/.cargo/bin/cargo" ] && cargo="$HOME/.cargo/bin/cargo" || cargo=cargo; }
  # never under the limit its call waits: a caller that waits longer (`make builder-tree`'s 1800 s, hooks-test's 600 s) keeps its bound
  secs=$(awk -v c="$secs" -v h="$hook" 'BEGIN { print (h + 0 > c + 0) ? h : c }')
  # every descriptor but its stdio and the lock closed: one inherited from the caller (a harness pipe, a test's lock) is not held to its end
  # NO `2>/dev/null` ON THE CLOSE (477 T573): under a temporary redirection bash keeps stderr's copy in the lowest free descriptor
  # from 10 up: with 3-8, 9 and 10 inherited, /dev/null opened at 10 (freed by the close before), the copy took 11 and the `exec`
  # closed 11, the glob's own listing named there: fd 2 stayed /dev/null and every line of the build was lost - 28 reds in the tier's
  # check-2760 (2026-12-15). Closing a descriptor no longer open is silent in bash, so nothing needs hushing
  for f in /proc/$$/fd/*; do f=${f##*/}; case $f in 0|1|2|9|255) ;; *) eval "exec $f>&-" ;; esac; done
  # WHERE ITS OUTPUT GOES, SAID IN build.log BY PATH (477 T82): in the correctness tier's tree alone (check-1591..1594, 10 kept logs,
  # 477 T73) every line this build wrote to stderr was missing from build.log while its call's lines were there, and nothing said where
  # they went. So its first line, written to the log by name, not through its stderr, names that stderr and whether it is build.log
  # (`-ef`, the same file, no fork); a build whose output is lost is then read from the log the next red keeps. The link is read as
  # /proc/$$, this shell's: readlink's own /proc/self/fd/2 would be the substitution's redirection, never the build's stderr
  local to=build.log; [ /proc/self/fd/2 -ef "$LOG" ] || to="NOT build.log"
  printf 'karo-guard: the detached build (pid %s) began; its stderr is %s (%s)\n' "$$" "$(readlink "/proc/$$/fd/2" || echo unreadable)" "$to" >> "$LOG"
  touch "$started"
  # THE LINKER (T96): a hook runs from the session's directory, which may be outside this tree; the build runs from the tree's root,
  # where cargo finds `.cargo/config.toml` (rust-lld), and a toolchain that moved is a failed build that says the fix in the log
  cd "$TREE" || return 0
  . "$HERE/lib/lld-path.sh"
  if lld_missing "$TREE"; then touch -r "$started" "$FAILED"; return 0; fi
  # the tool profile (T95): incremental release, shared with karo-gate, so a guard edit rebuilds in about 1.5 s, not 15 s
  local t0=${EPOCHREALTIME/,/.} rc gate
  # A BUILD SLOT AND A PHASE LINE (feature 461 T207, `lib/build-slot.sh`): a wide slot, whose wait is no part of
  # the build's clock (the call that started it waits only its limit, detached as ever) - a test's stand-in cargo
  # (`build_slot_cargo`) takes one only where it names its own directory; a real one always does, though its target is named (497 T54)
  . "$HERE/lib/build-slot.sh"
  build_slot_cargo "$cargo"
  take_slot() {
    # GUARD_EDIT_OK: 477 T358 - the coordinator's own build waits AHEAD of every other taker (`build_slot_ahead_of`); no guard weakened
    if [ -z "$BUILD_SLOT_REAL${KARO_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
    build_slot_ahead_of "$TREE"
    build_slot_critical_of "$TREE"  # GUARD_EDIT_OK: 494 T58 - a repair promotion waits for builds on the critical slot
    BUILD_SLOT_WHY="the guard's build is never told"  # its Phase line's `wide` (497 T46)
    KARO_BUILD_CRITICAL=$BUILD_SLOT_CRITICAL BUILD_SLOT_TARGET=$TARGET/$OUT HOME=$BUILD_SLOT_HOME build_slot_take "${TREE##*/} (pid $$): cargo build --profile $PROFILE -p karo_guard" "${secs%.*}" "$TREE" karo-guard tool-build "$BUILD_SLOT_AHEAD"
  }
  # GUARD_EDIT_OK: 497 T90 - A GUARD BUILT FROM THE SAME SOURCES BY ANOTHER TREE (`lib/tool-store.sh`) is copied in place of a build, and
  # one being built is waited for as long as this build's limit; it passes the self-check below as a build does. The same code, no guard
  # weakened. A test's fixture (a seam and no `KARO_TOOLS_DIR`) asks no store
  local served=
  . "$HERE/lib/tool-store.sh"
  tools_at "$BUILD_SLOT_HOME"; tool_store_none "$TREE" "$TARGET/$OUT" karo-guard
  if [ -z "$CHEAP" ] && { [ -n "${KARO_TOOLS_DIR:-}" ] || [ -z "${KARO_GUARD_TARGET:-}${KARO_GUARD_CARGO:-}" ]; }; then
    KARO_TOOLS_WAIT_SECS=${secs%.*} tool_store_open "$TREE" "$TARGET/$OUT" karo-guard
  fi
  if tool_store_turn take_slot; then tool_store_serve karo-guard && served=1 || tool_store_turn take_slot; fi
  # beside the profile's directory, never in it: a write there is progress to `hung_watch`. One path, so a killed build leaves one file
  local json="$TARGET/guard.cargo.json"
  rm -f "$json"
  # PROCESS: RUST_BUILD_SETTINGS.unchanged_from_cache
  local SHARED_CACHE=()
  [ -z "$CHEAP" ] || [ -n "$served" ] || shared_cache_on "$TREE" "$TARGET" "$BUILD_SLOT_HOME"
  rc=0; [ -n "$served" ] || cargo_run || rc=$?
  # A LINK FAILURE IS HEALED ONCE (feature 451 T449): from 2026-11-27T05:47Z the clone's karo_guard rlib held ten `.llvm.<n>` symbols no
  # member defined (rust-lld: undefined hidden symbol) while its fingerprint was fresh, so every build relinked the binary against it,
  # stamped guard.failed and left every hook on the 05:03Z binary for 49 minutes; moving the incremental directories aside did not
  # help (cargo never recompiled the "fresh" crate), moving the two crates' deps and fingerprints aside made it link in 40 s. So a
  # link failure drops those (and their incremental sessions; every other crate's kept), under cargo's own lock of the profile, and
  # rebuilds once - cut as hung, it is not stamped failed, as any build cut so. ONCE A SOURCE CHANGE,
  # not once a call: `guard.healed` marks the heal tried, so a link that fails again before the sources move is stamped failed - a
  # real linker fault, or a rebuild that a cut re-broke, costs one heal, never one on every call. The lock is waited on for the
  # limit, counted from here (detached, a gate build holding the profile is waited out, 451 T452).
  if [ "$rc" -ne 0 ] && [ "$rc" -ne 124 ] && grep -q -e 'undefined hidden symbol' -e 'linking with' "$LOG"; then
    local tool="$TARGET/$OUT" stale=() c
    for c in karo_guard karo_guard_run_state karo_guard_command_rules karo_guard_upkeep karo_guard_session karo_guard_builders karo_guard_questions karo_guard_tree_rules karo_text karo_os karo_base karo_records karo_tree_walk karo_check_rounds karo_hooks karo_lane karo_lane_facts karo_paths karo_event_log karo_queue karo_set_down; do
      stale+=("$tool"/deps/*"$c"* "$tool"/.fingerprint/"$c"-* "$tool"/incremental/"$c"-*)
    done
    if [ -e "$HEALED" ] && ! newer "$HEALED"; then
      echo "karo-guard: the link failed again, and its heal was tried since the sources last changed: stamped failed (feature 451 T449)" >&2
    elif mkdir -p "$tool" && flock -w "$secs" "$tool/.cargo-lock" rm -rf "${stale[@]}" 9>&-; then
      touch -r "$started" "$HEALED"
      echo "karo-guard: the link failed (rust-lld: undefined hidden symbol, or the link line); dropped $OUT/deps, $OUT/.fingerprint and $OUT/incremental of karo_guard, its families and the shared crates, rebuilding once (feature 451 T449)" >&2
      rc=0; cargo_run || rc=$?
      [ "$rc" -eq 0 ] && echo "karo-guard: rebuilt and linked" >&2
    else
      echo "karo-guard: the link failed, and cargo's lock of tool/ stayed held to the limit: dropped nothing; the next call heals it (feature 451 T449)" >&2
      rc=124
    fi
  fi
  build_slot_drop
  shared_cache_off "$TREE" "$TARGET" "$BUILD_SLOT_HOME"
  gate=$(build_slot_writer "$TARGET" "${KARO_TOOLS_DIR:-$BUILD_SLOT_HOME/.cache/l7r-tools}")
  [ -n "$served" ] || BUILD_SLOT_KEPT_WHY=${KARO_GUARD_WHY:-} BUILD_SLOT_CARGO_JSON=$json build_slot_phase "$gate" "$TREE" "$(_build_slot_s "${t0/./}")" "$rc" karo-guard
  rm -f "$json"
  # the store's log says which (499 T29): the hung build's limit, or cargo's exit
  if [ "$rc" -eq 124 ]; then tool_store_fail "limit $secs s"; elif [ "$rc" -ne 0 ]; then tool_store_fail "cargo exit $rc"; fi
  if [ "$rc" -eq 124 ]; then
    echo "karo-guard: the build was cut: it wrote no file for $secs s, or cargo's lock stayed held that long; the next call builds again" >&2
  elif [ "$rc" -ne 0 ]; then
    touch -r "$started" "$FAILED"
  elif "$TARGET/$OUT/karo-guard" --self-check > /dev/null 9>&-; then
    cp "$TARGET/$OUT/karo-guard" "$GOOD.tmp" && touch -r "$started" "$GOOD.tmp" && mv -f "$GOOD.tmp" "$GOOD" && rm -f "$FAILED" "$HEALED"
    [ -n "$served" ] || tool_store_put karo-guard  # kept past its self-check alone
  else
    echo "karo-guard: the build compiled and failed its --self-check" >&2
    touch -r "$started" "$FAILED"
  fi
  awk -v h="$hook" -v a="$t0" -v b="${EPOCHREALTIME/,/.}" \
    'BEGIN { if (b - a > h) printf "karo-guard: the build took %.1f s, past the hook'"'"'s %s s limit; it finished detached (feature 451 T452)\n", b - a, h }' >&2
}
if [ -n "${KARO_GUARD_DETACHED:-}" ]; then
  hook=$KARO_GUARD_DETACHED; unset KARO_GUARD_DETACHED
  watch=; [ -z "${KARO_GUARD_RUN:-}" ] || { run_watch & watch=$!; }
  unset KARO_GUARD_RUN
  detached_build "$hook"; [ -z "$watch" ] || kill "$watch" 2>/dev/null; exit 0
fi

# GUARD_EDIT_OK: feature 449 T205 - THE RUN'S FRESH BINARY, as `karo-gate.sh`'s: `make hooks-test` asks once, before its fan-out,
# which good binary is fresh (KARO_GUARD_PRINT_FRESH=1 prints it, below) and exports it as KARO_GUARD_FRESH; a call whose $GOOD is
# that binary skips the walk of rust/guard (about 2,000 paths a call, 266,643 lines of sync-with-main's read log on 2026-11-19).
# Under the read recorder the walk tied a suite to the guard's sources, so the call writes those roots to its log as `c-tree`
# lines, which tests/hooks/hookrun.sh expands to every path under them before `trace stamp`. Another target walks as before.
if [ -n "${KARO_GUARD_FRESH:-}" ] && [ "$KARO_GUARD_FRESH" = "$GOOD" ] && [ -x "$GOOD" ]; then
  if [ -n "${KARO_TEST_DEP_LOG:-}" ]; then
    for p in "${SOURCES[@]}"; do printf '%s\tc-tree\t%s\n' "${KARO_TEST_DEP_FILE:-}" "$p"; done >> "$KARO_TEST_DEP_LOG"
  fi
elif stale || failed_builder; then
  # A SHELL SUITE'S CALL RUNS A KEPT GUARD (516; `lib/suite-build.sh`). The shim's target and cargo are this tree's own: no fixture's seam
  seams=${KARO_TOOLS_DIR:-}$SEAM SUITE_BIN= SUITE_BY=
  SUITE_WORDS=("$@")
  if [ -z "$HOOK$OWN" ] && [ -r "$HERE/lib/suite-build.sh" ] && . "$HERE/lib/suite-build.sh" && suite_kept "$TREE" karo-guard "$TARGET/.suite.karo-guard" "$seams" "${SOURCES[@]}"; then
    [ -z "${KARO_GUARD_PRINT_FRESH:-}" ] || { printf '%s\n' "$SUITE_BIN"; exit 0; }
    GOOD=$SUITE_BIN
  else
    # IN A BUILDER'S TREE NO CALL BUILDS THE GUARD (`tools_kept_any`, lib/tool-source.sh) but for a command its own code adds, and a suite
    # or a print-fresh call after an edit of that code: they are to test it. That build is the cheap one, of a name of its own
    # (`karo-guard.cheap`), which no store keeps and no other tree runs. `bench` times this tree's guard, so it too builds.
    # KARO_GUARD_OWN_BUILD=1, which the line names, asks for it by hand.
    # PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
    # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.builder_build_cheap
    # NOR DOES ANY CALL WHERE THE TASK HAS NOT CHANGED THE GUARD'S OWN CODE (`tools_spare_build`), KARO_GUARD_OWN_BUILD=1 and a suite's among
    # them: that setting is then passed over, and so is KARO_SUITE_BUILD=own. OWN_BUILD_OK="<reason>" goes past it.
    # PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
    kept= spare= why= asks="${SUITE_RUN:-}${KARO_GUARD_PRINT_FRESH:-}${KARO_GUARD_BUILD_SECS:-}"
    if [ -n "$seams" ] && [ -z "${KARO_TOOLS_DIR:-}" ]; then :
    elif [ -r "$HERE/lib/tool-source.sh" ] && . "$HERE/lib/tool-source.sh" && tools_builder_tree "$TREE"; then
      tools_cargo; tools_at "$TOOLS_REAL"; tools_clone_of "$TREE"
      ! tools_spare_build "$TREE" karo-guard || spare=1
      was=$asks
      # ESCAPE RECORDED ELSEWHERE: OWN_BUILD_OK
      [ -z "$spare" ] || [ -n "${OWN_BUILD_OK:-}" ] || asks=spare
      TOOLS_BESIDE_WHY=
      case "$asks:$EVENT" in
        :bench|:--version|:--self-check) why="$EVENT times or checks this tree's own" ;;
        :*|spare:*) tools_kept_any "$TREE" karo-guard "$TOOLS_CLONE" "$@" && kept=${TOOLS_BIN%/*} GOOD=$TOOLS_BIN; why=${TOOLS_BESIDE_WHY:-no kept build} ;;
        *) why="own build asked"; [ -n "$OWN" ] || why="a suite's call" ;;
      esac
      [ -z "$spare" ] || why=$(tools_unchanged_why "$why")
      if [ -n "$kept" ] && [ -n "$spare" ]; then
        [ -z "$OWN" ] || echo "karo-guard: KARO_GUARD_OWN_BUILD is passed over: this task has not changed the guard's own code, so a kept build runs; make rust-test CRATE=<dir> tries a changed library" >&2
        [ -z "$was" ] || [ -z "${KARO_SUITE_OTHER:-}" ] || tools_unedited "$TREE" "$(cat "$kept/commit")" "${SOURCES[@]}" || : > "$KARO_SUITE_OTHER"
        [ -z "${KARO_GUARD_PRINT_FRESH:-}" ] || { printf '%s\n' "$GOOD"; exit 0; }
      fi
      [ -n "$kept" ] || cheap
    fi
    if [ -n "$kept" ]; then
      # the suites' runner's own verbs render no guard: said only where their code differs (S24, `suite_guard_said`)
      said=$HOOK${SUITE_RUN:-}  # a suite reads what a guard says
      case $EVENT in messages|deps|trace) tools_own karo-guard "$EVENT"; ! tools_unedited "$TREE" "$(cat "$kept/commit")" "${TOOLS_OWN_IN[@]}" || said=1 ;; esac
      own_way="; KARO_GUARD_OWN_BUILD=1 builds and runs the tree's own"; [ -z "$spare" ] || own_way=
      [ -n "$said" ] || echo "karo-guard: a kept build, $(cut -c1-10 "$kept/commit"), without what this tree or its base changes in the guard (its crates' own tests try the change)$own_way" >&2
    elif stale; then mkdir -p "$TARGET" && build; fi
  fi
fi
# KARO_GUARD_PRINT_FRESH=1 (T205): the good binary, built above when stale, printed where no source is newer than it (exit 1 where
# one is: a failed build, a build past its limit, none ever built). With none named, its stderr is ONE line, the reason (feature 451 T449):
# the build log's first error line where the build failed, so `make hooks-test` and test-parts.3.sh stop on it instead of running fixtures
# that exec an empty path (14 FAIL, `exec: : Permission denied`, 2026-11-27); otherwise the limit, or that none is built yet
# A print-fresh call is never a hook's, so where another call's build holds the lock it WAITS for it, within the limit, and asks again
# (a hook's own build in the clone while `make hooks-test` starts must not read as a guard that does not build)
if [ -n "${KARO_GUARD_PRINT_FRESH:-}" ]; then
  fresh() { [ -x "$GOOD" ] && ! newer "$GOOD"; }
  failed() { failed_since; }
  held=
  # (a build this call started and left running past the limit, 451 T452, is said as one past the limit, not waited for again)
  if ! fresh && ! failed && [ -z "${detached:-}" ]; then
    if flock -w "${KARO_GUARD_BUILD_SECS:-45}" "$TARGET/guard.lock" true 2>/dev/null; then stale && build; else held=1; fi
  fi
  if fresh; then printf '%s\n' "$GOOD"; exit 0; fi
  if failed; then
    why=$(grep -m1 'error' "$LOG" 2>/dev/null); printf '%s\n' "${why:-the build failed and $LOG says no error}" >&2
  elif [ -n "$held" ]; then
    printf "another call's build held the lock past the %s s limit; run again\n" "${KARO_GUARD_BUILD_SECS:-45}" >&2
  else
    printf 'its build did not finish inside the %s s limit; run again and it carries on\n' "${KARO_GUARD_BUILD_SECS:-45}" >&2
  fi
  exit 1
fi
if [ -x "$GOOD" ]; then
  export KARO_GUARD_TREE="$TREE"  # the tree a decider asks its tools in (T006: the tools stay theirs until phase 3)
  [ -n "$HOOK" ] || exec "$GOOD" "$@"
  INPUT=$(cat)
  "$GOOD" "$@" <<< "$INPUT"; rc=$?
  [ "$rc" != 97 ] || past_bound
  exit "$rc"
fi

# none ever built: the call goes through, said and recorded. Its stdin is read only for a hook event's input: a command's (`messages
# store`, `deps --keys`) is its caller's, and a make run in the background holds one that never ends, so a `cat` there hung (527 T36)
INPUT=
case "${HOOK:+hook}:$EVENT" in hook:* | :[[:upper:]]* | :--only) INPUT=$(cat) ;; esac
. "$HERE/lib/guardlog.sh"
# the entry is the gate's (`karo-gate log guard`, feature 449 T143); where the gate has no binary either, the one entry written without
# one (`lib/failed-open-log.sh`, the T143 plan review): the only record that the guards did not run, on the tree where nothing else leaves one
if ! _guard_log_write karo-guard failed-open "no good karo-guard binary has been built (see $LOG)" failed-open >/dev/null 2>&1; then
  . "$HERE/lib/failed-open-log.sh"
  failed_open_log "no good karo-guard binary has been built (see $LOG)" "$TREE" >/dev/null 2>&1 || true
fi
note="karo-guard: no good guard binary has ever been built from $TREE, so this $EVENT call went through unguarded. The build's output is in $LOG; fix the build and the next call builds it."
[ "$TOOLS_WHICH" != kept ] || note="karo-guard: no guard built from develop is kept yet, so this $EVENT call went through unguarded. Develop's refresh builds it (log $TOOLS/build.log), and the call after it ends runs the guards."
# a build still running (this call's, left detached, or another's: the lock held) is said as one, not as a build to fix (467 T27)
[ "$TOOLS_WHICH" = kept ] || flock -n "$TARGET/guard.lock" true 2>/dev/null \
  || note="karo-guard: no good guard binary has been built from $TREE yet, so this $EVENT call went through unguarded; its build is running (log $LOG), and the call after it ends runs the guards."
through "$note"
