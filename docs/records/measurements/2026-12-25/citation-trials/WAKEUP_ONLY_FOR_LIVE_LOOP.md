# Conversion figures: `WAKEUP_ONLY_FOR_LIVE_LOOP` (526 T56)

## Wall clock

487.7 minutes, from 2026-12-24T20:43:58Z to 2026-12-25T04:51:40Z.

## Tokens (`make spent TASK="526 T56"`, as printed)

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light9/2b3934c2-e0d5-4b66-841b-28b8f3669a6d.jsonl | 35 | 163,349 | 4,572,444 | 31,176 | 4,766,969 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 17 | 44 | 81,017 | 309,943 | 21,787 | 412,747 |
| fix-reader | 2 | 7 | 77,881 | 168,341 | 6,051 | 252,273 |
| verdict-apply | 3 | 15 | 41,513 | 193,193 | 6,825 | 241,531 |
| process-drift | 2 | 7 | 52,004 | 102,484 | 7,477 | 161,965 |
| process-format | 3 | 6 | 75,563 | 34,268 | 12,553 | 122,384 |
| claims-triage | 2 | 4 | 19,139 | 18,837 | 2,303 | 40,279 |
| total | 29 | 83 | 347,117 | 827,066 | 56,996 | 1,231,179 |

Builder plus close-out dispatches = 5,998,148 tokens in 118 calls.

## Stages that fell back

None.

## Sites found and left uncited

From the source notes (`526-T56-sources.md`), listed there as not sites:

- `rust/guard/builders/src/guards/pool_idle_hooks/lane.rs:188` (why another ident's rule reads no wakeup).
- `rust/guard/src/stop_budget.rs` (a test).
- `docs/process/audits/guards-waits-and-stalls.md` (descriptive).

The notes also name a guide row for the later retirement: `rust/guard/guide/08-guards-end.md:18`.

## Verdict findings per run

- Run 1 (`526-T56-format1.md`): 9 findings (`no_duplication` 5, `reasons_sourced` 2, `scope_and_reason` 2).
- Run 2 (`526-T56-format2.md`): 2 findings (`no_duplication` 1, `why_no_ids` 1).
- Run 3 (`526-T56-format3.md`): 0 findings.

## Main-session turns

1 (this workflow).
