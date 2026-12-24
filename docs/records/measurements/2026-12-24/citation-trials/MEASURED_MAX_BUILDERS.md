# Conversion: MEASURED_MAX_BUILDERS (523 T08), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T08-sources.md`, `/diagram/.git/l7r-close-out/523-T08-*.md`. Tokens: `make spent
TASK="523 T08"`; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T14:30:11Z to 2026-12-24T15:16:15Z = 46 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light1/29d2c65d-a382-4100-8c47-ce6ade2a4a8c.jsonl | 5 | 38,412 | 183,083 | 2,084 | 223,579 |
| /home/agent/.claude/projects/-diagram--worktrees-light1/2b5a1d6d-2d41-46bb-9b2a-e2c54c696d02.jsonl | 26 | 203,487 | 4,272,827 | 34,012 | 4,510,326 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| fix-reader | 2 | 15 | 171,633 | 651,473 | 15,361 | 838,467 |
| verdict-apply | 5 | 28 | 78,705 | 427,979 | 15,015 | 521,699 |
| close-out-runner | 19 | 46 | 92,362 | 331,289 | 23,435 | 447,086 |
| process-format | 4 | 9 | 186,807 | 102,471 | 19,473 | 308,751 |
| process-drift | 1 | 3 | 24,037 | 36,334 | 2,324 | 62,695 |
| claims-triage | 1 | 2 | 8,287 | 10,417 | 707 | 19,411 |
| total | 32 | 103 | 561,831 | 1,559,963 | 76,315 | 2,198,109 |

Builder plus close-out dispatches = 6,932,014 tokens in 134 calls.

This figures step is counted only as far as it had run when measured. Stages that fell back: none. Main-session turns: 1 (this
workflow).

## Sites

Found and left uncited, and the duplicates, as the source notes give them:

- Uncited: docs/settings/knobs.json, switches.json, tiers/built_in.json (no comment form); count.rs refusal, handout.rs counted, adjust.rs (523 T94);
  sampler.rs, task_time/cross.rs, builder_tree/env.rs (readers through the cited functions).
- Duplicates: none; POOL_TREES_KEPT_BUSY.idle_pick and BUILDER_TREES_FROM_POOL.shed_past_count read the count and name this ident as owner.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 10 |
| format2 | 4 |
| format3 | 1 (on text a fix wrote; format3-new, its sort as new ground, holds the same 1) |
| format-close | 0 |

process-drift: run 1, 13 claims, 13 IN-STEP.
