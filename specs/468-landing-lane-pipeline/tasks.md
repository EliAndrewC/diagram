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

- [ ] T18 a batch's gate gives no result until the whole make done ends (attempt 1 median 222 s, max 435 s, 2026-12-01), so the fix-up builder starts only after the slowest phase although lint and format answer in seconds: the GM 2026-12-01, 'we have to wait for everything to be finished before beginning work fixing lint errors'. Stream the gate's units to the lane as each finishes; at the FIRST red the lane owes the batch's one fix-up at once (its brief names the reds so far), and every later red of the same attempt is appended to that builder's repair (its brief file and a one-line wake), so lint is being fixed while the tests still run. The batch's next attempt waits for both the builder's hand-in and the attempt's last unit
      research: rendering
- [ ] T47 T44's rest, part 2: where the prefix through a [blocking] hand-in is red for an earlier change's own red, the bisection's shorter prefixes still lack the fix (rust/gate/crates/lane/src/snapshot/red.rs bisect, prefix): apply the blocking commit uncommitted to each prefix lacking it (as apply_revert does for a span) and move develop to none of them; tested by a chain X(red alone), B(blocking, cures develop's red), Y
      research: rendering
- [ ] T45 the later reds of an early fix-up (468 T20, fixup::append in rust/gate/crates/lane/src/runner/run/fixup.rs and stream.rs later) write one owed wake per reading that added a unit, so a lint red in many crates wakes the session once a crate: lane-72 wrote 19 appended wakes in 6 min (19:24:42Z-19:30:30Z) and lane-73 32 in 12 min (21:28:40Z-21:40:10Z), 2026-12-01, .git/l7r-lane/lane.jsonl; coalesce them (one wake per window, or the next only once the last is read)
      research: rendering
- [ ] T50 [bugfix] a round arbiter's ruling is recorded where the lane never reads it, so the lane's repair for the ejected change is never filed: ask:lane-463-T069 (ruled continue 2026-12-01 20:33Z) went to the check tree's untracked specs/463-develop-branch-layout/arbiter.jsonl (the bundle's 'clone root'), later wiped when the tree reset, and ask:lane-463-T043 (2026-12-02) went to 474-docs-small-bugs's arbiter.jsonl because the bundle was built under SPECIFY_FEATURE=474 - T069 sat 'ejected -> the round arbiter' for 4h with its ruling made; the session re-recorded both by hand in 463 (make arbiter-ruled under SPECIFY_FEATURE=463). A lane trigger's ruling is recorded in the trigger's own feature (named by its subject, lane-<feature>-<task>) in the coordinator's clone, whatever tree or SPECIFY_FEATURE the bundle came from
      research: rendering
- [ ] T51 [bugfix] a repair's handout refuses on a carry conflict and hands out no tree (2026-12-02, r116 for 463 T069: 84436a31e3 onto staging's tip conflicted in specs/463-develop-branch-layout/plan.md, tasks.md - both resolvable by their rules - and tests/hooks/test-sync-with-main.sh after 469 T11), so make builder-brief REPAIR= cannot brief the repair at all; the session briefed T069 as a plain task with SCHED_OK and the builder cherry-picks by hand - the handout resolves what its rules cover and hands the tree out with the rest unmerged and named, as make builder-done's resume does
      research: rendering
- [ ] T52 [bugfix] a lane repair whose change is already carried on staging (not yet main) cannot be closed and blocks the scheduler: r117 (463 T043, 5c3b19f4d1) was re-applied by 467 T52 (2aab143338) on staging, so its handout's apply is empty and refused, make repair-moot looks only at origin/main, and make builder-next offers r117 alone (repairs rank first) - every other handout needs SCHED_OK until T52 lands (2026-12-02) - repair-moot also counts a change standing on staging under the staged tiers, and builder-next passes over a repair whose apply is empty, naming repair-moot
      research: rendering
