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
# every kept good build: a candidate change is tested by the build of the tree it is in, or no tier would ever run it. A tree whose
# sources match one runs that build (461 T213, `tools_same`): the same program, not built again - hooks-test's print-fresh too,
# which names it as the run's fresh build (461 T215). Under `origin` nothing here acts: the record off, every call as before.
#
# THE LAYOUT, under TOOLS (`L7R_TOOLS_DIR`, a test seam; else <home>/.cache/l7r-tools): `src/` develop's checkout, kept by a
# private index (`src.index`) and `read-tree -u`, so a move rewrites only the files it changes and the incremental build stays warm
# (an archive's fresh times rebuilt every crate); `target/` its cargo target; `good` a link to `good.<sha>/`, the last build that
# passed (`l7r-guard`, `l7r-gate`, `l7r-rust`, each gate binary's `.build.json` naming the commit, `commit`, and `clone` the clone it
# was built from, 463 T147); `failed` the sha whose build did not pass, never retried until develop moves; `on` the clone the tools
# come from, present while its record reads `staged`; `notice` the failed build's one line, said once by the next gate call; `lock`
# one refresh at a time; `build.log`.
#
# KEEP THE LAST GOOD BUILD: a develop that does not compile, or whose `l7r-guard --self-check` or `l7r-gate --version` fails, is
# stamped `failed` and leaves `good` where it was; with no good build yet every call runs its tree's own build, as before.
#
# A call that uses the tools never waits for their build (462 T573's rule): the gate's own call starts the refresh detached and runs
# the last good build; only the runners' query (`L7R_GATE_TOOLS=1` with `L7R_GATE_PRINT_FRESH=1`, the lane crate's `built::build`)
# waits, since it compares builds.

# tools_at <home>: TOOLS, the tools' directory
tools_at() { TOOLS=${L7R_TOOLS_DIR:-$1/.cache/l7r-tools}; }

# THE LAYOUT, READ AS THE RESOLVER READS IT (feature 463 T071, plan D2): every other script asks `l7r-gate.sh layout <name>`, but this
# file IS that command's launcher - `l7r-gate.sh` sources it to choose the binary before any binary runs - so a call from here would
# run the launcher again, here again, without end, and would add a process to every gate call, which reads this with none started.
# So it reads the same files `l7r_shared::layout` reads, the same way, and `tests/hooks/test-l7r-gate.4.sh` pins its answers to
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

# tools_develop <clone>: TOOLS_WANT, develop's tip where the clone's record (`docs/settings/switches.json`, as the tiers' reader reads it) holds
# `hand-in-base` `staged` and `refs/heads/develop` exists (loose, else packed); empty otherwise. Read with no process started: the
# gate's every call in the clone asks it.
tools_develop() {
  local c=$1 line in= state= s r g
  TOOLS_WANT=
  [ -r "$c/docs/settings/switches.json" ] || return 0
  # develop's ref is the common directory's (463 T071): in the new layout the coordinator's `.git` is a worktree's file
  tools_common_of "$c"; g=${TOOLS_COMMON:-$c/.git}
  while IFS= read -r line; do
    case $line in *'"hand-in-base": {'*) in=1 ;; esac
    if [ -n "$in" ]; then case $line in *'"state": "'*) state=${line#*\"state\": \"}; state=${state%%\"*}; break ;; esac; fi
  done < "$c/docs/settings/switches.json"
  [ "$state" = staged ] || return 0
  if [ -r "$g/refs/heads/develop" ]; then read -r TOOLS_WANT < "$g/refs/heads/develop"
  elif [ -r "$g/packed-refs" ]; then
    while read -r s r; do [ "$r" = refs/heads/develop ] && { TOOLS_WANT=$s; break; }; done < "$g/packed-refs"
  fi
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
  if [ -n "${2:-}" ]; then
    L7R_TOOLS_DIR="$TOOLS" flock -w "${L7R_TOOLS_WAIT_SECS:-1800}" "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT" >> "$TOOLS/build.log" 2>&1
  else
    L7R_TOOLS_DIR="$TOOLS" setsid flock -n "$TOOLS/lock" bash "$lib" refresh "$clone" "$TOOLS_WANT" < /dev/null >> "$TOOLS/build.log" 2>&1 &
  fi
  return 0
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

# tools_same <tree> <name> <stamp> <path>...: TOOLS_BIN, a kept good build's binary <name> (the good build first, then the one kept
# before it) whose commit's <path>s - the sources <name> builds from - are the tree's own, uncommitted and untracked files included;
# empty, and return 1, where none is (461 T213: a pool tree's own tool builds were 43.8% of the machine's compiler looks, T207's
# census of 2026-11-29, though most trees edit no tool source). The tools must be on for the tree's clone (`tools_check` first).
# THE PRICE: the compare is `git diff --quiet <sha> -- <paths>` and `git ls-files -o` over the same paths, about 32 ms in a pool tree
# (15-18 and 15-17 ms, 1,560 tracked files, 2026-11-29), paid only where the tree's own build is stale - where it would else build;
# a match is kept in <stamp> (the sha), so a later call pays one `find -newer` of the paths (about 11 ms) while nothing moved.
tools_same() {
  local tree=$1 name=$2 stamp=$3 d sha tried= kept
  shift 3
  TOOLS_BIN=
  tools_first "$TOOLS/on"; [ -n "$TOOLS_LINE" ] || return 1
  # the match kept: its build still there, and no source newer than the stamp (an edit, a new or removed file, a checkout)
  tools_first "$stamp"; kept=$TOOLS_LINE
  if [ -n "$kept" ] && [ -x "$TOOLS/good.$kept/$name" ] \
    && [ -z "$(find "$@" -newer "$stamp" -print -quit 2>/dev/null)" ]; then
    TOOLS_BIN=$TOOLS/good.$kept/$name; return 0
  fi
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
    check) c=checks ;; plan) c=plan ;; record) c=record ;; registry) c=registry ;; pool) c=pool ;; lane) c=lane ;;
    cohort|close-check|make-docs|push-gate|push-checks|speckit-todo) c=cohort ;;
    ci|switches|github-token) c=ci ;;
    measure|preflight|work-budget-bundle|budget-change) c=measure ;;
    arbiter|checks-close) c=arbiter ;;
    reviews|gm-review) c=reviews ;;
    claims|impl-check|tunables|research-backlog) c=claims ;;
    tick|task-*|set-down|phase-read|builder-*|queue|queue-add|closing-split|own-split|pool-hold|pool-pause|pool-resume) c=task ;;
    land|backup-push) c=land ;;
    page-session|brief-load|coord|research-claims) c=pages ;;
    claim|trial-start|trial-review|patch|speckit) c=author ;;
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

# tools_refresh <clone> <sha>: develop's <sha> checked out into src, built, checked and made the good build - or stamped failed, the
# good build left as it was, with one line saying so. Run under the lock by tools_check.
tools_refresh() {
  local clone=$1 sha=$2 src="$TOOLS/src" tgt="$TOOLS/target" cargo why= good= new rc
  tools_first "$TOOLS/good/commit"; good=$TOOLS_LINE
  [ "$good" = "$sha" ] && { printf '%s\n' "$clone" > "$TOOLS/good/clone"; return 0; }
  tools_first "$TOOLS/failed"; [ "$TOOLS_LINE" = "$sha" ] && return 0
  tools_cargo; cargo=$TOOLS_CARGO
  echo "l7r-tools: building develop's ${sha:0:10} from $clone ($(date -u +%FT%TZ)) with cargo $cargo"
  mkdir -p "$src"
  if ! GIT_INDEX_FILE="$TOOLS/src.index" git -C "$clone" --work-tree="$src" read-tree --reset -u "$sha"; then
    why="could not be checked out"
  else
    # A BUILD SLOT AND A PHASE LINE (feature 461 T207, `build-slot.sh`): the refresh was the largest build no slot bounded once T62
    # landed (T207's census); it takes a wide slot, and is booked as `tool-build` named `l7r-tools` - a test's
    # fake cargo takes the machine's slots only where it names its own directory
    # AT THE CRITICAL -j (477 T689): the lane's runner waits on this build under the tools lock (6+ minutes at ~03:31Z 2026-12-17,
    # three hand-ins waiting, compiling at a wide slot's -j 3), so it runs at `L7R_BUILD_JOBS_CRITICAL` (8), the critical slot's -j
    local seam=${L7R_TOOLS_CARGO:-} gate=${L7R_TOOL_PHASE_GATE:-} t0
    . "${BASH_SOURCE[0]%/*}/build-slot.sh"
    if [ -z "$seam" ] || [ -n "${L7R_BUILD_SLOT_DIR:-}" ]; then
      # PROCESS: GUESS - the critical slot's -j, `slot/critical.rs`'s `JOBS_DEFAULT`
      build_slot_take "l7r-tools (pid $$): cargo build --profile tool of develop's ${sha:0:10}" "" "$clone" l7r-tools tool-build "" "${L7R_BUILD_JOBS_CRITICAL:-8}"
    else BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_UNDER=; fi
    t0=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
    # the gate's build environment (l7r-gate.sh's `plain`, 451 T247): no coverage flag or wrapper a caller's cover run set reaches it
    ( cd "$src" && env -u RUSTFLAGS -u CARGO_ENCODED_RUSTFLAGS -u CARGO_BUILD_RUSTFLAGS -u RUSTDOCFLAGS -u CARGO_ENCODED_RUSTDOCFLAGS \
      -u RUSTC_WORKSPACE_WRAPPER -u RUSTC_WRAPPER -u LLVM_PROFILE_FILE -u CARGO_LLVM_COV -u CARGO_LLVM_COV_SHOW_ENV \
      -u CARGO_LLVM_COV_TARGET_DIR -u CARGO_LLVM_COV_BUILD_DIR RUSTUP_HOME="${RUSTUP_HOME:-$TOOLS_REAL/.rustup}" \
      CARGO_HOME="${CARGO_HOME:-$TOOLS_REAL/.cargo}" CARGO_TARGET_DIR="$tgt" \
      "$cargo" build --profile tool --quiet --manifest-path "$src/rust/Cargo.toml" -p l7r_guard -p l7r_gate -p l7r_gate_rustc ) 9>&-
    rc=$?
    build_slot_drop
    if [ -z "$gate" ] && [ -z "$seam" ]; then gate=$tgt/tool/l7r-gate; [ -x "$gate" ] || gate=$TOOLS/good/l7r-gate; fi
    # ONE OWNER (470 T74): the refresh is 464 T62's shared build, filed there - by the mirror clone's fallback (its feature.json) its
    # lines sat in 9 features' logs on 2026-12-02 (358: 95, 464: 252, 471: 109, 474: 34, 475: 28, ...), so a one-feature census missed
    # dc7abca978's and `make task-time F=` booked it to whatever feature started last. `L7R_TOOLS_OWNER` ("<feature> <task>") moves it
    local owner=(${L7R_TOOLS_OWNER:-464 T62})
    build_slot_phase "$gate" "$clone" "$t0" "$rc" l7r-tools "${owner[0]:-}" "${owner[1]:-}"
    if [ "$rc" -ne 0 ]; then why="did not build (cargo exit $rc; $TOOLS/build.log)"
    elif ! "$tgt/tool/l7r-guard" --self-check < /dev/null > /dev/null 9>&-; then why="failed l7r-guard --self-check"
    elif ! "$tgt/tool/l7r-gate" --version < /dev/null > /dev/null 9>&-; then why="failed l7r-gate --version"
    elif [ ! -x "$tgt/tool/l7r-rust" ]; then why="built no l7r-rust"
    fi
  fi
  if [ -n "$why" ]; then
    printf '%s\n' "$sha" > "$TOOLS/failed"
    local stay="each tree's own build"; [ -n "$good" ] && stay="develop's ${good:0:10}"
    printf "l7r-tools: develop's %s %s, so it is kept off: the tools stay on %s (feature 464 T62)\n" "${sha:0:10}" "$why" "$stay" | tee "$TOOLS/notice"
    return 1
  fi
  new="$TOOLS/good.$sha"
  rm -rf "$new" && mkdir -p "$new" || return 1
  cp "$tgt/tool/l7r-guard" "$tgt/tool/l7r-gate" "$tgt/tool/l7r-rust" "$new/" || return 1
  printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-gate.build.json"
  printf '{"commit": "%s", "dirty": {}}' "$sha" > "$new/l7r-rust.build.json"
  printf '%s\n' "$sha" > "$new/commit"
  printf '%s\n' "$clone" > "$new/clone"
  # the link swapped in one rename: a call never finds no good build mid-move; the build before is kept (a runner may still run it)
  ln -sfn "good.$sha" "$TOOLS/good.link" && mv -T "$TOOLS/good.link" "$TOOLS/good" || return 1
  # THE KEPT BUILDS (461 T213): the newest L7R_TOOLS_KEEP (a GUESS knob, 8; never under the two above) stay, so a pool tree whose base
  # is a few tool changes behind develop still matches one (`tools_same`) - 156 of develop's 346 commits in the day to 2026-11-29 23:20Z
  # moved a tool source, so with two kept a tree fell to its own build at its second; each is 56 MB
  # A BUILD A LIVE TREE NAMES IS KEPT besides them (461 T217): the refresh built 13 develop tips in 72 minutes on 2026-11-29/30 (one
  # per ~5.4 min), so the eight lasted about 43 and a tree's stamp outlived its build (the land tree's named 1d58993e0c, evicted by
  # 00:53Z; its next call a full own build; docs/records/measurements/2026-11-30/461-t214-tools-share/). Chosen over a bigger knob, which
  # only moves the horizon: a build any worktree of the clone stands at (HEAD) or whose `.tools-same.*` stamp (under
  # `L7R_TOOLS_TARGETS`, a test seam, else <home>/.cache/l7r-cargo-target, /<the tree's name>/tool/) names is not counted or
  # removed; a removed tree pins nothing. Bounded by the trees: at most three builds a tree, in practice one or two in all.
  local keep=${L7R_TOOLS_KEEP:-8} n=0 pins= w h f targets=${L7R_TOOLS_TARGETS:-$HOME/.cache/l7r-cargo-target}
  [ "$keep" -ge 2 ] 2>/dev/null || keep=2
  while read -r w h; do
    case $w in
      worktree) f=$h ;;
      HEAD) [ -d "$f" ] || continue; pins="$pins $h"
        for f in "$targets/${f##*/}"/tool/.tools-same.*; do [ -r "$f" ] && { tools_first "$f"; pins="$pins $TOOLS_LINE"; }; done ;;
    esac
  done < <(git -C "$clone" worktree list --porcelain 2>/dev/null)
  while IFS= read -r d; do
    d=${d%/}; case ${d##*/} in "good.$sha"|"good.$good") continue ;; esac
    case " $pins " in *" ${d##*/good.} "*) continue ;; esac
    n=$((n + 1)); [ "$n" -le $((keep - 2)) ] || rm -rf "$d"
  done < <(ls -1dt "$TOOLS"/good.*/ 2>/dev/null)
  rm -f "$TOOLS/failed" "$TOOLS/notice"
  echo "l7r-tools: develop's ${sha:0:10} is the tools' build"
}

# `check <clone>`: tools_check from outside a gate call (464 T71) - the correctness tier runs it right after it moves develop, so the
# refresh of develop's new tip starts then (detached, never waited on), not at the next gate call in the clone or runner's query;
# under the account's home, as l7r-gate.sh's own call reads it. Off the staged tiers it does nothing.
if [ "${1:-}" = check ] && [ "${BASH_SOURCE[0]}" = "$0" ]; then
  tools_cargo
  tools_at "$TOOLS_REAL"
  tools_check "$2"
  exit 0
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
