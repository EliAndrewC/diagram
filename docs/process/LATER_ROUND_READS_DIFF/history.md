# LATER_ROUND_READS_DIFF: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T07 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/process/guards/02-guard-table.md` at a0ef067578, its relative links rewritten for this directory: the row opening "**A SPEC-FIDELITY ROUND AFTER THE FIRST READS THE DIFF, BY T". Cited by `rust/guard/src/guards/review_round_hooks.rs`.

Extended by feature 481 T08 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/process/guards/03-guard-table.md` at cb60627bad, its relative links rewritten for this directory: the row opening "**FEATURE 295's FIXES TO FOUR GUARDS AND THE RUNNER** (2026-" (line 10), and a paragraph of its decision. Its part of the row is carried by `rust/guard/src/guards/review_round_hooks.rs`, which cites it already.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 12 of `docs/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-12: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `review_round_hooks.rs` | a later `spec-fidelity` round is handed the diff and routed to `spec-fidelity-verify`; refused first when the feature still carries the OLD value of something the change moved (`make stale-terms`); a plan review's rounds are counted per task by its own heading or a bundle's heading listing it (`### Ta, Tb, Tc (bundle)`), so a bundle's rounds count once under the task the mark names (451 T141) | `REVIEW_ROUND_OK`, `STALE_TERMS_OK` |

## 2026-12-12: the frozen ask's after-measurement (477 T391)

Measured by 477 T391, its label kept: the first three spec-cycles run with `REQUEST_AT=<START>` (477 T389, which this ident's guard
carries), recorded as `measurements.jsonl` line 1 from `docs/records/measurements/2026-12-12/477-t391-frozen-spec-cycles/`. No
rule changed.
