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

- [ ] T47 T44's rest, part 2: where the prefix through a [blocking] hand-in is red for an earlier change's own red, the bisection's shorter prefixes still lack the fix (rust/gate/crates/lane/src/snapshot/red.rs bisect, prefix): apply the blocking commit uncommitted to each prefix lacking it (as apply_revert does for a span) and move develop to none of them; tested by a chain X(red alone), B(blocking, cures develop's red), Y
      research: rendering
- [ ] T45 the later reds of an early fix-up (468 T20, fixup::append in rust/gate/crates/lane/src/runner/run/fixup.rs and stream.rs later) write one owed wake per reading that added a unit, so a lint red in many crates wakes the session once a crate: lane-72 wrote 19 appended wakes in 6 min (19:24:42Z-19:30:30Z) and lane-73 32 in 12 min (21:28:40Z-21:40:10Z), 2026-12-01, .git/l7r-lane/lane.jsonl; coalesce them (one wake per window, or the next only once the last is read)
      research: rendering
- [ ] T51 [bugfix] a repair's handout refuses on a carry conflict and hands out no tree (2026-12-02, r116 for 463 T069: 84436a31e3 onto staging's tip conflicted in specs/463-develop-branch-layout/plan.md, tasks.md - both resolvable by their rules - and tests/hooks/test-sync-with-main.sh after 469 T11), so make builder-brief REPAIR= cannot brief the repair at all; the session briefed T069 as a plain task with SCHED_OK and the builder cherry-picks by hand - the handout resolves what its rules cover and hands the tree out with the rest unmerged and named, as make builder-done's resume does
      research: rendering
- [ ] T53 [bugfix] the rest of T52's line, left by its narrow fix (2026-12-01): make repair-moot reads only origin/main (rust/gate/crates/lane/src/moot.rs, MAIN), so a repair whose change is re-applied on staging alone stays open until develop reaches main; and make builder-next still offers a repair whose handout's apply is empty (rust/guard/shared/src/builder_queue/repairs.rs) - it should pass it over naming make repair-moot. No live case after r117 closes; the next one needs SCHED_OK on every handout again
      research: rendering
- [ ] T58 [blocking] [bugfix] a batch superseded while its fix-up builds leaves that fix-up's commit to a hand carry that conflicts: on 2026-12-01/02 r112, r113, r120 and r124 (lane-72 to lane-78) each ended superseded - by the direct route or by the lane landing its changes another way - and the session's make carry stopped on 3 to 10 conflicts each time, because staging moved meanwhile (often the same lint fixed twice by two fix-ups), costing a blocking carry task per batch (467 T44, 468 T57, 463 T125) - when a batch is superseded, the lane ends its fix-up early (telling the builder) or rebases its owed reds onto the next batch's fix-up, so one builder never fixes what another already fixed
      research: rendering
- [ ] T59 after 468 T50 (a82c96b2f6) every arbiter ruling records in the coordinator's clone; at review-tier builder, a builder's own REVIEW=plan accept would then land in the coordinator's plan rather than the builder's tree (T50's builder, 2026-12-02) - keep a builder-tier plan ruling in the asking tree, or route it by the trigger's kind
      research: rendering
- [ ] T60 the fix-up brief names its head start: make builder-brief KIND=fixup REPAIR=r<n> prints the git cherry-pick -n <sha> of each superseded fix-up folded into it (468 T58's folded lines in lane.jsonl, refs/l7r/fixup-ended/<batch>) - today only the owed line names it, so the session must relay it (rust/gate/crates/task/src/builder_brief.rs, rust/guard/shared/src/builder_queue/repairs.rs)
      research: rendering
- [ ] T61 the correctness tier's direct route supersedes the batch awaiting its fix-up: on 2026-12-02 check-592, -602, -605, -611 and -619 pushed develop to main over a [blocking] hand-in and ended lane-75, -78, -79, -80 and -83 as superseded within 3 s each (lane.jsonl), and lane-72 to -74 ended on the session's hand push of develop while main stalled; three of those blocking hand-ins were the carries of the batch before (468 T57, 463 T125, 474 T34), so each carry superseded the next batch - decide whether the route waits for an open fix-up batch's arrival or lands it with the fix-up folded (rust/gate/crates/lane/src/snapshot/direct.rs)
      research: rendering
- [ ] T62 [bugfix] a superseded batch's fix-up repair stays live after its commit is carried: r124 (lane-78, superseded; 02c17b77dc carried by 463 T125 as d843609b5f, ticked 18013cc957) still names refs/l7r/done/463-T115 and 468-T55, and make repair-moot refuses it ('a batch's fix-up - its hand-in answers it, or make lane-end ends its batch') though lane-78 already ended superseded; a carry of a fix-up commit (make carry) should close its repair, and repair-moot should accept a fix-up whose batch has ended
      research: rendering
- [ ] T63 make builder-done's done-commit listing says a fix-up whose batch ended 'waits on its batch, which carries it': at 468 T62's hand-in it listed refs/l7r/done/463-T115 and 468-T55 at 02c17b77dc (r124) so though lane-78 ended superseded at 04:17Z - name it closable by make repair-moot R=r124 instead (rust/gate/crates/task/src/builder_done.rs, land::ended_fixup::batch_ended)
      research: rendering
- [ ] T64 [blocking] carry lane-84's fix-up r129 (a640c2d5c0, kept at refs/l7r/done/468-T50) onto staging: make carry stopped on a conflict in rust/gate/crates/measure/src/measure/reads.rs (both sides added lines at one place - staging has r128's reads.rs lint fix, d94dc7b775); it carries the lane/measure/arbiter lint and coverage, the guard-message rows, the main-push rewording (new key f729f335bd2a856b) and f132/f133; keep staging's side where the two fix the same lint, and confirm rust/guard/shared's coverage, which r129's builder could not finish
      research: rendering
- [ ] T65 [blocking] carry lane-85's fix-up r131 (f09a605966, kept at refs/l7r/fixup-ended/lane-85) onto staging: lane-85 ended unlanded (a claims row on main's docs/building-programs.md, not the batch's), and make carry stopped on conflicts in rust/gate/crates/lane/src/moot.rs, moot/tests.rs (468 T62's repair-moot changes on staging) and docs/process-decisions.md; it carries the lane/gate/guard lint, arbiter/land/lane coverage and f134-f136; take r129's arbiter hunks as already on staging (468 T64)
      research: rendering
