# 485-task-procedures-by-kind - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-12 -->
### T01 (spec US2 scenarios 1-3, FR-005: the conversion kind's procedure file, which T02's reader parses and 483's next trial runs)

- **Approach**: one new docs file, `docs/process/procedures/process-decision-conversion.md`, in D2's shape - three `## ` headings
  in order (Opening check, Working checklist, Close-out), `replaces: plan review` the first line under Opening check, each step a
  top-level list line with its pitfall a nested `  - Pitfall:` line, the Close-out naming its recorder `make procedure-close` (D6)
  - and one index line for `procedures/` in `docs/process/CLAUDE.md`. Its figures are 483 T33's trial, 50.5 min of wall clock,
  measured 2026-12-12 (the trial's phase breakdown in this feature's `request.md`), each restated with its share as the spec gives it.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: docs only, no code step | - | - | - | - |

### T01 Approach (checklist part A)

1. **The goal, in the world.** A converting builder and the session closing its task read one file that says what to check
   before the first edit, the three working steps with the trial's pitfall for each, and the close-out in order.
2. **The constraints.** FR-005, FR-006; spec US2 scenarios 1-3 (and 5 for the scope line); plan D2 (shape), D4 (the opening check
   is `make builder-brief`'s), D6 (`make procedure-close`), D7 (`conversion-quiz-every`: 1 on trial, 5 a GUESS after), D9 (the
   step names a landed tool in place of the hand step).
3. **Where each comes from.** G: the GM's request (`request.md`); R: `docs/process/process-format.md` (`source_notes`,
   `reasons_sourced`, `scope_and_reason`, `refs_generated`, the stopping rule's `fix_rounds`, `third_run_classed`,
   `new_ground_fixed`, `old_text_to_arbiter`, the capture rules' Q9); O: 483 T33's trial figures, 483 T31's 27 of 31 findings, observed 2026-12-12, method: the spec's US2
   lines and process-format.md's stopping rule, read whole.
4. **Do they describe the world here?** Yes, measured 2026-12-12 (`git log` of each commit, a grep of process-format.md for each
   rule name, `make help` for each command): 477 T409 landed as dffda5ccbe (`make quick` runs its text, size and ident checks
   first) and 477 T410 as 7b8509d928 (the source-notes path), so per D9 the cheap-checks step names T409's reorder plus `make
   process-refs` rather than running `check process-idents` and `md-size` by hand, every rule name above stands in
   process-format.md, and `make process-refs`, `decision-quiz`, `process-format-bundle IDENTS=` and `arbiter-ask` exist. `make
   procedure-close` and the knob are T03/T04's, named as theirs.
5. **The order.** With T02 (its reader parses this file); before T03, T04 and T05 (its `procedures/CLAUDE.md` list).
6. **The exits.** Green: `make quick` clean over the procedure file and the index line; T02's reader then accepts the file. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make quick` green (house-style-delta, md-size, process-idents, spec-lint, make-docs) on the build half's
   tree; `make builder-checks` has no crate to run (no code changed).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** nothing: not a defect - a new procedure file a converting builder reads in place of the plan review.

Decisions the plan did not dictate, with why:
- Citations `<!-- PROCESS: GUESS -->` for the procedure as a whole (no ident for task procedures stands) and `<!-- PROCESS:
  ROUND_ARBITER_RULES_AT_TRIPWIRE -->` above the Close-out list, as process-format.md's stopping rule cites it; both on their own
  lines outside the lists, so T02's list parse is not broken.
- The Close-out's steps carry pitfalls too (D2 asks them of checklist steps alone): the trial's minutes for each are what justify
  the quiz's sample; T02's reader is to accept them, not refuse them.
- The working checklist ends with a line saying the builder hands in once its source notes are written and the close-out is the
  session's, since its dispatches are ones a builder may not make (483 T36's line).

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

