A crate's test run is the slowest and most repeated step of every builder's checks and of the batch gate, and before these rules
a process a test left behind could stretch it unseen, and a load made by hand could hold the machine for an hour: nine `sleep 5` processes from the guard
crate's stand-in sessions held its run's output open for about 3 s a run, and nothing said so. So the checks end a run when its
program ends, fail a crate on what its tests leave, record a run that is slow, end one that never would, and bound a load a builder makes on purpose. Each
limit is a GUESS, as `ident.json` says.

- **`pipes_drained`: a run ends at its program's exit, not at the end of a pipe another process holds.** Reading output until every holder
  closed the pipe held the gate's test phase for the life of a process a test left: the binary exited at 2.00 to 2.04 s and its pipe ended
  at 5.16 to 5.18 s (three runs at load 9.7 to 11.4, measured 2026-11-26). `DRAIN`, 250 ms, is slack for a loaded machine's scheduling
  once at most a pipe's buffer is left, so a leak now costs about a tenth of those 3.1 s. A pipe still open then is cut only where another
  process holds it, found twice `AGAIN` (50 ms) apart: a child this process spawns is skipped between its fork and its exec, and the
  kernel drops that child's copied descriptors a moment after naming its new program, far less than 50 ms. A pipe no process holds has a
  late reader on a loaded machine and is read to its end, since a cut there loses the output's last lines. The `HELD` line names the
  holders, what was read being kept; the holder is the tests' own process, so `leaks_named` fails the crate on it and ends it. Instead:
  kill and wait what a test starts. A program killed by a signal fails its run. The drain covers every program these checks start, a build
  and a lint run as well as the tests, and no source says why it stops at none narrower.
- **`leaks_named`: what a test leaves fails its crate, by name, where it is found.** Checks and tests that never removed their
  scratch directories had left about 329,000 of them, roughly 126 GB, in `/tmp` (2026-11-11); so each crate's tests get a
  fresh `TMPDIR` the runner removes whole after every run, a killed test's leftovers with it, and an entry left in it fails
  the crate with the fix (hold the directory in an `l7r_base::tempdir::TempDir`). Every way the checks run a crate's tests is
  held so: its built binary, its `cargo test` and its coverage binary. A file a test leaves outside that `TMPDIR` is not seen, a
  limit no source explains. A process is found by that `TMPDIR` in its
  environment, which every process a test starts inherits wherever it is reparented. A process that
  clears its environment escapes this rule; none does. A zombie has ended and is not named. `GRACE`, 1 s, is the wait before
  a process found is named, read again after: a falsely red batch gate costs about ten minutes and an arbiter round, the
  machine's load reached 37 on 2026-11-27, where 100 ms is thin, and the wait is paid only where a process was found. The
  fix it prints: kill and wait what a test starts, and have a stand-in shell wait on what it backgrounds.
- **`slow_runs_recorded`: a slow run is caught where it runs, since it did not reproduce.** Six green runs of the land crate's
  tests took 61 to 102 s, and 70 runs at load1 6 to 29 took 1.9 to 12.3 s and reproduced none, so the next one is recorded
  live: each process's pid, parent, age, state, wait channel, directory, command line and signal masks, and each thread's
  name, a test thread being named after its test. `AFTER`, 30 s, sits past those 12.3 s and short of the slow runs; a loaded
  run of a large crate passes it too and is recorded as well. The rule covers every crate's test programs; why it stops at
  none narrower, no source says. The record is written once, never signals, polls or waits on the run, and a run that ends
  before its record is made records nothing: a real run before `AFTER`, its record written the moment it passes it, and in a
  test build a run held past `AFTER` by a test's gate file that ends before the file is made; its `test` line names the
  record. A built test binary's record ends with its per-test times; a run through `cargo test` records its process tree
  alone. `CAP`, 64 KiB, a GUESS sized to hold a run of hundreds of processes at about a line a thread, cuts the process tree
  and, once more, the per-test times appended to it, slowest first, so a record reaches about twice `CAP`. `KEEP`, 50, a
  GUESS sized on slow runs being rare, which the measurement of 2026-12-15 contradicts (its 50 records spanned 2.5 hours,
  with 8 to 256 written a day), bounds a store nothing else
  prunes, and a record is read only when someone investigates a run. So the check's own output names a slow run too, whoever reads
  it. The kernel cuts a thread's name to 15 characters, which 23 of the lane crate's tests can share, so the binary is asked for its
  list and the tests are named in full. The wait each thread stands in says what a stuck test is blocked on.
  `SLOWEST`, 3, a GUESS, is the hung test and two that ran slow beside it.
- **`overlong_run_killed`: a record ends nothing, so a test that never ends is ended.** A gate stood on one coverage test binary for 4 h
  33 min, two of its threads hung, and nobody was told. `CEILING`, 15 minutes, a GUESS, is about 1.2 times the slowest green run of a
  crate's tests, 757 s over all its binaries, and one program's run is shorter still. It covers every way the checks run a crate's tests:
  its built binary, its `cargo test` and its coverage binary. A build or a lint run past 15 minutes is not ended, since the watch the
  ceiling belongs to is set on test programs alone, and no source says why it stops there. No doctest is run by these checks. The
  processes killed are those found under the program at that instant. A process that had left the tree by then is `leaks_named`'s.
  `L7R_RUST_CEILING_MS` moves the ceiling for the tests of this rule, and is no escape: an honest run killed here means the figure is
  wrong.
- **`heal_lock_bounded`: the heal waits for a build it must not cut, but not for ever.** A rustc killed mid-write leaves a crate's
  incremental session mixed and every later link fails on rust-lld's `undefined hidden symbol`, which starts the heal: it drops the named
  crates' incremental directories and builds once more, never a third time, under cargo's own lock of each build directory. `LOCK_S`, 120
  s, sits past the longest single crate's build measured, 82.7 s, the time another cargo of the tree can hold the lock. Only crates the
  linker names in this tree's target directory, each with an incremental session, are dropped. Any other failed link, and one whose lock
  is not had within `LOCK_S`, comes back with nothing dropped and the repair by hand (remove the crate's
  `<target>/debug/incremental/<crate>-*` and run again), since dropping a directory another cargo is building in would break that build.
  The coverage build's heal waits the same, and heals once per family, over its own target directory; where that build fails too, its
  crate-by-crate builds heal nothing again.
- **`load_bounded`: a load made on purpose ends at its bound whatever its caller does.** Two builders reproducing flakes by hand held the
  machine at a load of 240 to 400 for over an hour (2026-11-26), slowing two batch gates and failing a third suite. `MAX_MINUTES_CAP`, 60,
  is the length those hand loads ran past; `PER_CORE`, 3, a GUESS, sits past the 30 copies on 22 cores run by hand on 2026-11-27 (a load
  of 38 to 86, as `under_load.rs` records it, never measured) and short of 240; `GRACE_S`, 10 s, is a cargo run's own shutdown between the
  TERM and the KILL. A run past the limits is refused with its usage and starts nothing. The warden runs in a process group of its own and
  every copy and burner joins the sentinel's group, `sleep <bound>; kill -s KILL 0`: at the bound, or once every loop has run, the warden
  ends the group, and should the warden die the sentinel kills it at the bound plus twice `GRACE_S`. The caller's going (its pipe's end)
  ends the run at once, its line still written. A run cut by the bound or the caller's going is counted cut, not red; the report counts
  the loops red, cut and green, and a green loop's log is removed at the end while a red or cut loop's is kept. Its limit: a command that
  starts a group of its own (`setsid`, `timeout`) leaves the group and is ended only by its own parent. A load made without `make
  under-load` is neither refused nor bounded by this rule; why the rule stops at the helper, no source says. Instead: ask fewer copies or
  a shorter bound.
