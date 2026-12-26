# Conversion: STALE_TERMS_SEARCHED (526 T48), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T48-sources.md`, `/diagram/.git/l7r-close-out/526-T48-*`. Tokens: `make spent
TASK="526 T48"`, as printed below; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T20:25:44Z to 2026-12-25T05:09Z = 524 min.

## Tokens

The builder's table and the close-out dispatches by agent type, as `make spent` printed them; this figures step is counted only as
far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light1/28715ec1-e10e-476a-9899-583228c10f08/subagents/workflows/wf_f10f0091-9c7/agent-a66d27807afb142cf.jsonl (fix round) | 9 | 60,558 | 392,803 | 6,464 | 459,825 |
| /home/agent/.claude/projects/-diagram--worktrees-light1/bbb880ae-9ff8-4462-8bfa-284245ba391c.jsonl | 33 | 201,050 | 5,151,166 | 38,137 | 5,390,353 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 25 | 66 | 162,974 | 532,629 | 37,191 | 732,794 |
| fix-reader | 4 | 17 | 182,367 | 437,182 | 16,799 | 636,348 |
| verdict-apply | 5 | 24 | 84,205 | 324,689 | 14,740 | 423,634 |
| process-drift | 2 | 6 | 124,614 | 123,594 | 13,313 | 261,521 |
| process-format | 4 | 8 | 123,907 | 48,038 | 21,394 | 193,339 |
| claims-triage | 2 | 4 | 27,375 | 11,851 | 2,641 | 41,867 |
| total | 42 | 125 | 705,442 | 1,477,983 | 106,078 | 2,289,503 |

Builder plus close-out dispatches = 8,139,681 tokens in 167 calls.

Main-session turns: 1 (this workflow). Stages that fell back: none.

## Sites

Found and left uncited (the source notes): `docs/process/feature-work/part-2.md` line 60, `docs/process/audits/coordinator-guard.md`
and `docs/generated/make-targets.html` (descriptive, no site); duplicates: none. `TARGET_TIME_RATCHETED/decision.md` line 14
still holds the shared row, its own conversion's to drop (502 T87).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 16 (reasons_sourced 6, no_duplication 4, behavior_named 2, decisions_weighed, quantities_stated, old_rules_kept, scope_and_reason) |
| format2 | 5 (no_duplication 3, old_rules_kept, scope_and_reason) |
| format3 | 0 |
| format-close | 2 (decisions_weighed, no_duplication) |
| format-close-new (the closing run's sort, same bundle) | 2 (decisions_weighed, no_duplication) |
