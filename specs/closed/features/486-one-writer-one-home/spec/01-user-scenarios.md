# 486 - User Scenarios & Testing

Part of [`../spec.md`](../spec.md), split out under the 20,000-byte md-size bar.

### User Story 1 - The tick rides inside the hand-in (Priority: P1)

A builder's hand-in commit carries its task's tick and archive move with its work. An ejection reverts the three together.
Promotion and landing write no task state of their own.

**Acceptance Scenarios**:

1. A builder's hand-in (`make builder-done`) writes its task's tick - the box, its verify note, and the tasks its message builds
   inside it (`Built here:`, `ALSO=`) - and the archive move the tick makes (the plan's finished sections, `tasks-done.md`,
   `specs/open/features/*/archive/**`) into the ONE commit that lands its work on `staging`. The work never reaches `staging` without its tick,
   nor the tick without its work.
2. The checks the tick runs today run at the hand-in, before anything is written: the plan review (`PLAN_REVIEWED_BEFORE_TICK`),
   the closing check and its feature report at a feature's last task, a pending round-arbiter fix settled, `Completes:` and
   `Leaves open:`. A check that refuses refuses the hand-in, nothing written, and the builder answers it in its own tree as it
   answers a conflict today. This moves those checks from promotion (477 T198) to the hand-in; where the closing check's feature
   report is written when the builder hands in a feature's last task is the plan's.
3. Promotion (`staging` to `develop`) and landing (`develop` to main) write no task state: no tick, no archive move, no `owed`
   tick line. Every writer of a tick but the hand-in's and `make tick`'s (scenario 5) goes - found by `grep -rln
   "tick::tick\|tick_held_by\|--landing\|L7R_LAND_TICKS\|lane_untick\|promotion-tick" rust scripts Makefile`, run at
   e935ac6d06: among the files it names, the promotion's ticks (`lane/src/snapshot/promoted.rs`), the direct route's ticks of
   its blocking hand-ins on main (`snapshot/direct.rs`, 461 T233), the lane's ticks of a hand-in main reached by another route
   (`runner/run/other_route.rs`, 461 T235) and of a task owed its tick (`runner/run/owed_tick.rs`, 477 T24), and the landing's
   (`land/src/land/ticks.rs`, `snapshot_box.rs`, `hand_in/already_built.rs`). The direct route, the other route and the owed tick
   tick on main today. Landing writes no task state of its own (the proposal: "promotion and landing write nothing of their
   own"), so each of the three is removed, or, where it covers a case no hand-in carries, becomes a tick filed onto `staging` by
   scenario 5's route; none ticks on main. The plan names, for each of the three, which.
4. An ejection reverts the hand-in's work and its tick together: the ejected hand-in's own tick and archive move are reverted
   WITH its work, in the same revert commit, so the task's box is open again and its archive move undone. This is what the GM
   approved: the proposal, "a task's tick travels inside its own hand-in, so an eject reverts work and tick together", and his
   words, "A builder's commit that lands its work should include landing the tick that indicates the work was done". Today an
   ejection's revert (`eject_revert.rs`) puts "the record" - everything under `specs/` and the review ledger's month files - back
   as the tip has it, so the revert covers the code alone (the round arbiter's ruling of 2026-11-28, 461 plan D21 step 3). This
   requirement supersedes that ruling for one class alone, the ejected hand-in's own state: its tick, its archive move and, where
   it is a round-arbiter fix's hand-in, its own write to that fix's `arbiter.jsonl` row, done or pending (US2 scenario 5). The
   revert undoes that write, so the row reads open again, as it read before the hand-in, and the fix is open again. Every other
   record file stays kept as the ruling says, the other rows of `arbiter.jsonl` among them. The fix row's place in this class is
   the session's ruling of 2026-12-13, not the GM's words. It rests on the approved proposal's part 1 (request.md, "The proposal
   the GM approved (477#5)": "All state - ticks, archive moves, ledger rows, gm-review rows - is a commit filed onto staging
   through the normal hand-in route; a task's tick travels inside its own hand-in, so an eject reverts work and tick together")
   and his words on the tick riding in the hand-in (2026-12-13: "A builder's commit that lands its work should include landing
   the tick that indicates the work was done"); neither names a fix's row, and part 1's list is ticks, archive moves, ledger
   rows and gm-review rows. It is an exception to the round arbiter's ruling, widened past tick and archive move, for
   `spec-fidelity` to confirm or reject.
5. A tick with no builder hand-in (a session's own task, a research box): `make tick` in the clone puts the tick and its archive
   move onto `staging` by the normal filing route there (today `make file-staged`), never onto main or `develop` (the GM: "`make
   tick` puts something onto staging through the normal tooling that handles merges").
6. Whether a task is done, as the builder queue's `waits=` asks, is read from its box on `develop`. This is a consequence this
   spec derives from scenario 1, not a request of the GM's: a wait on a task is met when that task's hand-in, its work and tick
   together, reaches `develop`. That is the same moment as today's, when the promotion ticks the box (`TASK_TICK_BRANCH`), so
   the meaning of a wait does not change; only the branch read does. Today the queue reads boxes at `staging`, which held only
   promoted ticks; under scenario 1 a box on `staging` is ticked at the hand-in, before the correctness tier has passed the work,
   so reading `staging` would meet a wait earlier than today. It keeps the GM's ruling of 2026-12-08, a task done "as they reach
   develop".
7. `docs/process/TASK_TICK_BRANCH` is replaced: its mechanism (the promotion ticks on `develop`; the landing ticks nothing; `waits=`
   met at `staging`) is this story's. A task of this phase rewrites the decision, its history and its `ident.json` to say so;
   whether the ident is kept, renamed or retired is the plan's. The spec only says that it is replaced.

### User Story 2 - Every other state write goes through staging (Priority: P1)

Every write of tracked state - review-ledger rows, gm-review rows and the rest - reaches the branches the way work does: onto
`staging` by the normal route, then promoted and landed. Nothing is written onto `develop` or main beside it.

**Acceptance Scenarios**:

1. A state write made inside a builder's task (its plan review's ledger rows, a gm-review row it adds) rides in that task's
   hand-in commit, as its tick does (US1 scenario 1).
2. A state write made by the session or a tool outside any hand-in - the session's ledger rows, `make gm-review` and the other
   gm-review commands, request.md, arbiter rulings - goes onto `staging` by the normal filing route (today `make file-staged`), not
   by a builder (the GM: "Not that it gets a builder").
3. Promotion and landing write no tracked file of their own: the review-ledger rows the landing writes onto main today go onto
   `staging` instead, by scenario 2's route, and reach main with the next batch. The writers are found from the branches they
   move, by every code path that commits onto main, `develop` or `staging` other than the hand-in, the filing and the moves
   themselves (the promotion's fast-forward or merge, the landing's merge, an ejection's revert): `grep -rln '"commit"\|"update-ref"\|"merge"\|sync-with-main.sh
   done' rust/gate/crates/{land,lane,reviews,cohort,task}/src scripts/sync-with-main.sh scripts/land-tooling.sh`, tests and
   fixtures left out. Run at e935ac6d06 it names 96 files, among them `land/src/land/ticks.rs`, `lane/src/runner/run/landed.rs`
   and `reviews/src/reviews/ledger_passes/own_commit.rs`; the plan reads each and gives each writer it finds its new route.
4. After a lane landing, main's tree is the landed snapshot's tree; after a promotion, `develop`'s tree is the promoted
   snapshot's. So merging main back into `develop` and `staging` after a lane landing brings nothing they do not already hold
   (this spec's inference from scenario 3; work main takes by another route - the direct route, 461 T233, `make land-tooling` -
   still brings its own changes back).
5. A round-arbiter fix's done-ness is tracked state: the fix's own hand-in writes it into its `arbiter.jsonl` row (how the
   row records it is the plan's) in the one commit that carries the fix, so the fix is done on every branch that holds its work and
   open on every branch that does not, and nothing settles it at landing. A fix pending on a task (`make builder-done ...
   ARBITER_FIX=`, `make arbiter-fix-done ... LANDING=`) holds that pending state in the tracked row too, written by the commit
   that pends it. That write is the hand-in's own state, so an ejection of the fix's hand-in reverts it with the work and the fix
   is open again (US1 scenario 4). On 2026-12-13 lane-449's hold line named three of 477's `arbiter.jsonl`'s nine open rows over
   26 of 477's hand-ins though two of those fixes (477 T476, T480) were on `develop` (Input) - the same defect as the tick's, state
   written apart from the work it records. The
   writers and readers of a fix's state are found by `grep -rlnE 'open_fixes|fix_hold|pend_fix|pend_at_hand_in|settle_fix|"fix"'
   rust/gate/crates scripts --include=*.rs --include=*.sh`, tests and fixtures left out; run at 57b0d5f446 it names 22 files,
   among them `arbiter/src/arbiter/fixes.rs`, `reviews/src/reviews/closing/landing.rs`, `land/src/land/hand_in.rs` and
   `task/src/tick.rs`. The plan reads each and gives each its route.

### User Story 3 - A minimal flow test, built alongside (Priority: P1)

A test builds a scratch repository with `staging`, `develop` and main, and runs the real hand-in, promotion, landing, merge back
and ejection on it - the session's fixture of the proposal's item 3 and its list's fix (3). Its cases are the failures of
2026-12-13. It is built with US1 and US2, not after them, and each case fails on e935ac6d06's code where that code is the failure.

**Acceptance Scenarios**:

1. **Hand-in with tick**: a builder's hand-in in the scratch repository puts one commit on `staging` holding its work, its box
   ticked and its archive move.
2. **Promotion**: the correctness tier's promotion moves `develop` to the hand-in, and no commit of its own changes a tracked file
   (a merge it makes adds no change of its own); the box is ticked on `develop` because the hand-in's commit is there.
3. **Landing**: the lane's landing moves main to `develop`'s snapshot; main's tree is the snapshot's, and the landing writes no
   tick and no ledger row onto main.
4. **Main merged back**: merging main into `develop` and `staging` leaves one line for each task id in each feature's tasks, open
   or archived - the T472 duplicate (8d1f7e9c28), which check-2565 refused - and check-2565 passes on the result.
5. **Eject of a promoted task**: ejecting a task already on `develop` reverts, in one commit, its work, its tick and its archive
   move; the box is open again and no archive part names it, and the rest of the record stands (US1 scenario 4) - the reverts of
   2026-12-13.
6. The test runs where the gate's tests run (which target is the plan's), so a change that breaks a case is red before it lands.
7. A later change to the lane, the hand-in, the filing, the promotion, the landing, the ejection or the tick extends the test with
   the case it changes or adds. How that is asked of the change - a line in the builder rules, a check on the diff - is the plan's.

### User Story 4 - A dead runner restarts itself (Priority: P2)

The lane's runner and the correctness tier's runner restart without the session when one dies while work waits for it.

**Acceptance Scenarios**:

1. A runner is DEAD when its lock (`l7r-lane/lane.lock`, or the tier's) is not held, work waits for it (for the tier, a hand-in or
   filing on `staging` not promoted; for the lane, `develop` ahead of main, or an open batch), and its last log line is not a stop:
   not `make lane-stop` or the tier's stop, and not its idle exit (`LANE_IDLE_S`). A runner that stopped by design is not dead.
2. A dead runner is started again within `RESTART_S` (a GUESS knob, five minutes) of its death, by something other than the session
   and other than the next hand-in (which today starts both runners, `runner::on_hand_in`). What watches for it is the plan's.
3. Each restart is one line of the runner's log: when, which runner, the pid that died where known, and why it was judged dead.
4. A runner restarted `RESTART_MAX` times within `RESTART_WINDOW_S` (GUESS knobs, three within an hour) is not restarted again;
   the session is woken once, naming the runner and its last restarts (this spec's choice: a runner that dies on start every time
   would otherwise restart forever).

### Edge Cases

- Two hand-ins of one feature each tick a box in the same `tasks.md`: the carry's rules that settle two edits of one file settle
  them as they settle two hand-ins' work today; one that stops stops the later hand-in, which its builder resolves.
- A hand-in carrying a tick is ejected from `staging` before promotion: its box is reopened on `staging` with its work (US1
  scenario 4), as on `develop`.
- A hand-in made before this phase lands whose tick was owed at promotion: once promotion ticks nothing, the session ticks it with
  `make tick` (US1 scenario 5).
- A runner that dies during a batch: its restart resumes the batch as the runner's Recovery does today.
