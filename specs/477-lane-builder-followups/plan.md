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
- `plan/22-t370-to-t372.md`
- `plan/24-t374-to-t378.md`
- `plan/25-t379.md`
- `plan/26-t380-to-t383.md`
- `plan/27-t384.md`
- `plan/28-t386-to-t388.md`
- `plan/29-t390-to-t391.md`
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/32-t397.md`
- `plan/33-t401-to-t402.md`
- `plan/34-t403-to-t406.md`
- `plan/35-t407-to-t408.md`
- `plan/36-t409-to-t412.md`
- `plan/37-t411-to-t415.md`
- `plan/38-t416-to-t413.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T418 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T418 Approach (checklist part A)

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

### T417 (the GM 2026-12-12: "instead of X build slots, it will say Y / X builders active")

- **Approach**: the status line's head, `segment.rs`'s `slots`, now takes the builders active beside the count and reads `<Y> / <X> builders active`. X is unchanged: `l7r_shared::builder_queue::builders`, the recorded count lowered to the living sampler's step. Y is the new `segment/active.rs`'s `count`. It takes the trees of the pool's registry (`builder_pool::read`, which leaves out the reserved trees of the lane, the correctness tier, the coordinator and the tools' roles) that a task holds, a repair's tree the lane's runner briefed among them. Of those it counts the trees whose holder is live: one of the tree's tasks wrote a line of the event log (`<git common dir>/l7r-events/<feature>.jsonl`) within `LIVE_S`. Every tool call of a builder, the session's and the runner's headless ones alike, writes such a line naming its `task`. A session builder's line is looked for in its own feature's file (`<feature>` or `<feature>-<name>`), and a repair's (`main`, `r<n>`) in any file, since its brief may file it under any feature. A tree still held by a builder that died, or by a stopped session, goes out of Y once its last line is older than `LIVE_S`. `LIVE_S` is 900 s, a GUESS knob: past the 600 s a builder's longest foreground call runs without a line. It stays cheap for the refresh, which runs every 10 s (observed 2026-12-12, method: `kept.rs`'s row in the crate's CLAUDE.md), since only the event files modified within `LIVE_S` are opened, and only their last `TAIL` bytes are read. `TAIL` is 4 MiB, a GUESS knob. The busiest feature file grew by 98,240 bytes in 15 minutes with five builders at work, measured 2026-12-12 (the bytes of `477-lane-builder-followups.jsonl`'s lines stamped 19:56Z to 20:11Z). The module's doc comment and its example, and `scripts/statusline-segment`'s example, now read the new head, and 470 T150's and T155's history is kept in the doc comment. Red-first: the old code failed 27 of 42 `segment::` tests and passed 15, observed 2026-12-12, method: `make rust-test CRATE=rust/gate/crates/lane ONLY="segment::"`. All but 2 of the 27 fail through the shared `segment` helper, which now takes off any `... builders active` head. `tests/active.rs` pins liveness. A held tree whose task wrote a line just before counts, and none counts with no tree held. These count for nothing: a line in another feature's file, a line with no task, a torn line, a file not ending `.jsonl`, a line older than `LIVE_S`, and a file last modified before the window. A repair's line counts from any file. A recent line read only past `TAIL` is dropped with the cut first line, and the same line read at the end counts. `tests/slots.rs` pins the head: two held trees read 0 while silent and 2 once each holder wrote a line. It pins X over the record and the sampler as before, and the wording `0 / 0`, `1 / 1`, `2 / 3 builders active`. After the change, 46 of 46 `segment::` tests passed and the crate's whole suite passed 1,066, observed 2026-12-12, method: `make builder-checks CRATE=rust/gate/crates/lane`.
- **Decisions**: "builders" stays plural at any count (`1 / 1 builders active`). It is the GM's own form, and the word counts X, not Y. Liveness is read from the event log, not from `make builder-status`'s reading of the session's transcript. The status line's refresh is started in a tree with no session named, so it cannot find that transcript. The event log is the one file every builder, the session's and the runner's, writes at each step under its task. A builder blocked on a single call longer than `LIVE_S` would read as inactive until its next line. No such call exists: the guard holds a builder's checks to 600,000 ms in the foreground, observed 2026-12-12, method: `common.md`'s FOREGROUND rule. Y may stand above X after the count is lowered, because a step down stops no builder (470 T66).

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T417 Approach (checklist part A)

1. **The goal, in the world.** The GM sees at a glance how many builders work now against how many the system allows.
2. **The constraints.** The redraw stays cheap: files only, no `ps`, no transcript, each read bounded. X reads as before. The rest of the line is unchanged.
3. **Where each comes from.** G: the GM's words of 2026-12-12 in 477's request and the task line's ask for the trees held by a live builder, the runner's repairs included. O: the registry's held trees, which the handout counts, and the event log's lines, which every builder writes.
4. **Do they describe the world here?** Yes. The registry is the pool's one record of holds. A live builder's tool calls carry its task in the event log, observed 2026-12-12, method: this builder's own `PreToolUse` lines filed `"task":"T417"` in `477-lane-builder-followups.jsonl`. Repairs' lines are filed under 6 features' files, measured 2026-12-12 (a grep for `r<n>` tasks over `l7r-events/`).
5. **The order.** None: one crate's module and one script comment.
6. **The exits.** Green: the head reads `Y / X builders active`, Y the held trees with a live holder. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The `segment::` tests went from 27 failed to all 46 passed, observed 2026-12-12, method: `make rust-test ONLY="segment::"`.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
