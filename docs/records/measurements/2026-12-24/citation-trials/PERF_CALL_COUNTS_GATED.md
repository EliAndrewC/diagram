# Conversion: PERF_CALL_COUNTS_GATED (523 T18), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T18-sources.md`, `/diagram/.git/l7r-close-out/523-T18-*`. Tokens:
`make spent TASK="523 T18"`, its tables as printed; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:36:36Z to 2026-12-24T17:09:53Z = 153 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light2/3cfc7003-ae14-4d31-b688-4f1a4784e6ab.jsonl | 23 | 154,298 | 2,604,384 | 23,906 | 2,782,588 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 3 | 18 | 158,056 | 452,673 | 13,790 | 624,519 |
| close-out-runner | 27 | 57 | 80,539 | 346,953 | 21,927 | 449,419 |
| verdict-apply | 7 | 28 | 66,774 | 319,115 | 12,027 | 397,916 |
| process-format | 6 | 12 | 98,850 | 80,213 | 16,950 | 196,013 |
| claims-triage | 2 | 4 | 16,704 | 20,613 | 2,850 | 40,167 |
| total | 45 | 119 | 420,923 | 1,219,567 | 67,544 | 1,708,034 |

Builder plus close-out dispatches = 4,490,622 tokens in 142 calls. This figures step is counted only as far as it had run when
measured. Main-session turns: 1 (this workflow).

## Stages that fell back

None.

## Sites

No code site and no test: deleted with the Python engine. Found and left uncited (the source notes):
`docs/process/performance-checklist.md` lines 14-18 and `l7r/diagram/CLAUDE.md` lines 103-112 (the successor's rules now; a
citation of a retired ident is listed as owed). Not sites: `.claude/agents/perf-audit.md` (dormant record),
`scripts/sync-with-main.sh` line 526 (says the check is gone).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 2 (rules_testable, scope_and_reason) |
| format2 | 3 (decisions_weighed, old_rules_kept, why_no_ids) |
| format3 | 0 |
