# `rustc` - the Rust crates' checks

`l7r-gate rust <command>`, run by its own program `l7r-rust`: what `make rust-test`, `make static`'s Rust half, `make lint-fix`,
`make format` and the compiling steps of `make builder-checks` run.

How a module works, and why, is the comment at the top of its own file: this file says only which to open, and a new module gets one
line here.

| open (under `src/`) | when |
|---|---|
| `rustc/words.rs` | a command or a flag: what each takes |
| `rustc.rs` | the run itself: which crates, the lint, format, test and dead checks in turn |
| `rustc/run.rs`, `side.rs` | how a test program or a cargo call is started; the crates' tests side by side |
| `rustc/kept.rs`, `kept/` | a check that ran again though nothing moved, or did not run when it should: the keys of a kept result (`kept/readers.rs` the tests that read the tree, `kept/run_key.rs` a built binary's, `kept/code.rs` a file less its comments) |
| `rustc/changed.rs`, `dependents.rs`, `reaching.rs`, `kept/reach.rs`, `only.rs` | which crates or tests a change makes run: a changed crate's own (`changed/shift.rs`: what a change of the workspace's manifest or lock reaches), the crates built on it, the tests that reach the change, a filter by hand |
| `rustc/comments.rs`, `light.rs` | a change of comments alone, which compiles nothing; a light tree, where nothing may |
| `rustc/start.rs` | the commit a tree's change is read from |
| `rustc/lint.rs`, `lint/` | the lint's passes; `make lint-fix` and what it rewrites (`fix.rs`, `rewrite.rs`, `joined.rs`); several at once (`wide.rs`) |
| `rustc/fn_length.rs`, `fn_length/split.rs`, `assertline.rs`, `dead.rs` | a function refused as too long; an assert line no passing test reaches; a `pub fn` nothing calls |
| `rustc/fmtfile.rs` | `make format FILE=` or `CRATE=` |
| `rustc/cover.rs`, `cover/red.rs` | the coverage run, and which step of it failed |
| `rustc/slot.rs`, `slot/` | how many compilers run at once and what waits for what (`slot/policy.rs`, `slot/pool.rs`); why: `docs/process/audits/build-slot.md` |
| `rustc/nice.rs`, `runlock.rs`, `target_lock.rs` | which build gets the processor first; one run at a time in a build directory; a wait on cargo's own lock |
| `rustc/prewarm.rs`, `prewarm/` | the builds started in a builder's tree as it is handed out; why: `docs/process/audits/builder-prewarm.md` |
| `rustc/alive.rs`, `drain.rs`, `left.rs`, `failed.rs`, `tmpfs.rs` | a test run that is slow or hangs, whose output pipe stays open, that leaves a process behind; where a red run's output is kept; the tests' `TMPDIR` |
| `rustc/stale.rs` | a link that fails with `undefined hidden symbol` after a build was cut short |
| `rustc/under_load.rs`, `times.rs` | `make under-load`, a failure reproduced under load; `make test-times`, each test timed |
| `rustc/phase.rs` | the timing lines each step writes to the event log |
| `rustc/manifests.rs`, `named.rs`, `map_work.rs` | the crates listed; `CRATE=` given as a bare name; the map crates left out while the map work is off |
| `rustc/across.rs`, `own_writes.rs` | a pass kept across a batch's fix-up; the checks' own rewrites told to the kept output |

Older accounts, by module:

| part | its rows |
|---|---|
| [`guide/01-rustc-rows.md`](guide/01-rustc-rows.md) | `rustc.rs`, `rustc/` |
| [`guide/02-rustc-slot-rows.md`](guide/02-rustc-slot-rows.md) | `rustc/slot.rs`, `rustc/slot/` |
