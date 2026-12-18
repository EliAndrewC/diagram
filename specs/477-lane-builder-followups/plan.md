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

<!-- plan-archive: T733 to T753 moved to plan-done.md, 2026-12-18 (feature 375 FR-044) -->
### T728 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T728 Approach (checklist part A)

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

### T729 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T729 Approach (checklist part A)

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

### T656 (the GM 2026-12-16 ~18:4xZ: paperwork dispatches committed in the coordinator's tree, so the session waited on it - a git lock collision and commits lost to a tree move that day)

- **Approach**: a make target makes one cache-less worktree per paperwork dispatch, the filing door admits it, the gate's launcher runs the coordinator's build there, and the dispatch briefs name it.
  - `rust/gate/crates/task/src/paperwork_tree.rs` (new): `make paperwork-tree FOR=<dispatch>` - `git worktree add --detach .worktrees/paperwork-<dispatch> <staging's tip>`, the mark `l7r-paperwork` (`{"dispatch", "since"}`) in its own git directory, its path printed; refused outside the develop branch layout, with no `staging`, for a name not one path segment, or where it stands. `make paperwork-tree-drop FOR=` removes it, refused while it holds an uncommitted path, a commit `staging` lacks by content (`lacked`) or a held filing's kept ref, `REASON="<two words or more>"` past it. `make paperwork-trees` lists the marks. No pool registry entry, no pre-warm.
  - `rust/gate/crates/land/src/land/file_staged.rs`'s `ground`: a linked tree carrying the mark files by `make file-staged` and `COMMITTED=1` as the coordinator's tree does (by-ref filing, the tree moved onto the tip it filed); a hand tree under `.worktrees/` with no mark is still refused. Red first: the new case failed on the old code with "is a linked tree, not the clone" (1 of 2 failed, measured 2026-12-17 (`make rust-test ONLY=`); the unmarked case passed both before and after).
  - `scripts/gates/l7r-gate.sh`: in a marked tree `l7r-gate` and `l7r-rust` are the coordinator's tree's own build (`<targets>/coordinator/tool/`), run with `L7R_GATE_STALE_OK` and never built there; with no such build the tree's own make builds as before. `tests/hooks/test-l7r-gate.7.sh` pins all four cases (4 of 4 ok, measured 2026-12-17 (its run in this tree)).
  - `.claude/agents/spec-cycle.md` and `verdict-apply.md`: `TREE=` may be a paperwork tree; in one, the dispatch files its commits by `make file-staged COMMITTED=1` before its reply, so the session can drop the tree.
  - The worktree guards, read for a tree at `.worktrees/paperwork-*`: `builder_pool_hooks` refuses only a HAND `git worktree add` under `.worktrees/` (the target's is inside the binary) and a removal of a registry tree (this one is in no registry); `clone_sync_hooks`' `routed` has no opinion on it (neither the coordinator's tree nor a `.clones/` tree); `main_tree_hooks` judges the mirror's own files, not `.worktrees/`. So each admits it as built, with no edit.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| paperwork tree, filing door, launcher | n/a (tooling) | n/a | none | n/a |

### T656 Approach (checklist part A)

1. **The goal, in the world.** The coordinating session's own tree is never shared with a paperwork dispatch: each spec-cycle, spec-amend, verdict-apply or close-out dispatch commits and files from its own tree, so the session's filings, the GM's words and reviewer notes never wait on it.
2. **The constraints.** The task line: a make target, a cache-less worktree off `staging`'s tip for one dispatch ("no cargo target, seconds to make"), the brief names it, it commits and files with `make file-staged` from there, removed when it reports, the worktree guards admit it, the waits measured before and after. `COORDINATOR_ONLY_ORCHESTRATES.filings_own_files` (the filing door's own rule).
3. **Where each comes from.** G: the GM 2026-12-16 (the task line's quotation). O: the guard and launcher reads above (2026-12-17, by reading the code).
4. **Do they describe the world here?** Yes: the filing's refusal of every linked tree but the registry's coordinator (`ground`) was the one place that kept a dispatch in the coordinator's tree; the launcher names a tree's build cache by its directory, so a new tree would build `l7r-gate` cold (minutes) without the launcher's change.
5. **The order.** After 477 T355 and T591 (the by-ref filing and the replay, which already never move a tree under a committing agent) - nothing waits on this.
6. **The exits.** Green: the tests below. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** `paperwork_tree/tests.rs` (6 tests, observed 2026-12-17, method: the file's `#[test]`s counted: made at `staging`'s tip and marked, listed, one tree a dispatch, the drop's three refusals and its reason, the refusals, a git failure said), `file_staged/tests/paperwork.rs` (2 tests), `test-l7r-gate.7.sh` (4 cases), observed 2026-12-17, method: counted in the files; `make builder-checks` green on task, land and the gate binary (636, 860, 17 tests, measured 2026-12-17 (the run's log)).
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** Without it a spec-cycle's commits and the session's filings share one tree and one index lock (the 2026-12-16 collision and lost commits).

**Found and left?**
- The coordinator guard's spec refusal still names `TREE=<the coordinator's tree>` for the spec-cycle dispatch, and the main session's spec, code and other-writes rules do not reach a paperwork tree (a main-session Edit there matches no rule). Not fixed here: a guard's message change owes its message-check and a rule change its own red-first, beyond this task's filing door and tree. Filed as T728; lands before T729 is measured (the measurement reads the dispatches routed to the trees).
- The measurement the task line names - the session's waits for its tree before and after - needs paperwork trees in use first, with the make time of one tree and whether the drop after each report wants a hook. Not fixed here: there is no "after" until the trees are used. Filed as T729; lands before T728.

**Performance work?** no

**Decided by a measurement?** no

