# Implementation Plan: feature 497

<!-- plan split into plan/ (477 T238): the open task sections that stood here are in the parts listed below, in order - read a task's by `make plan-section`, edit it in its part -->
- `plan/01-t01-to-t04.md`
- `plan/02-t05.md`
- `plan/03-t06-to-t09.md`
- `plan/04-t10.md`
- `plan/05-t13-to-t15.md`
- `plan/06-t16-to-t17.md`
- `plan/07-t18-to-t21.md`
- `plan/08-t23-to-t26.md`
- `plan/09-t27-to-t34.md`
- `plan/10-t35.md`
- `plan/11-t36-to-t33.md`
- `plan/13-t41-to-t44.md`
- `plan/14-t39-to-t45.md`
- `plan/15-t46-to-t48.md`
<!-- the open plan's parts end here: a section below it was added since the last split -->

### T38 (494 T63's third builder ran the second's green check whole again, 2026-12-19)

- **Approach**: `scripts/gates/last-run.sh` keeps a builder's finished check under a key and prints it for the same words on the same
  code. The key took make's words as typed, so the same crates in another order were another check: that second run took 130
  minutes, observed 2026-12-19, method: the two runs' times and keys in T38's task line. The key now sorts the crates, and the builder briefed again in a held tree is told the last check the tree
  keeps. Red first, 2026-12-19, `make rust-test` with `ONLY=` the new tests and their modules, on the old code: 23
  passed, 6 failed - 3 in the guard's tests, 2 in the resume's, 1 in the lane's flow.
- **D1. The key sorts the crates `CRATE=` names, each once, for `builder-checks`, `crate-checks` and `rust-test`.** Each runs every
  crate it is given at each step, so its answer does not hang on their order (read in the Makefile's recipes and the checks'
  `words.rs`). A hand-in keeps its words as typed, and so does a value holding a `$`, which make works out itself.
- **D2. Five variables the launcher exports leave the key: `L7R_GATE_BUILD`, `_FRESH`, `_KEPT`, `_STARTED` and `_TREE`.** They name the
  gate binary the runner was started with, and `l7r-gate.sh` sets them anew at every call. A builder the runner starts inherits
  them (seen in this task's own environment), so a task's next builder, launched after a new build, had another key whatever
  order it typed. The sources that build comes from are in the key already, as the code. Every other `L7R_GATE_` knob stays in it.
- **D3. A kept check writes down what it was, and `last-run.sh --last <since>` tells the tree's last one**: its goal, exit, end, output,
  exact command, and whether the code still stands. A whole first-tier check is told before a later green `rust-test`, which is a part of one; a later red
  `rust-test` is told first, so no hand-in is named over it.
- **D4. The runner's brief of a resumed builder carries it as a `LAST CHECK:` line under its `RESUME:` line**
  (`dispatch/run/resume/last_check.rs`). Green on code that has not moved, it says to run no check again and hand in next, once the plan
  review is CLEAR where one is asked. Where only `specs/`, `docs/` or the like moved it says the same, as the hand-in's first pass runs
  spec-lint and process-idents itself. An edit of a crate the check did not read counts as moved code: nothing has checked it. A red names its output to read first; moved code says to ask again after the edits.
- **D5. Only a check ended since the task took the tree is told** (the pool registry's `since`, which a brief of a held tree leaves as it
  is): a pool tree keeps up to 20 outputs, the last task's among them.
- **D6. The line is the runner's, not `make builder-brief`'s block.** The block has a 2,000-character cap and its longest kind stands
  close to it; the prompt around it has none. A brief the session makes by hand carries no `LAST CHECK:` line; the key of D1 and D2
  answers that builder all the same when it asks the check.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the crates' order (D1) | `the_same_crates_in_another_order_or_named_twice_are_the_same_check` | n/a | none | n/a |
| the launcher's variables (D2) | `the_launcher_s_own_variables_are_no_part_of_the_check` | n/a | none | n/a |
| the last kept check (D3) | `the_last_kept_check_is_told_with_its_command_its_exit_and_whether_the_code_stands` | n/a | none | n/a |
| the resumed builder's line (D4, D5) | `run/tests/resume/last_check.rs`; `flow/tests/last_check.rs` (the real script and the sweep) | n/a | none | n/a |

### T38 Approach (checklist part A)

1. **The goal, in the world.** A builder that takes over a tree whose check is green hands it in, and no check runs twice over one code.
2. **The constraints.** No answer given for other code or another check (the audit entry `last-run-output.md`'s falsifier); no word
   to hand in over a red, a part of the first tier, or an earlier task's check.
3. **Where each comes from.** O: T38's task line, from 494 T63's two builders; the audit entry of 489 T86.
4. **Do they describe the world here?** Yes: the line's commands name the same crates, and their keys differ.
5. **The order.** Nothing waits on it. It is built on 497 T14's change of the same script, on `staging`.
6. **The exits.** Green: the tests above. Red: what failed recorded and the task set down, a claim that it cannot be done ruled
   through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The tests above; once landed, no resumed builder runs a check whole whose green the tree keeps for that code.
10. **Before moving a constant.** n/a.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** It kept a finished task from its hand-in, and held a build slot other builders waited for.

**Found and left?** none

### T38 repair r658 (snapshot check-3354 red in rust/guard/session, rust/gate/crates/lane and rust/gate/crates/rustc)

T38's own work is applied again; four tests were red from three causes (observed 2026-12-19, method: read from
`/diagram/.git/l7r-lane/attempts/check-3354.log`).

- **R1. An empty `L7R_RUST_FRESH` was in the check's key and its told command (T38's own, two tests).** The Makefile exports that knob to all
  `make rust-test` starts, empty where no new run was asked, and the gate's `rustc.rs` reads empty as unset. `last-run.sh` took it for a
  knob, so one check had two keys by how its caller was started, and the `LAST CHECK:` line named `L7R_RUST_FRESH='' make ...`. Its `knobs`
  now leaves that one out where it is empty; set, it stays in the key. No other knob is left out when empty, since some are read by being
  set at all (`L7R_RUST_COVER_WORK`).
- **R2. The tests of the guard take off every knob of the run they are in**, by the kinds `last-run.sh` reads, in place of four names; the
  flow test takes off this one and `RUST_OWN` by name.
- **R3. A test held an order nothing fixes (497 T14's, one test)**: a run's stdout and stderr are kept by a `tee` each, so make's own last
  line can stand before the recipe's. `detached/hand_in.rs` now asks that the output begins with the recipe's first line and holds its
  last, as `detached.rs` already does for its own case.
- **R4. A test's holder was taken to hold a token it did not have yet (497 T12's, one test)**: `rustc::tests::orphan`'s `holder` waited for
  the token to read taken, which another's hold of it does too, such as the copy a child forked by another test's thread has until its
  exec. The waiter then took a token nobody held and the test's own SIGKILL ended the child, 9 against 15. The holder now says itself that
  it holds. That a fork did it in check-3354 is an inference: the log shows the signal, not who held the token.
- **Red first**, measured 2026-12-19 by `make rust-test` with `ONLY=` the modules: on the old code the gate's two reds of R1 failed the same
  way, and so did R4's new test, the token held on purpose for 300 ms (3 failed, 26 passed). With R2 in and the old script, R1's new lines
  in `the_launcher_s_own_variables_are_no_part_of_the_check` failed alone (1 failed, 24 passed). R3's red is the gate's log alone: the order
  is the scheduler's, and was not made again.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|
| the empty knob (R1) | `the_launcher_s_own_variables_are_no_part_of_the_check` | n/a | none | n/a |
| the tests' environment (R2) | the same, and `the_last_kept_check_is_told_with_its_command_its_exit_and_whether_the_code_stands` | n/a | none | n/a |
| the output's order (R3) | `a_cut_hand_in_goes_on_whatever_it_moves_and_the_same_command_follows_it` | n/a | none | n/a |
| the holder (R4) | `a_holder_stands_only_once_it_holds_the_token_itself` | n/a | none | n/a |

### T38 repair r658 Approach (checklist part A)

1. **The goal, in the world.** T38's work reaches `develop`, and one check has one key however its caller was started.
2. **The constraints.** A new run asked for by name is still a new run; each mended test still fails on the fault it was written for.
3. **Where each comes from.** O: the gate's log; the Makefile's export of the knob; the tests as T14 and T12 wrote them.
4. **Do they describe the world here?** Yes: R1 and R4 were made again on demand, above.
5. **The order.** None: it waits on no other task.
6. **The exits.** Green: `make builder-checks` over the crates changed. Red: what failed recorded and the task set down, a claim that it
   cannot be done ruled through `make arbiter-ask`.
7. **The search smell.** None.
8. **The budget.** One landing.
9. **Done, measured.** The check above green.
10. **Before moving a constant.** n/a: none moved.
11. **Before fitting things into room.** n/a.
12. **Before any fix.** A defect: the same check had more than one key, and right programs read red by timing.

**Found and left?** none

**Performance work?** no

**Decided by a measurement?** no

### T52 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T52 Approach (checklist part A)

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

### T51 (<why: the finding or measurement that files it>)

- **Approach**: <what changes, where, and how it was measured - each figure dated with its method>.

| step | alone off: fixed and pinned | fresh block vs HEAD | pool manifests moved | the last resort |
|---|---|---|---|---|

### T51 Approach (checklist part A)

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

### T51 Filing checklist (in place of the plan review)

1. **Every figure the line names.** one-crate builds and checks told wide and their minutes waited; builds told short that compiled over one crate
2. **The population and the share sampled.** pool trees' slot-tell, build and check lines over a day after T46 reaches develop
3. **What it must run before.** 939 told wide, 574 min in 8.65 h; 21 wrong short tellings by replay
4. **What is left and where filed.** <`Nothing left.`, or each part left and its open task, `filed as T<m>`>
