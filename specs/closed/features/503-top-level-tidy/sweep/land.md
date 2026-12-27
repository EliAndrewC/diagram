# T04: the CLAUDE.md files of the land crates, claim by claim

Load this file when: you ask how a line of `rust/gate/crates/land*/CLAUDE.md` was checked, or why one left it (feature 503 T04, 2026-12-22, read
at 0c1782b3a8). The six files were 63,744 bytes; they are 10,864. What belongs in a module's comment is in `land-moves.md`.

## What was wrong with them

Each was a table with a row for every task that had touched the crate: what changed, why, the batch that asked for it and the tests' names.
`land_carry`, `land_filing` and `land_hand_in` stood at 14,802 to 18,300 bytes, attached to every read under the crate, and none listed its
files. They are now lists of files, each with when to open it.

## How the old rows were checked before they were cut

Each of the 128 rows (6 of them the crates' own) was compared with the code in three passes:

1. Each task number a row names was looked for in the modules the row names. All but thirteen stand there; the thirteen stand elsewhere under
   `rust/gate/crates/land*`, where the thing is now.
2. Each name in backquotes, commit, batch, repair and figure was looked for in the same modules, then in every gate crate. What was found nowhere
   was a pattern of the row's own (`specs/open/features/<f>/tasks/<n>.md`), a path written another way, or one of the lines under "False".
3. Each clause of five words or more was compared with the modules' comments by the words it shares. The 33 clauses that shared under six in
   ten were read by hand beside the module.

What the passes found in no comment is in `land-moves.md`: three passages. Everything else cut is already in the comment of the module it is
about. No row held a `PROCESS:` comment. Two rows named `TASK_TICK_BRANCH` in words; its rules are cited in the code
(`land/src/verbs.rs`, `own_tick.rs`, `cheap.rs`, `ticked.rs`), and the hand-in writes its `refs.json` again.

Four rows added on staging while this was at work (500 T97, 501 T91, 501 T97) were compared by hand with the comments of `ledger.rs`,
`settled.rs`, `pages.rs`, `turn.rs`, `kept_work.rs` and `past_filing.rs`, cut the same way, and their modules and `closing.rs` (500 T62) listed.

## False, and corrected or cut

- `land_run`'s first row: `builder_done::to_carry`. It is `l7r_gate_task_tree::dones::to_carry` (`carry_done.rs`, line 8). Its "builds on" cell
  named `plan`, `arbiter` and `task`; `land_run/Cargo.toml` has none of them among its dependencies, `plan` for its tests alone.
- `land_run`'s row on `snapshot_box.rs`: `last_boxes` keeps the landing from closing a feature. Nothing in `land_run` calls it since a landing
  ticks nothing; `land_hand_in/src/closing_report.rs` does.
- `land_run`'s row on `l7r-gate replay-owing`: a deleted command. Cut; `land/Cargo.toml` says it is gone.
- `land_carry`'s first two rows opened in the middle of a sentence, about `branches.rs`, which is in `land_base`. Its long row on `carry.rs`
  told the whole hand-in, in `land_hand_in`, and named `runner::on_hand_in_check_tier` of "the lane crate"; it is in `lane_runner`.
- `land_filing` called the lane's `snapshot.rs` by a bare path; it is in `lane_tier`.

## What was cut as not needed

- The opening of each file (which crate it was split from, the rule on adding rows): history, and the rule that made the files grow.
- The "builds on" column: `Cargo.toml` says it, and `rust/gate/CLAUDE.md` says it again.
- The tests' names: a module's tests are in `tests.rs` or `tests/` beside it.

## The new files

- Every module named was listed by `git ls-files` and its opening comment read. A script compared the names both ways: no file named is missing,
  and the modules not named (eleven under a parent that is, and the bare `lib.rs` files) are reached from their parent.
- `land`: `verbs.rs`, `lib.rs` and `lane_door.rs` read whole. `land_base` names no other landing crate: `Cargo.toml` read.
- `land_carry`'s table of conflicts: the opening comment of `carry.rs`, which gives each kind of file its rule, and each rule's own.
- `land_hand_in`'s groups: the steps in the opening comment of `hand_in.rs`, and the list of checks at its line 361.
- `land_run`: "in the lane's tree alone" and `LAND_HERE_OK=` from `route.rs`; "ticks nothing" from `ticks.rs`.
- The flow test's cases: `rust/gate/crates/lane/src/flow/tests/` listed, four opened. The rule to extend it is
  `scripts/container/builder/common.md`, "THE FLOW TEST".
- Nothing under `scripts/`, `.claude/`, `rust/guard/` or the Makefile quotes these files (`git grep` for each path). `land_filing/src/guides.rs`
  moves the rows of a table headed `| crate | look here when | builds on |`; these files have none, and none is near the size bar.

## Folders passed over

- `land_carry/src/carry/`: 39 modules; the crate's file lists them by the file in conflict, and a second file would say it again.
- `land_hand_in/src/hand_in/`: 53 modules; listed in the crate's file by what they do.
- `land_filing/src/file_staged/` and `src/fast_track/`: listed in the crate's file.
- `land_run/src/`, `land_base/src/`, `land/src/`: one flat folder each, which the crate's file is about.
- `land_carry/src/take_main/`, `src/eject_revert/`, `land_hand_in/src/hand_in/fixup/`, `crossed/`: two to four files, named beside their parent.
- The `tests/` folders: each file is named for the module or the case it tests.
