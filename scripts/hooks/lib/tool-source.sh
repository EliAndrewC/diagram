# scripts/hooks/lib/tool-source.sh - THE TOOLS BUILD FROM DEVELOP (feature 464 T62; the GM 2026-11-29, evening: "I also think that
# tooling probably should come from develop ... yes please make that change also in the way that bypasses our usual processes").
#
# WHY: a tooling fix waited for the lane to land develop on main before any session or runner ran it. The measurement behind the
# ruling (tier 3's reds on 2026-11-29): coverage (most) and lint (~10), ~6 hook or test reds the correctness tier's narrower run
# missed, ~4 review findings none breaking a session; the one tooling bug that stopped work (a short-commit stall) was on main. So
# under `hand-in-base` `staged` the tools every session and runner USE - the guard a hook runs, the gate (`l7r-gate`, `l7r-rust`) a
# clone's own make runs, the lane's and the correctness tier's runners - are one build of develop's tip, shared by the account; a
# tooling bug that passes the self-check and the correctness tier reaches every session in minutes, mended by a revert on develop in
# minutes (docs/process/worktrees.md, "The three branches and the switch").
#
# WHO STILL COMPILES (`tools_which`, below; the GM, 2026-12-24: "We don't want everyone to compile their own version"): develop's refresh,
# and beside it a builder's tree for a command or flag that only its own code has, a call that asks by
# `L7R_GATE_OWN_BUILD=1` or `L7R_GUARD_OWN_BUILD=1`, a suite's fixture (the target and cargo seams), and a checkout whose tools are off.
# Every other call, a print-fresh among them, runs develop's kept copy; tests/hooks/test-one-build.sh lists the places. PROMOTION'S CHECK
# TREE COMPILES NO TOOL AT ALL: a command that copy does not know is left to validation there (`tools_left`). A BUILDER'S TREE
# RUNS A KEPT BUILD WHATEVER IT EDITED (`tools_kept_any`): first one that holds the command's own crates and all they build on (489 T64,
# `tools_command_same`), then one that holds its own (489 T65, T66, `tools_beside`), then the nearest; what it does still build is the
# cheap profile, in a folder of its own (`l7r-gate.sh`, "A BUILDER'S OWN BUILD IS THE CHEAP ONE"). Under `origin` nothing here acts: the record off, every call as before.
#
# THE LAYOUT, under TOOLS (`L7R_TOOLS_DIR`, a test seam; else <home>/.cache/l7r-tools): `src/` develop's checkout, kept by a
# private index (`src.index`) and `read-tree -u`, so a move rewrites only the files it changes and the incremental build stays warm
# (an archive's fresh times rebuilt every crate); `target/` its cargo target; `good` a link to `good.<sha>/`, the last build that passed
# (`l7r-guard`, `l7r-gate`, `l7r-rust`, each gate binary's `.build.json` naming the commit, `commit`, and `clone` the clone it was built
# from, 463 T147; and that commit's hook scripts, `main-checkout` naming the checkout they serve, `tools_shell`); `failed` the sha whose
# build did not pass, never retried until develop moves; `on` the clone the tools come from, present while its record reads `staged`;
# `notice` the failed build's one line, said once by the next gate call; `lock` one refresh at a time; `build.log`.
#
# NOTHING IS BUILT FOR STAGING'S TIP AHEAD OF AN ASK (the GM, 2026-12-23, taking out what 495 T36 and 501 T73 added): a tree there runs
# develop's copy, a builder's the nearest kept one (`tools_kept_any`). The builds made as staging moved
# cost more compile minutes than they saved (docs/process/audits/build-slot/part-8.md, with what would bring them back).
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.none_built_ahead
#
# KEEP THE LAST GOOD BUILD: a develop that does not compile, or whose `l7r-guard --self-check` or `l7r-gate --version` fails, is
# stamped `failed` and leaves `good` where it was. With no good build yet a call waits for the refresh and, with none after it, is refused.
#
# A call beside a good build never waits for the next (462 T573's rule): the gate's own call starts the refresh detached and runs
# the last good build. Only validation's query waits (`L7R_GATE_TOOLS=1` with `L7R_GATE_PRINT_FRESH=1`, the lane crate's `built::build`): it
# compares builds. PROMOTION'S QUERY DOES NOT (`L7R_GATE_TOOLS_AHEAD=1` beside those two, `built::build_ahead`; the GM, 2026-12-24: "there's no
# reason to have promotion wait on the tooling builds"): it names the kept build that stands, with a second line, `owed`, while develop's own
# is still to come (`tools_ahead`). It stood 21.8 minutes in the 24 hours before, 20.6 of them with a hand-in waiting on staging.
#
# THE REFRESH ITSELF is `tool-refresh.sh`, beside this file: a runner's wait for it, when it gives way to one (502 T38), the build, the kept builds.

# what the shared tools are built from, from the tree's root: `l7r-gate.sh`'s SOURCES and GUARD_SRC for `l7r-gate`, the widest of the three
TOOLS_SOURCES=(rust/gate rust/guard rust/Cargo.toml rust/Cargo.lock .cargo/config.toml)

# A CHANGE OF COMMENTS ALONE IS NO CHANGE OF A TOOL (516 T51; the GM, 2026-12-23): the compares below ask git whether two commits hold the
# same sources, leaving out a change whose lines are all `//` comments or blank. The program such a change builds is the same, and on a day
# of comment tidying each batch had every tree and the shared refresh build all the tools again, three at once for 17 to 20 minutes. What it
# cannot tell: a line of a string literal that itself opens with `//` reads as a comment, so a change of that alone waits for the next one.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.rebuilt_on_program_change
# (the blank pattern asks for ONE character at least: git reads a line with its newline, and `^[[:space:]]*$` matches the nothing past it,
# so it passed every change of every line)
TOOLS_QUIET=(diff --quiet -I '^[[:space:]]*//' -I '^[[:space:]][[:space:]]*$')

# tools_quiet <tree> <list> <from> <to> <path>...: true where <from> and <to> (empty: the tree as it stands) hold the same program in their
# <path>s: every changed file is one no program compiles, or changed in comments alone (`TOOLS_QUIET`). <list> is a kept build's `compiled`,
# cargo's own list of what its three programs were built from (`tools_listed`), so a test file, a crate only tests use and a note are left
# out by what cargo read and never by their names. A manifest, the lockfile, a cargo configuration and a `build.rs` always count: no list
# names them all. A file new to the programs is not on the list, but the `mod` line, `include_str!` or manifest line that brings it in is
# itself a change of a file that counts. With no list (a build kept before 526 T12) every file counts. A file that counts is read once
# more without its closing test module (`tools_untested`).
# WHY (526 T12): of develop's 120 builds after a move of these sources, 2026-12-23T06:30Z to 2026-12-24T18:30Z, 24 changed no program, 10
# of them past what the comment compare alone would have caught.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.rebuilt_on_program_change
tools_quiet() {
  local tree=$1 list=$2 from=$3 to=$4 names f was now count=()
  shift 4
  [ -s "$list" ] || { git -C "$tree" "${TOOLS_QUIET[@]}" "$from" ${to:+"$to"} -- "$@" 2>/dev/null; return; }
  names=$(git -C "$tree" -c core.quotePath=false diff --name-only --no-renames "$from" ${to:+"$to"} -- "$@" 2>/dev/null) || return 1
  [ -n "$names" ] || return 0
  mapfile -t count < <(awk 'NR == FNR { on[$0] = 1; next }
    ($0 in on) || /(^|\/)(Cargo\.toml|Cargo\.lock|build\.rs|rust-toolchain(\.toml)?)$/ || /(^|\/)\.cargo\// { print }' "$list" - <<< "$names")
  [ "${#count[@]}" -gt 0 ] || return 0
  for f in "${!count[@]}"; do count[f]=":(top,literal)${count[f]}"; done
  git -C "$tree" "${TOOLS_QUIET[@]}" "$from" ${to:+"$to"} -- "${count[@]}" 2>/dev/null && return 0
  for f in "${count[@]}"; do
    git -C "$tree" "${TOOLS_QUIET[@]}" "$from" ${to:+"$to"} -- "$f" 2>/dev/null && continue
    f=${f#:(top,literal)}
    [[ $f == *.rs ]] && was=$(set -o pipefail; git -C "$tree" show "$from:$f" 2>/dev/null | tools_untested) || return 1
    if [ -n "$to" ]; then now=$(set -o pipefail; git -C "$tree" show "$to:$f" 2>/dev/null | tools_untested) || return 1
    else now=$(tools_untested 2>/dev/null < "$tree/$f") || return 1; fi
    [ "$was" = "$now" ] || return 1
  done
}

# tools_untested: the Rust file on stdin less its comment and blank lines and less its closing test module: `#[cfg(test)]` and `mod <name> {`
# at the line's start, with no `}` at a line's start before the file's last line. ONLY THE FILE'S LAST ITEM is taken for one: the same words
# inside a string literal have the literal's end after them, so a program's own text is never left out. Every other test-only item counts as
# code, since lines alone do not say where it ends
tools_untested() {
  awk '!/^[[:space:]]*(\/\/.*)?$/ { l[++n] = $0 }
    END {
      end = n
      if (l[n] == "}") for (i = n - 1; i > 0 && l[i] !~ /^}/; i--) if (l[i] == "#[cfg(test)]") {
        for (m = i + 1; l[m] ~ /^#\[.*\]$/; m++) {}
        if (l[m] ~ /^(pub(\([a-z]+\))? )?mod [a-z0-9_]+ \{$/) end = i - 1
        break
      }
      for (i = 1; i <= end; i++) print l[i]
    }'
}

. "${BASH_SOURCE[0]%/*}/tool-refresh.sh"

# tools_at <home>: TOOLS, the tools' directory
tools_at() { TOOLS=${L7R_TOOLS_DIR:-$1/.cache/l7r-tools}; }

# THE LAYOUT, READ AS THE RESOLVER READS IT (feature 463 T071, plan D2): every other script asks `l7r-gate.sh layout <name>`, but this
# file IS that command's launcher - `l7r-gate.sh` sources it to choose the binary before any binary runs - so a call from here would
# run the launcher again, here again, without end, and would add a process to every gate call, which reads this with none started.
# So it reads the same files `l7r_text::layout` reads, the same way, and `tests/hooks/test-l7r-gate.4.sh` pins its answers to
# `l7r-gate layout` in both shapes: the git COMMON directory (a `.git` directory, or a worktree's `.git` file naming
# `<common>/worktrees/<name>`), and the SWITCH HOME - the tree the tools are kept for, whose `docs/settings/switches.json` and own gate calls
# they follow: the registry's coordinator entry (`<common>/builder-pool.json`, a tree held by `coordinator` alone), else the common
# directory's parent, today's clone.

# tools_common_of <tree>: TOOLS_COMMON, the git common directory of the tree whose root is <tree>, read from `.git` with no process
# started; empty where it is in no repository it can read
tools_common_of() {
  local g=
  TOOLS_COMMON=
  if [ -d "$1/.git" ]; then TOOLS_COMMON=$1/.git
  elif [ -f "$1/.git" ]; then
    read -r g < "$1/.git"; g=${g#gitdir: }
    case $g in */.git/worktrees/*) TOOLS_COMMON=${g%/worktrees/*} ;; esac
  fi
  return 0
}

# tools_coordinator <common>: TOOLS_COORD, the tree the registry holds under `coordinator` alone (the new layout's switch); empty where
# none is (today's clone). The registry is always written pretty (`builder_pool::put`, `{:#}`): one key or list item a line.
tools_coordinator() {
  local line tree= in= tasks= all=
  TOOLS_COORD=
  [ -r "$1/builder-pool.json" ] || return 0
  # the whole file in one read first, and the walk only where it names the holder at all: the walk over a ten-tree registry cost
  # about 2.7 ms a call, the one read about 0.15 ms (measured 2026-12-01), and every gate call asks
  IFS= read -r -d '' all < "$1/builder-pool.json"
  case $all in *'"coordinator"'*) ;; *) return 0 ;; esac
  while IFS= read -r line; do
    line=${line#"${line%%[![:space:]]*}"}
    case $line in
      '"tree": "'*) tree=${line#\"tree\": \"}; tree=${tree%%\"*} ;;
      '"tasks": ['*) in=1; tasks= ;;
      ']'*) if [ -n "$in" ]; then in=; [ "$tasks" = '"coordinator"' ] && { TOOLS_COORD=$tree; return 0; }; fi ;;
      *) [ -n "$in" ] && tasks=$tasks${line%,} ;;
    esac
  done < "$1/builder-pool.json"
  return 0
}

# tools_clone_of <tree>: TOOLS_CLONE, the switch home of the repository a tree belongs to (the clone today; the coordinator's tree in
# the new layout), and TOOLS_COMMON its common directory; both empty where it is in no repository it can read
tools_clone_of() {
  TOOLS_CLONE=
  tools_common_of "$1"
  [ -n "$TOOLS_COMMON" ] || return 0
  tools_coordinator "$TOOLS_COMMON"
  TOOLS_CLONE=${TOOLS_COORD:-${TOOLS_COMMON%/.git}}
}

# tools_ref <clone> <branch>: TOOLS_REF, the branch's tip (loose, else packed), empty where there is none; no process started. The refs
# are the common directory's (463 T071): in the new layout the coordinator's `.git` is a worktree's file
tools_ref() {
  local g s r
  TOOLS_REF=
  tools_common_of "$1"; g=${TOOLS_COMMON:-$1/.git}
  if [ -r "$g/refs/heads/$2" ]; then read -r TOOLS_REF < "$g/refs/heads/$2"
  elif [ -r "$g/packed-refs" ]; then
    while read -r s r; do [ "$r" = "refs/heads/$2" ] && { TOOLS_REF=$s; break; }; done < "$g/packed-refs"
  fi
  return 0
}

# tools_develop <clone>: TOOLS_WANT, develop's tip where the clone's record (`docs/settings/switches.json`, as the tiers' reader reads it) holds
# `hand-in-base` `staged` and `refs/heads/develop` exists (loose, else packed); empty otherwise. Read with no process started: the
# gate's every call in the clone asks it.
tools_develop() {
  local c=$1 line in= state=
  TOOLS_WANT=
  [ -r "$c/docs/settings/switches.json" ] || return 0
  while IFS= read -r line; do
    case $line in *'"hand-in-base": {'*) in=1 ;; esac
    if [ -n "$in" ]; then case $line in *'"state": "'*) state=${line#*\"state\": \"}; state=${state%%\"*}; break ;; esac; fi
  done < "$c/docs/settings/switches.json"
  [ "$state" = staged ] || return 0
  tools_ref "$c" develop; TOOLS_WANT=$TOOLS_REF
}

# tools_first <file>: TOOLS_LINE, the file's first line, empty where it is missing
tools_first() { TOOLS_LINE=; [ -r "$1" ] && read -r TOOLS_LINE < "$1"; return 0; }

# tools_holds <holder> <clone>: true where the clone named by `on`, <holder>, keeps the tools against <clone>, the switch home asking
# (463 T147). A holder holds while it stands (`-e`: the new layout's coordinator holds a `.git` file, 463 T071) - but never one whose
# common directory holds the cutover's parked-pending marker (`layout::PARKED_PENDING`, written by step 8), and, against a registry's
# switch home (the coordinator's tree), never one that is not its own registry's switch home: a clone whose registry names no
# coordinator. WHY: after step 8's cutover `on` kept naming the parked clone /diagram/.clones/diagram-backlog, which stood, so the
# coordinator never took it and develop's shared build froze at 754dc45abc for ~11 h (2026-12-02 19:50Z to 2026-12-03 06:38Z) while
# every tree built its own tools (472 T15: 12,261.8 s waited on build slots in 24 h). Read with no process started.
tools_holds() {
  local holder=$1 clone=$2 hc
  [ -e "$holder/.git" ] || return 1
  tools_common_of "$holder"; hc=$TOOLS_COMMON
  [ -n "$hc" ] && [ -e "$hc/layout-parked-pending" ] && return 1
  tools_common_of "$clone"; [ -n "$TOOLS_COMMON" ] || return 0
  tools_coordinator "$TOOLS_COMMON"; [ "$TOOLS_COORD" = "$clone" ] || return 0
  [ -n "$hc" ] || return 1
  tools_coordinator "$hc"; [ "$TOOLS_COORD" = "$holder" ]
}

# tools_lib <clone>: TOOLS_LIB, the copy of this file that a refresh runs, whichever tree's call starts it: the one kept with develop's
# good build (`tools_shell`), by its own folder, so a `good` moved meanwhile changes nothing under it; else, with none kept or while
# develop's last build stands failed (a refresh that cannot build would else never build its own cure), the switch home's; else this
# one. WHY: on 2026-12-24 a call in a tree that lacked a library ran the refresh by its own copy, which stamped develop's da1aba9e79 failed
tools_lib() {
  local d f
  TOOLS_LIB=${BASH_SOURCE[0]}; [[ $TOOLS_LIB == /* ]] || TOOLS_LIB=$PWD/$TOOLS_LIB  # run from `/` when detached (`tools_detached`)
  tools_first "$TOOLS/good/commit"
  for d in "$TOOLS/good.$TOOLS_LINE" "$1"; do
    [ "$d" = "$1" ] || { [ -e "$d/main-checkout" ] && [ ! -e "$TOOLS/failed" ]; } || continue
    # (`build-slot-pool.sh` is not asked for: a develop from before it is whole without it, and a copy holds one commit's files)
    for f in tool-source tool-refresh tool-store build-slot; do [ -r "$d/scripts/hooks/lib/$f.sh" ] || continue 2; done
    TOOLS_LIB=$d/scripts/hooks/lib/tool-source.sh; return 0
  done
  return 0
}

# tools_check <clone> [wait|ahead]: the tools kept in step with the clone's record. Off (not staged, or no develop): an `on` naming this
# clone is removed, and every call is its tree's own again. On: `on` names the clone, and where develop's tip is neither the good
# build's nor the failed one's, the refresh runs - detached (the gate's call goes on with the last good build), or with `wait`
# in the foreground, under the lock, for the runners' query. With `ahead` that same wait runs detached, so the refresh keeps the query's
# place: `lane-wait` held at the runner's own niceness, before every builder's. Where another query holds it a refresh is on its way and
# none is started. With no good build of this clone's to go on with, `ahead` waits.
tools_check() {
  local clone=$1 lib
  tools_develop "$clone"
  tools_first "$TOOLS/on"
  if [ -z "$TOOLS_WANT" ]; then
    [ "$TOOLS_LINE" = "$clone" ] && rm -f "$TOOLS/on"
    return 0
  fi
  # ONE CLONE'S TOOLS: another clone's `on` is not taken while that clone holds it (a second staged clone, or a fixture with the
  # real launcher, would else move every session's tools); one whose clone is gone, parked, or no switch home against one is
  # (`tools_holds`, 463 T147)
  [ -n "$TOOLS_LINE" ] && [ "$TOOLS_LINE" != "$clone" ] && tools_holds "$TOOLS_LINE" "$clone" && return 0
  mkdir -p "$TOOLS" || return 0
  [ "$TOOLS_LINE" = "$clone" ] || printf '%s\n' "$clone" > "$TOOLS/on"
  # a good build of develop's very tip is the same program whichever clone built it: stamped this clone's, so `tools_use` serves it
  tools_first "$TOOLS/good/commit"
  if [ "$TOOLS_LINE" = "$TOOLS_WANT" ]; then
    tools_first "$TOOLS/good/clone"; [ "$TOOLS_LINE" = "$clone" ] || printf '%s\n' "$clone" > "$TOOLS/good/clone"
    return 0
  fi
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$TOOLS_WANT" ] && return 0
  tools_lib "$clone"; lib=$TOOLS_LIB
  if [ "${2:-}" = ahead ] && tools_first "$TOOLS/good/clone" && [ "$TOOLS_LINE" = "$clone" ]; then
    # (75: `lane-wait` is held)
    flock -n -s -E 75 "$TOOLS/lane-wait" true 2>/dev/null; [ $? -eq 75 ] && return 0
    L7R_GATE_TOOLS=1 L7R_TOOLS_DIR="$TOOLS" tools_detached setsid bash "$lib" wait "$clone" < /dev/null >> "$TOOLS/build.log" 2>&1 &
  elif [ -n "${2:-}" ]; then
    tools_wait "$clone" "$lib"
  else
    L7R_TOOLS_DIR="$TOOLS" tools_detached setsid flock -n "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT" < /dev/null >> "$TOOLS/build.log" 2>&1 &
  fi
  return 0
}

# tools_detached <command>...: <command> run as a build that outlives its caller: from `/` and with its own temporary directory,
# `$TOOLS/tmp`, never the caller's. WHY (499 T29): staging's c76a8b5e1b refresh, started at 2026-12-21T19:47:57Z by a call inside a
# hooks suite, compiled in that suite's working directory and `TMPDIR`; the suite ended and removed both, so rustc stopped on
# "couldn't create a temp dir ... /tmp/l7r-hooks-suite-l7r-gate.sh-p3648486.FHwFO5/rustchwWzuO" (build.log) and sh on `getcwd()`,
# the store logged three `failed`, and the build stood failed for code that compiles, each tree there building its own
tools_detached() {
  mkdir -p "$TOOLS/tmp" 2>/dev/null
  ( cd / && TMPDIR=$TOOLS/tmp exec "$@" )
}

# tools_unedited <tree> <sha> <path>...: true where the tree's <path>s are commit <sha>'s, uncommitted and untracked files included
tools_unedited() {
  local tree=$1 sha=$2
  shift 2
  git -C "$tree" "${TOOLS_QUIET[@]}" "$sha" -- "$@" 2>/dev/null && [ -z "$(git -C "$tree" ls-files -o --exclude-standard -- "$@" 2>/dev/null)" ]
}

# tools_own_work <tree> <path>...: true where <tree> holds work of its own under the <path>s: an uncommitted edit, or a commit on neither
# staging nor develop
tools_own_work() {
  local tree=$1
  shift
  ! tools_unedited "$tree" HEAD "$@" || [ -n "$(git -C "$tree" rev-list -n 1 HEAD --not '--branches=develo[p]' '--branches=stagin[g]' -- "$@")" ]
}

# tools_develop_owed: true where develop's tip (TOOLS_WANT, `tools_check` first) has no kept build, has not failed to make one and was not cut
# as superseded (`superseded`, 502 T38), which no refresh makes any more
tools_develop_owed() {
  [ -n "$TOOLS_WANT" ] && ! tools_kept "$TOOLS_WANT" || return 1
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" != "$TOOLS_WANT" ] || return 1
  tools_first "$TOOLS/superseded"; [ "$TOOLS_LINE" != "$TOOLS_WANT" ]
}

# tools_wait_said <tree> <start>: a wait for a shared build, written as the waiting tree's own Phase line, step `tool-wait` (<start> in
# microseconds): the build's line is the tools' own, so a call stood minutes here with nothing in the log to say why. A suite's names no
# writer (`L7R_TOOL_PHASE_GATE`) and writes none.
tools_wait_said() {
  local gate=${L7R_TOOL_PHASE_GATE:-}
  . "${BASH_SOURCE[0]%/*}/build-slot.sh" || return 0
  [ -n "$gate" ] || { [ -n "${L7R_TOOLS_DIR:-}" ] || gate=$TOOLS/good/l7r-gate; }
  BUILD_SLOT_T0= build_slot_phase "$gate" "$1" "$(_build_slot_s "$2")" 0 "${SHARED:-l7r-gate}" "" "" tool-wait
}

# tools_develop_wait <clone> <tree> <path>...: a tree that matched no kept build, its <path>s develop's tip's own (489 T67), waits for
# develop's shared build where that is still owed, or it would build the same program at the same time; false, nothing waited on, for any
# other tree. A tree is brought there while the refresh `tools_check` started may still be compiling. The lock is asked a second at a time, since
# the refresh holds it on through any newer develop: the tree leaves once its own commit's build is kept. Where the lock comes free with
# the build still owed, the refresh runs here, at develop's tip as it then stands, so an older tip never replaces a newer good build.
tools_develop_wait() {
  local clone=$1 tree=$2 lib us=${EPOCHREALTIME/[.,]/} at end=$((SECONDS + ${L7R_TOOLS_WAIT_SECS:-1800}))
  shift 2
  tools_develop_owed && tools_unedited "$tree" "$TOOLS_WANT" "$@" || return 1
  tools_lib "$clone"; lib=$TOOLS_LIB
  echo "l7r-gate: waiting for the shared build of develop's tools, ${TOOLS_WANT:0:10}, in place of this tree's own (489 T67)" >&2
  while at=$SECONDS; tools_develop_owed && [ "$at" -lt "$end" ]; do
    L7R_TOOLS_DIR="$TOOLS" setsid -w flock -E 75 -w 1 "$TOOLS/lock" bash "$lib" develop "$clone" < /dev/null >> "$TOOLS/build.log" 2>&1
    [ $? -eq 75 ] || break
    [ "$SECONDS" -gt "$at" ] || sleep 1  # it gave way to the lane at once (502 T38)
  done
  tools_wait_said "$tree" "$us"
  return 0
}

# tools_use <clone> <name>: TOOLS_BIN, the good build's binary <name> where the tools are on for that clone and the good build is one
# of that clone's develop (its `clone` stamp); empty otherwise. WHY THE STAMP (463 T147): `on` taken at the layout cutover while `good`
# was a build from before it put every session on a tool that did not know the new layout (`make file-staged` refused 'a linked
# tree, not the clone'); until a build of the new clone's develop passes, each tree runs its own. `l7r-guard.sh`'s hook reads the same.
tools_use() {
  local at=$TOOLS/good
  ! tools_side_paths "$2" || at=$TOOLS/side/$2  # the search and browser programs' own place (tool-refresh.sh)
  TOOLS_BIN=
  tools_first "$TOOLS/on"
  [ -n "$TOOLS_LINE" ] && [ "$TOOLS_LINE" = "$1" ] && [ -x "$at/$2" ] || return 0
  tools_first "$at/clone"; [ "$TOOLS_LINE" = "$1" ] && TOOLS_BIN=$at/$2
  return 0
}

# tools_ahead <clone> <name>: promotion's query answered with no wait: TOOLS_BIN, the good build's binary <name> by its own folder, since the
# refresh may move `good` before the runner has read the build's id; TOOLS_OWED set while develop's tip has neither that build nor a
# failed one. A refresh that was cut short leaves neither, so it stays owed and the next query starts it again
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.promotion_waits_for_no_build
tools_ahead() {
  TOOLS_OWED=
  tools_check "$1" ahead; tools_use "$1" "$2"
  [ -n "$TOOLS_BIN" ] || return 0
  tools_first "$TOOLS/good/commit"; TOOLS_BIN=$TOOLS/good.$TOOLS_LINE/$2
  [ "$TOOLS_LINE" != "$TOOLS_WANT" ] || return 0
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$TOOLS_WANT" ] || TOOLS_OWED=1
  return 0
}

# tools_same_kept <name> <stamp> <path>...: TOOLS_BIN, the binary of the build `tools_same` matched before, true while the tools are on,
# that build stands and no <path> is newer than the stamp (an edit, a new or removed file, a checkout)
tools_same_kept() {
  local name=$1 stamp=$2
  shift 2
  TOOLS_BIN=
  tools_first "$TOOLS/on"; [ -n "$TOOLS_LINE" ] || return 1
  tools_first "$stamp"
  [ -n "$TOOLS_LINE" ] && [ -x "$TOOLS/good.$TOOLS_LINE/$name" ] \
    && [ -z "$(find "$@" -newer "$stamp" -print -quit 2>/dev/null)" ] || return 1
  TOOLS_BIN=$TOOLS/good.$TOOLS_LINE/$name
}

# tools_same <tree> <name> <stamp> <path>...: TOOLS_BIN, a kept good build's binary <name> (the good build first, then the one kept
# before it) whose commit's <path>s - the sources <name> builds from - are the tree's own, uncommitted and untracked files included;
# empty, and return 1, where none is (461 T213: a pool tree's own tool builds were 43.8% of the machine's compiler looks, T207's
# census of 2026-11-29, though most trees edit no tool source). The tools must be on for the tree's clone (`tools_check` first).
# THE PRICE: the compare is `git diff --quiet <sha> -- <paths>` and `git ls-files -o` over the same paths, about 32 ms in a pool tree
# (15-18 and 15-17 ms, 1,560 tracked files, 2026-11-29), paid only where the tree's own build is stale - where it would else build - and
# only for a kept build `tools_may` names;
# a match is kept in <stamp> (the sha), so a later call pays one `find -newer` of the paths (about 11 ms) while nothing moved.
tools_same() {
  local tree=$1 name=$2 stamp=$3 sha
  shift 3
  tools_same_kept "$name" "$stamp" "$@" && return 0
  tools_first "$TOOLS/on"; [ -n "$TOOLS_LINE" ] || return 1
  # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
  mkdir -p "${stamp%/*}" 2>/dev/null && : > "$stamp.new" 2>/dev/null || return 1
  # no commit holds an untracked file, so with one no build is looked at
  if [ -z "$(git -C "$tree" ls-files -o --exclude-standard -- "$@" 2>/dev/null)" ]; then
    # the good build first, then the kept ones newest first: the newest of builds alike in these sources answers
    tools_may "$tree" "$name" "$TOOLS/good" "$(git -C "$tree" diff --name-only --no-renames HEAD -- "$@" 2>/dev/null)" "$@"
    for sha in "${TOOLS_MAY[@]}"; do
      git -C "$tree" diff --quiet "$sha" -- "$@" 2>/dev/null || continue
      printf '%s\n' "$sha" >> "$stamp.new"; mv -f "$stamp.new" "$stamp"
      TOOLS_BIN=$TOOLS/good.$sha/$name; return 0
    done
    # none holds them exactly: the good build, then HEAD's own, where the tree differs from it in no program (`tools_quiet`)
    tools_first "$TOOLS/good/commit"
    for sha in "$TOOLS_LINE" "$(git -C "$tree" rev-parse HEAD 2>/dev/null)"; do
      [ -n "$sha" ] && [ -x "$TOOLS/good.$sha/$name" ] && tools_quiet "$tree" "$TOOLS/good.$sha/compiled" "$sha" "" "$@" || continue
      printf '%s\n' "$sha" >> "$stamp.new"; mv -f "$stamp.new" "$stamp"
      TOOLS_BIN=$TOOLS/good.$sha/$name; return 0
    done
  fi
  rm -f "$stamp.new" "$stamp"
  return 1
}

# tools_may <tree> <name> <first> <edited> <path>...: TOOLS_MAY, the commits of the kept builds of <name> that may hold the tree's <path>s,
# the build at <first> before the rest, newest made first. <edited> is the files under them that differ from HEAD, one a line. Each
# commit's object id of each <path> is read in ONE git process and held against HEAD's, or, for a <path> with an edited file, that file's
# id against the file's own. It only leaves out builds that differ; the caller's `git diff` still decides on each one named.
# WHY (516 T26): one `git diff` was run for each kept build. In a tree none of 49 matched, one `make decide` ran 196 of them, 20 s on the
# busy machine, before it read a line of the plan (`docs/process/audits/build-slot/part-7.md`).
tools_may() {
  local tree=$1 name=$2 first=$3 edited=$'\n'$4$'\n' d sha p f n i j ask=() want=() ids=() shas=() tried=" "
  shift 4
  TOOLS_MAY=()
  while IFS= read -r d; do
    tools_first "${d%/}/commit"; sha=$TOOLS_LINE
    [ -n "$sha" ] && [ -x "$TOOLS/good.$sha/$name" ] || continue
    case $tried in *" $sha "*) continue ;; esac
    tried+="$sha "; shas+=("$sha")
  done < <(printf '%s\n' "$first"; ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  [ "${#shas[@]}" -gt 0 ] || return 0
  for p in "$@"; do
    p=${p#"$tree"/} f=
    case $edited in
      *$'\n'"$p"$'\n'*) f=$p ;;
      *$'\n'"$p/"*) f=${edited#*$'\n'"$p/"}; f=$p/${f%%$'\n'*} ;;
    esac
    ask+=("${f:-$p}")
    if [ -z "$f" ]; then want+=("")
    elif [ -e "$tree/$f" ]; then want+=("$(git -C "$tree" hash-object -- "$f" 2>/dev/null)")
    else want+=(missing); fi
  done
  n=${#ask[@]}
  mapfile -t ids < <(for sha in HEAD "${shas[@]}"; do printf "$sha:%s\n" "${ask[@]}"; done | git -C "$tree" cat-file --batch-check='%(objectname)' 2>/dev/null)
  # an answer cut short tells nothing: every build is named
  [ "${#ids[@]}" -eq $(((${#shas[@]} + 1) * n)) ] || { TOOLS_MAY=("${shas[@]}"); return 0; }
  for i in "${!ids[@]}"; do case ${ids[i]} in *" missing") ids[i]=missing ;; esac; done
  for ((j = 0; j < n; j++)); do [ -n "${want[j]}" ] || want[j]=${ids[j]}; done
  for i in "${!shas[@]}"; do
    for ((j = 0; j < n; j++)); do [ "${ids[(i + 1) * n + j]}" = "${want[j]}" ] || continue 2; done
    TOOLS_MAY+=("${shas[i]}")
  done
  return 0
}

# tools_light <tree>: true for a light builder's tree (`light<N>`, `l7r_text::builder_pool::is_light`'s names), where nothing compiles
tools_light() {
  local at=${1##*/}
  case $at in light[0-9]*) at=${at#light} ;; *-light[0-9]*) at=${at##*-light} ;; *) return 1 ;; esac
  case $at in *[!0-9]*) return 1 ;; esac
}

# tools_paper <tree>: TOOLS_PAPER, the git directory of a paperwork dispatch's tree (`make paperwork-tree`'s, which holds the mark
# `l7r-paperwork`); false for any other tree. It has no build cache, by design
tools_paper() {
  TOOLS_PAPER=
  [ -f "$1/.git" ] || return 1
  IFS= read -r TOOLS_PAPER < "$1/.git"; TOOLS_PAPER=${TOOLS_PAPER#gitdir: }
  case $TOOLS_PAPER in /*) ;; *) TOOLS_PAPER=$1/$TOOLS_PAPER ;; esac
  [ -e "$TOOLS_PAPER/l7r-paperwork" ]
}

# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
# tools_which <tree> <name> <ask> [wait|ahead]: WHICH COPY OF A TOOL A CALL RUNS, for both launchers (`l7r-gate.sh`, `l7r-guard.sh`). TOOLS_WHICH:
# - `kept`, the default: develop's one build, TOOLS_BIN, empty where none is kept. Nothing is compiled for the call; where develop has
#   moved on, its one refresh is started (`tools_check`), and with `wait` it is waited for (`ahead`: `tools_ahead`);
# - `builder`: a tree work is done in (`tools_builder_tree`): a kept build, but for an edit of the tool's own code (`tools_kept_any`). The
#   search and browser programs are `kept` there too, until the tree holds work of its own on them (`tools_own_work`);
# - `own`: the launcher's own way: the tree's own build for a tree of no repository, or of one whose tools are off or another checkout's;
#   and a call that asked by L7R_GATE_OWN_BUILD=1 or L7R_GUARD_OWN_BUILD=1, TOOLS_ASKED set, which the launcher says and logs.
# A light tree, a paperwork one and PROMOTION'S CHECK TREE are `kept` whatever the tools are and whatever a call asks: none compiles
# (the GM, 2026-12-24: tools are compiled in one place, for develop, and promotion has no compile check).
# <ask> is `hook` (a hook's call or query), `state` (a command on the hooks' state), `tools` (a runner's), each develop's in any tree; `own`;
# or empty. WHY (the GM, 2026-11-29 to 2026-12-24: "develop will compile the canonical copies of the tools, and then we use those ... We
# don't want everyone to compile their own version"): the coordinator's tree, at staging, built its own wherever a command's crates
# differed from develop's, 46 builds and 246 minutes in 36 hours. Don't put that compare back: its reason, develop's reader over
# staging's re-keyed data (479 T30), is said in a line instead (`tools_behind`).
tools_which() {
  local tree=$1 name=$2 ask=$3 kept= side=
  ! tools_side_paths "$name" || side=1
  TOOLS_WHICH=own TOOLS_BIN= TOOLS_ASKED=
  tools_clone_of "$tree"
  if tools_never "$tree"; then kept=1; fi
  if [ -z "$TOOLS_CLONE" ]; then TOOLS_LINE=
  else
    if [ "${4:-}" = ahead ]; then tools_ahead "$TOOLS_CLONE" "$name"; else tools_check "$TOOLS_CLONE" ${4:-}; fi
    [ -z "$side" ] || { tools_side_start "$TOOLS_CLONE"; tools_side_paths "$name"; }  # the start's look at each of the two moved SIDE_PATHS
    tools_first "$TOOLS/on"
  fi
  if [ -z "$TOOLS_CLONE" ] || [ "$TOOLS_LINE" != "$TOOLS_CLONE" ]; then [ -z "$kept" ] || TOOLS_WHICH=kept; return 0; fi
  case $ask in hook|state|tools) kept=1 ;; esac
  tools_common_of "$tree"  # `tools_check` may have read another tree's
  if [ -n "$kept" ]; then TOOLS_WHICH=kept
  elif tools_builder_tree "$tree" && { [ -z "$side" ] || [ "$ask" = own ] || tools_own_work "$tree" "${SIDE_PATHS[@]}" ':(exclude)*tests*' ':(exclude)*.md'; }; then
    TOOLS_WHICH=builder; return 0
  elif [ "$ask" = own ]; then TOOLS_ASKED=1; return 0
  else TOOLS_WHICH=kept; fi
  [ "${4:-}" = ahead ] || tools_use "$TOOLS_CLONE" "$name"
}

# tools_never <tree>: true for a tree that compiles no tool whatever it holds and is asked (TOOLS_COMMON as `tools_clone_of` read it)
tools_never() { tools_light "$1" || tools_paper "$1" || tools_check_tree "$1"; }

# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
# tools_left <tree> <name> <word>...: true, its one line said, where <tree> is promotion's check tree and <word>... is a command the kept
# copy, TOOLS_BIN, does not know (`tools_unknown`): it is not run there and is no red. The runner counts the lines on the check's entry
# (`left`, rust/gate/crates/lane_tier/src/snapshot.rs). WHY (the GM, 2026-12-24): no tool is compiled in promotion, and a shared build that
# fails after one opens a repair
tools_left() {
  local tree=$1 name=$2 sha
  tools_common_of "$tree"; tools_check_tree "$tree" || return 1
  shift 2
  case ${1:-} in ''|layout|log|escape|json-field|--version) return 1 ;; esac
  tools_first "${TOOLS_BIN%/*}/commit"; sha=$TOOLS_LINE
  [ -n "$sha" ] && tools_unknown "$tree" "$sha" "$name" "$@" || return 1
  echo "${0##*/}: not run in promotion: '$*' - develop's kept $name, ${sha:0:10}, has no $TOOLS_WORD; left to validation" >&2
}

# tools_kept_wait <name>: TOOLS_BIN, develop's build of <name>, its refresh waited for where none is kept yet (`tools_which` first)
tools_kept_wait() {
  [ -n "$TOOLS_CLONE" ] || return 1
  echo "${0##*/}: waiting for develop's shared $1, which no tree but develop's refresh compiles" >&2
  if tools_side_paths "$1"; then tools_side_wait "$TOOLS_CLONE" "$1"; else tools_check "$TOOLS_CLONE" wait; fi
  tools_use "$TOOLS_CLONE" "$1"
  [ -n "$TOOLS_BIN" ]
}

# tools_no_compile <tree> <name>: true, its one line said, where <tree> may not compile <name>: a launcher asks it ahead of its cargo.
# A place that compiles stands in tests/hooks/test-one-build.sh's list, with its reason
tools_no_compile() {
  [ "${TOOLS_WHICH:-own}" = kept ] || return 1
  local own="L7R_GATE_OWN_BUILD=1" at="$TOOLS/good/$2" log=$TOOLS/build.log
  [ "$2" != l7r-guard ] || own="L7R_GUARD_OWN_BUILD=1"
  ! tools_side_paths "$2" || at=$TOOLS/side/$2/$2 log=$TOOLS/side/build.log
  if tools_never "$1"; then own="a builder's tree tries a change of the tool"; else own="$own builds and runs the tree's own"; fi
  echo "${0##*/}: refused - ${1##*/} compiles no $2: it runs develop's kept copy, $at, and none is there (why: $log; mend it on develop, whose next refresh builds it); $own" >&2
}

# tools_good <name>: TOOLS_BIN, the good build's <name>, for a hook's call, whose tree may stand anywhere: `on` names a tree that stands
# and the build is of its develop (463 T147); false where none is. A failed build of develop's changes nothing here: the good one is the last that passed
tools_good() {
  local on
  TOOLS_BIN=
  tools_first "$TOOLS/on"; on=$TOOLS_LINE
  [ -n "$on" ] && [ -e "$on/.git" ] && [ -x "$TOOLS/good/$1" ] || return 1
  tools_first "$TOOLS/good/clone"; [ "$TOOLS_LINE" = "$on" ] && TOOLS_BIN=$TOOLS/good/$1
}

# tools_behind <tree> <name> <subcommand> <stamp dir>: true where <tree>'s HEAD holds a change of the code <name> <subcommand> runs
# (`tools_closure` of its crate) that develop's good build, TOOLS_LINE after, does not: the data there may be newer than its reader. The
# answer is kept by the build and HEAD, so a later call pays one `git rev-parse`
tools_behind() {
  local tree=$1 sha head was= stamp
  tools_first "$TOOLS/good/commit"; sha=$TOOLS_LINE
  [ -n "$sha" ] && head=$(git -C "$tree" rev-parse HEAD 2>/dev/null) && [ "$sha" != "$head" ] || return 1
  tools_crate_of "$2" "$3"; stamp=$4/.tools-behind.${TOOLS_CRATE##*/}${TOOLS_ALSO:+-${TOOLS_ALSO##*/}}
  [ ! -r "$stamp" ] || read -r was < "$stamp"
  case $was in "$sha $head yes") return 0 ;; "$sha $head no") return 1 ;; esac
  was=no; tools_closure "$tree" "$TOOLS_CRATE" $TOOLS_ALSO
  if [ -n "$(git -C "$tree" rev-list -n 1 "$sha..$head" -- "${TOOLS_PATHS[@]}" 2>/dev/null)" ] \
    && ! tools_quiet "$tree" "$TOOLS/good.$sha/compiled" "$sha" "$head" "${TOOLS_PATHS[@]}"; then was=yes; fi
  mkdir -p "$4" 2>/dev/null && printf '%s\n' "$sha $head $was" > "$stamp.$$" 2>/dev/null && mv -f "$stamp.$$" "$stamp"
  [ "$was" = yes ]
}

# tools_builder_tree <tree>: true where <tree> is one that work is done in: a tree under the checkout's `.worktrees/` that has none of
# `l7r_text::builder_pool::ROLES`' names (the coordinator's, the lane's, the correctness tier's, a review's and a page session's have
# them), or, wherever it stands, one on a `task/` branch. WHY NOT THE BRANCH ALONE: a hand-in detaches its tree and a builder resumed
# after a conflict works on there, and a handout whose carried work conflicts is never put on its branch (git makes none over an
# unmerged index), so on 2026-12-23 four trees with builders in them (b1, b2, b6, b9) read as no builder's and built the tools again.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
tools_builder_tree() {
  local at
  tools_common_of "$1"; at=${TOOLS_COMMON%/.git}/.worktrees
  if [ -n "$TOOLS_COMMON" ] && [ "${1%/*}" = "$at" ]; then
    case ${1##*/} in coordinator|land|check|review|tooling|pages|pages[0-9]*) ;; *) return 0 ;; esac
  fi
  case $(git -C "$1" symbolic-ref -q --short HEAD 2>/dev/null) in task/*) return 0 ;; esac
  return 1
}

# tools_own <name> [<word>...]: TOOLS_OWN_IN, the pathspecs of the tool's OWN code for the command <word>...: the crate that runs it
# (`tools_crate_of`), those named for it (`task_brief` for task) and the dispatch; for l7r-guard a named guard's own files, else its crates.
# Tests left out. Every other crate it is built from - core, rust/guard/shared - is one it only builds on.
tools_own() {
  case $1:${2:-} in
    l7r-guard:--only) TOOLS_OWN_IN=("rust/guard/*/guards/${3//-/_}*") ;;
    l7r-guard:messages|l7r-guard:deps|l7r-guard:trace) TOOLS_OWN_IN=(rust/guard/src) ;;  # the suites' runner asks these over any guard
    hamlet:*) TOOLS_OWN_IN=(rust/phases) ;;  # the engines, asked by a suite alone (`suite_kept`)
    l7r-mode-a:*) TOOLS_OWN_IN=(rust/mode_a) ;;
    l7r-embed:*|l7r-browser:*) TOOLS_OWN_IN=("rust/${1#l7r-}") ;;
    l7r-guard:*) TOOLS_OWN_IN=(rust/guard ':(exclude)rust/guard/shared') ;;
    *) tools_crate_of "$1" "${2:-}"; TOOLS_OWN_IN=("$TOOLS_CRATE" "${TOOLS_CRATE}_*" $TOOLS_ALSO)
      [ "$1" = l7r-rust ] || TOOLS_OWN_IN+=(rust/gate/src rust/gate/programs)
      [ "${2:-}" != check ] || TOOLS_OWN_IN+=(rust/gate/crates/process_checks) ;;
  esac
  TOOLS_OWN_IN+=(':(exclude)*tests*' ':(exclude)*.md')
}

# tools_code_edited <tree> <name>: true where <tree> holds work of its own under the code of the tool <name> as a whole, whatever command is
# asked: an uncommitted edit, or a commit on neither staging nor develop. The libraries it is only built from (the gate's core crate,
# rust/guard/shared), tests and `.md` files are none of it. True for the drawing programs, which the tree that runs them builds.
# `typed-gate` is any program L7R_GATE_OWN_BUILD can build, for a hook that sees the setting and not which.
tools_code_edited() {
  local in=()
  case $2 in
    l7r-guard) in=(rust/guard ':(exclude)rust/guard/shared') ;;
    l7r-rust) in=(rust/gate/crates/comments rust/gate/crates/tree rust/gate/crates/rustc rust/gate/crates/rustc_base rust/gate/crates/memory) ;;
    l7r-gate|l7r-gate-*) in=(rust/gate ':(exclude)rust/gate/crates/core') ;;
    l7r-embed|l7r-browser) in=("rust/${2#l7r-}") ;;
    typed-gate) in=(rust/gate rust/embed rust/browser ':(exclude)rust/gate/crates/core') ;;
    *) return 0 ;;
  esac
  tools_own_work "$1" "${in[@]}" ':(exclude)*tests*' ':(exclude)*.md'
}

# tools_spare_build <tree> <name>: true where a build of <name> in <tree> is one no builder is to make: a builder's tree that has not changed
# the tool's code (the GM, 2026-12-25: "Unless we are modifying the code for a tool itself, we do not rebuild the tool in a builder").
# The launchers then take a kept build whatever the call asks, and a build made all the same is counted (`make tool-builds`).
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_spare_build() { tools_builder_tree "$1" && ! tools_code_edited "$1" "$2"; }

# tools_unchanged_why <why no kept build ran>: the `kept_why` of a build `tools_spare_build` names, with the reason its builder gave
# (OWN_BUILD_OK). `make tool-builds` counts one with a reason apart, and the coordinator's watchdog says only one with none.
# PROCESS: TOOL_BUILD_SHARED_BY_CONTENT.unchanged_tool_not_built
tools_unchanged_why() {
  local reason=${OWN_BUILD_OK:-}
  reason=${reason//[[:cntrl:]]/ }
  if [ -n "${reason// /}" ]; then printf '%s (tool unchanged, built for: %s)\n' "$1" "$reason"; else printf '%s (tool unchanged)\n' "$1"; fi
}

# tools_typed_spare <directory> typed-gate|l7r-guard: `tools_spare_build` for the tree <directory> stands in: the hook's question about a
# typed setting (`make-only-hooks`)
tools_typed_spare() {
  local tree
  tree=$(git -C "$1" rev-parse --show-toplevel 2>/dev/null) && [ -n "$tree" ] && tools_spare_build "$tree" "$2"
}

# tools_kept_any <tree> <name> <clone> <word>...: TOOLS_BIN, a kept <name> - l7r-gate (its areas' programs too), l7r-rust or l7r-guard -
# for the command <word>... in a builder's tree, whatever it edited: the kept build nearest HEAD that HEAD holds, else develop's good one.
# WHY (the GM, 2026-12-23: "if we change a shared library that our tools use, then we should not rebuild the tools in the builder ...
# Because if there are bugs, then we will catch them at promotion. ... Unless we are modifying the code for a tool itself, we do not
# rebuild the tool in a builder"): l7r-rust alone was built ten times, 39 minutes, in three hours; in the 92 minutes after it stopped the
# other tools were, 9 times, 48 minutes. The change is tried by its crates' own tests.
# THE ONE CASE THAT BUILDS: a command the kept build does not know (`tools_unknown`), a task's that adds one and calls it.
# What an older copy does miss is a changed rule or a key newly read from the tree; the launcher's line says so under a red.
# PROCESS: HOOK_AND_GUARD_BRANCH.guard_from_develop
tools_kept_any() {
  local tree=$1 name=$2 sha
  tools_builder_tree "$tree" || return 1
  tools_newest "$tree" "$name" "$3" || tools_use "$3" "$name"
  [ -n "$TOOLS_BIN" ] || return 1
  tools_first "${TOOLS_BIN%/*}/commit"; sha=$TOOLS_LINE
  shift 3
  ! tools_unknown "$tree" "$sha" "$name" "$@" || { TOOLS_BIN= TOOLS_BESIDE_WHY="the kept build has no $TOOLS_WORD"; return 1; }
}

# tools_unknown <tree> <sha> <name> <word>...: true where the command, its subcommand or a flag among <word>... is named in the tool's OWN
# code (`tools_own`) as <tree> holds it and not in commit <sha>'s: a build of <sha> would only answer a usage refusal. TOOLS_WORD, that
# word, quoted. A word that neither holds is the caller's mistake, for the kept build to refuse
tools_unknown() {
  local tree=$1 sha=$2 name=$3 w n=0
  shift 3
  tools_own "$name" "$@"
  for w in "$@"; do
    n=$((n + 1))
    case $w in --*) ;; *[!a-z-]*|'') continue ;; *) [ "$n" -le 2 ] || continue ;; esac
    TOOLS_WORD="\"${w%%=*}\""
    git -C "$tree" grep -qF -e "$TOOLS_WORD" "$sha" -- "${TOOLS_OWN_IN[@]}" ':(exclude)*.toml' 2>/dev/null && continue
    git -C "$tree" grep -qF --untracked -e "$TOOLS_WORD" -- "${TOOLS_OWN_IN[@]}" ':(exclude)*.toml' 2>/dev/null && return 0
  done
  return 1
}

# tools_check_tree <tree>: true where <tree> is the correctness tier's, whose HEAD is a promotion's snapshot (the layout's `check` role
# tree; TOOLS_COMMON as `tools_clone_of` read it)
tools_check_tree() { [ -n "${TOOLS_COMMON:-}" ] && [ "$1" = "${TOOLS_COMMON%/.git}/.worktrees/check" ]; }

# tools_beside_kept <tree> <name> <stamp> <own path>...: TOOLS_BIN, the <name> of the kept build `tools_beside` matched before, true while that build
# stands, the tree's HEAD is the one matched and no <own path> is newer than the stamp: one `git rev-parse` and one `find` a call;
# TOOLS_OLDER as `tools_beside` set it (the stamp's third line).
tools_beside_kept() {
  local tree=$1 name=$2 stamp=$3 sha= head=
  shift 3
  TOOLS_BIN= TOOLS_OLDER=
  [ -r "$stamp" ] && { read -r sha; read -r head; read -r TOOLS_OLDER; } < "$stamp"
  [ -n "$sha" ] && [ -x "$TOOLS/good.$sha/$name" ] && [ "$(git -C "$tree" rev-parse HEAD 2>/dev/null)" = "$head" ] \
    && [ -z "$(find "$@" -newer "$stamp" -print -quit 2>/dev/null)" ] || return 1
  TOOLS_BIN=$TOOLS/good.$sha/$name
}

# tools_beside <tree> <name> <stamp> <own path>... -- <built-on path>...: TOOLS_BIN, the kept <name> of the commit a BUILDER'S
# tree stands on, where the tree edited only crates the command builds on (489 T66, T65; ruling `ask:t65-t66-kept-tool-build`,
# 2026-12-19). Its <own path>s - for l7r-rust the rustc, rustc_base, memory, core and tree crates, for a paperwork command `tools_paperwork`'s, and for both
# the workspace's files, the program's own flags and versions - are HEAD's,
# uncommitted and untracked files included; HEAD is a commit of develop or of staging; and a kept build's commit holds HEAD's <own path>s and
# <built-on path>s alike. WHY: 56 builds, 2,871 s and 2,496 s of slot wait in 18.3 h, of a program whose checks compile the edit anyway
# (`docs/records/measurements/2026-12-18/489-t62-tool-builds/results.md`, row E; the paperwork commands row D, 33 builds, 2,879 s). A BUILDER'S TREE
# ALONE (`tools_builder_tree`): every other runs develop's (`tools_which`). l7r-rust's
# stamp is named `.tools-same.*`, so `tools_prune` keeps the build it names; a paperwork command's `.tools-closure.*`, one a crate, pins none.
# AN OLDER DEVELOP BUILD OF THE SAME OWN CODE (499 T78): where no kept build holds HEAD's built-on paths too, the newest kept build of
# a commit HEAD descends from whose <own path>s equal HEAD's runs, and TOOLS_OLDER says so for the launcher's line. WHY: of 29 builds
# of rows D and E left in the day to 2026-12-20T22:29Z, 16 (2,513 s, 1,062 s waiting) stood on a develop commit the shared build had
# skipped, develop having moved on first, and 10 (1,171 s, 857 s) began 64 to 1,272 s before HEAD's own was made
# (`docs/records/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md`). Within the ruling's bound, the own crate judged by
# its own code: the builder's edits of the built-on crates already differ from every kept build, so an older commit's differ only by
# develop's own moves between it and HEAD. Never a newer one's, whose moves HEAD lacks.
# STAGING'S COMMITS COUNT TOO (516 T26): builders' trees are handed out at staging's tip, which develop does not hold, so none of them
# passed the ask for a commit of develop, and `make decide` in a tree that had edited nothing stood in line to build the gate. HEAD holds
# the kept build's commit either way, and the command's own crates are still judged by their own code.
# WHY IT FOUND NONE (499 T84): TOOLS_BESIDE_WHY names the ask that failed - `no task branch` (no builder's tree), `HEAD off develop and staging`, `stamp unwritable`,
# `own paths edited` (HEAD's <own path>s edited, uncommitted or untracked) or `no kept build held HEAD's paths` (none of the kept
# builds standing, pinned or not, holds them: one pruned or never kept) - and the launcher puts it on the build's Phase line as
# `kept_why`, which `make tool-builds` classes by. WHY: 25 of 2026-12-19/20's 33 such builds (D 9, 1,529 s; E 16, 2,063 s) built
# though the build log held a kept build of their HEAD among the newest 8, and no log said which of these asks had failed.
tools_beside() {
  local tree=$1 name=$2 stamp=$3 own=() sha head
  shift 3
  while [ "$1" != -- ]; do own+=("$1"); shift; done
  shift
  TOOLS_BIN= TOOLS_OLDER= TOOLS_BESIDE_WHY="no task branch"
  tools_builder_tree "$tree" || return 1
  TOOLS_BESIDE_WHY="HEAD off develop and staging"
  head=$(git -C "$tree" rev-parse HEAD 2>/dev/null) && { git -C "$tree" merge-base --is-ancestor HEAD refs/heads/develop 2>/dev/null \
    || git -C "$tree" merge-base --is-ancestor HEAD refs/heads/staging 2>/dev/null; } || return 1
  # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
  TOOLS_BESIDE_WHY="stamp unwritable"
  mkdir -p "${stamp%/*}" 2>/dev/null && : > "$stamp.new" 2>/dev/null || return 1
  TOOLS_BESIDE_WHY="own paths edited"
  if tools_unedited "$tree" HEAD "${own[@]}"; then
    TOOLS_BESIDE_WHY="no kept build held HEAD's paths"
    tools_may "$tree" "$name" "$TOOLS/good.$head" "" "${own[@]}" "$@"
    for sha in "${TOOLS_MAY[@]}"; do
      git -C "$tree" diff --quiet "$sha" HEAD -- "${own[@]}" "$@" 2>/dev/null && { tools_beside_take "$sha" "$head"; return 0; }
    done
    tools_may "$tree" "$name" "$TOOLS/good.$head" "" "${own[@]}"
    for sha in "${TOOLS_MAY[@]}"; do
      [ "$sha" != "$head" ] && git -C "$tree" merge-base --is-ancestor "$sha" HEAD 2>/dev/null \
        && tools_quiet "$tree" "$TOOLS/good.$sha/compiled" "$sha" HEAD "${own[@]}" || continue
      TOOLS_OLDER=$head; tools_beside_take "$sha" "$head" "$head"; return 0
    done
  fi
  rm -f "$stamp.new" "$stamp"
  return 1
}

# tools_beside_take <sha> <head> [<older>]: `tools_beside`'s answer - the stamp names the kept build, the HEAD it was matched at and,
# for an older commit's build, that HEAD again
tools_beside_take() {
  printf '%s\n%s\n%s\n' "$1" "$2" "${3:-}" >> "$stamp.new"; mv -f "$stamp.new" "$stamp"
  TOOLS_BIN=$TOOLS/good.$1/$name
}

# tools_paperwork <word>...: TOOLS_OWN, the crates (directories from the tree's root) an l7r-gate command line LIVES IN, where it is one of
# the builder's paperwork commands; false for every other. The ruling names them (489 T65): `make decide`, `plan-delta`, `plan-verdict`,
# `process-refs`, `task-time`, `task-withdraw` and `claims-triage` (`tiers` and `help` run unbuilt already, the Makefile's UNBUILT).
# `plan`'s verbs carry the checks crate too, whose spec lint refuses beside them. Not here, so built as before: a landing's and a
# hand-in's reads of the same crates (`plan push`, `process-idents --delta`), `land` and every other check.
tools_paperwork() {
  local c
  case "${1:-} ${2:-}" in
    "plan decide"|"plan delta"|"plan record"|"plan record-task"|"plan record-blocks"|"plan arbiter-accept") c="plan checks" ;;
    "check process-idents") [ "${3:-}" = --refs ] || return 1; c="checks process_checks" ;;  # its code is the second's (499 T91)
    "measure task-time") c="measure measure_time measure_where" ;;
    "task-withdraw "*) c=task ;;
    "claims --root") [ "${4:-}" = triage ] || return 1; c=claims ;;
    *) return 1 ;;
  esac
  TOOLS_OWN=(); for c in $c; do TOOLS_OWN+=("rust/gate/crates/$c"); done
}

# tools_crate_of <bin> <subcommand>: TOOLS_CRATE, the directory (from the tree's root) of the crate that runs <subcommand> - the
# crate `rust/gate/src/lib.rs`'s `cli` hands it to; `l7r-rust` is the rustc crate's; an unnamed one, the binary's own `rust/gate/src`
# - and TOOLS_ALSO, a crate the arm hands a function of its own besides (477 T74): `plan`'s lint is the checks crate's, `gm-review`'s
# and `close-check`'s missing-claims reader the claims crate's, and the crates an area's program calls that its own does not build on
# (S1819: `reviews` stood here as its one crate, so a tree that edited `review_owed` ran a kept build without the edit, as the same code). tests/hooks/test-l7r-gate.14.sh
# holds this table to the programs' own sources
tools_crate_of() {
  local c
  TOOLS_ALSO=
  if [ "$1" = l7r-rust ]; then TOOLS_CRATE=rust/gate/crates/rustc; return 0; fi
  case $2 in
    plan) TOOLS_ALSO="rust/gate/crates/checks rust/gate/crates/plan_procedure" ;;
    gm-review|close-check) TOOLS_ALSO=rust/gate/crates/claims ;;
    reviews) TOOLS_ALSO="rust/gate/crates/review_owed rust/gate/crates/review_ledger rust/gate/crates/wait_reply" ;;
    lane|lane-step) TOOLS_ALSO=rust/gate/crates/task ;;
    arbiter|push-checks) TOOLS_ALSO=rust/gate/crates/record ;;
  esac
  case $2 in
    check) c=checks ;; plan) c=plan ;; record) c=record ;; registry) c=registry ;; pool) c=pool ;; lane|lane-step) c=lane ;;
    cohort|close-check|make-docs|push-gate|push-checks|open-features) c=cohort ;;
    ci|switches|github-token) c=ci ;;
    measure|preflight|work-budget-bundle|budget-change) c=measure ;;
    arbiter|checks-close) c=arbiter ;;
    reviews|gm-review) c=reviews ;;
    claims|impl-check|tunables|research-backlog) c=claims ;;
    tick|task-*|set-down|phase-read|builder-*|queue|queue-add|own-split|pool-hold|pool-pause|pool-resume) c=task ;;
    land|backup-push) c=land ;;
    page-session|brief-load|coord|research-claims) c=pages ;;
    claim|patch) c=author ;;
    stamp|delta|lock|own-make|state|coverage-exempt) c=tree ;;
    log|escape|json-field|content-ids) c=core ;;
    *) TOOLS_CRATE=rust/gate/src; return 0 ;;
  esac
  TOOLS_CRATE=rust/gate/crates/$c
}

# tools_closure <tree> <crate>...: TOOLS_PATHS, the absolute directories of each <crate> (a directory from the tree's root; one with
# no manifest of its own whose parent has one, `rust/gate/src`, is its parent's package) and of every crate it builds on, read from the `path =` of each
# manifest's `[dependencies]`, `[build-dependencies]` and target tables, transitively (477 T74: a reader change in core, tree or the
# guard's shared crate is the command's too). Dev-dependencies are left out: they are not in the binary. One awk, no cargo: the walk
# costs one process's start (8.5 ms a call, as an empty awk's, 20 calls, 2026-12-07), so `tools_behind` asks it once a build and HEAD.
tools_closure() {
  local tree=$1 c
  shift
  local roots=()
  for c in "$@"; do
    if [ ! -e "$tree/$c/Cargo.toml" ] && [ -e "$tree/${c%/*}/Cargo.toml" ]; then roots+=("${c%/*}"); else roots+=("$c"); fi
  done
  mapfile -t TOOLS_PATHS < <(awk -v root="$tree" '
    function norm(p,   n, a, i, k, o, s) {
      n = split(p, a, "/"); k = 0
      for (i = 1; i <= n; i++) {
        if (a[i] == "" || a[i] == ".") continue
        if (a[i] == "..") { if (k > 0) k--; continue }
        o[++k] = a[i]
      }
      s = ""; for (i = 1; i <= k; i++) s = s "/" o[i]
      return s
    }
    BEGIN {
      for (i = 1; i < ARGC; i++) q[++t] = norm(root "/" ARGV[i])
      while (h < t) {
        d = q[++h]; if (d in seen) continue
        seen[d] = 1; print d; m = d "/Cargo.toml"; dep = 0
        while ((getline l < m) > 0) {
          if (l ~ /^\[/) { dep = (l ~ /^\[(target\..*\.)?(build-)?dependencies(\.[^]]*)?\]/); continue }
          if (dep && match(l, /(^|[ {,])path *= *"[^"]*"/)) {
            p = substr(l, RSTART, RLENGTH); sub(/^.*path *= *"/, "", p); sub(/"$/, "", p); q[++t] = norm(d "/" p)
          }
        }
        close(m)
      }
    }' "${roots[@]}")
}

# tools_command_paths <tree> <bin> <subcommand>: TOOLS_PATHS, every path whose edit can change what <bin> <subcommand> does (489 T64),
# false where a crate among them has no manifest to walk. `tools_crate_of` names the crate the dispatch hands the subcommand to; a
# verdict on a builder's edit must come from the code it judges (451 T41), so the rest the gate runs for it is added here: the dispatch
# itself, the cohort and claims crates (the state rule's close check, handed in on every call), the lane crate for a task, tick or land
# command (`task_verb`, `land_or_hand_in`), and the checks `push-checks` runs. Beside them the workspace's files, and the table of the
# record crate that the guard's base crate compiles in.
tools_command_paths() {
  local tree=$1 d crates=()
  tools_crate_of "$2" "$3"
  crates=("$TOOLS_CRATE" $TOOLS_ALSO)
  if [ "$2" = l7r-gate ]; then
    crates+=(rust/gate/crates/cohort rust/gate/crates/claims)
    case $TOOLS_CRATE in */task|*/land) crates+=(rust/gate/crates/lane) ;; esac
    case $3 in push-*) crates+=(rust/gate/crates/checks) ;; esac
  fi
  tools_closure "$tree" "${crates[@]}"
  for d in "${TOOLS_PATHS[@]}"; do [ -e "$d/Cargo.toml" ] || return 1; done
  [ "$2" = l7r-gate ] && TOOLS_PATHS+=("$tree/rust/gate/src" "$tree/rust/gate/Cargo.toml")
  TOOLS_PATHS+=("$tree/rust/gate/crates/record/src/record/html5_entities.tsv" "$tree/rust/Cargo.toml" "$tree/rust/Cargo.lock" "$tree/.cargo/config.toml")
}

# tools_command_same <tree> <bin> <subcommand> <stamp dir> [kept]: TOOLS_BIN, a kept build's <bin> that holds a BUILDER'S tree's own
# `tools_command_paths` - the same code for this command, whatever other crate the tree edited; `kept` asks the match made before alone.
# WHY (489 T64): the whole of rust/gate and rust/guard was compared, so one edit anywhere rebuilt the tool for every command - 23
# builds, 1,857 s, and 1,024 s of slot wait in 18.3 h with a kept build that held the command's crates, `make decide` 8 of them
# (`docs/records/measurements/2026-12-18/489-t62-tool-builds/results.md`, row B). The stamp is a crate's, named `.tools-closure.*`:
# `tools_prune` pins the builds of `.tools-same.*` alone, and one stamp a command would pin many; a build so removed is looked for again.
tools_command_same() {
  local tree=$1 bin=$2 stamp
  tools_builder_tree "$tree" && tools_command_paths "$tree" "$bin" "$3" || { TOOLS_BIN=; return 1; }
  stamp=$4/.tools-closure.$bin.${TOOLS_CRATE##*/}${TOOLS_ALSO:+-${TOOLS_ALSO##*/}}
  case $3 in push-*) stamp=$stamp-push ;; esac
  if [ -n "${5:-}" ]; then tools_same_kept "$bin" "$stamp" "${TOOLS_PATHS[@]}"
  else tools_same "$tree" "$bin" "$stamp" "${TOOLS_PATHS[@]}"; fi
}

# tools_kept_at <tree> <name> <sha>: TOOLS_BIN, a kept build of <name> whose tool sources are commit <sha>'s: <sha>'s own, else one that
# holds the same files, else the nearest made of a commit before it or after it where the change between them is in no program
# (`tools_quiet`); false where none is, TOOLS_SHA the kept commit nearest <sha> by time, empty with no build kept. For a measurement
# against an older tool, which compiles none
tools_kept_at() {
  local tree=$1 name=$2 sha=$3 own=rust/gate d at when=() ids=() p was= next= list
  TOOLS_BIN= TOOLS_SHA=
  [ "$name" != l7r-guard ] || own=rust/guard
  for d in "$TOOLS"/good.*/; do d=${d%/}; d=${d##*/good.}; tools_kept "$d" && [ -x "$TOOLS/good.$d/$name" ] && when+=("$d"); done
  [ "${#when[@]}" -gt 0 ] || return 1
  # each kept commit by its distance from <sha> in seconds, before it or after; one git process, a commit no longer here left out
  at=$(git -C "$tree" log --no-walk --format=%ct "$sha" 2>/dev/null) || return 1
  list=$(printf '%s\n' "${when[@]}" | git -C "$tree" cat-file --batch-check='%(objectname) %(objecttype)' 2>/dev/null | sed -n 's/ commit$//p' \
    | git -C "$tree" log --no-walk=unsorted --stdin --format='%ct %H' 2>/dev/null \
    | awk -v at="$at" '{ d = $1 - at; print (d < 0 ? -d : d), (d <= 0 ? "before" : "after"), $2 }' | sort -n)
  read -r _ _ TOOLS_SHA <<< "$list"
  d=$TOOLS_SHA; [ -n "$d" ] || return 1
  p=("$own" rust/guard rust/Cargo.toml rust/Cargo.lock .cargo/config.toml)
  mapfile -t when < <(awk '{ print $3 }' <<< "$list")
  mapfile -t ids < <(for d in "$sha" "${when[@]}"; do printf "$d:%s\n" "${p[@]}"; done \
    | git -C "$tree" cat-file --batch-check='%(objectname)' 2>/dev/null | awk '/ missing$/ { $0 = "missing" } { l = l " " $0 } NR % 5 == 0 { print l; l = "" }')
  for at in "${!when[@]}"; do [ "${ids[at + 1]:-}" = "${ids[0]}" ] && { TOOLS_BIN=$TOOLS/good.${when[at]}/$name; return 0; }; done
  was=$(awk '$2 == "before" { print $3; exit }' <<< "$list"); next=$(awk '$2 == "after" { print $3; exit }' <<< "$list")
  for d in $was $next; do
    tools_quiet "$tree" "$TOOLS/good.$d/compiled" "$d" "$sha" "${p[@]}" && { TOOLS_BIN=$TOOLS/good.$d/$name; return 0; }
  done
  return 1
}

# tools_nearest <tree> <name>: TOOLS_SHA, the commit of the kept build of <name> nearest <tree>'s HEAD among those it holds, whenever
# each was made; false where it holds none
tools_nearest() {
  local d kept=()
  for d in "$TOOLS"/good.*/; do d=${d%/}; d=${d##*/good.}; tools_kept "$d" && [ -x "$TOOLS/good.$d/$2" ] && kept+=(-e "$d"); done
  [ "${#kept[@]}" -gt 0 ] || return 1
  # git stops at the first match, which is among the newest: the whole history, 39,000 commits, took most of a call that builds nothing
  TOOLS_SHA=$(git -C "$1" rev-list HEAD 2>/dev/null | grep -m1 -xF "${kept[@]}") || :; [ -n "$TOOLS_SHA" ]
}

# tools_newest <tree> <name> <clone>: TOOLS_BIN, `tools_nearest`'s build while the tools are on for <clone>, for a call that waits for
# no build and makes none (the launcher's `L7R_GATE_AS_BUILT`): the tree's own uncommitted edits, and a commit not built yet, are not in it
tools_newest() {
  tools_first "$TOOLS/on"; [ "$TOOLS_LINE" = "$3" ] && tools_nearest "$1" "$2" || return 1
  TOOLS_BIN=$TOOLS/good.$TOOLS_SHA/$2
}

# `check <clone>`: tools_check from outside a gate call (464 T71) - run right after develop moves, so the
# refresh of develop's new tip starts then (detached, never waited on), not at the next gate call in the clone or runner's query;
# under the account's home, as l7r-gate.sh's own call reads it. Off the staged tiers it does nothing.
if [ "${1:-}" = check ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo
  tools_at "$TOOLS_REAL"
  tools_check "$2"
  exit 0
fi

# `kept-at <tree> <name> <commit>`: the path of the kept build of <name> that holds that commit's tool sources, for a measurement of an
# older tool (`make callgrind`, `make hookbench AGAINST=`); with none, exit 1 and one line that names the nearest there is
if [ "${1:-}" = kept-at ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo; tools_at "$TOOLS_REAL"
  sha=$(git -C "$2" rev-parse --verify --quiet "$4^{commit}") || { echo "l7r-tools: $4 names no commit of $2" >&2; exit 1; }
  tools_kept_at "$2" "$3" "$sha" && { printf '%s\n' "$TOOLS_BIN"; exit 0; }
  if [ -n "$TOOLS_SHA" ]; then near="the nearest kept is ${TOOLS_SHA:0:10} ($(git -C "$2" log -1 --format=%cI "$TOOLS_SHA")): name that commit"; else near="no build is kept in $TOOLS"; fi
  echo "l7r-tools: no kept $3 holds the tool sources of ${sha:0:10}, and none is compiled for a measurement; $near" >&2
  exit 1
fi

# `wait <clone>`: a runner's query's refresh, run apart from the query (`tools_check`'s `ahead`)
if [ "${1:-}" = wait ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  tools_check "$2" wait
  exit 0
fi

# `develop <clone>`, under the lock: the refresh of develop's tip as it stands now, where its build is still owed
if [ "${1:-}" = develop ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  tools_develop "$2"
  tools_develop_owed || exit 0
  set -- refresh "$2" "$TOOLS_WANT"
fi

# `side <clone>`, under `side/lock`: the search and browser programs of develop's tip, where owed - once develop's refresh, which every hook
# needs, has nothing left to build, and again where develop moved meanwhile. With one of the two never kept a call waits for this, so it does
# not wait for the refresh (17 minutes of it under load, 2026-12-24), whose compiler places are its own either way
if [ "${1:-}" = side ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  . "${BASH_SOURCE[0]%/*}/build-slot.sh" && . "${BASH_SOURCE[0]%/*}/tool-store.sh" || exit 1
  # PROCESS: GUESS - a look every two seconds, for as long as any call waits on the refresh
  while tools_develop "$2"; tools_side_any "$2" || exit 0; tools_develop_owed && [ -x "$TOOLS/side/l7r-embed/l7r-embed" ] && [ -x "$TOOLS/side/l7r-browser/l7r-browser" ] && [ "$SECONDS" -lt "${L7R_TOOLS_WAIT_SECS:-1800}" ]; do sleep 2; done
  for sha in 1 2; do
    sha=$TOOLS_WANT; [ -n "$sha" ] || exit 0
    tools_side_build "$2" "$sha" || exit 1
    tools_develop "$2"; [ "$TOOLS_WANT" != "$sha" ] || exit 0
  done
  exit 0
fi

# `refresh <clone> <sha>`, under the lock: after each build develop is read again and its newer tip built (lane-40 f70): a move made
# while this build ran found the lock held (`check`'s `flock -n`) and left; without the look it waited for the next gate call
if [ "${1:-}" = refresh ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  # read before the first build: the folder this copy stands in may be pruned by a later one. A copy that lacks one says nothing of
  # develop, so no failure is stamped
  . "${BASH_SOURCE[0]%/*}/build-slot.sh" && . "${BASH_SOURCE[0]%/*}/tool-store.sh" \
    || { echo "l7r-tools: no refresh by ${BASH_SOURCE[0]}: a library beside it is missing"; exit 1; }
  sha=$3 clone=$2 TOOLS_TO_END=
  while :; do
    ! tools_lane_waits "$sha" || exit 75  # a runner's query is next at the lock (502 T38)
    tools_refresh "$2" "$sha"; rc=$?
    # cut for the lane it ends here; cut by a newer tip, its commit is no more to be waited for and the next build runs to its end
    [ "$rc" -ne 75 ] || [ "$TOOLS_GAVE" != lane ] || exit 75
    if [ "$rc" -eq 75 ]; then TOOLS_TO_END=1; printf '%s\n' "$sha" > "$TOOLS/superseded"; else TOOLS_TO_END=; fi
    tools_develop "$2"
    [ -n "$TOOLS_WANT" ] && [ "$TOOLS_WANT" != "$sha" ] || { tools_side_start "$2"; exit $rc; }
    sha=$TOOLS_WANT
  done
fi
