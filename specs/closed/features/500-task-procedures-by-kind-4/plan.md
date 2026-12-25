<!-- plan-archive: T01 to T02 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->

<!-- plan-archive: T03 to T04 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t06-to-t17.md`
- `plan/02-t19-to-t36.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T39 Approach (checklist part A)

1. **The goal, in the world.** A reader told which guard will refuse them can find that guard by the name printed.
2. **The constraints.** FEATURE_FILED_WITH_GM_APPROVAL's rules stand as they are; a guard's message stays terse, and a changed
   wording is judged by message-check.
3. **Where each comes from.** O: the task line, filed by T38, and the search below.
4. **Do they describe the world here?** By `ls scripts/hooks/` on 2026-12-23, no shell file the old
   texts named is there; each guard named above is registered in `rust/guard/` under the name now printed.
5. **The order.** After T38, which mended the documents; nothing waits for it.
6. **The exits.** Green: the claim test and the guards' tests read the new names. Red: what failed recorded and the task set down,
   a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The search below finds no printed text naming a shell file that is gone.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The line sends its reader to a file that does not exist.

**Found and left?**

- The other printed texts with the fault: fixed here, observed 2026-12-23, method: `git grep` for `[a-z-]*-hooks.sh` over
  `rust/**/*.rs`, the `Makefile` and `scripts/`, each hit outside a test read. Not faults: `agent-stall-hooks.sh` and
  `finished-run-hooks.sh`, which exist; `tests/hooks/test-*.sh`, which exist; and the path in
  `rust/gate/crates/measure/src/measure/spec/runs.rs`, which git is asked for in an old range of commits.

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T43 to T46 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T46 Approach (checklist part A)

1. **The goal, in the world.** A close-out stops only on what it can mend, a new uncited setting is the one named, and an edit of a few
   lines waits on no filing of its own.
2. **The constraints.** The close-out edits its decision's directory and citation comments alone; the whole tree is still judged before
   its work reaches `staging`; the settings baseline only shrinks.
3. **Where each comes from.** The one rule and the two folded asks: T46's task line and the one folded under it. O: the transcripts' seconds above.
4. **Do they describe the world here?** Yes: trial 15's stop is in 500 T33's record, and the seconds are measured 2026-12-23 (read from the transcripts).
5. **The order.** The timing first, then the check, then the workflow and the agent file that ask it.
6. **The exits.** Green: the tests of each rule and the first tier. Red: what failed recorded and the task set down, a claim that it
   cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Tests hold each rule: a red elsewhere passed over and said, the ident's and a changed file's refused in both
   modes, the newest setting refused committed or not, one filing after the whole run. The seconds of `--of` against the whole check go in the report.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no - the figures above say where the time went; the shape follows from the rule the task states.
<!-- plan-archive: T47 to T47 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T68 Approach (checklist part A)

1. **The goal, in the world.** A session is held for a repeat it did make, and never for another tree's gate or after a real change.
2. **The constraints.** The rules of `docs/process/EXPENSIVE_RUN_NOT_REPEATED/CLAUDE.md`, unchanged; each refusal comes once.
3. **Where each comes from.** G: the GM's words in that decision's sources; O: the code read 2026-12-22 (500 T58, T84).
4. **Do they describe the world here?** Yes: each fault is shown by a test that fails on the old code.
5. **The order.** After 500 T84, which restored the text. 500 T81 is apart.
6. **The exits.** Green: the guard's tests and suite pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The new cases red on the old code and green on the new.
10. **Before moving a constant.** n/a: the budget of 1 and the 3 hours stand.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Each fault breaks a rule of the decision, named above.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T66 to T66 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T74 Approach (checklist part A)

1. **The goal, in the world.** Someone changing the sync finds each behavior by name, with its reason, its edge and what would reopen it.
2. **The constraints.** The standards of `docs/process/process-format.md`; 500 T91 and T92 stay open and keep their own text.
   - (a) The cause: the decision was written about the two waits and the render, and later tasks added behaviors to the same script
     and hook with their reasons in comments alone.
   - (b) Other sites of that cause: the three were found by T50's reading of the whole script and hook for its conversion; no wider
     search is made here.
   - The owner is this decision for all three, not a new ident: two bound or avoid a wait of the hook's sync, and the third says
     which base the sync takes, which `hook_fetch_bounded` already leans on. No other ident's card, `why.md` or history speaks of a
     stale base or of the tree's taking `develop` - observed 2026-12-23, method: `grep` over `docs/process/[A-Z]*/`.
   - The 25 s, `SYNC_BOUND_S`, joins the decision's values as a GUESS, unchanged; its trigger is the decision's own, 2 of the last
     50 landed tasks.
3. **Where each comes from.** O: the commits and task lines the table names; the 25 s is a GUESS, no source giving its basis.
4. **Do they describe the world here?** Yes: read in `scripts/sync-with-main.sh` and `clone_sync_hooks.rs` on `staging`'s tip.
5. **The order.** After 500 T70, which named the constant; it is on `staging`, and the tree stands on it.
6. **The exits.** Green: `make builder-checks` with the ident checks. Red: what failed recorded and the task set down, a claim that
   it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** Each rule stands on the card, in `why.md` and in history, is cited at its code and is named by a test.
10. **Before moving a constant.** None moves.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** No fault is mended: a reader of the decision could not learn that these behaviors were chosen.

**Found and left?** none

**Performance work?** No.

**Decided by a measurement?** No.
<!-- plan-archive: T84 to T85 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T88 Approach (checklist part A)

1. **The goal, in the world.** A session's note that asks a builder for a coverage run is refused whatever else its sentence says; a note that only declines the run passes.
2. **The constraints.** `COVERAGE_FLOOR_FULL.landing_tier_only`: a builder runs no coverage; the present suite's passes and refusals hold.
3. **Where each comes from.** G: the GM's words of 2026-12-18 cited in the decision; O: process-drift's finding in 500 T61's close-out.
4. **Do they describe the world here?** Read in the code on 2026-12-23: `judged` ends `&& !hit(&NOT, words)`.
5. **The order.** The task line's test red on the old code, the module, the other tests, the decision's text.
6. **The exits.** Green: the crate's tests and the guard's suite pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** The task line's note is refused, and every declining note of both suites passes.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding it breaks: a note asking for a coverage run reaches the builder with no `COVERAGE_ASK_OK`, against `why.md`.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T89 to T89 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
