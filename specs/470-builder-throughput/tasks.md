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
- [ ] T115 the lane's headless builder launch (rust/gate/crates/lane/src/dispatch/builder, its argv pinned in tests.rs:73) passes --settings '{"claudeMdExcludes":["<HOME>/.claude/CLAUDE.md"]}' so the user's 5,638-byte CLAUDE.md stops reaching it: probed by T112 2026-12-04, 30,551 -> 28,301 first-call tokens (-2,250), the root file already absent (dev/audits/builder-agent.md) Reopened 2026-12-04 (the tier review's f227 of lane-169): its withdrawal as already built by fb98000eb3 (470 T109) misread that launch - dispatch::cache_flags passes claudeMdExcludes on the user file but appends the same file with --append-system-prompt-file, so its 5,638 bytes still reach the builder, moved into the cached system prompt, and the -2,250 is not gained; T109's own line holds the move moot for a builder launched as a defined agent (470 T103), so the builder launch drops the append for the user file, the tier-cycle launch keeping it
      research: rendering
- [ ] T118 [bugfix] the host-io step-down holds the builder count at 2 on a GUESS line (2026-12-05 02:26Z: 'host io full avg300 over 5% for 10 min (13.6% now)'; rust/gate/crates/measure/src/measure/sampler/adjust.rs HOST_DOWN_PCT 5.0, HOST_UP_PCT 3.0, HOST_UP_S 1200 - all GUESS, '461 T159's stop'). The GM, 2026-12-05: 'see if there's a way to raise builders back up by making sure your disk threshold is a real and important number and not something misleading or mistaken'. At the step, own io_full was 12.6 of the host's 13.6 (avg300), with 0-1 builders compiling and the lane's gate, cover run and tier check running - so fewer builders may not lower io at all. Measure over the sampler's history (mem-samples.jsonl, the slot records, task-time): (1) what drives io full (the lane's cover/gate runs, the tier, builders, pre-warm, the cache sweep) by attribution in time; (2) whether builder task minutes (hand-in time per task, check run times) actually worsen as io full rises, and at what level; (3) whether a step down lowered io full afterward. Then set the line from that measurement (or make io report-only, like 470 T106's slot-wait knob, if it does not predict slower builders), record it in docs/process-decisions.md with its numbers, and give the steps back
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
