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
- [ ] T531 [kind: local/tooling] make repair-moot (and builder-done ALREADY_BUILT=) refuse a repair whose rule staging already carries in different code: r521's fix-up ae4f3b8b1c and staging's 477 T520/T521 repair() in spec_lint/plan_twice.rs have the same logic and tests but no patch-id match (2026-12-14), so a moot repair stays open - repair-moot takes a REASON naming the commits that carry the rule, as an arbiter-recorded closing
      research: rendering
      research: rendering
- [ ] T536 [kind: local/tooling] make file-pages (a stopped page-session queue's end run again by hand, rust/gate/crates/land/src/land/file_staged/pages.rs) does not run T534's rulings answer (record record-owed --ruled-since, rust/gate/crates/owed/src/record/owed/ruled.rs), so a queue stopped before its end leaves the units its round-arbiter ACCEPTs closed owed and the lane's RECORD GATE refuses on them until answered by hand
      research: rendering
- [ ] T537 [kind: local/tooling] a hand-in made by hand under an arbiter's ruling skips what make builder-done does - the audit-register entries for new constants and the plan review's currency - so every lane batch after it refuses on first-pass rows naming no change: 477 T515's hand filing (90f1884a89, ask:t515-hand-in) left SILENT_S, MAKING_S, HANDING_IN_S unregistered, and lane-474 to lane-478 all ended with nothing landed (2026-12-14) - a make target files a ruled hand-in through builder-done's own checks
      research: rendering
- [ ] T538 [kind: local/tooling] a closing half's queue entry waits for its own build half's done commit to reach develop, but a build half stays on its task branch until its closing half lands with it - so the runner never dispatches a closing half (486 T06 and T12, 2026-12-14: 'T12 (its done commit b8983762e5 not yet on develop or origin/main)'), and T10, T13, T14, T17 sat behind T06 for hours - a closing-half entry's handout builds on the build half's commit, never waits for it
      research: rendering
- [ ] T539 [kind: local/tooling] make tick refuses a task 'owed its tick by the lane' (477 T421: its done line on origin/main, its rest T459 closed) though the lane ticks nothing since 486 T07 landed - so no one can tick it (2026-12-15); and the run list hands a builder a task that is a tick of other tasks (486 T13), which a pool tree may not make since 486 T03 - make tick takes a task whose work is on main, and the run list offers tick-only tasks to the session
      research: rendering
- [ ] T542 [kind: local/tooling] the coordinator's make task-add writes a plan stub and task line in its own tree that conflicts, when filed, with the builder's filled section for the same task already on staging - about 4 hand merges on 2026-12-14 (T511, T61, T527 and an archive stub), each CARRY_HERE_OK/COORDINATOR_EDIT_OK - task-add files its stub onto staging at once and a builder's hand-in takes the stub's place, never beside it
      research: rendering
- [ ] T543 [kind: local/tooling] a repair whose builder ends 'handed in, nothing owed' with no commit is re-briefed in silence while the correctness tier stays held on it: r526 (486 T12's re-apply after lane-484's eject) ran at least three times from ~03:05Z 2026-12-15, the tier 'stuck' on reverts-develop for 40+ min, and no lane line woke the session because a repair counted as in flight - two empty hand-ins of one repair is a stall line naming it; and two runner builders' reports share one path (486-T12.md held r525's report, not r526's), so an empty repair's own report is lost; and the pool-idle hook named a lane-wait background task (bgd1vetek) whose process no longer existed, so the session's wake-up was down unnoticed
      research: rendering
- [x] T544 [kind: local/tooling] the silent-builder reaper (477 T515: SILENT_S 600 s + MAKING_S 600 s) killed a legitimate long check four times: repair r526 (486 T12, a coverage repair) was ended mid 'make crate-checks CRATE=rust/gate/crates/lane' each run (exit 144, 2026-12-15 ~03:05-05:00Z), re-briefed, and killed again - the falsifier docs/process/audits/silent-builder.md names; the correctness tier stood held on it the whole time - a running make keeps the builder alive however long it runs (its children's CPU, not the transcript), or MAKING_S is measured against a coverage run Withdrawn 2026-12-15: no defect as filed: the reaper did not kill r526's runs - a whole lane crate-checks takes 266 s against SILENT_S+MAKING_S 1,200 s, and they exited 144, not the reaper's 143 (r526's hand run, 2026-12-15); the unknown cause is 477 T545
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
