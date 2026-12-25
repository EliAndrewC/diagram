### T50 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The cases 481 T02, 490 T25 and 490 T49: the bullet **Where the questions come from**. 492 T26:
   the bullet **Not settled here**.
2. **The population and the share sampled.** The `history.md` files searched for the words of a placement, and the reasoned ones read;
   a placement recorded in other words is missed, as the run's bounds say.
3. **What it must run before.** 492 T26, which asks this question.
4. **What is left and where filed.** Nothing left.
<!-- plan-archive: T70 to T71 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T71 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (docs/process/feature-work/part-2.md)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T72 to T53 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T53 Approach (checklist part A)

1. **The goal, in the world.** A session is told once of each background run of its tree that has ended, whatever the target, so it does
   not report one as still going.
2. **The constraints.** `FINISHED_RUN_REPORTED` (`told_once`, `own_tree_run`, `report_only`) and `GUARD_MESSAGE_TERSE.list_capped`.
3. **Where each comes from.** G: 170 FR-004, a finished background run is said at the next prompt or turn's end. O: the task line's
   figures and D5's.
4. **Do they describe the world here?** Yes: 6,363 background makes of the sessions' own in 35 days, none
   reported unless `done`, measured 2026-12-24 (the event log's `bg` lines with a make target and no `by`).
5. **The order.** Beside T52, in either order: it changes when a run is marked told, this task which runs are said.
6. **The exits.** Green: the tests listed above pass with the guard's and the core crate's suites. Red: what failed is recorded and the
   task set down; a claim that it cannot be done is ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing. On most calls the guard's new events read one field, look for one directory and return.
9. **Done, measured.** The tests; in the world, `finished-not-running` rows of targets other than `done` in the guard log.
10. **Before moving a constant.** n/a: every new knob is a GUESS in the code.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks `told_once`: a run of any other target, and the older of two, is never said.

**Found and left?**

- A background command that runs no make is not said - not a defect of this task: its line asks for the other targets of make, and
  the harness's own notice says such a command's end.
- The report at a turn's end reaches no model and is marked told. This task keeps the marking inside
  `report`, where it changes. Not fixed here: another builder is building it now, in its own tree. Filed as T52; lands before T19.
- A make detached inside a foreground call (nohup, setsid, a trailing `&`) has no `backgroundTaskId`, so its end is still not said. How often it happens is not measured.
  Not fixed here: the payload shows the command but neither a task id nor an output file, so its end needs another way to be seen. Filed as 526 T99; lands before 526 T92.

**Performance work?** no

**Decided by a measurement?** no - D5 rests on the rule; its counts are recorded in
`docs/process/FINISHED_RUN_REPORTED/history.md` with their method above.
<!-- plan-archive: T45 to T46 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
