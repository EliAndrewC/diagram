A crate's test run ends at its program's exit or a ceiling, fails on what it leaves, recorded if slow, bounded if loaded

**Run by** `l7r-gate rust` (`make rust-test`, `make builder-checks`, the batch gate), in `rust/gate/crates/rustc/src/rustc/`;
`make under-load` by `under_load.rs`.

- `pipes_drained`: once a run's program exits, its pipe readers get `DRAIN` (250 ms) to reach the end; a pipe then held by
  another process, found twice `AGAIN` (50 ms) apart, is cut, what was read kept and the holders named on a `rust-checks:
  HELD` line; a pipe no process holds is read to its end.
- `leaks_named`: a crate's tests run with a `TMPDIR` of their own; an entry left in it, or a process whose environment holds it
  still alive after `GRACE` (1 s), fails the crate by name with the fix, and the process is killed.
- `slow_runs_recorded`: a test program past `AFTER` (30 s) writes one record of its process tree to `alive/` beside the event
  logs, the tree and the per-test times each cut at `CAP` (64 KiB); each write prunes `alive/` to its newest `KEEP` (50). The
  check's output, green or red, names it on a `rust-checks: SLOW` line: the tests still running, what each thread waits on, and
  at a built binary's end its `SLOWEST` (3) tests.
- `overlong_run_killed`: a test program past `CEILING` (15 minutes) is recorded once more and killed with every process under it.
  The run is red, its last line naming the tests still running and the record. Instead: bound what the named test waits on.
- `heal_lock_bounded`: the link heal waits at most `LOCK_S` (120 s) for cargo's lock of each build directory; not had, it
  drops nothing and returns the failed link with the repair by hand.
- `load_bounded`: `make under-load` refuses a `MAX_MINUTES` not above 0 or past `MAX_MINUTES_CAP` (60), and copies and
  burners past `PER_CORE` (3) a core; at the bound its process group gets TERM, then KILL after `GRACE_S` (10 s), and a
  sentinel kills the group should the run's warden die.

**No escape**: none of the six has one.
