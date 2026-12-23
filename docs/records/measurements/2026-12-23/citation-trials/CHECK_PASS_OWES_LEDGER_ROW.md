# Conversion trial 27: CHECK_PASS_OWES_LEDGER_ROW (502 T70), 2026-12-22 to 2026-12-23

Sources: `/diagram/.git/l7r-handoffs/502-T70-sources.md`, `/diagram/.git/l7r-close-out/502-T70-*.md`. Tokens: the usage of each
transcript's calls summed by message id, the sum `make spent TRANSCRIPT=<file>` gives (checked on the builder's: 10,162,472 both
ways); in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-22T23:11:52Z (the builder's brief) to 2026-12-23T04:30Z = 318 min, at a load of 55 to 155. In it the close-out from about
01:52Z, 158 min. Of that about 34 min went to the filing of one fix round in feature 511: refused twice by `make task-add`'s lock
after 120 s, then killed at the runner's 600 s limit after its commit and before its checks ended. The workflow was started once and
resumed four times; from drift run 2 on the session ran its steps by hand, with its commands and prompts.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 239f2079 | 48 | 268,858 | 9,845,292 | 48,322 | 10,162,472 |

Close-out dispatches, by agent type (the workflow's and the 9 the session made by hand):

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| verdict-apply | 7 | 52 | 190,400 | 826,482 | 22,882 | 1,039,764 |
| fix-reader | 3 | 15 | 178,464 | 707,507 | 13,482 | 899,453 |
| close-out-runner | 22 | 54 | 114,731 | 335,771 | 25,661 | 476,163 |
| process-drift | 3 | 9 | 207,596 | 168,553 | 23,284 | 399,433 |
| round-arbiter | 2 | 16 | 42,774 | 285,907 | 6,440 | 335,121 |
| process-format | 4 | 8 | 148,178 | 33,705 | 19,560 | 201,443 |
| claims-triage | 1 | 2 | 13,009 | 5,246 | 1,376 | 19,631 |
| total | 42 | 156 | 895,152 | 2,363,171 | 112,685 | 3,371,008 |

Stages that fell back to general-purpose (485 T145): none. Builder plus close-out dispatches = 13,533,480 tokens in 204 calls. Not
measured: the session that ran the workflow, its one-sentence edit of `reviews/part-1.md` by a general-purpose agent, and the
runner that wrote this file.

## Sites

24 citations (`refs.json`). Found and left uncited, callers of a cited write (the source notes): the Makefile's `ledger-owed`,
`pages`' `runner/work.rs`, `land_run/src/rows_filed.rs`, `.claude/workflows/close-out.js`.

## Verdicts' findings per run

Every bundle held the old decision.

| run | process-format findings |
|---|---|
| format1 | 17 (no_duplication 8, task_share_thresholds 2, one each of decisions_weighed, history_on_change, no_always_true, old_rules_kept, quantities_stated, reasons_sourced, rules_testable) |
| format2 | 2 (no_duplication, rules_testable) |
| format3 | 0 |
| format-close | 3 (behavior_named, no_duplication, scope_and_reason) |

process-drift: run 1, 24 claims, 17 IN-STEP and 7 DRIFTED (4 the code's fault, 3 the text's); run 2, the same 24, 17 and 7 (5 the
code's, 2 the text's); run 3, 10 claims, 6 IN-STEP and 4 DRIFTED, all known (502 T71, 511 T07).
