#!/usr/bin/env bash
# TOOL_RECORD: make builder-checks, make crate-checks and make rust-test ask it before they compile; an escape goes to the guard log
# meets-staging.sh refuse|compile - WOULD THIS TREE'S WORK CONFLICT WITH staging's TIP? Asked before a builder compiles, as its hand-in will
# ask it after (the GM, 2026-12-23: "that is the point at which we should check for a merge conflict"; 2026-12-24: "prior to running any
# compilation within a builder"). A conflict exits 3, the one exit that stops the make. `refuse` is make builder-checks'; `compile`, make
# rust-test's and make crate-checks', lets a tree by that is resolving a conflict already, so that its resolution can be tested.
# The answer is rust/gate/crates/land_hand_in/src/hand_in/foreseen.rs'. No build is made or waited for, and what cannot be asked - no build
# there is, one older than the question, git failing - is one line, exit 0. AN ANSWER THAT DOES NOT COME IN LIMIT IS A REFUSAL TOO (the
# GM, 2026-12-24): it says what the time went to, for the coordinating session to mend. The limit is not to be raised.
set -uo pipefail
# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.silence_refused
LIMIT=10  # PROCESS: GUESS - the seconds the answer is waited for
here=$(cd "${BASH_SOURCE[0]%/*}" && pwd)
gate="$here/l7r-gate.sh"
# THE COPY KEPT WITH DEVELOP'S TOOLS BUILD ANSWERS, where it serves this tree's repository: it starts its program at once. The tree's own
# launcher first finds which build fits the tree's sources, some 15 processes that took 7 to 10 s of LIMIT on a busy machine (S8). Read by
# the shell alone, no process started; a tree with no such copy asks its own launcher.
kept="${L7R_TOOLS_DIR:-$HOME/.cache/l7r-tools}/good" at='' main=''
[ ! -f "$here/../../.git" ] || read -r _ at < "$here/../../.git"
[ ! -r "$kept/main-checkout" ] || read -r main < "$kept/main-checkout"
ask=$gate
[ -z "$main" ] || [ "${at%/worktrees/*}" != "$main/.git" ] || [ ! -x "$kept/l7r-gate" ] || [ ! -x "$kept/scripts/gates/l7r-gate.sh" ] ||
  ask="$kept/scripts/gates/l7r-gate.sh"

# PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.conflict_refused
if [ -n "${STAGING_CONFLICT_OK:-}" ]; then
  if ! printf '%s' "$STAGING_CONFLICT_OK" | L7R_GATE_AS_BUILT=1 "$gate" escape reason-ok > /dev/null; then
    echo "meets-staging: STAGING_CONFLICT_OK needs a reason of two words or more" >&2
    exit 3
  fi
  . "$here/../hooks/lib/guardlog.sh"
  guard_log meets-staging escaped "$STAGING_CONFLICT_OK" staging-conflict-ok
  exit 0
fi
steps=$(mktemp "${TMPDIR:-/tmp}/l7r-meets.XXXXXX") || steps=/dev/null
trap '[ "$steps" = /dev/null ] || rm -f "$steps"' EXIT
began=${EPOCHREALTIME/,/.}
said=$(L7R_MEETS_STEPS="$steps" L7R_GATE_AS_BUILT=1 L7R_GATE_NO_BUILD=1 timeout "$LIMIT" "$ask" meets-staging "${1:-}" 2>&1)
rc=$?
case $rc in
  0 | 3) [ -z "$said" ] || printf '%s\n' "$said" >&2; exit "$rc" ;;
  124)
    # each step's seconds, from its line to the next one's
    went=$({ echo "$began starting the program"; cat "$steps"; echo "${EPOCHREALTIME/,/.} end"; } |
      LC_ALL=C awk '{ at = $1; $1 = ""; if (NR > 1) printf "%s%s %.1f s", (NR > 2 ? "," : ""), step, at - was; was = at; step = $0 }')
    cat >&2 <<EOF
meets-staging: refused before compiling - whether this work conflicts with staging was not answered in $LIMIT s. The time went to:$went
The check is too slow, and not your work: put these two lines in your report, since the coordinating session must look at it.
To compile first all the same: STAGING_CONFLICT_OK="<reason, two words or more>" on that make.
EOF
    exit 3
    ;;
  # PROCESS: CONFLICT_ASKED_BEFORE_COMPILE.unaskable_goes_on
  *) echo "meets-staging: not asked whether this work conflicts with staging (exit $rc), the checks go on: ${said%%$'\n'*}" >&2 ;;
esac
exit 0
