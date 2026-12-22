# 502-lane-builder-followups-9 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-22 -->
### T22 (the GM's sign-off of 495's question lists, 2026-12-22)

- **Approach**: the Rules Check of `.tooling/templates/plan-template.md` keeps three gates, their words unchanged: the historical
  grounding bookends, the GM's setting, and placed right, never repaired. An opening paragraph says why only three, and where the
  rest are asked. `docs/process/feature-work/part-1.md`'s sentence on the Rules Check says the same. No rule is dropped from the project: each cut
  gate was a second copy, and its home was read on 2026-12-22 and still states it (the list below).

Each gate cut, and where its rule stands:

- A fix names its cause and the class it closes: `scripts/container/builder/fix.md`, "FIX THE CAUSE, NOT THE SYMPTOM", read by every
  fix builder. The gate was added on 2026-12-21, after the signed text was written (2026-12-19), so that text did not weigh it; it is
  cut because the task line names the three to keep, and the report tells the session.
- A changed page is looked at as the GM sees it: `docs/guidance/engine/interactive-page.md`.
- One home for the GM's words: `docs/gm-rulings.md`, its opening.
- The GM's writing is not edited: `docs/process/GM_SOURCE_BLOCKS_UNEDITABLE/`.
- Verified before it is reported done: `CLAUDE.md`, "Verification and iteration"; `docs/guidance/engine/loop.md`, "A generator
  feature". The template's Technical Context still asks for the two steps.
- Direct voice: `docs/guidance/maps/modals-particular.md`, P5.
- How the code is written: `docs/guidance/engine/rust-code.md`, `docs/guidance/engine/performance/part-1.md`, `COVERAGE_FLOOR_FULL`,
  `FILE_LINE_CAP`.
- Decisions recorded for the reader: `docs/guidance/research/research-doctrine.md`, and the "Decisions Recorded" table of
  `.tooling/templates/spec-template.md`.
- No known regressions, and defects are fixed where they are found: `docs/process/feature-work/part-2.md`.

### T22 Approach (checklist part A)

1. **The goal, in the world.** Whoever drafts a feature's first plan answers the questions that need judgment, not a list of rules held elsewhere.
2. **The constraints.** The task line's three gates; no rule lost from the project.
3. **Where each comes from.** G: the sign-off of 2026-12-22 in `specs/495-task-procedures-by-kind-3/request.md` (its entry T43 round 4), which covers the suggestion in `question-lists/checklists-in-use.md`, section Plan template's rules check.
4. **Do they describe the world here?** Yes: each cut gate's home was opened and holds the rule.
5. **The order.** Nothing waits for it.
6. **The exits.** Green: the Rules Check holds the three gates and `make builder-checks` passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The Rules Check holds three gates, and every document naming it still says what it holds.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a fix: a cut the GM approved.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T22 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none: it names no figure
2. **The population and the share sampled.** the plan template's one rules check, every rule of it read
3. **What it must run before.** nothing waits for it
4. **What is left and where filed.** Nothing left.
