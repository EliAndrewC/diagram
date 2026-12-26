# Conversion: PERF_AB_QUICK_FIRST (523 T15), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T15-sources.md`, `/diagram/.git/l7r-close-out/523-T15-*.md`. Tokens:
`make spent TASK="523 T15"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:33:05Z to 2026-12-24T15:03:36Z = 31 min.

## Tokens

The builder's and close-out dispatches' tables as `make spent` printed them; this figures step is counted only as far as it had run
when measured. Stages that fell back: none.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light1/fa0557a1-b4f6-4b26-9bf8-d9d929126d42.jsonl | 19 | 128,974 | 1,817,234 | 17,879 | 1,964,087 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 25 | 57 | 99,867 | 368,657 | 20,537 | 489,061 |
| verdict-apply | 4 | 18 | 42,922 | 215,447 | 8,518 | 266,887 |
| fix-reader | 2 | 7 | 61,482 | 118,565 | 6,114 | 186,161 |
| process-format | 4 | 8 | 64,062 | 53,714 | 11,967 | 129,743 |
| process-drift | 1 | 3 | 14,308 | 26,528 | 1,138 | 41,974 |
| claims-triage | 1 | 2 | 8,256 | 10,386 | 595 | 19,237 |
| total | 37 | 95 | 290,897 | 793,297 | 48,869 | 1,133,063 |

Builder plus close-out dispatches = 3,097,150 tokens in 114 calls.

Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes), each as not a site: `.claude/agents/perf-audit.md` (names the command in its dormant
method, not the order) and `docs/process/PERF_CALL_COUNTS_GATED/decision.md` (another decision, retired). The one site,
`docs/process/performance-checklist.md` question 5, was uncited before and is cited now; it instructs a deleted command, filed as
524 T20.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 8 (decisions_weighed, behavior_named, no_duplication, quantities_stated twice, reasons_sourced, rules_testable, scope_and_reason) |
| format2 | 2 (no_duplication, why_no_ids) |
| format3 | 0 |
| format-close | 1 (reasons_sourced) |
| format-close-new | 1 (reasons_sourced) |
