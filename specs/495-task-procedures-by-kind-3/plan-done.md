# 495-task-procedures-by-kind-3 - the plan's finished sections (feature 375 FR-044; no review reads this file)

<!-- plan-archive: archived 2026-12-19 -->
### T16 (a hand-in refused a correct change to a check it asks: 490 T96, 2026-12-19)

- **Approach**: at `hand-in-base` `staged`, `make builder-done` runs the coordinator's built tool (`L7R_GATE_STALE_OK`, 462 T592). Five
  delta checks are asked there: md-size, comment-form and process-idents in process, spec-lint and audit-register through a launcher
  that inherits the pin. Where the work changes a check, the reader it replaces judged it. `hand_in/own_check.rs` now reads the work's
  changed paths against its base: where one is a source of the `checks` crate, or of a crate it links by path in the tree's manifests
  (`build::closure::reached`, taken out of `gaps` in the `core` crate), all five are asked of the tree's own build by the standing
  `Land::own_tools` (477 T85), which inherits no tool pin and so builds first where stale. Any other hand-in is asked as before.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | | | | |

### T16 Approach (checklist part A)

1. **The goal, in the world.** A builder whose change corrects a check hands it in, judged by the check as corrected.
2. **The constraints.** 462 T592: no lint, no gate and no claims at the hand-in. This adds no check; it changes which build answers the
   ones already asked. That a hand-in builds nothing stays true but for work that changes what the checks are built from.
3. **Where each comes from.** The defect: O, 490 T96's hand-in, as the task line records it. "The tree's own build's answer is the one
   to take": the task line.
4. **Do they describe the world here?** Two flow cases ran red on the old code, 7 passed and 2 failed, measured 2026-12-19 (`make rust-test`
   of the lane crate's `flow::tests::hand_in`): one refused by the older reader, one handed in though its own build refuses it.
5. **The order.** Before 490 T98, which meets it.
6. **The exits.** Green: both flow cases and the module's own test pass, and `make builder-checks` over core, land and lane. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing. The cost is a tool build at the hand-ins that need one: median 71 s, ninetieth percentile 359 s over 530
   builds (observed 2026-12-19, method: the `tool-build` phase lines of `l7r-events/`). 71 of 1,428 commits on `staging` since
   2026-12-16 changed such a source (observed 2026-12-19, method: `git log` by path). Asking the old reader first and building only on its refusal is cheaper, and was not
   taken: a check made stricter would pass here on the old reader's word.
9. **Done, measured.** The two flow cases pass with the change, in runs of 880 tests of land, 171 of lane and 115 of core, none failing
   (measured 2026-12-19 (`make builder-checks`)).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It breaks the hand-in's own rule (489 T85) to refuse what the lane's gate would: the lane, on the tree's build, would pass it.

**Found and left?** none. The wording-only check and the tick, which the hand-in also runs, are the hand-in's own code and no
`l7r-gate check`, so the tree's build has no such answer to give; they stand as they were.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-19 -->
### T20 (the entry a close-out writes after process-drift breaks the format its decision passed: 490 T92, 2026-12-19)

- **Approach**: in `.claude/workflows/close-out.js` the step `drift<n> naming` writes one sentence a claim inside the Weighed bullet: the
  symbol and its file in backticks, the task, and the fault's first clause, cut by code from the judge's note (asides in parentheses out; ended at
  `; `, a sentence or `, where`; at most `CLAUSE_MAX`, 220 characters, a GUESS; no cut inside backticks or quotes), escapes and tags put in
  backticks. The Rejected bullet says what the faults do, from each note's `effect:`; the Reopens is a fault that cannot be mended without
  refusing correct work. The drift fix round's brief to a builder asked for the task as the Reopens too, and now asks for the same form.
- **Asked by the coordinating session while this was built, same file**: (a) a STOPPED line carries the failed reply's `text` beside its
  line, at most `STOP_TEXT_MAX`, 800 characters, a GUESS; (b) a step given twice in `rerun` is rerun at its highest number.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | | | | |

### T20 Approach (checklist part A)

1. **The goal, in the world.** A close-out whose drift check files faults of the code ends recorded, its history entry in the format the
   decision was just passed on; one that stops says why, and its resume reruns the step that stopped.
2. **The constraints.** No builder for a few lines of text (490 T91), so the clause is cut by code and judged by nobody; a nested bullet is
   refused outside Measurements (`history_bullets`); the entry stays unwrapped, since the escape check reads backticks a line at a time.
3. **Where each comes from.** The entry: O, 490 T92's close-out and 490 T81's format finding, as the task line records them. (a) and (b): O,
   490 T92's record step at 09:14Z and its second resume, as the session's message tells them.
4. **Do they describe the world here?** Four cases ran red on the old code: 6 passed and 2 failed in `close_out_dry::drift`, then 34 passed
   and 2 failed in `close_out_dry` (measured 2026-12-19, `make rust-test CRATE=reviews ONLY=`).
5. **The order.** Before the next conversion's close-out, which would write the old entry again.
6. **The exits.** Green: the new cases and `make builder-checks` over reviews pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** 383 tests of reviews pass, none failing (measured 2026-12-19, `make builder-checks`). 490 T92's recorded reply put through
   the new step and its entry appended to a new-layout history passes `make process-refs` and check process-idents, house-style-delta and md-size,
   the step's own order (run by hand, 2026-12-19).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The entry is written after the last format run, so check process-idents, which the step already ran before its commit, is its only
    reader; the fix is the form it writes, not another run. Entries written before stand as they are.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.
<!-- plan-archive: archived 2026-12-19 -->
### T21 (make procedure-close refused a right close-out for two things outside its task: 490 T92, 2026-12-19)

- **Approach**: (1) `unpruned` (`crates/plan`'s `procedure/close/scope.rs`) read a removed baseline row's citation only at the path the row
  names. Where that file is gone at the commit, it now passes the row if a file in the scope (the files citing the ident among them)
  holds the setting itself - same name, same initializer - cited under the ident on its line or in the comment lines directly above
  it (`setting_cited`). A setting citing another ident is refused though its file cites the ident elsewhere, and so is a changed initializer.
  The round arbiter's rule, ask:t92-baseline-row-of-a-moved-file. (2) `Runs` (`close.rs`) counted every bundle on disk as a run. A
  bundle now counts only where a verdict names it (the one given, a close-out's saved reply, a `*verdict*` file under
  `l7r-process-format/`) or a `process-format` agent's prompt does (its transcript, read only where some bundle has no verdict). That
  holds for the newest run and for the earlier ones alike, so an undispatched bundle does not make a second run a third. (3) `make
  process-format-bundle` refuses any command-line parameter but `IDENTS=` and `PREVIOUS=`, exit 2, nothing bundled.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | | | | |

### T21 Approach (checklist part A)

1. **The goal, in the world.** A finished conversion closes out without an arbiter's waiver for a file another task moved, or for a
   bundle nobody judged.
2. **The constraints.** The scope check still refuses a row no conversion pruned; the format verdict must still be on the last run.
3. **Where each comes from.** The moved row: the arbiter's ruling. The newest bundle a verdict names or an agent was sent on, and the unknown
   parameter: the task line. Counting the earlier runs the same way is ours: one reading of what a run is.
4. **Do they describe the world here?** Yes: 197 of the baseline's 500 rows name a file that no longer stands, measured 2026-12-19 (each row's `file` looked for in the tree).
5. **The order.** At once: every tick of feature 490 waits on it.
6. **The exits.** Green: the new cases pass, and `make builder-checks` over plan, checks and task. Red: what failed recorded and the task set
   down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Red on the old code: 3 of 34 close-out tests and 1 of 6 bundle tests failed (measured 2026-12-19, `make rust-test`);
   each passes with the change.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Two refusals of right work; the first cost an arbiter round.

**What it cannot see.** A setting whose initializer holds a `//` inside a string, or whose citation stands on a later line of its own
initializer, is not matched, so its row is refused as before. A moved setting is sought only where the row's file is gone.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-19 -->
### T22 (no format run reads what a close-out writes after its last one: 490 T92's figures, section 6, 2026-12-19)

- **Approach**: in `.claude/workflows/close-out.js`, after the last drift step and before the record, the steps `format-close ...`: `make
  process-format-bundle IDENTS= CHANGED=1 PREVIOUS=<the last run's verdict>` writes no bundle where no file of the directory but `refs.json`
  differs from what that run read, and the close-out goes on; else one `process-format` run judges the diff alone. Its findings are
  sorted as the third run's are: the new ground applied by verdict-apply once; what that sets aside and the findings on older text go to
  the round arbiter in one ask, `<IDENT>-format-close` (its own subject, since a trigger is ruled once), with no fix-reader, no builder
  and no further run. Its verdict is the record's `FORMAT=`.
- **CHANGED=1 is a flag of the bundle tool**, not a comparison in the script: a script reaches no shell, and the tool holds what each run read
  (`<IDENT>.files.json`).
- **After a third run it follows that run's new ground alone** (`format3-new.md`), so a finding the arbiter accepted is not judged again.
- **The third run's own fixes are read too**, as the task line says it (the directory differs from what the last run read), though
  `new_ground_fixed` has no further run follow them; process-format.md's new `closing_run` says so.
- **A resume given its `format`** (a ruling whose fixes the session made) owes the run as any close-out does, so a third run's ruling has its
  fixes read; only where the ruling given is the closing run's own (`<IDENT>-format-close`) is there none, a second closing run being the
  round the stopping rule excludes.
- **`make procedure-close` takes it as the ident's second run**: `close.rs` passed a verdict of new ground, fixed, only from a third run on,
  so a closing run after a first run that passed was refused. `last_run` passes one whose bundle carries a previous verdict with no
  findings too; `make builder-brief`'s opening check reads the same function.
- **Fixed in passing**: the arbiter ask's `WHY="..."` carried the findings' own quotes and backticks into a shell; they are cut.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: tooling, no map drawn | | | | |

### T22 Approach (checklist part A)

1. **The goal, in the world.** A decision recorded as closed out has had every line of its text read by the format check, so a later check of
   it finds no fault its own close-out wrote.
2. **The constraints.** The stopping rule (483 FR-033): the run is one, judges the diff alone and starts no round. One ruling a trigger,
   binding. The evidence rule of `make procedure-close` (PLAN_REVIEWED_BEFORE_TICK.reviewer_records): the newest bundle's verdict.
3. **Where each comes from.** O: 490 T92's figures, section 6 (measured 2026-12-19, each quoted passage searched in each commit) - of 12 findings on trial 4's decision, 5 stood in text its close-out wrote
   after format run 3 (cd9d5727f4, d6c79a954c). The shape of the run: the task line.
4. **Do they describe the world here?** On the old code the new cases failed: `close_out_dry` 36 passed and 5 failed, `later_run` 4 and 1,
   `procedure::close` 31 and 1 (measured 2026-12-19, `make rust-test CRATE= ONLY=`); the resume case the plan review asked for, 40 and 1, then 41 and 0.
5. **The order.** After T20 (landed on staging), before T23's conversion trial.
6. **The exits.** Green: those cases pass and every test `make builder-checks` selects of reviews, checks and plan passes. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks` over the three crates (2026-12-19): every test of reviews (388), 258 of checks' 539 and 375 of plan's 387
   that reach the change pass, none failing. Its compile of the crates built on them is red on `lane_tier` alone, a test of staging's merge
   4637301b32 that imports names its module lacks, red in the correctness tier too and no file of this task's.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The finding it breaks: text passed by no check stands in a decision recorded as checked.

**Found and left?** none: the `lane_tier` test that staging's merge left uncompiled is mended by 494 T58's repair r640 (7fdefcee50), handed in. A limit, stated: the closing run's own edits are read by no later triage in the same close-out, as the run
is the last step before the record; `make claims-owed KIND=process` still lists a claim whose decision text they move.

**Performance work?** no.

**Decided by a measurement?** no.

<!-- plan-archive: archived 2026-12-19 -->
### T28 (T23's format review, 2026-12-19: the push escape's behavior stood under no named rule)

- **Approach**: the finding is `behavior_named` at `why.md`'s escape paragraph in `docs/process/REVIEW_OWED_ON_OCCASION/`
  (`495-T23-format1.md`, under the git common directory's `l7r-close-out/`). Verdict-apply set it aside because the new rule's
  citation stands outside the directory. The rule is named `escape_skips_refusal`, the name the finding proposes, in four places:
  - the card: the unnamed **Escape** line becomes the rule's bullet, the last under "Refused at the push", saying it passes each
    refusal above and that what the gate records is still recorded;
  - `why.md`: the paragraph opens with the rule's name and the reason for it (a later push owes from what this one set aside); the
    cases the escape is for, `make review-discharge` for a ruled review, and its reach over the spec half stay as they stood;
  - `history.md`, "What the escape skips": the Taken bullet names the rule;
  - `scripts/gates/review-gate.sh`: `# PROCESS: REVIEW_OWED_ON_OCCASION.escape_skips_refusal` above the `REVIEW_GATE_OK` branch.
  `refs.json` is written again by `make process-refs`. No behavior and no message changes: the gate's one new line is a comment, so
  there is no red-first. `l7r-gate check process-idents` is clean after the edits (2026-12-19).
- **Decision**: the name covers the one behavior weighed in `history.md` (449 T232), not a new one, so no new entry is owed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| n/a: documents and one comment | n/a | n/a | none | n/a |

### T28 Approach (checklist part A)

1. **The goal, in the world.** A reader of the card finds the escape's behavior as a named rule, and the gate's branch cites it.
2. **The constraints.** `behavior_named`, `rule_names`, `no_duplication` and `refs_generated` of `docs/process/process-format.md`.
3. **Where each comes from.** G: the GM's format standards (483 US7, as `process-format.md` names them); O: the review's verdict.
4. **Do they describe the world here?** Read 2026-12-19: no citation of the escape stood in `review-gate.sh`, and no other ident's
   card or `why.md` names `REVIEW_GATE_OK` (grep over `docs/process`).
5. **The order.** After T23's first fix round, which is in this tree's base; before T23's close-out runs the format review again.
6. **The exits.** Green: `check process-idents` clean and the plan review CLEAR. Red: what failed recorded and the task set down,
   a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The next format run finds no unnamed behavior at the escape.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** It breaks the format review's `behavior_named`: BROKEN in T23's first run.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

