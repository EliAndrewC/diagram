# Tasks - feature 486, one writer, one home, one flow test: first phase, the crucial fixes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md`; `spec.md` (FAITHFUL, 2026-12-13 round 1, 5a0de14383; SC-010 and SC-011 added since, under review); `plan.md`, its decisions D1 to D12.

**The order** (plan D11): the flow test first (T01, then T02), with T03, T04 and T12 beside it; each fix after the flow case it
turns green. Every task after T01; T03, T04, T12 after T01 alone; T08 after T02 (before T05); T05 after T02, T04 and T08; T15
after T05; T06 and T07 after T05 and T03; T09 after T02 and T05; T10 after T06, T07 and T09, waiting on nothing of the GM's
(plan D7); T11 after T05; T16 after T08 and T11; T13 after T06 and T07; T14 after T05, T06 and T07; T17
last.

**Waits.** Each line carries that order as its `(waits: ...)` clause, after its `[kind: ...]` tag, so the run list dispatches in
plan order; the hook reads one task (`T01 lands`) or one range (`T03-T05 land`) to a clause, a range waiting on every task
numbered in it. Each clause names the order's waits less those met through another wait - the drafter's choice, not the plan's:
T05 waits on T08 (which waits on T02), and on T04 by T04's own `lands before T05` and its `after T04`; T09, T11 and T15 on T05
(which waits on T02 and T08); T16 on T11 (which waits on T05, after T08); T06 and T07 on T03-T05, T10 on T06-T09 and T14 on
T05-T07, each range's other task (T04, T08, T05) already before them; T17 on T01-T16.

**Each task's queue line** (`make queue-add F=486 T=<id> KIND=fix ...`, written by the session before the task is briefed; each
filing joined the run list with no waits; the order is carried by each task line's `(waits: ...)` clause, above): T01 `CRATE="rust/gate/crates/lane"`; T02 `CRATE="rust/gate/crates/lane" WAITS="T01"`;
T03 `CRATE="rust/gate/crates/task rust/gate/crates/land rust/gate/crates/lane" WAITS="T01"`; T04 `CRATE="rust/guard/shared"
WAITS="T01"`; T05 `CRATE="rust/gate/crates/land rust/gate/crates/task rust/gate/crates/lane" WAITS="T02 T04 T08"`; T06
`CRATE="rust/gate/crates/lane" WAITS="T03 T05"`; T07 `CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T03 T05"`; T08
`CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T02"`; T09 `CRATE="rust/gate/crates/land rust/gate/crates/reviews
rust/gate/crates/lane" WAITS="T02 T05"`; T10 `CRATE="rust/gate/crates/land rust/gate/crates/lane" WAITS="T06 T07 T09"`; T11
`CRATE="rust/gate/crates/arbiter rust/gate/crates/land rust/gate/crates/lane" WAITS="T05"`; T12 `CRATE="rust/gate/crates/lane
rust/guard/shared" WAITS="T01"`; T13 `KIND=local WAITS="T06 T07"`; T14 `WAITS="T05 T06 T07"`; T15 `CRATE="rust/gate/crates/land
rust/gate/crates/lane" WAITS="T05"`; T16 `CRATE="rust/gate/crates/reviews rust/gate/crates/arbiter rust/gate/crates/lane"
WAITS="T08 T11"`; T17 `WAITS="T03 T04 T05 T06 T07 T08 T09 T10 T11 T12 T13 T14 T15 T16"`.

**Each task's line names what reads what it changes** ("read by"), so its builder runs a test through each such reader, not only
its own unit's.

Every task is tooling or documentation, so every task is `research: rendering`. A task whose files include a HELD file
(`rust/guard/shared/src/**` but its tests, `scripts/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file>
WHY="<reason>"` for each before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling and documentation only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T05 [kind: structural/tooling] (waits: T08 lands) the hand-in carries the tick (plan D2, D11; spec US1 scenarios 1 and 2, FR-001, FR-002, SC-001, SC-005, edge case 1): land --hand-in ticks the hand-in's task and its Built here:/ALSO= tasks in the tree after the apply verifies (l7r_gate_task::tick::tick, every check it runs, the landed check left out), its box, note and archive move staged into the one commit (the closing tick's feature report is T15's); a refused tick refuses the hand-in, the tree put back and staging unchanged (SC-005's test); two hand-ins ticking one tasks.md meet at the carry's rules (tested); the promotion's and landing's ticks drop an already-ticked box (pinned); flow case 1's #[ignore] removed; after T04; read by: the carry (land carry, hand_in/integrate.rs), the correctness tier's taken-ids check (lane snapshot.rs), builder_queue facts, lane snapshot/promoted.rs and land ticks.rs until T06 and T07, land eject_revert/untick.rs, the archive (l7r_shared archive, land file_staged/sections.rs)
      research: rendering
- [ ] T06 [kind: structural/tooling] (waits: T03-T05 land) the lane ticks nothing (plan D3; spec US1 scenario 3, FR-003, SC-008): lane snapshot/promoted.rs's ticks and its owed tick line go (the promoted line kept, without its ticked list), snapshot/direct.rs's tick_held and ticked_on_develop go, runner/run/other_route.rs and runner/run/owed_tick.rs go with their tests; the lane CLAUDE.md's rows; flow case 2's #[ignore] removed; read by: the lane log's readers of promoted and owed lines (lane wake.rs, log.rs landed_on), builder_queue policy/on_main.rs (the owed list), make lane-status
      research: rendering
- [ ] T07 [kind: structural/tooling] (waits: T03-T05 land) make land ticks nothing (plan D3; spec US1 scenario 3, FR-003, SC-008): land ticks.rs's ticks and land.rs's tick revert go, the first pass's tick checks under L7R_LANE_BATCH go (the open-fix hold over 26 of 477's hand-ins, 2026-12-13), snapshot_box.rs's owed-tick note goes; L7R_LAND_TICKS kept as the landed task list; the land CLAUDE.md's rows; hand_in/already_built.rs's tests re-run; read by: the lane's attempt and its hold attribution (lane attribute.rs, runner/run/again.rs), reviews ledger_passes left/lane.rs, cohort speckit_todo.rs, scripts/sync-with-main.sh
      research: rendering
- [ ] T09 [kind: structural/tooling] (waits: T05 lands) the ledger rows ride in the hand-in (plan D7; spec US2 scenarios 1 and 3, FR-008, SC-002, SC-004): a task's plan-review ledger rows and the passes traced to it written by its hand-in into its commit (the two ledger-owed writes of land cheap.rs's write_ledger, moved), the landing's first pass checking them and writing none, a row owed at landing for an earlier hand-in filed onto staging; both landing ledger writers removed, land cheap.rs's write_ledger and scripts/sync-with-main.sh push_cmd's ledger-owed --write-plan-reviews (its plan reviews' rows written by the hand-in or make file-staged instead, D7); scripts/land-tooling.sh's rows kept in its one commit; flow case 3's #[ignore] removed, and flow case 5 asserting the ejected task's ledger rows stand (SC-004), both carried from T02's plan block (its plan review round 1, 2026-12-13); read by: the push's owed-rows check (reviews ledger_passes left.rs, left/lane.rs, left/hand_in.rs), the lane's attempt (runner/run/again.rs), scripts/land-tooling.sh and scripts/sync-with-main.sh (HELD)
      research: rendering
- [ ] T10 [kind: structural/tooling] (waits: T06-T09 land) the landing's other records off main (plan D7; spec US2 scenarios 3 and 4, FR-008, SC-002, SC-003): the make-targets page regenerated by the hand-in that moves the Makefile; each touched ident's refs.json regenerated by the hand-in or filing whose change touches the ident, for those idents alone, and none at landing (his 2026-12-13 words supersede his 2026-12-12 answer to 483 T09, the session's ruling); the claims index and deferred list and pool/'s regenerated files classed by D7's rule (a check of the push compares it: at the hand-in; none does: filed onto staging), each class recorded in the plan section; land writers.rs's record_commit goes with its callers; its records' assertions (the make-targets page, refs.json) added to flow case 3, whose #[ignore] T09 removes, and flow case 4, green and pinned since T02, kept green (plan D11); read by: the push's make-docs check, check process-idents' refs, the claims gate (land claims_wait.rs), the correctness tier's taken-ids check
      research: rendering
- [ ] T11 [kind: structural/tooling] (waits: T05 lands) a fix's state written in tracked rows (plan D8; spec US2 scenario 5, FR-011): arbiter fixes.rs writes a pending row (make arbiter-fix-done LANDING=, filed onto staging; make builder-done ARBITER_FIX=, in the hand-in's commit) and the done row in the fix's own hand-in commit, each naming its task; pend_fix's git-directory entry retired; a flow-test case: a fix's hand-in puts its work and its done row on staging in one commit; the readers are T16's; read by: arbiter fixes.rs's open_fixes and commands.rs (make arbiter-fix-done), land hand_in.rs and task builder_done/whole.rs (ARBITER_FIX=), task tick.rs's fix check
      research: rendering
- [ ] T12 [kind: mechanism/tooling] (waits: T01 lands) a dead runner restarts itself (plan D9; spec US4, FR-010, SC-007, edge case 4): each runner started (lane runner::start, runner::check::start, through setsid as today) under its own supervisor, l7r-gate lane --supervise <lane|check>, the runner its child in a process group of its own, the supervisor never taking the runner's lock but holding its own (l7r-lane/supervise-<lane|check>.lock), under which the lane's wait writes no dead-runner line; when the child exits the supervisor waits LANE_DEAD_GRACE_S and judges it by US4 scenario 1 - a stop line (make lane-stop, NOW=1, idle, the hold), a leave under a standing hold or another runner holding the lock ends the supervisor, a death with work waiting starts the runner again (its Recovery resuming an open batch, tested) with one restart line in the runner's log, a death with nothing waiting ends it - and past RESTART_MAX restarts within RESTART_WINDOW_S writes one gave-up line and exits, which the lane's wait reads as owed once; RESTART_S, RESTART_MAX and RESTART_WINDOW_S GUESS knobs in l7r_shared::tiers::KNOBS (HELD) with their PROCESS: citations; SC-007's test, the runner killed with no session and no hand-in; the coordinator watchdog restarts nothing (it may report a restart line); read by: make lane-start and runner::on_hand_in (lane lane.rs, runner.rs), make lane-stop and NOW=1 (lane stop.rs, the supervisor ended with its runner), the hold (lane hold.rs), lane wake.rs's dead-runner line (a restart and a death line never both wake the session), the coordinator watchdog's find.rs and judge.rs, make lane-status
      research: rendering
- [ ] T13 [kind: local/tooling] (waits: T06-T07 land) the owed ticks of hand-ins made before T05 (plan D3; spec edge case 3): after T06 and T07 land, each task make builder-next lists owed its tick, passed over (builder_queue policy/on_main.rs's reader), ticked by make tick (T03's filing onto staging), the list empty after, recorded with its count; read by: builder_queue facts and the archive, as any tick
      research: rendering
- [ ] T14 [kind: docs/tooling] (waits: T05-T07 land) TASK_TICK_BRANCH rewritten (plan D10; spec FR-007, US1 scenario 7, SC-011): docs/process/TASK_TICK_BRANCH's decision, history and ident.json say 486 replaces 477 T198's mechanism - a box ticks inside the hand-in that carries the work and reaches develop with it, promotion and landing tick nothing, waits= met on develop - the ident kept; its refs.json regenerated; read by: check process-idents (the ident's refs), the files naming TASK_TICK_BRANCH (land and lane CLAUDE.md, builder_queue policy/on_main.rs, measure task_time/ticked.rs)
      research: rendering
- [ ] T15 [kind: mechanism/tooling] (waits: T05 lands) the closing tick's feature report written at the hand-in (plan D2; spec US1 scenario 2, FR-002): where the hand-in's tick closes the feature, the report make feature-report WRITE=1 writes goes into the hand-in's one commit, and land closing_report.rs's lane-side writer goes with its tests; a test: a hand-in of a feature's last open task puts its work, tick and report.md on staging in one commit; read by: the closing check (reviews closing.rs), the lane's attempt (runner/run/again.rs), make feature-report
      research: rendering
- [ ] T16 [kind: structural/tooling] (waits: T11 lands) a fix's state read from its tracked rows (plan D8; spec US2 scenario 5, FR-011, FR-004, SC-009): reviews closing/landing.rs settles nothing at landing; open_fixes and the first pass's hold read the rows of the tree they judge (develop's snapshot for the lane); the untick (T08) takes out the ejected hand-in's own row, done or pending; SC-009's test, a case in the flow test; read by: lane attribute.rs and snapshot/red.rs, task builder_brief arbiter.rs, checks_line.rs, procedure.rs and tick/refusal.rs, author claim.rs, measure pre_review.rs, reviews gm_review listing.rs - each crate's tests re-run
      research: rendering
- [ ] T17 [kind: local/tooling] (waits: T01-T16 land) the phase's closing audit (plan D1, D12; spec US3 scenario 7, SC-008): one line in scripts/container/builder/common.md asking a change to the lane, hand-in, filing, promotion, landing, ejection or tick to extend the flow test, and the lane crate's CLAUDE.md naming the test; no #[ignore left in the flow test; flow case 5 asserting the ejected task's ledger rows stand (SC-004, T09's assertion); plan D12's three searches run again, each writer confirmed on its outcome and none committing onto develop or main, the result recorded in the plan section; read by: every builder's brief (common.md)
      research: rendering
- [ ] T19 [kind: docs/tooling] the guard's held docs of the lane's removed ticks (486 T06 left them, held files): rust/guard/shared/src/lane_log/write.rs's promoted event comment still names its fields ticked and tick_why (now id, develop alone), and builder_queue/policy/on_main.rs's doc says the promotion ticks on develop - restate both to 486's tick-in-the-hand-in
      research: rendering
