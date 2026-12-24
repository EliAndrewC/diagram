# Conversion: QUOTE_CHECK_SETTLED_BY_OTHER_FIX (523 T86), 2026-12-24

Sources: `/diagram/.git/l7r-handoffs/523-T86-sources.md`, `/diagram/.git/l7r-close-out/523-T86-*`. Tokens:
`make spent TASK="523 T86"`; in = fresh, cached = cache read, out = output. The task's line gives no "conversion trial" number.

## Wall clock

2026-12-24T15:11:46Z to 2026-12-24T17:11:28Z = 120 min.

## Tokens

As `make spent` printed them (the builder's and fix rounds', then the close-out dispatches by agent type); this figures step is
counted only as far as it had run when measured.

| builder | calls | in | cached | out | total |
|---|---|---|---|---|---|
| /home/agent/.claude/projects/-diagram--worktrees-light4/a9fc54b9-8e12-4741-8067-6c1b5074af30.jsonl | 23 | 158,826 | 2,865,567 | 24,664 | 3,049,057 |

| agent type | n | calls | in | cached | out | total |
|---|---|---|---|---|---|---|
| close-out-runner | 17 | 42 | 59,449 | 287,529 | 15,964 | 362,942 |
| fix-reader | 2 | 8 | 69,878 | 219,899 | 6,621 | 296,398 |
| verdict-apply | 3 | 13 | 37,883 | 165,313 | 6,488 | 209,684 |
| process-drift | 2 | 6 | 63,137 | 93,203 | 5,623 | 161,963 |
| process-format | 3 | 6 | 68,634 | 40,426 | 9,461 | 118,521 |
| claims-triage | 2 | 4 | 10,807 | 18,886 | 1,736 | 31,429 |
| total | 29 | 79 | 309,788 | 825,256 | 45,893 | 1,180,937 |

Builder plus close-out dispatches = 4,229,994 tokens in 102 calls. Main-session turns: 1 (this workflow).

Stages that fell back: none.

## Sites

From the source notes' site list:

- `rust/gate/crates/record/src/record/apply_edits.rs` header and `apply_edits/round.rs` `settle_quotes`: `other_fix_settles`;
  `settle_quotes` also `quotation_and_claim`; `round.rs` `punctuation_variant`: `variant_settles`.
- `rust/gate/crates/owed/src/record/owed/answers.rs` `fixed_answer` and `answers/cli.rs` `run_fixed`: `hand_fix_declared`.
- `rust/gate/crates/core/src/record/units.rs` `quotation_key`: `quotation_and_claim`.
- `scripts/container/page-session-rules.md`, "A fix you make BY HAND": `hand_fix_declared`, `other_fix_settles`.
- `Makefile` `record-checked`: `hand_fix_declared`.

Only `apply_edits.rs` was cited before, to the ident in backticks.

Found and left uncited: `rust/guard/shared/check_rounds/src/checks/fixloop.rs`, which holds
`ROUND_ARBITER_RULES_AT_TRIPWIRE.quote_fix_held` and no rule of this ident.

Filed: 524 T40 (`FIXED_BY=` naming quote-check itself is taken), 524 T42 (a link moved under the same source key is not seen).

## Verdicts' findings per run

| run | process-format findings |
|---|---|
| format1 | 4 (decisions_weighed, no_duplication, task_share_thresholds, scope_and_reason) |
| format2 | 1 (no_duplication) |
| format3 | 0 |

process-drift: run 1, 11 claims, 4 DRIFTED; run 2, 4 claims, 0 DRIFTED.
