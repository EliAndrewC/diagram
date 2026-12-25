A full gate is not run again when nothing has changed or one has just passed; cheaper checks are left alone

The rules, held by the measure guard (`rust/guard/run_state/src/guards/measure_hooks.rs`), a session at a time:

- `full_gate_calls`: what is held is a `make done` the command itself runs. `make quick`, `make rust-test`, `make static`, a
  mention, a dry run and a gate another program starts (`make land`, the lane) never are. How often `make static` runs in a task is
  `STATIC_RUNS_PER_TASK.third_run_refused`'s.
- `streak_refused_once`: the second `make done FULL=1` in a row is refused once (`MEASURE_BUDGET`, 1, the GM's ruling); the same
  command again goes through. Instead: write the whole batch, `make quick` between edits, `make crate-checks CRATE=` for the
  lines no test reaches, then one gate.
- `first_run_reminded`: the first of a streak runs, with a notice that the next will be refused and what to run instead.
- `streak_reset`: an engine edit or a `git commit` starts the streak again; a test edit does not.
- `green_gate_cadence`: a `make done`, `FULL=1` or not, within 3 hours (`MEASURE_CADENCE_S`, 10,800, a GUESS) of this
  tree's last green gate is refused once for that green gate; edits and commits do not lift it. Instead: `make quick` after each fix, one
  `make done` for the batch.
- `red_rerun_free`: the cadence never holds a gate after a red one, a red preflight included.
- `every_run_recorded`: held by the gate, not this guard: a `make done` or `make quick` leaves a record in the store of
  `rust/guard/shared/records/src/records.rs`, so that how often the full gate runs can be asked afterwards. There is no escape.
- `reasoned_escape`: `MEASURE_OK="<why>" make done`, or `# MEASURE_OK: <why>` at the command's end, passes both refusals: a batch's
  close, a figure a record needs, a before and after pair, a gate owed after a landing merged another session's edits. With no
  reason it is refused.
