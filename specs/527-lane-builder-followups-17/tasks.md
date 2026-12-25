# Tasks - feature 527, 526's successor at its task cap (489 D3)

Ticked tasks are archived in `tasks-done.md` (feature 449 T142): `make tick` moves each ticked task there with its lines; this file holds the open ones.

## Tasks
<!-- tasks split into tasks/ (477 T330): the open tasks that stood here are in the parts listed below, in order - a task's box is ticked, tagged and withdrawn in its part -->
- `tasks/01-t01-to-t14.md`
- `tasks/02-t20-to-t24.md`
<!-- the open tasks' parts end here: a task below it was filed since the last split -->

- [ ] T25 [kind: local/tooling] SHELL_COMMAND_CHECKED_FIRST: the code disagrees with the decision's text, which stands (process-drift in 524 T58's close-out): rust/guard/command_rules/src/guards/shell_check_hooks/prompt.rs::(file)#SHELL_COMMAND_CHECKED_FIRST - QUOTED_HEREDOC takes a delimiter of w+ alone, so a body under <<'END-PY' or <<'EOF.1' is not read; decided: a quoted heredoc whose body holds (; fix: code; effect: such a command can still stop on the permission prompt and be denied after 120 s
      research: rendering
- [ ] T34 [bugfix] [kind: local/tooling] the close-out workflow and make procedure-close class a format finding by different texts: close-out-runner.md's sort compares its WORDS with the previous run's text alone, new_ground in rust/gate/crates/plan_procedure/src/procedure/close.rs with every earlier run's, so words that stood at run 2, were gone at run 3 and came back in a drift entry are new ground to the first, which asks no arbiter, and old to the second, which refuses the record (524 T58, 526 T07: 1 finding of 3); one reading for both
      research: rendering
- [ ] T35 [bugfix] [kind: local/tooling] section 6d of tests/hooks/test-finished-run-hooks.sh (once per root run) can fail by chance: it settles until any make of the two-phase fixture is live and only then reads FIRST, so on a loaded machine the second phase may be live already and the wait for a changed live set never holds (30 s, 2 cases red). Seen once on 2026-12-25 at a load average of about 50 to 56, 99 passed and 2 failed, then green on the same code minutes later. The cause is read from the script, not reproduced
      research: rendering
- [ ] T53 [bugfix] [kind: local/tooling] TARGET_TIME_RATCHETED.warm_and_cold_apart: a make done FULL=1 with under 5 runs of its state can be refused, where the spec of feature 196 (specs/196-warm-and-cold-ratchets/spec.md lines 124-142) leaves it unjudged. The done recipe records the run before it asks for the median, so the first green full run's median is its own time, and verdict in rust/gate/crates/tree/src/measure/ratchet.rs passes it only on an empty median; with no roll-cache state it is refused at 520 s. Have verdict pass a below-sample run of any scope but reference whatever its median, with a test that gives a median (today's gives None). Hidden while every run is marked incremental, so it is due with or before 526 T68. Read in the code, never observed
      research: rendering
