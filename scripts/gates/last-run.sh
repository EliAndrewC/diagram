#!/usr/bin/env bash
# TOOL_RECORD: the guard that runs it, last-run-hooks, records each kept answer and each escape (make guard-log GUARD=last-run)
# last-run.sh <make's words> - A SLOW CHECK ASKED AGAIN ON THE SAME CODE PRINTS ITS LAST OUTPUT (489 T86; the GM 2026-12-18: "have the
# slow commands also put their output somewhere else ... if we run the slow command a second time, then we ... instead just print the
# output from the previous time"). Run as `make` by a pool builder's Bash call alone (`last_run_hooks.rs`), never by the lane or a tier.
#
# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.last_output_answers
# GOALS run to their end keep their whole output and exit code in the tree's own git directory, `last-run/<key>.log` and `.rc`. The
# key is make's words, the directory, the knobs in the environment, the code: HEAD and each file that differs from it, untracked ones too ([look]), and what
# stands beside it ([both]), the merge base with develop too. The same key again prints the kept output and exits with its code, so `| grep` for another thing reads it all.
# A CHECK THAT REWRITES THE CODE ITSELF (its format, clippy's fixes) is kept for the code it left: the Rust checks say each rewrite of
# their own in the file KARO_LAST_RUN_STATE names (`rust/gate/crates/rustc/src/rustc/own_writes.rs`), by `last-run.sh --state`.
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
# where make's own kept greens answer all that did not read it, but for a `builder-checks` whose own green already holds what moved
# ([answered]); and a followed RED is given as it ended, with a line saying so.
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
# same files (2026-12-23). Each file is read by its content's whole name, which the file alone decides.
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
# once; a hand-in keeps its words. Nor does it on what the launcher exports of its own binary, which each `karo-gate.sh` call sets anew.
# PROCESS: CHECK_OUTLIVES_ITS_CALL.resumed_builder_told
# THE LAST ONE KEPT (497 T38): `last-run.sh --last <epoch s>` says the tree's last kept check since then, for the brief of the builder
# after (`dispatch/run/resume/last_check.rs`), from what the run wrote beside its output, `<key>.ran`.
# THE PLAN REVIEW'S ASKS ARE CHECKS TOO (497 T64): `decide` and `plan-delta` build the tree's own `karo-gate` before they answer, and
# four `timeout 170` calls of them were killed in that build on 2026-12-20 (495 T59, tree b6), nothing carrying it on. Their plan is
# beside the code, so an edit of it is a new key; DEFER_FORM_OK, the escape they read from the environment, is one of the knobs.
# SO IS `process-refs` (500 T89): its own work is about 2 s, but its tree's tool is built first where stale, behind the build slots, and
# six of 57 calls of it alone took 165 s or more (2026-12-19 to 22). It writes under docs/, so a run cut and followed is asked once more.
# ONE GUARD'S SUITE TOO, `guard-messages SUITE=` (S123): its cargo waits in line for a compiler place behind other trees, and three calls of
# it, cut at 118, 170 and 170 s on 2026-12-25, each left the line and began again. It is followed, never kept: what it judges is the
# tree's store of messages and the record of verdicts, no part of the key. Its other forms (KEY=, BUNDLE=, PRUNE=, REHEAD=) are make's own.
# A HAND-IN COMES HERE HOWEVER IT IS ASKED (500 T89): the guard reads a call's words, so three builders' hand-ins run from a script file on
# 2026-12-22 (498 T06, 500 T58, T59) were make's own and were killed with their call. The target's recipe asks `--from-make`, which starts
# this script over with make's own words and environment, so either way of asking is the same words; KARO_HAND_IN_HELD says it is held.
# WHAT IT DECIDES IS SPLIT FROM WHAT IT READS AND STARTS (491 T25): each decision is a function of this file, and [main] alone runs them,
# so a test sources the file, which starts nothing, and hands a decision its readings - the code, the locks, the pauses - as functions
# of its own (`last_run_hooks/tests/decisions.rs`). A whole run of it, some 0.5 s on a loaded host, is what a test need not pay.
# PROCESS: GATE_TIME_ATTRIBUTED.parts_with_total
# ITS OWN TIME IS LOGGED (S2293): the event log gets a run's `run-start`, from the call to make, and its `run-keep`, from make's end to the
# answer, each with the processor seconds it used (S2361), since its clock is mostly how busy the machine is. No step held them: 2 to 15 s a
# call before make on 2026-12-28, 04:00Z to 06:20Z. The worker writes both once the answer is given, so no call waits for it. A hand-in logs its own steps; a run ended early logs neither.
# MAKE ITSELF: FRESH= (a new run asked for by name); a goal beside GOALS, which may write; a flag but for -C, -j and those that change
# only what make says or where it stops (-n runs nothing, -f reads other rules).
set -u
BEGAN=${EPOCHREALTIME/,/.}
GOALS=' builder-checks crate-checks rust-test builder-done decide plan-delta process-refs guard-messages '
# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.last_output_answers
KEEP=20  # PROCESS: GUESS - the kept outputs a tree holds, the oldest dropped
# PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
WATCH=${KARO_LAST_RUN_WATCH_S:-30}  # PROCESS: GUESS - the seconds between a run's looks at whether a call follows it or its code stands
LOOK=${KARO_LAST_RUN_LOOK_S:-2}  # PROCESS: GUESS - the seconds before the second look at code that reads as moved
top=''  # the top of the tree the check runs in, once [main] has read it; the directory's own where it is empty

# PROCESS: CHECK_OUTLIVES_ITS_CALL.unread_edit_stops_no_run
# The files beside the code, as git's own path words, and the code, all else, the settings among it; each crate of [apart] joins them.
BESIDE=(specs docs ':(glob)rust/**/CLAUDE.md' ':(glob)rust/**/guide/*.md')
CODE=(. ':(exclude)specs' ':(exclude)docs' ':(exclude,glob)rust/**/CLAUDE.md' ':(exclude,glob)rust/**/guide/*.md')
TEXTS=("${BESIDE[@]}") ALL=("${CODE[@]}")
# Our script $1 for the tree: its own, else, in a project that holds none of ours, the one beside this script.
# PROCESS: HOOK_AND_GUARD_BRANCH.running_build_named
beside=${BASH_SOURCE[0]%/*}
ours() { if [ -f "${top:-.}/scripts/gates/$1" ]; then echo "${top:-.}/scripts/gates/$1"; else echo "$beside/$1"; fi; }
aside() {
  local d
  while IFS= read -r d; do [ -z "$d" ] || { BESIDE+=("$d"); CODE+=(":(exclude)$d"); }; done <<< "$1"
}

# The lines on stdin whose file git's path words $@ take, as git reads them: a path and what stands under it, `:(glob)` with its `**/`
# and `*`, and either with `exclude`. Only the forms BESIDE, CODE and [apart] write. A line is a path, or a path, a tab and more.
among() {
  local w re took='' left='' f line LC_ALL=C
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
  while IFS= read -r line; do
    f=${line%$'\t'*}
    [[ $f =~ $took ]] && ! { [ -n "$left" ] && [[ $f =~ $left ]]; } && printf '%s\n' "$line"
  done
  return 0
}

# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.last_output_answers
# ONE LOOK AT THE TREE (S2361): HEAD's commit, then a line for each file that differs from it, or that git neither tracks nor ignores: its
# path, a tab, its mode and its content's whole name; red where git cannot say any of it. All a key asks of the tree's files is read out of this
# one look: eight listings a run and six diffs were most of the 3.2 processor seconds a check paid around make (2026-12-28).
# `git status` reads the index's untracked cache, where `git ls-files --others` opened every directory each time: five such scans held a
# check 112 to 215 s each on a busy disk (502 T21, 2026-12-22; the Rust callers' reader is `karo_base::untracked`). It names a directory with no
# tracked file once, so those alone are listed. A file whose index alone moved is no line, so `git add` moves no key.
look() (
  set -o pipefail
  LC_ALL=C head='' found=() dirs=() new=() plain=() ids=() lines=()
  top=${top:-$(git rev-parse --show-toplevel)} && [ -n "$top" ] && cd "$top" || exit 1
  mapfile -d '' -t found < <(git --no-optional-locks status --porcelain=v2 -z --branch --no-ahead-behind --no-renames --untracked-files=normal)
  wait $! || exit 1
  # a path's line but for its content's name, and in `plain` each path whose content git is to name
  one() {
    if [ "$2" = 000000 ]; then lines+=("$1"$'\t'"$2")
    elif [ "$2" = 120000 ]; then  # a link's name is of the path it holds: git would read what it leads to, and fails where that is a folder (S1821)
      lines+=("$1"$'\t'"$2 $(readlink -n -- "$1" | git hash-object --stdin)") || exit 1
    else plain+=("$1") modes+=("$2") was+=("$3"); fi
  }
  modes=() was=()
  for line in "${found[@]}"; do
    case $line in
      '# branch.oid '*) head=${line##* } ;;
      '? '*/) dirs+=("./${line#* }") ;;
      '? '*) new+=("${line#* }") ;;
      # its state, its submodule's, its modes in HEAD, the index and the tree, its names in HEAD and the index, its path
      '1 '*) [[ $line =~ ^1\ [^\ ]+\ [^\ ]+\ ([0-7]+)\ [0-7]+\ ([0-7]+)\ ([^\ ]+)\ [^\ ]+\ (.*)$ ]] || exit 1
        one "${BASH_REMATCH[4]}" "${BASH_REMATCH[2]}" "${BASH_REMATCH[1]} ${BASH_REMATCH[3]}" ;;
      'u '*) [[ $line =~ ^u\ [^\ ]+\ [^\ ]+\ [0-7]+\ [0-7]+\ [0-7]+\ ([0-7]+)\ [^\ ]+\ [^\ ]+\ [^\ ]+\ (.*)$ ]] || exit 1
        one "${BASH_REMATCH[2]}" "${BASH_REMATCH[1]}" '' ;;
    esac
  done
  [[ $head =~ ^[0-9a-f]+$ ]] || exit 1
  if [ ${#dirs[@]} -gt 0 ]; then
    mapfile -d '' -t -O ${#new[@]} new < <(git ls-files -z --others --exclude-standard -- "${dirs[@]}")
    wait $! || exit 1
  fi
  for f in "${new[@]}"; do
    [[ $f != *.log || $f == rust/* ]] || continue
    mode=100644
    if [ -L "$f" ]; then mode=120000; elif [ -x "$f" ]; then mode=100755; fi
    one "$f" "$mode" ''
  done
  if [ ${#plain[@]} -gt 0 ]; then
    mapfile -t ids < <(printf '%s\n' "${plain[@]}" | git hash-object --stdin-paths)
    wait $! && [ ${#ids[@]} -eq ${#plain[@]} ] || exit 1
    for i in "${!plain[@]}"; do
      [ "${modes[i]} ${ids[i]}" = "${was[i]}" ] || lines+=("${plain[i]}"$'\t'"${modes[i]} ${ids[i]}")
    done
  fi
  printf '%s\n' "$head"
  if [ ${#lines[@]} -gt 1 ]; then printf '%s\n' "${lines[@]}" | sort; elif [ ${#lines[@]} -gt 0 ]; then printf '%s\n' "${lines[0]}"; fi
)
# Of the look $1: its commit, and the files the path words after it take.
held() {
  local seen=$1
  shift
  printf '%s\n' "${seen%%$'\n'*}"
  [[ $seen != *$'\n'* ]] || among "$@" <<< "${seen#*$'\n'}"
}
# The hash of each text given, a line each, by one program for all.
hashes() (
  from=()
  for text in "$@"; do exec {fd}<<< "$text" && from+=("/dev/fd/$fd"); done
  mapfile -t sums < <(sha256sum "${from[@]}")
  [ ${#sums[@]} -eq $# ] && for text in "${sums[@]}"; do printf '%s\n' "${text:0:32}"; done
)
# The code, as one hash.
state() {
  local seen
  seen=$(look) && hashes "$(held "$seen" "${CODE[@]}")"
}
# HEAD's merge base with the revision $1; nothing for one the repository has not, or with no such base; red where git cannot say.
base_of() {
  git -C "${top:-.}" merge-base HEAD "$1" 2> /dev/null && return
  [ $? -ne 1 ] || return 0
  git -C "${top:-.}" rev-parse -q --verify "$1^{commit}" > /dev/null
  [ $? -eq 1 ]
}
# The code and what stands beside it, a hash a line, of the look $1: the files, and the commits the checks read the tree's change from, HEAD's
# merge base with develop and with the revision $2 where one is named. With $3, then both once more with no crate set apart and no
# revision named, which `--last` compares.
both_of() {
  local seen=$1 develop from
  develop=$(base_of refs/heads/develop) && from=$develop || return 1
  if [ -n "${2:-}" ]; then from=$develop$'\n'$(base_of "$2") || return 1; fi
  set -- "$(held "$seen" "${CODE[@]}")" "$(held "$seen" "${BESIDE[@]}")"$'\n'"$from" ${3:+"$(held "$seen" "${ALL[@]}")" "$(held "$seen" "${TEXTS[@]}")"$'\n'"$develop"}
  hashes "$@"
}
both() {
  local seen
  seen=$(look) && both_of "$seen" "$@"
}
# The words given, in byte order, each once, in `sorted`: by the shell, for a short list, since a `sort` started on a busy host takes some
# 60 ms (measured 2026-12-25, ten starts in a row, load 60), six times another program's.
in_byte_order() {
  local w i LC_ALL=C
  sorted=()
  for w in "$@"; do
    for ((i = ${#sorted[@]}; i > 0; i--)); do [[ $w < ${sorted[i - 1]} ]] || break; done
    [ "$i" -gt 0 ] && [ "${sorted[i - 1]}" = "$w" ] || sorted=("${sorted[@]:0:i}" "$w" "${sorted[@]:i}")
  done
}
# The last kept check since $1, its words on one line, tabs between: the goals, the exit, when it ended, whether what it read `stands`,
# what stands `beside` the code alone moved or the code `moved` - a crate the check did not read too, since nothing checked that edit -, its
# output, its command. One of the whole first tier before a later green `rust-test`, a part of it, but a later red one before either;
# nothing where none is kept.
last() {
  local found=''
  local -a runs
  mapfile -t runs < <(find "$(git rev-parse --absolute-git-dir)/last-run" -maxdepth 1 -name '*.rc' -printf '%T@ %p\n' 2>/dev/null)
  last_of "$1" "${runs[@]}"
  [ -z "$found" ] || last_said "$found"
}
# `found`: of the runs after $1, each the time it ended and its exit's file, the one that tells most.
last_of() {
  local f i line since=$1 at
  local -a part sorted
  found=''
  shift
  in_byte_order "$@"  # a time's digits are as many in each
  for ((i = ${#sorted[@]} - 1; i >= 0; i--)); do
    at=${sorted[i]%% *} f=${sorted[i]#* }
    [ "${at%.*}" -ge "${since%.*}" ] && [ -f "${f%.rc}.ran" ] || continue
    mapfile -t part < "${f%.rc}.ran"
    line_of "$f"
    [[ ${part[0]} != *-checks* ]] && [ "$line" = 0 ] || { found=$f; break; }
    found=${found:-$f}
  done
}
# The kept run whose exit's file is $1, as `--last` says it.
last_said() {
  local line goals='' code='' side='' cmd='' now=moved
  local -a stood
  { read -r goals; read -r code; read -r side; IFS= read -r cmd; } < "${1%.rc}.ran"
  mapfile -t stood < <(both)
  if [ "${stood[0]:-}" = "$code" ]; then now=beside; [ "${stood[1]}" != "$side" ] || now=stands; fi
  line_of "$1"
  printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$goals" "$line" "$(date -u -r "$1" +%FT%TZ)" "$now" "${1%.rc}.log" "$cmd"
}
# A rewrite of the checks' own is said once, so a read that fails is made again, three in all: PROCESS: GUESS - a second apart.
state_said() { state || { sleep 1; state; } || { sleep 1; state; }; }

# The PATH with every tree's stand-in off it, not this one's alone: another's `make` would follow the very run it is in (494 T95).
bare_path() {
  local dir rest=$PATH: bare=''
  while [ -n "$rest" ]; do
    dir=${rest%%:*} rest=${rest#*:}
    [[ $dir =~ /scripts/gates/last-run/*$ ]] || bare=$bare:$dir
  done
  printf '%s' "${bare#:}"
}

# `words`: those a make was started with, $@ its command line, but for its name and its -C, its recipes standing in that directory.
make_words() {
  local w skip=1
  words=()
  for w in "$@"; do
    if [ -n "$skip" ]; then skip=''; continue; fi
    case $w in -C | --directory) skip=1 ;; -C* | --directory=*) ;; *) words+=("$w") ;; esac
  done
}

# What the words ask: `how` is `check` where the run is kept and followed, `make` where make itself runs them, and `refused` for a hand-in
# beside the goal `other`; with the `goals`, the directory `at`, the revision `own`, the `crates` named, and `hand` for a hand-in.
read_words() {
  local w takes='' suite='' act=${KEY:-}${BUNDLE:-}${PRUNE:-}${REHEAD:-}
  unkept='' goals='' at=. own='' crates=${CRATE:-} hand='' what='its check' how=make other=''
  for w in "$@"; do [ "$w" != builder-done ] || hand=1 what='the hand-in'; done
  for w in "$@"; do
    if [ "$takes" = dir ]; then at=$w takes=''; continue; fi
    if [ "$takes" = number ]; then takes=''; [[ $w =~ ^[0-9]+$ ]] && continue; fi
    case $w in
      FRESH=?*) [ -n "$hand" ] || return 0 ;;
      RUST_OWN=?*) own=${w#*=} ;;
      CRATE=*) crates=${w#*=} ;;
      SUITE=?*) suite=1 ;;
      KEY=?* | BUNDLE=?* | PRUNE=?* | REHEAD=?*) act=1 ;;
      *=*) case $w in --directory=*) at=${w#*=} ;; --jobs=*) ;; -*) return 0 ;; esac ;;
      -C | --directory) takes=dir ;;
      -C*) at=${w#-C} ;;
      -j | --jobs) takes=number ;;
      -j* | --no-print-directory | --print-directory | --silent | --quiet | --keep-going) ;;
      -*) [[ $w =~ ^-[skw]+$ ]] || return 0 ;;
      *)
        if [ -n "$hand" ] && [ "$w" != builder-done ]; then how=refused other=$w; return 0; fi
        [[ $GOALS == *" $w "* ]] || return 0
        goals="$goals${goals:+ }$w" ;;
    esac
  done
  if [[ " $goals " == *' guard-messages '* ]]; then
    [ -n "$suite" ] && [ -z "$act" ] || return 0
    unkept=1
  fi
  [ -z "$goals" ] || how=check
}
# The crates under rust/ the check the words ask for does not read, a directory a line: none where a word names no crate, which
# leaves all of rust/ code. It reads the crates named and what they build from; builder-checks the crates built on them and what those
# build from too, which it compiles and tests. A directory holding a crate it reads stays. $1 is a look at the tree, for a crate not yet tracked.
apart() {
  [[ $crates == *[![:space:]]* ]] || return 0
  ( cd "$top" && { git ls-files -- 'rust/*Cargo.toml'; while IFS= read -r m; do m=${m%$'\t'*}; [[ $m != rust/*Cargo.toml ]] || printf '%s\n' "$m"; done <<< "$1"; } | apart_of )
}
# Those of the manifests on stdin, a path a line, read from the directory the paths start at.
apart_of() {
  local m
  local -a manifests=()
  local -A had=()
  while IFS= read -r m; do [ ! -f "$m" ] || [ -n "${had[$m]:-}" ] || { had[$m]=1; manifests+=("$m"); }; done
  [ ${#manifests[@]} -eq 0 ] || awk -v named="$crates" -v up="$([[ " $goals " == *' builder-checks '* ]] && echo 1)" '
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
    }' "${manifests[@]}"
}
# The code the words are asked of, and what stands beside it; a hand-in reads as one code whatever moves.
code() { if [ -n "$hand" ]; then echo hand-in; else state; fi; }
side() {
  local -a now
  if [ -n "$hand" ]; then echo hand-in; else mapfile -t now < <(both "$own"); [ ${#now[@]} -eq 2 ] && echo "${now[1]}"; fi
}

# The names of the knobs in the environment: the checks' own, not the launcher's, which says only what binary it ran, nor the fresh-run
# knob left empty, which `make rust-test` exports to all it starts where no new run was asked (497 r658).
knobs() {
  local n
  local -a names found=() sorted
  mapfile -t names < <(compgen -e)
  for n in "${names[@]}"; do
    case $n in
      KARO_GATE_BUILD | KARO_GATE_FRESH | KARO_GATE_KEPT | KARO_GATE_STARTED | KARO_GATE_TREE) ;;
      KARO_RUST_FRESH) [ -z "$KARO_RUST_FRESH" ] || found+=("$n") ;;
      BUILDER_* | CRATE | ONLY | RUST_OWN | DEFER_FORM_OK | KARO_RUST_* | KARO_TESTS_* | KARO_GATE_*) found+=("$n") ;;
    esac
  done
  in_byte_order "${found[@]}"
  [ ${#sorted[@]} -eq 0 ] || printf '%s\n' "${sorted[@]}"
}
# The crates $1 names, sorted, each once; as typed for a hand-in, or where make works the value out.
in_order() {
  if [ -n "$hand" ] || [[ $1 == *'$'* ]]; then printf '%s' "$1"; return; fi
  local -a named sorted
  read -rd '' -a named <<< "$1"
  in_byte_order "${named[@]}"
  printf '%s' "${sorted[*]}"
}
# The command as it was asked, to be asked again: its knobs, its words, each quoted where a shell would read it otherwise.
command_asked() {
  local n w said=''
  bare() { if [[ $1 =~ ^[A-Za-z0-9_./=:,+@%-]+$ ]]; then printf '%s' "$1"; else printf '%s' "${1@Q}"; fi; }
  [ "$PWD" = "$top" ] || said="cd $(bare "$PWD") && "
  for n in $(knobs); do said="$said$n=$(bare "${!n}") "; done
  said="${said}make"
  for w in "$@"; do said="$said $(bare "$w")"; done
  printf '%s\n' "${said//$'\t'/ }"
}

# A hand-in's own words, of those on stdin: its directory, what it was asked with and the names exported for it, no knob of a check.
# Another version of this script wrote some of what is read here, its knobs among them: what is kept must stay as it is said.
hand_words() { grep -vE '^(BUILDER_[A-Z0-9_]*|CRATE|ONLY|RUST_OWN|DEFER_FORM_OK|KARO_(RUST|TESTS|GATE)_[A-Z0-9_]*)='; }
# The words $@, the directory and the knobs: with the code and the files beside it they ran on, the key's parts.
asked_as() { if [ -n "$hand" ]; then asked_words "$@" | hand_words; else asked_words "$@"; fi; }
# What the pool's registry holds the tree for, where the goals ask the plan review, whose task make takes from there when T= is left out
# (S2903): a tree handed on at the same commit would else be given the answer of the task before.
# PROCESS: BUILDER_TREES_FROM_POOL.task_left_out
held_for() {
  local common=''
  [[ " ${goals:-} " =~ \ (decide|plan-delta)\  ]] || return 0
  read -r common < "$dir/commondir" || return 0
  case $common in /*) ;; *) common=$dir/$common ;; esac
  jq -c --arg tree "$top" '.trees[] | select(.tree == $tree) | [.feature, .tasks]' "$common/builder-pool.json"
} 2> /dev/null
asked_words() {
  local n v w
  local -a had sorted
  printf '%q\n' "$PWD"
  for w in "$@"; do case $w in CRATE=*) w="CRATE=$(in_order "${w#*=}")" ;; esac; printf '%q\n' "$w"; done
  for n in $(knobs); do case $n in CRATE) v=$(in_order "$CRATE") ;; *) v=${!n} ;; esac; printf '%s=%q\n' "$n" "$v"; done
  held_for
  if [ -n "$hand" ]; then
    mapfile -d '' -t had < <(env -0 | grep -zE '^(T|F|MSG|GUARD|ALSO|MOVED|RULED|REVERTED|ARBITER_FIX|NOTE|TEST|ALREADY_BUILT|WAITS|ONTO_STAGING|SPECIFY_FEATURE)=')
    in_byte_order "${had[@]}"
    [ ${#sorted[@]} -eq 0 ] || printf '%s\n' "${sorted[@]}"
  fi
}
key() { hashes "$asked"$'\n'"$1"$'\n'"$2"; }

# The run in directory $1. Its locks go with the processes holding them, so a killed one's are free: `run` the worker's, `callers`
# each call's that follows it.
lives() { [ -f "$1/run" ] && ! flock -n -s "$1/run" true; }
followed() { ! flock -n -x "$1/callers" true; }
# The one line of the file $1, in `line`, empty where it has none: read by the shell, since a program started waits its turn on a busy host.
line_of() { line=''; { read -r line < "$1"; } 2>/dev/null || :; }
unread() { local line; line_of "$1/state"; [ "$line" = unread ]; }
# PROCESS: CHECK_OUTLIVES_ITS_CALL.ended_on_moved_code_alone
# Its code is still what it checks: a second look where it is not, since a rewrite of the checks' own may be under way. An ask's first look
# is $2, what it has just read of the code, and so is its second where that cannot be read; the run's own watch gives none, and a look of it that
# cannot read the code says nothing and the run stands.
stands() {
  local now line
  ! unread "$1" || return 0
  now=${2:-}
  [ -n "$now" ] || now=$(code) || now=''
  line_of "$1/state"
  [ -n "$now" ] && [ "$now" != "$line" ] || return 0
  sleep "$LOOK"
  now=$(code) || now=${2:-}
  line_of "$1/state"
  [ -z "$now" ] || [ "$now" = "$line" ]
}
# Its process group ended, by the pid the worker wrote - never 0 or 1, and only while its lock says it lives.
stopped() {
  local pid line
  line_of "$1/pid"
  pid=$line
  [[ $pid =~ ^[0-9]+$ ]] && [ "$pid" -gt 1 ] && lives "$1" || return 0
  kill -TERM -- "-$pid" 2>/dev/null
  flock -w 10 -s "$1/run" true || kill -KILL -- "-$pid" 2>/dev/null
}

# One look of the run's own watch: a run no call follows, whose code has moved, answers nobody.
looked() { followed "$1" || stands "$1" || stopped "$1"; }

# What an ask does with the run in $1, $2 the code it read: `follow` it, tell the end no call read (`over`), leave it to the call that
# follows it over code since moved (`left`), `stop` it, or begin a `new` one. A run that ended with no call to read it answers the next ask
# as a live one does, once: its red may be mended by what moved since.
pick() {
  local as=follow
  if [ -z "$again" ] && [ -f "$1/rc" ] && [ ! -e "$1/given" ] && ! unread "$1"; then as=over; elif ! lives "$1"; then echo new; return; fi
  if stands "$1" "$2"; then echo "$as"; elif followed "$1"; then echo left; else echo stop; fi
}
# Whether a green `builder-checks` holds for the files as they stand now, moved or not. It asks its own checks of the documents again where they
# moved while it ran (`DOCS_AGAIN` in builder-checks.mk) and keeps that green, so a second run over the same files answered nothing: 41 of
# them in nine hours of 2026-12-28 (S2397). The hand-in asks the same script the same question.
answered() { [ "${goals:-}" = builder-checks ] && [ "$(bash "$(ours builder-green.sh)" stands 2> /dev/null)" = stands ]; }
# How a run another call began is told once it ended with exit $2: `unread`, its code not known; `green` or `red` over files beside the
# code that moved since; `whole`, as it stands.
told_as() {
  local line
  line_of "$1/beside"
  if unread "$1"; then echo unread
  elif [ "$(side)" = "$line" ]; then echo whole
  elif [ "$2" -eq 0 ] && answered; then echo whole
  elif [ "$2" -eq 0 ]; then echo green
  else echo red; fi
}
# The key the run in $1, ended with exit $2, is kept by, the code now $3 and what stands beside it $4: for the code it left, where the checks
# alone moved it, the files beside it as they were. Nothing for one that is not kept: a hand-in, a guard's suite, a run killed, one whose tree anything else moved.
kept_by() {
  local left line
  line_of "$1/state"
  left=$line
  line_of "$1/beside"
  [ -z "$hand$unkept" ] && [ "$2" -lt 128 ] && [ -n "$left" ] && [ "$3" = "$left" ] && [ -n "$line" ] && [ "$4" = "$line" ] || return 0
  ! grep -qE '^make.*(Terminated|Killed|Interrupt|Hangup|No child processes)' "$1/part" || return 0
  key "$left" "$line"
}
# The newest hand-in of the same words under $1, whichever version of this script began it; `none` where there is none.
own_hand_in() {
  local other newest=$1/none
  for other in "$1"/*/; do
    other=${other%/}
    [ -f "$other/hand" ] && [ "$(hand_words < "$other/hand")" = "$asked" ] || continue
    [ "$other/hand" -nt "$newest/hand" ] && newest=$other
  done
  printf '%s\n' "$newest"
}
# The words of a hand-in under way under $1 that is not the one in $2; nothing where there is none.
other_hand_in() {
  local other
  for other in "$1"/*/; do
    other=${other%/}
    [ "$other" != "$2" ] && [ -f "$other/hand" ] && lives "$other" || continue
    cat "$other/hand"
    return
  done
}

# `ms`: the processor time this shell and the programs it has waited for have used, by the file $1, since `times` in a `$( )` tells of that alone.
spent() {
  local t
  local -a all
  times > "$1"
  read -rd '' -a all < "$1"
  ms=0
  for t in "${all[@]}"; do t=${t//[s.,]/}; ms=$((ms + ${t%m*} * 60000 + 10#${t#*m})); done
}
# The two spans given, in the event log, as steps of the check, $1 the processor milliseconds of each, a comma between: by the gate as it is
# built, and none where the tree has no gate. A gate built before it knew `--cpu` writes nothing and is asked without.
logged() {
  local cpu a=${1%,*} b=${1#*,}
  local gate
  gate=$(ours karo-gate.sh)
  [ -x "$gate" ] || return 0
  # the running build's is told the tree it answers for
  [ "$gate" = "$top/scripts/gates/karo-gate.sh" ] || export KARO_PROJECT_TREE=$top
  shift
  printf -v cpu '%d.%03d,%d.%03d' $((a / 1000)) $((a % 1000)) $((b / 1000)) $((b % 1000))
  export KARO_GATE_AS_BUILT=1 KARO_GATE_NO_BUILD=1
  "$gate" measure event-log phase --root "$top" --src gate --make "${goals%% *}" --cpu "$cpu" "$@" \
    || "$gate" measure event-log phase --root "$top" --src gate --make "${goals%% *}" "$@"
}
# The outputs kept in $1 past the newest KEEP, dropped: by the shell and one program, since each check ends here.
drop_old() {
  local i oldest
  local -a logs=("$1"/*.log) gone=()
  while [ ${#logs[@]} -gt "$KEEP" ]; do
    oldest=0
    for i in "${!logs[@]}"; do [ ! "${logs[i]}" -ot "${logs[oldest]}" ] || oldest=$i; done
    gone+=("${logs[oldest]}" "${logs[oldest]%.log}.rc" "${logs[oldest]%.log}.ran")
    logs=("${logs[@]:0:oldest}" "${logs[@]:oldest+1}")
  done
  [ ${#gone[@]} -eq 0 ] || rm -f "${gone[@]}"
}

# PROCESS: CHECK_OUTLIVES_ITS_CALL.run_followed_not_restarted
# THE WORKER: make to its end. Its lock is fd 9, taken by the call that started it and closed in everything it starts.
work() {
  local store=${worker%/live/*} printed=$worker/part watch k='' made ended answered ms start_ms from_ms
  local -a now
  echo $$ > "$worker/pid"
  # a hand-in's own checks write no state of it: it would read as moved; nor do a suite's, whose fixtures are not this tree
  [ -n "$hand$unkept" ] || export KARO_LAST_RUN_STATE=$worker/state KARO_LAST_RUN_BESIDE=$set_apart
  # its wait is the shell's own read of a pipe nothing writes: a `sleep` would outlive the watch
  { exec 5<> <(:); while :; do read -rt "$WATCH" -u 5; looked "$worker"; done; } 9>&- &
  watch=$!
  spent "$worker/times"
  # PROCESS: NONE - what its call used, handed on; no setting
  start_ms=$((ms + ${KARO_LAST_RUN_SPENT:-0}))
  unset KARO_LAST_RUN_SPENT
  made=${EPOCHREALTIME/,/.}
  if [ -z "$apart" ]; then
    make "$@" > "$printed" 2>&1 9>&-
    rc=$?
  else
    { { make "$@" | tee -a "$printed" > "$worker/out"; exit "${PIPESTATUS[0]}"; } 2>&1 >&3 | tee -a "$printed" > "$worker/err"; rc=${PIPESTATUS[0]}; } 3>&1 9>&-
  fi
  ended=${EPOCHREALTIME/,/.}
  kill "$watch" 2>/dev/null
  wait "$watch" 2>/dev/null
  spent "$worker/times"  # make's own, and the watch's, are neither step's
  from_ms=$ms
  # a hand-in and a guard's suite are kept by no key, so nothing is read for one
  [ -n "$hand$unkept" ] || { mapfile -t now < <(both "$own" whole) && k=$(kept_by "$worker" "$rc" "${now[0]:-}" "${now[1]:-}"); }
  if [ -n "$k" ]; then
    printf '%s\n' "$rc" > "$store/$k.rc" && ln -f "$printed" "$store/$k.log"
    { printf '%s\n' "$goals" "${now[2]}" "${now[3]}"; command_asked "$@"; } > "$store/$k.ran"
    drop_old "$store"
  fi
  answered=${EPOCHREALTIME/,/.}
  spent "$worker/times"
  printf '%s\n' "$rc" > "$worker/rc"
  [ -n "$hand" ] || (logged "$start_ms,$((ms - from_ms))" "run-start:$BEGAN:$made:0" "run-keep:$ended:$answered:0" &) < /dev/null > /dev/null 2>&1 9>&-
  exit 0
}

# What the call was answered with where it started nothing, for the guard: the code, when, the output's file.
said() { [ -z "$id" ] || [ -n "$hand" ] || printf '%s\t%s\t%s\t%s\n' "$goals" "$1" "$(date -u -r "$2" +%FT%TZ)" "$2" >> "$store/said-$id"; }
# PROCESS: EXPENSIVE_RUN_NOT_REPEATED.red_output_given_whole
# A red this call was answered with, for the guard, which hands over what the call did not print of it: `red`, or `read` for one kept from an
# earlier call, so asked again on the same code to read it; its goals, its exit $2, when, the output $3. A hand-in too.
red() { [ -z "$id" ] || [ "$2" = 0 ] || printf "%s\t%s\t%s\t%s\t%s\n" "$1" "$goals" "$2" "$(date -u -r "$3" +%FT%TZ)" "$3" >> "$store/said-$id"; }
# The call answered from the output kept for its words and code, where there is one.
kept() {
  [ -z "$again" ] && [ -f "$store/$k.log" ] || return 0
  local line
  line_of "$store/$k.rc"
  rc=$line
  [ -n "$rc" ] || return 0
  exec 8>&-
  said "$rc" "$store/$k.log"
  red read "$rc" "$store/$k.log"
  cat "$store/$k.log"
  exit "$rc"
}
# `pid`: that of the run in $1, once it has written it; empty for one that ended before. The wait is the shell's own; whether the run lives,
# a program, is asked at the first look and then once a second.
pid_of() {
  local line looks=0 pipe
  exec {pipe}<> <(:)
  while line_of "$1/pid"; [ -z "$line" ] && { [ $((looks++ % 50)) -ne 0 ] || lives "$1"; }; do read -rt 0.02 -u "$pipe"; done
  exec {pipe}>&-
  pid=$line
}
stopped_call() {
  kill $(jobs -p) 2>/dev/null
  local stop=''
  [ -n "$hand" ] || stop="; to stop it: kill -- -$(cat "$d/pid")"
  echo "last-run: this call was stopped, $what goes on - the same command again follows it to its end$stop" >&2
  exit 143
}
follow() { [ -z "$over" ] || { cat "$d/$1"; return; }; tail -n +1 -s 0.1 -f --pid="$pid" "$d/$1" 7>&-; }
once_more() {
  echo "last-run: $1" >&2
  shift
  exec 7>&-
  KARO_LAST_RUN=$id KARO_LAST_RUN_WATCH_S=$WATCH KARO_LAST_RUN_LOOK_S=$LOOK exec bash "${BASH_SOURCE[0]}" "$@"
}

# The run the call follows, in `d`, found or begun: `joined` where another call began it, `over` where it has ended. Its words' last run is
# named by them in `live/`.
taken() {
  local old name other began=hand-in wrote=hand-in seen line ms
  local -a olds now
  [ -d "$store/live" ] || mkdir -p "$store/live"
  exec 8> "$store/live/lock" && flock 8 || exec make "$@"  # one call at a time finds or starts a run
  if [ -z "$hand" ]; then
    seen=$(look) || exec make "$@" 8>&-
    set_apart=$(apart "$seen")
    aside "$set_apart"
    mapfile -t now < <(both_of "$seen" "$own")
    [ ${#now[@]} -eq 2 ] || exec make "$@" 8>&-
    began=${now[0]} wrote=${now[1]}
  fi
  mapfile -t now < <(hashes "$asked"$'\n'"$began"$'\n'"$wrote" "$asked")
  k=${now[0]} name=${now[1]}
  mapfile -t olds < <(find "$store/live" -mindepth 1 -maxdepth 1 -type d -mmin +120 2>/dev/null)
  for old in "${olds[@]}"; do lives "$old" || rm -rf "$old"; done  # an ended run's files, two hours old
  line_of "$store/live/$name"
  d=$store/live/${line:-none}
  if [ -n "$hand" ]; then
    d=$(own_hand_in "$store/live")
    other=$(other_hand_in "$store/live" "$d")
    if [ -n "$other" ]; then
      printf 'last-run: REFUSED - a hand-in asked in other words goes on in this tree; nothing was started. The same words again follow it to its end:\n%s\n' "$other" >&2
      exit 1
    fi
  fi
  case $(pick "$d" "$began") in
    follow) joined=1 ;;
    over) joined=1 over=1 ;;
    left)
      kept
      exec make "$@" 8>&- ;;  # another call still reads it, over code since moved: the checks name it and how to stop it
    stop) stopped "$d" ;;
  esac
  if [ -z "$joined" ]; then
    kept  # asked after the live run: one that ended meanwhile has kept its output by then
    d=$store/live/$name.$$.$EPOCHSECONDS
    { mkdir "$d" && : > "$d/part" > "$d/out" > "$d/err" > "$d/callers" && printf '%s\n' "$began" > "$d/state" && printf '%s\n' "$wrote" > "$d/beside"; } || exec make "$@" 8>&-
    [ -z "$hand" ] || printf '%s\n' "$asked" > "$d/hand"
    # stdout and stderr apart where the caller has them apart
    [ /proc/self/fd/1 -ef /proc/self/fd/2 ] || apart=1
  fi
  exec 7> "$d/callers" && flock -s 7
  if [ -z "$joined" ]; then
    exec 9> "$d/run" && flock 9
    spent "$d/times"
    # started by a shell that ends, so no child of this call: the harness ends a call's whole tree of processes
    (KARO_LAST_RUN_WORKER=$d KARO_LAST_RUN_BESIDE=$set_apart KARO_LAST_RUN_SPENT=$ms KARO_LAST_RUN_BEGAN=$BEGAN KARO_LAST_RUN_APART=$apart KARO_LAST_RUN_WATCH_S=$WATCH KARO_LAST_RUN_LOOK_S=$LOOK setsid bash "${BASH_SOURCE[0]}" "$@" < /dev/null > /dev/null 2>&1 7>&- 8>&- &)
    exec 9>&-
    printf '%s\n' "${d##*/}" > "$store/live/$name"
  fi
  exec 8>&-
}

main() {
  local dir where line set_apart='' given had
  [ "${1:-}" != --last ] || { last "${2:-0}"; exit; }
  [ "${1:-}" != --state ] || { aside "${KARO_LAST_RUN_BESIDE:-}"; state_said; exit; }
  if [ "${1:-}" = --from-make ]; then  # with the words and the environment the make above was started with
    mapfile -d '' -t given < "/proc/$PPID/cmdline"
    mapfile -d '' -t had < <(grep -zE '^[A-Za-z_][^=]*=' "/proc/$PPID/environ")
    make_words "${given[@]}"
    exec env -i "${had[@]}" bash "${BASH_SOURCE[0]}" "${words[@]}"
  fi
  PATH=$(bare_path); export PATH
  id=${KARO_LAST_RUN:-} again=${KARO_LAST_RUN_AGAIN:-} worker=${KARO_LAST_RUN_WORKER:-} apart=${KARO_LAST_RUN_APART:-}
  BEGAN=${KARO_LAST_RUN_BEGAN:-$BEGAN}
  [ -z "$worker" ] || set_apart=${KARO_LAST_RUN_BESIDE:-}  # as its call read it
  unset KARO_LAST_RUN KARO_LAST_RUN_AGAIN KARO_LAST_RUN_WORKER KARO_LAST_RUN_BEGAN KARO_LAST_RUN_APART KARO_LAST_RUN_WATCH_S KARO_LAST_RUN_LOOK_S KARO_LAST_RUN_BESIDE
  read_words "$@"
  [ -z "$hand" ] || export KARO_HAND_IN_HELD=1
  if [ "$how" = refused ]; then
    echo "last-run: REFUSED - a hand-in is asked alone, so a cut call leaves it running; nothing was started. Run \`make $other\` first, then \`make builder-done\` with its own words" >&2
    exit 2
  fi
  [ "$how" = check ] && where=$(git -C "$at" rev-parse --absolute-git-dir --show-toplevel 2>/dev/null) || exec make "$@"
  dir=${where%%$'\n'*} top=${where#*$'\n'}
  aside "$set_apart"
  asked=$(asked_as "$@")
  [ -z "$worker" ] || work "$@"

  store=$dir/last-run joined='' over=''
  taken "$@"
  trap stopped_call TERM INT HUP
  pid_of "$d"
  if [ -z "$pid" ]; then :
  elif [ -n "$apart" ]; then follow out & follow err >&2 &
  else follow part &
  fi
  wait
  flock -s "$d/run" true 7>&- &  # a reader that stopped early (`| head`) ends no check: its end is still waited for
  wait
  line_of "$d/rc"
  rc=$line
  [ -n "$rc" ] || { echo "last-run: ${what/its/the} was stopped before its end" >&2; exit 143; }
  : > "$d/given"
  [ -n "$joined" ] || { red red "$rc" "$d/part"; exit "$rc"; }
  case $(told_as "$d" "$rc") in
    unread) once_more "the code could not be read while this ran, so its answer may be another code's - asked once more, the rest from its kept greens" "$@" ;;
    green) once_more "green, but specs/, docs/, a crate's notes, a crate it does not build or the base with develop moved since it began - asked once more for what reads them, the rest from its kept greens" "$@" ;;
    red) echo "last-run: specs/, docs/, a crate's notes, a crate it does not build or the base with develop moved since it began - a red above that names one of them may be mended already" >&2 ;;
  esac
  said "$rc" "$d/part"
  red red "$rc" "$d/part"
  exit "$rc"
}

[ "${BASH_SOURCE[0]}" != "$0" ] || main "$@"
