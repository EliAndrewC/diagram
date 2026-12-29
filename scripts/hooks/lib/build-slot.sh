#!/usr/bin/env bash
# build-slot.sh - THE TOOL BUILDS TAKE A BUILD SLOT AND WRITE A PHASE LINE (feature 461 T207). Sourced by the three launchers that run
# `cargo build --profile tool`: `scripts/gates/karo-gate.sh` (karo-gate, karo-rust and the other tool binaries, on a make after the tree's
# gate or guard sources moved), `scripts/hooks/karo-guard.sh`'s detached guard build, and `tool-source.sh`'s refresh of develop's tools.
#
# WHY: the checks' cargo calls each hold one of the machine's build slots (`rust/gate/crates/rustc/src/rustc/slot.rs`, 451 T284), but
# these builds took none and wrote no `Phase` line. Measured 2026-11-29 (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-29/461-t162-builds/results.md`, a
# live census 19:59Z-20:33Z): 24.6% of compiler-process looks, up to 10 rustc and 1.49 GiB at once unslotted; and after 464 T62 moved
# the clone's and the hooks' tools to one shared build of develop's tip, that refresh was the largest unslotted build of all (T207's
# census, 2026-11-29 22:54Z on, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-29/461-t207-tool-slots/results.md`).
#
# WHICH SLOT: a WIDE slot, waited for in the wide queue as a check's build is (`slot.rs`' `around`). Measured, T207's census (2026-11-29
# 22:54Z-23:08Z, 416 looks every 2 s, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-11-29/461-t207-tool-slots/results.md`): one tree's tool build reached
# 11 rustc and 2.54 GiB at once (the develop refresh 10 and 2.40), past the small lane's class (1.42 GiB at the most)
# and at a wide slot's 2.0 GiB. `KARO_TOOL_BUILD_SLOT=small` (a GUESS knob) takes the lane's own rule
# instead - the lane first, else a wide slot free at that instant, never a place in the wide queue (`around_small`, 451 T347, T425) -
# for when the waits in `make task-time` cost more than the memory: what would move the default is a tool build measured under 1.42.

# THE EXPRESS LANE (489 T47, the GM 2026-12-17: "a 0.1-second test does not need to wait nine minutes on a really slow compile"): a
# tool build is told short before it starts (`build_slot_tell`) by cargo's own list of each binary's sources, `<binary>.d`, against the
# start of its last green build. Nothing listed newer, it compiles nothing and takes no slot and no token, at -j 1; only the binary's own
# crate newer, it takes the lane's rule (above); anything else, or a build that cannot be told, waits wide as before. WHY: 362 tool
# builds under 30 s from 2026-12-19 01:35Z to 13:35Z waited 497 min, 121 of them develop refreshes', 141 min
# (`docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-19/489-t47-express-lane/results.md`).

# THE SAME FILES AND KNOBS as `slot.rs` - `~/.cache/karo-build-slots/` (`KARO_BUILD_SLOT_DIR`), `KARO_BUILD_SLOTS` (2; 0 is no slot and no
# lane), `KARO_BUILD_SLOTS_SMALL` (2), `KARO_BUILD_SLOTS_ROOM` (14, or 2 at the policy `places`; the room slots past the count, below), `KARO_BUILD_SLOT_CEILING` (900 s, past it the build runs without one, said) - and the same mark:
# the cargo started under a slot carries `KARO_BUILD_SLOT_HELD`, and a launcher that finds it set (a check's cargo running the
# launcher) takes none, and writes its line marked nested, its holder's step already spanning it (461 T219). The lock is the open file's, so a launcher that dies
# frees its slot; the caller closes it (`build_slot_drop`) before it execs the tool, or the tool would hold the slot for its whole run.
#
# THE ROOM SLOTS (489 T74, a trial; `slot/room.rs` says why): a tool build takes a room slot too, after the counted wide ones - until
# then it waited for a counted one with the room slot free - since the replay that earned the fourth place let any build take it. A
# build behind one waiting ahead may take one, as a check's does: `ahead` holds back the counted slots alone.
#
# THE TOKEN POOL: `build-slot-pool.sh`, sourced at this file's end, holds the build's compiler tokens (`_build_slot_join` and what it calls)
# and says why. `build_slot_drop` here stops its broker, frees every token and puts back what the caller had.

# A LOWERED MEMORY LIMIT (489 T76; `rust/gate/crates/memory/src/mem_limit.rs` says why and holds the same figures): the wide slots are
# counted at each look, and the tokens as the build joins the pool, against the live limit - the lower of `memory.max` under
# `KARO_MEM_CGROUP` (/sys/fs/cgroup) and the sampler's `mem-limit` beside the slots, read while under 60 s old. At 8 GiB: one wide
# slot, no room slot and 4 tokens. A count set by hand (`KARO_BUILD_SLOTS`, `KARO_BUILD_TOKENS`) stands whatever the limit; the recorded
# settings (`_build_slot_laid`) are lowered as the default is.

# A BUILDER'S GATE BUILD GOES FIRST (499 T57, a trial; `slot/pool.rs` says why): a builder tree's `karo-gate` tool build
# (`_build_slot_gate`) marks its wait for a first token on `token-want-gate`, which a long build's first gives way to, and while it
# is short of a further token it holds `token-want-gate-more`, which every other build's growth but a critical one's gives way to.
# So does any tool build of a tree held by one of the priority's first (511 T22; `slot/first.rs`), which `karo-rust first` answers.
# Its back-out: `echo off > ~/.cache/karo-build-slots/gate-first` (or `KARO_BUILD_GATE_FIRST=off` on one run).

# WHOSE CARGO (497 T54): build_slot_cargo <cargo> sets BUILD_SLOT_REAL - 1 where <cargo> is the machine's own, the account's
# ~/.cargo/bin/cargo or the one PATH finds, empty for a test's stand-in - and BUILD_SLOT_HOME, the account's home from its passwd entry
# (`KARO_TOOLS_HOME` a test's), never HOME, which a suite moves. A launcher asks it before its take: a real cargo takes a slot and books
# its line whatever its target directory, and its tokens are always the machine's, a scratch `KARO_BUILD_SLOT_DIR` holding slots
# alone. WHY: the launchers read a named target as a test's fake, and a scratch slot directory brought 8 tokens of its own, so real
# builds could run outside the pool: 249 of 20,000 samples since 2026-12-17T20:00Z held over 8 rustc, 23 at the most.
# PROCESS: COMPILER_PLACES_SHARED.every_cargo_joins
build_slot_cargo() {
  local at=$1 on uid home _
  BUILD_SLOT_REAL= BUILD_SLOT_HOME=${KARO_TOOLS_HOME:-}
  if [ -z "$BUILD_SLOT_HOME" ]; then
    while IFS=: read -r _ _ uid _ _ home _; do [ "$uid" = "$UID" ] && { BUILD_SLOT_HOME=$home; break; }; done < /etc/passwd
    [ -n "$BUILD_SLOT_HOME" ] || BUILD_SLOT_HOME=$(getent passwd "$UID" | cut -d: -f6)
  fi
  on=$(type -P cargo); case $at in */*) ;; *) at=$(type -P "$at") ;; esac
  { [ "$at" -ef "$BUILD_SLOT_HOME/.cargo/bin/cargo" ] || [ "$at" -ef "$on" ]; } && BUILD_SLOT_REAL=1
  return 0
}

# build_slot_tell <stamp> <tree> <own crate's sources, or none> <binary>...: BUILD_SLOT_TOLD - `none` where the binaries' build has
# nothing to compile, `small` where only <own> moved, empty where neither can be told: no last green build's start (<stamp>,
# `build_slot_began`), no list, a listed source gone, the lockfile or the toolchain newer, or a manifest or cargo's configuration that
# is newer and says something else than it did at that start (S161: cargo compiles nothing for a comment written in one).
# BUILD_SLOT_WHY says which where it is empty (497 T46), for the build's Phase line (`build_slot_phase`)
build_slot_tell() {
  local stamp=$1 tree=$2 own=$3 bin line words files=() newer moved said f; shift 3
  BUILD_SLOT_TOLD= BUILD_SLOT_WHY="no record of a green build"
  [ -e "$stamp" ] || return 0
  BUILD_SLOT_WHY="no list of its sources that can be read"
  for bin in "$@"; do
    [ -x "$bin" ] && read -r line 2>/dev/null < "$bin.d" || return 0
    # a path with a space is escaped in the list: not read
    case $line in *\\*) return 0 ;; esac
    read -ra words <<< "${line#*: }"; files+=("${words[@]}")
  done
  [ "${#files[@]}" -gt 0 ] || return 0
  BUILD_SLOT_WHY="a listed source is gone"
  newer=$(find "${files[@]}" -newer "$stamp" -print 2>/dev/null) || return 0
  for f in "$tree/rust/Cargo.lock" "${RUSTUP_HOME:-$HOME/.rustup}"/{settings.toml,update-hashes}; do
    [ "$f" -nt "$stamp" ] && { BUILD_SLOT_WHY="newer: ${f#"$tree/"}"; return 0; }
  done
  mapfile -t moved < <(_build_slot_manifests "$tree" -newer "$stamp")
  if [ "${#moved[@]}" -gt 0 ]; then
    f=${moved[0]#"$tree/"}  # no record, or none that can be read: the time alone tells
    if [ -e "$stamp.said" ] && said=$(_build_slot_said "$tree" "${moved[@]}"); then
      said=$(grep -m1 -vxFf "$stamp.said" <<< "$said" || [ $? -eq 1 ]) && f=${said%%$'\t'*}
    fi
    [ -z "$f" ] || { BUILD_SLOT_WHY="newer: $f"; return 0; }
  fi
  [ -n "$newer" ] || { BUILD_SLOT_TOLD=none BUILD_SLOT_WHY=; return 0; }
  while IFS= read -r f; do
    case $f in "${own:-/dev/null}"/*) ;; *) BUILD_SLOT_WHY="newer: ${f#"$tree/"}"; return 0 ;; esac
  done <<< "$newer"
  BUILD_SLOT_TOLD=small BUILD_SLOT_WHY=
}

# _build_slot_manifests <tree> [find's test...]: cargo's configuration and every manifest of <tree> that passes the test, a line each
_build_slot_manifests() {
  local tree=$1; shift
  find "$tree/.cargo/config.toml" "$@" -print 2>/dev/null
  find "$tree/rust" -name Cargo.toml "$@" -print 2>/dev/null
}

# _build_slot_said <tree> <file>...: a line for each manifest or configuration - its path under <tree>, a tab and what it says to cargo:
# its lines without comments, blank lines and the white space about them. The rule is `rustc/kept/said.rs`'s, written again here since this
# runs before there is a binary to ask: change both. A file with a line it does not read (a string over many lines, an escape), one that
# cannot be opened and one of a crate with a build script (which may read it) say the time of this look, so no two looks are equal
_build_slot_said() {
  SAID_TREE=$1 awk -v look="$EPOCHREALTIME" '
    function bare(s,   i, c, q) {
      if (index(s, "\"\"\"") || index(s, "\047\047\047")) ok = 0
      if (s ~ /[#\\]/) {
        for (i = 1; i <= length(s); i++) {
          c = substr(s, i, 1)
          if (q != "") { if (c == q) q = ""; else if (q == "\"" && c == "\\") ok = 0 }
          else if (c == "\"" || c == "\047") q = c
          else if (c == "#") { s = substr(s, 1, i - 1); break }
        }
        if (q != "") ok = 0
      }
      gsub(/^[ \t\r]+|[ \t\r]+$/, "", s)
      return s
    }
    BEGIN {
      for (n = 1; n < ARGC; n++) {
        f = ARGV[n]; said = ""; ok = 1
        while ((r = (getline line < f)) > 0) {
          line = bare(line)
          if (line ~ /^build[ \t]*=/) ok = 0
          if (line != "") said = said line "\037"
        }
        close(f)
        script = f; sub(/[^\/]*$/, "build.rs", script)
        if (r < 0 || (getline line < script) >= 0) ok = 0
        close(script)
        print substr(f, length(ENVIRON["SAID_TREE"]) + 2) "\t" (ok ? said : "\036" look)
      }
    }' "${@:2}"
}

# build_slot_said <stamp> <tree>: what the manifests and the configuration of <tree> say now, written as <stamp>'s record; none on a failure
build_slot_said() {
  local files
  mapfile -t files < <(_build_slot_manifests "$2")
  _build_slot_said "$2" "${files[@]}" 2>/dev/null > "$1.said" || rm -f "$1.said"
}

# build_slot_began <stamp> <tree>: a build's start written beside <stamp>, for build_slot_ended <stamp> <code> to keep where it passed; a
# hundredth of a second early, so a source written in the same tick of the file clock reads newer. What <tree>'s manifests say goes beside
# it. Where that differs from the last green build's, that build's record goes now: this build, red or killed, may leave cargo's state at the
# new manifests, and the old ones put back would read as nothing moved
# (each build of the tree under a name of its own, S1319: with one name the first to end kept the start of one begun after it, and an edit
# made between the two read as built)
build_slot_began() {
  local us=$((${EPOCHREALTIME/[.,]/} - 10000))
  mkdir -p "${1%/*}" 2>/dev/null && : > "$1.new.$BASHPID" 2>/dev/null && touch -d "@$((us / 1000000)).$(printf %06d $((us % 1000000)))" "$1.new.$BASHPID"
  build_slot_said "$1.new.$BASHPID" "$2"
  cmp -s "$1.new.$BASHPID.said" "$1.said" || rm -f "$1.said"
  return 0
}
build_slot_ended() {
  if [ "$2" -eq 0 ]; then
    mv -f "$1.new.$BASHPID.said" "$1.said" 2>/dev/null
    mv -f "$1.new.$BASHPID" "$1" 2>/dev/null
  else rm -f "$1.new.$BASHPID" "$1.new.$BASHPID.said"; fi
  return 0
}

# build_slot_take <who> [ceiling seconds] [tree] [name] [step] [ahead] [critical]: a slot taken for the build about to start, waiting while every one is held (said
# each minute on stderr), and its START MARK written beside the slots (`_build_slot_mark`, 470 T49) - <tree>, <name> and <step> (default
# `tool-build`) the ones its Phase line will name, so a reader joins the two. Sets BUILD_SLOT_FD (the held file's descriptor, empty for none), BUILD_SLOT_KIND (wide, small or none), BUILD_SLOT_T0 and
# BUILD_SLOT_T1 (the wait's span in epoch seconds, empty where it never waited), BUILD_SLOT_UNDER (1 under a holder's mark) and exports KARO_BUILD_SLOT_HELD where one was taken.
# THE COORDINATOR'S BUILD WAITS AHEAD (feature 477 T358): <ahead> non-empty - the caller's tree is the registry's coordinator
# (`build_slot_ahead_of`) - holds the `ahead` file beside the slots from its first look until it holds a slot, so no other taker
# takes a counted wide slot meanwhile (`rust/gate/crates/rustc/src/rustc/slot/ahead.rs` says why, with the 2026-12-10 figures); every other
# call, finding `ahead` held, takes no counted wide slot until it has gone (a room slot it may, 489 T74; the lane, under `KARO_TOOL_BUILD_SLOT=small`, stays its own).
# Where a second coordinator build holds it, this one waits behind it as any other call does.
# ON THE CRITICAL PATH (477 T689, T707; 497 T11): <critical> non-empty takes the critical slot and the pool's reserved tokens, as a run
# marked `KARO_BUILD_CRITICAL` does (`slot/critical.rs`) - the develop tool refresh passes it, promotion and validation both standing
# until it ends. WHY THE SLOT TOO: with the tokens alone it stood 780 s and 1200 s on 2026-12-19 behind builders' builds.
# WHERE IT BUILDS: BUILD_SLOT_TARGET, cargo's build directory (`<target>/<profile>`), which no other build may hold as this one takes its
# token (`_build_slot_busy`); a launcher whose directory no other build shares names none.
# A SUITE'S WAIT IS TOLD (527 T07): the call goes through this wrapper, so a wait begun in either loop below is written ended at every way out.
build_slot_take() {
  local _BUILD_SLOT_WAITS=
  _build_slot_take "$@"
  [ -z "$_BUILD_SLOT_WAITS" ] || printf '%s\n' "${EPOCHREALTIME/[.,]/}" 2>/dev/null >> "$_BUILD_SLOT_WAITS"
  return 0
}

# _build_slot_waits <who>: this call has begun to wait - its start, in microseconds, and what it builds, in a file of its own under
# KARO_SUITE_WAITS, the directory `tests/hooks/hookrun.sh` gives each suite, whose watchdog leaves the wait out of the suite's bound.
# Written once a call, and by a real cargo's alone (`build_slot_cargo`): a stand-in's wait is its suite's own doing, a hang there a hang.
# WHY: test-source-block-hooks.sh was killed at 1200 s on 2026-12-24 having only stood in line for a compiler token.
_build_slot_waits() {
  [ -z "$_BUILD_SLOT_WAITS" ] && [ -n "${BUILD_SLOT_REAL:-}" ] && [ -d "${KARO_SUITE_WAITS:-}" ] || return 0
  # PROCESS: NONE - a counter naming this shell's next wait apart from its last, no setting
  _BUILD_SLOT_WAITS_N=$((${_BUILD_SLOT_WAITS_N:-0} + 1))
  _BUILD_SLOT_WAITS=$KARO_SUITE_WAITS/$BASHPID-$_BUILD_SLOT_WAITS_N
  printf '%s %s\n' "${EPOCHREALTIME/[.,]/}" "$1" 2>/dev/null > "$_BUILD_SLOT_WAITS" || _BUILD_SLOT_WAITS=
}

_build_slot_take() {
  local who=$1 ceiling=${2:-${KARO_BUILD_SLOT_CEILING:-900}} tree=${3:-} name=${4:-} step=${5:-tool-build} ahead=${6:-} critical=${7:-} wide=${KARO_BUILD_SLOTS:-}
  # PROCESS: COMPILER_PLACES_SHARED.short_builds_apart - the lane's width, `slot.rs`'s `SMALL_DEFAULT` (489 T57)
  local small=${KARO_BUILD_SLOTS_SMALL:-2}
  local room=${KARO_BUILD_SLOTS_ROOM:-} place
  local dir=${KARO_BUILD_SLOT_DIR:-$HOME/.cache/karo-build-slots} began now next=60000000 f fd i afd= behind tokens
  BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_T1= BUILD_SLOT_UNDER= BUILD_SLOT_TOKEN= BUILD_SLOT_TURN= BUILD_SLOT_BROKER= BUILD_SLOT_FIFO= BUILD_SLOT_LENT= BUILD_SLOT_LINE=
  [ -n "${KARO_BUILD_SLOT_HELD:-}" ] && { BUILD_SLOT_UNDER=1; return 0; }
  # a knob that is no number reads as its default, as `slot.rs` reads it
  # PROCESS: COMPILER_PLACES_SHARED.limit_lowers_places - `mem_limit.rs`'s `WIDE`
  case $wide in ''|*[!0-9]*) _build_slot_laid "$dir" build-wide 2; wide=$_BUILD_SLOT_LAID ;; esac
  case $small in ''|*[!0-9]*) small=2 ;; esac
  # PROCESS: COMPILER_PLACES_SHARED.slots_hold_nothing_back - a GUESS: the room slots past the count, `slot/room.rs`'s `OPEN_DEFAULT`, and `EXTRA_DEFAULT` at `places` (494 T22, 489 T74)
  case $room in ''|*[!0-9]*) if _build_slot_lent "$dir"; then room=14; else room=2; fi ;; esac
  case $ceiling in ''|*[!0-9]*) ceiling=900 ;; esac
  [ "$wide" -eq 0 ] && return 0
  # told it has nothing to compile (489 T47): no slot, no token; -j 1 bounds a wrong telling
  [ "${KARO_TOOL_BUILD_SLOT:-}" = none ] && { _build_slot_set CARGO_BUILD_JOBS 1; return 0; }
  # a real cargo's tokens are the machine's, wherever its slots are (`build_slot_cargo`)
  tokens=$dir; [ -n "${BUILD_SLOT_REAL:-}" ] && tokens=$BUILD_SLOT_HOME/.cache/karo-build-slots && mkdir -p "$tokens" 2>/dev/null
  local mark=${KARO_BUILD_CRITICAL:-}
  [ -n "${mark//[[:space:]]/}" ] && critical=1
  local gate=; [ -z "$critical" ] && _build_slot_gate "$tokens" "$tree" "$name" "$step" && gate=1
  if ! mkdir -p "$dir" 2>/dev/null; then
    echo "l7r-tools: no build slot to take (cannot make $dir) - this tool build runs without one (feature 461 T207)" >&2
    _build_slot_join "$tokens" "$critical" "$gate" "$tree"; return 0
  fi
  local files=() crit=0 wfd= open
  # THE CRITICAL SLOT (477 T706): a build on the critical path - `KARO_BUILD_CRITICAL`, the correctness tier's makes, `slot/critical.rs`'s
  # mark, or develop's refresh, which says so itself (497 T11) - takes `critical-<i>` first, then a wide slot, whichever frees first
  if [ -n "$critical" ]; then
    # PROCESS: COMPILER_PLACES_SHARED.critical_first - a GUESS: the critical slots' count, `slot/critical.rs`'s `DEFAULT`
    crit=${KARO_BUILD_SLOTS_CRITICAL:-1}
    case $crit in ''|*[!0-9]*) crit=1 ;; esac
    for ((i = 0; i < crit; i++)); do files+=("critical-$i"); done
  fi
  [ "${KARO_TOOL_BUILD_SLOT:-wide}" = small ] && for ((i = 0; i < small; i++)); do files+=("small-$i"); done
  for ((i = 0; i < wide + room; i++)); do files+=("slot-$i"); done
  began=${EPOCHREALTIME/[.,]/}
  while :; do
    # THE BINARY KEPT, OR COMPILING ELSEWHERE, SINCE THE CALL STOOD IN LINE (497 T90, `tool-store.sh`): where BUILD_SLOT_STORE is set the
    # line is left with no slot and BUILD_SLOT_OUT=1. THE BINARY'S LOCK COMES WITH THE COMPILER TOKEN, never with the slot: places are plenty and tokens are the line (494 T22), so a
    # lock held in it kept every tree, develop's refresh too, behind a build not begun. The mark follows the lock: one no Phase line closes reads as a killed build
    if _build_slot_leaves; then
      [ -n "$afd" ] && exec {afd}>&-
      [ -n "$wfd" ] && exec {wfd}>&-
      return 0
    fi
    # ahead of the wide slots (477 T358): the coordinator's build takes `ahead` where it can; any call not holding it, where another holds it, is behind
    behind=
    # the wide and room slots open at this look: under a limit that lowers the count, the counted ones left and no room slot (489 T76)
    open=$((wide + room))
    if [ -z "${KARO_BUILD_SLOTS:-}" ]; then
      _build_slot_limit "$dir"; now=$(_build_slot_wide "$wide"); [ "$now" -lt "$wide" ] && open=$now
    fi
    if [ -n "$ahead" ] && [ -z "$afd" ] && { exec {afd}<> "$dir/ahead"; } 2>/dev/null; then
      if flock -n "$afd" 2>/dev/null; then printf '%s\n' "$who" > "$dir/ahead"; else exec {afd}>&-; afd=; fi
    fi
    [ -z "$afd" ] && _build_slot_ahead_held "$dir" && behind=1
    for f in "${files[@]}"; do
      [ -n "$behind" ] && [ "${f%%-*}" = slot ] && [ "${f#slot-}" -lt "$wide" ] && continue
      [ "${f%%-*}" = slot ] && [ "${f#slot-}" -ge "$open" ] && continue
      # (the group's redirection, not exec's: `exec {fd}<> f 2>/dev/null` would send the shell's stderr to /dev/null for good)
      if ! { exec {fd}<> "$dir/$f"; } 2>/dev/null; then
        [ -n "$afd" ] && exec {afd}>&-
        [ -n "$wfd" ] && exec {wfd}>&-
        echo "l7r-tools: no build slot to take (cannot open $dir/$f) - this tool build runs without one (feature 461 T207)" >&2
        _build_slot_join "$tokens" "$critical" "$gate" "$tree"; return 0
      fi
      if flock -n "$fd" 2>/dev/null; then
        [ -n "$afd" ] && exec {afd}>&-
        [ -n "$wfd" ] && exec {wfd}>&-
        printf '%s\n' "$who" > "$dir/$f"
        BUILD_SLOT_FD=$fd BUILD_SLOT_KIND=wide; [ "${f%%-*}" = small ] && BUILD_SLOT_KIND=small
        [ "${f%%-*}" = critical ] && BUILD_SLOT_KIND=critical
        export KARO_BUILD_SLOT_HELD=1
        place=${f%%-*}
        # a room slot's mark names its place, as slot.rs's `mark_as` does: `room`, and `room-2` for any past the first
        if [ "$place" = slot ] && [ "${f#slot-}" -ge "$wide" ]; then place=room; [ "${f#slot-}" -gt "$wide" ] && place=room-2; fi
        [ -n "${BUILD_SLOT_STORE:-}" ] || _build_slot_mark "$dir" "$place" "$who" "$tree" "$name" "$step"
        [ -n "$BUILD_SLOT_T0" ] && BUILD_SLOT_T1=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
        _build_slot_join "$tokens" "$critical" "$gate" "$tree"
        [ -n "${BUILD_SLOT_STORE:-}" ] || return 0
        # PROCESS: NONE - the line was left, no setting
        if [ -n "${BUILD_SLOT_OUT:-}" ] || ! tool_store_claim; then build_slot_drop; BUILD_SLOT_OUT=1; return 0; fi
        _build_slot_mark "$dir" "$place" "$who" "$tree" "$name" "$step"
        return 0
      fi
      exec {fd}>&-
    done
    now=${EPOCHREALTIME/[.,]/}
    _build_slot_waits "$who"
    [ -n "$BUILD_SLOT_T0" ] || BUILD_SLOT_T0=$(_build_slot_s "$began")
    # A CRITICAL BUILD WAITS IN THE OPEN (477 T706): while it waits it holds `critical-wait` beside the slots, which a run
    # keeping its place between builds reads and gives that up (`slot/critical.rs`'s `WAIT`); let go at its take or its end
    if [ "$crit" -gt 0 ] && [ -z "$wfd" ] && { exec {wfd}<> "$dir/critical-wait"; } 2>/dev/null; then
      if flock -n "$wfd" 2>/dev/null; then printf '%s\n' "$who" > "$dir/critical-wait"; else exec {wfd}>&-; wfd=; fi
    fi
    # past the ceiling only where no holder is a live compile of another process (477 T628, `_build_slot_live`)
    if [ $((now - began)) -ge $((ceiling * 1000000)) ] && ! _build_slot_live "$dir" "${files[@]}"; then
      [ -n "$afd" ] && exec {afd}>&-
      [ -n "$wfd" ] && exec {wfd}>&-
      BUILD_SLOT_T1=$(_build_slot_s "$now")
      echo "l7r-tools: waited $(((now - began) / 1000000)) s on a build slot, the ceiling - this tool build runs without one; held by: $(_build_slot_holders "$dir" "${files[@]}")${behind:+; waiting ahead: $(_build_slot_holders "$dir" ahead)}" >&2
      _build_slot_join "$tokens" "$critical" "$gate" "$tree"
      return 0
    fi
    if [ $((now - began)) -ge "$next" ]; then
      echo "l7r-tools: waiting on a build slot, $(((now - began) / 1000000)) s so far (feature 461 T207); held by: $(_build_slot_holders "$dir" "${files[@]}")${behind:+; waiting ahead: $(_build_slot_holders "$dir" ahead)}" >&2
      next=$((next + 60000000))
    fi
    sleep "${KARO_BUILD_SLOT_POLL:-0.5}"
  done
}

# _build_slot_leaves: true where a build still in line, for its slot or its first token, leaves it with nothing taken, BUILD_SLOT_OUT saying
# so: its binaries are kept or compile elsewhere (BUILD_SLOT_STORE, 497 T90)
_build_slot_leaves() {
  [ -n "${BUILD_SLOT_STORE:-}" ] && tool_store_settled && BUILD_SLOT_OUT=1
}

# _build_slot_live <dir> <file>...: true where a held file's signature names the pid (`(pid <n>`) of another process in whose tree a
# cargo, rustc or clippy-driver runs - a LIVE holder, which a call past the ceiling waits out; a holder gone, unnamed or with no
# compiler of its own (hung) is none (477 T628's plan review: the escape is from a hung holder only, `slot/hung.rs` says why);
# nor is the last signer of a slot nobody holds, whose words stay in the file (S1680)
_build_slot_live() {
  local dir=$1 f line pids=(); shift
  for f in "$@"; do
    [ -r "$dir/$f" ] && read -r line < "$dir/$f" || continue
    [[ $line =~ \(pid\ ([0-9]+) ]] || continue
    [ "${BASH_REMATCH[1]}" = "$$" ] && continue
    flock -s -n "$dir/$f" true 2>/dev/null && continue
    pids+=("${BASH_REMATCH[1]}")
  done
  [ "${#pids[@]}" -gt 0 ] && _build_slot_compiling "${pids[@]}"
}

# _build_slot_compiling <pid>...: true where a cargo, rustc or clippy-driver runs as, or under, one of them
_build_slot_compiling() {
  ps -e -o pid=,ppid=,comm= 2>/dev/null | awk -v roots="$*" '
    BEGIN { n = split(roots, r, " "); for (i = 1; i <= n; i++) live[r[i]] = 1 }
    { pid[NR] = $1; pp[NR] = $2; c[NR] = $3 }
    END {
      do { grew = 0; for (i = 1; i <= NR; i++) if (!(pid[i] in live) && (pp[i] in live)) { live[pid[i]] = 1; grew = 1 } } while (grew)
      for (i = 1; i <= NR; i++) if ((pid[i] in live) && (c[i] == "cargo" || c[i] == "rustc" || c[i] == "clippy-driver")) exit 0
      exit 1
    }'
}

# _build_slot_orphans <dir> <pid at the last look>...: A TOKEN NOBODY BUILDS ON IS TAKEN BACK (497 T12; `slot/orphan.rs` has the rule
# and its why, this the same for the shell's waiters) - one look: each process holding the lock on a token file there, its working
# directory deleted and no compiler under it, nor under any process above it that holds a token too, is in _BUILD_SLOT_ORPHANS; one
# that was so at the last look is ended by SIGTERM and said
# PROCESS: COMPILER_PLACES_SHARED.abandoned_place_taken_back
_build_slot_orphans() {
  local dir=$1 fd pid at holders=" " parent found=() last; shift
  last=" $* "
  while IFS= read -r fd; do
    pid=${fd#/proc/} pid=${pid%%/*}
    case ${fd##*/}:$(readlink "$fd" 2>/dev/null) in *:"$dir"/token-quick) ;; *:"$dir"/token-*[!0-9]*) continue ;; esac
    grep -q 'FLOCK.*WRITE' "/proc/$pid/fdinfo/${fd##*/}" 2>/dev/null || continue
    case $holders in *" $pid "*) ;; *) holders+="$pid " ;; esac
  done < <(find /proc/[0-9]*/fd -maxdepth 1 -lname "$dir/token-*" 2>/dev/null)
  _BUILD_SLOT_ORPHANS=()
  for pid in $holders; do
    [ "$pid" -gt 1 ] && [ "$pid" != "$$" ] && [ "$pid" != "$BASHPID" ] || continue
    at=$(readlink "/proc/$pid/cwd" 2>/dev/null)
    [[ $at == *" (deleted)" ]] && [ ! -e "$at" ] || continue
    found=() parent=$pid
    while [[ $holders == *" ${parent:-none} "* ]]; do
      found+=("$parent"); parent=$(ps -o ppid= -p "$parent" 2>/dev/null); parent=${parent//[[:space:]]/}
    done
    _build_slot_compiling "${found[@]}" && continue
    _BUILD_SLOT_ORPHANS+=("$pid")
    case $last in *" $pid "*) kill "$pid" 2>/dev/null \
      && echo "l7r-tools: a compiler token taken back: pid $pid ended, its directory deleted and no compiler under it (497 T12)" >&2 ;; esac
  done
  return 0
}

# _build_slot_ahead_held <dir>: true where a build waits ahead (477 T358) - `ahead` held by a waiter's exclusive lock at this look (the
# look's own lock shared, so a look a forked child keeps until its exec is no waiter to the next, 483 T26); no file, or
# one that cannot be opened, is none ahead (a throughput rule, never a refusal)
_build_slot_ahead_held() {
  local afd2
  [ -e "$1/ahead" ] || return 1
  { exec {afd2}<> "$1/ahead"; } 2>/dev/null || return 1
  if flock -s -n "$afd2" 2>/dev/null; then exec {afd2}>&-; return 1; fi
  exec {afd2}>&-; return 0
}

# build_slot_ahead_of <tree>: BUILD_SLOT_AHEAD `ahead` where <tree> is the tree its registry holds under `coordinator` (the
# coordinating session's, 477 T358), else empty - read as `tool-source.sh` reads the registry, with no process started
# PROCESS: COMPILER_PLACES_SHARED.coordinator_waits_ahead
build_slot_ahead_of() {
  BUILD_SLOT_AHEAD=
  declare -F tools_coordinator > /dev/null || . "${BASH_SOURCE[0]%/*}/tool-source.sh"
  tools_common_of "$1"; [ -n "$TOOLS_COMMON" ] || return 0
  tools_coordinator "$TOOLS_COMMON"
  [ -n "$TOOLS_COORD" ] && [ "$TOOLS_COORD" = "$1" ] && BUILD_SLOT_AHEAD=ahead
  return 0
}

# _build_slot_gate <dir> <tree> <name> <step>: true where this build is a builder's gate build that goes first (499 T57) - an
# `karo-gate` tool build in a builder's pool tree (`<common>/.worktrees/b<N>`), or any tool build BUILD_SLOT_FIRST marks (511 T22), unless the word `off` stands in `KARO_BUILD_GATE_FIRST`
# or, without it, in `gate-first` beside the slots. It takes no token or slot kept for promotion
# PROCESS: COMPILER_PLACES_SHARED.gate_build_first
_build_slot_gate() {
  local word=${KARO_BUILD_GATE_FIRST:-}
  [ -n "${word//[[:space:]]/}" ] || { read -r word < "$1/gate-first"; } 2>/dev/null
  [ "${word//[[:space:]]/}" != off ] && [ "$4" = tool-build ] || return 1
  [ -n "${BUILD_SLOT_FIRST:-}" ] && return 0
  [ "$3" = karo-gate ] || return 1
  case ${2%/} in */.worktrees/b[0-9]|*/.worktrees/b[0-9][0-9]) return 0 ;; esac
  return 1
}

# build_slot_critical_of <tree>: BUILD_SLOT_CRITICAL, the mark this build of <tree>'s tool runs under - the run's own
# `KARO_BUILD_CRITICAL`, else `1` where the repair the tree's builder holds is one promotion waits for (494 T58), asked of develop's good
# `karo-rust` (`critical`; `slot/critical.rs` has the rule and its why). Never under a
# holder's mark, and empty where that build is missing or too old to know the word. The caller hands it to `build_slot_take` alone.
# Off the critical path, a builder's tree's build yields the CPU (501 T37, `nice.rs`): the launcher ($$) lowered by `karo-rust nice`,
# its build inheriting it - asked only of a build that knows the word (its knob's name in the binary), never of an older one.
# It sets BUILD_SLOT_FIRST too: 1 where no such mark stands and the tree is held by one of the priority's first (`first`, 511 T22).
# PROCESS: COMPILER_PLACES_SHARED.awaited_is_critical
build_slot_critical_of() {
  local ask=${KARO_TOOLS_DIR:-${real:-$HOME}/.cache/l7r-tools}/running/karo-rust
  [ -x "$ask" ] || ask=${ask%/running/*}/good/karo-rust
  BUILD_SLOT_CRITICAL=${KARO_BUILD_CRITICAL:-} BUILD_SLOT_FIRST=
  [ -z "${BUILD_SLOT_CRITICAL//[[:space:]]/}" ] && [ -z "${KARO_BUILD_SLOT_HELD:-}" ] && [ -x "$ask" ] || return 0
  KARO_GATE_TREE=$1 "$ask" critical < /dev/null > /dev/null 2>&1 && BUILD_SLOT_CRITICAL=1
  [ -z "$BUILD_SLOT_CRITICAL" ] && KARO_GATE_TREE=$1 "$ask" first < /dev/null > /dev/null 2>&1 && BUILD_SLOT_FIRST=1
  [ -z "$BUILD_SLOT_CRITICAL" ] && grep -q KARO_BUILDER_NICE "$ask" 2>/dev/null \
    && KARO_GATE_TREE=$1 "$ask" nice "$$" < /dev/null > /dev/null 2>&1
  return 0
}

# build_slot_drop: the slot let go (the build ended), and the mark with it; the token pool left (477 T707: the fifo removed, its
# broker waited for, the first token freed), BUILD_SLOT_LENT the most tokens that broker held at once (its `<fifo>.lent`,
# 0 where it lent none, empty where no broker ran: 499 T55, for the build's Phase line); the caller's own CARGO_BUILD_JOBS, CARGO_MAKEFLAGS and MAKEFLAGS put back
build_slot_drop() {
  local v w
  if [ -n "${BUILD_SLOT_FD:-}" ]; then exec {BUILD_SLOT_FD}>&-; BUILD_SLOT_FD=; unset KARO_BUILD_SLOT_HELD; fi
  if [ -n "${BUILD_SLOT_BROKER:-}" ]; then
    rm -f "$BUILD_SLOT_FIFO" "$BUILD_SLOT_FIFO.tick"; wait "$BUILD_SLOT_BROKER" 2>/dev/null
    BUILD_SLOT_LENT=0; { read -r BUILD_SLOT_LENT < "$BUILD_SLOT_FIFO.lent"; } 2>/dev/null; rm -f "$BUILD_SLOT_FIFO.lent"
    case $BUILD_SLOT_LENT in ""|*[!0-9]*) BUILD_SLOT_LENT=0 ;; esac
    BUILD_SLOT_BROKER= BUILD_SLOT_FIFO=
  fi
  if [ -n "${BUILD_SLOT_TOKEN:-}" ]; then exec {BUILD_SLOT_TOKEN}>&-; BUILD_SLOT_TOKEN=; fi
  if [ -n "${BUILD_SLOT_TURN:-}" ]; then exec {BUILD_SLOT_TURN}>&-; BUILD_SLOT_TURN=; fi
  for v in ${_BUILD_SLOT_SAVED:-}; do
    w=_BUILD_SLOT_WAS_$v
    if [ -n "${!w+x}" ]; then export "$v=${!w}"; else unset "$v"; fi
    unset "$w"
  done
  unset _BUILD_SLOT_SAVED
  return 0
}

# _build_slot_set <var> [value]: <var> exported at <value> for the build about to start, or unset with none; the caller's own value
# kept, once, for build_slot_drop
_build_slot_set() {
  local v=$1 w=_BUILD_SLOT_WAS_$1
  case " ${_BUILD_SLOT_SAVED:-} " in
    *" $v "*) ;;
    *)
      _BUILD_SLOT_SAVED="${_BUILD_SLOT_SAVED:-}${_BUILD_SLOT_SAVED:+ }$v"
      if [ -n "${!v+x}" ]; then printf -v "$w" %s "${!v}"; else unset "$w"; fi ;;
  esac
  if [ $# -gt 1 ]; then export "$v=$2"; else unset "$v"; fi
}

# _build_slot_lent <dir>: THE POLICY (494 T22, `slot/policy.rs` says why): true at `tokens`, the default - a build waits for no place, only
# for its first token, and grows by the lane's and the critical path's idle ones; false where `KARO_BUILD_POLICY`, or without it the file
# `policy` beside the slots, says `places`: four wide places and nothing lent.
_build_slot_lent() { _build_slot_word "$1"; [ "$_BUILD_SLOT_WORD" != places ]; }

# _build_slot_word <dir>: the policy's word in _BUILD_SLOT_WORD, empty where none is given (`policy.rs`' `word`)
_build_slot_word() {
  local word=${KARO_BUILD_POLICY:-}
  [ -n "${word//[[:space:]]/}" ] || { [ -r "$1/policy" ] && read -r word < "$1/policy"; }
  _BUILD_SLOT_WORD=${word//[[:space:]]/}
}

# WHY CARGO COMPILES EACH CRATE (S1750): cargo says so only in its log, on stderr, asked by CARGO_LOG="$CARGO_WHY" on the build's own call;
# it counts neither as a change. The same words as `ASK` in `rust/gate/crates/rustc_base/src/why.rs`, whose `of_file` reads the lines.
CARGO_WHY=cargo::core::compiler::fingerprint=info
# cargo_log_apart <stderr file> <json file>: that log's lines moved out of a build's stderr onto the end of its file of cargo's messages,
# which `--cargo-json` names, and the causes cargo gives under an error line of the log dropped: what is left is cargo's own words. A gate
# binary built before this passes the lines by.
# PROCESS: GATE_TIME_ATTRIBUTED.units_named
cargo_log_apart() {
  [ -s "$1" ] || return 0
  awk -v mark=' cargo::core::compiler::fingerprint: ' -v to="$2" '
    (i = index($0, mark)) { said = substr($0, i + length(mark)); sub(/^ +/, "", said); causes = index(said, "err: ") == 1; print >> to; next }
    causes && ($0 == "" || $0 == "Caused by:" || /^    /) { next }
    { causes = 0; print }' "$1" > "$1.words" && cat "$1.words" > "$1"
  rm -f "$1.words"
}

# build_slot_writer <target directory> <the tools' directory>: the gate binary that writes a build's `Phase` line: a test's own
# (KARO_TOOL_PHASE_GATE), else, for a real cargo, the kept one, and the target directory's only where none is kept; none for a test's
# stand-in cargo. The kept one comes first because a builder's tree makes no `tool/karo-gate` any more, and the one an old build left there
# files by the rules of its day: a line it wrote for a standalone task named no task, and lay in no feature's log.
# PROCESS: HOOK_EVENTS_LOGGED.own_task_filed
build_slot_writer() {
  local gate=${KARO_TOOL_PHASE_GATE:-}
  if [ -z "$gate" ] && [ -n "$BUILD_SLOT_REAL" ]; then
    gate=$2/running/karo-gate; [ -x "$gate" ] || gate=$2/good/karo-gate; [ -x "$gate" ] || gate=$1/tool/karo-gate
  fi
  printf '%s\n' "$gate"
}

# build_slot_phase <gate binary> <root> <t0> <code> <name> [feature] [task] [step]: the build's `Phase` line (src rust, step <step>, default
# `tool-build` - `guard-cases` for `tests/hooks/guard-cases.sh`, 470 T78, the step its start mark names - its `name` the binary
# built, its span <t0> to now), after its `slot-wait` line where it waited (code 1 where it ran without a slot) - written through the gate's
# one writer (`measure event-log phase`), which `make task-time` books: `slot-wait` as waiting, `tool-build` as compile. None where the
# gate binary is not there to write it. UNDER A HOLDER'S MARK (`build_slot_take` took no slot: a check's cargo - a test binary `make
# rust-test` started - ran the launcher) the line is still written, marked `--nested` and with no wait, its holder's step spanning it:
# `make task-time` books the nested span compile and the holder's step only the rest, and never counts it loose beside its holder.
# WHY (461 T219): T207 wrote none here, so 461 T218's land test, which rebuilt the tree's karo-gate inside `make rust-test` (136 s, 15
# rustc, 3.61 GiB, T214's census 2026-11-30), was booked as that test step and never showed as tool-build.
# AN OWNER (470 T74): <feature> [<task>] as the sixth and seventh words file the lines there (`--feature`, `--task`) - a SHARED build's,
# whose root's feature.json names whichever feature started last; a tree's own build passes none and is filed by the writer's chain.
# WHY IT WAS TOLD WIDE (497 T46): BUILD_SLOT_WHY, where the build's telling left one, as the lines' `wide` field; a gate binary built
# before the word refuses the call whole, writing nothing, and is asked again without it.
# WHAT IT COMPILED AND THE TOKENS IT HAD (499 T55): BUILD_SLOT_CARGO_JSON, the launcher's file of cargo's JSON lines, as `--cargo-json`
# and BUILD_SLOT_LENT, the drop's count, as `--tokens-lent`, on the build's own line (`rebuilt`, `tokens_lent`); a gate binary built
# before them is asked again with `--wide` alone, then with neither. WHY NO KEPT BUILD RAN (499 T84): BUILD_SLOT_KEPT_WHY, the launcher's
# reason (`tool-source.sh`'s `tools_beside`), as `--kept-why`, the line's `kept_why`, asked with them. THE LINE IT STOOD IN (S1860):
# BUILD_SLOT_LINE, `_build_slot_join`'s, as `--line`, on the wait's own line, asked with them.
build_slot_phase() {
  local gate=$1 root=$2 t0=$3 code=$4 name=$5 owner=${6:-} task=${7:-} step=${8:-tool-build} spans=() nested=()
  [ -n "$gate" ] && [ -x "$gate" ] || return 0
  [ -n "${BUILD_SLOT_UNDER:-}" ] && nested=(--nested)
  [ -n "$owner" ] && nested+=(--feature "$owner")
  [ -n "$owner" ] && [ -n "$task" ] && nested+=(--task "$task")
  [ -n "$BUILD_SLOT_T0" ] && spans+=("slot-wait:$BUILD_SLOT_T0:${BUILD_SLOT_T1:-$BUILD_SLOT_T0}:$([ "$BUILD_SLOT_KIND" = none ] && echo 1 || echo 0)")
  spans+=("$step:$t0:$(_build_slot_s "${EPOCHREALTIME/[.,]/}"):$code:$name")
  local wide=() built=()
  [ -n "${BUILD_SLOT_WHY:-}" ] && wide=(--wide "$BUILD_SLOT_WHY")
  [ -n "${BUILD_SLOT_CARGO_JSON:-}" ] && built=(--cargo-json "$BUILD_SLOT_CARGO_JSON")
  [ -n "${BUILD_SLOT_LENT:-}" ] && built+=(--tokens-lent "$BUILD_SLOT_LENT")
  [ -n "${BUILD_SLOT_KEPT_WHY:-}" ] && built+=(--kept-why "$BUILD_SLOT_KEPT_WHY")
  [ -n "$BUILD_SLOT_T0" ] && [ -n "${BUILD_SLOT_LINE:-}" ] && built+=(--line "$BUILD_SLOT_LINE")
  [ "${#built[@]}" -gt 0 ] \
    && "$gate" measure event-log phase --root "$root" --src rust "${nested[@]}" "${spans[@]}" "${wide[@]}" "${built[@]}" < /dev/null > /dev/null 2>&1 && return 0
  [ "${#wide[@]}" -gt 0 ] \
    && "$gate" measure event-log phase --root "$root" --src rust "${nested[@]}" "${spans[@]}" "${wide[@]}" < /dev/null > /dev/null 2>&1 && return 0
  "$gate" measure event-log phase --root "$root" --src rust "${nested[@]}" "${spans[@]}" < /dev/null > /dev/null 2>&1 || true
}

# _build_slot_mark <dir> <place> <who> <tree> <name> <step>: THE HOLD'S START MARK (feature 470 T49) - one JSON line appended to
# <dir>/holds.jsonl at the take, the line `rust/gate/crates/rustc/src/rustc/slot/mark.rs` writes for a check's cargo (its header says
# why and how a reader joins it to the Phase line that closes it), here its step (`tool-build`; `guard-cases` for `tests/hooks/guard-cases.sh`,
# whose Phase line closes it since 470 T78), `name` the binary and `who` the slot's signature. WHY: a step's Phase line is written at its end, so a build the memguard killed wrote none and no census saw it (the
# 2026-12-02 01:40:20Z kill, `docs/process/COMPILER_PLACES_SHARED/measurements/2026-12-02/470-t45-holder-peaks/results.md`). The file is moved aside to holds.1.jsonl
# past 4 MiB, as mark.rs moves it; a mark that cannot be written is skipped. Its `make` is the outermost make's first goal
# (`_build_slot_make`), as the Phase writer reads it.
_build_slot_mark() {
  local dir=$1 slot=wide file=$1/holds.jsonl size t0 us=${EPOCHREALTIME/[.,]/} make
  case $2 in small|critical|room|room-2) slot=$2 ;; esac
  size=$(stat -c %s "$file" 2>/dev/null || echo 0)
  [ "$size" -ge 4194304 ] && mv -f "$file" "$dir/holds.1.jsonl" 2>/dev/null
  TZ=UTC printf -v t0 '%(%Y-%m-%dT%H:%M:%S)T.%03dZ' "$((us / 1000000))" "$(((us % 1000000) / 1000))"
  make=$(_build_slot_make)
  printf '{"ev":"Hold","src":"rust","t0":"%s","clone":"%s","make":"%s","step":"%s","name":"%s","pid":%s,"slot":"%s","who":"%s"}\n' \
    "$t0" "$(_build_slot_json "$4")" "$(_build_slot_json "$make")" "$(_build_slot_json "$6")" "$(_build_slot_json "$5")" "$$" "$slot" "$(_build_slot_json "$3")" \
    >> "$file" 2>/dev/null || true
}

# _build_slot_token_mark <dir> <token> [<tree>]: the first token a build took, `token-quick` or `token-<i>`, named by one `Token` line in <dir>'s
# holds.jsonl, as `slot/mark.rs`' `token` writes it (499 T30: the start mark comes before the token, so it cannot name it); joined to its
# hold by `pid`, the first such line at or after the hold's `t0`
_build_slot_token_mark() {
  local file=$1/holds.jsonl t0 us=${EPOCHREALTIME/[.,]/} make
  TZ=UTC printf -v t0 '%(%Y-%m-%dT%H:%M:%S)T.%03dZ' "$((us / 1000000))" "$(((us % 1000000) / 1000))"
  make=$(_build_slot_make)
  printf '{"ev":"Token","src":"rust","t0":"%s","clone":"%s","make":"%s","pid":%s,"token":"%s"}\n' \
    "$t0" "$(_build_slot_json "${3:-}")" "$(_build_slot_json "$make")" "$$" "$2" >> "$file" 2>/dev/null || true
}

# _build_slot_json <text>: the text as a JSON string's inside (its backslashes, quotes and line ends escaped)
_build_slot_json() { local s=${1//\\/\\\\}; s=${s//\"/\\\"}; s=${s//$'\n'/\\n}; printf '%s' "$s"; }

# _build_slot_make: the outermost make above this shell's first goal - its first word neither a flag nor an assignment, a flag's
# argument (-C, -f, -I, -o, -W) skipped - or nothing where no make is above it
_build_slot_make() {
  local pid=$PPID goal= stat args a skip fields
  while [ "${pid:-0}" -gt 1 ] && [ -r "/proc/$pid/cmdline" ]; do
    mapfile -d '' -t args < "/proc/$pid/cmdline" 2>/dev/null
    if [ "${args[0]##*/}" = make ]; then
      goal= skip=
      for a in "${args[@]:1}"; do
        if [ -n "$skip" ]; then skip=; continue; fi
        case $a in -C|-f|-I|-o|-W) skip=1 ;; -*|*=*) ;; *) goal=$a; break ;; esac
      done
    fi
    read -r stat < "/proc/$pid/stat" 2>/dev/null || break
    read -ra fields <<< "${stat##*) }"; pid=${fields[1]:-0}
  done
  printf '%s' "$goal"
}

# _build_slot_s <microseconds>: the same instant in seconds, as the phase writer reads it
_build_slot_s() { printf '%s.%06d' "$(($1 / 1000000))" "$(($1 % 1000000))"; }

# _build_slot_holders <dir> <file>...: who signed each slot HELD at this look, each with its class (477 T706: check-2996's line named two
# builds by their signatures alone, and the free slots' old signers beside them), for a waiter's line
_build_slot_holders() {
  local dir=$1 f line out=; shift
  for f in "$@"; do
    [ -r "$dir/$f" ] && read -r line < "$dir/$f" && [ -n "$line" ] || continue
    flock -s -n "$dir/$f" true 2>/dev/null && continue
    out+="${out:+; }[$(_build_slot_class "$line")] $line"
  done
  printf '%s' "${out:-nobody signed}"
}

# _build_slot_class <signature>: the holder's class, as `slot.rs`'s `class` reads it - `tool
# build` (`cargo build --profile tool`, or `dev` for a builder's cheap one), else `check` (a run of the checks: a builder's, the tier's, the gate's)
_build_slot_class() {
  case $1 in
    *"cargo build --profile "*) printf 'tool build' ;;
    *) printf 'check' ;;
  esac
}

# (the last command, so a copy that lacks the file fails the launcher's `.` as a missing library does)
. "${BASH_SOURCE[0]%/*}/build-slot-pool.sh"
