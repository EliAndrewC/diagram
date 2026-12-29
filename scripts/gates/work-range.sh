#!/usr/bin/env bash
# TOOL_RECORD: it prints a range and refuses nothing - plan-gate and review-gate, which ask it, log their own refusals and escapes
# PROCESS: WORK_COMPARED_WITH_DEVELOP.base_from_helper
# work-range.sh - the range a push's gate reads where its caller names none: the branch work is compared with, to HEAD. The shell's own
# reading of `karo_gate_core::delta_base::range`: `develop` where it stands, and main for a landing, which hands KARO_DELTA_BASE empty.
# Run: scripts/gates/work-range.sh   (in the tree; prints the range)
# NAMES MAIN: the shell's helper
set -uo pipefail
if [ -n "${KARO_DELTA_BASE-unset}" ] && git rev-parse -q --verify refs/heads/develop >/dev/null; then
  echo 'refs/heads/develop...HEAD'
else
  echo 'origin/main...HEAD'
fi
