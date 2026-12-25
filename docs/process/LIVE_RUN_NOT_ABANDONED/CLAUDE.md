A turn does not end over a gate, test or check run still going in the session's tree that nothing will wake it for

Judged at a session's Stop, from `/proc`, for each live make of the tree:

- `unwatched_refused`: a run that ends in a verdict, the gate or a test or check target of `VERDICT_RUNS` (`runs.rs`), and that
  nothing will wake the session for refuses the turn, naming it. Instead: arm the wait the refusal gives, then report what the
  run said. Any other make (`task-add`, `builder-brief`) passes.
- `runs_by_tree`: a run is a live process named `make` or `gmake` whose working directory's nearest enclosing `.git` is the
  session's tree; one that ends while it is read is none.
- `once_per_root`: a run is its root make, its phases speaking through it, and is refused once; ending the turn again closes it.
- `wait_named`: the refusal gives each run its wait, run in the background, on the process and never on words
  its output should hold: `make verify-wait` for a verify gate, a `tail --pid` for any other, then its output's end where it has one.

**The turn closes** over a run:

- `tracked_passes`: the harness holds, so a Bash call with `run_in_background`, which needs no loop;
- `starter_waits`: started by a builder still running, by that builder's own helper, or by another session, whether or not
  that session still runs; once the builder has stopped, its run is judged as a detached one;
- `watched_passes`: a live `until` or `while` loop with a `grep` and a `sleep` names the output of, or a file of the chain it
  runs in; or a live `tail --pid` waits on the run's own pid.

- `pass_silent`: each such pass is recorded in the guard log, and the Stop says nothing of it.
- `runner_set_aside`: a make the lane's runner or a quiet job (`make quiet-job`) started is not the session's, neither refused nor
  recorded.

**Escapes**: no token; the second end of the turn is the release (`once_per_root`).
