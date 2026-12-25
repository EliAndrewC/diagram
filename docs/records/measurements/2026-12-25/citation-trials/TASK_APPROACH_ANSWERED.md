# Conversion: TASK_APPROACH_ANSWERED (526 T52), 2026-12-25

Sources: `/diagram/.git/l7r-handoffs/526-T52-sources.md`, `/diagram/.git/l7r-close-out/526-T52-*`.

## Wall clock

2026-12-24T20:35:13Z to 2026-12-25T06:30:51Z = 596 min.

## Tokens

The builder's, the fix round's and the close-out dispatches' tokens, `make spent TASK="526 T52"`, its tables as printed; this
figures step is counted only as far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light5/e6460312-3fa2-4b90-93c3-49377f11d621.jsonl | 41 | 240,194 | 8,051,175 | 43,918 | 8,335,287 |
| /home/agent/.claude/projects/-diagram--worktrees-light6/a8fd735c-9f86-4fbc-84cd-ce853896d323/subagents/workflows/wf_1ea90c6b-54a/agent-a51f1e69db829d7f5.jsonl (fix round) | 10 | 118,298 | 698,838 | 10,233 | 827,369 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 26 | 64 | 164,263 | 471,717 | 37,368 | 673,348 |
| fix-reader | 1 | 8 | 125,300 | 476,492 | 10,578 | 612,370 |
| verdict-apply | 4 | 19 | 74,504 | 272,277 | 12,281 | 359,062 |
| process-format | 4 | 8 | 167,387 | 35,918 | 21,906 | 225,211 |
| process-drift | 2 | 6 | 100,434 | 100,918 | 15,913 | 217,265 |
| claims-triage | 2 | 4 | 48,204 | 11,765 | 5,692 | 65,661 |
| total | 39 | 109 | 680,092 | 1,369,087 | 103,738 | 2,152,917 |

Builder plus close-out dispatches = 11,315,573 tokens in 160 calls.

Stages that fell back: none. Main-session turns: 1 (this workflow).

## Sites found and left uncited

Found and cited (from the source notes): `approach.rs` (before: cited bare, with the two checklists); `plan.rs` decide,
plan_delta, approach_withdraw; `record.rs` redecided_tasks; `known.rs` approach_owed; arbiter `commands.rs`, two sites;
`set_down.rs` unruled; `tick/refusal.rs`, three sites; the Makefile's set-down and approach-withdraw;
`approach-checklist.md` parts A, B and item 12; `feature-work/part-3.md`, built inside.

Left uncited, with why:

- `.tooling/templates/plan-template.md` line 71: a citation there would be copied into every plan.
- `map-work-checklist.md` stays bare: no rule names its questions (filed, 526 T78).
- `docs/guidance/engine/decisions.md` lines 8-35 is to join this decision: 503 T74 holds it, outside this scope.

The source notes also say `lint.rs` tasks_without_approach belongs to `PLAN_LINTED_BEFORE_REVIEW.block_owed`.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 17 |
| format2 | 5 |
| format3 | 0 |
| format-close | 0 |
