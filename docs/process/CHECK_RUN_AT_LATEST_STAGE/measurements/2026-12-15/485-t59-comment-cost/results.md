# 485 T59: what a comment-only change costs a builder, split

Measured 2026-12-15, 14:43Z-14:52Z, by 485 T59's builder in pool tree b1 (task branch `task/485-T59`, HEAD `81322e07ad`,
staging's tip, 15 commits past develop). The GM asked whether a comment's change alone takes the
compiler 4 to 9 minutes (`F485/request.md`, "2026-12-15: what a comment-only change costs a builder (485
T59)").

## Method

One crate, `rust/guard`, as the task line asks. Each step of `make builder-checks` (before 485 T58's skip) was run on its own through
`scripts/gates/l7r-gate.sh rust <step> --crate rust/guard`, timed around the process (`/usr/bin/time`), and split by the `Phase`
lines the gate wrote to `/diagram/.git/l7r-events/485-task-procedures-by-kind.jsonl` (`build` = the test binaries' compile, `test`
= their run, `lint`, `cover-build`, `cover-run`, `slot-wait`, `tool-build`). The edit went in
`rust/guard/src/guards/builder_confine_hooks/sleep.rs`, one line inserted at line 49 (above `fn program`), and was taken out
afterwards; the tree hands in no source change.

1. Warm-up: `rust test` with no edit, so the tree had a kept green.
2. Case A, a plain `//` line: test, check/test `--dependents`, lint, cover. Then the line taken out, and test and lint again.
3. Case B, a `///` doc-comment line: format `--changed`, test, check/test `--dependents`, lint, cover.

Conditions: load average 15 to 21 (1 min) during the cases, 36 at the warm-up; the containers' shared memory 9.1 of 10.0 GB at
09:33 local (the memwatch notice). No step waited on a build slot or on the memory-gated room slot (472 T11, a slot too: no
`slot-wait` line in either case); each test build and lint pass took the
small lane (`slot-small`, code 0).

## Figures

| step | warm-up | A: `//` line | A: taken out | B: `///` line |
|---|---:|---:|---:|---:|
| format `--changed` | - | - | - | 2.1 s (0.2 s rustfmt) |
| test: binaries' build (`build`) | 166 s (pre-warm's lock, then 1 crate) | none, kept | none, kept | 15.9 s, 1 crate compiled |
| test: run (`test`) | 6.8 s | none, kept | none, kept | none: the binaries' key stood |
| test, whole call | 181.2 s | 0.7 s | 4.7 s | 17.5 s |
| check `--dependents`, test `--dependents` | - | 0.1 s (no crate builds on `rust/guard`) | - | 0.4 s |
| lint (clippy) | - | 30.2 s (first lint in this tree, nothing kept) | 1.2 s, kept | 23.1 s (21.9 s clippy) |
| cover: build | - | 65.2 s (first in this tree) | - | 11.7 s |
| cover: run | - | 18.7 s | - | 17.7 s |
| tool rebuild (`tool-build`) | - | 0.1 s | - | 0.2-0.5 s |

Case A's lint and cover ran only because the tree had no kept result for them yet; with the line taken out (itself a
comment-only change), lint stood kept. Cover cannot be kept here: it is red on staging's tip whatever the edit (below).

## What a comment edit forces, and what is spared

- **A plain `//` comment forces nothing.** The check cache keys a `.rs` file by its text with plain comments taken out (449 T112,
  `rust/gate/crates/rustc/src/rustc/kept/code.rs`), so test, lint and cover all stand kept: 0.7 to 4.7 s a call. 485 T58's skip
  saves next to nothing here.
- **A doc comment (`///`, `//!`) forces the crate's compile, clippy and the coverage build.** The key keeps doc comments, since
  clippy lints them and rustdoc runs their code. On `rust/guard` alone: 15.9 s test build + 21.9 s lint + 11.7 s coverage build +
  17.7 s coverage run. The test run is spared: the second key, over the compiled test binaries, stood. The first tier (format,
  test, dependents) came to about 20 s; lint and cover are the landing tier's.
- **Citations are mostly doc comments.** Of the 415 `PROCESS:` lines under `rust/` today, 254 are `///` and 95 are `//!` (349),
  and 35 are `//`. Counted with `grep -rhoE "^\s*(//[/!]?) ?PROCESS:" rust | sort | uniq -c`. So the citation trials' edits mostly
  moved the key, and T58's skip (which treats every comment as a comment) is what spares them.

## Where the trials' 4 to 9 minutes went

`bash phases.sh T24 T33 T39`, beside this file, lists the three trials' `builder-checks` Phase lines. Their seconds went mostly to
things a single-crate edit does not pay:

- **More crates, and `rust/guard/shared` among them.** A doc edit to `shared` moves the metadata every crate built on it reads.
  T39's run built `rust/guard` (157 s), `rust/guard/shared` (86 s) and `rust/gate/crates/lane` (56 s, 22 crates compiled afresh).
  T24's built `rust/gate/crates/measure` (130 s, 3 compiled) and `rust/gate/crates/checks` (162 s, 6 compiled).
- **The gate rebuilding itself.** An edit under `rust/gate` or `rust/guard/shared` is the gate's own source, so the first `make`
  after it rebuilt `l7r-gate` (`tool-build`): 45.4 s in T39, 16.0 s in T33. The same rebuild met the trials' other make calls
  (`quick`, `process-refs`, `process-format-bundle`: 229, 119 and 65 s of `tool-build` under `quick` in T24, T33 and T39).
- **Waiting on a build slot.** 80.0 s in T39, 43.7 s over three waits in T24.
- **Load.** `rust/guard`'s test build compiled 2 crates in 156.5 s in T39 and 36.3 s in T33, against 15.9 s (1 crate) here and
  7.7-9.9 s on T33's and T39's later reruns.
- **Test runs.** T39's three crates ran 13.5, 15.2 and 69.6 s side by side.

So the 4 to 9 minutes are not one crate's comment recompile. They are several crates' doc-comment recompiles, the dependents of
`shared`, the gate's self-rebuild, slot waits and load. T58's skip saves the crate builds and the test runs. It does not save the
`tool-build`, which every make call pays once the gate's own sources move.

## Found on the way

- **T58's skip did not fire in this tree.** `l7r-gate rust comments --base <develop's merge base>` answered `code`: "22 of 56
  changed file(s) change more than comments (Makefile, docs/generated/make-targets.html, ...)". The tree starts on staging's tip,
  15 commits past develop, so other tasks' work counts as this tree's delta. Filed as 485 T69.
- **`rust/guard`'s coverage is red on staging's tip** with no edit of this task's: `rust/guard/src/guards/review_round_hooks/tests.rs`
  line 742, a `let ... else { panic!("{first:?}") };` whose `panic!` stands on a line of its own. Filed as 485 T70.
