#!/usr/bin/env bash
# TOOL_RECORD: the guard that runs it, last-run-hooks, records each kept answer and each escape (make guard-log GUARD=last-run)
# last-run.sh <make's words> - A SLOW CHECK ASKED AGAIN ON THE SAME CODE PRINTS ITS LAST OUTPUT (489 T86; the GM 2026-12-18: "have the
# slow commands also put their output somewhere else ... if we run the slow command a second time, then we ... instead just print the
# output from the previous time"). Run as `make` by a pool builder's Bash call alone (`last_run_hooks.rs`), never by the lane or a tier.
#
# GOALS run to their end keep their whole output and exit code in the tree's own git directory, `last-run/<key>.log` and `.rc`. The
# key is make's words, the directory, the knobs in the environment and the code ([state]): HEAD, its merge base with develop, the diff
# and each untracked file. The same key again prints the kept output and exits with its code, so `| grep` for another thing reads it all.
# A CHECK THAT REWRITES THE CODE ITSELF (its format, clippy's fixes) is kept for the code it left: the Rust checks say each rewrite of
# their own in the file L7R_LAST_RUN_STATE names (`rust/gate/crates/rustc/src/rustc/own_writes.rs`), by `last-run.sh --state`.
# THE CHECK OUTLIVES ITS CALL (489 T68): the harness moves a builder's long call to the background and stops it 10 minutes later, so a
# check that had waited on a build slot was lost and paid the queue again. So make runs in a session of its own (THE WORKER, its files
# in `last-run/live/<run>/`) and the call only follows its output. The same command on the same code, its first call cut, follows that
# run from its first line to its end. A run that no call follows and whose code has moved answers nobody: the next ask of it stops it,
# or its own watch does.
# NEVER KEPT: a run killed, or one whose tree anything else moved. An untracked `.log` outside rust/ is no part of the key: builders
# write this very output to one.
# MAKE ITSELF: FRESH= (a new run asked for by name); a goal beside GOALS, which may write; a flag but for -C, -j and those that change
# only what make says or where it stops (-n runs nothing, -f reads other rules).
set -u
GOALS=' builder-checks crate-checks rust-test '
KEEP=20  # PROCESS: GUESS - the kept outputs a tree holds, the oldest dropped
WATCH=${L7R_LAST_RUN_WATCH_S:-30}  # PROCESS: GUESS - the seconds between a run's looks at whether a call follows it or its code stands

# The code of the tree the directory stands in, as one hash; nothing, red, where any part cannot be read.
state() (
  # each step's failure ends it (`set -e` is off in a command an `||` follows)
  set -o pipefail
  top=$(git rev-parse --show-toplevel) && cd "$top" || exit 1
  {
    git rev-parse HEAD || exit 1
    git merge-base HEAD refs/heads/develop 2>/dev/null || true
    git diff HEAD --binary --no-ext-diff --no-textconv || exit 1
    git -c core.quotePath=false ls-files --others --exclude-standard | { grep -vE '^([^r]|r[^u]|ru[^s]|rus[^t]|rust[^/]).*\.log$' || true; } | while IFS= read -r f; do
      h=$(git hash-object -- "$f") || exit 1
      printf '%s %s\n' "$f" "$h"
    done || exit 1
  } | sha256sum | cut -c1-32
)
[ "${1:-}" != --state ] || { state; exit; }

here=$(cd "${BASH_SOURCE[0]%/*}" && pwd)/last-run
PATH=:$PATH:; PATH=${PATH//":$here:"/:}; PATH=${PATH#:}; export PATH=${PATH%:}
id=${L7R_LAST_RUN:-} again=${L7R_LAST_RUN_AGAIN:-} worker=${L7R_LAST_RUN_WORKER:-} apart=${L7R_LAST_RUN_APART:-}
unset L7R_LAST_RUN L7R_LAST_RUN_AGAIN L7R_LAST_RUN_WORKER L7R_LAST_RUN_APART L7R_LAST_RUN_WATCH_S
goals='' at=. own='' takes=''
for w in "$@"; do
  if [ "$takes" = dir ]; then at=$w takes=''; continue; fi
  if [ "$takes" = number ]; then takes=''; [[ $w =~ ^[0-9]+$ ]] && continue; fi
  case $w in
    FRESH=?*) exec make "$@" ;;
    RUST_OWN=?*) own=${w#*=} ;;
    *=*) case $w in --directory=*) at=${w#*=} ;; --jobs=*) ;; -*) exec make "$@" ;; esac ;;
    -C | --directory) takes=dir ;;
    -C*) at=${w#-C} ;;
    -j | --jobs) takes=number ;;
    -j* | --no-print-directory | --print-directory | --silent | --quiet | --keep-going) ;;
    -*) [[ $w =~ ^-[skw]+$ ]] || exec make "$@" ;;
    *) [[ $GOALS == *" $w "* ]] || exec make "$@"; goals="$goals${goals:+ }$w" ;;
  esac
done
[ -n "$goals" ] || exec make "$@"
dir=$(git -C "$at" rev-parse --absolute-git-dir 2>/dev/null) || exec make "$@"
code() { (cd "$at" && state); }

# The words, the directory and the knobs, beside the code they ran on: the key's two halves.
asked=$(
  printf '%q\n' "$PWD" "$@"
  env | grep -E '^(BUILDER_|CRATE=|ONLY=|RUST_OWN=|L7R_(RUST|TESTS|GATE)_)' | sort
  [ -z "$own" ] || git -C "$at" merge-base HEAD "$own" 2>/dev/null
)
key() { printf '%s\n%s' "$asked" "$1" | sha256sum | cut -c1-32; }

# The run in directory $1. Its locks go with the processes holding them, so a killed one's are free: `run` the worker's, `callers`
# each call's that follows it.
lives() { [ -f "$1/run" ] && ! flock -n -s "$1/run" true; }
followed() { ! flock -n -x "$1/callers" true; }
# Its code is still what it checks: a second look where it is not, since a rewrite of the checks' own may be under way.
stands() { [ "$(code)" = "$(cat "$1/state")" ] || { sleep 2; [ "$(code)" = "$(cat "$1/state")" ]; }; }
# Its process group ended, by the pid the worker wrote - never 0 or 1, and only while its lock says it lives.
stopped() {
  local pid
  pid=$(cat "$1/pid" 2>/dev/null)
  [[ $pid =~ ^[0-9]+$ ]] && [ "$pid" -gt 1 ] && lives "$1" || return 0
  kill -TERM -- "-$pid" 2>/dev/null
  flock -w 10 -s "$1/run" true || kill -KILL -- "-$pid" 2>/dev/null
}

# THE WORKER: make to its end. Its lock is fd 9, taken by the call that started it and closed in everything it starts.
if [ -n "$worker" ]; then
  store=${worker%/live/*} part=$worker/part
  echo $$ > "$worker/pid"
  export L7R_LAST_RUN_STATE=$worker/state
  # its wait is the shell's own read of a pipe nothing writes: a `sleep` would outlive the watch
  { exec 5<> <(:); while :; do read -rt "$WATCH" -u 5; followed "$worker" || stands "$worker" || stopped "$worker"; done; } 9>&- &
  watch=$!
  if [ -z "$apart" ]; then
    make "$@" > "$part" 2>&1 9>&-
    rc=$?
  else
    { { make "$@" | tee -a "$part" > "$worker/out"; exit "${PIPESTATUS[0]}"; } 2>&1 >&3 | tee -a "$part" > "$worker/err"; rc=${PIPESTATUS[0]}; } 3>&1 9>&-
  fi
  kill "$watch" 2>/dev/null
  wait "$watch" 2>/dev/null
  # the code the run left, where the checks alone moved it
  left=$(cat "$worker/state" 2>/dev/null)
  if [ "$rc" -lt 128 ] && [ -n "$left" ] && [ "$(code)" = "$left" ] && ! grep -qE '^make.*(Terminated|Killed|Interrupt|Hangup|No child processes)' "$part"; then
    k=$(key "$left")
    printf '%s\n' "$rc" > "$store/$k.rc" && ln -f "$part" "$store/$k.log"
    find "$store" -maxdepth 1 -name '*.log' -printf '%T@ %p\n' | sort -rn | tail -n +$((KEEP + 1)) | while read -r _ old; do rm -f "$old" "${old%.log}.rc"; done
  fi
  printf '%s\n' "$rc" > "$worker/rc"
  exit 0
fi

store=$dir/last-run
mkdir -p "$store/live" && exec 8> "$store/live/lock" && flock 8 || exec make "$@"  # one call at a time finds or starts a run
began=$(code) && [ -n "$began" ] || exec make "$@" 8>&-
k=$(key "$began")
# What the call was answered with where it started nothing, for the guard: the code, when, the output's file.
said() { [ -z "$id" ] || printf '%s\t%s\t%s\t%s\n' "$goals" "$1" "$(date -u -r "$2" +%FT%TZ)" "$2" >> "$store/said-$id"; }
# The call answered from the output kept for its words and code, where there is one.
kept() {
  [ -z "$again" ] && [ -f "$store/$k.log" ] && rc=$(cat "$store/$k.rc" 2>/dev/null) || return 0
  exec 8>&-
  said "$rc" "$store/$k.log"
  cat "$store/$k.log"
  exit "$rc"
}
for old in "$store"/live/*/; do  # an ended run's files, two hours old
  [ -z "$(find "$old" -maxdepth 0 -mmin +120 2>/dev/null)" ] || lives "${old%/}" || rm -rf "$old"
done
name=$(printf '%s' "$asked" | sha256sum | cut -c1-32)
d=$store/live/$(cat "$store/live/$name" 2>/dev/null || echo none)
joined=
if lives "$d"; then
  if stands "$d"; then
    joined=1
  elif followed "$d"; then
    kept
    exec make "$@" 8>&-  # another call still reads it, over code since moved: the checks name it and how to stop it
  else
    stopped "$d"
  fi
fi
if [ -z "$joined" ]; then
  kept  # asked after the live run: one that ended meanwhile has kept its output by then
  d=$store/live/$name.$$.$(date +%s)
  { mkdir "$d" && touch "$d/part" "$d/out" "$d/err" "$d/callers" && printf '%s\n' "$began" > "$d/state"; } || exec make "$@" 8>&-
  # stdout and stderr apart where the caller has them apart
  [ /proc/self/fd/1 -ef /proc/self/fd/2 ] || apart=1
fi
exec 7> "$d/callers" && flock -s 7
if [ -z "$joined" ]; then
  exec 9> "$d/run" && flock 9
  # started by a shell that ends, so no child of this call: the harness ends a call's whole tree of processes
  (L7R_LAST_RUN_WORKER=$d L7R_LAST_RUN_APART=$apart L7R_LAST_RUN_WATCH_S=$WATCH setsid bash "${BASH_SOURCE[0]}" "$@" < /dev/null > /dev/null 2>&1 7>&- 8>&- &)
  exec 9>&-
  printf '%s\n' "${d##*/}" > "$store/live/$name"
fi
exec 8>&-
cut() {
  kill $(jobs -p) 2>/dev/null
  echo "last-run: this call was stopped, its check goes on - the same command again follows it to its end; to stop it: kill -- -$(cat "$d/pid")" >&2
  exit 143
}
trap cut TERM INT HUP
until [ -s "$d/pid" ] || ! lives "$d"; do sleep 0.05; done
pid=$(cat "$d/pid" 2>/dev/null)
follow() { tail -n +1 -s 0.1 -f --pid="$pid" "$d/$1" 7>&-; }
if [ -z "$pid" ]; then :
elif [ -n "$apart" ]; then follow out & follow err >&2 &
else follow part &
fi
wait
flock -s "$d/run" true 7>&- &  # a reader that stopped early (`| head`) ends no check: its end is still waited for
wait
rc=$(cat "$d/rc" 2>/dev/null) || { echo "last-run: the check was stopped before its end" >&2; exit 143; }
[ -z "$joined" ] || said "$rc" "$d/part"
exit "$rc"
