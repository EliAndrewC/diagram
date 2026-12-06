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
- [ ] T137 the lane's landed line's minutes sum its run lines alone, not the gates beside a review or a fix-up check: lane-214 (2026-12-05) landed as '1.4 minutes' after gates of 9.9 and 3.4 minutes beside (rust/gate/crates/lane/src/runner/run/landed.rs landed_line, snapshot.rs ended_by_hold); sum each beside line's minutes too, as 470 T132 counts its runs
      research: rendering
- [ ] T136 shared::once::kept and once::keep have no caller left since 470 T133 retired pool-idle's standing escape (rust/guard/src/guards/pool_idle_hooks/standing.rs deleted): remove them and their test in rust/guard/shared/src/once.rs, or keep them named for a next user
      research: rendering
- [ ] T138 the tier review of batch lane-217: finding f266 (edge, on 0ec9ccc304, 470 T132; carried, not fixed in place, 468 T165) - `counted` (470 T132) gets its count from `segment::gate_runs`, which treats any run that follows an unread, undropped beside line of attempt n as having taken that gate. But in the snapshot path, `candidate` rebuilds the lane's tree on `origin/main` without writing a line when main moves. No `carry`, `again` or `fixed` line follows (`again` is written only by `again.rs` on a ledger refusal and by `gate_lock.rs` on a lock wait). So when main moved between the beside gate and the landing, `review::standing` drops the beside and `make land` runs the whole gate again. That is the case `a_run_line_that_gated_afresh_names_no_beside` sets up, with gates `done\nland\n`. The landed line still reports 1 run where 2 ran, and the status segment shows the same wrong count. The fix: from 468 T215 on, the run line itself carries `took`, so `gate_runs` should count a run as taking the beside only when it carries `took`, and infer it only for lines written before T215. Add a red case with main moved between the beside and the landing that reads 2 runs.
      research: rendering
- [ ] T139 the tier review of batch lane-217: finding f267 (edge, on 56fe0d9dcd, 470 T133; carried, not fixed in place, 468 T165) - 470 T133's held block offers `make queue-add F={f} T={t} KIND={kind} WAITS="..."` as the route that records what an unlisted pick waits on, but it builds that command without `MEASURES=`. The unlisted pick's own command does carry it (`shared/src/builder_queue.rs:785`, ` MEASURES={n}` for a measurement). For a measurement pick, `queue-add`'s parser refuses the suggested command with "a measurement names measures=<the things measured>" (`builder_queue.rs:299-300`). So the guard names a route the tool refuses. The fix: build the line from `u.command`, which already carries `MEASURES=`, and append `WAITS=`. Add a case with an unlisted measurement pick.
      research: rendering
- [ ] T145 the ranking parses the pool and lane logs a second time where a remembered SCHED_OK holds a pick: builder_queue::remember's on_lane (rust/guard/shared/src/builder_queue/remember.rs, lines_of of both logs) under policy::passed::held_over, beside facts::Reads' own parse - pass the ranking's Reads in; found by 470 T142
      research: rendering
- [ ] T148 [bugfix] the pool-idle Stop's ranking parses the lane log and the pool log again beside the Stop's one reading: builder_queue::policy::ranked (facts::Reads::of) 905M of a 1.79G-instruction Stop after 470 T143 (callgrind 2026-12-05, a passing Stop of the coordinator's clone) - let facts::Reads take lane_wake::Reading's parsed logs (or the reading take the ranking's); rust/guard/shared/src/builder_queue/facts.rs, rust/guard/shared/src/builder_queue/idle.rs, rust/guard/shared/src/lane_wake/reading.rs
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
