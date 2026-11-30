#!/usr/bin/env bash
# build-slot.sh - THE TOOL BUILDS TAKE A BUILD SLOT AND WRITE A PHASE LINE (feature 461 T207). Sourced by the three launchers that run
# `cargo build --profile tool`: `scripts/gates/l7r-gate.sh` (l7r-gate, l7r-rust and the other tool binaries, on a make after the tree's
# gate or guard sources moved), `scripts/hooks/l7r-guard.sh`'s detached guard build, and `tool-source.sh`'s refresh of develop's tools.
#
# WHY: the checks' cargo calls each hold one of the machine's build slots (`rust/gate/crates/rustc/src/rustc/slot.rs`, 451 T284), but
# these builds took none and wrote no `Phase` line. Measured 2026-11-29 (`dev/measurements/2026-11-29/461-t162-builds/results.md`, a
# live census 19:59Z-20:33Z): 24.6% of compiler-process looks, up to 10 rustc and 1.49 GiB at once unslotted; and after 464 T62 moved
# the clone's and the hooks' tools to one shared build of develop's tip, that refresh was the largest unslotted build of all (T207's
# census, 2026-11-29 22:54Z on, `dev/measurements/2026-11-29/461-t207-tool-slots/results.md`).
#
# WHICH SLOT: a WIDE slot, waited for in the wide queue as a check's build is (`slot.rs`' `around`). Measured, T207's census (2026-11-29
# 22:54Z-23:08Z, 416 looks every 2 s, `dev/measurements/2026-11-29/461-t207-tool-slots/results.md`): one tree's tool build reached
# 11 rustc and 2.54 GiB at once (the develop refresh 10 and 2.40), past the small lane's class (1.42 GiB at the most, the 1.6 GiB of
# room `slot.rs` prices it into) and at a wide slot's 2.0 GiB. `L7R_TOOL_BUILD_SLOT=small` (a GUESS knob) takes the lane's own rule
# instead - the lane first, else a wide slot free at that instant, never a place in the wide queue (`around_small`, 451 T347, T425) -
# for when the waits in `make task-time` cost more than the memory: what would move the default is a tool build measured under 1.42.

# THE SAME FILES AND KNOBS as `slot.rs` - `~/.cache/l7r-build-slots/` (`L7R_BUILD_SLOT_DIR`), `L7R_BUILD_SLOTS` (2; 0 is no slot and no
# lane), `L7R_BUILD_SLOTS_SMALL` (1), `L7R_BUILD_SLOT_CEILING` (900 s, past it the build runs without one, said) - and the same mark:
# the cargo started under a slot carries `L7R_BUILD_SLOT_HELD`, and a launcher that finds it set (a check's cargo running the
# launcher) takes none, and writes its line marked nested, its holder's step already spanning it (461 T219). The lock is the open file's, so a launcher that dies
# frees its slot; the caller closes it (`build_slot_drop`) before it execs the tool, or the tool would hold the slot for its whole run.

# build_slot_take <who> [ceiling seconds]: a slot taken for the build about to start, waiting while every one is held (said each minute
# on stderr). Sets BUILD_SLOT_FD (the held file's descriptor, empty for none), BUILD_SLOT_KIND (wide, small or none), BUILD_SLOT_T0 and
# BUILD_SLOT_T1 (the wait's span in epoch seconds, empty where it never waited), BUILD_SLOT_UNDER (1 under a holder's mark) and exports L7R_BUILD_SLOT_HELD where one was taken.
build_slot_take() {
  local who=$1 ceiling=${2:-${L7R_BUILD_SLOT_CEILING:-900}} wide=${L7R_BUILD_SLOTS:-2} small=${L7R_BUILD_SLOTS_SMALL:-1}
  local dir=${L7R_BUILD_SLOT_DIR:-$HOME/.cache/l7r-build-slots} began now next=60000000 f fd i
  BUILD_SLOT_FD= BUILD_SLOT_KIND=none BUILD_SLOT_T0= BUILD_SLOT_T1= BUILD_SLOT_UNDER=
  [ -n "${L7R_BUILD_SLOT_HELD:-}" ] && { BUILD_SLOT_UNDER=1; return 0; }
  # a knob that is no number reads as its default, as `slot.rs` reads it
  case $wide in ''|*[!0-9]*) wide=2 ;; esac
  case $small in ''|*[!0-9]*) small=1 ;; esac
  case $ceiling in ''|*[!0-9]*) ceiling=900 ;; esac
  [ "$wide" -eq 0 ] && return 0
  if ! mkdir -p "$dir" 2>/dev/null; then
    echo "l7r-tools: no build slot to take (cannot make $dir) - this tool build runs without one (feature 461 T207)" >&2; return 0
  fi
  local files=()
  [ "${L7R_TOOL_BUILD_SLOT:-wide}" = small ] && for ((i = 0; i < small; i++)); do files+=("small-$i"); done
  for ((i = 0; i < wide; i++)); do files+=("slot-$i"); done
  began=${EPOCHREALTIME/[.,]/}
  while :; do
    for f in "${files[@]}"; do
      # (the group's redirection, not exec's: `exec {fd}<> f 2>/dev/null` would send the shell's stderr to /dev/null for good)
      if ! { exec {fd}<> "$dir/$f"; } 2>/dev/null; then
        echo "l7r-tools: no build slot to take (cannot open $dir/$f) - this tool build runs without one (feature 461 T207)" >&2; return 0
      fi
      if flock -n "$fd" 2>/dev/null; then
        printf '%s\n' "$who" > "$dir/$f"
        BUILD_SLOT_FD=$fd BUILD_SLOT_KIND=wide; [ "${f%%-*}" = small ] && BUILD_SLOT_KIND=small
        export L7R_BUILD_SLOT_HELD=1
        [ -n "$BUILD_SLOT_T0" ] && BUILD_SLOT_T1=$(_build_slot_s "${EPOCHREALTIME/[.,]/}")
        return 0
      fi
      exec {fd}>&-
    done
    now=${EPOCHREALTIME/[.,]/}
    [ -n "$BUILD_SLOT_T0" ] || BUILD_SLOT_T0=$(_build_slot_s "$began")
    if [ $((now - began)) -ge $((ceiling * 1000000)) ]; then
      BUILD_SLOT_T1=$(_build_slot_s "$now")
      echo "l7r-tools: waited $(((now - began) / 1000000)) s on a build slot, the ceiling - this tool build runs without one; held by: $(_build_slot_holders "$dir" "${files[@]}")" >&2
      return 0
    fi
    if [ $((now - began)) -ge "$next" ]; then
      echo "l7r-tools: waiting on a build slot, $(((now - began) / 1000000)) s so far (feature 461 T207); held by: $(_build_slot_holders "$dir" "${files[@]}")" >&2
      next=$((next + 60000000))
    fi
    sleep "${L7R_BUILD_SLOT_POLL:-0.5}"
  done
}

# build_slot_drop: the slot let go (the build ended), and the mark with it
build_slot_drop() {
  if [ -n "${BUILD_SLOT_FD:-}" ]; then exec {BUILD_SLOT_FD}>&-; BUILD_SLOT_FD=; unset L7R_BUILD_SLOT_HELD; fi
  return 0
}

# build_slot_phase <gate binary> <root> <t0> <code> <name>: the build's `Phase` line (src rust, step `tool-build`, its `name` the binary
# built, its span <t0> to now), after its `slot-wait` line where it waited (code 1 where it ran without a slot) - written through the gate's
# one writer (`measure event-log phase`), which `make task-time` books: `slot-wait` as waiting, `tool-build` as compile. None where the
# gate binary is not there to write it. UNDER A HOLDER'S MARK (`build_slot_take` took no slot: a check's cargo - a test binary `make
# rust-test` started - ran the launcher) the line is still written, marked `--nested` and with no wait, its holder's step spanning it:
# `make task-time` books the nested span compile and the holder's step only the rest, and never counts it loose beside its holder.
# WHY (461 T219): T207 wrote none here, so 461 T218's land test, which rebuilt the tree's l7r-gate inside `make rust-test` (136 s, 15
# rustc, 3.61 GiB, T214's census 2026-11-30), was booked as that test step and never showed as tool-build.
build_slot_phase() {
  local gate=$1 root=$2 t0=$3 code=$4 name=$5 spans=() nested=()
  [ -n "$gate" ] && [ -x "$gate" ] || return 0
  [ -n "${BUILD_SLOT_UNDER:-}" ] && nested=(--nested)
  [ -n "$BUILD_SLOT_T0" ] && spans+=("slot-wait:$BUILD_SLOT_T0:${BUILD_SLOT_T1:-$BUILD_SLOT_T0}:$([ "$BUILD_SLOT_KIND" = none ] && echo 1 || echo 0)")
  spans+=("tool-build:$t0:$(_build_slot_s "${EPOCHREALTIME/[.,]/}"):$code:$name")
  "$gate" measure event-log phase --root "$root" --src rust "${nested[@]}" "${spans[@]}" < /dev/null > /dev/null 2>&1 || true
}

# _build_slot_s <microseconds>: the same instant in seconds, as the phase writer reads it
_build_slot_s() { printf '%s.%06d' "$(($1 / 1000000))" "$(($1 % 1000000))"; }

# _build_slot_holders <dir> <file>...: who signed each slot, for a waiter's line
_build_slot_holders() {
  local dir=$1 f line out=; shift
  for f in "$@"; do [ -r "$dir/$f" ] && read -r line < "$dir/$f" && [ -n "$line" ] && out+="${out:+; }$line"; done
  printf '%s' "${out:-nobody signed}"
}
