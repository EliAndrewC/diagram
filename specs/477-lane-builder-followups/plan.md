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
- `plan/91-t568-to-t569.md`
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
- `plan/105-t627-to-t628.md`
- `plan/106-t629-to-t632.md`
- `plan/107-t633.md`
- `plan/108-t636-to-t643.md`
- `plan/109-t644-to-t646.md`
- `plan/110-t620-to-t650.md`
- `plan/111-t635-to-t640.md`
- `plan/112-t643-to-t649.md`
- `plan/113-t651-to-t652.md`
- `plan/115-t652-to-t641.md`
- `plan/116-t655-to-t656.md`
- `plan/117-t657-to-t659.md`
- `plan/118-t660-to-t662.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

<!-- plan-archive: T653 to T653 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->
<!-- plan-archive: T626 to T626 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->

### T663 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T663 Approach (checklist part A)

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

<!-- plan-archive: T653 to T653 moved to plan-done.md, 2026-12-16 (feature 375 FR-044) -->
### T661 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T661 Approach (checklist part A)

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

### T664 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T664 Approach (checklist part A)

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


### T655 repair r586 (batch ended-lane-557's fix-up e40abb1179, not carried: its carry onto staging stopped in conflict on plan.md, plan/113-t651-to-t643.md and plan/115-t652-to-t641.md)

- **Approach**: the fix-up e40abb1179 (r585, made against develop 14010fc409) removes 477's re-laid stubs, keeping each first
  copy: its side keeps `plan/113-t651-to-t643.md` as T651's and T652's one part and drops part 114 and the later copies.
  Staging holds that end by another route but for one loss: T653 repair r582 (e8659bc4f1) kept part 113 as
  `plan/113-t651-to-t652.md`, T652's only stub, and then T655's hand-in (5ff15bc9a3) deleted T652's two sections from that
  part while archiving T655 (28 lines, observed 2026-12-16, method: `git show 5ff15bc9a3 --stat`), leaving open T652 with no plan section. Resolved:
  plan.md and part 115 take staging's side (git had already resolved them to it); `plan/113-t651-to-t643.md`, which plan.md
  does not list, is removed; T652's stub is laid back into `plan/113-t651-to-t652.md` as it stood before 5ff15bc9a3 (byte-equal
  to the fix-up's part 113 but for its last blank line).
- Red first (old state, staging's tip c9eda2cba6): `git grep '^### T652 '` over 477 found T652 in no file, and with the carry
  applied T652 stood only in the unlisted `plan/113-t651-to-t643.md` while T651 stood twice (grep over plan.md and its parts,
  2026-12-16). New state: every open task of tasks.md stands under `### T<n> (` exactly once (the same grep, 2026-12-16);
  T665, filed by T658 (c9eda2cba6), never had a stub (`git log -S'### T665'` empty), so its template stub is laid here too.
- Decisions:
  - Neither side was taken whole: the fix-up's would keep an unlisted part, staging's would leave T652 with no section.
  - T652's stub restored from 5ff15bc9a3's parent rather than the fix-up's file, so the part keeps its listed name.
  - T665's template stub laid in plan.md beside T664's: an open task with no section is the harm this repair mends, found by its own grep.
- Found and left: T655's hand-in dropping an open task's section while archiving another. Not fixed here: its cause (the
  builder or the archive tool) is not yet found and is outside the carry. Filed as T666; lands before none (no task waits on it).

### T655 Approach (repair r586, checklist part A)

1. **The goal, in the world.** 477's open plan lays each open task's section once, in a part plan.md names.
2. **The constraints.** spec-lint check 9 (477 T479: a plan section laid twice); plan.md's part list naming every part (477 T238).
3. **Where each comes from.** O: the carry's conflict (the REPAIR line) and the grep counts above.
4. **Do they describe the world here?** Yes: staging's tip holds no T652 section (git grep), the fix-up's side an unlisted part.
5. **The order.** Carries batch ended-lane-557's fix-up; nothing waits on it.
6. **The exits.** Green: one copy of each open section and spec-lint clean. Red: recorded, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One hand-in.
9. **Done, measured.** The grep counts and spec-lint above.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** An open task with no plan section, which its builder's plan review cannot read; nothing on a map.

**Performance work?** no.

**Decided by a measurement?** no.

### T665 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T665 Approach (checklist part A)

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

### T666 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T666 Approach (checklist part A)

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

