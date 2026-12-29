#!/usr/bin/env bash
# hookrun.sh - run ONE guard suite, for the parallel `hooks-test` (feature 172).
#
# Usage: hookrun.sh <work-dir> <gitdir> <guard> <suite> <sha>          run one job: a suite, or one shard of a split suite
#        hookrun.sh --jobs <dir> <suite>...                              each suite's job files: `<suite> <job>...` a line
#        hookrun.sh --orphans <dir> <suite>...                           every shard whose suite is none of these, and every whole suite that is none (exit 1 if any)
#        hookrun.sh --close <work-dir> <gitdir> <guard> <sha> <shard>... stamp a split suite green when every shard's job is
#        hookrun.sh --sweep [<gitdir>]                                   remove killed runners' leftover directories, and bound the kept failed logs, once a run
#        hookrun.sh --keep <gitdir> <job> <log>                          keep a failed log no job wrote; print its name
#        hookrun.sh --swept <work-dir> <gitdir> <guard> <suite> <sha>   a job of a run that has swept: it lists no temp directory
#        hookrun.sh --bound                                              the seconds a suite may run (HOOKS_SUITE_TIMEOUT_S, validated)
#        hookrun.sh --mark <gitdir>                                      mark each `<guard> <key>` line of stdin green at KARO_LANE_ATTEMPT
#        hookrun.sh --across <gitdir> <guard>                            the key, sha and red attempt a fix-up's attempt stands on (exit 1: none)
#        hookrun.sh --suite <gitdir> <tree store> <guard> [<target>]     run one guard's suite (every shard) into the tree's store, stamped; its lines say <target> (guard-messages, or hooks-test)
#        hookrun.sh --stored <tree store> <guard> <out-dir> [<rendered> [<kept-dir>]]   copy that guard's stored renderings into
#                                                                        <out-dir>, with every other suite's of it at this tree's key
#                                                                        (477 T128, T137; exit 2: none, 3: a suite named unjudged)
#
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suites_in_parallel
# WHY THIS EXISTS: `hooks-test` ran its 21 suites one after another - 94 s, against 17 s for the
# entire 2,286-test Python suite, which pytest runs in parallel. When a shared helper changes, the
# derived dependency set is still 19-20 suites (`guardlog.sh` calls `hookmatch.py`), so the
# dependency refinement cannot help the common case and concurrency is the only thing that does.
#
# WHY A SEPARATE SCRIPT rather than a subshell in the Makefile: each job needs its own log file and
# its own exit-code file, and a recipe line that already carries three levels of quoting is where
# that goes wrong silently. It also makes the unit testable on its own.
#
# The stamp is written HERE, by the job, and only on success - so a suite that goes green in a run
# where another fails is still recorded green, exactly as the serial version did.
set -uo pipefail

# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.long_suite_split
# THE SHARD FORM (feature 451 T20, plan D17): a suite `test-<name>.sh` may be split into `test-<name>.<k>.sh` (k all digits) beside
# nothing else of that name; each shard is a job of its own, so one long suite no longer holds every run's wall time:
# karo-gate.sh 38.3 s and entry-gate.sh 34.0 s of a 40.8 s full run, measured 2026-11-20 (HOOKS_ALL=1 make hooks-test, its "ran" line).
# A shard's job writes only its own .rc, .log, .s and .reads under `<guard>.<k>`; `--close`, after the fan-out, stamps the suite - its
# sha, its trace and its shard list - only when every shard's job is ok: one line of the suite's stamp, and its key's trace written whole (451 T304).
# No fork per name: `make hooks-test` asks --jobs for every suite before the fan-out, so one call takes them all;
# one call per suite cost 6.9 s for 57 suites on a loaded host, measured 2026-11-20 (57 single-suite --jobs calls beside a full run).
# ONCE A RUN, NOT ONCE A SUITE (feature 451 T372): the glob below reads the whole temp directory - 16.5 ms a suite under a /tmp of 5,443
# entries (200 globs 3.30 s, 0.00 s in an empty directory), 4,051 suite runs on 2026-11-26. `make hooks-test` runs it once before its
# fan-out (`--sweep`) and marks its jobs `--swept`; a job run without the mark, by hand or by a test, sweeps itself as before. A mark
# on the command line, not an exported variable: a suite that runs this runner itself (test-parts) would inherit a variable.
sweep_gone() {
  local d p
  for d in "${TMPDIR:-/tmp}"/karo-hooks-suite-*-p[0-9]*.*; do
    p=${d##*-p}; p=${p%%.*}
    case $p in '' | *[!0-9]*) continue ;; esac
    [ -d "$d" ] && [ ! -e "/proc/$p" ] && [ -n "$(find "$d" -maxdepth 0 -mmin +180)" ] && rm -rf "$d"
  done
  return 0
}
# A FAILED SUITE'S WHOLE LOG IS KEPT (feature 451 T414): the job's log lives in the run's mktemp work directory, which `make hooks-test`
# removes on exit, so the red state-sync run of 2026-11-26 18:27 UTC left one event line (its name, 94.7 s, exit 1) and nothing a later
# reader (451 T314) could open; the land log that held the printed copy was overwritten by the next landing. A red job's log is copied
# into the COMMON git directory - every worktree of a clone runs its suites there - as `karo-hooks-failed/<utc>-<job>-p<pid>.log`: the
# time first, to the nanosecond, so the names' order is their age; the job (`<guard>` or a shard's `<guard>.<k>`) and the runner's pid,
# so two trees failing one suite in one instant never write one file; no colon or space, so the name rides in the event line's span.
# Its name relative to that directory is printed (`--keep`) or left in `<job>.kept`, for the FAIL line and the event line. A green
# suite's log is not kept, as before.
keep_failed() { # <gitdir> <job> <log>: copy the log whole, moved into place, and print its name
  local dir=$1/karo-hooks-failed name
  name=$(date -u +%Y%m%dT%H%M%S.%NZ)-$2-p$$.log
  mkdir -p "$dir" && cp "$3" "$dir/.$name.part" && mv -f "$dir/.$name.part" "$dir/$name" && printf 'karo-hooks-failed/%s\n' "$name"
}
# THE BOUND (HOOKS_FAILED_KEEP, a GUESS knob: 50, about one fully red run of the 70 suite files' worth of the latest failures): the
# oldest kept logs past it are removed. Nothing a later run reuses is among them: no runner, stamp, key or check reads this directory
# - a run's stamps, seconds and renderings live in `hooks-test/` - so a removed log is only a reader's. It runs ONCE a run, in
# `--sweep <gitdir>` before the fan-out, so no job of the run removes a log another job's FAIL line is about to name (a run's logs
# can outnumber the bound); a job run by hand, unswept, bounds them after keeping its own, the newest.
bound_failed() { # <gitdir>
  local dir=$1/karo-hooks-failed keep=${HOOKS_FAILED_KEEP:-50} f
  case $keep in '' | *[!0-9]*) keep=50 ;; esac
  [ -d "$dir" ] || return 0
  ls "$dir" | grep -E '^[0-9]{8}T[0-9.]+Z-.+\.log$' | sort | head -n "-$keep" | while IFS= read -r f; do rm -f "$dir/$f"; done
  return 0
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content
# THE STAMPS ARE A SET, KEYED BY CONTENT (feature 451 T304): a suite's stamp `hooks-test/<guard>` held ONE key in the COMMON git directory,
# so a tree's green run replaced the key another tree's content had gone green at, and trees run in turn reran each other's suites (60
# of 63 stamps rewritten within an hour with three builders live, 2026-11-26). It is now one line a kept key, newest first - `<key>` or,
# for a split suite, `<key> <shard>...` (its shard list, where `<guard>.jobs` held one list) - and its renderings and traces are kept a
# key each beside it. HOOKS_STAMP_KEEP, a GUESS knob: 6 keys a suite, one for each tree that runs suites at once (the clone, its landing
# and review trees, three pool trees); a key past it reruns its suite once.
stamp_keep() { local k=${HOOKS_STAMP_KEEP:-6}; case $k in '' | *[!0-9]* | 0) k=6 ;; esac; printf '%s' "$k"; }
stamp_key() { # <gitdir> <guard> <key> [<shard>...]: the key first with its shards, the guard's other kept keys after it, bounded
  local f=$1/hooks-test/$2 key=$3 line; shift 3
  line=$key; [ "$#" -eq 0 ] || line="$key $*"
  mkdir -p "${f%/*}" && { printf '%s\n' "$line"; if [ -f "$f" ]; then cat "$f"; echo; fi; } | awk -v k="$key" -v n="$(stamp_keep)" 'NF && (NR == 1 || $1 != k) && ++c <= n' > "$f.$$.part" && mv -f "$f.$$.part" "$f" && rm -f "$f.jobs"   # the one shard list before T304
}
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.own_hook_at_tier
# THE CORRECTNESS TIER'S OWN GREENS (477 T84): from check-1595 (2026-12-07 10:54Z) the tier held test-karo-guard.sh "unchanged since
# it last went green" on a key a pool tree's run had stamped, while every tier run of that key since check-1591 had been red (477 T73),
# so a red seen only in the tier stayed hidden. A green run by the tier's `make hooks-test` (HOOKS_OWN, which tells this script by
# HOOKS_TIER=1) is kept besides in `hooks-test/<guard>.tier`, the same key set and bound, and a tier run skips a suite only at a key
# kept there; every other run still counts any stamp. Read once and taken out of the environment, so no suite's own fixture run of
# this script, nor --suite (a builder's `make guard-messages SUITE=`), stamps for the tier.
TIER=${HOOKS_TIER:-}; unset HOOKS_TIER
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.green_kept_by_content
# A SUITE IS STAMPED ONLY AT WHAT IT RAN ON (524 T92): its key is taken as the run starts, minutes before the suite may, so a file it
# depends on edited in between left the starting content green with no suite run on it, and put back it was skipped. Where the run says
# HOOKS_HELD=1, the key is taken again once the suite is green: another key, and nothing is stamped, marked or shared, the guard named
# in <work-dir>/moved. A suite with no key has nothing to compare and no later run stands on it. Unset for the suites, whose fixtures run this file with keys of their own.
HELD=${HOOKS_HELD:-}; unset HOOKS_HELD
held_still() { # <work-dir> <guard> <key> <its jobs>
  [ -n "$HELD" ] || return 0; case $3 in unkeyed-*) return 0 ;; esac
  [ "$(suite_key "$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)/scripts/hooks/karo-guard.sh" "$2" "$4" 2>/dev/null)" != "$3" ] || return 0
  printf '%s\n' "$2" >> "$1/moved"; return 1
}
stamp_tier() { [ -z "$TIER" ] || stamp_key "$@"; }   # <gitdir> <guard>.tier <key> [<shard>...]
# A SUITE PASSED STAYS PASSED ACROSS A LINT OR FORMAT FIX-UP (feature 468 T24, after 468 T19 did it for the crate checks; the GM
# 2026-12-01: "if all of our unit tests have passed, but there were linting errors, and then we fix the linting errors, then I don't
# think it's necessary to rerun the unit tests ... that will be caught during the next landing"). The lane tells each attempt's
# `make land` its attempt (KARO_LANE_ATTEMPT=<batch>-<n>) and a fix-up's attempt what its fix keeps (KARO_KEPT_ACROSS=<sha>
# <batch>-<red attempt> <check,check>, the lane's class table `KEEPS`, rust/gate/crates/lane_batch/src/run/fixup/across.rs). A suite
# green at an attempt - run green here, or held at a kept key by `make hooks-test` (`--mark`) - is MARKED `<attempt> <key>` in
# `hooks-test/<guard>.attempts`, the last HOOKS_ATTEMPT_KEEP (8, a GUESS, as the crate checks' KEEP: a batch's attempts before its one
# fix-up are few). A fix-up's attempt told to keep `hooks` stands on its red attempt's mark (`--across`): not run, held at the marked
# key (its rendering read for the messages check), and no stamp written for the fixed code - so the next landing's gate runs it.
mark_attempt() { # <gitdir> <guard> <key>: the suite green at KARO_LANE_ATTEMPT, where the lane names one
  local a=${KARO_LANE_ATTEMPT:-} f=$1/hooks-test/$2.attempts k=${HOOKS_ATTEMPT_KEEP:-8}
  case $a in '' | *[[:space:]]*) return 0 ;; esac
  case $k in '' | *[!0-9]* | 0) k=8 ;; esac
  mkdir -p "${f%/*}" && { if [ -f "$f" ]; then awk -v a="$a" '$1 != a' "$f"; fi; printf '%s %s\n' "$a" "$3"; } | tail -n "$k" > "$f.$$.part" && mv -f "$f.$$.part" "$f"
}
# A RED SUITE IS TOLD TO THE LANE AS IT ENDS (501 T77): the recipe's own FAIL lines come only after its last suite, so in lane-648's
# attempt 1 (2026-12-22), its shell ended by another session's `pkill -f`, five red suites reached no reader. A red job run at a lane
# attempt adds `<job> <kept log>` to `hooks-test/reds/<attempt>`, which the lane reads beside the attempt's output
# (`stream::hook_reds`, rust/gate/crates/lane_batch/src/run/stream.rs); the last HOOKS_ATTEMPT_KEEP attempts' files are kept.
red_at_attempt() { # <gitdir> <job> <kept log>
  local a=${KARO_LANE_ATTEMPT:-} d=$1/hooks-test/reds k=${HOOKS_ATTEMPT_KEEP:-8}
  case $a in '' | */* | *[[:space:]]*) return 0 ;; esac
  case $k in '' | *[!0-9]* | 0) k=8 ;; esac
  mkdir -p "$d" && printf '%s %s\n' "$2" "$3" >> "$d/$a"
  ls -t -- "$d" | awk -v n="$k" 'NR > n' | while IFS= read -r f; do rm -f "$d/$f"; done
}
across_of() { # <gitdir> <guard>: `<key> <sha> <attempt>` where the fix-up keeps hooks and the suite is marked at its red attempt
  local sha at checks scope= key
  read -r sha at checks _ <<< "${KARO_KEPT_ACROSS:-}"
  [ -n "${checks:-}" ] || return 1
  # a bare `hooks` stands wherever marked, `hooks:<scope>` within its scope (review f261: a lint fix-up's suites bare, a
  # coverage gap's `hooks:reach`)
  case ",$checks," in *,hooks,*) ;; *,hooks:*) scope=${checks#*hooks:}; scope=${scope%%,*} ;; *) return 1 ;; esac
  # the scope `reach` (468 T203): a suite the fix-up's paths select (HOOKS_REACHED, make
  # hooks-test's `deps --own` over its commit's files) runs, and every suite where that selection was not read (`!` or unset)
  if [ "$scope" = reach ]; then case "${HOOKS_REACHED:-!}" in '!' | *" $2 "*) return 1 ;; esac; fi
  key=$(awk -v a="$at" '$1 == a && NF >= 2 { k = $2 } END { if (k != "") print k; else exit 1 }' "$1/hooks-test/$2.attempts" 2>/dev/null) || return 1
  printf '%s %s %s\n' "$key" "$sha" "$at"
}
# THE WALL-TIME BOUND (feature 469 T09; HOOKS_SUITE_TIMEOUT_S, a GUESS knob: 1200 s): test-sync-with-main.sh hung 77 minutes in
# the correctness tier's check-554 (2026-12-01 17:24-18:41Z), a fixture's git push blocked in git-receive-pack, and held the tier and
# main until the session killed it. A suite past the bound is failed, its name and "timed out after N s" in its log, and its whole
# process tree killed - TERM, then after SUITE_GRACE_S (2 s, a GUESS: a suite's EXIT trap removes its scratch in well under it) KILL
# to whatever is left. 1200 s is 2.8x the slowest green suite in the event log's 28,508 suite runs since 2026-11-22 (house-style-hooks.sh
# 432.0 s in a loaded land run of 2026-11-28; every suite's 99th percentile under 243 s); the audit is docs/process/audits/hook-suite-timeout.md.
# A value that is no positive count keeps the default: no setting turns the bound off.
suite_bound() { local b=${HOOKS_SUITE_TIMEOUT_S:-1200}; case $b in '' | *[!0-9]* | 0) b=1200 ;; esac; printf '%s' "$b"; }
SUITE_GRACE_S=2
# A WAIT FOR A COMPILER PLACE IS LEFT OUT OF THE BOUND (527 T07): test-source-block-hooks.sh was killed at 1200 s on 2026-12-24 having
# only stood in line for a token behind other trees' builds, and passed when run again. Each such wait is a file of KARO_SUITE_WAITS
# (`_build_slot_waits`, scripts/hooks/lib/build-slot.sh): `<start> <what it builds>`, then `<end>`, in microseconds, named `<pid>-<n>`.
# waited_us <dir> <now>: the microseconds up to <now> in which at least one build of the suite waited, waits side by side counted
# once; a wait with no end runs to <now> while its process lives, and one whose process is gone leaves nothing out.
waited_us() {
  local f a b _ pid end=0 sum=0
  while read -r a b; do
    [ "$a" -ge "$end" ] || a=$end
    [ "$b" -le "$a" ] || { sum=$((sum + b - a)); end=$b; }
  done < <(for f in "$1"/*; do
    [ -f "$f" ] || continue
    a= b=; { read -r a _; read -r b; } < "$f"
    pid=${f##*/}; pid=${pid%%-*}
    [ -n "$b" ] || { [ -e "/proc/$pid" ] && b=$2; }
    case $a$b in *[!0-9]*) continue ;; esac
    [ -n "$a" ] && [ -n "$b" ] && printf '%s %s\n' "$a" "$b"
  done | sort -n)
  printf '%s' "$sum"
}
# every descendant of a pid, and every process in a group of theirs (the suite runs in a session of its own, its group its own), read
# from one ps call - so a process whose parent was killed first, reparented to init, is still found by its group in the second pass.
# The runner's own group (setsid's parent, when it forks, is in it; so are xargs and make) and the runner are never among them.
tree_of() { # <pid> [<pgid>...]
  local r=$1; shift
  ps -eo pid=,ppid=,pgid= | awk -v r="$r" -v me="$$" -v mine="$(ps -o pgid= -p $$ | tr -d ' ')" -v gs="$*" '
    BEGIN { n = split(gs, a, " "); for (i = 1; i <= n; i++) if (a[i] != mine) grp[a[i]] = 1 }
    { p[NR] = $1; pp[NR] = $2; g[NR] = $3 }
    END { s[r] = 1; do { c = 0; for (i = 1; i <= NR; i++) if (!(p[i] in s) && ((pp[i] in s) || (g[i] in grp))) { s[p[i]] = 1; c = 1; if (g[i] != mine) grp[g[i]] = 1 } } while (c)
          for (k in s) if (k != me) print k }'
}
kill_tree() { # <pid>: TERM the tree, then KILL what outlives the grace, found again by the groups the first pass saw
  local t g p live; t=$(tree_of "$1"); [ -n "$t" ] || return 0
  g=$(for p in $t; do ps -o pgid= -p "$p" 2>/dev/null; done | tr -d ' ' | sort -u | tr '\n' ' ')
  kill -TERM $t 2>/dev/null
  for _ in $(seq $((SUITE_GRACE_S * 10))); do
    live=""; for p in $t; do kill -0 "$p" 2>/dev/null && live=1 && break; done   # one pid at a time: kill -0 of a list fails on its first gone pid
    [ -n "$live" ] || return 0; timeout 0.1 tail -f /dev/null 2>/dev/null
  done
  t="$t $(tree_of "$1" $g)"; kill -KILL $t 2>/dev/null; return 0
}
shard_k() { SK=${1%.sh}; SK=${SK##*.}; case $SK in '' | *[!0-9]*) return 1 ;; esac; }
shards_of() { local f; local -a by=(); for f in "$1/${2%.sh}".*.sh; do [ -f "$f" ] && shard_k "$f" && by[10#$SK]=${f##*/}; done; SH="${by[*]}"; }
# a guard as `make guard-messages SUITE=` names it - `static-runs-hooks`, `static-runs-hooks.sh` or `test-static-runs-hooks.sh`, a
# path before any - as the guard's file name B and its suite's T
one_names() { local n=${1##*/}; n=${n#test-}; n=${n%.sh}; B=$n.sh; T=test-$n.sh; }
# a guard's suite key at this tree's content, as the full run computes it (`deps --keys`, a split suite's hashed with its shards')
suite_key() { # <launcher> <guard file> <its jobs>
  local keys sha j
  keys=$("$1" deps --keys "$2" $([ "$3" = "test-$2" ] || echo "$3"))
  sha=$(printf '%s\n' "$keys" | awk -v b="$2" '$1 == b { print $2 }'); [ -n "$sha" ] || sha=unkeyed-$RANDOM
  if [ "$3" != "test-$2" ]; then sha=$( { echo "$sha"; for j in $3; do printf '%s\n' "$keys" | awk -v b="$j" '$1 == b { print $2 }'; done; } | sha256sum | cut -c1-16); fi
  printf '%s\n' "$sha"
}
# WHAT A SUITE'S RUN IS DOING, SAID WHILE IT RUNS (S123): its own output is held to its end, so test-shell-check-hooks.sh, its cargo in line
# for a compiler place, printed nothing for 170 s and read as hung (527 T29, 2026-12-25).
# progress <target> <what runs> <its log> <its waits' directory>: a line at 5 s and every 30 s after (HOOKS_PROGRESS_S, a GUESS: the step
# between looks) - the build that waits, else the log's last line - till it is killed or this script is gone.
progress() {
  local t0=$SECONDS n=0 f doing; local -a at
  exec 5<> <(:)   # a wait that is the shell's own: a `sleep` would outlive it
  while kill -0 $$ 2>/dev/null; do
    read -rt "${HOOKS_PROGRESS_S:-5}" -u 5
    n=$((n + 1)); [ $((n % 6)) = 1 ] || continue
    doing=$(grep -v '^[[:space:]]*$' "$3" 2>/dev/null | tail -n 1 | cut -c1-200); doing="running${doing:+, its last line: $doing}"
    for f in "$4"/*; do
      [ -f "$f" ] && mapfile -t at < "$f" && [ "${#at[@]}" = 1 ] && doing="waiting for a compiler place behind other builds, for ${at[0]#* }"
    done
    printf '%s: %s, %s s so far: %s\n' "$1" "$2" "$((SECONDS - t0))" "$doing"
  done
}
# said_while <target> <what runs> <its log> <its waits' directory> <command>...: the command, with progress beside it
said_while() {
  local p rc
  progress "${@:1:4}" >&2 & p=$!
  "${@:5}"; rc=$?
  kill "$p" 2>/dev/null; wait "$p" 2>/dev/null
  return "$rc"
}
case ${1:-} in
--jobs)
  # one line a suite: `<suite> <job>...`, the suite alone where it has no job; a suite beside its shards is `<suite> !`
  dir=${2:?dir}; shift 2
  for suite in "$@"; do
    shards_of "$dir" "$suite"
    if [ -n "$SH" ] && [ -f "$dir/$suite" ]; then
      printf '\n\033[1mSUITE AND SHARDS BOTH: %s beside %s\033[0m\n' "$suite" "$SH" >&2
      printf 'A suite is one file or its shards (feature 451 D17), never both: the runner would run one and leave the other.\n' >&2
      printf '  fix: fold the shards back into %s, or move its cases into the shards and remove it\n\n' "$suite" >&2
      printf '%s !\n' "$suite"
    elif [ -n "$SH" ]; then printf '%s %s\n' "$suite" "$SH"
    elif [ -f "$dir/$suite" ]; then printf '%s %s\n' "$suite" "$suite"
    else printf '%s\n' "$suite"; fi
  done
  exit 0 ;;
# PROCESS: HOOK_SUITES_RUN_BY_CHANGE.suite_on_no_roster_refused
--orphans)
  # A WHOLE SUITE ON NO ROSTER TOO (496 T31): only shards were read, so three suites ran nowhere and one stood red for 18 days unseen
  dir=${2:?dir}; shift 2; bad=""; stray=""
  for f in "$dir"/test-*.sh; do
    [ -f "$f" ] || continue
    shard_k "$f" || { case " $* " in *" ${f##*/} "*) ;; *) stray="$stray ${f##*/}" ;; esac; continue; }
    s=${f##*/}; s=${s%.*.sh}.sh
    case " $* " in *" $s "*) ;; *) bad="$bad ${f##*/}" ;; esac
  done
  [ -z "$bad$stray" ] && exit 0
  for f in $stray; do
    printf '\n\033[1mSUITE ON NO ROSTER: %s - make hooks-test never runs it\033[0m\n' "$f"
    n=${f#test-}; printf '  fix: ln -s guard-shim.sh tests/hooks/%s for a guard of that name, else add %s to the names in the hooks-test recipe (Makefile), or remove it\n' "$n" "${n%.sh}"
  done
  for f in $bad; do
    printf '\n\033[1mSHARD WITHOUT ITS SUITE: %s is a shard of %s, a suite no guard on the roster owns\033[0m\n' "$f" "${f%.*.sh}.sh"
    printf 'Nothing would ever run it (feature 451 D17: a shard is test-<name>.<k>.sh of a guard <name> make hooks-test runs).\n'
    printf '  fix: rename it test-<guard>.<k>.sh after the guard it tests, or remove it\n'
  done
  exit 1 ;;
--close)
  WORK=${2:?work dir}; GITDIR=${3:?gitdir}; GUARD=${4:?guard}; SHA=${5:?sha}; shift 5
  [ "$#" -gt 0 ] || exit 1
  for s in "$@"; do shard_k "$s" && [ "$(cat "$WORK/$GUARD.$SK.rc" 2>/dev/null)" = ok ] || exit 1; done
  [ ! -e "$WORK/other-build" ] || exit 0  # a kept build of other code ran (516): its green stands for no other run
  held_still "$WORK" "$GUARD" "$SHA" "$*" || exit 0
  stamp_key "$GITDIR" "$GUARD" "$SHA" "$@" || exit 1
  stamp_tier "$GITDIR" "$GUARD.tier" "$SHA" "$@"
  mark_attempt "$GITDIR" "$GUARD" "$SHA"
  if [ -n "${HOOKS_SHIM:-}" ]; then
    for s in "$@"; do shard_k "$s" && cat "$WORK/$GUARD.$SK.reads" 2>/dev/null; done > "$WORK/$GUARD.reads"
    "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/../../scripts/hooks/karo-guard.sh" trace stamp "$GITDIR" "$GUARD" "$SHA" "$(stamp_keep)" "$WORK/$GUARD.reads" "$HOOKS_ROOT" >/dev/null 2>&1
  fi
  exit 0 ;;
--sweep) sweep_gone; [ -z "${2:-}" ] || bound_failed "$2"; exit 0 ;;
--keep) keep_failed "${2:?gitdir}" "${3:?job}" "${4:?log}"; exit $? ;;
--bound) suite_bound; echo; exit 0 ;;
--mark) g=${2:?gitdir}; while read -r b k _; do [ -n "${k:-}" ] && mark_attempt "$g" "$b" "$k"; done; exit 0 ;;
--across) across_of "${2:?gitdir}" "${3:?guard}"; exit $? ;;
--suite)
  # ONE GUARD'S SUITE INTO THE TREE'S STORE (feature 470 T09): only `make hooks-test` filled the store, a run a pool builder's first
  # tier forbids, so a builder's changed wording met its message-check at the landing tier (467 T21, T22, T32, T51, 2026-12-01: the
  # session reviewed 23 and 15 keys while hooks-test stayed red on staging). Each job runs as the full run's does, at the key the full
  # run computes (`deps --keys`, a split suite's hashed with its shards'), so a green suite is stamped there and the full run skips it.
  GITDIR=${2:?gitdir}; HOOKS_MESSAGES=${3:?tree store}; export HOOKS_MESSAGES; one_names "${4:?guard}"; say=${5:-guard-messages}
  # `make hooks-test SUITE=<guard>` RUNS IT TOO (477 T182): hooks-test took no SUITE=, so 484 T28's builder, briefed to run one suite
  # with it, got "0 guard suites green" and nothing run; its lines name the target asked (<target>), never the other
  # make exports its command line's SUITE= (and BUNDLE=) to the recipe: a suite that runs `make guard-messages` in a fixture
  # (test-parts.3.sh) took its SUITE branch and failed 2 cases, as HOOKS_OWN did there (464 T116)
  unset SUITE BUNDLE
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"; G="$ROOT/scripts/hooks/karo-guard.sh"
  jobs=$("$0" --jobs "$ROOT/tests/hooks" "$T" | awk '{ $1 = ""; print substr($0, 2) }')
  case $jobs in
  '') printf '%s: no tests/hooks/%s, nor its shards tests/hooks/%s.<k>.sh\n  fix: SUITE=<a guard on the roster, as scripts/hooks/<name>-hooks.sh names it, e.g. SUITE=static-runs-hooks>\n' "$say" "$T" "${T%.sh}" >&2; exit 1 ;;
  '!') exit 1 ;;
  esac
  W=$(mktemp -d); trap 'rm -rf "$W"' EXIT
  export KARO_SUITE_BUILD=${KARO_SUITE_BUILD:-kept} KARO_SUITE_OTHER="$W/other-build"  # the programs from a kept build (516, lib/suite-build.sh)
  # which guard that is, said before a compile can outlast the call and after the run (S24); a fixture's copy holds no library
  guard_said() { [ ! -r "$ROOT/scripts/hooks/lib/suite-build.sh" ] || (. "$ROOT/scripts/hooks/lib/suite-build.sh"; suite_guard_said "$ROOT" "${B%.sh}" "$say" "$1"); }
  guard_said before
  # the guard built first, outside any hook's 45 s, as the full run builds it (451 T449)
  mkdir -p "$W/guard-waits"
  built() { KARO_SUITE_WAITS="$W/guard-waits" KARO_GUARD_RUN=$$ KARO_GUARD_BUILD_SECS=600 KARO_GUARD_PRINT_FRESH=1 "$G" --only "${B%.sh}" 2> "$W/guard-fresh" < /dev/null; }
  gfresh=$(said_while "$say" 'the guard made ready' "$W/guard-fresh" "$W/guard-waits" built) || { printf '%s: the guard does not build - %s\n' "$say" "$(head -1 "$W/guard-fresh")" >&2; exit 1; }
  export KARO_GUARD_FRESH=$gfresh
  sha=$(suite_key "$G" "$B" "$jobs")
  for j in $jobs; do
    id=$B; ! shard_k "$j" || id=$B.$SK
    said_while "$say" "$j" "$W/$id.log" "$W/$id.waits" env HOOKS_HELD=1 "$0" "$W" "$GITDIR" "$B" "$j" "$sha"
  done
  [ "$jobs" = "$T" ] || HOOKS_HELD=1 "$0" --close "$W" "$GITDIR" "$B" "$sha" $jobs
  [ ! -e "$W/moved" ] || printf '%s: a file the suite depends on changed while it ran, so nothing is stamped\n  fix: run it again and edit none till it ends\n' "$say"
  [ ! -e "$W/other-build" ] || printf '%s: run on a kept build of older code than this tree, so nothing is stamped, and none is owed: a hand-in asks for no suite'"'"'s green, promotion runs it (516)\n' "$say"
  red=""
  for rc in "$W"/*.rc; do
    [ "$(cat "$rc")" = ok ] && continue
    id=$(basename "$rc" .rc); red=1
    printf 'HOOK TESTS FAILED: %s%s\n' "$id" "$(f=$(cat "$W/$id.kept" 2>/dev/null) && printf ' (whole log kept: %s/%s)' "$GITDIR" "$f")"; sed 's/^/  /' "$W/$id.log"
  done
  [ -z "$red" ] || { printf '%s: %s is red%s - fix the suite first\n' "$say" "$T" "$(case $say in guard-messages) printf ', so none of its wordings is judged' ;; esac)"; exit 1; }
  guard_said after
  printf '%s: %s green (%s s)\n' "$say" "$T" "$(awk '{ s += $1 } END { printf "%.1f", s }' "$W"/*.s)"
  exit 0 ;;
--stored)
  # that guard's renderings in the store, copied into <out> for `karo-guard messages check|owed` to judge alone: a stale rendering of
  # another guard left in a reused pool tree's store is not this builder's (feature 470 T09)
  # GUARD_EDIT_OK: 477 T128 - AND ITS WORDINGS AS EVERY OTHER SUITE RENDERS THEM: test-checks-hooks.sh renders check-bundle-hooks'
  # and record-edit-hooks' refusals, so judged on its own file a guard's 7 such wordings owed a review only the whole-store check
  # named, and PRUNE=1 could drop a row only another suite renders. Each other suite's lines OF THIS GUARD are copied too (never
  # another guard's): its file in the tree's store, or for a suite the store lacks, its keyed rendering in <rendered dir>.
  # GUARD_EDIT_OK: 477 T137 - ONLY AT THIS TREE'S KEY: T128 took a suite's NEWEST keyed rendering, its key not computed, so another
  # tree's content stood for this one's (ba4d3d828f's builder was judged on checks-hooks' and workflow-hooks' old wordings until it
  # ran them here). The rendering at the suite's key here is taken; with none, the newest is a guess that only keeps rows - copied to
  # <kept dir> for `messages prune`, given one (PRUNE=1) - and otherwise the suite is named with its run here, its wordings neither
  # owed nor cleared (exit 3: judge the rest, then fail). A suite this tree lacks has no key here and no run to name.
  S=${2:?tree store}; O=${4:?out dir}; R=${5:-}; K=${6:-}; one_names "${3:?guard}"
  mkdir -p "$O"; for f in "$S/$B.jsonl" "$S/$B".[0-9]*.jsonl; do [ -f "$f" ] && cp "$f" "$O/"; done
  ls "$O"/*.jsonl > /dev/null 2>&1 && own=1 || own=""
  G=${B%.sh}; seen=" "; named=""; declare -A key=()
  mine() { case $1 in "$B" | "$B".[0-9]*) return 0 ;; esac; case $seen in *" $1 "*) return 0 ;; esac; return 1; }
  pick() { # <rendering> <job> <dir>: its lines of guard G into <dir>
    mkdir -p "$3"; jq -cR --arg g "$G" 'fromjson? | select(.guard == $g)' "$1" > "$3/also-$2.jsonl" 2> /dev/null
    [ -s "$3/also-$2.jsonl" ] || rm -f "$3/also-$2.jsonl"
  }
  for f in "$S"/*.jsonl; do [ -f "$f" ] || continue; j=${f##*/}; j=${j%.jsonl}; mine "$j" && continue; seen="$seen$j "; grep -qF "\"$G\"" "$f" && pick "$f" "$j" "$O"; done
  if [ -n "$R" ]; then
    ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
    for f in $(ls -t "$R"/*@*.jsonl 2> /dev/null); do
      j=${f##*/}; j=${j%@*}; mine "$j" && continue; grep -qF "\"$G\"" "$f" || continue; seen="$seen$j "; b=${j%.sh*}.sh
      if [ -z "${key[$b]:-}" ]; then
        jobs=$("$0" --jobs "$ROOT/tests/hooks" "test-$b" 2> /dev/null | awk '{ $1 = ""; print substr($0, 2) }')
        case $jobs in '' | '!') key[$b]=none ;; *) key[$b]=$(suite_key "$ROOT/scripts/hooks/karo-guard.sh" "$b" "$jobs") ;; esac
      fi
      if [ -f "$R/$j@${key[$b]}.jsonl" ]; then pick "$R/$j@${key[$b]}.jsonl" "$j" "$O"
      elif [ -n "$K" ]; then pick "$f" "$j" "$K"
      elif [ "${key[$b]}" != none ]; then case " $named " in *" ${b%.sh} "*) ;; *) named="$named ${b%.sh}" ;; esac; fi
    done
  fi
  [ -n "$own" ] || { printf 'guard-messages: %s has not run green in this tree, so its store holds nothing of it\n  fix: make guard-messages SUITE=%s (BUNDLE=1 after it)\n' "$T" "${B%.sh}" >&2; exit 1; }
  for n in $named; do
    printf 'guard-messages: test-%s.sh renders %s wordings too, but none at this tree'"'"'s content, so none of them is judged here\n  fix: make guard-messages SUITE=%s\n' "$n" "$G" "$n" >&2
  done
  [ -n "$(cat "$O"/*.jsonl 2>/dev/null | grep -v '^$')" ] && { [ -z "$named" ] || exit 3; exit 0; }
  [ -z "$named" ] || exit 1
  printf 'guard-messages: %s renders no message in this tree'"'"'s store - a wording no case of it renders is owed no review, so give a new or changed one a case that renders it\n' "$T"
  exit 2 ;;
esac
SWEPT=""; if [ "${1:-}" = --swept ]; then SWEPT=1; shift; fi

WORK=${1:?work dir}; GITDIR=${2:?gitdir}; GUARD=${3:?guard}; SUITE=${4:?suite}; SHA=${5:?sha}
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# a shard's job is `<guard>.<k>`: its own log, rc, seconds and reads; its suite's stamp waits for --close
if shard_k "$SUITE"; then K=$SK; ID=$GUARD.$K; else K=""; ID=$GUARD; fi

# A SUITE GETS AN EMPTY STDIN (feature 449 T054): a case that runs the guard binary with no input of its own inherited this shell's, which in a tool's shell is a socket that never closes, and the binary reads to its end (hung 10 minutes, 2026-11-08).
t0=${EPOCHREALTIME/,/.}
# GUARD_EDIT_OK: 405 batch 8 - A SUITE RUNS WITH NO SESSION'S ESCAPE SET: `PLAN_REVIEW_OK=... make land` carried the escape through
# `make done` into every suite, and sync-with-main's "it fires" cases came back escaped (rc 0 where 1 was asserted). Each
# `*_OK` variable the session set is cleared here; a case that tests an escape sets its own.
while IFS="=" read -r name _; do case "$name" in *_OK) unset "$name" 2>/dev/null ;; esac; done < <(env)
# GUARD_EDIT_OK: 470 T99 - NOR THE LANE RUNNER'S MARKER: a builder the runner started headless (`KARO_LANE_AGENT`, 468 T78) carried it
# into `make guard-messages`, and every hook read the suite's fixture session as that agent - test-escalation-hooks.sh 59 of 118
# red, each armed review passed (r212, 2026-12-04). A case that tests the marker sets its own.
unset KARO_LANE_AGENT
# nor hookrun's own word for its calls (516): a case's fixture launcher would take a kept build for the fake it tests
[ "${KARO_SUITE_BUILD:-}" = own ] || unset KARO_SUITE_BUILD
# GUARD_EDIT_OK: 500 T29 - NOR A CHILD SESSION'S: Claude Code sets CLAUDE_CODE_CHILD_SESSION in every shell a session starts, and a
# suite run under a builder has that builder's own `claude` process above it, which the coordinator's guards read as no coordinator
# (`karo_lane_facts::agent::headless_here`: the variable here makes them ask the process, 502 T36).
unset CLAUDE_CODE_CHILD_SESSION
# GUARD_EDIT_OK: main r516 - NOR A HEADLESS SESSION'S ENTRYPOINT: 470 T110's idle check passes a `claude -p` Stop at once
# (CLAUDE_CODE_ENTRYPOINT=sdk-cli), so a suite run from a headless session or the lane's runner read every fixture Stop as
# headless - test-set-down-hooks.sh 15 of 46 red (check-2620, 2026-12-14). A case that tests the entrypoint sets its own.
unset CLAUDE_CODE_ENTRYPOINT
# PROCESS: CHECK_PROVEN_TO_FIRE.escape_spares_its_test
# GUARD_EDIT_OK: S2160 - NOR THE SESSION'S FEATURE: a builder exports its own (SPECIFY_FEATURE, as its brief says), which stands over the
# feature a suite's fixture names, so the arbiter read the fixture's owed trigger as another feature's and its ruling as none -
# test-checks-hooks.sh 2 of 27 red (2026-12-27), test-pair-hooks.sh 7 (S1176). A case that tests an exported feature sets its own.
unset SPECIFY_FEATURE SPECIFY_FEATURE_DIRECTORY KARO_FEATURE_DIRECTORY KARO_EVENTS_DIR
# GUARD_EDIT_OK: feature 383 amendment 4 - beside other suites a split suite runs in at most PARTS_MAX parts (make hooks-test sets it from the cores and the suites running; two when run without it): eight
# suites of eight parts each hit the containers' shared 10 GB memory cap (2026-10-17). A suite run alone keeps its own count.
export PARTS_MAX=${PARTS_MAX:-2}
# THE LEAK PIN (feature 449 T101): each suite runs with its own TMPDIR, and anything it leaves there fails it, by name - the checks
# and tests that never removed their scratch directories left about 329,000 of them, roughly 126 GB, in the GM's /tmp (2026-11-11).
# It sits under the temp directory itself, so a guard that knows a fixture by its /tmp/ path still does. A SIGKILL cannot be
# caught, so a killed suite's own traps never run: this runner removes the directory whole after the suite, on every path out of it,
# an INT or a TERM exiting through it after stopping the suite; and a runner stopped by SIGKILL, whose trap never ran, leaves its
# directory to the next run, which removes every karo-hooks-suite-*-p<pid>.* whose pid is gone and which has not changed in three hours
# (the GM 2026-11-11: "don't touch dirs younger than a few hours (a running gate may own them)" - a killed runner's suite can still be
# running in it); directories of the form before T101 are left to the GM's laptop session.
[ -n "$SWEPT" ] || sweep_gone
# The traps are set BEFORE the mktemp, and the EXIT trap removes this runner's own directory by its pid-named prefix, not by
# $SUITE_TMP (470 T98): a TERM that came after mktemp made the directory but before the traps were set (or before the assignment
# returned) killed the runner by the default action and left the directory - parts.2's "a TERM of the runner leaves nothing" failed
# 12 of 400 runs, 16 loops side by side at load 40-67 (2026-12-04), 0 of 800 with this order.
SUITE_TMP=""; SUITE_PID=""
trap 'rm -rf "${TMPDIR:-/tmp}/karo-hooks-suite-$GUARD-p$$."*' EXIT
trap '[ -n "$SUITE_PID" ] && kill_tree "$SUITE_PID"; pkill -P $$ 2>/dev/null; exit 130' INT
trap '[ -n "$SUITE_PID" ] && kill_tree "$SUITE_PID"; pkill -P $$ 2>/dev/null; exit 143' TERM
SUITE_TMP=$(mktemp -d "${TMPDIR:-/tmp}/karo-hooks-suite-$GUARD-p$$.XXXXXX")
# GUARD_EDIT_OK: feature 383 amendment 3 (plan D27), adding an operation - under the C-library recorder when make hooks-test built
# it, so a green suite's reads are kept (`karo-guard trace`): a fixture's copy of scripts/ counts as the file it copies,
# the fixture's cp does not
# feature 451 T170: every message the suite's guards render is kept (`protocol::keep`), and a green suite's set replaces its last in
# the tree's store (below, 451 T281), which `make hooks-test` holds to the budget and the review (`karo-guard messages check`)
rm -rf "$WORK/$ID.messages" "$WORK/$ID.kept"
export KARO_MESSAGE_CORPUS="$WORK/$ID.messages"
# 471 T15: the event log reads the soft cap's state at a session's Stop and prompt; a suite reads an empty one, never the
# session's own (a suite that tests the cap sets its own)
export USAGE_CAP_DIR="$WORK/$ID.usage-cap"
# A SUITE'S GIT DOES NOT FSYNC (feature 462 T568): `core.fsync=none` through GIT_CONFIG_*, as the Rust test runners have it
# (`tests_tmp`, rust/gate/crates/rustc/src/rustc/run.rs, 462 T563) - the throwaway repositories a suite's fixtures make in its TMPDIR
# are never read after a crash. APPENDED after the run's own entries (a GIT_CONFIG_COUNT that is no number counts as none), never in
# their place: a caller's or a nesting runner's entries stay. Given to the suite's process alone, on both command lines below, never
# exported: this runner's own writes to the common git directory (the stamps) keep git's default. No suite sets GIT_CONFIG_COUNT
# itself (grep over tests/hooks, 2026-11-28: test-sync-with-main.sh's GIT_CONFIG_GLOBAL=/dev/null alone, which these entries pass over).
# MEASURED 2026-11-28, four git-heavy suites run alone, three alternating rounds, load 16-40: 309.3 s summed with git's default, 305.6 s
# with this, one suite's runs in one arm spreading wider than the arms' gap - no gain this sample can show, and none in the journal's
# commits (930 against 956); kept because it removes work and costs nothing (F462/measurements/2026-11-28/t568-hooks-fsync/results.md).
GN=${GIT_CONFIG_COUNT:-0}; case $GN in '' | *[!0-9]*) GN=0 ;; esac
UNSYNCED_GIT=("GIT_CONFIG_COUNT=$((GN + 1))" "GIT_CONFIG_KEY_$GN=core.fsync" "GIT_CONFIG_VALUE_$GN=none")
# NO SUITE'S GIT RUNS AN SSH (feature 469 T10, T12): test-sync-with-main.sh's `git fetch -q origin` against a fixture's ssh remote hung
# 15+ minutes in the correctness tier's check-555 (2026-12-01), ssh asking no BatchMode and no ConnectTimeout. T10's BatchMode and 5 s
# ConnectTimeout bound neither a DNS lookup nor a loaded tier (its own check past 10 s in check-557), and a fixture needs no ssh at all,
# so every suite's git gets an ssh that fails at once and names the fix, over whatever the session set (its keys and agent are no
# fixture's); test-sync-with-main.sh sets the same for a run outside this runner (469 T11). Pinned hermetically in test-parts.2.sh.
# NO SUITE STARTS THE REAL CLAUDE (feature 468 T158): a stub `claude` first on the suite's PATH, which appends its arguments to
# `$WORK/$ID.claude-calls` and exits 0, and the test marker `KARO_TEST=1`, under which the lane's dispatch starts no `claude` the
# environment does not name (`KARO_LANE_CLAUDE`; rust/gate/crates/lane_dispatch/src/dispatch.rs, `program`). WHY: on 2026-12-05 two runs of
# 468 T157's test started the real program for a tier-cycle review, spending tokens from a test.
mkdir -p "$WORK/$ID.bin"; rm -f "$WORK/$ID.claude-calls"
rm -rf "$WORK/$ID.waits"; mkdir -p "$WORK/$ID.waits"   # the suite's waits for a compiler place (527 T07)
printf '#!/bin/sh\nprintf "%%s\\n" "$*" >> %s\nexit 0\n' "'$WORK/$ID.claude-calls'" > "$WORK/$ID.bin/claude"; chmod +x "$WORK/$ID.bin/claude"
UNSYNCED_GIT+=("PATH=$WORK/$ID.bin:$PATH" KARO_TEST=1 "KARO_SUITE_WAITS=$WORK/$ID.waits")
UNSYNCED_GIT+=('GIT_SSH_COMMAND=hookrun_no_ssh() { echo "hookrun: a suite ran ssh ($1) - no fixture may reach the network; name a missing local remote, file://<dir>/<name>.git (469 T12)" >&2; return 255; }; hookrun_no_ssh')
# A SUITE'S TMPDIR IS A TMPFS (feature 473 T08), as the Rust test runners' is (462 T565, rust/gate/crates/rustc/src/rustc/tmpfs.rs,
# its WHY and measurements there): the suite runs in a user and mount namespace of its own (`unshare -Urm`) with a tmpfs mounted OVER
# its own directory - the same path, so a guard that knows a fixture by its /tmp/ path still does - and inside that a nested namespace
# mapping the caller's uid and gid back, so it runs as itself (a read-only file refuses a write; exec, git and kill from outside work).
# The tmpfs lives only in the namespace, so from outside its directory reads empty: the wrap, still inside, writes the leak pin's
# listing to `$WORK/$ID.left` (the work directory, never the TMPDIR, so nothing is left beside it), and it goes with the namespace's
# last process - a SIGKILLed or timed-out suite's scratch too. One probe a job (about 35 ms, 2026-12-01): where it fails (unprivileged
# user namespaces off, no unshare) the log says why and the suite runs on the disk, as before; KARO_TESTS_TMPFS=0 (the Rust runners'
# knob) keeps the disk. The tmpfs's cap (2g, as the Rust runners', a GUESS: pages cost memory only as written, against the
# containers' shared cap) - a full run's peak 193 MB, once entry-gate's and sync-with-main's fixtures stopped copying git objects
# (858 MB before): F473/measurements/2026-12-01/473-t08-hooks-tmpfs/results.md.
WRAP=()
rm -f "$WORK/$ID.left"; : > "$WORK/$ID.log"
if [ "${KARO_TESTS_TMPFS:-1}" != 0 ]; then
  if why=$(unshare -Urm sh -c 'mount -t tmpfs -o size=1m tmpfs "$1" && unshare --map-user="$2" --map-group="$3" -U true' sh "$SUITE_TMP" "$(id -u)" "$(id -g)" 2>&1 < /dev/null); then
    WRAP=(unshare -Urm sh -c 'at=$1 left=$2 u=$3 g=$4; shift 4
mount -t tmpfs -o size=2g,mode=1777 tmpfs "$at" || echo "hookrun: the suite'"'"'s tmpfs did not mount at $at - its TMPDIR is on the disk" >&2
unshare --map-user="$u" --map-group="$g" -U -- "$@"
rc=$?
{ ls -A "$at"; ls -A "$at/karo-tmp" 2>/dev/null | sed "s|^|karo-tmp/|"; } > "$left"
exit $rc' sh "$SUITE_TMP" "$WORK/$ID.left" "$(id -u)" "$(id -g)")
  else
    printf 'hookrun: the suite'"'"'s TMPDIR stays on the disk this run: `unshare -Urm` and a nested `unshare -U` failed: %s\n  fix: it goes on a tmpfs where unprivileged user namespaces are on; KARO_TESTS_TMPFS=0 turns it off and this line with it\n' "${why:-unshare not found}" >> "$WORK/$ID.log"
  fi
fi
# the suite runs in the background in a session of its own (setsid, so its process group is its own and the bound's kill reaches every
# process of it), a watchdog beside it; `wait` returns when the suite ends, or when the watchdog has killed it
BOUND=$(suite_bound)
if [ -n "${HOOKS_SHIM:-}" ] && [ -n "${HOOKS_ROOT:-}" ]; then
  rm -f "$WORK/$ID.reads"
  setsid -w "${WRAP[@]}" env TMPDIR="$SUITE_TMP" "${UNSYNCED_GIT[@]}" LD_PRELOAD="$HOOKS_SHIM${LD_PRELOAD:+ $LD_PRELOAD}" UV_USE_IO_URING=0 KARO_TEST_DEP_LOG="$WORK/$ID.reads" KARO_TEST_DEP_ROOT="$HOOKS_ROOT" \
    KARO_TEST_DEP_FILE="$GUARD" KARO_TEST_DEP_SKIP="cp" KARO_TEST_DEP_MAP=scripts "$HERE/$SUITE" < /dev/null >> "$WORK/$ID.log" 2>&1 &
else
  setsid -w "${WRAP[@]}" env TMPDIR="$SUITE_TMP" "${UNSYNCED_GIT[@]}" "$HERE/$SUITE" < /dev/null >> "$WORK/$ID.log" 2>&1 &
fi
SUITE_PID=$! T0=${EPOCHREALTIME/[.,]/}
rm -f "$WORK/$ID.timedout"; TIMED_OUT=""
# the watchdog's TERM trap kills its own sleep (470 T31): a trap of `exit 0` alone left the sleep reparented to init before the
# runner's `pkill -P` could find it, one `sleep 1200` a suite run for 20 minutes - 558 to 625 of them at once, past half of pids.max
( trap 'kill "$nap" 2>/dev/null; exit 0' TERM; left=$BOUND
  while :; do
    sleep "$left" & nap=$!; wait "$nap"
    # what is left of the bound with the waits so far taken off, a part of a second rounded up; none left: the suite is out of time
    now=${EPOCHREALTIME/[.,]/}; waited=$(waited_us "$WORK/$ID.waits" "$now")
    left=$((BOUND * 1000000 - (now - T0) + waited)); [ "$left" -gt 0 ] || break
    left=$(((left + 999999) / 1000000))
  done
  printf '%s' "$((waited / 1000000))" > "$WORK/$ID.timedout"; kill_tree "$SUITE_PID" ) < /dev/null > /dev/null 2>&1 &
WATCH=$!
wait "$SUITE_PID"; rc=$?
# a watchdog that fired is left to finish its kill (at most the grace and two ps calls); one that did not is stopped, its trap ending its sleep
if [ -e "$WORK/$ID.timedout" ]; then wait "$WATCH" 2>/dev/null; else kill -TERM "$WATCH" 2>/dev/null; wait "$WATCH" 2>/dev/null; fi
SUITE_PID=""
if [ -e "$WORK/$ID.timedout" ]; then
  waited=$(cat "$WORK/$ID.timedout"); rm -f "$WORK/$ID.timedout"; rc=124; TIMED_OUT=1
  # the waits left out, and the builds that waited, named
  [ "${waited:-0}" = 0 ] || waited=", $waited s of waiting for a compiler place not counted: $(sed -n '1s/^[0-9]* //p' -s "$WORK/$ID.waits"/* | sort -u | paste -sd ';' | sed 's/;/; /g')"
  [ "${waited:-0}" != 0 ] || waited=
  printf '\nTIMEOUT: %s timed out after %s s (HOOKS_SUITE_TIMEOUT_S)%s; its process tree was killed so the run, and any tier holding it, goes on\n  fix: the log above ends where the suite blocked - rerun it alone (bash tests/hooks/%s) and find the process that waits (ps -ef --forest); a suite that is only slow on this host may raise the bound, HOOKS_SUITE_TIMEOUT_S=<seconds> make hooks-test\n' "$SUITE" "$BOUND" "$waited" "$SUITE" >> "$WORK/$ID.log"
fi
# karo-test-scratch is what a whole Rust test process shares (`beside_binary`), which nothing in it outlives to remove: it goes with
# SUITE_TMP on this runner's exit, as it goes with `make rust-test`'s own run directory; karo-tmp is the TempDirs' own subdirectory
# (462 T371), which every guard process making one leaves: passed over, and what is inside it named
# (on the tmpfs, read from the listing the wrap wrote inside it, 473 T08)
if [ -f "$WORK/$ID.left" ]; then listed() { cat "$WORK/$ID.left"; }; else listed() { ls -A "$SUITE_TMP" 2>/dev/null; ls -A "$SUITE_TMP/karo-tmp" 2>/dev/null | sed 's|^|karo-tmp/|'; }; fi
left=$(listed | grep -vx -e 'karo-test-scratch' -e 'karo-tmp' | tr '\n' ' ')
rm -rf "$WORK/$ID.waits"; rm -f "$WORK/$ID.left" "$WORK/$ID.bin/claude"; rmdir "$WORK/$ID.bin" 2>/dev/null   # the stub claude goes with the run (468 T158); its calls file, written only on a call, stays
if [ -n "$left" ] && [ -z "$TIMED_OUT" ]; then   # a killed suite's scratch is expected; the directory goes whole below
  printf '\nLEAK: the suite left %s in its TMPDIR, which it must remove\n  fix: make each mktemp with a trap that removes it on EXIT (`d=$(mktemp -d); trap '"'"'rm -rf "$d"'"'"' EXIT`), or remove it before the case returns; a Rust test holds a karo_os::tempdir::TempDir\n' "$left" >> "$WORK/$ID.log"
  rc=1
fi
# feature 383 amendment 3 (plan D27): each suite's seconds beside it, so hooks-test can say which suites ran and what each cost
t1=${EPOCHREALTIME/,/.}
awk -v a="$t0" -v b="$t1" 'BEGIN { printf "%.1f", b - a }' > "$WORK/$ID.s"
# feature 451 T153: the suite's span and exit beside it, `<t0> <t1> <rc>`, which `make hooks-test` hands to the one Phase writer in ONE
# call after the fan-out (`karo-gate measure event-log phase`), so each suite's minutes reach `make where-time` as hook suites and feed the task time breakdown (`make task-time`, 451 T243)
printf '%s %s %s\n' "$t0" "$t1" "$rc" > "$WORK/$ID.span"
# feature 449 T125: kept beside the suite's stamp, pass or fail, so the next run starts the longest suites first
mkdir -p "$GITDIR/hooks-test" && cp "$WORK/$ID.s" "$GITDIR/hooks-test/$ID.s"
# GUARD_EDIT_OK: feature 449 T205 - THE LAUNCHERS' SOURCES, EXPANDED ONCE: a launcher given the run's fresh binary
# (KARO_GATE_FRESH, KARO_GUARD_FRESH) skips the walk of its Rust sources and writes their roots here as `c-tree` lines instead; each
# root becomes every path under it - a directory listed and stat'ed, a file stat'ed, a missing one stat'ed - as the walk read them, so
# `trace stamp` keeps the suite tied to those sources exactly as before, from one walk a suite where there was one a call
if [ "$rc" -eq 0 ] && [ -n "${HOOKS_SHIM:-}" ] && grep -q "$(printf '\tc-tree\t')" "$WORK/$ID.reads" 2>/dev/null; then
  grep "$(printf '\tc-tree\t')" "$WORK/$ID.reads" | cut -f3 | sort -u | while IFS= read -r p; do
    if [ -e "$p" ]; then find "$p" -type d -printf "%p\n" | sed "s|^|$GUARD\tc-dir\t|"; find "$p" -printf "%p\n" | sed "s|^|$GUARD\tc-file\t|"
    else printf '%s\tc-file\t%s\n' "$GUARD" "$p"; fi
  done >> "$WORK/$ID.reads"
fi
if [ "$rc" -eq 0 ]; then
  # feature 451 T281: the rendering goes to the TREE's store (HOOKS_MESSAGES, `karo-guard messages store`; one in the common git
  # directory was every worktree's, each tree's run replacing the others' renderings) and, named by the key the job ran at, beside
  # the SHARED stamp, where a tree that skips the suite on this stamp fills its own store from it (`karo-guard messages gather`).
  # One keyed rendering a job, written before the stamp that names its key and moved into place whole.
  M=${HOOKS_MESSAGES:-$GITDIR/hooks-test/messages}; R=$GITDIR/hooks-test/rendered
  mkdir -p "$M" "$R" && cat "$WORK/$ID.messages/messages.jsonl" > "$M/$ID.jsonl" 2>/dev/null || : > "$M/$ID.jsonl"
  [ ! -e "$WORK/other-build" ] || { printf 'ok' > "$WORK/$ID.rc"; exit 0; }  # nor is a whole suite's stamped or shared (516)
  # a shard asked for by itself (SUITE=parts.3) is the whole of its run: its key was taken with no shards beside it
  J=$SUITE; [ -z "$K" ] || [ "$SUITE" = "test-$GUARD" ] || { shards_of "$HERE" "test-$GUARD"; J=$SH; }
  held_still "$WORK" "$GUARD" "$SHA" "$J" || { printf 'ok' > "$WORK/$ID.rc"; exit 0; }
  cp "$M/$ID.jsonl" "$R/.$ID.$$.part" && mv -f "$R/.$ID.$$.part" "$R/$ID@$SHA.jsonl"
  # a rendering a kept key (451 T304), the oldest past the bound removed
  ls -t -- "$R/$ID@"*.jsonl | awk -v n="$(stamp_keep)" 'NR > n' | while IFS= read -r f; do rm -f "$f"; done
  # a shard stamps nothing: its suite is stamped by --close once every shard is green
  [ -n "$K" ] || { stamp_key "$GITDIR" "$GUARD" "$SHA"; stamp_tier "$GITDIR" "$GUARD.tier" "$SHA"; mark_attempt "$GITDIR" "$GUARD" "$SHA"; }
  [ -z "$K" ] && [ -n "${HOOKS_SHIM:-}" ] && "$HERE/../../scripts/hooks/karo-guard.sh" trace stamp "$GITDIR" "$GUARD" "$SHA" "$(stamp_keep)" "$WORK/$ID.reads" "$HOOKS_ROOT" >/dev/null 2>&1
  printf 'ok' > "$WORK/$ID.rc"
else
  printf 'FAIL' > "$WORK/$ID.rc"
  # feature 451 T414: the whole log kept, the LEAK line above in it, and its name left for the FAIL line and the event line
  keep_failed "$GITDIR" "$ID" "$WORK/$ID.log" > "$WORK/$ID.kept" || rm -f "$WORK/$ID.kept"
  red_at_attempt "$GITDIR" "$ID" "$(cat "$WORK/$ID.kept" 2>/dev/null)"
  [ -n "$SWEPT" ] || bound_failed "$GITDIR"
fi
exit 0   # never fail the fan-out; the collector reads the .rc files and reports every failure together
