# Conversion: PAID_CI_RUN_CONDITIONS (523 T14), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T14-sources.md`, `/diagram/.git/l7r-close-out/523-T14-*`. Tokens:
`make spent TASK="523 T14"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T13:08:06Z to 2026-12-24T14:28Z = 81 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light8/99a4815b-faab-49ff-9b25-e8ab870b2948.jsonl | 31 | 210,503 | 5,174,857 | 34,575 | 5,419,935 |

Close-out dispatches by agent type; this figures step is counted only as far as it had run when measured. Stages that fell back:
none.

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 29 | 66 | 120,302 | 436,371 | 26,563 | 583,236 |
| fix-reader | 2 | 10 | 88,016 | 333,049 | 8,161 | 429,226 |
| verdict-apply | 5 | 22 | 70,526 | 274,941 | 10,329 | 355,796 |
| process-format | 4 | 8 | 97,289 | 47,929 | 16,902 | 162,120 |
| process-drift | 2 | 6 | 46,100 | 76,359 | 6,534 | 128,993 |
| claims-triage | 1 | 2 | 5,052 | 10,499 | 701 | 16,252 |
| total | 43 | 114 | 427,285 | 1,179,148 | 69,190 | 1,675,623 |

Builder plus close-out dispatches = 7,095,558 tokens in 145 calls. Main-session turns: 1 (this workflow).

## Sites

Found and left uncited (the source notes):

- `Makefile` ci-status and gated-check: callers, not sites.
- The ci crate's `CLAUDE.md` row: descriptive, not a site.
- `docs/process/efficiency-tooling/part-2.md`'s CodeBuild row: descriptive and stale, not a site (filed: 524 T05).
- `scripts/gates/cohort-gate.sh`: found, no owner (filed: 524 T06).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 9 |
| format2 | 2 (decisions_weighed, no_duplication) |
| format3 | 1 (reasons_sourced), on new ground (`format3-new`) |
| format-close | 2 (behavior_named, reasons_sourced), both on new ground (`format-close-new`) |
