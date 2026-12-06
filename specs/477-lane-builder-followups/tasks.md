# Tasks - feature 477, the lane and builder follow-ups: what features 468 and 470 leave open, and the findings on their changes

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-06); features 468's and 470's `tasks.md` and `plan.md`, which the moved tasks come from. This feature's spec is `spec.md`.

**Moved from 470 on 2026-12-06**: 1 box, 470 T86, under the id `make task-add` gave it here. It names its 470 id, `(470 T86)`, first after its own id; its plan section moved whole into this feature's `plan.md` under the new id; its 470 box ticked with the pointer `moved to 477 T<n>`. **A bare `T<n>` in a moved line or section means the task of that number in the feature it moved from**; this feature's own tasks are its boxes' ids, `477 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` - to the task it meant (`after 470 T59`).

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` and `rust/guard/shared/src/**` but their
tests, `scripts/hooks/*.sh`, the root `Makefile`; `guard_file_hooks.rs`'s `named`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T01 (470 T86) T59's measurement: the coordinator's cost per closed task before and after the handover-at rule (200k GUESS knob), cut at the handovers logged in <git common dir>/l7r-handover/log.jsonl; needs live sessions after 470 T59 lands - the task line's 'measured by', not done in its build
      research: rendering
- [ ] T02 a review finding on a change of 468 or 470 is filed into 477, not into 468 or 470: make tier-review's record and DO=fixed carry file each finding under its change's feature, and task-add keeps a filing into a closed feature unoffered (470 T153)
      research: rendering
- [x] T03 a feature past a size, or whose open count keeps growing, flagged with the close-and-carry proposed to the session - its live tasks.md or plan.md past a size, or its open task count grown over a span (each bound a GUESS knob), named at make speckit-todo and at the session's start notice with the proposal: close it and carry its open tasks into a follow-ups feature (the GM 2026-12-06) Withdrawn 2026-12-06: the GM 2026-12-06 passed the question to the process reviewer (449 port-talk-gm-goal.md): I would prefer to not have an open task for it now
      research: rendering
- [ ] T04 [bugfix] make speckit-todo lists a finished feature IN PROGRESS when its only open box is the GM review and no gm-review.jsonl row is left unreviewed (rust/guard/shared/src/speckit.rs state_parts: the 'done - GM review pending' arm needs gm_rows(d) > 0): on 2026-12-06 features 385, 413, 431, 450 and 453 had every task ticked but the GM review box (431, 450, 453 have no gm-review.jsonl at all; 385's 108 rows and 413's 2 all reviewed), each with its report.md, and sat under IN PROGRESS where the GM never sees them as his; list such a feature under DONE - GM REVIEW PENDING (its why naming make gm-reviewed F=<n>) whatever its row count, and check every reader of the state (feature_approval_hooks, glyph, the CI merge) still reads it right; red-first with a fixture of each case
      research: rendering
- [ ] T05 [bugfix] a headless lane agent's claude -p outlives its work: lane-224's tier review (pid 949677, claude -p MODE review ... BATCH=lane-224) was still alive at 2026-12-06 14:55Z, 10 h 46 min after starting and long after lane-224 landed, held open by the user-level memwatch Stop hook's asyncRewake waiter (memwatch-hook.sh wait, which waits for a memory event whenever a turn ends with background tasks in flight, and in -p mode keeps the process from exiting); the coordinator killed it by hand; the runner ends each headless agent it starts (review, fix-up check, fix-up builder) once its reply is recorded or its process tree is the only thing left, with a grace period, and logs the reap; red-first with a headless child that will not exit
      research: rendering
- [ ] T06 the tier review of batch lane-240: finding f305 (edge, on 59eab56814, 477 T02; carried, not fixed in place, 468 T165) - `home()` in rust/gate/crates/lane/src/review.rs picks HOME (464) when the fix-up's answered findings span 468 and 470, before `file_one`'s `follow_ups::filed_into` runs, so a fix-up's own finding on a 468+470 batch is still filed into closed 464, not 477 (lane-163's f219/f220 → 464 T179/T180, the shape this routing would repeat); fix: map each answered feature through `follow_ups::filed_into` before the sort/dedup in `home()`, so a 468+470 mix gives 477 alone (a mix with any other feature still falls to HOME, as the spec's Out of scope keeps it), with a test of a 468+470 answered pair filing into 477
      research: rendering
- [ ] T07 385 and 413 read closed since 477 T04 (only the GM review box open, every gm-review.jsonl row reviewed) but fail the close check: l7r-gate close-check --reasons-json names 3 owed implementation-check entries (feature 378) for specs/385-approach-checklist and 23 for specs/413-money-tooltip-on-the-record; a push touching either is refused by close_check's push_reasons until each is cited or written into its implementation-check.md - AMENDED by the coordinator 2026-12-06: the fix is in the state rule, not a mend of 385 and 413: a feature whose only open box is the GM review reads closed only when its close check also passes (l7r-gate close-check, the same reasons the push asks); one that owes close-check entries reads in progress, its why naming them (e.g. "owes 3 implementation-check entries"), so 385 and 413 return to in progress until their checks are written - the checks themselves are their features' own work, not this task's; red-first with a feature that owes one entry
      research: rendering
- [ ] T08 the GM review box of a feature with no unreviewed gm-review.jsonl row stays unticked in tasks.md though the state rule reads it closed since 477 T04 (rust/guard/shared/src/speckit.rs state_parts): have the last task's tick (rust/gate/crates/task/src/tick) tick it, after the close check as make gm-reviewed does (rust/gate/crates/reviews/src/reviews/gm_review.rs), so tasks.md agrees with the state; 385, 413, 431, 450, 453 carry such a box today
      research: rendering
- [ ] T09 a red merge's repair builder the correctness tier's runner starts (rust/gate/crates/lane/src/dispatch/builder/tier.rs) is not reaped when it outlives its hand-in, as T05's dispatch/reap.rs reaps the lane's review, check and fix-up builder: its owed line names no lane batch and its end is read by its repair entry; while it lingers, tier.rs's live_builder reads it alive, so a later ejection joining its repair rides it (Join::Rides) and waits for a builder that has stopped working
      research: rendering
