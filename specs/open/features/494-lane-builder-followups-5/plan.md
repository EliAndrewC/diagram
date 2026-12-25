# Implementation Plan: feature 494

<!-- plan-archive: T01 to T01 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T15 Approach (checklist part A)

1. **The goal, in the world.** The hooks' cost known by message, so that what is cut is what costs.
2. **The constraints.** The task's line: measured, nothing changed; every fix command kept in a proposal; GUARD_MESSAGE_TERSE's budgets.
3. **Where each comes from.** G: the GM's ask of 2026-12-17, as the task's line paraphrases it. O: the transcripts and the guard log.
4. **Do they describe the world here?** Yes: the transcripts hold what each session read; the log's counts agree on the days both are whole.
5. **The order.** Before S137, S139, S140 and S141, after nothing.
6. **The exits.** Green: the record and its entry written, each lever filed. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** ranking.txt, saving.txt, yield.txt and usage.txt beside the record.
10. **Before moving a constant.** n/a: none moves.
11. **Before fitting things into room.** n/a.

<!-- plan-archive: T16 to T16 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
### T21 Filing checklist (in place of the plan review)

1. **Every figure the line names.** `rustc` at once against 477 T621's and T689's, memguard's kills, the tier's compile minutes a snapshot
   against 477 T694's and the builders' build minutes each have a section of the record; its "The two knobs" judges 8 and 2. The builders'
   minutes are read twice, from the `Phase` lines and by `make measure-compare`, `make task-time`'s two windows side by side.
2. **The population and the share sampled.** All of it, none sampled: every memory sample kept, every code-changing snapshot and every
   pool-tree line of each window. Kills before 2026-12-19T20:58Z come from transcripts, which can miss one.
3. **What it must run before.** Nothing waits for it; it waited for a working window with the pool on `develop`.
4. **What is left and where filed.** Nothing left.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** The counts stand at eight and two: `docs/process/audits/build-slot/part-3.md`, its section "The token pool", read
2026-12-25, naming `docs/records/measurements/2026-12-25/494-t21-token-pool/results.md`.
<!-- plan-archive: T22 to T23 moved to plan-done.md, 2026-12-25 (feature 375 FR-044) -->
### T56 Approach (checklist part A)

1. **The goal, in the world.** A builder compiles its work on `staging`'s tip before handing it in, and a resolver met by a revert is told which and what to run.
2. **The constraints.** 461 plan D17 (the hand-in onto `staging`), 461 T146 (a moved base applied again), 477 T49 (late notes), 477 T90 and T537 (what the resolver names), THE FLOW TEST (486 T17).
3. **Where each comes from.** O: the task line's observations of 2026-12-19, method: the hand-in runs of 494 T40 and the refusal 489 T99's ejected test met (d79b388065).
4. **Do they describe the world here?** Yes: both are red in the flow test on the base's code.
5. **The order.** T57 (the same gap in `scripts/take-tip.sh`) is open and shares no code with this; nothing waits on either.
6. **The exits.** Green: the flow test's cases and the land crate's own. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The red cases pass and the crates' other tests hold.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Tooling: no map changes. What breaks without it: a merge with no conflict that does not compile reaches `staging`, and a right resolution is refused with no road.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T58 to T59 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T60 Approach (checklist part A)

1. **The goal, in the world.** A task that waits is never started because its wait was misspelled, and the GM reads promotion as stuck
   only when promotion is stuck.
2. **The constraints.** A clause that does not parse is still no wait, failing toward a start the session sees named (451 T102); each
   thing said once (489 T87); validation's own hold said by validation (497 T31).
3. **Where each comes from.** O: the task line: 490 T92 started with T91 open, and promotion called stuck while it went on. `lane_tier/src/snapshot.rs`: "staging and develop stand without it".
4. **Do they describe the world here?** The 34 clauses above and the five status-line tests that failed on the old code, measured 2026-12-20
   (the grep and the `make rust-test` run above).
5. **The order.** The standing lines are mended in the same commit as the check that names them.
6. **The exits.** Green: the tests above pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above, and no open task line with a clause no tool reads.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** A builder started on a task whose input did not exist, and the GM was told of a block that was not there.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T40 to T61 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
<!-- plan-archive: T62 to T64 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T64 Approach (checklist part A)

1. **The goal, in the world.** A repair section's first review goes to its reviewer, and its own third round is still held.
2. **The constraints.** The task line; 477 T342 (a repair counts from its own first round); 477 T601 (the builder's tree, not the session's).
3. **Where each comes from.** O: r637's dispatch and its refusal, 2026-12-19T06:45:58Z and 06:45:59Z.
4. **Do they describe the world here?** Yes: the failing test rebuilds that dispatch, its `cwd` in a coordinator's tree and its bundle built from a pool tree.
5. **The order.** Nothing waits on it.
6. **The exits.** Green: the new test passes and `make builder-checks` is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** On the old code `tree_tests` was 1 passed, 1 failed, the failure r637's own `plan-round-cap`; both pass after.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A review was refused and a round-arbiter dispatch spent on a section nobody had reviewed.

**Found and left?**

- A ruling on a task's plan round also lifts the cap of a later repair of that task, since the trigger names the task alone: a repair's
  third round can go unheld. Not fixed here: the trigger's form is read in the arbiter's, the plan's and the records' crates
  too, a change of its own. Filed as 497 T32; lands before 497 T19.

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T65 to T65 moved to plan-done.md, 2026-12-19 (feature 375 FR-044) -->
### T81 Approach (checklist part A)

1. **The goal, in the world.** A build half's work reaches its closing half; no builder writes it a second time.
2. **The constraints.** The task line's three parts; a builder's work is never lost (constitution XIII).
3. **Where each comes from.** O: 494 T49, observed 2026-12-19, method: the pool's and the lane's logs, the phase lines, b5's reflog.
4. **Do they describe the world here?** Yes: develop's code at f6d6339eb3 still deleted by name alone, read 2026-12-20.
5. **The order.** After 494 T49, which landed.
6. **The exits.** Green: the crates' tests, then the lane's landing. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The cases: a branch moved after another hand-in read it survives that hand-in, alone and through the whole hand-in; a
   half on no ref is kept again and built on; one still kept, carried, or followed by its closing half is left alone; a commit gone from the
   object store is said; a task with its half in is not offered. Not measured: two live hand-ins at once.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Finished work was redone by a second builder and its commit stood on no ref; nothing on a map changes.

**The choices the task line leaves open.**

1. The closing half is the session's to brief, or to queue, not the runner's: a task with a hand-in ref was already left so, and the build
   half's report wakes the session with the command.
2. A handout puts the branch back and goes on, where it could have refused: the log names the commit, so nothing is left to ask.
3. A commit the object store no longer holds is said and the handout goes on without it. A refusal would hold the task for good.
4. A branch that stands is never moved by the put-back, whatever it holds: the handout builds on what it finds there.
5. A hand-brief of the same task is not refused for its open half. The session may mean to build it again.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T82 to T82 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T96 Approach (checklist part A)

1. **The goal, in the world.** A green snapshot is promoted when a filing on develop rolled a box it edited into a part; the edit stands where the box stands.
2. **The constraints.** 477 T26 (a folded finding is never dropped); 464 T118's tick rule; 477 T330's parts.
3. **Where each comes from.** G: the task line. O: the lane's log (check-3272's `kept` line) and the replay of the two tips.
4. **Do they describe the world here?** Yes: the replay above reproduced the merge's shape; the old refusal is the lane's own log line of 2026-12-19 15:38:17Z, so no red-first was owed.
5. **The order.** Nothing waits on it.
6. **The exits.** Green: the tests above and the real tips merged. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** check-3272's two tips merge through `spec_files::merged`, T83's note in part 09, nothing lost from tasks.md.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Nothing on a map changes; a promotion the lane refused now moves develop.

**Found and left?**
- The hand-in's carry, the pulls' driver (`land --merge-tasks`) and the fix-up's carry still read a rolled box as removed, so a hand-in or pull meeting a roll is refused as check-3272 was. Not fixed here: each needs the sides' commits wired in, a change of its own. Filed as 499 T13; lands before 499 T14.
- A box one side ticked or withdrew while the other rolled it into a part comes back open in the part, a closed task shown open (read from the code, not seen in a run). Not fixed here: a rule of its own for the part's merge, beside this one. Filed as 499 T14; lands after 499 T13, beside the same merges.

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T97 to T99 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
