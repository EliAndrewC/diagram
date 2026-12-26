# Conversion: REVIEW_ONE_UNIT_PER_DISPATCH (524 T50), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/524-T50-sources.md`, `/diagram/.git/l7r-close-out/524-T50-*`. Tokens:
`make spent TASK="524 T50"`, its tables as printed; in = fresh, cached = cache read, out = output. This figures step is counted only
as far as it had run when measured.

## Wall clock

2026-12-24T16:39:21Z to 2026-12-24T18:37:24Z = 118 min.

## Tokens

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light3/9a0089e9-ca76-424e-b3b4-795305719770.jsonl | 29 | 161,124 | 3,644,590 | 27,680 | 3,833,394 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 26 | 75 | 158,915 | 643,143 | 41,965 | 844,023 |
| fix-reader | 5 | 22 | 204,854 | 600,886 | 22,277 | 828,017 |
| verdict-apply | 7 | 33 | 100,527 | 448,502 | 19,099 | 568,128 |
| process-drift | 3 | 11 | 101,205 | 195,475 | 10,144 | 306,824 |
| process-format | 4 | 8 | 124,051 | 53,961 | 23,083 | 201,095 |
| claims-triage | 2 | 4 | 18,338 | 16,482 | 1,813 | 36,633 |
| total | 47 | 153 | 707,890 | 1,958,449 | 118,381 | 2,784,720 |

Builder plus close-out dispatches = 6,618,114 tokens in 182 calls.

Stages that fell back: none. Main-session turns: 1 (this workflow).

## Sites

Found (the source notes):

- rust/guard/run_state/src/guards/pair_hooks.rs l.1: ident before; now one_unit_each
- .../pair_hooks/review.rs multi_unit: one_unit_each; dispatched: span_recorded (uncited before)
- .../pair_hooks/state.rs PARALLEL_SPAN_S: span_recorded (uncited before)
- rust/gate/crates/reviews/src/reviews/prereq.rs units_named: units_counted (uncited before)
- .../reviews/snapshot.rs dispatch_text: prompt_per_unit (uncited before)
- scripts/gates/review-tree.sh l.219: prompt_per_unit, sent_together (uncited before)
- docs/process/reviews/part-1.md l.52; feature-work/part-4.md l.73: one_unit_each, sent_together (uncited before)
- 5 agent files (.claude/agents): ident before; one_unit_each

Found and left uncited:

- reviews/checkpoint.rs l.456, 469: SESSION_STEPS_BACK_HOURLY's message naming the prompts. prereq/scoped.rs: the change-scoped round of 451 T199, not this rule.

Duplicates: none on a card.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 12 |
| format2 | 6 |
| format3 | 2, both on new ground |
| format-close | 4, all on new ground |

process-drift: run 1, 17 claims, 2 DRIFTED; run 2, 6 claims, 3 DRIFTED; run 3, 2 claims, 2 DRIFTED, both marked known (526 T26,
524 T80).
