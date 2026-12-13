# Feature 486: one writer, one home, one flow test - first phase, the crucial fixes: the tick inside the hand-in, all state through staging, a flow test, a runner that restarts

**Feature Branch**: none (main, in the coordinator's tree)

**Created**: 2026-12-13

**Status**: Open

**Affects**: tooling, landing lane

**Approved**: the GM, 2026-12-13, "Yes please file that feature but don't work it yet, since I want to talk more before we kick that off."

**Input**: `request.md` as it stood at e935ac6d06: "The proposal the GM approved (477#5)" (cited here as "the proposal") and "The
GM's words, 2026-12-13" (cited as "his words"). The approval above held the work back; this phase starts on his later word in the
same section, "Okay, please start on those crucial fixes now." What "those crucial fixes" are is the coordinating session's list
he answered, recorded in request.md under his words: (1) a task's tick and its archive move ride inside the work's own hand-in,
and promotion and landing write no task state of their own; (2) every other state write - ledger rows, gm-review rows - goes
through staging too; (3) a minimal flow test built alongside, its cases that night's failures; (4) a dead runner restarts itself.
His own words cover the tick in the builder's commit ("A builder's commit that lands its work should include landing the tick
that indicates the work was done"), all the state through staging ("that seems like it should apply to **all** of the state"),
the route ("Not that it gets a builder, but that `make tick` puts something onto staging through the normal tooling that handles
merges") and integration testing ("shouldn't their plan include some amount of 'make sure this works with other pieces'?"). The
archive move riding with the tick, "promotion and landing write nothing of their own", the scratch-repository fixture and the
runner's restart are the session's proposal and list, which he approved and answered, not his words. Four facts below are the
session's, not in request.md: the duplicate T472 line on 2026-12-13 that check-2565 refused (commit 8d1f7e9c28), the correctness
tier's runner dying twice that day and stalling landing until noticed, `make land` writing review-ledger rows straight onto
main, and the round arbiter's open fixes holding hand-ins on 2026-12-13: `specs/477-lane-builder-followups/arbiter.jsonl` held
nine `"fix": "open"` rows (counted at 11fb64e09b), and lane-449's hold line (`l7r-lane/attempts/lane-449-1.log` in the git common
directory: "tick: refused - the round arbiter's tooling fix is open") named three of them, `ask:take-main-stall-1a64a0691d`,
`ask:lane-446-eject-cascade` and `ask:tier-cut-1e9f056751`, over 26 of 477's hand-ins (lane-448's attempt log names the same
three). Two of those fixes' own hand-ins held with the rest: 477 T476 (its task line restates the first ask) and T480 (the
second ask names it) stand in lane-448's first-pass hold line ("477:T480" among them); lane-448 was a snapshot batch of `develop` af5132a1d3
(its `batch` line in `l7r-lane/lane.jsonl`, `"mode":"snapshot"`), whose changes are only the hand-ins whose commits lie between
`origin/main` and that tip (`rust/gate/crates/lane/src/runner/run/snapshot.rs`, step 1 FORM, at 32d9845c4c), so both were on
`develop` when they held. Both logs also hold 485 T18 on a fourth open fix, 485's
own `ask:tier-dcd61d460b-no-carry` (`specs/485-task-procedures-by-kind/arbiter.jsonl`, open at 32d9845c4c), and their first line
drops 485 T20 from the landing's tick as "already ticked".

## Why

On 2026-12-13 the work kept getting stuck on its own bookkeeping (the session's account). The tick and its archive move are
written apart from the work they record - at promotion on `develop` (`TASK_TICK_BRANCH`, 477 T198), and by the lane's other
routes on main (US1 scenario 3) - and an ejection's revert keeps the record (US1 scenario 4), so it reverts the work and leaves
its box ticked. Lane-448's landing archived T472 on main, and the merge of main back kept T472's open line in its tasks part
beside the archive, so check-2565 refused the second T472 line (8d1f7e9c28). The review-ledger rows `make land` writes go onto
main beside the path everything else takes (the session's account), so each merge back is another place for the same conflict. The GM: "changes land on staging along with the
ticks saying that they were done" need "to be fixed before our other work, since otherwise we'll keep getting stuck" (his words).
The proposal's measurement: of 112 tooling tasks filed since 2026-12-12, 34 were a missing test, 31 a seam and 8 shared state.

## Scope

In: the four crucial fixes. (1) A task's tick and archive move written inside the hand-in commit that carries its work (US1).
(2) Every other write of tracked state goes onto `staging` by the normal route there (US2). (3) A minimal end-to-end flow test
built alongside, its cases the failures of 2026-12-13 (US3). (4) A dead lane or tier runner restarts itself (US4).

What it touches: the tick and its archive (rust/gate/crates/task tick), the hand-in (rust/gate/crates/land hand_in, builder_done),
the filing onto `staging` (land file_staged), the promotion's ticks (rust/gate/crates/lane snapshot/promoted.rs), the landing's
ticks and writes (land ticks.rs, the landing's ledger rows), the ejection's revert (land eject_revert.rs), the builder queue's
reading of done boxes (rust/guard/shared builder_queue/facts.rs), the lane's and the correctness tier's runners (lane runner.rs,
the tier's `check`), the round arbiter's fix record (rust/gate/crates/arbiter fixes.rs, reviews closing), and the decision
`docs/process/TASK_TICK_BRANCH`, whose mechanism this phase replaces.

Out, each a LATER phase of this feature, not specified here (the GM: the crucial fixes come "before starting **any** of
this"): the proposal's item 2, one code home for each rule behind the fan-out, cited by its ident; the rewrite rollout
gaining code citations for each named rule, trialed on the decisions already rewritten (`GATE_PREFLIGHT_FIRST`,
`COORDINATOR_ONLY_ORCHESTRATES`), which his words make what "name and cite the remaining rules" consists of; deduplication of the
same rule written across decisions ("part of our deduplication process we're on the hook for anyway", his words); the shared-fact
library, over the session's rule inventory (not yet filed in this directory); and the proposal's item 3 half on builders' plans -
naming the components that read what a change changes and adding one test through a real caller.

"**All** of the state" (his words) is the tracked files the branches carry and merge: the tasks and their archive, the plan's
sections, the review ledger's rows, the gm-review rows (`specs/*/gm-review.jsonl`), the round arbiter's rows
(`specs/*/arbiter.jsonl`), a fix's done or pending state among them (US2 scenario 5), and the research queues
(`specs/*/queue.txt`). The append-only run logs in the git common directory - the lane's log (`l7r-lane/lane.jsonl`),
`l7r-events`, `l7r-reports` - are out of scope: no branch carries them, so no promotion, landing or merge back
ever merges them, and the conflict this phase removes cannot arise in them (this spec's reading). A run log may not hold state a
branch's work depends on: a fix's done-ness, which today stands as a pending entry in the clone's git directory that the
landing's tick commit settles (`arbiter/fixes.rs`), moves into the tracked record by US2 scenario 5; what becomes of that entry
is the plan's.

## User Scenarios & Testing

### User Story 1 - The tick rides inside the hand-in (Priority: P1)

A builder's hand-in commit carries its task's tick and archive move with its work. An ejection reverts the three together.
Promotion and landing write no task state of their own.

**Acceptance Scenarios**:

1. A builder's hand-in (`make builder-done`) writes its task's tick - the box, its verify note, and the tasks its message builds
   inside it (`Built here:`, `ALSO=`) - and the archive move the tick makes (the plan's finished sections, `tasks-done.md`,
   `specs/*/archive/**`) into the ONE commit that lands its work on `staging`. The work never reaches `staging` without its tick,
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

## Requirements

- **FR-001**: A builder's hand-in writes its task's tick (box, verify note, the tasks built inside it) and the tick's archive move
  into the one commit that lands its work on `staging` (US1 scenario 1).
- **FR-002**: The tick's checks run at the hand-in, and one that refuses refuses the hand-in with nothing written (US1 scenario 2).
- **FR-003**: Promotion and landing write no tick, archive move or owed tick line; every other writer of a tick, found by US1
  scenario 3's search, goes or becomes a hand-in's own tick; the three routes that tick on main (461 T233, T235, 477 T24) are
  each removed or, where they cover a case no hand-in carries, file their tick onto `staging`, the plan naming which (US1
  scenario 3).
- **FR-004**: An ejection's revert reverts the hand-in's own state with its work, in one commit: its tick and archive move, as
  the GM approved, and, for a round-arbiter fix's hand-in, its own write to the fix's `arbiter.jsonl` row, so the fix is open
  again (the session's ruling); for that class alone it supersedes the round arbiter's ruling of 2026-11-28, an exception for
  `spec-fidelity` to rule on, and every other record file stays kept (US1 scenario 4).
- **FR-005**: `make tick` outside a hand-in files onto `staging` by the normal filing route (US1 scenario 5).
- **FR-006**: `waits=` reads a task's box on `develop`, so a wait is met when the task's hand-in reaches `develop`, the same
  moment as today (US1 scenario 6, a consequence this spec derives, not the GM's request).
- **FR-007**: `docs/process/TASK_TICK_BRANCH`, its history and `ident.json` are rewritten to say this phase replaces its
  mechanism (US1 scenario 7).
- **FR-008**: Every write of tracked state reaches the branches through `staging`: inside a hand-in where a builder's task makes
  it, by the normal filing route otherwise; promotion and landing write no tracked file of their own, the landing's review-ledger
  rows included; the writers are found by US2 scenario 3's search; the append-only run logs in the git common directory are out
  of scope as Scope says (US2).
- **FR-011**: A round-arbiter fix's done or pending state lives in its tracked `arbiter.jsonl` row, written by the commit that
  carries or pends the fix (the fix's own hand-in for done), never settled at landing, and reverted with the work when that
  hand-in is ejected (FR-004); its writers and readers are found by US2 scenario 5's search (US2 scenario 5).
- **FR-009**: A flow test over a scratch repository with `staging`, `develop` and main runs the real hand-in, promotion, landing,
  merge back and ejection, with the five cases of US3 scenarios 1 to 5, where the gate's tests run; a later change to those steps
  extends it (US3).
- **FR-010**: A dead lane or tier runner, as US4 scenario 1 defines it, restarts within `RESTART_S` without the session, each restart
  logged, and stops restarting past `RESTART_MAX` restarts within `RESTART_WINDOW_S`, waking the session once; the three are
  GUESS knobs, their values US4's (US4).

## Success Criteria

- **SC-001** (FR-001, FR-009): in the flow test, the hand-in's one commit on `staging` holds the work, the ticked box and the
  archive move (US3 scenario 1).
- **SC-002** (FR-003, FR-008, FR-009): in the flow test, after promotion `develop`'s tree is the promoted snapshot's, and after
  landing main's tree is `develop`'s snapshot's - no commit of promotion's or landing's own changes a tracked file (US3 scenarios
  2 and 3).
- **SC-003** (FR-008, FR-009): in the flow test, after main is merged into `develop` and `staging`, each task id has one line in
  its feature's tasks, open or archived, and check-2565 passes (US3 scenario 4).
- **SC-004** (FR-004, FR-009): in the flow test, ejecting a promoted task leaves its box open and no archive part naming it, in
  the same revert commit that takes out its work; its ledger rows stand (US3 scenario 5).
- **SC-005** (FR-002): a test hand-in whose task has no CLEAR plan review is refused, and `staging` is unchanged.
- **SC-006** (FR-006): a test task waiting on one handed in but not promoted is not offered by the builder queue; once that task
  is promoted, it is.
- **SC-007** (FR-010): a test runner killed while a hand-in waits is started again within `RESTART_S`, with its log line; one
  killed `RESTART_MAX` times within the window is not, and the session is woken once.
- **SC-008** (FR-003, FR-008): every writer the plan finds by US1 scenario 3's and US2 scenario 3's searches at e935ac6d06 is
  named in the plan with its outcome - gone, or its new route (the hand-in or the filing onto `staging`) and the test that shows
  it - and no writer the plan names still commits onto `develop` or main after this phase lands. Each of the three routes that
  tick on main (461 T233, T235, 477 T24) is named removed or filed onto `staging`, none left ticking on main.
- **SC-009** (FR-011, FR-004): in a test, a fix handed in on `staging` and promoted is done in `develop`'s `arbiter.jsonl` with no
  landing; a hand-in waiting on that fix is not held at `develop` by it; the fix's row is open still on a branch that does
  not hold the fix's hand-in; and ejecting the fix's hand-in leaves its row open again in the revert commit.

## Review history
- 2026-12-13, round 1: FAITHFUL.
