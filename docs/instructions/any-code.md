# Changing code, whatever the project

Load this file when: you change code outside a builder's brief. The guide of a project's own code folder imports it, and says there what holds for that code
alone. How the Rust is written: `docs/process/rust-code.md`.

**The goal these serve**: a simple change should take minutes, so that the GM can make many in a day (2026-08-25, `F133/gm-request.md`). The cheaper
command that answers the question wins, and changes are batched so that one verification covers many. A simple task that ran long is put to
one of three causes - harder than expected, longer tests than needed, or more cycles than needed - and, where the cause is the tooling, the
change to it is proposed.

**The loop**

<!-- PROCESS: EVERYTHING_RUNS_THROUGH_MAKE.run_by_target -->
- **A command outside make**: a command that a target wraps is rewritten to that target; any other, a bare cargo or a foreign
  makefile is refused. A refusal of correct work is a bug in the guard, to be fixed
  (`rust/guard/command_rules/src/guards/make_only_hooks.rs`).
- Iterate on ONE case, with `make quick`, and `make rust-test CRATE=<dir>` for one crate's tests; `make done` runs
  once, backgrounded, never polled.
- Update the unit tests a change will break in the SAME edit. Re-read the whole diff before the first test run, and fix everything a
  failing run lists before running again. Write no number into a record that was not measured on the artifact.
<!-- PROCESS: TESTS_WRITTEN_WITH_CODE.run_with_the_code -->
- **A check with the fix**: for each defect the GM names, write the check and the fix and run both together, keeping the diagnosis in the
  failure message. Prove the check RUNS at every tier it should.
- **A CPU-time bound in a test** inflates 2-4x under load on this hybrid CPU: scale it by a calibration loop, never a hard-coded figure.

**Speed** ([`docs/process/performance-checklist.md`](../process/performance-checklist.md))

<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.time_is_the_goal -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.checklist_answered -->
<!-- PROCESS: TIME_THE_GOAL_COUNT_THE_GATE.timing_two_sided -->
- **Time is the goal, counted work the gate** (`docs/process/TIME_THE_GOAL_COUNT_THE_GATE/`): a speed change is planned with
  `docs/process/question-lists/speed-ups.md` (`make task-add ... PERF=1`) and judged by the time it saves, timed on both versions.
- **Some slowness is bought memory**: read `docs/process/MEMORY_BOUGHT_WITH_TIME/` before undoing one; the RAM each undo costs goes to the GM.

**What a later session needs**

- **A fix that FAILED is recorded at the point of change** (a comment beside the code it concerns), so a later session does not re-try it.
- **Before you build on a property of the code, check whether anyone DECIDED it** (`TASK_APPROACH_ANSWERED.property_traced`); a decision
  left open carries its sketch (`PLAN_LINTED_BEFORE_REVIEW.open_decision_sketched`).
