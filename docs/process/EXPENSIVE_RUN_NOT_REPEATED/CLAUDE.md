A gate or slow check is not run again where its answer would be the same, nor a full gate soon after a green one

Of a session's full gate, held by the measure guard (`rust/guard/run_state/src/guards/measure_hooks.rs`), a session at a time:

- `full_gate_calls`: what is held is a `make done` the command itself runs. `make quick`, `make rust-test`, `make static`, a
  mention, a dry run and a gate another program starts (`make land`, the lane) never are. How often `make static` runs in a task is
  `STATIC_RUNS_PER_TASK.third_run_refused`'s.
- `streak_refused_once`: the second `make done FULL=1` in a row is refused once (`MEASURE_BUDGET`, 1, the GM's ruling); the same
  command again goes through. Instead: write the whole batch, `make quick` between edits, `make crate-checks CRATE=` for the
  lines no test reaches, then one gate.
- `first_run_reminded`: the first of a streak runs, with a notice that the next will be refused and what to run instead.
- `streak_reset`: an engine edit or a `git commit` starts the streak again; a test edit does not.
- `green_gate_cadence`: a `make done`, `FULL=1` or not, within 3 hours (`MEASURE_CADENCE_S`, 10,800, a GUESS) of this
  tree's last green gate is refused once for that green gate, and the same command again goes through; edits and commits do not lift it.
  Instead: `make quick` after each fix, one `make done` for the batch.
- `red_rerun_free`: the cadence never holds a gate after a red one, a red preflight included.
- `every_run_recorded`: held by the gate, not this guard: a `make done` or `make quick` leaves a record in the store of
  `rust/guard/shared/records/src/records.rs`. There is no escape.
- `reasoned_escape`: `MEASURE_OK="<why>" make done`, or `# MEASURE_OK: <why>` at the command's end, passes both refusals: a batch's
  close, a figure a record needs, a before and after pair, a gate owed after a landing merged another session's edits. With no
  reason it is refused.

Of a pool builder's slow check, held by `scripts/gates/last-run.sh`, which `last_run_hooks.rs` puts in place of `make`:

- `last_output_answers`: `builder-checks`, `crate-checks`, `rust-test`, `decide`, `plan-delta` or `process-refs` asked again in the same
  words, with no file of the tree changed since, prints its last run's whole output and gives its exit code, and nothing runs. A tree
  keeps the last 20 outputs (`KEEP`, a GUESS). To see another part, `grep` it. `LAST_RUN_OK="<why>"` runs it again, for a flaky test; with
  no reason it is refused. The lane's, the tiers' and the main session's checks always run.
- `red_output_given_whole`: a red one of these, or a red `make builder-done`, whose call printed only part of it (`tail`, `head`, `grep`, a
  file) has its whole output put in the builder's context after that same call, with a line saying so; past 9,000 bytes (`MOST`, a GUESS)
  its first and last lines and the `sed` for the rest. Instead of asking again to read more: read what was given. An asking again is counted:
  `make guard-log GUARD=last-run COUNT=red-read-again OF=answered-from-last-run`.

Of the landing lane's batch, held by `rust/gate/crates/lane_batch/src/run/repeat.rs`:

- `refused_batch_not_rerun`: a batch refused after a red gate is not gated again with the same changes on the same content. It stays
  open, nothing is ejected, and the session is told once. There is no escape. Instead: `make lane-eject` on the round arbiter's ruling,
  or `make lane-end`; where its gates were green and the session had something to answer, answer it, then `make lane-start`.
