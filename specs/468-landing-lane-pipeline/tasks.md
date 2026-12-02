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
- [ ] T50 [bugfix] a round arbiter's ruling is recorded where the lane never reads it, so the lane's repair for the ejected change is never filed: ask:lane-463-T069 (ruled continue 2026-12-01 20:33Z) went to the check tree's untracked specs/463-develop-branch-layout/arbiter.jsonl (the bundle's 'clone root'), later wiped when the tree reset, and ask:lane-463-T043 (2026-12-02) went to 474-docs-small-bugs's arbiter.jsonl because the bundle was built under SPECIFY_FEATURE=474 - T069 sat 'ejected -> the round arbiter' for 4h with its ruling made; the session re-recorded both by hand in 463 (make arbiter-ruled under SPECIFY_FEATURE=463). A lane trigger's ruling is recorded in the trigger's own feature (named by its subject, lane-<feature>-<task>) in the coordinator's clone, whatever tree or SPECIFY_FEATURE the bundle came from; widened 2026-12-02 (escalation-check on the session's naming promise): any ask whose subject names a feature (lane-463-T043, spec-463-T028, not only ask:NNN-...) records under that feature, and arbiter-ask builds its bundle from that feature's request.md and spec.md, whatever .specify/feature.json or SPECIFY_FEATURE holds - ask:spec-463-T028 also went to 474 and its bundle carried 474's spec
      research: rendering
- [ ] T51 [bugfix] a repair's handout refuses on a carry conflict and hands out no tree (2026-12-02, r116 for 463 T069: 84436a31e3 onto staging's tip conflicted in specs/463-develop-branch-layout/plan.md, tasks.md - both resolvable by their rules - and tests/hooks/test-sync-with-main.sh after 469 T11), so make builder-brief REPAIR= cannot brief the repair at all; the session briefed T069 as a plain task with SCHED_OK and the builder cherry-picks by hand - the handout resolves what its rules cover and hands the tree out with the rest unmerged and named, as make builder-done's resume does
      research: rendering
- [ ] T53 [bugfix] the rest of T52's line, left by its narrow fix (2026-12-01): make repair-moot reads only origin/main (rust/gate/crates/lane/src/moot.rs, MAIN), so a repair whose change is re-applied on staging alone stays open until develop reaches main; and make builder-next still offers a repair whose handout's apply is empty (rust/guard/shared/src/builder_queue/repairs.rs) - it should pass it over naming make repair-moot. No live case after r117 closes; the next one needs SCHED_OK on every handout again
      research: rendering
- [ ] T58 [blocking] [bugfix] a batch superseded while its fix-up builds leaves that fix-up's commit to a hand carry that conflicts: on 2026-12-01/02 r112, r113, r120 and r124 (lane-72 to lane-78) each ended superseded - by the direct route or by the lane landing its changes another way - and the session's make carry stopped on 3 to 10 conflicts each time, because staging moved meanwhile (often the same lint fixed twice by two fix-ups), costing a blocking carry task per batch (467 T44, 468 T57, 463 T125) - when a batch is superseded, the lane ends its fix-up early (telling the builder) or rebases its owed reds onto the next batch's fix-up, so one builder never fixes what another already fixed
      research: rendering
- [ ] T59 after 468 T50 (a82c96b2f6) every arbiter ruling records in the coordinator's clone; at review-tier builder, a builder's own REVIEW=plan accept would then land in the coordinator's plan rather than the builder's tree (T50's builder, 2026-12-02) - keep a builder-tier plan ruling in the asking tree, or route it by the trigger's kind
      research: rendering
- [ ] T63 make builder-done's done-commit listing says a fix-up whose batch ended 'waits on its batch, which carries it': at 468 T62's hand-in it listed refs/l7r/done/463-T115 and 468-T55 at 02c17b77dc (r124) so though lane-78 ended superseded at 04:17Z - name it closable by make repair-moot R=r124 instead (rust/gate/crates/task/src/builder_done.rs, land::ended_fixup::batch_ended)
      research: rendering
