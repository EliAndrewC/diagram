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
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T337 (after 477 T327 the dependents' test step still ran 355 of land's tests and 559 of lane's on 477 T311's one-line plan change: a passed name was met by any word of any `use` naming its crate, and by any module word of that crate in a path)

- **Approach**: a name passed from a crate to one built on it is met there only as the compiler could reach it, read in `rust/gate/crates/rustc/src/rustc/kept/reach/scope.rs` (`called_outside`) and `reach.rs`. A bare call meets it only through a `use` of the caller's own module (by its name, an `as` or a glob, followed through the crate's own modules) whose path leaves the crate through a word the crate it builds on is named by. A path call meets it through a module that a `use` brings in from that crate (`use plan as p;` then `p::x(`), or through a path whose word before the name is one of the passed function's own words: a segment of its module path, or its crate's package or directory name (`named_by`). A changed item keeps the old rule (any `use` or path word naming the crate). A method call is unchanged. The trace (a temporary `T337_TRACE` print of each crate's passed names and the functions first meeting them, removed) showed two leaks on the live case. First, `imported` was one set per crate of every word of any `use` naming an upstream crate. So any bare `cli(`, including each function's own signature line `fn cli(`, met `plan`'s or `task`'s `cli`: land's `backup::cli`, `keep::cli`, `take_main::cli` and 36 test functions were seeds, observed 2026-12-09, method: the trace's seed lines counted. Second, `task_add::cli(`, `builder_tree::cli(`, `cohort::cli(` and `claims::cli(` met a passed `cli` that lives in another module. Red-first: the new test `rustc::tests::reach::a_passed_name_is_met_by_a_bare_call_only_through_its_module_s_own_import` failed on the old code, 1 of 12 failed, 11 passed. It reached `tests::its_own_gate` (land's own `tick_gate`) and `outer::tests::t_sided` (`plan::side::tick_gate(`, not the changed root `tick_gate`), and it missed `outer::tests::t_aliased` (`use plan::tick_gate as gate;` then `gate(3)`), a test that should have run (observed 2026-12-09, method: `make rust-test CRATE=rust/gate/crates/rustc ONLY="rustc::tests::reach"` with HEAD's `reach.rs` and `scope.rs` put back). On the new code 12 of 12 pass.
- Live case (the land fixtures put back to their state before 477 T320 and a one-line edit in `plan`'s `tick_held`, T327's own patch). Old code to new, tests reached: gate 15 to 12, arbiter 30 to 0, checks 1 to 0, land 355 to 162, lane 559 to 500, task 42 to 42. Both of land's reds were still caught: `land::tests::a_landing_reads_its_own_escapes_and_logs_to_the_census` and `land::tests::mixed::a_tick_refused_in_one_feature_puts_every_feature_s_ticks_back` (160 passed, 2 failed). Observed 2026-12-09, method: the step's own `N test(s) reach the change` lines and the kept red output. Every dropped test was a false reach. Arbiter's 30 came from `crate::cohort::cli(` and `crate::claims::cli(`, and cohort and claims reach nothing. Gate's three `layout::tests` and checks' one `dispute` test came only through arbiter's `cli` (the lists diffed, and arbiter's `cli` calls read).
- The step alone, warm, back to back (`/usr/bin/time` and `uptime` around `scripts/gates/l7r-gate.sh rust test --dependents --crate rust/gate/crates/plan`, 2026-12-09, both tool binaries built first): new code 112.9 s at load 48 to 53 (19:11:32 to 19:13:25 local), measured 2026-12-09 (the same method); old code 260.3 s at load 38 to 40 (19:13:50 to 19:18:10), measured 2026-12-09 (the same method). The first new-code run, the dependents' test binaries cold after the live edit, took 727.4 s at load 57 to 109, mostly build-slot waits, measured 2026-12-09 (the same method, its log's waiting lines).
- Decisions:
  - **T337-D1** a passed function's own words are its module path's segments and its crate's names (label: the algorithmically easier route, words matched and not resolved). A re-export into a module outside its own path, called as `other::x(`, is missed; as `tick::x(` or `<crate>::x(` it is met. This is named in `reach.rs`'s header beside the other misses. The landing's gate still runs every crate whole.
  - **T337-D2** a glob `use` leaving the crate (`use plan::*;`) makes every bare call of its module meet a passed name of that name (errs toward running more): what a glob brings in is not read.
  - **T337-D3** narrowing stops here. Lane's remaining 500 and land's 162 are static call paths from real seeds (`snapshot::direct::tick_one` calling `l7r_gate_task::tick::tick`, `Land::tick`, `plan::cli`). A sampled chain: `runner::run::tests::...` <- `runner::run::step` <- `form` <- `other_route::tick` <- `snapshot::direct::tick_held_by` <- ... <- `tick_one`. Narrowing them would need which branch a test's run takes, which no line reader tells. With method calls left out (a temporary switch, removed), land fell to 40 and lane stayed at 500, and that cut drops `fx.land.tick(`, the route of land's two reds. So method calls stay.
  - **T337-D4** no new setting (no knob, no environment variable), so no `PROCESS:` citation is owed.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| `test --dependents` | pinned by `rustc::tests::reach` (12 tests, 1 new, observed 2026-12-09, method: `make rust-test ONLY=`) and the live case's two land reds | this block | none | every dependent's whole suite, on a line no rule names |

### T337 Approach (checklist part A)

1. **The goal, in the world.** A builder's dependents' test step runs the tests that can reach its change, so `make builder-checks` on a widely used crate costs less time and still catches what 477 T311 broke.
2. **The constraints.** 477 T326 and T327 (the step, its live case and its rules); 451 T435 (a filtered run is no crate's green); the two tiers (`docs/process/process-decisions.md`): the builder tier stays cheap, the landing runs every crate whole.
3. **Where each comes from.** R: T337's task line and the brief's notes; R: 477 T327's report and section; O: the live case's runs and traces (2026-12-09).
4. **Do they describe the world here?** Yes: on the old code the live case reproduced T327's counts within a few tests (land 355 against 353, task 42 against 40, lane 559 the same), measured 2026-12-09 by the step's own lines.
5. **The order.** After 477 T327 (on the base); before no open task.
6. **The exits.** Green: the live case's counts down with land's two reds still caught, and `make builder-checks CRATE=rust/gate/crates/rustc` clean. Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** The first trace named the crate-wide `imported` set; after its fix the second named the module word of a path (`task_add::cli(`); after that fix the third showed only real seeds. A last probe (method calls off) moved lane not at all (D3).
8. **The budget.** One landing.
9. **Done, measured.** The live case: land 162 (both reds caught), lane 500, arbiter 0, the step 112.9 s against 260.3 s (2026-12-09). `make builder-checks CRATE=rust/gate/crates/rustc`: 320 passed, 0 failed, its two dependents compiled (2026-12-09).
10. **Before moving a constant.** n/a
11. **Before fitting things into room.** n/a
12. **Before any fix.** The defect: the builder tier's step ran tests that cannot reach the change (arbiter's 30, land's 193 more), slowing every builder on a widely used crate. It also missed a test reaching the change through an `as` of an upstream function (`outer::tests::t_aliased` in the red-first), a test that should have run.

**Found and left?** none

**Performance work?** yes - it makes the builders' loop faster (451 FR-013); not an engine-speed task, so no performance checklist.

**Decided by a measurement?** no - the counts and timings above inform T337-D3 and are recorded in this section; no process decision is changed

### T340 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T340 Approach (checklist part A)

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

### T341 (a forking builder ended with nothing handed in: the runner-dispatched fix-up r434 of lane-371, pid 3419604, split its crates to two forks, sat ~74 minutes in its Stop's wait and ended after ~4 h with 39 files uncommitted, the lane reading it as at work the whole time - observed 2026-12-09, method: the task line as filed by 840eb8126a)

- **Approach**: two halves, the simplest sound fix of each. (1) A code builder forks no agent and spawns no sub-agent: `scripts/container/builder/common.md` says so (every builder reads it, its brief's `Read first` line), and `rust/guard/src/guards/context_cap_hooks/split.rs`'s new `spawn` refuses a code builder's (a `STOP POINT` brief, the split's own reading, a headless runner-started builder included) `Agent`/`Task` call of any type that is no defined check of its tree (`builder_brief::defined_check`: `fork`, `general-purpose` or no type named, `builder`, a built-in such as `Explore`, a name no path takes), rule `builder-spawn`, the split's `SPLIT_OK="<reason>"` escape standing; a defined check (the plan review's `spec-fidelity`, `message-check`) passes. (2) The lane's fix-up liveness (`rust/gate/crates/lane/src/runner/run/fixup/stuck.rs`'s `at_work`, 468 T261) reads a dispatched builder whose only processes are its Stop hook's wait (`memwatch-hook.sh wait`: `sh -c`, `bash`, `python3`; new `stop_wait_only`) as IDLE, not at work: the ceiling's `fixup-unbuilt` line, owing (no `info`), says `its builder is alive but idle: pid ..., at work m:ss, its only process its Stop hook's wait (memwatch-hook.sh wait) - its turn ended with nothing handed in;` and names the fresh brief. Red first, 2026-12-09, method: the new tests run on the old code by `make rust-test ONLY=`: `guards::context_cap_hooks::split` 1 of 5 failed (a `fork` call passed, `[]`); `runner::run::fixup::stuck` 1 of 7 failed (`fixup-at-work` where `fixup-unbuilt` was asked); the second lane test (the wait beside a `make` is still at work) passed on both, guarding over-reach.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the guard's refusal | `split/tests.rs` `a_code_builder_forks_or_spawns_no_sub_agent`; suite case 8 (fork, general-purpose, builder refused and recorded, `SPLIT_OK` passes) | n/a (tooling) | none | `SPLIT_OK="<reason>"` in the prompt |
| the idle reading | `stuck/tests.rs` `a_dispatched_builder_whose_only_process_is_its_stop_wait_is_idle_and_owes`, `a_stop_wait_beside_a_make_is_still_at_work` | n/a (tooling) | none | the line as before for any other process tree |

### T341 Approach (checklist part A)

1. **The goal, in the world.** A builder does its crates itself and hands in, never sitting on forks; and where one sits idle anyway, the lane says so and owes a fresh brief instead of reading it at work.
2. **The constraints.** The task line (both halves); `common.md`'s defined checks a builder still dispatches (`message-check`, the plan review); 468 T261's at-work line kept for a builder truly at work; the brief block's 2,000-character cap (`rust/gate/crates/task/src/builder_brief.rs`).
3. **Where each comes from.** G: the task line and the brief's notes (O: r434, pid 3419604, lane-371, ~74 min on two forks - observed 2026-12-09, method: the task line as filed by 840eb8126a). O: the live Stop wait's process shape read from `ps` 2026-12-09 (`bash /home/agent/.claude/hooks/memwatch-hook.sh wait` under `sh -c`), and the hook's header (`~/.claude/hooks/memwatch-hook.sh`: a python3 child).
4. **Do they describe the world here?** Yes, measured 2026-12-09 (a read of `builder_brief::defined_check` and its callers): the defined-check reading is the one every guard uses to tell a builder from a check, since 470 T103; the wait's command line is the one `ps` shows on this host, measured 2026-12-09 (`ps -eo pid,ppid,args` filtered for `memwatch-hook.sh wait`).
5. **The order.** After 451 T237's split (the claims agents refused first, their own refusal kept) and the cap and band (which still come first); after 468 T261's at-work line.
6. **The exits.** Green: the red-first tests green, `make builder-checks CRATE="rust/guard rust/gate/crates/lane"` and `make guard-messages SUITE=context-cap-hooks` green, the three new wordings message-checked PASS (a first round's brevity cut applied). Red: what failed recorded and the task set down, a claim that it cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** none.
8. **The budget.** One landing.
9. **Done, measured.** The tests above; the next forking builder refused at its first fork call, recorded `builder-spawn` in the guard log.
10. **Before moving a constant.** n/a; the one new constant, `STOP_WAIT` (`PROCESS: NONE`), names the host hook's script, a fact and no knob.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A builder that forks waits on its forks with its turn ended and can end with nothing handed in (r434); the lane told the session nothing for hours. After: the fork is refused at once, and an idle builder owes a fresh brief at the ceiling.

**Found and left?** none. Decisions taken here: the brief block itself gains no no-fork line (it stands within a few characters of its 2,000-character cap; the rule is in `common.md`, which its `Read first` line names, and the guard backstops it); the refusal is any non-defined type rather than `fork` alone (a `general-purpose` or `builder` sub-agent leaves the builder waiting the same way); the escape is the split's existing `SPLIT_OK` (one escape for the builder's dispatch rules); an idle builder is not reaped here (the task asks the reading and the line; a fresh brief's restart ends the old builder in its tree).

**Performance work?** no

**Decided by a measurement?** no

### T339 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T339 Approach (checklist part A)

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

