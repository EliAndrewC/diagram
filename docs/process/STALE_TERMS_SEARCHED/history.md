# STALE_TERMS_SEARCHED: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T07 (spec FR-001 to FR-003; plan D13, D14), label `RULED`. Moved verbatim from `docs/guidance/process/guards/02-guard-table.md` at a0ef067578, its relative links rewritten for this directory: the row opening "**A SPEC-FIDELITY ROUND AFTER THE FIRST READS THE DIFF, BY T". Cited by `rust/guard/src/guards/review_round_hooks.rs`.

Extended by feature 481 T10 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guidance/process/guards/05-guard-table.md` at cdf0f71b88, its relative links rewritten for this directory: the row opening "ONE READING OF A SPEC'S VERDICT (feature 442): the review " (line 11), and a paragraph of its decision. Cited by `rust/gate/crates/record/src/record/stale_terms.rs`, added to its enforcement list.

Extended by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14) beside the entry above, its label kept. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "THE LANDING REFUSES AT ONCE WHAT ITS CLAIMS WAIT CANNOT CURE" (line 1), and a paragraph of its decision. Cited by `rust/gate/crates/record/src/record/stale_terms.rs` (`rewritten_from`), already on its enforcement list.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 12 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-12: cited, both: the row states both.

| guard | what it does | escape |
|---|---|---|
| `review_round_hooks.rs` | a later `spec-fidelity` round is handed the diff and routed to `spec-fidelity-verify`; refused first when the feature still carries the OLD value of something the change moved (`make stale-terms`); a plan review's rounds are counted per task by its own heading or a bundle's heading listing it (`### Ta, Tb, Tc (bundle)`), so a bundle's rounds count once under the task the mark names (451 T141) | `REVIEW_ROUND_OK`, `STALE_TERMS_OK` |
