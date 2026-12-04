# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T133 promote dev/measurements/2026-12-03/468-t116-owed-after/replay.py (a session transcript's hook-output firings and bytes per window: UserPromptSubmit notes, Stop holds) to a measure subcommand in rust/gate/crates/measure/ with a make target - the hand-in flagged it as the same shape as 2026-11-26/builder-brief-replay/t334-replay.py (461 T211)
      research: rendering
- [ ] T134 the after-figure of 468 T130 (pool-idle's standing over a freed tree with the same next picks, on main since 2026-12-03 13:12Z): Stop blocks over the coordinator session's next 3 h with dev/measurements/2026-12-03/468-t115-hook-cost-after/measure.py - 5 of T107's 12 after-window blocks (10:58Z-13:20Z) re-held a pick the session had passed over by POOL_IDLE_OK because a tree was freed since; T130's case, not measurable in its 3 minutes on main (found by 468 T115)
      research: rendering
- [ ] T138 find why rust/gate/crates/lane/src/runner/check/moved/tests.rs's moved::tests::under_the_staged_tiers_the_ask_follows_develop_not_the_lane_tree is intermittently red and fix it: the fix-up 00fae0fc49's Decision 3 saw it fail in one of three coverage runs (left unfiled there; filed by T125 from the tier review of lane-128's finding f191) - reproduce by running the test in a loop, alone and under the coverage run, and name the race or shared state before the fix
      research: rendering
- [ ] T139 the headless tier-cycle (lane-dispatch=runner) still leaves its writes uncommitted or the clone behind staging when the session holds uncommitted edits in the coordinator tree: 3 of 15 passes lane-129..144 on 2026-12-03 - lane-137 (12:45Z) and lane-144 (15:22Z) left /diagram/.worktrees/coordinator at its old HEAD, its checkout blocked by the session's specs/470-builder-throughput/plan.md and tasks.md; lane-143's check (15:15Z) exited DO=fixed 1 with f201/f202 (470 T88, T89) written uncommitted, filed by hand with make file-staged - the hand step 468 T117 removed for a clean tree; read from /diagram/.git/l7r-lane/agents/lane-1{37,43,44}-*.log; rust/gate/crates/lane/src/dispatch.rs, the tier-review DO=fixed/record filing step
      research: rendering
- [ ] T140 [bugfix] pool-idle has no 'run stopped' state: while the GM has stopped the run (2026-12-03 15:40Z-, owed #144's stop rule) every newly filed task (470 T86-T89, T91; 472 T37-T39; 468 T138 T139...) blocked the coordinator's Stop once each, ~10 forced turns spent on 'make pool-hold' alone. Add a pool pause (make pool-pause REASON= / pool-resume) under which pool-idle stays silent and new filings are held as they are filed
      research: rendering
- [ ] T141 [bugfix] pool-idle offers the session a lane repair the runner owns under lane-dispatch=runner (main r198, 2026-12-03 15:57Z-16:05Z, twice) and the runner files duplicate repairs for one red (lane-147: r197, r198, r199 the same failure) - the session hand-briefed r198 (~17 builder-min wasted) and mooted r198 and r199 by hand. pool-idle never offers a runner-owned repair; the runner files one repair per failure, and moots its own duplicates
      research: rendering
- [ ] T142 [bugfix] the OWED, DUE Stop check fired on #140 at ~16:20Z 2026-12-03 though its WHEN says 2026-12-04 (the item's machine due date and its stated date disagree), and fired again while the work was in flight (a measurement agent running): honor the stated date, and pass a due item whose work a running agent of this session holds
      research: rendering
- [ ] T143 [bugfix] a builder cannot close work it finds already built when that work is a feature's last open box or a lane repair: make builder-done ALREADY_BUILT= runs task-withdraw, which refuses the feature's last box (its closing check runs only on a tick, which needs the feature report) and finds no specs/main* for a repair (F=main) - 3 session hand steps on 2026-12-03 (464 T178 and 474 T51 ticked by hand with a feature report; r199 and r198 mooted by hand with make repair-moot). ALREADY_BUILT closes each itself: the last box by tick (writing the feature report), a repair by repair-moot
      research: rendering
- [ ] T144 [bugfix] the lane batch's own main_red (rust/gate/crates/lane/src/runner/run/snapshot/red.rs) files a why-main integrate repair that no runner starts at lane-dispatch=runner (lane-147's r198, 2026-12-03 15:56:49Z: no move line), so a red merge the lane finds first is still the session's to hand-brief; start it through dispatch::builder::tier::owe as the tier's main_red does, and write its batch end line moved (468 T141 left it: T141 moots it only where an earlier red merge's repair is open)
      research: rendering
- [ ] T145 [bugfix] the lane's stall line (464 T160) counts from main's last move, not from when the waiting work arrived: at 2026-12-04 04:3xZ it woke the coordinator with 'origin/main (2d250df243) has not moved for 742 minutes while the lane has work - it waits on: 1 hand-in(s) waiting (468 T143)' though T143 had been handed in minutes before and the lane was forming its batch (main idle overnight because nothing was handed in). Count the stall from the oldest waiting hand-in's arrival, and wake no one while a batch is forming
      research: rendering
- [ ] T146 pool-idle blocks once per task filed during a RUN whose rule holds every follow-up: 4 of the coordinator's 11 Stop blocks 2026-12-03 13:12Z-15:40Z (470 T86-T89, each answered by make pool-hold alone; 1.6 forced turns an hour) - 468 T140's pause holds filings only while the pool is paused, which also stops handouts. A hold-on-file setting (filings held as filed while handouts run) would cut them; figures dev/measurements/2026-12-04/468-t134-pool-idle-after-t130/results.md
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
