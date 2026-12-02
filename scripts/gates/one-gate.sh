#!/usr/bin/env bash
# one-gate.sh - exit 1, saying why, while a `make done` already runs in THIS working tree; 0 otherwise.
#
# `make verify` starts the gate detached and returns, so a second `make verify` in the same turn started a second gate
# beside the first. Killing the duplicate removed the first one's invocation token, and every roll the first then made
# was refused as not invoked through make - a whole gate of errors (feature 328 batch 7, 2026-10-09). One gate per tree.
set -uo pipefail
own="$(dirname "${BASH_SOURCE[0]}")/l7r-gate.sh"
if "$own" own-make --no-print-directory done || "$own" own-make done; then
  # the link where review-tree.sh writes it and verify_wait.sh reads it, the git common directory (475 T03): a worktree's `.git` is a file
  common=$("$own" layout common 2>/dev/null) || common=.git
  printf '\n\033[1mA GATE IS ALREADY RUNNING IN THIS TREE\033[0m - not starting another. Wait on its log (%s links to it): `make verify-wait`, run_in_background\n' "$common/verify-gate.log"
  "$own" log usage --tool one-gate --kind check --outcome refused 2>/dev/null; exit 1  # feature 406 T03 (D162); the gate's writer, 449 T129
fi
"$own" log usage --tool one-gate --kind check --outcome passed 2>/dev/null; exit 0  # feature 406 T03 (D162); the gate's writer, 449 T129
