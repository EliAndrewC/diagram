# The map checklist - v1 (draft, 2026-10-17)
<!-- PROCESS: TASK_APPROACH_ANSWERED.checklist_by_domain -->

Load this file when: starting a task tagged `[kind: <kind>/map]` that writes a plan section (its **Approach** block answers part A), or after
repeated failure to achieve a goal (part B); part C holds the execution habits. Each item names where it comes from: `audit #n` is pitfall n of
`F385/audit.md` (the GM's messages, the round arbiter's rulings and the feature reports of the two weeks to
2026-10-17), and a bare `T<nn>` is a task of that feature (`retro.md` beside it).

The checklist is a way to ask the questions in time. It is not a license to drop rules when they are inconvenient: a rule
loosened, excepted or retired carries its reason at the point of change and on the research record's drawing page, and a rule
the research or the GM set is changed only by new research or the GM.

<!-- PROCESS: HAND_EDIT_CHECKLIST_ANSWERED.answered_before_edit -->
Work on our tooling answers [tooling-checklist.md](tooling-checklist.md) instead. Neither is a default: the domain in a task's
`KIND=<kind>/<domain>` picks one, and a task that names no domain is refused. A fix made by hand, with no plan section, answers
`hand-edit-checklist.md` (RN-260).

## A. At task start (the Approach block)
<!-- PROCESS: TASK_APPROACH_ANSWERED.answered_before_tick -->

Answer each in writing in the task's plan section. One line each is enough where one line is true.

1. **The goal, in the world.** What will the reader of the map or sheet see when this task is done, and what real process
   produces that thing? (*Footpaths are the routes people walk round what already stands; that is why lanes are laid after
   the homesteads* - the GM, 2026-10-17.)
2. **The constraints, listed.** Every rule, threshold, band, cap and seed set the task will be judged against: validators, the
   lane law's rules, size bands, reaches, the cohort.
<!-- PROCESS: RESEARCH_BEFORE_GUESS.ladder, RESEARCH_BEFORE_GUESS.guess_means_searched -->
3. **Where each comes from - checked, not remembered.** For each constraint: **R** (research: name the question file its
   `Research:` claim cites), **G** (a GM ruling: quote and date it), or **O** (ours: an implementation detail or a
   convenience). Find it - grep the claim, `make word-origin WORD=` the number - before answering. An **O** constraint is a knob to move,
   never a target to defend (`docs/process/ROOM_GIVEN_BEFORE_PACKING/`; *the 700 ft reach was O, and hours went into meeting it* -
   audit #1, four cases). **A claim that cites a page is not R by that alone**: a `GUESS` (searched, the record silent), an
   `UNRESEARCHED` and a `CONVENTION` value is **O** - a goal, free to move when it makes placement easier or the map read
   better - and so is a number no claim states. `make tunables UNDER=<the files the task touches>` lists the first three,
   `make tunables INLINE=1 UNDER=...` the last; read them before tuning anything to meet one (feature 417 T28; the GM,
   2026-10-25, `F417/request.md`, "Feature 417 - the GM's request, verbatim (2026-10-24)"). For a **G**, quote the words and ask how hard they are: a preference ("all else being equal, try
   this first") is a tie-break, not a limit (audit #10, `F318/request.md`, "Amendment 2 (GM, 2026-10-03, verbatim)").
   **Ask it too of whatever the engine does that the task builds on**: who decided it? What only came of how the code was written is
   **O**, and no reason is thought up for it. An extent taken from the canvas is the sign to look for: derive it from something on
   the map. (*The reed marsh ran from edge to edge of the sheet because its polygon was drawn from the canvas corners; a
   routing rule and four roads were then built round a width nobody had decided* - `research/questions/0057-marshes-and-wetlands-shitchi.drawing.html`.)
   <!-- PROCESS: TASK_APPROACH_ANSWERED.property_traced -->
4. **What each R or G rule describes, and whether it holds here.** Research usually describes the typical case. Does the
   rule still describe the world in the situation the task meets - an obstruction, a slope, a map edge, a crowded site?
   (*Lanes meet at broad angles where nothing is in the way; a rock in the way makes a sharp meeting natural.*)
   **And is the refusal itself right?** If the map broke this rule here, would a reader of the research call the place wrong?
   If not, the rule is a preference - a tie-break, not a refusal. (T03: seed 21 was refused for a farmer's path 3-6 ft off his
   OWN garden fence; nobody would call that wrong. The blind Approach listed the fallback but never asked this - SC-006.)
5. **The order of operations.** Does the plan respect the order things arose in the world? Nothing placed earlier moves to
   suit something placed later (homesteads before lanes - GM 2026-10-02 and 2026-10-17; paved roads excepted).
   <!-- PROCESS: HOMESTEADS_PLACED_BEFORE_LANES.order_asked, HOMESTEADS_PLACED_BEFORE_LANES.lanes_follow_houses -->
   <!-- PROCESS: HOMESTEADS_PLACED_BEFORE_LANES.built_road_first -->
   <!-- PROCESS: HOMESTEAD_PLACED_WHOLE.whole_asked -->
6. **The exits, each weighed.** Before choosing to conform, name what each of these would be for this task, and pick with a
   reason:
   - (a) refine an **O** number;
   - (b) a principled exception to the rule (*a sharp meeting an obstruction forces is lawful*);
   - (c) a new rule that dissolves the case (*two lanes side by side become one path, so they never meet*);
   - (d) more room - a bigger homestead, wider spacing, within the research (GM 2026-10-12);
   - (e) conform as the rule stands.
7. **The search smell.** Is the plan a search, packing or repair loop against fixed constraints (re-dealing seats, shifting
   features a little, retrying seeds)? If yes: which constraint, moved within the research, would turn it into a direct
   construction? (Features 297 and 302 each won by construction over carve-and-repair; the GM's gap rule between homesteads
   dropped the lane access search entirely, 2026-10-03 - audit #2, #3 and the approaches kept.) Is anything reserved in
   advance that the space already provides? (The exit strip and field way, dropped 2026-10-04.)
8. **The budget.** About how long should this task take? Where its goal is time, which of the minutes it cuts does work wait on
   (`docs/process/measurement/part-1.md`, section 3)? Twice that is a trigger for part B.
9. **Done, measured.** What shows the task done - the test that is red now, the seeds, the map - and the baseline it is
   compared with (taken at HEAD, CLAUDE.md "No known regressions").
   **One goal.** It names ONE goal; a second goal found in the task becomes its own task (a new box, or a carried row) before
   any work on it starts (amendment 4, FR-015: T03's merge was a second goal - 21 min, failed, and it pulled the seeds' landing
   into arbiter rulings).
10. **Before moving a constant.** List every use of it and what each one measures - or n/a. (*T09 moved BUNDLE_PITCH twice
   before reading what it measured: about 40 minutes and two cohort runs for what was a relabel* - step-back, 2026-10-18.)
<!-- PROCESS: ROOM_GIVEN_BEFORE_PACKING.room_asked -->
11. **Before fitting things into room.** Write the capacity arithmetic - how many, how wide, against how much room - before
   rolling anything - or n/a. (*T06's 20-minute experiment was households x farmstead width against the margin's length,
   two minutes on paper* - step-back, 2026-10-18.)
12. **Before any fix.** (asked where written) What would a reader of the map see differently - or which research finding, check or tool does it put
   right? If nothing, it is not a defect (`docs/process/feature-work/part-2.md`): a claim the code does not literally match, where the
   behavior is fine, is fixed by restating the claim, and a found-and-left item is filed only with its visible effect or the
   finding it breaks. Asked where written: a section that writes a `12.` line answers it, and one written before this item was
   added passes without it (the gate reads the marker; feature 449 T196). (*T188-T194 fixed a chain of sub-pixel "defects" in code that no reader of the map would see*; the GM,
   2026-11-19, `F449/request.md`, "2026-11-19, the tolerance rule, and not fixing what is not wrong".)
   <!-- PROCESS: DEFECT_IS_WRONG_OUTCOME.effect_named -->
   <!-- PROCESS: TASK_APPROACH_ANSWERED.asked_where_written -->

## B. Repeated failure to achieve a goal
<!-- PROCESS: TASK_APPROACH_ANSWERED.trigger_owes -->
<!-- PROCESS: TASK_APPROACH_ANSWERED.trigger_answered -->

Triggers: a seed or cohort the change refuses; the same validator failing on a second attempt; a second red gate; the hourly
step-back; the task past twice its budget; an approach about to change. Answer before the next attempt, dated, beside the task.

1. **What exactly is refusing?** The rule, the seed, the place on the map. Is it the same rule as last time? **Look at the
   geometry before naming a cause** - dump the lanes and what stands near them, or bisect by commit: a refusal names the TEST,
   not the ground (T01: three causes guessed from refusal text were wrong; each dump or bisection answered in one run).
2. **A3 again, for that rule, freshly checked.** R, G or O? Asked now, not carried over from task start.
3. **A4 again.** Does the rule describe the world at the place it is refusing? Look at the map there.
4. **Is the next fix moving something placed earlier to suit something placed later?** If yes, stop: back to A6.
5. **Tuning or changing?** The third tuning of the same thing (a weight, an order, a retry count) is a step back to A6, not a
   fourth tuning.
6. **The one-sentence test.** Told what is being done in one sentence, would the GM ask "why is that a rule?" or "why not just
   make it bigger?" If so, answer that question first.
7. **The next step is a measurement.** Name what it measures (CLAUDE.md: persistence means progress, not changes).
8. **Before offering routes, or asking the arbiter or the GM to choose:** is every route measured against the pool, the
   cohort and the known refusals already recorded (the found rows)? A ruling made on a partial matrix was superseded 41
   minutes later (audit #7). Can the research decide it? Then it is not a question (audit #12).
9. **After a ruling:** is the next step one the ruling names? If its probe failed, take the step it names next; do not
   switch to a route it did not name, or write prose as if the question were settled (audit #8).

## C. Habits the audit found (execution, not approach)

These hold for work on the tooling as well.

1. **A checked page is edited once per round.** Gather every suggestion, apply them together, check once (audit #5: the
   privy page took about eight rounds for a few sentences; 374 spent 679 check dispatches). A fix ONE check asks for on a page
   others are keyed on is applied only after every check of that page has returned, so they re-run once together (T01: a
   one-word vocabulary fix re-owed ten pop-ups, two record checks and 229 claims).
2. **The fast test that catches it now.** Run per change the quick tests that would fail at the gate, so a failure surfaces
   in the wave that made it, not at the batch's close (audit #6: one test stale since wave 57) - and `make quick` before every
   `make done` (T01: a lint red gate the quick suite would have caught).
3. **A drawing page, plate or doc draws what the code does,** checked against one real run (audit #11).
4. **New work or a changed reading of the GM's words goes in the turn's final message**, never only mid-stream (audit #9).
6. **Nothing is written to the tree while a gate runs** - not a record, not a ledger row, not a fix to the wait itself; queue it
   and write it after the verdict (T01: two gates voided by a write during the run).
7. **A cohort's count is not its seed set.** Compare failing seeds, rule by rule with their counts, against the same seeds at
   HEAD (`make cohort` prints it since T03); a pass count hid two failing seeds and a changed denominator (T03: "59/60" was
   `N=54`).
8. **Times in a log are read from the event log, never written from memory** (T03: a decision log an hour off, caught by the
   hourly step-back): a retro's decision log starts from the skeleton `make feature-report F=<n>` prints for the task
   ("Each task's decision-log skeleton", amendment 4, FR-016), its last column filled in.
5. **A tripwire is read before it is obeyed.** When a round cap fires, check first that the owing diff changed visible words of
   this unit and that the rounds counted are this feature's: of 106 round-cap accepts, 27 were owed only by a later
   edit and 13 by a counting or bundle error (audit #13). A tripwire that fired on tooling error is a tooling fix, made then.
9. **Every defect seen has an end.** Each one met on the way is fixed here with its test, or filed as a task in the same turn, and is
   named in the final report either way. Which were met, and where did each go?
   <!-- PROCESS: DEFECTS_FIXED_WHERE_FOUND.end_named -->
10. **What passed before this change and fails after it?** A test, a map, a seed, a rate, compared with the unchanged code in a detached
   worktree. Each one is mended, or the change is taken out, or the round arbiter has waived it; none lands otherwise.
   <!-- PROCESS: NO_KNOWN_REGRESSION_LANDS.regression_asked -->
11. **A new rule of drawing: is it in the generator, and which hand-drawn maps are behind it?** Say by how much, where the rule is recorded.
   They get it when they are converted, not by hand.
   <!-- PROCESS: NEW_RULE_LANDS_IN_GENERATOR.lag_asked, NEW_RULE_LANDS_IN_GENERATOR.inherited_on_conversion -->
   <!-- PROCESS: NEW_RULE_LANDS_IN_GENERATOR.generator_first -->
   <!-- PROCESS: NEW_RULE_LANDS_IN_GENERATOR.lag_recorded -->
12. **A count, a search or a script before reading.** Can a tool's own output, a search or a short script answer the question, or most of
   it? Then read only what that leaves. (*9,507 tests were timed from the test tool's own output, and the source was read for the 30
   slowest alone* - 477 T624.) Answers RN-203.
   <!-- PROCESS: TASK_APPROACH_ANSWERED.mechanical_first -->
   <!-- PROCESS: REVIEWER_NOTE_NEVER_LOST.pointer_names_the_note -->
13. **A remedy written into a task's line is a design choice.** The line says what else was weighed and why this is better, or it names the
   trouble and leaves the remedy open. The plan's section says it where the line does not, and its reviewer asks for it. (*A line had filings
   wait while a spec was being worked on. The GM saw at once that they could be taken as a builder's work is, with no wait* - 477 T355.)
   Answers RN-186.
   <!-- PROCESS: TASK_APPROACH_ANSWERED.line_remedy_weighed -->
