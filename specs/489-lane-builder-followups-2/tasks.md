# Tasks - feature 489, lane and builder follow-ups, second feature: the 100-task cap, the move tool, and 477 and 485 closed by it

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-16 round 3); `plan.md` (FAITHFUL, 2026-12-16 round 3), its decisions D1 to D13 and its parts `plan/decisions-01-d1-to-d10.md`, `plan/decisions-02-d11.md`.

**What is filed now**: the plan's steps ("The steps, as units for `make task-add`") are filed with `make task-add`, each its own task; a tooling defect found while 477 is closing is filed here too, since 489 is 477's successor and 477 takes no new task.

## Occasions

- none: no map, sheet, glyph or placement changes

## Tasks
- [ ] T05 [kind: mechanism/tooling] (waits: T04 lands) 489 plan step 2c, make task-move (D4, D6 to D9, D12; FR-004, FR-006, FR-011, FR-012): a closing feature's open tasks carried into its successors in run-list order, each renumbered by next_id, its line, plan section, plan-review record, queue entry, run-list place and holds moved, every part file read (a duplicate box once), the fill at most 50 (one setting) and never to the cap, further successors claimed, the old box ticked 'Withdrawn <date>: moved to <new>'; red-green on SC-002 and SC-005
      research: rendering
      folded in: [kind: mechanism/tooling] T02's count (rust/gate/crates/task/src/task_add/id.rs count) subtracts the ids specs/task-map.tsv records as moved out of a feature (489 D2's last clause), once the map's reader (T04) and the move exist
      folded in: [kind: mechanism/tooling] from 489 T04's hand-in: make task-move writes specs/task-map.tsv through speckit/moved.rs's would_loop and checks it with read, and writes a moved queue entry's waits in the <feature>:T<n> form moved.rs reads [late: b6 held T05]
      folded in: [kind: mechanism/tooling] T05's closing half also builds what its build half left of 489 D7 and D10(a): an open task's lines of the closing feature's arbiter.jsonl and gm-review.jsonl copied into the successor's, references rewritten as D6, and repairs.jsonl's owed repairs renamed (rust/gate/crates/task/src/task_add/task_move.rs; handoff l7r-handoffs/489-T05-build.md) [late: T05's hand-in a91a6db619 waited on its landing]
- [ ] T06 [kind: mechanism/tooling] (waits: T03 T05 land) 489 plan step 2d, the readers moved onto the resolver (D10; FR-005, FR-008): every reader step 2a recorded resolves an old reference through speckit/moved.rs; SC-002 in a test feature, and SC-003's scratch clone with the closed directories removed
      research: rendering
- [ ] T07 [kind: local/tooling] (waits: T06 lands; the session runs it, D11) 489 plan step 3, the moves (D11; US3, FR-007): run by the session once no pool tree holds a 477 or 485 task and no hand-in of one is unlanded - make task-move F=477 TO=489, then F=485 TO=490, filed by make file-staged; resume on the new references once on develop; 477's and 485's Status Closed naming every successor; SC-003 checked
      research: rendering
- [ ] T12 [kind: local/tooling] flow case: a tier repair handed in keyed 'main r<n>' (repair_of r<n>, no handed_in) lifts the correctness tier's wait on the change it repairs and the promotion moves develop - the flow world (rust/gate/crates/lane/src/flow/tests.rs) hands in only as 900 T01, so it needs an ejected repair commit and a pool tree held as main r<n>; 489 T09 pinned it in snapshot/tests/waits.rs's r603 replay only
      research: rendering
- [ ] T10 [kind: mechanism/tooling] 489 D1's filers that cannot choose, after T02's cap: the lane's carry (rust/gate/crates/lane/src/review/carry.rs through task_add::cli_wrote_by) on a task-add refusal that names successors files into the last one on the **Successors**: line whose spec is not Closed (today it keeps the finding deferred, so every lane finding for 477 - 600+ tasks, past the cap - stays deferred once T02 lands), and scripts/container/builder/common.md's filing rule tells a builder the same
      research: rendering
- [ ] T11 [kind: local/tooling] l7r_shared::checks::arbiter::LANE_FEATURE is still 477 (rust/guard/shared/src/checks/arbiter.rs:120): make task-add F=main's message names F=477, which T02's cap refuses (477 holds 600+ tasks), and the arbiter's lane asks are recorded in 477's directory, which 489 FR-008 says no live work reads after the move - moved to 489 with 477's close (D11 (f))
      research: rendering
- [ ] T14 [kind: local/tooling] make queue-add WAITS= refuses a qualified <feature>:T<n> wait (rust/gate/crates/task/src/builder_queue.rs unmet_waits reads the line's own feature's boxes alone: WAITS="477:T5" says 'has no box in tasks.md'), though the queue's parser and board take it since 489 T04 (builder_queue/elsewhere.rs); check it by the task map and its feature's box as elsewhere.rs does
      research: rendering
- [ ] T15 [kind: local/tooling] l7r_shared's coverage red on develop and staging, from 477 T640 (05395d9301) and T643: lines no test reaches - rust/guard/shared/src/builder_queue/policy/closed.rs 121 (the generations index read as none) and 154, policy/run.rs 147 and 162, repairs/set_aside.rs 129 (fixes kept against staging's rows) - found by 489 T08's make builder-checks 2026-12-17; every builder changing l7r_shared meets it until a test drives each
      research: rendering
- [ ] T19 [kind: local/tooling] 477 T732's A/B over a batch: the lane runner's VmHWM with its arenas capped (rust/gate/crates/lane/src/runner/arena.rs) against T730's 1,145,612 kB, sampled by docs/records/measurements/2026-12-17/477-t730-runner-memory/rss-sample.sh over one batch after T732 lands; done when it holds under 400 MB, below every rustc the census sees - T732's done-measure, which a builder's tree cannot run on the live runner
      research: rendering
- [ ] T22 [detection] [kind: local/tooling] the plan's deferral lint (plan/src/plan/lint/deferral.rs) cannot read a deferral to a task filed in a successor feature ('Filed as 489 T16' from a 477 task), so every builder of a capped or closing feature needs DEFER_FORM_OK (477 T751's builder, 2026-12-17, its report l7r-reports/477-T751-ended-1.md: found, not filed for its context cap)
      research: rendering
- [ ] T23 [detection] [kind: local/tooling] the watchdog's batch-silent check reads a parked batch as a stall while validation=off: lane-571 (stopped by lane-stop NOW=1 at 22:4xZ, its attempt log ending 'make: *** [land] Terminated', parked by 489 T08's switch) woke the session at 23:3xZ with 'batch lane-571 has written no line for 45 minutes (carrying) with the runner alive'; under validation=off a parked batch is no stall, as make lane already says (sibling of 477 T750, the deliberate-stop reading)
      research: rendering
- [ ] T16 [kind: local/tooling] a pool pause ends no idle pre-warm already running: 477 T751 stops a release from starting one under make pool-pause (rust/gate/crates/task/src/builder_tree/prewarm.rs's idle), but one started before the pause (l7r-rust prewarm, cargo test --no-run, the tree's prewarm-idle.log) builds on; make pool-pause (or the pre-warm's own loop between crates, rust/gate/crates/rustc/src/rustc/prewarm.rs) ends it - 2026-12-17 17:1xZ b3's had to be killed by hand; tested
      research: rendering
- [x] T17 [kind: local/tooling] a fix-up owed under a lane wind-down is the session's to brief after the release: 477 T751's dispatch/builder.rs owe_with writes its owed line unmoved under lane_hold::winding, naming the brief command, and nothing re-dispatches it at make lane-release; the release (lane crate's hold.rs release) or the resume (runner/run.rs resume, fixup::waits) briefs it as the runner would have, its line moved; tested Withdrawn 2026-12-17: built inside 477 T751 on its plan review: the runner's sweep briefs a fix-up owed under a wind-down once the hold is lifted (dispatch/builder/wound.rs)
      research: rendering
- [ ] T18 [kind: local/tooling] 477 T750's deliberate-stop line names a lane wind-down: l7r_shared::lane_hold::winding (477 T751) says why the lane winds down (make lane-hold WIND_DOWN=1, or a hold under make pool-pause); rust/guard/src/guards/pool_idle_hooks/lane.rs's deliberate-stop line (477 T750) names it beside the hold's reason and age; lands with or after 477 T750; tested
      research: rendering
