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
. "$tree/scripts/hooks/lib/build-slot.sh"
HOME=$real build_slot_take "${tree##*/} (pid $$): cargo test -p l7r_guard --lib $*" "" "$tree" l7r_guard guard-cases
exec "$cargo" test -q --manifest-path "$tree/rust/Cargo.toml" -p l7r_guard --lib -- "$@"
