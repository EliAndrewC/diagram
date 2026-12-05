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

- [ ] T163 [bugfix] the pool-idle Stop re-fires every turn on a pick that cannot be worked (the GM, 2026-12-05: "I keep seeing this stop hook error over and over again, which looks like it is costing us a lot of extra turns and tokens"): from ~04:10Z it named 463 T151 (repair r224) at every Stop - r224 rehands a change ejected because the round arbiter's tooling fix (468 T156, recorded made, settling on its landing) is not yet on main, so a builder's hand-in would be refused the same way - and alternately 470 T115 (built under 470 T122's hand-in, 468 T161). Each SCHED_OK satisfies one Stop only, and each firing costs a full extra turn. Fix both: (1) builder-next and the pool-idle guard pass over a repair whose change is held by an open or pending arbiter tooling fix (the arbiter-fix record), naming it once as waiting on that landing; (2) a SCHED_OK for a pick is remembered (with its reason) until that pick's state changes - its fix lands, its hand-in moves, a new pick ranks above - so the same pick is not re-asked each Stop. Red-first on this sequence
      research: rendering
- [ ] T164 a lane batch lands every change its stop does not touch (the GM, 2026-12-05, his fifty-fourth message and follow-up: "Your other ideas are all good though and I look forward to seeing them proposed"): over 2026-11-28 to 12-05, 74 of 146 lane batches landed nothing and took 3,031 of 5,071 batch minutes, one stop holding every change. An ejection, a land refusal, a tick refusal or an ordering guard (a tick waiting on an arbiter's tooling fix not yet on main, as lane-170 at 04:05Z) holds back only the changes it names and those built on them; the rest land in the same run. Red-first on lane-170's sequence (463's chain held, the other 23 landing)
      research: rendering
- [ ] T165 a tier review finding of class edge or prose is carried as a task tied to its commit, not fixed in place by a fix-up, and does not hold the batch (the GM, 2026-12-05, fifty-fourth message: fix-in-place applied past its use; follow-up: "Your other ideas are all good"). Over 2026-11-28 to 12-05, 93 findings were fixed in place (edge 56, prose 23, scope 11, redo 2, interface 1), only 3 carried; a fix-up build takes a median 14 min and 21 of 47 checked fix-ups drew new findings. Scope, redo, interface and every gate red stay fix-in-place. A trial (the fifty-third message's rule): its deciding metric is landing throughput (changes reaching main per hour); its guard is the tooling class's filed-to-closed ratio (the forty-ninth message's 0.7 bar) - if it nears 0.7, prose goes back to fix-in-place. Record the trial and both numbers before and after in docs/process-decisions.md
      research: rendering
- [ ] T166 [bugfix] a lane batch's beside gate (run while its tier review is owed) keeps running after origin/main has taken every change in the batch by the direct route: nothing polls main during it - lane-72 2.3 min, lane-73 6.5, lane-100 11.2, lane-103 8.6 (28.6 min over 2026-11-28 to 12-05; 468 T162's report). Poll origin/main during the beside gate and stop it, ending the batch as superseded, once main holds every change; red-first on a batch whose changes land on main mid-gate
      research: rendering
- [ ] T168 [bugfix] a running builder's pool tree is released from under it: at 05:08:00Z 2026-12-05 /diagram/.worktrees/b2 (463 T150, repair r226, briefed ~05:06Z) and b3 (463 T156, r227) were released while their builders worked, b2 was re-taken for r228 at 05:08:04Z, and both hand-ins were refused ('holds no pool tree') - r227 with its change built and its checks passed (reports /diagram/.git/l7r-reports/463-T150.md, 463-T156.md). Near the same moment r224's builder closed its repair moot (make builder-done ALREADY_BUILT=) and lane-172 landed 463 T154. Find what released them (a moot close or a landing freeing every tree of the feature's repairs?) and make a tree held by a live builder released only by its own builder-done or builder-tree-release; red-first on this sequence
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
