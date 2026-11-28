# Tasks - feature 461, the landing lane

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `plan.md` (CLEAR at round 3: D1-D15 and its phases 0 to 5), `spec.md` (US1-US5, FR-001 to FR-010), `data-model.md`,
`contracts/lane-cli.md`, `quickstart.md`, `research.md` (R1-R3).

Every task is tooling, so every task is `research: rendering`. Each task is one plan phase item, sized for one builder (at most three
jobs, `scripts/container/builder-brief.md`), and leaves the session a working route when it lands (plan, "The phases - each usable
on its own"). Each line names its files, its D-numbers, its Verify (the plan's) and its order. A task whose files include a HELD
file (`rust/guard/src/**` but its tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit
FILE=<file> WHY="<reason>"` for each before the first edit. Each new refusal's test is written first and seen red, then the check
deleted and the test seen red again (constitution XVIII). New code owes 100% line coverage from its own tests (plan, X). American
spellings, hyphens only.

**Ready now** (nothing blocks them): T01, T03, T04, T05. T02 is ready once T01 lands. Every other phase-1 task waits on T05, the
baseline taken before the first code edit (plan, XIII).

**The 451 parts this feature takes over** (spec, "Taken over from feature 451"), each carried by the task named: T302 part 1 (T03
confirms it), T302 part 4 (T30), T307 part 2 (T06), T307 part 3 (T14), T307 part 1 and the T307 box (T27), T308 (T16), T405 (T28),
T415 (T26). Not taken over but answered: 451 T525, its removal replaced by D1, carried by T30. Their 451 boxes were closed at the move
of 2026-11-27 (feature 462, FR-003), each pointing to the task here that carries it; T302's parts 2 and 3 moved to feature 462 as
`451 T302`.

## Occasions

- none: tooling only - the gate's land, task, tree and new lane crates, the guard's shared queue and its gate-write, pool-idle,
  stall-watchdog and clone-sync guards, the Makefile and `scripts/`; no map feature, sheet, glyph, placement rule or research page
  changes.

## Dependencies

Phase 0 (T01-T04) changes nothing for the session. Phase 1 (T05-T10) is the hand-in: T05 first, then T06 and T07 side by side, T08
after both, T09 after T07, T10 after T08. Phase 2 (T11-T23) is the lane: T11, then T12 and T13, T14 after both, then T15-T22 as each
line says, T23 the phase's real batch last. Phase 3 (T24-T26) after T23. Phase 4 (T27-T30) after phase 3 is in use. Phase 5 (T31)
over the first like window after phase 3 is the route.

## Implementation strategy

Land phase by phase: each phase is a working route on its own (constitution XV), so a blocked phase stops none before it. Phase 1
alone already moves the night's refusals before a gate onto the builder with the context; phase 2 takes integration out of the
coordinator (US1, US3); phase 3 the whole red path (US4, US5); phase 4 makes the lane the one route; phase 5 measures it.

## Tasks

### Phase 0 - the record (no engine code; plan, "The phases")

### Phase 1 - the hand-in (US2, FR-002; D3, D4, D14)

### Phase 2 - the lane (US3, FR-003, FR-005; D1, D2, D5, D6 steps 1, 2 and 4, D7, D8, D9, D13, D14)

### Phase 3 - the whole red path (US4, US5, FR-004; D5, D6 steps 3 and 5, D7, D14)

### Phase 4 - the one route (FR-001, FR-008; D10, D11)

- [ ] T30 Phase 4: land-alone retired - `rust/gate/crates/land/src/land/alone.rs` and `land-alone.sh` steps 1 to 6 (among them step 2, the task's own sections committed apart, and step 3, the attribution of uncommitted files by the event log) removed; step 7 moved to `scripts/take-tip.sh` and run by `scripts/sync-with-main.sh`'s `sync-in` where `git pull` would stop on a dirty sectioned file; `land/writers.rs` STAYS; the `-land` worktree NOT removed (it is the lane's tree, D1); the lane's next batch green (D11; plan, "What retires"). Verify: the land crate's tests; `make hooks-test`; `sync-in` taking a tip over a dirty sectioned file in a scratch clone; the lane's next batch green. Lands after T29. Closes 451 T302 part 4 (T302's box stays open in 451 for parts 2 and 3) and 451 T525 (its removal of the `-land` worktree replaced by D1: the worktree stays as the lane's, its cache the lane's warm cache): a pointer here on each box.
      research: rendering
### Phase 5 - the after-measurement (FR-006, FR-007, FR-010; D12, D13)

- [ ] T31 Phase 5: the after-measurement - over the first like window after phase 3 is the route, chosen by D12's likeness test (eight hours or more of builder work, trees held and median load within their GUESS bands), D12's script run and every figure of its table beside the night's, both windows' trees held and median load stated beside each figure where they differ (FR-010), each per-task figure beside task size (FR-007), total tokens per landed task by kind and actor (FR-006); D13's waits reported apart, the queue entries that waited on another task's landing named; then `make feature-report F=461 WRITE=1` (D12, D13; the Success measure). Verify: the figures re-derived from their recorded command outputs; the GM reads the comparison. Lands after T26 and a like window after it.
      research: rendering
- [ ] T35 Phase 5: settle the number of builders (L7R_BUILDERS, a GUESS at 3) by measurement once the lane takes integration off the coordinator (the GM 2026-11-27, his sixteenth process-reviewer message in specs/449-rust-codebase/port-talk-gm-goal.md: 'this reflects a huge impact to our throughput where we don't want to wait until later'): over like windows (FR-010: trees held and load stated) run 3 and 4 builders, each window long enough for its own landings, and compare landed tasks per hour of wall clock and per tree-hour, total tokens per landed task by model (451 T532), the cross-blocking row and the lane's queue wait, CPU stall and memory peak (make sampler-report rows by trees held); the night's figures as the starting point (observed 2026-11-27, method: make sampler-report 02:00Z to 15:00Z - four trees held about 420 min and three about 220, memory peak 59% and 31% of 10 GiB, median load 14.3 and 12.5 on 22 cores, CPU stall 1.04 s and 0.69 s a sample, integration the bottleneck so throughput not comparable); the knob set by the result with its dev/audits/ entry (measurement, falsifier, cadence) - lands after T23 (the lane running), beside T31
      research: rendering
- [ ] T77 an open batch keeps a change a later hand-in superseded: 462 T278's closing half handed in cf6a3887ee over the stopped batch 462-2 that held 0075e5fa37, and the resume ran 462-2 again with 0075e5fa37 (attempt 2, the same first-pass refusal, 2026-11-28T03:4xZ) - so a stopped batch can never clear by the fix that answers it; the resume should drop a superseded change from its batch and form the next batch with the hand-in that superseded it (rust/gate/crates/lane, runner/run.rs's resume and log::state's superseded), red-first with that case
      research: rendering
- [ ] T79 a batch change whose task is already ticked on main is ejected as a red, not read as landed: batch 462-2 held 462 T278's first hand-in (0075e5fa37) while T278 landed by hand from its closing half (cf6a3887ee); attempt 4's first pass refused 'T278 is already ticked' and the lane ejected it as repair r2 (why red, 2026-11-28T04:0xZ, .git/l7r-lane/attempts/462-2-4.log) - an open repair with nothing to repair, offered first to every free builder; read a change whose tasks origin/main ticks as landed (log::state, the runner's step), and let an entry whose tasks all landed close - red-first
      research: rendering
- [ ] T82 US6 (FR-011) part 2, every handout path reads the one policy and a departure is refused: make builder-next, make builder-done's next dispatch, make queue's pick, make builder-brief, the pool-idle Stop guard, the set-down Stop hook's start-the-next (set_down_hooks next_performance_in) and make task-start single and bundle (US6's 17-file search) ask part 1's reader, none keeping a rule of its own; make builder-brief and the Stop guard refuse a departure naming the policy's pick, escape SCHED_OK with its ground (the pick cannot be worked yet for a reason the tool cannot see) recorded; lands after part 1
      research: rendering
- [ ] T83 US6 (FR-011) measured, SC-007: replay the pool's log of 2026-11-28 under a policy giving 461 every builder it can use - every handout path names a ready 461 task wherever one stood ready and a performance or [bugfix] task of any feature ahead of both - and, over the first like window after parts 1 and 2 land, count free trees given to work the policy ranks below a ready one, the escapes with their grounds beside the figure
      research: rendering
- [ ] T80 gate-write: a make target that writes a tracked spec file aimed into a gated tree is let through - task-withdraw, queue-add, gm-reviewed beside task-add (held since 461 T27); rust/guard/src/guards/gate_write_hooks.rs MAKE_WRITE; measure each one's writes against preflight --tree-check first (make append is unseen on purpose, 405 T41); observed 2026-11-27 by reading MAKE_WRITE against the Makefile
      research: rendering
- [ ] T96 a repair entry ejecting several changes cannot be handed out: make builder-brief REPAIR=r3 (462 batch 462-3's six ejected changes, 2026-11-28T05:3xZ) applied the first done commit onto the tree uncommitted, then refused the next ('the handout could not build on refs/l7r/done/462-T545 ... 13 staged path(s) stand uncommitted') and gave the tree back - builder_tree's build_on takes one done commit; apply a repair's changes in order onto the tree (each committed scratch, or the carry's own stacking), or hand each innocent change back to the lane apart; red-first with a two-change entry
      research: rendering
- [ ] T95 make builder-brief and make builder-next take a repair entry of kind integrate (why push, T19; why conflict, T25): builder_queue/repairs.rs passes every integrate entry over as 'no kind make builder-brief takes yet: brief its builder by hand', so each conflict or failed-push repair costs the coordinator a hand brief, where D7 hands it to a fresh builder with the entry's attempt file; rust/guard/shared/src/builder_queue/repairs.rs, rust/gate/crates/task/src/builder_brief.rs
      research: rendering
- [ ] T91 462 T549's ejected done commit (1136054db4, lane repair r1, why unplaced, 2026-11-28T02:54Z) carries the '#! order=queue' rule FR-011 overrules - a queue's order jumping 462's own performance work in builder_queue next, set_down_hooks next_performance_where and task_start perf_first; its repair is still offered to free builders as READY work (461 T81's reader ranks it as 462 share work). Withdraw r1's rule or rebuild it as T81's within-feature step 5 only; 462's queue.txt header line is then a comment (rust/guard/shared/src/builder_queue/policy.rs); lands before T82
      research: rendering
- [ ] T94 461 T81's reader names an unlisted task that cannot start: policy::unlisted_of skips no task whose line waits ((waits: ...), after T<n> open, another's 'lands before' it - set_down_hooks' private waits) nor one a GM-question ruling holds (holds::held, holds::named) or parks (parked::held_task), where next_performance_in skips all four; once T82 wires the handout paths onto policy::ranked an all or floor feature's pick could be a task that must wait - share waits/holds with the reader (rust/guard/shared/src/builder_queue/policy.rs, rust/guard/shared/src/guards/set_down_hooks.rs); lands before T82
      research: rendering
- [ ] T104 US6 (FR-011) part 2b: the set-down Stop hook's start-the-next (shared::guards::set_down_hooks next_performance_in) and make task-start single and bundle (rust/gate/crates/task task_start.rs, task_start/bundle.rs) ask l7r_shared::builder_queue::policy::ranked and keep no rule of their own, the clone resolved from common (T82's build half's handoff, NOT DONE items 3-4); lands after T82
      research: rendering
- [ ] T107 [bugfix] a test that never ends stops the lane for hours with no wake: batch 461-4's gate (461 T77/T79, bf68e5b8d8) was held 4 h 51 min (290.5 minutes, 06:42:52Z to 11:33:17Z 2026-11-28, the `run` line), the lane crate's coverage test binary 4 h 33 min of it (16412.4 s, the attempt log's `cover tests lane` line; l7r_gate_lane-9d4c5611f952011c under cover-gate), one batch::tests thread blocked in pipe_read and one runner::run::tests thread in do_poll, its children reaped by none; rustc/alive.rs records a run past 30 s but never ends one, and make lane-wait wakes only on a lane line, so neither the lane nor the coordinator learned of it until the GM asked; give a test run a ceiling (a knob, its kill read as red) and have lane-wait or the watchdog say a batch gating past a bound
      research: rendering
- [ ] T109 [bugfix] a first-pass hold ejects the held change as a red: batch 461-5's attempt 3 (2026-11-28T12:2xZ, .git/l7r-lane/attempts/461-5-3.log) refused 461 T36 on 'held by T107 [bugfix] ...' - a started task (T107, being built in a pool tree) whose files T36's delta touches, a hold that ends when T107 lands - and the lane ejected T36 as repair r7 (why red) where it should wait; T76 pinned a hold row as Unnamed but this row's text names T36's task, so attribute.rs placed it; read a hold row as a wait (the change left waiting, the batch's others run), red-first with that row
      research: rendering
- [ ] T110 [bugfix] a handed-in task's started mark outlives its hand-in and holds the lane: 461 T107's mark (task-starts.jsonl, tree diagram-backlog-t269, started 11:42Z 2026-11-28) stood after its builder-done released the tree, and the landing's first pass held every batch change whose files T107 touches - batch 461-5 ejected 461 T36 (repair r7) and T87 (r8) on 'held by T107' - until the session ran make task-unstart at 12:23Z; a 451 T104 mark of 2026-11-26 stood in the clone too; make builder-done should unstart its tasks' marks at hand-in (the work is the lane's then, not the tree's), red-first
      research: rendering
- [ ] T97 The notices that still send the coordinator to make land in its clone, which T29 now refuses there: the batch-landing order notice at make decide (rust/guard/src/guards/static_runs_hooks/order.rs:179, 'Start make land F= T= ...'), the holding box's 'land it with make land F= T=' lines (rust/guard/shared/src/speckit.rs:617, :647), scripts/sync-with-main.sh:324's 'Land the task with make land', and scripts/container/builder-brief.md:113's phase-1 landing step - each to name make builder-done / make lane-start (the lane lands), so a session that follows a notice is not refused (found by 461 T29's builder, 2026-11-28)
      research: rendering
- [ ] T98 The notices that still send the coordinator to make land in its clone, which T29 now refuses there: the batch-landing order notice at make decide (rust/guard/src/guards/static_runs_hooks/order.rs:179), the holding box's 'land it with make land F= T=' lines (rust/guard/shared/src/speckit.rs:617, :647), scripts/sync-with-main.sh:324, and scripts/container/builder-brief.md:113's phase-1 landing step - each to name make builder-done / make lane-start, so a session that follows a notice is not refused (found by 461 T29's builder, 2026-11-28)
      research: rendering
- [ ] T99 the lane's landed line reports the minutes since the last resume, not the batch's: 462-4 'landed' minutes 0.1 against 12.9 run minutes over 5 runs and 91.7 wall (461-2: 0.0 against 4.3; 462-2: 0.4 against 2.0) - FR-005's status line and D12's figures read it; rust/gate/crates/lane (the landed event's minutes summed over the batch's run lines, kept across a resume); observed 2026-11-28, method: dev/measurements/2026-11-28/461-t23-lane-first-batches/t23-batches.py over lane.jsonl
      research: rendering
- [ ] T100 make task-time books none of a lane batch's gate: over SINCE=2026-11-28T05:49:00Z no line names the lane's tree (grep -c diagram-backlog-land: 0), its landings' side shows 20.9 working minutes where batch 461-3's run took 28.5, and its Unbooked line holds '3878 phases tied to no run (282.0 min)' - the runner is detached, so its make land Phase lines (clone = the lane tree) meet no session tool call; book Phase lines whose clone is the lane's tree to the landings' side by the lane log's batch span (rust/gate/crates/measure task_time); T23's verify and T31's figures need it; observed 2026-11-28, method: dev/measurements/2026-11-28/461-t23-lane-first-batches/task-time-since-0549.out
      research: rendering
- [ ] T101 lever: a lane batch holds one feature (D5, make land takes one F=), so an interleaved queue lands in batches of one - at 2026-11-28T06:17Z 462-5 took one change while the queue stood 462, 461, 462 x7, 461 (batches 1, 1, 6, 1, 1 where a batch across features would make 2); price a make land over several F= (each feature's ticks and first pass) against the gate minutes a batch saves (13 to 23 min a lane gate at load 30, dev/measurements/2026-11-28/461-t23-lane-first-batches/results.md)
      research: rendering
- [ ] T113 [bugfix] a hand landing and the lane runner share the lane's tree (diagram-backlog-land) with nothing between them: since T29 make land outside the lane runs land-alone there, and a runner started by any hand-in (or make lane-start) carries and gates its batch in the same tree at once - 2026-11-28 13:30Z the hand landing of 462 T563 exited 2 after 39 s with the tree's guard build stamped failed, beside batch 461-6's carry, and batches 462-8 and 461-6 ejected T547 and T77/T79 in conflict meanwhile (r10, r11; whether by the collision unknown); the session stopped the runner by hand (make lane-stop NOW=1) three times overnight for the same; one lock over the tree - the runner waits on a hand landing, a hand landing waits on a batch in flight or is refused naming it (rust/gate/crates/land/src/land.rs land-alone, rust/gate/crates/lane/src/runner.rs)
      research: rendering
- [ ] T114 T82's builder-brief departure test asks a bundle of tasks as one piece of work: T104's plan review round 1 blocked the same question (D3: a mixed bundle - one class task, one not - must be judged member by member, or the class member hides the other's departure); bring builder_brief.rs's departure (policy::asked/departs, T82) to ask each member, as T104's policy_departure does (rust/gate/crates/task/src/builder_brief.rs, rust/guard/shared/src/builder_queue/policy.rs); lands with or after T111
      research: rendering
- [ ] T120 the batch fix-up and cross-feature batches (US4, FR-004 and FR-005 as amended 2026-11-28, the GM: "fix all the coverage issues all at once"): a red batch's placed coverage, lint and format reds go together to one fresh fix-up builder on top of the batch (one coordinator wake), then one more gate, the batch landing whole; other placed reds eject as before; a batch takes hand-ins of any feature in order, cut only at LANE_MAX or a held hand-in. The plan owes: D5's 'one feature a batch, because make land takes one F=' (make land over several features), data-model.md's batch-cut row, D6 (its Why quoting the old US4, its step 2 ejecting a single placed coverage candidate), D9's wake list (the fix-up wake), FR-005's stall bound never firing on a batch waiting for its fix-up builder, and T101 (cross-feature batches priced as a lever, now required: retire or rescope). Paths: rust/gate/crates/lane/src/batch.rs, runner/run.rs, attribute.rs, halve.rs, rust/gate/crates/land
      research: rendering
- [ ] T121 spec-lint's figure check is scoped to a paragraph, so one labeled figure (a 'round N's own run') anywhere in a list item lets every other figure of that paragraph pass bare - e.g. 461 spec.md's Review history line citing 'the 4 h 51 min stall' with no label of its own (spec-fidelity round 1 of the 2026-11-28 amendment); scope the label to the figure's own sentence or clause (rust/gate/crates/checks/src/checks/spec_figures.rs 127-150)
      research: rendering
- [ ] T122 [bugfix] the lane's first pass refuses a batch on the COORDINATOR's own check passes that have no ledger row yet - passes of none of the batch's tasks (a spec-fidelity round, an escalation-check, a round arbiter dispatched from the session's clone): batch 461-7 stopped twice, attempts 2 and 3 (2026-11-28 ~16:00Z, .git/l7r-lane/attempts/461-7-2.log and -3.log), each cleared only by the session writing its rows and restarting the lane; the lane's first pass should judge only passes tied to the batch's tasks (the pool's log ties a builder's pass to its task, 451 T305) and leave the session's to the session's own push (rust/gate/crates/land/src/land/cheap.rs ledger_refusal, rust/gate/crates/reviews/src/reviews/ledger_passes/left.rs)
      research: rendering
- [ ] T92 make verify's review commit (l7r-gate own-split, rust/gate/crates/task/src/own_split.rs, 461 T36) keeps no put-back rule: a clone file the bundle edited and reverted while another task's change remains is taken whole into the review commit, so the reviewer sees the other task's change (land-alone's Python dropped it by reading each Edit's strings from the transcripts, 451 T202). No case met it: the last 8 review commits held 0-27 files, none since pool trees (2026-11-25); port leaves_change only if a verify bundle meets one
      research: rendering
- [ ] T111 once T94 is carried, drop set_down_hooks::startable (461 T104), the start-the-next's own skip of an unlisted class task that waits, a ruling holds or a parked stage's - T94's policy::unlisted_of makes the same skip, so it is always true then; and swap policy_departure's own rank of the asked work for T82's policy::asked and policy::departs (rust/guard/shared/src/guards/set_down_hooks.rs); lands after T82 and T104
      research: rendering
- [ ] T112 tests/hooks/test-set-down-hooks.sh section 14's 'a prompt while it waited' case is timing-bound (a 0.5 s sleep against L7R_IDLE_CHECK_SECS=2) and failed 1 of 3 runs at load 23-32 on 22 cores, observed 2026-11-28 in T104's tree (rc=2, the block said where silence was owed); 46 of 46 on the other two
      research: rendering
- [ ] T115 [bugfix] a lane start whose tree a hand landing holds (461 T113's tree_lock) still spawns the runner through the lane tree's launcher (scripts/gates/l7r-gate.sh), which builds the lane's l7r-gate where stale in that tree while the hand landing runs there, and the start can say 'holds no lock after 5 s' of a runner that comes up after its build (rust/gate/crates/lane/src/runner.rs start, prebuild; the launcher's build is outside the lock)
      research: rendering
- [ ] T116 [bugfix] while the lane's runner waits on a hand landing holding the lane's tree (461 T113's tree_lock: the batch step put off each poll), nothing on l7r-lane/lane.jsonl or in make lane says so - a hand-in shows waiting with no word of why; needs a lane-log event (data-model.md's table, rust/gate/crates/lane/src/log.rs EVENTS) and make lane's line (rust/gate/crates/lane/src/runner/run.rs step, lane.rs)
      research: rendering
- [ ] T102 an integrate repair of several changes (T19's failed push) whose EARLIER change conflicts on the handout is still refused: builder_done.rs build_on keeps only the last change's conflict (git picks nothing over unmerged paths), so make builder-brief REPAIR= for such an entry refuses and the coordinator briefs it by hand; stop at the first conflicting change, leave it unmerged, and hand the builder the rest to apply stacked after resolving, each logged builds-on so its done supersedes every ref (rust/gate/crates/task/src/builder_done.rs, builder_brief.rs; found by 461 T95's plan review, 2026-11-28)
      research: rendering
- [x] T103 x Withdrawn 2026-11-28: filed by mistake, a placeholder title from a probe of task-add's output
      research: rendering
- [ ] T117 the lane halves on a landing refusal that is no change's red: batch 461-5 attempt 7 (461-5-7.log) had its gate GREEN and stopped only on land's 'review passes with no ledger row' (land/cheap.rs ledger_refusal; the owed pass not named by the refusal and not proved - candidates: 461 amendment passes whose rows reached main at 12:28:59Z/12:32:45Z, 9a4c49f5ea 264b72951b, after the 12:23:11Z carry, or the 387 s 4-block BLOCKED plan review the next landings wrote, b5e299f6cd and again c3e5abd83d, a duplicate row now on main twice; none of T95/T96's three passes, whose rows ff74516187 carries), red:[] in lane.jsonl; halve.rs read it red, ran [6d23 ba47] green then [68e1] green and ejected ff74516187 (461 T95 T96) inferred as repair r9 - its rows present, the refusal query over it rc 0; a ledger refusal should write or recarry and rerun, not halve
      research: rendering
