Load this file when: working on the `lane` crate's runner taking the run list (`make pool-run`) itself - its dispatch of the
run list's next task into a freed pool tree, its read of a run builder's end and the run list's landing (`dispatch/run.rs`).

# `rust/gate/crates/lane/` - the run list taken by the lane's runner

These rows of the `lane` crate's table live here, not in [`../CLAUDE.md`](../CLAUDE.md) (477 T416), which stands at its make
quick md-size baseline; that file is the index and lists this part. A path a row names bare is under the crate's `src/` unless
it says otherwise; one entry a line, as there.

| crate | look here when | builds on |
|---|---|---|
|  | `dispatch/run.rs` (477 T416, RN-191): at the knob `run-dispatch=runner` the runner's sweep hands a freed tree the run list's next task (`make pool-run`) - `make builder-next`'s pick as a free tree is offered it (`wake/offer.rs`'s `free_verdict`), its `make builder-brief` run as an ordinary brief (no `L7R_LANE_AGENT`: the count and memory checks hold) and a headless builder started in its tree, marker `run-<feature>-<task>`, one `run-dispatch` move; its end read from its report - `nothing owed` after a hand-in an `info` line, anything else a waking `owed` line (`why` `run`); a refused brief or failed start wakes once under that list (retried since 477 T453); the list ticked whole on `develop`, then on `origin/main`, said once each (`run-landed`); a live run builder holds the runner's idle clock |  |
|  | `dispatch/run.rs`'s `after_verb` (477 T420): a `make pool-run` that succeeded and leaves a run list standing, at `run-dispatch=runner` and a base the lane serves (`origin`, `staged`), starts the lane's runner where none lives, as a hand-in does (`src/lib.rs`'s `task_verb`), so the list is taken with no hand-in to start it; `make builder-done ALREADY_BUILT=` is a `land --hand-in` and starts it already |  |
|  | `dispatch/run.rs`'s `held_back`, `dispatch_all` and `beside` (477 T453): a refused run-list task held back `RETRY_S` (60 s, a GUESS knob `LANE_RUN_RETRY_S`) or until `staging` or the coordinator's `HEAD` moves (`heads`), the walk passing over it (`wake/offer.rs`'s `free_verdict`), then briefed again, a repeat refusal its move alone (no wake); each sweep briefs until a refusal, no pick or the pool's tree count; the sweep runs on the runner's own thread every poll (`with_beside`, around `runner.rs`'s `work`), no longer after each step in `moves::sweep` |  |
|  | `wake/quiet.rs` (477 T446, RN-191): `make lane-wait` QUIET at `run-dispatch=runner` with a run list standing - an `owed` line naming the `repair` a builder takes (or `appended` reds) held, a `heartbeat` or `frozen` line held while a runner of either tier lives or a run-list builder is in flight, each printed ahead of the next line that wakes; every other line wakes as ever (the run list landed, a refused tick, a `stalled` batch, `declines`, the runner stopped); no offer, served or drained wake |  |
