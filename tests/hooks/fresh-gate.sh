# fresh-gate.sh - sourced by the suites whose fixtures run the real gate through a call that takes a build as it stands: `name_fresh_gate
# <what>` exports this tree's fresh karo-gate, built here where stale, and fails the suite, naming <what>, where it does not build.
#
# WHY (464 T135, repair r76): under `KARO_GATE_STALE_OK=1` the launcher runs whatever binary the tree holds. Run by itself,
# test-sync-with-main.sh met one older than the command it tests; a pool tree's stood four days old on 2026-12-26, and knew the review
# ledger and the session claims at the places they had left: 8 checks red there and one in test-clone-sync-hooks.sh (S1933).
# `make hooks-test` names the run's fresh build and says so by KARO_GATE_FRESH_ALL. One named without it is no run's: the lane's runner
# starts each builder with develop's `good/` build named, which such a call passes over.
name_fresh_gate() {
  [ -z "${KARO_GATE_FRESH_ALL:-}" ] || [ -z "${KARO_GATE_FRESH:-}" ] || return 0
  unset KARO_GATE_FRESH
  KARO_GATE_FRESH=$(KARO_GATE_PRINT_FRESH=1 "$HERE/../../scripts/gates/karo-gate.sh" </dev/null) \
    || { echo "FAIL  this tree's karo-gate does not build, so $1 cannot be tested"; exit 1; }
  export KARO_GATE_FRESH KARO_GATE_FRESH_ALL=1
}
