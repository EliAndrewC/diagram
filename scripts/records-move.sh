#!/usr/bin/env bash
# records-move.sh - `make records-move`: THE ONE-TIME MOVE of the run records into the shared store (feature 462 T595; the GM
# 2026-11-29: "changing the paths in the code without symlinks is probably actually best ... we can use the existing diagram tooling
# state repo"). The bypass, run, perf and cohort records were tracked under dev/<log>/ until T595 removed those directories from the
# tree (git history keeps them); every reader and writer now uses <git common dir>/l7r-records/<log>/ (rust/guard/shared/records/src/records.rs).
# Feature 484 T12 added the Rust stage gate's records (rust-gate) and the idle runs' verdicts (idle-log) the same way.
#
# WHAT. For each log, every record git holds at the last commit that still tracked the directory (HEAD, or the parent of the commit
# that removed it), and any record left in the working tree beside it (written by an older binary, never committed), is copied into
# the store under the same relative path - the month folders kept. A file already in the store is kept (cp -n): a record is written
# once and never changed, so a name both hold is the same record. The directory's documentation (CLAUDE.md, now docs/records/) is not a
# record and is not copied. It ends by checking that every name it read is in the store, and says per log: read, copied, already there.
# Run it again at will: a second run copies nothing. Run it from any tree: every tree shares the one store, so once is enough (476 T58).
set -uo pipefail
ROOT=$(git rev-parse --show-toplevel 2>/dev/null) || { echo "records-move: not inside a git checkout" >&2; exit 2; }
# the common directory from the layout resolver (feature 463 T073, D2): `/diagram/.git`, where every tree shares the one store; asked
# in the tree, as the wrapper keeps the working directory
C=$(cd "$ROOT" && "$ROOT/scripts/gates/l7r-gate.sh" layout common) && [ -n "$C" ] || { echo "records-move: l7r-gate layout common gave no git common directory" >&2; exit 2; }
STORE="$C/l7r-records"
TMP=$(mktemp -d); trap 'rm -rf "$TMP"' EXIT
bad=0
for log in bypass-log run-log perf-log cohort-log rust-gate idle-log; do
  rev=HEAD
  if ! git -C "$ROOT" cat-file -e "HEAD:dev/$log" 2>/dev/null; then
    gone=$(git -C "$ROOT" rev-list -1 HEAD -- "dev/$log")
    rev=${gone:+$gone^}
  fi
  src="$TMP/$log"; mkdir -p "$src"
  if [ -n "$rev" ] && git -C "$ROOT" cat-file -e "$rev:dev/$log" 2>/dev/null; then
    git -C "$ROOT" archive "$rev" "dev/$log" | tar -x -C "$src" --strip-components=2 || { echo "records-move: $log: git archive $rev failed" >&2; bad=1; continue; }
  fi
  [ -d "$ROOT/dev/$log" ] && cp -Rn "$ROOT/dev/$log/." "$src/" 2>/dev/null
  rm -f "$src/CLAUDE.md" "$src/README.md"
  mkdir -p "$STORE/$log"
  read_n=$(find "$src" -type f | wc -l)
  before=$(find "$STORE/$log" -type f | wc -l)
  cp -Rn "$src/." "$STORE/$log/" 2>/dev/null
  after=$(find "$STORE/$log" -type f | wc -l)
  missing=$( (cd "$src" && find . -type f) | while read -r f; do [ -f "$STORE/$log/$f" ] || echo "$f"; done | wc -l)
  printf 'records-move: %s: %s read (from %s and the tree), %s copied, %s already in the store - %s\n' \
    "$log" "$read_n" "${rev:-no commit}" "$((after - before))" "$((read_n - (after - before)))" "$STORE/$log"
  [ "$missing" = 0 ] || { echo "records-move: $log: $missing record(s) read are NOT in the store - run it again; nothing was removed" >&2; bad=1; }
done
exit "$bad"
