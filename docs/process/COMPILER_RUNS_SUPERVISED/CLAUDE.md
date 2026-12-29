A crate's test run ends at its program's exit or a ceiling, fails on what it leaves, recorded if slow, bounded if loaded

**Run by** `karo-gate rust` (`make rust-test`, `make builder-checks`, the batch gate), in `rust/gate/crates/rustc/src/rustc/`;
`make under-load` by `under_load.rs`.

- `pipes_drained`: once a run's program exits, its pipe readers get `DRAIN` (250 ms) to reach the end; a pipe then held by
  another process, found twice `AGAIN` (50 ms) apart, is cut and its holders named; one no process holds is read to its end.
- `leaks_named`: a crate's tests run with a `TMPDIR` of their own; an entry left in it, or a process whose environment holds it
  still alive after `GRACE` (1 s), fails the crate by name with the fix, and the process is killed.
- `slow_runs_recorded`: a test program past `AFTER` (30 s) writes one record to `alive/` beside the event logs, its parts cut
  at `CAP` (64 KiB), `alive/` pruned to its newest `KEEP` (50), and is named on a `SLOW` line of the check's output, with its
  `SLOWEST` (3) tests.
- `overlong_run_killed`: a test program past `CEILING` (15 minutes) is recorded once more and killed with every process under it.
  The run is red and names the tests still running. Instead: bound what the named test waits on.
- `heal_lock_bounded`: the heal of a link failing on `undefined hidden symbol` waits at most `LOCK_S` (120 s) for cargo's lock of each
  build directory; not had, it drops nothing and returns the failed link with the repair by hand.
- `load_bounded`: `make under-load` refuses a `MAX_MINUTES` not above 0 or past `MAX_MINUTES_CAP` (60), and copies and
  burners past `PER_CORE` (3) a core; at the bound the run is ended, by TERM, then KILL after `GRACE_S` (10 s).

**No escape**: none of the six has one.
