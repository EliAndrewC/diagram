# `rust/gate/crates/lane_runner/` - the two runners

The two detached processes: validation's (`make lane-start`) and promotion's, each under a supervisor. Read `runner.rs`'s head comment first;
its knobs are in `docs/process/audits/lane-runner.md`.

What each crate builds on is in `rust/gate/CLAUDE.md`. How a module works, and why, is its head comment: a new module gets one row here, of one
line, and its account goes there.

| crate | look here when | builds on |
|---|---|---|
| `lane_runner` | a runner does not start, stop, resume or restart | `Cargo.toml` |
|  | `runner.rs`: validation's runner started and stopped, its lock, its open batch resumed; `runner/work_loop.rs` its loop |  |
|  | `runner/check.rs`: promotion's runner; `check/moved.rs` its restart on a new build; `check/revive.rs` its restart after a kill or an error |  |
|  | `runner/supervise.rs`: a dead runner restarted, and when it is given up |  |
|  | `runner/parked.rs`: a batch set aside on its error while the runner goes on giving out tasks |  |
|  | `runner/term.rs`, `runner/settle.rs`: a runner killed, and a stop's read of it |  |
