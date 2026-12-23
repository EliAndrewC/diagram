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
# WHAT IS NOT REDIRECTED: a tree's own TESTS of its tools - `L7R_*_PRINT_FRESH` (but the runners' query, `L7R_GATE_TOOLS=1`),
# `L7R_*_FRESH`, the target and cargo seams - and a builder's, check or lane tree's own make where its tool sources differ from
# every kept good build: a candidate change is tested by the build of the tree it is in, or no tier would ever run it (but a builder's
# l7r-rust, and its paperwork commands, beside an edit of a crate they only build on, 489 T66, T65, `tools_beside`). A builder's command whose own crates and all they
# build on match one runs that build too, whatever else the tree edited (489 T64, `tools_command_same`). A tree whose
# sources match one runs that build (461 T213, `tools_same`): the same program, not built again - hooks-test's print-fresh too,
# which names it as the run's fresh build (461 T215). Under `origin` nothing here acts: the record off, every call as before.
#
# THE LAYOUT, under TOOLS (`L7R_TOOLS_DIR`, a test seam; else <home>/.cache/l7r-tools): `src/` develop's checkout, kept by a
# private index (`src.index`) and `read-tree -u`, so a move rewrites only the files it changes and the incremental build stays warm
# (an archive's fresh times rebuilt every crate); `target/` its cargo target; `good` a link to `good.<sha>/`, the last build that
# passed (`l7r-guard`, `l7r-gate`, `l7r-rust`, each gate binary's `.build.json` naming the commit, `commit`, and `clone` the clone it
# was built from, 463 T147); `failed` the sha whose build did not pass, never retried until develop moves; `on` the clone the tools
# come from, present while its record reads `staged`; `notice` the failed build's one line, said once by the next gate call; `lock`
# one refresh at a time; `build.log`. `staging/` is staging's own checkout, cargo target and lock, and `staging/at` its last look.
#
# STAGING'S TOOLS ARE KEPT TOO (495 T36): while staging holds a tool change develop lacks, a pool tree standing at staging matched no
# kept build and built its own `l7r-gate` at its first judging command - `make decide` 104 builds, 11,222 s, `make process-refs` 51,
# 6,197 s on 2026-12-18 and 19 (the `tool-build` lines of `l7r-events/`, trees that did edit a tool counted in). So the look that
# keeps develop's build also keeps one of staging's tip (`tools_staging`), a `good.<sha>/` like the others, which `tools_same` finds;
# `good` never points at it until develop takes that very commit, and then it is adopted, not built again. ITS OWN CHECKOUT, TARGET
# AND LOCK, so develop's refresh, which the lane's runner waits on, never waits behind it: the price is a second target on the disk
# (develop's is 3.8 GB, 2026-12-19) and one cold build.
# THE LOOK STARTS AS STAGING MOVES (501 T73): `check`, run by the one function that moves the branch (`land_base`'s `tools_look.rs`), and a
# tip that moved while a look ran is looked at when that one ends. WHY: started by the next gate call alone, a new tip's l7r-gate was
# kept a median of 1.9 minutes after the move, 8.5 at the 90th percentile, and 15 of 193 never (docs/process/audits/build-slot.md).
#
# KEEP THE LAST GOOD BUILD: a develop that does not compile, or whose `l7r-guard --self-check` or `l7r-gate --version` fails, is
# stamped `failed` and leaves `good` where it was; with no good build yet every call runs its tree's own build, as before.
#
# A call that uses the tools never waits for their build (462 T573's rule): the gate's own call starts the refresh detached and runs
# the last good build; only the runners' query (`L7R_GATE_TOOLS=1` with `L7R_GATE_PRINT_FRESH=1`, the lane crate's `built::build`)
# waits, since it compares builds.

# what the shared tools are built from, from the tree's root: `l7r-gate.sh`'s SOURCES and GUARD_SRC for `l7r-gate`, the widest of the three
TOOLS_SOURCES=(rust/gate rust/guard rust/Cargo.toml rust/Cargo.lock .cargo/config.toml)

# tools_at <home>: TOOLS, the tools' directory
tools_at() { TOOLS=${L7R_TOOLS_DIR:-$1/.cache/l7r-tools}; }

# THE LAYOUT, READ AS THE RESOLVER READS IT (feature 463 T071, plan D2): every other script asks `l7r-gate.sh layout <name>`, but this
# file IS that command's launcher - `l7r-gate.sh` sources it to choose the binary before any binary runs - so a call from here would
# run the launcher again, here again, without end, and would add a process to every gate call, which reads this with none started.
# So it reads the same files `l7r_base::layout` reads, the same way, and `tests/hooks/test-l7r-gate.4.sh` pins its answers to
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

# tools_check <clone> [wait]: the tools kept in step with the clone's record. Off (not staged, or no develop): an `on` naming this
# clone is removed, and every call is its tree's own again. On: `on` names the clone, and where develop's tip is neither the good
# build's nor the failed one's, the refresh runs - detached (the gate's call goes on with the last good build), or with `wait`
# in the foreground, under the lock, for the runners' query.
tools_check() {
  local clone=$1 lib=${BASH_SOURCE[0]}
  [[ $lib == /* ]] || lib=$PWD/$lib  # run from `/` when detached (`tools_detached`)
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
  tools_staging "$clone"
  # a good build of develop's very tip is the same program whichever clone built it: stamped this clone's, so `tools_use` serves it
  tools_first "$TOOLS/good/commit"
  if [ "$TOOLS_LINE" = "$TOOLS_WANT" ]; then
    tools_first "$TOOLS/good/clone"; [ "$TOOLS_LINE" = "$clone" ] || printf '%s\n' "$clone" > "$TOOLS/good/clone"
    return 0
  fi
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$TOOLS_WANT" ] && return 0
  if [ -n "${2:-}" ]; then
    L7R_TOOLS_DIR="$TOOLS" flock -w "${L7R_TOOLS_WAIT_SECS:-1800}" "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT" >> "$TOOLS/build.log" 2>&1
  else
    L7R_TOOLS_DIR="$TOOLS" tools_detached setsid flock -n "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT" < /dev/null >> "$TOOLS/build.log" 2>&1 &
  fi
  return 0
}

# tools_detached <command>...: <command> run as a build that outlives its caller: from `/` and with its own temporary directory,
# `$TOOLS/tmp`, never the caller's. WHY (499 T29): staging's c76a8b5e1b refresh, started at 2026-12-21T19:47:57Z by a call inside a
# hooks suite, compiled in that suite's working directory and `TMPDIR`; the suite ended and removed both, so rustc stopped on
# "couldn't create a temp dir ... /tmp/l7r-hooks-suite-l7r-gate.sh-p3648486.FHwFO5/rustchwWzuO" (build.log) and sh on `getcwd()`,
# the store logged three `failed`, and `staging/at` stood `failed` for code that compiles, each tree there building its own
tools_detached() {
  mkdir -p "$TOOLS/tmp" 2>/dev/null
  ( cd / && TMPDIR=$TOOLS/tmp exec "$@" )
}

# tools_staging_owed <clone>: TOOLS_REF, staging's tip, and true where no look has settled it: it is not develop's own tip (TOOLS_WANT,
# `tools_develop` first), and `staging/at` - the tip last looked at, then the kept build that holds its tools or `failed` - names
# another tip or a build since removed. Read with no process started: every gate call that keeps the tools asks it.
tools_staging_owed() {
  local tip= kept=
  tools_ref "$1" staging
  [ -n "$TOOLS_REF" ] && [ "$TOOLS_REF" != "$TOOLS_WANT" ] || return 1
  [ -r "$TOOLS/staging/at" ] && { read -r tip; read -r kept; } < "$TOOLS/staging/at"
  [ "$tip" != "$TOOLS_REF" ] && return 0
  [ "$kept" != failed ] && [ ! -d "$TOOLS/good.$kept" ]
}

# tools_staging <clone>: the look at staging's tip where one is owed (`tools_staged`, under staging's lock), detached, and so never on
# the critical slot a caller may hold
tools_staging() {
  local lib=${BASH_SOURCE[0]} dir="$TOOLS/staging"
  [[ $lib == /* ]] || lib=$PWD/$lib  # run from `/` when detached (`tools_detached`)
  tools_staging_owed "$1" || return 0
  mkdir -p "$dir" || return 0
  tools_detached env -u L7R_BUILD_CRITICAL L7R_TOOLS_DIR="$TOOLS" setsid flock -n "$dir/lock" bash "$lib" staging "$1" < /dev/null >> "$TOOLS/build.log" 2>&1 &
  return 0
}

# tools_tip_owed <clone> <tip>: true while no look has settled staging's <tip>: its own build is not kept, and `staging/at` names neither
# it nor a later tip (staging moves only forward)
tools_tip_owed() {
  ! tools_kept "$2" || return 1
  tools_first "$TOOLS/staging/at"
  [ -n "$TOOLS_LINE" ] || return 0
  [ "$TOOLS_LINE" != "$2" ] && ! git -C "$1" merge-base --is-ancestor "$2" "$TOOLS_LINE" 2>/dev/null
}

# tools_unedited <tree> <sha> <path>...: true where the tree's <path>s are commit <sha>'s, uncommitted and untracked files included
tools_unedited() {
  local tree=$1 sha=$2
  shift 2
  git -C "$tree" diff --quiet "$sha" -- "$@" 2>/dev/null && [ -z "$(git -C "$tree" ls-files -o --exclude-standard -- "$@" 2>/dev/null)" ]
}

# tools_develop_owed: true where develop's tip (TOOLS_WANT, `tools_check` first) has no kept build and has not failed to make one
tools_develop_owed() {
  [ -n "$TOOLS_WANT" ] && ! tools_kept "$TOOLS_WANT" || return 1
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" != "$TOOLS_WANT" ]
}

# tools_develop_wait <clone> <tree> <path>...: as `tools_staging_wait`, for a tree whose <path>s are develop's tip's (489 T67): a pool
# tree is handed out there while the refresh `tools_check` started may still be compiling. The lock is asked a second at a time, since
# the refresh holds it on through any newer develop: the tree leaves once its own commit's build is kept. Where the lock comes free with
# the build still owed, the refresh runs here, at develop's tip as it then stands, so an older tip never replaces a newer good build.
tools_develop_wait() {
  local clone=$1 tree=$2 lib=${BASH_SOURCE[0]} end=$((SECONDS + ${L7R_TOOLS_WAIT_SECS:-1800}))
  shift 2
  tools_develop_owed && tools_unedited "$tree" "$TOOLS_WANT" "$@" || return 1
  echo "l7r-gate: waiting for the shared build of develop's tools, ${TOOLS_WANT:0:10}, in place of this tree's own (489 T67)" >&2
  while tools_develop_owed && [ "$SECONDS" -lt "$end" ]; do
    L7R_TOOLS_DIR="$TOOLS" setsid -w flock -E 75 -w 1 "$TOOLS/lock" bash "$lib" develop "$clone" < /dev/null >> "$TOOLS/build.log" 2>&1
    [ $? -eq 75 ] || break
  done
  return 0
}

# tools_staging_wait <clone> <tree> <path>...: a tree that matched no kept build, its <path>s staging's tip's own (it edited no tool),
# waits for staging's shared build where that is still owed, and true once it was looked at: the tree would else build the same program
# at the same time. False, nothing waited on, for any other tree. The lock is asked a second at a time, as `tools_develop_wait` asks
# develop's, since a look holds it on through any newer tip (501 T73): the tree leaves once its own tip is settled.
# A PROMOTION WAITS BEHIND NO OLDER TIP'S BUILD (502 T67): the wait is written for the look to read (`tools_waited`), which builds a marked
# run's tip next and on its mark (`tools_leave`); where an older tip is compiling already, a marked run is false too and builds its own.
tools_staging_wait() {
  local clone=$1 tree=$2 lib=${BASH_SOURCE[0]} tip mark wfd rc=0 end=$((SECONDS + ${L7R_TOOLS_WAIT_SECS:-1800}))
  shift 2
  tools_staging_owed "$clone" && tools_unedited "$tree" "$TOOLS_REF" "$@" || return 1
  echo "l7r-gate: waiting for the shared build of staging's tools, ${TOOLS_REF:0:10}, in place of this tree's own (495 T36)" >&2
  tip=$TOOLS_REF; mkdir -p "$TOOLS/staging" || return 1
  mark=${L7R_BUILD_CRITICAL:-}; mark=${mark//[[:space:]]/}
  # (the descriptor closed in each child: a look left running would else read as this waiter)
  { exec {wfd}<> "$TOOLS/staging/wait${mark:+-critical}"; } 2>/dev/null || return 1
  flock -s "$wfd"; printf '%s\n' "$tip" > "$TOOLS/staging/wait${mark:+-critical}"
  while tools_tip_owed "$clone" "$tip" && [ "$SECONDS" -lt "$end" ]; do
    L7R_TOOLS_DIR="$TOOLS" setsid -w flock -E 75 -w 1 "$TOOLS/staging/lock" bash "$lib" staging "$clone" "$tip" < /dev/null >> "$TOOLS/build.log" 2>&1 {wfd}>&-
    [ $? -eq 75 ] || break
    [ -n "$mark" ] || continue
    tools_first "$TOOLS/staging/compiling"
    if [ -n "$TOOLS_LINE" ] && [ "$TOOLS_LINE" != "$tip" ]; then
      echo "l7r-gate: staging's older ${TOOLS_LINE:0:10} is compiling, so this tree builds its own now (502 T67)" >&2
      rc=1; break
    fi
  done
  exec {wfd}>&-
  # a look this wait ran ended at its tip; one that came meanwhile is a detached look's
  tools_staging "$clone"
  return $rc
}

# tools_waited <file>: true where a `tools_staging_wait` holds <file> (`staging/wait`, or `wait-critical` for a run marked
# `L7R_BUILD_CRITICAL`), TOOLS_LINE the tip it waits for - the last one's, where several do
tools_waited() {
  tools_first "$TOOLS/staging/$1"
  [ -n "$TOOLS_LINE" ] && ! flock -n "$TOOLS/staging/$1" true 2>/dev/null
}

# tools_staging_next <clone> [<sha>]: TOOLS_NEXT, the tip staging's look takes now, empty for none: the one a marked run waits for, else
# staging's own where it is owed. With <sha>, the tip whose build stands in line: that one while anything still waits for it
tools_staging_next() {
  TOOLS_NEXT=
  if tools_waited wait-critical; then
    TOOLS_NEXT=$TOOLS_LINE
    [ "$TOOLS_NEXT" = "${2:-}" ] && return 0
    tools_tip_owed "$1" "$TOOLS_NEXT" && return 0
  fi
  TOOLS_NEXT=${2:-}
  [ -n "$TOOLS_NEXT" ] && tools_waited wait && [ "$TOOLS_LINE" = "$TOOLS_NEXT" ] && return 0
  TOOLS_NEXT=
  tools_staging_owed "$1" && TOOLS_NEXT=$TOOLS_REF
  return 0
}

# tools_leave: `build_slot_take`'s BUILD_SLOT_LEAVE for staging's build, asked at each look while it stands in line (502 T67), in
# tools_build's names: `moved` where another tip is the one to build now, `marked` where a marked run came to wait for this one, which
# then asks for its place again as a critical build. WHY: staging's 4b99e5a2ac stood 1,140 s in line for a common token from
# 2026-12-22T22:26:21Z, holding staging's lock, and a promotion, marked, stood over 10 minutes behind it with the reserved tokens unasked
tools_leave() {
  tools_staging_next "$clone" "$sha"
  if [ -n "$TOOLS_NEXT" ] && [ "$TOOLS_NEXT" != "$sha" ]; then BUILD_SLOT_OUT=moved; return 0; fi
  [ -z "$critical" ] && tools_waited wait-critical && BUILD_SLOT_OUT=marked
}

# tools_use <clone> <name>: TOOLS_BIN, the good build's binary <name> where the tools are on for that clone and the good build is one
# of that clone's develop (its `clone` stamp); empty otherwise. WHY THE STAMP (463 T147): `on` taken at the layout cutover while `good`
# was a build from before it put every session on a tool that did not know the new layout (`make file-staged` refused 'a linked
# tree, not the clone'); until a build of the new clone's develop passes, each tree runs its own. `l7r-guard.sh`'s hook reads the same.
tools_use() {
  TOOLS_BIN=
  tools_first "$TOOLS/on"
  [ -n "$TOOLS_LINE" ] && [ "$TOOLS_LINE" = "$1" ] && [ -x "$TOOLS/good/$2" ] || return 0
  tools_first "$TOOLS/good/clone"; [ "$TOOLS_LINE" = "$1" ] && TOOLS_BIN=$TOOLS/good/$2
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
# (15-18 and 15-17 ms, 1,560 tracked files, 2026-11-29), paid only where the tree's own build is stale - where it would else build;
# a match is kept in <stamp> (the sha), so a later call pays one `find -newer` of the paths (about 11 ms) while nothing moved.
tools_same() {
  local tree=$1 name=$2 stamp=$3 d sha tried=
  shift 3
  tools_same_kept "$name" "$stamp" "$@" && return 0
  tools_first "$TOOLS/on"; [ -n "$TOOLS_LINE" ] || return 1
  # the good build first, then the kept ones newest first: the newest of builds alike in these sources answers
  while IFS= read -r d; do
    d=${d%/}; [ -x "$d/$name" ] || continue
    tools_first "$d/commit"; sha=$TOOLS_LINE
    [ -n "$sha" ] && [ -d "$TOOLS/good.$sha" ] || continue
    case " $tried " in *" $sha "*) continue ;; esac; tried="$tried $sha"
    # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
    mkdir -p "${stamp%/*}" 2>/dev/null && : > "$stamp.new" 2>/dev/null || return 1
    if git -C "$tree" diff --quiet "$sha" -- "$@" 2>/dev/null \
      && [ -z "$(git -C "$tree" ls-files -o --exclude-standard -- "$@" 2>/dev/null)" ]; then
      printf '%s\n' "$sha" >> "$stamp.new"; mv -f "$stamp.new" "$stamp"
      TOOLS_BIN=$TOOLS/good.$sha/$name; return 0
    fi
  done < <(printf '%s\n' "$TOOLS/good"; ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  rm -f "$stamp.new" "$stamp"
  return 1
}

# tools_builder_tree <tree>: true where <tree> stands on a `task/` branch, as a handout leaves a builder's; the check, lane, review and
# coordinator trees stand detached
tools_builder_tree() { case $(git -C "$1" symbolic-ref -q --short HEAD 2>/dev/null) in task/*) return 0 ;; esac; return 1; }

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

# tools_beside <tree> <name> <stamp> <own path>... -- <built-on path>...: TOOLS_BIN, the kept <name> of the develop commit a BUILDER'S
# tree stands on, where the tree edited only crates the command builds on (489 T66, T65; ruling `ask:t65-t66-kept-tool-build`,
# 2026-12-19). Its <own path>s - for l7r-rust the rustc, core and tree crates, for a paperwork command `tools_paperwork`'s, and for both
# the workspace's files, the program's own flags and versions - are HEAD's,
# uncommitted and untracked files included; HEAD is a commit of develop; and a kept build's commit holds HEAD's <own path>s and
# <built-on path>s alike. WHY: 56 builds, 2,871 s and 2,496 s of slot wait in 18.3 h, of a program whose checks compile the edit anyway
# (`docs/records/measurements/2026-12-18/489-t62-tool-builds/results.md`, row E; the paperwork commands row D, 33 builds, 2,879 s). A BUILDER'S TREE ALONE, read from its `task/` branch:
# the check and lane trees stand detached, so what promotes or lands a hand-in is judged by the build of the tree that holds it. l7r-rust's
# stamp is named `.tools-same.*`, so `tools_prune` keeps the build it names; a paperwork command's `.tools-closure.*`, one a crate, pins none.
# AN OLDER DEVELOP BUILD OF THE SAME OWN CODE (499 T78): where no kept build holds HEAD's built-on paths too, the newest kept build of
# a commit HEAD descends from whose <own path>s equal HEAD's runs, and TOOLS_OLDER says so for the launcher's line. WHY: of 29 builds
# of rows D and E left in the day to 2026-12-20T22:29Z, 16 (2,513 s, 1,062 s waiting) stood on a develop commit the shared build had
# skipped, develop having moved on first, and 10 (1,171 s, 857 s) began 64 to 1,272 s before HEAD's own was made
# (`docs/records/measurements/2026-12-20/497-t17-kept-tool-build-day/results.md`). Within the ruling's bound, the own crate judged by
# its own code: the builder's edits of the built-on crates already differ from every kept build, so an older commit's differ only by
# develop's own moves between it and HEAD. Never a newer develop's, whose moves HEAD lacks, and never staging's.
# WHY IT FOUND NONE (499 T84): TOOLS_BESIDE_WHY names the ask that failed - `no task branch`, `HEAD off develop`, `stamp unwritable`,
# `own paths edited` (HEAD's <own path>s edited, uncommitted or untracked) or `no kept build held HEAD's paths` (none of the kept
# builds standing, pinned or not, holds them: one pruned or never kept) - and the launcher puts it on the build's Phase line as
# `kept_why`, which `make tool-builds` classes by. WHY: 25 of 2026-12-19/20's 33 such builds (D 9, 1,529 s; E 16, 2,063 s) built
# though the build log held a kept build of their HEAD among the newest 8, and no log said which of these asks had failed.
tools_beside() {
  local tree=$1 name=$2 stamp=$3 own=() d sha head kept=()
  shift 3
  while [ "$1" != -- ]; do own+=("$1"); shift; done
  shift
  TOOLS_BIN= TOOLS_OLDER= TOOLS_BESIDE_WHY="no task branch"
  tools_builder_tree "$tree" || return 1
  TOOLS_BESIDE_WHY="HEAD off develop"
  head=$(git -C "$tree" rev-parse HEAD 2>/dev/null) && git -C "$tree" merge-base --is-ancestor HEAD refs/heads/develop 2>/dev/null || return 1
  # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
  TOOLS_BESIDE_WHY="stamp unwritable"
  mkdir -p "${stamp%/*}" 2>/dev/null && : > "$stamp.new" 2>/dev/null || return 1
  TOOLS_BESIDE_WHY="own paths edited"
  if tools_unedited "$tree" HEAD "${own[@]}"; then
    TOOLS_BESIDE_WHY="no kept build held HEAD's paths"
    while IFS= read -r d; do
      tools_first "${d%/}/commit"; sha=$TOOLS_LINE
      [ -n "$sha" ] && [ -x "$TOOLS/good.$sha/$name" ] || continue
      kept+=("$sha")
      git -C "$tree" diff --quiet "$sha" HEAD -- "${own[@]}" "$@" 2>/dev/null && { tools_beside_take "$sha" "$head"; return 0; }
    done < <(printf '%s\n' "$TOOLS/good.$head"; ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
    for sha in "${kept[@]}"; do
      [ "$sha" != "$head" ] && git -C "$tree" merge-base --is-ancestor "$sha" HEAD 2>/dev/null \
        && git -C "$tree" diff --quiet "$sha" HEAD -- "${own[@]}" 2>/dev/null || continue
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
    "measure task-time") c="measure measure_time" ;;
    "task-withdraw "*) c=task ;;
    "claims --root") [ "${4:-}" = triage ] || return 1; c=claims ;;
    *) return 1 ;;
  esac
  TOOLS_OWN=(); for c in $c; do TOOLS_OWN+=("rust/gate/crates/$c"); done
}

# tools_crate_of <bin> <subcommand>: TOOLS_CRATE, the directory (from the tree's root) of the crate that runs <subcommand> - the
# crate `rust/gate/src/lib.rs`'s `cli` hands it to; `l7r-rust` is the rustc crate's; an unnamed one, the binary's own `rust/gate/src`
# - and TOOLS_ALSO, a crate the arm hands a function of its own besides (477 T74): `plan`'s lint is the checks crate's, `gm-review`'s
# and `close-check`'s missing-claims reader the claims crate's
tools_crate_of() {
  local c
  TOOLS_ALSO=
  if [ "$1" = l7r-rust ]; then TOOLS_CRATE=rust/gate/crates/rustc; return 0; fi
  case $2 in
    plan|gm-review|close-check) TOOLS_ALSO=rust/gate/crates/checks; [ "$2" = plan ] || TOOLS_ALSO=rust/gate/crates/claims ;;
  esac
  case $2 in
    check) c=checks ;; plan) c=plan ;; record) c=record ;; registry) c=registry ;; pool) c=pool ;; lane|lane-step) c=lane ;;
    cohort|close-check|make-docs|push-gate|push-checks|open-features) c=cohort ;;
    ci|switches|github-token) c=ci ;;
    measure|preflight|work-budget-bundle|budget-change) c=measure ;;
    arbiter|checks-close) c=arbiter ;;
    reviews|gm-review) c=reviews ;;
    claims|impl-check|tunables|research-backlog) c=claims ;;
    tick|task-*|set-down|phase-read|builder-*|queue|queue-add|closing-split|own-split|pool-hold|pool-pause|pool-resume) c=task ;;
    land|backup-push) c=land ;;
    page-session|brief-load|coord|research-claims) c=pages ;;
    claim|trial-start|trial-review|patch) c=author ;;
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
# costs one process's start (8.5 ms a call, as an empty awk's, 20 calls, 2026-12-07), so `tools_home_crates` keeps it off a kept match.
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

# tools_home_crates <tree> <stamp> <crate>...: `tools_home_same` over the <crate>s' closure (`tools_closure`); a match kept in <stamp>
# keeps the closure too, so a later call reads it there and pays only the `find -newer` of its directories (a manifest's new
# dependency is an edit inside one of them, which sends the call to the walk again).
tools_home_crates() {
  local tree=$1 stamp=$2 sha
  shift 2
  tools_first "$TOOLS/good/commit"; sha=$TOOLS_LINE
  if [ -n "$sha" ] && [ -r "$stamp" ]; then
    mapfile -t TOOLS_PATHS < "$stamp"
    if [ "${TOOLS_PATHS[0]}" = "$sha" ] && [ "${#TOOLS_PATHS[@]}" -gt 1 ]; then
      TOOLS_PATHS=("${TOOLS_PATHS[@]:1}")
      [ -z "$(find "${TOOLS_PATHS[@]}" -newer "$stamp" -print -quit 2>/dev/null)" ] && return 0
    fi
  fi
  tools_closure "$tree" "$@"
  tools_home_same "$tree" "$stamp" "${TOOLS_PATHS[@]}"
}

# tools_home_same <tree> <stamp> <path>...: true where the good build's commit holds the tree's own <path>s, uncommitted and untracked
# files included (477 T72: the switch home runs develop's build, so a command whose crate its checkout changed - staging's reader with
# staging's data - is judged by the tree's own build; on 2026-12-07 `check process-idents` there printed 8 false problems, 479 T30).
# A match is kept in <stamp> (the good build's sha, then the <path>s): a later call pays one `find -newer` of the paths while neither moved.
tools_home_same() {
  local tree=$1 stamp=$2
  shift 2
  tools_first "$TOOLS/good/commit"
  tools_same_at "$tree" "$stamp" "$TOOLS_LINE" "$@"
}

# tools_same_at <tree> <stamp> <sha> <path>...: true where commit <sha> holds the tree's own <path>s, uncommitted and untracked files
# included; a match kept in <stamp> as `tools_home_same` keeps it.
tools_same_at() {
  local tree=$1 stamp=$2 sha=$3
  shift 3
  [ -n "$sha" ] || return 1
  tools_first "$stamp"
  [ "$TOOLS_LINE" = "$sha" ] && [ -z "$(find "$@" -newer "$stamp" -print -quit 2>/dev/null)" ] && return 0
  # the stamp's time is taken BEFORE the compare, so an edit made during it is newer than the stamp
  mkdir -p "${stamp%/*}" 2>/dev/null && : > "$stamp.new" 2>/dev/null
  if git -C "$tree" diff --quiet "$sha" -- "$@" 2>/dev/null \
    && [ -z "$(git -C "$tree" ls-files -o --exclude-standard -- "$@" 2>/dev/null)" ]; then
    [ -e "$stamp.new" ] && printf '%s\n' "$sha" "$@" >> "$stamp.new" && mv -f "$stamp.new" "$stamp"
    return 0
  fi
  rm -f "$stamp.new" "$stamp"
  return 1
}

# tools_own_same <bin> <tree> <stamp> <path>...: true where the tree's own build <bin> was built from a commit that holds the tree's
# <path>s (`tools_same_at`), no tool source uncommitted at its build (its `.build.json`'s `dirty` empty, 451 T197). THE SWITCH HOME'S
# OWN BUILD STANDS WHILE THE COMMAND'S CLOSURE DOES (477 T353): every staging move that touched any tool source made the coordinator's
# next command rebuild its whole l7r-gate, though the command's closure had not moved - 4 of the 10 such moves on 2026-12-10 touched
# only the lane crate or rust/guard/src, outside every closure but lane's, and the coordinator's builds that day took 66 to 90 s, one
# behind a 131 s slot wait (the event log's tool-build and slot-wait lines). The closure is T74's, judged as T72 judges develop's build.
tools_own_same() {
  local bin=$1 json sha
  shift
  [ -x "$bin" ] && [ -r "$bin.build.json" ] || return 1
  json=$(< "$bin.build.json")
  case $json in '{"commit": "'*'", "dirty": {}}') ;; *) return 1 ;; esac
  sha=${json#'{"commit": "'}; sha=${sha%%\"*}
  tools_same_at "$1" "$2" "$sha" "${@:3}"
}

# tools_older_key <word>...: TOOLS_KEY, the words that name an l7r-gate command an OLDER build may answer in the coordinator's tree (497
# T30): it files, briefs, reports or coordinates, and gives no verdict on the tree's code or records. `find` (498 T02) is one: it reads
# the tree or a revision, prints where a feature or task stands and writes nothing. False for every other:
# - a command that gives a verdict, or the key one is kept by (check, plan, claims, impl-check, record, registry, reviews, gm-review, arbiter,
#   ci, cohort, preflight, the push and close checks, pool, stamp, delta, content-ids, coverage-exempt, diff-run, work-budget-bundle and
#   `measure`'s judging verbs): it comes from the code it judges (451 T41, 477 T72);
# - a landing or a hand-in, and what writes a record the checks compare (make-docs, claim, patch, budget-change, tunables, research-backlog,
#   the trials): a changed writer's is its own (497 T20);
# - `lane watchdog` itself, which would run on for hours on the older code;
# - a command not named here, new since: an older build may not hold it (`test-l7r-gate.10.sh` holds each of the dispatch to one list).
tools_older_key() {
  TOOLS_KEY=
  case "${1:-} ${2:-}" in
    "builder-done "*) return 1 ;;
    "lane watchdog") case ${3:-} in report|stop) TOOLS_KEY="lane watchdog" ;; *) return 1 ;; esac ;;
    "land --file-staged") TOOLS_KEY=$2 ;;
    "measure figures"|"measure ratchet"|"measure gatecost"|"measure audit"|"measure docs-audit"|"measure maps-moved"|"measure spec"|"measure work-budget"*) return 1 ;;
    "lane "*|"measure "*|"state "*|"log "*) TOOLS_KEY="$1${2:+ $2}" ;;
    tick\ *|task-*|set-down\ *|phase-read\ *|builder-*|queue\ *|queue-add\ *|closing-split\ *|own-split\ *|pool-hold\ *|pool-pause\ *|pool-resume\ *|pool-run\ *|prioritize\ *|paperwork-*) TOOLS_KEY=$1 ;;
    switches\ *|github-token\ *|lock\ *|own-make\ *|escape\ *|json-field\ *|backup-push\ *|open-features\ *|layout\ *|find\ *) TOOLS_KEY=$1 ;;
    page-session\ *|brief-load\ *|coord\ *|research-claims\ *) TOOLS_KEY=$1 ;;
    *) return 1 ;;
  esac
}

# tools_older <tree> <name> <word>...: TOOLS_BIN, the newest kept build of <name> whose commit the COORDINATOR'S tree holds, for a
# command that need not wait for its tree's own code (497 T30); false where the older tool could be wrong, and the tree builds as before.
# WHY: no tool is edited there, yet each staging move it takes rebuilt `l7r-gate` in front of the next command - 392 builds, 29,796 s
# in the 7 days to 2026-12-20T01:35Z, `make builder-brief` 74 (5,091 s, at most 598) and `make file-staged` 49 (4,766 s, at most 620).
# THE CASES THAT BUILD:
# - a command `tools_older_key` leaves out, each kind there with its reason (develop's reader printed 8 false problems over staging's, 477 T72);
# - a tool file uncommitted or untracked, or a tool commit that neither staging nor develop holds;
# - the tree's tools staging's or develop's tip's, whose shared build failed: the tree's own says why;
# - a command word or flag the older build's dispatch and crate do not name, or a Makefile line calling the command that differs;
# - a filing where the writer of the idents' `refs.json` differs from the older build's.
# TOOLS_MAKING is empty where a shared build of the tree's tools is being made already (`tools_check` first), else 1: the caller starts one.
tools_older() {
  local tree=$1 name=$2 key d w sha all tips=() pats=() kept=() calls
  shift 2
  TOOLS_BIN= TOOLS_MAKING=1
  [ "$name" = l7r-gate ] || return 1
  tools_older_key "$@" || return 1
  key=$TOOLS_KEY; tools_crate_of "$name" "$1"
  tools_unedited "$tree" HEAD "${TOOLS_SOURCES[@]}" || return 1
  for w in staging develop; do
    tools_ref "$tree" "$w"; [ -n "$TOOLS_REF" ] || continue
    tips+=("^$TOOLS_REF")
    git -C "$tree" diff --quiet "$TOOLS_REF" HEAD -- "${TOOLS_SOURCES[@]}" 2>/dev/null || continue
    TOOLS_MAKING=
    if [ "$w" = develop ]; then tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" != "$TOOLS_REF" ] || return 1
    elif [ -r "$TOOLS/staging/at" ]; then
      { read -r sha; read -r d; } < "$TOOLS/staging/at"
      [ "$sha $d" != "$TOOLS_REF failed" ] || return 1
    fi
  done
  [ "${#tips[@]}" -gt 0 ] && sha=$(git -C "$tree" rev-list -1 HEAD "${tips[@]}" -- "${TOOLS_SOURCES[@]}" 2>/dev/null) && [ -z "$sha" ] || return 1
  for d in "$TOOLS"/good.*/; do d=${d%/}; d=${d##*/good.}; tools_kept "$d" && [ -x "$TOOLS/good.$d/$name" ] && kept+=(-e "$d"); done
  [ "${#kept[@]}" -gt 0 ] || return 1
  # newest first by commit: the kept build nearest the tree, whenever it was made
  all=$(git -C "$tree" rev-list HEAD 2>/dev/null); sha=$(grep -m1 -xF "${kept[@]}" <<< "$all"); [ -n "$sha" ] || return 1
  # the command words in its own crate and the dispatch; a flag anywhere in the gate, a verb's reader often being a crate beside it
  pats=("\"$1\""); case $key in "$1 "*) pats+=("\"$2\"") ;; esac; shift
  for w in "${pats[@]}"; do git -C "$tree" grep -qF -e "$w" "$sha" -- rust/gate/src "$TOOLS_CRATE" 2>/dev/null || return 1; done
  for w in "$@"; do case $w in --*) git -C "$tree" grep -qF -e "\"${w%%=*}" "$sha" -- rust/gate 2>/dev/null || return 1 ;; esac; done
  calls="(\" |LAND_RUN\\) |^)$key([ :\"]|\$)"
  [ "$(git -C "$tree" show "$sha:Makefile" 2>/dev/null | grep -E -e "$calls" | grep -vF "## [")" = "$(grep -E -e "$calls" "$tree/Makefile" 2>/dev/null | grep -vF "## [")" ] || return 1
  if [ "$key" = --file-staged ]; then
    git -C "$tree" diff --quiet "$sha" HEAD -- rust/gate/crates/process_checks/src/checks/process_idents.rs \
      rust/gate/crates/process_checks/src/checks/process_idents rust/gate/crates/land_filing/src/process_refs.rs 2>/dev/null || return 1
  fi
  TOOLS_BIN=$TOOLS/good.$sha/$name
}

# tools_cargo: TOOLS_CARGO, the cargo the refresh runs, and TOOLS_REAL, the account's home - resolved as l7r-gate.sh resolves its
# own (464 T105): the seam `L7R_TOOLS_CARGO`, else the account's ~/.cargo/bin/cargo, else PATH's. The account's home is the passwd
# entry's (`L7R_TOOLS_HOME`, a test seam), never $HOME: a refresh started from a process with another HOME and no ~/.cargo/bin on
# PATH ran PATH's `cargo` and failed ('env: cargo: No such file or directory', exit 127, build.log 2026-11-30T04:27:02Z), so the
# tools stayed behind develop
tools_cargo() {
  local _ _u home=
  TOOLS_REAL=${L7R_TOOLS_HOME:-}
  if [ -z "$TOOLS_REAL" ]; then
    while IFS=: read -r _ _ _u _ _ home _; do [ "$_u" = "$UID" ] && { TOOLS_REAL=$home; break; }; done < /etc/passwd
    [ -n "$TOOLS_REAL" ] || TOOLS_REAL=$(getent passwd "$UID" | cut -d: -f6)
  fi
  TOOLS_CARGO=${L7R_TOOLS_CARGO:-}
  [ -n "$TOOLS_CARGO" ] || { [ -x "$TOOLS_REAL/.cargo/bin/cargo" ] && TOOLS_CARGO="$TOOLS_REAL/.cargo/bin/cargo" || TOOLS_CARGO=cargo; }
  return 0
}

# tools_kept <sha>: true where <sha>'s kept build stands whole (`clone` is written last)
tools_kept() { [ -x "$TOOLS/good.$1/l7r-rust" ] && [ -e "$TOOLS/good.$1/clone" ]; }

# tools_passes <directory>: the guard and the gate there run; TOOLS_WHY says which does not
tools_passes() {
  if ! "$1/l7r-guard" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-guard --self-check"
  elif ! "$1/l7r-gate" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-gate --version"
  fi
}

# tools_slot: the slot for the build of STORE_MINE, `tool_store_turn`'s <take>, in tools_build's names
# A BUILD SLOT AND A PHASE LINE (feature 461 T207, `build-slot.sh`): the refresh was the largest build no slot bounded once T62
# landed (T207's census); it takes a wide slot, and is booked as `tool-build` named `l7r-tools` - a test's
# fake cargo takes the machine's slots only where it names its own directory
# ON THE RESERVED TOKENS (477 T689, T707): the lane's runner waits on this build under the tools lock (6+ minutes at ~03:31Z
# 2026-12-17, three hand-ins waiting, compiling at a wide slot's -j 3), so develop's joins the token pool as a critical run does
# AND IN THE CRITICAL SLOT (497 T11): `critical` takes it too, or the refresh waits in line with every builder; staging's build,
# passes none and takes it only while a marked run waits for it (`tools_waited`, 502 T67), asked again at each look in line
tools_slot() {
  local BUILD_SLOT_LEAVE=
  if [ "$branch" = staging ]; then
    BUILD_SLOT_LEAVE=tools_leave
    # PROCESS: NONE - the critical path's own word, no setting
    if tools_waited wait-critical; then critical=1; fi
  fi
  if [ -z "$BUILD_SLOT_REAL${L7R_BUILD_SLOT_DIR:-}" ]; then BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; return 0; fi
  # a move that touched no source of the three has nothing to compile: no slot (489 T47), told against this directory's own last build
  HOME=$TOOLS_REAL build_slot_tell "$tgt/tool/.refresh-began" "$src" "" "$tgt"/tool/{l7r-guard,l7r-gate,l7r-rust}
  L7R_TOOL_BUILD_SLOT=${BUILD_SLOT_TOLD:-${L7R_TOOL_BUILD_SLOT:-}} HOME=$TOOLS_REAL build_slot_take "l7r-tools (pid $$): cargo build --profile tool of $branch's ${sha:0:10}" "" "$clone" l7r-tools tool-build "" "$critical"
}

# tools_compile: STORE_MINE built in <tgt>, checked and each kept in the store; false, and TOOLS_WHY says why, where one is not
tools_compile() {
  local gate=${L7R_TOOL_PHASE_GATE:-} t0 rc b crates=() owner
  for b in "${STORE_MINE[@]}"; do
    case $b in l7r-guard) crates+=(-p l7r_guard) ;; l7r-gate) crates+=(-p l7r_gate) ;; l7r-rust) crates+=(-p l7r_gate_rustc) ;; esac
  done
  t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
  build_slot_began "$tgt/tool/.refresh-began"
  # the gate's build environment (l7r-gate.sh's `plain`, 451 T247): no coverage flag or wrapper a caller's cover run set reaches it
  ( cd "$src" && env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTDOCFLAGS -u CARGO_ENCODED_RUSTDOCFLAGS \
    -u RUSTC_WORKSPACE_WRAPPER -u RUSTC_WRAPPER -u LLVM_PROFILE_FILE -u CARGO_LLVM_COV -u CARGO_LLVM_COV_SHOW_ENV \
    -u CARGO_LLVM_COV_TARGET_DIR -u CARGO_LLVM_COV_BUILD_DIR RUSTUP_HOME="${RUSTUP_HOME:-$TOOLS_REAL/.rustup}" \
    CARGO_HOME="${CARGO_HOME:-$TOOLS_REAL/.cargo}" CARGO_TARGET_DIR="$tgt" \
    "$cargo" build --profile tool --quiet --manifest-path "$src/rust/Cargo.toml" "${crates[@]}" ) 9>&-
  rc=$?
  build_slot_ended "$tgt/tool/.refresh-began" "$rc"
  # the stamp speaks for all three: after a build of some, the next is told wide
  [ "${#STORE_MINE[@]}" -eq 3 ] || rm -f "$tgt/tool/.refresh-began"
  build_slot_drop
  if [ -z "$gate" ] && [ -n "$BUILD_SLOT_REAL" ]; then gate=$tgt/tool/l7r-gate; [ -x "$gate" ] || gate=$TOOLS/good/l7r-gate; fi
  # ONE OWNER (470 T74): the refresh is 464 T62's shared build, filed there - by the mirror clone's fallback (its feature.json) its
  # lines sat in 9 features' logs on 2026-12-02 (358: 95, 464: 252, 471: 109, 474: 34, 475: 28, ...), so a one-feature census missed
  # dc7abca978's and `make task-time F=` booked it to whatever feature started last. `L7R_TOOLS_OWNER` ("<feature> <task>") moves it
  owner=(${L7R_TOOLS_OWNER:-464 T62})
  build_slot_phase "$gate" "$clone" "$t0" "$rc" l7r-tools "${owner[0]:-}" "${owner[1]:-}"
  if [ "$rc" -ne 0 ]; then TOOLS_WHY="did not build (cargo exit $rc; $TOOLS/build.log)"
  else
    for b in "${STORE_MINE[@]}"; do
      if [ ! -x "$tgt/tool/$b" ]; then TOOLS_WHY="built no $b"
      elif [ "$b" = l7r-guard ] && ! "$tgt/tool/$b" --self-check < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-guard --self-check"
      elif [ "$b" = l7r-gate ] && ! "$tgt/tool/$b" --version < /dev/null > /dev/null 9>&-; then TOOLS_WHY="failed l7r-gate --version"
      else tool_store_put "$b"; fi
      [ -z "$TOOLS_WHY" ] || break
    done
  fi
  [ -z "$TOOLS_WHY" ] || { tool_store_fail "$TOOLS_WHY"; return 1; }
}

# tools_build <clone> <sha> <branch> <dir> [critical]: <branch>'s <sha> checked out into <dir>/src, built in <dir>/target, checked and
# kept as `good.<sha>`; TOOLS_WHY says why not, empty where it is kept. Run under the branch's lock.
tools_build() {
  local clone=$1 sha=$2 branch=$3 dir=$4 critical=${5:-} src="$4/src" tgt="$4/target" cargo b at new="$TOOLS/new.$3"
  TOOLS_WHY=
  tools_cargo; cargo=$TOOLS_CARGO
  echo "l7r-tools: building $branch's ${sha:0:10} from $clone ($(date -u +%FT%TZ)) with cargo $cargo"
  mkdir -p "$src"
  if ! GIT_INDEX_FILE="$dir/src.index" git -C "$clone" --work-tree="$src" read-tree --reset -u "$sha"; then
    TOOLS_WHY="could not be checked out"
  elif ! . "${BASH_SOURCE[0]%/*}/build-slot.sh" || ! . "${BASH_SOURCE[0]%/*}/tool-store.sh"; then
    TOOLS_WHY="could not be built: a library beside ${BASH_SOURCE[0]} is missing"  # never the loop below with its turn undefined
  else
    build_slot_cargo "$cargo"
    # EACH OF THE THREE ASKED OF THE STORE FIRST (497 T90, `tool-store.sh`): the ones some tree built from the same code are copied, one
    # compiling elsewhere is waited for, and cargo builds what is left
    STORE_PLAIN=1  # PROCESS: NONE - `tools_compile` clears the compiler flags itself
    tool_store_open "$src" "$tgt/tool" l7r-guard l7r-gate l7r-rust
    until tool_store_turn tools_slot; do
      [ "${BUILD_SLOT_OUT:-}" != moved ] || { TOOLS_WHY=moved; break; }
      # which tip compiles, for a marked run's wait (`tools_staging_wait`); in line, none does
      [ "$branch" != staging ] || printf '%s\n' "$sha" > "$dir/compiling"
      tools_compile || break
    done
    [ "$branch" != staging ] || rm -f "$dir/compiling"
  fi
  # from the store, or the target this call built in; checked where they are to be kept
  [ -n "$TOOLS_WHY" ] || { rm -rf "$new" && mkdir -p "$new"; } || TOOLS_WHY="could not be kept"
  for b in l7r-guard l7r-gate l7r-rust; do
    [ -z "$TOOLS_WHY" ] || break
    at=$tgt/tool/$b
    [ -n "${STORE_DONE[$b]:-}" ] || { tool_store_at "$b"; at=$STORE_AT/$b; touch "$STORE_AT"; tool_store_log "$b" "${STORE_WAITED:-served}"; }
    cp "$at" "$new/$b" || TOOLS_WHY="could not be kept"
  done
  [ -n "$TOOLS_WHY" ] || tools_passes "$new"
  [ -z "$TOOLS_WHY" ] || rm -rf "$new"
  [ -z "$TOOLS_WHY" ] || return 1
  # made beside and renamed whole, so no call meets a part of one; the other branch's build of the same commit, kept first, stands
  { printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-gate.build.json" \
    && printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-rust.build.json" \
    && printf '%s\n' "$sha" > "$new/commit" && printf '%s\n' "$clone" > "$new/clone"; } || { TOOLS_WHY="could not be kept"; return 1; }
  tools_kept "$sha" || rm -rf "$TOOLS/good.$sha"
  mv -T "$new" "$TOOLS/good.$sha" 2>/dev/null || { rm -rf "$new"; tools_kept "$sha"; } || { TOOLS_WHY="could not be kept"; return 1; }
}

# tools_refresh <clone> <sha>: develop's <sha> built and checked (`tools_build`), or its kept build adopted where staging's look made it
# before, and made the good build - or stamped failed, the good build left as it was, with one line saying so. Run under the lock by
# tools_check.
tools_refresh() {
  local clone=$1 sha=$2 good=
  tools_first "$TOOLS/good/commit"; good=$TOOLS_LINE
  [ "$good" = "$sha" ] && { printf '%s\n' "$clone" > "$TOOLS/good/clone"; return 0; }
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$sha" ] && return 0
  if tools_kept "$sha"; then
    touch "$TOOLS/good.$sha"; printf '%s\n' "$clone" > "$TOOLS/good.$sha/clone"
  elif ! tools_build "$clone" "$sha" develop "$TOOLS" critical; then
    printf '%s\n' "$sha" > "$TOOLS/failed"
    local stay="each tree's own build"; [ -n "$good" ] && stay="develop's ${good:0:10}"
    printf "l7r-tools: develop's %s %s, so it is kept off: the tools stay on %s (feature 464 T62)\n" "${sha:0:10}" "$TOOLS_WHY" "$stay" | tee "$TOOLS/notice"
    return 1
  fi
  # the link swapped in one rename: a call never finds no good build mid-move; the build before is kept (a runner may still run it)
  ln -sfn "good.$sha" "$TOOLS/good.link" && mv -T "$TOOLS/good.link" "$TOOLS/good" || return 1
  tools_prune "$clone" "$sha" "$good"
  rm -f "$TOOLS/failed" "$TOOLS/notice"
  echo "l7r-tools: develop's ${sha:0:10} is the tools' build"
}

# tools_staged <clone> <sha>: staging's <sha> looked at under its lock: the kept build that already holds its tools' sources (a filing
# moves staging and no tool), else one built and kept - never made `good`. `staging/at` says which, or `failed`, not tried again until
# staging moves: each tree standing there then builds its own, and the correctness tier's red is what names the fault.
tools_staged() {
  local clone=$1 sha=$2 d c kept=
  while IFS= read -r d; do
    tools_first "$d/commit"; c=$TOOLS_LINE
    [ -n "$c" ] && tools_kept "$c" && git -C "$clone" diff --quiet "$c" "$sha" -- "${TOOLS_SOURCES[@]}" 2>/dev/null && { kept=$c; break; }
  done < <(printf '%s\n' "$TOOLS/good"; ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  if [ -z "$kept" ]; then
    if tools_build "$clone" "$sha" staging "$TOOLS/staging"; then
      kept=$sha; echo "l7r-tools: staging's ${sha:0:10} is kept for the trees that stand there"
    elif [ "$TOOLS_WHY" = moved ]; then echo "l7r-tools: staging's ${sha:0:10} left the line, a newer tip to build in its place (502 T67)"; return 0
    else kept=failed; echo "l7r-tools: staging's ${sha:0:10} $TOOLS_WHY, so each tree there builds its own (495 T36)"; fi
  fi
  printf '%s\n%s\n' "$sha" "$kept" > "$TOOLS/staging/at.new" && mv -f "$TOOLS/staging/at.new" "$TOOLS/staging/at"
  [ "$kept" = "$sha" ] || return 0
  tools_first "$TOOLS/good/commit"; tools_prune "$clone" "$sha" "$TOOLS_LINE"
}

# tools_prune <clone> <sha>...: the kept builds past L7R_TOOLS_KEEP removed, never <sha>'s (the one just made, the good one)
tools_prune() {
  local clone=$1
  shift
  # THE KEPT BUILDS (461 T213): the newest L7R_TOOLS_KEEP (a GUESS knob, 8; never under the two above) stay, so a pool tree whose base
  # is a few tool changes behind develop still matches one (`tools_same`) - 156 of develop's 346 commits in the day to 2026-11-29 23:20Z
  # moved a tool source, so with two kept a tree fell to its own build at its second; each is 56 MB
  # A BUILD A LIVE TREE NAMES IS KEPT besides them (461 T217): the refresh built 13 develop tips in 72 minutes on 2026-11-29/30 (one
  # per ~5.4 min), so the eight lasted about 43 and a tree's stamp outlived its build (the land tree's named 1d58993e0c, evicted by
  # 00:53Z; its next call a full own build; docs/records/measurements/2026-11-30/461-t214-tools-share/). Chosen over a bigger knob, which
  # only moves the horizon: a build any worktree of the clone stands at (HEAD) or whose `.tools-same.*` stamp (under
  # `L7R_TOOLS_TARGETS`, a test seam, else <home>/.cache/l7r-cargo-target, /<the tree's name>/tool/) names is not counted or
  # removed; a removed tree pins nothing. Bounded by the trees: at most three builds a tree, in practice one or two in all.
  local keep=${L7R_TOOLS_KEEP:-8} n=0 pins=" $* " w h f d targets=${L7R_TOOLS_TARGETS:-$HOME/.cache/l7r-cargo-target}
  [ "$keep" -ge 2 ] 2>/dev/null || keep=2
  while read -r w h; do
    case $w in
      worktree) f=$h ;;
      HEAD) [ -d "$f" ] || continue; pins="$pins $h"
        for f in "$targets/${f##*/}"/tool/.tools-same.*; do [ -r "$f" ] && { tools_first "$f"; pins="$pins $TOOLS_LINE"; }; done ;;
    esac
  done < <(git -C "$clone" worktree list --porcelain 2>/dev/null)
  # staging's kept build too (495 T36): develop's spec-only moves each keep a build, eight in ten minutes on 2026-12-19
  [ -r "$TOOLS/staging/at" ] && { read -r w; read -r h; } < "$TOOLS/staging/at" && pins="$pins $h"
  while IFS= read -r d; do
    d=${d%/}
    case " $pins " in *" ${d##*/good.} "*) continue ;; esac
    n=$((n + 1)); [ "$n" -le $((keep - 2)) ] || rm -rf "$d"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  return 0
}

# `check <clone>`: tools_check from outside a gate call (464 T71) - run right after develop or staging moves (501 T73), so the
# refresh of develop's new tip starts then (detached, never waited on), not at the next gate call in the clone or runner's query;
# under the account's home, as l7r-gate.sh's own call reads it. Off the staged tiers it does nothing.
if [ "${1:-}" = check ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo
  tools_at "$TOOLS_REAL"
  tools_check "$2"
  exit 0
fi

# `staging <clone> [<tip>]`, under staging's lock: the tip to look at now (`tools_staging_next`); nothing where the look that held the lock before settled it.
# After each look the branch is read again and a newer tip looked at, as `refresh` does for develop: a move made meanwhile found the
# lock held (`tools_staging`'s `flock -n`) and left (501 T73). With <tip>, a waiter's own look: it ends once <tip> is settled (502 T67)
if [ "${1:-}" = staging ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  sha=; rm -f "$TOOLS/staging/compiling"  # one a killed look left
  while tools_develop "$2"; tools_staging_next "$2"; [ -n "$TOOLS_NEXT" ] && [ "$TOOLS_NEXT" != "$sha" ]; do
    sha=$TOOLS_NEXT; tools_staged "$2" "$sha"
    [ -z "${3:-}" ] || tools_tip_owed "$2" "$3" || break
  done
  exit 0
fi

# `develop <clone>`, under the lock: the refresh of develop's tip as it stands now, where its build is still owed
if [ "${1:-}" = develop ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  tools_develop "$2"
  tools_develop_owed || exit 0
  set -- refresh "$2" "$TOOLS_WANT"
fi

# `refresh <clone> <sha>`, under the lock: after each build develop is read again and its newer tip built (lane-40 f70): a move made
# while this build ran found the lock held (`check`'s `flock -n`) and left; without the look it waited for the next gate call
if [ "${1:-}" = refresh ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_at "$HOME"
  sha=$3
  while :; do
    tools_refresh "$2" "$sha"; rc=$?
    tools_develop "$2"
    [ -n "$TOOLS_WANT" ] && [ "$TOOLS_WANT" != "$sha" ] || exit $rc
    sha=$TOOLS_WANT
  done
fi
