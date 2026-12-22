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
<!-- plan-archive: archived 2026-12-22 -->
### T03 (the GM signed the question lists off on 2026-12-22; 495's spec/02-filings-after-sign-off.md, filing A)

- **Approach**: documents alone. The nine files the line names move by `git mv` to `docs/process/question-lists/`, seven of them
  unchanged to the byte (observed 2026-12-22, method: `git diff HEAD -M --stat`). `hooks.md` gains question 10, its row, and the
  lighter way for a small change; `measurements.md` gains the message to the GM (question 3), the small case with a known answer
  (question 9) and the quick count's own questions. In both, the opening line, the notes that a point was "put to the GM below" and
  the closing questions to him now say what he settled. `answering.md` is new and holds the four rules from `review.md`; `CLAUDE.md` is
  new, the folder's index. `review.md` stays in 495, its words unchanged and its links pointed at the new home, and
  `checklists-in-use.md` stays as it was. 498 T20's line, open, names the new path of `changeover.md`.
- **Choices**: the folder; question 10 asked of a standing hook as well as a new or changed one, as the sign-off names no exception;
  its DEEPER WHEN line, written in the form of the others; and a quick count described as one figure, with nothing compared and no tool
  changed, from the list's own columns.
- **The seven keep their opening lines**, which still call them drafts not in force, because the task line says nothing else in them
  changes. The folder's index says that this was true before the sign-off and is not now.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| documents alone | none: no code | none | none | none |

### T03 Approach (checklist part A)

1. **The goal, in the world.** Whoever answers or attaches a question list finds the signed-off text in one lasting folder, with the changes the GM agreed to.
2. **The constraints.** The task line; 495 FR-008 and its filing A; `review.md` and `checklists-in-use.md` stay as the record of what he signed.
3. **Where each comes from.** G: 495's request.md, the sign-off of 2026-12-22 and his acceptance of the suggestions. The new home and the moved collections are choices of 495's filing A.
4. **Do they describe the world here?** Yes: the files stood as the line says (observed 2026-12-22, method: `git grep question-lists` and the nine files' links).
5. **The order.** After 500 T93 by the filing, which is still open in this tree; it renames a heading of the approach checklist, and none of the nine files names that heading (observed 2026-12-22, method: `git grep -i "when work resists"`). Before T04.
6. **The exits.** Green: every relative link of the moved and changed pages resolves, and the first tier passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The files the line names are in the new folder, the agreed changes are in the lists, and no open task names a moved file's old path (observed 2026-12-22, method: `git grep question-lists` over the open tasks).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Not a defect: agreed changes and a move.

**Found and left?**

- Question 10 is settled by a week of real commands, and no tool replays one: `make hookbench` keeps only commands with a British spelling or a forbidden dash. Visible effect: a hook's author gathers the week by hand. Not fixed here: it is code, and this is a light tree. Filed as T24; lands before T07.

**Performance work?** no

**Decided by a measurement?** no

### T03 Filing checklist (in place of the plan review)

1. **Every figure the line names.** none to measure: the numbers on the line are the lists' own question numbers
2. **The population and the share sampled.** the nine files of specs/495-task-procedures-by-kind-3/question-lists the line names: hooks.md and measurements.md read whole, the seven moved unchanged searched for links, status lines and headings, not read whole (observed 2026-12-22, method: this task's own reads); review.md and checklists-in-use.md stay where they are
3. **What it must run before.** 495's step 4: the task that attaches a list to a task, the first to read the lists from their new home; it runs after 500 T93
4. **What is left and where filed.** the tool that replays a week of real commands for question 10, filed as T24

