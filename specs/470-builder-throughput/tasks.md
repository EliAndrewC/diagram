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
- [ ] T160 the pool-idle Stop asks the handout's refusal of the named pick alone (rust/guard/src/guards/pool_idle_hooks/full.rs after, 470 T157): where that pick is refused for the base at develop's start or the yield, a lower-ranked pick the handout would serve (one starting at staging's tip by staging_start, an owed repair's own, a measurement on its share) is not named - the Stop passes; walk the ranked work to the first pick handout::refusal clears before passing
      research: rendering
- [ ] T162 [bugfix] the status segment hides the validation queue while a batch is open: at ~03:45Z 2026-12-06 it read '4 validating since 10:01 (rechecking run #2)' with no queued count while make lane said '30 hand-in(s) on the lane, 12 waiting' (promotion had moved develop at 03:17Z and 03:28Z with 468 T247, T223, T249, T235, T244, T255, T253, 470 T157, T159 ... behind lane-223); the GM read the line as 'nothing has landed on develop since 10:01'; show 'N validating since <t> (<state>), M queued' whenever hand-ins wait behind an open batch; red-first on that make lane state; AND (the GM, 2026-12-06: "our job status ... will disappear temporarily, and then I will only see ... the cap and the percentage ... after, like, a few seconds, they will come back"): find why the segment drops out for a redraw and fix it - measured idle 0.09-0.11 s against ~/.claude/hooks/usage_cap.py's SEGMENT_TIMEOUT 0.5 s, so suspect first a run past 0.5 s under builder compile load (time it under load), then `l7r-gate lane segment` exiting non-zero or empty on a state file read mid-write (its 2>/dev/null hides it), then the good build's link (swapped atomically by tool-source.sh:285, so least likely); log each empty segment with its cause and exit, and keep the last good line on screen for a redraw that fails (usage_cap.py is user-level: name the edit there in the report for the session to make); a second case, 03:54Z: with NO batch open, while the runner restarted on a new build, the segment read 'validation queue empty (rebuilding tools since 10:53)' as make lane said '28 hand-in(s) on the lane, 14 waiting' - the queued count must come from the same reading make lane's 'N waiting' does, in every state
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
