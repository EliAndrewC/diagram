#!/usr/bin/env bash
# TOOL_RECORD: the guard that runs it, last-run-hooks, records each kept answer and each escape (make guard-log GUARD=last-run)
# last-run.sh <make's words> - A SLOW CHECK ASKED AGAIN ON THE SAME CODE PRINTS ITS LAST OUTPUT (489 T86; the GM 2026-12-18: "have the
# slow commands also put their output somewhere else ... if we run the slow command a second time, then we ... instead just print the
# output from the previous time"). Run as `make` by a pool builder's Bash call alone (`last_run_hooks.rs`), never by the lane or a tier.
#
# GOALS run to their end keep their whole output and exit code in the tree's own git directory, `last-run/<key>.log` and `.rc`. The
# key is make's words, the directory, the knobs in the environment, the code ([state]): HEAD, the diff and each untracked file, and what
# stands beside it ([beside]), the merge base with develop too. The same key again prints the kept output and exits with its code, so `| grep` for another thing reads it all.
# A CHECK THAT REWRITES THE CODE ITSELF (its format, clippy's fixes) is kept for the code it left: the Rust checks say each rewrite of
# their own in the file L7R_LAST_RUN_STATE names (`rust/gate/crates/rustc/src/rustc/own_writes.rs`), by `last-run.sh --state`.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted
# THE CHECK OUTLIVES ITS CALL (489 T68): the harness moves a builder's long call to the background and stops it 10 minutes later, so a
# check that had waited on a build slot was lost and paid the queue again. So make runs in a session of its own (THE WORKER, its files
# in `last-run/live/<run>/`) and the call only follows its output. The same command on the same code, its first call cut, follows that
# run from its first line to its end. A run that no call follows and whose code has moved answers nobody: the next ask of it stops it,
# or its own watch does.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run
# WHAT STOPS NO RUN (494 T95; the GM 2026-12-19: "some of our builds were timing out and then having to be rerun"): a builder writes
# its plan section while its check runs, and the plan was in the key, so the check was stopped and started over. The code is every file
# but those set BESIDE it: specs/, docs/ but its settings, the crates' own notes, and each crate the check neither names nor builds
# ([apart]); a file placed nowhere is code. A file beside it moved stops no run. Some of a check may read one all the same (spec-lint,
# process-idents, the line bars, a test that reads the tree), so no answer stands over it unsaid: a followed GREEN is asked once more,
# where make's own kept greens answer all that did not read it, and a followed RED is given as it ended, with a line saying so.
# So is a run that ended before the next ask, where no call had read it.
# THE BASE A CHECK READS ITS CHANGE FROM STANDS BESIDE THE CODE TOO (497 T15; 494 T41's check, 15 min in, was started over when develop
# took in the commit its tree stood on, no file changed): the merge base with develop, and with the revision RUST_OWN= names.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
# A KEY THAT CANNOT BE READ IS NO MOVED CODE (497 T15): a git call failing on a busy machine prints nothing, which read as code that
# moved, so a run no call followed was ended. A run is ended on a key read and different alone ([stands]). Where the checks' own rewrite
# could not read the code, its file says `unread`: what the run checks is not known, so nothing ends it and no ask takes its answer -
# one that follows it asks once more at its end, where make's kept greens spare what still holds.
# NOR IS A NAME GIT SPELLS LONGER (511 T84): a diff shortens each object's name by how many the repository's packs hold, and a repack in
# any tree holds each twice till the old pack goes, so the names read 11 digits long, then 10 again, and two runs were ended over the
# same files (2026-12-23). The diff is read with whole names (`--full-index`), which its files alone decide.
# NEVER KEPT: a run killed, or one whose tree anything else moved. An untracked `.log` outside rust/ is no part of the key: builders
# write this very output to one.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.hand_in_followed
# A HAND-IN IS FOLLOWED TOO (497 T14; 495 T29's, building its tree's tools cold, was cut twice by its call's limit): `builder-done`, refused
# beside another goal, which would hold it to its call. It moves the tree itself and frees it, so no edit stops it or starts it over, and its output is kept for no later ask: an end no
# call read is told to the next ask of the same words, once. In other words (a message exported is one of them) it is refused while one
# is under way, since two would apply the work twice over one tree.
# ITS WORDS ARE ITS OWN ALONE (497 T55): its apply onto staging may lay another version of this script in the tree, whose key is built
# otherwise (497 T38 left names out of it), and three cut hand-ins on 2026-12-20 asked again in the same words were refused as in other
# words. So the next ask finds it by what its file `hand` says, the knobs dropped from both ([hand_words]), never by a key.
# THE SAME CHECK IN OTHER WORDS (497 T38; 494 T63's third builder ran the second's green whole again, 130 min, its crates in another
# order): a check's answer does not hang on the order CRATE= names its crates in, or on one named twice, so the key sorts them, each
# once; a hand-in keeps its words. Nor does it on what the launcher exports of its own binary, which each `l7r-gate.sh` call sets anew.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.resumed_builder_told
# THE LAST ONE KEPT (497 T38): `last-run.sh --last <epoch s>` says the tree's last kept check since then, for the brief of the builder
# after (`dispatch/run/resume/last_check.rs`), from what the run wrote beside its output, `<key>.ran`.
# THE PLAN REVIEW'S ASKS ARE CHECKS TOO (497 T64): `decide` and `plan-delta` build the tree's own `l7r-gate` before they answer, and
# four `timeout 170` calls of them were killed in that build on 2026-12-20 (495 T59, tree b6), nothing carrying it on. Their plan is
# beside the code, so an edit of it is a new key; DEFER_FORM_OK, the escape they read from the environment, is one of the knobs.
# SO IS `process-refs` (500 T89): its own work is about 2 s, but its tree's tool is built first where stale, behind the build slots, and
# six of 57 calls of it alone took 165 s or more (2026-12-19 to 22). It writes under docs/, so a run cut and followed is asked once more.
# A HAND-IN COMES HERE HOWEVER IT IS ASKED (500 T89): the guard reads a call's words, so three builders' hand-ins run from a script file on
# 2026-12-22 (498 T06, 500 T58, T59) were make's own and were killed with their call. The target's recipe asks `--from-make`, which starts
# this script over with make's own words and environment, so either way of asking is the same words; L7R_HAND_IN_HELD says it is held.
# MAKE ITSELF: FRESH= (a new run asked for by name); a goal beside GOALS, which may write; a flag but for -C, -j and those that change
# only what make says or where it stops (-n runs nothing, -f reads other rules).
set -u
GOALS=' builder-checks crate-checks rust-test builder-done decide plan-delta process-refs '
KEEP=20  # PROCESS: GUESS - the kept outputs a tree holds, the oldest dropped
# PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
WATCH=${L7R_LAST_RUN_WATCH_S:-30}  # PROCESS: GUESS - the seconds between a run's looks at whether a call follows it or its code stands

# The files beside the code, as git's own path words, and the code, all else but docs/settings, which [state] asks by itself; each
# crate of [apart] joins them.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run
BESIDE=(specs docs ':(glob)rust/**/CLAUDE.md' ':(glob)rust/**/guide/*.md' ':(exclude)docs/settings')
CODE=(. ':(exclude)specs' ':(exclude)docs' ':(exclude,glob)rust/**/CLAUDE.md' ':(exclude,glob)rust/**/guide/*.md')
TEXTS=("${BESIDE[@]}") ALL=("${CODE[@]}")
aside() {
  local d
  while IFS= read -r d; do [ -z "$d" ] || { BESIDE+=("$d"); CODE+=(":(exclude)$d"); }; done <<< "$1"
}

# The files git neither tracks nor ignores in the tree the directory stands in, a line each, sorted, from its top; red where git cannot
# say. From `git status` of the whole tree, which reads the index's untracked cache, and not `git ls-files --others`, which opened
# every directory each time: this script's five scans held a check 112 to 215 s each before it began, on a busy disk (502 T21,
# 2026-12-22; the Rust callers' reader is `l7r_base::untracked`). `status` names a directory with no tracked file once, so those alone are listed.
untracked() (
  set -o pipefail
  top=$(git rev-parse --show-toplevel) && cd "$top" || exit 1
  found=$(git --no-optional-locks status --porcelain -z --no-renames --untracked-files=normal | tr '\0' '\n' | sed -n 's/^?? //p') || exit 1
  mapfile -t dirs < <(sed -n 's,.*/$,./&,p' <<< "$found")
  {
    sed '/^$/d; /\/$/d' <<< "$found"
    [ ${#dirs[@]} -eq 0 ] || git ls-files -z --others --exclude-standard -- "${dirs[@]}" | tr '\0' '\n' || exit 1
  } | LC_ALL=C sort
)
# The lines on stdin git's path words $@ take, as git reads them: a path and what stands under it, `:(glob)` with its `**/` and `*`,
# and either with `exclude`. Only the forms BESIDE, CODE and [apart] write.
among() {
  local w re took='' left=''
  for w in "$@"; do
    re=${w#:(*)}
    re=${re//./\\.}
    case $w in
      .) re=. ;;
      :\(*glob*) re=${re//\*\*\//@} re=${re//\*/[^/]*} && re="^${re//@/(.*/)?}\$" ;;
      *) re="^$re(/|\$)" ;;
    esac
    case $w in :\(exclude*) left="$left${left:+|}$re" ;; *) took="$took${took:+|}$re" ;; esac
  done
  awk -v took="$took" -v left="$left" '$0 ~ took && (left == "" || $0 !~ left)'
}

# What the tree the directory stands in holds under the paths given, as one hash, $1 its untracked files ([untracked]); nothing, red,
# where any part cannot be read.
hashed() (
  # each step's failure ends it (`set -e` is off in a command an `||` follows)
  set -o pipefail
  top=$(git rev-parse --show-toplevel) && cd "$top" || exit 1
  new=$1
  shift
  {
    git rev-parse HEAD || exit 1
    git diff HEAD --binary --full-index --no-ext-diff --no-textconv -- "$@" || exit 1
    among "$@" <<< "$new" | { grep -vE '^([^r]|r[^u]|ru[^s]|rus[^t]|rust[^/]).*\.log$' || true; } | while IFS= read -r f; do
      [ -n "$f" ] || continue
      h=$(git hash-object -- "$f") || exit 1
      printf '%s %s\n' "$f" "$h"
    done || exit 1
  } | sha256sum | cut -c1-32
)
# The code, as one hash, its settings with it; and the files beside it.
state() {
  local all settings new
  new=$(untracked) && all=$(hashed "$new" "${CODE[@]}") && settings=$(hashed "$new" docs/settings) && printf '%s\n' "$all$settings" | sha256sum | cut -c1-32
}
# The commit the checks read the tree's change from, HEAD's merge base with develop and with the revision $1 where one is named, a line
# each; nothing for a revision the repository has not, red where git cannot say.
bases() {
  local ref
  for ref in refs/heads/develop ${1:+"$1"}; do
    git rev-parse -q --verify "$ref^{commit}" > /dev/null || { [ $? -eq 1 ] || return 1; continue; }
    git merge-base HEAD "$ref" || [ $? -eq 1 ] || return 1
  done
}
beside() {
  local files from new
  new=$(untracked) && files=$(hashed "$new" "${BESIDE[@]}") && from=$(bases "${1:-}") && printf '%s\n' "$files" "$from" | sha256sum | cut -c1-32
}
# The last kept check since $1, its words on one line, tabs between: the goals, the exit, when it ended, whether what it read `stands`,
# what stands `beside` the code alone moved or the code `moved` - a crate the check did not read too, since nothing checked that edit -, its
# output, its command. One of the whole first tier before a later green `rust-test`, a part of it, but a later red one before either;
# nothing where none is kept.
last() {
  local f rc goals='' at='' code='' side='' cmd='' found='' now=moved
  local -a part
  while read -r at f; do
    [ "${at%.*}" -ge "${1%.*}" ] && [ -f "${f%.rc}.ran" ] || continue
    mapfile -t part < "${f%.rc}.ran"
    [[ ${part[0]} != *-checks* ]] && [ "$(cat "$f")" = 0 ] || { found=$f; break; }
    found=${found:-$f}
  done < <(find "$(git rev-parse --absolute-git-dir)/last-run" -maxdepth 1 -name '*.rc' -printf '%T@ %p\n' 2>/dev/null | sort -rn)
  [ -n "$found" ] || return 0
  { read -r goals; read -r code; read -r side; IFS= read -r cmd; } < "${found%.rc}.ran"
  if [ "$(state)" = "$code" ]; then now=beside; [ "$(beside)" != "$side" ] || now=stands; fi
  rc=$(cat "$found")
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$goals" "$rc" "$(date -u -r "$found" +%FT%TZ)" "$now" "${found%.rc}.log" "$cmd"
}
[ "${1:-}" != --last ] || { last "${2:-0}"; exit; }
# A rewrite of the checks' own is said once, so a read that fails is made again, three in all: PROCESS: GUESS - a second apart.
[ "${1:-}" != --state ] || { aside "${L7R_LAST_RUN_BESIDE:-}"; state || { sleep 1; state; } || { sleep 1; state; }; exit; }

# The words and the environment the make above was started with; its -C is behind it, its recipes standing in that directory.
if [ "${1:-}" = --from-make ]; then
  mapfile -d '' -t given < "/proc/$PPID/cmdline"
  mapfile -d '' -t had < <(grep -zE '^[A-Za-z_][^=]*=' "/proc/$PPID/environ")
  words=() skip=1
  for w in "${given[@]}"; do
    if [ -n "$skip" ]; then skip=''; continue; fi
    case $w in -C | --directory) skip=1 ;; -C* | --directory=*) ;; *) words+=("$w") ;; esac
  done
  exec env -i "${had[@]}" bash "${BASH_SOURCE[0]}" "${words[@]}"
fi

# Every tree's stand-in off the PATH, not this one's alone: another's `make` would follow the very run it is in (494 T95).
PATH=$(printf '%s' "$PATH" | tr : '\n' | grep -v '/scripts/gates/last-run/*$' | paste -sd:); export PATH
id=${L7R_LAST_RUN:-} again=${L7R_LAST_RUN_AGAIN:-} worker=${L7R_LAST_RUN_WORKER:-} apart=${L7R_LAST_RUN_APART:-}
unset L7R_LAST_RUN L7R_LAST_RUN_AGAIN L7R_LAST_RUN_WORKER L7R_LAST_RUN_APART L7R_LAST_RUN_WATCH_S L7R_LAST_RUN_BESIDE
hand='' what='its check'
for w in "$@"; do [ "$w" != builder-done ] || hand=1 what='the hand-in'; done
[ -z "$hand" ] || export L7R_HAND_IN_HELD=1
goals='' at=. own='' takes='' crates=${CRATE:-}
for w in "$@"; do
  if [ "$takes" = dir ]; then at=$w takes=''; continue; fi
  if [ "$takes" = number ]; then takes=''; [[ $w =~ ^[0-9]+$ ]] && continue; fi
  case $w in
    FRESH=?*) [ -n "$hand" ] || exec make "$@" ;;
    RUST_OWN=?*) own=${w#*=} ;;
    CRATE=*) crates=${w#*=} ;;
    *=*) case $w in --directory=*) at=${w#*=} ;; --jobs=*) ;; -*) exec make "$@" ;; esac ;;
    -C | --directory) takes=dir ;;
    -C*) at=${w#-C} ;;
    -j | --jobs) takes=number ;;
    -j* | --no-print-directory | --print-directory | --silent | --quiet | --keep-going) ;;
    -*) [[ $w =~ ^-[skw]+$ ]] || exec make "$@" ;;
    *)
      if [ -n "$hand" ] && [ "$w" != builder-done ]; then
        echo "last-run: REFUSED - a hand-in is asked alone, so a cut call leaves it running; nothing was started. Run \`make $w\` first, then \`make builder-done\` with its own words" >&2
        exit 2
      fi
      [[ $GOALS == *" $w "* ]] || exec make "$@"; goals="$goals${goals:+ }$w" ;;
  esac
done
[ -n "$goals" ] || exec make "$@"
dir=$(git -C "$at" rev-parse --absolute-git-dir 2>/dev/null) || exec make "$@"
# The crates under rust/ the check the words ask for does not read, a directory a line: none where a word names no crate, which
# leaves all of rust/ code. It reads the crates named and what they build from; builder-checks the crates built on them and what those
# build from too, which it compiles and tests. A directory holding a crate it reads stays.
apart() {
  ( cd "$(git -C "$at" rev-parse --show-toplevel)" && { git ls-files -- 'rust/*Cargo.toml'; untracked | grep -E '^rust/.*Cargo\.toml$'; } | sort -u | while IFS= read -r m; do [ ! -f "$m" ] || printf '%s\n' "$m"; done |
    xargs -r awk -v named="$crates" -v up="$([[ " $goals " == *' builder-checks '* ]] && echo 1)" '
      function at(dir, rel,   n, i, out, part, top) {
        n = split(dir "/" rel, part, "/"); top = 0
        for (i = 1; i <= n; i++) if (part[i] == "..") top--; else if (part[i] != "." && part[i] != "") out[++top] = part[i]
        dir = out[1]; for (i = 2; i <= top; i++) dir = dir "/" out[i]
        return dir
      }
      FNR == 1 { dir = FILENAME; sub(/\/?Cargo\.toml$/, "", dir); package = 0 }
      /^\[package\]/ && !(dir in crate) { crate[dir]; order[++all] = dir }
      { line = $0; while (match(line, /path *= *"[^"]+"/)) {
          rel = substr(line, RSTART, RLENGTH); gsub(/^path *= *"|"$/, "", rel); line = substr(line, RSTART + RLENGTH)
          on[++edges] = at(dir, rel); by[edges] = dir } }
      function closed(set, from, to,   i, more) {
        do { more = 0; for (i = 1; i <= edges; i++) if ((from[i] in set) && !(to[i] in set)) { set[to[i]]; more = 1 } } while (more)
      }
      END {
        n = split(named, word, " "); if (!n) exit
        for (i = 1; i <= n; i++) { hit = 0
          for (d in crate) if (d == word[i] || d == "rust/" word[i]) { reads[d]; hit = 1 }
          if (!hit) exit }
        if (up) closed(reads, on, by)
        closed(reads, by, on)
        for (i = 1; i <= all; i++) { d = order[i]; keep = (d in reads)
          for (r in reads) if (index(r "/", d "/") == 1) keep = 1
          if (!keep) print d }
      }' )
}
set_apart=$(apart)
aside "$set_apart"
code() { (cd "$at" && state); }
side() { (cd "$at" && beside "$own"); }
# a hand-in reads as one code whatever moves
[ -z "$hand" ] || { code() { echo hand-in; }; side() { echo hand-in; }; }

# The names of the knobs in the environment: the checks' own, not the launcher's, which says only what binary it ran, nor the fresh-run
# knob left empty, which `make rust-test` exports to all it starts where no new run was asked (497 r658).
knobs() {
  local none='L7R_GATE_(BUILD|FRESH|KEPT|STARTED|TREE)'
  [ -n "${L7R_RUST_FRESH:-}" ] || none="$none|L7R_RUST_FRESH"
  compgen -e | grep -E '^(BUILDER_.*|CRATE|ONLY|RUST_OWN|DEFER_FORM_OK|L7R_(RUST|TESTS|GATE)_.*)$' | grep -vxE "$none" | sort
}
# The crates $1 names, sorted, each once; as typed for a hand-in, or where make works the value out.
in_order() {
  if [ -n "$hand" ] || [[ $1 == *'$'* ]]; then printf '%s' "$1"; return; fi
  printf '%s' "$1" | tr -s '[:space:]' '\n' | grep . | LC_ALL=C sort -u | paste -sd' '
}
# The command as it was asked, to be asked again: its knobs, its words, each quoted where a shell would read it otherwise.
command_asked() {
  local n w said=''
  bare() { if [[ $1 =~ ^[A-Za-z0-9_./=:,+@%-]+$ ]]; then printf '%s' "$1"; else printf '%s' "${1@Q}"; fi; }
  [ "$PWD" = "$(git rev-parse --show-toplevel 2>/dev/null)" ] || said="cd $(bare "$PWD") && "
  for n in $(knobs); do said="$said$n=$(bare "${!n}") "; done
  said="${said}make"
  for w in "$@"; do said="$said $(bare "$w")"; done
  printf '%s\n' "${said//$'\t'/ }"
}

# A hand-in's own words, of those on stdin: its directory, what it was asked with and the names exported for it, no knob of a check.
# Another version of this script wrote some of what is read here, its knobs among them: what is kept must stay as it is said.
hand_words() { grep -vE '^(BUILDER_[A-Z0-9_]*|CRATE|ONLY|RUST_OWN|DEFER_FORM_OK|L7R_(RUST|TESTS|GATE)_[A-Z0-9_]*)='; }
# The words, the directory and the knobs, with the code and the files beside it they ran on: the key's parts.
asked=$(
  printf '%q\n' "$PWD"
  for w in "$@"; do case $w in CRATE=*) w="CRATE=$(in_order "${w#*=}")" ;; esac; printf '%q\n' "$w"; done
  for n in $(knobs); do case $n in CRATE) v=$(in_order "$CRATE") ;; *) v=${!n} ;; esac; printf '%s=%q\n' "$n" "$v"; done
  [ -z "$hand" ] || env -0 | grep -zE '^(T|F|MSG|GUARD|ALSO|MOVED|RULED|REVERTED|ARBITER_FIX|NOTE|TEST|ALREADY_BUILT|WAITS|ONTO_STAGING|SPECIFY_FEATURE)=' | sort -z | tr '\0' '\n'
)
[ -z "$hand" ] || asked=$(hand_words <<< "$asked")
key() { printf '%s\n%s\n%s' "$asked" "$1" "$2" | sha256sum | cut -c1-32; }

# The run in directory $1. Its locks go with the processes holding them, so a killed one's are free: `run` the worker's, `callers`
# each call's that follows it.
lives() { [ -f "$1/run" ] && ! flock -n -s "$1/run" true; }
followed() { ! flock -n -x "$1/callers" true; }
unread() { [ "$(cat "$1/state")" = unread ]; }
# Its code is still what it checks: a second look where it is not, since a rewrite of the checks' own may be under way. A look that
# cannot read the code goes by $2, what the ask read of it; with none, the run's own watch, it says nothing and the run stands.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
stands() {
  local now
  ! unread "$1" || return 0
  now=$(code) || now=${2:-}
  [ -n "$now" ] && [ "$now" != "$(cat "$1/state")" ] || return 0
  sleep 2
  now=$(code) || now=${2:-}
  [ -z "$now" ] || [ "$now" = "$(cat "$1/state")" ]
}
# Its process group ended, by the pid the worker wrote - never 0 or 1, and only while its lock says it lives.
stopped() {
  local pid
  pid=$(cat "$1/pid" 2>/dev/null)
  [[ $pid =~ ^[0-9]+$ ]] && [ "$pid" -gt 1 ] && lives "$1" || return 0
  kill -TERM -- "-$pid" 2>/dev/null
  flock -w 10 -s "$1/run" true || kill -KILL -- "-$pid" 2>/dev/null
}

# PROCESS: CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted
# THE WORKER: make to its end. Its lock is fd 9, taken by the call that started it and closed in everything it starts.
if [ -n "$worker" ]; then
  store=${worker%/live/*} part=$worker/part
  echo $$ > "$worker/pid"
  # a hand-in's own checks write no state of it: it would read as moved
  [ -n "$hand" ] || export L7R_LAST_RUN_STATE=$worker/state L7R_LAST_RUN_BESIDE=$set_apart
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
  # the code the run left, where the checks alone moved it, the files beside it as they were
  whole=$(BESIDE=("${TEXTS[@]}") CODE=("${ALL[@]}") own=''; code && side)  # no crate set apart, no revision named: what --last compares
  left=$(cat "$worker/state" 2>/dev/null) wrote=$(cat "$worker/beside" 2>/dev/null)
  if [ -z "$hand" ] && [ "$rc" -lt 128 ] && [ -n "$left" ] && [ "$(code)" = "$left" ] && [ -n "$wrote" ] && [ "$(side)" = "$wrote" ] && ! grep -qE '^make.*(Terminated|Killed|Interrupt|Hangup|No child processes)' "$part"; then
    k=$(key "$left" "$wrote")
    printf '%s\n' "$rc" > "$store/$k.rc" && ln -f "$part" "$store/$k.log"
    { printf '%s\n' "$goals" "$whole"; command_asked "$@"; } > "$store/$k.ran"
    find "$store" -maxdepth 1 -name '*.log' -printf '%T@ %p\n' | sort -rn | tail -n +$((KEEP + 1)) | while read -r _ old; do rm -f "$old" "${old%.log}.rc" "${old%.log}.ran"; done
  fi
  printf '%s\n' "$rc" > "$worker/rc"
  exit 0
fi

store=$dir/last-run
mkdir -p "$store/live" && exec 8> "$store/live/lock" && flock 8 || exec make "$@"  # one call at a time finds or starts a run
began=$(code) && [ -n "$began" ] && wrote=$(side) && [ -n "$wrote" ] || exec make "$@" 8>&-
k=$(key "$began" "$wrote")
# What the call was answered with where it started nothing, for the guard: the code, when, the output's file.
said() { [ -z "$id" ] || [ -n "$hand" ] || printf '%s\t%s\t%s\t%s\n' "$goals" "$1" "$(date -u -r "$2" +%FT%TZ)" "$2" >> "$store/said-$id"; }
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
if [ -n "$hand" ]; then
  d=$store/live/none  # the newest hand-in of the same words, whichever version of this script began it
  for other in "$store"/live/*/; do
    other=${other%/}
    [ -f "$other/hand" ] && [ "$(hand_words < "$other/hand")" = "$asked" ] || continue
    [ "$other/hand" -nt "$d/hand" ] && d=$other
  done
  for other in "$store"/live/*/; do
    other=${other%/}
    [ "$other" != "$d" ] && [ -f "$other/hand" ] && lives "$other" || continue
    printf 'last-run: REFUSED - a hand-in asked in other words goes on in this tree; nothing was started. The same words again follow it to its end:\n%s\n' "$(cat "$other/hand")" >&2
    exit 1
  done
fi
joined='' over=''
# a run that ended with no call to read it answers the next ask as a live one does, once: its red may be mended by what moved since
[ -z "$again" ] && [ -f "$d/rc" ] && [ ! -e "$d/given" ] && ! unread "$d" && over=1
if [ -n "$over" ] || lives "$d"; then
  if stands "$d" "$began"; then
    joined=1
  elif followed "$d"; then
    kept
    exec make "$@" 8>&-  # another call still reads it, over code since moved: the checks name it and how to stop it
  else
    stopped "$d"
  fi
fi
if [ -z "$joined" ]; then
  over=''
  kept  # asked after the live run: one that ended meanwhile has kept its output by then
  d=$store/live/$name.$$.$(date +%s)
  { mkdir "$d" && touch "$d/part" "$d/out" "$d/err" "$d/callers" && printf '%s\n' "$began" > "$d/state" && printf '%s\n' "$wrote" > "$d/beside"; } || exec make "$@" 8>&-
  [ -z "$hand" ] || printf '%s\n' "$asked" > "$d/hand"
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
  local stop=''
  [ -n "$hand" ] || stop="; to stop it: kill -- -$(cat "$d/pid")"
  echo "last-run: this call was stopped, $what goes on - the same command again follows it to its end$stop" >&2
  exit 143
}
trap cut TERM INT HUP
until [ -s "$d/pid" ] || ! lives "$d"; do sleep 0.05; done
pid=$(cat "$d/pid" 2>/dev/null)
follow() { [ -z "$over" ] || { cat "$d/$1"; return; }; tail -n +1 -s 0.1 -f --pid="$pid" "$d/$1" 7>&-; }
if [ -z "$pid" ]; then :
elif [ -n "$apart" ]; then follow out & follow err >&2 &
else follow part &
fi
wait
flock -s "$d/run" true 7>&- &  # a reader that stopped early (`| head`) ends no check: its end is still waited for
wait
rc=$(cat "$d/rc" 2>/dev/null) || { echo "last-run: ${what/its/the} was stopped before its end" >&2; exit 143; }
touch "$d/given"
[ -n "$joined" ] || exit "$rc"
once_more() {
  echo "last-run: $1" >&2
  shift
  exec 7>&-
  L7R_LAST_RUN=$id L7R_LAST_RUN_WATCH_S=$WATCH exec bash "${BASH_SOURCE[0]}" "$@"
}
! unread "$d" || once_more "the code could not be read while this ran, so its answer may be another code's - asked once more, the rest from its kept greens" "$@"
if [ "$(side)" != "$(cat "$d/beside")" ]; then
  if [ "$rc" -eq 0 ]; then
    once_more "green, but specs/, docs/, a crate's notes, a crate it does not build or the base with develop moved since it began - asked once more for what reads them, the rest from its kept greens" "$@"
  fi
  echo "last-run: specs/, docs/, a crate's notes, a crate it does not build or the base with develop moved since it began - a red above that names one of them may be mended already" >&2
fi
said "$rc" "$d/part"
exit "$rc"
