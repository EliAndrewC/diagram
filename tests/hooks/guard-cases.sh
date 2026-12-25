#!/usr/bin/env bash
# guard-cases.sh - run the named case tests of the guard crate (feature 449 T050): the four guards whose cases are structured payloads keep them as crate tests
# (`rust/guard/src/guards/case_tables.rs`), and each of their suites comes here so that `make hooks-test` still answers for it.
# GUARD_EDIT_OK: feature 449 T050 - the shared runner's replacement.
#
# Usage: guard-cases.sh <test name> [<test name>...]   (L7R_GUARD_CARGO: the cargo run, a test's seam, as `l7r-guard.sh` reads it)
set -uo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
tree=${here%/tests/hooks}
# A suite may move HOME; the real home, from the password database, pins cargo and its target directory, as `guard-shim.sh` does.
real=$(getent passwd "$(id -u)" | cut -d: -f6)
export RUSTUP_HOME="${RUSTUP_HOME:-$real/.rustup}" CARGO_HOME="${CARGO_HOME:-$real/.cargo}"
export CARGO_TARGET_DIR="${L7R_GUARD_TARGET:-$real/.cache/l7r-cargo-target/${tree##*/}}"
cargo=${L7R_GUARD_CARGO:-cargo}; [ -z "${L7R_GUARD_CARGO:-}" ] && [ -x "$real/.cargo/bin/cargo" ] && cargo="$real/.cargo/bin/cargo"
# A WIDE BUILD SLOT, waited for in the wide queue (470 T44, `scripts/hooks/lib/build-slot.sh`): this compile took none - 12-15 runs of
# 30 s or more from 2026-12-01T12Z to 12-02T10Z, up to 175 s, 73.5 min together (470 T42). The slot's file stays open across the exec,
# so the test run holds it to its end; under a holder's mark (a check's cargo ran this suite) none is taken. The slots are the
# account's (`HOME=$real`), whatever HOME the suite moved to.
# ITS PHASE LINE (470 T78): the script exec'd cargo, so no `Phase` line ever closed the start mark the take writes - 24 of 1,271 marks
# 2026-12-02 19:00Z-23:15Z (470 T75's tally) - and `make holder-peaks` read no span and no kill for them. Now cargo runs as a child; at
# its end the slot is let go and the line written (step `guard-cases`, name `l7r_guard`: the mark's join key), and cargo's code is the
# script's. A test's stand-in cargo (`build_slot_cargo`, 497 T54) writes a line only where it names its own writer (L7R_TOOL_PHASE_GATE),
# as `l7r-guard.sh` does.
. "$tree/scripts/hooks/lib/build-slot.sh"
t0=${EPOCHREALTIME/,/.}
build_slot_cargo "$cargo"
BUILD_SLOT_TARGET=$CARGO_TARGET_DIR/debug HOME=$BUILD_SLOT_HOME build_slot_take "${tree##*/} (pid $$): cargo test -p l7r_guard --lib $*" "" "$tree" l7r_guard guard-cases
"$cargo" test -q --manifest-path "$tree/rust/Cargo.toml" -p l7r_guard --lib -- "$@"
rc=$?
build_slot_drop
gate=${L7R_TOOL_PHASE_GATE:-}
if [ -z "$gate" ] && [ -n "$BUILD_SLOT_REAL" ]; then
  gate=$CARGO_TARGET_DIR/tool/l7r-gate; [ -x "$gate" ] || gate=${L7R_TOOLS_DIR:-$real/.cache/l7r-tools}/good/l7r-gate
fi
build_slot_phase "$gate" "$tree" "$(_build_slot_s "${t0/./}")" "$rc" l7r_guard "" "" guard-cases
exit "$rc"
