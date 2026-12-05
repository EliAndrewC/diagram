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
- [ ] T123 [bugfix] escalation_hooks.rs Stop hold: a final message giving the GM an hour range for remaining work (e.g. '\d+ (to|-) \d+ hours' near left/remaining/until/done) is held unless it carries a list of the remaining pieces; the hold message says the list names the plan steps no task box covers yet (placeholder tasks such as 463 T034-T036 that only write later steps' tasks; step 11 alone ~68 units, plan.md:608-622); escape line ESTIMATE_OK. From the escalation check's PROMISE ruling EXTEND, 2026-12-05: a week of '6 to 12 hours' answers that missed the unfiled steps
      research: rendering
- [ ] T124 the status line's lane segment (the GM, 2026-12-05: builders and the lane now run as separate processes, so the session cannot see at a glance what runs): scripts/statusline-segment prints ONE short line for ~/.claude/hooks/usage_cap.py's statusline to append - builders in flight (the pool registry), the correctness tier (idle / promoting, hand-ins on staging not yet on develop), the lane (idle / the batch, its state and size, hand-ins on develop not yet on main), each from files and refs alone (no make, no cargo, no network); measured under 100 ms at refreshInterval 15 s; prints nothing outside the diagram's checkout; e.g. 'b 2 · tier promoting 3 · lane lane-198 gating 6'. The user-level half (usage_cap.py runs the segment, timeout 0.5 s, and drops the '(resets ...)' note when it prints) is the session's, outside the repository
      research: rendering
- [ ] T125 the tier review of batch lane-199: finding f255 (edge, on 7c8ee26c61, 470 T123; carried, not fixed in place, 468 T165) - `REMAINS` in `rust/guard/src/guards/escalation_hooks/promise/estimate.rs` accepts bare `pieces`/`steps` as a lead-in naming what remains, so an hour range followed by `Steps landed today:` and two bullets passes the hold with no remaining piece listed. Fix: drop bare `pieces` and `steps` from `REMAINS` (`remaining pieces` and `steps left` still match through `remaining` and `left`), and add that message to `an_unlisted_estimate_is_held`.
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
