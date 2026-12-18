# `rust/gate/crates/lane_runner/` - the `lane_runner` crate

One of the seven crates `lane` was split into (494 T35), its rows moved out of `rust/gate/crates/lane/CLAUDE.md`.
The index - every crate, what each builds on, how the binary and its checks are put together - stays `rust/gate/CLAUDE.md`; a path
a row names bare is under this crate's `src/` unless it says otherwise, `lane_<x>/src/...` another lane crate's.

One entry a line (468 T03): a row's further modules, commands or guards are rows of their own with the first cell empty,
so two tasks noting different entries edit different lines; add an entry as its own row, never inside another's.

| crate | look here when | builds on |
|---|---|---|
| `lane_runner` | the lane's runner (`runner.rs`), the correctness tier's (`runner/check.rs`) and their supervisor; | core, lane_base, lane_batch, lane_dispatch, lane_tier, task |
|  | `docs/process/audits/lane-runner.md`; |  |
|  | `runner/check/revive.rs` (470 T39): a correctness tier's runner killed (its lock not held, its last line no `stop`) restarted by the lane's runner before each step, past `GRACE_S` and under the memory handout's line, one `restart` line a kill's outcome (`restarted`, `held`, `failed`) |  |
|  | `runner/check/revive.rs`'s `errored` (477 T433): a tier runner stopped on an `error:` restarted too, past `ERROR_WAIT_S` (120 s, GUESS); `lane_tier/src/snapshot/red.rs` says an unmoved `develop` it cannot move to a prefix so |  |
|  | `runner.rs` (461 T12) `start` (`make lane-start`, and every hand-in from phase 2's base, `HAND_IN_BASE` unset or `origin` as `l7r_shared::builder_pool::hand_in_base` reads it (461 T22), through the binary's `land` arm), `stop [--now]` (`make lane-stop [NOW=1]`) and the runner's own `--work <common>` - one detached runner a clone in a session of its own (its lane's tree brought to `origin/main` before the build where a stopped carry holds it or, clean, it is behind there, 461 T55, T72), held by `flock` on `l7r-lane/lane.lock` (a second start names the first's pid), the lane's tree under one lock (`tree_lock.rs`, 461 T113: `land-alone.lock` of the git common directory, named for the retired `land-alone.sh`, which took it too until 461 T30, tried by the batch step and a start's reset and build, waited for by a resume), ended `LANE_IDLE_S` after its last new hand-in - never while its open batch awaits the session, its tier review, fix-up or fix-up check (464 T59) - the log's last open batch resumed at its start; |  |
|  | `runner/supervise.rs` (486 T12, plan D9, US4): each runner started under its supervisor, `lane --supervise <lane\|check> <launcher> <common>` (`runner::start`, `check::start`), the runner its child in a process group of its own; the supervisor holds `l7r-lane/supervise-<lane\|check>.lock` (the wait writes no dead-runner line while it is held), waits `LANE_DEAD_GRACE_S` after the child's exit and judges it (`judge`: a stop by design, a hold or another runner ends it; a death with work waiting restarts it with one `restart` line); past `restart-max` restarts within `restart-window-s` (GUESS knobs, `l7r_shared::tiers`) one `gave-up` line, owed once by the wait (`wake::gave_up`); `NOW=1` ends it before its runner |
|  | `runner/work_loop.rs` (489 T08): the runner's loop `work` and `awaits_session`, moved whole out of `runner.rs` past the 1,000-line bar; with the switch `validation` off it resumes no open batch at its start (parked) and resumes it at the first poll after the switch is `on` again (`runner/validation_tests.rs`) |  |
