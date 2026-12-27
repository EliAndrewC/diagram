#!/usr/bin/env bash
# PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_under_make
# A suite's call of an operation that refuses to run outside make (`rust/gate/crates/core/src/via_make.rs`, its list). The operation asks
# for a make standing in the tree of the gate it is, which a fixture's repository is not; and a suite is cut loose from the make that
# started it, so the call has a make of its own, in this directory, which holds no Makefile; `-r`, or make's own rule for a script writes
# one here from `makefile.sh`. With this file sourced:
#
#   under_make "$STAMP" plan split 461      where it is called, with its environment, its input and its exit code
UNDER_MAKE_AT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
under_make() {
  local said rc; said=$(mktemp)
  # the operation's own makes take no flag of this one's; its exit code goes round make, which answers 2 for every failure
  UNDER_MAKE_CWD=$PWD UNDER_MAKE_RUN=$(printf '%q ' "$@") UNDER_MAKE_RC=$said env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL \
    make -rs --no-print-directory -C "$UNDER_MAKE_AT" --eval='SHELL := /bin/bash
under-make: ; @unset MAKEFLAGS MFLAGS MAKELEVEL; cd "$$UNDER_MAKE_CWD" && eval "$$UNDER_MAKE_RUN"; echo $$? > "$$UNDER_MAKE_RC"' under-make
  rc=$(cat "$said"); rm -f "$said"
  return "${rc:-1}"
}
