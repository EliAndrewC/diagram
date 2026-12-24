# Conversion: GUARD_EDIT_STATES_REASON (519 T55), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/519-T55-sources.md`, `/diagram/.git/l7r-close-out/519-T55-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T03:24:45Z to 2026-12-24T05:51Z = 147 min.

## Tokens

The builder's session is a top-level transcript of the `light3` tree, not a subagent one; its brief line reads `KIND=fix`. It is
the one transcript found whose task head opens `BUILDER-BRIEF 519 T55 `.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| f9528c91 | 30 | 205,319 | 4,772,533 | 38,874 | 5,016,726 |

Close-out dispatches, by agent type, in the 2 workflow runs (`wf_6cdd7c40-83e`, `wf_a861233c-925`); this figures step
is counted only as far as it had run when measured. Stages that fell back to general-purpose: none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 45 | 105 | 205,878 | 733,320 | 48,681 | 987,879 |
| fix-reader | 4 | 18 | 182,519 | 490,067 | 14,899 | 687,485 |
| verdict-apply | 6 | 29 | 114,446 | 396,954 | 18,466 | 529,866 |
| process-drift | 3 | 10 | 108,509 | 159,795 | 16,293 | 284,597 |
| process-format | 4 | 8 | 147,101 | 29,468 | 19,302 | 195,871 |
| round-arbiter | 1 | 4 | 20,704 | 41,430 | 2,978 | 65,112 |
| claims-triage | 3 | 6 | 39,780 | 17,808 | 3,975 | 61,563 |
| total | 66 | 180 | 818,937 | 1,868,842 | 124,594 | 2,812,373 |

Builder plus close-out dispatches = 7,829,099 tokens in 210 calls. Main-session turns: 1 (this workflow).

## Sites

23 citations (`refs.json`). Found and left uncited (the source notes):

- `task_brief` `builder_done.rs` and `found.rs` (`GUARD=`, owner unsettled: 519 T64).
- `coordinator_hooks` and `context_cap_hooks` (another ident's permits).
- Rows of `rust/guard/guide/02-shared.md` line 24 and `08-guards-end.md` line 35, left for the guides' retirement.
- `scripts/container/builder/common-end.md` names `GUARD=` only.

Faults filed: T63 (old marker counts), T64 (`GUARD=` owner and stale texts), T65 (no Makefile marker test), and the standalone
task S3 (`read_context` returns None for a Makefile below the root and for the work budgets).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 16 (decisions_weighed 2, no_duplication 4, history_on_change, old_rules_kept, reasons_sourced 4, rules_testable 2, scope_and_reason 2) |
| format2 | 3 (decisions_weighed, old_rules_kept, reasons_sourced) |
| format3 | 0 |
| format-close | 3 (history_on_change, old_rules_kept, scope_and_reason), all 3 on new ground; round arbiter: `continue` |
