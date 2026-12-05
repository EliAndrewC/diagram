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
- [ ] T129 the status segment's STATES, the GM's format of 2026-12-05 (after 470 T127; docs/process-decisions.md 'The two stages are PROMOTION and VALIDATION'): no batch id, no builder count; promotion '<n> promoting since HH:MM (<state>)' with state checking, finding the bad commit, rechecking (after an ejection), or stuck (a red no change can be ejected for, waiting for staging to move), 'promotion queue empty' when idle; validation '<k> validating since HH:MM (<state>)' with state gate, review, or gate + review while both run, fix-up, fix-up check, rechecking (the partial re-run after a fix-up, 468 T203) - with '+ fix-up check' when both run, pushing, ejecting or splitting when the fix-up did not clear it, 'validation queue empty' when idle; ', <m> waiting' only where m > 0 (the GM: no '0 waiting'); each state read from the runners' own log lines (snapshot, run, attribute, eject, batch, fixup, fixed, reviewed, push), never ps; a sample line per state in the report
      research: rendering
- [ ] T130 the status segment's 'stuck' names its cause (the GM, 2026-12-05: 'If it's different things, then I probably would want to see that'): promotion's stuck (an owed line, nothing ejected; segment.rs promoting) reads 'stuck: <cause>' from the run/owed lines' units and the integrate entry - main's merge red, main's merge in conflict, a revert that cannot be made, develop red alone, a task id taken twice (464 T131's TAKEN) - each with what clears it named in the code's doc (the runner's repair builder, or the coordinator's fix for a taken id); a sample line per cause in the report
      research: rendering
- [ ] T131 [bugfix] the status segment shows 'review' after the batch review ended: on 2026-12-05 ~19:25Z lane-214 read '4 validating since 13:57 (rechecking + review + fix-up check)' though its review's beside line (n=1) closed at 19:07:05Z (t1, 9.9 min, red: f261) and only the fix-up check was running; read a review as running only while its beside/dispatch has no t1 or reply recorded; red-first on lane-214's log lines - and times in 12-hour form without am/pm (the GM, same evening: 'I would like to see 12-hour time instead of 24-hour time'), e.g. 'since 1:57'
      research: rendering
- [ ] GM review (make gm-reviewed F=470) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
