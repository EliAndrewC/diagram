#!/usr/bin/env bash
# plan-gate.sh - a feature whose tasks are ticked does not land without its plan reviewed (feature 243).
#
# WHY. Every exception takes an independent check (docs/process/feature-work/part-1.md), and review-gate.sh holds it
# for a SPEC. A plan is written after that verdict and nothing read it, so feature 239's plan narrowed its
# accepted spec - framed as an open question, not as a narrowing - and the narrowing reached ticked tasks
# and main unchecked (F243/research.md R1).
#
# WHY AT THE PUSH AS WELL AS AT `make tick`. A box can be ticked by a hand edit of tasks.md, and nothing
# refuses that (spec D4). So every feature the delta touches - the set review-gate.sh check 1 judges - that
# has a ticked task must have a plan review record (outside git, `features::review_record`) matching its plan.md with a CLEAR
# verdict, the plan read at HEAD because HEAD is what lands. A feature with no ticked task, a plan still being drafted, passes (D3).
#
# It is deliberately coarse, like review-gate.sh: it checks that the review was RECORDED and current,
# never that it was good. The judgment is `spec-fidelity`'s, in its PLAN REVIEW mode.
#
# ESCAPE: PLAN_REVIEW_OK with a reason, recorded to the guard log and the bypass records (<common .git>/karo-records) with what the gate held.
#
# THE GATE IS ASKED BEFORE THE ESCAPE IS READ (feature 451 T262). The escape was honored first, so a standing reason carried from
# push to push was recorded where the gate owed nothing: 7 of 12 escape records replayed at their commits (451 T261's builder,
# 2026-11-26), and 155 of the 160 records of 2026-11-25/26 named a cause the gate never had. A clean gate now says so in one line,
# passes and records nothing; an honored escape's record carries each feature held, its rule and the blocks listed.
# PROCESS: PLAN_REVIEWED_BEFORE_TICK.push_held
# PROCESS: PLAN_REVIEWED_BEFORE_TICK.escape_when_held
set -uo pipefail

# GUARD_EDIT_OK: three dots, the merge base - see review-gate.sh; another session's push is not this clone's delta
RANGE="${1:-$("$(dirname "${BASH_SOURCE[0]}")/work-range.sh")}"
[ -n "$RANGE" ] || { echo "plan-gate: no range to read - scripts/gates/work-range.sh printed none" >&2; exit 1; }
ROOT="$(git rev-parse --show-toplevel)"
cd "$ROOT" || exit 0

PG_HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=/dev/null
. "$PG_HERE/../hooks/lib/guardlog.sh"

OWED="$("$PG_HERE/karo-gate.sh" plan push "$RANGE")"
if [ -z "$OWED" ]; then
  [ -n "${PLAN_REVIEW_OK:-}" ] && printf 'plan-gate: the plan gate owes nothing - drop PLAN_REVIEW_OK\n'
  exit 0
fi

if [ -n "${PLAN_REVIEW_OK:-}" ]; then
  if ! "$PG_HERE/karo-gate.sh" escape reason-ok <<<"$PLAN_REVIEW_OK" >/dev/null; then
    guard_log plan-gate blocked "$PLAN_REVIEW_OK" PLAN_REVIEW_OK-no-reason
    printf 'plan-gate: PLAN_REVIEW_OK needs a REASON, not just a value - two words and eight characters.\n' >&2
    printf 'It ships with the push and is what a later audit reads: say why these plans need no review.\n' >&2
    exit 1
  fi
  guard_log plan-gate escaped "$PLAN_REVIEW_OK" plan-review-ok
  "$PG_HERE/karo-gate.sh" plan door bypass-record "$ROOT" push "$PLAN_REVIEW_OK" "$RANGE" >/dev/null || true
  printf 'plan-gate: BYPASSED - %s\n' "$PLAN_REVIEW_OK"
  printf '  recorded in the bypass records (<common .git>/karo-records) - `make audit` lists it\n'
  exit 0
fi

while IFS=$'\t' read -r feature rule _; do
  guard_log plan-gate blocked "$feature" "$rule"
done <<<"$OWED"
printf '\n\033[1mPLAN GATE: a feature with ticked tasks has no current CLEAR plan review.\033[0m\n' >&2
printf '%s\n' "$OWED" | awk -F'\t' '{ printf "  %s (%s)\n    %s\n", $1, $2, $3 }' >&2
printf '\nThe reviewer reads the whole plan against request.md and spec.md, lists its decisions and rules on\n' >&2
printf 'each one that narrows what was asked. If a case is genuinely exempt, set\n' >&2
printf 'PLAN_REVIEW_OK="<reason>" so the reason ships with the push.\n\n' >&2
exit 1
