# Conversion: GLYPH_CHECK_HOURLY (522 T05), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/522-T05-sources.md`, `/diagram/.git/l7r-close-out/522-T05-*`. Tokens: `make spent` on each
transcript; in = fresh, cached = cache read, out = output.

## Wall clock

2026-12-24T07:02:25Z to 2026-12-24T09:52Z = 170 min.

## Tokens

The builder's session is a top-level transcript of the `light2` tree, not a subagent one (07:03Z to 07:36Z, its brief `KIND=fix`).

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| 5234f904 | 32 | 218,852 | 5,465,700 | 39,084 | 5,723,636 |

Close-out dispatches, by agent type; this figures step is counted only as far as it had run when measured. General-purpose
stand-ins: none (the stages that fell back: none).

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 45 | 112 | 245,424 | 910,158 | 57,224 | 1,212,806 |
| fix-reader | 4 | 22 | 232,274 | 899,899 | 21,410 | 1,153,583 |
| verdict-apply | 9 | 40 | 157,851 | 614,589 | 23,931 | 796,371 |
| process-drift | 4 | 16 | 229,343 | 447,523 | 23,172 | 700,038 |
| process-format | 4 | 8 | 118,424 | 47,926 | 24,776 | 191,126 |
| round-arbiter | 2 | 8 | 24,138 | 85,241 | 6,095 | 115,474 |
| claims-triage | 3 | 6 | 25,592 | 27,028 | 2,369 | 54,989 |
| total | 71 | 212 | 1,033,046 | 3,032,364 | 158,977 | 4,224,387 |

Builder plus close-out dispatches = 9,948,023 tokens in 244 calls. Main-session turns: 1 (this workflow).

## Sites

32 citations (`refs.json`). Found and left uncited (the source notes): none.

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 15 (old_rules_kept 4, no_duplication 2, quantities_stated 2, reasons_sourced 2, scope_and_reason 2, decisions_weighed, rules_testable, task_share_thresholds) |
| format2 | 5 (no_duplication 2, quantities_stated, rules_testable, scope_and_reason) |
| format3 | 1 (history_on_change) |
| format-close | 5 (old_rules_kept 2, decisions_weighed, no_duplication, scope_and_reason); round arbiter: `continue` |

process-drift: run 1, 33 claims, 2 DRIFTED, 1 MISLABELED (the source notes; `522-T05-drift1.md` as it stands holds 5 claims,
2 DRIFTED), its remaining claim ruled on by the round arbiter (`accept`); run 2, 2 claims, 0 DRIFTED.
