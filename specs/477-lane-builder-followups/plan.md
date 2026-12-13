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
- `plan/41-t421-to-t425.md`
- `plan/46-t434.md`
- `plan/47-t435-to-t440.md`
- `plan/48-t438-to-t443.md`
- `plan/49-t445-to-t447.md`
- `plan/50-t450-to-t451.md`
- `plan/51-t453-to-t442.md`
- `plan/52-t455.md`
- `plan/53-t456-to-t459.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T460 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T460 Approach (checklist part A)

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

### T461 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T461 Approach (checklist part A)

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

### T462 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T462 Approach (checklist part A)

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

### T463 (477 T423 rolls a crate's row index only at the hand-in, so one the session grows past the bar and files through `make file-staged` is held by the filing's md-size (477 T411) until a hand-in touching the crate rolls it; the task line, 2026-12-13)

- **Approach**: `make file-staged` rolls a crate's row index by the hand-in's own step, `hand_in/plan/guides.rs`'s `roll` (477 T423), as it rolls request.md, plan.md and tasks.md. The change is in `rust/gate/crates/land/src/land/file_staged/rolled.rs`. In the filing's own commit, `rolled` rolls each crate whose `CLAUDE.md` or `guide/` part the commit takes, and stages what it wrote. In `carried`, a crate index a commit of the clone carried is rolled in a commit of its own on HEAD. One with an uncommitted edit is left, and md-size refuses it past the bar. `hand_in.rs`'s `plan` and `plan.rs`'s `guides` are opened to `crate::land`, so both doors call the same step. Red-first, observed 2026-12-13, method: `make rust-test ONLY=land::file_staged::tests::guides` on the old code: 2 of 2 failed, each refused by md-size at 23,985 bytes.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| a crate index rolled at the filing | `file_staged/tests/guides.rs`: the cases red on the old code (2 of 2 failed, observed 2026-12-13, method: make rust-test ONLY=land::file_staged::tests::guides) | - | - | md-size's refusal at the filing, as before |

### T463 Approach (checklist part A)

1. **The goal, in the world.** A crate index the session grows past the bar reaches `staging` rolled by topic, with no hand split and no md-size refusal.
2. **The constraints.** The task line. 477 T423's roll by topic. 477 T411: a carried roll is a commit of its own, and a file under an uncommitted edit stays the session's.
3. **Where each comes from.** G: the task line. O: the red-first run above.
4. **Do they describe the world here?** Yes: the fixture's index of 24 rows at 23,985 bytes was refused by the filing's md-size on the old code, measured 2026-12-13 (make rust-test ONLY=land::file_staged::tests::guides on the old code).
5. **The order.** After 477 T423, whose step it calls, and 477 T411, whose doors it joins.
6. **The exits.** Green: both cases pass, and the land crate is whole. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None: the hand-in's step called from the filing's commit and its carried roll.
8. **The budget.** One landing.
9. **Done, measured.** 2 of 2 cases green and the land crate's 770 tests pass, observed 2026-12-13, method: make builder-checks CRATE=rust/gate/crates/land.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A filing refused for a crate index, then rolled by hand or by a later hand-in.

Decisions:
- **D1**: the filing rolls any crate index it commits or carries, within the bar or not, as the hand-in does (477 T423's `guides_rolled`). Why: one rule at both places, so a row written in the index for a topic a part claims moves there whichever door takes it.
- **D2**: a carried crate index with an uncommitted edit, on its `CLAUDE.md` or under `guide/`, is left as it stands, and is not refused by the filing itself. Why: md-size already judges the filing after the roll-overs (477 T411's `md_size.rs`). It refuses one past the bar and names the file (pinned), so a second refusal would only say the same thing again.
- **D3**: the carried roll's commit subject is `<crate>: CLAUDE.md rolled over by topic at the md-size bar (make file-staged, 477 T463)`. Why: the crate has no feature to prefix, as `carried`'s spec files do.

**Found and left?** none.
**Performance work?** no.

**Decided by a measurement?** no.
