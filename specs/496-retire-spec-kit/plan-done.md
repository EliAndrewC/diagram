# 496-retire-spec-kit - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-19 -->
### T01 (spec FR-001: the constitution's rules are ruled before anything goes)

- **Approach**: the two sections read whole at `ab2711115a`, one row a rule in `inventory/a-verify-and-workflow.md`, its head file, and
  in its two parts, `principle-vi.md` and `development-workflow.md` (split by section, as D1 asks past the 20,000-byte bar). Every
  decision or check an `enforced` row names was opened and its clause quoted or its code named. A rule that stands only in a
  document is ruled `wanted`, its home that document. Nothing is deleted and no other file of the project is edited.

### T01 Approach (checklist part A)

1. **The goal, in the world.** Every rule of the two sections has a ruling and a ground the GM can be shown, so that none is lost when the constitution goes.
2. **The constraints.** FR-001 and US1 scenarios 1 to 3; D1's row form and its 20,000-byte bar; nothing deleted (FR-002).
3. **Where each comes from.** G: the proposal the GM answered yes to on 2026-12-18 (`request.md`); the split of a clause into its rules is the spec's choice.
4. **Do they describe the world here?** Yes: each enforcing decision or check was opened in this tree, and the quoted words were matched against the constitution's text by a script, 17 of 17 found, measured 2026-12-18 (a shell match over the constitution with its line breaks joined).
5. **The order.** First of the feature, beside T02 to T06; before T07.
6. **The exits.** Green: every rule with one ruling, every other clause listed as holding none. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the text is read in order, not searched.
8. **The budget.** One landing.
9. **Done, measured.** 72 rows, each with a ruling of the three, and every ident and path they cite found in the tree (a script, 2026-12-18).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is drawn.
12. **Before any fix.** Not a defect: the task the spec orders first.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T01 Filing checklist (in place of the plan review)

1. **Every figure the line names.** One row a rule: 31 for Principle VI (12 enforced, 15 wanted, 4 dropped) and 41 for the Development Workflow (9, 18, 14), counted 2026-12-18 by `awk` over the rows; the headings and clauses holding no rule are the last table of the head file.
2. **The population and the share sampled.** The whole of both sections, lines 873-1112 and 2328-2547 of the constitution, nothing sampled. "No owner found" rests on searches, not on a reading of every process decision.
3. **What it must run before.** T07, the second reader and the list, waits for it with T02 to T06; it waited for nothing.
4. **What is left and where filed.** Nothing left. The wanted rows' homes are T09's to write, and the rulings shown to the GM are T07's and T08's.

