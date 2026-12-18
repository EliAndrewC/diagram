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
# NEVER KEPT: a run killed or cut (most same-command reruns: what it left undone is work), or one whose tree anything else moved. An
# untracked `.log` outside rust/ is no part of the key: builders write this very output to one.
# MAKE ITSELF: FRESH= (a new run asked for by name); a goal beside GOALS, which may write; a flag but for -C, -j and those that change
# only what make says or where it stops (-n runs nothing, -f reads other rules).
set -u
GOALS=' builder-checks crate-checks rust-test '
KEEP=20  # PROCESS: GUESS - the kept outputs a tree holds, the oldest dropped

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
id=${L7R_LAST_RUN:-} again=${L7R_LAST_RUN_AGAIN:-}
unset L7R_LAST_RUN L7R_LAST_RUN_AGAIN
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

began=$(code) && [ -n "$began" ] || exec make "$@"
k=$(key "$began")
store=$dir/last-run
if [ -z "$again" ] && [ -f "$store/$k.log" ] && rc=$(cat "$store/$k.rc" 2>/dev/null); then
  [ -z "$id" ] || printf '%s\t%s\t%s\t%s\n' "$goals" "$rc" "$(date -u -r "$store/$k.log" +%FT%TZ)" "$store/$k.log" >> "$store/said-$id"
  cat "$store/$k.log"
  exit "$rc"
fi
mkdir -p "$store" || exec make "$@"
find "$store" -maxdepth 1 \( -name '*.part' -o -name '*.state' \) -mmin +120 -delete 2>/dev/null  # a killed run's, left
part=$store/$k.$$.part
export L7R_LAST_RUN_STATE=$store/$k.$$.state
: > "$part" && printf '%s\n' "$began" > "$L7R_LAST_RUN_STATE" || exec make "$@"
# the whole output kept though the reader stops early (`| head`); stdout and stderr apart where the caller has them apart
keep() { tee --output-error=warn-nopipe -a "$part"; }
if [ /proc/self/fd/1 -ef /proc/self/fd/2 ]; then
  make "$@" 2>&1 | keep
  rc=${PIPESTATUS[0]}
else
  { { make "$@" | keep; exit "${PIPESTATUS[0]}"; } 2>&1 >&3 | keep >&2; rc=${PIPESTATUS[0]}; } 3>&1
fi
# the code the run left, where the checks alone moved it
left=$(cat "$L7R_LAST_RUN_STATE" 2>/dev/null)
rm -f "$L7R_LAST_RUN_STATE"
if [ "$rc" -lt 128 ] && [ -n "$left" ] && [ "$(code)" = "$left" ] && ! grep -qE '^make.*(Terminated|Killed|Interrupt|Hangup|No child processes)' "$part"; then
  k=$(key "$left")
  printf '%s\n' "$rc" > "$store/$k.rc" && mv -f "$part" "$store/$k.log"
  find "$store" -maxdepth 1 -name '*.log' -printf '%T@ %p\n' | sort -rn | tail -n +$((KEEP + 1)) | while read -r _ old; do rm -f "$old" "${old%.log}.rc"; done
else
  rm -f "$part"
fi
exit "$rc"
