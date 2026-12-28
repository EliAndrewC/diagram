#!/usr/bin/env bash
# TOOL_RECORD: make builder-checks and make crate-checks write each green here, and make builder-done reads them (l7r-events' `hand-in` Phase lines, `ready`)
# builder-green.sh tree | record <tree> [--tests] [<crate dir> ...] | stands [<tree> | --keep] - WHAT A GREEN make builder-checks ANSWERED FOR, kept so that the hand-in can
# confirm it and test nothing itself (516 T01; the GM, 2026-12-23: "shouldn't we merely be confirming that it did and quickly rejecting
# the hand-in if it wasn't run").
#
# `tree` prints the git tree of everything the working tree holds now, new files too, its index untouched. `record <tree> <crates>` adds
# a line `<tree> <crates>` to `builder-green` in the tree's own git directory where the working tree still holds what <tree> does: the
# checks read the files as they went, so a green over code that moved meanwhile is a green of neither, and it exits 1 naming it.
# WHERE ONLY DOCUMENTS MOVED (specs/, docs/), as a plan section written beside the tests does, the crates were tested over the code that
# still stands: their green is kept over <tree>, marked `--tests`, and it exits 3, on which make builder-checks asks the checks that
# compile nothing once more (S1831: 69 such greens thrown away on 2026-12-25). Settings are code to the reader, so they are here.
# rust/Cargo.lock may differ: the checks' own builds write it. No crate is the checks that compile nothing;
# `--tests` is `make crate-checks`, whose green is of the crates alone and not of those checks.
# `stands` says `stands` where the checks that compile nothing need no other run for <tree>, by default the working tree: one of their
# greens is of this very tree, or all that moved since the last is the text of standalone tasks' own files (S2230). None of them reads
# that text but md-size, for its size, and process-idents, for a ticked box; the lines between a file's first two `---` are read, so a
# change of those counts. Where the work changes a feature's files under specs/, spec-lint seeks their withdrawn text in every file, so
# there the whole tree is asked. With `--keep` the working tree is read once for all of it: where the green stands it is kept for this
# very tree too, and where it does not the tree is printed for the caller, exit 1, whose checks begin on it. A check added to make builder-checks that reads a task's text is told of here.
# The reader is rust/gate/crates/land_hand_in/src/hand_in/confirmed.rs. A builder's scratch, .scratch/ and a root *.out, is no part of
# the tree, as the hand-in leaves it out too (hand_in/scratch.rs).
# PROCESS: CHECK_RUN_AT_LATEST_STAGE.green_confirmed_at_hand_in
set -euo pipefail
CAP=20000  # PROCESS: MARKDOWN_SIZE_CAPPED.bar_refused
began=${EPOCHREALTIME/,/.}
KEEP=50  # PROCESS: GUESS - the greens a tree's record holds, the oldest dropped
top=$(git rev-parse --show-toplevel)
dir=$(git rev-parse --absolute-git-dir)

tree() (
  index=$(mktemp "$dir/builder-green.XXXXXX")
  trap 'rm -f "$index" "$index.lock"' EXIT
  # the tree's own index as the start, so only what changed is read; its mtime kept (kept_work.rs's `snapshot_by` says why)
  cp -p "$dir/index" "$index"
  export GIT_INDEX_FILE=$index
  git -C "$top" add -A -- . ':(exclude).scratch' ':(exclude,glob)*.out'
  git -C "$top" write-tree
  # its own time, for the caller's one call of the event log's writer
  [ -z "${L7R_STEP_SPANS:-}" ] || printf 'green-tree:%s:%s:0\n' "$began" "${EPOCHREALTIME/,/.}" >> "$L7R_STEP_SPANS"
)

keep() {
  { cat "$dir/builder-green" 2>/dev/null || true; echo "$1"; } | tail -n "$KEEP" > "$dir/builder-green.new.$$"
  mv "$dir/builder-green.new.$$" "$dir/builder-green"
}

fields() { awk 'NR > 1 && $0 == "---" { exit } { print }'; }

# whether what moved from the tree $1 to the tree $2 can change no answer of the checks that compile nothing
same() {
  local moved how path was now
  moved=$(git -C "$top" diff --name-status --no-renames "$1" "$2" -- 2>/dev/null) || return 1
  was=$(git -C "$top" diff --name-only --no-renames HEAD "$2" -- specs ':(exclude,glob)specs/*/standalone-tasks/**') || return 1
  [ -z "$was" ] || return 1
  while IFS=$'\t' read -r how path; do
    [[ $how = M && $path =~ ^specs/open/standalone-tasks/S[0-9]+[a-z]?\.md$ ]] || return 1
    was=$(git -C "$top" show "$1:$path") && now=$(git -C "$top" show "$2:$path") || return 1
    [ "$(fields <<< "$was")" = "$(fields <<< "$now")" ] || return 1
    [ "$(git -C "$top" cat-file -s "$2:$path")" -le "$CAP" ] || return 1
    ! grep -qE '^- \[[xX]\] ' <<< "$now" || return 1
  done <<< "$moved"
}

case ${1:-} in
  tree) tree ;;
  record)
    held=$2
    shift 2
    now=$(tree)
    moved=$(git -C "$top" diff --name-only --no-renames "$held" "$now" -- . ':(exclude)rust/Cargo.lock')
    if [ -n "$moved" ] && ! grep -qvE '^(specs|docs)/' <<< "$moved"; then
      [ "${1:-}" != --tests ] || shift
      [ $# -eq 0 ] || keep "$held --tests $*"
      printf 'builder-green: green, and only documents moved while the checks ran:\n%s\n' "$moved" >&2
      exit 3
    fi
    if [ -n "$moved" ]; then
      printf 'builder-green: green, but these moved while the checks ran, so the hand-in has no green to confirm - run them again:\n%s\n' "$moved" >&2
      exit 1
    fi
    keep "$now $*"
    ;;
  stands)
    now=${2:-} keep=
    [ "$now" != --keep ] || { keep=1 now=; }
    now=${now:-$(tree)}
    [ -z "$keep" ] || trap '[ $? -eq 0 ] || echo "$now"' EXIT
    quick=$(grep -v -e ' --tests' "$dir/builder-green" 2>/dev/null) || exit 1
    last=${quick##*$'\n'}
    grep -q "^$now" <<< "$quick" || same "${last%% *}" "$now" || exit 1
    [ -z "$keep" ] || keep "$now "
    echo stands
    ;;
  *) echo "usage: builder-green.sh tree | record <tree> [--tests] [<crate dir> ...] | stands [<tree>]" >&2; exit 2 ;;
esac
