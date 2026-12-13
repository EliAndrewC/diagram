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

In its own part: [`spec/01-user-scenarios.md`](spec/01-user-scenarios.md) (split under the md-size bar, 2026-12-13).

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
- **SC-010** (FR-005, FR-009): in the flow test, `make tick` run outside a hand-in leaves `staging` one commit ahead, that commit
  holding the ticked box and its archive move, and moves neither main nor `develop` (US1 scenario 5).
- **SC-011** (FR-007): after this phase lands, `docs/process/TASK_TICK_BRANCH` (or what the plan makes of the ident) states this
  phase's mechanism - the box ticked inside the hand-in that carries the work, promotion and landing ticking nothing, `waits=`
  met on `develop` - its history and `ident.json` record the replaced mechanism and why, no file of the decision states the
  replaced mechanism as the current one, and `check process-idents` passes (US1 scenario 7).

## Review history
- 2026-12-13, round 1: FAITHFUL.
- 2026-12-13, round 2: CHANGES REQUIRED, 1 items (D7 quotes the GM verbatim), applied.
- 2026-12-13, round 3: FAITHFUL.
