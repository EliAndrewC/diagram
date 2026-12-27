# T08: the other crates' and the scripts folder's CLAUDE.md files, claim by claim

Load this file when: you ask how a sentence of one of these files was checked, or why one left it (feature 503 T08, 2026-12-22, read at
110a3b7d5d). 27 files of 74591 bytes before, 32278 after, and two new ones. What belongs in another file is in `rest-moves.md`.

The files: the gate crates `arbiter`, `archive`, `author`, `bundle`, `ci`, `cohort`, `diffrun`, `downloads`, `measure`, `measure_lane`,
`measure_session`, `measure_time`, `owed`, `pages`, `pool`, `record`, `registry`, `research`, `semantic`, `tree`, `trials`, `uncited`,
`wait_reply`; `scripts/`, `rust/guard/`, `rust/parked/`, `rust/phases/src/driver/`. New: `rust/mode_a/`, `rust/phases/`.

## How the new text was checked

- **Paths**: a script took each backticked file and folder of the files and asked `git ls-files` for it; each is there. The ones it could not judge
  (`arbiter.jsonl`, `verification-state.json`, `pool/index.html`, `/diagram/...`, `/host-l7r-repo`, patterns such as `*-gate.sh`) are written at run time or
  stand outside the tree, and were read in the modules that write or read them.
- **Make targets**: each `make <target>` is a target of the Makefile.
- **Nothing left out**: the same script listed each source file that no row names, by itself or by its folder. In the gate crates what is left is
  `lib.rs`, a crate's one top module (`ci.rs`, `record/bundle.rs`), test helpers, and in `research` the modules its first sentence covers.
- **What a row says a module does**: the opening of the module's head comment, read for each module of these crates, `rust/mode_a/` and
  `rust/phases/`. The rest of a module's comment and its code were not read against the row, but for the dispatches (`record.rs`, `ci`'s and
  `mode_a`'s command lists, `hamlet`'s flags).
- **What was cut**: each task id in an old row was searched for in its crate's sources. All are there but three, which told history alone
  (486 T16, 461 T162, 468 T116). So no account had to move.
- **What reads these files**: no `PROCESS:` comment stood in any. The pattern of `documents/claude_md_quotes.rs`, run over the scripts, `.claude`, `rust`,
  the Makefile and the tests, finds no phrase quoted from them. Two process decisions cite them by a plain mention, which is kept:
  `RUST_FORMATTED_ON_COMMIT` in `scripts/CLAUDE.md`, `BUILDER_PRE_REVIEW` in `measure_session`'s. `land_filing/src/guides.rs` rolls over a file past 20,000 bytes
  by the heading `| crate | look here when | builds on |`; the largest here is under 4,000, so none needs that heading.

- **Rows that landed meanwhile**: `pages`' `trees.rs`, `wait_reply`'s `held.rs` and `semantic`'s searches at once were each read in the module's comment at
  71f1b6ce85 and put in a row's few words.

## What was wrong

In most of the gate crates: rows that told of tasks and of the deleted Python they were ported from; and a "builds on" cell, which `Cargo.toml`
settles and `rust/gate/CLAUDE.md` repeats. Both cut. False statements, each corrected or cut:

- `registry`: that `classes/` and `compound_kinds/` hold Python and "the Python registry stays, frozen". There is no Python, and no
  `compound_kinds/`.
- `research`: that the Python stays the implementation, and that an edit of it is made here too.
- `measure`: `where-time`, `event-log` and `feature-report` as its own files; they are in `measure_time` and `measure_session`. Its "builds on" lacked
  `measure_lane` and `measure_session`.
- `measure_time`: `census.rs`; it is in `measure_lane`.
- `scripts/`: a `record/` folder that does not exist; `make trial` and other Rust commands told of as scripts.
- `rust/guard/`: "one task at a time", over since the last shell guard went; "the five shared crates", which are nine (`ls rust/guard/shared`); the sizes of the
  guide's parts (03 said 17,608 bytes, is 13,866; 01 said 1,124, is 1,967). The openings of the guide's `02-shared.md`,
  `05-shared-more.md` and `07-shared-queue.md` said "the five crates" too, and now give no number.
- `rust/parked/`: the homesteads figure cited to `docs/generated/work-budget.md`, which no longer has it. It is in feature 444's `spec.md`, line 237.
- `driver/`: no row for `polder/mottle.rs` and `seeds.rs`.

Kept in `rust/guard/CLAUDE.md`, since a session without them goes wrong: the family a new guard goes into (`run_state` as the one family others build on:
the five `Cargo.toml` files), the line a row, the 20,000 bytes, what "the clone" and "the mirror" mean in old rows, and the suite's link. In
`rust/parked/CLAUDE.md`: that no work starts without the GM's word (`docs/gm-rulings/part-1.md`, 2026-11-21).

## Folders considered for a new file

- `rust/mode_a/`: given one. Its names do not tell its readers of a sheet apart (`labels`, `hand_sheet`, `sheet/hand`), nor `place` from `caption_place`.
- `rust/phases/`: given one. The stages' order is not in the file names, and `rust/parked/` is not named there.
- `rust/browser/`, `rust/embed/`: passed over. A dozen files or fewer at the top, named for what they do, and the head of each `lib.rs` lists them.
- `rust/guard/`'s five families and nine shared crates: passed over. The guide's parts have a row for each module, and `rust/guard/CLAUDE.md` is attached
  when a file there is read.
- The folders of `scripts/`: passed over. Each has its row in `scripts/CLAUDE.md`, and each script its header.
- `rust/parked/src/`: passed over. Nobody works there until the GM says so.
