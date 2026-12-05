# Tasks - feature 470, builder throughput: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 15 boxes, the pool trees, pre-warm, build slots, briefs and handouts, renumbered T01 to T15 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 470 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `470 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T86 T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T131 [bugfix] the status segment shows 'review' after the batch review ended: on 2026-12-05 ~19:25Z lane-214 read '4 validating since 13:57 (rechecking + review + fix-up check)' though its review's beside line (n=1) closed at 19:07:05Z (t1, 9.9 min, red: f261) and only the fix-up check was running; read a review as running only while its beside/dispatch has no t1 or reply recorded; red-first on lane-214's log lines - and times in 12-hour form without am/pm (the GM, same evening: 'I would like to see 12-hour time instead of 24-hour time'), e.g. 'since 1:57' - AMENDED (the GM, same evening): a gate run after the fix-up must never read as the first: lane-214 showed bare '(gate)' during its re-run after the fix-up ('if I was just looking at this ... I would probably just think that the gate had been running all of this time'); the run number counts every gate run of the batch, the re-run after a fix-up included (the lane's own count did not: lane-214 landed as '1 run(s)'), shown from the second as '(gate run #2)' - the GM's form - and the same '#<n>' for promotion's re-checks; red-first on lane-214's lines: its re-run reads 'gate run #2' or 'rechecking run #2'
      research: rendering
- [ ] T132 the lane's landed line counts only its run lines, not the gates beside a review or the re-run after a fix-up: lane-214 (2026-12-05) landed as '1 run(s)' after 2 gate runs (beside 18:57-19:07Z, the re-run beside the fix-up check 19:24-19:27Z; the landing took the gate beside its review and ran the push checks alone, so it counts as none per 468 T214); count every gate run as the status segment does since 470 T131 (rust/gate/crates/lane/src/segment.rs validating), or say the runs apart
      research: rendering
- [ ] T133 [blocking] [bugfix] the pool-idle Stop guard trusts the coordinator's POOL_IDLE_OK reason: on 2026-12-05 from ~18:40Z the coordinator ended turns with 'POOL_IDLE_OK: ... nothing else can be briefed' while builder-next offered tasks builders had filed since (468 T209, T211, 470 T132), and they sat unbriefed until the GM asked; the guard must compute the answer itself - run builder-next's pick (its no-pick reasons and refusals: memory over the line, no free tree, every queue waiting) at the Stop and refuse the stop naming the pick and its make builder-brief command whenever a pick stands with a free slot; POOL_IDLE_OK passes only where the tool's own reading says nothing can be briefed (its reason quoted back), never on the coordinator's word alone; red-first on a Stop with POOL_IDLE_OK and a standing pick - AMENDED (the GM, same evening, his reading the session confirmed): the guard passes a DECISION and catches its absence - a pick that is briefed, or held by a recorded decision (its queue line's WAITS - a task, a GM question, a lane batch, 'alone' - or withdrawn, or a SCHED_OK pass naming why), passes; a pick filed and offered with no such decision since it became briefable is what it refuses, naming it and the two routes (brief it, or record why not: make queue-add T= F= KIND= WAITS=...); the coordinator's free-text POOL_IDLE_OK alone never clears a standing undecided pick
      research: rendering
- [ ] T134 the status segment shows 'promotion: 5 waiting' with nothing named while the correctness tier's runner rebuilds its tools after develop moved (2026-12-05 20:23:55Z-20:27Z+: check-1249 moved develop, the runner held the lane's tree 'comparing its build with the lane's tree's tool' before its next snapshot, the GM asked why nothing ran); name that state ('promotion: 5 waiting (rebuilding tools since 3:24)') from the runner's own tool-refresh or restart lines, and the lane's likewise ('validation: ... (rebuilding tools)'); a sample line in the report, and the rebuild's duration over the day measured from those lines
      research: rendering
- [ ] T137 the lane's landed line's minutes sum its run lines alone, not the gates beside a review or a fix-up check: lane-214 (2026-12-05) landed as '1.4 minutes' after gates of 9.9 and 3.4 minutes beside (rust/gate/crates/lane/src/runner/run/landed.rs landed_line, snapshot.rs ended_by_hold); sum each beside line's minutes too, as 470 T132 counts its runs
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
