### T25 Approach (checklist part A)

1. **The goal, in the world.** None on a map: a gate test that is red only where the code is wrong.
2. **The constraints.** The task line: the code is mended if a real start can meet the fault, else the test. No refusal, wait or knob moves.
3. **Where each comes from.** O: 511 T22's red, and the two readings of 2026-12-23 above.
4. **Do they describe the world here?** Yes: both were read in this container, on the installed `claude` and its running builders.
5. **The order.** The new test on the old stand-in, then the stand-ins, then the crates' checks.
6. **The exits.** Green: the new test and both crates' tests pass. Red: the new test still finds the stand-in ended, which refutes the cause: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The new test fails on the old stand-in and passes on the new one.
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The finding it breaks: a builder's check red with nothing wrong in the code, which costs a second run.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no
<!-- plan-archive: T26 to T29 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
### T36 Approach (checklist part A)

1. **The goal, in the world.** A commit to the lane's log, wakes or holds no longer recompiles the crates that read none of them, nine
   by the model, measured 2026-12-24 (519 T23's `replay.py`).
2. **The constraints.** A dependent names the crate it uses, with no re-export (494 T40); no hook's rule, message or setting changes; the
   new crate names nothing of the lane.
3. **Where each comes from.** G: the task line (RN-251). O: 519 T23's `replay.py` over the 771 commits to `rust/`
   since 2026-12-20, measured 2026-12-24 (its first line).
4. **Do they describe the world here?** The items are read from the six crates' sources, not from line counts (observed 2026-12-24,
   method: every `l7r_lane::` path and `use` of the six listed). What moves names only the base, below the lane, so no cycle.
5. **The order.** After T28, landed. The files and items move, then every reader's paths and manifests, then the lists that name each
   shared crate (the hook launcher's link-failure sweep, `guard-deps`, the suite selection's `readers.rs`), then the notes.
6. **The exits.** Green: the changed crates' tests, and the crates above `l7r_lane` fewer by those the model names, by cargo's manifests. Red: what failed recorded
   and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one cut, its items named by their users.
8. **The budget.** One landing.
9. **Done, measured.** Before: 66 crates above `l7r_lane`; modeled after: 57, and 1.77 to 2.47 h of compiling saved over the commits since
   2026-12-20, the low figure charging every edit of a split file to the new crate (measured 2026-12-24 (`replay.py`, nothing compiled)).
   The manifests are counted again once built.
10. **Before moving a constant.** n/a: constants change crates, none its value.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** n/a, no defect: a compile cost.

`command_rules` still stands above the lane, through `l7r_queue` and `l7r_guard_run_state`, which it uses for other things; it names the new
crate for these items and drops its own line for the lane. It is not one of the nine.

**Found and left?** none

**Performance work?** no - a crate split chosen by RN-251's reading; T36 carries no `[perf]` tag.

**Decided by a measurement?** yes - adopted, on the replay above, recorded in `docs/process/audits/declined-rust-compile-levers.md`, which
names `docs/records/measurements/2026-12-24/519-t36-lane-facts/results.md`.

<!-- plan-archive: T37 to T37 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
<!-- plan-archive: T39 to T39 moved to plan-done.md, 2026-12-24 (feature 375 FR-044) -->
