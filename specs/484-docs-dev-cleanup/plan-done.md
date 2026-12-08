# 484-docs-dev-cleanup - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-08 -->
### T02 (spec FR-009, US4 scenarios 1, 3 and 4; SC-004: built before the table, not armed)

- **Approach**: D5's `check md-size` in the `checks` crate, run by hand alone: the four rules on the .md a change touches, each refusal's message naming the split or the roll-over task; reads D5's baseline and rolling files where they exist, fixtures in its tests; a renamed file keeps its row's size. Records no baseline and touches no Makefile.

### T02 Approach (checklist part A)

1. **The goal, in the world.** A check that refuses a .md growing past what a session can read.
2. **The constraints.** FR-009, US4 scenarios 1, 3, 4; SC-004's five refusals and acceptances; D5; constitution X.
3. **Where each comes from.** G: the 20,000-byte bar (request.md, "The size bar"); O: 663 over it at b26fba943b.
4. **Do they describe the world here?** The check's `--report` run over the tree, its count set beside 663 (.md over 20,000 bytes at b26fba943b, measured 2026-12-08 (`git ls-tree -r -l`, recounted)).
5. **The order.** Any time before T08; waits on no task.
6. **The exits.** Green: each of SC-004's cases a test, red before the code and green after. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make rust-test CRATE=rust/gate/crates/checks` and `make static` green, 100% coverage.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: new tooling, not a defect.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-08 -->
### T01 (spec US1, FR-002 to FR-005: one page, the record handed to the GM with the result)

- **Approach**: D1's pass in a builder tree: the program writes per-path metadata (size, last change, D3's references and writer) to a file and prints the per-folder and per-loose-file summary; it writes each peek (first 40 lines or 2 KB, the smaller, plus at most 30 heading lines) and each sample (3 a folder of 20 files or more: newest, oldest, one between; US1 scenarios 2 and 3, the 30, the 3 and the 20 the spec's GUESS) to files the pass reads in batches of 12; D2's two readings between batches; the table, one row per loose file or folder (sub-rows where a folder's files go different ways), with its commit, saved beside the results.

### T01 Approach (checklist part A)

1. **The goal, in the world.** One page saying what is done to each docs/ and dev/ path and why, every path under a row.
2. **The constraints.** US1 scenarios 1-7, FR-002 to FR-005, FR-010's evidence column, Edge Cases; D1 to D3.
3. **Where each comes from.** G: request.md's sections the spec names; O: the spec's counts at 878ed5a016 and b26fba943b.
4. **Do they describe the world here?** The program's counts at the handout commit, set beside the spec's.
5. **The order.** First of all; nothing else waits on less.
6. **The exits.** Green: the table saved, every path under a row, the search's known answers found (D3). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** 2,500,000 tokens (GUESS) and the 25% soft cap, D2; one landing.
9. **Done, measured.** `record.md` gives the budget spent, the meter before and after, and the paths covered against the program's total.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** nothing: a measurement, not a defect.

**Found and left?** none

**Performance work?** no: it measures what docs/ and dev/ hold, not where time goes

**Decided by a measurement?** yes: the table T03 acts on; its entry `dev/audits/484-inventory.md` names each results file the task saves under dev/measurements/ (451 T320)

<!-- plan-archive: T02 to T02 moved to plan-done.md, 2026-12-08 (feature 375 FR-044) -->
