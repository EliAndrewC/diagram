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

- [ ] T170 T164's rest: a lane batch lands every change its stop does not touch for the other stops - an ejection (whose failed revert ended lane-170 with nothing landed, r224), a land refusal and a hold of another kind (a task's hold or a filing's, which still cut the snapshot batch at its first held change) hold back only the changes they name and those built on them; and a red after T164's hold-out (rust/gate/crates/lane/src/runner/run/snapshot/out.rs) is bisected over picked commits no hand-in names, so it ends the batch where it should eject. Over 2026-11-28 to 12-05, 74 of 146 batches landed nothing (3,031 of 5,071 batch minutes)
      research: rendering
- [ ] T171 the tier review of batch lane-173: the fix-up 762e6238e6's own finding f236 (edge, stops: no; carried as the round arbiter's ask:lane-24-fixup reads) - A carrier ticked in an earlier step never enters `gone`. `run_group` drops already-ticked (archived) tasks from `open`, and only ticks made in this attempt go into `gone`; the removed `ticked(tree, &h)` counted every task of the hand-in. `runner/run/other_route.rs` asks `tick_held` again on later steps for a partly ticked hand-in ("each step asked its tick again"). Take one hand-in owning 78 T01 and 77 T02 plus T03, with a fix pending on 77 T02 whose home is 78. Step 1: 77 T02 goes, 77 T03 is refused, so the carrier's row is undone, and the home is refused for an unrelated reason, so its row is undone too. On every later step 77 T02 is archived and absent from `gone`, so the home stays held by a fix whose carrier is already on main. The parent code excused and settled it there. This is an over-refusal; the hand escape is `make arbiter-fix-done`. Fix: count the move's own tasks already ticked at the tree's HEAD as gone, for both the hold and the settle, in `run_group` or `run_groups`. Add a test where the carrier's box is already ticked on main and the home is ticked again.
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
