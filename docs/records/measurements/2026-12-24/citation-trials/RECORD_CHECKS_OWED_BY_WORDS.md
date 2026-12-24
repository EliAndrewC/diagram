# Conversion: RECORD_CHECKS_OWED_BY_WORDS (523 T90), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T90-sources.md`, `/diagram/.git/l7r-close-out/523-T90-*.md`. Tokens: `make spent
TASK="523 T90"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T15:58:55Z to 2026-12-24T17:26:25Z = 88 min.

## Tokens

The tables as `make spent` printed them; this figures step is counted only as far as it had run when measured. Stages that fell
back: none.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light6/86d69f18-ea04-4c85-9de2-b728d433d2a7.jsonl | 18 | 111,205 | 1,607,096 | 15,925 | 1,734,226 |
| /home/agent/.claude/projects/-diagram--worktrees-light6/a2192a10-2d5b-4879-bc44-4deaacc44372.jsonl | 33 | 307,284 | 7,027,078 | 48,178 | 7,382,540 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 2 | 21 | 311,187 | 1,731,538 | 25,743 | 2,068,468 |
| close-out-runner | 28 | 78 | 196,654 | 658,506 | 42,809 | 897,969 |
| verdict-apply | 7 | 33 | 128,803 | 518,666 | 19,313 | 666,782 |
| process-drift | 4 | 13 | 281,519 | 317,390 | 22,406 | 621,315 |
| process-format | 4 | 8 | 147,415 | 47,870 | 25,092 | 220,377 |
| claims-triage | 4 | 8 | 45,863 | 37,202 | 5,497 | 88,562 |
| round-arbiter | 1 | 4 | 14,130 | 54,674 | 2,789 | 71,593 |
| total | 50 | 165 | 1,125,571 | 3,365,846 | 143,649 | 4,635,066 |

Builder plus close-out dispatches = 13,751,832 tokens in 216 calls.

Main-session turns: 1 (this workflow).

## Sites

67 sites found and cited (the source notes' list). Found and left uncited, with the filed tasks and the duplicate:

- owed.rs `merge_base` (words_compared), `modal_batches` and `closing` (listing_marks_answered): no line left at the 1,000-line bar; the filed split cites them.
- the Makefile's targets, which only call the code; docs/process part-3.md's table row 50, descriptive.
- apply_edits/tests/*.rs: tests of `settle` (own_edits_settle) the check does not reach from round.rs; they name no rule.
- filed: 524 T63 (the unowned behaviors), T64 (the split), T52 and T55 (the two faults of the code).
- a duplicate: entry-gate.sh's push refusal, shared with MODAL_ENTRY_DRIFT_CHECKED.push_refuses.

The tasks the citing code names that changed no rule (`make process-history-gaps`):

- 430 T04 (the push gates side by side, a pass cached on the delta's content), 449 T87 (the port), 449 T160 and T167 (test speed), 451 T41 and T43 (reads
  only), 451 T9 (where-time), 461 T01 (a measurement), 462 T595 (where run records are kept), 468 T284 (the lane's attribution of a row), 516 T02 (memory
  held flat): the same units owed, answered and refused.
- 405 T128 (another clone's answers taken): withdrawn by 476 T81.
- 451 T219, T229 (a listed note filed or kept), 451 T232 (the re-run's mark), 511 T04 (the heavy commands' turns): behaviors no rule of this card
  states and no ident owns; filed for placement.
- 999 T1 and T2: a test's made-up ids.

Sites missed: none recorded in the source notes.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 17 (no_duplication 7, scope_and_reason 3, rules_testable 2, decisions_weighed 1, no_always_true 1, behavior_named 1, old_rules_kept 1, reasons_sourced 1) |
| format2 | 9 (history_on_change 4, scope_and_reason 3, no_duplication 2) |
| format3 (and format3-new) | 2 (no_duplication 1, why_no_ids 1) |
| format-close | 1 (no_duplication, on `change_owes`) |
| format-close-new | 1 (the same no_duplication finding) |
