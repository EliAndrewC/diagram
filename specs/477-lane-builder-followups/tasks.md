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
- `tasks/09-t514-to-t569.md`
- `tasks/10-t570.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T567 [kind: local/tooling] coordinator_hooks/archive_merge.rs's feature_of matches only specs/<f>/archive and below, so during a merge an escaped git write naming an ancestor of an archive - COORDINATOR_EDIT_OK="resolving the merge" git checkout --theirs . (or specs, or specs/<f>) - passes ([] from the guard, probed 2026-12-15 by a throwaway case in tests/archive_merge.rs on 477 T562's fix) and hand-merges every archive under it, which T451 refuses with no escape; decide whether a merge-time write of an ancestor holding an archive is refused with the abort-then-archive-split route (found by 477 T562's plan review aside)
      research: rendering
- [ ] T568 [kind: mechanism/tooling] specs/*/arbiter.jsonl under merge=union (477 T565): an eject's untick (land/eject_revert/untick.rs) takes a done row out of the file's end, and a merge whose other side appended a row after it hands union a conflict hunk whose union keeps the removed row, so the ejected task's tooling fix reads settled again - reproduce with a git fixture (base [..X], ours [..], theirs [..X,Y]) and, where it holds, have the untick or the merge drop the row again
      research: rendering
- [ ] T571 [kind: local/tooling] the third post-T560 pool-idle hold, 13:33:49Z 2026-12-15, is unexplained (found by 477 T569): the watchdog had woken and exited at 13:33:26Z, the Stop began 13:33:41.8Z, the lane rule held at 13:33:49.5Z, and no watchdog start came from the Stop's own entry - the next start, 13:33:54Z, was the session's hand start (transcript c6fd72d1, watchdog.jsonl); find why the Stop's --watchdog-start took no lock within 12 s (a gate build or tools wait under l7r-gate.sh, the entry not run, or its process not yet in /proc when the lane rule read) with a test
      research: rendering
- [ ] T572 [kind: local/tooling] the develop-wait follow-up owed lines of a batch already refused (runner/run/unowned/develop.rs's poll: 'develop's tip X refuses it too', written stopped:true, and 'develop's tip X answers it - the batch ended ... re-forms on it by itself') each wake the session though they owe no act now - lane-508 woke the watchdog at 13:33:59Z and 13:52:01Z 2026-12-15 on lane.jsonl lines 27542 and 27593, the session having acted on the refusal at 13:27:37Z; rule whether they are INFO (lane_wake::INFO) or keep waking; left by 477 T570, which stops only the runner-stop restatement of a line a wake already said
      research: rendering
- [ ] T583 [kind: local/tooling] a snapshot batch stopped on rows naming no change of it with a row beside naming one (477 T153's stop) re-runs its frozen snapshot at every restart while develop stands at that snapshot, which no run can pass: lane-511's attempts 1-4 (14:50Z-14:56Z 2026-12-15) ran before develop's 1c9dca47d6 at 14:57:54Z - runner/run/unowned/past.rs's stale-stop could hold it, no attempt run, until develop moves (as 477 T151's develop wait holds a rowless one); 477 T579's plan review's aside
      research: rendering
- [ ] T585 [kind: local/tooling] the conflict-marker guard's index read (rust/guard/shared/src/guards/conflict_marker_hooks.rs, index_conflicted, 477 T578) skips every commit naming paths, so a 'git commit -i <paths>' (or --include) whose OTHER staged files hold a conflict mended in the work tree alone is read only by the work tree and passes: -i commits those staged copies too; treat -i/--include as the default commit for the index read, with a test (the plan review's aside, round 2, 2026-12-15)
      research: rendering
- [ ] T589 [kind: structural/tooling] one file per plan section and per task line (specs/<f>/plan/T<n>.md) in place of plan.md, tasks.md and their numbered parts, so no roll-over exists and a new section is a new file (a phase of 486, one writer one home) - plan-section, decide, plan-delta, the archive, spec-lint, md-size and the carry rules read the files; 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): ends causes 1 and 6 of 2026-12-15's merge stops (12 roll-over episodes, 2 task-add stub collisions)
      research: rendering
- [ ] T590 [kind: mechanism/tooling] overlapping code held apart at handout: a task line's named paths become queue.txt's files= at make task-add, the tree handout waits while a tree in flight holds one, and a landing batch's fix-up commit is carried onto staging at once so take-main never meets the same block twice - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): 6 episodes on 2026-12-15 (r528 the same fix made twice by fix-up r527 on main and r526 on staging; r532; 477 T576, 485 T78 USAGE, T79), about 29 repair-builder minutes and a builder lost at the context cap
      research: rendering
- [ ] T592 [kind: local/tooling] the hand-in's carry has no rule for docs/process/claims-blocks.json and claims-index.json ('a file the carry has no rule for'): give them refs.json's regenerate rule - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): 485 T64 and T65's hand-ins stopped on them on 2026-12-15 (B6, B7, 15.5 min for T65) - SCOPE (the session, 2026-12-16 after the GM: "generated files could surely avoid them since we design the generation process"): neither file can simply be regenerated - claims-index.json holds review state (each claim's checked date, code and block hashes), claims-blocks.json is a content store keyed by block hash - so give both a keyed JSON merge driver instead: claims-blocks takes the union of keys (a hash names one text, so the two sides never disagree); claims-index takes the union of claims, and a claim changed on both sides keeps the later `checked` (or both entries' blocks where dates tie); with tests on B6 and B7 and a check that no other generated, committed file is left with no rule
      research: rendering
- [ ] T593 [kind: mechanism/tooling] a tree-wide sweep (477 T580's comment form, 2,930 files) is handed in alone on a drained pool, and the carry resolves a ///-or-//! conflict by taking the other side and running make comment-form-fix - 477 T577 (docs/records/measurements/2026-12-15/477-t577-merge-stops/results.md): the sweep's own hand-in stopped on 20+ files, 485 T77's after it on ///, and r554's eject revert would have touched 2,917 files
      research: rendering
- [ ] T595 [kind: local/tooling] the tick writes a multi-line note's later lines unindented in tasks.md (rust/gate/crates/task/src/tick.rs): seen in land's file_staged/tests/tick.rs, 'and more' at column 0 under the T10 box - no list line, so a merge beside an archive hunk (the filing's one-writer archive, 477 T588) stops on it; the test ticks T11 instead to avoid it
      research: rendering
- [ ] T596 [kind: structural/tooling] task_add::wrote::Wrote.moved and the lane's handling of it (lane review/own.rs moved, carry.rs Refused.moved, at_once.rs) are never filled by a filing since 477 T588 (a filing archives nothing): remove them, or keep them for another writer
      research: rendering
- [ ] T603 [kind: mechanism/tooling] make builder-done ALSO=T<n> takes a task another pool tree holds with its builder at work, and nothing tells that builder or the session: 485 T92 was briefed to b3 by the run list at 00:47:57Z (open on staging then), 485 T94 was dispatched at 01:25:28Z and handed in c0d2e7a01d at 01:31Z with ALSO=T92 (ticking T92 on staging), and b3's builder built on to 01:47Z, refused at its hand-in for refs/l7r/done/485-T92 (~45 min of duplicate work; the lane log lines 28781, 28808, 28831) - the ALSO hand-in should name the holding tree and its builder (a refusal naming the route, or a notice for its FOR THE SESSION line and the runner), so the other builder is stopped or the two are settled; found by 477 T594, whose literal rule (a ticked or done-ref task never offered) already held
      research: rendering
- [ ] T605 [kind: local/tooling] the pool-idle Stop guard's walk (rust/guard/shared/src/builder_queue/idle.rs idle_walk_in, asked by rust/guard/src/guards/pool_idle_hooks) still names a pick make builder-brief refuses as built already: 477 T602 passed it over in make builder-next and the lane's watchdog and runner walk (rust/gate/crates/task/src/builder_brief/offered.rs built), but the already-built check (builder_brief/built.rs, ~250 lines over git and the pool log) lives in the gate's task crate, which the guard cannot depend on - move its evidence reading into l7r_shared and ask it in the walk, with a test
      research: rendering
- [ ] T609 [kind: local/tooling] speckit archive merge (rust/guard/shared/src/speckit/archive/merge.rs:395) runs git checkout --theirs on an unmerged part the merged index names even where the incoming side deleted it (a rename/delete: staging renamed 485's plan-done/088-T141-T141.md to 091 on re-landing T141 after its eject, main's identical eject revert eba2c85e17 deleted 088), so the integrate merge stopped with 'does not have their version' (repair r566); a part with no stage 3 should keep the stopped side's copy, and a main commit whose patch-id staging already holds (78ebfef2f3) could be taken as staging's tree whole
      research: rendering
- [ ] T607 [kind: local/tooling] the lane's other-route-tick owed line carries every tick refusal whole: lane.jsonl lines 25582, 25892, 26075 (2026-12-14, 87-100 KB each, 'line', 'refusals' and 'keyed' fields each the whole text) - cap it as 477 T586 capped the revert's stops (a count, a few named, the rest in a file under l7r-lane/), its writer in rust/gate/crates/lane
      research: rendering
- [ ] T608 [kind: local/tooling] the runner's other claude -p launches still pass their prompt as an argument: dispatch.rs's command (the tier-cycle agent), watchdog/judge.rs and moot.rs in rust/gate/crates/lane - each prompt small today (bundle paths), but one argument holds 128 KiB at most; feed each by start_fed as 477 T586 feeds the builder's
      research: rendering
- [ ] T612 [kind: local/tooling] the correctness tier's red lines (rust/gate/crates/lane/src/snapshot/red.rs: the develop-red, ejection, settled and bisection lines, 'red in {}' over the snapshot's units) say 'red in ' over a preflight red no unit names, as the runner's did before 477 T606 (lane-535, 2026-12-16): say it by attribute::preflight::red_in from the snapshot's attempt output, with a test
      research: rendering
- [ ] T615 [kind: local/tooling] check-process-idents red on staging's base (46d0bc797b) over 3 tests citing BUILDER_SCHEDULING_POLICY with no rule of its card: rust/gate/crates/task/src/builder_queue/tests/owed_tick.rs (a_task_whose_hand_in_is_on_origin_main_is_listed_as_owed_its_tick, a_task_whose_hand_in_is_on_staging_is_owed_its_promotion_and_on_develop_its_tick) and rust/guard/src/guards/pool_idle_hooks/tests/pause.rs (the_pools_pause_silences_the_stop) - each cites the rule it asserts or is listed untested_by_design; found by 477 T613's make builder-checks, not its change
      research: rendering
- [ ] T616 [kind: local/tooling] bookkeeping commits outnumber hand-ins on staging: at 2026-12-16 ~13:0xZ staging stood 72 commits ahead of develop for about 12-14 hand-ins - 12 task filings (each task-add its own commit), 15 file-staged sync commits, 5 regenerated refs.json, about 5 merges/take-main/lane-end/eject - measure first whether the count costs anything (the tier's bisection steps and promotion minutes against commits vs hand-ins over the last 3 days); where it does, a task filing rides the session's next commit instead of its own, and file-staged's develop/staging sync commits fold into one per filing
      research: rendering
- [ ] T617 [kind: local/tooling] the watchdog does not wake the session on a stall it can see: on 2026-12-16 the correctness tier stood red with nothing ejected and no repair filed from ~11:00Z to ~13:00Z (check-2899/2900, hooks-changed), 8-12 hand-ins waiting, and the session learned of it only when the GM asked - the watchdog wakes the session (once, then hourly) when the tier is red with no eject or repair filed for 20 minutes, when a hand-in has waited 60 minutes, or when a held tree has had no process for 10 minutes, each line naming the next command, with a test - ALSO (the GM, 2026-12-16 ~13:1xZ: 'will that detect things like "validation: 13 queued" with nothing happening?'): when validation has hand-ins queued, no batch is open and origin/main has not moved for 30 minutes - the 'origin/main has not moved' lane line (464 T160) today reaches the session only on a prompt, never as a wake - the watchdog wakes the session with that line and what it waits on (the tier red, a repair, memory)
      research: rendering
- [ ] T619 [kind: local/tooling] a sync replay doubles task lines both sides already hold: at 2026-12-16 ~13:2xZ file-staged's replay (477 T591) of the coordinator's commits re-applied task-add commits whose copies staging already held (the tree had not moved onto staging's tip after earlier filings), and its result held T616 and T617 twice each (identical text), so every later filing and the runner's T617 handout stopped on 'task id is taken' - the replay skips a commit whose change staging already holds (by patch or by the task line's id and text), and file-staged moves the clone onto staging's tip after every filing or says it did not, with a test on this pair
      research: rendering
- [ ] GM review (make gm-reviewed F=477) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
