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
- `plan/146-t734-to-t736.md`
- `plan/147-t737.md`
- `plan/148-t741-to-t745.md`
- `plan/149-t746-to-t739.md`
- `plan/150-t747-to-t749.md`
- `plan/151-t738-to-t750.md`
- `plan/154-t757.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T756 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T756 Approach (checklist part A)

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

### T758 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T758 Approach (checklist part A)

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

<!-- plan-archive: T733 to T733 moved to plan-done.md, 2026-12-18 (feature 375 FR-044) -->

### T750 repair r609 (snapshot check-3067 red: T750 and T751 crossed on `lane_hold::Hold`)

1. **The goal, in the world.** T750's deliberate stop on `develop` beside 477 T751, every crate it changed compiling and its tests green.
2. **The constraints.** T750's own section, unchanged in what it decides; T751's `wind_down` field of `l7r_shared::lane_hold::Hold`; the lane's `log::read`, which now returns `Arc<Rows>`.
3. **Where each comes from.** O: the gate's output `/diagram/.git/l7r-lane/attempts/check-3067.log` (2026-12-17).
4. **Do they describe the world here?** Yes: the red-first is the gate's own run of the old code - `l7r_gate_lane`'s tests failed to compile with 4 errors (2 `missing field wind_down`, 2 `Vec<Value>` collected from `&Value`), `l7r_guard`'s with 1 (`missing field wind_down`) and 3 unused-import warnings, `l7r_shared`'s with 1 (`missing field wind_down`).
5. **The order.** After 477 T751 (on `develop` at ae9eb07e10).
6. **The exits.** Green: the first tier clean over the crates it names. Red: what failed recorded.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/lane rust/guard rust/guard/shared"` clean, its tests, the crates built on them and their cover green, and `make guard-messages SUITE=pool-idle-hooks` clean (both run 2026-12-17).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** Test fixtures and imports only, no behavior:
    - **D1. T750's test holds (`wake/promotion/tests.rs`, `wake/tests/heartbeat.rs`, `deliberate/tests.rs`, `pool_idle_hooks/tests/deliberate.rs`) are written `wind_down: false`.** Why: a hand hold, the case each test reads; a wound-down hold is T751's, and T750's reading of a hold does not depend on it (`deliberate.rs` reads the hold's time and reason alone).
    - **D2. The two log reads collect by `.iter()...cloned()`.** Why: `log::read` returns the shared `Arc<Rows>` since T750 was built.
    - **D3. `pool_idle_hooks.rs`'s three imports T750's move to `lane.rs` left unused (`LazyLock`, `Value`, `enough`) are dropped.** Why: the batch's lint would refuse them; one pass mends them (`fix.md`'s correctness-tier repair).

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T753 repair r613 (the batch gate lane-572 refused: LEAK_AGE has no audit entry)

- **Approach**: the batch gate of lane-572 refused before anything ran (`/diagram/.git/l7r-lane/attempts/lane-572-1.log`):
  `push-checks: sync-with-main: ... audit-register: REFUSED - this delta adds a numeric constant LEAK_AGE
  (rust/guard/src/guards/stall_watchdog_hooks/pass/leaked.rs) that no entry under docs/process/audits/ names in a covers:
  line`. T753's hand-in carried the new GUESS knob with no register entry (the builder's first tier runs the register's delta
  check only on `BUILDER_AUDIT_REGISTER=1`, so it reached the landing). The fix adds `covers: LEAK_AGE` to the entry that holds
  the stall watchdog's other bounds, `docs/process/audits/session-idle-and-stall-waits.md` (STALL_SECS, LIVE_SECS, GONE_S and
  the rest), its measurement line naming LEAK_AGE 21,600 as a GUESS with the figures the constant's own comment gives (past a
  Bash background run's 2 h cap and a gate run's 1,300 s; the leaks found 20 h and 3 d 18 h old, observed 2026-12-17, method: the coordinating session's `ps` as T753's task line records), and its file list naming
  `pass/leaked.rs`. No code changes: the entry's falsifier and threshold (a false name, or a stall found by hand that the bound
  missed) fit a naming bound as they fit STALL_SECS. Red-first: `l7r-gate check audit-register --range origin/main HEAD` on
  staging's tip (ef28166ad2) refused LEAK_AGE, exit 1, measured 2026-12-18; `l7r-gate check audit-register --delta` over the
  tree with the entry: 174 entries well formed, the delta's 4 mechanisms each named, exit 0.

**Found and left?** none.

**Performance work?** no.

**Decided by a measurement?** no.

### T753 Approach (checklist part A, repair r613)

1. **The goal, in the world.** The batch that carries T753 lands: its new knob `LEAK_AGE` is named by the audit register, as
   every numeric constant a delta adds must be (451 T259).
2. **The constraints.** The gate's refusal names the fix itself: a `covers:` line in an entry under `docs/process/audits/`,
   or `AUDIT_ENTRY_OK`; an entry, not the escape, since the constant is a real bound with a falsifier.
3. **Where each comes from.** G/O: the gate's log `/diagram/.git/l7r-lane/attempts/lane-572-1.log`, its one refusal, read
   2026-12-18.
4. **Do they describe the world here?** Yes: on staging's tip ef28166ad2 `l7r-gate check audit-register --range origin/main
   HEAD` refused `LEAK_AGE` alone, exit 1, measured 2026-12-18 (that command).
5. **The order.** None.
6. **The exits.** Green: the register's delta check exit 0 over the tree. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** n/a: one refusal, its file named by the gate.
8. **The budget.** One landing.
9. **Done, measured.** `l7r-gate check audit-register --delta` over the tree: 174 entries well formed, the delta's 4
   mechanisms each named, exit 0, measured 2026-12-18 (that command).
10. **Before moving a constant.** n/a: `LEAK_AGE` keeps its value, only registered.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Not the map: a landing held.
