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

<!-- plan-archive: archived 2026-12-19 -->
### T02 (spec FR-001: the constitution's rules are ruled before anything goes)

- **Approach**: the three sections read whole at `175fe46301`, one row a rule in `inventory/b-code-and-guards.md`, its head file, and
  in its two parts, `principle-x.md` and `guards-and-standards.md`, by unit a's rules. Every decision or check an `enforced` row names
  was opened and its clause quoted or its code named. A rule that stands only in a document is ruled `wanted`, its home that document.
  Nothing is deleted and no file outside this feature's directory is edited.

### T02 Approach (checklist part A)

1. **The goal, in the world.** Every rule of the three sections has a ruling and a ground the session can rule on at T08, so that none is lost when the constitution goes.
2. **The constraints.** FR-001 and US1 scenarios 1 to 3; D1's row form and its 20,000-byte bar; unit a's way of ruling; nothing deleted (FR-002).
3. **Where each comes from.** G: the proposal the GM answered yes to on 2026-12-18 (`request.md`); the split of a clause into its rules, and the new home `rust-code.md`, are this task's choices.
4. **Do they describe the world here?** Yes: each enforcing decision or check was opened in this tree, and the quoted words were matched against the constitution's text by a script, 10 of 10 found, measured 2026-12-18 (a match with line breaks joined).
5. **The order.** After T01, whose rules it follows; beside T03 to T06; before T07.
6. **The exits.** Green: every rule with one ruling, every other clause listed as holding none. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the text is read in order, not searched.
8. **The budget.** One landing.
9. **Done, measured.** 65 rows, each with a ruling of the three, the paths and idents they cite found in the tree but for those a row says are gone or not yet written (a script, 2026-12-18).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is drawn.
12. **Before any fix.** Not a defect: a task the spec orders.

**Found and left?**

- Three guard suites that nothing runs, one with a red case, and a guard module `make hooks-test` does not see has no suite: a red suite goes unseen by the gate. Not fixed here: this task writes rulings only, and the fix is in the Makefile and the guards. Filed as T25; lands before T24.

**Performance work?** no

**Decided by a measurement?** no

### T02 Filing checklist (in place of the plan review)

1. **Every figure the line names.** One row a rule: 41 for Principle X (11 enforced, 25 wanted, 5 dropped), 10 for Principle XVIII (3, 7, 0) and 14 for the Technical Standards (2, 8, 4), counted 2026-12-18 by `awk` over the rows; the headings and clauses holding no rule are the last table of the head file.
2. **The population and the share sampled.** The whole of the three sections, lines 1173-1460, 2188-2223 and 2276-2327 of the constitution, nothing sampled. "No owner found" rests on searches, not on a reading of every process decision.
3. **What it must run before.** T07, the second reader and the list, waits for it with T01 and T03 to T06.
4. **What is left and where filed.** T25, above. VI-06, DW-10 and DW-24 have another home here than in unit a, with the reason: T09's line already has it take one. The rows dropped on judgment are named in the head file for T08.

<!-- plan-archive: archived 2026-12-19 -->
### T03 (spec FR-001: the constitution's rules are ruled before anything goes)

- **Approach**: the two principles read whole at `e491278116`, one row a rule in `inventory/c-research-and-placement.md`, its head file,
  and in its three parts, `grounding.md`, `citations.md` and `principle-xix.md`, by unit a's rules. Every decision or check an
  `enforced` row names was opened and its clause quoted or its code named. A rule that stands only in a document is ruled `wanted`,
  its home that document. Nothing is deleted and no file outside this feature's directory is edited.

### T03 Approach (checklist part A)

1. **The goal, in the world.** Every rule of the two principles has a ruling and a ground the session can rule on at T08, so that none is lost when the constitution goes.
2. **The constraints.** FR-001 and US1 scenarios 1 to 3; D1's row form and its 20,000-byte bar; unit a's way of ruling; nothing deleted (FR-002).
3. **Where each comes from.** G: the proposal the GM answered yes to on 2026-12-18 (`request.md`); the split of a clause into its rules, and ruling an agent's check `enforced` where the push refuses the work until it has an answer, are this task's choices.
4. **Do they describe the world here?** Yes: each enforcing decision or check was opened in this tree, and the quoted words were matched against the constitution's text by a script, 12 of 12 found, measured 2026-12-18 (a match with line breaks joined).
5. **The order.** After T01, whose rules it follows; beside T04 to T06; before T07.
6. **The exits.** Green: every rule with one ruling, every other clause listed as holding none. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the text is read in order, not searched.
8. **The budget.** One landing.
9. **Done, measured.** 77 rows, each with a ruling of the three, the paths they cite found in the tree but for a test a row says is gone (a script, 2026-12-18).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is drawn.
12. **Before any fix.** Not a defect: a task the spec orders.

**Found and left?**

- Nothing refuses a research footnote of no allowed form, and `make footnote-census` says the gate will: a malformed note reaches the record's reader unseen. Not fixed here: this task writes rulings only, and the fix is in the research crate and the record's notes. Filed as T26; lands before T24.

**Performance work?** no

**Decided by a measurement?** no

### T03 Filing checklist (in place of the plan review)

1. **Every figure the line names.** One row a rule: 67 for Principle XII (20 enforced, 42 wanted, 5 dropped) and 10 for Principle XIX (1, 8, 1), counted 2026-12-18 by a script over the rows; the headings and clauses holding no rule are the last table of the head file.
2. **The population and the share sampled.** The whole of both sections, lines 1515-1856 and 2254-2275 of the constitution, nothing sampled. "No owner found" rests on searches, not on a reading of every process decision.
3. **What it must run before.** T07, the second reader and the list, waits for it with T01, T02 and T04 to T06.
4. **What is left and where filed.** T26, above. The rows dropped on judgment are named in the head file for T08, and what T10 is to correct and carry in its "For T10".

<!-- plan-archive: archived 2026-12-19 -->
### T04 (spec FR-001: the constitution's rules are ruled before anything goes)

- **Approach**: the opening, Principles XIII to XVI and Governance read whole at `808fd96b79`, one row a rule in
  `inventory/d-defects-and-fidelity.md`, its head file, and in its three parts, `opening-and-governance.md`,
  `regressions-and-defects.md` and `persistence-and-fidelity.md`, by unit a's rules. Every decision or check an `enforced` row names
  was opened and its clause quoted or its code named. A rule that stands only in a document is ruled `wanted`, its home that document.
  Nothing is deleted and no file outside this feature's directory is edited.

### T04 Filing checklist (in place of the plan review)

1. **Every figure the line names.** One row a rule: the opening 2 (0 enforced, 0 wanted, 2 dropped), Principle XIII 23 (4, 18, 1), XIV 9 (1, 8, 0), XV 9 (2, 6, 1), XVI 16 (6, 10, 0) and Governance 11 (2, 2, 7), counted 2026-12-18 by `awk` over the rows; the headings and clauses holding no rule are the last table of the head file.
2. **The population and the share sampled.** The whole of the sections, lines 727-742, 1857-2187 and 2549-2594 of the constitution, nothing sampled. "Stands in no other file" rests on searches, not on a reading of every process decision.
3. **What it must run before.** T07, the second reader and the list, waits for it with T01 to T03, T05 and T06.
4. **What is left and where filed.** Nothing left to file. The rows dropped on judgment and the one tension for T08, and what T11 is to carry and correct, are in the head file's "For T08" and "For T11".

### T04 Approach (checklist part A)

1. **The goal, in the world.** Every rule of these sections has a ruling and a ground the session can rule on at T08, so that none is lost when the constitution goes.
2. **The constraints.** FR-001 and US1 scenarios 1 to 3; D1's row form and its 20,000-byte bar; unit a's way of ruling; nothing deleted (FR-002).
3. **Where each comes from.** G: the proposal the GM answered yes to on 2026-12-18 (`request.md`); the split of a clause into its rules is the spec's choice, and ruling an agent's check `enforced` where the push asks its answer is unit c's, followed here.
4. **Do they describe the world here?** Yes: each enforcing decision or check was opened in this tree, and the quoted words were matched by a script against the constitution and the files they are quoted from, measured 2026-12-18 (a Perl match with line breaks joined).
5. **The order.** After T01, whose rules it follows; beside T05 and T06; before T07.
6. **The exits.** Green: every rule with one ruling, every other clause listed as holding none. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the text is read in order, not searched.
8. **The budget.** One landing.
9. **Done, measured.** 70 rows, each with a ruling of the three, every path and ident they cite found in the tree (a script, measured 2026-12-18 (Perl over the four files)).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is drawn.
12. **Before any fix.** Not a defect: a task the spec orders.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: archived 2026-12-19 -->
### T05 (spec FR-001: the constitution's rules are ruled before anything goes)

- **Approach**: Principles I to V, VII to IX, XI and XVII read whole at `d25f4a26c6`, one row a rule in
  `inventory/e-writing-and-pool.md`, its head file, and in its two parts, `pages-and-pool.md` and `gm-source-and-setting.md`, by unit
  a's rules. Every decision or check an `enforced` row names was opened and its clause quoted or its code named. A rule that stands only
  in a document is ruled `wanted`, its home that document; a rule of things gm-assistant alone makes is `dropped`. Nothing is deleted
  and no file outside this feature's directory is edited.

### T05 Filing checklist (in place of the plan review)

1. **Every figure the line names.** One row a rule, 44 in all: Principle I 7 (1 enforced, 1 wanted, 5 dropped), II 3 (0, 0, 3), III 2 (0, 0, 2), IV 3 (0, 1, 2), V 5 (3, 2, 0), VII 3 (0, 0, 3), VIII 2 (0, 1, 1), IX 6 (1, 5, 0), XI 9 (0, 8, 1) and XVII 4 (2, 2, 0), counted 2026-12-18 by `awk` over the rows; the headings and clauses holding no rule are the last table of the head file.
2. **The population and the share sampled.** The whole of the sections, lines 744-872, 1114-1172, 1461-1514 and 2224-2253 of the constitution, nothing sampled. "No check found" rests on searches, not on a reading of every process decision.
3. **What it must run before.** T07, the second reader and the list, waits for it with T01 to T04 and T06.
4. **What is left and where filed.** T27, the SOURCE-block guard's two open routes. The rows dropped on judgment, the doubt about Principles I and II, and what T11 is to carry are in the head file's "Counts", "For T08" and "For T11".

### T05 Approach (checklist part A)

1. **The goal, in the world.** Every rule of these sections has a ruling and a ground the session can rule on at T08, so that none is lost when the constitution goes.
2. **The constraints.** FR-001 and US1 scenarios 1 to 3; D1's row form and its 20,000-byte bar; unit a's way of ruling; nothing deleted (FR-002).
3. **Where each comes from.** G: the proposal the GM answered yes to on 2026-12-18 (`request.md`); the split of a clause into its rules is the spec's choice, and ruling an agent's check `enforced` where the push asks its answer is unit c's, followed here.
4. **Do they describe the world here?** Yes: each enforcing decision or check was opened in this tree, and the SOURCE-block guard was run by hand on three calls, measured 2026-12-18 (through `tests/hooks/source-block-hooks.sh`).
5. **The order.** After T01, whose rules it follows; beside T06; before T07.
6. **The exits.** Green: every rule with one ruling, every other clause listed as holding none. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the text is read in order, not searched.
8. **The budget.** One landing.
9. **Done, measured.** 44 rows, each with a ruling of the three, every line of the sections in a row or in the last table (a script, measured 2026-12-18).
10. **Before moving a constant.** n/a: no constant moves.
11. **Before fitting things into room.** n/a: nothing is drawn.
12. **Before any fix.** Not a defect: a task the spec orders.

**Found and left?**

- The SOURCE-block guard lets through an Edit that begins outside a block and runs into it, and any Bash write: the GM's words can be changed with nothing said. Not fixed here: the inventory writes rulings only, and this is guard code. Filed as T27; lands before T11.

**Performance work?** no

**Decided by a measurement?** no

