# Implementation Plan: the lane and builder follow-ups - what features 468 and 470 leave open, and the findings on their changes

**Branch**: none (main, in a session clone) | **Date**: 2026-12-06 | **Spec**: `spec.md`

**Input**: `request.md`; features 468's and 470's `plan.md`, whose task sections the moved tasks carry.

## Summary

A follow-ups feature (`spec.md`): the open tasks features 468 and 470 leave as they close, each moved with its plan section whole and its headings renumbered to this feature's id, nothing else changed; the review findings on their changes filed from then on; and one task of its own, T02, with its own section below (T03 withdrawn). A bare `T<n>` in a moved section means the task of that number in the feature it moved from.

## Task sections


<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t31.md`
- `plan/02-t122-to-t151.md`
- `plan/04-t312-to-t319.md`
- `plan/10-t338.md`
- `plan/11-t340-to-t339.md`
- `plan/13-t344-to-t348.md`
- `plan/14-t349.md`
- `plan/18-t350-to-t355.md`
- `plan/21-t364-to-t369.md`
- `plan/24-t374-to-t378.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/46-t434.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/53-t456-to-t459.md`
- `plan/54-t460-to-t461.md`
- `plan/55-t462.md`
- `plan/55-t464-to-t465.md`
- `plan/56-t468-to-t470.md`
- `plan/59-t479-to-t475.md`
- `plan/66-t483.md`
- `plan/67-t485-to-t492.md`
- `plan/69-t496-to-t499.md`
- `plan/71-t495-to-t501.md`
- `plan/72-t503-to-t502.md`
- `plan/74-t504-to-t507.md`
- `plan/75-t506-to-t508.md`
- `plan/81-t514-to-t515.md`
- `plan/82-t518.md`
- `plan/83-t521-to-t523.md`
- `plan/84-t522.md`
- `plan/85-t525-to-t527.md`
- `plan/86-t531-to-t536.md`
- `plan/87-t540-to-t545.md`
- `plan/88-t547-to-t549.md`
- `plan/89-t552-to-t557.md`
- `plan/90-t563-to-t567.md`
- `plan/91-t576-to-t568.md`
- `plan/92-t570-to-t574.md`
- `plan/93-t575-to-t573.md`
- `plan/94-t577-to-t581.md`
- `plan/95-t583-to-t586.md`
- `plan/96-t587.md`
- `plan/97-t588-to-t591.md`
- `plan/98-t592-to-t595.md`
- `plan/99-t596.md`
- `plan/100-t603-to-t605.md`
- `plan/101-t610-to-t609.md`
- `plan/102-t607-to-t612.md`
- `plan/103-t621-to-t622.md`
- `plan/104-t623-to-t626.md`
- `plan/106-t629-to-t632.md`
- `plan/108-t636-to-t643.md`
- `plan/110-t620-to-t650.md`
- `plan/111-t635-to-t640.md`
- `plan/112-t643-to-t649.md`
- `plan/113-t651-to-t652.md`
- `plan/115-t652-to-t641.md`
- `plan/116-t655-to-t656.md`
- `plan/117-t657-to-t659.md`
- `plan/118-t660-to-t662.md`
- `plan/119-t663-to-t664.md`
- `plan/121-t666-to-t669.md`
- `plan/122-t670.md`
- `plan/123-t671-to-t676.md`
- `plan/125-t679-to-t673.md`
- `plan/126-t674.md`
- `plan/127-t675-to-t683.md`
- `plan/128-t685.md`
- `plan/129-t689-to-t694.md`
- `plan/129-t689-to-t692.md`
- `plan/130-t693.md`
- `plan/131-t695-to-t697.md`
- `plan/132-t699.md`
- `plan/133-t700-to-t703.md`
- `plan/134-t704.md`
- `plan/135-t706-to-t710.md`
- `plan/136-t712-to-t707.md`
- `plan/137-t708-to-t709.md`
- `plan/139-t715.md`
- `plan/140-t686-to-t716.md`
- `plan/141-t718-to-t721.md`
- `plan/142-t719-to-t724.md`
- `plan/143-t723-to-t726.md`
- `plan/144-t731-to-t732.md`
- `plan/145-t733.md`
- `plan/146-t734-to-t736.md`
- `plan/147-t737.md`
- `plan/148-t741-to-t745.md`
- `plan/149-t746-to-t739.md`
- `plan/150-t747-to-t749.md`
- `plan/151-t738-to-t750.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T751 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T751 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T752 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T752 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T753 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T753 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

### T755 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T755 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>


### T664 repair r604 (lane-569 halved on four disk-floor refusals and ejected T664's 93e0d72ace, a change no gate judged)

- **Approach**: the red r604 names is no red of T664's change. Attempts 1 to 4 of batch lane-569 (2026-12-17 15:07Z to 15:20Z,
  `/diagram/.git/l7r-lane/attempts/lane-569-{1..4}.log`) were each `make land` refused before anything ran by the build cache's
  disk floor (`REFUSED: 2.7 GB free on the build cache's disk, below the 15.0 GB floor`, the guard's
  `scratch_sweep_hooks/disk.rs`), every `run` line `red []`. The runner read each refusal as a red placed on no change and halved
  the batch's 24 changes on it (`halve.rs`) to the first, T664's 93e0d72ace, ejected `red` as r604. The fix is the lane's: a new
  `runner/run/disk_floor.rs` reads the floor's refusal line in a landing's output as `gate_lock.rs` reads the gate lock's (464
  T88), and `runner/run/attempt.rs`'s `land` stops the runner with the batch open, nothing halved or ejected, its owed line naming
  the refusal and `make cache-clean` (a labeled choice: stop, not wait - the floor clears only by someone freeing space, where a
  gate lock clears when its holder ends). T664's own change is unchanged; it stands on staging and develop.
- **Red first**: `runner/run/tests/disk_floor.rs`'s `a_landing_the_disk_floor_refused_stops_the_runner_with_the_batch_open_and_halves_nothing`
  on the old `attempt.rs`: 0 passed, 1 failed (`step` returned `Ok(true)`: it halved past the refusal and landed), measured
  2026-12-17 (`make rust-test ONLY=runner::run::tests::disk_floor`); on the new code it passes.

### T664 Approach (repair r604, checklist part A)

1. **The goal, in the world.** A batch the disk floor refuses ejects no change: the session is told to free space and the batch
   resumes whole.
2. **The constraints.** The repair's one commit on staging's tip; the first tier's checks of the lane crate; the change's own
   behavior (T664, a measurement record) untouched.
3. **Where each comes from.** O: the lane's log for lane-569 (`run` lines n 1 to 4, `red []`, then `eject` r604 `why` `red`) and
   the attempt files. G: constitution XIV (a defect is a wrong outcome: an innocent change ejected).
4. **Do they describe the world here?** Yes: the four attempt files hold the floor's refusal as their first line, read 2026-12-17.
5. **The order.** Before T755 (the same reading at the snapshot prefix gate, the gate alone and the gate beside a review).
6. **The exits.** Green: the test passes and the lane crate's first tier is clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: one refusal, one reader, mirrored on `gate_lock.rs`.
8. **The budget.** One landing.
9. **Done, measured.** The red-first test passes on the new code.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: a refusal that judged no change read as a red, ejecting an innocent change (r604).

**Found and left?**
- The same misreading stands at the lane's other gates: `runner/run/snapshot/red.rs`'s prefix `gate`, `snapshot/alone.rs`
  (which files a `red` repair on it) and the gate beside a tier review (`snapshot/review.rs`). Not fixed here: each needs its own
  snapshot-world test, and lane-569's ejection went through `attempt.rs` alone. Filed as T755; lands before T739 (the lane crate's split, which moves these files).

**Performance work?** No.

**Decided by a measurement?** No: a defect fix, shown by its red-first test.

### T691 repair r606 (the correctness tier could not take origin/main f01d6c6a9a into staging 9d666a2ce7: T691's archiving on main beside staging's own)

- **Approach**: the merge of origin/main f01d6c6a9a into staging 9d666a2ce7 (base c084d42354) stopped in five files the
  lane's rules named and five more git left unmerged (477's `arbiter.jsonl`, `plan.md`, `tasks.md`, `tasks/13-t620-to-t623.md`,
  `tasks/24-t641-to-t658.md`) (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). The cause is T691's landing on main (a9fa32825a) archiving T691's sections and box under main's
  own part numbers (`plan-done/468-T691-T691.md`, `tasks-done/512-T691-T691.md`) while staging archived the same task, T664's
  and the rest at other numbers (`469-T691-T691.md`, `477-T630-T691.md`, ...) and rolled the open parts over (2686c8e531, 477
  T588) (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). Git's rename detection then paired the two archives' unlike names and renumbered about 40 of staging's parts (469 to
  468, 506 to 540, ...), so the merged tree held `### T691 repair r595` only under a new name (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). Each of main's changes since the
  base was checked to be on staging already, and every path was resolved to staging's side: T691, T620, T649, T651 and T652
  ticked and in staging's `tasks-done` parts; T715 and T741 filed in `tasks/30` and `tasks/32`, their stubs in `plan/139` and
  `plan/148`; `### T691 repair r595` and its Approach in `plan-done/477-T630-T691.md`; main's four arbiter records the first
  four of staging's later ones; main's ledger rows the first 11 of staging's 25; the audit's T691 line already in staging's
  longer text; `builders` staging's later setting (19:16:23Z over main's 13:36:16Z); `plan/141` staging's own part (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). The whole
  477 directory was restored to staging's tip, which undoes the renumbering (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). The merge's tree is staging's tip exactly, its
  second parent f01d6c6a9a.
- **Red first**: not run red: the red is the merge's stop, a conflict with no behavior change, and no test of the old code
  fails.

### T691 Approach (repair r606, checklist part A)

1. **The goal, in the world.** Staging holds origin/main f01d6c6a9a, so develop can move again, with nothing of either side
   lost and staging's archive parts at their own numbers.
2. **The constraints.** One merge commit on staging's tip; no history rewritten; no source changed, so no crate's checks are
   owed.
3. **Where each comes from.** O: `git diff` of the base against each side for every unmerged path, and `git grep` of each
   ticked or filed task's box and heading in staging's tree, read 2026-12-17. G: constitution XIII (nothing of a side lost).
4. **Do they describe the world here?** Yes: the staged tree's `git diff --cached HEAD` is empty after the resolution.
5. **The order.** Before any later take of main: the merge records f01d6c6a9a as taken.
6. **The exits.** Green: nothing unmerged and the tree staging's tip. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: every unmerged path read against the base.
8. **The budget.** One hand-in.
9. **Done, measured.** `git ls-files -u` empty; `git diff --cached HEAD` empty.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** The defect: the take of main stopped on archive parts both sides numbered on their own.

**Found and left?**
- The take-main merge runs git's rename detection over `specs/*/archive/`, where each side numbers its own parts: about 40 of
  staging's parts were renumbered in this merge (observed 2026-12-17, method: `git status` and `git diff` of the base against each side in the merged tree). Not fixed here: a change to the lane's merge rules, beyond a repair's merge.
  Filed as T757; lands before T456 (the archive-conflict measurement it bears on).

**Performance work?** No.

**Decided by a measurement?** No: a merge resolved by reading each side against the base.

### T757 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T757 Approach (checklist part A)

1. **The goal, in the world.** <the place as it should be>
2. **The constraints.** <the FRs, decisions and pages it holds to>
3. **Where each comes from.** <G: the GM's words; R: a page; O: a measurement>
4. **Do they describe the world here?** <how it was measured>
5. **The order.** <before and after what>
6. **The exits.** Green: <the measurement that lands it>. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** <none, or what the probes showed>
8. **The budget.** One landing.
9. **Done, measured.** <the measurement that says it is done>
10. **Before moving a constant.** <n/a, or the claim it moves>
11. **Before fitting things into room.** <n/a, or the room given first>
12. **Before any fix.** <what a reader of the map would see differently, or the finding or check it breaks; nothing: not a defect, restate the claim (constitution XIV)>

**Found and left?** <none - or a `- ` item each, with its visible effect or the research finding it breaks (an item with neither is not a defect and is not filed), fixed in this task by default and saying `fixed here`; a deferral says `Not fixed here: <why>. Filed as T<n>; lands before T<m>.`, both open tasks of tasks.md (`make task-add`); a fix of a class of defect (every writer, every form) carries `observed <YYYY-MM-DD>, method: <how every instance was found>` (451 T17, D15)>

**Performance work?** <no - or yes (a `[perf]` task, 451 FR-013: it makes the engine, the checks, the gate, the landings or the builders' loop faster, or measures where time goes: a measurement task counts, the GM 2026-11-20), and for an engine-speed task its answers to docs/process/performance-checklist.md below (`make task-add ... PERF=1` writes them)>

**Decided by a measurement?** <no - or what was decided (adopted, declined, or left for more data) and the entry that records it, in docs/process/process-decisions.md or docs/process/audits/<slug>.md, naming each results file the task saved under docs/records/measurements/ (the push refuses one no entry names; checklist question 7, 451 T320)>

