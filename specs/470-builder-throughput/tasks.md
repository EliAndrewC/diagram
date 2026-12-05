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
- [ ] T134 the status segment shows 'promotion: 5 waiting' with nothing named while the correctness tier's runner rebuilds its tools after develop moved (2026-12-05 20:23:55Z-20:27Z+: check-1249 moved develop, the runner held the lane's tree 'comparing its build with the lane's tree's tool' before its next snapshot, the GM asked why nothing ran); name that state ('promotion: 5 waiting (rebuilding tools since 3:24)') from the runner's own tool-refresh or restart lines, and the lane's likewise ('validation: ... (rebuilding tools)'); a sample line in the report, and the rebuild's duration over the day measured from those lines
      research: rendering
- [ ] T137 the lane's landed line's minutes sum its run lines alone, not the gates beside a review or a fix-up check: lane-214 (2026-12-05) landed as '1.4 minutes' after gates of 9.9 and 3.4 minutes beside (rust/gate/crates/lane/src/runner/run/landed.rs landed_line, snapshot.rs ended_by_hold); sum each beside line's minutes too, as 470 T132 counts its runs
      research: rendering
- [ ] T135 [bugfix] the pool-idle Stop's pick reading is slow: shared::builder_queue::idle_past (policy::ranked, the reading make builder-next does in-process) took 3.8-14.5 s a Stop on the coordinator tree 2026-12-05 ~20:40Z with a free tree and a standing pick (old and new binary alike; make builder-next 5.7 s), against 72-79 ms measured 2026-11-28; a quiet exit (count reached) 130-300 ms. Every coordinator Stop over a free tree pays it, and since 470 T133 a POOL_IDLE_OK stop too - profile the ranking (git spawns, done refs, staging_start, spec reads) and bring it back under ~200 ms; rust/guard/shared/src/builder_queue.rs, builder_queue/policy.rs
      research: rendering
- [ ] T136 shared::once::kept and once::keep have no caller left since 470 T133 retired pool-idle's standing escape (rust/guard/src/guards/pool_idle_hooks/standing.rs deleted): remove them and their test in rust/guard/shared/src/once.rs, or keep them named for a next user
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
