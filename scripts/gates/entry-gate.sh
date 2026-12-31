#!/usr/bin/env bash
# entry-gate.sh - the RECORD GATE: no record check a delta owes lands unanswered (feature 311), the modal half
# of which is where it began - a modal whose research section moved underneath it does not land unexamined.
#
# GUARD_EDIT_OK: feature 311 - THE GATE NOW HOLDS EVERY RECORD CHECK (GM 2026-10-02: *"not just do the correct thing, to
# kind of enforce us doing the correct thing"*). `karo-gate record record-owed --unanswered` names each unit the delta owes -
# intro-check, record-format, source-reader, quote-check, source-applicability, translation-check, a modal's own checks - that has
# no answer record at the content being pushed (`make record-checked` writes one when a check returns). Before this,
# quote-check and record-format were doctrine with no mechanism at the push. ENTRY_DRIFT_OK
# discharges the modals' units alone. RECORD_CHECKS_OK discharges every unit, with a reason, to the bypass log.
#
#
# WHY IT REFUSES AT ALL (feature 234, GM 2026-09-12). What a modal says about a feature IS the docstring
# of its `Kind` class, written FROM a research section the class names in its `Entry:` tag - and nothing
# noticed when that section's content moved. The GM, told to update the pigsty write-up: *"if I hadn't
# said that ... then would you have done it?"* It would not have been.
#
# WHY IT REFUSES RATHER THAN REPORTS. An earlier draft of this feature made the obligation doctrine with
# no mechanism, on the measurement that the key fires on nearly every research-only commit. The GM struck
# that: *"I don't believe that we should have any such thing as an unenforced doctrine. If it is
# unenforced, then it is not a doctrine. something should either not be considered doctrinal or it should
# be enforced."* Narrowing the key was priced first and is dead - firing only on what a READER SEES takes
# 28 of 30 research-only commits to 27 of 30 (F234/research.md R5).
# There is no mechanical key that separates "this section now says something different" from "this
# section was maintained", because that is a judgment about meaning.
#
# SO THE SESSION SUPPLIES THE JUDGMENT, IN WRITING. This is the shape the repository already uses for
# every rule whose compliant action only a session can give - `guard-write`, `guard-file`,
# `FILE_SIZE_OK`, `PAIR_OK`: refuse, take a reason, record it. Discharge a named modal by its checks'
# answers, or by ENTRY_DRIFT_OK with a reason - ONE reason may cover a whole maintenance sweep,
# because the obligation is per pair whose section's FINDING moved, not per pair named.
#
# It is deliberately coarse, like review-gate.sh: it checks that the pair was ANSWERED, never that the
# answer was good. A script cannot judge prose; `modal-research` can, and the refusal says to dispatch it.
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 0

# GUARD_EDIT_OK: karo S2944 - the tools stand in karo since the split: its scripts, as its push names them, else the running build's
# PROCESS: MAP_DECISIONS_MARKED_APART.marked_stay_behind
TOOLS="${KARO_SCRIPTS:-$HOME/.cache/l7r-tools/running/scripts}"
if [ ! -x "$TOOLS/gates/karo-gate.sh" ] || [ ! -f "$TOOLS/hooks/lib/guardlog.sh" ]; then
  printf '%s: the tools are not at %s (karo-gate.sh, guardlog.sh), so nothing was checked: `make running-build` in karo\n' "$(basename "$0" .sh)" "$TOOLS" >&2; exit 1
fi
export KARO_PROJECT_TREE="$ROOT"
# shellcheck source=/dev/null
. "$TOOLS/hooks/lib/guardlog.sh"

# GUARD_EDIT_OK: feature 311 - one writer of a reason to the bypass records, for either escape.
record_bypass() {  # $1 the escape's name, $2 its reason
  if ! "$TOOLS/gates/karo-gate.sh" escape reason-ok <<<"$2" >/dev/null; then
    guard_log entry-gate blocked "$2" "$1-no-reason"
    printf 'entry-gate: %s needs a REASON, not just a value - two words and eight characters.\n' "$1" >&2
    printf 'It ships with the push and is what a later audit reads: say what moved and why no check is owed.\n' >&2
    return 1
  fi
  # ESCAPE RECORDED HERE: ENTRY_DRIFT_OK, RECORD_CHECKS_OK
  guard_log entry-gate escaped "$2" "$(printf '%s' "$1" | tr 'A-Z_' 'a-z-')"
  # AND to the bypass records (<common .git>/karo-records, 462 T595), which is what `make audit` reads and what the spec promises a later reader
  # (SC-013). The guard log is per-host and gitignored; the bypass records are the clone's and go to the private
  # tooling-state repository with scripts/state-sync.sh, like every other bypass this project records.
  BL="$(git -C "$ROOT" rev-parse --path-format=absolute --git-common-dir)/karo-records/bypass-log/$(date -u +%Y-%m)"   # GUARD_EDIT_OK: 2026-10-02 - a month folder, as every log writer
  mkdir -p "$BL" 2>/dev/null || true
  "$TOOLS/gates/karo-gate.sh" log gate-bypass entry-gate "$BL" "$1: $2" 2>/dev/null || true
  printf 'entry-gate: BYPASSED (%s) - %s\n  recorded in the bypass records (<common .git>/karo-records) - `make audit` lists it\n' "$1" "$2"
}

# PROCESS: RECORD_CHECKS_OWED_BY_WORDS.push_refuses
if [ -n "${RECORD_CHECKS_OK:-}" ]; then
  record_bypass RECORD_CHECKS_OK "$RECORD_CHECKS_OK" || exit 1
  exit 0
fi
SKIP=""
# PROCESS: MODAL_ENTRY_DRIFT_CHECKED.reason_covers_sweep
if [ -n "${ENTRY_DRIFT_OK:-}" ]; then
  record_bypass ENTRY_DRIFT_OK "$ENTRY_DRIFT_OK" || exit 1
  SKIP="--skip-check modal"
fi

# shellcheck disable=SC2086
# GUARD_EDIT_OK: feature 311 - no bytecode: the push's own suite runs this in fixture trees whose `git status` must stay clean
# GUARD_EDIT_OK: feature 430 T04 (D4) - a delta holding no research record or pop-up, or a pass already stored for its exact
# content, is not judged again (`karo-gate push-gate`); a refusal is never stored
if why="$("$TOOLS/gates/karo-gate.sh" push-gate skip entry 2>/dev/null)"; then printf '  %s\n' "$why"; exit 0; fi
# GUARD_EDIT_OK: 511 T04 - a wait for one of the record's places is said, every other word of stderr dropped as before; a landing's,
# made with the lane held, ends after 15 minutes (a GUESS), the check then run with no place; a hand-in's (`KARO_DELTA_BASE` set) has no end
# PROCESS: MEMORY_BOUGHT_WITH_TIME.record_takes_turns
most=900; [ -z "${KARO_DELTA_BASE:-}" ] || most=""
OWED="$(KARO_RECORD_PLACES_MOST=$most "$TOOLS/gates/karo-gate.sh" record record-owed --root "$ROOT" --unanswered $SKIP 2> >(sed -n '/^record: /p' >&2))"; rc=$?  # GUARD_EDIT_OK: 449 T87 - the port of record_owed.py
# GUARD_EDIT_OK: F532.T97 - the project's program that answers may not be built or listed: no answer was read as nothing owed, and that pass stored
# PROCESS: MISSING_SETTINGS_RECORD_SAID.program_unstarted_said
if [ "$rc" -ne 0 ]; then
  guard_log entry-gate blocked "no answer, exit $rc" no-answer
  printf '\n\033[1mRECORD GATE: which record checks the delta owes could not be read (exit %s).\033[0m\n' "$rc" >&2
  printf '`make record-owed` says why: put that right and push again. RECORD_CHECKS_OK="<why>" pushes without the answer.\n\n' >&2
  exit 1
fi
case "$OWED" in ""|"record-owed: no record check is owed"*) [ -z "$SKIP" ] && "$TOOLS/gates/karo-gate.sh" push-gate pass entry 2>/dev/null; exit 0 ;; esac  # an escaped pass is never stored

# PROCESS: RECORD_CHECKS_OWED_BY_WORDS.push_refuses
# PROCESS: MODAL_ENTRY_DRIFT_CHECKED.push_refuses
guard_log entry-gate blocked "$(printf '%s' "$OWED" | head -c 400)" record-owed
printf '\n\033[1mRECORD GATE: the delta owes record checks that have no answer at the content being pushed.\033[0m\n' >&2
printf '%s\n' "$OWED" | sed 's/^/  /' >&2
printf '\nEach unit is owed because the words its check reads changed (`make record-owed` says why). Build the bundle the\n' >&2
printf 'line names, dispatch the check on its MANIFEST, then `make record-checked CHECK=<check> BUNDLE=<dir> RESULT="<counts>"`.\n' >&2
printf 'If research moved without any FINDING moving,\n' >&2
printf 'ENTRY_DRIFT_OK="<why no modal is now wrong>" discharges the modal units; RECORD_CHECKS_OK="<why>" every unit.\n\n' >&2
exit 1
