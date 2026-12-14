# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t31-to-t368.md`
- `tasks/02-t369.md`
- `tasks/03-t370-to-t406.md`
- `tasks/04-t421-to-t469.md`
- `tasks/05-t468-to-t476.md`
- `tasks/06-t477-to-t490.md`
- `tasks/07-t492.md`
- `tasks/08-t493-to-t509.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T510 [kind: local/tooling] segment::tests::kept's a_blank_redraw_logs_its_cause_beside_the_kept_line asserts the kept line's age as exactly 600 s by the wall clock, so a loaded run reads 605 s and fails (rust/gate/crates/lane/src/segment/tests/kept.rs:237; red in 477 T500's builder-checks 2026-12-13, 1130 passed 1 failed, green alone): pin the clock or assert the age at least 600 s
      research: rendering
- [ ] T511 [kind: local/tooling] the round arbiter's tooling fix of ask:lane-465-stale: the lane runner ends by itself, as make lane-end would, a batch whose run stops on a row naming no change of the batch when develop has moved past the batch's snapshot, with one info line naming the row and the newer develop commit, so the next batch snapshots develop's tip without an arbiter ask or a hand lane-end (lane-444, 11.5 min measured, and lane-465 both waited on that step); red-first on a batch stopped by a stale gate; hand in with ARBITER_FIX=ask:lane-465-stale
      research: rendering
- [ ] T512 [kind: local/tooling] spec-cycle commits text that make quick's house-style check refuses - 488's pass copies (2026-12-14) kept British spellings in our own prose, ruled verbatim by the cycle, and lane-467's preflight failed on them, its bisection ending on 483 T59 and landing nothing: a spec-cycle or spec-amend commit runs the house-style check over what it wrote, and only text inside quotation marks keeps another's spelling
      research: rendering
- [ ] T513 [kind: local/tooling] a fix-up of a batch of many changes is never dispatched by the runner: lane-468's fix-up r512 (43 tasks) took tree b1 at 2026-12-14T02:03Z, but builder-tree could not check out its task branch (git checkout -B task/477-T468+485-T20+...+T511 failed - the name of 43 task ids) and no builder started; the lane sat 40+ min 'awaiting its fix-up' with no line saying why, and a runner restart did not help - name a fix-up's branch by its repair (task/r512) and say a failed dispatch in the lane's line
      research: rendering
- [ ] T514 [kind: mechanism/tooling] rebuild 477 T488's session-start watchdog (l7r-guard --watchdog-start, pool_idle_hooks/autostart.rs, its SessionStart asyncRewake entry routed by T498's l7r-hook Watchdog, the Unwoken block naming make watchdog first), reverted from staging by repair r514: batch lane-468's rust/guard cover red on autostart.rs lines 72 and 81 (the gate's spawn and its map_or_else over the spawn's result, no test reaching them) - with a test of a gate that runs and one that cannot be spawned
      research: rendering
- [ ] T516 [kind: mechanism/tooling] lane-466's first pass refused 477:T462's tick as 'the unfilled make task-add stub' though staging, develop and the batch's commits all hold T462's written section (plan/55-t462.md): origin/main's plan.md (470bf0a867, still 5ddeddaaef) holds T462's stub at line 99, which the tick appears to read - find which tree the first pass's tick reads, make a section written in a plan part answer a stub main's plan.md still holds, so T462's re-landing is not refused again (r509, rust/gate/crates/land cheap.rs / task refusal)
      research: rendering
- [ ] T517 [kind: mechanism/tooling] a repair section of an unticked task whose review round cap is already ruled accept cannot be reviewed: '### T462 repair r509' counts as round 3 of T462's plan review, the spec-fidelity dispatch asks round:spec-fidelity|plan:477-lane-builder-followups#T462@3's ruling, and the round-arbiter dispatch is refused as already ruled (seen r503 2026-12-13 and r509 2026-12-14) - count a '### T<n> repair r<m>' heading's rounds from its own first for an open task too, as 477 T342 does for a ticked one (rust/guard review_round_hooks, arbiter)
      research: rendering
- [ ] T515 [kind: local/tooling] a network outage hangs every headless builder for hours: on 2026-12-14 from about 04:10Z DNS failed (issue watch: 'Temporary failure in name resolution'), and three runner builders (lane-469's fix-up r515, 477 T513, 487 T08) stayed alive 5+ hours with no transcript write after ~04:10Z, lane-469 owed its fix-up 320 min - the runner ends a builder whose transcript is silent past a bound (agent-stall's 600 s) and re-dispatches it, and the lane's stall line names the silent builder; and make watchdog, which exits after one report, is restarted by what starts the session's waits (it was down from 01:25Z, which is why nothing flagged the hang)
      research: rendering
- [ ] T518 [kind: local/tooling] an arbiter fix marked pending on its task's landing (make arbiter-fix-done LANDING=) never settles when that task's own tick is refused for the same open fix - a deadlock: on 2026-12-14 T476, T480 and T500 reached main in lane-469 with their ticks refused ('the round arbiter's tooling fix is open - made, and pending on a task this landing does not tick'), so four fixes stayed open and refused every 477 tick until settled by hand: a fix pending on a task settles when that task's change reaches main, whatever its tick
      research: rendering
- [ ] T522 [kind: local/tooling] the runner never re-dispatches a run-list task whose builder stopped with the work uncommitted in a held tree (486 T09 at a BLOCKED review, 486 T16 at its context cap, 2026-12-14): builder-next says 'holds a tree and the queue lists no entry in flight', and each needed the session to brief a fresh builder from the handoff by hand - the runner re-briefs a held tree's task from its handoff (the RESUME a builder report names)
      research: rendering
- [ ] T523 [kind: local/tooling] cohort's blobs (rust/gate/crates/cohort/src/cohort.rs:70-84) writes its whole git cat-file --batch input before reading any answer, the deadlock 477 T520 fixed in plan/history.rs's batch (make plan-delta F=477 stuck 8 min, 2026-12-14; red 0 bytes in 30 s at 8,192 asks of a 1,024-byte blob): write it from its own thread as speckit/tasks.rs does
      research: rendering
- [ ] T524 [kind: local/tooling] land's writers::tests::a_rows_add_that_fails_is_put_back (rust/gate/crates/land/src/land/writers/tests.rs:140) is flaky: in T521's builder-checks of 2026-12-14 the add passed and the commit failed instead ('git commit: error: insufficient permission' where the test wants 'git add: '), red 1 of 509, green run alone - the blob already in the store makes the add succeed; the assert should take either step's failure or the fixture make the blob new
      research: rendering
- [ ] T525 [blocking] [kind: mechanism/tooling] an ejected task's own repair hand-in is refused by its tick: 486 T05's own_tick (rust/gate/crates/land/src/land/hand_in/own_tick.rs) asks tick/refusal.rs's ejected_refusal, which reads the task's newest hand-in ejected and says 'ticked only by its repair r<n>'s hand-in landing' - the very hand-in asking (477 T522 repair r519, tree b2 briefed repair=r519, 2026-12-14); the hand-in of the repair the eject line names (its brief's repair) should pass it
      research: rendering
- [ ] T526 [kind: local/tooling] a queue line's waits= replaces the task line's own (waits: ...) instead of adding to it: make queue-add F=486 T=T17 WAITS=T22 dropped T17's (waits: T01-T16 land), and the runner dispatched 486 T17, the feature's closing audit, before T05-T16 landed (2026-12-14) - a queue line's waits add to the task line's, or queue-add refuses a WAITS that would drop them
      research: rendering
- [ ] T527 [kind: local/tooling] a research feature's briefs/handoff.md, appended to by each write and check session, passes the md-size bar and refuses the page-session queue's filing at its end: 487's reached 28,633 bytes after queue 2 (2026-12-14) and was split by hand - the queue's sessions roll the handoff over by session as tasks-done.md rolls, or it is declared rolling
      research: rendering
- [ ] T530 [kind: local/tooling] the round arbiter's tooling fix of ask:lane-472-hung: the lane gate's git cat-file --batch child (its 'l7r-gate plan push' step) gets a wall-clock limit that kills it and fails the gate red, naming the stuck command - lane-472's gate hung silently twice in it (2h24m, then 1h26m; about 230 min), because the lane builds its tool from the batch's own snapshot, older than 477 T520's deadlock fix; hand in with ARBITER_FIX=ask:lane-472-hung
      research: rendering
- [ ] T531 [kind: local/tooling] make repair-moot (and builder-done ALREADY_BUILT=) refuse a repair whose rule staging already carries in different code: r521's fix-up ae4f3b8b1c and staging's 477 T520/T521 repair() in spec_lint/plan_twice.rs have the same logic and tests but no patch-id match (2026-12-14), so a moot repair stays open - repair-moot takes a REASON naming the commits that carry the rule, as an arbiter-recorded closing
      research: rendering
- [ ] T532 [kind: local/tooling] 477 T531 must also close a repair the round arbiter has ruled moot by hand (ask:r521-moot, 2026-12-14): r521, a lane-472 fix-up already on staging in substance as T520/T521's repair(), stays open because repair-moot refuses it (no patch-id match, kind not an ended batch's fix-up), so it is pool-held meanwhile - repair-moot takes RULING=ask:<id> and closes the repair on it
      research: rendering
- [ ] T533 [kind: local/tooling] make translation-owed does not list translated quotations added since the merge base (487 C2 found it on 0362/0363 suzuki #2, #3, #5, read anyway: FAITHFUL; 2026-12-14) - it lists every translated quotation the delta adds
      research: rendering
- [ ] T534 [kind: local/tooling] a page-session queue's record units closed by the round arbiter's rulings are never recorded as answered at the queue's end, so the lane's RECORD GATE refuses the next batch on them: 487's queue 1 (4 units) and queue 2 (22 units) were each recorded by hand from the rulings (2026-12-14) - the queue's end records every unit an arbiter ACCEPT or continue closed (make record-checked REASON=ask:...)
      research: rendering
- [ ] T535 [kind: local/tooling] the lane runner, behind the lane tree's tool, forms no batch until it restarts, and it waits for its run-list builder child to end before restarting: from 19:25Z 2026-12-14 no batch formed for 45+ min while 477 T534's builder ran, main unmoved 9 h - the runner restarts onto the new build without ending its builder children (hand them to the new process), or forms the batch on its current build
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
