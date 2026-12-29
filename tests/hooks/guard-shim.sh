#!/usr/bin/env bash
# guard-shim.sh - a guard's suite drives the Rust guard as it drove the shell (feature 449 plan D4, T006 decision (d)).
#
# Each suite calls `"$HOOK" <mode>` with the hook input on stdin. A link named for a ported guard - `tests/hooks/<guard>.sh` ->
# `guard-shim.sh`, standing where the suite's own path arithmetic (`$(dirname "$HOOK")/../..`) still reaches the repository - runs
# `karo-guard --only <guard> <event>` through the wrapper, which builds the binary from this tree when its sources are newer. So the
# suite's cases replay unchanged against the Rust decider, and `make hooks-test` finds a ported guard by its link.
set -uo pipefail
guard=${0##*/}
guard=${guard%.sh}
case "${1:-}" in
  pretool) event=PreToolUse ;;
  posttool) event=PostToolUse ;;
  stop) event=Stop ;;
  prompt) event=UserPromptSubmit ;;
  *) event=${1:-} ;;
esac
here=${BASH_SOURCE[0]%/*}
case "$here" in /*) ;; *) here="$(cd "$here" && pwd)" ;; esac
# A SUITE MAY MOVE HOME (tests/hooks/parts.sh gives each parallel part its own), and the wrapper finds its built binary and cargo
# under HOME - so a part would build from nothing, past its limit, and fail open (T009, 2026-11-08: 115 of 115 cases green in one
# part, about 90 failing in six). The real home, from the password database, pins both.
real=$(getent passwd "$(id -u)" | cut -d: -f6)
tree=${here%/tests/hooks}
export KARO_GUARD_TARGET="${KARO_GUARD_TARGET:-$real/.cache/l7r-cargo-target/${tree##*/}}"
[ -x "$real/.cargo/bin/cargo" ] && export KARO_GUARD_CARGO="${KARO_GUARD_CARGO:-$real/.cargo/bin/cargo}"
# A LIGHT TREE'S SUITE RUNS DEVELOP'S KEPT GUARD (500 T18, the GM 2026-12-21): the two seams above made the wrapper read a fixture and
# build the guard in a tree where nothing compiles (500 T04: 119 of 128 context-cap-hooks cases red, a build started); the tools named
# from the real home, as the wrapper's light rule reads them, keep that rule (`karo_text::builder_pool::is_light`'s names)
light=${tree##*/}; light=${light##*-}; case ${light#light} in "$light" | '' | *[!0-9]*) light= ;; esac
[ -z "$light" ] || export KARO_TOOLS_DIR="${KARO_TOOLS_DIR:-$real/.cache/l7r-tools}"
# ...and rustup's own homes, which its cargo proxy reads from HOME to choose a toolchain (T010: a suite that moves HOME left the
# build with "rustup could not choose a version of cargo to run")
export RUSTUP_HOME="${RUSTUP_HOME:-$real/.rustup}" CARGO_HOME="${CARGO_HOME:-$real/.cargo}"
# a guard's modes that are hook events under another name (feature 449 T86: the three guards' shell modes)
case "$guard:${1:-}" in
  checks-hooks:launched|checks-hooks:after) exec "$tree/scripts/hooks/karo-guard.sh" --only "$guard" PostToolUse ;;
  checks-hooks:returned) exec "$tree/scripts/hooks/karo-guard.sh" --only "$guard" SubagentStop ;;
  checks-hooks:pretool) ;;
  checks-hooks:*) echo "usage: checks-hooks.sh pretool|launched|returned|after" >&2; exit 64 ;;
  record-edit-hooks:pretool-bash) exec "$tree/scripts/hooks/karo-guard.sh" --only "$guard" PreToolUse ;;
esac
# THE STATE COMMANDS TOO RUN THE GUARD UNDER TEST: the launcher hands them to develop's guard but for a call that names its build limit, a
# suite's, so a verb or a wording a tree adds was tried on a guard without it, and answered nothing (`stop-pass`, 2026-12-24)
case "$guard" in escalation-hooks|agent-stall-hooks|finished-run-hooks) export KARO_GUARD_BUILD_SECS="${KARO_GUARD_BUILD_SECS:-45}" ;; esac
# a guard's entries that are no hook event, by guard, because `check` is not the same mode in each (T014-T017 decisions (a))
case "$guard:$event" in
  idle-tests-hooks:stagger) exec "$tree/scripts/hooks/karo-guard.sh" --idle-tests "$@" ;;
  # set-down's Stop is the background idle check (451 T183), its wait none unless a case asks
  set-down-hooks:Stop) KARO_IDLE_CHECK_SECS=${KARO_IDLE_CHECK_SECS:-0} exec "$tree/scripts/hooks/karo-guard.sh" --idle-check ;;
  # the reading of a message for a lapse with nothing that mends it is the background idle check's too (526 T43)
  escalation-hooks:lapse) KARO_IDLE_CHECK_SECS=0 exec "$tree/scripts/hooks/karo-guard.sh" --idle-check ;;
  guard-file-hooks:permit) exec "$tree/scripts/hooks/karo-guard.sh" "$@" ;;
  # asked at the tree itself: the project that lists the command is its, and a fixture lists none (532 T77)
  pair-hooks:dropped) shift; cd "$tree" && exec "$tree/scripts/gates/karo-gate.sh" dispatch-dropped "$@" ;;
  review-round-hooks:state|review-round-hooks:verdict-of) exec "$tree/scripts/hooks/karo-guard.sh" --review-round "$@" ;;
  escalation-hooks:state|escalation-hooks:arm|escalation-hooks:disarm|escalation-hooks:owe|escalation-hooks:owed|escalation-hooks:owed-done|escalation-hooks:promise-ruled|escalation-hooks:question-miss|escalation-hooks:question-misses|escalation-hooks:question-day|escalation-hooks:complaint*|escalation-hooks:stop-pass) exec "$tree/scripts/hooks/karo-guard.sh" --escalation "$@" ;;
  agent-stall-hooks:check|agent-stall-hooks:watch|agent-stall-hooks:pending|agent-stall-hooks:ack) exec "$tree/scripts/hooks/karo-guard.sh" --agent-stall "$@" ;;
  stall-watchdog-hooks:run|stall-watchdog-hooks:once) exec "$tree/scripts/hooks/karo-guard.sh" --stall-watchdog "$@" ;;
  finished-run-hooks:check|finished-run-hooks:seen|finished-run-hooks:live|finished-run-hooks:judge|finished-run-hooks:stale) exec "$tree/scripts/hooks/karo-guard.sh" --finished-run "$@" ;;
esac
exec "$tree/scripts/hooks/karo-guard.sh" --only "$guard" "$event"
