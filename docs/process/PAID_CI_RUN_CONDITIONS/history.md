# PAID_CI_RUN_CONDITIONS: history

Append-only: one dated entry a change.

## 2026-12-07

Made by feature 481 T12 (spec FR-001 to FR-003; plan D13, D14), label `CONVENTION`. Moved verbatim from `docs/guidance/process/guards/06-guard-table.md` at 4a1c5b85e1, its relative links rewritten for this directory: the row opening "a paid CodeBuild run starts only when five conditions pass (" (line 5). Cited by `rust/gate/crates/ci/src/ci/gated.rs`.

## 2026-12-07: what the root CLAUDE.md's guard table said (481 T16)

Moved by feature 481 T16 (spec FR-010; plan D19) verbatim, read at 5657917e50: the row(s) of the root `CLAUDE.md`'s guard table covering this decision, as the root held them until they were moved VERBATIM to `docs/guards.md` on 2026-10-17 (feature 383 amendment 6, plan D44), from line 15 of `docs/guidance/process/guards/11-old-claude-md.md`. How each came here (part-line: why): 11-15: sorted: cohort-gate.sh cites no ident; the GATED route's landing condition is PAID_CI_RUN_CONDITIONS.

| guard | what it does | escape |
|---|---|---|
| `cohort-gate.sh` (push, GATED route only) | engine work lands only with its LANDING COHORT (feature 386; the GM 2026-10-17, approving "Run 48 seeds when a feature or batch lands" and "a block of fresh seeds that rotates each run, recorded as a failure rate rather than a pass/fail"): a 48-seed record (seeds 1-48 and the pinned rows) rolled on exactly the engine being landed, no seed of it NEWLY FAILING, WORSENED or failing with no baseline against main (`cohort_known`'s reading), and a fresh block of 48 from a start that rotates with the engine, whose rate is printed and never refused on. **A counter-only delta** (feature 446: every engine file it changes a modification whose versions differ only by counter blocks, `codeid.is_counter_block`) is the same engine as main's for `cohort_known.same_key`, so main's record serves; `make land` then rolls neither cohort. The refusal names `make cohort-landing`, which rolls both and main's baseline when one is missing. Measured before it: ten-seed cohorts passed for two days while seeds 17, 21, 40 and 45 regressed; 6 of 48 never-rolled seeds failed while 1-48 all passed. At the port switch's rust-only (feature 444 FR-023) it says so and exits before the check (feature 449 T223: the check turns every refusal into a note there, 17.7 s for notes alone), and `make cohort-landing` refuses while nothing writes its record - before T223 the gate was silent only because the Makefile had lost that rule | `COHORT_OK` |
