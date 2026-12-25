# Implementation Plan: feature 495

### T14 Approach (checklist part A)

1. **The goal, in the world.** A reader of the decision finds why a role tree is no free tree and why an unreadable queue hides no other.
2. **The constraints.** `docs/process/process-format.md`: `history_bullets`, `decisions_weighed`, `no_duplication`, `no_clone_words`; the 20,000-byte bar.
3. **Where each comes from.** O: 476 T92's and 451 T418's task lines, commit e53ad41b27, the pool's log.
4. **Do they describe the world here?** Yes: `Tree::role` and `ROLES` in `builder_pool.rs` and `boards` in `task_brief/src/builder_queue.rs` do what the entries say, read 2026-12-25.
5. **The order.** None: it waits on nothing.
6. **The exits.** Green: `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Both entries stand in part 01 and the first tier's checks pass.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a: the part with room is taken, nothing cut.
12. **Before any fix.** It breaks the format's `history_on_change`: a rule's change with no entry weighing it.

**Found and left?** none left. `docs/process/audits/pool-idle-queue.md` still said `make queue` and `make builder-next` stop at the first unreadable queue, which 451 T418 ended: fixed here.

**Performance work?** no - a record.

**Decided by a measurement?** no.

<!-- plan-archive: T15 to T15 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T19 Approach (checklist part A)

1. **The goal, in the world.** No file with a conflict's markers is staged or committed, and no correct add or commit is refused.
2. **The constraints.** `CONFLICT_MARKERS_NEVER_STAGED`'s text stands; `GUARD_ESCAPE_STATES_REASON` sets the command's floor.
3. **Where each comes from.** G: the GM's rule of 2026-09-13; O: `/diagram/.git/l7r-close-out/490-T93-drift1.md`, the faults.
4. **Do they describe the world here?** Each fault was reproduced by a test over a real git tree before the code changed.
5. **The order.** After 490 T93 and T94, whose reading it corrects.
6. **The exits.** Green: the guard's tests and suite. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The 7 red tests green, the 18 standing ones still green, the shell suite's new cases green.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Three faults let a conflict be staged or committed unseen; the others refuse correct work or misstate a floor.

**Found and left?**
- The shared reader of a command's writes knows no `git stage` (`GIT_WRITES`, `rust/guard/shared/records/src/tree/git.rs`), so a `git stage` in the mirror is no write to the guards that read it. Not fixed here: it changes what `WHO_MAY_WRITE_WHERE`'s guards refuse, another decision's rule. Filed as T63; lands before T57.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T20 to T21 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
### T27 Filing checklist (in place of the plan review)

1. **Every figure the line names.** It names no figure, only places: the stop-hook sentence of `docs/process/reviews/part-1.md`, mended by
   495 T31, and the constitution's script name, gone with the file by 496 T14. The Approach gives the evidence for each.
2. **The population and the share sampled.** No sample: `git grep` read every tracked file for the deleted script's name, and the process
   and guidance documents, the agent files and the scripts for the stop-hook claim; every hit outside the dated records was read.
3. **What it must run before.** Nothing waits for it, and it waited for nothing.
4. **What is left and where filed.** Nothing left.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T29 to T30 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
<!-- plan-archive: T44 to T44 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T55 Approach (checklist part A)

1. **The goal, in the world.** A reviewer, an author of a new sheet and a reader of the push gate each read the occasions the tools hold.
2. **The constraints.** REVIEW_OWED_ON_OCCASION's `change_detected`, `occasion_declared` and `escape_skips_refusal`, which stand.
3. **Where each comes from.** O: process-drift of 2026-12-19, 3 of the decision's 66 claims drifted, all 66 judged (T55's line).
4. **Do they describe the world here?** Yes, read against the code: `detected_at` in `owed.rs` adds `redrawn::units` to the delta's units, and on a new sheet owes an element's checks only where the pool's legend lacks it.
5. **The order.** Nothing before it and nothing waits on it.
6. **The exits.** Green: each text agrees with the card, `make builder-checks` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The three texts reread against the card; a search of the tree for "mechanical sweep" shows no live text offering it as an escape case.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** No map changes. Each text breaks the decision it cites: a reviewer finds its occasion missing, an author audits sizes already banded, a pusher is pointed to an escape for a case that owes nothing.

**Found and left?** none: the refusal's closing text at `scripts/gates/review-gate.sh` line 350 no longer offers the mechanical sweep (495 T33).

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T58 to T58 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T59 Approach (checklist part A)

1. **The goal, in the world.** No figure reaches its review without its method, and no author is refused for his own words read as the
   GM's.
2. **The constraints.** `PLAN_LINTED_BEFORE_REVIEW`'s `gm_words_held` and `figures_labeled`; the test-first and defect rules of
   `docs/process/feature-work/`.
3. **Where each comes from.** O: process-drift's verdicts in T52's close-out, on the task's line; R: the decision's `why.md`.
4. **Do they describe the world here?** Yes: each fault was reproduced by its own failing test on the old code.
5. **The order.** After T56, which mended the same file's first faults.
6. **The exits.** Green: the plan crate's tests pass and the plan review is CLEAR. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: each fault is one pattern or one comparison; the replay showed what each pattern wrongly took.
8. **The budget.** One landing.
9. **Done, measured.** Green with the suite above in it, the crates built on this one too, measured 2026-12-20
   (`make builder-checks CRATE=rust/gate/crates/plan`).
10. **Before moving a constant.** n/a, no constant moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The findings are the process-drift verdicts on the task's line, each with its effect: good work refused with no
    escape (D1), or a figure with no method passed to its review (D2, D3, D5).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - the decision's text decided it, and stands.
<!-- plan-archive: T60 to T62 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
