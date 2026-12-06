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
- [ ] T138 the tier review of batch lane-217: finding f266 (edge, on 0ec9ccc304, 470 T132; carried, not fixed in place, 468 T165) - `counted` (470 T132) gets its count from `segment::gate_runs`, which treats any run that follows an unread, undropped beside line of attempt n as having taken that gate. But in the snapshot path, `candidate` rebuilds the lane's tree on `origin/main` without writing a line when main moves. No `carry`, `again` or `fixed` line follows (`again` is written only by `again.rs` on a ledger refusal and by `gate_lock.rs` on a lock wait). So when main moved between the beside gate and the landing, `review::standing` drops the beside and `make land` runs the whole gate again. That is the case `a_run_line_that_gated_afresh_names_no_beside` sets up, with gates `done\nland\n`. The landed line still reports 1 run where 2 ran, and the status segment shows the same wrong count. The fix: from 468 T215 on, the run line itself carries `took`, so `gate_runs` should count a run as taking the beside only when it carries `took`, and infer it only for lines written before T215. Add a red case with main moved between the beside and the landing that reads 2 runs.
      research: rendering
- [ ] T145 the ranking parses the pool and lane logs a second time where a remembered SCHED_OK holds a pick: builder_queue::remember's on_lane (rust/guard/shared/src/builder_queue/remember.rs, lines_of of both logs) under policy::passed::held_over, beside facts::Reads' own parse - pass the ranking's Reads in; found by 470 T142
      research: rendering
- [ ] T155 the status segment's words, the GM's (2026-12-05): 'build slots' in place of 'builder slots' ('1 build slot' singular), and 'queued' in place of 'waiting' for both stages ('1 promoting since 7:48 (checking), 1 queued', 'validation: 3 queued'); rust/gate/crates/lane/src/segment.rs and its tests' samples
      research: rendering
- [ ] T153 [bugfix] the scheduling policy passes over, unsaid, an open box filed into a feature its spec closed: 467 T60 [bugfix], filed 2026-12-05 18:49Z (c9d2e64089) into 467 whose spec.md Status reads 'Done 2026-12-04', its only open box, was dropped by set_down_hooks::active's closed_by_status (the class walk, though 467's queue.txt walks it in) and builder_queue::unqueued::ready (NOT_OPEN 'done'), so make builder-next called 467's queue empty and listed T60 neither open nor passed over; either make task-add refuses or reopens a feature closed by Status, or the walks name the box passed over with that reason (rust/guard/shared/src/guards/set_down_hooks.rs active, rust/guard/shared/src/builder_queue/unqueued.rs ready, the gate's task-add)
      research: rendering
- [ ] T156 [bugfix] the status segment shows 'validation: 5 waiting' with nothing named while the lane's runner restarts on a new tool build before its next batch: at ~01:30Z 2026-12-06 make lane said 'the lane's tree is held by the lane's runner, forming a batch' and 'the runner (pid 10431) is the build of 12e3c302f2; develop is at 4c7b99f06a ... the runner starts again on that build before its next batch', yet the segment named no state (470 T134's 'rebuilding tools' reads the tiers' rebuild lines, which the lane runner's own restart does not write as the segment expects); name it 'validation: 5 queued (rebuilding tools since 8:22)' from the lane runner's restart and its tree hold, and the same for any hold of the lane's tree with no batch formed; red-first on that make lane state
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
