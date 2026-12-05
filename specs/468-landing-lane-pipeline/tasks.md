# Tasks - feature 468, the landing, lane and tier pipeline: feature 462's open tasks of that category

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

**Input**: `request.md` (the GM's words of 2026-12-01); feature 462's `tasks.md` and `plan.md`, which these tasks came from. This feature's spec is `spec.md`.

**Moved from 462 on 2026-12-01** (462 T645): 9 boxes, stalls, ejections, conflicts between side-by-side tasks, what each tier catches, renumbered T01 to T09 in 462's order. Each names its 462 id, `(462 T<n>)`, after its leading tags; its plan section(s) moved whole into this feature's `plan.md` under the new id; its 462 box ticked with the pointer `moved to 468 T<n>`. **A bare `T<n>` in a moved line or section means 462's task of that number** (and, in a line 462 took from 451, `(451 T<n>)`, 451's, as 462's `tasks.md` says); this feature's own tasks are its boxes' ids, `468 T<n>` where the two could be confused. The move qualified only what the scheduler reads as a box of this feature - `after T<n>` and `lands before T<n>` - to the task they meant (`after 451 T83`, or its new id here). A line's leading tags, `[benefit: ...]` and `(waits: ...)` are as they were in 462. A line marked `check first: possibly done by ...` may have been overtaken by the work it names: its builder checks that before building.

Every task is tooling, so every task is `research: rendering`. A task whose files include a HELD file (`rust/guard/src/**` but its
tests, `scripts/hooks/*.sh`, the root `Makefile`) says so; its builder runs `make guard-edit FILE=<file> WHY="<reason>"` for each
before the first edit. Every task writes prose or code: American spellings, hyphens only.

## Occasions

- none: tooling only - no map feature, sheet, glyph, placement rule or research page changes.

## Tasks

- [ ] T153 [bugfix] one repair got two builders in one tree (r213, 2026-12-04): the take-main conflict was filed 13:06:29Z; the pool-idle Stop guard told the coordinator 'main r213 (repair r213), a FRESH builder is READY ... Hand it out before this turn ends: make builder-brief T=r213 F=main KIND=fix REPAIR=r213'; the coordinator watched lane.jsonl 100 s, saw no dispatch and briefed it into b2; the runner then dispatched r213 headless at 13:12:05Z into the same tree b2 (pid 3010477; its log agents/take-main-0eb5bd0af0-r213-2026-12-04T131205Z.log), 5 min 36 s after filing. Both resolved the same conflict (the session's builder stood down; report main-r213-session-builder.md). The second time (r197/r198 on 12-03). Fix all three: (1) the pool-idle guard names no repair the runner will start itself at lane-dispatch=runner (468 T98, T150) - it says the runner owns it and when; (2) make builder-brief refuses a repair the runner owns or has dispatched (escape REPAIR_HAND_OK); (3) the runner's dispatch refuses a repair whose tree is already held by a hand brief. Also: make task-add F=main is refused (no specs/main*), so a repair builder cannot file what it finds - name the feature to use in that refusal
      research: rendering
- [ ] T155 [bugfix] the runner never starts a fix-up filed early, beside the tier review (r218, 2026-12-05): lane-168 went red at attempt 1 in measure lint at 01:48:16Z while its gate still ran beside the tier review; the fix-up r218 was filed then, the runner's step passed the gate's end (01:53:58Z) without briefing a builder, and 468 T97's fallback line ('with no builder briefed ... brief it') left it to the session - a hand step at lane-dispatch=runner (report /diagram/.git/l7r-reports/470-T106.md). The runner starts a fix-up owed at its gate's end whether it was filed before or at that end, once per repair (468 T150's rule), red-first on this sequence
      research: rendering
- [ ] T156 [bugfix] the correctness tier ejects innocent changes when develop is red alone (ruling ask:tier-463-T149-T153-T155-stuck, 2026-12-05, process-fault): develop def3e61109 was red alone on land carry_done/tests.rs:247 (463 T151's reason change), yet the tier ejected 1cdc03c398 (r219) and then 463 T154 (r220, handed in again unchanged), held the cure 562ef8922f out of check-1028 as waiting on the ejected T154, and bisected onto 1cdc03c398 for a red the cure had fixed - about 21 min lost plus an arbiter ask. In rust/gate/crates/lane's check attribute/eject path: when the develop probe is red alone in the snapshot's red unit, eject and bisect no staging change and hold none behind an ejection; owe develop's red as its one repair and cut the next snapshot with every staging change. Red-first on this sequence
      research: rendering
- [ ] T157 [bugfix] the lane's runner halts with an error when a stopping tier-review finding stays open on a spent fix-up's own commit (lane-169 at 03:10:13Z; lane-22 f34 before it, and the same stop again on lane-22's resume one second later): the round arbiter's ruling ask:468-lane-169-stopped (tooling_fix). In rust/gate/crates/lane, that path ends the batch ejecting nothing, carries the fix-up onto staging (kept at refs/l7r/fixup-ended/<batch> on a conflict, a repair filed for the carry), files each such finding as a fix repair with its builder owed (started headless at lane-dispatch=runner), holds the next snapshot until that fix is on develop, and goes on - no arbiter ask, never carrying a stopping finding to main as a task. Measured cost each time: ~16 min of stall plus the re-formed batch repeating ~45 min of review, fix-up and check, plus an arbiter ask. Red-first on lane-169's sequence
      research: rendering
- [ ] GM review (make gm-reviewed F=468) [lands-open]
      research: rendering
      verify: the GM reviewed every row (make gm-review lists them)
