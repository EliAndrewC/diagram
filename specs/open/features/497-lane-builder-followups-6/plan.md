# Implementation Plan: feature 497

<!-- plan-archive: T01 to T04 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t04-to-t25.md`
- `plan/02-t27-to-t53.md`
- `plan/03-t60-to-t71.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T73 Approach (checklist part A)

1. **The goal, in the world.** A light builder that changes documents runs its stop point and hands in, and no Rust builder is spent.
2. **The constraints.** 497 T09: a light tree hands in documents and comments alone. 485 T58: the answer that skips the compile is
   given only where it is sure.
3. **Where each comes from.** O: 495 T55's report; the two rules are those tasks', stated in the files' own comments.
4. **Do they describe the world here?** Yes: the rule was read in the code of `develop` and `staging` on 2026-12-20, and both lacked
   the records.
5. **The order.** Nothing waits for it.
6. **The exits.** Green: the cases below pass. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The files of 495 T55's refusal are handed in from a light tree (`hand_in/tests/light.rs`) and read as
   `comments` (`rustc/tests/comments.rs`); another `.json`, the same name elsewhere and a script in an archive directory stay code.
   The fault was seen in the world, so no test was run on the old code first (494 T94).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The hand-in's refusal and `make builder-checks`' `code` verdict on records the brief itself asks for.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

<!-- plan-archive: T74 to T75 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
### T79 Filing checklist (in place of the plan review)

1. **Every figure the line names.** The step's wall seconds and waits, a step and a crate, before and after, in the record's one table; T75's reading beside it.
2. **The population and the share sampled.** Every builder check's step of five or more crates in the day after, 136, and the day before, 178, all read.
3. **What it must run before.** Nothing waits for it.
4. **What is left and where filed.** Nothing left.

<!-- plan-archive: T84 to T84 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
<!-- plan-archive: T87 to T87 moved to plan-done.md, 2026-12-22 (feature 375 FR-044) -->
### T93 Approach (checklist part A)

1. **The goal, in the world.** An edit to the builders' queue no longer rebuilds the crates that read the event log alone.
2. **The constraints.** The task line (crates of about 10-20k by the module graph, ranked by the replay, one hand-in a crate); 494 T40's
   rule that a dependent names its pieces, no crate re-exporting another; no behavior change; every crate's tests green.
3. **Where each comes from.** G: the GM's ask of 2026-12-20, quoted in the task line. O: the ranking and the replay.
4. **Do they describe the world here?** `rank.py` over the six on develop's tip `c55689f970`, `graph.py` over the queue, the replays,
   measured 2026-12-21 (`rank.txt`, `graph-before.txt`, `replay-candidates.txt`, `replay.txt`).
5. **The order.** After 497 T92's land and task split; before the next crates' (499 T91) and 499 T90's further queue cut.
6. **The exits.** Green: every changed crate builds and passes, and the replay shows the saving. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: three cuts replayed (`replay-candidates.txt`); the two-way one taken, the third's set-down guard
   being one file with the readings the policy asks.
8. **The budget.** One landing.
9. **Done, measured.** 530.6k lines a queue commit against 636.0k, measured 2026-12-21 (`replay-after.py`, `replay.txt`).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not a defect: a build-cost change; nothing a reader of the map sees.

**Found and left?**

- `l7r_queue` stays at 29.4k lines, measured 2026-12-21 (`replay-after.py`), over the task's 10-20k: `policy`, `repairs`, `facts` and the set-down guard's readings are one
  knot of cycles no file move parts, and `set_down_hooks.rs` holds the readings and the Stop guard in one file. Not fixed here: it needs
  items moved and a file divided, past one crate's hand-in. Filed as 499 T90; lands before 499 T91.
- Not a defect, a build cost no reader of a map sees: the other five crates over 20k lines, measured 2026-12-21 (`rank.py`):
  `l7r_gate_checks`, `l7r_records`, `l7r_gate_lane_batch`, `l7r_guard_run_state`, `l7r_gate_measure_time` are the task line's later hand-ins, one a crate in the ranked order; one hand-in a crate, and this
  feature takes no more tasks (its cap of 100), so 499 T91 carries them on in `rank.txt`'s order.

**Performance work?** yes - it makes the builders' loop faster: a queue commit recompiles fewer lines (above). Compile memory and
seconds were not measured (the record's Limits).

**Decided by a measurement?** yes - the cut adopted, recorded in `docs/process/audits/declined-rust-compile-levers.md` beside 497 T92's
entry, naming `docs/records/measurements/2026-12-21/497-t93-queue-split/results.md`.

<!-- plan-archive: T94 to T94 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
<!-- plan-archive: T98 to T98 moved to plan-done.md, 2026-12-20 (feature 375 FR-044) -->
### T26 Approach (checklist part A)

1. **The goal, in the world.** A crate split's figures - the harnesses' peak memory clean and after an edit, the test build's
   seconds, the share of code a commit compiles - got by one `make` command each, not a fourth copy of the scripts.
2. **The constraints.** The task line: one Rust subcommand of `l7r-gate measure`, tested on a scratch workspace, giving the
   figures of 494 T41's `results.md` again on the same commit; new Rust owes 100% line coverage from its own tests.
3. **Where each comes from.** G: the task line (461 T211's rule). O: 494 T41's `results.md`, `replay.txt`, `rss.tsv`, `runs.txt`.
4. **Do they describe the world here?** Both runs are on `a581587520`, 494 T41's commit, measured 2026-12-20 (the two commands below), T41's log range staging's `c3cfdc79ea`:
   - the replay, measured 2026-12-20 (`make crate-split-replay REV=c3cfdc79ea LAYOUT=a581587520 SINCE=2026-12-04 OLD=rust/guard/src
     CRATES="rust/guard/run_state rust/guard/session rust/guard/tree_rules rust/guard"`), gives 300 commits, session 220, run_state 83,
     tree_rules 52, the leaf 32, a mean of 2.33 crates and 50%, the leaf's paths the same 17 with the same counts, each as `replay.txt` has it
   - its lines, measured 2026-12-20 (the same command), are 84,544 whole and 42,665 a commit against `replay.txt`'s 84,211 and 42,399, because `replay.py` read T41's working tree as it stood before its commit: run on a checkout of `a581587520`, measured 2026-12-20 (`python3 -I replay.py <checkout> 2026-12-04 c3cfdc79ea`), it prints 84,544 and 42,665 too
   - the build, measured 2026-12-20 22:57Z to 23:24Z (`make crate-split-build WORK=/tmp/497-t26-build REV=a581587520 TOOLCHAIN=1.87.0 CRATES="l7r_guard l7r_guard_run_state l7r_guard_session l7r_guard_tree_rules" EDITS="guardt=guard/run_state/src/guards/make_only_hooks.rs sessiont=guard/session/src/guards/pool_idle_hooks.rs"`, beside other builders, load 19 to 92), gives these GiB peaks and seconds, two passes each, against T41's:

     | | here | T41 |
     |---|---|---|
     | run_state library, test harness | 0.43, 0.43; 0.65, 0.65 | 0.43, 0.43; 0.66, 0.65 |
     | session library, test harness | 0.33, 0.33; 0.52, 0.53 | 0.33, 0.32; 0.51, 0.52 |
     | tree_rules library, test harness | 0.25, 0.24; 0.32, 0.33 | 0.24, 0.24; 0.32, 0.32 |
     | the leaf's library, test harness | 0.25, 0.25; 0.30, 0.31 | 0.25, 0.25; 0.30, 0.30 |
     | after the run_state edit: its library, harness | 0.35, 0.34; 0.54, 0.54 | 0.36, 0.35; 0.54, 0.50 |
     | after the session edit: its library, harness | 0.25, 0.24; 0.39, 0.39 | 0.24, 0.24; 0.39, 0.38 |
     | the test build after the run_state edit, s | 61.6, 60.0 | 113, 71 |
     | after the session edit, s | 20.8, 27.0 | 26, 25 |

   - every peak is within 0.04 GiB of T41's, most equal, measured 2026-12-20 (the table above), and the walls follow load (T41's own Limits), the run_state edit's here at load 19 to 26 against T41's 36 to 66, measured 2026-12-20 (`runs.txt`)
5. **The order.** No task waits on it; it stands beside `measure`'s other promoted scripts.
6. **The exits.** Green: the replay's and the build's figures given again on `a581587520`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The two runs of item 4, measured 2026-12-20 (the commands there), and `make builder-checks` green over `measure_lane`, `measure` and the gate, observed 2026-12-20, method: its run in this tree.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The perl edit's miss and the archive's refusal above are faults of the scripts, fixed in the command
    that replaces them; no map or check moves.

**Found and left?** none.

**Performance work?** yes - a measurement tool for where the builders' compile memory and time go (451 FR-013); no engine speed.

**Decided by a measurement?** no - the figures re-measure 494 T41's; nothing is adopted or declined.


<!-- plan-archive: T92 to T92 moved to plan-done.md, 2026-12-21 (feature 375 FR-044) -->
