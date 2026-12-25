# T05: the lane crates' CLAUDE.md files, claim by claim

Load this file when: you ask how a sentence of a lane crate's `CLAUDE.md` was checked, or why one left it (feature 503 T05, 2026-12-22, read at
cfaaf6c0a3). Ten files of 60,417 bytes before; eight of about 15,600 after. What belongs in a source comment is in `lane-moves.md`.

## What was wrong with all of them

- They had grown a row a task: each row the account of one change, with its batch numbers and dates, and none for most modules. A session looking for
  the module to open had to read the whole. Now each module has its place, in a few words.
- "One of the seven crates `lane` was split into": false, cut. There are eight with `lane` (`ls rust/gate/crates`).
- `lane`'s "six crates": false. Seven, `lane_snapshot` since 499 T99. Corrected.
- The "builds on" cells: false in part, cut. They named `land`, `task` and `tree`, since split, and gave `lane` a dependency on `rustc` its
  `Cargo.toml` does not have. `rust/gate/CLAUDE.md` holds the column for every crate, and `Cargo.toml` is what is so.
- "One entry a line", kept as the rule for a new row, with where an account goes instead.
- Kept to the byte: the header lines `| crate | look here when | builds on |` and `| part | its rows |`, the empty first cell, and the parts' spans
  (`run.rs`, `run/`). `rust/gate/crates/land_filing/src/guides.rs` reads them when it rolls a file over. It also moves a row on a topic a part
  claims into that part, so the modules of `run/`, `dispatch/` and `run/snapshot/` are named in bullets outside the table.
- `PROCESS:` comments: `git grep` finds none in the ten files. Phrases quoted from them: `git grep` for each file's name outside `specs/` finds the
  names in records, tests and each other, and no phrase.

## How the accounts were checked

- Each task id and each backticked word of every row was searched for in the Rust sources of the lane crates and the guard. Every task id is there but
  468 T280 and 477 T208, whose code is gone. Of the words, those missing are paths, commands with their arguments, and a few printed messages.
- Each id was then searched for by module. Most are in the module the row names; the rest are in another module of the lane, but for
  three that tell of the deleted ticks (461 T235, 468 T278, 486 T13) and one named as an example (477 T461, now in a test).
- The head comments of `lane` and `lane_base` were read whole against their rows. For the other six crates the opening of every module's
  comment was read, and the passage at some 60 of the rows' task ids. The rest of those rows rest on the search alone.

## File by file

- `lane`: `make lane`'s verbs held against the Makefile and `lane.rs`'s comment. The states' reader is `rust/guard/shared/lane` (`lane_log.rs`,
  listed). The flow test's cases are not listed: 36 files, each named for its step.
- `lane_base`: every module named; `log.rs`'s comment says the states are the guard's.
- `lane_batch`: every module but the test helper `bare.rs` and some that sit under a named one. `fixup_carry/CLAUDE.md` is gone: four files,
  now one row here, so a session is told once.
- `lane_dispatch`: the same; `review/CLAUDE.md` is gone, five files in three rows here. Its row on `lane_tier/src/snapshot/review.rs` is in that crate's.
- `lane_runner`: every module. Its row that was a bare link to `docs/process/audits/lane-runner.md` now says what is there: the knobs, opened.
- `lane_snapshot`: every module. That `run.rs` takes in `lane_batch`'s `run` by a glob: its head comment.
- `lane_tier`: every module. `make tiers`, `tiers-staged`, `tiers-origin` and `tier-carry`: in the Makefile.
- `lane_watch`: every module. That the watchdog runs the wait's poll: `watchdog.rs`'s comment and `make lane-wait`'s help line.

A script held each `.rs` name in the eight files against the tree, and each source file, tests and `lib.rs` aside, against its crate's file.

## Folders passed over

- `lane_batch/src/run/`, `lane_dispatch/src/dispatch/`, `lane_snapshot/src/run/snapshot/`: large, but their crate's file sorts them by question.
- `lane_batch/src/fixup_carry/`, `lane_dispatch/src/review/`, `lane_tier/src/snapshot/`, `lane_watch/src/wake/` and `watchdog/`, `lane_base/src/attribute/`,
  `lane_runner/src/runner/`, `lane/src/segment/`: the crate's file names each module.
- `lane/src/end/`, `lane/src/lane/`: one and two files.
- `lane/src/flow/tests/` and the other test folders: a file is named for what it tests.
- The three `guide/` folders: one part each, not a `CLAUDE.md`, left as they are. Their rows are of the kind cut here, and are filed as a task.
