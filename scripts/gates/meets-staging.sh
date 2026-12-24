#!/usr/bin/env bash
# TOOL_RECORD: make builder-checks, make crate-checks and make rust-test ask it before they compile; an escape goes to the guard log
# meets-staging.sh refuse|tell - WOULD THIS TREE'S WORK CONFLICT WITH staging's TIP? Asked before a builder compiles, as its hand-in will
# ask it after (the GM, 2026-12-23: "that is the point at which we should check for a merge conflict"). `refuse` (make builder-checks)
# exits 3 on a conflict, the one exit that stops the checks; `tell` (make rust-test, make crate-checks) prints one line and exits 0, since a
# builder in the middle of its work would resolve one busy file several times.
# The answer is rust/gate/crates/land_hand_in/src/hand_in/foreseen.rs'. No build is made or waited for, and whatever is not that answer - no
# build there is, one older than the question, git failing, the time below past - is one line, exit 0.
set -uo pipefail
LIMIT=10  # PROCESS: GUESS - the seconds the answer is waited for: a median of 1.3 at a load of 57 on 22 cores
here=$(cd "${BASH_SOURCE[0]%/*}" && pwd)
gate="$here/l7r-gate.sh"

if [ "${1:-}" = refuse ] && [ -n "${STAGING_CONFLICT_OK:-}" ]; then
  if ! printf '%s' "$STAGING_CONFLICT_OK" | L7R_GATE_AS_BUILT=1 "$gate" escape reason-ok > /dev/null; then
    echo "meets-staging: STAGING_CONFLICT_OK needs a reason of two words or more" >&2
    exit 3
  fi
  . "$here/../hooks/lib/guardlog.sh"
  guard_log meets-staging escaped "$STAGING_CONFLICT_OK" staging-conflict-ok
  exit 0
fi
said=$(L7R_GATE_AS_BUILT=1 L7R_GATE_NO_BUILD=1 timeout "$LIMIT" "$gate" meets-staging "${1:-}" 2>&1)
rc=$?
case $rc in
  0 | 3) [ -z "$said" ] || printf '%s\n' "$said" >&2; exit "$rc" ;;
  *) echo "meets-staging: not asked whether this work conflicts with staging (exit $rc), the checks go on: ${said%%$'\n'*}" >&2 ;;
esac
exit 0
