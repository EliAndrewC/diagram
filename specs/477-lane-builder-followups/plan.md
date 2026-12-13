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
- `plan/30-t392.md`
- `plan/31-t396.md`
- `plan/34-t403-to-t406.md`
- `plan/35-t407-to-t408.md`
- `plan/37-t411-to-t415.md`
- `plan/38-t416-to-t413.md`
- `plan/39-t423-to-t419.md`
- `plan/40-t420.md`
- `plan/41-t421-to-t425.md`
- `plan/42-t426.md`
- `plan/43-t427-to-t430.md`
- `plan/44-t431.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T435 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T435 Approach (checklist part A)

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

### T436 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T436 Approach (checklist part A)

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

### T439 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T439 Approach (checklist part A)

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

### T432 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T432 Approach (checklist part A)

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

### T433 (the correctness tier's runner stopped four times on 2026-12-12 - check-2432 21:58:02Z, check-2434 23:16:36Z, check-2435 23:49:32Z, check-2436 00:15:04Z - each `stop` `error: develop was moved by another writer (to <develop's own tip>) while snapshot ... was bisected`, and only a hand-in, a filing or the session's `make lane-start` started it again)

- **Approach**: three changes, each red first. WHY IT EXITED (read 2026-12-12 from `l7r-lane/lane.jsonl` lines 23114-23167 and the attempts `check-2435*.log`, `check-2436*.log`): not the hooks-changed red itself. Each red snapshot was bisected (`snapshot/red.rs`'s `bisect`) over the first-parent chain `develop..S`, and that chain was the CLONE's line, not `staging`'s: at 16:40:27 EST `make file-staged` fast-forwarded `staging` from 0c10605af6 to a17a813002, whose first-parent line ran through e95bfb4d15 "Merge branch 'refs/heads/staging' into HEAD" - the session's hand `git merge --no-edit staging` in the clone (what a stopped filing's words tell it to do), `staging` its SECOND parent (again at 0540f15f4d and e50c3a6a99). So check-2435's first prefixes (38589fb764 ... 43d28dd3ca) lacked `develop`'s own code (485 T03's 2e7689718c, 477 T417, T386 ...: `git log 43d28dd3ca..f72661c9d1`), `fast_track::promote` refused to move `develop` to the green prefix 4 (its merge with `develop`'s tip adds non-spec paths), and the bisection returned that refusal as an error with `stands` `develop`'s unmoved tip f72661c9d1 - "moved by another writer (to f72661c9d1)", the very commit the snapshot line names as `develop` - so `snapshot::step` failed and `runner::check::work` wrote `stop` `error:` and exited. WHO RESTARTED IT: `revive.rs` (470 T39) restarts only a KILLED runner (no `stop` line); an error stop has one, so nothing automatic did - 23:49:56Z was the session's `make lane-start` (its PreToolUse 23:49:53Z, 13 s after the `frozen` owed line, observed 2026-12-12, method: the session's PreToolUse lines in `l7r-events/483-process-ident-format.jsonl` against `lane.jsonl`), and pid 1266899 at 00:21:49Z was the session's `make file-staged` of the tool-registry row (00:21:42-00:21:49Z), whose `on_hand_in_check_tier` starts the tier as a hand-in does (468 T184). THE 30+ MINUTES: the runner was dead from 00:15:04Z (6.75 min before that filing), and the `frozen` line that woke the session counts from the last SNAPSHOT (23:51:13Z), so it came only at 00:21:15Z (observed 2026-12-12, method: `lane.jsonl` lines 23158-23167). THE CHANGES: (1) `land`'s `file_staged.rs` `brought`: a clone HEAD holding `staging`'s tip only off its first-parent line (`on_first_parent_line`: `rev-list --first-parent --parents HEAD ^tip`, its last commit's first parent the tip) is filed by a merge of its own - the clone's tree, the tip its FIRST parent - never fast-forwarded; a HEAD whose first-parent line holds the tip is a fast-forward as before; the stop's words name that merge, not "(a fast-forward)". Test `by_ref.rs`'s `a_clone_holding_staging_off_its_first_parent_line_is_filed_by_a_merge_keeping_staging_first`: OLD CODE 1 failed of 4 run (`staging^1` the clone's commit, the reply "(a fast-forward)"); new, 92 of 92 `file_staged` tests pass (measured 2026-12-12 (`make rust-test ONLY=`, its kept output)). (2) `lane`'s `runner/check/revive.rs` `errored`: a tier runner whose last line is a `stop` `error: ...` is restarted as a kill is, past `ERROR_WAIT_S` (120 s, GUESS, `PROCESS: GUESS`), its `restart` line keyed `errored` and naming the error; a restart never runs the same red snapshot again (`step`'s `ran_red`), so it waits for `staging` to move. Test `a_tier_stopped_on_an_error_is_restarted_past_its_wait_and_says_the_error`: OLD CODE 1 failed of 9 (`look` returned nothing). (3) `lane`'s `snapshot/red.rs`: a refusal where `develop` stands where the bisection left it says so - the prefix lacks its code, staging's first-parent line does not run through develop - not "moved by another writer". Test `edges.rs`'s `a_chain_whose_first_parent_line_lacks_develop_is_said_so_not_as_another_writer` builds 2026-12-12's shape; OLD CODE failed with the production words exactly ("develop was moved by another writer (to e6ada10866)", its own develop).

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T433 Approach (checklist part A)

1. **The goal, in the world.** The correctness tier keeps promoting `staging` to `develop` after a red: a filing never puts the clone's line on `staging`'s first-parent line, a bisection's refusal says what it is, and a runner ended by its step's error is started again without the session.
2. **The constraints.** 461 T135's tier loop (`snapshot.rs`'s module doc: the chain is first-parent `develop..S`); 470 T39's revive (a kill restarted by the lane's runner); 477 T355's by-ref filing (the clone never moved); 468 T192/T195's `promote`.
3. **Where each comes from.** O: `l7r-lane/lane.jsonl` lines 23114-23167, the four `stop` lines (observed 2026-12-12, method: `grep '"event":"stop"'` over it); O: `git reflog staging` (16:40:27 EST: 0c10605af6 -> a17a813002); O: `git merge-base --is-ancestor f72661c9d1 <prefix>` false for chain commits 1-5 checked; O: the session's PreToolUse lines in `l7r-events/483-process-ident-format.jsonl` at 23:49:53Z and 00:21:42Z.
4. **Do they describe the world here?** Each change's test builds the production shape in a scratch repository and failed on the old code (counts above).
5. **The order.** After 477 T355 (by-ref filing) and 470 T39; nothing waits on it.
6. **The exits.** Green: the new tests and both crates' `make builder-checks`. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none
8. **The budget.** One landing.
9. **Done, measured.** `make builder-checks CRATE="rust/gate/crates/land rust/gate/crates/lane"` clean: land 741 passed, lane 1,077 passed (2026-12-12).
10. **Before moving a constant.** n/a - `ERROR_WAIT_S` is new, a GUESS.
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: `develop` stood still 30+ minutes four times (staging 19-20 commits ahead, main unmoved 2 h), and the runner's stop line named a writer that did not exist (observed 2026-12-12, method: `lane.jsonl`'s `owed` `frozen` and `heartbeat` lines).

**Found and left?** none - a chain whose first-parent line lacks `develop` (a shape no filing makes after this task) still cannot be bisected: the step's error now says so, and the restarted runner waits for `staging` to move rather than running the same snapshot again.

**Performance work?** no

**Decided by a measurement?** no

### T434 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T434 Approach (checklist part A)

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

