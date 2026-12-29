#!/usr/bin/env bash
# TOOL_RECORD: make builder-checks and make crate-checks write each green here, and make builder-done reads them (karo-events' `hand-in` Phase lines, `ready`)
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
# greens is of this very tree, or all that moved since the last is open tasks' own files (S2230), a standalone one's or a feature's: the
# text or the fields of one, or one filed since (S2484). None of them can go red over one but md-size, for its size, and process-idents,
# for a ticked box: of an open task's fields it only tells what the hand-in will ask, as `make decide` does. A decision whose files name the path of a task just filed has its refs.json moved by it, so there the checks are owed. The spec
# lint, for which a feature's file once asked the whole tree, is validation's (S2274). With `--keep` the working tree is read once for all of it: where the green stands it is kept for this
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
  [ -z "${KARO_STEP_SPANS:-}" ] || printf 'green-tree:%s:%s:0\n' "$began" "${EPOCHREALTIME/,/.}" >> "$KARO_STEP_SPANS"
)

keep() {
  { cat "$dir/builder-green" 2>/dev/null || true; echo "$1"; } | tail -n "$KEEP" > "$dir/builder-green.new.$$"
  mv "$dir/builder-green.new.$$" "$dir/builder-green"
}

# whether what moved from the tree $1 to the tree $2 can change no answer of the checks that compile nothing
same() {
  local moved how path now own='^specs/open/(standalone-tasks/S[0-9]+[a-z]?|features/(.+/)?tasks/F[0-9]+\.T[0-9]+[a-z]?)\.md$'
  moved=$(git -C "$top" diff --name-status --no-renames "$1" "$2" -- 2>/dev/null) || return 1
  while IFS=$'\t' read -r how path; do
    [[ $path =~ $own ]] || return 1
    case $how in
      M) ;;
      A) ! git -C "$top" grep -qF -e "$path" "$2" -- docs/process || return 1 ;;
      *) return 1 ;;
    esac
    now=$(git -C "$top" show "$2:$path") || return 1
    [ "$(git -C "$top" cat-file -s "$2:$path")" -le "$CAP" ] || return 1
    ! grep -qE '^- \[[xX]\] ' <<< "$now" || return 1
  done <<< "$moved"
}

# THE BUILDER'S REPORT FORM, printed to a builder on each green that is kept, before it writes the hand-in's command (S2531: a page of
# its own was read whole by every builder). The session, the runner and the record read these fields.
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.fields_fixed
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.caps_held
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.unused_left_out
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.unbuilt_named
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.small_change_three_lines
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.written_with_hand_in
# PROCESS: BUILDER_REPORT_FIXED_FORMAT.headline_only
# PROCESS: BUILDER_STOPS_READY_TO_LAND.escapes_apart
# PROCESS: DEFECTS_FIXED_WHERE_FOUND.end_named
form() {
  cat <<'FORM'
builder-green: the report's form. Two Bash calls in ONE message, its text in the first alone: `cat > <scratch> <<'E'`; then `timeout 170 make builder-done ... && cp <scratch> <the REPORT path>`. A refusal leaves the text standing: answer it and send the second call again, never the text; a line that changed is a `sed` of it. A document written since this green (a history.md, an `ident.json`; not an open task's own file, nor a task filed) owes the checks once more: open that second call with `timeout 170 make builder-checks && `, and none is refused for it. After the hand-in the file is done: no commit id is added and it is not read again, the final message alone gives the commit.
UNDER 10 CODE LINES, these three fields and nothing else: STATE, NOT BUILT, FOR THE SESSION. Else every field, in this order, `none` where empty, and no other section:
 STATE: <task, what it now does>; `STOP POINT met` | `NOT met: <open>` | `stopped before building: <why>`; the tree; `handed in: task/<feature>-<task>` | `refused: <each reason verbatim>` | `conflict: <paths>` | "nothing staged or committed"
 BUILT: at most 8 bullets of 400 characters - cause as proved, rule as built, each deviation and why, each defect fixed in passing
 NOT BUILT: each part of the task line not built - `<part>: filed as T<n>` or `<part>: dropped - <why>`
 MEASURED: each figure the brief asked for, with its unit; the first table whole, any other or over 40 lines as its scratch path and five largest rows
 RED-FIRST: `<suite>: <n> passed, <m> failed on the old code; <n'> passed after` (owed only by a bug fix whose fault you had not seen)
 CHECKS: builder-checks GREEN or RED, wall seconds, runs; then only a red, an escape taken (its name), a check not run
 PLAN REVIEW: CLEAR | BLOCKED | accept, the round, decisions counted; open objections in full; a line per earlier round
 CLAIMS: `none owed, none touched`, or the keys, what `make claims-owed` lists, the bundle
 COMMIT: `handed in`; else the tree, each untracked path, `modified: <n> tracked files`, what to leave out, words the message must carry
 FOR THE SESSION: each thing it must do or know, one line an item. No act asked: opens `NOTE:`. A step the runner takes is `RUNNER:` and these words alone: `make tick F= T= NOTE="<verified>"`, `make builder-tree-release T= F=`, `a Rust builder takes it`
 CANDIDATES: each find you left, filed first with `make task-add`: `filed: <id>`, title, paths, figures; refused for good: `NOT filed: <refusal>`
Final message, then nothing but an escape a guard reads: `STATE:` (ends with the commit), `FOR THE SESSION:` (the most urgent item, `+N more in the report`; else nothing owed), `REPORT: <the file's absolute path>`. Past the context cap the REPORT line names the handoff.
FORM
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
    form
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
