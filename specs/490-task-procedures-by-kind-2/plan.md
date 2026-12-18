<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t03.md`
- `plan/02-t04-to-t06.md`
- `plan/03-t07-to-t10.md`
- `plan/04-t11-to-t13.md`
- `plan/05-t14-to-t16.md`
- `plan/06-t17-to-t19.md`
- `plan/07-t20-to-t22.md`
- `plan/08-t23-to-t25.md`
- `plan/09-t26-to-t28.md`
- `plan/10-t29-to-t31.md`
- `plan/11-t32-to-t34.md`
- `plan/12-t35-to-t37.md`
- `plan/13-t38-to-t40.md`
- `plan/14-t41-to-t44.md`
- `plan/15-t45-to-t46.md`
- `plan/16-t47-to-t49.md`
- `plan/17-t50-to-t51.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T52 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T52 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

<!-- plan-archive: T54 to T54 moved to plan-done.md, 2026-12-18 (feature 375 FR-044) -->
### T53 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T53 Approach (checklist part A)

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
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T51 (the opening check had no verdict to take where the stopping rule ends by `new_ground_fixed`)

- **Approach**: `builder-brief`'s opening check takes a process-format verdict whose findings are all new ground, once their fix
  is committed. `make procedure-close` has passed that verdict since 485 T13 (`close.rs`, `format_refusal`); the opening check
  (`builder_brief/procedure.rs`, `passes`) took only a 0-finding reply or an arbiter's ruling. Observed 2026-12-18 in
  `<git common dir>/l7r-process-format/`: 490 T01's `REVIEWER_CALIBRATION` ran 8, 5 and 3 BROKEN, run 3 all new ground, and its
  brief needed an arbiter's accept.
  - The class is read by one reader. `close.rs` gains `new_ground_run(common, ident, text)`: the run and each finding's file for a
    verdict on the ident's newest bundle, two bundles or more before it, every finding new ground by the `new_ground` that
    `format_refusal` uses; None otherwise. The bundle listing the two share is pulled out as `Runs`, `earlier` and `bundles`;
    `format_refusal`'s refusals change only as T53's item below says.
  - The fix stands (`new_ground_stands`) where each finding's file has a commit at the tree's base (`staging` at staged, else
    `HEAD`) authored after the bundle's time. The author's time, since a cherry-pick or merge keeps it. The words found are not
    asked gone: a fix adding a missing bullet leaves them, as run 3's second finding did. What it cannot see: whether that
    commit answered the finding, which the session applying the stopping rule judges, as at `procedure-close`.
  - It holds for a verdict saved beside its bundle and for the close-out's copy under `l7r-close-out/`, as a 0-finding reply does.
  - Chosen over the task line's other way, the stopping rule writing a passing record: no command runs that step, so the record
    would be a hand-written file saying "passed", checked by nothing.
  - The refusal names the third way, and `process-format.md`'s `new_ground_fixed` says which commands take the verdict.
- Built here: T53 - `new_ground` classes each passage a `WORDS:` line quotes (`"a" and "b"`, or joined by a comma or semicolon)
  alone, a finding new ground only where every passage is. Read as one string the pair stood in no bundle, so text an earlier
  run saw passed as a fix's. `make procedure-close` and the opening check share the reader, so both now send it to the
  arbiter (`old_text_to_arbiter`); a quotation inside one passage is no second passage.
- Red first (2026-12-18, `make rust-test CRATE=rust/gate/crates/task ONLY="builder_brief::tests::procedure"`): 10 passed, 2
  failed on the old code (the new case, and the refusal's text); 12 passed after. The new case also holds the refusals: a second
  run's verdict, a fix older than the bundle, uncommitted or on another file, a finding on text an earlier run saw, a newer
  bundle unjudged, and a run directory naming no time.
- Red first for T53's part (2026-12-18, `make rust-test CRATE=rust/gate/crates/plan ONLY="plan::procedure::close"`): 24 passed, 2
  failed before `new_ground` changed (`a_third_run_whose_findings_are_all_new_ground_passes`,
  `a_new_ground_run_gives_its_run_and_each_finding_s_file`); all pass after.

### T51 Approach (checklist part A)

1. **The goal, in the world.** A conversion whose format runs ended as the stopping rule says is briefed with no arbiter ask.
2. **The constraints.** 485 T44's format-first check; `process-format.md`'s `fix_rounds`, `third_run_classed`,
   `new_ground_fixed` and `old_text_to_arbiter`; plan D4 of 485 (the opening check has no escape).
3. **Where each comes from.** G: 485 US8 scenario 6's stopping rule, as `process-format.md` carries it. O: the commit test, ours.
4. **Do they describe the world here?** Yes: T01's format runs (observed 2026-12-18, method: their verdict files read) are the case `new_ground_fixed` describes.
5. **The order.** Before the next conversion's brief; after nothing.
6. **The exits.** Green: the new case and both crates' `make builder-checks`. Red: recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red-first case passes; every refusal the check gave before stands.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the opening check: the stopping rule's own ending was refused, costing an arbiter ask.

**Found and left?**

- `close.rs`'s classing of a `WORDS:` line quoting two passages, which passed text an earlier run saw without the arbiter:
  fixed here (T53, above).

**Performance work?** no

**Decided by a measurement?** no

