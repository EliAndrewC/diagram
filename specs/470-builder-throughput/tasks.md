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
- [ ] T138 the tier review of batch lane-217: finding f266 (edge, on 0ec9ccc304, 470 T132; carried, not fixed in place, 468 T165) - `counted` (470 T132) gets its count from `segment::gate_runs`, which treats any run that follows an unread, undropped beside line of attempt n as having taken that gate. But in the snapshot path, `candidate` rebuilds the lane's tree on `origin/main` without writing a line when main moves. No `carry`, `again` or `fixed` line follows (`again` is written only by `again.rs` on a ledger refusal and by `gate_lock.rs` on a lock wait). So when main moved between the beside gate and the landing, `review::standing` drops the beside and `make land` runs the whole gate again. That is the case `a_run_line_that_gated_afresh_names_no_beside` sets up, with gates `done\nland\n`. The landed line still reports 1 run where 2 ran, and the status segment shows the same wrong count. The fix: from 468 T215 on, the run line itself carries `took`, so `gate_runs` should count a run as taking the beside only when it carries `took`, and infer it only for lines written before T215. Add a red case with main moved between the beside and the landing that reads 2 runs.
      research: rendering
- [ ] T139 the tier review of batch lane-217: finding f267 (edge, on 56fe0d9dcd, 470 T133; carried, not fixed in place, 468 T165) - 470 T133's held block offers `make queue-add F={f} T={t} KIND={kind} WAITS="..."` as the route that records what an unlisted pick waits on, but it builds that command without `MEASURES=`. The unlisted pick's own command does carry it (`shared/src/builder_queue.rs:785`, ` MEASURES={n}` for a measurement). For a measurement pick, `queue-add`'s parser refuses the suggested command with "a measurement names measures=<the things measured>" (`builder_queue.rs:299-300`). So the guard names a route the tool refuses. The fix: build the line from `u.command`, which already carries `MEASURES=`, and append `WAITS=`. Add a case with an unlisted measurement pick.
      research: rendering
- [ ] T140 [bugfix] 470 T133's pool-idle Stop guard names a pick while the builder count is full: on 2026-12-05 ~21:50Z it refused the Stop for 468 T221 ('/diagram/.worktrees/b3 is free') though 4 trees were held at the count of 4 and make builder-tree refused a brief for exactly that ('4 builders' trees are held, at or past the builder count of 4'), then after SCHED_OK for one pick named the next; read the count (the sampler's stepped one, 470 T66) and the memory line as builder-tree does, and pass the Stop when the tool itself would refuse every pick, quoting that reason; red-first on a full count with a free tree
      research: rendering
- [ ] T141 [bugfix] the pool-idle Stop's lane rule parses lane.jsonl four more times a Stop: judge_lane's heartbeat::stall/standing 455M, lane_wake::waiting 235M, holds 211M, owed::dispatch_owed 210M of a 2.04G-instruction Stop with a free tree (callgrind, 2026-12-05, after 470 T135 cut idle_past to 1.16G) - parse the lane log once a Stop and share it; rust/guard/src/guards/pool_idle_hooks.rs judge_lane, rust/guard/shared/src/lane_wake/
      research: rendering
- [ ] T142 [bugfix] the ranking's log parse is its floor: facts::Reads::of parses builder-pool.log (9,290 lines) and l7r-lane/lane.jsonl (9,615) into serde_json Values, 246M instructions plus 64M to drop them, 0.31 of make builder-next's 1.17G after 470 T135 (callgrind 2026-12-05); under ~200 ms needs a typed parse of the fields read or a derived cache keyed by file size and mtime; rust/guard/shared/src/builder_queue/facts.rs, lane_log.rs lines_of
      research: rendering
- [ ] T143 [bugfix] the pool-idle Stop's full rule (470 T140) parses the lane log twice more a Stop: pool_idle_hooks/full.rs before -> builder_queue::repairs::runner_held 654M of a 913M-instruction Stop after 470 T141 (callgrind 2026-12-05, count reached): runner_owned_why parses lane.jsonl (172M), open_with parses lane.jsonl, repairs.jsonl and the pool log again (482M) - share 470 T141's lane_wake::Reading (lane and pool logs) with runner_held; rust/guard/shared/src/builder_queue/repairs.rs, rust/guard/src/guards/pool_idle_hooks/full.rs
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
